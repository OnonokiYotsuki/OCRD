//! Geometry of text lines: from a probability map to rectangles.

pub use ocrd_core::layout::Quad;
use ocrd_core::ports::Image;

pub struct Map<'a> {
    /// Probabilities in 255ths.
    pub data: &'a [u8],
    pub w: usize,
    pub h: usize,
}

/// Settings published with the detection model.
const THRESHOLD: u8 = 51; // 0.2
const SCORE: f32 = 0.45;
const GROW: f32 = 1.4;

/// Finds the text lines in the detector's output: those it is sure of, and pieces of what may be
/// others, see [`confirm`].
pub fn lines(m: &Map) -> (Vec<Quad>, Vec<Quad>) {
    let mut seen = vec![false; m.w * m.h];
    let mut stack = Vec::new();
    let (mut out, mut faint) = (Vec::new(), Vec::new());
    for start in 0..seen.len() {
        if seen[start] || m.data[start] <= THRESHOLD {
            continue;
        }
        // Leftmost and rightmost pixel per row are enough for the hull.
        let first = start / m.w;
        let mut rows: Vec<(usize, usize)> = Vec::new();
        seen[start] = true;
        stack.push(start);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % m.w, i / m.w);
            // The scan goes top down, so no pixel lies above the first row.
            let r = y - first;
            if rows.len() <= r {
                rows.resize(r + 1, (usize::MAX, 0));
            }
            rows[r] = (rows[r].0.min(x), rows[r].1.max(x));
            for (dx, dy) in [(-1i32, -1i32), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx >= m.w as i32 || ny >= m.h as i32 {
                    continue;
                }
                let n = ny as usize * m.w + nx as usize;
                if !seen[n] && m.data[n] > THRESHOLD {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        let Some(q) = rectangle(&rows, first) else { continue };
        let sure = q.w.min(q.h) >= 3.0 && score(m, &q) >= SCORE;
        let d = q.w * q.h * GROW / (2.0 * (q.w + q.h));
        if sure { &mut out } else { &mut faint }.push(Quad { w: q.w + 2.0 * d, h: q.h + 2.0 * d, ..q });
    }
    (out, faint)
}

/// Mean probability inside a rectangle.
fn score(m: &Map, q: &Quad) -> f32 {
    let (nx, ny) = ((q.w.ceil() as usize).clamp(1, 400), (q.h.ceil() as usize).clamp(1, 60));
    let mut sum = 0.0;
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = q.at((i as f32 + 0.5) / nx as f32, (j as f32 + 0.5) / ny as f32);
            let (x, y) = ((x as usize).min(m.w - 1), (y as usize).min(m.h - 1));
            sum += m.data[y * m.w + x] as f32 / 255.0;
        }
    }
    sum / (nx * ny) as f32
}

/// Smallest rectangle around a component, given the extent of each of its rows.
fn rectangle(rows: &[(usize, usize)], top: usize) -> Option<Quad> {
    let mut p: Vec<(f32, f32)> = Vec::with_capacity(rows.len() * 4);
    for (r, (a, b)) in rows.iter().enumerate().filter(|(_, r)| r.0 != usize::MAX) {
        for y in [top + r, top + r + 1] {
            p.push((*a as f32, y as f32));
            p.push((*b as f32 + 1.0, y as f32));
        }
    }
    let hull = hull(p);
    if hull.len() < 3 {
        return None;
    }
    let fit = |angle: f32| {
        let (s, c) = angle.sin_cos();
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for (x, y) in &hull {
            let (u, v) = (x * c + y * s, y * c - x * s);
            (lo, hi) = ((lo.0.min(u), lo.1.min(v)), (hi.0.max(u), hi.1.max(v)));
        }
        let (u, v) = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
        Quad { cx: u * c - v * s, cy: u * s + v * c, w: hi.0 - lo.0, h: hi.1 - lo.1, angle }
    };
    let upright = fit(0.0);
    let best = (0..hull.len())
        .map(|i| {
            let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
            // Any side will do; bring its direction into ±45°.
            let mut t = (b.1 - a.1).atan2(b.0 - a.0);
            while t > std::f32::consts::FRAC_PI_4 {
                t -= std::f32::consts::FRAC_PI_2;
            }
            while t < -std::f32::consts::FRAC_PI_4 {
                t += std::f32::consts::FRAC_PI_2;
            }
            fit(t)
        })
        .min_by(|a, b| (a.w * a.h).total_cmp(&(b.w * b.h)))?;
    // Text on a screen is straight; do not tilt because of a ragged outline.
    Some(if best.w * best.h * 1.15 > upright.w * upright.h { upright } else { best })
}

