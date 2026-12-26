//! Version, updates, problem report, and installing plugins and other files.
use super::*;
use crate::update;
use ocrd_core::text::now_ms;
use ocrd_core::update::{CHECK_INTERVAL_MS, REPO, Release};
use ocrd_core::{NAME, plugin};
use ocrd_store::History;
use ocrd_win::{clipboard::SystemClipboard, secrets};
use std::path::{Path, PathBuf};
use windows::Win32::UI::Controls::Dialogs::*;
use windows::core::PWSTR;

#[derive(Default)]
pub(super) enum UpdateState {
    #[default]
    Idle,
    Checking { manual: bool },
    UpToDate,
    Available(Release),
    Downloading { got: u64, total: u64 },
    Installing,
    Failed(String),
}

/// The app's icon, drawn at any size.
fn logo(ui: &Ui, x: f32, y: f32, size: f32) {
    // The numbers are those of assets/ocrd.svg, a quarter of them.
    let k = size / 256.0;
    // Whole pixels, so that the rows neither overlap nor leave a gap while the page scrolls.
    let whole = |v: f32| (v * ui.c.scale).round() / ui.c.scale;
    let (x, y) = (whole(x), whole(y));
    let area = |v: f32, w: f32, wide: f32, high: f32| rect(x + v * k, y + w * k, wide * k, high * k);
    // The gradient: the same tile again and again, each time only one row of pixels of it.
    let (row, rows) = (1.0 / ui.c.scale, (size * ui.c.scale).ceil() as usize);
    for i in 0..rows {
        let down = i as f32 * row;
        ui.c.clip(rect(x, y + down, size, row));
        ui.c.fill(area(8.0, 8.0, 240.0, 240.0), 54.0 * k, mix(0xFF4C8BFF, 0xFF6248E8, (0.175 + down / size) / 1.35));
        ui.c.unclip();
    }
    ui.c.border(area(68.0, 88.0, 120.0, 120.0), 60.0 * k, 0xFFFFFFFF, 24.0 * k);
    ui.c.fill(area(164.0, 48.0, 24.0, 160.0), 12.0 * k, 0xFFFFFFFF);
    ui.c.fill(area(101.5, 132.5, 53.0, 12.0), 6.0 * k, 0xFFFFD23F);
    ui.c.fill(area(101.5, 151.5, 37.0, 12.0), 6.0 * k, 0xFFFFD23F);
}

fn mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

impl Settings {
    pub(super) fn check_update(&mut self, manual: bool) {
        if matches!(self.update, UpdateState::Checking { .. } | UpdateState::Downloading { .. } | UpdateState::Installing) {
            return;
        }
        if !manual && (self.cfg.update.check != "auto" || now_ms().saturating_sub(self.cfg.update.checked_at) < CHECK_INTERVAL_MS) {
            return;
        }
        let stop = Stop::default();
        self.update = UpdateState::Checking { manual };
        self.update_stop = Some(stop.clone());
        let http = self.jobs.net.get().clone();
        self.post.task(move || Some(Msg::UpdateChecked(update::check(&http, &stop))));
    }

    pub(super) fn on_update_checked(&mut self, result: Result<Option<Release>, String>) {
        let manual = matches!(self.update, UpdateState::Checking { manual: true });
        self.update_stop = None;
        match result {
            Ok(Some(release)) if manual || release.version != self.cfg.update.skip => {
                self.cfg.update.checked_at = now_ms();
                self.touch();
                self.update = UpdateState::Available(release);
            }
            Ok(_) => {
                self.cfg.update.checked_at = now_ms();
                self.touch();
                self.update = if manual { UpdateState::UpToDate } else { UpdateState::Idle };
            }
            Err(e) => {
                self.update = if manual && !e.is_empty() && e != "stopped" {
                    UpdateState::Failed(format!("{} {e}", t("Update check failed:")))
                } else {
                    UpdateState::Idle
                };
            }
        }
    }

    pub(super) fn on_update_progress(&mut self, got: u64, total: u64) {
        if let UpdateState::Downloading { got: g, total: t, .. } = &mut self.update {
            *g = got;
            if total > 0 {
                *t = total;
            }
        }
    }

