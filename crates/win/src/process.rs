//! Starting the UI process, passing commands between the two processes, autostart.
use crate::{Wide, paths};
use ocrd_core::protocol::Command;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::process::Stdio;
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

/// Settings changed; the daemon re-reads its config.
pub const WM_RELOAD: u32 = WM_APP + 1;
/// Suspends (1) or resumes (0) the global hotkeys while the user records a new one.
pub const WM_SUSPEND: u32 = WM_APP + 2;
/// Returns a bit mask of hotkeys that another program already owns.
pub const WM_CONFLICTS: u32 = WM_APP + 3;
/// A second `ocrd.exe` was started.
pub const WM_SHOW: u32 = WM_APP + 4;
/// A popup that closes leaves two numbers about its speed and memory here for the problem
/// report; `WPARAM` 0 asks for the first (`LPARAM` 0) or second one (1).
pub const WM_PACE: u32 = WM_APP + 5;
/// A background check found a newer release; `WPARAM` carries the packed version.
pub const WM_UPDATE: u32 = WM_APP + 6;

pub fn daemon_class() -> String {
    format!("OcrdDaemon-{}", paths::instance())
}
pub fn popup_class() -> String {
    format!("OcrdPopup-{}", paths::instance())
}
/// A process that waits for the next popup.
pub fn ready_class() -> String {
    format!("OcrdReady-{}", paths::instance())
}
pub fn settings_class() -> String {
    format!("OcrdSettings-{}", paths::instance())
}

pub fn find(class: &str) -> Option<HWND> {
    unsafe { FindWindowW(Wide::new(class).ptr(), None) }.ok().filter(|h| !h.is_invalid())
}

pub fn tell_daemon(msg: u32, w: usize) -> Option<isize> {
    let h = find(&daemon_class())?;
    let mut out = 0;
    unsafe { SendMessageTimeoutW(h, msg, WPARAM(w), LPARAM(0), SMTO_ABORTIFHUNG, 1000, Some(&mut out)) };
    Some(out as isize)
}

/// Path of the program that owns a window.
fn program(h: HWND) -> Option<(u32, String)> {
    use windows::Win32::System::Threading::*;
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut b, mut n) = ([0u16; 1024], 1024);
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut n);
        let _ = windows::Win32::Foundation::CloseHandle(p);
        r.ok().map(|_| (pid, crate::from_wide(&b)))
    }
}
/// Asks a daemon that was started from another folder, usually an older version, to make way.
/// Returns whether its place is free now.
pub fn replace_daemon(h: HWND) -> bool {
    let mine = std::env::current_exe().unwrap_or_default().to_string_lossy().to_lowercase();
    if program(h).is_none_or(|(_, p)| p.to_lowercase() == mine) {
        return false;
    }
    close([daemon_class(), settings_class(), popup_class(), ready_class()])
}

