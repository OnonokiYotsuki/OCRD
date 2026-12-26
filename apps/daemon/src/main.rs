//! `ocrd.exe`: the resident process. It owns the hotkeys, the tray icon, the clipboard listener
//! and the local HTTP interface, and starts `ocrd-ui.exe` for everything visible. All of it hangs
//! off one message loop, so an idle daemon never wakes the CPU.
#![windows_subsystem = "windows"]

mod server;
mod tray;

use ocrd_core::{config::Config, hotkey::Hotkey, i18n, i18n::t, protocol::Command};
use ocrd_win::{Wide, clipboard, keys, paths, process::*};
use std::cell::RefCell;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

const WM_TRAY: u32 = WM_APP + 20;
const WM_SOCKET: u32 = WM_APP + 21;
const UPDATE_TIMER: usize = 1;
const COMMANDS: [Command; 4] = [Command::Selection, Command::Input, Command::CaptureTranslate, Command::CaptureText];

struct App {
    window: HWND,
    cfg: Config,
    tray: tray::Tray,
    server: Option<server::Server>,
    /// One bit for each shortcut, and one for the port of the local interface.
    conflicts: u32,
    /// Speed and memory of the last popup.
    pace: (usize, isize),
    taskbar_created: u32,
    /// Clipboard changes until then come from our own simulated copy.
    ignore_clipboard: Instant,
    /// Clicking the last tray notification opens the About page instead of General settings.
    balloon_about: bool,
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

impl App {
    fn hotkeys(&self) -> [&String; 4] {
        let h = &self.cfg.hotkeys;
        [&h.selection, &h.input, &h.capture_translate, &h.capture_text]
    }
    fn unregister(&self) {
        for i in 0..4 {
            unsafe {
                let _ = UnregisterHotKey(Some(self.window), i);
            }
        }
    }
    fn register(&mut self) {
        self.unregister();
        self.conflicts &= !0xF;
        for (i, s) in self.hotkeys().map(String::clone).iter().enumerate() {
            let Some(h) = Hotkey::parse(s) else { continue };
            let ok = keys::code(&h.key).is_some_and(|vk| unsafe { RegisterHotKey(Some(self.window), i as i32, keys::modifiers(&h), vk as u32) }.is_ok());
            if !ok {
                self.conflicts |= 1 << i;
            }
        }
    }
    fn apply(&mut self) {
        i18n::set(&self.cfg.language, &system_language());
        self.register();
        clipboard::listen(self.window, false);
        if self.cfg.clipboard_watch {
            clipboard::listen(self.window, true);
        }
        let port = self.cfg.api.enabled.then_some(self.cfg.api.port);
        if self.server.as_ref().map(|s| s.port) != port {
            self.server = None;
            self.server = port.and_then(|p| server::Server::start(p, self.window, WM_SOCKET));
        }
        self.conflicts = self.conflicts & 0xF | ((port.is_some() && self.server.is_none()) as u32) << 4;
    }
    fn run(&mut self, cmd: &Command) {
        self.ignore_clipboard = Instant::now() + Duration::from_millis(900);
        let _ = launch(cmd);
    }
    fn report_conflicts(&self) {
        let taken: Vec<&str> = self.hotkeys().into_iter().enumerate().filter(|(i, _)| self.conflicts >> i & 1 == 1).map(|(_, s)| s.as_str()).collect();
        if self.conflicts >> 4 & 1 == 1 {
            self.tray.notify(t("Port unavailable"), &format!("{} {}\n{}", t("Another program already uses"), self.cfg.api.port, t("Click to choose another one.")));
        }
        if !taken.is_empty() {
            self.tray.notify(t("Shortcut unavailable"), &format!("{} {}\n{}", t("Another program already uses"), taken.join(", "), t("Click to choose another one.")));
        }
    }
}

extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => {
            if let Some(c) = COMMANDS.get(wp.0) {
                with(|a| a.run(c));
            }
        }
        WM_SOCKET => {
            let cmd = with(|a| a.server.as_mut().and_then(|s| s.event(wp, lp))).flatten();
            if let Some(c) = cmd {
                with(|a| a.run(&c));
            }
        }
        WM_CLIPBOARDUPDATE => {
            let watch = with(|a| a.cfg.clipboard_watch && Instant::now() > a.ignore_clipboard).unwrap_or(false);
            if watch && !clipboard::is_own() {
                // Someone may be copying a book. That must not blow up a process that is always there.
                if let Some(text) = clipboard::text_within(48 << 10).filter(|t| !t.trim().is_empty() && t.len() < 20_000) {
                    with(|a| a.run(&Command::Text { text }));
                }
            }
        }
        WM_TRAY => match lp.0 as u32 & 0xFFFF {
            WM_LBUTTONUP => {
                with(|a| match a.cfg.tray_click.as_str() {
                    "settings" => a.run(&Command::Settings),
                    "capture_translate" => a.run(&Command::CaptureTranslate),
                    "capture_text" => a.run(&Command::CaptureText),
                    "none" => {}
                    _ => a.run(&Command::Input),
                });
            }
            WM_CONTEXTMENU | WM_RBUTTONUP => {
                let Some(menu) = with(|a| tray::Menu::new(&a.cfg)) else { return LRESULT(0) };
                // The menu runs its own message loop, so no borrow may be held here.
                match menu.show(h) {
                    Some(tray::Pick::Run(c)) => drop(with(|a| a.run(&c))),
                    Some(tray::Pick::ToggleClipboard) => {
                        with(|a| {
                            let new = paths::update_config(|c| {
                                c.clipboard_watch ^= true;
                                c.clone()
                            });
                            if let Ok(c) = new {
                                a.cfg = c;
                                a.apply();
                            }
                        });
                    }
                    Some(tray::Pick::Quit) => unsafe {
                        let _ = DestroyWindow(h);
                    },
                    None => {}
                }
            }
            0x405 => drop(with(|a| {
                let cmd = if std::mem::take(&mut a.balloon_about) { Command::About } else { Command::Settings };
                a.run(&cmd);
            })), // NIN_BALLOONUSERCLICK
            _ => {}
        },
        WM_TIMER if wp.0 == UPDATE_TIMER => {
            unsafe {
                let _ = KillTimer(Some(h), UPDATE_TIMER);
            }
            if let Some(exe) = paths::exe_dir().map(|d| d.join("ocrd-ui.exe")) {
                use std::os::windows::process::CommandExt;
                let _ = std::process::Command::new(exe).arg("check-update").creation_flags(0x0800_0000).spawn();
            }
        }
        WM_UPDATE => {
            if let Some(v) = ocrd_core::update::unpack_version(wp.0) {
                with(|a| {
                    a.balloon_about = true;
                    a.tray.notify(t("Update available"), &t("Version {} is available. Click to open settings.").replace("{}", &v));
                });
            }
        }
        WM_RELOAD => {
            with(|a| {
                a.cfg = paths::load_config();
                a.apply();
            });
        }
        WM_SUSPEND => {
            with(|a| if wp.0 == 1 { a.unregister() } else { a.register() });
        }
        WM_CONFLICTS => return LRESULT(with(|a| a.conflicts).unwrap_or(0) as isize),
        WM_PACE if wp.0 != 0 => drop(with(|a| a.pace = (wp.0, lp.0))),
        WM_PACE => return LRESULT(with(|a| if lp.0 == 0 { a.pace.0 as isize } else { a.pace.1 }).unwrap_or(0)),
        WM_SHOW => drop(with(|a| a.run(&Command::Settings))),
        WM_DESTROY => {
            APP.with(|a| {
                if let Some(a) = a.take() {
                    a.unregister();
                }
            });
            if let Some(w) = find(&ready_class()) {
                let _ = unsafe { PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0)) };
            }
            unsafe { PostQuitMessage(0) };
        }
        _ => {
            // Explorer restarted and lost our icon.
            with(|a| if msg == a.taskbar_created { a.tray.add() });
            return unsafe { DefWindowProcW(h, msg, wp, lp) };
        }
    }
    LRESULT(0)
}

