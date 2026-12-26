//! What is inside a service: its fields, models, trying it out.
use super::*;
use crate::jobs::explain;
use crate::models;
use ocrd_core::ports::Http;
use ocrd_core::provider::Job;
use ocrd_core::registry::vendors;
use ocrd_core::session::{Effect, State};
use ocrd_win::secrets;

/// Marks requests for a list of models among the tests.
const MODELS: &str = "models of ";

pub(super) fn megabytes(n: u64) -> String {
    format!("{} MB", n.div_ceil(1_000_000))
}

pub(super) enum Test {
    Busy,
    Session(Box<Session>),
    Done(Result<String, String>),
}

impl Settings {
    /// The unfolded part of a service. Returns its height and whether the service should go.
    pub(super) fn options(&mut self, ui: &mut Ui, r: Rect, s: &mut Service, p: &Arc<Provider>, role: Role) -> (f32, bool) {
        const LABEL: f32 = 128.0;
        let (lx, fx) = (r.x + 38.0, r.x + 38.0 + LABEL);
        let fw = r.right() - 16.0 - fx;
        let mut y = r.y + 2.0;
        let note = localized(&p.note, i18n::current());
        if !note.is_empty() {
            y += ui.label(&note, lx, y, r.right() - 16.0 - lx, SMALL.airy(), ui.t.soft).h + PANEL;
        }
        let caption = |ui: &Ui, s: &str, y: f32| {
            ui.label_mid(s, rect(lx, y, LABEL - 12.0, 34.0), BODY, ui.t.soft);
        };
        let mut key_page = String::new();
        if p.spec["vendors"] == true {
            let url = p.fields.iter().find(|x| x.key == "url").map(|x| self.draft(s, "url", &x.default)).unwrap_or_default();
            let vendors = vendors(i18n::current());
            let at = vendors.iter().position(|v| v.url == url.trim().trim_end_matches('/'));
            caption(ui, t("Vendor"), y);
            let a = rect(fx, y, fw, 34.0);
            if ui.select(key_of(338, &s.id), a, at.map_or(t("Own address"), |i| &vendors[i].name)) {
                let id = s.id.clone();
                let names = vendors.iter().map(|v| v.name.clone()).chain([t("Own address").to_string()]).collect();
                self.menu(ui, a, names, at.unwrap_or(vendors.len()), move |me, i| me.choose_vendor(role, &id, i));
            } else if let Some(i) = at {
                key_page = vendors[i].keys.clone();
            }
            y += 34.0 + PANEL;
        }
        let seen = self.look(s, p);
        if seen.models.1 > 0 {
            caption(ui, t("Model"), y);
            self.model(ui, rect(fx, y, fw, 34.0), s, p, seen.models);
            y += 34.0 + PANEL;
        }
        for x in &p.fields {
            let site = format!("{}/{}", s.id, x.key);
            let fh = if x.multiline { 96.0 } else { 34.0 };
            caption(ui, &localized(&x.label, i18n::current()), y);
            let mut v = self.draft(s, &x.key, &x.default);
            let shown = self.unmasked.as_ref().is_some_and(|u| u.0 == s.id && u.1 == x.key);
            let hint = match &seen.found {
                // Found by itself; nothing has to be chosen.
                Some(found) if x.file && x.optional => found,
                _ if x.hint.is_empty() && x.file => t("Not found here, please choose it"),
                _ if x.hint.is_empty() && x.optional => t("Optional"),
                _ => &x.hint,
            };
            let browse = t("Browse…");
            let font = if x.multiline { BODY.wrap() } else { BODY };
            let o = Options { hint, multiline: x.multiline, password: x.secret && !shown, ..edit::field(font, ui.t.text) };
            let listed = x.key == "model" && !p.spec["models"].is_null();
            let (pick, get) = (t("Choose a model"), t("Get a key"));
            let mut w = fw;
            if x.secret {
                w -= 38.0;
                if !key_page.is_empty() {
                    w -= ui.button_width(get) + 4.0;
                }
            }
            if listed {
                w -= ui.button_width(pick) + 8.0;
            }
            if x.file {
                w -= ui.button_width(browse) + 8.0;
                if ui.button(key_of(341, &site), rect(fx + w + 8.0, y, ui.button_width(browse), 34.0), browse, false) {
                    let (id, key) = (s.id.clone(), x.key.clone());
                    self.browse(ui, t("Programs"), "*.exe;*.cmd;*.bat", move |p| Msg::Chosen(id, key, p));
                }
            }
            if ui.field(key_of(328, &site), rect(fx, y, w, fh), &mut v, &o).changed {
                if v.is_empty() || v == x.default {
                    s.values.remove(&x.key);
                } else {
                    let stored = if x.secret { secrets::Dpapi.seal(&v).unwrap_or_else(|| v.clone()) } else { v.clone() };
                    s.values.insert(x.key.clone(), stored);
                }
                self.drafts.insert((s.id.clone(), x.key.clone()), v);
                self.seen.remove(&s.id);
            }
            if x.secret {
                if ui.icon_toggle(key_of(330, &site), rect(fx + w + 4.0, y + 1.0, 32.0, 32.0), if shown { "\u{ED1A}" } else { "\u{E7B3}" }, if shown { t("Hide") } else { t("Show") }, shown) {
                    self.unmasked = (!shown).then(|| (s.id.clone(), x.key.clone()));
                }
                if !key_page.is_empty() && ui.link(key_of(339, &site), rect(fx + w + 40.0, y + 1.0, ui.button_width(get), 32.0), get) {
                    open_link(&key_page);
                }
            }
            if listed {
                let a = rect(fx + w + 8.0, y, ui.button_width(pick), 34.0);
                if ui.button(key_of(340, &site), a, pick, false) {
                    self.fetch_models(s, p);
                }
                if let Some((_, names)) = self.models.take_if(|m| m.0 == s.id) {
                    let (id, all) = (s.id.clone(), names.clone());
                    let current = names.iter().position(|n| s.values.get("model") == Some(n)).unwrap_or(usize::MAX);
                    self.menu(ui, rect(fx, y, fw, 34.0), names, current, move |me, i| me.put(role, &id, "model", all[i].clone()));
                }
            }
            y += fh + PANEL;
        }
        caption(ui, t("Shown as"), y);
        let hint = localized(&p.name, i18n::current());
        ui.field(key_of(326, &s.id), rect(fx, y, fw, 34.0), &mut s.name, &Options { hint: &hint, ..edit::field(BODY, ui.t.text) });
        y += 34.0 + PANEL;
        if role == Role::Translate {
            ui.label_mid(t("Translate as soon as the popup opens"), rect(lx, y, r.w - 130.0, 34.0), BODY, ui.t.soft);
            ui.toggle(key_of(327, &s.id), r.right() - 16.0 - Ui::TOGGLE.0, y + 5.0, &mut s.auto);
            y += 34.0 + PANEL;
        }
        if p.plugin.as_ref().is_some_and(|x| x.starts_programs()) {
            let mut on = self.cfg.programs.contains(&p.id);
            ui.label_mid(t("May start programs on this computer"), rect(lx, y, r.w - 130.0, 34.0), BODY, ui.t.soft);
            if ui.toggle(key_of(345, &s.id), r.right() - 16.0 - Ui::TOGGLE.0, y + 5.0, &mut on) {
                self.cfg.programs.retain(|x| *x != p.id);
                if on {
                    self.cfg.programs.push(p.id.clone());
                }
                self.tests.remove(&s.id);
                self.touch();
            }
            y += 34.0;
            y += ui.label(t("Such a program can do whatever you can do, with all your files. Allow it only if you trust where the plugin is from."), lx, y, r.right() - 16.0 - lx - Ui::TOGGLE.0 - 24.0, SMALL.airy(), ui.t.soft).h + PANEL;
        }
        let result = self.verdict(&s.id);
        let busy = self.tests.contains_key(&s.id) && result.is_none();
        let mut bx = lx;
        let mut place = |ui: &Ui, label: &str| {
            let w = ui.button_width(label);
            bx += w + 8.0;
            rect(bx - w - 8.0, y, w, 32.0)
        };
        let label = t("Test");
        // Without its model there is nothing to test.
        if seen.models.0 == seen.models.1 {
            let a = place(ui, label);
            if ui.button(key_of(331, &s.id), a, label, true) && !busy {
                self.test(ui, s, p, role);
            }
        }
        if !p.site.is_empty() && p.spec["vendors"] != true {
            let label = t("Open website");
            let a = place(ui, label);
            if ui.button(key_of(332, &s.id), a, label, false) {
                open_link(&p.site);
            }
        }
        if busy {
            ui.busy(bx + 6.0, y + 16.0, 90.0);
        }
        // A key that was typed in would be gone for good.
        let heavy = seen.models.0 > 0;
        let (own, precious) = (key_of(333, &s.id), heavy || p.fields.iter().any(|f| f.secret && s.values.get(&f.key).is_some_and(|v| !v.is_empty())));
        let label = if self.sure(own) && heavy { t("Really remove, with its model?") } else if self.sure(own) { t("Really remove, with its key?") } else { t("Remove") };
        let w = ui.button_width(label);
        let removed = ui.link(own, rect(r.right() - 16.0 - w, y, w, 32.0), label) && (!precious || self.confirmed(own));
        y += 32.0;
        if let Some((v, ok)) = result {
            let own = key_of(334, &s.id);
            let v = if ok { t("It works: {}").replace("{}", &v) } else { v };
            let before = ui.c.fade(ui.since(own, v.len() as u64, 200.0, true));
            y += PANEL + ui.text(own, lx, y + PANEL, r.right() - 16.0 - lx, &v, SMALL.airy(), if ok { ui.t.accent } else { ui.t.danger });
            ui.c.unfade(before);
        }
        (y + 18.0 - r.y, removed)
    }

