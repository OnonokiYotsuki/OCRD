//! Executes one provider manifest: a sans-IO state machine fed with HTTP events.
use crate::expr::{self, Scope};
use crate::layout::{Quad, Reading};
use crate::ports::{HttpEvent, HttpRequest, PICTURE, Program};
use crate::registry::Provider;
use crate::text::{Utf8Stream, html_unescape, unbase64, url_encode};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Job {
    pub text: String,
    /// Core language codes; `from` may be "auto".
    pub from: String,
    pub to: String,
    pub detected: String,
    /// Base64 PNG for recognisers.
    pub image: String,
    /// Recognisers on this computer: join the lines of each paragraph.
    pub paragraphs: bool,
    /// Scale factor of the screen the picture was taken from. Tells recognisers how large text is
    /// there; 0 if unknown.
    pub screen: f32,
    /// Translation result, for vocabulary services.
    pub result: String,
    pub config: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fail {
    /// A required field is empty; the payload is its key.
    Setup(String),
    Unsupported,
    /// The service answered that it knows nothing about the text.
    NotFound,
    Service(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Output {
    Idle,
    Send(HttpRequest),
    /// Full text so far, not a delta.
    Partial(String),
    Done(String),
    Failed(Fail),
}

pub struct Run {
    provider: Arc<Provider>,
    job: Job,
    from: String,
    to: String,
    vars: HashMap<String, Vec<u8>>,
    /// Position in the manifest's `variants`, when it knows several ways to ask.
    variant: usize,
    /// Why an earlier variant failed; more telling than what the fallback says.
    first_failure: Option<String>,
    retried: bool,
    step: usize,
    status: u16,
    utf8: Utf8Stream,
    raw: String,
    line_start: usize,
    acc: String,
}

/// Dotted path with `*` for "every element" and `[key=value]` to pick matching objects.
pub fn select<'a>(v: &'a Value, path: &str) -> Vec<&'a Value> {
    let mut cur = vec![v];
    for seg in path.split('.').filter(|s| !s.is_empty()) {
        cur = cur
            .into_iter()
            .flat_map(|v| -> Vec<&'a Value> {
                if seg == "*" {
                    return match v {
                        Value::Array(a) => a.iter().collect(),
                        Value::Object(o) => o.values().collect(),
                        _ => vec![],
                    };
                }
                if let Some((k, want)) = seg.strip_prefix('[').and_then(|s| s.strip_suffix(']')).and_then(|s| s.split_once('=')) {
                    return v.as_array().into_iter().flatten().filter(|e| scalar(&e[k]) == want).collect();
                }
                match v {
                    Value::Array(a) => seg.parse::<usize>().ok().and_then(|i| a.get(i)).into_iter().collect(),
                    v => v.get(seg).into_iter().collect(),
                }
            })
            .collect();
    }
    cur
}

fn scalar(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        v => v.to_string(),
    }
}

fn join(v: &Value, path: &str, sep: &str) -> Option<String> {
    let parts: Vec<String> = select(v, path).into_iter().filter(|v| !v.is_null()).map(scalar).collect();
    (!parts.is_empty()).then(|| parts.join(sep))
}

/// Reasoning models put their scratch work in a leading `<think>` block.
fn strip_reasoning(s: &str) -> &str {
    let t = s.trim_start();
    if let Some(rest) = t.strip_prefix("<think>") {
        return rest.split_once("</think>").map_or("", |(_, answer)| answer.trim_start());
    }
    if !t.is_empty() && "<think>".starts_with(t) { "" } else { t }
}

struct Env<'a>(&'a Run, Option<&'a [u8]>);
impl Scope for Env<'_> {
    fn get(&self, name: &str) -> Option<Vec<u8>> {
        let r = self.0;
        if let Some(k) = name.strip_prefix("config.") {
            let set = r.job.config.get(k).filter(|v| !v.is_empty());
            return Some(set.or_else(|| r.provider.fields.iter().find(|f| f.key == k).map(|f| &f.default))?.clone().into_bytes());
        }
        Some(match name {
            "text" => r.job.text.clone().into_bytes(),
            "from" => r.from.clone().into_bytes(),
            "to" => r.to.clone().into_bytes(),
            "detected" => r.provider.language(&r.job.detected).unwrap_or(&r.job.detected).as_bytes().to_vec(),
            "image" => r.job.image.clone().into_bytes(),
            "image_path" => PICTURE.into(),
            "paragraphs" => if r.job.paragraphs { b"1".to_vec() } else { vec![] },
            "dir" => r.provider.dir.clone().into_bytes(),
            "result" => r.job.result.clone().into_bytes(),
            "body" => self.1?.to_vec(),
            _ => r.vars.get(name)?.clone(),
        })
    }
}

