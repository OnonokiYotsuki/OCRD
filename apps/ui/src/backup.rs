//! Backups: settings, keys, history and plugins in one zip, kept as a file or on a WebDAV server.
use ocrd_core::config::Config;
use ocrd_core::plugin::{Package, pack};
use ocrd_core::ports::{HttpRequest, Secrets};
use ocrd_core::text;
use ocrd_store::History;
use ocrd_win::{http::WinHttp, paths, process, secrets, work::Stop};
use std::path::Path;

/// Offline dictionaries above this size are left out; they can be installed again.
const LARGE: u64 = 50 << 20;
/// A zip archive has no numbers for more files than about this.
const MANY: usize = 60_000;
/// Several plugins below `LARGE` add up.
const WHOLE: usize = 1 << 30;
const FOLDERS: [&str; 2] = ["plugins", "providers"];

pub fn file_name() -> String {
    let [y, m, d, h, min] = process::local_time(text::now_ms());
    format!("ocrd-{y}{m:02}{d:02}-{h:02}{min:02}.zip")
}

fn secrets_of(c: &mut Config) -> impl Iterator<Item = &mut String> {
    let services = c.services.iter_mut().chain(&mut c.recognizers).chain(&mut c.collectors);
    services.flat_map(|s| s.values.values_mut()).chain([&mut c.proxy.password, &mut c.webdav.password])
}

fn walk(dir: &Path, name: &str, out: &mut Vec<(String, u64)>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = format!("{name}/{}", e.file_name().to_string_lossy());
        match e.metadata() {
            Ok(m) if m.is_dir() => walk(&e.path(), &name, out),
            Ok(m) => out.push((name, m.len())),
            Err(_) => {}
        }
    }
}

/// Returns the archive and the names of plugins that were too large for it.
pub fn make(cfg: &Config) -> Result<(Vec<u8>, Vec<String>), String> {
    let home = paths::home();
    // Keys are sealed for this Windows account; a backup has to work on another computer too.
    let mut cfg = cfg.clone();
    secrets_of(&mut cfg).for_each(|v| *v = secrets::reveal(v));
    let mut files = vec![("config.json".to_string(), cfg.to_json().into_bytes())];
    let history = home.join("history.db");
    if history.exists() {
        let copy = home.join("history.backup");
        History::open(&history)?.copy_to(&copy)?;
        files.push(("history.db".into(), std::fs::read(&copy).map_err(|e| e.to_string())?));
        let _ = std::fs::remove_file(copy);
    }
    let mut skipped = Vec::new();
    for folder in FOLDERS {
        for e in std::fs::read_dir(home.join(folder)).into_iter().flatten().flatten() {
            let name = format!("{folder}/{}", e.file_name().to_string_lossy());
            let mut found = Vec::new();
            match e.metadata() {
                Ok(m) if m.is_dir() => walk(&e.path(), &name, &mut found),
                Ok(m) => found.push((name.clone(), m.len())),
                Err(_) => {}
            }
            if found.iter().map(|f| f.1).sum::<u64>() > LARGE || files.len() + found.len() > MANY {
                skipped.push(e.file_name().to_string_lossy().into_owned());
                continue;
            }
            for (name, _) in found {
                files.push((name.clone(), std::fs::read(home.join(&name)).map_err(|e| format!("{name}: {e}"))?));
            }
        }
    }
    Ok((pack(&files), skipped))
}

