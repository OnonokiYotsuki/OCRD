//! Drawing. Views describe a whole frame; the canvas compares the description with the previous one
//! and paints only what differs, in strips that fit into the processor's cache. No picture of the
//! window is kept: the system has one already, and this one can be painted again at any time.
use crate::paint::{Area, Edges, Mask, Target, line_area, resize};
pub use crate::text::{Gfx, Text};
use ocrd_core::ports::Image;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use windows::Win32::Graphics::Gdi::*;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn contains(&self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 < self.right() && p.1 >= self.y && p.1 < self.bottom()
    }
    pub fn intersect(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        rect(x, y, (self.right().min(o.right()) - x).max(0.0), (self.bottom().min(o.bottom()) - y).max(0.0))
    }
    /// Whole pixels, so that edges are sharp at every scale. Nothing that has a size vanishes.
    fn pixels(&self, s: f32) -> Area {
        let (x0, y0) = ((self.x * s).round() as i32, (self.y * s).round() as i32);
        let far = |a: i32, end: f32, size: f32| ((end * s).round() as i32).max(a + (size > 0.0) as i32);
        Area { x0, y0, x1: far(x0, self.right(), self.w), y1: far(y0, self.bottom(), self.h) }
    }
}

/// 0xAARRGGBB
pub type Color = u32;
pub fn alpha(c: Color, a: f32) -> Color {
    (c & 0xFFFFFF) | (((c >> 24) as f32 * a) as u32) << 24
}
/// Blends two colours, transparency included.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    (0..4).fold(0, |out, i| {
        let (x, y) = ((a >> (i * 8) & 255) as f32, (b >> (i * 8) & 255) as f32);
        out | ((x + (y - x) * t).round() as u32) << (i * 8)
    })
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Font {
    pub size: f32,
    pub weight: i32,
    pub icon: bool,
    pub wrap: bool,
    /// Extra line height for running text.
    pub airy: bool,
    pub locale: &'static str,
}
impl Font {
    pub const fn new(size: f32) -> Font {
        Font { size, weight: 400, icon: false, wrap: false, airy: false, locale: "zh-CN" }
    }
    pub const fn bold(self) -> Font {
        Font { weight: 600, ..self }
    }
    pub const fn wrap(self) -> Font {
        Font { wrap: true, ..self }
    }
    pub const fn airy(self) -> Font {
        Font { airy: true, wrap: true, ..self }
    }
    pub const fn icon(size: f32) -> Font {
        Font { icon: true, ..Font::new(size) }
    }
    pub const fn locale(self, locale: &'static str) -> Font {
        Font { locale, ..self }
    }
}

/// A picture at the size it is shown at.
pub struct Picture {
    px: Vec<u32>,
    pub w: i32,
    pub h: i32,
}
impl Picture {
    pub fn new(i: &Image, w: i32, h: i32) -> Rc<Picture> {
        let (w, h) = (w.max(1), h.max(1));
        Rc::new(Picture { px: resize(&i.bgra, (i.width as usize, i.height as usize), (w as usize, h as usize)), w, h })
    }
}

/// Something drawn, and the pixels it can touch.
struct Item {
    area: Area,
    what: What,
}
enum What {
    Fill(Edges, f32, Color),
    Border(Edges, f32, f32, Color),
    Line((f32, f32), (f32, f32), f32, Color),
    Text(Rc<Text>, i32, i32, Color, Option<Turn>),
    Picture(Rc<Picture>, i32, i32, f32),
}
/// Centre in pixels, sine and cosine.
type Turn = ((f32, f32), (f32, f32));
impl PartialEq for Item {
    fn eq(&self, o: &Item) -> bool {
        use What::*;
        self.area == o.area
            && match (&self.what, &o.what) {
                (Fill(a, b, c), Fill(x, y, z)) => a == x && b == y && c == z,
                (Border(a, b, c, d), Border(w, x, y, z)) => a == w && b == x && c == y && d == z,
                (Line(a, b, c, d), Line(w, x, y, z)) => a == w && b == x && c == y && d == z,
                // Both lists keep their texts alive, so equal addresses mean equal texts.
                (Text(a, b, c, d, e), Text(v, w, x, y, z)) => Rc::ptr_eq(a, v) && b == w && c == x && d == y && e == z,
                (Picture(a, b, c, d), Picture(w, x, y, z)) => Rc::ptr_eq(a, w) && b == x && c == y && d == z,
                _ => false,
            }
    }
}

