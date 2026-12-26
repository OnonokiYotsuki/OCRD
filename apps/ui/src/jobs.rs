//! Requests outside the result cards: text recognition, vocabulary lists, service tests.
use crate::post::{Msg, Post};
use ocrd_core::i18n::t;
use ocrd_core::ports::*;
use ocrd_core::provider::{Fail, Job, Output, Run};
use ocrd_core::registry::Provider;
use ocrd_core::{config::Proxy, png, text};
use ocrd_win::work::{self, Running, Stop};
use ocrd_win::{http::WinHttp, secrets};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The connections of this process and when they were used last. They stay when the popup that
/// opened them is closed.
static LINE: Mutex<Option<(Proxy, WinHttp)>> = Mutex::new(None);
static USED: Mutex<Option<Instant>> = Mutex::new(None);
/// Connections that are being made.
static AHEAD: LazyLock<Running> = LazyLock::new(Running::default);

fn line(proxy: &Proxy) -> WinHttp {
    let mut line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    if line.as_ref().is_none_or(|(p, _)| p != proxy) {
        *line = Some((proxy.clone(), WinHttp::new(proxy, &secrets::reveal(&proxy.password), Arc::new(|_, _| {}))));
    }
    line.as_ref().expect("just set").1.clone()
}
/// Connects to servers that are about to be needed, unless that was done a moment ago.
pub fn connect(proxy: &Proxy, servers: Vec<String>) {
    let recent = USED.lock().unwrap_or_else(|e| e.into_inner()).replace(Instant::now()).is_some_and(|t| t.elapsed() < Duration::from_secs(40));
    if recent || servers.is_empty() {
        return;
    }
    let line = line(proxy);
    for (i, s) in servers.into_iter().enumerate() {
        let (line, stop) = (line.clone(), AHEAD.begin(i as u64));
        work::spawn(move || {
            line.connect(&s, &stop);
            if !stop.is_set() {
                AHEAD.end(i as u64);
            }
        });
    }
}
/// Gives up connections that are not there yet: the popup they were meant for is gone.
pub fn hang_up() {
    if AHEAD.cancel_all() {
        // The next popup has to begin anew.
        *USED.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// The network session, opened on first use and shared by everything in the window.
#[derive(Clone)]
pub struct Net {
    cell: Arc<OnceLock<WinHttp>>,
    running: Running,
    proxy: Proxy,
    post: Post,
}
impl Net {
    pub fn new(proxy: &Proxy, post: &Post) -> Net {
        Net { cell: Default::default(), running: Default::default(), proxy: proxy.clone(), post: post.clone() }
    }
    pub fn get(&self) -> &WinHttp {
        self.cell.get_or_init(|| {
            let p = self.post.clone();
            line(&self.proxy).over(Arc::new(move |id, e| p.send(Msg::Http(id, e))), self.running.clone())
        })
    }
    pub fn send(&self, id: u64, r: HttpRequest) {
        *USED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        self.get().send(id, r);
    }
    /// Lists something that is cancelled like a request.
    pub fn begin(&self, id: u64) -> Stop {
        self.running.begin(id)
    }
    /// Runs something else that takes a while, such as a plugin, under the number of a request.
    pub fn task(&self, id: u64, f: impl FnOnce(&Net, &Stop) -> Result<String, String> + Send + 'static) {
        let (me, stop) = (self.clone(), self.begin(id));
        self.post.task(move || {
            let r = f(&me, &stop);
            (!stop.is_set()).then(|| {
                me.running.end(id);
                Msg::Script(id, r)
            })
        });
    }
    pub fn cancel_all(&self) {
        self.running.cancel_all();
    }
    pub fn cancel(&self, id: u64) {
        self.running.cancel(id);
    }
}

pub fn explain(f: &Fail) -> String {
    match f {
        Fail::Setup(k) if k == "model" => t("No model is chosen yet.").into(),
        Fail::Setup(_) => t("This service still needs its key.").into(),
        Fail::Unsupported => t("This service does not support these languages.").into(),
        Fail::NotFound => t("Not in the dictionary.").into(),
        Fail::Service(e) => worded(e),
    }
}
/// Puts what the number of an answer means in front of it.
pub fn worded(e: &str) -> String {
    if e == "empty response" {
        return t("The service sent an empty answer.").into();
    }
    let status = e.strip_prefix("HTTP ").and_then(|r| r.get(..3)?.parse::<u16>().ok());
    let meaning = match status {
        Some(401 | 403) => t("The service refused the request. If it needs a key, check that key."),
        Some(402) => t("The account at this service has no credit left."),
        Some(404) => t("The service does not know this address or model."),
        Some(408 | 429) => t("Too many requests at the moment. Try again in a while."),
        Some(500..) => t("The service has a problem of its own. Try again later."),
        _ => return e.into(),
    };
    format!("{meaning}\n{e}")
}

pub type Done<T> = (T, Result<String, String>);

/// `T` tells the caller what a result belongs to.
pub struct Jobs<T> {
    pub net: Net,
    next: u64,
    runs: HashMap<u64, (T, Option<Run>)>,
    /// What a job that is still running has so far.
    pub partial: Option<String>,
}

impl<T> Jobs<T> {
    pub fn new(net: Net) -> Jobs<T> {
        // Far away from the numbers the result cards use.
        Jobs { net, next: 1 << 40, runs: HashMap::new(), partial: None }
    }

    /// Results arrive through [`Jobs::on_http`] or [`Jobs::on_script`], except early failures.
    pub fn start(&mut self, tag: T, p: &Arc<Provider>, mut job: Job, image: Option<Arc<Image>>) -> Option<Done<T>> {
        self.next += 1;
        let id = self.next;
        let engine = p.spec["engine"].as_str().map(str::to_string);
        if let (Some(engine), Some(image)) = (engine, image.clone()) {
            self.runs.insert(id, (tag, None));
            self.net.task(id, move |_, stop| if engine == "qrcode" { crate::capture::read_codes(&image) } else { crate::reader::read(&engine, &image, &job, stop) });
            return None;
        }
        if let Some(i) = image {
            job.image = text::base64(&png::encode(&i));
        }
        if let Some(plugin) = p.plugin.clone() {
            for code in [&mut job.from, &mut job.to] {
                if let Some(own) = p.language(code) {
                    *code = own.into();
                }
            }
            self.runs.insert(id, (tag, None));
            self.net.task(id, move |net, stop| crate::script::run(&plugin, &job, net.get(), None, stop));
            return None;
        }
        let mut run = Run::new(p.clone(), job);
        let out = run.start();
        self.step(id, tag, run, out)
    }

    fn step(&mut self, id: u64, tag: T, run: Run, out: Output) -> Option<Done<T>> {
        match out {
            Output::Done(s) => return Some((tag, Ok(s))),
            Output::Failed(f) => return Some((tag, Err(explain(&f)))),
            Output::Send(r) => {
                self.runs.insert(id, (tag, Some(run)));
                self.net.send(id, r);
            }
            Output::Partial(s) => {
                self.partial = Some(s);
                self.runs.insert(id, (tag, Some(run)));
            }
            Output::Idle => drop(self.runs.insert(id, (tag, Some(run)))),
        }
        None
    }

    pub fn owns(&self, id: u64) -> bool {
        id > 1 << 40
    }
    pub fn on_http(&mut self, id: u64, e: HttpEvent) -> Option<Done<T>> {
        let (tag, run) = self.runs.remove(&id)?;
        let mut run = run?;
        let out = run.on_http(e);
        self.step(id, tag, run, out)
    }
    pub fn on_script(&mut self, id: u64, r: Result<String, String>) -> Option<Done<T>> {
        self.runs.remove(&id).map(|(tag, _)| (tag, r))
    }
    /// Whether there is one that is not finished.
    pub fn any(&self) -> bool {
        !self.runs.is_empty()
    }
    /// Ends requests whose results are no longer wanted.
    pub fn drop_if(&mut self, f: impl Fn(&T) -> bool) {
        let net = &self.net;
        self.runs.retain(|id, (tag, _)| {
            let gone = f(tag);
            if gone {
                net.cancel(*id);
            }
            !gone
        });
    }
}
