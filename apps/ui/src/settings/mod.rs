//! Settings and history. Changes apply immediately; there is no save button to forget.
mod about;
mod general;
mod history;
mod network;
mod options;
mod rows;
mod services;

use crate::backup;
use crate::edit::{self, Options};
use crate::gfx::*;
use crate::jobs::{Jobs, Net};
use crate::plugins;
use crate::post::{Inbox, Msg, Post};
use crate::ui::*;
use crate::win::{self, *};
use options::Test;
use rows::{Flow, right};
use services::Seen;
use ocrd_core::config::{Config, Service};
use ocrd_core::i18n::{self, t};
use ocrd_core::ports::{Clipboard, Secrets};
use ocrd_core::protocol::Command;
use ocrd_core::registry::{Kind as Role, Provider, Registry, localized};
use ocrd_core::session::Session;
use ocrd_store::Record;
use ocrd_win::{Wide, paths, process, work::Stop};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const NAV: f32 = 208.0;
const PAGE: Id = id(300, 0);
/// Where a page starts below its title.
const PAGE_TOP: f32 = 66.0;
const SEARCH: Id = id(301, 0);
/// Height of a service whose options are folded away.
const HEAD: f32 = 60.0;
const PANEL: f32 = 12.0;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    General,
    Translate,
    Recognize,
    Collect,
    Network,
    History,
    About,
}
const PAGES: [Page; 7] = [Page::General, Page::Translate, Page::Recognize, Page::Collect, Page::Network, Page::History, Page::About];

impl Page {
    fn title(self) -> &'static str {
        match self {
            Page::General => t("General"),
            Page::Translate => t("Translation"),
            Page::Recognize => t("Text recognition"),
            Page::Collect => t("Vocabulary"),
            Page::Network => t("Network"),
            Page::History => t("History"),
            Page::About => t("About"),
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Page::General => "\u{E713}",
            Page::Translate => "\u{E8C1}",
            Page::Recognize => "\u{E722}",
            Page::Collect => "\u{E734}",
            Page::Network => "\u{E774}",
            Page::History => "\u{E81C}",
            Page::About => "\u{E946}",
        }
    }
    fn role(self) -> Option<Role> {
        match self {
            Page::Translate => Some(Role::Translate),
            Page::Recognize => Some(Role::Recognize),
            Page::Collect => Some(Role::Collect),
            _ => None,
        }
    }
}

type Pick = Box<dyn FnOnce(&mut Settings, usize)>;

pub struct Settings {
    cfg: Config,
    registry: Registry,
    post: Post,
    inbox: Inbox,
    page: Page,
    query: String,
    /// Service whose options are unfolded.
    open: Option<String>,
    reveal: bool,
    /// Field whose secret is readable, as service id and key.
    unmasked: Option<(String, String)>,
    drafts: HashMap<(String, String), String>,
    dirty: Option<Instant>,
    recording: Option<usize>,
    conflicts: isize,
    pick: Option<Pick>,
    tests: HashMap<String, Test>,
    /// Requests of running card sessions: global id to service id and the session's own id.
    sent: HashMap<u64, (String, u64)>,
    sent_next: u64,
    jobs: Jobs<String>,
    ocr_languages: Option<Vec<&'static str>>,
    port: String,
    history: Vec<Record>,
    history_query: String,
    history_loaded: Option<String>,
    history_end: bool,
    /// A button that deletes something for good and was clicked once.
    confirm: Option<(Id, Instant)>,
    message: String,
    /// Backups found on the server, until their menu is shown.
    backups: Option<Vec<String>>,
    /// Models a service offers, until their menu is shown.
    models: Option<(String, Vec<String>)>,
    /// Services that just changed places, and by how much.
    moved: HashMap<String, f32>,
    /// Place of the page on show in the navigation, to know where a new one comes from.
    shown: usize,
    /// The problem report is on the clipboard.
    copied: bool,
    /// Models on their way: how much has arrived, and what stops them.
    loading: HashMap<String, (u64, Stop)>,
    /// What has been looked up on the disk. Forgotten when the window comes to the front again.
    seen: HashMap<String, Seen>,
    /// Whether the guide for authors of plugins is here.
    guide: Option<bool>,
    /// Current state of the in-app updater and its cancellation token.
    update: about::UpdateState,
    update_stop: Option<Stop>,
}