/// Closes the resident daemon and any open popups so an in-app update can replace the binaries.
pub fn close_for_update() {
    for c in [daemon_class(), popup_class(), ready_class()] {
        if let Some(w) = find(&c) {
            unsafe {
                let _ = PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
}

/// Closes everything that belongs to one version. Its windows save what was changed before they go.
/// Returns whether they are gone.
fn close(classes: [String; 4]) -> bool {
    for w in classes.iter().filter_map(|c| find(c)) {
        unsafe {
            let _ = PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    (0..150).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        classes.iter().all(|c| find(c).is_none())
    })
}

/// Takes the place of Pot Native, as this program was called until version 0.3: ends it, if it runs,
/// and takes over its settings and its entry among the startup programs.
pub fn succeed() {
    let home = paths::instance_of(&paths::former_home());
    let classes = ["Daemon", "Settings", "Popup", "Ready"].map(|w| format!("Pot{w}-{home}"));
    if classes.iter().all(|c| find(c).is_none()) || close(classes) {
        paths::move_in();
    }
}

/// Hands a command to a UI window that is already open, or to a process that waits for one.
/// Returns false if there is neither.
pub fn hand_over(cmd: &Command) -> bool {
    if cmd.is_settings() {
        return tell(&settings_class(), cmd);
    }
    // Choosing an area is nothing an open popup can do.
    !matches!(cmd, Command::CaptureText | Command::CaptureTranslate) && tell(&popup_class(), cmd) || tell(&ready_class(), cmd)
}
/// More text than this comes from no selection.
const LONGEST: usize = 16 << 20;
/// Takes the command out of a WM_COPYDATA message. Any program on the desktop can send one, with
/// anything in it.
///
/// # Safety
/// `lp` must come from a WM_COPYDATA message that is being handled right now: the system keeps
/// what it points to alive until then.
pub unsafe fn received(lp: LPARAM) -> Option<Command> {
    // SAFETY: the caller vouches for the pointer, and the system has copied `cbData` bytes from the
    // sender to `lpData`. Without data that one is null.
    let bytes = unsafe {
        let d = (lp.0 as *const COPYDATASTRUCT).as_ref()?;
        if d.dwData != COMMAND || d.lpData.is_null() || d.cbData as usize > LONGEST {
            return None;
        }
        std::slice::from_raw_parts(d.lpData as *const u8, d.cbData as usize)
    };
    Command::decode(std::str::from_utf8(bytes).ok()?)
}
/// Marks our messages among those of other programs.
const COMMAND: usize = 1;

fn tell(class: &str, cmd: &Command) -> bool {
    let Some(h) = find(class) else { return false };
    let text = cmd.encode();
    let data = COPYDATASTRUCT { dwData: COMMAND, cbData: text.len() as u32, lpData: text.as_ptr() as *mut _ };
    let mut handled = 0;
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let _ = AllowSetForegroundWindow(pid);
        SendMessageTimeoutW(h, WM_COPYDATA, WPARAM(0), LPARAM(&data as *const _ as isize), SMTO_ABORTIFHUNG, 500, Some(&mut handled));
    }
    handled == 1
}

/// Runs a command in the open UI window or in a fresh UI process.
pub fn launch(cmd: &Command) -> std::io::Result<()> {
    if hand_over(cmd) {
        return Ok(());
    }
    let exe = paths::exe_dir().unwrap_or_default().join("ocrd-ui.exe");
    // Text travels through a pipe: command lines are limited in length and visible to others.
    let mut child = std::process::Command::new(exe).arg("--stdin").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn()?;
    unsafe {
        let _ = AllowSetForegroundWindow(child.id());
    }
    let text = cmd.encode();
    let Some(mut pipe) = child.stdin.take() else { return Ok(()) };
    if text.len() < 4000 {
        return pipe.write_all(text.as_bytes());
    }
    std::thread::Builder::new().spawn(move || pipe.write_all(text.as_bytes())).map(|_| ())
}

/// Lets this process take the foreground when it was not started by user input directly.
pub fn force_foreground(h: HWND) {
    unsafe {
        if SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h {
            return;
        }
        // Windows grants the foreground to whoever received the last input event.
        use windows::Win32::UI::Input::KeyboardAndMouse::*;
        let k = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } } };
        SendInput(&[k(KEYBD_EVENT_FLAGS(0)), k(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
        let _ = SetForegroundWindow(h);
    }
}

const RUN: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

/// Registers or removes the daemon in the user's startup programs.
pub fn set_autostart(on: bool) -> bool {
    if crate::quiet() {
        return true;
    }
    unsafe {
        // The entry of version 0.3 and older.
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("PotNative"));
        if on {
            let exe = paths::exe_dir().unwrap_or_default().join("ocrd.exe");
            let v: Vec<u16> = format!("\"{}\"", exe.display()).encode_utf16().chain([0]).collect();
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("ocrd"), REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32).is_ok()
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("ocrd"));
            true
        }
    }
}

pub fn registry_dword(key: windows::core::PCWSTR, name: windows::core::PCWSTR) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as *mut _), Some(&mut n)) }.is_ok().then_some(v)
}
/// "Text size" in the accessibility settings of Windows, 1 to 2.25.
pub fn text_factor() -> f32 {
    use windows::core::w;
    registry_dword(w!("Software\\Microsoft\\Accessibility"), w!("TextScaleFactor")).map_or(1.0, |v| v.clamp(100, 225) as f32 / 100.0)
}
/// Year, month, day, hour and minute of a time in milliseconds, in the user's time zone.
pub fn local_time(ms: i64) -> [u16; 5] {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    // The number may come from a damaged file.
    let ticks = ms.clamp(0, 253_402_300_799_999).saturating_add(11_644_473_600_000).saturating_mul(10_000);
    let f = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let (mut utc, mut s) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        let _ = FileTimeToSystemTime(&f, &mut utc);
        let _ = SystemTimeToTzSpecificLocalTime(None, &utc, &mut s);
    }
    [s.wYear, s.wMonth, s.wDay, s.wHour, s.wMinute]
}
pub fn dark_mode() -> bool {
    registry_dword(w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), w!("AppsUseLightTheme")) == Some(0)
}
pub fn system_language() -> String {
    let mut b = [0u16; 85];
    unsafe { crate::sys::GetUserDefaultLocaleName(b.as_mut_ptr(), b.len() as i32) };
    crate::from_wide(&b)
}

