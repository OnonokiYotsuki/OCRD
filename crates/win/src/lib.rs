//! Windows implementations of the core's ports.
#![cfg(windows)]

pub mod capture;
pub mod clipboard;
pub mod http;
pub mod keys;
pub mod ocr;
pub mod paths;
pub mod process;
pub mod program;
pub mod secrets;
pub mod selection;
pub mod speech;
pub mod sys;
pub mod work;

pub use windows;
use windows::core::PCWSTR;

/// NUL-terminated UTF-16, kept alive by the caller while the pointer is in use.
pub struct Wide(Vec<u16>);
impl Wide {
    pub fn new(s: &str) -> Wide {
        Wide(s.encode_utf16().chain([0]).collect())
    }
    pub fn ptr(&self) -> PCWSTR {
        PCWSTR(self.0.as_ptr())
    }
    /// With the NUL at the end.
    pub fn units(&self) -> &[u16] {
        &self.0
    }
}
/// Set by tests that click at random: they must not change the clipboard, the startup programs
/// or open the browser of whoever is using the computer. Not part of released programs.
pub fn quiet() -> bool {
    cfg!(debug_assertions) && std::env::var_os("OCRD_QUIET").is_some()
}

/// Reads up to the first NUL.
pub fn from_wide(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())])
}
