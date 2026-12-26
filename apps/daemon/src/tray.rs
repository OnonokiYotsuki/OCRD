use ocrd_core::{config::Config, i18n::t, protocol::Command};
use ocrd_win::{Wide, sys::*};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCSTR, PCWSTR, w};

pub struct Tray(NotifyIcon);

fn copy(to: &mut [u16], s: &str) {
    let mut n = 0;
    for (d, c) in to.iter_mut().zip(s.encode_utf16().chain([0])) {
        *d = c;
        n += 1;
    }
    if n > 0 {
        to[n - 1] = 0;
    }
}

impl Tray {
    pub fn new(window: HWND, msg: u32) -> Tray {
        let mut d: NotifyIcon = unsafe { std::mem::zeroed() };
        (d.size, d.window, d.id, d.flags, d.message) = (size_of::<NotifyIcon>() as u32, window, 1, NIF_ICON | NIF_MESSAGE | NIF_TIP, msg);
        unsafe {
            let (w, h) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
            let module = GetModuleHandleW(None).unwrap_or_default();
            d.icon = LoadImageW(Some(module.into()), PCWSTR(std::ptr::without_provenance(1)), IMAGE_ICON, w, h, LR_DEFAULTCOLOR).map(|h| HICON(h.0)).unwrap_or_default();
        }
        copy(&mut d.tip, ocrd_core::NAME);
        Tray(d)
    }
    pub fn add(&self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &self.0);
        }
    }
    pub fn notify(&self, title: &str, text: &str) {
        let mut d = self.0;
        d.flags = NIF_INFO;
        d.info_flags = NIIF_USER | NIIF_LARGE_ICON;
        copy(&mut d.info_title, title);
        copy(&mut d.info, text);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.0);
        }
    }
}

pub enum Pick {
    Run(Command),
    ToggleClipboard,
    Quit,
}

pub struct Menu(HMENU);

impl Menu {
    pub fn new(cfg: &Config) -> Menu {
        let h = &cfg.hotkeys;
        let items = [
            (1, t("Translate typed text"), h.input.as_str()),
            (2, t("Translate a screen region"), &h.capture_translate),
            (3, t("Copy text from the screen"), &h.capture_text),
            (0, "", ""),
            (4, t("Translate what I copy"), ""),
            (0, "", ""),
            (5, t("History"), ""),
            (6, t("Settings"), ""),
            (0, "", ""),
            (7, t("Quit"), ""),
        ];
        unsafe {
            follow_system_theme();
            let m = CreatePopupMenu().unwrap_or_default();
            for (id, label, keys) in items {
                let text = if keys.is_empty() { label.to_string() } else { format!("{label}\t{keys}") };
                let mut flags = if id == 0 { MF_SEPARATOR } else { MF_STRING };
                if id == 4 && cfg.clipboard_watch {
                    flags |= MF_CHECKED;
                }
                let _ = AppendMenuW(m, flags, id, Wide::new(&text).ptr());
            }
            Menu(m)
        }
    }

    pub fn show(self, window: HWND) -> Option<Pick> {
        let id = unsafe {
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            // Without this the menu stays open when the user clicks elsewhere.
            let _ = SetForegroundWindow(window);
            let id = TrackPopupMenuEx(self.0, (TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON).0, p.x, p.y, window, None).0;
            let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
            id
        };
        Some(match id {
            1 => Pick::Run(Command::Input),
            2 => Pick::Run(Command::CaptureTranslate),
            3 => Pick::Run(Command::CaptureText),
            4 => Pick::ToggleClipboard,
            5 => Pick::Run(Command::History),
            6 => Pick::Run(Command::Settings),
            7 => Pick::Quit,
            _ => return None,
        })
    }
}
impl Drop for Menu {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyMenu(self.0);
        }
    }
}

/// Classic menus stay white in dark mode unless the process opts in. The entry points have no
/// names but have been stable since Windows 10 1903; if they are missing the menu is just light.
fn follow_system_theme() {
    // SAFETY: in every version that has them, number 135 takes one integer (a yes in 1809, a mode
    // since 1903) and returns one, and number 136 takes and returns nothing.
    unsafe {
        let Ok(ux) = LoadLibraryW(w!("uxtheme.dll")) else { return };
        if let Some(set) = GetProcAddress(ux, PCSTR(std::ptr::without_provenance(135))) {
            let set: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set);
            set(1);
        }
        if let Some(flush) = GetProcAddress(ux, PCSTR(std::ptr::without_provenance(136))) {
            let flush: unsafe extern "system" fn() = std::mem::transmute(flush);
            flush();
        }
    }
}
