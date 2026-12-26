//! Installing plugins, and trying them from the command line while they are being written.
use crate::gfx::*;
use crate::jobs::{Net, explain, worded};
use crate::post::Msg;
use ocrd_core::config::{Config, Service};
use ocrd_core::i18n::t;
use ocrd_core::plugin::{Package, Plugin};
use ocrd_core::ports::*;
use ocrd_core::provider::{Job, Output, Run};
use ocrd_core::registry::{Kind, Provider, Registry};
use ocrd_core::{check, lang, png, text};
use ocrd_win::paths;
use ocrd_win::work::Stop;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

type Done<T> = Result<T, String>;
fn io(e: std::io::Error) -> String {
    e.to_string()
}

/// Installs a folder, an archive (`.potext`, `.zip`) or a single `plugin.json` and returns the
/// plugin's id. Offline dictionaries take a while.
pub fn install(from: &Path) -> Done<String> {
    if from.is_dir() {
        let mut files = vec![];
        list(from, "", &mut files)?;
        return place(&paths::read_plugin(from)?, |dir| files.iter().try_for_each(|name| write(&dir.join(name), |out| std::io::copy(&mut std::fs::File::open(from.join(name))?, out).map(drop))));
    }
    install_bytes(&std::fs::read(from).map_err(io)?)
}
pub fn install_bytes(bytes: &[u8]) -> Done<String> {
    if is_manifest(bytes) {
        return place(&manifest(&String::from_utf8_lossy(bytes), "")?, |dir| std::fs::write(dir.join("plugin.json"), bytes).map_err(io));
    }
    let package = Package::open(bytes)?;
    let (top, plugin) = describe(&package)?;
    place(&plugin, |dir| unpack(&package, &top, dir))
}
/// Whether a file is a manifest rather than an archive.
fn is_manifest(bytes: &[u8]) -> bool {
    bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes).trim_ascii_start().starts_with(b"{")
}
fn manifest(text: &str, dir: &str) -> Done<Provider> {
    Provider::read(text, dir).map_err(|e| format!("plugin.json: {e}"))
}
/// The plugin in an archive, and the folder in front of all its names.
fn describe(package: &Package) -> Done<(String, Provider)> {
    // Archives of a folder have everything one level down.
    let top = |file: &str| package.files.iter().filter_map(|f| f.name.strip_suffix(file)).filter(|t| t.is_empty() || t.ends_with('/') && t.matches('/').count() == 1).min_by_key(|t| t.len()).map(String::from);
    if let Some(top) = top("plugin.json") {
        let p = manifest(&package.text(&format!("{top}plugin.json"))?, "")?;
        return Ok((top, p));
    }
    let top = top("info.json").ok_or_else(|| t("There is neither a plugin.json nor an info.json in it.").to_string())?;
    let p = Plugin::parse(&package.text(&format!("{top}info.json"))?, package.text(&format!("{top}main.js"))?, String::new())?;
    Ok((top, p.provider().ok_or_else(|| t("Speech plugins are not supported; ocrd uses the voices of Windows.").to_string())?))
}
/// Finds the folder for a plugin; `files` fills it.
fn place(p: &Provider, files: impl FnOnce(&Path) -> Done<()>) -> Done<String> {
    let id = &p.id;
    if p.plugin.is_none() && (!id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) || id.starts_with('.') || id.ends_with('.')) {
        return Err(t("Its id may contain only letters, digits, - and _.").into());
    }
    if Registry::bundled().get(id).is_some() {
        return Err(t("A service with this id comes with ocrd: {}").replace("{}", id));
    }
    // Allowed was the plugin that was here before.
    if paths::load_config().programs.contains(id) {
        paths::update_config(|c| c.programs.retain(|p| p != id)).map_err(io)?;
    }
    let dir = paths::home().join("plugins").join(id);
    std::fs::create_dir_all(&dir).map_err(io)?;
    files(&dir)?;
    Ok(id.clone())
}
fn write(to: &Path, fill: impl FnOnce(&mut dyn std::io::Write) -> std::io::Result<()>) -> Done<()> {
    std::fs::create_dir_all(to.parent().unwrap_or(to)).map_err(io)?;
    let mut out = std::io::BufWriter::new(std::fs::File::create(to).map_err(io)?);
    fill(&mut out).and_then(|_| out.flush()).map_err(io)
}
/// Writes the files of a package whose names begin with `top`, without that.
fn unpack(package: &Package, top: &str, dir: &Path) -> Done<()> {
    for (e, name) in package.files.iter().filter_map(|e| Some((e, e.name.strip_prefix(top)?))) {
        write(&dir.join(name), |out| package.copy(e, out).map_err(std::io::Error::other))?;
    }
    Ok(())
}
/// Names of all files in a folder, except what tools leave behind.
fn list(dir: &Path, below: &str, out: &mut Vec<String>) -> Done<()> {
    for e in std::fs::read_dir(dir).map_err(io)?.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "__pycache__" {
            continue;
        }
        let full = format!("{below}{name}");
        if e.file_type().map_err(io)?.is_dir() { list(&e.path(), &format!("{full}/"), out)? } else { out.push(full) }
        if out.len() > 20_000 {
            return Err(t("The folder holds too many files to be a plugin.").into());
        }
    }
    Ok(())
}

