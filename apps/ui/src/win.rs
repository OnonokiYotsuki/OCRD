//! Window host: owns the pixels and input state of one window and runs its view.
//!
//! Views never touch the window directly. They queue [`Op`]s, which run once the frame's borrow
//! has ended, because most window calls re-enter the window procedure.
use crate::gfx::*;
use crate::menu;
use crate::paint::Area;
use crate::theme::Theme;
use crate::ui::*;
use ocrd_core::protocol::Command;
use ocrd_win::{Wide, process, sys};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{MARGINS, WM_MOUSELEAVE};
use windows::Win32::UI::Input::Ime::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::Touch::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, w};

pub const WM_WAKE: u32 = WM_APP + 40;
const ESC: i32 = 1;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Borderless, sizes itself to its content, does not take the focus when shown.
    Popup,
    /// Ordinary window with a title bar.
    Window,
    /// Drop-down list; closes when it loses the focus.
    Menu,
}

pub enum Event {
    Command(Command),
    Activated(bool),
    /// Mouse button went down outside this process's windows.
    ClickedAway,
    /// Escape, whether or not the window has the focus.
    Escape,
    Menu(u32, usize),
    /// Another thread has queued something.
    Wake,
    Resized(f32),
    /// The user has pulled a popup to this height.
    Pulled(f32),
    Dropped(std::path::PathBuf),
}

pub trait View {
    fn draw(&mut self, ui: &mut Ui);
    /// Returns whether the window needs to be redrawn.
    fn event(&mut self, e: Event, m: &mut Memory, h: HWND) -> bool;
    fn theme(&self) -> Looks;
    /// Whether Escape should close the window even while another program has the focus.
    fn grabs_escape(&self) -> bool {
        true
    }
}

/// How well animations have run in this process, for the problem report.
#[derive(Clone, Copy, Default)]
pub struct Pace {
    frames: u64,
    /// Microseconds.
    total: u64,
    worst: u64,
    /// Pictures of the screen that went by without a new frame.
    missed: u64,
    /// Private bytes in KB, now and at most. Only known for a popup that has closed.
    memory: Option<(u32, u32)>,
}
thread_local!(static PACE: Cell<Pace> = const { Cell::new(Pace { frames: 0, total: 0, worst: 0, missed: 0, memory: None }) });
pub fn pace() -> Pace {
    PACE.get()
}
/// Time between two pictures of the screen, in microseconds.
fn refresh() -> u64 {
    use std::sync::OnceLock;
    static T: OnceLock<u64> = OnceLock::new();
    *T.get_or_init(|| {
        let mut i = DWM_TIMING_INFO { cbSize: size_of::<DWM_TIMING_INFO>() as u32, ..Default::default() };
        let mut f = 0;
        unsafe {
            let _ = windows::Win32::System::Performance::QueryPerformanceFrequency(&mut f);
            let _ = DwmGetCompositionTimingInfo(HWND::default(), &mut i);
        }
        (i.qpcRefreshPeriod * 1_000_000).checked_div(f as u64).filter(|t| *t > 1000).unwrap_or(16_667)
    })
}
impl Pace {
    fn add(self, took: std::time::Duration, gap: Option<std::time::Duration>) -> Pace {
        let (took, t) = (took.as_micros() as u64, refresh());
        let missed = gap.map_or(0, |g| ((g.as_micros() as u64 + t / 2) / t).saturating_sub(1));
        Pace { frames: self.frames + 1, total: self.total + took, worst: self.worst.max(took), missed: self.missed + missed, ..self }
    }
    /// Leaves the numbers of a popup that has closed with the daemon.
    pub fn report(self) {
        PACE.take();
        let Some(h) = process::find(&process::daemon_class()).filter(|_| self.frames > 0) else { return };
        let cap = |v: u64| v.min(0xFFFF);
        let (now, most) = process::memory();
        let a = cap(self.frames) | cap(self.total / self.frames) << 16 | cap(self.worst / 10) << 32 | cap(self.missed) << 48;
        let b = now as u64 | (most as u64) << 32;
        unsafe {
            let _ = PostMessageW(Some(h), process::WM_PACE, WPARAM(a as usize), LPARAM(b as isize));
        }
    }
    pub fn of_popup() -> Option<Pace> {
        let h = process::find(&process::daemon_class())?;
        let ask = |n| {
            let mut out = 0;
            unsafe { SendMessageTimeoutW(h, process::WM_PACE, WPARAM(0), LPARAM(n), SMTO_ABORTIFHUNG, 500, Some(&mut out)) };
            out as u64
        };
        let (a, b) = (ask(0), ask(1));
        let part = |n: u32| a >> (16 * n) & 0xFFFF;
        (a != 0).then(|| Pace { frames: part(0), total: part(0) * part(1), worst: part(2) * 10, missed: part(3), memory: Some((b as u32, (b >> 32) as u32)) })
    }
}
impl std::fmt::Display for Pace {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if let Some((now, most)) = self.memory {
            write!(f, "private bytes {:.1} MB, peak {:.1} MB; ", now as f32 / 1024.0, most as f32 / 1024.0)?;
        }
        let ms = |v: u64| v as f32 / 1000.0;
        write!(f, "{} frames, {:.1} ms on average, {:.1} ms at most, {} of {} pictures missed at {:.0} Hz", self.frames, ms(self.total / self.frames.max(1)), ms(self.worst), self.missed, self.frames + self.missed, 1e6 / refresh() as f32)
    }
}