    /// How much of the models is here, with the button that fetches the rest.
    fn model(&mut self, ui: &mut Ui, r: Rect, s: &Service, p: &Arc<Provider>, (have, all): (u64, u64)) {
        if have == all {
            ui.label_mid(&t("Downloaded, {}").replace("{}", &megabytes(all)), r, BODY, ui.t.text);
            return;
        }
        let running = self.loading.get(&p.id).map(|l| l.0);
        let label = if running.is_some() { t("Stop") } else if have > 0 { t("Continue the download") } else { t("Download the model") };
        let w = ui.button_width(label);
        let at = rect(r.x, r.y, r.w - w - 14.0, r.h);
        let have = running.unwrap_or(have);
        if have > 0 {
            ui.label(&t("{} of {}").replacen("{}", &megabytes(have), 1).replacen("{}", &megabytes(all), 1), at.x, at.y + 1.0, at.w, SMALL, ui.t.soft);
            let bar = rect(at.x, at.y + 24.0, at.w, 6.0);
            let part = ui.ease(key_of(342, &s.id), 0, have as f32 / all as f32, 160.0);
            ui.c.fill(bar, 3.0, ui.t.hover);
            ui.c.fill(rect(bar.x, bar.y, (bar.w * part).max(6.0), bar.h), 3.0, ui.t.accent);
        } else {
            ui.label_mid(&t("{} from ModelScope or Hugging Face").replace("{}", &megabytes(all)), at, BODY, ui.t.soft);
        }
        if ui.button(key_of(343, &s.id), rect(r.right() - w, r.y, w, 34.0), label, running.is_none()) {
            if let Some((_, stop)) = self.loading.remove(&p.id) {
                stop.set();
                self.seen.clear();
            } else {
                self.message.clear();
                self.loading.insert(p.id.clone(), (have, models::fetch(p, &self.jobs.net, &self.post)));
            }
        }
    }

