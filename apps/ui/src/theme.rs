use crate::gfx::Color;
use ocrd_win::process;
use windows::Win32::System::Registry::*;
use windows::core::w;

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    /// High contrast: only the colours the user chose, nothing shines through.
    pub plain: bool,
    /// Behind everything.
    pub base: Color,
    /// Raised surfaces: groups of settings, result cards.
    pub card: Color,
    pub field: Color,
    pub field_edge: Color,
    pub hover: Color,
    pub press: Color,
    pub text: Color,
    pub soft: Color,
    pub faint: Color,
    pub line: Color,
    /// Text, icons and outlines in the brand's colour.
    pub accent: Color,
    /// Filled buttons and switches.
    pub solid: Color,
    pub on_solid: Color,
    /// The highlighter: marks where you are, what is chosen and what is being worked on.
    pub marker: Color,
    pub select: Color,
    pub danger: Color,
    pub menu: Color,
}

/// Windows stores eight shades of the user's accent colour; the ones meant for text and for fills.
fn system_accent(dark: bool) -> Option<(Color, Color)> {
    let (mut b, mut n) = ([0u8; 32], 32u32);
    let ok = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent"), w!("AccentPalette"), RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)) }.is_ok();
    let shade = |i: usize| 0xFF000000 | (b[i] as u32) << 16 | (b[i + 1] as u32) << 8 | b[i + 2] as u32;
    (ok && n == 32).then(|| if dark { (shade(4), shade(8)) } else { (shade(16), shade(12)) })
}

/// Black or white, whichever reads better on `c`.
fn ink_on(c: Color) -> Color {
    let l = |s: u32| ((c >> s & 255) as f32 / 255.0).powf(2.2);
    if 0.2126 * l(16) + 0.7152 * l(8) + 0.0722 * l(0) > 0.32 { 0xFF14161F } else { 0xFFFFFFFF }
}

/// The colours of a high contrast theme, when one is switched on in Windows.
fn contrast() -> Option<Theme> {
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows::Win32::UI::WindowsAndMessaging::*;
    let mut c = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    let _ = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, c.cbSize, Some(&mut c as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    let on = c.dwFlags.contains(HCF_HIGHCONTRASTON);
    let system = |i| {
        let v = unsafe { GetSysColor(i) };
        0xFF000000 | (v & 0xFF) << 16 | v & 0xFF00 | v >> 16 & 0xFF
    };
    let of = |base, text, link, gray, mark, on_mark, button| {
        let clear = |c: Color, a: u32| c & 0xFFFFFF | a << 24;
        Theme {
            dark: ink_on(base) == 0xFFFFFFFF, plain: true, base, card: base, field: base, field_edge: text, hover: clear(mark, 0x50), press: clear(mark, 0x80), text, soft: text, faint: gray, line: clear(text, 0x90),
            accent: link, solid: mark, on_solid: on_mark, marker: clear(mark, 0x60), select: clear(mark, 0x90), danger: text, menu: button,
        }
    };
    // Tests look at a theme that is not switched on.
    #[cfg(debug_assertions)]
    if std::env::var_os("OCRD_CONTRAST").is_some() {
        return Some(of(0xFF000000, 0xFFFFFFFF, 0xFFFFFF00, 0xFF3FF23F, 0xFF1AEBFF, 0xFF000000, 0xFF000000));
    }
    on.then(|| of(system(COLOR_WINDOW), system(COLOR_WINDOWTEXT), system(COLOR_HOTLIGHT), system(COLOR_GRAYTEXT), system(COLOR_HIGHLIGHT), system(COLOR_HIGHLIGHTTEXT), system(COLOR_BTNFACE)))
}

impl Theme {
    /// `accent` is "pot" (its name in every settings file so far) for the colours of the icon or "system" for those chosen in Windows.
    pub fn load(choice: &str, accent: &str) -> Theme {
        if let Some(c) = contrast() {
            return c;
        }
        let dark = match choice {
            "light" => false,
            "dark" => true,
            _ => process::dark_mode(),
        };
        let own = if dark { (0xFF93A2FF, 0xFF5468F0) } else { (0xFF4256D6, 0xFF4F63EA) };
        let (accent, solid) = (accent == "system").then(|| system_accent(dark)).flatten().unwrap_or(own);
        let tint = |a: u32| solid & 0xFFFFFF | a << 24;
        if dark {
            Theme {
                dark, plain: false, accent, solid, on_solid: ink_on(solid), marker: tint(0x4D), select: tint(0x80), base: 0xFF1D1E26, card: 0xFF272932, field: 0xFF1F2028, field_edge: 0x24FFFFFF, hover: 0x12FFFFFF, press: 0x1FFFFFFF,
                text: 0xFFF0F1F7, soft: 0xFFAEB2C4, faint: 0xFF7C8096, line: 0x12FFFFFF, danger: 0xFFFF9C9C, menu: 0xFF2A2C36,
            }
        } else {
            Theme {
                dark, plain: false, accent, solid, on_solid: ink_on(solid), marker: tint(0x24), select: tint(0x40), base: 0xFFF3F4F9, card: 0xFFFFFFFF, field: 0xFFF7F8FC, field_edge: 0x2B182048, hover: 0x0D182048, press: 0x1A182048,
                text: 0xFF1A1D2B, soft: 0xFF5A5F75, faint: 0xFF8C91A6, line: 0x12182048, danger: 0xFFC4314B, menu: 0xFFFFFFFF,
            }
        }
    }
}
