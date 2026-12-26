//! Finds mistakes in a manifest that would otherwise only show as strange behaviour: misspelt
//! keys, values nobody has set, broken templates. For authors of plugins, so it speaks English.
use crate::{expr, lang};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeSet;

const TOP: &[&str] = &["id", "kind", "name", "glyph", "color", "site", "note", "needs", "fields", "languages", "words_only", "local", "sees_lines", "unreachable", "models", "variants", "engine", "vendors", "download", "version", "author", "$schema"];
const PART: &[&str] = &["if", "vars", "request", "sign", "command", "response", "steps", "retry"];
const STEP: &[&str] = &["if", "vars", "request", "sign", "command", "response", "save", "optional", "allow_missing", "error"];
const REQUEST: &[&str] = &["url", "method", "query", "headers", "json", "merge", "form", "multipart", "body", "timeout"];
const COMMAND: &[&str] = &["program", "find", "args", "stdin", "json", "env", "dir", "timeout"];
const RESPONSE: &[&str] = &["text", "rows", "join", "row_join", "gap", "base64_json", "json", "html", "replace", "tighten", "plain", "allow_empty", "not_found", "stream", "delta", "error", "ok", "empty", "boxes", "dict"];
const FIELD: &[&str] = &["key", "name", "default", "hint", "secret", "optional", "unless", "multiline", "file"];
const GIVEN: &[&str] = &["text", "from", "to", "detected", "image", "image_path", "paragraphs", "dir", "result", "body"];

struct Check {
    found: Vec<String>,
    /// Names a template may use.
    names: BTreeSet<String>,
}

impl Check {
    fn keys(&mut self, at: &str, v: &Value, allowed: &[&[&str]]) {
        for k in v.as_object().into_iter().flat_map(|o| o.keys()) {
            if !allowed.iter().any(|a| a.contains(&k.as_str())) {
                self.found.push(format!("{at}: unknown key \"{k}\"; known are {}", allowed.concat().join(", ")));
            }
        }
    }
    /// All templates in a value of any shape.
    fn templates(&mut self, at: &str, v: &Value) {
        match v {
            Value::String(s) => {
                let asked = RefCell::new(BTreeSet::new());
                let r = expr::render(s, &|n: &str| {
                    asked.borrow_mut().insert(n.to_string());
                    Some(b"1".to_vec())
                });
                if let Err(e) = r {
                    self.found.push(format!("{at}: {e} in {s:?}"));
                }
                for n in asked.into_inner().difference(&self.names) {
                    self.found.push(format!("{at}: nothing sets ${{{n}}}"));
                }
            }
            Value::Array(a) => a.iter().enumerate().for_each(|(i, v)| self.templates(&format!("{at}[{i}]"), v)),
            Value::Object(o) => o.iter().for_each(|(k, v)| self.templates(&format!("{at}.{k}"), v)),
            _ => {}
        }
    }
    fn vars(&mut self, at: &str, v: &Value) {
        // They are set in the order in which they are written.
        for (k, v) in v.as_object().into_iter().flatten() {
            self.templates(&format!("{at}.{k}"), v);
            self.names.insert(k.clone());
        }
    }
    fn part(&mut self, at: &str, v: &Value, own: &[&[&str]]) {
        self.keys(at, v, own);
        self.templates(&format!("{at}.if"), &v["if"]);
        for (i, s) in v["steps"].as_array().into_iter().flatten().enumerate() {
            self.part(&format!("{at}.steps[{i}]"), s, &[STEP]);
            self.names.extend(s["save"].as_object().into_iter().flat_map(|o| o.keys().cloned()));
        }
        self.vars(&format!("{at}.vars"), &v["vars"]);
        self.vars(&format!("{at}.sign"), &v["sign"]);
        for (k, allowed) in [("request", REQUEST), ("command", COMMAND)] {
            if v[k].is_object() {
                self.keys(&format!("{at}.{k}"), &v[k], &[allowed]);
                self.templates(&format!("{at}.{k}"), &v[k]);
            }
        }
        if v["request"].is_object() && !v["request"]["url"].is_string() {
            self.found.push(format!("{at}.request: \"url\" is missing"));
        }
        if v["command"].is_object() && !v["command"]["program"].is_string() && !v["command"]["find"].is_array() {
            self.found.push(format!("{at}.command: \"program\" is missing"));
        }
        if (v["request"].is_object() || v["command"].is_object()) && !own.contains(&STEP) {
            self.response(&format!("{at}.response"), &v["response"]);
        }
    }
    fn response(&mut self, at: &str, r: &Value) {
        self.keys(at, r, &[RESPONSE]);
        let known = ["sse", "ndjson", "text"];
        match r["stream"].as_str() {
            Some(s) if !known.contains(&s) => self.found.push(format!("{at}.stream: must be one of {}", known.join(", "))),
            Some("sse" | "ndjson") if !r["delta"].is_string() => self.found.push(format!("{at}: a stream needs \"delta\", the path of the new text in every line")),
            _ => {}
        }
        if r["plain"] != true && r["stream"] != "text" && ["text", "delta", "boxes", "rows"].iter().all(|k| r[k].is_null()) {
            self.found.push(format!("{at}: say where the text is with \"text\", or set \"plain\": true if the answer is the text itself"));
        }
    }
}

