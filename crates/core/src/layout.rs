//! Which lines of a text belong together. A line that ends because the next word did not fit
//! continues in the next one; entries of a list, menus and messages in a chat do not.
use crate::text::{even_gaps, glue, is_cjk};

/// What recognition found in a picture.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reading {
    /// Every line as it is on the screen.
    pub lines: String,
    /// The same with the lines of each paragraph joined.
    pub paragraphs: String,
}

/// One line of a picture.
#[derive(Debug, Clone, Default)]
pub struct Row {
    pub text: String,
    /// Left, top, right, bottom. For columns of upright characters: as if the picture lay on its side.
    pub at: [f32; 4],
    /// A column of upright characters.
    pub upright: bool,
    /// Made of pieces with wide gaps in between, like the row of a table.
    pub apart: bool,
}

/// A possibly tilted rectangle around one line of text. `w` runs along the text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quad {
    pub cx: f32,
    pub cy: f32,
    pub w: f32,
    pub h: f32,
    /// Radians, clockwise on screen.
    pub angle: f32,
}

impl Quad {
    /// Screen position of a point given in fractions of the rectangle.
    pub fn at(&self, u: f32, v: f32) -> (f32, f32) {
        let (s, c) = self.angle.sin_cos();
        let (x, y) = ((u - 0.5) * self.w, (v - 0.5) * self.h);
        (self.cx + x * c - y * s, self.cy + x * s + y * c)
    }
    /// A column of upright characters, written from top to bottom.
    pub fn tall(&self) -> bool {
        self.h > 1.5 * self.w
    }
    /// Left, top, right, bottom of the upright box around it.
    pub fn bounds(&self) -> [f32; 4] {
        let p = [self.at(0.0, 0.0), self.at(1.0, 0.0), self.at(0.0, 1.0), self.at(1.0, 1.0)];
        let f = |g: fn(f32, f32) -> f32, k: fn(&(f32, f32)) -> f32| p.iter().map(k).reduce(g).unwrap_or(0.0);
        [f(f32::min, |p| p.0), f(f32::min, |p| p.1), f(f32::max, |p| p.0), f(f32::max, |p| p.1)]
    }
    /// From the corners that recognition programs report, starting at the top left of the text.
    pub fn from_corners(p: [(f32, f32); 4]) -> Quad {
        let side = |a: usize, b: usize| (p[b].0 - p[a].0).hypot(p[b].1 - p[a].1);
        let mid = |k: fn(&(f32, f32)) -> f32| p.iter().map(k).sum::<f32>() / 4.0;
        let angle = (p[1].1 - p[0].1).atan2(p[1].0 - p[0].0);
        Quad { cx: mid(|p| p.0), cy: mid(|p| p.1), w: (side(0, 1) + side(3, 2)) / 2.0, h: (side(0, 3) + side(1, 2)) / 2.0, angle }
    }
}

/// Width in halves of a Chinese character.
fn units(s: &str) -> f32 {
    s.chars().map(|c| if is_cjk(c) { 2.0 } else { 1.0 }).sum()
}
/// What would have had to fit on the line before.
fn first_word(s: &str) -> &str {
    let end = s.char_indices().find(|(i, c)| c.is_whitespace() || *i > 0 && is_cjk(*c)).map_or(s.len(), |(i, _)| i);
    &s[..end]
}

/// Decides for lines that follow each other whether they are set as a paragraph: most of them
/// have to reach its right edge. `full` tells whether each line but the last does.
fn wrapped(full: &[bool]) -> bool {
    !full.is_empty() && full.iter().filter(|f| **f).count() * 5 >= full.len() * 3
}

fn join(lines: &[(&str, bool)]) -> String {
    let full: Vec<bool> = lines[..lines.len() - 1].iter().map(|l| l.1).collect();
    let together = wrapped(&full);
    let mut out = String::new();
    for (i, (s, _)) in lines.iter().enumerate() {
        if i > 0 && together && full[i - 1] {
            glue(&mut out, s);
        } else {
            out.push_str(if i > 0 { "\n" } else { "" });
            out.push_str(s);
        }
    }
    out
}

