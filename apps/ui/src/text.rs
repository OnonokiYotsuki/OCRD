//! Text: DirectWrite arranges it and turns glyphs into coverage masks; both results are kept, so a
//! frame costs no call into the system. That matters on machines where another program (MacType,
//! for example) has put itself between DirectWrite and everyone who draws with it.
use crate::gfx::{Font, Rect, rect};
use crate::paint::{Mask, Pixels, over, premultiply};
use ocrd_win::Wide;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::ManuallyDrop;
use std::rc::Rc;
use windows::Win32::Foundation::{E_NOINTERFACE, E_POINTER, RECT, S_OK};
use windows::Win32::Graphics::DirectWrite::*;
use windows::core::{BOOL, GUID, HRESULT, IUnknown, Interface, Result, w};

pub struct Text {
    /// Kept only where positions inside the text are needed.
    layout: Option<IDWriteTextLayout>,
    runs: Vec<Run>,
    pub w: f32,
    pub h: f32,
}

/// Glyphs of one font on one line, in DIPs from the corner of the text.
struct Run {
    face: usize,
    size: f32,
    y: f32,
    /// Glyph, position, and how far it is raised.
    glyphs: Vec<(u16, f32, f32)>,
    /// The same as masks for one scale factor, made when the run is first seen.
    placed: RefCell<(f32, Vec<Placed>)>,
}
pub type Placed = (Rc<Mask>, i32, i32);

struct Face {
    raw: IDWriteFontFace,
    color: bool,
}

