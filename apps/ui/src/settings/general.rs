//! The first page: shortcuts, the popup and how everything looks.
use super::*;
use ocrd_core::hotkey::Hotkey;
use ocrd_win::keys;

impl Settings {
    pub(super) fn general(&mut self, ui: &mut Ui, f: &mut Flow) {
        f.group(ui, t("Shortcuts"));
        let names = [t("Translate the selection"), t("Type to translate"), t("Translate a part of the screen"), t("Copy text from the screen")];
        for (i, name) in names.into_iter().enumerate() {
            self.hotkey(ui, f, i, name);
        }
        f.group(ui, t("Languages"));
        self.language(ui, f, 0, t("Translate into"), "", None, |c| &mut c.first);
        self.language(ui, f, 1, t("Second language"), t("Used when the text already is in the first one"), None, |c| &mut c.second);
        self.language(ui, f, 2, t("Language of the text"), "", Some(t("Detect language")), |c| &mut c.source);

        f.group(ui, t("Popup"));
        self.choice(ui, f, 3, t("Position"), "", &[("mouse", t("Next to the pointer")), ("center", t("Centre of the screen")), ("last", t("Where it was last"))], |c| &mut c.popup.position);
        let about = if self.cfg.popup.grow == "fixed" { t("Longer content scrolls or is unfolded with a click. Pull at the lower edge to change the height.") } else { t("Becomes as tall as its content, up to the whole screen") };
        self.choice(ui, f, 12, t("Height"), about, &[("content", t("Fits the content")), ("fixed", t("Fixed"))], |c| &mut c.popup.grow);
        self.switch(ui, f, 0, t("Close when clicking elsewhere"), t("The pin in the popup overrides this"), |c| &mut c.popup.close_on_blur);
        self.choice(ui, f, 4, t("Copy automatically"), "", &[("off", t("Off")), ("source", t("The original")), ("target", t("The translation")), ("both", t("The original, then the translation"))], |c| &mut c.auto_copy);
        self.switch(ui, f, 1, t("Join broken lines"), t("Removes the line breaks that PDF files put inside sentences"), |c| &mut c.unwrap_lines);
        self.switch(ui, f, 10, t("Stay ready after closing"), t("For two minutes. The next translation then starts up to a second earlier, because the servers are already known."), |c| &mut c.popup.ready);
        self.switch(ui, f, 2, t("Watch the clipboard"), t("Translates everything you copy"), |c| &mut c.clipboard_watch);

        self.switch(ui, f, 6, t("Translate while typing"), t("Sends a request at every pause"), |c| &mut c.popup.live);
        self.switch(ui, f, 7, t("Add new text to an open popup"), t("Collects several selections; pin the popup for this"), |c| &mut c.popup.append);

        f.group(ui, t("Appearance and start"));
        self.text_size(ui, f);
        self.switch(ui, f, 8, t("Show the original"), t("Above its translations"), |c| &mut c.popup.source);
        self.choice(ui, f, 5, t("Theme"), "", &[("system", t("Same as Windows")), ("light", t("Light")), ("dark", t("Dark"))], |c| &mut c.theme);
        self.choice(ui, f, 11, t("Colour"), "", &[("pot", t("ocrd blue")), ("system", t("Same as Windows"))], |c| &mut c.accent);
        if let Some(r) = self.row(ui, f, t("Animations"), t("Also off when Windows shows none"), 50.0) {
            let (a, mut on) = (right(r, Ui::TOGGLE.0, Ui::TOGGLE.1), self.cfg.motion);
            if ui.toggle(id(310, 9), a.x, a.y, &mut on) {
                self.set(ui.m, |c| c.motion = on);
            }
        }
        self.choice(ui, f, 6, t("Interface language"), "", &[("auto", t("Same as Windows")), ("zh_cn", "简体中文"), ("en", "English")], |c| &mut c.language);
        self.choice(ui, f, 9, t("A click on the tray icon"), "", &[("input", t("Type to translate")), ("capture_translate", t("Translate a screen region")), ("capture_text", t("Copy text from the screen")), ("settings", t("Open the settings")), ("none", t("Does nothing"))], |c| &mut c.tray_click);
        self.switch(ui, f, 3, t("Start with Windows"), "", |c| &mut c.autostart);
    }
    fn hotkey_at(&mut self, i: usize) -> &mut String {
        let h = &mut self.cfg.hotkeys;
        [&mut h.selection, &mut h.input, &mut h.capture_translate, &mut h.capture_text].into_iter().nth(i).expect("four shortcuts")
    }

