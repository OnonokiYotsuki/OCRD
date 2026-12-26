//! Drives the result cards of the popup: which services run, when they are cancelled and what
//! each card shows. Pure state; the caller performs the returned effects.
use crate::config::{Config, Service};
use crate::ports::{HttpEvent, HttpRequest};
use crate::provider::{Fail, Job, Output, Run, is_word};
use crate::registry::{Kind, Provider, Registry};
use crate::lang;
use std::sync::Arc;

#[derive(Debug, PartialEq)]
pub enum Effect {
    Send(u64, HttpRequest),
    Cancel(u64),
    /// Run a script plugin and report back through [`Session::on_script`].
    Script(u64, Arc<crate::plugin::Plugin>, Job),
    /// Card finished with a usable result.
    Finished(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Idle,
    Loading,
    Streaming,
    Done,
    Failed(Fail),
}

pub struct Card {
    pub service: Service,
    pub provider: Arc<Provider>,
    pub state: State,
    pub open: bool,
    pub text: String,
    id: u64,
    run: Option<Run>,
}

impl Card {
    pub fn title(&self, ui: &str) -> String {
        if self.service.name.is_empty() { crate::registry::localized(&self.provider.name, ui) } else { self.service.name.clone() }
    }
    pub fn busy(&self) -> bool {
        matches!(self.state, State::Loading | State::Streaming)
    }
}

pub type Unseal = Box<dyn Fn(&str) -> String>;

pub struct Session {
    pub cards: Vec<Card>,
    pub text: String,
    /// "auto" or a language code, as chosen by the user.
    pub source: String,
    pub target: String,
    /// What the current run actually uses.
    pub detected: String,
    pub resolved: String,
    first: String,
    second: String,
    unseal: Unseal,
    next: u64,
}

impl Session {
    pub fn new(cfg: &Config, registry: &Registry, unseal: Unseal) -> Session {
        let cards = cfg
            .services
            .iter()
            .filter(|s| s.enabled)
            .filter_map(|s| Some((s, registry.get(&s.provider)?.clone())))
            .filter(|(_, p)| p.kind == Kind::Translate)
            .map(|(s, provider)| Card { service: s.clone(), provider, state: State::Idle, open: s.auto, text: String::new(), id: 0, run: None })
            .collect();
        Session { cards, text: String::new(), source: cfg.source.clone(), target: cfg.target.clone(), detected: String::new(), resolved: String::new(), first: cfg.first.clone(), second: cfg.second.clone(), unseal, next: 1 }
    }

    /// Dictionaries stay out of the way when the text is not a word.
    pub fn visible(&self, i: usize) -> bool {
        !self.cards[i].provider.words_only || self.text.trim().is_empty() || is_word(&self.text)
    }

    fn resolve(&mut self) {
        self.detected = if self.source == "auto" { lang::detect(&self.text).into() } else { self.source.clone() };
        let same = if self.target == "auto" { lang::same_family(&self.detected, &self.first) } else { self.detected == self.target };
        self.resolved = match (self.target.as_str(), same) {
            ("auto", false) => self.first.clone(),
            ("auto", true) => self.second.clone(),
            (t, false) => t.into(),
            // Asking for the language the text is already in: use the other preferred one.
            (t, true) => if self.second != t { self.second.clone() } else { self.first.clone() },
        };
    }

    /// Starts over with new text or languages, dropping whatever is still in flight.
    pub fn translate(&mut self, text: &str) -> Vec<Effect> {
        let mut fx = self.cancel_all();
        self.text = text.trim().to_string();
        for c in &mut self.cards {
            c.state = State::Idle;
            c.text.clear();
        }
        if self.text.is_empty() {
            self.detected.clear();
            return fx;
        }
        self.resolve();
        for i in 0..self.cards.len() {
            if self.cards[i].open && self.visible(i) {
                self.run(i, &mut fx);
            }
        }
        fx
    }

    /// The servers the next translation is going to need, as `https://host`. Connecting often takes
    /// longer than translating, so it pays to begin while the text is still on its way.
    pub fn servers(&self) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        for c in self.cards.iter().filter(|c| c.open && c.provider.plugin.is_none()) {
            let job = Job { text: "a".into(), detected: "en".into(), to: self.first.clone(), ..self.job(&c.service) };
            let Output::Send(r) = Run::new(c.provider.clone(), job).start() else { continue };
            let Some(host) = r.url.strip_prefix("https://").filter(|_| r.program.is_none()).and_then(|u| u.split(['/', '?', '#']).next()) else { continue };
            let server = format!("https://{host}");
            if !out.contains(&server) {
                out.push(server);
            }
        }
        out
    }

    pub fn cancel_all(&mut self) -> Vec<Effect> {
        let mut fx = Vec::new();
        for c in self.cards.iter_mut().filter(|c| c.busy()) {
            c.run = None;
            c.state = State::Idle;
            fx.push(Effect::Cancel(std::mem::take(&mut c.id)));
        }
        fx
    }