const HELP: &str = "\
Tries a plugin and shows what it sends, receives and returns.

  ocrd-ui.exe plugin <folder | plugin.json | .zip | .potext> [options] | more

  --text <text>       what to translate (default: Hello, world!)
  --from <language>   default: auto        --to <language>   default: zh_cn
  --image <file.png>  picture for recognition (default: one that says Hello OCR 2026)
  --lines             recognition keeps the lines instead of joining paragraphs
  --result <text>     translation that a vocabulary plugin receives
  --set <key>=<value> value of a field; may be repeated
  --programs          a .potext plugin may start programs; it can then do whatever you can
  --install           installs it and switches it on when the test has succeeded
Languages: ";

struct Options {
    from: PathBuf,
    job: Job,
    install: bool,
    programs: bool,
}
fn options(args: impl Iterator<Item = String>) -> Done<Options> {
    let mut args = args;
    let mut o = Options { from: PathBuf::new(), job: Job { text: "Hello, world!".into(), from: "auto".into(), to: "zh_cn".into(), result: "你好，世界！".into(), paragraphs: true, ..Default::default() }, install: false, programs: false };
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--text" => o.job.text = value()?,
            "--from" => o.job.from = value()?,
            "--to" => o.job.to = value()?,
            "--result" => o.job.result = value()?,
            "--lines" => o.job.paragraphs = false,
            "--install" => o.install = true,
            "--programs" => o.programs = true,
            "--image" => o.job.image = text::base64(&std::fs::read(value()?).map_err(io)?),
            "--set" => {
                let v = value()?;
                let (k, v) = v.split_once('=').ok_or("--set needs key=value")?;
                o.job.config.insert(k.into(), v.into());
            }
            a if a.starts_with("--") => return Err(format!("unknown option {a}")),
            a => o.from = a.into(),
        }
    }
    let langs = [&o.job.from, &o.job.to];
    if let Some(l) = langs.into_iter().find(|l| *l != "auto" && lang::find(l).is_none()) {
        return Err(format!("unknown language {l}"));
    }
    if o.from.as_os_str().is_empty() { Err("which plugin?".into()) } else { Ok(o) }
}

fn say(s: &str) {
    let mut out = std::io::stdout();
    // Nobody may be listening; the program has no console of its own.
    let _ = out.write_all(s.as_bytes()).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush());
}
/// Long answers are mostly the same thing over and over.
fn brief(s: &str) -> String {
    let n = s.chars().count();
    if n > 2000 { format!("{} … ({n} characters)", s.chars().take(2000).collect::<String>()) } else { s.into() }
}
fn show(r: &HttpRequest, secrets: &[String]) -> String {
    let mut s = String::new();
    let body = std::str::from_utf8(&r.body).map_or_else(|_| format!("({} bytes)", r.body.len()), brief);
    if let Some(p) = &r.program {
        let found = ocrd_win::program::find(&p.names, &p.dir);
        let _ = write!(s, "> starts {}", found.map_or_else(|| format!("{} (NOT FOUND)", p.names.join(" or ")), |f| f.display().to_string()));
        for a in &p.args {
            let _ = write!(s, "\n    {}", a.replace(PICTURE, "<path of a PNG>"));
        }
        if !body.is_empty() {
            let _ = write!(s, "\n  input: {}", body.trim_end().replace(PICTURE, "<path of a PNG>"));
        }
    } else {
        let _ = write!(s, "> {} {}", r.method, r.url);
        for (k, v) in &r.headers {
            let _ = write!(s, "\n    {k}: {v}");
        }
        if !body.is_empty() {
            let _ = write!(s, "\n  body: {body}");
        }
    }
    secrets.iter().fold(s, |s, k| s.replace(k.as_str(), "***"))
}

/// `ocrd-ui.exe plugin …`. Returns the exit code.
pub fn try_out(args: impl Iterator<Item = String>) -> i32 {
    let r = options(args).map_err(|e| format!("{e}\n\n{HELP}{}", lang::LANGS.iter().map(|l| l.code).collect::<Vec<_>>().join(" "))).and_then(tried);
    match r {
        Ok(()) => 0,
        Err(e) => {
            say(&format!("FAILED: {e}"));
            1
        }
    }
}

