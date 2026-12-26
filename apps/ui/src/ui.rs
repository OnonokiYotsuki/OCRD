//! Immediate-mode widgets. A view describes the whole window every frame; `Memory` carries what
//! has to survive between frames. Children are offered input before the surfaces behind them.
use crate::edit::Edit;
use crate::gfx::*;
use crate::theme::Theme;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

pub type Id = u64;
/// Stable widget identity: a per-call-site number plus an index for repeated rows.
pub const fn id(site: u32, i: usize) -> Id {
    (site as u64 + 1) << 32 | i as u64
}

#[derive(Default, Clone)]
pub struct Input {
    pub mouse: (f32, f32),
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub clicks: u32,
    pub wheel: f32,
    /// Virtual key, Ctrl held, Shift held.
    pub keys: Vec<(u16, bool, bool)>,
    pub typed: String,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
    /// The window has keyboard focus.
    pub focused: bool,
}
impl Input {
    /// Keeps positions and held buttons but forgets one-time events.
    pub fn settle(&mut self) {
        self.pressed = false;
        self.released = false;
        self.clicks = 0;
        self.wheel = 0.0;
        self.keys.clear();
        self.typed.clear();
    }
    pub fn take_key(&mut self, vk: VIRTUAL_KEY, ctrl: bool) -> bool {
        let at = self.keys.iter().position(|k| k.0 == vk.0 && k.1 == ctrl);
        at.map(|i| self.keys.remove(i)).is_some()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Zone {
    Press,
    Text,
}

/// Work that must wait until the frame is over, because it can re-enter the window procedure.
pub enum Op {
    Close,
    Drag,
    Menu(crate::menu::Request),
    Run(Box<dyn FnOnce(windows::Win32::Foundation::HWND)>),
    /// Moves the window. With a lower edge given, it grows upwards from there.
    Place { at: (i32, i32), bottom: Option<i32> },
}

pub struct Memory {
    pub hot: Id,
    pub active: Id,
    pub focus: Id,
    pub edits: HashMap<Id, Edit>,
    scrolls: HashMap<Id, Scroll>,
    pub zones: Vec<(Rect, Id, Zone)>,
    order: Vec<Id>,
    keyboard: bool,
    pub again: bool,
    /// Something is moving: the next frame is due with the next picture on the screen.
    pub animate: bool,
    /// Whether things may move at all.
    pub motion: bool,
    tweens: HashMap<(Id, u8), Tween>,
    turns: HashMap<Id, Turn>,
    extents: HashMap<Id, f32>,
    stamp: u32,
    pub wake: Option<u32>,
    pub ops: Vec<Op>,
    pub caret: Option<Rect>,
    /// Content height requested by the view, for windows that size themselves.
    pub height: f32,
    /// The height such a window must not exceed, and the most the screen has room for.
    pub limit: f32,
    pub room: f32,
    /// The user is pulling at an edge of the window: it follows at once.
    pub pulled: bool,
    pub epoch: Instant,
    /// Time of the current frame; the same in all of its passes.
    pub now: f64,
    /// Hand every key to the view, including Escape and Alt combinations.
    pub recording: bool,
    hot_since: Instant,
    tip: Option<(Rect, String)>,
}
#[derive(Default, Clone, Copy)]
struct Scroll {
    at: f32,
    to: f32,
    grab: f32,
    last: f64,
}
struct Tween {
    from: f32,
    to: f32,
    start: f64,
    seen: u32,
}
impl Tween {
    fn at(&self, now: f64, ms: f32) -> f32 {
        self.from + (self.to - self.from) * settle(((now - self.start) * 1000.0 / ms as f64).min(1.0) as f32)
    }
}
struct Turn {
    key: u64,
    start: f64,
    seen: u32,
}
/// Quick at first, then slowing down.
pub fn settle(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

impl Default for Memory {
    fn default() -> Self {
        let now = Instant::now();
        Memory { hot: 0, active: 0, focus: 0, edits: HashMap::new(), scrolls: HashMap::new(), zones: vec![], order: vec![], keyboard: false, again: false, animate: false, motion: true, tweens: HashMap::new(), turns: HashMap::new(), extents: HashMap::new(), stamp: 0, wake: None, ops: vec![], caret: None, height: 0.0, limit: 640.0, room: 640.0, pulled: false, epoch: now, now: 0.0, recording: false, hot_since: now, tip: None }
    }
}
impl Memory {
    /// The next value of an animation takes effect at once.
    pub fn settle(&mut self, id: Id, part: u8) {
        self.tweens.remove(&(id, part));
    }
    pub fn wake_in(&mut self, ms: u32) {
        self.wake = Some(self.wake.map_or(ms, |w| w.min(ms)));
    }
    /// Remembers a size without asking for another pass.
    pub fn extents_put(&mut self, id: Id, v: f32) {
        self.extents.insert(id, v);
    }
    pub fn zone_at(&self, p: (f32, f32)) -> Option<(Id, Zone)> {
        self.zones.iter().find(|(r, ..)| r.contains(p)).map(|(_, i, z)| (*i, *z))
    }
}

pub struct Ui<'a> {
    pub g: &'a Gfx,
    pub c: &'a Canvas,
    pub i: &'a mut Input,
    pub m: &'a mut Memory,
    pub t: Theme,
    /// Window size in DIPs.
    pub size: (f32, f32),
    /// Seconds since the window opened, the same for the whole frame.
    pub now: f64,
    hot: Id,
}

#[derive(Default, Clone, Copy)]
pub struct Resp {
    pub hover: bool,
    pub held: bool,
    pub clicked: bool,
}

/// How far one notch of the wheel scrolls.
pub const NOTCH: f32 = 60.0;
pub const SMALL: Font = Font::new(12.0);
pub const BODY: Font = Font::new(14.0);
/// Corner radius of buttons and fields.
pub const ROUND: f32 = 7.0;

impl<'a> Ui<'a> {
    pub fn new(g: &'a Gfx, c: &'a Canvas, i: &'a mut Input, m: &'a mut Memory, t: Theme, size: (f32, f32)) -> Ui<'a> {
        m.zones.clear();
        m.order.clear();
        m.again = false;
        m.animate = false;
        m.stamp = m.stamp.wrapping_add(1);
        m.wake = None;
        m.caret = None;
        m.tip = None;
        let now = m.now;
        Ui { g, c, i, m, t, size, now, hot: 0 }
    }

    /// Ends the frame: keyboard navigation, tooltip, bookkeeping.
    pub fn finish(mut self) {
        if self.i.take_key(VK_TAB, false) && !self.m.order.is_empty() {
            let n = self.m.order.len();
            let at = self.m.order.iter().position(|i| *i == self.m.focus);
            let next = match (at, self.i.shift) {
                (Some(i), false) => (i + 1) % n,
                (Some(i), true) => (i + n - 1) % n,
                (None, false) => 0,
                (None, true) => n - 1,
            };
            self.m.focus = self.m.order[next];
            self.m.keyboard = true;
            self.m.again = true;
        }
        if self.i.pressed {
            self.m.keyboard = false;
            // Clicking empty space takes the focus away from any field.
            if self.hot == 0 {
                self.m.focus = 0;
            }
        }
        if self.i.released {
            self.m.active = 0;
            self.m.again = true;
        }
        if self.hot != self.m.hot {
            self.m.hot = self.hot;
            self.m.hot_since = Instant::now();
        }
        if let Some((r, s)) = self.m.tip.take() {
            let waited = self.m.hot_since.elapsed().as_millis() as u32;
            if waited < 450 {
                self.m.wake_in(460 - waited);
            } else {
                self.tooltip(r, &s);
            }
        }
        let stamp = self.m.stamp;
        self.m.tweens.retain(|_, t| stamp.wrapping_sub(t.seen) < 8);
        self.m.turns.retain(|_, t| stamp.wrapping_sub(t.seen) < 8);
        self.g.end_frame();
    }

    fn tooltip(&mut self, at: Rect, s: &str) {
        let t = self.g.text(s, SMALL, 280.0);
        let (w, h) = (t.w + 16.0, t.h + 8.0);
        let x = (at.x + at.w / 2.0 - w / 2.0).clamp(4.0, (self.size.0 - w - 4.0).max(4.0));
        let y = if at.bottom() + 6.0 + h < self.size.1 { at.bottom() + 6.0 } else { (at.y - h - 6.0).max(2.0) };
        let r = rect(x, y, w, h);
        let before = self.c.fade(self.since(id(990, 0), self.m.hot, 120.0, true));
        self.c.fill(r, 6.0, self.t.menu);
        self.c.border(r, 6.0, self.t.field_edge, 1.0);
        self.c.text(&t, x + 8.0, y + 4.0, self.t.text);
        self.c.unfade(before);
    }

    /// Explains a widget once the pointer has rested on it.
    pub fn tip(&mut self, at: Rect, s: &str) {
        self.m.tip = Some((at, s.to_string()));
    }
    pub fn hovering(&self, r: Rect) -> bool {
        self.c.clip_rect().map_or(r, |c| c.intersect(&r)).contains(self.i.mouse)
    }

    pub fn press(&mut self, id: Id, r: Rect) -> Resp {
        self.sense(id, r, Zone::Press)
    }
    pub fn sense(&mut self, id: Id, r: Rect, zone: Zone) -> Resp {
        let r = self.c.clip_rect().map_or(r, |c| c.intersect(&r));
        self.m.zones.push((r, id, zone));
        let inside = r.contains(self.i.mouse) && self.hot == 0 && (self.m.active == 0 || self.m.active == id);
        if inside {
            self.hot = id;
            if self.i.pressed {
                self.m.active = id;
            }
        }
        let held = self.m.active == id;
        Resp { hover: inside, held: held && self.i.down, clicked: held && inside && self.i.released }
    }
    /// A button-like widget that can also be reached and triggered from the keyboard.
    pub fn control(&mut self, id: Id, r: Rect, radius: f32) -> Resp {
        let mut p = self.press(id, r);
        self.m.order.push(id);
        if self.m.focus == id {
            if self.m.keyboard && self.i.focused {
                self.c.border(rect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0), radius + 3.0, self.t.accent, 2.0);
            }
            p.clicked |= self.i.take_key(VK_RETURN, false) || self.i.take_key(VK_SPACE, false);
        }
        if p.clicked {
            self.m.focus = id;
            self.m.again = true;
        }
        p
    }
    pub fn focusable(&mut self, id: Id) {
        self.m.order.push(id);
    }
    pub fn has_focus(&self, id: Id) -> bool {
        self.m.focus == id && self.i.focused
    }

