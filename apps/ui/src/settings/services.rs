//! The lists of services: their order, what each one is missing, and adding new ones.
use super::*;
use super::options::megabytes;
use crate::models;
use ocrd_core::lang;
use ocrd_win::secrets;

/// What a service needs besides ocrd.
#[derive(Clone, Default)]
pub(super) struct Seen {
    /// Bytes of its models that are here, and all.
    pub(super) models: (u64, u64),
    /// Names of the program it starts, and where that is.
    pub(super) program: String,
    pub(super) found: Option<String>,
}

impl Settings {
    pub(super) fn services(&mut self, ui: &mut Ui, f: &mut Flow, role: Role) {
        f.group(ui, match role {
            Role::Translate => t("Services, in the order of the popup"),
            Role::Recognize => t("Engines; the first one is used"),
            Role::Collect => t("Where the star in the popup saves words"),
        });
        let mut list = std::mem::take(self.list(role));
        let before = list.clone();
        let first = list.iter().position(|s| s.enabled && self.registry.get(&s.provider).cloned().is_some_and(|p| { let (have, all) = self.look(s, &p).models; have == all }));
        let mut top = None;
        let mut remove = None;
        let mut shift = None;
        for (i, s) in list.iter_mut().enumerate() {
            let Some(p) = self.registry.get(&s.provider).cloned() else {
                if self.action(ui, f, key_of(329, &s.id), &s.provider, t("The plugin for this service is missing"), t("Remove")) {
                    remove = Some(i);
                }
                continue;
            };
            let kind = localized(&p.name, i18n::current());
            let title = if s.name.is_empty() { kind.clone() } else { s.name.clone() };
            if !self.wanted(&[&title, &kind, &p.id, f.section]) {
                continue;
            }
            f.open(ui);
            let at = f.y;
            top.get_or_insert(at);
            let (removed, dragged) = self.service(ui, f, s, &p, &title, role, first == Some(i));
            if removed {
                remove = Some(i);
            }
            if dragged {
                let to = ((ui.i.mouse.1 - top.unwrap_or(at)) / HEAD).floor().clamp(0.0, before.len() as f32 - 1.0) as usize;
                if to != i {
                    shift = Some((i, to));
                }
            }
            if self.reveal && self.open.as_deref() == Some(&s.id) {
                // Only once the options have their full height.
                self.reveal = ui.m.animate || ui.m.again;
                ui.scroll_near(PAGE, at - PAGE_TOP, f.y - PAGE_TOP + 20.0, ui.size.1 - PAGE_TOP);
            }
        }
        if let Some(i) = remove {
            let gone = list.remove(i);
            self.tests.remove(&gone.id);
            if let Some(p) = self.registry.get(&gone.provider).filter(|p| !p.spec["download"].is_null()) {
                if let Some((_, stop)) = self.loading.remove(&p.id) {
                    stop.set();
                }
                models::remove(p);
                self.seen.clear();
            }
            ui.m.again = true;
        } else if let Some((from, to)) = shift {
            let s = list.remove(from);
            list.insert(to, s);
            // Everything between the two places moves over by one row.
            let way = if to > from { HEAD } else { -HEAD };
            for s in &list[from.min(to)..=from.max(to)] {
                self.moved.insert(s.id.clone(), way);
            }
            self.moved.insert(list[to].id.clone(), way * -(from.abs_diff(to) as f32));
            ui.m.again = true;
        }
        if list != before {
            self.touch();
        }
        *self.list(role) = list;
        if role == Role::Recognize {
            f.group(ui, t("Language in pictures"));
            let have = if self.reads("ocr_system") { self.languages() } else { vec![] };
            let names: Vec<_> = have.iter().map(|c| lang::name(c, i18n::current())).collect();
            let about = if names.is_empty() { String::new() } else { t("Windows can read here: {}").replace("{}", &names.join("、")) };
            self.language(ui, f, 7, t("Language of the text"), &about, Some(t("Detect language")), |c| &mut c.ocr_language);
        }
        if self.query.is_empty() {
            self.add(ui, f, role);
        }
    }
    fn reads(&self, provider: &str) -> bool {
        self.cfg.recognizers.iter().any(|s| s.enabled && s.provider == provider)
    }

