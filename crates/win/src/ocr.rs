//! Text recognition with the engine built into Windows. Nothing is loaded until it is used.
use ocrd_core::layout::{Reading, Row};
use ocrd_core::ports::{Image, Ocr};
use ocrd_core::{lang, text};
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::HSTRING;

pub struct SystemOcr;

/// Doubles small captures: the engine misses text below roughly 20 px.
fn enlarge(img: &Image, limit: u32) -> Option<Image> {
    if img.width.max(img.height) * 2 > limit.min(2600) || img.height > 700 {
        return None;
    }
    let (w, h) = (img.width as usize, img.height as usize);
    let at = |x: usize, y: usize, c: usize| img.bgra[(y.min(h - 1) * w + x.min(w - 1)) * 4 + c] as u32;
    let mut bgra = Vec::with_capacity(w * h * 16);
    for y in 0..h * 2 {
        for x in 0..w * 2 {
            let (sx, sy) = (x / 2, y / 2);
            let (nx, ny) = (sx + (x & 1), sy + (y & 1));
            for c in 0..4 {
                bgra.push(((at(sx, sy, c) + at(nx, sy, c) + at(sx, ny, c) + at(nx, ny, c) + 2) / 4) as u8);
            }
        }
    }
    Some(Image { width: img.width * 2, height: img.height * 2, bgra })
}

struct Line {
    text: String,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

/// Reads the picture with one engine; `None` when Windows lacks that language.
fn lines(img: &Image, code: &str) -> windows::core::Result<Option<Vec<Line>>> {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let engine = if code == "auto" { OcrEngine::TryCreateFromUserProfileLanguages() } else { OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(lang::tag(code)))?) };
    let Ok(engine) = engine else { return Ok(None) };
    let writer = DataWriter::new()?;
    writer.WriteBytes(&img.bgra)?;
    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(&writer.DetachBuffer()?, BitmapPixelFormat::Bgra8, img.width as i32, img.height as i32)?;
    let mut out = Vec::new();
    for l in engine.RecognizeAsync(&bitmap)?.join()?.Lines()? {
        let mut line = Line { text: text::tighten_cjk(&l.Text()?.to_string_lossy()), left: f32::MAX, top: f32::MAX, right: 0.0, bottom: 0.0 };
        for w in l.Words()? {
            let r = w.BoundingRect()?;
            (line.left, line.top) = (line.left.min(r.X), line.top.min(r.Y));
            (line.right, line.bottom) = (line.right.max(r.X + r.Width), line.bottom.max(r.Y + r.Height));
        }
        out.push(line);
    }
    Ok(Some(out))
}

/// Combines what several engines read. Each engine is only good at its own script: the Chinese
/// one tears English words apart, the English one sees nothing in Chinese.
fn merge(main: Vec<Line>, latin: Vec<Line>, others: Vec<Vec<Line>>) -> Vec<Line> {
    let all = |v: &[Line]| v.iter().map(|l| l.text.chars().filter(|c| c.is_alphabetic()).count()).sum::<usize>();
    // Kana or Hangul in quantity can only come from Japanese or Korean text.
    let own = |v: &[Line]| v.iter().flat_map(|l| l.text.chars()).filter(|c| matches!(*c as u32, 0x3041..=0x30FA | 0xAC00..=0xD7A3)).count();
    if let Some(v) = others.into_iter().filter(|v| own(v) * 5 > all(v)).max_by_key(|v| own(v)) {
        return v;
    }
    if latin.is_empty() {
        return main;
    }
    let cjk: usize = main.iter().map(|l| l.text.chars().filter(|c| text::is_cjk(*c)).count()).sum();
    if cjk * 12 < all(&main) {
        return latin;
    }
    let mut latin: Vec<Option<Line>> = latin.into_iter().map(Some).collect();
    main.into_iter()
        .map(|l| {
            if l.text.chars().any(text::is_cjk) {
                return l;
            }
            let better = latin.iter_mut().find(|o| o.as_ref().is_some_and(|o| {
                let (y, across) = ((o.top + o.bottom) / 2.0, o.right.min(l.right) - o.left.max(l.left));
                y > l.top && y < l.bottom && across > 0.7 * (l.right - l.left)
            }));
            better.and_then(Option::take).unwrap_or(l)
        })
        .collect()
}