    /// Stores a plain value of a service, as if it had been typed.
    pub(super) fn put(&mut self, role: Role, id: &str, key: &str, value: String) {
        self.drafts.insert((id.into(), key.into()), value.clone());
        if let Some(s) = self.list(role).iter_mut().find(|s| s.id == id) {
            s.values.insert(key.into(), value);
        }
        self.seen.remove(id);
        self.touch();
    }

    fn choose_vendor(&mut self, role: Role, id: &str, i: usize) {
        let all = vendors(i18n::current());
        let url = all.get(i).map_or(String::new(), |v| v.url.clone());
        self.put(role, id, "url", url);
        // The models of one vendor mean nothing to the next.
        self.put(role, id, "model", String::new());
        self.tests.remove(id);
        if let Some(s) = self.list(role).iter_mut().find(|s| s.id == id && (s.name.is_empty() || all.iter().any(|v| v.name == s.name))) {
            s.name = all.get(i).map_or(String::new(), |v| v.name.clone());
        }
    }

    fn fetch_models(&mut self, s: &Service, p: &Provider) {
        let Some(p) = p.models() else { return };
        let config = s.values.iter().map(|(k, v)| (k.clone(), secrets::reveal(v))).collect();
        self.tests.insert(s.id.clone(), Test::Busy);
        let tag = format!("{MODELS}{}", s.id);
        self.jobs.drop_if(|k| *k == tag);
        if let Some((tag, r)) = self.jobs.start(tag, &Arc::new(p), Job { config, ..Default::default() }, None) {
            self.finished(tag, r);
        }
    }

