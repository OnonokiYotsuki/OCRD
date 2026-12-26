//! The translation popup: source text on top, one card per service below. The same window shows
//! recognised text after a screen capture.
mod draw;
mod open;

use crate::gfx::*;
use crate::jobs::{Done, Jobs, Net};
use crate::post::{Inbox, Msg, Post};
use crate::ui::{BODY as TEXT, *};
use crate::win::*;
pub use open::{prepare, run};
use open::{place, spot};
use ocrd_core::config::{Config, Service};
use ocrd_core::i18n::{self, t};
use ocrd_core::ports::*;
use ocrd_core::protocol::Command;
use ocrd_core::provider::Job;
use ocrd_core::registry::{Kind as Role, Registry};
use ocrd_core::session::{self, Effect, Session};
use ocrd_core::{lang, text};
use ocrd_store::{History, Record};
use ocrd_win::{clipboard::*, paths, process, secrets, selection::SystemSelection, speech::SystemSpeech, work};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const SOURCE: Id = id(1, 0);
const BODY: Id = id(2, 0);
const LIMIT: Id = id(6, 0);
const M: f32 = 12.0;

const MENU_FROM: u32 = 1;
const MENU_TO: u32 = 2;
const MENU_ENGINE: u32 = 3;
const MENU_OCR_LANG: u32 = 4;

enum Side {
    Recognize,
    Collect(usize),
}

pub struct Popup {
    cfg: Config,
    registry: Registry,
    session: Session,
    post: Post,
    inbox: Inbox,
    net: Net,
    input: String,
    /// Window the text came from; allows putting the translation back.
    origin: Option<HWND>,
    pinned: bool,
    focused: bool,
    reading: bool,
    /// The text is being typed here rather than taken from somewhere else.
    typing: bool,
    /// Last keystroke that still waits to be translated.
    typed: Option<Instant>,
    flash: Option<(Id, Instant)>,
    note: String,
    side: Jobs<Side>,
    collected: HashMap<usize, Result<(), String>>,
    writer: Option<(mpsc::Sender<Record>, JoinHandle<()>)>,
    resized: bool,
    auto_copied: bool,
    /// Present while the window shows recognised text instead of translations.
    capture: Option<Capture>,
    /// How often the languages changed places.
    swaps: u32,
    /// New text: show it from its beginning.
    fresh: bool,
    /// All of a long original is shown.
    whole: bool,
    /// A popup of fixed height was unfolded.
    unfolded: bool,
    /// Where "Show all" was in the last frame.
    pill: Option<Rect>,
    caret: Option<(f32, f32)>,
}

struct Capture {
    image: Arc<Image>,
    preview: Option<Rc<Picture>>,
    engine: usize,
    lang: String,
    busy: bool,
    /// The text is arriving bit by bit, from a model that writes it.
    flowing: bool,
    show_text: bool,
    /// The lines of paragraphs have been joined already.
    joined: bool,
    /// Scale factor of the screen it is from.
    screen: f32,
}

impl Popup {
    pub fn new(cfg: Config, post: Post, inbox: Inbox) -> Popup {
        let registry = paths::load_registry();
        let session = Session::new(&cfg, &registry, Box::new(secrets::reveal));
        let net = Net::new(&cfg.proxy, &post);
        // Opening the network session takes a few milliseconds; have it ready when text arrives.
        let early = net.clone();
        work::spawn(move || drop(early.get().clone()));
        Popup {
            side: Jobs::new(net.clone()), cfg, registry, session, post, inbox, net, input: String::new(), origin: None, pinned: false, focused: false, reading: false, typing: false, typed: None, flash: None, note: String::new(),
            collected: HashMap::new(), writer: None, resized: false, auto_copied: false, capture: None, swaps: 0, fresh: false, whole: false, unfolded: false, pill: None, caret: None,
        }
    }

    fn read_selection(&mut self) {
        let h = unsafe { GetForegroundWindow() };
        self.origin = Some(h);
        self.reading = true;
        self.post.task(|| Some(Msg::Selection(SystemSelection.read())));
    }

    /// New text from outside, already meant to be translated.
    fn translate(&mut self, raw: &str, unwrap: bool) {
        let new = session::prepare(raw, unwrap);
        let old = self.input.trim();
        self.input = if self.cfg.popup.append && !old.is_empty() { format!("{old} {new}") } else { new };
        self.typing = false;
        self.start();
        if matches!(self.cfg.auto_copy.as_str(), "source" | "both") {
            SystemClipboard.set_text(&self.input);
        }
    }
    fn start(&mut self) {
        self.typed = None;
        self.fresh = !self.typing;
        self.note.clear();
        self.collected.clear();
        self.auto_copied = false;
        let text = self.input.clone();
        crate::mark("ask");
        let fx = self.session.translate(&text);
        self.apply(fx);
    }

