//! Choosing a part of the screen. The picture never leaves memory.
use crate::win::{cursor, scale_at};
use ocrd_core::i18n::t;
use ocrd_core::ports::Image;
use ocrd_win::{Wide, capture::Shot, process};
use std::cell::RefCell;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmGetWindowAttribute;
use windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, w};

struct Overlay {
    shot: Shot,
    font: HFONT,
    /// Width of the instructions.
    hint: i32,
    scale: f32,
    /// Everything below is relative to the picture.
    mouse: POINT,
    from: Option<POINT>,
    moved: bool,
    windows: Vec<RECT>,
    painted: Marks,
    result: Option<RECT>,
}

/// What lies on top of the dimmed picture: the bright selection, and boxes that hide what is behind them.
#[derive(Default)]
struct Marks {
    selection: RECT,
    boxes: Vec<RECT>,
}

fn hint() -> &'static str {
    t("Drag to select an area, click to take a window, right-click to cancel")
}
/// The brand colour, as BGR.
const BLUE: COLORREF = COLORREF(0x00F0_6854);

fn around(a: POINT, b: POINT) -> RECT {
    RECT { left: a.x.min(b.x), top: a.y.min(b.y), right: a.x.max(b.x), bottom: a.y.max(b.y) }
}
fn has(r: &RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}
fn grow(r: RECT, d: i32) -> RECT {
    RECT { left: r.left - d, top: r.top - d, right: r.right + d, bottom: r.bottom + d }
}

fn meet(a: RECT, b: RECT) -> RECT {
    RECT { left: a.left.max(b.left), top: a.top.max(b.top), right: a.right.min(b.right), bottom: a.bottom.min(b.bottom) }
}

/// The rectangles that wait to be painted; one around all of them when there are many.
unsafe fn damage(h: HWND) -> Vec<RECT> {
    unsafe {
        let r = CreateRectRgn(0, 0, 0, 0);
        GetUpdateRgn(h, r, false);
        let mut b = vec![0u32; (GetRegionData(r, 0, None) as usize).div_ceil(4)];
        let n = GetRegionData(r, (b.len() * 4) as u32, Some(b.as_mut_ptr().cast()));
        let _ = DeleteObject(r.into());
        if n == 0 || b.len() < 8 {
            return vec![];
        }
        // A header of eight numbers (the third is the count, the last four the bounds), then the rectangles.
        let rect = |v: &[u32]| RECT { left: v[0] as i32, top: v[1] as i32, right: v[2] as i32, bottom: v[3] as i32 };
        if b[2] > 32 { vec![rect(&b[4..8])] } else { b[8..].as_chunks::<4>().0.iter().take(b[2] as usize).map(|v| rect(v)).collect() }
    }
}

/// Outer edges of the visible windows, topmost first.
fn windows_on(area: &RECT) -> Vec<RECT> {
    unsafe extern "system" fn each(h: HWND, lp: LPARAM) -> BOOL {
        unsafe {
            // SAFETY: the list below, which `EnumWindows` hands through while it is waited for.
            let out = &mut *(lp.0 as *mut Vec<RECT>);
            let (mut r, mut cloaked) = (RECT::default(), 0u32);
            let _ = DwmGetWindowAttribute(h, DWMWINDOWATTRIBUTE(14), &mut cloaked as *mut _ as *mut _, 4);
            if IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() && cloaked == 0 && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 == 0 && DwmGetWindowAttribute(h, DWMWINDOWATTRIBUTE(9), &mut r as *mut _ as *mut _, 16).is_ok() && r.right - r.left > 20 && r.bottom - r.top > 20 {
                out.push(r);
            }
        }
        true.into()
    }
    let mut all: Vec<RECT> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut all as *mut _ as isize));
    }
    all.iter().map(|r| RECT { left: (r.left - area.left).max(0), top: (r.top - area.top).max(0), right: r.right.min(area.right) - area.left, bottom: r.bottom.min(area.bottom) - area.top }).collect()
}