/// Completes long lines of small text. The network grows unsure in the middle of them, and then a
/// part is missing at one end. Whether a line goes on can be seen in the picture itself: strokes
/// like those of the part that was found follow at the usual distance, with quiet ground above and
/// below them.
pub fn complete(img: &Image, lines: &mut Vec<Quad>) {
    let mut i = 0;
    while i < lines.len() {
        i = grow(img, lines, i) + 1;
    }
}

/// Completes one line, and returns its new place in the list.
fn grow(img: &Image, lines: &mut Vec<Quad>, mut i: usize) -> usize {
    let q = lines[i];
    let band = Band::of(img, &q).filter(|_| !q.tall() && q.angle.abs() < 0.2);
    for right in [false, true] {
        while let Some(band) = &band {
            let (from, to) = band.along(&lines[i]);
            let edge = if right { to } else { from };
            let (end, next) = band.follow(edge, lines, i, right);
            // An icon or a mark beside the text is shorter than this.
            if (end - edge).abs() < 2.5 * q.h {
                break;
            }
            // What was found of the rest belongs to the same line.
            let rest = next.map(|j| (j, band.along(&lines[j]))).filter(|(_, (a, b))| if right { a - end } else { end - b } < 0.6 * q.h);
            let (from, to) = match (right, rest) {
                (true, Some((_, (_, b)))) => (from, b),
                (true, None) => (from, end + 0.2 * q.h),
                (false, Some((_, (a, _)))) => (a, to),
                (false, None) => (end - 0.2 * q.h, to),
            };
            let (mid, (s, c)) = ((from + to) / 2.0, q.angle.sin_cos());
            lines[i] = Quad { cx: q.cx + mid * c, cy: q.cy + mid * s, w: to - from, ..q };
            let Some((j, _)) = rest else { break };
            lines.remove(j);
            i -= (j < i) as usize;
        }
    }
    i
}

/// Adds the lines the network only had an inkling of, if the picture shows a line of text there:
/// strokes in a row that is long compared to its height, with quiet ground above and below.
/// Small text beside large headings gets lost otherwise.
pub fn confirm(img: &Image, mut faint: Vec<Quad>, lines: &mut Vec<Quad>) {
    faint.retain(|q| !q.tall() && q.angle.abs() < 0.2);
    faint.sort_by(|a, b| b.w.total_cmp(&a.w));
    faint.truncate(200);
    for q in faint {
        let covers = |o: &Quad| {
            let (x, y) = (q.cx - o.cx, q.cy - o.cy);
            let (s, c) = o.angle.sin_cos();
            (x * c + y * s).abs() < o.w / 2.0 && (y * c - x * s).abs() < o.h / 2.0
        };
        if lines.iter().any(covers) {
            continue;
        }
        let Some(q) = Band::of(img, &q).and_then(|b| b.height()) else { continue };
        let before = lines.clone();
        lines.push(q);
        let i = lines.len() - 1;
        let i = grow(img, lines, i);
        if !Band::of(img, &lines[i]).is_some_and(|b| b.text()) {
            *lines = before;
        }
    }
}

