//! A small software rasteriser: rounded rectangles, outlines, thick lines, glyph masks and
//! pictures, in premultiplied BGRA. It knows nothing about the system it runs on.
//!
//! Direct2D would do the same work, but it brings a software GPU along, which takes several times
//! the memory of everything drawn here and redraws the whole window whenever something moves.

/// A rectangle of whole pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Area {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}
impl Area {
    pub const fn new(x0: i32, y0: i32, x1: i32, y1: i32) -> Area {
        Area { x0, y0, x1, y1 }
    }
    pub fn w(&self) -> i32 {
        self.x1 - self.x0
    }
    pub fn h(&self) -> i32 {
        self.y1 - self.y0
    }
    pub fn is_empty(&self) -> bool {
        self.x1 <= self.x0 || self.y1 <= self.y0
    }
    pub fn cut(&self, o: &Area) -> Area {
        Area { x0: self.x0.max(o.x0), y0: self.y0.max(o.y0), x1: self.x1.min(o.x1), y1: self.y1.min(o.y1) }
    }
    pub fn join(&self, o: &Area) -> Area {
        if self.is_empty() {
            return *o;
        }
        Area { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }
}

/// Edges in pixels, fractions included.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edges {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}
impl Edges {
    pub fn area(&self) -> Area {
        Area { x0: self.x0.floor() as i32, y0: self.y0.floor() as i32, x1: self.x1.ceil() as i32, y1: self.y1.ceil() as i32 }
    }
    fn inset(&self, d: f32) -> Edges {
        Edges { x0: self.x0 + d, y0: self.y0 + d, x1: self.x1 - d, y1: self.y1 - d }
    }
}

/// Pixels of one part of the window.
pub struct Target<'a> {
    pub px: &'a mut [u32],
    pub stride: usize,
    pub area: Area,
}

/// Coverage values of a shape, for example a glyph.
pub struct Mask {
    /// Relative to the point the glyph is drawn at.
    pub at: (i32, i32),
    pub w: i32,
    pub h: i32,
    pub data: Pixels,
}
pub enum Pixels {
    Alpha(Box<[u8]>),
    /// Premultiplied, for emoji.
    Color(Box<[u32]>),
}
impl Mask {
    pub fn bytes(&self) -> usize {
        self.w as usize * self.h as usize * if matches!(self.data, Pixels::Color(_)) { 4 } else { 1 } + size_of::<Mask>()
    }
}

pub fn premultiply(c: u32) -> u32 {
    let a = c >> 24;
    let f = |s: u32| ((c >> s & 255) * a + 127) / 255;
    a << 24 | f(16) << 16 | f(8) << 8 | f(0)
}
/// Multiplies all four channels by `k` of 256.
#[inline(always)]
fn times(c: u32, k: u32) -> u32 {
    let rb = ((c & 0x00FF_00FF) * k + 0x0080_0080) >> 8 & 0x00FF_00FF;
    let ag = ((c >> 8 & 0x00FF_00FF) * k + 0x0080_0080) & 0xFF00_FF00;
    rb | ag
}
#[inline(always)]
fn wide(v: u32) -> u32 {
    v + (v >> 7)
}
#[inline(always)]
pub fn over(d: u32, s: u32) -> u32 {
    s.wrapping_add(times(d, 256 - wide(s >> 24)))
}
#[inline(always)]
fn part(coverage: f32) -> u32 {
    wide((coverage.clamp(0.0, 1.0) * 255.0 + 0.5) as u32)
}