impl Overlay {
    fn selection(&self) -> RECT {
        match self.from {
            Some(a) if self.moved => around(a, self.mouse),
            _ => self.windows.iter().find(|r| has(r, self.mouse)).copied().unwrap_or(RECT { left: 0, top: 0, right: self.shot.size().0, bottom: self.shot.size().1 }),
        }
    }
    /// Takes over the scale factor of the screen the pointer is on.
    fn fit(&mut self, scale: f32) {
        if self.scale == scale {
            return;
        }
        self.scale = scale;
        unsafe {
            let _ = DeleteObject(self.font.into());
            self.font = CreateFontW((-13.0 * scale) as i32, 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Microsoft YaHei UI"));
            let old = SelectObject(self.shot.dc, self.font.into());
            let (mut s, mut r) = (hint().encode_utf16().collect::<Vec<u16>>(), RECT::default());
            DrawTextW(self.shot.dc, &mut s, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(self.shot.dc, old);
            self.hint = r.right;
        }
    }
    fn px(&self, v: f32) -> i32 {
        (v * self.scale).round() as i32
    }

    /// Magnifier next to the pointer, on whichever side has room.
    fn lens(&self) -> RECT {
        let (w, h, gap) = (self.px(132.0), self.px(118.0), self.px(20.0));
        let m = monitor_at(self.mouse, &self.shot.area);
        let x = if self.mouse.x + gap + w < m.right { self.mouse.x + gap } else { self.mouse.x - gap - w };
        let y = if self.mouse.y + gap + h < m.bottom { self.mouse.y + gap } else { self.mouse.y - gap - h };
        RECT { left: x, top: y, right: x + w, bottom: y + h }
    }
    fn hint(&self) -> RECT {
        let m = monitor_at(self.mouse, &self.shot.area);
        let (w, h) = (self.hint + self.px(40.0), self.px(36.0));
        let x = (m.left + m.right - w) / 2;
        let y = m.top + self.px(28.0);
        RECT { left: x, top: y, right: x + w, bottom: y + h }
    }

    fn marks(&self) -> Marks {
        let selection = self.selection();
        let mut boxes = vec![grow(self.lens(), 2)];
        if self.from.is_none() {
            boxes.push(self.hint());
        }
        if self.moved {
            boxes.push(self.tag_at(selection));
        }
        Marks { selection, boxes }
    }
    /// Has only those pixels painted again that look different now. Painting the whole selection
    /// for every movement of the mouse would be far too slow on a large screen.
    fn refresh(&mut self, h: HWND) {
        let now = self.marks();
        let edge = self.px(3.0);
        let (o, n) = (self.painted.selection, now.selection);
        unsafe {
            let all = CreateRectRgn(0, 0, 0, 0);
            let part = |r: RECT, how: RGN_COMBINE_MODE| {
                let p = CreateRectRgnIndirect(&r);
                CombineRgn(Some(all), Some(all), Some(p), how);
                let _ = DeleteObject(p.into());
            };
            if o != n {
                part(grow(o, edge), RGN_OR);
                part(grow(n, edge), RGN_OR);
                let same = RECT { left: o.left.max(n.left) + edge, top: o.top.max(n.top) + edge, right: o.right.min(n.right) - edge, bottom: o.bottom.min(n.bottom) - edge };
                if same.left < same.right && same.top < same.bottom {
                    part(same, RGN_DIFF);
                }
            }
            for r in self.painted.boxes.iter().chain(&now.boxes) {
                part(*r, RGN_OR);
            }
            let _ = InvalidateRgn(h, Some(all), false);
            let _ = DeleteObject(all.into());
        }
        self.painted = now;
    }

    unsafe fn paint(&self, h: HWND) {
        unsafe {
            let parts = damage(h);
            let mut ps = PAINTSTRUCT::default();
            let to = BeginPaint(h, &mut ps);
            let (w, hh) = parts.iter().fold((0, 0), |m, r| (m.0.max(r.right - r.left), m.1.max(r.bottom - r.top)));
            if w > 0 && hh > 0 {
                let dc = CreateCompatibleDC(Some(to));
                let bmp = CreateCompatibleBitmap(to, w, hh);
                let old = SelectObject(dc, bmp.into());
                for d in &parts {
                    let _ = SetViewportOrgEx(dc, -d.left, -d.top, None);
                    self.draw(dc, *d);
                    let _ = SetViewportOrgEx(dc, 0, 0, None);
                    let _ = BitBlt(to, d.left, d.top, d.right - d.left, d.bottom - d.top, Some(dc), 0, 0, SRCCOPY);
                }
                SelectObject(dc, old);
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(dc);
            }
            let _ = EndPaint(h, &ps);
        }
    }
    unsafe fn draw(&self, dc: HDC, d: RECT) {
        unsafe {
            let copy = |r: RECT| {
                let r = meet(r, d);
                let _ = BitBlt(dc, r.left, r.top, (r.right - r.left).max(0), (r.bottom - r.top).max(0), Some(self.shot.dc), r.left, r.top, SRCCOPY);
            };
            let touches = |r: RECT| { let r = meet(r, d); r.left < r.right && r.top < r.bottom };
            let s = self.selection();
            copy(d);
            if meet(s, d) != d {
                self.shade(dc, d, 115);
                copy(s);
            }
            let edge = if self.from.is_some() { self.px(1.0) } else { self.px(2.0) }.max(1);
            self.frame(dc, s, edge, BLUE);
            if self.moved && touches(self.tag_at(s)) {
                self.tag(dc, &format!("{} × {}", s.right - s.left, s.bottom - s.top), s);
            }
            if touches(self.lens()) {
                self.draw_lens(dc);
            }
            if self.from.is_none() && touches(self.hint()) {
                let r = self.hint();
                self.shade(dc, r, 170);
                self.write(dc, hint(), r);
            }
        }
    }

    unsafe fn solid(&self, dc: HDC, r: RECT, c: COLORREF) {
        unsafe {
            SetDCBrushColor(dc, c);
            FillRect(dc, &r, HBRUSH(GetStockObject(DC_BRUSH).0));
        }
    }
    unsafe fn frame(&self, dc: HDC, r: RECT, e: i32, c: COLORREF) {
        for s in [RECT { bottom: r.top + e, ..r }, RECT { top: r.bottom - e, ..r }, RECT { right: r.left + e, ..r }, RECT { left: r.right - e, ..r }] {
            unsafe { self.solid(dc, s, c) };
        }
    }
    unsafe fn shade(&self, dc: HDC, r: RECT, a: u8) {
        unsafe {
            let black = CreateCompatibleDC(Some(dc));
            let bmp = CreateCompatibleBitmap(dc, 1, 1);
            let old = SelectObject(black, bmp.into());
            SetPixelV(black, 0, 0, COLORREF(0)).ok().ok();
            let _ = AlphaBlend(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, black, 0, 0, 1, 1, BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: a, AlphaFormat: 0 });
            SelectObject(black, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(black);
        }
    }
    unsafe fn write(&self, dc: HDC, s: &str, mut r: RECT) {
        unsafe {
            let old = SelectObject(dc, self.font.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0xFFFFFF));
            let mut s: Vec<u16> = s.encode_utf16().collect();
            DrawTextW(dc, &mut s, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(dc, old);
        }
    }
    fn tag_at(&self, sel: RECT) -> RECT {
        let (w, h) = (self.px(92.0), self.px(22.0));
        let y = if sel.top >= h + self.px(4.0) { sel.top - h - self.px(3.0) } else { sel.top + self.px(4.0) };
        RECT { left: sel.left, top: y, right: sel.left + w, bottom: y + h }
    }
    /// Size of the selection, above it or just inside when there is no room.
    unsafe fn tag(&self, dc: HDC, s: &str, sel: RECT) {
        let r = self.tag_at(sel);
        unsafe {
            self.shade(dc, r, 190);
            self.write(dc, s, r);
        }
    }
    unsafe fn draw_lens(&self, dc: HDC) {
        let r = self.lens();
        let label = self.px(24.0);
        let (w, h) = (r.right - r.left, r.bottom - r.top - label);
        let zoom = 6 * self.scale.round().max(1.0) as i32;
        // An odd number of pixels puts the one under the pointer in the middle.
        let (nx, ny) = ((w / zoom) | 1, (h / zoom) | 1);
        unsafe {
            self.solid(dc, r, COLORREF(0x202020));
            SetStretchBltMode(dc, COLORONCOLOR);
            let clip = CreateRectRgn(0, 0, 1, 1);
            let had = GetClipRgn(dc, clip);
            IntersectClipRect(dc, r.left, r.top, r.right, r.bottom - label);
            let (cx, cy) = (r.left + w / 2, r.top + h / 2);
            let (x, y) = (cx - zoom / 2 - nx / 2 * zoom, cy - zoom / 2 - ny / 2 * zoom);
            let _ = StretchBlt(dc, x, y, nx * zoom, ny * zoom, Some(self.shot.dc), self.mouse.x - nx / 2, self.mouse.y - ny / 2, nx, ny, SRCCOPY);
            self.frame(dc, RECT { left: cx - zoom / 2, top: cy - zoom / 2, right: cx + zoom - zoom / 2, bottom: cy + zoom - zoom / 2 }, self.px(1.0).max(1), BLUE);
            SelectClipRgn(dc, if had == 1 { Some(clip) } else { None });
            let _ = DeleteObject(clip.into());
            self.frame(dc, r, 1, COLORREF(0x606060));
            let p = self.mouse;
            self.write(dc, &format!("{}, {}", p.x + self.shot.area.left, p.y + self.shot.area.top), RECT { top: r.bottom - label, ..r });
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.font.into());
        }
    }
}

fn monitor_at(p: POINT, area: &RECT) -> RECT {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(MonitorFromPoint(POINT { x: p.x + area.left, y: p.y + area.top }, MONITOR_DEFAULTTONEAREST), &mut i);
    }
    let r = i.rcMonitor;
    RECT { left: r.left - area.left, top: r.top - area.top, right: r.right - area.left, bottom: r.bottom - area.top }
}