fn render_deep(v: &Value, env: &Env) -> Result<Value, String> {
    Ok(match v {
        Value::String(s) if s.contains("${") => Value::String(expr::render(s, env)?),
        Value::Array(a) => Value::Array(a.iter().map(|v| render_deep(v, env)).collect::<Result<_, _>>()?),
        // `"?key"` leaves the key out when its value renders empty.
        Value::Object(o) => {
            let mut out = serde_json::Map::new();
            for (k, v) in o {
                let v = render_deep(v, env)?;
                match k.strip_prefix('?') {
                    Some(_) if v == "" => {}
                    Some(k) => drop(out.insert(k.into(), v)),
                    None => drop(out.insert(k.clone(), v)),
                }
            }
            Value::Object(out)
        }
        v => v.clone(),
    })
}

/// The part of a manifest a variant describes: `request`, `response` and whatever belongs to them.
fn part(spec: &Value, variant: usize) -> &Value {
    spec["variants"].get(variant).unwrap_or(spec)
}

fn service(m: impl Into<String>) -> Output {
    Output::Failed(Fail::Service(m.into()))
}

impl Run {
    pub fn new(provider: Arc<Provider>, job: Job) -> Run {
        Run { provider, job, from: String::new(), to: String::new(), vars: HashMap::new(), variant: 0, first_failure: None, retried: false, step: 0, status: 0, utf8: Utf8Stream::default(), raw: String::new(), line_start: 0, acc: String::new() }
    }

    pub fn start(&mut self) -> Output {
        let p = self.provider.clone();
        let empty = |k: &str| self.job.config.get(k).is_none_or(|v| v.trim().is_empty());
        let spared = |t: &str| expr::render(t, &Env(self, None)).is_ok_and(|v| !v.is_empty());
        if let Some(f) = p.fields.iter().find(|f| !f.optional && empty(&f.key) && !spared(&f.unless)) {
            return Output::Failed(Fail::Setup(f.key.clone()));
        }
        if !p.languages.is_empty() {
            let from = p.language(&self.job.from).or_else(|| p.language(&self.job.detected));
            let to = if self.job.to.is_empty() { Some("") } else { p.language(&self.job.to) };
            let (Some(from), Some(to)) = (from, to) else { return Output::Failed(Fail::Unsupported) };
            (self.from, self.to) = (from.into(), to.into());
        }
        if !self.applies(0) && !self.next_variant() {
            return Output::Failed(Fail::Unsupported);
        }
        self.advance().unwrap_or_else(service)
    }

    fn spec(&self) -> &Value {
        part(&self.provider.spec, self.variant)
    }
    fn steps(&self) -> &[Value] {
        self.spec()["steps"].as_array().map_or(&[], Vec::as_slice)
    }

    fn applies(&self, variant: usize) -> bool {
        let cond = part(&self.provider.spec, variant)["if"].as_str();
        cond.is_none_or(|c| expr::render(c, &Env(self, None)).is_ok_and(|v| !v.is_empty()))
    }
    fn next_variant(&mut self) -> bool {
        let count = self.provider.spec["variants"].as_array().map_or(0, Vec::len);
        let Some(next) = (self.variant + 1..count).find(|i| self.applies(*i)) else { return false };
        (self.variant, self.step, self.retried) = (next, 0, false);
        true
    }

    fn advance(&mut self) -> Result<Output, String> {
        loop {
            let provider = self.provider.clone();
            let spec = part(&provider.spec, self.variant);
            let steps = spec["steps"].as_array().map_or(&[][..], Vec::as_slice);
            let node = steps.get(self.step).unwrap_or(spec);
            if let Some(cond) = node["if"].as_str().filter(|_| self.step < steps.len())
                && expr::render(cond, &Env(self, None))?.is_empty()
            {
                self.step += 1;
                continue;
            }
            self.set_vars(&node["vars"], None)?;
            (self.raw, self.acc, self.line_start, self.status) = Default::default();
            return Ok(Output::Send(if node["command"].is_object() { self.command(&node["command"])? } else { self.build(&node["request"], &node["sign"])? }));
        }
    }

