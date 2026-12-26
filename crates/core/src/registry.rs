//! Provider manifests: the bundled ones plus any the user drops into the data folder.
use serde_json::Value;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Translate,
    Recognize,
    Collect,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub key: String,
    pub label: Value,
    pub default: String,
    pub hint: String,
    pub secret: bool,
    pub optional: bool,
    /// Template; when it renders to something, the field may stay empty after all.
    pub unless: String,
    pub multiline: bool,
    /// The path of a file on this computer.
    pub file: bool,
}

/// A company or program offering the OpenAI interface.
pub struct Vendor {
    pub name: String,
    pub url: String,
    /// Where to get a key; empty for programs on this computer.
    pub keys: String,
}
pub fn vendors(lang: &str) -> Vec<Vendor> {
    let v: Value = serde_json::from_str(include_str!("../../../providers/vendors.json")).unwrap_or_default();
    let s = |v: &Value| v.as_str().unwrap_or_default().to_string();
    v.as_array().into_iter().flatten().map(|v| Vendor { name: localized(&v["name"], lang), url: s(&v["url"]), keys: s(&v["keys"]) }).collect()
}

#[derive(Debug, Clone)]
pub struct Provider {
    pub id: String,
    pub kind: Kind,
    pub name: Value,
    pub glyph: String,
    pub color: u32,
    pub site: String,
    /// What a user should know before switching it on.
    pub note: Value,
    pub fields: Vec<Field>,
    pub languages: Vec<(String, String)>,
    /// Request/response description, interpreted by [`crate::provider::Run`].
    pub spec: Value,
    pub plugin: Option<Arc<crate::plugin::Plugin>>,
    /// The folder of a manifest that brings files of its own.
    pub dir: String,
    /// A dictionary: only asked about single words.
    pub words_only: bool,
}

/// Picks `zh`/`en` out of `{"en": .., "zh": ..}`; plain strings pass through.
pub fn localized(v: &Value, lang: &str) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Object(o) => o.get(&lang[..lang.len().min(2)]).or_else(|| o.get("en")).and_then(Value::as_str).unwrap_or_default().into(),
        _ => String::new(),
    }
}

impl Provider {
    /// From the text of a manifest; `dir` is the folder with the files it brings, if any.
    pub fn read(text: &str, dir: &str) -> Result<Provider, String> {
        let v: Value = serde_json::from_str(text.trim_start_matches('\u{FEFF}')).map_err(|e| e.to_string())?;
        Ok(Provider { dir: dir.into(), ..Provider::parse(&v)? })
    }
    pub fn parse(v: &Value) -> Result<Provider, String> {
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let id = s("id");
        if id.is_empty() {
            return Err("manifest has no id".into());
        }
        let kind = match v["kind"].as_str().unwrap_or("translate") {
            "translate" => Kind::Translate,
            "recognize" => Kind::Recognize,
            "collect" => Kind::Collect,
            k => return Err(format!("{id}: unknown kind {k}")),
        };
        if v["request"].is_null() && v["engine"].is_null() && v["variants"].is_null() && v["command"].is_null() {
            return Err(format!("{id}: neither a request nor a command"));
        }
        let fields = v["fields"].as_array().into_iter().flatten().map(|f| Field {
            key: f["key"].as_str().unwrap_or_default().into(),
            label: f["name"].clone(),
            default: f["default"].as_str().unwrap_or_default().into(),
            hint: f["hint"].as_str().unwrap_or_default().into(),
            secret: f["secret"].as_bool().unwrap_or(false),
            optional: f["optional"].as_bool().unwrap_or(false) || f.get("default").is_some(),
            unless: f["unless"].as_str().unwrap_or_default().into(),
            multiline: f["multiline"].as_bool().unwrap_or(false),
            file: f["file"].as_bool().unwrap_or(false),
        });
        let glyph = s("glyph");
        Ok(Provider {
            fields: fields.collect(),
            languages: crate::lang::provider_languages(&v["languages"]),
            name: v["name"].clone(),
            glyph: if glyph.is_empty() { localized(&v["name"], "en").chars().take(1).collect() } else { glyph },
            color: u32::from_str_radix(s("color").trim_start_matches('#'), 16).unwrap_or(0x6B7280),
            site: s("site"),
            note: v["note"].clone(),
            spec: v.clone(),
            plugin: None,
            dir: String::new(),
            words_only: v["words_only"] == true,
            kind,
            id,
        })
    }