type TextKey = (Vec<u16>, [u32; 3], u8, &'static str);
/// Face, glyph, size in pixels, horizontal phase, and the colour for glyphs made of coloured layers.
type GlyphKey = (u16, u16, u32, u8, u32);

/// Texts and glyphs that are in use.
pub struct Gfx {
    dw: IDWriteFactory2,
    icons: &'static str,
    formats: RefCell<Vec<(Font, IDWriteTextFormat)>>,
    faces: RefCell<Vec<Face>>,
    texts: RefCell<HashMap<TextKey, (Rc<Text>, u32)>>,
    glyphs: RefCell<HashMap<GlyphKey, Rc<Mask>>>,
    bytes: Cell<usize>,
    frame: Cell<u32>,
}

/// Fonts that are being loaded in the background.
pub struct Loading(std::io::Result<std::thread::JoinHandle<Option<Ship>>>);
/// Carries it from the thread that made it to the one that will use it.
struct Ship(Gfx);
// SAFETY: DirectWrite's objects belong to no thread. The counters and cells inside are not shared:
// whoever makes a `Ship` gives away the whole of it, and nothing in it refers to anything outside.
unsafe impl Send for Ship {}
impl Loading {
    pub fn finish(self) -> Option<Rc<Gfx>> {
        let g = match self.0 {
            Ok(t) => t.join().ok()??.0,
            // No thread was to be had.
            Err(_) => Gfx::new().ok()?,
        };
        Some(Rc::new(g))
    }
}

/// Glyph masks beyond this are dropped as soon as nothing on screen uses them.
const ENOUGH: usize = 768 << 10;

impl Gfx {
    pub fn load() -> Loading {
        Loading(std::thread::Builder::new().spawn(|| Gfx::new().ok().map(Ship)))
    }
    pub fn new() -> Result<Gfx> {
        unsafe {
            let dw: IDWriteFactory2 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let mut fonts = None;
            dw.GetSystemFontCollection(&mut fonts, false)?;
            let (mut i, mut fluent) = (0, BOOL(0));
            if let Some(f) = fonts {
                f.FindFamilyName(w!("Segoe Fluent Icons"), &mut i, &mut fluent)?;
            }
            let icons = if fluent.as_bool() { "Segoe Fluent Icons" } else { "Segoe MDL2 Assets" };
            let g = Gfx { dw, icons, formats: Default::default(), faces: Default::default(), texts: Default::default(), glyphs: Default::default(), bytes: Cell::new(0), frame: Cell::new(0) };
            // The first text of each kind loads its font, which is most of the work.
            g.text("文a", Font::new(14.0), 100.0).visit(&g, 1.0, 0, (0, 99), (0, 99), |_, _| ());
            Ok(g)
        }
    }

    /// Lays text out within `max` DIPs, reusing the result as long as it stays on screen.
    pub fn text(&self, s: &str, f: Font, max: f32) -> Rc<Text> {
        self.cached(s.encode_utf16().collect(), f, max, false)
    }
    /// Like [`Gfx::text`], for text whose inner positions will be asked for.
    pub fn text16(&self, s: &[u16], f: Font, max: f32) -> Rc<Text> {
        self.cached(s.to_vec(), f, max, true)
    }
    fn cached(&self, s: Vec<u16>, f: Font, max: f32, editable: bool) -> Rc<Text> {
        let flags = f.icon as u8 | (f.wrap as u8) << 1 | (f.airy as u8) << 2 | (editable as u8) << 3;
        let key: TextKey = (s, [f.size.to_bits(), f.weight as u32, max.to_bits()], flags, f.locale);
        let now = self.frame.get();
        let mut cache = self.texts.borrow_mut();
        if let Some((t, used)) = cache.get_mut(&key) {
            *used = now;
            return t.clone();
        }
        // Not kept when it fails, for lack of memory or because of a broken font: the next frame
        // tries again. A line that is missing is better than a window that is gone.
        let Ok(t) = self.shape(&key.0, f, max.max(1.0), editable, &seams(&key.0)) else { return Rc::new(Text { layout: None, runs: vec![], w: 0.0, h: f.size.round() }) };
        let t = Rc::new(t);
        cache.insert(key, (t.clone(), now));
        t
    }

    fn format(&self, f: Font) -> Result<IDWriteTextFormat> {
        if let Some((_, t)) = self.formats.borrow().iter().find(|(k, _)| *k == f) {
            return Ok(t.clone());
        }
        let fmt = unsafe {
            let family = Wide::new(if f.icon { self.icons } else { "Segoe UI Variable Text" });
            let fmt = self.dw.CreateTextFormat(family.ptr(), None, DWRITE_FONT_WEIGHT(f.weight), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, f.size, Wide::new(f.locale).ptr())?;
            fmt.SetWordWrapping(if f.wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
            if !f.icon {
                // Fixed spacing keeps lines even when Latin and CJK fonts are mixed.
                let line = (f.size * if f.airy { 1.55 } else { 1.4 }).round();
                fmt.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, line, (line - f.size * 1.36) / 2.0 + f.size * 1.08)?;
            }
            if !f.wrap {
                let dots = self.dw.CreateEllipsisTrimmingSign(&fmt)?;
                fmt.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &dots)?;
            }
            fmt
        };
        self.formats.borrow_mut().push((f, fmt.clone()));
        Ok(fmt)
    }

    fn shape(&self, s: &[u16], f: Font, max: f32, editable: bool, seams: &[usize]) -> Result<Text> {
        unsafe {
            let raw = self.dw.CreateTextLayout(s, &self.format(f)?, max, 1.0e6)?;
            if f.wrap && leftwards(s) {
                raw.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT)?;
            }
            // Every second part gets a size that differs by less than anyone could measure.
            for part in seams.chunks(2) {
                let (from, to) = (part[0], part.get(1).copied().unwrap_or(s.len()));
                raw.SetFontSize(f.size + SPECK, DWRITE_TEXT_RANGE { startPosition: from as u32, length: (to - from) as u32 })?;
            }
            let mut m = DWRITE_TEXT_METRICS::default();
            raw.GetMetrics(&mut m)?;
            // SAFETY: `Draw` calls back before it returns and keeps nothing, so `to` outlives its use.
            let to = Collector { vtable: &COLLECTOR, g: self, runs: RefCell::new(vec![]) };
            raw.Draw(None, &*to.renderer(), 0.0, 0.0)?;
            Ok(Text { layout: editable.then_some(raw), runs: to.runs.into_inner(), w: m.widthIncludingTrailingWhitespace.min(max).ceil(), h: m.height.ceil() })
        }
    }

    /// Forgets texts that the last two frames did not use, and glyphs when there are many.
    pub fn end_frame(&self) {
        let now = self.frame.get();
        self.texts.borrow_mut().retain(|_, (_, used)| now.wrapping_sub(*used) < 2);
        self.frame.set(now.wrapping_add(1));
        if self.bytes.get() > ENOUGH {
            self.drop_glyphs();
        }
    }
    fn drop_glyphs(&self) {
        let mut left = 0;
        self.glyphs.borrow_mut().retain(|_, m| {
            let used = Rc::strong_count(m) > 1;
            left += if used { m.bytes() } else { 0 };
            used
        });
        // Everything may be in use; then there is no point in looking again after every frame.
        self.bytes.set(left.min(ENOUGH));
    }
    /// For as long as the window is not visible.
    pub fn forget(&self) {
        self.texts.borrow_mut().clear();
        self.drop_glyphs();
    }

    fn face(&self, raw: &IDWriteFontFace) -> usize {
        let mut faces = self.faces.borrow_mut();
        // The table holds a reference, so an address cannot come to mean another font.
        faces.iter().position(|f| f.raw.as_raw() == raw.as_raw()).unwrap_or_else(|| {
            let color = raw.cast::<IDWriteFontFace2>().is_ok_and(|f| unsafe { f.IsColorFont() }.as_bool());
            faces.push(Face { raw: raw.clone(), color });
            faces.len() - 1
        })
    }

    /// `tint` matters only for emoji, some layers of which take the colour of the text.
    fn glyph(&self, face: usize, glyph: u16, size: f32, phase: u8, phases: u8, tint: u32) -> Rc<Mask> {
        let faces = self.faces.borrow();
        let f = &faces[face];
        let key = (face as u16, glyph, size.to_bits(), phase, if f.color { tint } else { 0 });
        if let Some(m) = self.glyphs.borrow().get(&key) {
            return m.clone();
        }
        let x = phase as f32 / phases as f32;
        let m = if f.color { self.layers(&f.raw, glyph, size, x, tint) } else { None };
        let m = Rc::new(m.or_else(|| self.coverage(&f.raw, &[glyph], &[0.0], &[], size, x, 0.0)).unwrap_or(Mask { at: (0, 0), w: 0, h: 0, data: Pixels::Alpha(Box::new([])) }));
        self.bytes.set(self.bytes.get() + m.bytes());
        self.glyphs.borrow_mut().insert(key, m.clone());
        m
    }

    fn coverage(&self, face: &IDWriteFontFace, glyphs: &[u16], advances: &[f32], offsets: &[DWRITE_GLYPH_OFFSET], size: f32, x: f32, y: f32) -> Option<Mask> {
        let run = DWRITE_GLYPH_RUN {
            fontFace: ManuallyDrop::new(Some(face.clone())),
            fontEmSize: size,
            glyphCount: glyphs.len() as u32,
            glyphIndices: glyphs.as_ptr(),
            glyphAdvances: advances.as_ptr(),
            glyphOffsets: if offsets.is_empty() { std::ptr::null() } else { offsets.as_ptr() },
            ..Default::default()
        };
        // The default mode snaps small CJK glyphs to the grid and can lose whole strokes.
        let read = |smooth: DWRITE_TEXT_ANTIALIAS_MODE, kind: DWRITE_TEXTURE_TYPE, per: usize| unsafe {
            let a = self.dw.CreateGlyphRunAnalysis(&run, None, DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, DWRITE_MEASURING_MODE_NATURAL, DWRITE_GRID_FIT_MODE_DEFAULT, smooth, x, y).ok()?;
            let r: RECT = a.GetAlphaTextureBounds(kind).ok()?;
            let (w, h, n) = room(r.left, r.top, r.right, r.bottom)?;
            let mut b = vec![0u8; n * per];
            a.CreateAlphaTexture(kind, &r, &mut b).ok()?;
            Some((r, w, h, b))
        };
        let m = match read(DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE, DWRITE_TEXTURE_ALIASED_1x1, 1) {
            Some((r, w, h, b)) => Some(Mask { at: (r.left, r.top), w, h, data: Pixels::Alpha(b.into()) }),
            // Blank, or something insists on coloured edges; those carry the same information.
            None => read(DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE, DWRITE_TEXTURE_CLEARTYPE_3x1, 3)
                .map(|(r, w, h, b)| Mask { at: (r.left, r.top), w, h, data: Pixels::Alpha(b.as_chunks::<3>().0.iter().map(|p| ((p[0] as u32 + p[1] as u32 + p[2] as u32) / 3) as u8).collect()) }),
        };
        drop(ManuallyDrop::into_inner(run.fontFace));
        m
    }

    /// Emoji: flat layers, each with its own colour.
    fn layers(&self, face: &IDWriteFontFace, glyph: u16, size: f32, x: f32, tint: u32) -> Option<Mask> {
        let (glyphs, advances) = ([glyph], [0f32]);
        let run = DWRITE_GLYPH_RUN { fontFace: ManuallyDrop::new(Some(face.clone())), fontEmSize: size, glyphCount: 1, glyphIndices: glyphs.as_ptr(), glyphAdvances: advances.as_ptr(), ..Default::default() };
        let layers = unsafe { self.dw.TranslateColorGlyphRun(x, 0.0, &run, None, DWRITE_MEASURING_MODE_NATURAL, None, 0) };
        drop(ManuallyDrop::into_inner(run.fontFace));
        let layers = layers.ok()?;
        let mut parts = vec![];
        unsafe {
            // SAFETY: a run and its arrays stay valid until the next `MoveNext`, and each array has
            // `glyphCount` entries or is null. `coverage` copies what it needs.
            while layers.MoveNext().is_ok_and(|b| b.as_bool()) {
                let l = layers.GetCurrentRun().ok()?.as_ref()?;
                let r = &l.glyphRun;
                let n = r.glyphCount as usize;
                let Some(f) = r.fontFace.as_ref() else { continue };
                if n == 0 || r.glyphIndices.is_null() {
                    continue;
                }
                let zeros = vec![0f32; n];
                let advances = if r.glyphAdvances.is_null() { &zeros[..] } else { std::slice::from_raw_parts(r.glyphAdvances, n) };
                let offsets = if r.glyphOffsets.is_null() { &[][..] } else { std::slice::from_raw_parts(r.glyphOffsets, n) };
                let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
                let color = if l.paletteIndex == 0xFFFF { tint | 0xFF00_0000 } else { byte(l.runColor.a) << 24 | byte(l.runColor.r) << 16 | byte(l.runColor.g) << 8 | byte(l.runColor.b) };
                if let Some(m) = self.coverage(f, std::slice::from_raw_parts(r.glyphIndices, n), advances, offsets, r.fontEmSize, l.baselineOriginX, l.baselineOriginY) {
                    parts.push((m, color));
                }
            }
        }
        let x0 = parts.iter().map(|(m, _)| m.at.0).min()?;
        let y0 = parts.iter().map(|(m, _)| m.at.1).min()?;
        let (x1, y1) = (parts.iter().map(|(m, _)| m.at.0.saturating_add(m.w)).max()?, parts.iter().map(|(m, _)| m.at.1.saturating_add(m.h)).max()?);
        let (w, h, n) = room(x0, y0, x1, y1)?;
        let mut px = vec![0u32; n];
        for (m, color) in &parts {
            let Pixels::Alpha(a) = &m.data else { continue };
            for (i, k) in a.iter().enumerate() {
                let (u, v) = (i as i32 % m.w + m.at.0 - x0, i as i32 / m.w + m.at.1 - y0);
                let d = &mut px[(v * w + u) as usize];
                *d = over(*d, premultiply(color & 0xFF_FFFF | ((color >> 24) * *k as u32 / 255) << 24));
            }
        }
        Some(Mask { at: (x0, y0), w, h, data: Pixels::Color(px.into()) })
    }
}