/// Pixels painted at a time. Most changes fit into one piece, which then appears all at once.
const STRIP: i32 = 1 << 20;

pub struct Canvas {
    pub scale: f32,
    size: (i32, i32),
    clear: Color,
    items: RefCell<Vec<Item>>,
    /// What the window shows, except for the parts in `dirty`.
    shown: Vec<Item>,
    look: ((Color, f32), (i32, i32)),
    dirty: Vec<Area>,
    tiles: Tiles,
    strip: RefCell<Option<Strip>>,
    curves: RefCell<Vec<Option<Box<[u8; 256]>>>>,
    /// Multiplies the opacity of everything drawn.
    opacity: Cell<f32>,
    clips: RefCell<Vec<Rect>>,
    turn: Cell<Option<Turn>>,
}

impl Canvas {
    pub fn new(scale: f32) -> Canvas {
        Canvas { scale, size: (0, 0), clear: 0, items: Default::default(), shown: vec![], look: Default::default(), dirty: vec![], tiles: Default::default(), strip: RefCell::new(None), curves: RefCell::new((0..32).map(|_| None).collect()), opacity: Cell::new(1.0), clips: Default::default(), turn: Cell::new(None) }
    }

    /// Starts describing a window of `w`×`h` physical pixels.
    pub fn begin(&mut self, w: i32, h: i32, clear: Color) {
        (self.size, self.clear) = ((w, h), clear);
        self.opacity.set(1.0);
        self.clips.get_mut().clear();
        self.items.get_mut().clear();
    }
    /// The description is complete: finds out what has to be painted. The window may have turned
    /// out smaller than it was described.
    pub fn end(&mut self, w: i32, h: i32) {
        self.size = (w, h);
        let all = Area::new(0, 0, w, h);
        let ((clear, scale), (ow, oh)) = self.look;
        if (clear, scale) != (self.clear, self.scale) {
            self.dirty = vec![all];
            self.tiles = Default::default();
        } else {
            // Windows keeps what a window shows when its size changes, from the upper left corner on.
            mark(&mut self.dirty, Area { x0: ow, ..all });
            mark(&mut self.dirty, Area { y0: oh, ..all });
            changes(&self.shown, self.items.get_mut(), &all, &mut self.dirty);
        }
        self.tiles.resize((ow, oh), (w, h));
        self.look = ((self.clear, self.scale), self.size);
        std::mem::swap(&mut self.shown, self.items.get_mut());
        self.items.get_mut().clear();
    }
    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }
    /// Forgets everything, for as long as the window is not visible.
    pub fn release(&mut self) {
        self.shown = vec![];
        self.items.take();
        self.dirty = vec![];
        self.tiles = Default::default();
        self.strip.take();
        self.look = Default::default();
    }

    /// Paints what changed since the last time. `more` keeps the memory for the next frame.
    pub fn present(&mut self, g: &Gfx, to: HDC, more: bool) {
        let mut tiles = std::mem::take(&mut self.tiles);
        for a in std::mem::take(&mut self.dirty) {
            self.draw(g, to, a, Some(&mut tiles));
        }
        self.tiles = tiles;
        if !more {
            self.strip.take();
        }
    }
    /// Paints a part of the window again.
    pub fn blit(&self, g: &Gfx, to: HDC, a: Area) {
        self.draw(g, to, a, None);
    }
    /// With `tiles`, only what looks different from before goes to the window.
    fn draw(&self, g: &Gfx, to: HDC, a: Area, mut tiles: Option<&mut Tiles>) {
        let a = if tiles.is_some() { Tiles::around(&a) } else { a }.cut(&Area::new(0, 0, self.size.0, self.size.1));
        if a.is_empty() {
            return;
        }
        let rows = (STRIP / a.w()).clamp(16, a.h().max(16)).div_euclid(TILE.1) * TILE.1 + TILE.1;
        let mut held = self.strip.borrow_mut();
        if held.as_ref().is_none_or(|s| s.w < a.w() || s.h < rows.min(a.h())) {
            *held = None;
            *held = Strip::new((a.w() + 63) & !63, rows.min(a.h()));
        }
        let Some(strip) = held.as_mut() else { return };
        let mut y = a.y0;
        while y < a.y1 {
            let part = Area { y0: y, y1: (y + rows).min(a.y1), ..a };
            let stride = strip.w as usize;
            self.render(g, &mut Target { px: strip.pixels(), stride, area: part });
            let send = match &mut tiles {
                Some(t) => t.changed(&part, strip.pixels(), stride),
                None => vec![part],
            };
            for s in send {
                let _ = unsafe { BitBlt(to, s.x0, s.y0, s.w(), s.h(), Some(strip.dc), s.x0 - part.x0, s.y0 - part.y0, SRCCOPY) };
            }
            y = part.y1;
        }
    }
    /// The finished frame as a picture.
    pub fn picture(&self, g: &Gfx) -> Image {
        let (w, h) = self.size;
        let mut px = vec![0u32; (w * h) as usize];
        self.render(g, &mut Target { px: &mut px, stride: w as usize, area: Area::new(0, 0, w, h) });
        Image { width: w as u32, height: h as u32, bgra: px.iter().flat_map(|p| p.to_le_bytes()).collect() }
    }

    fn render(&self, g: &Gfx, t: &mut Target) {
        t.clear(self.clear);
        let part = t.area;
        for i in &self.shown {
            let clip = i.area.cut(&part);
            if clip.is_empty() {
                continue;
            }
            match &i.what {
                What::Fill(e, r, c) => t.fill(&clip, e, *r, *c),
                What::Border(e, r, w, c) => t.border(&clip, e, *r, *w, *c),
                What::Line(a, b, w, c) => t.line(&clip, *a, *b, *w, *c),
                What::Picture(p, x, y, o) => t.picture(&clip, &p.px, p.w, p.h, *x, *y, *o),
                What::Text(text, x, y, c, turn) => {
                    let mut curves = self.curves.borrow_mut();
                    let curve = curve(&mut curves, *c);
                    let now = if turn.is_some() { (i32::MIN, i32::MAX) } else { (clip.y0 - y, clip.y1 - y) };
                    let seen = if turn.is_some() { now } else { (i.area.y0 - y, i.area.y1 - y) };
                    text.visit(g, self.scale, *c, seen, now, |(m, dx, dy), _| match turn {
                        Some((center, turn)) => t.mask_turned(&clip, m, x + dx, y + dy, *c, curve, *center, *turn),
                        None => t.mask(&clip, m as &Mask, x + dx, y + dy, *c, curve),
                    });
                }
            }
        }
    }

    /// Sets the opacity of what follows, on top of the one in force. Returns the latter.
    pub fn fade(&self, by: f32) -> f32 {
        self.opacity.replace(self.opacity.get() * by.clamp(0.0, 1.0))
    }
    pub fn unfade(&self, before: f32) {
        self.opacity.set(before);
    }
    /// Leaves out the fading of everything around: the ground on which something fades in.
    pub fn firm(&self, f: impl FnOnce()) {
        let before = self.opacity.replace(1.0);
        f();
        self.opacity.set(before);
    }
    /// Turns the icons that `f` draws around a point.
    pub fn turned(&self, center: (f32, f32), degrees: f32, f: impl FnOnce()) {
        let turn = (degrees % 360.0 != 0.0).then(|| ((center.0 * self.scale, center.1 * self.scale), degrees.to_radians().sin_cos()));
        let before = self.turn.replace(turn);
        f();
        self.turn.set(before);
    }

    fn push(&self, area: Area, what: What) {
        let area = self.clip_rect().map_or(area, |c| area.cut(&c.pixels(self.scale)));
        if !area.is_empty() && self.opacity.get() > 0.0 {
            self.items.borrow_mut().push(Item { area, what });
        }
    }
    fn paint(&self, c: Color) -> Color {
        alpha(c, self.opacity.get())
    }
    pub fn fill(&self, r: Rect, radius: f32, c: Color) {
        let a = r.pixels(self.scale);
        self.push(a, What::Fill(edges(a), radius * self.scale, self.paint(c)));
    }
    /// Border that stays inside the rectangle.
    pub fn border(&self, r: Rect, radius: f32, c: Color, width: f32) {
        let a = r.pixels(self.scale);
        let w = width * self.scale;
        // Widths in between only occur while a border grows.
        let w = if width == width.round() { w.round().max(1.0) } else { w.max(1.0) };
        self.push(a, What::Border(edges(a), radius * self.scale, w, self.paint(c)));
    }
    pub fn line(&self, a: (f32, f32), b: (f32, f32), c: Color, width: f32) {
        let s = self.scale;
        let (a, b, w) = ((a.0 * s, a.1 * s), (b.0 * s, b.1 * s), (width * s).max(1.0));
        self.push(line_area(a, b, w), What::Line(a, b, w, self.paint(c)));
    }
    pub fn circle(&self, center: (f32, f32), r: f32, c: Color) {
        let s = self.scale;
        let e = Edges { x0: (center.0 - r) * s, y0: (center.1 - r) * s, x1: (center.0 + r) * s, y1: (center.1 + r) * s };
        self.push(e.area(), What::Fill(e, r * s, self.paint(c)));
    }
    pub fn text(&self, t: &Rc<Text>, x: f32, y: f32, c: Color) {
        // Whole pixels keep small text crisp.
        let (s, turn) = (self.scale, self.turn.get());
        let (px, py) = ((x * s).round(), (y * s).round());
        let r = t.reach();
        let mut e = Edges { x0: px + r.x * s, y0: py + r.y * s, x1: px + r.right() * s, y1: py + r.bottom() * s };
        if let Some(((cx, cy), _)) = turn {
            let far = [(e.x0, e.y0), (e.x1, e.y0), (e.x0, e.y1), (e.x1, e.y1)].iter().fold(0.0f32, |d, p| d.max((p.0 - cx).hypot(p.1 - cy)));
            e = Edges { x0: cx - far, y0: cy - far, x1: cx + far, y1: cy + far };
        }
        self.push(e.area(), What::Text(t.clone(), px as i32, py as i32, self.paint(c), turn));
    }
    pub fn picture_at(&self, p: &Rc<Picture>, x: f32, y: f32) {
        let (x, y) = ((x * self.scale).round() as i32, (y * self.scale).round() as i32);
        self.push(Area::new(x, y, x + p.w, y + p.h), What::Picture(p.clone(), x, y, self.opacity.get()));
    }
    pub fn clip(&self, r: Rect) {
        let r = self.clip_rect().map_or(r, |c| c.intersect(&r));
        self.clips.borrow_mut().push(r);
    }
    pub fn unclip(&self) {
        self.clips.borrow_mut().pop();
    }
    pub fn clip_rect(&self) -> Option<Rect> {
        self.clips.borrow().last().copied()
    }
}