impl Reading {
    pub fn new(rows: &[Row]) -> Reading {
        let mut blocks: Vec<&[Row]> = vec![];
        let mut start = 0;
        for i in 1..=rows.len() {
            if i == rows.len() || !neighbours(&rows[i - 1], &rows[i]) {
                blocks.push(&rows[start..i]);
                start = i;
            }
        }
        let text = blocks.into_iter().map(|b| {
            let edge = |i: usize, f: fn(f32, f32) -> f32| b.iter().map(|r| r.at[i]).reduce(f).unwrap_or(0.0);
            let (left, right) = (edge(0, f32::min), edge(2, f32::max));
            let tall = |r: &Row| r.at[3] - r.at[1];
            let h = b.iter().map(tall).sum::<f32>() / b.len() as f32;
            // Narrow text is a paragraph only when its lines are close, as in a speech bubble.
            // Otherwise it is a menu or a column of names. Nobody writes those from top to bottom.
            let close = b.windows(2).all(|p| p[1].at[1] - p[0].at[3] < if p[0].upright { 0.8 } else { 0.15 } * h);
            let wide = right - left > if close { 4.0 } else { 9.0 } * h;
            let full = |i: usize| {
                let Some(next) = b.get(i + 1) else { return false };
                let word = (next.at[2] - next.at[0]) / units(&next.text).max(1.0) * (units(first_word(&next.text)) + 1.0);
                wide && b[i].at[2] + word > right - 0.3 * tall(&b[i])
            };
            join(&b.iter().enumerate().map(|(i, r)| (r.text.as_str(), full(i))).collect::<Vec<_>>())
        });
        Reading { lines: rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>().join("\n"), paragraphs: text.collect::<Vec<_>>().join("\n") }
    }
    /// From lines or parts of lines in any order.
    pub fn of(places: &[Quad], texts: &[impl AsRef<str>]) -> Reading {
        let rows: Vec<Row> = order(places).into_iter().map(|r| {
            let text = r.iter().map(|i| texts[*i].as_ref()).collect::<Vec<_>>().join(" ");
            let (at, apart) = row(&r.iter().map(|i| places[*i]).collect::<Vec<_>>());
            Row { text: even_gaps(&text), at, apart, upright: r.iter().all(|i| places[*i].tall()) }
        }).collect();
        Reading::new(&rows)
    }
    pub fn is_empty(&self) -> bool {
        self.lines.trim().is_empty()
    }
}

/// Puts boxes into reading order. Every inner list is one visual row, left to right.
/// Columns are read one after the other when an empty gutter separates them.
pub fn order(places: &[Quad]) -> Vec<Vec<usize>> {
    let mut all: Vec<usize> = (0..places.len()).collect();
    if places.iter().filter(|q| q.tall()).count() * 2 > places.len() {
        // Vertical writing runs from right to left.
        all.sort_by(|i, j| places[*j].cx.total_cmp(&places[*i].cx));
        return all.into_iter().map(|i| vec![i]).collect();
    }
    let boxes: Vec<[f32; 4]> = places.iter().map(Quad::bounds).collect();
    let mut out = Vec::new();
    split(all, &boxes, &mut out);
    out
}

/// The box around a row, and whether wide gaps divide it. Vertical writing is turned on its side.
fn row(pieces: &[Quad]) -> ([f32; 4], bool) {
    let b: Vec<[f32; 4]> = pieces.iter().map(|q| {
        let [l, t, r, b] = q.bounds();
        if q.tall() { [t, -r, b, -l] } else { [l, t, r, b] }
    }).collect();
    let apart = b.windows(2).any(|p| p[1][0] - p[0][2] > 0.8 * (p[0][3] - p[0][1]).min(p[1][3] - p[1][1]));
    let all = b.into_iter().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
    (all.unwrap_or_default(), apart)
}