/// Width, height and number of pixels of a glyph. `None` if it is blank or larger than anything that
/// is drawn here: the numbers come out of font files.
fn room(left: i32, top: i32, right: i32, bottom: i32) -> Option<(i32, i32, usize)> {
    let (w, h) = (right.checked_sub(left)?, bottom.checked_sub(top)?);
    ((1..=4096).contains(&w) && (1..=4096).contains(&h)).then(|| (w, h, w as usize * h as usize))
}

/// DirectWrite works on stretches of text in one script and one format, and for some scripts the time
/// it needs grows with the square of their length: a page of Chinese without a break took a second.
/// So a long text is taken apart into parts of about this length.
const PART: usize = 100;
const SPECK: f32 = 1.0 / 65536.0;
/// Where the parts of a long text begin, without the first one: only between characters that have
/// nothing to do with each other, so that no letters lose their connection.
fn seams(s: &[u16]) -> Vec<usize> {
    let mut cuts = vec![];
    if s.len() < 2 * PART {
        return cuts;
    }
    let ends = |c: u16| matches!(c, 0x20 | 0x0A | 0x3000..=0x9FFF | 0xAC00..=0xD7A3 | 0xFF00..=0xFFEF);
    // Marks that belong to the character before them, and second halves.
    let clings = |c: u16| matches!(c, 0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05C7 | 0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x0900..=0x0DFF | 0x0E31..=0x0E3A | 0x0E47..=0x0E4E | 0x1100..=0x11FF | 0x200B..=0x200F | 0x20D0..=0x20FF | 0x302A..=0x302F | 0x3099..=0x309C | 0xD800..=0xDFFF | 0xFE00..=0xFE0F | 0xFF9E..=0xFF9F);
    let mut last = 0;
    for i in PART..s.len() {
        if i - last >= PART && ends(s[i - 1]) && !clings(s[i]) {
            cuts.push(i);
            last = i;
        }
    }
    cuts
}