    pub fn label(&self, s: &str, x: f32, y: f32, w: f32, f: Font, c: Color) -> Rc<Text> {
        let t = self.g.text(s, f, w);
        self.c.text(&t, x, y, c);
        t
    }
    /// Vertically centred single line.
    pub fn label_mid(&self, s: &str, r: Rect, f: Font, c: Color) -> f32 {
        let t = self.g.text(s, f, r.w);
        self.c.text(&t, r.x, r.y + (r.h - t.h) / 2.0, c);
        t.w
    }
    pub fn label_center(&self, s: &str, r: Rect, f: Font, c: Color) {
        let t = self.g.text(s, f, r.w);
        self.c.text(&t, r.x + (r.w - t.w) / 2.0, r.y + (r.h - t.h) / 2.0, c);
    }
    pub fn icon(&self, glyph: &str, r: Rect, size: f32, c: Color) {
        self.label_center(glyph, r, Font::icon(size), c);
    }

    pub fn icon_button(&mut self, id: Id, r: Rect, glyph: &str, tip: &str) -> bool {
        self.icon_toggle(id, r, glyph, tip, false)
    }
    pub fn icon_toggle(&mut self, id: Id, r: Rect, glyph: &str, tip: &str, on: bool) -> bool {
        let p = self.control(id, r, ROUND);
        self.glow(id, r, ROUND, p);
        if p.hover {
            self.m.tip = Some((r, tip.to_string()));
        }
        let lit = self.ease(id, 2, if on { 1.0 } else { 0.0 }, 160.0);
        let warm = self.ease(id, 1, if p.hover { 1.0 } else { 0.0 }, 110.0);
        self.icon(glyph, r, 14.0, mix(mix(self.t.soft, self.t.text, warm), self.t.accent, lit));
        p.clicked
    }
    /// Points down, or up when `open` is 1.
    pub fn chevron(&self, r: Rect, size: f32, open: f32, c: Color) {
        self.c.turned((r.x + r.w / 2.0, r.y + r.h / 2.0), open * 180.0, || self.icon("\u{E70D}", r, size, c));
    }
    /// Hover and press feedback behind a widget.
    fn glow(&mut self, id: Id, r: Rect, radius: f32, p: Resp) {
        let v = self.ease(id, 1, if p.hover { 1.0 } else { 0.0 }, 110.0);
        if v > 0.0 {
            self.c.fill(r, radius, alpha(if p.held { self.t.press } else { self.t.hover }, v));
        }
    }