    /// A request that lists the models an account can use, one name per line.
    pub fn models(&self) -> Option<Provider> {
        let spec = self.spec.get("models")?.clone();
        // The model is what is being looked for.
        let fields = self.fields.iter().filter(|f| f.key != "model").cloned().collect();
        Some(Provider { spec, fields, languages: vec![], ..self.clone() })
    }

    /// Whether it knows where the lines of a picture are and can tell paragraphs from lists.
    pub fn sees_lines(&self) -> bool {
        self.spec["engine"].is_string() || self.spec["response"]["boxes"].is_object() || self.spec["sees_lines"] == true
    }
    /// Runs on this computer and needs no network.
    pub fn local(&self) -> bool {
        self.spec["engine"].is_string() || self.spec["command"].is_object() || self.spec["local"] == true
    }
    /// What starts a program that is not part of ocrd.
    pub fn command(&self) -> Option<&Value> {
        Some(&self.spec["command"]).filter(|c| c.is_object())
    }
    /// The programs that would do for a command, the first that exists being the one to use.
    pub fn programs(&self, c: &Value, scope: &dyn crate::expr::Scope) -> Result<Vec<String>, String> {
        let text = |v: &Value| crate::expr::render(v.as_str().unwrap_or_default(), scope);
        // People copy paths with quotation marks around them.
        let chosen = text(&c["program"])?.trim().trim_matches('"').to_string();
        if chosen.is_empty() { c["find"].as_array().into_iter().flatten().map(text).collect() } else { Ok(vec![chosen]) }
    }

    pub fn language(&self, code: &str) -> Option<&str> {
        self.languages.iter().find(|(k, _)| k == code).map(|(_, v)| v.as_str())
    }
}

macro_rules! bundled {
    ($($name:literal),* $(,)?) => { &[$(include_str!(concat!("../../../providers/", $name, ".json"))),*] };
}
const BUNDLED: &[&str] = bundled![
    "yandex", "youdao_dict", "google", "openai", "gemini", "ollama", "chatglm", "deepl", "deeplx", "microsoft", "baidu", "baidu_field",
    "tencent", "volcengine", "alibaba", "youdao", "niutrans", "caiyun", "transmart", "lingva", "ocr_paddle", "ocr_paddle_medium", "ocr_system", "ocr_qrcode", "ocr_openai",
    "ocr_local_ai", "ocr_umi", "ocr_rapid", "ocr_paddle_json", "ocr_tesseract", "ocr_program",
    "ocr_baidu", "ocr_baidu_accurate", "ocr_baidu_img", "ocr_tencent", "ocr_tencent_accurate", "ocr_tencent_img", "ocr_volcengine",
    "ocr_volcengine_multi", "ocr_iflytek", "ocr_iflytek_intsig", "ocr_iflytek_latex", "ocr_simpletex", "anki", "eudic",
];

#[derive(Default, Clone)]
pub struct Registry {
    providers: Vec<Arc<Provider>>,
}

impl Registry {
    pub fn bundled() -> Registry {
        let mut r = Registry::default();
        for text in BUNDLED {
            r.add_json(text).expect("bundled manifest is valid");
        }
        r
    }
    /// Later manifests replace earlier ones with the same id, so users can override a bundled one.
    pub fn add_json(&mut self, text: &str) -> Result<(), String> {
        self.add_from(text, "")
    }
    /// The same for a manifest that belongs to a folder with files of its own.
    pub fn add_from(&mut self, text: &str, dir: &str) -> Result<(), String> {
        self.add(Provider::read(text, dir)?);
        Ok(())
    }
    pub fn add(&mut self, p: Provider) {
        self.providers.retain(|q| q.id != p.id);
        self.providers.push(Arc::new(p));
    }
    pub fn get(&self, id: &str) -> Option<&Arc<Provider>> {
        self.providers.iter().find(|p| p.id == id)
    }
    pub fn all(&self) -> impl Iterator<Item = &Arc<Provider>> {
        self.providers.iter()
    }
    pub fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &Arc<Provider>> {
        self.providers.iter().filter(move |p| p.kind == kind)
    }
}
