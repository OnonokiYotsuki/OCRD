//! Tries the system OCR on raw pictures: `ocr <lang> <file.raw>...` (width, height as u32, then BGRA).
use ocrd_core::ports::{Image, Ocr};
fn main() {
    println!("installed: {:?}", ocrd_win::ocr::languages());
    let mut a = std::env::args().skip(1);
    let lang = a.next().unwrap();
    for f in a {
        let b = std::fs::read(&f).unwrap();
        let n = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        let t = std::time::Instant::now();
        let r = ocrd_win::ocr::SystemOcr.recognize(&Image { width: n(0), height: n(4), bgra: b[8..].to_vec() }, &lang);
        println!("== {} {} {:.0} ms\n{}", lang, f.rsplit(['/', '\\', '_']).next().unwrap(), t.elapsed().as_secs_f64() * 1000.0, r.map_or_else(|e| format!("ERR {e}"), |r| r.paragraphs));
    }
}
