//! Proxy, local interface, and backups to a file or a server.
use super::*;
use ocrd_core::plugin;
use ocrd_win::secrets;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::core::PWSTR;

/// Tells how a backup went.
pub(super) fn saved(r: Result<Vec<String>, String>, to: &str) -> String {
    match r {
        Ok(skipped) if skipped.is_empty() => format!("{} {to}", t("Backed up:")),
        Ok(skipped) => format!("{} {to}  ({} {})", t("Backed up:"), t("too large, left out:"), skipped.join(", ")),
        Err(e) => format!("{} {e}", t("The backup failed:")),
    }
}

impl Settings {
    pub(super) fn network(&mut self, ui: &mut Ui, f: &mut Flow) {
        f.group(ui, t("Proxy"));
        self.choice(ui, f, 8, t("Connection"), "", &[("system", t("Same as Windows")), ("none", t("Direct")), ("custom", t("Own proxy"))], |c| &mut c.proxy.mode);
        if self.cfg.proxy.mode == "custom" {
            let mut p = self.cfg.proxy.clone();
            self.entry(ui, f, 0, t("Address"), t("HTTP proxy, as host:port"), "127.0.0.1:7890", false, &mut p.address);
            self.entry(ui, f, 1, t("User name"), "", t("Optional"), false, &mut p.user);
            let mut v = self.drafts.entry(("".into(), "proxy".into())).or_insert_with(|| secrets::reveal(&p.password)).clone();
            if self.entry(ui, f, 2, t("Password"), "", t("Optional"), true, &mut v) {
                p.password = if v.is_empty() { String::new() } else { secrets::Dpapi.seal(&v).unwrap_or_default() };
                self.drafts.insert(("".into(), "proxy".into()), v);
            }
            self.entry(ui, f, 3, t("Do not use it for"), t("Host names separated by semicolons"), "localhost;*.local", false, &mut p.bypass);
            if p != self.cfg.proxy {
                self.cfg.proxy = p;
                self.touch();
            }
        }
        f.group(ui, t("Interface for other programs"));
        self.switch(ui, f, 4, t("Accept requests from this computer"), t("Lets tools such as SnipDo or PopClip replacements start a translation"), |c| &mut c.api.enabled);
        if self.cfg.api.enabled {
            let mut v = self.port.clone();
            let about = if self.conflicts >> 4 & 1 == 1 { t("Another program already uses this port").into() } else { format!("POST http://127.0.0.1:{}/translate", self.cfg.api.port) };
            if self.entry(ui, f, 4, t("Port"), &about, "60828", false, &mut v) {
                if let Some(n) = v.trim().parse::<u16>().ok().filter(|n| *n >= 1024) {
                    self.cfg.api.port = n;
                    self.touch();
                }
                self.port = v;
            }
        }
    }

