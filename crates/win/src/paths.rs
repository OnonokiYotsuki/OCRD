//! Where user data lives. `OCRD_HOME` (or `--home`) relocates everything, which also makes the
//! app portable and keeps test runs away from real settings.
use ocrd_core::{NAME, config::Config, plugin::Plugin, registry::{Provider, Registry}};
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub fn home() -> PathBuf {
    chosen().unwrap_or_else(|| {
        let (now, before) = (roaming(NAME), roaming(FORMERLY));
        // Until `move_in` has brought the old settings over, they are used where they are.
        if !now.is_dir() && before.is_dir() { before } else { now }
    })
}
/// The place the user has picked, if any.
fn chosen() -> Option<PathBuf> {
    std::env::var_os("OCRD_HOME").filter(|h| !h.is_empty()).map(PathBuf::from).or_else(|| exe_dir().map(|d| d.join("portable")).filter(|p| p.is_dir()))
}

/// The program was called Pot Native until version 0.3.
const FORMERLY: &str = "pot-native";
fn roaming(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(name)
}
/// Where Pot Native keeps its settings, if it is here.
pub fn former_home() -> PathBuf {
    chosen().unwrap_or_else(|| roaming(FORMERLY))
}
/// Gives the folder of Pot Native its new name, once nothing uses it any more. If that fails, it goes
/// on being used under the old one. A folder that has the new name already is never touched.
pub fn move_in() {
    if chosen().is_none() && home() == roaming(FORMERLY) {
        let _ = patiently(|| std::fs::rename(roaming(FORMERLY), roaming(NAME)));
    }
}

pub fn exe_dir() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_path_buf())
}

/// Suffix for window classes and mutexes, so instances with different homes do not collide.
pub fn instance() -> String {
    instance_of(&home())
}
pub fn instance_of(home: &Path) -> String {
    let h = home.to_string_lossy().to_lowercase();
    let n = h.bytes().fold(0xcbf29ce484222325u64, |a, b| (a ^ b as u64).wrapping_mul(0x100000001b3));
    format!("{:08x}", n as u32)
}

/// Tries again for a moment while another program, such as a virus scanner, holds the file.
fn patiently<T>(f: impl Fn() -> Result<T>) -> Result<T> {
    for _ in 0..25 {
        match f() {
            Err(e) if e.kind() != ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(20)),
            r => return r,
        }
    }
    f()
}

/// The settings, or an error if they exist but cannot be read now.
fn read_config() -> Result<Config> {
    let path = home().join("config.json");
    match patiently(|| std::fs::read(&path)) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(e),
        Ok(t) => Ok(Config::parse(&String::from_utf8_lossy(&t)).unwrap_or_else(|_| {
            // Never overwrite settings we could not read; keep them for the user.
            let _ = std::fs::copy(&path, path.with_extension("broken.json"));
            Config::default()
        })),
    }
}
pub fn load_config() -> Config {
    read_config().unwrap_or_default()
}

/// Changes the settings on the disk. The window, the popup and the daemon all do this, so only
/// one of them at a time may, and none may write back something it was not able to read.
pub fn update_config<R>(f: impl FnOnce(&mut Config) -> R) -> Result<R> {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = home();
    std::fs::create_dir_all(&dir)?;
    let _lock = patiently(|| std::fs::OpenOptions::new().write(true).create(true).truncate(false).share_mode(0).open(dir.join("config.lock")))?;
    let mut c = read_config()?;
    let r = f(&mut c);
    save_config(&c)?;
    Ok(r)
}

pub fn is_first_run() -> bool {
    !home().join("config.json").exists()
}

/// Writes through a temporary file so that neither a crash nor a power cut can damage the config.
fn save_config(c: &Config) -> Result<()> {
    let dir = home();
    let tmp = dir.join("config.json.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    std::io::Write::write_all(&mut f, c.to_json().as_bytes())?;
    // Without this a power cut can leave the renamed file full of zeros.
    f.sync_all()?;
    drop(f);
    patiently(|| std::fs::rename(&tmp, dir.join("config.json")).map_err(|e| Error::new(if e.kind() == ErrorKind::NotFound { ErrorKind::Other } else { e.kind() }, e)))
}

/// The plugin in a folder: `plugin.json`, or `info.json` and `main.js` of the original Pot.
pub fn read_plugin(dir: &Path) -> std::result::Result<Provider, String> {
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).map_err(|e| format!("{f}: {e}"));
    let place = dir.to_string_lossy();
    if dir.join("plugin.json").exists() {
        return Provider::read(&read("plugin.json")?, &place).map_err(|e| format!("plugin.json: {e}"));
    }
    Plugin::parse(&read("info.json")?, read("main.js")?, place.into())?.provider().ok_or("speech plugins are not supported".into())
}

/// Bundled providers, then the user's manifests and installed plugins.
pub fn load_registry() -> Registry {
    let mut r = Registry::bundled();
    let files = |sub: &str| std::fs::read_dir(home().join(sub)).into_iter().flatten().flatten().map(|e| e.path());
    for p in files("providers").filter(|p| p.extension().is_some_and(|e| e == "json")) {
        if let Ok(t) = std::fs::read_to_string(p) {
            let _ = r.add_from(&t, &home().join("providers").to_string_lossy());
        }
    }
    for dir in files("plugins") {
        if let Ok(p) = read_plugin(&dir) {
            r.add(p);
        }
    }
    r
}
