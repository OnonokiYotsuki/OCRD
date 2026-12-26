//! Where a popup opens, and everything that is started before it is there.
use super::*;
use crate::win;
use ocrd_win::secrets;
use windows::Win32::Foundation::{POINT, RECT};

pub(super) struct Place {
    pub(super) at: (i32, i32),
    pub(super) width: i32,
    /// Lower edge that stays where it is, for popups above what they belong to.
    pub(super) bottom: Option<i32>,
    /// How tall it may get by itself, and how tall the screen lets it get.
    pub(super) limit: f32,
    pub(super) room: f32,
}

/// Where a popup about an area goes, and the scale factor there.
pub(super) fn place(cfg: &ocrd_core::config::Popup, r: RECT) -> (Place, f32) {
    let last = cfg.position == "last" && (cfg.x, cfg.y) != (0, 0);
    let p = if last { POINT { x: cfg.x, y: cfg.y } } else { POINT { x: r.left, y: r.bottom - (r.bottom > r.top) as i32 } };
    let (s, work) = (scale_at(p), work_area(p));
    let px = |v: f32| (v * s) as i32;
    let margin = px(8.0);
    let w = px(cfg.width as f32).min(work.right - work.left - 2 * margin);
    let room = (work.bottom - work.top) as f32 / s - 12.0;
    let limit = if cfg.grow == "fixed" { (cfg.height as f32).min(room) } else { room };
    // The screen may have been a different one last time.
    let inside = |x: i32, y: i32, least: f32| (x.min(work.right - w - margin).max(work.left + margin), y.min(work.bottom - px(least)).max(work.top + 6));
    let gap = px(if r.top == r.bottom { 16.0 } else { 10.0 });
    let (below, above) = (work.bottom - r.bottom - gap - margin, r.top - gap - work.top - margin);
    // Results arrive one by one, so how much room a growing popup will need is a guess.
    let enough = px(if cfg.grow == "fixed" { limit } else { limit.min(420.0) });
    let (at, bottom) = if last {
        (inside(p.x, p.y, 120.0), None)
    } else if cfg.position == "center" {
        (inside((work.left + work.right - w) / 2, work.top + (work.bottom - work.top) / 5, 120.0), None)
    } else if below >= enough || below >= above {
        (inside(r.left - px(24.0), r.bottom + gap, 260.0), None)
    } else {
        (inside(r.left - px(24.0), r.top - gap - px(120.0), 120.0), Some(r.top - gap))
    };
    (Place { at, width: w, bottom, limit, room }, s)
}

pub(super) fn spot(p: POINT) -> RECT {
    RECT { left: p.x, top: p.y, right: p.x, bottom: p.y }
}

/// Before a capture: takes over the user's language and starts the engine that will be used, if it
/// is one that runs on this computer. Connects to the services when their turn comes afterwards.
pub fn prepare(translate: bool) {
    let cfg = paths::load_config();
    i18n::set(&cfg.language, &process::system_language());
    crate::reader::reset(true);
    if translate {
        connect(&cfg);
    }
    work::spawn(move || {
        let all = Registry::bundled();
        // One that is not in the list was added by the user and has no engine of ours.
        let first = cfg.recognizers.iter().find(|s| s.enabled && all.get(&s.provider).is_none_or(|p| crate::models::ready(p))).map_or("ocr_paddle", |s| s.provider.as_str());
        if let Some(e) = all.get(first).and_then(|p| p.spec["engine"].as_str().map(String::from)).filter(|e| e != "qrcode") {
            crate::reader::prepare(&e);
        }
    });
}

fn connect(cfg: &Config) {
    let cfg = cfg.clone();
    work::spawn(move || crate::jobs::connect(&cfg.proxy, Session::new(&cfg, &paths::load_registry(), Box::new(secrets::reveal)).servers()));
}

/// Runs the popup until it is closed. `image` is a finished screen capture and where it was.
pub fn run(cmd: Command, image: Option<(Image, RECT)>) {
    let started = Instant::now();
    let (post, inbox) = crate::post::pair();
    // The slow part of the work starts before any window exists.
    let origin = unsafe { GetForegroundWindow() };
    if cmd == Command::Selection {
        post.task(|| Some(Msg::Selection(SystemSelection.read())));
    }
    let gfx = Gfx::load();
    let cfg = paths::load_config();
    i18n::set(&cfg.language, &process::system_language());
    let mut view = Popup::new(cfg, post.clone(), inbox);
    let mut target = spot(cursor());
    let mut type_now = false;
    match cmd {
        Command::Selection => {
            (view.origin, view.reading) = (Some(origin), true);
            // Usually the text is there within a few milliseconds; then the first picture
            // already contains it. Slow programs get an empty popup with a progress sign.
            if let Ok(Msg::Selection(s)) = view.inbox.rx.recv_timeout(Duration::from_millis(150).saturating_sub(started.elapsed())) {
                view.reading = false;
                match s.filter(|s| !s.trim().is_empty()) {
                    Some(s) => view.translate(&s, view.cfg.unwrap_lines),
                    None => (view.origin, type_now) = (None, true),
                }
            }
        }
        Command::Text { text } => view.translate(&text, view.cfg.unwrap_lines),
        Command::CaptureTranslate | Command::CaptureText => {
            let Some((image, at)) = image else { return };
            target = at;
            view.capture = Some(Capture { image: Arc::new(image), preview: None, engine: 0, lang: view.cfg.ocr_language.clone(), busy: true, flowing: false, show_text: cmd == Command::CaptureText, joined: false, screen: win::dpi_at(POINT { x: at.left, y: at.top }) as f32 / 96.0 });
            view.recognize();
        }
        _ => type_now = true,
    }
    view.typing = type_now;
    if type_now {
        connect(&view.cfg);
    }
    let (place, scale) = place(&view.cfg.popup, target);
    let remember = view.cfg.popup.position == "last";
    let spec = Spec { class: &process::popup_class(), title: ocrd_core::NAME, kind: win::Kind::Popup, at: place.at, size: (place.width, (120.0 * scale) as i32), scale, owner: None, minimum: (320.0, 60.0) };
    let Some(host) = Host::open(|| gfx.finish(), &spec, Box::new(view)) else { return };
    host.bottom.set(place.bottom);
    host.prepare(|m| {
        (m.limit, m.room) = (place.limit, place.room);
        if type_now {
            m.focus = SOURCE;
        }
    });
    post.attach(host.hwnd.get());
    host.show(type_now);
    crate::trace("shown", started);
    host.run();
    if let Some(at) = host.last_position().filter(|_| remember) {
        let _ = paths::update_config(|c| (c.popup.x, c.popup.y) = at);
    }
    win::pace().report();
}