/// What a view wants its window to look like.
#[derive(Clone)]
pub struct Looks {
    pub theme: String,
    pub accent: String,
    pub motion: bool,
}
impl Looks {
    pub fn of(c: &ocrd_core::config::Config) -> Looks {
        Looks { theme: c.theme.clone(), accent: c.accent.clone(), motion: c.motion }
    }
    fn colors(&self) -> Theme {
        Theme::load(&self.theme, &self.accent)
    }
    /// Windows has a switch for animations as well.
    fn moves(&self) -> bool {
        let mut on = BOOL(1);
        let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
        self.motion && on.as_bool()
    }
}

struct Inner {
    canvas: Canvas,
    view: Box<dyn View>,
    mem: Memory,
    input: Input,
    theme: Theme,
    clear: Color,
    size: (i32, i32),
    last_click: (u32, (i32, i32), u32),
}

pub struct Host {
    pub hwnd: Cell<HWND>,
    g: Rc<Gfx>,
    kind: Kind,
    inner: RefCell<Inner>,
    /// A menu of ours is open, so losing the focus to it does not count.
    nested: Cell<bool>,
    done: Cell<bool>,
    /// The view is moving; frames follow the screen instead of messages.
    moving: Cell<bool>,
    /// Lower edge to keep in place while the height changes.
    pub bottom: Cell<Option<i32>>,
    /// Upper edge as long as there is room for the whole window below it. Unknown while it is moved.
    top: Cell<Option<i32>>,
    /// Height of a finger that is moving over the window.
    finger: Cell<i32>,
    /// Nothing is drawn before the window has been set up.
    shown: Cell<bool>,
    closed_at: Cell<Option<(i32, i32)>>,
    minimum: (f32, f32),
}

pub struct Spec<'a> {
    pub class: &'a str,
    pub title: &'a str,
    pub kind: Kind,
    /// Physical pixels.
    pub at: (i32, i32),
    pub size: (i32, i32),
    pub scale: f32,
    pub owner: Option<HWND>,
    /// DIPs.
    pub minimum: (f32, f32),
}

pub fn scale_at(p: POINT) -> f32 {
    enlarged(dpi_at(p), p)
}
/// Dots per inch of the screen a point is on; 96 is 100 %.
pub fn dpi_at(p: POINT) -> u32 {
    // Tests look at other scale factors than that of the screen they run on.
    #[cfg(debug_assertions)]
    if let Some(v) = std::env::var("OCRD_SCALE").ok().and_then(|v| v.parse::<f32>().ok()) {
        return (v * 96.0) as u32;
    }
    use windows::Win32::UI::HiDpi::*;
    let (mut x, mut y) = (96, 96);
    unsafe {
        let _ = GetDpiForMonitor(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut x, &mut y);
    }
    x
}
/// The scale factor of a screen with the text size from the accessibility settings on top, as far
/// as the screen is large enough for that.
fn enlarged(dpi: u32, p: POINT) -> f32 {
    let plain = dpi as f32 / 96.0;
    #[cfg(debug_assertions)]
    let factor = std::env::var("OCRD_TEXT").ok().and_then(|v| v.parse().ok()).unwrap_or_else(process::text_factor);
    #[cfg(not(debug_assertions))]
    let factor = process::text_factor();
    if factor == 1.0 {
        return plain;
    }
    let work = work_area(p);
    let room = ((work.right - work.left) as f32 / 720.0).min((work.bottom - work.top) as f32 / 480.0);
    (plain * factor).min(room).max(plain)
}
pub fn work_area(p: POINT) -> RECT {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut i);
    }
    // Tests look at other screens than the one they run on.
    #[cfg(debug_assertions)]
    if let Some(v) = std::env::var("OCRD_WORK").ok().map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect::<Vec<i32>>()).filter(|v| v.len() == 4) {
        return RECT { left: v[0], top: v[1], right: v[2], bottom: v[3] };
    }
    i.rcWork
}
pub fn cursor() -> POINT {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}

/// A cloaked window counts as shown, but the desktop leaves it out.
fn cloak(h: HWND, on: bool) {
    dwm(h, 13, &BOOL(on as i32));
}
fn dwm<T>(h: HWND, attribute: i32, v: &T) -> bool {
    unsafe { DwmSetWindowAttribute(h, DWMWINDOWATTRIBUTE(attribute), v as *const T as *const _, size_of::<T>() as u32) }.is_ok()
}