/// Whether a text is written from right to left: its first letter decides.
fn leftwards(s: &[u16]) -> bool {
    let arabic = |c: u16| matches!(c, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC);
    s.iter().find(|c| arabic(**c) || matches!(**c, 0x41..=0x5A | 0x61..=0x7A | 0xC0..=0x58F | 0x0900..=0xD7FF)).is_some_and(|c| arabic(*c))
}

impl Text {
    /// What the ink can cover at most, in DIPs.
    pub fn reach(&self) -> Rect {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for r in &self.runs {
            for (_, x, _) in [r.glyphs.first(), r.glyphs.last()].into_iter().flatten() {
                (x0, x1) = (x0.min(x - r.size * 0.6), x1.max(x + r.size * 2.2));
            }
            (y0, y1) = (y0.min(r.y - r.size * 1.5), y1.max(r.y + r.size * 0.8));
        }
        if x0 > x1 { Rect::default() } else { rect(x0, y0, x1 - x0, y1 - y0) }
    }
    /// Hands out the masks of all lines between two heights, in pixels from the corner of the text.
    /// `seen` is the part that is on screen at all; what lies outside gives its masks back. `tint`
    /// is the colour of the text. The second argument of `draw` tells emoji apart.
    pub fn visit(&self, g: &Gfx, scale: f32, tint: u32, seen: (i32, i32), now: (i32, i32), mut draw: impl FnMut(&Placed, bool)) {
        // Finer steps than this cannot be seen.
        let phases: u8 = if scale < 1.5 { 4 } else { 2 };
        for r in &self.runs {
            let y = (r.y * scale).round();
            let (top, bottom) = ((y - r.size * 1.5 * scale) as i32, (y + r.size * 0.8 * scale) as i32);
            if bottom < seen.0 || top > seen.1 {
                r.placed.take();
                continue;
            }
            if bottom < now.0 || top > now.1 {
                continue;
            }
            let color = g.faces.borrow()[r.face].color;
            let mut p = r.placed.borrow_mut();
            if p.0 != scale || color {
                let place = |(glyph, x, up): &(u16, f32, f32)| {
                    let at = (x * scale * phases as f32).round() as i32;
                    let m = g.glyph(r.face, *glyph, r.size * scale, at.rem_euclid(phases as i32) as u8, phases, tint);
                    (m.w > 0).then(|| (m, at.div_euclid(phases as i32), y as i32 - (up * scale).round() as i32))
                };
                *p = (scale, r.glyphs.iter().filter_map(place).collect());
            }
            for m in &p.1 {
                draw(m, color);
            }
        }
    }

