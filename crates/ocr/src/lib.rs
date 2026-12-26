//! Offline text recognition with the PP-OCRv6 models: one network finds the lines, another
//! reads them. Pure Rust, so it runs wherever the rest of the core does.
pub mod shape;

use ocrd_core::layout::Reading;
use ocrd_core::ports::Image;
use ocrd_core::text;
use rayon::prelude::*;
use rten::{Model, NodeId, ValueOrView};
use rten_tensor::NdTensor;
use rten_tensor::prelude::*;
use shape::{Map, Quad};
use std::path::{Path, PathBuf};

pub struct Reader {
    dir: PathBuf,
    keys: PathBuf,
    find: Model,
}

/// The second network. It is loaded when the first has done its work and is gone.
struct Letters {
    net: Model,
    /// Where the network has understood the picture and only has to name the characters.
    middle: NodeId,
    end: NodeId,
    /// What its classes stand for; class 0 means "nothing here".
    keys: Vec<String>,
}

/// Height of the strips the reading network expects.
const STRIP: usize = 48;
/// Captures larger than this are scaled down before looking for lines.
const LARGEST: f32 = 1920.0;
/// Small captures are enlarged up to about this many pixels. They often hold small text, and up to
/// here that costs little time.
const PLENTY: f32 = 450_000.0;
/// Pixels the first network sees at a time. It needs about 140 bytes of working memory for each,
/// so a whole screen in one piece would take 300 MB.
const PIECE: usize = 450_000;
/// How far pieces overlap on each side: enough for the lines at the cut to be whole in one of them.
const MARGIN: usize = 32;
/// Width of all strips that are read at the same time.
const AT_ONCE: usize = 4800;
/// Positions that are named at the same time. Each needs 18,710 probabilities, one for every
/// character, so all of them together would take far more memory than everything else.
const NAMED: usize = 128;

impl Reader {
    /// Needs `find.onnx` and `read.onnx`, and loads the first. `keys` is the list of characters,
    /// which is the same for models of all sizes.
    pub fn open(dir: &Path, keys: &Path) -> Result<Reader, String> {
        Ok(Reader { find: load(dir, "find.onnx")?, dir: dir.into(), keys: keys.into() })
    }

    /// All text of a picture in reading order, and the share of lines it could not make out.
    /// `screen` is the scale factor of the screen it was taken from.
    pub fn text(self, img: &Image, screen: f32) -> Result<(Reading, f32), String> {
        let mut places = self.places(img, screen)?;
        let Reader { dir, keys, find } = self;
        drop(find);
        if places.is_empty() {
            return Ok(Default::default());
        }
        let letters = Letters::open(&dir, &keys)?;
        // Strips of similar width go together, so that nobody waits long for the last one.
        places.sort_by_key(width);
        let mut traits = vec![];
        let mut rest = &places[..];
        while !rest.is_empty() {
            let mut sum = 0;
            let n = rest.iter().take_while(|q| { sum += width(q); sum <= AT_ONCE }).count().max(1);
            let (now, later) = rest.split_at(n);
            traits.extend(rten::thread_pool().run(|| now.par_iter().map(|q| letters.look(img, *q)).collect::<Result<Vec<_>, _>>())?);
            rest = later;
        }
        let found: Vec<(Quad, String)> = letters.name(&traits)?.into_iter().zip(&places).filter_map(|(text, place)| Some((*place, text?))).collect();
        let (at, texts): (Vec<Quad>, Vec<String>) = found.into_iter().unzip();
        Ok((Reading::of(&at, &texts), 1.0 - at.len() as f32 / places.len() as f32))
    }

    /// Where the lines are.
    pub fn places(&self, img: &Image, screen: f32) -> Result<Vec<Quad>, String> {
        if img.width < 4 || img.height < 4 {
            return Ok(vec![]);
        }
        let (w, h) = (img.width as f32, img.height as f32);
        // On a screen with large text, a smaller picture shows all there is to find.
        let screen = screen.clamp(1.0, 4.0);
        let k = (PLENTY / (w * h)).sqrt().clamp((1.25 / screen).min(1.0), (2.0 / screen).max(1.0)).min((736.0 / w.min(h)).max(1.0)).min(LARGEST / w.max(h));
        let to = |v: f32| ((v * k / 32.0).round().max(1.0) * 32.0) as usize;
        let (tw, th) = (to(w), to(h));
        let (sx, sy) = (w / tw as f32, h / th as f32);
        // How probable it is that a pixel belongs to text, in 255ths.
        let mut map = vec![0u8; tw * th];
        for (y0, y1, top, bottom) in pieces(tw, th) {
            let m = self.find(img, y0, (tw, y1 - y0), (sx, sy))?;
            let m = m.nd_view::<2>();
            for y in top..bottom {
                for (x, v) in map[y * tw..][..tw].iter_mut().enumerate() {
                    *v = (m[[y - y0, x]] * 255.0 + 0.5) as u8;
                }
            }
        }
        let (mut lines, mut faint) = shape::lines(&Map { data: &map, w: tw, h: th });
        for q in lines.iter_mut().chain(&mut faint) {
            *q = Quad { cx: q.cx * sx, cy: q.cy * sy, w: q.w * sx, h: q.h * sy, ..*q };
        }
        shape::complete(img, &mut lines);
        shape::confirm(img, faint, &mut lines);
        Ok(lines)
    }

