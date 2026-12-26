//! Interface strings. English is the key; every other language is a table of translations, so
//! adding one means adding a table.
use std::sync::atomic::{AtomicUsize, Ordering};

mod zh_cn;

pub struct Locale {
    pub code: &'static str,
    pub name: &'static str,
    table: &'static [(&'static str, &'static str)],
}
pub const LOCALES: &[Locale] = &[Locale { code: "en", name: "English", table: &[] }, Locale { code: "zh_cn", name: "简体中文", table: zh_cn::TABLE }];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// `code` is a locale code or "auto", which picks from the system's BCP-47 tag.
pub fn set(code: &str, system: &str) {
    let want = if code == "auto" { if system.to_ascii_lowercase().starts_with("zh") { "zh_cn" } else { "en" } } else { code };
    CURRENT.store(LOCALES.iter().position(|l| l.code == want).unwrap_or(0), Ordering::Relaxed);
}
pub fn current() -> &'static str {
    LOCALES[CURRENT.load(Ordering::Relaxed)].code
}
pub fn t(key: &'static str) -> &'static str {
    let table = LOCALES[CURRENT.load(Ordering::Relaxed)].table;
    table.iter().find(|(k, _)| *k == key).map_or(key, |(_, v)| v)
}
/// All strings a locale translates.
pub fn keys(code: &str) -> impl Iterator<Item = &'static str> {
    LOCALES.iter().filter(move |l| l.code == code).flat_map(|l| l.table.iter().map(|(k, _)| *k))
}
