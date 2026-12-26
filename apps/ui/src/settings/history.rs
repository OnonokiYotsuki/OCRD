//! What was translated before.
use super::*;
use ocrd_store::History;
use ocrd_win::clipboard::SystemClipboard;

const HISTORY_ROW: f32 = 64.0;

/// "14:32" today, "12-25 14:32" this year, otherwise the date.
pub(super) fn when(ms: i64) -> String {
    let [y, mo, d, h, mi] = process::local_time(ms);
    let now = process::local_time(ocrd_core::text::now_ms());
    if now[..3] == [y, mo, d] { format!("{h:02}:{mi:02}") } else if now[0] == y { format!("{mo:02}-{d:02} {h:02}:{mi:02}") } else { format!("{y}-{mo:02}-{d:02}") }
}

impl Settings {
    fn database(&self) -> Option<History> {
        let path = paths::home().join("history.db");
        path.exists().then(|| History::open(&path).ok()).flatten()
    }

    fn load(&mut self, more: bool) {
        if !more {
            self.history.clear();
        }
        let page = self.database().and_then(|h| h.list(self.history_query.trim(), self.history.last(), 100).ok()).unwrap_or_default();
        self.history_end = page.len() < 100;
        self.history.extend(page);
        self.history_loaded = Some(self.history_query.clone());
    }

    pub(super) fn history(&mut self, ui: &mut Ui, x: f32, w: f32, top: f32) {
        let clear = if self.sure(id(350, 1)) { t("Really delete all?") } else { t("Delete all") };
        let bw = ui.button_width(clear);
        let mut q = std::mem::take(&mut self.history_query);
        ui.field(id(350, 0), rect(x, top, w - bw - 8.0, 34.0), &mut q, &Options { hint: t("Search the history"), ..edit::field(BODY, ui.t.text) });
        self.history_query = q;
        if ui.button(id(350, 1), rect(x + w - bw, top, bw, 34.0), clear, false) && !self.history.is_empty() && self.confirmed(id(350, 1)) {
            if let Some(h) = self.database() {
                self.message = h.clear().err().unwrap_or_default();
            }
            self.history_loaded = None;
        }
        if self.history_loaded.as_ref() != Some(&self.history_query) {
            if self.history_loaded.is_some() {
                ui.scroll_reset(id(351, 0));
            }
            self.load(false);
        }
        let view = rect(NAV, top + 46.0, ui.size.0 - NAV, ui.size.1 - top - 46.0);
        if self.history.is_empty() {
            let s = if self.history_query.trim().is_empty() { t("Translations will appear here.") } else { t("Nothing found.") };
            ui.label_center(s, rect(view.x, view.y + 40.0, view.w, 40.0), BODY, ui.t.soft);
            return;
        }
        let off = ui.scroll_begin(id(351, 0), view);
        ui.c.firm(|| ui.c.fill(rect(x, view.y - off, w, self.history.len() as f32 * HISTORY_ROW), 10.0, ui.t.card));
        let first = (off / HISTORY_ROW) as usize;
        let last = ((off + view.h) / HISTORY_ROW) as usize + 1;
        let mut delete = None;
        for (i, rec) in self.history.iter().enumerate().take(last).skip(first) {
            let r = rect(x, view.y + i as f32 * HISTORY_ROW - off, w, HISTORY_ROW);
            let hover = ui.hovering(r);
            if i > 0 {
                ui.c.firm(|| ui.c.fill(rect(r.x + 16.0, r.y, r.w - 32.0, 1.0), 0.0, ui.t.line));
            }
            let warm = ui.ease(id(354, rec.id as usize), 1, if hover { 1.0 } else { 0.0 }, 110.0);
            ui.c.fill(rect(r.x + 5.0, r.y + 5.0, r.w - 10.0, r.h - 9.0), ROUND, alpha(ui.t.hover, warm));
            let line = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect::<String>();
            let side = 128.0;
            ui.label(&line(&rec.text), r.x + 16.0, r.y + 11.0, r.w - side - 30.0, BODY, ui.t.text);
            ui.label(&line(&rec.result), r.x + 16.0, r.y + 34.0, r.w - side - 32.0, Font::new(13.0), ui.t.soft);
            if hover {
                let copy = id(352, rec.id as usize);
                if ui.icon_button(copy, rect(r.right() - 80.0, r.y + 17.0, 30.0, 30.0), "\u{E8C8}", t("Copy")) {
                    SystemClipboard.set_text(&rec.result);
                }
                if ui.icon_button(id(353, rec.id as usize), rect(r.right() - 46.0, r.y + 17.0, 30.0, 30.0), "\u{E74D}", t("Delete")) {
                    delete = Some(i);
                }
            } else {
                for (s, y) in [(rec.service.as_str(), 13.0), (when(rec.at).as_str(), 35.0)] {
                    let t = ui.g.text(s, SMALL, side);
                    ui.c.text(&t, r.right() - 16.0 - t.w, r.y + y, ui.t.faint);
                }
            }
            if ui.press(id(354, rec.id as usize), r).clicked {
                let _ = process::launch(&Command::Text { text: rec.text.clone() });
            }
        }
        ui.scroll_end(id(351, 0), view, self.history.len() as f32 * HISTORY_ROW + 20.0);
        if let Some(i) = delete {
            let gone = self.history.remove(i);
            if let Some(h) = self.database() {
                self.message = h.delete(gone.id).err().unwrap_or_default();
            }
            ui.m.again = true;
        }
        if !self.history_end && last + 20 > self.history.len() {
            self.load(true);
            ui.m.again = true;
        }
    }
}