    fn apply(&mut self, fx: Vec<Effect>) {
        for f in fx {
            match f {
                Effect::Send(id, r) => self.net.send(id, r),
                Effect::Cancel(id) => self.net.cancel(id),
                Effect::Script(id, plugin, job) => {
                    let post = self.post.clone();
                    self.net.task(id, move |net, stop| crate::script::run(&plugin, &job, net.get(), Some((post, id)), stop));
                }
                Effect::Finished(i) => self.finished(i),
            }
        }
    }

    fn finished(&mut self, i: usize) {
        let c = &self.session.cards[i];
        crate::mark(&c.provider.id);
        if !self.auto_copied && !c.provider.words_only && matches!(self.cfg.auto_copy.as_str(), "target" | "both") {
            self.auto_copied = true;
            SystemClipboard.set_text(&c.text);
        }
        if self.cfg.history {
            let r = Record { id: 0, at: text::now_ms(), from: self.session.detected.clone(), to: self.session.resolved.clone(), service: c.title(i18n::current()), text: self.session.text.clone(), result: c.text.clone() };
            if self.writer.is_none() {
                let (tx, rx) = mpsc::channel::<Record>();
                let write = move || {
                    let _ = std::fs::create_dir_all(paths::home());
                    let Ok(h) = History::open(&paths::home().join("history.db")) else { return };
                    rx.iter().for_each(|r| drop(h.add(&r)));
                };
                self.writer = std::thread::Builder::new().spawn(write).ok().map(|t| (tx, t));
            }
            if let Some((tx, _)) = &self.writer {
                let _ = tx.send(r);
            }
        }
    }

    /// Showing recognised text instead of translations.
    fn text_mode(&self) -> bool {
        self.capture.as_ref().is_some_and(|c| c.show_text)
    }
    fn recognizers(&self) -> Vec<Service> {
        self.cfg.recognizers.iter().filter(|s| s.enabled && self.registry.get(&s.provider).is_some_and(|p| p.kind == Role::Recognize && crate::models::ready(p))).cloned().collect()
    }

    fn recognize(&mut self) {
        self.side.drop_if(|s| matches!(s, Side::Recognize));
        let engines = self.recognizers();
        let Some(c) = &mut self.capture else { return };
        (c.busy, c.flowing) = (true, false);
        self.note.clear();
        let service = engines.get(c.engine).cloned().unwrap_or_else(|| Service::new("ocr_paddle", true));
        let (image, lang) = (c.image.clone(), c.lang.clone());
        let Some(p) = self.registry.get(&service.provider) else { return };
        // Whoever knows where the lines were joins them better than anyone later.
        c.joined = !c.show_text && self.cfg.unwrap_lines && p.sees_lines();
        let job = Job { from: lang, to: String::new(), detected: "auto".into(), paragraphs: c.joined, screen: c.screen, ..self.session.job(&service) };
        let done = self.side.start(Side::Recognize, p, job, Some(image));
        self.side_done(done);
    }

    fn recognized(&mut self, r: Result<String, String>) {
        let Some(c) = &mut self.capture else { return };
        c.busy = false;
        let (show, joined) = (c.show_text, c.joined);
        match r {
            Ok(s) if s.trim().is_empty() => self.note = t("No text was found in this area.").into(),
            Ok(s) if show => {
                self.input = s;
                if self.cfg.auto_copy != "off" {
                    SystemClipboard.set_text(&self.input);
                }
            }
            Ok(s) => {
                self.capture = None;
                self.translate(&s, self.cfg.unwrap_lines && !joined);
            }
            Err(e) => self.note = e,
        }
    }

    fn collect(&mut self, i: usize) {
        let Some(s) = self.cfg.collectors.iter().find(|s| s.enabled).cloned() else { return };
        let Some(p) = self.registry.get(&s.provider) else { return };
        let job = Job { result: self.session.cards[i].text.clone(), ..self.session.job(&s) };
        let done = self.side.start(Side::Collect(i), p, job, None);
        self.side_done(done);
    }

    fn side_done(&mut self, done: Option<Done<Side>>) {
        match done {
            Some((Side::Recognize, r)) => self.recognized(r),
            Some((Side::Collect(i), r)) => {
                if let Err(e) = &r {
                    self.note = e.clone();
                }
                self.collected.insert(i, r.map(drop));
            }
            None => {}
        }
    }