    pub(super) fn on_update_ready(&mut self, result: Result<PathBuf, String>, m: &mut Memory) {
        self.update_stop = None;
        match result {
            Ok(stage) => {
                self.update = UpdateState::Installing;
                self.save();
                match update::apply_and_restart(&stage) {
                    Ok(()) => m.ops.push(Op::Close),
                    Err(e) => self.update = UpdateState::Failed(format!("{} {e}", t("Update failed:"))),
                }
            }
            Err(e) if e.is_empty() || e == "stopped" => {
                self.update = UpdateState::Idle;
            }
            Err(e) => {
                self.update = UpdateState::Failed(format!("{} {e}", t("Update failed:")));
            }
        }
    }

    pub(super) fn about(&mut self, ui: &mut Ui, f: &mut Flow) {
        if self.query.is_empty() {
            f.group(ui, "");
            let r = f.take(ui, 112.0);
            logo(ui, r.x + 20.0, r.y + 24.0, 64.0);
            let x = r.x + 104.0;
            ui.label(NAME, x, r.y + 20.0, 300.0, Font::new(20.0).bold(), ui.t.text);
            ui.label(&format!("{} {}", t("Version"), env!("CARGO_PKG_VERSION")), x, r.y + 49.0, 300.0, SMALL, ui.t.soft);
            ui.label(t("Native Windows translation and offline OCR · GPL-3.0"), x, r.y + 70.0, r.right() - x - 16.0, SMALL, ui.t.soft);
            let repo = t("Repository");
            let repo_w = ui.button_width(repo);
            if ui.link(id(341, 4), rect(r.right() - repo_w - 12.0, r.y + 18.0, repo_w, 32.0), repo) {
                open_link(REPO);
            }
        }
        self.updates(ui, f);
        f.group(ui, t("Data"));
        self.switch(ui, f, 5, t("Keep a history"), t("Stored only on this computer"), |c| &mut c.history);
        if self.action(ui, f, id(341, 1), t("Import from Pot"), t("Imports services, keys, shortcuts and history from Pot"), t("Import")) {
            let old = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("com.pot-app.desktop").join("config.json");
            if old.exists() { self.import(&old) } else { self.browse(ui, "config.json", "config.json", |p| Msg::File(p.into())) }
        }
        if self.action(ui, f, id(341, 2), t("Settings folder"), &paths::home().to_string_lossy(), t("Open")) {
            let _ = std::fs::create_dir_all(paths::home());
            open_link(&paths::home().to_string_lossy());
        }
        if self.action(ui, f, id(341, 3), t("Details for a problem report"), t("Memory, Windows version, services in use. No keys and no texts."), if self.copied { t("Copied") } else { t("Copy") }) {
            self.copied = SystemClipboard.set_text(&self.report(ui));
        }
        self.backup(ui, f);
        self.plugins(ui, f);
    }