    /// Runs the first network on the rows of the scaled picture from `y0` on.
    fn find(&self, img: &Image, y0: usize, (w, h): (usize, usize), (sx, sy): (f32, f32)) -> Result<NdTensor<f32, 2>, String> {
        let mut x = NdTensor::<f32, 4>::zeros([1, 3, h, w]);
        let data = x.data_mut().ok_or("layout")?;
        let (mean, std) = ([0.485, 0.456, 0.406], [0.229, 0.224, 0.225]);
        let (b, rest) = data.split_at_mut(w * h);
        let (g, r) = rest.split_at_mut(w * h);
        b.par_chunks_mut(w).zip(g.par_chunks_mut(w)).zip(r.par_chunks_mut(w)).enumerate().for_each(|(y, ((b, g), r))| {
            for x in 0..w {
                let p = sample(img, (x as f32 + 0.5) * sx, ((y0 + y) as f32 + 0.5) * sy, sx.max(sy));
                for (c, to) in [&mut b[x], &mut g[x], &mut r[x]].into_iter().enumerate() {
                    *to = (p[c] / 255.0 - mean[c]) / std[c];
                }
            }
        });
        let out: NdTensor<f32, 4> = self.find.run_one(ValueOrView::from(x.view()), None).map_err(|e| e.to_string())?.try_into().map_err(|_| "unexpected output")?;
        if out.shape() != [1, 1, h, w] {
            return Err(format!("the first network answered with {:?}", out.shape()));
        }
        Ok(out.into_shape([h, w]))
    }
}

fn load(dir: &Path, name: &str) -> Result<Model, String> {
    Model::load_file(dir.join(name)).map_err(|e| format!("{name}: {e}"))
}

impl Letters {
    fn open(dir: &Path, keys: &Path) -> Result<Letters, String> {
        let net = load(dir, "read.onnx")?;
        let keys = std::fs::read_to_string(keys).map_err(|e| format!("keys.txt: {e}"))?;
        let mut keys: Vec<String> = std::iter::once("").chain(keys.trim_end_matches('\n').split('\n')).map(String::from).collect();
        keys.push(" ".into());
        let middle = net.find_node("p2o.pd_op.squeeze.0.0").ok_or("read.onnx is not the expected network")?;
        let end = *net.output_ids().first().ok_or("read.onnx has no output")?;
        Ok(Letters { net, middle, end, keys })
    }

    /// Runs the network on one line up to the point where only the characters need their names.
    /// Returns the traits of each position (8 pixels).
    fn look(&self, img: &Image, q: Quad) -> Result<NdTensor<f32, 2>, String> {
        // Columns of upright characters are read lying on their side.
        let tall = q.tall();
        let short = if tall { q.w } else { q.h };
        let (w, full) = (strip(&q), width(&q));
        let step = short / STRIP as f32;
        let mut x = NdTensor::<f32, 4>::zeros([1, 3, STRIP, full]);
        let data = x.data_mut().ok_or("layout")?;
        for y in 0..STRIP {
            for i in 0..w {
                let (u, v) = ((i as f32 + 0.5) / w as f32, (y as f32 + 0.5) / STRIP as f32);
                let (px, py) = if tall { q.at(1.0 - v, u) } else { q.at(u, v) };
                let p = sample(img, px, py, step);
                for c in 0..3 {
                    data[(c * STRIP + y) * full + i] = p[c] / 127.5 - 1.0;
                }
            }
        }
        let input = *self.net.input_ids().first().ok_or("read.onnx has no input")?;
        let [out] = self.net.run_n(vec![(input, ValueOrView::from(x.view()))], [self.middle], None).map_err(|e| e.to_string())?;
        let out: NdTensor<f32, 3> = out.try_into().map_err(|_| "unexpected output")?;
        let [_, traits, positions] = out.shape();
        Ok(NdTensor::from_data([positions, traits], out.permuted([0, 2, 1]).to_vec()))
    }

