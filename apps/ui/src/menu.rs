//! Drop-down list with type-to-filter, shown in a window of its own so it can extend beyond
//! the small popup that opens it.
use crate::edit;
use crate::gfx::*;
use crate::ui::*;
use crate::win::*;
use std::cell::Cell;
use std::rc::Rc;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

pub struct Request {
    /// Returned with the choice so the view knows which menu it came from.
    pub tag: u32,
    /// Widget the menu belongs to, in DIPs relative to the window.
    pub anchor: Rect,
    pub items: Vec<String>,
    pub selected: usize,
    pub width: f32,
}

const ROW: f32 = 34.0;
const SEARCH: f32 = 40.0;

struct List {
    req: Request,
    theme: Looks,
    query: String,
    at: usize,
    picked: Rc<Cell<Option<usize>>>,
    settled: bool,
}

impl List {
    fn searchable(&self) -> bool {
        self.req.items.len() > 9
    }
}

impl View for List {
    fn draw(&mut self, ui: &mut Ui) {
        let (w, h) = ui.size;
        let come = ui.since(id(203, 0), 0, 130.0, true);
        ui.c.fade(come);
        let mut top = 4.0;
        let mut enter = ui.i.take_key(VK_RETURN, false);
        if self.searchable() {
            let o = edit::Options { hint: ocrd_core::i18n::t("Search"), ..edit::field(BODY, ui.t.text) };
            ui.m.focus = id(200, 0);
            ui.icon("\u{E721}", rect(8.0, 4.0, 24.0, SEARCH - 8.0), 13.0, ui.t.soft);
            let out = ui.edit(id(200, 0), rect(36.0, 10.0, w - 48.0, 20.0), &mut self.query, &o);
            enter |= out.submitted;
            if out.changed {
                self.at = 0;
                ui.scroll_reset(id(201, 0));
            }
            ui.c.fill(rect(0.0, SEARCH - 1.0, w, 1.0), 0.0, ui.t.line);
            top = SEARCH + 3.0;
        }
        let q = self.query.trim().to_lowercase();
        let shown: Vec<usize> = (0..self.req.items.len()).filter(|i| q.is_empty() || self.req.items[*i].to_lowercase().contains(&q)).collect();
        let n = shown.len();
        let mut moved = false;
        if n > 0 {
            for (key, d) in [(VK_DOWN, 1), (VK_UP, n - 1)] {
                while ui.i.take_key(key, false) {
                    self.at = (self.at + d) % n;
                    moved = true;
                }
            }
        }
        let view = rect(0.0, top, w, h - top - 4.0);
        if !self.settled || moved {
            self.settled = true;
            let y = self.at as f32 * ROW;
            ui.scroll_to(id(201, 0), y - if moved { 0.0 } else { ROW * 2.0 }, y + ROW, view.h);
        }
        let off = ui.scroll_begin(id(201, 0), view);
        for (row, &i) in shown.iter().enumerate() {
            let r = rect(4.0, top + row as f32 * ROW - off - ((1.0 - come) * 8.0).round(), w - 8.0, ROW - 2.0);
            if r.bottom() < top || r.y > h {
                continue;
            }
            let p = ui.press(id(202, i), r);
            if p.hover || row == self.at {
                ui.c.fill(r, 6.0, ui.t.hover);
            }
            if i == self.req.selected {
                ui.c.fill(r, 6.0, ui.t.marker);
            }
            ui.label_mid(&self.req.items[i], rect(r.x + 12.0, r.y, r.w - 20.0, r.h), BODY, ui.t.text);
            if p.clicked || enter && row == self.at {
                self.picked.set(Some(i));
                ui.m.ops.push(Op::Close);
            }
        }
        ui.scroll_end(id(201, 0), view, n as f32 * ROW);
    }
    fn event(&mut self, e: Event, m: &mut Memory, _: HWND) -> bool {
        if matches!(e, Event::Escape | Event::Activated(false)) {
            m.ops.push(Op::Close);
        }
        false
    }
    fn theme(&self) -> Looks {
        self.theme.clone()
    }
}

/// Blocks in a nested message loop until something is chosen or the menu is dismissed.
pub fn show(g: &Rc<Gfx>, owner: HWND, scale: f32, theme: Looks, req: Request) -> Option<usize> {
    let picked = Rc::new(Cell::new(None));
    let mut p = POINT { x: (req.anchor.x * scale) as i32, y: ((req.anchor.bottom() + 3.0) * scale) as i32 };
    unsafe {
        let _ = ClientToScreen(owner, &mut p);
    }
    let work = work_area(p);
    let extra = if req.items.len() > 9 { SEARCH + 7.0 } else { 8.0 };
    let want = (((req.items.len() as f32 * ROW).min(ROW * 11.0) + extra) * scale) as i32;
    let below = work.bottom - p.y - 4;
    let above = p.y - ((req.anchor.h + 6.0) * scale) as i32 - work.top - 4;
    let h = want.min(below.max(above));
    if h > below {
        p.y -= h + ((req.anchor.h + 6.0) * scale) as i32;
    }
    let w = (req.width * scale) as i32;
    p.x = p.x.min(work.right - w - 4).max(work.left + 4);
    let list = List { at: if req.selected < req.items.len() { req.selected } else { 0 }, req, theme, query: String::new(), picked: picked.clone(), settled: false };
    let g = g.clone();
    let host = Host::open(move || Some(g), &Spec { class: "OcrdMenu", title: "", kind: Kind::Menu, at: (p.x, p.y), size: (w, h), scale, owner: Some(owner), minimum: (0.0, 0.0) }, Box::new(list))?;
    host.show(true);
    host.run();
    drop(host);
    unsafe {
        let _ = SetFocus(Some(owner));
    }
    picked.get()
}