    fn updates(&mut self, ui: &mut Ui, f: &mut Flow) {
        f.group(ui, t("Updates"));
        self.choice(
            ui,
            f,
            20,
            t("Check for updates"),
            t("When set to automatic, checks at most once a day"),
            &[("manual", t("Manual only")), ("auto", t("Automatically"))],
            |c| &mut c.update.check,
        );
        match &self.update {
            UpdateState::Idle => {
                if self.action(ui, f, id(346, 0), t("Software update"), REPO, t("Check now")) {
                    self.check_update(true);
                }
            }
            UpdateState::UpToDate => {
                if self.action(ui, f, id(346, 0), t("Software update"), t("You are on the latest version."), t("Check now")) {
                    self.check_update(true);
                }
            }
            UpdateState::Failed(msg) => {
                let msg = msg.clone();
                if self.action(ui, f, id(346, 0), t("Software update"), &msg, t("Check now")) {
                    self.check_update(true);
                }
            }
            UpdateState::Checking { .. } => {
                if self.action(ui, f, id(346, 1), t("Software update"), t("Checking for updates…"), t("Stop")) {
                    if let Some(s) = self.update_stop.take() {
                        s.set();
                    }
                    self.update = UpdateState::Idle;
                }
            }
            UpdateState::Available(release) => {
                let release = release.clone();
                let desc = t("Version {} is available").replace("{}", &release.version);
                let (upd, page, skip) = (t("Update now"), t("Release page"), t("Skip"));
                let (uw, pw, sw) = (ui.button_width(upd), ui.button_width(page), ui.button_width(skip));
                if let Some(r) = self.row(ui, f, t("Software update"), &desc, uw + pw + sw + 24.0) {
                    let b_upd = right(r, uw, 32.0);
                    let b_page = rect(b_upd.x - pw - 8.0, b_upd.y, pw, 32.0);
                    let b_skip = rect(b_page.x - sw - 8.0, b_upd.y, sw, 32.0);
                    if ui.button(id(346, 2), b_upd, upd, true) {
                        let total = release.size;
                        let stop = update::download(release, &self.jobs.net, &self.post);
                        self.update_stop = Some(stop);
                        self.update = UpdateState::Downloading { got: 0, total };
                    } else if ui.button(id(346, 3), b_page, page, false) {
                        open_link(&release.url);
                    } else if ui.button(id(346, 4), b_skip, skip, false) {
                        self.cfg.update.skip = release.version;
                        self.touch();
                        self.update = UpdateState::Idle;
                    }
                }
            }
            UpdateState::Downloading { got, total, .. } => {
                let (got, total) = (*got, *total);
                let desc = if total > 0 {
                    t("Downloading… {} / {}").replacen("{}", &mb(got), 1).replacen("{}", &mb(total), 1)
                } else {
                    t("Downloading… {}").replace("{}", &mb(got))
                };
                let stop_label = t("Stop");
                let sw = ui.button_width(stop_label);
                if let Some(r) = self.row(ui, f, t("Software update"), &desc, sw + 120.0) {
                    let b = right(r, sw, 32.0);
                    if total > 0 {
                        let bar = rect(b.x - 112.0, r.y + (r.h - 6.0) / 2.0, 96.0, 6.0);
                        let frac = ui.ease(id(346, 5), 0, (got as f32 / total as f32).clamp(0.0, 1.0), 160.0);
                        ui.c.fill(bar, 3.0, ui.t.hover);
                        ui.c.fill(rect(bar.x, bar.y, bar.w * frac, bar.h), 3.0, ui.t.accent);
                    }
                    if ui.button(id(346, 1), b, stop_label, false) {
                        if let Some(s) = self.update_stop.take() {
                            s.set();
                        }
                        self.update = UpdateState::Idle;
                    }
                }
            }
            UpdateState::Installing => {
                let _ = self.row(ui, f, t("Software update"), t("Installing update…"), 0.0);
            }
        }
    }

    fn report(&self, ui: &Ui) -> String {
        let names = |l: &[Service]| l.iter().filter(|s| s.enabled).map(|s| s.provider.as_str()).collect::<Vec<_>>().join(", ");
        format!(
            "{NAME} {}\r\n{}\r\n{}\r\nLast popup: {}\r\nWindow {:.0} x {:.0} at {:.0} %, animations {}\r\nTranslation: {}\r\nRecognition: {}\r\nRecognition of Windows reads: {}\r\n",
            env!("CARGO_PKG_VERSION"), process::diagnostics(), win::pace(), win::Pace::of_popup().map_or("none yet".into(), |p| p.to_string()), ui.size.0, ui.size.1, ui.c.scale * 100.0, ui.m.motion, names(&self.cfg.services), names(&self.cfg.recognizers), self.ocr_languages.as_ref().map_or("not asked".into(), |l| l.join(", ")),
        )
    }

    fn plugins(&mut self, ui: &mut Ui, f: &mut Flow) {
        f.group(ui, t("Installed plugins"));
        let all: Vec<Arc<Provider>> = [Role::Translate, Role::Recognize, Role::Collect].into_iter().flat_map(|k| self.registry.of_kind(k)).filter(|p| p.plugin.is_some()).cloned().collect();
        for p in all {
            let name = localized(&p.name, i18n::current());
            let own = key_of(343, &p.id);
            if self.action(ui, f, own, &name, t("Plugins are programs. Install only those you trust."), if self.sure(own) { t("Really remove?") } else { t("Remove") }) && self.confirmed(own) {
                let dir = paths::home().join("plugins").join(&p.id);
                self.message = std::fs::remove_dir_all(dir).err().map(|e| e.to_string()).unwrap_or_default();
                self.registry = paths::load_registry();
                for role in [Role::Translate, Role::Recognize, Role::Collect] {
                    self.list(role).retain(|s| s.provider != p.id);
                }
                self.cfg.programs.retain(|x| *x != p.id);
                self.touch();
            }
        }
    }