/// An archive is tried from a folder that is gone afterwards.
struct Unpacked(PathBuf);
impl Drop for Unpacked {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tried(mut o: Options) -> Done<()> {
    let mut keep = None;
    let from = std::path::absolute(&o.from).map_err(io)?;
    let provider = if from.is_dir() {
        paths::read_plugin(&from)?
    } else {
        let bytes = std::fs::read(&from).map_err(|e| format!("{}: {e}", from.display()))?;
        if is_manifest(&bytes) {
            manifest(&String::from_utf8_lossy(&bytes), &from.parent().unwrap_or(&from).to_string_lossy())?
        } else {
            let package = Package::open(&bytes)?;
            let top = describe(&package)?.0;
            let dir = Unpacked(std::env::temp_dir().join(format!("ocrd-plugin-{}", std::process::id())));
            unpack(&package, &top, &dir.0)?;
            paths::read_plugin(&keep.insert(dir).0)?
        }
    };
    say(&format!("{} ({:?}): {}", provider.id, provider.kind, ocrd_core::registry::localized(&provider.name, "en")));
    if provider.plugin.is_none() {
        for w in check::check(&provider.spec) {
            say(&format!("! {w}"));
        }
    }
    let job = &mut o.job;
    job.detected = lang::detect(&job.text).into();
    if provider.kind != Kind::Recognize {
        job.image.clear();
    } else {
        (job.text, job.to) = Default::default();
        if job.image.is_empty() {
            let g = Gfx::load().finish().ok_or("DirectWrite")?;
            job.image = text::base64(&png::encode(&sample(&g)));
        }
    }
    let secrets: Vec<String> = provider.fields.iter().filter(|f| f.secret).filter_map(|f| job.config.get(&f.key).filter(|v| v.len() > 3).cloned()).collect();
    for k in job.config.keys().filter(|k| provider.fields.iter().all(|f| f.key != **k)) {
        say(&format!("! it has no field \"{k}\""));
    }
    let (post, inbox) = crate::post::pair();
    let net = Net::new(&paths::load_config().proxy, &post);
    let started = Instant::now();
    let result = if let Some(plugin) = &provider.plugin {
        for code in [&mut job.from, &mut job.to] {
            if let Some(own) = provider.language(code) {
                *code = own.into();
            }
        }
        let _ = crate::script::TRIED.set(o.programs);
        crate::script::run(plugin, job, net.get(), Some((post.clone(), 0)), &Stop::default())?
    } else {
        let mut run = Run::new(Arc::new(provider.clone()), job.clone());
        let (mut out, mut id, mut raw, mut first) = (run.start(), 0, Vec::new(), None);
        loop {
            match out {
                Output::Done(s) => break s,
                Output::Failed(f) => return Err(explain(&f)),
                Output::Partial(s) => {
                    first.get_or_insert_with(|| say(&format!("  first text after {:.0} ms", started.elapsed().as_secs_f64() * 1000.0)));
                    say(&format!("~ {}", s.replace('\n', " / ").chars().rev().take(100).collect::<Vec<_>>().into_iter().rev().collect::<String>()));
                }
                Output::Send(r) => {
                    say(&show(&r, &secrets));
                    (id, first) = (id + 1, None);
                    raw.clear();
                    net.get().send(id, r);
                }
                Output::Idle => {}
            }
            let Ok(Msg::Http(n, e)) = inbox.rx.recv() else { return Err("nothing came back".into()) };
            if n != id {
                out = Output::Idle;
                continue;
            }
            match &e {
                HttpEvent::Head(s) => say(&format!("< {s}")),
                HttpEvent::Data(d) => raw.extend(d),
                HttpEvent::End(r) => {
                    say(&format!("  answer: {}", brief(&String::from_utf8_lossy(&raw))));
                    if let Err(e) = r {
                        say(&format!("  ended with: {}", worded(e)));
                    }
                }
            }
            out = run.on_http(e);
        }
    };
    say(&format!("OK after {:.0} ms:\n{result}", started.elapsed().as_secs_f64() * 1000.0));
    if o.install {
        let id = install(&from)?;
        paths::update_config(|c| {
            if o.programs && provider.plugin.is_some() {
                c.programs.push(id.clone());
            }
            let list = service_list(c, provider.kind);
            if list.iter().all(|s| s.provider != id) {
                list.push(Service { values: o.job.config.iter().map(|(k, v)| (k.clone(), if secrets.contains(v) { Secrets::seal(&ocrd_win::secrets::Dpapi, v).unwrap_or_else(|| v.clone()) } else { v.clone() })).collect(), ..Service::new(&id, true) });
            }
        }).map_err(io)?;
        say(&format!("installed as {id}"));
    }
    Ok(())
}
fn service_list(c: &mut Config, kind: Kind) -> &mut Vec<Service> {
    match kind {
        Kind::Translate => &mut c.services,
        Kind::Recognize => &mut c.recognizers,
        Kind::Collect => &mut c.collectors,
    }
}

/// Picture with known words for testing recognition services.
pub fn sample(g: &Gfx) -> Image {
    let mut c = Canvas::new(2.0);
    c.begin(440, 120, 0xFFFFFFFF);
    c.text(&g.text("Hello OCR 2026", Font::new(22.0), 200.0), 20.0, 14.0, 0xFF000000);
    c.end(440, 120);
    c.picture(g)
}