    /// Names the characters of all lines. `None` for lines that make no sense.
    fn name(&self, lines: &[NdTensor<f32, 2>]) -> Result<Vec<Option<String>>, String> {
        let all: Vec<f32> = lines.iter().flat_map(|l| l.data().unwrap_or_default()).copied().collect();
        let traits = lines.first().map_or(1, |l| l.size(1).max(1));
        let mut found: Vec<(usize, f32)> = Vec::with_capacity(all.len() / traits);
        for part in all.chunks(NAMED * traits) {
            let x = NdTensor::from_data([1, part.len() / traits, traits], part.to_vec());
            let x = x.permuted([0, 2, 1]);
            let [out] = self.net.run_n(vec![(self.middle, ValueOrView::from(x))], [self.end], None).map_err(|e| e.to_string())?;
            let out: NdTensor<f32, 3> = out.try_into().map_err(|_| "unexpected output")?;
            let classes = out.shape()[2];
            if classes != self.keys.len() {
                return Err(format!("keys.txt has {} entries, the network {classes}", self.keys.len()));
            }
            found.par_extend(out.data().ok_or("layout")?.par_chunks(classes).map(|row| {
                row.iter().copied().enumerate().fold((0, f32::MIN), |a, b| if b.1 > a.1 { b } else { a })
            }));
        }
        let mut rest = &found[..];
        Ok(lines.iter().map(|l| {
            let (now, later) = rest.split_at(l.size(0));
            rest = later;
            let (mut s, mut last, mut sum, mut n) = (String::new(), 0, 0.0, 0);
            for (best, top) in now.iter().copied() {
                // A character fills several positions in a row; double ones have a gap between.
                if best != 0 && best != last {
                    s.push_str(&self.keys[best]);
                    (sum, n) = (sum + top, n + 1);
                }
                last = best;
            }
            let s = text::tighten_cjk(s.trim());
            (n > 0 && sum / n as f32 > 0.5 && !s.is_empty()).then_some(s)
        }).collect())
    }
}

/// Length of a line when it is brought to the height of a strip.
fn strip(q: &Quad) -> usize {
    let (long, short) = if q.tall() { (q.h, q.w) } else { (q.w, q.h) };
    ((STRIP as f32 * long / short).ceil() as usize).clamp(8, 3200)
}
/// The same with the space the network wants behind it.
fn width(q: &Quad) -> usize {
    strip(q).next_multiple_of(8).max(320)
}

/// First and last row of a piece, and the part of it that counts.
type Span = (usize, usize, usize, usize);
/// Divides a picture into overlapping pieces from top to bottom. A cut from top to bottom would go
/// through the lines, and the network overlooks parts of lines it does not see as a whole.
fn pieces(w: usize, h: usize) -> Vec<Span> {
    let side = |n: usize| (h.div_ceil(n) + if n > 1 { 2 * MARGIN } else { 0 }).next_multiple_of(32).min(h);
    let n = (1..=16).find(|n| w * side(*n) <= PIECE).unwrap_or(16);
    let size = side(n);
    let starts: Vec<usize> = (0..n).map(|i| if n == 1 { 0 } else { (h - size) * i / (n - 1) / 32 * 32 }).collect();
    // Neighbours share their overlap evenly.
    let edge = |i: usize| (starts[i - 1] + size + starts[i]) / 2;
    (0..n).map(|i| (starts[i], starts[i] + size, if i == 0 { 0 } else { edge(i) }, if i == n - 1 { h } else { edge(i + 1) })).collect()
}

/// Colour (blue, green, red) around a point. `step` is the distance to the next sample; when the
/// picture shrinks, everything in between is averaged so that thin strokes survive.
fn sample(img: &Image, x: f32, y: f32, step: f32) -> [f32; 3] {
    let n = (step.ceil() as usize).clamp(1, 8);
    let mut sum = [0.0; 3];
    for j in 0..n {
        for i in 0..n {
            let at = |v: f32, k: usize| v + ((k as f32 + 0.5) / n as f32 - 0.5) * step.max(1.0) * if n > 1 { 1.0 } else { 0.0 } - 0.5;
            let (px, py) = (at(x, i).clamp(0.0, img.width as f32 - 1.0), at(y, j).clamp(0.0, img.height as f32 - 1.0));
            let (x0, y0) = (px as usize, py as usize);
            let (fx, fy) = (px - x0 as f32, py - y0 as f32);
            let (x1, y1) = ((x0 + 1).min(img.width as usize - 1), (y0 + 1).min(img.height as usize - 1));
            let row = img.width as usize * 4;
            for (c, s) in sum.iter_mut().enumerate() {
                let p = |x: usize, y: usize| img.bgra[y * row + x * 4 + c] as f32;
                *s += (p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx) * (1.0 - fy) + (p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx) * fy;
            }
        }
    }
    sum.map(|s| s / (n * n) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_cover_everything_once() {
        for (w, h) in (1..=60).flat_map(|w| (1..=60).map(move |h| (w * 32, h * 32))) {
            let rows = pieces(w, h);
            assert!((rows[0].1 - rows[0].0) * w <= PIECE, "{w} x {h}");
            assert_eq!((rows[0].2, rows[rows.len() - 1].3), (0, h));
            for s in rows.iter() {
                assert!(s.0 <= s.2 && s.2 < s.3 && s.3 <= s.1 && s.1 <= h && s.0 % 32 == 0 && (s.1 - s.0) % 32 == 0);
                // Nothing near a cut is taken from the rim of a piece. Cuts lie on multiples of 32,
                // which can take up to half of the margin.
                assert!((s.0 == 0 || s.2 - s.0 >= MARGIN / 2) && (s.1 == h || s.1 - s.3 >= MARGIN / 2), "{w} x {h}: {s:?}");
            }
            assert!(rows.windows(2).all(|p| p[0].3 == p[1].2));
        }
    }
}