    /// What Windows can read, found out in the background when it is first needed.
    fn languages(&mut self) -> Vec<&'static str> {
        if self.ocr_languages.is_none() {
            self.ocr_languages = Some(vec![]);
            self.post.task(|| Some(Msg::Languages(crate::reader::system_languages())));
        }
        self.ocr_languages.clone().unwrap_or_default()
    }

    /// Everything that can still be added, the most useful first.
    fn add(&mut self, ui: &mut Ui, f: &mut Flow, role: Role) {
        f.group(ui, "");
        f.pending = false;
        if f.count > 0 {
            f.y += 24.0;
        } else if role == Role::Collect {
            f.y += ui.label(t("The star in the popup saves words to the services you add here."), f.x + 4.0, f.y, f.w, BODY.wrap(), ui.t.soft).h + 16.0;
        }
        ui.label(t("Add a service"), f.x + 4.0, f.y + 5.0, 300.0, Font::new(13.0).bold(), ui.t.soft);
        let label = t("Install a plugin…");
        let w = ui.button_width(label);
        if ui.link(id(321, role as usize), rect(f.x + f.w - w, f.y, w, 30.0), label) {
            self.browse(ui, t("Plugins"), "*.potext;*.json;*.zip", |p| Msg::File(p.into()));
        }
        // The guide comes with the program, for people and for the AI they let write a plugin.
        let guide = paths::exe_dir().unwrap_or_default().join("docs");
        if *self.guide.get_or_insert_with(|| guide.join("plugins.md").exists()) {
            let label = t("How to write one");
            let own = ui.button_width(label);
            if ui.link(id(344, role as usize), rect(f.x + f.w - w - own - 4.0, f.y, own, 30.0), label) {
                open_link(&guide.to_string_lossy());
            }
        }
        f.y += 36.0;
        let mut all: Vec<Arc<Provider>> = self.registry.of_kind(role).cloned().collect();
        let keyless = |p: &Provider| p.fields.iter().all(|f| f.optional);
        // A second copy makes sense only for services that can be set up differently.
        let have: Vec<String> = self.list(role).iter().map(|s| s.provider.clone()).collect();
        all.retain(|p| !keyless(p) || !have.contains(&p.id));
        // The interface asked for most, then what works at once, then what needs a program or a key.
        all.sort_by_key(|p| (p.spec["vendors"] != true, p.spec["engine"].is_null(), p.spec["needs"].is_null(), !keyless(p)));
        let mut chosen = None;
        let (mut col, gap) = (0, 8.0);
        let columns = if f.w > 700.0 { 3 } else { 2 };
        for p in &all {
            let featured = p.spec["vendors"] == true;
            let cell = (f.w - gap * (columns - 1) as f32) / columns as f32;
            let r = if featured { rect(f.x, f.y, f.w, 68.0) } else { rect(f.x + col as f32 * (cell + gap), f.y, cell, 56.0) };
            let own = key_of(320, &p.id);
            let hit = ui.control(own, r, 10.0);
            let warm = ui.ease(own, 1, if hit.hover { 1.0 } else { 0.0 }, 120.0);
            ui.c.firm(|| {
                ui.c.fill(r, 10.0, ui.t.card);
                if featured {
                    ui.c.fill(r, 10.0, ui.t.marker);
                }
            });
            ui.c.fill(r, 10.0, alpha(if hit.held { ui.t.press } else { ui.t.hover }, warm));
            let size = if featured { 36.0 } else { 28.0 };
            ui.badge(r.x + 14.0, r.y + (r.h - size) / 2.0, size, &p.glyph, p.color);
            let x = r.x + 26.0 + size;
            let about = if featured {
                localized(&p.note, i18n::current())
            } else if p.plugin.is_some() {
                t("Plugin").into()
            } else if !p.spec["download"].is_null() {
                t("Works offline after a download of {}").replace("{}", &megabytes(models::progress(p).1))
            } else if !p.spec["needs"].is_null() {
                localized(&p.spec["needs"], i18n::current())
            } else if p.command().is_some() {
                t("Plugin").into()
            } else if !p.spec["engine"].is_null() {
                t("Works offline").into()
            } else if keyless(p) {
                t("No key needed").into()
            } else if p.fields.iter().any(|f| f.secret && !f.optional) {
                t("Requires a key").to_string()
            } else {
                t("Needs setting up").to_string()
            };
            let room = r.right() - x - 34.0;
            ui.label(&localized(&p.name, i18n::current()), x, r.y + r.h / 2.0 - 20.0, room, if featured { BODY.bold() } else { BODY }, ui.t.text);
            ui.label(&about, x, r.y + r.h / 2.0 + 1.0, room, SMALL, ui.t.soft);
            ui.icon("\u{E710}", rect(r.right() - 32.0, r.y, 20.0, r.h), 12.0, mix(ui.t.faint, ui.t.accent, if featured { 1.0 } else { warm }));
            if hit.clicked {
                chosen = Some(p.id.clone());
            }
            col = if featured { 0 } else { (col + 1) % columns };
            if col == 0 {
                f.y += r.h + gap;
            }
        }
        if col != 0 {
            f.y += 56.0 + gap;
        }
        if let Some(provider) = chosen {
            let new = Service { id: Config::unique_id(self.list(role), &provider), ..Service::new(&provider, true) };
            (self.open, self.reveal) = (Some(new.id.clone()), true);
            self.list(role).push(new);
            self.touch();
            ui.m.again = true;
        }
    }
    pub(super) fn draft(&mut self, s: &Service, key: &str, default: &str) -> String {
        self.drafts.entry((s.id.clone(), key.into())).or_insert_with(|| s.values.get(key).filter(|v| !v.is_empty()).map_or_else(|| default.to_string(), |v| secrets::reveal(v))).clone()
    }

    /// Name of the first option that has to be filled in and is not.
    fn missing(&self, s: &Service, p: &Provider) -> Option<String> {
        let has = |k: &str| s.values.get(k).is_some_and(|v| !v.is_empty());
        let spared = |f: &ocrd_core::registry::Field| !f.unless.is_empty() && ocrd_core::expr::render(&f.unless, &|n: &str| s.values.get(n.strip_prefix("config.")?).map(|v| v.clone().into_bytes())).is_ok_and(|v| !v.is_empty());
        p.fields.iter().find(|f| !f.optional && f.default.is_empty() && !has(&f.key) && !spared(f)).map(|f| localized(&f.label, i18n::current()))
    }

    /// What it needs besides ocrd, and whether that is here.
    pub(super) fn look(&mut self, s: &Service, p: &Provider) -> Seen {
        if p.command().is_none() && p.spec["download"].is_null() {
            return Seen::default();
        }
        self.seen.entry(s.id.clone()).or_insert_with(|| {
            let value = |n: &str| match n.strip_prefix("config.") {
                Some(k) => s.values.get(k).filter(|v| !v.is_empty()).map(|v| secrets::reveal(v)).or_else(|| p.fields.iter().find(|f| f.key == k).map(|f| f.default.clone())).map(String::into_bytes),
                None => (n == "dir").then(|| p.dir.clone().into_bytes()),
            };
            let names = p.command().and_then(|c| p.programs(c, &value).ok()).unwrap_or_default();
            Seen { models: models::progress(p), found: ocrd_win::program::find(&names, &p.dir).map(|f| f.to_string_lossy().into_owned()), program: names.first().cloned().unwrap_or_default() }
        }).clone()
    }

    /// What keeps a service from working.
    fn obstacle(&mut self, s: &Service, p: &Provider) -> Option<String> {
        if let Some(f) = self.missing(s, p) {
            return Some(t("Still missing: {}").replace("{}", &f));
        }
        let seen = self.look(s, p);
        if seen.models.0 < seen.models.1 {
            return (!self.loading.contains_key(&p.id)).then(|| t("The model is not downloaded yet").into());
        }
        (p.command().is_some() && seen.found.is_none()).then(|| if seen.program.is_empty() { t("Still missing: {}").replace("{}", t("Program")) } else { t("The program was not found: {}").replace("{}", &seen.program) })
    }

    /// One service with its options. Returns whether it should be removed and whether it is being dragged.
    fn service(&mut self, ui: &mut Ui, f: &mut Flow, s: &mut Service, p: &Arc<Provider>, title: &str, role: Role, first: bool) -> (bool, bool) {
        let open = self.open.as_deref() == Some(&s.id);
        let mut r = f.take(ui, HEAD);
        let by = self.moved.remove(&s.id).unwrap_or(0.0);
        r.y += ui.glide(key_of(336, &s.id), -by).round();
        let head = key_of(325, &s.id);
        let grip = ui.press(key_of(322, &s.id), rect(r.x, r.y, 34.0, HEAD));
        if grip.held && open {
            self.open = None;
        }
        let lifted = ui.ease(key_of(322, &s.id), 0, if grip.held { 1.0 } else { 0.0 }, 120.0);
        if lifted > 0.0 {
            ui.c.fill(rect(r.x + 6.0, r.y + 4.0, r.w - 12.0, HEAD - 8.0), ROUND, alpha(ui.t.marker, lifted));
        }
        ui.icon("\u{E76F}", rect(r.x + 9.0, r.y, 20.0, HEAD), 12.0, if grip.hover || grip.held { ui.t.text } else { ui.t.faint });
        let shade = ui.ease(key_of(323, &s.id), 6, if s.enabled { 1.0 } else { 0.45 }, 180.0);
        let before = ui.c.fade(shade);
        ui.badge(r.x + 38.0, r.y + 15.0, 30.0, &p.glyph, p.color);
        let tx = r.x + 82.0;
        let room = r.right() - 128.0 - tx;
        let missing = self.obstacle(s, p);
        let coming = self.loading.get(&p.id).map(|l| t("Downloading: {}").replace("{}", &format!("{} %", l.0 * 100 / models::progress(p).1.max(1))));
        let (status, color) = if let Some(m) = &missing {
            (m.as_str(), ui.t.danger)
        } else if let Some(c) = &coming {
            (c.as_str(), ui.t.accent)
        } else if role == Role::Recognize && first {
            (t("In use"), ui.t.accent)
        } else if role == Role::Translate {
            (if s.auto { t("Translates right away") } else { t("Translates when opened") }, ui.t.soft)
        } else {
            ("", ui.t.soft)
        };
        if status.is_empty() {
            ui.label_mid(title, rect(tx, r.y, room, HEAD), BODY, ui.t.text);
        } else {
            ui.label(title, tx, r.y + 10.0, room, BODY, ui.t.text);
            ui.label(status, tx, r.y + 31.0, room, SMALL, color);
        }
        ui.c.unfade(before);
        ui.toggle(key_of(323, &s.id), r.right() - 100.0, r.y + 18.0, &mut s.enabled);
        let unfolded = ui.ease(head, 0, if open { 1.0 } else { 0.0 }, 220.0);
        let arrow = rect(r.right() - 46.0, r.y + 14.0, 32.0, 32.0);
        let fold = ui.control(key_of(324, &s.id), arrow, ROUND);
        let over = ui.press(head, rect(r.x + 34.0, r.y, r.w - 34.0, HEAD));
        if fold.hover || over.hover {
            ui.c.fill(arrow, ROUND, ui.t.hover);
        }
        ui.chevron(arrow, 11.0, unfolded, ui.t.soft);
        if fold.clicked || over.clicked {
            self.open = if open { None } else { Some(s.id.clone()) };
            self.reveal = !open;
            ui.m.again = true;
        }
        if unfolded == 0.0 {
            return (false, grip.held);
        }
        // The options unfold from under the row; their height is known from the frame before.
        let size = key_of(337, &s.id);
        let full = ui.extent(size);
        let full = ui.ease(size, 0, full, 160.0);
        let shown = (full * unfolded).round();
        ui.c.clip(rect(r.x, f.y, r.w, shown));
        let before = ui.c.fade(unfolded);
        let (h, removed) = self.options(ui, rect(r.x, f.y, r.w, 0.0), s, p, role);
        ui.c.unfade(before);
        ui.c.unclip();
        ui.set_extent(size, h);
        f.y += shown;
        (removed, grip.held)
    }
}