/// The row of pixels in which a line lies, all across the picture.
struct Band<'a> {
    img: &'a Image,
    q: Quad,
    /// Brightness of the ground, and how much of a difference makes a stroke.
    ground: i32,
    stroke: i32,
}
impl Band<'_> {
    fn of<'a>(img: &'a Image, q: &Quad) -> Option<Band<'a>> {
        let mut b = Band { img, q: *q, ground: 0, stroke: 0 };
        // Most pixels of a line belong to its ground.
        let mut seen = [0u32; 32];
        let (from, to) = (-(q.w / 2.0) as i32, (q.w / 2.0) as i32);
        for x in from..to {
            b.column(x, 1.0).for_each(|v| seen[v as usize / 8] += 1);
        }
        let most = (0..32).max_by_key(|i| seen[*i])?;
        b.ground = most as i32 * 8 + 4;
        let mut ink: Vec<i32> = (from..to).map(|x| b.ink(x)).collect();
        if ink.is_empty() {
            return None;
        }
        ink.sort_unstable();
        b.stroke = ink[ink.len() * 3 / 4] / 2;
        (b.stroke > 12).then_some(b)
    }
    /// Brightness of the pixels at a distance from the centre of the line, over a part of its height.
    fn column(&self, x: i32, part: f32) -> impl Iterator<Item = i32> {
        let (s, c) = self.q.angle.sin_cos();
        let n = ((self.q.h * part) as i32).max(1);
        let (x, w, h) = (x as f32, self.img.width as i32, self.img.height as i32);
        (0..n).filter_map(move |i| {
            let y = (i as f32 + 0.5) - n as f32 / 2.0;
            let (px, py) = ((self.q.cx + x * c - y * s) as i32, (self.q.cy + x * s + y * c) as i32);
            let p = self.img.bgra.get(((py * w + px) * 4) as usize..).filter(|_| px >= 0 && py >= 0 && px < w && py < h)?;
            Some(brightness(p))
        })
    }
    fn ink(&self, x: i32) -> i32 {
        self.column(x, 0.7).map(|v| (v - self.ground).abs()).max().unwrap_or(0)
    }
    /// The same line with the height its strokes really have in the picture. The network is unsure
    /// of that too when it is unsure of the line.
    fn height(&self) -> Option<Quad> {
        let q = Quad { angle: 0.0, ..self.q };
        let (from, to) = ((q.cx - q.w / 2.0).max(0.0) as usize, ((q.cx + q.w / 2.0) as usize).min(self.img.width as usize));
        let row = |y: i32| -> bool {
            let Some(p) = usize::try_from(y).ok().filter(|y| *y < self.img.height as usize).and_then(|y| self.img.bgra.get((y * self.img.width as usize + from) * 4..(y * self.img.width as usize + to) * 4)) else { return false };
            p.as_chunks::<4>().0.iter().any(|p| (brightness(p) - self.ground).abs() > self.stroke)
        };
        let far = (q.h * 1.5) as i32 + 4;
        let end = |step: i32| (1..far).map(|i| q.cy as i32 + i * step).find(|y| !row(*y) && !row(*y + step));
        let (top, bottom) = (end(-1)? + 1, end(1)?);
        // The boxes of the network are that much higher than the strokes.
        let h = (bottom - top) as f32 * 1.35;
        (h >= 9.0).then_some(Quad { cy: (top + bottom) as f32 / 2.0, h, ..q })
    }
    /// Whether this looks like a line of text rather than a bar, a frame or an icon.
    fn text(&self) -> bool {
        let (from, to) = (-(self.q.w / 2.0) as i32, (self.q.w / 2.0) as i32);
        let ink = (from..to).filter(|x| self.ink(*x) > self.stroke).count() as f32 / (to - from).max(1) as f32;
        self.q.w > 4.0 * self.q.h && (0.35..0.97).contains(&ink)
    }
    /// Where another line begins and ends in this row, if it lies in it.
    fn along(&self, o: &Quad) -> (f32, f32) {
        let mid = (o.cx - self.q.cx) * self.q.angle.cos() + (o.cy - self.q.cy) * self.q.angle.sin();
        (mid - o.w / 2.0, mid + o.w / 2.0)
    }
    fn holds(&self, o: &Quad) -> bool {
        let (s, c) = self.q.angle.sin_cos();
        ((o.cy - self.q.cy) * c - (o.cx - self.q.cx) * s).abs() < self.q.h * 0.4
    }
    /// How far the strokes go on from an edge, and the line that comes next if they reach one.
    fn follow(&self, edge: f32, lines: &[Quad], me: usize, right: bool) -> (f32, Option<usize>) {
        let (step, h) = (if right { 1 } else { -1 }, self.q.h);
        let near = |(a, b): (f32, f32)| if right { a - edge } else { edge - b };
        let next = lines.iter().enumerate().filter(|(j, o)| *j != me && self.holds(o)).map(|(j, o)| (j, near(self.along(o)))).filter(|(_, d)| *d > -h).min_by(|a, b| a.1.total_cmp(&b.1));
        let limit = next.map_or(f32::MAX, |n| n.1.max(0.0));
        let (mut x, mut last, mut loud, mut n) = (edge as i32, edge as i32, 0, 0);
        while ((x - edge as i32).abs() as f32) < limit && ((x - last).abs() as f32) < 0.9 * h {
            let mut all = self.column(x, 1.15).peekable();
            let Some(top) = all.peek().copied() else { break };
            let bottom = all.last().unwrap_or(top);
            // Something taller than a line goes on here, such as a picture or a frame.
            loud += ((top - self.ground).abs() > self.stroke || (bottom - self.ground).abs() > self.stroke) as i32;
            n += 1;
            if self.ink(x) > self.stroke {
                last = x;
            }
            x += step;
        }
        if loud * 8 > n {
            return (edge, None);
        }
        let reached = ((x - edge as i32).abs() as f32) >= limit;
        (last as f32, next.filter(|_| reached).map(|n| n.0))
    }
}

