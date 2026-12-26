//! Reads the selected text: UI Automation first, then a simulated copy that puts the
//! clipboard back afterwards.
use crate::clipboard::{self, Snapshot, SystemClipboard};
use ocrd_core::ports::{Clipboard, Selection};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow};
use windows::core::Interface;

pub struct SystemSelection;

/// In these windows Ctrl+C can interrupt a running program, so the copy fallback is off.
const TERMINALS: &[&str] = &["ConsoleWindowClass", "CASCADIA_HOSTING_WINDOW_CLASS", "mintty", "PuTTY", "VirtualConsoleClass", "org.wezfurlong.wezterm", "Alacritty"];

enum Found {
    Text(String),
    /// The control answered and nothing is selected, or it must not be read.
    Nothing,
    Unknown,
}

fn automation() -> windows::core::Result<Found> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        if let Ok(u) = uia.cast::<IUIAutomation2>() {
            let _ = u.SetConnectionTimeout(400);
            let _ = u.SetTransactionTimeout(400);
        }
        let focus = uia.GetFocusedElement()?;
        if focus.CurrentIsPassword().is_ok_and(|b| b.as_bool()) {
            return Ok(Found::Nothing);
        }
        let walker = uia.ControlViewWalker()?;
        let mut el = Some(focus);
        // The focused node may be a paragraph inside the control that owns the selection.
        for _ in 0..4 {
            let Some(e) = el else { break };
            if let Ok(p) = e.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) {
                let ranges = p.GetSelection()?;
                let mut parts = Vec::new();
                for i in 0..ranges.Length()? {
                    parts.push(String::from_utf16_lossy(&ranges.GetElement(i)?.GetText(200_000)?));
                }
                let t = parts.join("\n");
                return Ok(if t.trim().is_empty() { Found::Unknown } else { Found::Text(t) });
            }
            el = walker.GetParentElement(&e).ok();
        }
    }
    Ok(Found::Unknown)
}

fn by_copy() -> Option<String> {
    let saved = Snapshot::take();
    let before = clipboard::sequence();
    crate::keys::send_ctrl(b'C' as u16);
    let start = Instant::now();
    while clipboard::sequence() == before {
        if start.elapsed() > Duration::from_millis(350) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    // Some programs clear first and fill in a second step.
    let mut text = None;
    for _ in 0..12 {
        text = SystemClipboard.text().filter(|t| !t.is_empty());
        if text.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    if clipboard::is_empty_selection_copy() {
        text = None;
    }
    if let Some(s) = saved {
        s.restore();
    }
    text
}

pub fn foreground_class() -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(GetForegroundWindow(), &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

impl Selection for SystemSelection {
    fn read(&self) -> Option<String> {
        let class = foreground_class();
        match automation() {
            Ok(Found::Text(t)) => Some(t),
            Ok(Found::Nothing) => None,
            _ if TERMINALS.contains(&class.as_str()) => None,
            _ => by_copy(),
        }
    }
}