    pub fn button_width(&self, s: &str) -> f32 {
        self.g.text(s, BODY, 400.0).w + 28.0
    }
    pub fn button(&mut self, id: Id, r: Rect, s: &str, primary: bool) -> bool {
        let p = self.control(id, r, ROUND);
        if primary {
            let v = self.ease(id, 1, if p.held { 1.0 } else if p.hover { 0.6 } else { 0.0 }, 110.0);
            self.c.fill(r, ROUND, mix(self.t.solid, if self.t.dark { 0xFFFFFFFF } else { 0xFF000000 }, v * 0.16));
        } else {
            self.c.fill(r, ROUND, self.t.field);
            self.glow(id, r, ROUND, p);
            self.c.border(r, ROUND, self.t.field_edge, 1.0);
        }
        self.label_center(s, r, BODY, if primary { self.t.on_solid } else { self.t.text });
        p.clicked
    }
    /// Text that acts, without the weight of a button.
    pub fn link(&mut self, id: Id, r: Rect, s: &str) -> bool {
        let p = self.control(id, r, ROUND);
        self.glow(id, r, ROUND, p);
        self.label_center(s, r, BODY, self.t.accent);
        p.clicked
    }
    /// Button showing the current choice; the caller opens a menu when it is clicked.
    pub fn select(&mut self, id: Id, r: Rect, s: &str) -> bool {
        let p = self.control(id, r, ROUND);
        self.c.fill(r, ROUND, self.t.field);
        self.glow(id, r, ROUND, p);
        self.c.border(r, ROUND, self.t.field_edge, 1.0);
        self.label_mid(s, rect(r.x + 12.0, r.y, r.w - 38.0, r.h), BODY, self.t.text);
        self.chevron(rect(r.right() - 28.0, r.y, 18.0, r.h), 10.0, 0.0, self.t.soft);
        p.clicked
    }
    /// A few choices side by side; the highlighter slides to the chosen one.
    pub fn segments(&mut self, id: Id, r: Rect, items: &[&str], at: &mut usize) -> bool {
        self.c.fill(r, ROUND, self.t.field);
        self.c.border(r, ROUND, self.t.field_edge, 1.0);
        let widths = self.segment_widths(items);
        let spare = (r.w - 4.0 - widths.iter().sum::<f32>()) / items.len() as f32;
        let mut x = r.x + 2.0;
        let cells: Vec<Rect> = widths.iter().map(|w| { let c = rect(x, r.y + 2.0, w + spare, r.h - 4.0); x += w + spare; c }).collect();
        let before = *at;
        let mut hits = Vec::with_capacity(items.len());
        for (i, c) in cells.iter().enumerate() {
            let own = id ^ ((i as u64 + 1) << 52);
            let p = self.control(own, *c, ROUND - 2.0);
            if p.clicked {
                *at = i;
            }
            hits.push(self.ease(own, 1, if p.hover { 1.0 } else { 0.0 }, 110.0));
        }
        if let Some(c) = cells.get(*at) {
            // Measured from the frame, so that scrolling does not count as a change.
            let (left, w) = (self.ease(id, 3, c.x - r.x, 200.0), self.ease(id, 4, c.w, 200.0));
            self.c.fill(rect(r.x + left, c.y, w, c.h), ROUND - 2.0, self.t.marker);
        }
        for (i, c) in cells.iter().enumerate() {
            let on = self.ease(id ^ ((i as u64 + 1) << 52), 2, if i == *at { 1.0 } else { 0.0 }, 200.0);
            self.label_center(items[i], *c, BODY, mix(self.t.soft, self.t.text, hits[i].max(on)));
        }
        before != *at
    }
    fn segment_widths(&self, items: &[&str]) -> Vec<f32> {
        items.iter().map(|s| self.g.text(s, BODY, 300.0).w + 24.0).collect()
    }
    pub fn segments_width(&self, items: &[&str]) -> f32 {
        self.segment_widths(items).iter().sum::<f32>() + 4.0
    }