fn run(img: &Image, code: &str) -> windows::core::Result<Option<Reading>> {
    let big = enlarge(img, OcrEngine::MaxImageDimension()?);
    let img = big.as_ref().unwrap_or(img);
    let found = if code == "auto" {
        let have = languages();
        std::thread::scope(|s| {
            // Without a thread for them the additional languages are left out.
            let read = |code: &'static str| std::thread::Builder::new().spawn_scoped(s, move || lines(img, code).ok().flatten().unwrap_or_default()).ok();
            let latin = have.contains(&"en").then(|| read("en")).flatten();
            let others: Vec<_> = ["ja", "ko"].into_iter().filter(|c| have.contains(c)).filter_map(read).collect();
            let main = lines(img, "auto");
            let latin = latin.and_then(|t| t.join().ok()).unwrap_or_default();
            let others = others.into_iter().filter_map(|t| t.join().ok()).collect();
            main.map(|m| m.map(|m| merge(m, latin, others)))
        })?
    } else {
        lines(img, code)?
    };
    Ok(found.map(|v| Reading::new(&v.into_iter().map(|l| Row { text: l.text, at: [l.left, l.top, l.right, l.bottom], ..Default::default() }).collect::<Vec<_>>())))
}

impl Ocr for SystemOcr {
    fn recognize(&self, image: &Image, code: &str) -> Result<Reading, String> {
        match run(image, code) {
            Ok(Some(t)) => Ok(t),
            Ok(None) => Err(format!("{} {}", ocrd_core::i18n::t("Windows has no text recognition for this language. Add it under Settings > Time & language > Language:"), lang::name(code, ocrd_core::i18n::current()))),
            Err(e) => Err(e.message().to_string()),
        }
    }
}

/// Core codes of the installed recognisers.
pub fn languages() -> Vec<&'static str> {
    let tags: Vec<String> = OcrEngine::AvailableRecognizerLanguages().ok().into_iter().flatten().filter_map(|l| Some(l.LanguageTag().ok()?.to_string_lossy().to_lowercase())).collect();
    lang::LANGS
        .iter()
        .filter(|l| {
            let want = match l.code {
                "zh_cn" => "zh-hans",
                "zh_tw" => "zh-hant",
                _ => l.tag.split('-').next().unwrap_or(l.tag),
            };
            l.code != "yue" && tags.iter().any(|t| t.starts_with(want))
        })
        .map(|l| l.code)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn line(text: &str, top: f32) -> Line {
        Line { text: text.into(), left: 0.0, top, right: 100.0, bottom: top + 10.0 }
    }
    fn texts(v: Vec<Line>) -> Vec<String> {
        v.into_iter().map(|l| l.text).collect()
    }
    #[test]
    fn each_engine_reads_its_own_script() {
        let en = || vec![line("the quick fox", 0.0)];
        assert_eq!(texts(merge(vec![line("th e qu ick f0x", 0.0)], en(), vec![])), ["the quick fox"]);
        assert_eq!(texts(merge(vec![line("th e qu ick f0x", 0.0), line("天空是蓝色的草地是绿色的", 20.0)], en(), vec![])), ["the quick fox", "天空是蓝色的草地是绿色的"]);
        assert_eq!(texts(merge(vec![line("空青〈草緑", 0.0)], vec![], vec![vec![line("空は青く、草は緑です。", 0.0)]])), ["空は青く、草は緑です。"]);
        assert_eq!(texts(merge(vec![line("天空是蓝色的", 0.0)], vec![], vec![vec![line("天空是藍色的", 0.0)]])), ["天空是蓝色的"]);
    }
}
