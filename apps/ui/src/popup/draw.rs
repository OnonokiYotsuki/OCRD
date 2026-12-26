//! What the popup looks like: the languages on top, the source text, and one card per service.
use super::*;
use crate::edit::{self, Options};
use crate::jobs::explain;
use crate::menu::Request;
use ocrd_core::provider::Fail;
use ocrd_core::session::State;

impl Popup {
    fn language_menu(&self, ui: &mut Ui, tag: u32, anchor: Rect, auto: &str, current: &str) {
        let items = std::iter::once(auto.to_string()).chain(lang::LANGS.iter().map(|l| lang::name(l.code, i18n::current()).to_string())).collect();
        let selected = lang::LANGS.iter().position(|l| l.code == current).map_or(0, |i| i + 1);
        ui.m.ops.push(Op::Menu(Request { tag, anchor, items, selected, width: 210.0 }));
    }

    /// Text button with a chevron. Returns its width, and its rectangle when clicked.
    fn chooser(&self, ui: &mut Ui, id: Id, x: f32, y: f32, max: f32, s: &str) -> (f32, Option<Rect>) {
        let f = Font::new(13.0).bold();
        let w = (ui.g.text(s, f, 400.0).w + 32.0).min(max);
        let r = rect(x, y, w, 26.0);
        let p = ui.control(id, r, 6.0);
        let warm = ui.ease(id, 1, if p.hover { 1.0 } else { 0.0 }, 110.0);
        ui.c.fill(r, 6.0, alpha(if p.held { ui.t.press } else { ui.t.hover }, warm));
        ui.label_mid(s, rect(x + 9.0, y, w - 28.0, 26.0), f, ui.t.text);
        ui.chevron(rect(x + w - 20.0, y, 13.0, 26.0), 8.0, 0.0, ui.t.faint);
        (w, p.clicked.then_some(r))
    }

    pub(super) fn header(&mut self, ui: &mut Ui) {
        let ui_lang = i18n::current();
        let w = ui.size.0;
        let mut x = w - M + 4.0;
        let mut tool = |ui: &mut Ui, i: usize, glyph: &str, tip: &str, on: bool| {
            x -= 30.0;
            ui.icon_toggle(id(10, i), rect(x, 9.0, 30.0, 30.0), glyph, tip, on)
        };
        if tool(ui, 0, "\u{E711}", t("Close (Esc)"), false) {
            ui.m.ops.push(Op::Close);
        }
        if tool(ui, 1, "\u{E713}", t("Settings"), false) {
            let _ = process::launch(&Command::Settings);
        }
        if tool(ui, 2, if self.pinned { "\u{E77A}" } else { "\u{E718}" }, if self.pinned { t("Unpin") } else { t("Keep open") }, self.pinned) {
            self.pinned = !self.pinned;
            let grab = !self.pinned && !self.focused;
            ui.m.ops.push(Op::Run(Box::new(move |h| grab_escape(h, grab))));
        }
        let room = x - M - 6.0;
        const TOP: f32 = 11.0;
        // Both languages and the way between them are one control.
        let wide = ui.extent(id(14, 0));
        if wide > 0.0 {
            let wide = ui.ease(id(14, 0), 0, wide, 160.0);
            ui.c.fill(rect(M, TOP - 2.0, wide, 30.0), 8.0, ui.t.hover);
        }
        let end;
        if let Some(c) = self.capture.as_ref().filter(|c| c.show_text) {
            let engines = self.recognizers();
            let name = |s: &Service| if s.name.is_empty() { self.registry.get(&s.provider).map(|p| ocrd_core::registry::localized(&p.name, ui_lang)).unwrap_or_default() } else { s.name.clone() };
            let (a, hit) = self.chooser(ui, id(11, 0), M + 2.0, TOP, room * 0.55, &engines.get(c.engine).map(name).unwrap_or_default());
            if let Some(anchor) = hit {
                ui.m.ops.push(Op::Menu(Request { tag: MENU_ENGINE, anchor, items: engines.iter().map(name).collect(), selected: c.engine, width: 230.0 }));
            }
            let label = if c.lang == "auto" { t("Detect language") } else { lang::name(&c.lang, ui_lang) };
            let (b, hit) = self.chooser(ui, id(11, 1), M + 2.0 + a, TOP, room * 0.45, label);
            if let Some(anchor) = hit {
                self.language_menu(ui, MENU_OCR_LANG, anchor, t("Detect language"), &c.lang);
            }
            end = a + b;
        } else {
            let s = &self.session;
            let found = lang::name(&s.detected, ui_lang);
            let mut from = if s.source != "auto" { lang::name(&s.source, ui_lang).to_string() } else if found.is_empty() { t("Detect language").into() } else { format!("{found} ({})", t("auto")) };
            let to = if s.target != "auto" && !s.resolved.is_empty() || s.target == "auto" && !s.resolved.is_empty() { lang::name(&s.resolved, ui_lang).to_string() } else if s.target == "auto" { t("Automatic").into() } else { lang::name(&s.target, ui_lang).to_string() };
            let (source, target) = (s.source.clone(), s.target.clone());
            let wide = |s: &str| ui.g.text(s, Font::new(13.0).bold(), 400.0).w + 32.0;
            let (room, second) = (room - 34.0, wide(&to));
            if wide(&from) + second > room && s.source == "auto" && !found.is_empty() {
                from = found.into();
            }
            // Each may take what the other one leaves.
            let first = wide(&from).min((room - second).max(room / 2.0));
            let second = second.min(room - first);
            let (a, hit) = self.chooser(ui, id(12, 0), M + 2.0, TOP, first, &from);
            if let Some(r) = hit {
                self.language_menu(ui, MENU_FROM, r, t("Detect language"), &source);
            }
            let x = M + 2.0 + a;
            // The arrows turn over when the languages change places.
            let swap = rect(x, TOP, 28.0, 26.0);
            let p = ui.control(id(12, 1), swap, 6.0);
            let turn = ui.ease(id(12, 1), 3, self.swaps as f32 * 180.0, 260.0);
            let warm = ui.ease(id(12, 1), 1, if p.hover { 1.0 } else { 0.0 }, 110.0);
            ui.c.turned((swap.x + 14.0, swap.y + 13.0), turn, || ui.icon("\u{E8AB}", swap, 13.0, mix(ui.t.soft, ui.t.accent, warm)));
            if p.hover {
                ui.tip(swap, t("Swap languages"));
            }
            if p.clicked {
                self.swaps += 1;
                if let Some(text) = self.session.swap() {
                    self.input = text;
                }
                self.start();
            }
            let (b, hit) = self.chooser(ui, id(12, 2), x + 28.0, TOP, second, &to);
            if let Some(r) = hit {
                self.language_menu(ui, MENU_TO, r, t("Automatic"), &target);
            }
            end = a + 28.0 + b;
        }
        ui.set_extent(id(14, 0), end + 4.0);
    }