    pub(super) fn browse(&self, ui: &mut Ui, what: &str, pattern: &str, done: impl FnOnce(String) -> Msg + 'static) {
        let filter: Vec<u16> = format!("{what}\0{pattern}\0\0").encode_utf16().collect();
        let post = self.post.clone();
        ui.m.ops.push(Op::Run(Box::new(move |h| {
            let mut path = [0u16; 1024];
            let mut o = OPENFILENAMEW { lStructSize: size_of::<OPENFILENAMEW>() as u32, hwndOwner: h, lpstrFilter: windows::core::PCWSTR(filter.as_ptr()), lpstrFile: PWSTR(path.as_mut_ptr()), nMaxFile: 1024, Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER, ..Default::default() };
            if unsafe { GetOpenFileNameW(&mut o) }.as_bool() {
                post.send(done(ocrd_win::from_wide(&path)));
            }
        })));
    }

    pub(super) fn file(&mut self, p: &Path) {
        if p.file_name().is_some_and(|n| n == "config.json") {
            return self.import(p);
        }
        self.message = t("Installing…").into();
        let p = p.to_path_buf();
        self.post.task(move || {
            if p.is_dir() {
                return Some(Msg::Installed(plugins::install(&p)));
            }
            let bytes = match std::fs::read(&p) {
                Ok(b) => b,
                Err(e) => return Some(Msg::Installed(Err(e.to_string()))),
            };
            Some(match plugin::Package::open(&bytes) {
                // A backup has the settings at its top, a plugin its description.
                Ok(z) if z.files.iter().any(|f| f.name == "config.json") => Msg::Restored(backup::restore(&z).map(Box::new)),
                // Or a single file that describes it.
                _ => Msg::Installed(plugins::install_bytes(&bytes)),
            })
        });
    }

    pub(super) fn installed(&mut self, r: Result<String, String>) {
        let provider = r.and_then(|id| {
            self.registry = paths::load_registry();
            self.registry.get(&id).cloned().ok_or(id)
        });
        let provider = match provider {
            Ok(p) => p,
            Err(e) => {
                self.message = format!("{} {e}", t("The plugin could not be installed:"));
                return;
            }
        };
        let role = provider.kind;
        // Allowed was what was here before.
        self.cfg.programs.retain(|p| *p != provider.id);
        if self.list(role).iter().all(|s| s.provider != provider.id) {
            let new = Service::new(&provider.id, true);
            (self.open, self.reveal) = (Some(new.id.clone()), true);
            self.list(role).push(new);
            self.touch();
        }
        self.page = PAGES.into_iter().find(|p| p.role() == Some(role)).unwrap_or(self.page);
        self.seen.clear();
        self.tests.remove(&provider.id);
        self.message = format!("{} {}", t("Installed:"), localized(&provider.name, i18n::current()));
        if provider.command().is_some() {
            let s = Service::new(&provider.id, true);
            let program = self.look(&s, &provider).program;
            self.message += &format!("\n{}", t("It starts a program on this computer: {}. Remove it if you do not trust where it is from.").replace("{}", &program));
            self.seen.clear();
        } else if provider.plugin.as_ref().is_some_and(|p| p.starts_programs()) {
            self.message += &format!("\n{}", t("It wants to start programs on this computer. That stays switched off until you allow it in its options below."));
            (self.open, self.reveal) = (self.list(role).iter().find(|s| s.provider == provider.id).map(|s| s.id.clone()), true);
        }
    }

    fn import(&mut self, p: &Path) {
        let old = std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str::<serde_json::Value>(&s).map_err(|e| e.to_string()));
        let old = match old {
            Ok(v) => v,
            Err(e) => {
                self.message = format!("{} {e}", t("The file could not be read:"));
                return;
            }
        };
        let registry = std::mem::replace(&mut self.registry, Registry::bundled());
        let secret = |provider: &str, key: &str| registry.get(provider).is_some_and(|p| p.fields.iter().any(|f| f.key == key && f.secret));
        let n = self.cfg.import_pot3(&old, &|id| registry.get(id).is_some(), &|provider, key, v| if (provider.is_empty() || secret(provider, key)) && !v.is_empty() { secrets::Dpapi.seal(v).unwrap_or_else(|| v.into()) } else { v.into() });
        self.registry = registry;
        let _ = std::fs::create_dir_all(paths::home());
        let records = p.with_file_name("history.db");
        let k = if records.exists() { History::open(&paths::home().join("history.db")).and_then(|h| h.import_pot3(&records)).unwrap_or(0) } else { 0 };
        self.drafts.clear();
        self.port = self.cfg.api.port.to_string();
        self.history_loaded = None;
        self.touch();
        self.message = format!("{} {n}{} {k}", t("Imported. Services:"), t(", history entries:"));
    }
}