fn split(mut v: Vec<usize>, b: &[[f32; 4]], out: &mut Vec<Vec<usize>>) {
    if v.is_empty() {
        return;
    }
    let mut heights: Vec<f32> = v.iter().map(|i| b[*i][3] - b[*i][1]).collect();
    heights.sort_by(f32::total_cmp);
    let line = heights[heights.len() / 2];

    // Rows: boxes whose middles lie on the same height.
    v.sort_by(|i, j| (b[*i][1] + b[*i][3]).total_cmp(&(b[*j][1] + b[*j][3])));
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for i in v.iter().copied() {
        let mid = |k: usize| (b[k][1] + b[k][3]) / 2.0;
        match rows.last_mut() {
            Some(r) if mid(i) - r.iter().map(|k| mid(*k)).sum::<f32>() / (r.len() as f32) < 0.5 * line.min(b[i][3] - b[i][1]) => r.push(i),
            _ => rows.push(vec![i]),
        }
    }

    // A gutter needs lines on both sides over several rows; a single row is just spaced out.
    if rows.len() >= 3 {
        let mut x: Vec<usize> = v.clone();
        x.sort_by(|i, j| b[*i][0].total_cmp(&b[*j][0]));
        let mut right = f32::MIN;
        for (n, i) in x.iter().enumerate() {
            if n > 0 && b[*i][0] - right > 1.2 * line {
                let (left, rest) = x.split_at(n);
                let count = |s: &[usize]| rows.iter().filter(|r| r.iter().any(|k| s.contains(k))).count();
                if count(left) >= 3 && count(rest) >= 3 {
                    split(left.to_vec(), b, out);
                    split(rest.to_vec(), b, out);
                    return;
                }
            }
            right = right.max(b[*i][2]);
        }
    }
    for mut r in rows {
        r.sort_by(|i, j| b[*i][0].total_cmp(&b[*j][0]));
        out.push(r);
    }
}

/// Whether two rows may belong to the same paragraph.
fn neighbours(a: &Row, b: &Row) -> bool {
    let (ha, hb) = (a.at[3] - a.at[1], b.at[3] - b.at[1]);
    let h = ha.min(hb);
    let (gap, shift) = (b.at[1] - a.at[3], b.at[0] - a.at[0]);
    // The first line may be indented.
    !a.apart && !b.apart && ha.max(hb) < 1.5 * h && gap < h && gap > -h && shift < 1.2 * h && shift > -3.5 * h
}

