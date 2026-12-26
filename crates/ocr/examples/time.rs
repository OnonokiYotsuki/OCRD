//! `time <models> <width> <height> <raw BGRA file>`: where the time goes, and the text.
use ocrd_core::ports::Image;
use std::time::Instant;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let img = Image { width: a[2].parse().unwrap(), height: a[3].parse().unwrap(), bgra: std::fs::read(&a[4]).unwrap() };
    for _ in 0..2 {
        let t = Instant::now();
        let r = ocrd_engine::Reader::open(a[1].as_ref(), &std::path::Path::new(&a[1]).join("keys.txt")).unwrap();
        println!("open {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
        let t = Instant::now();
        let q = r.places(&img, 1.0).unwrap();
        let found = t.elapsed();
        let (text, unread) = r.text(&img, 1.0).unwrap();
        println!("find {:.0} ms ({} places), find and read {:.0} ms ({} lines, {unread:.2} unread)", found.as_secs_f64() * 1e3, q.len(), (t.elapsed() - found).as_secs_f64() * 1e3, text.lines.lines().count());
    }
}