    fn drain(&mut self, m: &mut Memory) {
        for msg in self.inbox.drain() {
            match msg {
                Msg::Http(id, e) => {
                    if self.side.owns(id) {
                        let done = self.side.on_http(id, e);
                        if let (Some(s), Some(c)) = (self.side.partial.take(), self.capture.as_mut().filter(|c| c.show_text)) {
                            (self.input, c.flowing) = (s, true);
                        }
                        self.side_done(done);
                    } else {
                        let (_, fx) = self.session.on_http(id, e);
                        self.apply(fx);
                    }
                }
                Msg::Script(id, r) if self.side.owns(id) => {
                    let done = self.side.on_script(id, r);
                    self.side_done(done);
                }
                Msg::Script(id, r) => {
                    let (_, fx) = self.session.on_script(id, r);
                    self.apply(fx);
                }
                Msg::Partial(id, s) => self.session.on_partial(id, s),
                Msg::Selection(s) => {
                    self.reading = false;
                    match s.filter(|s| !s.trim().is_empty()) {
                        Some(s) => self.translate(&s, self.cfg.unwrap_lines),
                        None => {
                            self.origin = None;
                            self.compose(m);
                        }
                    }
                }
                Msg::Note(s) => self.note = s,
                // Only the settings ask for anything else.
                _ => {}
            }
        }
    }

    /// Empty field with the focus in it, ready for typing.
    fn compose(&mut self, m: &mut Memory) {
        self.typing = true;
        self.input.clear();
        self.start();
        m.focus = SOURCE;
        m.ops.push(Op::Run(Box::new(|h| {
            process::force_foreground(h);
            unsafe {
                let _ = SetFocus(Some(h));
            }
        })));
    }

    fn copy(&mut self, id: Id, s: &str) {
        SystemClipboard.set_text(s);
        self.flash = Some((id, Instant::now()));
    }
    fn speak(&self, s: &str, code: &str) {
        let (s, code) = (s.to_string(), code.to_string());
        self.post.task(move || SystemSpeech.speak(&s, &code).err().map(Msg::Note));
    }