/// Undoes line breaks inside paragraphs (text from PDF files, mail, terminals) and keeps those
/// between entries. Only the lengths of the lines are known here.
pub fn unwrap_lines(s: &str) -> String {
    let mut out: Vec<String> = vec![];
    let lines: Vec<&str> = s.lines().map(str::trim).collect();
    for block in lines.split(|l| l.is_empty()).filter(|b| !b.is_empty()) {
        let most = block.iter().map(|l| units(l)).fold(0.0, f32::max);
        let full = |i: usize| {
            let Some(next) = block.get(i + 1) else { return false };
            let split = block[i].ends_with('-') && next.starts_with(char::is_lowercase);
            most >= 16.0 && (split || units(block[i]) + 1.0 + units(first_word(next)) >= most * 0.85)
        };
        out.push(join(&block.iter().enumerate().map(|(i, l)| (*l, full(i))).collect::<Vec<_>>()));
    }
    out.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows of a picture with a font of 20 pixels, given as text and left edge.
    fn rows(v: &[(&str, f32)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, (s, x))| Row { text: s.to_string(), at: [*x, i as f32 * 30.0, x + units(s) * 10.0, i as f32 * 30.0 + 24.0], ..Default::default() }).collect()
    }

    #[test]
    fn paragraphs_are_joined_and_lists_are_not() {
        let p = Reading::new(&rows(&[("The quick brown fox jumps over", 40.0), ("the lazy dog and runs into the", 0.0), ("woods.", 0.0), ("A new paragraph starts here and", 40.0), ("ends here.", 0.0)]));
        assert_eq!(p.paragraphs, "The quick brown fox jumps over the lazy dog and runs into the woods.\nA new paragraph starts here and ends here.");
        assert_eq!(p.lines.lines().count(), 5);
        let zh = Reading::new(&rows(&[("今天的天气非常好，我们决定一起去", 0.0), ("公园散步，顺便拍几张照片留作纪", 0.0), ("念。", 0.0)]));
        assert_eq!(zh.paragraphs, "今天的天气非常好，我们决定一起去公园散步，顺便拍几张照片留作纪念。");
        // Messages of a chat, and a menu.
        let chat = [("有钱人", 0.0), ("周三不烧", 0.0), ("华为不卡蒙古上单", 0.0), ("快来看看你的个人 AI 智能体.", 0.0), ("贴纸", 0.0)];
        assert_eq!(Reading::new(&rows(&chat)).paragraphs.lines().count(), 5);
        assert_eq!(Reading::new(&rows(&[("File", 0.0), ("Edit", 0.0), ("View", 0.0)])).paragraphs, "File\nEdit\nView");
        // Rows of a table stay rows, however long they are.
        let mut table = rows(&[("Kurisu 2026/12/16 and more", 0.0), ("Thomas 2026/12/14 and more", 0.0)]);
        table.iter_mut().for_each(|r| r.apart = true);
        assert_eq!(Reading::new(&table).paragraphs, "Kurisu 2026/12/16 and more\nThomas 2026/12/14 and more");
        assert_eq!(Reading::new(&[]), Reading::default());
    }

    #[test]
    fn reads_rows_and_columns_in_order() {
        let q = |x: f32, y: f32, w: f32, h: f32| Quad { cx: x + w / 2.0, cy: y + h / 2.0, w, h, angle: 0.0 };
        // Two words on one row, then a second row.
        assert_eq!(order(&[q(0.0, 20.0, 50.0, 10.0), q(60.0, 1.0, 30.0, 10.0), q(0.0, 0.0, 50.0, 10.0)]), [vec![2, 1], vec![0]]);
        // Two columns of three lines each.
        let b: Vec<Quad> = (0..6).map(|i| q((i % 2) as f32 * 130.0, (i / 2) as f32 * 15.0, 100.0, 10.0)).collect();
        assert_eq!(order(&b), [vec![0], vec![2], vec![4], vec![1], vec![3], vec![5]]);
        assert_eq!(row(&[q(0.0, 0.0, 50.0, 10.0), q(53.0, 1.0, 30.0, 10.0)]), ([0.0, 0.0, 83.0, 11.0], false));
        assert!(row(&[q(0.0, 0.0, 50.0, 10.0), q(90.0, 0.0, 30.0, 10.0)]).1);
        assert_eq!(row(&[q(20.0, 0.0, 10.0, 90.0)]).0, [0.0, -30.0, 90.0, -20.0]);
        assert_eq!(Quad::from_corners([(0.0, 0.0), (50.0, 0.0), (50.0, 10.0), (0.0, 10.0)]), q(0.0, 0.0, 50.0, 10.0));
        // Vertical writing.
        assert_eq!(order(&[q(0.0, 0.0, 10.0, 90.0), q(20.0, 0.0, 10.0, 90.0)]), [vec![1], vec![0]]);
    }

    #[test]
    fn selected_text_keeps_the_breaks_that_mean_something() {
        assert_eq!(unwrap_lines("This is the first line of a trans-\nlation that goes on over several\nlines.\n\nNext"), "This is the first line of a translation that goes on over several lines.\n\nNext");
        assert_eq!(unwrap_lines("这是第一行，它写到这里就满了\n这是第二行，也写到这里满了\nend"), "这是第一行，它写到这里就满了这是第二行，也写到这里满了 end");
        let list = "Open the settings\nPick a service\nPaste your key and press the button to test it\nDone";
        assert_eq!(unwrap_lines(list), list);
        assert_eq!(unwrap_lines("  苹果\n香蕉  "), "苹果\n香蕉");
        assert_eq!(unwrap_lines("\n\none line\n"), "one line");
    }
}