fn key_of(site: u32, s: &str) -> Id {
    let n = s.bytes().fold(0x811c9dc5u32, |a, b| (a ^ b as u32).wrapping_mul(0x01000193));
    id(site, n as usize)
}

impl Settings {
    fn new(post: Post, inbox: Inbox, cmd: &Command) -> Settings {
        let cfg = paths::load_config();
        i18n::set(&cfg.language, &process::system_language());
        let registry = paths::load_registry();
        let mut s = Settings {
            jobs: Jobs::new(Net::new(&cfg.proxy, &post)), port: cfg.api.port.to_string(), cfg, registry, post, inbox, page: Page::General, query: String::new(), open: None, reveal: false, unmasked: None,
            drafts: HashMap::new(), dirty: None, recording: None, conflicts: process::tell_daemon(process::WM_CONFLICTS, 0).unwrap_or(0), pick: None, tests: HashMap::new(), sent: HashMap::new(), sent_next: 0,
            ocr_languages: None, history: vec![], history_query: String::new(), history_loaded: None, history_end: false, confirm: None, message: String::new(), backups: None, models: None, moved: HashMap::new(), shown: 0, copied: false, loading: HashMap::new(), seen: HashMap::new(), guide: None, update: about::UpdateState::Idle, update_stop: None,
        };
        s.go(cmd);
        s.check_update(false);
        s
    }

    fn go(&mut self, cmd: &Command) {
        match cmd {
            Command::History => {
                self.page = Page::History;
                self.history_loaded = None;
            }
            Command::About => {
                self.page = Page::About;
                self.check_update(true);
            }
            Command::Configure { service } => {
                let holds = |l: &[Service]| l.iter().any(|s| s.id == *service);
                self.page = if holds(&self.cfg.recognizers) { Page::Recognize } else if holds(&self.cfg.collectors) { Page::Collect } else { Page::Translate };
                (self.open, self.reveal) = (Some(service.clone()), true);
            }
            _ => {}
        }
        self.query.clear();
    }

    fn touch(&mut self) {
        self.dirty = Some(Instant::now());
    }
    fn save(&mut self) {
        if self.dirty.take().is_none() {
            return;
        }
        let saved = paths::update_config(|c| {
            // The popup keeps its own size and place.
            self.cfg.popup = ocrd_core::config::Popup { width: c.popup.width, height: c.popup.height, x: c.popup.x, y: c.popup.y, ..self.cfg.popup.clone() };
            std::mem::replace(c, self.cfg.clone())
        });
        let disk = match saved {
            Ok(before) => before,
            Err(e) => {
                self.message = format!("{} {e}", t("The settings could not be saved:"));
                return;
            }
        };
        if disk.autostart != self.cfg.autostart {
            process::set_autostart(self.cfg.autostart);
        }
        if disk.proxy != self.cfg.proxy {
            self.jobs = Jobs::new(Net::new(&self.cfg.proxy, &self.post));
        }
        process::tell_daemon(process::WM_RELOAD, 0);
        self.conflicts = process::tell_daemon(process::WM_CONFLICTS, 0).unwrap_or(0);
    }

    fn list(&mut self, r: Role) -> &mut Vec<Service> {
        match r {
            Role::Translate => &mut self.cfg.services,
            Role::Recognize => &mut self.cfg.recognizers,
            Role::Collect => &mut self.cfg.collectors,
        }
    }

    // ---- building blocks ------------------------------------------------------------------

    fn wanted(&self, texts: &[&str]) -> bool {
        let q = self.query.trim().to_lowercase();
        q.is_empty() || texts.iter().any(|s| s.to_lowercase().contains(&q))
    }
    /// Changes the configuration, and the window with it when its looks depend on that.
    fn set(&mut self, m: &mut Memory, f: impl FnOnce(&mut Config)) {
        let looks = |c: &Config| (c.theme.clone(), c.accent.clone(), c.motion, c.language.clone());
        let before = looks(&self.cfg);
        f(&mut self.cfg);
        self.touch();
        if before != looks(&self.cfg) {
            self.redress(m);
        }
    }
    fn redress(&self, m: &mut Memory) {
        i18n::set(&self.cfg.language, &process::system_language());
        m.ops.push(Op::Run(Box::new(|h| unsafe {
            let _ = SetWindowTextW(h, Wide::new(&title()).ptr());
            let _ = PostMessageW(Some(h), WM_THEMECHANGED, Default::default(), Default::default());
        })));
    }

