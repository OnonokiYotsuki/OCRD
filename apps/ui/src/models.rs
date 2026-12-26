//! Models that are too large to come with ocrd. They are fetched when the user asks for it, go on
//! where they were interrupted, and are used only if they are exactly what they should be.
use crate::jobs::Net;
use crate::post::{Msg, Post};
use ocrd_core::i18n::t;
use ocrd_core::ports::{HttpEvent, HttpRequest};
use ocrd_core::registry::Provider;
use ocrd_core::text::sha256_of;
use ocrd_win::paths;
use ocrd_win::work::Stop;
use serde_json::Value;
use std::fs::File;
use std::io::{BufReader, BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Clone)]
struct Part {
    path: PathBuf,
    size: u64,
    sha256: String,
    /// Where it can be had, the best place first.
    from: Vec<String>,
}
impl Part {
    fn half(&self) -> PathBuf {
        self.path.with_extension("part")
    }
    fn there(&self) -> bool {
        std::fs::metadata(&self.path).is_ok_and(|m| m.len() == self.size)
    }
}

fn folder(p: &Provider) -> Option<PathBuf> {
    let name = p.spec["download"]["folder"].as_str()?;
    plain(name).then(|| paths::home().join("models").join(name))
}
fn plain(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', ':'])
}
fn parts(p: &Provider) -> Vec<Part> {
    let Some(dir) = folder(p) else { return vec![] };
    let d = &p.spec["download"];
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let make = |f: &Value| {
        let name = text(&f["name"]);
        plain(&name).then(|| Part {
            path: dir.join(&name),
            size: f["size"].as_u64().unwrap_or(0),
            sha256: text(&f["sha256"]),
            from: d["sources"].as_array().into_iter().flatten().map(|s| text(s).replace("{from}", &text(&f["from"])).replace("{file}", &text(&f["file"]))).collect(),
        })
    };
    d["files"].as_array().into_iter().flatten().filter_map(make).collect()
}

/// Whether everything the service needs is here. True for all that need nothing.
pub fn ready(p: &Provider) -> bool {
    p.spec["download"].is_null() || parts(p).iter().all(Part::there)
}
/// Bytes that are here already, and all.
pub fn progress(p: &Provider) -> (u64, u64) {
    let parts = parts(p);
    let have = |p: &Part| if p.there() { p.size } else { std::fs::metadata(p.half()).map_or(0, |m| m.len().min(p.size)) };
    (parts.iter().map(have).sum(), parts.iter().map(|p| p.size).sum())
}
pub fn remove(p: &Provider) {
    for f in parts(p) {
        let _ = std::fs::remove_file(f.half());
        let _ = std::fs::remove_file(&f.path);
    }
    // Only if nothing else is in it.
    if let Some(d) = folder(p) {
        let _ = std::fs::remove_dir(d);
    }
}

/// Fetches in the background what is missing. The window hears about it through
/// [`Msg::Progress`] and at last [`Msg::Fetched`].
pub fn fetch(p: &Provider, net: &Net, post: &Post) -> Stop {
    let stop = Stop::default();
    let (id, parts, net, out, halt) = (p.id.clone(), parts(p), net.clone(), post.clone(), stop.clone());
    post.task(move || {
        let mut before = 0;
        let mut told = Instant::now();
        for f in &parts {
            let mut tell = |n: u64| {
                if told.elapsed() > Duration::from_millis(100) {
                    told = Instant::now();
                    out.send(Msg::Progress(id.clone(), before + n));
                }
            };
            if let Err(e) = f.there().then_some(()).map_or_else(|| get(f, &net, &halt, &mut tell), Ok) {
                return Some(Msg::Fetched(id, Err(e)));
            }
            before += f.size;
        }
        Some(Msg::Fetched(id, Ok(())))
    });
    stop
}

fn get(f: &Part, net: &Net, stop: &Stop, tell: &mut dyn FnMut(u64)) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(f.path.parent().unwrap_or(Path::new("."))).map_err(io)?;
    let mut why = String::new();
    // A place that has just delivered something is asked again before the next one.
    let mut places = f.from.iter().peekable();
    while let Some(url) = places.peek() {
        let before = std::fs::metadata(f.half()).map_or(0, |m| m.len());
        if before < f.size
            && let Err(e) = more(f, url, net, stop, tell)
            && why.is_empty()
        {
            // The first place is the one that should have worked.
            why = e;
        }
        if stop.is_set() {
            return Err(String::new());
        }
        let now = std::fs::metadata(f.half()).map_or(0, |m| m.len());
        if now >= f.size {
            if File::open(f.half()).and_then(|r| sha256_of(BufReader::with_capacity(1 << 16, r))).map_err(io)? == f.sha256 {
                return std::fs::rename(f.half(), &f.path).map_err(io);
            }
            std::fs::remove_file(f.half()).map_err(io)?;
            why = t("The downloaded file is damaged.").into();
            places.next();
        } else if now < before + (1 << 20) {
            places.next();
        }
    }
    Err(why)
}

/// Continues a file as far as one connection gets.
fn more(f: &Part, url: &str, net: &Net, stop: &Stop, tell: &mut dyn FnMut(u64)) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    let mut file = File::options().create(true).write(true).truncate(false).open(f.half()).map_err(io)?;
    let mut at = file.seek(SeekFrom::End(0)).map_err(io)?;
    let headers = if at > 0 { vec![("Range".into(), format!("bytes={at}-"))] } else { vec![] };
    let request = HttpRequest { method: "GET".into(), url: url.into(), headers, timeout_ms: 20_000, ..Default::default() };
    let mut to = BufWriter::with_capacity(1 << 18, file);
    let mut bad = None;
    let sent = net.get().fetch(&request, stop, &mut |e| {
        match e {
            HttpEvent::Head(206) => {}
            HttpEvent::Head(200) => {
                // It does not continue files, so this is the beginning again.
                at = 0;
                bad = to.get_mut().set_len(0).and_then(|_| to.get_mut().rewind()).err().map(io);
            }
            HttpEvent::Head(s) => bad = Some(format!("HTTP {s}")),
            HttpEvent::Data(d) => {
                at += d.len() as u64;
                bad = if at > f.size { Some(t("The downloaded file is damaged.").into()) } else { to.write_all(&d).err().map(io) };
                tell(at);
            }
            HttpEvent::End(_) => {}
        }
        bad.is_none()
    });
    to.flush().map_err(io)?;
    match bad {
        Some(e) => Err(e),
        None => sent,
    }
}