    fn flashing(&self, ui: &mut Ui, id: Id) -> bool {
        let on = self.flash.is_some_and(|(i, at)| i == id && at.elapsed() < Duration::from_millis(1200));
        if on {
            ui.m.wake_in(200);
        }
        on
    }

    fn copy_button(&mut self, ui: &mut Ui, id: Id, r: Rect, s: &str) {
        let done = self.flashing(ui, id);
        if ui.icon_toggle(id, r, if done { "\u{E73E}" } else { "\u{E8C8}" }, if done { t("Copied") } else { t("Copy") }, done) {
            self.copy(id, s);
        }
    }

    pub(super) fn source(&mut self, ui: &mut Ui, y: f32) -> f32 {
        let w = ui.size.0 - 2.0 * M;
        let recognizing = self.text_mode();
        let hint = if self.reading || self.capture.as_ref().is_some_and(|c| c.busy) { "" } else { t("Type or paste text, then press Enter") };
        let size = self.cfg.popup.text as f32;
        let o = Options { font: Font::new(size - 1.0).airy().locale(lang::tag(if self.session.detected.is_empty() { "zh_cn" } else { &self.session.detected })), color: ui.t.text, readonly: false, multiline: true, password: false, submit: !recognizing, hint };
        let line = (size * 1.5).floor();
        let inner = w - 24.0;
        // A long original leaves the room to its translations until asked for.
        let max = line * if self.cfg.popup.grow == "fixed" && !self.typing { 3.0 } else { 6.0 };
        let full = ui.edit_height(SOURCE, &self.input, inner, &o);
        let long = !recognizing && full > max + 1.0;
        let text_h = if recognizing || self.whole { full } else { full.min(max) }.max(line * if recognizing { 3.0 } else { 1.0 });
        let text_h = ui.ease(id(15, 0), 0, text_h, 150.0).round();
        let r = rect(M, y, w, text_h + 50.0);
        let lit = if ui.has_focus(SOURCE) { 1.0 } else { 0.0 };
        let lit = ui.ease(id(15, 0), 1, lit, 140.0);
        ui.c.fill(r, 10.0, ui.t.card);
        ui.c.border(r, 10.0, mix(ui.t.field_edge, ui.t.accent, lit), 1.0 + lit * 0.5);
        let mut input = std::mem::take(&mut self.input);
        let out = ui.edit(SOURCE, rect(M + 12.0, y + 10.0, inner, text_h), &mut input, &o);
        self.input = input;
        ui.m.again |= out.changed;
        if out.changed && self.cfg.popup.live && !recognizing {
            self.typed = Some(Instant::now());
        }
        const PAUSE: u64 = 450;
        if let Some(at) = self.typed {
            match PAUSE.checked_sub(at.elapsed().as_millis() as u64) {
                Some(left) if left > 0 => ui.m.wake_in(left as u32),
                _ => self.start(),
            }
        }
        if self.reading || self.capture.as_ref().is_some_and(|c| c.busy && !c.flowing) {
            ui.busy(M + 12.0, y + 10.0 + line / 2.0, inner * 0.62);
        }
        let by = y + text_h + 17.0;
        let mut x = M + 5.0;
        let mut next = || {
            x += 28.0;
            rect(x - 28.0, by, 28.0, 26.0)
        };
        let has_text = !self.input.trim().is_empty();
        if has_text {
            let s = self.input.clone();
            self.copy_button(ui, id(13, 0), next(), &s);
            if ui.icon_button(id(13, 1), next(), "\u{E767}", t("Read aloud")) {
                self.speak(&s, if self.session.detected.is_empty() { lang::detect(&s) } else { &self.session.detected });
            }
            if s.contains('\n') && ui.icon_button(id(13, 2), next(), "\u{E751}", t("Join broken lines")) {
                self.input = text::join_lines(&s);
                if !recognizing {
                    self.start();
                }
            }
            if ui.icon_button(id(13, 3), next(), "\u{E894}", t("Clear")) {
                self.compose(ui.m);
            }
        }
        let mut end = M + w - 7.0;
        if long {
            end -= 28.0;
            let turn = ui.ease(id(13, 5), 3, if self.whole { 1.0 } else { 0.0 }, 180.0);
            let r = rect(end, by, 28.0, 26.0);
            let p = ui.control(id(13, 5), r, ROUND);
            let warm = ui.ease(id(13, 5), 1, if p.hover { 1.0 } else { 0.0 }, 110.0);
            ui.c.fill(r, ROUND, alpha(ui.t.hover, warm));
            ui.chevron(r, 10.0, turn, mix(ui.t.soft, ui.t.text, warm));
            if p.hover {
                ui.tip(r, if self.whole { t("Show less") } else { t("Show the whole original") });
            }
            self.whole ^= p.clicked;
            end -= 6.0;
        }
        let dirty = self.input.trim() != self.session.text;
        if recognizing || dirty && has_text {
            let label = t("Translate");
            let bw = ui.button_width(label);
            if ui.button(id(13, 4), rect(end - bw, by - 2.0, bw, 29.0), label, true) || out.submitted {
                self.capture = None;
                self.start();
            }
        }
        r.bottom()
    }