    pub fn toggle(&mut self, i: usize) -> Vec<Effect> {
        let mut fx = Vec::new();
        self.cards[i].open ^= true;
        if self.cards[i].open && self.cards[i].state == State::Idle && !self.text.is_empty() {
            self.run(i, &mut fx);
        }
        fx
    }

    pub fn retry(&mut self, i: usize) -> Vec<Effect> {
        let mut fx = Vec::new();
        if self.cards[i].busy() {
            fx.push(Effect::Cancel(self.cards[i].id));
        }
        if !self.text.is_empty() {
            self.cards[i].open = true;
            self.run(i, &mut fx);
        }
        fx
    }

    pub fn job(&self, service: &Service) -> Job {
        Job {
            text: self.text.clone(),
            from: self.source.clone(),
            to: self.resolved.clone(),
            detected: self.detected.clone(),
            config: service.values.iter().map(|(k, v)| (k.clone(), (self.unseal)(v))).collect(),
            ..Default::default()
        }
    }

    fn run(&mut self, i: usize, fx: &mut Vec<Effect>) {
        let id = self.next;
        self.next += 1;
        let job = self.job(&self.cards[i].service);
        let c = &mut self.cards[i];
        (c.id, c.state) = (id, State::Loading);
        c.text.clear();
        if let Some(plugin) = &c.provider.plugin {
            let mut job = job;
            let from = c.provider.language(&job.from).or_else(|| c.provider.language(&job.detected));
            let (Some(from), Some(to)) = (from, c.provider.language(&job.to)) else {
                c.state = State::Failed(Fail::Unsupported);
                return;
            };
            (job.from, job.to) = (from.into(), to.into());
            fx.push(Effect::Script(id, plugin.clone(), job));
            return;
        }
        let mut run = Run::new(c.provider.clone(), job);
        let out = run.start();
        c.run = Some(run);
        self.apply(i, out, fx);
    }

    /// Returns the card whose appearance changed, if any.
    fn apply(&mut self, i: usize, out: Output, fx: &mut Vec<Effect>) -> Option<usize> {
        let c = &mut self.cards[i];
        match out {
            Output::Idle => return None,
            Output::Send(r) => {
                fx.push(Effect::Send(c.id, r));
                return None;
            }
            Output::Partial(t) => (c.text, c.state) = (t, State::Streaming),
            Output::Done(t) => {
                (c.text, c.state, c.run) = (t, State::Done, None);
                fx.push(Effect::Finished(i));
            }
            Output::Failed(f) => (c.state, c.run) = (State::Failed(f), None),
        }
        Some(i)
    }

    pub fn on_http(&mut self, id: u64, ev: HttpEvent) -> (Option<usize>, Vec<Effect>) {
        let mut fx = Vec::new();
        let Some(i) = self.cards.iter().position(|c| c.id == id && c.run.is_some()) else { return (None, fx) };
        let Some(run) = &mut self.cards[i].run else { return (None, fx) };
        let out = run.on_http(ev);
        (self.apply(i, out, &mut fx), fx)
    }

    /// Intermediate text of a plugin that streams.
    pub fn on_partial(&mut self, id: u64, text: String) {
        if let Some(i) = self.cards.iter().position(|c| c.id == id && c.busy()) {
            self.apply(i, Output::Partial(text), &mut Vec::new());
        }
    }

    pub fn on_script(&mut self, id: u64, result: Result<String, String>) -> (Option<usize>, Vec<Effect>) {
        let mut fx = Vec::new();
        let Some(i) = self.cards.iter().position(|c| c.id == id && c.busy()) else { return (None, fx) };
        let out = match result {
            Ok(t) => Output::Done(t),
            Err(e) => Output::Failed(Fail::Service(e)),
        };
        (self.apply(i, out, &mut fx), fx)
    }

    /// Exchanges the languages. Returns the translation on show, which is what makes sense to
    /// translate in the other direction.
    pub fn swap(&mut self) -> Option<String> {
        let from = if self.source == "auto" { self.detected.clone() } else { self.source.clone() };
        let to = if self.target == "auto" { self.resolved.clone() } else { self.target.clone() };
        if !from.is_empty() && !to.is_empty() {
            (self.source, self.target) = (to, from);
            return self.cards.iter().find(|c| c.state == State::Done && !c.provider.words_only).map(|c| c.text.clone());
        }
        None
    }
}

/// Cleans captured text according to the user's preference.
pub fn prepare(raw: &str, unwrap: bool) -> String {
    let t = raw.replace("\r\n", "\n").replace('\r', "\n");
    if unwrap { crate::layout::unwrap_lines(&t) } else { t.trim().to_string() }
}