/// Hands memory back that is not needed while nothing of ours is visible.
pub fn rest() {
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

/// Private bytes of this process now and at most, in KB.
pub fn memory() -> (u32, u32) {
    use windows::Win32::System::ProcessStatus::*;
    let mut m = PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    unsafe {
        let _ = K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, m.cb);
    }
    ((m.PagefileUsage >> 10) as u32, (m.PeakPagefileUsage >> 10) as u32)
}

/// Facts about this process and computer that help to explain a problem. No personal data: of
/// other programs only the names of libraries they loaded into this process.
pub fn diagnostics() -> String {
    use windows::Win32::System::ProcessStatus::*;
    unsafe {
        let me = GetCurrentProcess();
        let mut m = PROCESS_MEMORY_COUNTERS_EX2 { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() };
        let _ = K32GetProcessMemoryInfo(me, &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, m.cb);
        let mb = |n: usize| format!("{:.1} MB", n as f64 / 1048576.0);
        let mut list = [HMODULE::default(); 512];
        let mut used = 0;
        let _ = K32EnumProcessModules(me, list.as_mut_ptr(), size_of_val(&list) as u32, &mut used);
        let all = &list[..(used as usize / size_of::<HMODULE>()).min(list.len())];
        let root = std::env::var("SystemRoot").unwrap_or_default().to_lowercase();
        let foreign: Vec<String> = all.iter().skip(1).filter_map(|h| {
            let mut b = [0u16; 520];
            GetModuleFileNameW(Some(*h), &mut b);
            let p = crate::from_wide(&b);
            (!p.to_lowercase().starts_with(&root)).then(|| p.rsplit('\\').next().unwrap_or_default().to_string())
        }).collect();
        let build = |name| registry_text(w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), name);
        format!(
            "Windows build {} ({})\r\nPrivate working set {}, private bytes {}, peak {}\r\n{} libraries, from other programs: {}",
            build(w!("CurrentBuildNumber")), system_language(), mb(m.PrivateWorkingSetSize), mb(m.PrivateUsage), mb(m.PeakPagefileUsage),
            all.len(), if foreign.is_empty() { "none".into() } else { foreign.join(", ") },
        )
    }
}
fn registry_text(key: windows::core::PCWSTR, name: windows::core::PCWSTR) -> String {
    let (mut b, mut n) = ([0u16; 64], 128u32);
    let _ = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key, name, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)) };
    crate::from_wide(&b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Other programs may send anything.
    #[test]
    fn strange_messages() {
        let ask = |kind: usize, data: Option<&[u8]>, size: usize| {
            let d = COPYDATASTRUCT { dwData: kind, cbData: size as u32, lpData: data.map_or(std::ptr::null_mut(), |d| d.as_ptr() as *mut _) };
            // SAFETY: the structure is alive, and `size` is never read when it is more than there is.
            unsafe { received(LPARAM(&d as *const _ as isize)) }
        };
        let good = Command::Text { text: "你好".into() }.encode();
        let good = good.as_bytes();
        assert_eq!(ask(COMMAND, Some(good), good.len()), Some(Command::Text { text: "你好".into() }));
        assert_eq!(ask(7, Some(good), good.len()), None);
        assert_eq!(ask(COMMAND, Some(good), good.len() - 3), None);
        assert_eq!(ask(COMMAND, Some(good), LONGEST + 1), None);
        assert_eq!(ask(COMMAND, None, 0), None);
        assert_eq!(ask(COMMAND, None, 100), None);
        assert_eq!(ask(COMMAND, Some(b"\xff\xfe{}"), 4), None);
        assert_eq!(unsafe { received(LPARAM(0)) }, None);
    }

    #[test]
    fn times_from_a_damaged_file() {
        assert_eq!(local_time(1_766_700_000_000)[0], 2025);
        for ms in [i64::MIN, -1, 0, i64::MAX] {
            let t = local_time(ms);
            assert!((1..=12).contains(&t[1]) && (1..=31).contains(&t[2]), "{t:?}");
        }
    }
}