    // ---- pages ------------------------------------------------------------------------------

    // ---- history ------------------------------------------------------------------------------

    // ---- files ----------------------------------------------------------------------------------
}

impl Settings {
    fn navigation(&mut self, ui: &mut Ui) {
        // Closer together in a window that is not tall enough.
        let pitch = ((ui.size.1 - 86.0) / PAGES.len() as f32).clamp(24.0, 40.0).floor();
        let place = |i: usize| 62.0 + pitch * i as f32 + if matches!(PAGES[i], Page::History | Page::About) { 14.0 } else { 0.0 };
        let current = PAGES.iter().position(|p| *p == self.page).unwrap_or(0);
        let idle = self.query.is_empty();
        // The highlighter moves to the page that is open.
        let y = ui.ease(id(306, 0), 0, place(current), 230.0);
        let v = ui.ease(id(306, 0), 1, if idle { 1.0 } else { 0.0 }, 160.0);
        ui.c.fill(rect(10.0, y, NAV - 20.0, pitch - 2.0), 8.0, alpha(ui.t.marker, v));
        for (i, p) in PAGES.into_iter().enumerate() {
            let r = rect(10.0, place(i), NAV - 20.0, pitch - 2.0);
            let own = id(302, i);
            let s = ui.control(own, r, 8.0);
            let on = ui.ease(own, 2, if idle && i == current { 1.0 } else { 0.0 }, 200.0);
            let warm = ui.ease(own, 1, if s.hover { 1.0 } else { 0.0 }, 110.0);
            ui.c.fill(r, 8.0, alpha(ui.t.hover, warm * (1.0 - on)));
            ui.icon(p.icon(), rect(r.x + 8.0, r.y, 28.0, r.h), 16.0, mix(ui.t.soft, ui.t.accent, on));
            ui.label_mid(p.title(), rect(r.x + 46.0, r.y, r.w - 50.0, r.h), BODY, mix(mix(ui.t.soft, ui.t.text, warm), ui.t.text, on));
            if s.clicked {
                (self.page, self.recording) = (p, None);
                self.query.clear();
                self.message.clear();
                self.copied = false;
                ui.scroll_reset(PAGE);
                if p == Page::History {
                    self.history_loaded = None;
                }
            }
        }
    }
}