impl Host {
    /// `gfx` may still be at work on another thread. Loading the drawing libraries and putting the
    /// first window of a process on the screen take about 30 ms each, so both happen at once: the
    /// window is already shown then, but cloaked until its first picture is ready.
    pub fn open(gfx: impl FnOnce() -> Option<Rc<Gfx>>, spec: &Spec, view: Box<dyn View>) -> Option<Box<Host>> {
        let looks = view.theme();
        let theme = looks.colors();
        unsafe {
            let instance = GetModuleHandleW(None).ok()?;
            let class = Wide::new(spec.class);
            // Loading an icon brings in the system's picture decoders; popups never show one.
            let icon = if spec.kind == Kind::Window { LoadIconW(Some(instance.into()), PCWSTR(std::ptr::without_provenance(1))).unwrap_or_default() } else { HICON::default() };
            RegisterClassW(&WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(proc), hInstance: instance.into(), hIcon: icon, hCursor: LoadCursorW(None, IDC_ARROW).ok()?, lpszClassName: class.ptr(), ..Default::default() });
            let (ex, style) = match spec.kind {
                Kind::Popup => (WS_EX_TOPMOST | WS_EX_TOOLWINDOW, WS_POPUP | WS_THICKFRAME),
                Kind::Menu => (WS_EX_TOPMOST | WS_EX_TOOLWINDOW, WS_POPUP | WS_THICKFRAME),
                Kind::Window => (WINDOW_EX_STYLE(0), WS_OVERLAPPEDWINDOW),
            };
            let h = CreateWindowExW(ex, class.ptr(), Wide::new(spec.title).ptr(), style, spec.at.0, spec.at.1, spec.size.0, spec.size.1, spec.owner, None, Some(instance.into()), None).ok()?;
            cloak(h, true);
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            let ready = gfx();
            let Some(g) = ready else {
                let _ = DestroyWindow(h);
                return None;
            };
            let mut mem = Memory::default();
            mem.motion = looks.moves();
            let inner = Inner { canvas: Canvas::new(spec.scale), view, mem, input: Input { mouse: (-1.0, -1.0), ..Default::default() }, theme, clear: theme.base, size: spec.size, last_click: Default::default() };
            let host = Box::new(Host { hwnd: Cell::new(h), g, kind: spec.kind, inner: RefCell::new(inner), nested: Cell::new(false), done: Cell::new(false), moving: Cell::new(false), bottom: Cell::new(None), top: Cell::new(Some(spec.at.1)), shown: Cell::new(false), finger: Cell::new(0), closed_at: Cell::new(None), minimum: spec.minimum });
            SetWindowLongPtrW(h, GWLP_USERDATA, &*host as *const Host as isize);
            // From here on the window has its own frame. Creation also clamps the size of windows
            // without a title bar as if they had one.
            let _ = SetWindowPos(h, None, 0, 0, spec.size.0, spec.size.1, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
            let mut r = RECT::default();
            let _ = GetClientRect(h, &mut r);
            host.inner.borrow_mut().size = (r.right, r.bottom);
            host.dress();
            if spec.kind == Kind::Window {
                sys::accept_files(h);
            }
            Some(host)
        }
    }