thread_local!(static STATE: RefCell<Option<Overlay>> = const { RefCell::new(None) });

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let end = |result: Option<RECT>| {
        STATE.with_borrow_mut(|s| s.as_mut().map(|o| o.result = result));
        unsafe {
            let _ = DestroyWindow(h);
        }
    };
    let p = POINT { x: (lp.0 & 0xFFFF) as i16 as i32, y: (lp.0 >> 16) as i16 as i32 };
    unsafe {
        match msg {
            WM_PAINT => {
                #[cfg(debug_assertions)]
                let started = std::time::Instant::now();
                STATE.with_borrow(|s| s.as_ref().map(|o| o.paint(h))).unwrap_or_default();
                #[cfg(debug_assertions)]
                crate::trace("frame", started);
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_LBUTTONDOWN => {
                SetCapture(h);
                STATE.with_borrow_mut(|s| {
                    if let Some(o) = s {
                        (o.mouse, o.from, o.moved) = (p, Some(p), false);
                        o.refresh(h);
                    }
                });
            }
            WM_MOUSEMOVE => STATE.with_borrow_mut(|s| {
                if let Some(o) = s {
                    if let Some(a) = &mut o.from {
                        if o.moved && GetKeyState(VK_SPACE.0 as i32) < 0 {
                            (a.x, a.y) = (a.x + p.x - o.mouse.x, a.y + p.y - o.mouse.y);
                        }
                        o.moved |= (p.x - a.x).abs() + (p.y - a.y).abs() > 5;
                    } else {
                        o.fit(scale_at(POINT { x: p.x + o.shot.area.left, y: p.y + o.shot.area.top }));
                    }
                    o.mouse = p;
                    o.refresh(h);
                }
            }),
            WM_LBUTTONUP => {
                let _ = ReleaseCapture();
                let r = STATE.with_borrow_mut(|s| {
                    let o = s.as_mut()?;
                    o.from?;
                    o.mouse = p;
                    let r = o.selection();
                    if r.right - r.left < 4 || r.bottom - r.top < 4 {
                        (o.from, o.moved) = (None, false);
                        o.refresh(h);
                        return None;
                    }
                    Some(r)
                });
                if r.is_some() {
                    end(r);
                }
            }
            WM_RBUTTONUP | WM_CLOSE => end(None),
            WM_KEYDOWN if wp.0 as u16 == VK_ESCAPE.0 => end(None),
            // Another program came to the front, for example through Alt+Tab.
            WM_ACTIVATE if wp.0 & 0xFFFF == 0 => {
                let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
    }
    LRESULT(0)
}

/// Lets the user choose; returns the picture and where it was on the screen.
pub fn pick() -> Option<(Image, RECT)> {
    // Tests hand in a picture (width, height, pixels), so that they need no visible desktop.
    #[cfg(debug_assertions)]
    if let Some(b) = std::env::var_os("OCRD_PICTURE").and_then(|p| std::fs::read(p).ok()) {
        let n = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        return Some((Image { width: n(0), height: n(4), bgra: b[8..].to_vec() }, RECT { left: 300, top: 200, right: 300 + n(0) as i32, bottom: 200 + n(4) as i32 }));
    }
    let started = std::time::Instant::now();
    #[cfg(debug_assertions)]
    let shot = match std::env::var_os("OCRD_SCREEN").and_then(|p| std::fs::read(p).ok()) {
        Some(b) => Shot::of(&b)?,
        None => Shot::take()?,
    };
    #[cfg(not(debug_assertions))]
    let shot = Shot::take()?;
    let area = shot.area;
    let c = cursor();
    let scale = scale_at(c);
    let mouse = POINT { x: c.x - area.left, y: c.y - area.top };
    unsafe {
        let mut o = Overlay { windows: windows_on(&area), shot, font: HFONT::default(), hint: 0, scale: 0.0, mouse, from: None, moved: false, painted: Marks::default(), result: None };
        o.fit(scale);
        let (w, hh) = o.shot.size();
        let class = Wide::new("OcrdCapture");
        let instance = GetModuleHandleW(None).ok()?;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: instance.into(), hCursor: LoadCursorW(None, IDC_CROSS).ok()?, lpszClassName: class.ptr(), ..Default::default() });
        STATE.set(Some(o));
        let Ok(h) = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, class.ptr(), PCWSTR::null(), WS_POPUP, area.left, area.top, w, hh, None, None, Some(instance.into()), None) else {
            // The process goes on, and the picture of the whole screen is large.
            STATE.take();
            return None;
        };
        STATE.with_borrow_mut(|s| s.as_mut().map(|o| o.painted = o.marks()));
        let _ = ShowWindow(h, SW_SHOW);
        process::force_foreground(h);
        let _ = UpdateWindow(h);
        crate::trace("overlay", started);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    }
    let o = STATE.take()?;
    let r = o.result?;
    Some((o.shot.crop(r)?, RECT { left: r.left + area.left, top: r.top + area.top, right: r.right + area.left, bottom: r.bottom + area.top }))
}