impl View for Settings {
    fn draw(&mut self, ui: &mut Ui) {
        if ui.i.take_key(VK_F, true) {
            ui.m.focus = SEARCH;
        }
        let mut q = std::mem::take(&mut self.query);
        if ui.field(SEARCH, rect(14.0, 12.0, NAV - 28.0, 34.0), &mut q, &Options { hint: t("Search settings"), ..edit::field(BODY, ui.t.text) }).changed {
            ui.scroll_reset(PAGE);
        }
        self.query = q;
        self.navigation(ui);

        let x = NAV + 20.0;
        let w = (ui.size.0 - x - 28.0).min(860.0);
        let searching = !self.query.is_empty();
        // A new page comes in from the side of the list it lies on. Its surfaces are there at once and
        // only what stands on them fades in: that looks calmer, and few pixels change in each frame.
        let here = if searching { PAGES.len() } else { PAGES.iter().position(|p| *p == self.page).unwrap_or(0) };
        let come = ui.since(id(307, 0), here as u64, 220.0, false);
        let from = if here < self.shown { -1.0 } else { 1.0 };
        let slide = ((1.0 - come) * 18.0 * from).round();
        if come == 1.0 {
            self.shown = here;
        }
        let before = ui.c.fade(come);
        let title = if searching { t("Search results") } else { self.page.title() };
        ui.label(title, x + 2.0, 13.0, w, Font::new(22.0).bold(), ui.t.text);
        let mut top = PAGE_TOP;
        if !self.message.is_empty() {
            let s = self.message.clone();
            let h = ui.g.text(&s, SMALL.airy(), w - 60.0).h + 20.0;
            let before = ui.c.fade(ui.since(id(303, 0), s.len() as u64, 200.0, true));
            ui.c.fill(rect(x, top - 8.0, w, h), 10.0, ui.t.marker);
            ui.text(id(303, 0), x + 16.0, top + 2.0, w - 60.0, &s, SMALL.airy(), ui.t.text);
            if ui.icon_button(id(303, 1), rect(x + w - 38.0, top - 8.0 + (h - 28.0) / 2.0, 28.0, 28.0), "\u{E711}", t("Close")) {
                self.message.clear();
            }
            ui.c.unfade(before);
            top += h + 4.0;
        }
        if self.page == Page::History && !searching {
            self.history(ui, x, w, top + slide);
        } else {
            let view = rect(NAV, top - 4.0, ui.size.0 - NAV, ui.size.1 - top + 4.0);
            let off = ui.scroll_begin(PAGE, view);
            let start = top - off + slide;
            let mut f = Flow { x, w, y: start, section: "", pending: false, surface: None, count: 0 };
            let pages = if searching { PAGES.to_vec() } else { vec![self.page] };
            for p in pages {
                match p {
                    Page::General => self.general(ui, &mut f),
                    Page::Network => self.network(ui, &mut f),
                    Page::About => self.about(ui, &mut f),
                    Page::History => {}
                    _ => self.services(ui, &mut f, p.role().expect("remaining pages list services")),
                }
                f.group(ui, "");
                f.pending = false;
            }
            if f.y - start < 2.0 && searching {
                ui.label(t("Nothing found."), x + 2.0, top + 8.0, w, BODY, ui.t.soft);
            }
            ui.scroll_end(PAGE, view, f.y - start + 28.0);
        }
        ui.c.unfade(before);

        if let Some((_, at)) = self.confirm {
            let left = Duration::from_secs(4).saturating_sub(at.elapsed());
            if left.is_zero() {
                self.confirm = None;
                ui.m.again = true;
            } else {
                ui.m.wake_in(left.as_millis() as u32 + 10);
            }
        }
        if let Some(at) = self.dirty {
            let left = Duration::from_millis(400).saturating_sub(at.elapsed());
            if left.is_zero() { self.save() } else { ui.m.wake_in(left.as_millis() as u32 + 10) }
        }
    }