    /// Applies theme-dependent window attributes and decides what the background is.
    fn dress(&self) {
        let h = self.hwnd.get();
        let Ok(mut i) = self.inner.try_borrow_mut() else { return };
        let looks = i.view.theme();
        (i.theme, i.mem.motion) = (looks.colors(), looks.moves());
        let dark = BOOL(i.theme.dark as i32);
        dwm(h, 20, &dark);
        let m = MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
        if self.kind == Kind::Window {
            // The title bar continues the window.
            let bgr = |c: Color| (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 & 0xFF;
            dwm(h, 35, &bgr(i.theme.base));
            dwm(h, 36, &bgr(i.theme.soft));
            i.clear = i.theme.base;
            return;
        }
        // 3 = acrylic. The tint keeps text readable over busy backgrounds.
        let glass = !i.theme.plain && unsafe { DwmExtendFrameIntoClientArea(h, &m) }.is_ok() && dwm(h, 38, &3i32);
        i.clear = if glass { alpha(i.theme.base, if i.theme.dark { 0.8 } else { 0.84 }) } else { i.theme.base };
        if glass {
            dwm(h, 35, &0xFFFF_FFFEu32); // the system's own title bar colour would cover the backdrop
            // Surfaces let the backdrop through as well.
            i.theme.card = if i.theme.dark { 0x0EFFFFFF } else { 0xB4FFFFFF };
        }
        if self.kind == Kind::Menu {
            dwm(h, 33, &3i32); // small corners
        }
    }

    /// Learns how tall a popup may get where it is now.
    fn measure(&self) {
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd.get(), &mut r) };
        let work = work_area(POINT { x: (r.left + r.right) / 2, y: r.top });
        if let Ok(mut i) = self.inner.try_borrow_mut() {
            let room = (work.bottom - work.top) as f32 / i.canvas.scale - 12.0;
            let m = &mut i.mem;
            m.limit = if m.limit >= m.room - 0.5 { room } else { m.limit.min(room) };
            m.room = room;
        }
    }
    /// The place where the window is now is the one the user wants.
    fn stay(&self) {
        let mut r = RECT::default();
        if unsafe { GetWindowRect(self.hwnd.get(), &mut r) }.is_ok() {
            self.top.set(Some(r.top));
        }
    }
    pub fn prepare(&self, f: impl FnOnce(&mut Memory)) {
        f(&mut self.inner.borrow_mut().mem);
    }
    /// Where the window was when it closed.
    pub fn last_position(&self) -> Option<(i32, i32)> {
        self.closed_at.get()
    }

    pub fn show(&self, activate: bool) {
        self.shown.set(true);
        self.frame();
        let h = self.hwnd.get();
        unsafe {
            if self.kind == Kind::Popup {
                let d = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: RIDEV_INPUTSINK, hwndTarget: h };
                let _ = RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32);
                grab_escape(h, !activate);
            }
        }
        cloak(h, false);
        if activate {
            process::force_foreground(h);
            unsafe {
                let _ = SetFocus(Some(h));
            }
        }
    }

    /// Runs messages until this window is gone.
    pub fn run(&self) {
        let mut m = MSG::default();
        let mut before = None;
        unsafe {
            while !self.done.get() {
                if self.moving.take() {
                    while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                        if m.message == WM_QUIT {
                            if self.kind == Kind::Menu {
                                PostQuitMessage(0);
                            }
                            return;
                        }
                        let _ = TranslateMessage(&m);
                        DispatchMessageW(&m);
                        if self.done.get() {
                            return;
                        }
                    }
                    // Waits for the screen, so the frame has all the time until the next picture.
                    if DwmFlush().is_err() {
                        // Nothing is shown, for example in a session that is not connected.
                        std::thread::sleep(std::time::Duration::from_millis(16));
                    }
                    let started = std::time::Instant::now();
                    let gap = before.replace(started);
                    #[cfg(debug_assertions)]
                    if let Some(t) = gap {
                        crate::trace("gap", t);
                    }
                    self.frame();
                    #[cfg(debug_assertions)]
                    crate::trace("frame", started);
                    PACE.with(|p| p.set(p.get().add(started.elapsed(), gap.map(|t| started - t))));
                    continue;
                }
                before.take();
                crate::keep_trace();
                if !GetMessageW(&mut m, None, 0, 0).as_bool() {
                    if self.kind == Kind::Menu {
                        // Meant for the loop that opened us.
                        PostQuitMessage(0);
                    }
                    break;
                }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }

    /// Lets the view update and draw itself, resizes the window if asked to, then shows it.
    pub fn frame(&self) {
        if !self.shown.get() {
            return;
        }
        let h = self.hwnd.get();
        let mut resize = None;
        {
            let Ok(mut b) = self.inner.try_borrow_mut() else { return };
            let i = &mut *b;
            i.mem.now = i.mem.epoch.elapsed().as_secs_f64();
            // A popup is drawn with room to spare, so that growing a little needs no second pass.
            let spare = if self.kind == Kind::Popup { (120.0 * i.canvas.scale) as i32 } else { 0 };
            for pass in 0..4 {
                let s = i.canvas.scale;
                let drawn = i.size.1 + spare;
                i.canvas.begin(i.size.0, drawn, i.clear);
                let size = (i.size.0 as f32 / s, drawn as f32 / s);
                let mut ui = Ui::new(&self.g, &i.canvas, &mut i.input, &mut i.mem, i.theme, size);
                i.view.draw(&mut ui);
                ui.finish();
                i.input.settle();
                if self.kind == Kind::Popup {
                    let want = (i.mem.height * s).round() as i32;
                    if want > 0 && want != i.size.1 {
                        i.size.1 = want;
                        resize = Some(i.size);
                        i.mem.again |= want > drawn;
                    }
                }
                if !i.mem.again || pass == 3 {
                    break;
                }
            }
            i.canvas.end(i.size.0, i.size.1);
            let moving = i.mem.animate;
            self.moving.set(moving);
            if moving {
                // For the loops of menus, dialogs and window dragging, which do not know about us.
                i.mem.wake_in(30);
            }
            unsafe {
                match i.mem.wake {
                    Some(ms) => drop(SetTimer(Some(h), 1, ms.max(10), None)),
                    None => drop(KillTimer(Some(h), 1)),
                }
                if let Some(c) = i.mem.caret {
                    place_ime(h, c, i.canvas.scale);
                }
            }
        }
        if let Some((w, hh)) = resize {
            unsafe {
                let mut r = RECT::default();
                let _ = GetWindowRect(h, &mut r);
                let work = work_area(POINT { x: r.left, y: r.top });
                // Grow upwards when the lower edge would leave the screen, and come back later.
                let top = self.top.get().unwrap_or(r.top);
                let y = self.bottom.get().map_or(top.min(work.bottom - hh - 6), |b| b - hh).max(work.top + 6);
                let _ = SetWindowPos(h, None, r.left, y, w, hh, SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
        self.present();
        if resize.is_some() {
            // The new part has just been painted.
            let _ = unsafe { ValidateRect(Some(h), None) };
        }
        self.perform();
    }

    fn present(&self) {
        let Ok(mut i) = self.inner.try_borrow_mut() else { return };
        unsafe {
            let dc = GetDC(Some(self.hwnd.get()));
            i.canvas.present(&self.g, dc, self.moving.get());
            ReleaseDC(Some(self.hwnd.get()), dc);
        }
    }

    fn perform(&self) {
        let h = self.hwnd.get();
        let ops = match self.inner.try_borrow_mut() {
            Ok(mut i) => std::mem::take(&mut i.mem.ops),
            Err(_) => return,
        };
        for op in ops {
            match op {
                Op::Close => unsafe { drop(PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0))) },
                Op::Drag => unsafe {
                    self.bottom.set(None);
                    let _ = ReleaseCapture();
                    self.lift();
                    SendMessageW(h, WM_NCLBUTTONDOWN, Some(WPARAM(HTCAPTION as usize)), Some(LPARAM(0)));
                },
                Op::Run(f) => f(h),
                Op::Place { at, bottom } => unsafe {
                    self.bottom.set(bottom);
                    self.top.set(Some(at.1));
                    let mut r = RECT::default();
                    let _ = GetWindowRect(h, &mut r);
                    let y = bottom.map_or(at.1, |b| b - (r.bottom - r.top));
                    let _ = SetWindowPos(h, None, at.0, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                },
                Op::Menu(r) => {
                    self.lift();
                    self.nested.set(true);
                    let (tag, scale) = (r.tag, self.inner.borrow().canvas.scale);
                    let theme = self.inner.borrow().view.theme();
                    let picked = menu::show(&self.g, h, scale, theme, r);
                    self.nested.set(false);
                    if let Some(p) = picked {
                        self.tell(Event::Menu(tag, p));
                    }
                }
            }
        }
    }
    /// A modal loop swallows the button-up event, so end the press here.
    fn lift(&self) {
        if let Ok(mut i) = self.inner.try_borrow_mut() {
            i.input.down = false;
            i.mem.active = 0;
            i.input.mouse = (-1.0, -1.0);
        }
    }

    pub fn tell(&self, e: Event) {
        let h = self.hwnd.get();
        let redraw = match self.inner.try_borrow_mut() {
            Ok(mut b) => {
                let i = &mut *b;
                i.view.event(e, &mut i.mem, h)
            }
            Err(_) => return,
        };
        // What the event asked for comes first: a new place decides how the next frame may grow.
        self.perform();
        if redraw {
            self.frame();
        }
    }

    fn mouse(&self, msg: u32, lp: LPARAM) {
        let (x, y) = (lp.0 as i16 as i32, (lp.0 >> 16) as i16 as i32);
        let h = self.hwnd.get();
        {
            let Ok(mut b) = self.inner.try_borrow_mut() else { return };
            let i = &mut *b;
            i.input.mouse = (x as f32 / i.canvas.scale, y as f32 / i.canvas.scale);
            match msg {
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => unsafe {
                    SetCapture(h);
                    let now = GetMessageTime() as u32;
                    let (t, p, n) = i.last_click;
                    let near = (p.0 - x).abs() < 5 && (p.1 - y).abs() < 5 && now.wrapping_sub(t) < GetDoubleClickTime();
                    let n = if near { n + 1 } else { 1 };
                    i.last_click = (now, (x, y), n);
                    (i.input.down, i.input.pressed, i.input.clicks) = (true, true, n);
                },
                WM_LBUTTONUP => {
                    (i.input.down, i.input.released) = (false, true);
                    unsafe { drop(ReleaseCapture()) };
                }
                _ => {
                    // Most moves change nothing visible.
                    let over = i.mem.zone_at(i.input.mouse).map_or(0, |z| z.0);
                    if !i.input.down && over == i.mem.hot {
                        return;
                    }
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                    unsafe { drop(TrackMouseEvent(&mut t)) };
                }
            }
        }
        self.frame();
    }

    fn input(&self, f: impl FnOnce(&mut Input, &mut Memory)) {
        if let Ok(mut b) = self.inner.try_borrow_mut() {
            let i = &mut *b;
            f(&mut i.input, &mut i.mem);
        } else {
            return;
        }
        self.frame();
    }

    fn over_text(&self) -> bool {
        self.inner.try_borrow().is_ok_and(|i| i.mem.zone_at(i.input.mouse).is_some_and(|z| z.1 == Zone::Text))
    }

    fn message(&self, h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        unsafe {
            match msg {
                WM_ERASEBKGND => return Some(LRESULT(1)),
                WM_PAINT => {
                    let mut p = PAINTSTRUCT::default();
                    let dc = BeginPaint(h, &mut p);
                    if let Ok(i) = self.inner.try_borrow() {
                        i.canvas.blit(&self.g, dc, Area::new(p.rcPaint.left, p.rcPaint.top, p.rcPaint.right, p.rcPaint.bottom));
                    }
                    let _ = EndPaint(h, &p);
                }
                WM_NCCALCSIZE if self.kind != Kind::Window => {}
                // Keeps the translucent backdrop alive while another window has the focus.
                WM_NCACTIVATE if self.kind == Kind::Popup => return Some(DefWindowProcW(h, msg, WPARAM(1), LPARAM(-1))),
                WM_NCHITTEST if self.kind != Kind::Window => {
                    let mut r = RECT::default();
                    let _ = GetWindowRect(h, &mut r);
                    let x = lp.0 as i16 as i32;
                    let edge = self.inner.try_borrow().map_or(5, |i| (i.canvas.scale * 5.0) as i32);
                    let y = (lp.0 >> 16) as i16 as i32;
                    let hit = match self.kind {
                        // The lower edge, or the upper one of a popup that grows upwards.
                        Kind::Popup if self.bottom.get().is_none() && y >= r.bottom - edge => HTBOTTOM,
                        Kind::Popup if self.bottom.get().is_some() && y < r.top + edge => HTTOP,
                        Kind::Popup if x < r.left + edge => HTLEFT,
                        Kind::Popup if x >= r.right - edge => HTRIGHT,
                        _ => HTCLIENT,
                    };
                    return Some(LRESULT(hit as isize));
                }
                WM_GETMINMAXINFO => {
                    // A small screen may have less room than the window would like.
                    let mut r = RECT::default();
                    let _ = GetWindowRect(h, &mut r);
                    let work = work_area(POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 });
                    let s = self.inner.try_borrow().map_or(1.0, |i| i.canvas.scale);
                    let least = |v: f32, room: i32| ((v * s) as i32).min(room);
                    // SAFETY: here and in the messages below, the system hands in a structure for as
                    // long as the message lasts. Only another program could send none.
                    let m = (lp.0 as *mut MINMAXINFO).as_mut()?;
                    m.ptMinTrackSize = POINT { x: least(self.minimum.0, work.right - work.left), y: least(self.minimum.1, work.bottom - work.top) };
                }
                WM_SIZING if self.kind == Kind::Popup && matches!(wp.0 as u32, WMSZ_TOP | WMSZ_BOTTOM) => {
                    // The window follows the pointer, but only as far as there is something to show.
                    let r = (lp.0 as *mut RECT).as_mut()?;
                    let up = wp.0 as u32 == WMSZ_TOP;
                    if let Ok(mut i) = self.inner.try_borrow_mut() {
                        let s = i.canvas.scale;
                        i.mem.limit = ((r.bottom - r.top) as f32 / s).clamp(160.0, i.mem.room.max(160.0));
                        i.mem.pulled = true;
                    }
                    self.frame();
                    let h = self.inner.try_borrow().map_or(r.bottom - r.top, |i| i.size.1);
                    if up { r.top = r.bottom - h } else { r.bottom = r.top + h }
                    return Some(LRESULT(1));
                }
                WM_ENTERSIZEMOVE if self.kind == Kind::Popup => self.top.set(None),
                WM_EXITSIZEMOVE if self.kind == Kind::Popup => {
                    self.stay();
                    let pulled = self.inner.try_borrow_mut().is_ok_and(|mut i| std::mem::take(&mut i.mem.pulled));
                    if pulled {
                        let limit = self.inner.borrow().mem.limit;
                        self.tell(Event::Pulled(limit));
                    } else {
                        // It may be on another screen now.
                        self.measure();
                        self.frame();
                    }
                }
                WM_SIZE if wp.0 as u32 == SIZE_MINIMIZED => {
                    if let Ok(mut i) = self.inner.try_borrow_mut() {
                        i.canvas.release();
                        self.g.forget();
                    }
                    process::rest();
                }
                WM_SIZE => {
                    let (w, hh) = ((lp.0 & 0xFFFF) as i32, (lp.0 >> 16 & 0xFFFF) as i32);
                    let changed = match self.inner.try_borrow_mut() {
                        Ok(mut i) if w > 0 && hh > 0 && (i.size != (w, hh) || i.canvas.is_empty()) => {
                            let wider = i.size.0 != w;
                            i.size = (w, hh);
                            Some((wider, w as f32 / i.canvas.scale))
                        }
                        _ => None,
                    };
                    if let Some((wider, w)) = changed {
                        if wider {
                            self.tell(Event::Resized(w));
                        }
                        self.frame();
                    }
                }
                WM_DPICHANGED => {
                    let r = (lp.0 as *const RECT).as_ref()?;
                    if let Ok(mut i) = self.inner.try_borrow_mut() {
                        i.canvas.scale = enlarged((wp.0 & 0xFFFF) as u32, POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 });
                    }
                    if self.kind == Kind::Popup {
                        self.measure();
                    }
                    if self.top.get().is_some() {
                        self.top.set(Some(r.top));
                    }
                    let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                    self.frame();
                }
                WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
                    let mut r = RECT::default();
                    let _ = GetWindowRect(h, &mut r);
                    if let Ok(mut i) = self.inner.try_borrow_mut() {
                        i.canvas.scale = scale_at(POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 });
                    }
                    if self.kind == Kind::Popup {
                        self.measure();
                    }
                    self.dress();
                    self.frame();
                }
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_LBUTTONUP => self.mouse(msg, lp),
                // While a button is held the pointer still belongs to what it grabbed.
                WM_MOUSELEAVE => self.input(|i, _| {
                    if !i.down {
                        i.mouse = (-1.0, -1.0);
                    }
                }),
                WM_CAPTURECHANGED => {
                    if let Ok(mut i) = self.inner.try_borrow_mut() {
                        i.input.down = false;
                    }
                }
                // Up and down scrolls everywhere; sideways selects text like the mouse does.
                WM_GESTURENOTIFY => {
                    // winuser.h: GC_PAN, vertically with one finger, and inertia; not horizontally, no gutter.
                    let up_down = GESTURECONFIG { dwID: GID_PAN, dwWant: 1 | 2 | 16, dwBlock: 4 | 8 };
                    let _ = SetGestureConfig(h, 0, &[up_down], size_of::<GESTURECONFIG>() as u32);
                }
                // Fingers on the screen move what is under them.
                WM_GESTURE => {
                    let mut g = GESTUREINFO { cbSize: size_of::<GESTUREINFO>() as u32, ..Default::default() };
                    let from = HGESTUREINFO(lp.0 as *mut _);
                    if GetGestureInfo(from, &mut g).is_ok() && g.dwID == GID_PAN.0 {
                        let y = g.ptsLocation.y as i32;
                        let last = self.finger.replace(y);
                        if g.dwFlags & GF_BEGIN == 0 && y != last {
                            let mut p = POINT { x: g.ptsLocation.x as i32, y };
                            let _ = ScreenToClient(h, &mut p);
                            let s = self.inner.try_borrow().map_or(1.0, |i| i.canvas.scale);
                            self.input(|i, _| {
                                i.mouse = (p.x as f32 / s, p.y as f32 / s);
                                i.wheel += (y - last) as f32 / s / NOTCH;
                            });
                        }
                        let _ = CloseGestureInfoHandle(from);
                        return Some(LRESULT(0));
                    }
                }
                WM_MOUSEWHEEL => self.input(|i, _| i.wheel += (wp.0 >> 16) as i16 as f32 / 120.0),
                WM_SETCURSOR if (lp.0 & 0xFFFF) as u32 == HTCLIENT => {
                    SetCursor(Some(LoadCursorW(None, if self.over_text() { IDC_IBEAM } else { IDC_ARROW }).unwrap_or_default()));
                    return Some(LRESULT(1));
                }
                // Buttons work without taking the focus away from the user's program; text needs it.
                WM_MOUSEACTIVATE if self.kind == Kind::Popup => {
                    let mut p = cursor();
                    let _ = ScreenToClient(h, &mut p);
                    if let Ok(mut i) = self.inner.try_borrow_mut() {
                        i.input.mouse = (p.x as f32 / i.canvas.scale, p.y as f32 / i.canvas.scale);
                    }
                    return Some(LRESULT(if self.over_text() { MA_ACTIVATE } else { MA_NOACTIVATE } as isize));
                }
                WM_ACTIVATE => {
                    let on = wp.0 & 0xFFFF != 0;
                    if self.kind == Kind::Popup {
                        // While unfocused, Escape has to come in as a global hotkey.
                        let grab = !on && self.inner.try_borrow().is_ok_and(|i| i.view.grabs_escape());
                        grab_escape(h, grab);
                    }
                    if !self.nested.get() {
                        self.tell(Event::Activated(on));
                    }
                }
                WM_SETFOCUS => self.input(|i, _| i.focused = true),
                WM_KILLFOCUS => self.input(|i, _| i.focused = false),
                // Alt combinations matter only while a shortcut is being recorded.
                WM_SYSKEYDOWN | WM_SYSKEYUP | WM_SYSCHAR if self.inner.try_borrow().is_ok_and(|i| !i.mem.recording) => return None,
                WM_KEYUP if wp.0 as u16 != VK_SNAPSHOT.0 || self.inner.try_borrow().is_ok_and(|i| !i.mem.recording) => return None,
                WM_SYSKEYUP | WM_SYSCHAR => {}
                WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP => {
                    if wp.0 as u16 == VK_ESCAPE.0 && self.inner.try_borrow().is_ok_and(|i| !i.mem.recording) {
                        self.tell(Event::Escape);
                    } else {
                        let down = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0;
                        let shift = down(VK_SHIFT);
                        self.input(|i, _| {
                            i.shift = shift;
                            (i.alt, i.meta) = (down(VK_MENU), down(VK_LWIN) || down(VK_RWIN));
                            i.keys.push((wp.0 as u16, down(VK_CONTROL), shift));
                        });
                    }
                }
                WM_CHAR => {
                    // Characters outside the BMP arrive as two messages.
                    thread_local!(static HIGH: Cell<u16> = const { Cell::new(0) });
                    let c = wp.0 as u16;
                    if (0xD800..0xDC00).contains(&c) {
                        HIGH.set(c);
                    } else {
                        let high = HIGH.take();
                        let s = if (0xDC00..0xE000).contains(&c) { String::from_utf16_lossy(&[high, c]) } else { String::from_utf16_lossy(&[c]) };
                        if c >= 32 && c != 127 {
                            self.input(|i, _| i.typed.push_str(&s));
                        }
                    }
                }
                WM_IME_STARTCOMPOSITION => {}
                WM_IME_COMPOSITION => {
                    let flags = lp.0 as u32;
                    let ctx = ImmGetContext(h);
                    let read = |what: IME_COMPOSITION_STRING| {
                        let n = ImmGetCompositionStringW(ctx, what, None, 0).max(0) as usize;
                        let mut b = vec![0u16; n / 2];
                        ImmGetCompositionStringW(ctx, what, Some(b.as_mut_ptr() as *mut _), n as u32);
                        b
                    };
                    let done = if flags & GCS_RESULTSTR.0 != 0 { String::from_utf16_lossy(&read(GCS_RESULTSTR)) } else { String::new() };
                    let comp = if flags & GCS_COMPSTR.0 != 0 { read(GCS_COMPSTR) } else { vec![] };
                    let caret = ImmGetCompositionStringW(ctx, GCS_CURSORPOS, None, 0).max(0) as usize;
                    let _ = ImmReleaseContext(h, ctx);
                    self.input(|i, m| {
                        if let Some(e) = m.edits.get_mut(&m.focus) {
                            e.comp = comp;
                            e.comp_caret = caret;
                        }
                        i.typed.push_str(&done);
                    });
                }
                WM_IME_ENDCOMPOSITION => self.input(|_, m| {
                    if let Some(e) = m.edits.get_mut(&m.focus) {
                        e.comp.clear();
                    }
                }),
                WM_IME_SETCONTEXT => {
                    // We draw the composition ourselves.
                    return Some(DefWindowProcW(h, msg, wp, LPARAM(lp.0 & !(ISC_SHOWUICOMPOSITIONWINDOW as i32 as isize))));
                }
                WM_INPUT => {
                    let mut r = RAWINPUT::default();
                    let mut n = size_of::<RAWINPUT>() as u32;
                    GetRawInputData(HRAWINPUT(lp.0 as *mut _), RID_INPUT, Some(&mut r as *mut _ as *mut _), &mut n, size_of::<RAWINPUTHEADER>() as u32);
                    let buttons = r.data.mouse.Anonymous.Anonymous.usButtonFlags as u32;
                    if buttons & (RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN | RI_MOUSE_MIDDLE_BUTTON_DOWN) != 0 && !self.nested.get() {
                        let mut pid = 0;
                        GetWindowThreadProcessId(WindowFromPoint(cursor()), Some(&mut pid));
                        if pid != std::process::id() {
                            self.tell(Event::ClickedAway);
                        }
                    }
                    return Some(DefWindowProcW(h, msg, wp, lp));
                }
                WM_HOTKEY => self.tell(Event::Escape),
                WM_TIMER => {
                    let _ = KillTimer(Some(h), 1);
                    self.frame();
                }
                WM_WAKE => self.tell(Event::Wake),
                WM_DROPFILES => {
                    // SAFETY: this is the message, and it is handled once.
                    for p in sys::dropped_files(wp.0 as *mut _) {
                        self.tell(Event::Dropped(p));
                    }
                }
                WM_COPYDATA => {
                    // SAFETY: this is the message that `received` asks for.
                    let Some(cmd) = process::received(lp) else { return Some(LRESULT(0)) };
                    if matches!(cmd, Command::CaptureTranslate | Command::CaptureText) {
                        // The overlay gets a process of its own; make room for it.
                        let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
                        return Some(LRESULT(0));
                    }
                    self.tell(Event::Command(cmd));
                    return Some(LRESULT(1));
                }
                WM_DESTROY => {
                    let mut r = RECT::default();
                    if GetWindowRect(h, &mut r).is_ok() {
                        self.closed_at.set(Some((r.left, r.top)));
                    }
                    self.done.set(true);
                    if self.kind != Kind::Menu {
                        PostQuitMessage(0);
                    }
                }
                _ => return None,
            }
        }
        Some(LRESULT(0))
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            SetWindowLongPtrW(self.hwnd.get(), GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.hwnd.get());
        }
    }
}