fn edges(a: Area) -> Edges {
    Edges { x0: a.x0 as f32, y0: a.y0 as f32, x1: a.x1 as f32, y1: a.y1 as f32 }
}

/// Width and height of the tiles a window is compared by.
const TILE: (i32, i32) = (64, 8);

/// What the window shows, as one number for each tile. The graphics card fetches every pixel that is
/// sent to a window, and with most of a large window in every frame it cannot keep up. Things that
/// slide or scroll leave most pixels as they are, so only the tiles that look different are sent.
#[derive(Default)]
struct Tiles {
    cols: i32,
    /// 0 for unknown.
    seen: Vec<u64>,
}
impl Tiles {
    /// The whole tiles an area touches.
    fn around(a: &Area) -> Area {
        let (w, h) = TILE;
        Area { x0: a.x0.div_euclid(w) * w, y0: a.y0.div_euclid(h) * h, x1: -(-a.x1).div_euclid(w) * w, y1: -(-a.y1).div_euclid(h) * h }
    }
    /// Keeps what is known about the tiles that lay and lie completely inside the window.
    fn resize(&mut self, old: (i32, i32), new: (i32, i32)) {
        let (cols, rows) = ((new.0 + TILE.0 - 1) / TILE.0, (new.1 + TILE.1 - 1) / TILE.1);
        if old == new && self.cols == cols && self.seen.len() == (cols * rows) as usize {
            return;
        }
        // An edge of the window that stays where it is cuts the same tiles in the same way.
        let whole = (if old.0 == new.0 { cols } else { old.0.min(new.0) / TILE.0 }, if old.1 == new.1 { rows } else { old.1.min(new.1) / TILE.1 });
        let seen = (0..cols * rows).map(|i| {
            let (x, y) = (i % cols, i / cols);
            if x < whole.0 && y < whole.1 { self.seen.get((y * self.cols + x) as usize).copied().unwrap_or(0) } else { 0 }
        });
        self.seen = seen.collect();
        self.cols = cols;
    }
    /// The parts of freshly painted tiles that differ from what the window shows, which they are
    /// about to replace. `part` consists of whole tiles, except at the edges of the window.
    fn changed(&mut self, part: &Area, px: &[u32], stride: usize) -> Vec<Area> {
        let mut out: Vec<Area> = vec![];
        for y0 in (part.y0..part.y1).step_by(TILE.1 as usize) {
            let y1 = (y0 + TILE.1).min(part.y1);
            let mut run: Option<Area> = None;
            for x0 in (part.x0..part.x1).step_by(TILE.0 as usize) {
                let x1 = (x0 + TILE.0).min(part.x1);
                let now = digest((y0..y1).map(|y| &px[(y - part.y0) as usize * stride + (x0 - part.x0) as usize..][..(x1 - x0) as usize]));
                let Some(old) = self.seen.get_mut((y0 / TILE.1 * self.cols + x0 / TILE.0) as usize) else { continue };
                if *old == now {
                    continue;
                }
                *old = now;
                // One tile in between costs less than another copy.
                match &mut run {
                    Some(r) if x0 - r.x1 <= TILE.0 => r.x1 = x1,
                    _ => {
                        stack(&mut out, run.replace(Area { x0, y0, x1, y1 }));
                    }
                }
            }
            stack(&mut out, run);
        }
        out
    }
}
/// Adds a row of tiles to the piece above it if both are about equally wide.
fn stack(out: &mut Vec<Area>, a: Option<Area>) {
    let Some(a) = a else { return };
    let near = |x: i32, y: i32| (x - y).abs() <= TILE.0;
    match out.iter_mut().rev().take(8).find(|b| b.y1 == a.y0 && near(a.x0, b.x0) && near(a.x1, b.x1)) {
        Some(b) => *b = b.join(&a),
        None => out.push(a),
    }
}
/// A number that is different for different pixels, never 0.
fn digest<'a>(rows: impl Iterator<Item = &'a [u32]>) -> u64 {
    const K: u64 = 0x9E37_79B9_7F4A_7C15;
    // Four independent sums keep the processor busy while each waits for its multiplication.
    let mut h = [K, K ^ 1, K ^ 2, K ^ 3];
    let mix = |h: u64, v: u64| (h.rotate_left(23) ^ v).wrapping_mul(K);
    for row in rows {
        let (blocks, rest) = row.as_chunks::<8>();
        for b in blocks {
            for i in 0..4 {
                h[i] = mix(h[i], b[2 * i] as u64 | (b[2 * i + 1] as u64) << 32);
            }
        }
        for v in rest {
            h[0] = mix(h[0], *v as u64);
        }
    }
    h.into_iter().fold(K, mix).max(1)
}

