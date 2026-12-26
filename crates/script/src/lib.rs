//! Runs plugins written for the original Pot. Every run gets a fresh QuickJS engine that is gone
//! when the result is there, so installed plugins cost nothing while they are not used.
mod files;

use files::Files;
use ocrd_core::i18n::t;
use ocrd_core::ports::HttpRequest;
use ocrd_core::{plugin::Plugin, provider::Job, text};
use rquickjs::{CatchResultExt, Context, Function, Runtime};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// A program a plugin wants to run.
pub struct Launch {
    /// A file in the folder of the plugin, or something to look for where the system looks.
    pub program: String,
    pub args: Vec<String>,
    /// Where the plugin is, and where the program runs.
    pub dir: PathBuf,
    /// When it has to be done.
    pub time: Duration,
}
pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

/// Performs one request.
pub type Fetch = Rc<dyn Fn(&HttpRequest) -> Result<Reply, String>>;
/// Runs one program to its end.
pub type Start = Rc<dyn Fn(Launch) -> Result<Output, String>>;

/// Fills a buffer.
pub type Random = Rc<dyn Fn(&mut [u8])>;

/// What the platform provides.
#[derive(Clone)]
pub struct Host {
    pub fetch: Fetch,
    /// Refuses unless the user has allowed programs to this plugin. Ends the program with all it
    /// has started when the time is up or nobody waits for the result any more.
    pub run: Start,
    /// Sleeps for that long, or until nobody waits for the result any more. Returns whether to go on.
    pub pause: Rc<dyn Fn(Duration) -> bool>,
    /// Called with intermediate results of streaming plugins.
    pub partial: Rc<dyn Fn(String)>,
    /// Bytes from the system's random generator.
    pub random: Random,
    pub cache_dir: PathBuf,
}

const LIMIT: Duration = Duration::from_secs(90);
/// Files a plugin reads as a whole.
const LARGE: u64 = 64 << 20;

struct Run {
    host: Host,
    started: Instant,
    id: String,
    dir: PathBuf,
    files: Files,
    detected: String,
    done: Option<Result<String, String>>,
    databases: HashMap<String, ocrd_store::Db>,
}

