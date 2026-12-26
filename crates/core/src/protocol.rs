//! Messages from the resident process to the short-lived UI process.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Command {
    Selection,
    Input,
    Text { text: String },
    CaptureTranslate,
    CaptureText,
    Settings,
    /// Settings, opened at the About page.
    About,
    /// Settings, opened at one service.
    Configure { service: String },
    History,
}

impl Command {
    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn decode(s: &str) -> Option<Command> {
        serde_json::from_str(s).ok()
    }
    /// Settings live in their own window; everything else shares the popup.
    pub fn is_settings(&self) -> bool {
        matches!(self, Command::Settings | Command::About | Command::Configure { .. } | Command::History)
    }
}