fn brightness(p: &[u8]) -> i32 {
    (p[0] as i32 * 29 + p[1] as i32 * 150 + p[2] as i32 * 77) >> 8
}

fn hull(mut p: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    p.dedup();
    let mut out: Vec<(f32, f32)> = Vec::new();
    for pass in 0..2 {
        let base = out.len();
        let it: Box<dyn Iterator<Item = &(f32, f32)>> = if pass == 0 { Box::new(p.iter()) } else { Box::new(p.iter().rev()) };
        for c in it {
            while out.len() >= base + 2 {
                let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
                if (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0) > 0.0 {
                    break;
                }
                out.pop();
            }
            out.push(*c);
        }
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(w: usize, h: usize, inside: impl Fn(f32, f32) -> bool) -> Vec<u8> {
        (0..w * h).map(|i| if inside((i % w) as f32 + 0.5, (i / w) as f32 + 0.5) { 230 } else { 0 }).collect()
    }
    /// A picture with vertical strokes from `x0` to `x1` in a line around `y`, 12 pixels high.
    fn strokes(img: &mut Image, y: usize, x0: usize, x1: usize) {
        for (x, y) in (x0..x1).step_by(4).flat_map(|x| (y - 6..y + 6).map(move |y| (x, y))) {
            let at = (y * img.width as usize + x) * 4;
            img.bgra[at..at + 8].fill(30);
        }
    }
    #[test]
    fn completes_lines_and_leaves_the_rest_alone() {
        let white = || Image { width: 800, height: 60, bgra: vec![250; 800 * 60 * 4] };
        let q = |x0: f32, x1: f32| Quad { cx: (x0 + x1) / 2.0, cy: 30.0, w: x1 - x0, h: 18.0, angle: 0.0 };
        let ends = |img: &Image, mut l: Vec<Quad>| {
            complete(img, &mut l);
            l.iter().map(|q| ((q.cx - q.w / 2.0).round() as i32, (q.cx + q.w / 2.0).round() as i32)).collect::<Vec<_>>()
        };
        // The first half is missing, then the middle, then both ends.
        let mut img = white();
        strokes(&mut img, 30, 20, 700);
        assert_eq!(ends(&img, vec![q(400.0, 704.0)]), [(16, 704)]);
        assert_eq!(ends(&img, vec![q(16.0, 200.0), q(500.0, 704.0)]), [(16, 704)]);
        assert_eq!(ends(&img, vec![q(500.0, 704.0), q(16.0, 200.0)]), [(16, 704)]);
        assert_eq!(ends(&img, vec![q(300.0, 400.0)]).len(), 1);
        // Another text at some distance, and a mark beside the line.
        let mut img = white();
        strokes(&mut img, 30, 20, 300);
        strokes(&mut img, 30, 340, 500);
        strokes(&mut img, 30, 510, 530);
        assert_eq!(ends(&img, vec![q(16.0, 304.0), q(336.0, 504.0)]), [(16, 304), (336, 504)]);
        // A picture beside the line is taller than the line.
        let mut img = white();
        strokes(&mut img, 30, 20, 300);
        (12..48).step_by(12).for_each(|y| strokes(&mut img, y, 306, 500));
        assert_eq!(ends(&img, vec![q(16.0, 304.0)]), [(16, 304)]);
    }
    #[test]
    fn confirms_faint_lines_by_the_picture() {
        let white = || Image { width: 800, height: 60, bgra: vec![250; 800 * 60 * 4] };
        let q = |x0: f32, x1: f32| Quad { cx: (x0 + x1) / 2.0, cy: 31.0, w: x1 - x0, h: 9.0, angle: 0.0 };
        let found = |img: &Image, faint: Vec<Quad>, mut l: Vec<Quad>| {
            confirm(img, faint, &mut l);
            l.iter().map(|q| ((q.cx - q.w / 2.0).round() as i32, (q.cx + q.w / 2.0).round() as i32, q.h.round() as i32)).collect::<Vec<_>>()
        };
        // Two pieces of one line, which is 12 pixels high.
        let mut img = white();
        strokes(&mut img, 30, 20, 700);
        let l = found(&img, vec![q(100.0, 160.0), q(300.0, 340.0)], vec![]);
        assert!(l.len() == 1 && (l[0].0 - 18).abs() < 4 && (l[0].1 - 701).abs() < 4 && l[0].2 == 16, "{l:?}");
        // It is known already.
        assert_eq!(found(&img, vec![q(100.0, 160.0)], vec![q(16.0, 704.0)]).len(), 1);
        // Nothing, an icon, and a solid bar.
        assert_eq!(found(&white(), vec![q(100.0, 160.0)], vec![]), []);
        let mut img = white();
        strokes(&mut img, 30, 100, 124);
        (24..36).flat_map(|y| (300..600).map(move |x| (y * 800 + x) * 4)).for_each(|at| img.bgra[at..at + 4].fill(30));
        assert_eq!(found(&img, vec![q(100.0, 124.0), q(290.0, 500.0)], vec![]), []);
    }
    #[test]
    fn finds_straight_and_tilted_lines() {
        let d = map(200, 60, |x, y| (20.0..120.0).contains(&x) && (10.0..20.0).contains(&y) || (30.0..90.0).contains(&x) && (40.0..52.0).contains(&y));
        let (q, _) = lines(&Map { data: &d, w: 200, h: 60 });
        assert_eq!(q.len(), 2);
        assert_eq!((q[0].cx, q[0].cy, q[0].angle), (70.0, 15.0, 0.0));
        assert!(q[0].w > 100.0 && q[0].h > 10.0 && q[0].h < 30.0);

        let (s, c) = 0.2f32.sin_cos();
        let d = map(200, 120, |x, y| {
            let (x, y) = (x - 100.0, y - 60.0);
            (x * c + y * s).abs() < 70.0 && (y * c - x * s).abs() < 6.0
        });
        let (q, _) = lines(&Map { data: &d, w: 200, h: 120 });
        assert_eq!(q.len(), 1);
        assert!((q[0].angle - 0.2).abs() < 0.03 && (q[0].cx - 100.0).abs() < 1.5, "{q:?}");
    }
}