    /// Text position (UTF-16) under a point relative to the layout's origin.
    pub fn index_at(&self, x: f32, y: f32) -> usize {
        let (mut trail, mut inside, mut m) = (Default::default(), Default::default(), DWRITE_HIT_TEST_METRICS::default());
        if let Some(l) = &self.layout {
            let _ = unsafe { l.HitTestPoint(x, y, &mut trail, &mut inside, &mut m) };
        }
        m.textPosition as usize + if trail.as_bool() { m.length as usize } else { 0 }
    }
    /// Caret rectangle before a text position.
    pub fn caret(&self, i: usize) -> Rect {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        if let Some(l) = &self.layout {
            let _ = unsafe { l.HitTestTextPosition(i as u32, false, &mut x, &mut y, &mut m) };
        }
        rect(x, y, 0.0, m.height)
    }
    pub fn ranges(&self, from: usize, to: usize) -> Vec<Rect> {
        let Some(l) = &self.layout else { return vec![] };
        let (from, len) = (from.min(to) as u32, from.abs_diff(to) as u32);
        let mut n = 0;
        let mut v = vec![DWRITE_HIT_TEST_METRICS::default(); 16];
        unsafe {
            if l.HitTestTextRange(from, len, 0.0, 0.0, Some(&mut v), &mut n).is_err() {
                v.resize(n as usize, Default::default());
                if l.HitTestTextRange(from, len, 0.0, 0.0, Some(&mut v), &mut n).is_err() {
                    return vec![];
                }
            }
        }
        v.truncate(n as usize);
        v.iter().map(|m| rect(m.left, m.top, m.width, m.height)).collect()
    }
    /// Neighbouring caret stop; never splits emoji or combining sequences.
    pub fn step(&self, i: usize, forward: bool) -> usize {
        let Some(l) = &self.layout else { return i };
        let mut n = 0;
        unsafe {
            let _ = l.GetClusterMetrics(None, &mut n);
            let mut v = vec![DWRITE_CLUSTER_METRICS::default(); n as usize];
            if l.GetClusterMetrics(Some(&mut v), &mut n).is_err() {
                return i;
            }
            let mut at = 0;
            for c in v {
                let next = at + c.length as usize;
                if forward && next > i || !forward && next >= i {
                    return if forward { next } else { at };
                }
                at = next;
            }
            at
        }
    }
}

