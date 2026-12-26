//! Key names and synthetic input.
use ocrd_core::hotkey::Hotkey;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const NAMED: &[(&str, u16)] = &[
    ("SPACE", 0x20), ("TAB", 0x09), ("ENTER", 0x0D), ("RETURN", 0x0D), ("BACKSPACE", 0x08), ("DELETE", 0x2E), ("INSERT", 0x2D),
    ("HOME", 0x24), ("END", 0x23), ("PAGEUP", 0x21), ("PAGEDOWN", 0x22), ("UP", 0x26), ("DOWN", 0x28), ("LEFT", 0x25), ("RIGHT", 0x27),
    ("PRINTSCREEN", 0x2C), ("PAUSE", 0x13), ("SCROLLLOCK", 0x91), ("NUMADD", 0x6B), ("NUMSUB", 0x6D), ("NUMMULT", 0x6A), ("NUMDIV", 0x6F), ("NUMDEC", 0x6E),
    (";", 0xBA), ("=", 0xBB), (",", 0xBC), ("-", 0xBD), (".", 0xBE), ("/", 0xBF), ("`", 0xC0), ("[", 0xDB), ("\\", 0xDC), ("]", 0xDD), ("'", 0xDE),
];

pub fn code(name: &str) -> Option<u16> {
    let b = name.as_bytes();
    if b.len() == 1 && b[0].is_ascii_alphanumeric() {
        return Some(b[0] as u16);
    }
    if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return (1..=24).contains(&n).then_some(0x6F + n);
    }
    if let Some(n) = name.strip_prefix("NUM").and_then(|n| n.parse::<u16>().ok()) {
        return (n < 10).then_some(0x60 + n);
    }
    NAMED.iter().find(|(k, _)| *k == name).map(|(_, v)| *v)
}

pub fn name(vk: u16) -> Option<String> {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => Some((vk as u8 as char).to_string()),
        0x70..=0x87 => Some(format!("F{}", vk - 0x6F)),
        0x60..=0x69 => Some(format!("NUM{}", vk - 0x60)),
        _ => NAMED.iter().find(|(_, v)| *v == vk).map(|(k, _)| k.to_string()),
    }
}

pub fn modifiers(h: &Hotkey) -> HOT_KEY_MODIFIERS {
    let mut m = MOD_NOREPEAT;
    for (on, f) in [(h.ctrl, MOD_CONTROL), (h.alt, MOD_ALT), (h.shift, MOD_SHIFT), (h.meta, MOD_WIN)] {
        if on {
            m |= f;
        }
    }
    m
}

pub fn is_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(vk.0 as i32) < 0 }
}

fn key(vk: u16, up: bool) -> INPUT {
    let flags = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

/// Sends Ctrl+`vk` to the focused window even while the user still holds the hotkey's keys.
pub fn send_ctrl(vk: u16) {
    let held: Vec<u16> = [VK_LMENU, VK_RMENU, VK_LSHIFT, VK_RSHIFT, VK_LWIN, VK_RWIN].into_iter().filter(|k| is_down(*k)).map(|k| k.0).collect();
    let mut seq = Vec::new();
    if !held.is_empty() {
        // An unassigned key in between stops a lone Alt or Win release from opening a menu.
        seq.extend([key(0xE8, false), key(0xE8, true)]);
        seq.extend(held.iter().map(|k| key(*k, true)));
    }
    let ctrl = is_down(VK_CONTROL);
    if !ctrl {
        seq.push(key(VK_CONTROL.0, false));
    }
    seq.extend([key(vk, false), key(vk, true)]);
    if !ctrl {
        seq.push(key(VK_CONTROL.0, true));
    }
    unsafe { SendInput(&seq, size_of::<INPUT>() as i32) };
}