/// All QR codes in the picture, one per line.
pub fn read_codes(img: &Image) -> Result<String, String> {
    let (w, h) = (img.width as usize, img.height as usize);
    let gray = |x: usize, y: usize| {
        let p = &img.bgra[(y * w + x) * 4..];
        ((p[0] as u32 * 29 + p[1] as u32 * 150 + p[2] as u32 * 77) >> 8) as u8
    };
    // Light-on-dark codes are read from the inverted picture.
    for invert in [0, 255] {
        let mut p = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| gray(x, y) ^ invert);
        let found: Vec<String> = p.detect_grids().iter().filter_map(|g| g.decode().ok()).map(|(_, s)| s).collect();
        if !found.is_empty() {
            return Ok(found.join("\n"));
        }
    }
    Ok(String::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_qr_codes() {
        let text = "https://example.com/?q=你好";
        let qr = qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Medium).unwrap();
        for dark in [0u8, 255] {
            let (zoom, side) = (5, (qr.size() + 8) * 5);
            let bgra = (0..side * side).flat_map(|i| {
                let on = qr.get_module(i % side / zoom - 4, i / side / zoom - 4);
                let v = if on { dark } else { 255 - dark };
                [v, v, v, 255]
            });
            let img = Image { width: side as u32, height: side as u32, bgra: bgra.collect() };
            assert_eq!(read_codes(&img).unwrap(), text);
        }
        assert_eq!(read_codes(&Image { width: 40, height: 40, bgra: vec![200; 6400] }).unwrap(), "");
    }
}