fn main() -> windows::core::Result<()> {
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        if a == "--home"
            && let Some(dir) = args.next()
        {
            // SAFETY: there is no other thread yet. The UI process inherits this.
            unsafe { std::env::set_var("OCRD_HOME", dir) };
        }
    }
    succeed();
    if let Some(h) = find(&daemon_class()).filter(|h| !replace_daemon(*h)) {
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
            return PostMessageW(Some(h), WM_SHOW, WPARAM(0), LPARAM(0));
        }
    }
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = Wide::new(&daemon_class());
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: instance.into(), lpszClassName: class.ptr(), ..Default::default() });
        let window = CreateWindowExW(WS_EX_TOOLWINDOW, class.ptr(), class.ptr(), WS_POPUP, 0, 0, 0, 0, None, None, Some(instance.into()), None)?;
        let first = paths::is_first_run();
        let cfg = paths::load_config();
        i18n::set(&cfg.language, &system_language());
        let mut app = App { window, cfg, tray: tray::Tray::new(window, WM_TRAY), server: None, conflicts: 0, pace: (0, 0), taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")), ignore_clipboard: Instant::now(), balloon_about: false };
        app.tray.add();
        app.apply();
        if first {
            let _ = paths::update_config(|_| ());
            app.tray.notify(t("ocrd is ready"), &format!("{} {}", t("Select text anywhere and press"), app.cfg.hotkeys.selection));
        }
        app.report_conflicts();
        if app.cfg.update.check == "auto" && ocrd_core::text::now_ms().saturating_sub(app.cfg.update.checked_at) >= ocrd_core::update::CHECK_INTERVAL_MS {
            let _ = SetTimer(Some(window), UPDATE_TIMER, 12_000, None);
        }
        if app.cfg.autostart {
            // The program may have moved since.
            set_autostart(true);
        }
        APP.with(|a| *a.borrow_mut() = Some(app));
        // Start-up touched pages that an idle daemon never needs again.
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    }
    Ok(())
}