    pub(super) fn backup(&mut self, ui: &mut Ui, f: &mut Flow) {
        f.group(ui, t("Backup"));
        let (save, load) = (t("Back up"), t("Restore…"));
        let (wide, narrow) = (ui.button_width(load), ui.button_width(save));
        let buttons = |s: &mut Settings, ui: &mut Ui, f: &mut Flow, n: usize, title: &str, about: &str| {
            let r = s.row(ui, f, title, about, wide + narrow + 30.0)?;
            let b = right(r, wide, 32.0);
            let a = rect(b.x - narrow - 8.0, b.y, narrow, 32.0);
            Some((ui.button(id(342, n), a, save, false), ui.button(id(342, n + 1), b, load, false), b))
        };
        if let Some((save, load, _)) = buttons(self, ui, f, 0, t("In a file"), t("Settings, history and plugins. The keys in it are readable, so keep it safe.")) {
            if save {
                self.save_backup(ui);
            }
            if load {
                self.browse(ui, "ocrd-*.zip", "*.zip", |p| Msg::File(p.into()));
            }
        }
        let mut w = self.cfg.webdav.clone();
        self.entry(ui, f, 5, t("WebDAV address"), t("For backups on a server"), "https://dav.example.com/dav", false, &mut w.url);
        if !w.url.trim().is_empty() {
            self.entry(ui, f, 6, t("User name"), "", "", false, &mut w.user);
            let mut v = self.drafts.entry(("".into(), "webdav".into())).or_insert_with(|| secrets::reveal(&w.password)).clone();
            if self.entry(ui, f, 7, t("Password"), "", "", true, &mut v) {
                w.password = if v.is_empty() { String::new() } else { secrets::Dpapi.seal(&v).unwrap_or_default() };
                self.drafts.insert(("".into(), "webdav".into()), v);
            }
            if let Some((save, load, at)) = buttons(self, ui, f, 2, t("On the server"), "") {
                let (net, cfg) = (self.jobs.net.clone(), self.cfg.clone());
                if save {
                    self.message = t("Backing up…").into();
                    self.post.task(move || {
                        let name = backup::file_name();
                        let done = backup::make(&cfg).and_then(|(bytes, skipped)| backup::Dav::new(&cfg, net.get().clone(), Stop::default()).put(&name, bytes).map(|_| skipped));
                        Some(Msg::Note(saved(done, &name)))
                    });
                } else if load {
                    self.message = t("Looking for backups…").into();
                    let stop = self.stop();
                    self.post.task(move || Some(Msg::Backups(backup::Dav::new(&cfg, net.get().clone(), stop).names())));
                }
                if let Some(names) = self.backups.take() {
                    self.menu(ui, rect(at.right() - 260.0, at.y, 260.0, at.h), names.clone(), usize::MAX, move |s, i| {
                        let (net, cfg, name, stop) = (s.jobs.net.clone(), s.cfg.clone(), names[i].clone(), s.stop());
                        s.post.task(move || {
                            let bytes = backup::Dav::new(&cfg, net.get().clone(), stop).get(&name);
                            Some(Msg::Restored(bytes.and_then(|b| backup::restore(&plugin::Package::open(&b)?)).map(Box::new)))
                        });
                    });
                }
            }
        }
        if w != self.cfg.webdav {
            self.cfg.webdav = w;
            self.touch();
        }
    }

    fn save_backup(&mut self, ui: &mut Ui) {
        let (post, cfg) = (self.post.clone(), self.cfg.clone());
        ui.m.ops.push(Op::Run(Box::new(move |h| {
            let filter: Vec<u16> = "*.zip\0*.zip\0\0".encode_utf16().collect();
            let mut path = [0u16; 1024];
            path.iter_mut().zip(backup::file_name().encode_utf16()).for_each(|(a, b)| *a = b);
            let mut o = OPENFILENAMEW { lStructSize: size_of::<OPENFILENAMEW>() as u32, hwndOwner: h, lpstrFilter: windows::core::PCWSTR(filter.as_ptr()), lpstrFile: PWSTR(path.as_mut_ptr()), nMaxFile: 1024, lpstrDefExt: windows::core::w!("zip"), Flags: OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR | OFN_EXPLORER, ..Default::default() };
            if unsafe { GetSaveFileNameW(&mut o) }.as_bool() {
                let path = ocrd_win::from_wide(&path);
                post.task(move || Some(Msg::Note(saved(backup::make(&cfg).and_then(|(bytes, skipped)| std::fs::write(&path, bytes).map(|_| skipped).map_err(|e| e.to_string())), &path))));
            }
        })));
    }

    pub(super) fn restored(&mut self, r: Result<Box<Config>, String>) {
        match r {
            Ok(c) => {
                self.cfg = *c;
                self.registry = paths::load_registry();
                self.drafts.clear();
                self.port = self.cfg.api.port.to_string();
                self.history_loaded = None;
                i18n::set(&self.cfg.language, &process::system_language());
                self.touch();
                self.message = t("Everything is back.").into();
            }
            Err(e) => self.message = format!("{} {e}", t("The backup could not be used:")),
        }
    }

    /// For something that is of no use without this window.
    fn stop(&mut self) -> Stop {
        self.sent_next += 1;
        self.jobs.net.begin(self.sent_next)
    }
}
