//! The rows every page is made of: switches, choices, fields and buttons.
use super::*;
use crate::menu::Request;
use ocrd_core::lang;

/// Where the next row goes. Rows of a group share one surface, separated by hairlines.
pub(super) struct Flow {
    pub(super) x: f32,
    pub(super) w: f32,
    pub(super) y: f32,
    /// Caption of the current group; drawn before its first visible row.
    pub(super) section: &'static str,
    pub(super) pending: bool,
    /// The surface being filled: its identity, upper edge and number of rows.
    pub(super) surface: Option<(Id, f32, usize)>,
    pub(super) count: usize,
}

impl Flow {
    pub(super) fn group(&mut self, ui: &mut Ui, caption: &'static str) {
        self.close(ui);
        (self.section, self.pending) = (caption, true);
    }
    fn close(&mut self, ui: &mut Ui) {
        if let Some((id, top, _)) = self.surface.take() {
            ui.set_extent(id, self.y - top);
        }
    }
    /// Caption and surface, unless they are there already.
    pub(super) fn open(&mut self, ui: &mut Ui) {
        if std::mem::take(&mut self.pending) {
            if self.count > 0 {
                self.y += 24.0;
            }
            if !self.section.is_empty() {
                ui.label(self.section, self.x + 4.0, self.y, self.w, Font::new(13.0).bold(), ui.t.soft);
                self.y += 27.0;
            }
            self.count += 1;
            let id = key_of(305, self.section);
            ui.c.firm(|| ui.c.fill(rect(self.x, self.y, self.w, ui.extent(id)), 10.0, ui.t.card));
            self.surface = Some((id, self.y, 0));
        }
    }
    /// Space for one row.
    pub(super) fn take(&mut self, ui: &mut Ui, h: f32) -> Rect {
        self.open(ui);
        let r = rect(self.x, self.y, self.w, h);
        if let Some((_, _, n)) = &mut self.surface {
            if *n > 0 {
                ui.c.firm(|| ui.c.fill(rect(r.x + 16.0, r.y, r.w - 32.0, 1.0), 0.0, ui.t.line));
            }
            *n += 1;
        }
        self.y += h;
        r
    }
}

/// Where a control of the given size belongs in a row.
pub(super) fn right(r: Rect, w: f32, h: f32) -> Rect {
    rect(r.right() - 16.0 - w, r.y + (r.h - h) / 2.0, w, h)
}

impl Settings {
    /// A row with a caption on the left. Returns its rectangle, or nothing if the search hides it.
    pub(super) fn row(&self, ui: &mut Ui, f: &mut Flow, title: &str, about: &str, room: f32) -> Option<Rect> {
        if !self.wanted(&[title, about, f.section]) {
            return None;
        }
        let w = f.w - room - 48.0;
        let note = (!about.is_empty()).then(|| ui.g.text(about, SMALL.wrap(), w));
        let r = f.take(ui, note.as_ref().map_or(52.0, |n| n.h + 45.0));
        if let Some(n) = note {
            ui.label(title, r.x + 16.0, r.y + 11.0, w, BODY, ui.t.text);
            ui.c.text(&n, r.x + 16.0, r.y + 32.0, ui.t.soft);
        } else {
            ui.label_mid(title, rect(r.x + 16.0, r.y, w, r.h), BODY, ui.t.text);
        }
        Some(r)
    }

    pub(super) fn switch(&mut self, ui: &mut Ui, f: &mut Flow, key: usize, title: &str, about: &str, get: fn(&mut Config) -> &mut bool) {
        if let Some(r) = self.row(ui, f, title, about, 50.0) {
            let a = right(r, Ui::TOGGLE.0, Ui::TOGGLE.1);
            if ui.toggle(id(310, key), a.x, a.y, get(&mut self.cfg)) {
                self.touch();
            }
        }
    }

    /// A row with a button. Returns whether it was clicked.
    pub(super) fn action(&self, ui: &mut Ui, f: &mut Flow, id: Id, title: &str, about: &str, label: &str) -> bool {
        let w = ui.button_width(label);
        self.row(ui, f, title, about, w).is_some_and(|r| ui.button(id, right(r, w, 32.0), label, false))
    }
    /// Whether the button has been clicked once and waits for the second click.
    pub(super) fn sure(&self, id: Id) -> bool {
        self.confirm.is_some_and(|c| c.0 == id)
    }

    /// Takes the first or the second click. Returns whether it was the second.
    pub(super) fn confirmed(&mut self, id: Id) -> bool {
        let sure = self.sure(id);
        self.confirm = (!sure).then(|| (id, Instant::now()));
        sure
    }
    pub(super) fn menu(&mut self, ui: &mut Ui, anchor: Rect, items: Vec<String>, selected: usize, then: impl FnOnce(&mut Settings, usize) + 'static) {
        self.pick = Some(Box::new(then));
        ui.m.ops.push(Op::Menu(Request { tag: 0, anchor, items, selected, width: anchor.w.max(190.0) }));
    }

    /// Short choices are all visible; long lists open a menu.
    pub(super) fn choice(&mut self, ui: &mut Ui, f: &mut Flow, key: usize, title: &str, about: &str, items: &[(&'static str, &str)], get: fn(&mut Config) -> &mut String) {
        let names: Vec<&str> = items.iter().map(|i| i.1).collect();
        let mut at = items.iter().position(|(c, _)| *c == get(&mut self.cfg)).unwrap_or(0);
        let wide = if items.len() <= 4 { ui.segments_width(&names) } else { f32::MAX };
        if wide < f.w * 0.62 {
            if let Some(r) = self.row(ui, f, title, about, wide)
                && ui.segments(id(311, key), right(r, wide, 34.0), &names, &mut at)
            {
                self.set(ui.m, |c| *get(c) = items[at].0.into());
            }
            return;
        }
        let Some(r) = self.row(ui, f, title, about, 220.0) else { return };
        let a = right(r, 220.0, 34.0);
        if ui.select(id(311, key), a, names[at]) {
            let codes: Vec<&'static str> = items.iter().map(|i| i.0).collect();
            self.menu(ui, a, names.iter().map(|n| n.to_string()).collect(), at, move |s, i| {
                *get(&mut s.cfg) = codes[i].into();
                s.touch();
            });
        }
    }
    pub(super) fn language(&mut self, ui: &mut Ui, f: &mut Flow, key: usize, title: &str, about: &str, auto: Option<&str>, get: fn(&mut Config) -> &mut String) {
        let items: Vec<_> = auto.map(|a| ("auto", a)).into_iter().chain(lang::LANGS.iter().map(|l| (l.code, lang::name(l.code, i18n::current())))).collect();
        self.choice(ui, f, key, title, about, &items, get);
    }

    /// Row with a one-line text field. Returns true when the text changed.
    pub(super) fn entry(&mut self, ui: &mut Ui, f: &mut Flow, key: usize, title: &str, about: &str, hint: &str, password: bool, value: &mut String) -> bool {
        let Some(r) = self.row(ui, f, title, about, 260.0) else { return false };
        let o = Options { hint, password, ..edit::field(BODY, ui.t.text) };
        ui.field(id(312, key), right(r, 260.0, 34.0), value, &o).changed
    }
}