    fn event(&mut self, e: Event, m: &mut Memory, _: HWND) -> bool {
        match e {
            Event::Wake => {
                for msg in self.inbox.drain() {
                    let done = match msg {
                        Msg::Http(id, e) if self.jobs.owns(id) => self.jobs.on_http(id, e),
                        Msg::Script(id, r) if self.jobs.owns(id) => self.jobs.on_script(id, r),
                        Msg::Http(id, e) => {
                            if let Some((s, own)) = self.sent.remove(&id) {
                                self.sent.insert(id, (s.clone(), own));
                                if let Some(Test::Session(x)) = self.tests.get_mut(&s) {
                                    let (_, fx) = x.on_http(own, e);
                                    self.perform(&s, fx);
                                }
                            }
                            None
                        }
                        Msg::Script(id, r) => {
                            if let Some((s, own)) = self.sent.remove(&id)
                                && let Some(Test::Session(x)) = self.tests.get_mut(&s)
                            {
                                x.on_script(own, r);
                            }
                            None
                        }
                        Msg::File(p) => {
                            self.file(&p);
                            None
                        }
                        Msg::Installed(r) => {
                            self.installed(r);
                            None
                        }
                        Msg::Chosen(service, key, path) => {
                            if let Some(role) = [Role::Translate, Role::Recognize, Role::Collect].into_iter().find(|r| self.list(*r).iter().any(|s| s.id == service)) {
                                self.put(role, &service, &key, path);
                            }
                            None
                        }
                        Msg::Progress(p, n) => {
                            if let Some(l) = self.loading.get_mut(&p) {
                                l.0 = n;
                            }
                            None
                        }
                        Msg::Fetched(p, r) => {
                            // One that was stopped is not in the list any more.
                            if self.loading.remove(&p).is_some() {
                                let name = self.registry.get(&p).map_or(p.clone(), |p| localized(&p.name, i18n::current()));
                                self.message = match r {
                                    Ok(()) => format!("{} {name}", t("Ready to use:")),
                                    Err(e) => format!("{}\n{e}", t("The download was interrupted. What has arrived is kept.")),
                                };
                            }
                            self.seen.clear();
                            None
                        }
                        Msg::Restored(r) => {
                            self.restored(r);
                            None
                        }
                        Msg::Backups(r) => {
                            self.message = match r {
                                Ok(names) if names.is_empty() => t("There is no backup yet.").into(),
                                Ok(names) => {
                                    self.backups = Some(names);
                                    String::new()
                                }
                                Err(e) => format!("{} {e}", t("The backup could not be used:")),
                            };
                            None
                        }
                        Msg::Note(s) => {
                            self.message = s;
                            None
                        }
                        Msg::Languages(l) => {
                            self.ocr_languages = Some(l);
                            None
                        }
                        Msg::UpdateChecked(r) => {
                            self.on_update_checked(r);
                            None
                        }
                        Msg::UpdateProgress(got, total) => {
                            self.on_update_progress(got, total);
                            None
                        }
                        Msg::UpdateReady(r) => {
                            self.on_update_ready(r, m);
                            None
                        }
                        Msg::Selection(_) | Msg::Partial(..) => None,
                    };
                    if let Some((id, r)) = done {
                        self.finished(id, r);
                    }
                }
            }
            Event::Menu(_, i) => {
                if let Some(f) = self.pick.take() {
                    let looks = |c: &Config| (c.theme.clone(), c.accent.clone(), c.language.clone());
                    let before = looks(&self.cfg);
                    f(self, i);
                    if before != looks(&self.cfg) {
                        self.redress(m);
                    }
                }
            }
            Event::Command(c) => {
                self.go(&c);
                m.ops.push(Op::Run(Box::new(|h| unsafe {
                    if IsIconic(h).as_bool() {
                        let _ = ShowWindow(h, SW_RESTORE);
                    }
                    process::force_foreground(h);
                })));
            }
            Event::Activated(on) => {
                if !on && self.recording.take().is_some() {
                    m.recording = false;
                    process::tell_daemon(process::WM_SUSPEND, 0);
                }
                // Programs may have been installed in the meantime.
                self.seen.clear();
                // The tray menu can change settings too.
                if on && self.dirty.is_none() {
                    self.cfg = paths::load_config();
                }
                if on && self.page == Page::History {
                    self.history_loaded = None;
                }
            }
            Event::Escape => {
                if self.query.is_empty() { m.ops.push(Op::Close) } else { self.query.clear() }
            }
            Event::Dropped(p) => self.file(&p),
            Event::ClickedAway | Event::Resized(_) | Event::Pulled(_) => return false,
        }
        true
    }
    fn theme(&self) -> Looks {
        Looks::of(&self.cfg)
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        if self.recording.is_some() {
            process::tell_daemon(process::WM_SUSPEND, 0);
        }
        self.save();
        // A download goes on another time, and nobody reads the result of a test any more. What
        // writes files is left to finish.
        self.loading.values().for_each(|l| l.1.set());
        if let Some(s) = &self.update_stop {
            s.set();
        }
        self.jobs.net.cancel_all();
    }
}

fn title() -> String {
    format!("{} {}", ocrd_core::NAME, t("Settings"))
}

pub fn run(cmd: Command) {
    let gfx = Gfx::load();
    let (post, inbox) = crate::post::pair();
    let view = Settings::new(post.clone(), inbox, &cmd);
    let p = cursor();
    let (scale, work) = (scale_at(p), work_area(p));
    let least = (640.0, 420.0);
    // Some air around it, unless the screen is hardly larger than the window has to be.
    let fit = |want: f32, least: f32, room: i32| ((want * scale) as i32).min(room - 40).max((least * scale) as i32).min(room);
    let size = (fit(960.0, least.0, work.right - work.left), fit(700.0, least.1, work.bottom - work.top));
    let at = POINT { x: (work.left + work.right - size.0) / 2, y: (work.top + work.bottom - size.1) / 2 };
    let spec = Spec { class: &process::settings_class(), title: &title(), kind: win::Kind::Window, at: (at.x, at.y), size, scale, owner: None, minimum: least };
    let Some(host) = Host::open(|| gfx.finish(), &spec, Box::new(view)) else { return };
    post.attach(host.hwnd.get());
    host.show(true);
    host.run();
}
