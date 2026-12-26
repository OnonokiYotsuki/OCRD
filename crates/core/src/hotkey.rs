//! Parses "Ctrl+Shift+Q" into modifiers and a key name; the platform maps names to key codes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Windows key / Command / Super.
    pub meta: bool,
    pub key: String,
}

impl Hotkey {
    pub fn parse(s: &str) -> Option<Hotkey> {
        let mut h = Hotkey::default();
        for part in s.split('+').map(str::trim).filter(|p| !p.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "commandorcontrol" | "cmdorctrl" => h.ctrl = true,
                "alt" | "option" => h.alt = true,
                "shift" => h.shift = true,
                "win" | "super" | "meta" | "cmd" | "command" => h.meta = true,
                _ if h.key.is_empty() => h.key = part.to_ascii_uppercase(),
                _ => return None,
            }
        }
        // A bare letter would swallow ordinary typing; function keys are fine alone.
        let function = h.key.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=24).contains(&n));
        (!h.key.is_empty() && (function || h.ctrl || h.alt || h.meta)).then_some(h)
    }
}
impl std::fmt::Display for Hotkey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for (on, name) in [(self.ctrl, "Ctrl+"), (self.alt, "Alt+"), (self.shift, "Shift+"), (self.meta, "Win+")] {
            if on {
                f.write_str(name)?;
            }
        }
        f.write_str(&self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        assert_eq!(Hotkey::parse("shift + alt+q").unwrap().to_string(), "Alt+Shift+Q");
        assert_eq!(Hotkey::parse("F4").unwrap().key, "F4");
        for bad in ["", "Q", "Shift+Q", "Ctrl", "Ctrl+A+B"] {
            assert!(Hotkey::parse(bad).is_none(), "{bad}");
        }
    }
}