fn span(row: &mut [u32], c: u32) {
    if c >> 24 == 255 {
        row.fill(c);
    } else if c != 0 {
        blend(row, c, 256 - wide(c >> 24));
    }
}
/// `row = c + row * k / 256`, four pixels at a time where the processor can.
fn blend(row: &mut [u32], c: u32, k: u32) {
    #[cfg(target_arch = "x86_64")]
    let row = {
        use std::arch::x86_64::*;
        let (fours, rest) = row.as_chunks_mut::<4>();
        // SSE2 is part of every 64-bit processor, and `loadu`/`storeu` take any address.
        unsafe {
            let (zero, half) = (_mm_setzero_si128(), _mm_set1_epi16(128));
            let (k, c) = (_mm_set1_epi16(k as i16), _mm_set1_epi32(c as i32));
            for p in fours {
                let d = _mm_loadu_si128(p.as_ptr().cast());
                let lo = _mm_srli_epi16(_mm_add_epi16(_mm_mullo_epi16(_mm_unpacklo_epi8(d, zero), k), half), 8);
                let hi = _mm_srli_epi16(_mm_add_epi16(_mm_mullo_epi16(_mm_unpackhi_epi8(d, zero), k), half), 8);
                _mm_storeu_si128(p.as_mut_ptr().cast(), _mm_add_epi8(_mm_packus_epi16(lo, hi), c));
            }
        }
        rest
    };
    for d in row {
        *d = c.wrapping_add(times(*d, k));
    }
}

/// How much of a pixel a rounded rectangle covers.
#[inline(always)]
fn cover(e: &Edges, r: f32, x: i32, y: i32) -> f32 {
    let (l, t) = (x as f32, y as f32);
    let (cx, cy) = (l + 0.5, t + 0.5);
    let dx = (e.x0 + r - cx).max(cx - (e.x1 - r));
    let dy = (e.y0 + r - cy).max(cy - (e.y1 - r));
    if dx > 0.0 && dy > 0.0 {
        (r + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0)
    } else {
        (e.x1.min(l + 1.0) - e.x0.max(l)).clamp(0.0, 1.0) * (e.y1.min(t + 1.0) - e.y0.max(t)).clamp(0.0, 1.0)
    }
}

