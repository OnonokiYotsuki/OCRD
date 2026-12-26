//! Contracts between the core and a platform. A new platform implements these and a UI.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub timeout_ms: u32,
    /// Asks a program on this computer instead of a server; `body` is its input. Its output
    /// arrives like the body of an answer, and everything but `timeout_ms` is unused.
    pub program: Option<Box<Program>>,
}

/// Stands for the path of a file with the picture, wherever a program is told about it.
pub const PICTURE: &str = "\u{F8FF}picture\u{F8FF}";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Program {
    /// The first of these that exists is started. Either paths, in which `%NAME%` stands for a
    /// variable of the environment, or names to look for where the system looks for programs.
    pub names: Vec<String>,
    /// Relative paths are meant from here, and it is where the program runs.
    pub dir: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    /// PNG for [`PICTURE`]; empty when that is not used.
    pub picture: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HttpEvent {
    Head(u16),
    Data(Vec<u8>),
    End(Result<(), String>),
}

/// 32-bit BGRA pixels, top-down, no row padding.
#[derive(Debug, Clone, Default)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// Delivers events on the UI thread. Dropping or cancelling a request must stop its events.
pub trait Http {
    fn send(&self, id: u64, request: HttpRequest);
    fn cancel(&self, id: u64);
}
/// Reads the text selected in the foreground application. May block; call off the UI thread.
pub trait Selection {
    fn read(&self) -> Option<String>;
}
pub trait Clipboard {
    fn text(&self) -> Option<String>;
    fn set_text(&self, text: &str) -> bool;
}
/// May block; call off the UI thread. `lang` is a core language code or "auto".
pub trait Ocr {
    fn recognize(&self, image: &Image, lang: &str) -> Result<crate::layout::Reading, String>;
}
pub trait Speech {
    fn speak(&self, text: &str, lang: &str) -> Result<(), String>;
    fn stop(&self);
}
/// Protects API keys at rest with the platform's credential facility.
pub trait Secrets {
    fn seal(&self, plain: &str) -> Option<String>;
    fn open(&self, sealed: &str) -> Option<String>;
}