/// Finds the parts of the window where two descriptions differ.
fn changes(old: &[Item], new: &[Item], all: &Area, out: &mut Vec<Area>) {
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        // The nearest place where both go on alike.
        let skip = (1..40).find_map(|k| {
            if i < old.len() && new.get(j + k).is_some_and(|n| *n == old[i]) {
                Some((0, k))
            } else if j < new.len() && old.get(i + k).is_some_and(|o| *o == new[j]) {
                Some((k, 0))
            } else {
                None
            }
        });
        let (a, b) = skip.unwrap_or((1, 1));
        let gone = old[i.min(old.len())..(i + a).min(old.len())].iter();
        let come = new[j.min(new.len())..(j + b).min(new.len())].iter();
        gone.chain(come).for_each(|x| mark(out, x.area.cut(all)));
        (i, j) = (i + a, j + b);
    }
}
/// Adds an area, joining it with others when that costs little more than painting them apart.
fn mark(out: &mut Vec<Area>, mut a: Area) {
    if a.is_empty() {
        return;
    }
    let size = |a: &Area| a.w() as i64 * a.h() as i64;
    while let Some(i) = out.iter().position(|b| size(&a.join(b)) <= (size(&a) + size(b)) * 5 / 4 + 2048) {
        a = a.join(&out.swap_remove(i));
    }
    out.push(a);
    if out.len() > 12 {
        let all = out.drain(..).reduce(|a, b| a.join(&b));
        out.extend(all);
    }
}