/// Receives the glyphs of a layout. Lives on the stack for the duration of one call, so its
/// reference count means nothing.
#[repr(C)]
struct Collector<'a> {
    vtable: &'static Methods,
    g: &'a Gfx,
    runs: RefCell<Vec<Run>>,
}
type This = *mut c_void;
/// `IDWriteTextRenderer` with everything it inherits, in the order of its declaration.
#[repr(C)]
struct Methods {
    query: unsafe extern "system" fn(This, *const GUID, *mut *mut c_void) -> HRESULT,
    add: unsafe extern "system" fn(This) -> u32,
    release: unsafe extern "system" fn(This) -> u32,
    snapping_disabled: unsafe extern "system" fn(This, *const c_void, *mut BOOL) -> HRESULT,
    transform: unsafe extern "system" fn(This, *const c_void, *mut DWRITE_MATRIX) -> HRESULT,
    per_dip: unsafe extern "system" fn(This, *const c_void, *mut f32) -> HRESULT,
    glyphs: unsafe extern "system" fn(This, *const c_void, f32, f32, DWRITE_MEASURING_MODE, *const DWRITE_GLYPH_RUN, *const c_void, *const c_void) -> HRESULT,
    underline: unsafe extern "system" fn(This, *const c_void, f32, f32, *const c_void, *const c_void) -> HRESULT,
    strike: unsafe extern "system" fn(This, *const c_void, f32, f32, *const c_void, *const c_void) -> HRESULT,
    object: unsafe extern "system" fn(This, *const c_void, f32, f32, *mut c_void, BOOL, BOOL, *const c_void) -> HRESULT,
}
static COLLECTOR: Methods = Methods { query, add: count, release: count, snapping_disabled, transform, per_dip, glyphs, underline: nothing, strike: nothing, object };

