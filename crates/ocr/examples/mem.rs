//! Memory after each stage: `mem <picture.raw> [find]` (width, height as u32, then BGRA).
use ocrd_core::ports::Image;
#[repr(C)]
#[derive(Default)]
struct Counters { cb: u32, faults: u32, peak_ws: usize, ws: usize, a: usize, b: usize, c: usize, d: usize, commit: usize, peak: usize }
unsafe extern "system" {
    fn K32GetProcessMemoryInfo(p: isize, c: *mut Counters, n: u32) -> i32;
}
fn show(what: &str, t: std::time::Instant) {
    let mut c = Counters { cb: size_of::<Counters>() as u32, ..Default::default() };
    unsafe { K32GetProcessMemoryInfo(-1, &mut c, c.cb) };
    println!("{what:10} {:6.0} ms  commit {:6.1}  peak {:6.1} MB", t.elapsed().as_secs_f64() * 1e3, c.commit as f64 / 1048576.0, c.peak as f64 / 1048576.0);
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = std::fs::read(&a[1]).unwrap();
    let n = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let img = Image { width: n(0), height: n(4), bgra: b[8..].to_vec() };
    drop(b);
    let t = std::time::Instant::now();
    show("start", t);
    let r = ocrd_engine::Reader::open("models".as_ref(), "models/keys.txt".as_ref()).unwrap();
    show("open", t);
    if a.len() > 2 {
        println!("{} lines", r.places(&img, 1.0).unwrap().len());
        show("find", t);
    }
    let s = r.text(&img, 1.0).unwrap();
    show("all", t);
    println!("{} characters", s.0.lines.chars().count());
}
