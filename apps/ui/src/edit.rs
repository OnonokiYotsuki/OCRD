//! Text editing and selectable text on top of a DirectWrite layout.
use crate::gfx::*;
use crate::ui::*;
use ocrd_core::ports::Clipboard;
use ocrd_win::clipboard::SystemClipboard;
use std::time::Instant;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

pub struct Edit {
    /// UTF-16, because that is what the layout's positions refer to.
    text: Vec<u16>,
    synced: String,
    pub caret: usize,
    pub anchor: usize,
    goal: Option<f32>,
    undo: Vec<(Vec<u16>, usize)>,
    redo: Vec<(Vec<u16>, usize)>,
    typing: bool,
    /// Text being composed by an input method, and the caret inside it.
    pub comp: Vec<u16>,
    pub comp_caret: usize,
    moved: Instant,
    pub scroll: f32,
}
impl Default for Edit {
    fn default() -> Self {
        Edit { text: vec![], synced: String::new(), caret: 0, anchor: 0, goal: None, undo: vec![], redo: vec![], typing: false, comp: vec![], comp_caret: 0, moved: Instant::now(), scroll: 0.0 }
    }
}

#[derive(Clone, Copy)]
pub struct Options<'a> {
    pub font: Font,
    pub color: Color,
    pub readonly: bool,
    pub multiline: bool,
    pub password: bool,
    /// Enter submits; Shift+Enter inserts a line break.
    pub submit: bool,
    pub hint: &'a str,
}
#[derive(Default)]
pub struct Outcome {
    pub changed: bool,
    pub submitted: bool,
}

fn class(c: u16) -> u8 {
    match char::from_u32(c as u32) {
        Some(c) if c.is_whitespace() => 0,
        Some(c) if ocrd_core::text::is_cjk(c) => 3,
        Some(c) if c.is_alphanumeric() || c == '_' || c == '\'' => 1,
        None => 1,
        _ => 2,
    }
}

