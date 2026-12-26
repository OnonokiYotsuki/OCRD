//! User configuration. Unknown or missing keys fall back to defaults, so old files keep loading.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Which defaults this file has seen; see [`Config::upgrade`].
    #[serde(default)]
    pub revision: u32,
    /// "auto", "zh_cn" or "en".
    pub language: String,
    /// "system", "light" or "dark".
    pub theme: String,
    /// "pot" for the colours of the icon (the name stays, or old settings would lose it), "system" for the accent colour of Windows.
    pub accent: String,
    /// Moving switches, unfolding cards and so on; the setting of Windows is respected too.
    pub motion: bool,
    pub hotkeys: Hotkeys,
    pub source: String,
    /// "auto" translates into `first`, or into `second` when the text already is `first`.
    pub target: String,
    pub first: String,
    pub second: String,
    pub unwrap_lines: bool,
    /// "off", "source", "target" or "both".
    pub auto_copy: String,
    pub history: bool,
    pub popup: Popup,
    pub clipboard_watch: bool,
    /// What a click on the tray icon does: "input", "capture_translate", "capture_text", "settings" or "none".
    pub tray_click: String,
    pub autostart: bool,
    pub api: Api,
    pub proxy: Proxy,
    pub webdav: WebDav,
    pub update: Update,
    pub ocr_language: String,
    pub services: Vec<Service>,
    pub recognizers: Vec<Service>,
    pub collectors: Vec<Service>,
    /// Plugins with a script that may start programs, by id. The user says so for each of them, on
    /// this computer, and again when its files are replaced.
    pub programs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hotkeys {
    pub selection: String,
    pub input: String,
    pub capture_translate: String,
    pub capture_text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Popup {
    pub width: u32,
    /// "content" grows with what there is to read, up to the whole screen; "fixed" stops at `height`.
    pub grow: String,
    pub height: u32,
    pub close_on_blur: bool,
    /// "mouse", "center" or "last".
    pub position: String,
    /// Size of the text in pixels at 100 % scaling.
    pub text: u32,
    /// Whether the original is shown above the translations.
    pub source: bool,
    /// Translate while typing.
    pub live: bool,
    /// Add new text to what an open popup already shows.
    pub append: bool,
    /// The process stays for a while after its popup was closed and keeps its connections.
    pub ready: bool,
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Api {
    pub enabled: bool,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Proxy {
    /// "system", "none" or "custom".
    pub mode: String,
    pub address: String,
    pub user: String,
    /// Sealed by the platform's credential store.
    pub password: String,
    pub bypass: String,
}

/// Where backups go, besides files.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebDav {
    pub url: String,
    pub user: String,
    /// Sealed by the platform's credential store.
    pub password: String,
}

/// Software update preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Update {
    /// "manual" or "auto".
    pub check: String,
    /// Version the user asked to skip.
    pub skip: String,
    /// Last automatic check, in milliseconds since the epoch.
    pub checked_at: i64,
}
impl Default for Update {
    fn default() -> Self {
        Update { check: "manual".into(), skip: String::new(), checked_at: 0 }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Service {
    /// Unique per instance; the same provider may be configured several times.
    pub id: String,
    pub provider: String,
    pub name: String,
    pub enabled: bool,
    /// Whether to request immediately; otherwise only when its card is opened.
    pub auto: bool,
    pub values: HashMap<String, String>,
}

impl Service {
    pub fn new(provider: &str, auto: bool) -> Service {
        Service { id: provider.into(), provider: provider.into(), enabled: true, auto, ..Default::default() }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            revision: 1,
            language: "auto".into(),
            theme: "system".into(),
            accent: "pot".into(),
            motion: true,
            hotkeys: Hotkeys::default(),
            source: "auto".into(),
            target: "auto".into(),
            first: "zh_cn".into(),
            second: "en".into(),
            unwrap_lines: true,
            auto_copy: "off".into(),
            history: true,
            popup: Popup::default(),
            clipboard_watch: false,
            tray_click: "input".into(),
            autostart: false,
            api: Api::default(),
            proxy: Proxy::default(),
            webdav: WebDav::default(),
            update: Update::default(),
            ocr_language: "auto".into(),
            services: vec![Service::new("youdao_dict", true), Service::new("microsoft", true), Service::new("google", true), Service::new("yandex", false)],
            recognizers: vec![Service::new("ocr_paddle", true), Service::new("ocr_system", true)],
            collectors: vec![],
            programs: vec![],
        }
    }
}
impl Default for Hotkeys {
    fn default() -> Self {
        Hotkeys { selection: "Alt+Q".into(), input: "Alt+Shift+Q".into(), capture_translate: "Alt+Shift+S".into(), capture_text: "Alt+Shift+O".into() }
    }
}
impl Default for Popup {
    fn default() -> Self {
        Popup { width: 400, grow: "content".into(), height: 440, close_on_blur: true, position: "mouse".into(), text: 15, source: true, live: false, append: false, ready: true, x: 0, y: 0 }
    }
}
impl Default for Api {
    fn default() -> Self {
        Api { enabled: true, port: 60828 }
    }
}
impl Default for Proxy {
    fn default() -> Self {
        Proxy { mode: "system".into(), address: String::new(), user: String::new(), password: String::new(), bypass: String::new() }
    }
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, String> {
        let mut c: Config = serde_json::from_str(text.trim_start_matches('\u{FEFF}')).map_err(|e| e.to_string())?;
        c.popup.width = c.popup.width.clamp(320, 900);
        c.popup.text = c.popup.text.clamp(12, 28);
        c.popup.height = c.popup.height.clamp(200, 2000);
        c.upgrade();
        Ok(c)
    }
    /// Brings services that became available without a key into configurations written earlier.
    fn upgrade(&mut self) {
        if self.revision == 0 {
            for s in self.services.iter_mut().filter(|s| s.provider == "google" && s.values.is_empty()) {
                s.auto = true;
            }
            if self.services.iter().all(|s| s.provider != "microsoft") {
                let at = self.services.iter().position(|s| s.provider == "google").unwrap_or(self.services.len());
                self.services.insert(at, Service::new("microsoft", true));
            }
            self.offline_first();
        }
        self.revision = 1;
    }
    fn offline_first(&mut self) {
        if self.recognizers.iter().all(|s| s.provider != "ocr_paddle") {
            self.recognizers.insert(0, Service::new("ocr_paddle", true));
        }
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
    pub fn unique_id(list: &[Service], provider: &str) -> String {
        std::iter::once(provider.to_string()).chain((2..).map(|n| format!("{provider}-{n}"))).find(|id| list.iter().all(|s| s.id != *id)).unwrap_or_default()
    }

    /// Converts the original Pot 3.x `config.json`. Returns the config and how many services came
    /// across; `known` tells which providers exist here and `is_secret`+`seal` protect API keys.
    pub fn import_pot3(&mut self, old: &Value, known: &dyn Fn(&str) -> bool, seal: &dyn Fn(&str, &str, &str) -> String) -> usize {
        let text = |k: &str| old[k].as_str().filter(|s| !s.is_empty()).map(str::to_string);
        let set = |slot: &mut String, k: &str| if let Some(v) = text(k) { *slot = v };
        for (slot, k) in [
            (&mut self.hotkeys.selection, "hotkey_selection_translate"),
            (&mut self.hotkeys.input, "hotkey_input_translate"),
            (&mut self.hotkeys.capture_translate, "hotkey_ocr_translate"),
            (&mut self.hotkeys.capture_text, "hotkey_ocr_recognize"),
        ] {
            if let Some(v) = text(k).map(|v| v.replace("CommandOrControl", "Ctrl")).filter(|v| crate::hotkey::Hotkey::parse(v).is_some()) {
                *slot = v;
            }
        }
        set(&mut self.source, "translate_source_language");
        set(&mut self.first, "translate_target_language");
        set(&mut self.second, "translate_second_language");
        set(&mut self.proxy.address, "proxy_host");
        if let (true, Some(port)) = (old["proxy_enable"] == true, old["proxy_port"].as_i64()) {
            self.proxy = Proxy { mode: "custom".into(), address: format!("{}:{port}", self.proxy.address), ..self.proxy.clone() };
        }
        if let Some(b) = old["translate_delete_newline"].as_bool() {
            self.unwrap_lines = b;
        }
        if let Some(p) = old["server_port"].as_u64() {
            self.api.port = p as u16;
        }
        self.history = old["history_disable"] != true;
        for (slot, k) in [(&mut self.popup.live, "dynamic_translate"), (&mut self.popup.append, "incremental_translate"), (&mut self.clipboard_watch, "clipboard_monitor")] {
            *slot = old[k] == true;
        }
        self.popup.source = old["translate_hide_source"] != true;
        for (slot, k) in [(&mut self.webdav.url, "webdav_url"), (&mut self.webdav.user, "webdav_username")] {
            if let Some(v) = old[k].as_str() {
                *slot = v.into();
            }
        }
        if let Some(v) = old["webdav_password"].as_str().filter(|v| !v.is_empty()) {
            self.webdav.password = seal("", "password", v);
        }
        self.tray_click = match old["tray_click_event"].as_str() {
            Some("config") => "settings",
            Some("ocr_recognize") => "capture_text",
            Some("ocr_translate") => "capture_translate",
            Some("disable") => "none",
            _ => "input",
        }
        .into();
        self.auto_copy = match old["translate_auto_copy"].as_str() {
            Some("source") => "source",
            Some("target") => "target",
            Some("source_target") => "both",
            _ => "off",
        }
        .into();

        let mut count = 0;
        for (list_key, prefix, recognizers) in [("translate_service_list", "", false), ("recognize_service_list", "ocr_", true)] {
            let mut list = Vec::new();
            for key in old[list_key].as_array().into_iter().flatten().filter_map(Value::as_str) {
                let name = key.split('@').next().unwrap_or(key);
                let provider = match (name, recognizers) {
                    ("geminipro", _) => "gemini".to_string(),
                    ("deepl", _) if old[key]["type"] == "deeplx" => "deeplx".into(),
                    ("latex_ocr" | "iflytek_latex_ocr", _) => "ocr_iflytek_latex".into(),
                    ("simple_latex_ocr", _) => "ocr_simpletex".into(),
                    ("volcengine_multi_lang_ocr", _) => "ocr_volcengine_multi".into(),
                    (n, true) => format!("{prefix}{}", n.trim_end_matches("_ocr")),
                    (n, false) => n.into(),
                };
                if !known(&provider) {
                    continue;
                }
                let mut s = Service { id: Config::unique_id(&list, &provider), enabled: old[key]["enable"].as_bool().unwrap_or(true), auto: list.len() < 3, provider, ..Default::default() };
                for (k, v) in old[key].as_object().into_iter().flatten() {
                    let Some(v) = v.as_str() else { continue };
                    if k == "instanceName" {
                        s.name = v.into();
                    } else {
                        s.values.insert(k.clone(), seal(&s.provider, k, v));
                    }
                }
                if s.provider == "openai" {
                    let path = s.values.remove("requestPath").unwrap_or_default();
                    s.values.insert("url".into(), path.trim_end_matches("/chat/completions").into());
                }
                count += 1;
                list.push(s);
            }
            if !list.is_empty() {
                *(if recognizers { &mut self.recognizers } else { &mut self.services }) = list;
            }
        }
        self.offline_first();
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn partial_files_load_and_round_trip() {
        let c = Config::parse(r#"{"theme":"dark","api":{"port":1234},"future":1,"popup":{"width":5}}"#).unwrap();
        assert_eq!((c.theme.as_str(), c.api.port, c.api.enabled, c.popup.width), ("dark", 1234, true, 320));
        assert_eq!(Config::parse(&c.to_json()).unwrap(), c);
        assert!(Config::parse("{oops").is_err());
    }

    #[test]
    fn earlier_files_get_the_new_free_services_once() {
        let old = r#"{"services":[{"id":"yandex","provider":"yandex","enabled":true,"auto":true},{"id":"google","provider":"google","enabled":true}],"recognizers":[{"id":"ocr_system","provider":"ocr_system"}]}"#;
        let mut c = Config::parse(old).unwrap();
        let names = |l: &[Service]| l.iter().map(|s| s.provider.clone()).collect::<Vec<_>>();
        assert_eq!((names(&c.services), names(&c.recognizers)), (vec!["yandex".into(), "microsoft".into(), "google".into()], vec!["ocr_paddle".into(), "ocr_system".into()]));
        assert!(c.services[2].auto);
        // Removing one later is respected.
        c.services.remove(1);
        assert_eq!(names(&Config::parse(&c.to_json()).unwrap().services), ["yandex", "google"]);
    }

    #[test]
    fn imports_pot3() {
        let old = json!({
            "hotkey_selection_translate": "CommandOrControl+Shift+D", "translate_target_language": "ja", "history_disable": true,
            "translate_service_list": ["deepl", "openai@abc", "gone"], "recognize_service_list": ["system", "tencent_ocr"],
            "openai@abc": {"apiKey": "sk", "requestPath": "https://x.test/v1/chat/completions", "instanceName": "Mine", "enable": false},
        });
        let mut c = Config::default();
        let n = c.import_pot3(&old, &|p| p != "gone", &|_, k, v| if k == "apiKey" { format!("sealed:{v}") } else { v.into() });
        assert_eq!(n, 4);
        assert_eq!((c.hotkeys.selection.as_str(), c.first.as_str(), c.history), ("Ctrl+Shift+D", "ja", false));
        let s = &c.services[1];
        assert_eq!((s.name.as_str(), s.enabled, s.values["apiKey"].as_str(), s.values["url"].as_str()), ("Mine", false, "sealed:sk", "https://x.test/v1"));
        assert_eq!(c.recognizers.iter().map(|s| s.provider.as_str()).collect::<Vec<_>>(), ["ocr_paddle", "ocr_system", "ocr_tencent"]);
    }
}