    pub const TOGGLE: (f32, f32) = (42.0, 24.0);
    pub fn toggle(&mut self, id: Id, x: f32, y: f32, on: &mut bool) -> bool {
        let r = rect(x, y, Self::TOGGLE.0, Self::TOGGLE.1);
        let p = self.control(id, r, r.h / 2.0);
        if p.clicked {
            *on = !*on;
        }
        let v = self.ease(id, 2, if *on { 1.0 } else { 0.0 }, 180.0);
        let warm = self.ease(id, 1, if p.held { 2.0 } else if p.hover { 1.0 } else { 0.0 }, 110.0);
        self.c.fill(r, r.h / 2.0, mix(self.t.press, self.t.solid, v));
        if v < 1.0 {
            self.c.border(r, r.h / 2.0, alpha(self.t.field_edge, 1.0 - v), 1.0);
        }
        // The knob gets a little wider while it is pressed.
        let (kw, kh) = (16.0 + (warm - 1.0).max(0.0) * 4.0, 16.0 + warm.min(1.0));
        let left = 4.0 + (r.w - 8.0 - kw) * v;
        self.c.fill(rect(x + left, y + (r.h - kh) / 2.0, kw, kh), kh / 2.0, mix(self.t.soft, self.t.on_solid, v));
        p.clicked
    }
    /// Work in progress: the highlighter runs along the line the text will appear on. Asks for
    /// frames only while it is on screen.
    pub fn busy(&mut self, x: f32, y: f32, w: f32) {
        let r = rect(x, y - 5.0, w, 10.0);
        self.c.fill(r, 5.0, self.t.hover);
        let (a, b) = if self.m.motion {
            let t = (self.now * 0.9).fract() as f32;
            let smooth = |t: f32| { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
            (smooth(t * 1.7 - 0.7), smooth(t * 1.7))
        } else {
            (0.0, 0.6)
        };
        if b > a {
            self.c.fill(rect(x + w * a, r.y, (w * (b - a)).max(10.0).min(w - w * a), r.h), 5.0, mix(self.t.marker, self.t.solid, 0.35));
        }
        self.m.animate |= self.m.motion;
    }
    pub fn badge(&self, x: f32, y: f32, size: f32, glyph: &str, c: u32) {
        let r = rect(x, y, size, size);
        self.c.fill(r, size * 0.3, 0xFF000000 | c);
        let f = size * if glyph.chars().count() > 1 { 0.46 } else { 0.58 };
        self.label_center(glyph, rect(x - 4.0, y, size + 8.0, size), Font::new(f).bold(), 0xFFFFFFFF);
    }

    // ---- motion -----------------------------------------------------------------------------

    /// Follows `to`, taking `ms` to get there. Several values per widget are told apart by `part`.
    /// A value seen for the first time is there at once.
    pub fn ease(&mut self, id: Id, part: u8, to: f32, ms: f32) -> f32 {
        let (now, stamp, motion) = (self.now, self.m.stamp, self.m.motion);
        let t = self.m.tweens.entry((id, part)).or_insert(Tween { from: to, to, start: f64::MIN, seen: stamp });
        // Something that was out of sight does not catch up when it comes back.
        if !motion || stamp.wrapping_sub(t.seen) > 4 {
            (t.from, t.to, t.start) = (to, to, f64::MIN);
        }
        t.seen = stamp;
        if t.to != to {
            (t.from, t.start) = (t.at(now, ms), now);
            t.to = to;
        }
        self.m.animate |= t.to != t.from && (now - t.start) * 1000.0 < ms as f64;
        t.at(now, ms)
    }
    /// How far something has come since `key` last changed, from 0 to 1. With `appear` it also
    /// starts at 0 when it is seen for the first time.
    pub fn since(&mut self, id: Id, key: u64, ms: f32, appear: bool) -> f32 {
        let (now, stamp) = (self.now, self.m.stamp);
        let t = self.m.turns.entry(id).or_insert(Turn { key, start: if appear { now } else { f64::MIN }, seen: stamp });
        t.seen = stamp;
        if t.key != key {
            (t.key, t.start) = (key, now);
        }
        let p = ((now - t.start) * 1000.0 / ms as f64).min(1.0) as f32;
        if !self.m.motion {
            return 1.0;
        }
        self.m.animate |= p < 1.0;
        settle(p)
    }
    /// Lets something that just jumped by `by` glide to its new place: call with the distance
    /// once, then every frame with 0 to learn the remaining offset.
    pub fn glide(&mut self, id: Id, by: f32) -> f32 {
        let (now, stamp) = (self.now, self.m.stamp);
        let t = self.m.tweens.entry((id, 9)).or_insert(Tween { from: 0.0, to: 0.0, start: f64::MIN, seen: stamp });
        t.seen = stamp;
        if by != 0.0 {
            (t.from, t.start) = (t.at(now, 180.0) + by, now);
        }
        if !self.m.motion || (now - t.start) * 1000.0 >= 180.0 {
            t.from = 0.0;
            return 0.0;
        }
        self.m.animate = true;
        t.at(now, 180.0)
    }
    /// Size something had in the previous frame, for painting a surface before its content.
    pub fn extent(&self, id: Id) -> f32 {
        self.m.extents.get(&id).copied().unwrap_or(0.0)
    }
    pub fn set_extent(&mut self, id: Id, v: f32) {
        if self.m.extents.insert(id, v).is_none_or(|old| (old - v).abs() > 0.4) {
            self.m.again = true;
        }
    }

    /// Starts a scrolled region and returns how far its content is shifted up.
    pub fn scroll_begin(&mut self, id: Id, view: Rect) -> f32 {
        self.c.clip(view);
        self.m.scrolls.entry(id).or_default().at.round()
    }
    pub fn scroll_end(&mut self, id: Id, view: Rect, content: f32) {
        self.c.unclip();
        let max = (content - view.h).max(0.0);
        let mut s = self.m.scrolls.get(&id).copied().unwrap_or_default();
        // The outermost region takes the wheel wherever the pointer is; nothing else would use it.
        if self.i.wheel != 0.0 && max > 0.0 && (self.c.clip_rect().is_none() || self.hovering(view)) {
            let to = (s.to - self.i.wheel * NOTCH).clamp(0.0, max);
            if to != s.to {
                s.to = to;
                self.i.wheel = 0.0;
            }
        }
        if max > 0.0 {
            let thumb = (view.h * view.h / content).max(28.0);
            let track = view.h - thumb - 4.0;
            let y = view.y + 2.0 + track * (s.at / max).clamp(0.0, 1.0);
            let bar = id ^ 1 << 63;
            let p = self.press(bar, rect(view.right() - 9.0, y, 9.0, thumb));
            if p.held {
                if self.i.pressed {
                    s.grab = self.i.mouse.1 - y;
                }
                s.to = ((self.i.mouse.1 - s.grab - view.y - 2.0) / track.max(1.0) * max).clamp(0.0, max);
                s.at = s.to;
            }
            let w = self.ease(bar, 1, if p.hover || p.held { 6.0 } else { 3.0 }, 120.0);
            self.c.fill(rect(view.right() - w - 2.0, y, w, thumb), w / 2.0, self.t.faint);
        }
        s.to = s.to.clamp(0.0, max);
        let left = s.to - s.at;
        // The same speed whatever the refresh rate; the first step counts as one 60 Hz picture.
        let dt = (self.now - s.last).clamp(0.0, 0.05).max(if self.now - s.last > 0.1 { 0.016 } else { 0.0 });
        s.last = self.now;
        if left.abs() < 0.7 || !self.m.motion {
            s.at = s.to;
        } else {
            s.at += left * (1.0 - (-dt * 18.0).exp()) as f32;
            self.m.animate = true;
        }
        self.m.scrolls.insert(id, s);
    }
    /// Brings a span of the content into view.
    pub fn scroll_to(&mut self, id: Id, top: f32, bottom: f32, view_h: f32) {
        let s = self.m.scrolls.entry(id).or_default();
        let to = if top < s.to { top } else if bottom > s.to + view_h { bottom - view_h } else { return };
        s.to = to.max(0.0);
        s.at = s.to;
    }
    /// Like [`Ui::scroll_to`], but gets there smoothly. The span is given as it is on screen now,
    /// from the top of the view.
    pub fn scroll_near(&mut self, id: Id, top: f32, bottom: f32, view_h: f32) {
        let s = self.m.scrolls.entry(id).or_default();
        let (top, bottom) = (top + s.at, bottom + s.at);
        if bottom > s.to + view_h {
            s.to = bottom - view_h;
        }
        if top < s.to {
            s.to = top.max(0.0);
        }
    }
    /// Page and arrow keys that no field has used.
    pub fn scroll_keys(&mut self, id: Id, view_h: f32, content: f32) {
        let max = (content - view_h).max(0.0);
        for (key, by) in [(VK_NEXT, view_h - 40.0), (VK_PRIOR, 40.0 - view_h), (VK_DOWN, 60.0), (VK_UP, -60.0), (VK_END, max), (VK_HOME, -max)] {
            if max > 0.0 && self.i.take_key(key, false) {
                let s = self.m.scrolls.entry(id).or_default();
                s.to = (s.to + by).clamp(0.0, max);
                self.m.animate = true;
            }
        }
    }
    /// How far the region is from its end.
    pub fn scroll_left(&self, id: Id, view_h: f32, content: f32) -> f32 {
        self.m.scrolls.get(&id).map_or(content - view_h, |s| content - view_h - s.at)
    }
    pub fn scroll_reset(&mut self, id: Id) {
        self.m.scrolls.remove(&id);
    }
}