/// Puts plugins and history back and returns the settings, which the caller saves.
/// History is merged, and the present settings are kept next to the new ones.
pub fn restore(package: &Package) -> Result<Config, String> {
    let mut cfg = Config::parse(&package.text("config.json")?)?;
    let home = paths::home();
    // Whoever made the backup does not decide what plugins may do on this computer.
    cfg.programs.clear();
    paths::update_config(|c| c.programs.clear()).map_err(|e| e.to_string())?;
    let write = |name: &str, to: &Path| -> Result<(), String> {
        let e = package.files.iter().find(|f| f.name == name).ok_or("damaged package")?;
        std::fs::create_dir_all(to.parent().unwrap_or(&home)).map_err(|e| e.to_string())?;
        let mut out = std::io::BufWriter::new(std::fs::File::create(to).map_err(|e| e.to_string())?);
        package.copy(e, &mut out)?;
        std::io::Write::flush(&mut out).map_err(|e| e.to_string())
    };
    for e in package.files.iter().filter(|e| FOLDERS.iter().any(|f| e.name.starts_with(&format!("{f}/")))) {
        write(&e.name, &home.join(&e.name))?;
    }
    if package.files.iter().any(|f| f.name == "history.db") {
        let copy = home.join("history.restore");
        write("history.db", &copy)?;
        let merged = History::open(&home.join("history.db")).and_then(|h| h.import(&copy));
        let _ = std::fs::remove_file(copy);
        merged?;
    }
    let _ = std::fs::copy(home.join("config.json"), home.join("config.before-restore.json"));
    let registry = paths::load_registry();
    let seal = |v: &mut String| {
        if !v.is_empty() {
            *v = secrets::Dpapi.seal(v).unwrap_or_default();
        }
    };
    for s in cfg.services.iter_mut().chain(&mut cfg.recognizers).chain(&mut cfg.collectors) {
        let Some(p) = registry.get(&s.provider) else { continue };
        s.values.iter_mut().filter(|(k, _)| p.fields.iter().any(|f| f.key == **k && f.secret)).for_each(|(_, v)| seal(v));
    }
    seal(&mut cfg.proxy.password);
    seal(&mut cfg.webdav.password);
    Ok(cfg)
}

pub struct Dav {
    net: WinHttp,
    stop: Stop,
    root: String,
    login: String,
}

/// Where backups are on the server and how their names begin. Until version 0.3 the program was
/// called Pot Native; its backups can still be brought back.
const NOW: &str = "ocrd";
const FORMERLY: &str = "pot-native";
/// The time in the name of one of our backups.
fn time_of(name: &str) -> Option<&str> {
    [NOW, FORMERLY].iter().find_map(|p| name.strip_prefix(p)?.strip_prefix('-')?.strip_suffix(".zip"))
}

impl Dav {
    /// Gives up when `stop` is set.
    pub fn new(cfg: &Config, net: WinHttp, stop: Stop) -> Dav {
        let w = &cfg.webdav;
        Dav { net, stop, root: w.url.trim().trim_end_matches('/').into(), login: format!("Basic {}", text::base64(format!("{}:{}", w.user, secrets::reveal(&w.password)).as_bytes())) }
    }
    fn ask(&self, method: &str, path: &str, headers: &[(&str, &str)], body: Vec<u8>) -> Result<Vec<u8>, String> {
        let headers = headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).chain([("Authorization".to_string(), self.login.clone())]).collect();
        let (status, body) = self.net.fetch_all(&HttpRequest { method: method.into(), url: format!("{}/{path}", self.root), headers, body, timeout_ms: 120_000, ..Default::default() }, WHOLE, &self.stop)?;
        if (200..300).contains(&status) { Ok(body) } else { Err(crate::jobs::worded(&format!("HTTP {status}"))) }
    }
    pub fn put(&self, name: &str, bytes: Vec<u8>) -> Result<(), String> {
        // Fails when the folder is there already; what counts is the upload.
        let _ = self.ask("MKCOL", &format!("{NOW}/"), &[], vec![]);
        self.ask("PUT", &format!("{NOW}/{name}"), &[("Content-Type", "application/zip")], bytes).map(drop)
    }
    /// Newest first.
    pub fn names(&self) -> Result<Vec<String>, String> {
        let of = |folder| self.ask("PROPFIND", &format!("{folder}/"), &[("Depth", "1"), ("Content-Type", "application/xml")], br#"<?xml version="1.0"?><propfind xmlns="DAV:"><prop><resourcetype/></prop></propfind>"#.to_vec());
        // Hardly anybody has both folders.
        let xml = match (of(NOW), of(FORMERLY)) {
            (Err(e), Err(_)) => return Err(e),
            (now, before) => [now.unwrap_or_default(), before.unwrap_or_default()].concat(),
        };
        Ok(names(&String::from_utf8_lossy(&xml)))
    }
    pub fn get(&self, name: &str) -> Result<Vec<u8>, String> {
        self.ask("GET", &format!("{}/{name}", if name.starts_with(FORMERLY) { FORMERLY } else { NOW }), &[], vec![])
    }
}

