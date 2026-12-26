//! Hand-written imports. Each of these lives in a module of the `windows` crate that is hundreds
//! of kilobytes long; pulling those in for one function makes builds need gigabytes of memory.
use std::ffi::c_void;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::UI::WindowsAndMessaging::HICON;
use windows::core::{BOOL, GUID, PCWSTR, link};

#[repr(C)]
#[derive(Default)]
pub struct Blob {
    pub size: u32,
    pub data: *mut u8,
}
link!("crypt32.dll" "system" fn CryptProtectData(input: *const Blob, name: PCWSTR, entropy: *const Blob, reserved: *const c_void, prompt: *const c_void, flags: u32, out: *mut Blob) -> BOOL);
link!("crypt32.dll" "system" fn CryptUnprotectData(input: *const Blob, name: *mut PCWSTR, entropy: *const Blob, reserved: *const c_void, prompt: *const c_void, flags: u32, out: *mut Blob) -> BOOL);
pub const CRYPTPROTECT_UI_FORBIDDEN: u32 = 1;

link!("kernel32.dll" "system" fn GetUserDefaultLocaleName(name: *mut u16, size: i32) -> i32);
link!("kernel32.dll" "system" fn FormatMessageW(flags: u32, source: *const c_void, id: u32, language: u32, out: *mut u16, size: u32, args: *const c_void) -> u32);
pub const FORMAT_MESSAGE_FROM_ANY: u32 = 0x200 | 0x800 | 0x1000; // ignore inserts, module, system

link!("bcryptprimitives.dll" "system" fn ProcessPrng(out: *mut u8, size: usize) -> BOOL);
/// Fills the buffer from the system's random generator, which cannot fail.
pub fn random(out: &mut [u8]) {
    unsafe {
        let _ = ProcessPrng(out.as_mut_ptr(), out.len());
    }
}

link!("winmm.dll" "system" fn PlaySoundW(sound: *const c_void, module: HMODULE, flags: u32) -> BOOL);
pub const SND_ASYNC: u32 = 1;
pub const SND_NODEFAULT: u32 = 2;
pub const SND_MEMORY: u32 = 4;

link!("shell32.dll" "system" fn DragAcceptFiles(window: HWND, accept: BOOL));
link!("shell32.dll" "system" fn DragQueryFileW(drop: *mut c_void, index: u32, out: *mut u16, size: u32) -> u32);
link!("shell32.dll" "system" fn DragFinish(drop: *mut c_void));
/// Lets files be dropped on the window, which then gets WM_DROPFILES.
pub fn accept_files(window: HWND) {
    unsafe { DragAcceptFiles(window, true.into()) }
}
/// Takes the paths out of a WM_DROPFILES message and frees it.
///
/// # Safety
/// `drop` must come from such a message, and only once.
pub unsafe fn dropped_files(drop: *mut c_void) -> Vec<std::path::PathBuf> {
    // SAFETY: the caller vouches for the handle. The shell never writes more than the buffer holds.
    unsafe {
        let count = DragQueryFileW(drop, u32::MAX, std::ptr::null_mut(), 0);
        let paths = (0..count).map(|i| {
            let mut b = vec![0u16; DragQueryFileW(drop, i, std::ptr::null_mut(), 0) as usize + 1];
            let n = DragQueryFileW(drop, i, b.as_mut_ptr(), b.len() as u32);
            String::from_utf16_lossy(&b[..(n as usize).min(b.len())]).into()
        });
        let paths = paths.collect();
        DragFinish(drop);
        paths
    }
}

link!("shell32.dll" "system" fn ShellExecuteW(owner: HWND, verb: PCWSTR, file: PCWSTR, args: PCWSTR, dir: PCWSTR, show: i32) -> isize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotifyIcon {
    pub size: u32,
    pub window: HWND,
    pub id: u32,
    pub flags: u32,
    pub message: u32,
    pub icon: HICON,
    pub tip: [u16; 128],
    pub state: u32,
    pub state_mask: u32,
    pub info: [u16; 256],
    pub version: u32,
    pub info_title: [u16; 64],
    pub info_flags: u32,
    pub guid: GUID,
    pub balloon_icon: HICON,
}
const _: () = assert!(size_of::<NotifyIcon>() == 976 || size_of::<usize>() != 8);
link!("shell32.dll" "system" fn Shell_NotifyIconW(message: u32, data: *const NotifyIcon) -> BOOL);
pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 1;
pub const NIF_ICON: u32 = 2;
pub const NIF_TIP: u32 = 4;
pub const NIF_INFO: u32 = 16;
pub const NIIF_USER: u32 = 4;
pub const NIIF_LARGE_ICON: u32 = 32;