    /// Draws one service and returns the space it took.
    pub(super) fn card(&mut self, ui: &mut Ui, i: usize, y: f32) -> f32 {
        let w = ui.size.0 - 2.0 * M;
        let c = &self.session.cards[i];
        let (state, open, body) = (c.state.clone(), c.open, c.text.clone());
        let font = Font::new(self.cfg.popup.text as f32).airy().locale(lang::tag(if c.provider.words_only { "zh_cn" } else { &self.session.resolved }));
        let message = match &state {
            State::Failed(Fail::Setup(k)) if k == "model" => t("No model chosen").into(),
            State::Failed(Fail::Setup(_)) => t("Needs a key").into(),
            State::Failed(Fail::NotFound) => t("No entry").into(),
            State::Failed(Fail::Unsupported) => t("Not for these languages").into(),
            State::Failed(f) => explain(f),
            _ => String::new(),
        };
        // Nothing to read here: one line is enough to say why.
        let quiet = matches!(state, State::Failed(Fail::Setup(_) | Fail::NotFound | Fail::Unsupported));
        let inner = w - 24.0;
        let copy = id(20, i);
        // Heights first, so the card can be painted behind its content.
        let shown = c.open || ui.extent(id(28, i)) > 0.0;
        let body_h = match &state {
            _ if !shown || quiet => 0.0,
            State::Done | State::Streaming => ui.edit_height(id(21, i), &body, inner, &Options { readonly: true, multiline: true, ..edit::field(font, 0) }) + 12.0,
            State::Loading => 32.0,
            State::Failed(_) => ui.g.text(&message, SMALL.airy(), inner).h + 50.0,
            State::Idle => 0.0,
        };
        // The card takes on its new height gradually; its content is cut off at the edge meanwhile.
        const HEAD: f32 = 38.0;
        let body_h = ui.ease(id(28, i), 0, if open { body_h } else { 0.0 }, 180.0).round();
        ui.m.extents_put(id(28, i), body_h);
        let r = rect(M, y, w, HEAD + body_h);
        ui.c.fill(r, 10.0, ui.t.card);
        let over = ui.hovering(r);
        let near = ui.ease(id(28, i), 1, if over { 1.0 } else { 0.0 }, 130.0);

        let mut x = M + w - 5.0;
        // Only copying is always in sight; the rest shows up when the pointer is on the card.
        let mut tool = |ui: &mut Ui, id: Id, glyph: &str, tip: &str, on: bool, always: bool| {
            x -= 28.0;
            let there = if always || on || ui.has_focus(id) { 1.0 } else { near };
            let before = ui.c.fade(there);
            let hit = ui.icon_toggle(id, rect(x, y + 5.0, 28.0, 28.0), glyph, tip, on);
            ui.c.unfade(before);
            hit
        };
        if state == State::Done {
            let done = self.flashing(ui, copy);
            if tool(ui, copy, if done { "\u{E73E}" } else { "\u{E8C8}" }, if done { t("Copied") } else { t("Copy") }, done, true) {
                self.copy(copy, &body);
            }
            let dictionary = self.session.cards[i].provider.words_only;
            if tool(ui, id(25, i), "\u{E767}", t("Read aloud"), false, false) {
                if dictionary { self.speak(&self.session.text, &self.session.detected) } else { self.speak(&body, &self.session.resolved) }
            }
            if self.cfg.collectors.iter().any(|s| s.enabled) {
                let saved = matches!(self.collected.get(&i), Some(Ok(())));
                if tool(ui, id(24, i), if saved { "\u{E735}" } else { "\u{E734}" }, t("Add to vocabulary"), saved, false) && !saved {
                    self.collect(i);
                }
            }
            if self.origin.is_some() && !dictionary && tool(ui, id(23, i), "\u{E8AC}", t("Replace the selected text"), false, false) {
                self.replace(body.clone(), ui.m);
            }
        }
        let c = &self.session.cards[i];
        ui.badge(M + 12.0, y + 9.0, 20.0, &c.provider.glyph, c.provider.color);
        let title = c.title(i18n::current());
        let f = Font::new(13.0).bold();
        let tw = ui.g.text(&title, f, x - M - 66.0).w;
        ui.label_mid(&title, rect(M + 40.0, y, x - M - 66.0, HEAD), f, ui.t.soft);
        if quiet {
            let before = ui.c.fade(ui.since(id(29, i), 3, 180.0, false));
            let setup = matches!(state, State::Failed(Fail::Setup(_)));
            let mut right = M + w - 12.0;
            if setup {
                let s = t("Set it up");
                let bw = ui.g.text(s, TEXT, 200.0).w + 20.0;
                right -= bw;
                if ui.link(id(26, i), rect(right + 8.0, y + 5.0, bw, 28.0), s) {
                    let _ = process::launch(&Command::Configure { service: self.session.cards[i].service.id.clone() });
                }
            }
            let left = M + 52.0 + tw;
            let said = ui.g.text(&message, SMALL, (right - left).max(1.0));
            if right - left > 40.0 {
                ui.c.text(&said, right - said.w, y + (HEAD - said.h) / 2.0, ui.t.faint);
            }
            ui.c.unfade(before);
            return r.h;
        }
        let unfolded = ui.ease(id(27, i), 0, if open { 1.0 } else { 0.0 }, 180.0);
        ui.chevron(rect(M + 46.0 + tw, y, 14.0, HEAD), 8.0, unfolded, ui.t.faint);

        let (tx, ty) = (M + 12.0, y + HEAD);
        if body_h > 0.0 {
            ui.c.clip(rect(M, ty, w, body_h));
            let look = match &state {
                State::Loading => 1,
                State::Done | State::Streaming => 2,
                State::Failed(_) => 3,
                State::Idle => 4,
            };
            let before = ui.c.fade(ui.since(id(29, i), look, 180.0, false));
            match &state {
                State::Done | State::Streaming => drop(ui.text(id(21, i), tx, ty, inner, &body, font, ui.t.text)),
                State::Loading => ui.busy(tx, ty + 10.0, inner * 0.62),
                State::Failed(_) => {
                    let h = ui.text(id(21, i), tx, ty, inner, &message, SMALL.airy(), ui.t.danger);
                    let label = t("Try again");
                    let bw = ui.button_width(label);
                    if ui.button(id(26, i), rect(tx, ty + h + 8.0, bw, 30.0), label, false) {
                        let fx = self.session.retry(i);
                        self.apply(fx);
                    }
                    let c = &self.session.cards[i];
                    // Most likely it failed because it may not start its program.
                    let blocked = c.provider.plugin.as_ref().is_some_and(|p| p.starts_programs() && !self.cfg.programs.contains(&p.id));
                    let label = t("Set it up");
                    if blocked && ui.link(id(19, i), rect(tx + bw + 6.0, ty + h + 8.0, ui.button_width(label), 30.0), label) {
                        let _ = process::launch(&Command::Configure { service: c.service.id.clone() });
                    }
                }
                State::Idle => {}
            }
            ui.c.unfade(before);
            ui.c.unclip();
        }
        // The title bar folds and unfolds the card.
        if ui.control(id(27, i), rect(M, y, w, HEAD), 10.0).clicked {
            let fx = self.session.toggle(i);
            self.apply(fx);
        }
        r.h
    }