    fn set_vars(&mut self, vars: &Value, body: Option<&[u8]>) -> Result<(), String> {
        for (k, v) in vars.as_object().into_iter().flatten() {
            let v = expr::render_bytes(v.as_str().unwrap_or_default(), &Env(self, body))?;
            self.vars.insert(k.clone(), v);
        }
        Ok(())
    }

    fn build(&mut self, r: &Value, sign: &Value) -> Result<HttpRequest, String> {
        let env = Env(self, None);
        let mut content_type = None;
        let body: Vec<u8> = if !r["json"].is_null() {
            let mut v = render_deep(&r["json"], &env)?;
            if let Some(extra) = r["merge"].as_str() {
                let extra = expr::render(extra, &env)?;
                if !extra.trim().is_empty() {
                    let extra: Value = serde_json::from_str(&extra).map_err(|e| format!("extra parameters: {e}"))?;
                    for (k, x) in extra.as_object().into_iter().flatten() {
                        v[k] = x.clone();
                    }
                }
            }
            content_type = Some("application/json".to_string());
            v.to_string().into_bytes()
        } else if let Some(form) = r["form"].as_object() {
            content_type = Some("application/x-www-form-urlencoded".into());
            pairs(form, &env)?.into_bytes()
        } else if let Some(parts) = r["multipart"].as_object() {
            let boundary = format!("ocrd{}", crate::text::nonce(24, b"abcdefghijklmnopqrstuvwxyz0123456789"));
            content_type = Some(format!("multipart/form-data; boundary={boundary}"));
            let mut b = Vec::new();
            for (k, v) in parts {
                let (file, data) = if v.is_object() { (v["filename"].as_str(), v["data"].as_str()) } else { (None, v.as_str()) };
                let name = file.map_or(String::new(), |f| format!("; filename=\"{f}\"\r\nContent-Type: image/png"));
                b.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"{name}\r\n\r\n").into_bytes());
                b.extend(expr::render_bytes(data.unwrap_or_default(), &env)?);
                b.extend(b"\r\n");
            }
            b.extend(format!("--{boundary}--\r\n").into_bytes());
            b
        } else {
            expr::render_bytes(r["body"].as_str().unwrap_or_default(), &env)?
        };
        self.set_vars(sign, Some(&body))?;
        let env = Env(self, Some(&body));
        let mut url = expr::render(r["url"].as_str().unwrap_or_default(), &env)?;
        if !url.contains("://") {
            url.insert_str(0, "https://");
        }
        if let Some(q) = r["query"].as_object() {
            url.push(if url.contains('?') { '&' } else { '?' });
            url.push_str(&pairs(q, &env)?);
        }
        let mut headers = Vec::new();
        for (k, v) in r["headers"].as_object().into_iter().flatten() {
            let v = expr::render(v.as_str().unwrap_or_default(), &env)?;
            if k.eq_ignore_ascii_case("content-type") {
                content_type = Some(v);
            } else if !v.is_empty() {
                headers.push((k.clone(), v.replace(['\r', '\n'], "")));
            }
        }
        if let Some(c) = content_type {
            headers.push(("Content-Type".into(), c));
        }
        let method = r["method"].as_str().unwrap_or(if body.is_empty() { "GET" } else { "POST" });
        // Nobody drops connections on the way to a server at home; if it is off, trying again only takes time.
        self.retried |= crate::expr::is_local(&url);
        Ok(HttpRequest { method: method.into(), url, headers, body, timeout_ms: r["timeout"].as_u64().unwrap_or(60) as u32 * 1000, program: None })
    }

    /// What to start, and what to tell it.
    fn command(&self, c: &Value) -> Result<HttpRequest, String> {
        let env = Env(self, None);
        let text = |v: &Value| expr::render(v.as_str().unwrap_or_default(), &env);
        let mut args = vec![];
        match &c["args"] {
            // Written by the user as one line.
            Value::String(s) => {
                for a in crate::text::words(&expr::render(s, &env)?) {
                    let fill = [("{image}", PICTURE), ("{text}", self.job.text.as_str()), ("{from}", self.from.as_str()), ("{to}", self.to.as_str())];
                    args.push(fill.iter().fold(a, |a, (k, v)| a.replace(k, v)));
                }
            }
            v => {
                for a in v.as_array().into_iter().flatten() {
                    match a {
                        // A group is left out when one of its values is empty.
                        Value::Array(g) => {
                            let g = g.iter().map(text).collect::<Result<Vec<_>, _>>()?;
                            if g.iter().all(|a| !a.is_empty()) {
                                args.extend(g);
                            }
                        }
                        a => args.push(text(a)?),
                    }
                }
            }
        }
        let body = if c["json"].is_null() { expr::render_bytes(c["stdin"].as_str().unwrap_or_default(), &env)? } else { format!("{}\n", render_deep(&c["json"], &env)?).into_bytes() };
        let shown = args.iter().any(|a| a.contains(PICTURE)) || String::from_utf8_lossy(&body).contains(PICTURE);
        let program = Program {
            names: self.provider.programs(c, &env)?,
            dir: if c["dir"].is_null() { self.provider.dir.clone() } else { text(&c["dir"])? },
            args,
            env: c["env"].as_object().into_iter().flatten().map(|(k, v)| Ok((k.clone(), text(v)?))).collect::<Result<_, String>>()?,
            picture: if shown { unbase64(&self.job.image) } else { vec![] },
        };
        Ok(HttpRequest { method: String::new(), url: String::new(), headers: vec![], body, timeout_ms: c["timeout"].as_u64().unwrap_or(60) as u32 * 1000, program: Some(Box::new(program)) })
    }

    pub fn on_http(&mut self, ev: HttpEvent) -> Output {
        let broken = matches!(ev, HttpEvent::End(Err(_)));
        let out = self.handle(ev);
        let Output::Failed(Fail::Service(why)) = &out else { return out };
        if broken && !self.retried && self.spec()["retry"] == true {
            self.retried = true;
        } else {
            let why = why.clone();
            if !self.next_variant() {
                return service(self.first_failure.take().unwrap_or(why));
            }
            self.first_failure.get_or_insert(why);
        }
        self.advance().unwrap_or_else(service)
    }

    fn handle(&mut self, ev: HttpEvent) -> Output {
        match ev {
            HttpEvent::Head(s) => {
                self.status = s;
                Output::Idle
            }
            HttpEvent::Data(d) => {
                let text = self.utf8.push(&d);
                self.raw.push_str(&text);
                if self.streaming() && self.drain_lines(false) { Output::Partial(strip_reasoning(&self.acc).into()) } else { Output::Idle }
            }
            HttpEvent::End(Err(e)) => {
                // For services at home: what is probably switched off.
                let hint = crate::registry::localized(&self.provider.spec["unreachable"], crate::i18n::current());
                service(if self.status == 0 && !hint.is_empty() { format!("{hint}\n{e}") } else { e })
            }
            HttpEvent::End(Ok(())) => self.finish(),
        }
    }

    fn streaming(&self) -> bool {
        self.step >= self.steps().len() && self.status < 400 && self.spec()["response"]["stream"].is_string()
    }

    /// Consumes complete lines; returns whether new text arrived.
    fn drain_lines(&mut self, end: bool) -> bool {
        // The answer is the text itself.
        if self.spec()["response"]["stream"] == "text" {
            let grew = self.raw.len() > self.line_start;
            self.line_start = self.raw.len();
            self.acc.clone_from(&self.raw);
            return grew;
        }
        let sse = self.spec()["response"]["stream"] == "sse";
        let delta = self.spec()["response"]["delta"].as_str().unwrap_or_default().to_string();
        let mut grew = false;
        loop {
            let rest = &self.raw[self.line_start..];
            let len = match rest.find('\n') {
                Some(n) => n + 1,
                None if end && !rest.is_empty() => rest.len(),
                None => return grew,
            };
            let mut line = rest[..len].trim();
            if sse {
                line = line.strip_prefix("data:").map_or("", str::trim);
            }
            if line.starts_with('{')
                && let Ok(v) = serde_json::from_str::<Value>(line)
                && let Some(t) = delta.split('|').find_map(|part| join(&v, part, "").filter(|t| !t.is_empty()))
            {
                self.acc.push_str(&t);
                grew = true;
            }
            self.line_start += len;
        }
    }

    fn finish(&mut self) -> Output {
        let provider = self.provider.clone();
        let last = self.step >= self.steps().len();
        let node = if last { part(&provider.spec, self.variant) } else { &self.steps()[self.step].clone() };
        if self.streaming() {
            self.drain_lines(true);
            let t = strip_reasoning(&self.acc).trim();
            if !t.is_empty() {
                return Output::Done(t.into());
            }
        }
        // Google puts a line in front that keeps other sites from loading the answer as a script.
        let raw = self.raw.trim();
        let mut parsed: Option<Value> = serde_json::from_str(raw.strip_prefix(")]}'").unwrap_or(raw)).ok();
        if parsed.is_none() && node["command"].is_object() && node["response"]["plain"] != true {
            // Programs like to say something before the answer.
            parsed = raw.lines().rev().filter(|l| l.trim_start().starts_with(['{', '['])).find_map(|l| serde_json::from_str(l).ok());
        }
        let spec = &node["response"];
        let v = parsed.unwrap_or_else(|| if spec["plain"] == true { Value::String(self.raw.clone()) } else { Value::Null });
        if !last {
            if node["optional"] == true {
                self.step += 1;
                return self.advance().unwrap_or_else(service);
            }
            for (k, path) in node["save"].as_object().into_iter().flatten() {
                let path = match expr::render(path.as_str().unwrap_or_default(), &Env(self, None)) {
                    Ok(p) => p,
                    Err(e) => return service(e),
                };
                let got = join(&v, &path, "").unwrap_or_default();
                if got.is_empty() && node["allow_missing"] != true {
                    return service(self.describe(&v, &node["error"]));
                }
                self.vars.insert(k.clone(), got.into_bytes());
            }
            self.step += 1;
            return self.advance().unwrap_or_else(service);
        }
        if self.status >= 400 {
            return service(self.describe(&v, &spec["error"]));
        }
        // `"empty": ["code", "101"]` tells how an answer without any text looks, `ok` how a good one does.
        let says = |rule: &Value| rule.as_array().is_some_and(|r| r.len() > 1 && join(&v, r[0].as_str().unwrap_or_default(), "").is_some_and(|s| r[1..].iter().any(|w| scalar(w) == s)));
        if says(&spec["empty"]) {
            return Output::Done(String::new());
        }
        if spec["ok"].is_array() && !says(&spec["ok"]) {
            return service(self.describe(&v, &spec["error"]));
        }
        if spec["boxes"].is_object() {
            let r = boxes(&v, &spec["boxes"]);
            return Output::Done(if self.job.paragraphs { r.paragraphs } else { r.lines });
        }
        match extract(&v, spec, is_word(&self.job.text)) {
            Some(t) if !t.trim().is_empty() || spec["allow_empty"] == true => Output::Done(strip_reasoning(&t).trim().into()),
            _ if spec["not_found"] == true => Output::Failed(Fail::NotFound),
            _ => service(self.describe(&v, &spec["error"])),
        }
    }

    fn describe(&self, v: &Value, paths: &Value) -> String {
        let list = match paths {
            Value::String(s) => vec![s.as_str()],
            Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
            _ => vec![],
        };
        let known = list.iter().chain(&["error.message", "0.error.message", "message", "error_msg", "error", "detail"]).filter_map(|p| join(v, p, " ")).find(|s| !s.is_empty() && !s.starts_with('{'));
        let detail = known.unwrap_or_else(|| {
            let t = self.raw.trim();
            if t.starts_with('<') { String::new() } else { t.chars().take(240).collect() }
        });
        match (self.status >= 400, detail.is_empty()) {
            (true, true) => format!("HTTP {}", self.status),
            (true, false) => format!("HTTP {}: {detail}", self.status),
            (false, true) => "empty response".into(),
            (false, false) => detail,
        }
    }
}