impl Edit {
    fn range(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }
    pub fn selected(&self) -> String {
        let (a, b) = self.range();
        String::from_utf16_lossy(&self.text[a..b])
    }
    pub fn select_all(&mut self) {
        (self.anchor, self.caret) = (0, self.text.len());
    }
    fn load(&mut self, v: &str) {
        self.text = v.encode_utf16().collect();
        self.synced = v.into();
        (self.caret, self.anchor, self.goal, self.scroll) = (self.text.len(), self.text.len(), None, 0.0);
        self.undo.clear();
        self.redo.clear();
        self.comp.clear();
    }
    fn word(&self, mut i: usize, forward: bool) -> usize {
        let t = &self.text;
        if forward {
            let k = t.get(i).map_or(0, |c| class(*c));
            while i < t.len() && class(t[i]) == k && k != 0 {
                i += 1;
            }
            while i < t.len() && class(t[i]) == 0 {
                i += 1;
            }
        } else {
            while i > 0 && class(t[i - 1]) == 0 {
                i -= 1;
            }
            let k = if i > 0 { class(t[i - 1]) } else { 0 };
            while i > 0 && class(t[i - 1]) == k {
                i -= 1;
            }
        }
        i
    }
    fn span(&self, i: usize) -> (usize, usize) {
        let t = &self.text;
        if t.is_empty() {
            return (0, 0);
        }
        let i = i.min(t.len() - 1);
        let k = class(t[i]);
        let a = t[..i].iter().rposition(|c| class(*c) != k).map_or(0, |p| p + 1);
        let b = t[i..].iter().position(|c| class(*c) != k).map_or(t.len(), |p| i + p);
        (a, b)
    }
    fn save(&mut self, typing: bool) {
        if !(typing && self.typing) {
            self.undo.push((self.text.clone(), self.caret));
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.typing = typing;
        self.redo.clear();
    }
    pub fn insert(&mut self, s: &[u16], typing: bool) {
        self.save(typing);
        let (a, b) = self.range();
        self.text.splice(a..b, s.iter().copied());
        self.caret = a + s.len();
        self.anchor = self.caret;
        self.goal = None;
    }
    fn erase(&mut self, to: usize) {
        if self.caret == self.anchor {
            self.anchor = to;
        }
        if self.caret != self.anchor {
            self.insert(&[], false);
        }
    }
    fn swap(&mut self, undo: bool) {
        let (from, to) = if undo { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        if let Some((t, c)) = from.pop() {
            to.push((std::mem::replace(&mut self.text, t), self.caret));
            (self.caret, self.anchor, self.typing) = (c, c, false);
        }
    }
    fn go(&mut self, to: usize, extend: bool) {
        self.caret = to.min(self.text.len());
        if !extend {
            self.anchor = self.caret;
        }
        self.typing = false;
    }

    fn key(&mut self, vk: VIRTUAL_KEY, ctrl: bool, shift: bool, t: &Text, o: &Options) -> bool {
        let edit = !o.readonly;
        let (a, b) = self.range();
        let keep = matches!(vk, VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT);
        if !keep {
            self.goal = None;
        }
        match vk {
            VK_LEFT | VK_RIGHT => {
                let f = vk == VK_RIGHT;
                let to = if ctrl { self.word(self.caret, f) } else if a != b && !shift { if f { b } else { a } } else { t.step(self.caret, f) };
                self.go(to, shift);
            }
            VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT => {
                let r = t.caret(self.caret);
                let x = *self.goal.get_or_insert(r.x);
                let lines = if matches!(vk, VK_PRIOR | VK_NEXT) { 8.0 } else { 1.0 };
                let y = r.y + r.h / 2.0 + r.h * if matches!(vk, VK_UP | VK_PRIOR) { -lines } else { lines };
                let to = if y < 0.0 { 0 } else if y > t.h { self.text.len() } else { t.index_at(x, y) };
                self.go(to, shift);
            }
            VK_HOME | VK_END => {
                let r = t.caret(self.caret);
                let end = vk == VK_END;
                let to = if ctrl { if end { self.text.len() } else { 0 } } else { t.index_at(if end { 1.0e6 } else { -1.0 }, r.y + r.h / 2.0) };
                self.go(to, shift);
            }
            VK_A if ctrl => self.select_all(),
            VK_C | VK_INSERT if ctrl => {
                if a != b && !o.password {
                    SystemClipboard.set_text(&self.selected());
                }
            }
            VK_X if ctrl && edit => {
                if a != b && !o.password && SystemClipboard.set_text(&self.selected()) {
                    self.insert(&[], false);
                }
            }
            VK_V if ctrl && edit => {
                if let Some(s) = SystemClipboard.text() {
                    let s = s.replace("\r\n", "\n").replace('\r', "\n");
                    let s = if o.multiline { s } else { s.trim().replace('\n', " ") };
                    self.insert(&s.encode_utf16().collect::<Vec<_>>(), false);
                }
            }
            VK_Z if ctrl && edit => self.swap(!shift),
            VK_Y if ctrl && edit => self.swap(false),
            VK_BACK if edit => {
                let to = if ctrl { self.word(self.caret, false) } else { t.step(self.caret, false) };
                self.erase(to);
            }
            VK_DELETE if edit => {
                let to = if ctrl { self.word(self.caret, true) } else { t.step(self.caret, true) };
                self.erase(to);
            }
            VK_RETURN if edit && o.multiline => self.insert(&[10], false),
            _ => return false,
        }
        true
    }
}

impl Ui<'_> {
    /// Height the text needs at the given width, including text still being composed.
    pub fn edit_height(&mut self, id: Id, value: &str, w: f32, o: &Options) -> f32 {
        let e = self.m.edits.entry(id).or_default();
        if e.synced != value {
            e.load(value);
        }
        let shown = shown(e, o);
        self.g.text16(&shown, o.font, w).h
    }

    /// Text field without decoration. Scrolls inside `r` when the text is taller or wider.
    pub fn edit(&mut self, id: Id, r: Rect, value: &mut String, o: &Options) -> Outcome {
        let mut out = Outcome::default();
        let mut e = self.m.edits.remove(&id).unwrap_or_default();
        if e.synced != *value {
            e.load(value);
        }
        let resp = self.sense(id, rect(r.x - 4.0, r.y - 2.0, r.w + 8.0, r.h + 4.0), Zone::Text);
        if !o.readonly {
            self.focusable(id);
        }
        let width = if o.font.wrap { r.w } else { 1.0e5 };
        let before = (e.caret, e.anchor);
        let mut t = self.g.text16(&shown(&e, o), o.font, width);
        let shift_x = if o.font.wrap { 0.0 } else { e.scroll };
        let shift_y = if o.font.wrap { e.scroll } else { 0.0 };
        let local = (self.i.mouse.0 - r.x + shift_x, self.i.mouse.1 - r.y + shift_y);
        if self.i.pressed && resp.hover {
            self.m.focus = id;
            let at = t.index_at(local.0, local.1).min(e.text.len());
            match self.i.clicks {
                2 => (e.anchor, e.caret) = e.span(at),
                3.. => {
                    let line = |c: &u16| *c == 10;
                    e.anchor = e.text[..at].iter().rposition(line).map_or(0, |p| p + 1);
                    e.caret = e.text[at..].iter().position(line).map_or(e.text.len(), |p| at + p);
                }
                _ => e.go(at, self.i.shift),
            }
            e.goal = None;
        } else if resp.held && self.i.clicks < 2 && !self.i.released {
            let at = t.index_at(local.0, local.1).min(e.text.len());
            if at != e.caret && (at != e.anchor || e.caret != e.anchor) {
                e.caret = at;
            }
        }
        let focus = self.m.focus == id && self.i.focused;
        let text_before = e.text.len();
        let mut edited = false;
        if focus {
            for (vk, ctrl, shift) in std::mem::take(&mut self.i.keys) {
                if vk == VK_RETURN.0 && !o.readonly && (!o.multiline || o.submit && !shift) {
                    out.submitted = true;
                    continue;
                }
                if vk == VK_TAB.0 || vk == VK_ESCAPE.0 || !e.key(VIRTUAL_KEY(vk), ctrl, shift, &t, o) {
                    self.i.keys.push((vk, ctrl, shift));
                    continue;
                }
                edited = true;
                t = self.g.text16(&shown(&e, o), o.font, width);
            }
            if !o.readonly && !self.i.typed.is_empty() {
                let s: Vec<u16> = std::mem::take(&mut self.i.typed).encode_utf16().collect();
                e.insert(&s, true);
                edited = true;
                t = self.g.text16(&shown(&e, o), o.font, width);
            }
        }
        if edited || before != (e.caret, e.anchor) || text_before != e.text.len() {
            e.moved = Instant::now();
        }
        if edited {
            let now = String::from_utf16_lossy(&e.text);
            if now != *value {
                *value = now.clone();
                out.changed = true;
            }
            e.synced = now;
        }
        // Keep the caret visible; otherwise obey the wheel.
        let caret = t.caret(e.caret + e.comp_caret.min(e.comp.len()));
        let (at, len, view) = if o.font.wrap { (caret.y, t.h, r.h) } else { (caret.x, t.w + 2.0, r.w) };
        let max = (len - view).max(0.0);
        let size = if o.font.wrap { caret.h } else { 1.0 };
        if focus && (edited || resp.held || before != (e.caret, e.anchor)) {
            e.scroll = e.scroll.clamp(at + size - view, at.max(at + size - view));
        }
        if o.font.wrap && self.i.wheel != 0.0 && self.hovering(r) && max > 0.0 {
            let to = (e.scroll - self.i.wheel * 50.0).clamp(0.0, max);
            if to != e.scroll {
                (e.scroll, self.i.wheel) = (to, 0.0);
            }
        }
        e.scroll = e.scroll.clamp(0.0, max).round();

        let (x, y) = if o.font.wrap { (r.x, r.y - e.scroll) } else { (r.x - e.scroll, r.y) };
        self.c.clip(rect(r.x - 1.0, r.y, r.w + 2.0, r.h));
        let (a, b) = e.range();
        if a != b && e.comp.is_empty() {
            for s in t.ranges(a, b) {
                self.c.fill(rect(x + s.x, y + s.y, s.w.max(3.0), s.h), 0.0, if focus { self.t.select } else { alpha(self.t.select, 0.5) });
            }
        }
        if e.text.is_empty() && e.comp.is_empty() {
            let h = self.g.text(o.hint, o.font, r.w);
            self.c.text(&h, r.x, r.y, self.t.faint);
        }
        self.c.text(&t, x, y, o.color);
        if !e.comp.is_empty() {
            for s in t.ranges(e.caret, e.caret + e.comp.len()) {
                let line = y + s.bottom() - 2.0;
                self.c.line((x + s.x, line), (x + s.right(), line), o.color, 1.0);
            }
        }
        if focus && !o.readonly {
            // Blink for a while, then rest so an idle window stays idle.
            let ms = e.moved.elapsed().as_millis() as u32;
            let c = rect(x + caret.x, y + caret.y + 2.0, 1.5, (caret.h - 4.0).max(10.0));
            if ms / 530 % 2 == 0 || ms > 12_000 {
                self.c.fill(c, 0.0, self.t.text);
            }
            if ms <= 12_000 {
                self.m.wake_in(530 - ms % 530);
            }
            self.m.caret = Some(c);
        }
        self.c.unclip();
        self.m.edits.insert(id, e);
        out
    }

    /// Framed single- or multi-line field.
    pub fn field(&mut self, id: Id, r: Rect, value: &mut String, o: &Options) -> Outcome {
        let focus = self.has_focus(id);
        let v = self.ease(id, 5, if focus { 1.0 } else { 0.0 }, 140.0);
        self.c.fill(r, ROUND, self.t.field);
        self.c.border(r, ROUND, mix(self.t.field_edge, self.t.accent, v), 1.0 + v * 0.75);
        let line = self.g.text("x", o.font, 100.0).h;
        let pad = if o.multiline { 7.0 } else { (r.h - line) / 2.0 };
        self.edit(id, rect(r.x + 10.0, r.y + pad, r.w - 20.0, r.h - 2.0 * pad), value, o)
    }

    /// Wrapped text the user can select and copy. Returns its height.
    pub fn text(&mut self, id: Id, x: f32, y: f32, w: f32, s: &str, font: Font, color: Color) -> f32 {
        let o = Options { font, color, readonly: true, multiline: true, password: false, submit: false, hint: "" };
        let h = self.edit_height(id, s, w, &o);
        let mut v = s.to_string();
        self.edit(id, rect(x, y, w, h), &mut v, &o);
        h
    }
}

/// What the layout displays: the text with any composition inserted, or bullets.
fn shown(e: &Edit, o: &Options) -> Vec<u16> {
    if o.password {
        return vec![0x2022; e.text.len()];
    }
    if e.comp.is_empty() {
        return e.text.clone();
    }
    [&e.text[..e.caret], &e.comp, &e.text[e.caret..]].concat()
}

pub fn field(font: Font, color: Color) -> Options<'static> {
    Options { font, color, readonly: false, multiline: false, password: false, submit: false, hint: "" }
}
