//! A frozen copy of all monitors, kept in a bitmap that windows can be painted from directly.
use ocrd_core::ports::Image;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Shot {
    pub dc: HDC,
    /// Position of the copy on the virtual screen.
    pub area: RECT,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *const u8,
}

impl Shot {
    pub fn take() -> Option<Shot> {
        unsafe {
            let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
            let shot = Shot::blank(x, y, GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN))?;
            let screen = GetDC(None);
            let (w, h) = shot.size();
            let ok = BitBlt(shot.dc, 0, 0, w, h, Some(screen), x, y, SRCCOPY | CAPTUREBLT).is_ok();
            let _ = GdiFlush();
            ReleaseDC(None, screen);
            ok.then_some(shot)
        }
    }
    /// For tests without a visible desktop: width, height, pixels.
    #[cfg(debug_assertions)]
    pub fn of(b: &[u8]) -> Option<Shot> {
        let n = |i: usize| i32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        let s = Shot::blank(0, 0, n(0), n(4))?;
        assert_eq!(b.len(), 8 + (n(0) * n(4) * 4) as usize);
        unsafe { std::ptr::copy_nonoverlapping(b[8..].as_ptr(), s.bits as *mut u8, b.len() - 8) };
        Some(s)
    }
    fn blank(x: i32, y: i32, w: i32, h: i32) -> Option<Shot> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let Ok(bmp) = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                return None;
            };
            if bits.is_null() {
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(dc);
                return None;
            }
            Some(Shot { dc, area: RECT { left: x, top: y, right: x + w, bottom: y + h }, bmp, old: SelectObject(dc, bmp.into()), bits: bits as *const u8 })
        }
    }

    pub fn size(&self) -> (i32, i32) {
        (self.area.right - self.area.left, self.area.bottom - self.area.top)
    }

    /// Copies out a rectangle given relative to the copy; parts outside are cut off.
    pub fn crop(&self, r: RECT) -> Option<Image> {
        let (w, h) = self.size();
        let (left, top, right, bottom) = (r.left.max(0), r.top.max(0), r.right.min(w), r.bottom.min(h));
        if left >= right || top >= bottom {
            return None;
        }
        let row = (right - left) as usize * 4;
        let mut bgra = Vec::with_capacity(row * (bottom - top) as usize);
        for y in top..bottom {
            let start = (y as usize * w as usize + left as usize) * 4;
            // SAFETY: the bitmap has `w * h` pixels of four bytes without gaps, and the rectangle was
            // cut to that above.
            bgra.extend_from_slice(unsafe { std::slice::from_raw_parts(self.bits.add(start), row) });
        }
        bgra.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
        Some(Image { width: (right - left) as u32, height: (bottom - top) as u32, bgra })
    }
}

impl Drop for Shot {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