fn pairs(o: &serde_json::Map<String, Value>, env: &Env) -> Result<String, String> {
    let mut parts = Vec::new();
    for (k, v) in o {
        let raw = v.as_str().map_or_else(|| Ok(scalar(v).into_bytes()), |t| expr::render_bytes(t, env))?;
        parts.push(format!("{k}={}", url_encode(&raw)));
    }
    Ok(parts.join("&"))
}

/// Whether the text looks like a dictionary look-up rather than a passage.
pub fn is_word(text: &str) -> bool {
    let t = text.trim();
    let n = t.chars().count();
    let cjk = t.chars().filter(|c| crate::text::is_cjk(*c)).count();
    n > 0 && n <= 40 && cjk <= 6 && t.split_whitespace().count() <= 3 && !t.contains(['\n', '.', '。', '!', '！', '?', '？', ',', '，', ';', '/', ':'])
}

/// Lines with the places where they are. A place is either four corners, `[[x, y], …]` from the top
/// left of the text on, or `[left, top, right, bottom]`.
fn boxes(v: &Value, spec: &Value) -> Reading {
    let (mut places, mut texts) = (vec![], vec![]);
    for r in select(v, spec["rows"].as_str().unwrap_or_default()) {
        let n = |v: &Value| v.as_f64().unwrap_or_default() as f32;
        let corners: Vec<(f32, f32)> = match select(r, spec["box"].as_str().unwrap_or("box")).first().and_then(|b| b.as_array()) {
            Some(b) if b.len() == 4 && b[0].is_array() => b.iter().map(|p| (n(&p[0]), n(&p[1]))).collect(),
            Some(b) if b.len() == 4 => {
                let [l, t, r, b] = [n(&b[0]), n(&b[1]), n(&b[2]), n(&b[3])];
                vec![(l, t), (r, t), (r, b), (l, b)]
            }
            _ => continue,
        };
        let text = join(r, spec["text"].as_str().unwrap_or("text"), "").unwrap_or_default();
        if let (Ok(c), false) = (corners.try_into(), text.trim().is_empty()) {
            places.push(Quad::from_corners(c));
            texts.push(crate::text::tighten_cjk(text.trim()));
        }
    }
    Reading::of(&places, &texts)
}