/// What is wrong or suspicious, one sentence each. Nothing if all is well.
pub fn check(v: &Value) -> Vec<String> {
    let mut c = Check { found: vec![], names: GIVEN.iter().map(|s| s.to_string()).collect() };
    let kind = v["kind"].as_str().unwrap_or("translate");
    if v["name"].is_null() {
        c.found.push("\"name\" is missing".into());
    }
    for (i, f) in v["fields"].as_array().into_iter().flatten().enumerate() {
        c.keys(&format!("fields[{i}]"), f, &[FIELD]);
        match f["key"].as_str() {
            Some(k) => drop(c.names.insert(format!("config.{k}"))),
            None => c.found.push(format!("fields[{i}]: \"key\" is missing")),
        }
        if f["name"].is_null() {
            c.found.push(format!("fields[{i}]: \"name\" is missing"));
        }
    }
    for k in v["languages"].as_object().into_iter().flat_map(|o| o.keys()) {
        if !["base", "auto"].contains(&k.as_str()) && lang::find(k).is_none() {
            c.found.push(format!("languages: ocrd has no language \"{k}\"; it has {}", lang::LANGS.iter().map(|l| l.code).collect::<Vec<_>>().join(", ")));
        }
    }
    if kind == "translate" && lang::provider_languages(&v["languages"]).is_empty() {
        c.found.push("\"languages\" is missing, so ${from} and ${to} are empty; \"@iso\" gives codes like en, \"@names\" English names".into());
    }
    c.part("manifest", v, &[TOP, PART]);
    for (i, p) in v["variants"].as_array().into_iter().flatten().enumerate() {
        c.part(&format!("variants[{i}]"), p, &[PART]);
    }
    c.found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn names_the_mistakes() {
        let good = json!({"id": "x", "name": "X", "languages": {"auto": "auto", "en": "en"}, "fields": [{"key": "k", "name": "Key"}], "vars": {"a": "${config.k}"}, "request": {"url": "https://x.test/${a}?q=${url(text)}"}, "response": {"text": "t"}});
        assert_eq!(check(&good), Vec::<String>::new());
        let bad = json!({"id": "x", "name": "X", "languages": {"zh": "zh"}, "field": [], "request": {"url": "https://x.test/${conf.k}", "json": {"q": "${urlencode(text)}"}, "head": {}}, "response": {"stream": "sse"}});
        let all = check(&bad).join("\n");
        for hint in ["\"zh\"", "\"field\"", "${conf.k}", "urlencode", "\"head\"", "\"delta\""] {
            assert!(all.contains(hint), "{hint} is not in\n{all}");
        }
        assert!(check(&json!({"id": "x", "command": {"args": []}})).len() >= 3);
    }
    /// The services that come with ocrd are what people copy from.
    #[test]
    fn bundled_manifests_are_clean() {
        for p in crate::registry::Registry::bundled().all() {
            let found: Vec<String> = check(&p.spec).into_iter().filter(|f| !p.spec["engine"].is_string() || !f.contains("\"languages\" is missing")).collect();
            assert!(found.is_empty(), "{}: {found:#?}", p.id);
        }
    }
}