/// Part of the user's screen, which nobody needs to find on the disk afterwards.
struct Shown(PathBuf);
impl Drop for Shown {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub fn run(plugin: &Plugin, job: &Job, host: Host) -> Result<String, String> {
    let _ = std::fs::create_dir_all(&host.cache_dir);
    // Offline recognisers hand this file to the program they ship.
    let mut shown = None;
    if !job.image.is_empty() && plugin.script.contains("pot_screenshot_cut") {
        let file = &shown.insert(Shown(host.cache_dir.join("pot_screenshot_cut.png"))).0;
        std::fs::write(file, text::unbase64(&job.image)).map_err(|e| e.to_string())?;
    }
    let started = Instant::now();
    let pause = host.pause.clone();
    // Why the plugin may not go on, if that is so.
    let over = move || {
        if !pause(Duration::ZERO) { Some("stopped") } else if started.elapsed() > LIMIT { Some(t("The plugin took too long.")) } else { None }
    };
    let dir = std::path::absolute(&plugin.dir).map_err(|e| e.to_string())?;
    let files = Files::new(&dir, &host.cache_dir, job.config.values());
    let state = Rc::new(RefCell::new(Run { host, started, id: plugin.id.clone(), dir, files, detected: job.detected.clone(), done: None, databases: HashMap::new() }));
    let rt = Runtime::new().map_err(|e| e.to_string())?;
    rt.set_memory_limit(256 << 20);
    rt.set_max_stack_size(768 << 10);
    let ends = over.clone();
    rt.set_interrupt_handler(Some(Box::new(move || ends().is_some())));
    let context = Context::full(&rt).map_err(|e| e.to_string())?;
    context.with(|ctx| -> Result<(), String> {
        let s = state.clone();
        let native = Function::new(ctx.clone(), move |name: String, arg: String| -> String {
            let arg = serde_json::from_str(&arg).unwrap_or(Value::Null);
            match host_call(&s, &name, arg) {
                Ok(v) => json!({ "ok": v }),
                Err(e) => json!({ "error": e }),
            }
            .to_string()
        });
        let fail = |e: rquickjs::CaughtError| e.to_string();
        ctx.globals().set("__host", native.catch(&ctx).map_err(fail)?).catch(&ctx).map_err(fail)?;
        ctx.eval::<(), _>(include_str!("../js/host.js")).catch(&ctx).map_err(fail)?;
        let args = match plugin.kind.as_str() {
            "recognize" => json!([job.image, job.from]),
            "collection" => json!([job.text, job.result]),
            _ => json!([job.text, job.from, job.to]),
        };
        let start: Function = ctx.globals().get("__run").catch(&ctx).map_err(fail)?;
        let value = |v: Value| ctx.json_parse(v.to_string());
        start.call::<_, ()>((plugin.script.as_str(), plugin.kind.as_str(), value(args).catch(&ctx).map_err(fail)?, value(json!(job.config)).catch(&ctx).map_err(fail)?)).catch(&ctx).map_err(fail)
    })?;
    loop {
        if let Some(r) = state.borrow_mut().done.take() {
            return r;
        }
        if let Some(why) = over() {
            return Err(why.into());
        }
        let wait: i64 = context.with(|ctx| {
            // A promise that fails without anyone listening is not our result; keep going.
            while ctx.drain_jobs().is_err() {
                if let Some(why) = over() {
                    return Err(why.to_string());
                }
            }
            let tick: Function = ctx.globals().get("__tick").catch(&ctx).map_err(|e| e.to_string())?;
            tick.call::<_, f64>(()).catch(&ctx).map(|v| v as i64).map_err(|e| e.to_string())
        })?;
        if state.borrow().done.is_none() && !rt.is_job_pending() {
            if wait < 0 {
                return Err(t("the plugin ended without a result").into());
            }
            let pause = state.borrow().host.pause.clone();
            pause(Duration::from_millis(wait.clamp(1, 1000) as u64));
        }
    }
}

fn host_call(state: &Rc<RefCell<Run>>, name: &str, arg: Value) -> Result<Value, String> {
    let s = |k: &str| arg[k].as_str().unwrap_or_default();
    let list = |k: &str| arg[k].as_array().cloned().unwrap_or_default();
    let file = || {
        let path = state.borrow().files.find(s("path"), s("dir") == "cache")?;
        let mut data = Vec::new();
        let read = std::fs::File::open(path).and_then(|f| f.take(LARGE + 1).read_to_end(&mut data));
        read.map_err(|e| format!("{}: {e}", s("path")))?;
        if data.len() as u64 > LARGE { Err(format!("{}: {}", s("path"), t("The file is too large."))) } else { Ok(data) }
    };
    let host = state.borrow().host.clone();
    let left = LIMIT.saturating_sub(state.borrow().started.elapsed());
    Ok(match name {
        "env" => {
            let st = state.borrow();
            // Plugins glue file names on, so the trailing separator matters.
            let dir = |p: &Path| format!("{}{}", p.display(), std::path::MAIN_SEPARATOR);
            let os = if cfg!(windows) { "Windows_NT" } else if cfg!(target_os = "macos") { "Darwin" } else { "Linux" };
            json!({ "cacheDir": dir(&host.cache_dir), "pluginDir": st.dir.display().to_string(), "osType": os, "detected": st.detected })
        }
        "fetch" => {
            let headers = list("headers").iter().map(|h| (h[0].as_str().unwrap_or_default().into(), h[1].as_str().unwrap_or_default().into())).collect();
            let body = text::unbase64(s("body"));
            let timeout_ms = (arg["timeout"].as_f64().unwrap_or(60_000.0) as u32).min(left.as_millis() as u32);
            let r = (host.fetch)(&HttpRequest { method: s("method").into(), url: escape(s("url")), headers, body, timeout_ms, ..Default::default() })?;
            let body = if arg["binary"] == true { text::base64(&r.body) } else { String::from_utf8_lossy(&r.body).into_owned() };
            json!({ "status": r.status, "headers": r.headers, "body": body })
        }
        "partial" => {
            (host.partial)(arg.as_str().unwrap_or_default().into());
            Value::Null
        }
        "done" => {
            let r = arg["error"].as_str().map_or_else(|| Ok(s("text").to_string()), |e| Err(e.to_string()));
            state.borrow_mut().done.get_or_insert(r);
            Value::Null
        }
        "random" => {
            let mut b = vec![0; arg.as_u64().unwrap_or(0).min(1 << 16) as usize];
            (host.random)(&mut b);
            text::base64(&b).into()
        }
        "decode" => match s("label").to_ascii_lowercase().as_str() {
            "utf-8" | "utf8" => String::from_utf8_lossy(&text::unbase64(s("data"))).trim_start_matches('\u{FEFF}').into(),
            other => return Err(format!("unsupported encoding {other}")),
        },
        "readText" => String::from_utf8(file()?).map_err(|e| format!("{}: {e}", s("path")))?.into(),
        "readBinary" => text::base64(&file()?).into(),
        "sql" => {
            let name = s("path").trim_start_matches("sqlite:").to_string();
            let mut st = state.borrow_mut();
            // The original kept plugins in plugins/<kind>/<id>, and some spell that out.
            let own = name.split_once(&format!("{}/", st.id)).map_or(name.as_str(), |(_, rest)| rest);
            let path = st.files.find(own, false)?;
            let started = st.started;
            let db = match st.databases.entry(name) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let pause = host.pause.clone();
                    e.insert(ocrd_store::Db::confined(&path, Box::new(move || pause(Duration::ZERO) && started.elapsed() < LIMIT))?)
                }
            };
            db.query(s("sql"), &list("args"))?.into()
        }
        "run" => {
            let dir = state.borrow().dir.clone();
            let args = list("args").iter().filter_map(Value::as_str).map(String::from).collect();
            let out = (host.run)(Launch { program: s("cmd").into(), args, dir, time: left })?;
            json!({ "stdout": out.stdout, "stderr": out.stderr, "status": out.code })
        }
        "cryptoJs" => include_str!("../js/crypto-js.min.js").into(),
        "log" => {
            if std::env::var_os("OCRD_PLUGIN_LOG").is_some() {
                eprintln!("{}", arg.as_str().unwrap_or_default());
            }
            Value::Null
        }
        _ => return Err(format!("unknown host function {name}")),
    })
}

/// Browsers and Tauri escape what does not belong into a URL; WinHTTP and others do not.
fn escape(url: &str) -> String {
    url.bytes().fold(String::with_capacity(url.len()), |mut out, b| {
        match b {
            b' ' | b'"' | b'<' | b'>' | b'`' | b'{' | b'}' | b'|' | b'\\' | b'^' | 0..=31 | 127.. => out.push_str(&format!("%{b:02X}")),
            _ => out.push(b as char),
        }
        out
    })
}