fn extract(v: &Value, spec: &Value, word: bool) -> Option<String> {
    let s = |k: &str, d: &'static str| spec[k].as_str().map_or(d.to_string(), str::to_string);
    let decoded;
    let v = if let Some(path) = spec["base64_json"].as_str() {
        decoded = serde_json::from_slice(&unbase64(&join(v, path, "")?)).ok()?;
        &decoded
    } else if let Some(path) = spec["json"].as_str() {
        decoded = serde_json::from_str(&join(v, path, "")?).ok()?;
        &decoded
    } else {
        v
    };
    let sep = s("join", "");
    let mut out = if let Some(rows) = spec["rows"].as_str() {
        // `gap` tells which rows are to be set off from the one before by a space.
        let gap = |r: &Value| spec["gap"].as_str().is_some_and(|p| select(r, p).first().is_some_and(|v| **v == true));
        let rows = select(v, rows).into_iter().filter_map(|r| join(r, &s("text", ""), &sep).map(|t| if gap(r) { format!(" {t}") } else { t }));
        let rows: Vec<String> = rows.collect();
        rows.join(&s("row_join", "\n"))
    } else {
        s("text", "").split('|').find_map(|p| join(v, p, &sep)).unwrap_or_default()
    };
    if spec["html"] == true {
        out = html_unescape(&out);
    }
    if spec["tighten"] == true {
        // Engines for Latin scripts put a space after every Chinese character.
        out = out.lines().map(|l| crate::text::tighten_cjk(l.trim_end())).collect::<Vec<_>>().join("\n");
    }
    for pair in spec["replace"].as_array().map_or(&[][..], Vec::as_slice).as_chunks::<2>().0 {
        out = out.replace(pair[0].as_str().unwrap_or_default(), pair[1].as_str().unwrap_or_default());
    }
    for line in if word { dictionary(v, &spec["dict"]) } else { vec![] } {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&line);
    }
    (!out.is_empty() || spec["allow_empty"] == true).then_some(out)
}