/// Our own files in a WebDAV listing, whatever prefix the server gives its XML names.
fn names(xml: &str) -> Vec<String> {
    let links = xml.split('<').filter_map(|s| s.split_once('>')).filter(|(tag, _)| tag.rsplit(':').next().is_some_and(|t| t.eq_ignore_ascii_case("href")));
    let mut out: Vec<String> = links.filter_map(|(_, v)| v.trim().rsplit('/').next()).filter(|n| time_of(n).is_some()).map(str::to_string).collect();
    out.sort_by(|a, b| time_of(b).cmp(&time_of(a)));
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_listings() {
        let xml = r#"<?xml version="1.0"?><D:multistatus xmlns:D="DAV:"><D:response><D:href>/dav/ocrd/</D:href></D:response><D:response><D:href>/dav/ocrd/ocrd-20260601-0800.zip</D:href></D:response><D:response><D:href>/dav/pot-native/pot-native-20260101-0900.zip</D:href></D:response>
            <response><href> https://x.test/pot-native/pot-native-20261225-1000.zip </href></response><response><href>/dav/other.zip</href></response></D:multistatus>"#;
        assert_eq!(super::names(xml), ["pot-native-20261225-1000.zip", "ocrd-20260601-0800.zip", "pot-native-20260101-0900.zip"]);
    }

    /// A server that has only backups of the time before the new name.
    #[test]
    fn backups_of_pot_native_come_back() {
        use super::*;
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut cfg = Config::default();
        cfg.webdav.url = format!("http://{}/dav/", l.local_addr().unwrap());
        let asked = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let seen = asked.clone();
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let (mut got, mut b) = (vec![], [0; 4096]);
                // Everything asked here ends with the blank line, a listing or the four bytes of a backup.
                while !["\r\n\r\n", "</propfind>", "PK.."].iter().any(|e| got.ends_with(e.as_bytes())) || (got.ends_with(b"\r\n\r\n") && (got.starts_with(b"PROPFIND") || got.starts_with(b"PUT"))) {
                    match s.read(&mut b) {
                        Ok(n @ 1..) => got.extend(&b[..n]),
                        _ => break,
                    }
                }
                let line = String::from_utf8_lossy(&got).split(" HTTP/").next().unwrap_or_default().to_string();
                let (status, body) = match line.as_str() {
                    "PROPFIND /dav/pot-native/" => ("207 Multi-Status", "<href>/dav/pot-native/pot-native-20260101-0900.zip</href>"),
                    "GET /dav/pot-native/pot-native-20260101-0900.zip" => ("200 OK", "old"),
                    "MKCOL /dav/ocrd/" | "PUT /dav/ocrd/ocrd-20270101-0900.zip" => ("201 Created", ""),
                    _ => ("404 Not Found", ""),
                };
                seen.lock().unwrap().push(line);
                let _ = write!(s, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        let net = WinHttp::new(&ocrd_core::config::Proxy { mode: "none".into(), ..Default::default() }, "", std::sync::Arc::new(|_, _| {}));
        let dav = Dav::new(&cfg, net, Stop::default());
        let names = dav.names().unwrap();
        assert_eq!(names, ["pot-native-20260101-0900.zip"]);
        assert_eq!(dav.get(&names[0]).unwrap(), b"old");
        // New ones have the new name.
        dav.put("ocrd-20270101-0900.zip", b"PK..".to_vec()).unwrap();
        assert_eq!(asked.lock().unwrap()[3..], ["MKCOL /dav/ocrd/", "PUT /dav/ocrd/ocrd-20270101-0900.zip"]);
    }
}