impl Target<'_> {
    fn row(&mut self, y: i32, x0: i32, x1: i32) -> &mut [u32] {
        let at = (y - self.area.y0) as usize * self.stride;
        &mut self.px[at + (x0 - self.area.x0) as usize..at + (x1 - self.area.x0) as usize]
    }
    pub fn clear(&mut self, c: u32) {
        let (a, c) = (self.area, premultiply(c));
        for y in a.y0..a.y1 {
            self.row(y, a.x0, a.x1).fill(c);
        }
    }

    /// Colours are 0xAARRGGBB, not premultiplied.
    pub fn fill(&mut self, clip: &Area, e: &Edges, radius: f32, color: u32) {
        let c = clip.cut(&self.area).cut(&e.area());
        let color = premultiply(color);
        if c.is_empty() || color == 0 {
            return;
        }
        let r = radius.min((e.x1 - e.x0) / 2.0).min((e.y1 - e.y0) / 2.0).max(0.0);
        for y in c.y0..c.y1 {
            let mid = y as f32 + 0.5;
            let inset = if mid < e.y0 + r || mid > e.y1 - r { r } else { 0.0 };
            let l = ((e.x0 + inset).ceil() as i32).clamp(c.x0, c.x1);
            let m = ((e.x1 - inset).floor() as i32).clamp(l, c.x1);
            let v = (e.y1.min(y as f32 + 1.0) - e.y0.max(y as f32)).clamp(0.0, 1.0);
            let row = self.row(y, c.x0, c.x1);
            for x in (c.x0..l).chain(m..c.x1) {
                let k = part(cover(e, r, x, y));
                if k > 0 {
                    let d = &mut row[(x - c.x0) as usize];
                    *d = over(*d, times(color, k));
                }
            }
            span(&mut row[(l - c.x0) as usize..(m - c.x0) as usize], if v >= 1.0 { color } else { times(color, part(v)) });
        }
    }

    /// An outline of `width` pixels inside the edges.
    pub fn border(&mut self, clip: &Area, e: &Edges, radius: f32, width: f32, color: u32) {
        let c = clip.cut(&self.area).cut(&e.area());
        let color = premultiply(color);
        if c.is_empty() || color == 0 {
            return;
        }
        let r = radius.min((e.x1 - e.x0) / 2.0).min((e.y1 - e.y0) / 2.0).max(0.0);
        let (inner, ri) = (e.inset(width), (r - width).max(0.0));
        let ring = |x: i32, y: i32| part(cover(e, r, x, y) - if inner.x1 > inner.x0 && inner.y1 > inner.y0 { cover(&inner, ri, x, y) } else { 0.0 });
        let band = r.max(width).ceil() + 1.0;
        for y in c.y0..c.y1 {
            let edge = (y as f32) < e.y0 + band || y as f32 + 1.0 > e.y1 - band;
            // Between the corners a row is the same everywhere: a line at the top and bottom, nothing elsewhere.
            let side = if edge { band } else { width.ceil() + 1.0 };
            let l = ((e.x0 + side).ceil() as i32).clamp(c.x0, c.x1);
            let m = ((e.x1 - side).floor() as i32).clamp(l, c.x1);
            let v = if edge && m > l { ring((l + m) / 2, y) } else { 0 };
            let row = self.row(y, c.x0, c.x1);
            for x in (c.x0..l).chain(m..c.x1) {
                let k = ring(x, y);
                if k > 0 {
                    let d = &mut row[(x - c.x0) as usize];
                    *d = over(*d, times(color, k));
                }
            }
            if v > 0 {
                span(&mut row[(l - c.x0) as usize..(m - c.x0) as usize], times(color, v));
            }
        }
    }

    /// A line with round ends.
    pub fn line(&mut self, clip: &Area, a: (f32, f32), b: (f32, f32), width: f32, color: u32) {
        let c = clip.cut(&self.area).cut(&line_area(a, b, width));
        let color = premultiply(color);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).max(1.0e-6);
        for y in c.y0..c.y1.max(c.y0) {
            if c.is_empty() {
                return;
            }
            let row = self.row(y, c.x0, c.x1);
            for (d, x) in row.iter_mut().zip(c.x0..) {
                let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                let t = ((px * dx + py * dy) / len).clamp(0.0, 1.0);
                let (qx, qy) = (px - dx * t, py - dy * t);
                let k = part(width / 2.0 + 0.5 - (qx * qx + qy * qy).sqrt());
                if k > 0 {
                    *d = over(*d, times(color, k));
                }
            }
        }
    }

    /// Draws a glyph with its origin at `(x, y)`. `curve` corrects coverage for the text colour.
    pub fn mask(&mut self, clip: &Area, m: &Mask, x: i32, y: i32, color: u32, curve: &[u8; 256]) {
        let (x, y) = (x + m.at.0, y + m.at.1);
        let c = clip.cut(&self.area).cut(&Area::new(x, y, x + m.w, y + m.h));
        if c.is_empty() {
            return;
        }
        let a = wide(color >> 24);
        let solid = premultiply(color | 0xFF00_0000);
        for v in c.y0..c.y1 {
            let from = ((v - y) * m.w) as usize;
            let cols = from + (c.x0 - x) as usize..from + (c.x1 - x) as usize;
            let row = self.row(v, c.x0, c.x1);
            match &m.data {
                Pixels::Alpha(p) => {
                    for (d, k) in row.iter_mut().zip(&p[cols]) {
                        if *k != 0 {
                            *d = over(*d, times(solid, (wide(curve[*k as usize] as u32) * a) >> 8));
                        }
                    }
                }
                Pixels::Color(p) => {
                    for (d, s) in row.iter_mut().zip(&p[cols]) {
                        if *s != 0 {
                            *d = over(*d, times(*s, a));
                        }
                    }
                }
            }
        }
    }

    /// Like [`Target::mask`], turned around `center`.
    pub fn mask_turned(&mut self, clip: &Area, m: &Mask, x: i32, y: i32, color: u32, curve: &[u8; 256], center: (f32, f32), turn: (f32, f32)) {
        let Pixels::Alpha(p) = &m.data else { return };
        let (x, y) = ((x + m.at.0) as f32, (y + m.at.1) as f32);
        let (sin, cos) = turn;
        let reach = [(x, y), (x + m.w as f32, y), (x, y + m.h as f32), (x + m.w as f32, y + m.h as f32)].iter().fold(0.0f32, |r, c| r.max((c.0 - center.0).hypot(c.1 - center.1))) + 1.0;
        let c = clip.cut(&self.area).cut(&Edges { x0: center.0 - reach, y0: center.1 - reach, x1: center.0 + reach, y1: center.1 + reach }.area());
        if c.is_empty() {
            return;
        }
        let a = wide(color >> 24);
        let solid = premultiply(color | 0xFF00_0000);
        let at = |u: i32, v: i32| if u >= 0 && v >= 0 && u < m.w && v < m.h { p[(v * m.w + u) as usize] as f32 } else { 0.0 };
        for v in c.y0..c.y1 {
            let row = self.row(v, c.x0, c.x1);
            for (d, u) in row.iter_mut().zip(c.x0..) {
                let (dx, dy) = (u as f32 + 0.5 - center.0, v as f32 + 0.5 - center.1);
                let (sx, sy) = (center.0 + dx * cos + dy * sin - x - 0.5, center.1 - dx * sin + dy * cos - y - 0.5);
                let (fx, fy) = (sx.floor(), sy.floor());
                let (tx, ty, u0, v0) = (sx - fx, sy - fy, fx as i32, fy as i32);
                let k = (at(u0, v0) * (1.0 - tx) + at(u0 + 1, v0) * tx) * (1.0 - ty) + (at(u0, v0 + 1) * (1.0 - tx) + at(u0 + 1, v0 + 1) * tx) * ty;
                if k > 0.5 {
                    *d = over(*d, times(solid, (wide(curve[(k + 0.5) as usize & 255] as u32) * a) >> 8));
                }
            }
        }
    }

    /// Copies an opaque picture of exactly the size it is shown at.
    pub fn picture(&mut self, clip: &Area, px: &[u32], w: i32, h: i32, x: i32, y: i32, opacity: f32) {
        let c = clip.cut(&self.area).cut(&Area::new(x, y, x + w, y + h));
        if c.is_empty() {
            return;
        }
        let k = part(opacity);
        for v in c.y0..c.y1 {
            let from = ((v - y) * w) as usize;
            let src = &px[from + (c.x0 - x) as usize..from + (c.x1 - x) as usize];
            for (d, s) in self.row(v, c.x0, c.x1).iter_mut().zip(src) {
                let s = *s | 0xFF00_0000;
                *d = if k >= 256 { s } else { over(*d, times(s, k)) };
            }
        }
    }
}