    /// A test or a request for the list of models has come back.
    pub(super) fn finished(&mut self, tag: String, r: Result<String, String>) {
        let Some(id) = tag.strip_prefix(MODELS) else {
            self.tests.insert(tag, Test::Done(r));
            return;
        };
        match r {
            Ok(names) => {
                let mut names: Vec<String> = names.lines().map(String::from).collect();
                names.sort();
                self.tests.remove(id);
                self.models = Some((id.into(), names));
            }
            Err(e) => drop(self.tests.insert(id.into(), Test::Done(Err(e)))),
        }
    }

    /// What the last test of a service said, and whether it went well.
    fn verdict(&self, id: &str) -> Option<(String, bool)> {
        let (v, ok) = match self.tests.get(id)? {
            Test::Busy => return None,
            Test::Done(Ok(v)) => (v.trim().to_string(), true),
            Test::Done(Err(e)) => (e.clone(), false),
            Test::Session(x) => match x.cards.first().map(|c| (&c.state, &c.text)) {
                Some((State::Done, v)) => (v.trim().to_string(), true),
                Some((State::Failed(e), _)) => (explain(e), false),
                _ => return None,
            },
        };
        Some((v.chars().take(400).collect(), ok))
    }

    fn test(&mut self, ui: &mut Ui, s: &Service, p: &Arc<Provider>, role: Role) {
        let id = s.id.clone();
        let net = &self.jobs.net;
        self.sent.retain(|n, (k, _)| {
            let gone = *k == id;
            if gone {
                net.cancel(*n);
            }
            !gone
        });
        self.jobs.drop_if(|k| *k == id);
        if role == Role::Translate {
            let only = Config { services: vec![Service { enabled: true, auto: true, ..s.clone() }], source: "en".into(), target: "zh_cn".into(), ..self.cfg.clone() };
            let mut session = Session::new(&only, &self.registry, Box::new(secrets::reveal));
            let fx = session.translate("hello");
            self.tests.insert(id.clone(), Test::Session(Box::new(session)));
            return self.perform(&id, fx);
        }
        let config = s.values.iter().map(|(k, v)| (k.clone(), secrets::reveal(v))).collect();
        let mut job = Job { text: "hello".into(), result: "你好".into(), from: "en".into(), to: "zh_cn".into(), detected: "en".into(), config, ..Default::default() };
        let mut image = None;
        if role == Role::Recognize {
            job.from = "auto".into();
            image = Some(Arc::new(plugins::sample(ui.g)));
        }
        self.tests.insert(id.clone(), Test::Busy);
        if let Some((id, r)) = self.jobs.start(id, p, job, image) {
            self.finished(id, r);
        }
    }

    pub(super) fn perform(&mut self, service: &str, fx: Vec<Effect>) {
        for e in fx {
            let mut own = |id: u64| {
                self.sent_next += 1;
                self.sent.insert(self.sent_next, (service.to_string(), id));
                self.sent_next
            };
            match e {
                Effect::Send(id, r) => {
                    let id = own(id);
                    self.jobs.net.get().send(id, r);
                }
                Effect::Script(id, plugin, job) => {
                    let id = own(id);
                    self.jobs.net.task(id, move |net, stop| crate::script::run(&plugin, &job, net.get(), None, stop));
                }
                Effect::Cancel(_) | Effect::Finished(_) => {}
            }
        }
    }
}