    /// Types the result over the text it came from.
    fn replace(&self, s: String, m: &mut Memory) {
        let Some(origin) = self.origin else { return };
        m.ops.push(Op::Run(Box::new(move |h| unsafe {
            let _ = ShowWindow(h, SW_HIDE);
            if GetForegroundWindow() != origin {
                let _ = SetForegroundWindow(origin);
                for _ in 0..40 {
                    if GetForegroundWindow() == origin {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
            if GetForegroundWindow() == origin {
                let saved = Snapshot::take();
                if SystemClipboard.set_text(&s) {
                    ocrd_win::keys::send_ctrl(b'V' as u16);
                    // The other program reads the clipboard when it gets around to it.
                    std::thread::sleep(Duration::from_millis(350));
                }
                if let Some(s) = saved {
                    s.restore();
                }
            }
            let _ = PostMessageW(Some(h), WM_CLOSE, Default::default(), Default::default());
        })));
    }
}

impl View for Popup {
    fn draw(&mut self, ui: &mut Ui) {
        // The window is there at once; its content settles in the first tenth of a second.
        let come = ui.since(id(5, 0), 0, 140.0, true);
        ui.c.fade(0.4 + 0.6 * come);
        self.header(ui);
        // Offered the click before the content it lies on.
        let hit = self.pill.is_some_and(|r| ui.control(id(7, 0), r, 13.0).clicked);
        if std::mem::take(&mut self.fresh) {
            ui.scroll_reset(BODY);
        }
        const TOP: f32 = 48.0;
        let rise = ((1.0 - come) * 5.0).round();
        let pulled = ui.m.pulled;
        let limit = ui.ease(LIMIT, 0, ui.m.limit, if pulled { 0.0 } else { 220.0 });
        let most = (limit - TOP - 4.0).max(90.0).round();
        // How tall it gets is only known after drawing, so the clip uses everything there is.
        let off = ui.scroll_begin(BODY, rect(0.0, TOP, ui.size.0, most.min(ui.size.1 - TOP).max(60.0)));
        let start = TOP + rise - off;
        let mut y = start;
        if self.text_mode() {
            y = self.preview(ui, y);
        }
        if self.cfg.popup.source || self.typing || self.reading || self.text_mode() || self.capture.as_ref().is_some_and(|c| c.busy) {
            y = self.source(ui, y) + 8.0;
        }
        if !self.note.is_empty() {
            let h = ui.text(id(3, 0), M + 12.0, y, ui.size.0 - 2.0 * M - 24.0, &self.note.clone(), SMALL.airy(), ui.t.danger);
            y += h + 8.0;
        }
        if !self.text_mode() {
            for i in 0..self.session.cards.len() {
                if self.session.visible(i) {
                    y += self.card(ui, i, y) + 8.0;
                }
            }
            if self.session.cards.is_empty() {
                ui.label(t("No translation service is turned on."), M + 12.0, y + 6.0, 300.0, SMALL, ui.t.soft);
                y += 34.0;
            }
        }
        if self.unfolded && y - start > self.cfg.popup.height as f32 - TOP {
            let label = t("Show less");
            let w = ui.g.text(label, TEXT, 300.0).w + 28.0;
            if ui.link(id(7, 1), rect((ui.size.0 - w) / 2.0, y - 4.0, w, 28.0), label) {
                self.unfolded = false;
                ui.m.limit = (self.cfg.popup.height as f32).min(ui.m.room);
            }
            y += 28.0;
        }
        let all = y - start;
        let h = all.min(most);
        ui.scroll_end(BODY, rect(0.0, TOP, ui.size.0, h), all);
        self.follow_caret(ui, off, h);
        ui.scroll_keys(BODY, h, all);
        ui.m.height = TOP + h + 4.0;
        self.more(ui, TOP + h, ui.scroll_left(BODY, h, all) > 3.0, hit);
        // Any space without a widget moves the window.
        let size = ui.size;
        if ui.press(id(4, 0), rect(0.0, 0.0, size.0, size.1)).held && ui.i.pressed {
            ui.m.ops.push(Op::Drag);
        }
    }

    fn event(&mut self, e: Event, m: &mut Memory, _: HWND) -> bool {
        match e {
            Event::Wake => self.drain(m),
            Event::Command(c) => {
                if !self.pinned && !matches!(self.cfg.popup.position.as_str(), "center" | "last") {
                    let (place, _) = place(&self.cfg.popup, spot(cursor()));
                    (m.limit, m.room) = (place.limit, place.room);
                    m.settle(LIMIT, 0);
                    m.ops.push(Op::Place { at: place.at, bottom: place.bottom });
                }
                (self.whole, self.unfolded) = (false, false);
                self.capture = None;
                match c {
                    Command::Text { text } => {
                        self.origin = None;
                        self.translate(&text, self.cfg.unwrap_lines);
                    }
                    Command::Selection => {
                        let mut pid = 0;
                        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)) };
                        if pid != std::process::id() {
                            self.read_selection();
                        }
                    }
                    _ => {
                        self.origin = None;
                        self.compose(m);
                    }
                }
            }
            Event::Activated(on) => {
                self.focused = on;
                if !on && !self.pinned && self.cfg.popup.close_on_blur {
                    m.ops.push(Op::Close);
                }
            }
            Event::ClickedAway => {
                if !self.pinned && !self.focused && self.cfg.popup.close_on_blur {
                    m.ops.push(Op::Close);
                }
                return false;
            }
            Event::Escape => m.ops.push(Op::Close),
            Event::Dropped(_) => return false,
            Event::Resized(w) => {
                self.cfg.popup.width = w as u32;
                self.resized = true;
            }
            Event::Pulled(h) => {
                self.unfolded = false;
                if self.cfg.popup.grow == "fixed" {
                    self.cfg.popup.height = h as u32;
                    self.resized = true;
                }
            }
            Event::Menu(tag, i) => {
                let code = i.checked_sub(1).and_then(|i| lang::LANGS.get(i)).map_or("auto", |l| l.code).to_string();
                match tag {
                    MENU_FROM => self.session.source = code,
                    MENU_TO => self.session.target = code,
                    MENU_ENGINE | MENU_OCR_LANG => {
                        if let Some(c) = &mut self.capture {
                            if tag == MENU_ENGINE { c.engine = i } else { c.lang = code }
                        }
                        self.recognize();
                        return true;
                    }
                    _ => {}
                }
                self.start();
            }
        }
        true
    }
    fn theme(&self) -> Looks {
        Looks::of(&self.cfg)
    }
    fn grabs_escape(&self) -> bool {
        !self.pinned
    }
}

impl Drop for Popup {
    fn drop(&mut self) {
        // What nobody is going to see ends now ...
        let fx = self.session.cancel_all();
        self.apply(fx);
        self.side.drop_if(|s| !matches!(s, Side::Collect(_)));
        SystemSpeech.stop();
        // ... but a word that is being saved is worth a moment more.
        let until = Instant::now() + Duration::from_secs(10);
        while self.side.any() {
            match self.inbox.rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Msg::Http(id, e)) => drop(self.side.on_http(id, e)),
                Ok(Msg::Script(id, r)) => drop(self.side.on_script(id, r)),
                Ok(_) => {}
                Err(_) => break,
            }
        }
        self.net.cancel_all();
        if let Some((tx, thread)) = self.writer.take() {
            drop(tx);
            let _ = thread.join();
        }
        if self.resized {
            // Other settings may have changed meanwhile; touch only our own value.
            let _ = paths::update_config(|c| (c.popup.width, c.popup.height) = (self.cfg.popup.width, self.cfg.popup.height));
        }
    }
}