    pub(super) fn preview(&mut self, ui: &mut Ui, y: f32) -> f32 {
        let w = ui.size.0 - 2.0 * M;
        let Some(c) = &mut self.capture else { return y };
        let (iw, ih) = (c.image.width as f32, c.image.height as f32);
        let k = (w / iw).min(150.0 / ih).min(1.0);
        let r = rect(M + (w - iw * k) / 2.0, y, iw * k, ih * k);
        let size = ((r.w * ui.c.scale).round() as i32, (r.h * ui.c.scale).round() as i32);
        let p = match &c.preview {
            Some(p) if (p.w, p.h) == size => p.clone(),
            _ => Picture::new(&c.image, size.0, size.1),
        };
        ui.c.picture_at(&p, r.x, r.y);
        c.preview = Some(p);
        ui.c.border(r, 3.0, ui.t.field_edge, 1.0);
        r.bottom() + 8.0
    }

    /// The end of what is shown: when there is more, it fades out and can be unfolded.
    pub(super) fn more(&mut self, ui: &mut Ui, bottom: f32, below: bool, hit: bool) {
        let v = ui.ease(id(7, 0), 6, if below { 1.0 } else { 0.0 }, 140.0);
        if v > 0.0 {
            const STEPS: usize = 8;
            for i in 0..STEPS {
                let a = (i + 1) as f32 / STEPS as f32 * 0.92 * v;
                ui.c.fill(rect(0.0, bottom - 28.0 + i as f32 * 4.0, ui.size.0, 4.0), 0.0, alpha(ui.t.base | 0xFF00_0000, a));
            }
        }
        let place = (below && ui.m.limit < ui.m.room - 8.0).then(|| {
            let w = ui.g.text(t("Show all"), SMALL, 200.0).w + 42.0;
            rect(((ui.size.0 - w) / 2.0).round(), bottom - 32.0, w, 26.0)
        });
        if let Some(r) = place {
            let warm = ui.ease(id(7, 0), 1, if ui.hovering(r) { 1.0 } else { 0.0 }, 110.0);
            ui.c.fill(r, 13.0, ui.t.menu);
            ui.c.fill(r, 13.0, alpha(ui.t.hover, warm));
            ui.c.border(r, 13.0, ui.t.field_edge, 1.0);
            let end = ui.label_mid(t("Show all"), rect(r.x + 14.0, r.y, r.w - 30.0, r.h), SMALL, ui.t.text);
            ui.chevron(rect(r.x + 18.0 + end, r.y, 12.0, r.h), 8.0, 0.0, ui.t.soft);
        }
        if self.pill != place {
            self.pill = place;
            // Its place was used at the start of the frame already.
            ui.m.again = true;
        }
        if hit {
            self.unfolded = self.cfg.popup.grow == "fixed";
            ui.m.limit = ui.m.room;
        }
    }

    /// Keeps the text cursor in sight while someone types or moves it.
    pub(super) fn follow_caret(&mut self, ui: &mut Ui, off: f32, h: f32) {
        let at = ui.m.caret.map(|c| (c.y + off, c.h));
        if at != self.caret {
            self.caret = at;
            if let Some((y, tall)) = at {
                ui.scroll_near(BODY, y - off - 48.0 - 12.0, y - off - 48.0 + tall + 12.0, h);
            }
        }
    }
}
