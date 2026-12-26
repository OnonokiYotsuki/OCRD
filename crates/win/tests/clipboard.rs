//! The clipboard, on a window station of its own: each has its own clipboard, so the one of
//! whoever is using the computer is left alone.
use ocrd_core::ports::Clipboard;
use ocrd_win::clipboard::{Snapshot, SystemClipboard, is_own, text_within};
use ocrd_win::windows::core::{BOOL, PCWSTR, link};
use std::ffi::c_void;

link!("user32.dll" "system" fn CreateWindowStationW(name: PCWSTR, flags: u32, access: u32, security: *const c_void) -> *mut c_void);
link!("user32.dll" "system" fn SetProcessWindowStation(station: *mut c_void) -> BOOL);

#[test]
fn large_and_odd_contents() {
    // SAFETY: this process has no window yet, and its only test runs on this thread.
    let own = unsafe {
        let station = CreateWindowStationW(PCWSTR::null(), 0, 0x037F, std::ptr::null());
        !station.is_null() && SetProcessWindowStation(station).as_bool()
    };
    assert!(own, "{}", std::io::Error::last_os_error());
    let c = SystemClipboard;
    assert_eq!(c.text(), None);

    assert!(c.set_text("第一行\nsecond 😀"));
    assert!(is_own());
    assert_eq!(c.text().as_deref(), Some("第一行\r\nsecond 😀"));
    assert!(c.set_text(""));
    assert_eq!(c.text().as_deref(), Some(""));

    // Too long for whoever asks: nothing is copied.
    let long = "long ".repeat(20_000);
    assert!(c.set_text(&long));
    assert_eq!(text_within(48 << 10), None);
    assert_eq!(text_within(1 << 20).map(|t| t.len()), Some(long.len()));

    // Everything comes back as it was.
    let kept = Snapshot::take().expect("small enough");
    assert!(c.set_text("something else"));
    kept.restore();
    assert_eq!(c.text().map(|t| t.len()), Some(long.len()));

    // More than is worth keeping twice.
    assert!(c.set_text(&"x".repeat(40 << 20)));
    assert!(Snapshot::take().is_none());
    assert_eq!(c.text(), None);
}
