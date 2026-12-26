use crate::Wide;
use ocrd_core::ports::Clipboard;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::core::w;

const CF_UNICODETEXT: u32 = 13;

pub struct SystemClipboard;

/// Holds the clipboard open; other programs may own it for a few milliseconds.
struct Open;
impl Open {
    fn new() -> Option<Open> {
        for _ in 0..20 {
            if unsafe { OpenClipboard(None) }.is_ok() {
                return Some(Open);
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        None
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

/// Marks content this app put there, so watching the clipboard does not react to itself.
fn own_format() -> u32 {
    unsafe { RegisterClipboardFormatW(w!("ocrd.Own")) }
}
pub fn is_own() -> bool {
    unsafe { IsClipboardFormatAvailable(own_format()) }.is_ok()
}

pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

/// More than that is neither text to translate nor worth keeping twice in memory.
const MOST: usize = 64 << 20;

impl Open {
    /// What is there in one format, if it has at most `most` bytes. The size is known before
    /// anything is copied.
    fn get(&self, format: u32, most: usize) -> Option<Vec<u8>> {
        // SAFETY: while the clipboard is open, the memory belongs to it and stays where it is.
        // `GlobalLock` returns null for a handle that is none, and `GlobalSize` is the length of
        // the block as the system knows it, whatever the other program says about its content.
        unsafe {
            let g = HGLOBAL(GetClipboardData(format).ok()?.0);
            let (p, n) = (GlobalLock(g), GlobalSize(g));
            if p.is_null() {
                return None;
            }
            let v = (n <= most).then(|| std::slice::from_raw_parts(p as *const u8, n).to_vec());
            let _ = GlobalUnlock(g);
            v
        }
    }
    fn size(&self, format: u32) -> Option<usize> {
        // SAFETY: as above; for a handle that is none the size is 0.
        unsafe { GetClipboardData(format).ok().map(|h| GlobalSize(HGLOBAL(h.0))) }
    }
    fn put(&self, format: u32, data: &[u8]) -> bool {
        // SAFETY: the block has the length of `data`. It is freed here only if the clipboard did
        // not take it over.
        unsafe {
            let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, data.len().max(1)) else { return false };
            let p = GlobalLock(g);
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(data.as_ptr(), p as *mut u8, data.len());
                let _ = GlobalUnlock(g);
                if SetClipboardData(format, Some(HANDLE(g.0))).is_ok() {
                    return true;
                }
            }
            let _ = GlobalFree(Some(g));
            false
        }
    }
    fn clear(&self) -> bool {
        unsafe { EmptyClipboard() }.is_ok()
    }
}

fn read(format: u32, most: usize) -> Option<Vec<u8>> {
    Open::new()?.get(format, most)
}
/// The text on the clipboard, unless it is longer than that many bytes in UTF-16.
pub fn text_within(most: usize) -> Option<String> {
    let b = read(CF_UNICODETEXT, most)?;
    let u: Vec<u16> = b.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    Some(crate::from_wide(&u))
}

/// VS Code copies the whole line when nothing is selected and says so in its private format.
pub fn is_empty_selection_copy() -> bool {
    let f = unsafe { RegisterClipboardFormatW(w!("Chromium Web Custom Data")) };
    let mark: Vec<u8> = "\"isFromEmptySelection\":true".encode_utf16().flat_map(u16::to_le_bytes).collect();
    unsafe { IsClipboardFormatAvailable(f) }.is_ok() && read(f, 1 << 20).is_some_and(|d| d.windows(mark.len()).any(|w| w == mark))
}

impl Clipboard for SystemClipboard {
    fn text(&self) -> Option<String> {
        text_within(MOST)
    }
    fn set_text(&self, text: &str) -> bool {
        if crate::quiet() {
            return true;
        }
        let w = Wide::new(&text.replace("\r\n", "\n").replace('\n', "\r\n"));
        let b: Vec<u8> = w.units().iter().flat_map(|c| c.to_le_bytes()).collect();
        let Some(open) = Open::new() else { return false };
        open.clear() && open.put(CF_UNICODETEXT, &b) && open.put(own_format(), &[1])
    }
}

/// Everything on the clipboard that lives in plain memory, so it can be put back.
pub struct Snapshot(Vec<(u32, Vec<u8>)>);

impl Snapshot {
    pub fn take() -> Option<Snapshot> {
        let open = Open::new()?;
        let (mut items, mut f, mut room) = (Vec::new(), 0, MOST);
        loop {
            f = unsafe { EnumClipboardFormats(f) };
            // GDI-handle formats are synthesised again from CF_DIB; skip them and private ranges.
            if f == 0 || items.len() > 64 {
                break;
            }
            if matches!(f, 2 | 3 | 9 | 14 | 0x80..=0x8E | 0x200..=0x3FF) {
                continue;
            }
            match open.get(f, room) {
                Some(b) => {
                    room -= b.len();
                    items.push((f, b));
                }
                None if open.size(f).is_some_and(|n| n > room) => return None,
                None => {}
            }
        }
        Some(Snapshot(items))
    }
    pub fn restore(self) {
        let Some(open) = Open::new() else { return };
        open.clear();
        for (f, b) in &self.0 {
            open.put(*f, b);
        }
        open.put(own_format(), &[1]);
        // Keep our housekeeping out of the Win+V history.
        open.put(unsafe { RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")) }, &[0; 4]);
    }
}

pub fn listen(window: HWND, on: bool) {
    unsafe {
        let _ = if on { AddClipboardFormatListener(window) } else { RemoveClipboardFormatListener(window) };
    }
}