    fn hotkey(&mut self, ui: &mut Ui, f: &mut Flow, i: usize, title: &str) {
        let taken = self.conflicts >> i & 1 == 1 && self.recording.is_none();
        let Some(r) = self.row(ui, f, title, if taken { t("Another program already uses this shortcut") } else { "" }, 230.0) else { return };
        let on = self.recording == Some(i);
        let value = self.hotkey_at(i).clone();
        // The shortcut as the keys to press.
        let keys: Vec<&str> = value.split('+').filter(|k| !k.is_empty()).collect();
        let f12 = Font::new(12.5).bold();
        let caps: Vec<f32> = keys.iter().map(|k| (ui.g.text(k, f12, 120.0).w + 18.0).max(30.0)).collect();
        let wide = if on || keys.is_empty() { 200.0 } else { caps.iter().sum::<f32>() + 5.0 * (caps.len() - 1) as f32 + 12.0 };
        let a = right(r, wide, 36.0);
        let p = ui.control(id(313, i), a, ROUND);
        let lit = ui.ease(id(313, i), 2, if on { 1.0 } else { 0.0 }, 160.0);
        let warm = ui.ease(id(313, i), 1, if p.hover { 1.0 } else { 0.0 }, 110.0);
        ui.c.fill(a, ROUND, mix(alpha(ui.t.hover, warm), ui.t.marker, lit));
        if on {
            let held = Hotkey { ctrl: keys::is_down(VK_CONTROL), alt: keys::is_down(VK_MENU), shift: keys::is_down(VK_SHIFT), meta: keys::is_down(VK_LWIN) || keys::is_down(VK_RWIN), key: String::new() }.to_string();
            ui.label_center(if held.is_empty() { t("Press the new shortcut") } else { &held }, a, BODY, ui.t.text);
        } else if keys.is_empty() {
            ui.label_center(t("Not set, click to choose"), a, BODY, ui.t.soft);
        } else {
            let mut x = a.x + 6.0;
            for (k, w) in keys.iter().zip(caps) {
                let c = rect(x, a.y + 4.0, w, 28.0);
                ui.c.fill(c, 6.0, if taken { ui.t.danger } else { ui.t.field_edge });
                ui.c.fill(rect(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 4.0), 5.0, if ui.t.dark { ui.t.menu } else { 0xFFFFFFFF });
                ui.label_center(k, rect(c.x, c.y - 1.0, c.w, c.h - 2.0), f12, ui.t.text);
                x += w + 5.0;
            }
        }
        if on {
            self.record(ui, i);
        } else if p.clicked {
            self.recording = Some(i);
            // Free the current shortcuts so that they can be pressed here.
            process::tell_daemon(process::WM_SUSPEND, 1);
            ui.m.again = true;
        }
        ui.m.recording = self.recording.is_some();
    }

    fn record(&mut self, ui: &mut Ui, i: usize) {
        let mut done = ui.i.pressed;
        for (vk, ctrl, shift) in std::mem::take(&mut ui.i.keys) {
            let mut h = Hotkey { ctrl, shift, alt: ui.i.alt, meta: ui.i.meta, key: String::new() };
            let plain = !(h.ctrl || h.shift || h.alt || h.meta);
            match VIRTUAL_KEY(vk) {
                VK_CONTROL | VK_SHIFT | VK_MENU | VK_LWIN | VK_RWIN => continue,
                VK_ESCAPE if plain => done = true,
                VK_BACK | VK_DELETE if plain => {
                    self.hotkey_at(i).clear();
                    done = true;
                }
                _ => {
                    h.key = keys::name(vk).unwrap_or_default();
                    if let Some(h) = Hotkey::parse(&h.to_string()) {
                        let s = h.to_string();
                        // One shortcut can only do one thing; the newest assignment wins.
                        for k in 0..4 {
                            if *self.hotkey_at(k) == s {
                                self.hotkey_at(k).clear();
                            }
                        }
                        *self.hotkey_at(i) = s;
                        done = true;
                    }
                }
            }
        }
        ui.i.typed.clear();
        if done {
            self.recording = None;
            self.dirty = Some(Instant::now());
            process::tell_daemon(process::WM_SUSPEND, 0);
            self.save();
            ui.m.again = true;
        }
        ui.m.wake_in(100);
    }

    fn text_size(&mut self, ui: &mut Ui, f: &mut Flow) {
        let sizes = [(13, t("Small")), (15, t("Normal")), (17, t("Large")), (20, t("Very large"))];
        let names = sizes.map(|s| s.1);
        let mut at = sizes.iter().position(|s| s.0 >= self.cfg.popup.text).unwrap_or(sizes.len() - 1);
        let wide = ui.segments_width(&names);
        let Some(r) = self.row(ui, f, t("Text size in the popup"), "", wide) else { return };
        if ui.segments(id(311, 10), right(r, wide, 34.0), &names, &mut at) {
            self.cfg.popup.text = sizes[at].0;
            self.touch();
        }
    }
}
