//! Which files a plugin may open: those in its own folder, those in the folder for temporary files,
//! and what the user has named in the options of the plugin. Nothing else on the computer is its
//! business, and a path that leads elsewhere is not even looked at: on Windows the mere look at
//! `\\server\share` tells that server who the user is.
use ocrd_core::i18n::t;
use std::path::{Component, Path, PathBuf};

pub struct Files {
    own: PathBuf,
    cache: PathBuf,
    named: Vec<PathBuf>,
}

impl Files {
    /// `options` are the values the user has typed in.
    pub fn new<'a>(own: &Path, cache: &Path, options: impl Iterator<Item = &'a String>) -> Files {
        // People copy paths with quotation marks around them.
        let named = options.map(|v| Path::new(v.trim().trim_matches('"'))).filter(|p| p.is_absolute()).filter_map(plain);
        Files { named: named.collect(), own: plain(own).unwrap_or_default(), cache: plain(cache).unwrap_or_default() }
    }

    /// The file a plugin asks for, relative to its folder or to the one for temporary files.
    pub fn find(&self, asked: &str, in_cache: bool) -> Result<PathBuf, String> {
        let base = if in_cache { &self.cache } else { &self.own };
        self.check(&base.join(asked)).ok_or_else(|| t("The plugin may only open files in its own folder or files named in its options, not {}").replace("{}", asked))
    }

    fn check(&self, path: &Path) -> Option<PathBuf> {
        let path = plain(path)?;
        let roots = || [&self.own, &self.cache].into_iter().chain(&self.named).filter(|r| !r.as_os_str().is_empty());
        // First by name alone, without touching anything.
        let root = roots().find(|r| within(&path, r))?;
        // Then by what is really there: links may lead anywhere.
        let real = match path.canonicalize() {
            Ok(p) => p,
            // A link to something that does not exist yet would be followed when it is created.
            Err(_) if path.symlink_metadata().is_ok() => return None,
            // A new file. Its folder has to be there.
            Err(_) => path.parent()?.canonicalize().ok()?.join(path.file_name()?),
        };
        // The folder of the plugin may itself be behind a link, which was the user's decision.
        let home = root.canonicalize().or_else(|e| root.parent().zip(root.file_name()).and_then(|(p, n)| Some(p.canonicalize().ok()?.join(n))).ok_or(e)).ok()?;
        real.starts_with(home).then_some(path)
    }
}

/// An absolute path without `.` and `..`. `None` if it has parts that are no names of files, such as
/// the streams and devices of Windows.
fn plain(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            Component::Normal(n) if cfg!(windows) && n.to_string_lossy().contains(':') => return None,
            p => out.push(p),
        }
    }
    out.is_absolute().then_some(out)
}

/// Whether a path is a folder or lies in it, by its name.
fn within(path: &Path, folder: &Path) -> bool {
    let same = |a: Component, b: Component| if cfg!(windows) { a.as_os_str().to_string_lossy().to_lowercase() == b.as_os_str().to_string_lossy().to_lowercase() } else { a == b };
    let mut path = path.components();
    folder.components().all(|f| path.next().is_some_and(|p| same(p, f)))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Home(PathBuf);
    impl Drop for Home {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn home(name: &str) -> Home {
        let h = std::env::temp_dir().join(format!("ocrd-files-{name}-{}", std::process::id()));
        for d in ["plugins/plugin.a/sub", "plugins/plugin.ab", "cache", "books"] {
            std::fs::create_dir_all(h.join(d)).unwrap();
        }
        for f in ["plugins/plugin.a/own.txt", "plugins/plugin.ab/other.txt", "cache/cut.png", "books/a.db", "books/b.db", "config.json"] {
            std::fs::write(h.join(f), "x").unwrap();
        }
        Home(h)
    }
    fn files(h: &Home, options: &[&str]) -> Files {
        let options: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        Files::new(&h.0.join("plugins/plugin.a"), &h.0.join("cache"), options.iter())
    }

    #[test]
    fn own_files_and_what_the_user_named() {
        let h = home("own");
        let at = |p: &str| h.0.join(p).to_string_lossy().into_owned();
        let f = files(&h, &["key-123", "C:", &at("books/a.db"), "https://a.test/"]);
        for ok in ["own.txt", "./sub/../own.txt", "new.db", "sub/new.db", &at("plugins/plugin.a/own.txt"), &at("plugins/plugin.a/../plugin.a/own.txt"), &at("cache/cut.png"), &at("books/a.db"), "../plugin.a/own.txt"] {
            assert!(f.find(ok, false).is_ok(), "{ok}");
        }
        assert!(f.find("cut.png", true).is_ok() && f.find("cut.png", false).is_ok_and(|p| !p.exists()));
        for no in ["../plugin.ab/other.txt", "..\\..\\config.json", "../../config.json", &at("config.json"), &at("books/b.db"), &at("books"), "no/such/folder.db", ""] {
            assert!(f.find(no, false).is_err() || no.is_empty() || (no.contains('\\') && !cfg!(windows)), "{no}");
        }
        // A folder can be named as well.
        assert!(files(&h, &[&at("books")]).find(&at("books/b.db"), false).is_ok());
        assert!(f.find("x/../../../config.json", true).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn windows_has_other_ways_out() {
        let h = home("ways");
        let f = files(&h, &[]);
        let own = h.0.join("plugins\\plugin.a");
        // Case and the direction of the slashes do not matter.
        assert!(f.find(&own.join("OWN.TXT").to_string_lossy().to_uppercase().replace('\\', "/"), false).is_ok());
        let started = std::time::Instant::now();
        for no in ["\\\\server.invalid\\share\\x", "//server.invalid/share/x", "\\\\.\\PhysicalDrive0", "\\\\?\\C:\\Windows\\win.ini", "\\\\.\\pipe\\x", "own.txt:stream", "C:own.txt", "\\Windows\\win.ini", "C:\\Windows\\win.ini", "nul:"] {
            assert!(f.find(no, false).is_err(), "{no}");
        }
        assert!(started.elapsed().as_millis() < 500, "something was looked at: {:?}", started.elapsed());
        // A junction needs no rights, so a package could not bring one, but a program could make one.
        let link = own.join("out");
        let made = std::process::Command::new("cmd").args(["/d", "/c", "mklink", "/j"]).arg(&link).arg(h.0.join("books")).output().unwrap();
        assert!(made.status.success());
        assert!(f.find("out/a.db", false).is_err() && f.find("out/new.db", false).is_err());
        std::fs::remove_dir(link).unwrap();
        // The whole folder behind a link is fine.
        let moved = h.0.join("moved");
        let made = std::process::Command::new("cmd").args(["/d", "/c", "mklink", "/j"]).arg(&moved).arg(&own).output().unwrap();
        assert!(made.status.success());
        assert!(Files::new(&moved, &h.0.join("cache"), std::iter::empty()).find("own.txt", false).is_ok());
        std::fs::remove_dir(moved).unwrap();
    }
}