/// Pronunciations and senses for single-word look-ups, rendered as plain lines.
fn dictionary(v: &Value, d: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let mut sounds = Vec::new();
    for (label, path) in d["phonetic"].as_object().into_iter().flatten() {
        if let Some(p) = join(v, path.as_str().unwrap_or_default(), " ").filter(|p| !p.is_empty()) {
            let p = p.trim_matches('/');
            sounds.push(if label.is_empty() { format!("/{p}/") } else { format!("{label} /{p}/") });
        }
    }
    if !sounds.is_empty() {
        lines.push(sounds.join("   "));
    }
    if let Some(p) = d["lines"].as_str() {
        lines.extend(select(v, p).into_iter().map(scalar));
    }
    if let Some(p) = d["groups"].as_str() {
        for g in select(v, p) {
            let trait_ = join(g, d["trait"].as_str().unwrap_or("-"), "").unwrap_or_default();
            let terms: Vec<String> = select(g, d["terms"].as_str().unwrap_or_default()).into_iter().take(8).map(scalar).collect();
            let note = join(g, d["note"].as_str().unwrap_or("-"), "").unwrap_or_default();
            if !terms.is_empty() {
                lines.push(format!("{trait_}  {}  {note}", terms.join(d["sep"].as_str().unwrap_or(", "))).trim().to_string());
            }
        }
    }
    lines
}