/// Corrects coverage for the brightness of the text, the way DirectWrite does it with a gamma of 1.8
/// and a contrast of 0.6: without this, light text looks thin and dark text heavy.
fn curve(all: &mut [Option<Box<[u8; 256]>>], c: Color) -> &[u8; 256] {
    let part = |s: u32| (c >> s & 255) as f32 / 255.0;
    let light = part(16) * 0.27 + part(8) * 0.55 + part(0) * 0.18;
    let at = (light * 31.0 + 0.5) as usize;
    all[at].get_or_insert_with(|| {
        let light = at as f32 / 31.0;
        let contrast = 0.6 * (3.0 - 4.0 * light).clamp(0.0, 1.0);
        Box::new(std::array::from_fn(|i| {
            let a = i as f32 / 255.0;
            let a = a * (contrast + 1.0) / (a * contrast + 1.0);
            let a = a + a * (1.0 - a) * ((0.1480 * light - 0.8946) * a + (1.4758 * light - 0.3247));
            (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
        }))
    })
}

/// A small bitmap that Windows can copy from.
struct Strip {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    w: i32,
    h: i32,
}
impl Strip {
    fn new(w: i32, h: i32) -> Option<Strip> {
        if w <= 0 || h <= 0 {
            return None;
        }
        unsafe {
            let dc = CreateCompatibleDC(None);
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let Ok(bmp) = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                return None;
            };
            if bits.is_null() {
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(dc);
                return None;
            }
            Some(Strip { dc, bmp, old: SelectObject(dc, bmp.into()), bits: bits as *mut u32, w, h })
        }
    }
    fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: the bitmap has `w * h` pixels of four bytes and lives as long as `self`. Windows
        // reads from it only in calls made here, and `GdiFlush` waits for those that it put off.
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, self.w as usize * self.h as usize)
        }
    }
}
impl Drop for Strip {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Painting only the differences leads to the same window as painting everything.
    #[test]
    fn differences_are_enough() {
        let g = Gfx::new().unwrap();
        let (w, h) = (420, 300);
        let area = Area::new(0, 0, w, h);
        for scale in [1.0, 1.25, 1.75] {
            let mut c = Canvas::new(scale);
            let mut px = vec![0u32; (w * h) as usize];
            let mut sent = 0;
            for n in 0..30 {
                c.begin(w, h, 0xCC20_2030);
                let t = n as f32;
                c.fill(rect(10.0, 10.0, 150.0 + t, 90.0), 8.0, 0x20FF_FFFF);
                c.border(rect(10.0, 10.0, 150.0 + t, 90.0), 8.0, 0x60FF_FFFF, 1.0);
                for i in 0..(n % 7) {
                    c.text(&g.text(&format!("第 {i} 行 Text 😀 fi"), Font::new(14.0), 300.0), 14.0, 12.0 + 20.0 * i as f32 + (n % 3) as f32, 0xFFEE_EEEE);
                }
                c.clip(rect(0.0, 100.0, 120.0, 40.0));
                c.text(&g.text("العربية and a line that is cut off", Font::new(16.0), 100.0), 20.0, 105.5 - t, 0xFF80_90FF);
                c.unclip();
                c.turned((100.0, 130.0), t * 12.0, || c.text(&g.text("\u{E70D}", Font::icon(14.0), 40.0), 93.0, 123.0, 0xFFFF_FFFF));
                c.end(w, h);
                let mut tiles = std::mem::take(&mut c.tiles);
                for a in std::mem::take(&mut c.dirty) {
                    let a = Tiles::around(&a).cut(&area);
                    let mut part = vec![0u32; (a.w() * a.h()) as usize];
                    c.render(&g, &mut Target { px: &mut part, stride: a.w() as usize, area: a });
                    for s in tiles.changed(&a, &part, a.w() as usize) {
                        sent += s.w() * s.h();
                        for y in s.y0..s.y1 {
                            let (to, from) = ((y * w + s.x0) as usize, ((y - a.y0) * a.w() + s.x0 - a.x0) as usize);
                            px[to..to + s.w() as usize].copy_from_slice(&part[from..][..s.w() as usize]);
                        }
                    }
                }
                c.tiles = tiles;
                let mut whole = vec![0u32; (w * h) as usize];
                c.render(&g, &mut Target { px: &mut whole, stride: w as usize, area });
                assert!(px == whole, "frame {n} at {scale}");
                g.end_frame();
            }
            assert!(sent < w * h * 15, "{sent} pixels sent at {scale}");
        }
    }