impl Collector<'_> {
    /// Must not outlive the collector.
    fn renderer(&self) -> ManuallyDrop<IDWriteTextRenderer> {
        ManuallyDrop::new(unsafe { IDWriteTextRenderer::from_raw(self as *const Collector as This) })
    }
}
unsafe extern "system" fn query(this: This, id: *const GUID, out: *mut *mut c_void) -> HRESULT {
    // SAFETY: `query` and the functions below are called by DirectWrite, or by a program that sits
    // between it and us, with a pointer to the `Collector` that `renderer` gave it.
    unsafe {
        if id.is_null() || out.is_null() {
            return E_POINTER;
        }
        let known = [IUnknown::IID, IDWritePixelSnapping::IID, IDWriteTextRenderer::IID].contains(&*id);
        *out = if known { this } else { std::ptr::null_mut() };
        if known { S_OK } else { E_NOINTERFACE }
    }
}
unsafe extern "system" fn count(_: This) -> u32 {
    1
}
/// Positions are rounded when the glyphs are drawn, because only then the scale is known.
unsafe extern "system" fn snapping_disabled(_: This, _: *const c_void, out: *mut BOOL) -> HRESULT {
    unsafe { *out = BOOL(1) };
    S_OK
}
unsafe extern "system" fn transform(_: This, _: *const c_void, out: *mut DWRITE_MATRIX) -> HRESULT {
    unsafe { *out = DWRITE_MATRIX { m11: 1.0, m22: 1.0, ..Default::default() } };
    S_OK
}
unsafe extern "system" fn per_dip(_: This, _: *const c_void, out: *mut f32) -> HRESULT {
    unsafe { *out = 1.0 };
    S_OK
}
unsafe extern "system" fn nothing(_: This, _: *const c_void, _: f32, _: f32, _: *const c_void, _: *const c_void) -> HRESULT {
    S_OK
}
unsafe extern "system" fn object(this: This, _: *const c_void, x: f32, y: f32, o: *mut c_void, sideways: BOOL, rtl: BOOL, _: *const c_void) -> HRESULT {
    unsafe {
        // The dots at the end of a line that is too long.
        let Some(o) = IDWriteInlineObject::from_raw_borrowed(&o) else { return S_OK };
        let to = &*(this as *const Collector);
        o.Draw(None, &*to.renderer(), x, y, sideways.as_bool(), rtl.as_bool(), None::<&IUnknown>).map_or_else(|e| e.code(), |_| S_OK)
    }
}
unsafe extern "system" fn glyphs(this: This, _: *const c_void, x: f32, y: f32, _: DWRITE_MEASURING_MODE, run: *const DWRITE_GLYPH_RUN, _: *const c_void, _: *const c_void) -> HRESULT {
    unsafe {
        let (Some(to), Some(r)) = ((this as *const Collector).as_ref(), run.as_ref()) else { return E_POINTER };
        let (Some(face), n) = (r.fontFace.as_ref(), r.glyphCount as usize) else { return S_OK };
        if n == 0 || r.glyphIndices.is_null() {
            return S_OK;
        }
        // SAFETY: each array has `glyphCount` entries, and the optional ones are null when missing.
        let ids = std::slice::from_raw_parts(r.glyphIndices, n);
        let advances = (!r.glyphAdvances.is_null()).then(|| std::slice::from_raw_parts(r.glyphAdvances, n));
        let offsets = (!r.glyphOffsets.is_null()).then(|| std::slice::from_raw_parts(r.glyphOffsets, n));
        let rtl = r.bidiLevel & 1 == 1;
        let mut pen = x;
        let mut list = Vec::with_capacity(n);
        for i in 0..n {
            let step = advances.map_or(0.0, |a| a[i]);
            let (along, up) = offsets.map_or((0.0, 0.0), |o| (o[i].advanceOffset, o[i].ascenderOffset));
            // Arabic and Hebrew run to the left, from the right edge.
            if rtl {
                pen -= step;
                list.push((ids[i], pen - along, up));
            } else {
                list.push((ids[i], pen + along, up));
                pen += step;
            }
        }
        if rtl {
            list.reverse();
        }
        // Without the speck, so that the same glyph is not drawn and kept twice.
        let size = (r.fontEmSize * 1024.0).round() / 1024.0;
        to.runs.borrow_mut().push(Run { face: to.g.face(face), size, y, glyphs: list, placed: RefCell::new((0.0, vec![])) });
        S_OK
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a selection, a service or a damaged font can contain must not end the program.
    #[test]
    fn strange_texts() {
        let g = Gfx::new().unwrap();
        let lone = [0xD83D, 0x41, 0xDE00, 0, 0xFFFF, 0x202E, 0x5D0];
        let long: Vec<u16> = "word 字 😀 ".encode_utf16().cycle().take(20_000).collect();
        let marks: Vec<u16> = std::iter::once(0x61).chain(std::iter::repeat_n(0x0301, 3000)).collect();
        for s in [&[][..], &lone, &long, &marks] {
            for (size, max) in [(14.0, 300.0), (0.5, 0.0), (300.0, -5.0), (14.0, f32::MAX)] {
                let f = Font { wrap: true, ..Font::new(size) };
                let t = g.text16(s, f, max);
                t.visit(&g, 1.75, 0xFFFF_FFFF, (0, 600), (0, 600), |m, _| assert!(m.0.w > 0));
                let n = s.len();
                for (a, b) in [(0, n), (n, 0), (n, n + 5), (n + 9, n + 1)] {
                    assert!(t.ranges(a, b).len() <= n + 16);
                }
                assert!(t.index_at(1e9, 1e9) <= n && t.index_at(-1e9, -1e9) <= n);
                assert!(t.step(0, true) <= n && t.step(n + 7, false) <= n);
                t.caret(n + 3);
            }
        }
    }

    /// Taking a text apart makes it faster to lay out, and nothing else.
    #[test]
    fn seams_are_invisible() {
        let g = Gfx::new().unwrap();
        let texts = [
            "这是一段很长的中文，里面有标点（和括号）、English words 以及数字 2026。",
            "これは長い文章です。がぎぐ か\u{3099}き\u{309A} パソコン・ファイル。",
            "안녕하세요 긴 문장의 조판 속도를 재는 글입니다. ",
            "The office fjord — affluent waffles, e\u{301}te\u{301} naïve “quotes” ",
            "العربية نص طويل لقياس سرعة التنضيد وَمُشَكَّل 123 abc ",
            "👩‍👩‍👧‍👦 家庭 🇨🇳 👍🏽 1️⃣ 葛󠄀 emoji ",
            "ภาษาไทยไม่มีช่องว่างระหว่างคำ หนึ่งสองสาม हिन्दी में क्षत्रिय ",
        ];
        for text in texts {
            let s: Vec<u16> = text.encode_utf16().cycle().take(1500).collect();
            let cuts = seams(&s);
            assert!(cuts.len() > 3 && cuts.windows(2).all(|c| c[1] - c[0] >= PART), "{text}: {cuts:?}");
            for wrap in [true, false] {
                let f = Font { wrap, ..Font::new(15.0).airy() };
                let glyphs = |cuts: &[usize]| {
                    let t = g.shape(&s, f, 333.0, true, cuts).unwrap();
                    let mut all: Vec<_> = t.runs.iter().flat_map(|r| r.glyphs.iter().map(|(n, x, up)| (r.y, *x, *n, *up, r.size))).collect();
                    all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
                    (all, t.w, t.h, t.caret(777), t.index_at(100.0, 200.0))
                };
                let (a, b) = (glyphs(&[]), glyphs(&cuts));
                assert_eq!((a.0.len(), a.1, a.2, a.4), (b.0.len(), b.1, b.2, b.4), "{text}");
                assert!((a.3.x - b.3.x).abs() < 0.05 && (a.3.y - b.3.y).abs() < 0.05, "{text}: {:?} {:?}", (a.3.x, a.3.y), (b.3.x, b.3.y));
                for (p, q) in a.0.iter().zip(&b.0) {
                    assert!((p.0, p.2, p.4) == (q.0, q.2, q.4) && (p.1 - q.1).abs() < 0.05 && (p.3 - q.3).abs() < 0.01, "{text}: {p:?} {q:?}");
                }
            }
        }
    }

    #[test]
    fn sizes_from_a_damaged_font() {
        assert_eq!(room(-2, 3, 8, 7), Some((10, 4, 40)));
        assert_eq!(room(0, 0, 4096, 4096), Some((4096, 4096, 1 << 24)));
        for (l, t, r, b) in [(0, 0, 0, 5), (5, 0, 1, 5), (0, 0, 4097, 5), (i32::MIN, 0, i32::MAX, 5), (0, i32::MIN, 5, 0)] {
            assert_eq!(room(l, t, r, b), None);
        }
    }
}