fn place_ime(h: HWND, c: Rect, s: f32) {
    let ctx = unsafe { ImmGetContext(h) };
    if ctx.is_invalid() {
        return;
    }
    let p = POINT { x: (c.x * s) as i32, y: (c.y * s) as i32 };
    let area = RECT { left: p.x, top: p.y, right: p.x + 2, bottom: (c.bottom() * s) as i32 };
    unsafe {
        let _ = ImmSetCompositionWindow(ctx, &COMPOSITIONFORM { dwStyle: CFS_POINT, ptCurrentPos: p, rcArea: area });
        let _ = ImmSetCandidateWindow(ctx, &CANDIDATEFORM { dwIndex: 0, dwStyle: CFS_EXCLUDE, ptCurrentPos: p, rcArea: area });
        let _ = ImmReleaseContext(h, ctx);
    }
}

extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        // SAFETY: the host is in a box of its own and outlives its window: `Drop` clears this
        // pointer before destroying it. All of its state is in cells, because handling a message
        // can bring the next one.
        let host = (GetWindowLongPtrW(h, GWLP_USERDATA) as *const Host).as_ref();
        host.and_then(|host| host.message(h, msg, wp, lp)).unwrap_or_else(|| DefWindowProcW(h, msg, wp, lp))
    }
}

/// Escape as a global hotkey, for as long as a popup is open without having the focus.
pub fn grab_escape(h: HWND, on: bool) {
    unsafe {
        let _ = UnregisterHotKey(Some(h), ESC);
        if on {
            let _ = RegisterHotKey(Some(h), ESC, HOT_KEY_MODIFIERS(0), VK_ESCAPE.0 as u32);
        }
    }
}

pub fn open_link(url: &str) {
    if ocrd_win::quiet() {
        return;
    }
    unsafe {
        ocrd_win::sys::ShellExecuteW(HWND::default(), w!("open"), Wide::new(url).ptr(), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL.0);
    }
}