    /// A surface that moves changes only at its edges, and a window that grows only where it is new.
    #[test]
    fn only_what_looks_different_is_sent() {
        let (w, h) = (1000, 400);
        let draw = |y: f32, h: i32| {
            let mut px = vec![0xFF10_1010u32; (w * h) as usize];
            let area = Area::new(0, 0, w, h);
            Target { px: &mut px, stride: w as usize, area }.fill(&area, &Edges { x0: 100.0, y0: y, x1: 900.0, y1: y + 200.0 }, 9.0, 0xFF30_3040);
            px
        };
        let mut t = Tiles::default();
        t.resize((0, 0), (w, h));
        let size = |v: Vec<Area>| v.iter().map(|a| a.w() * a.h()).sum::<i32>();
        let all = |h| Area::new(0, 0, w, h);
        assert_eq!(size(t.changed(&all(h), &draw(50.0, h), w as usize)), w * h);
        assert_eq!(size(t.changed(&all(h), &draw(50.0, h), w as usize)), 0);
        let moved = size(t.changed(&all(h), &draw(53.0, h), w as usize));
        assert!(moved > 0 && moved < w * h / 10, "{moved}");
        t.resize((w, h), (w, h + 40));
        assert_eq!(size(t.changed(&all(h + 40), &draw(53.0, h + 40), w as usize)), w * 40);
        t.resize((w, h + 40), (w, h));
        assert_eq!(size(t.changed(&all(h), &draw(53.0, h), w as usize)), 0);
    }
}