pub fn line_area(a: (f32, f32), b: (f32, f32), width: f32) -> Area {
    let r = width / 2.0 + 1.0;
    Edges { x0: a.0.min(b.0) - r, y0: a.1.min(b.1) - r, x1: a.0.max(b.0) + r, y1: a.1.max(b.1) + r }.area()
}

/// Resizes BGRA pixels. Shrinking averages, so that small text in a picture stays readable.
pub fn resize(src: &[u8], (sw, sh): (usize, usize), (dw, dh): (usize, usize)) -> Vec<u32> {
    // The weights of the source pixels for every target pixel along one axis.
    let axis = |from: usize, to: usize| -> Vec<(usize, Vec<f32>)> {
        let k = from as f32 / to as f32;
        (0..to)
            .map(|i| {
                let mid = (i as f32 + 0.5) * k - 0.5;
                let reach = k.max(1.0);
                let first = (mid - reach).ceil().max(0.0) as usize;
                let last = ((mid + reach).floor() as usize).min(from - 1);
                let w: Vec<f32> = (first..=last.max(first)).map(|s| (1.0 - (s as f32 - mid).abs() / reach).max(0.0)).collect();
                let sum: f32 = w.iter().sum::<f32>().max(1.0e-6);
                (first.min(from - 1), w.into_iter().map(|w| w / sum).collect())
            })
            .collect()
    };
    let (cols, rows) = (axis(sw, dw), axis(sh, dh));
    let mut out = Vec::with_capacity(dw * dh);
    let mut line = vec![[0f32; 3]; sw];
    for (y, wy) in &rows {
        line.fill([0.0; 3]);
        for (j, w) in wy.iter().enumerate() {
            let row = &src[(y + j) * sw * 4..][..sw * 4];
            for (l, s) in line.iter_mut().zip(row.as_chunks::<4>().0) {
                for i in 0..3 {
                    l[i] += s[i] as f32 * w;
                }
            }
        }
        out.extend(cols.iter().map(|(x, wx)| {
            let mut c = [0f32; 3];
            for (l, w) in line[*x..].iter().zip(wx) {
                for i in 0..3 {
                    c[i] += l[i] * w;
                }
            }
            let v = |i: usize| ((c[i] + 0.5) as u32).min(255);
            0xFF00_0000 | v(2) << 16 | v(1) << 8 | v(0)
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(w: i32, h: i32, f: impl Fn(&mut Target, &Area)) -> Vec<u32> {
        let area = Area::new(0, 0, w, h);
        let mut px = vec![0xFF00_0000; (w * h) as usize];
        f(&mut Target { px: &mut px, stride: w as usize, area }, &area);
        px
    }

    #[test]
    fn shapes_cover_what_they_should() {
        let e = Edges { x0: 2.0, y0: 2.0, x1: 18.0, y1: 12.0 };
        let p = draw(20, 14, |t, c| t.fill(c, &e, 5.0, 0xFFFF_FFFF));
        let at = |x: usize, y: usize| p[y * 20 + x] & 255;
        assert_eq!((at(10, 7), at(1, 7), at(18, 7), at(2, 2)), (255, 0, 0, 0));
        assert!(at(2, 7) > 240);
        // The area of a rectangle with rounded corners.
        let sum: u32 = p.iter().map(|v| v & 255).sum();
        assert!((sum as f32 / 255.0 - (160.0 - 25.0 * (4.0 - std::f32::consts::PI))).abs() < 2.0, "{sum}");
        let p = draw(20, 14, |t, c| t.border(c, &e, 5.0, 1.0, 0xFFFF_FFFF));
        let at = |x: usize, y: usize| p[y * 20 + x] & 255;
        assert_eq!((at(10, 2), at(10, 3), at(10, 11), at(10, 7)), (255, 0, 255, 0));
        assert!(at(2, 7) > 240 && at(17, 7) > 240 && at(4, 7) < 10);
    }

    /// Drawing in parts, as happens when only a piece of the window changed, gives the same picture.
    #[test]
    fn parts_make_the_whole() {
        let scene = |t: &mut Target| {
            let all = Area::new(0, 0, 64, 48);
            t.clear(0xCC20_2028);
            t.fill(&all, &Edges { x0: 3.3, y0: 4.7, x1: 60.2, y1: 40.1 }, 9.0, 0x40FF_FFFF);
            t.border(&all, &Edges { x0: 3.0, y0: 4.0, x1: 60.0, y1: 40.0 }, 9.0, 2.0, 0x8055_66FF);
            t.line(&Area::new(0, 10, 50, 30), (5.0, 8.0), (55.0, 35.0), 5.0, 0xA0FF_0000);
        };
        let render = |a: Area| {
            let mut px = vec![0; (a.w() * a.h()) as usize];
            scene(&mut Target { px: &mut px, stride: a.w() as usize, area: a });
            px
        };
        let whole = render(Area::new(0, 0, 64, 48));
        for (x, y) in [(0, 0), (32, 0), (0, 16), (32, 32), (16, 16)] {
            let part = render(Area::new(x, y, x + 32, y + 16));
            for v in 0..16 {
                let row = ((y + v) * 64 + x) as usize;
                assert_eq!(part[(v * 32) as usize..][..32], whole[row..][..32], "part {x},{y} row {v}");
            }
        }
    }

    #[test]
    fn blending_is_the_same_in_groups() {
        for c in [0x8055_66FFu32, 0x01FF_FFFF, 0xFE01_0203, 0x7F80_FF00] {
            let c = premultiply(c);
            let start: Vec<u32> = (0..23u32).map(|i| premultiply((i * 11) << 24 | i.wrapping_mul(0x01F3_5A7B) & 0xFF_FFFF)).collect();
            let mut row = start.clone();
            span(&mut row, c);
            assert_eq!(row, start.iter().map(|d| over(*d, c)).collect::<Vec<_>>());
        }
    }

    #[test]
    fn resizing_keeps_flat_colours() {
        let src: Vec<u8> = [10, 20, 30, 255].repeat(50 * 40);
        for size in [(20, 13), (75, 60), (50, 40)] {
            assert!(resize(&src, (50, 40), size).iter().all(|p| *p == 0xFF1E_140A), "{size:?}");
        }
    }
}
