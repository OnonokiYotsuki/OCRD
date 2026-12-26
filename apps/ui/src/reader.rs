//! Text recognition in a process of its own, `ocrd-ocr.exe`. Whatever an engine loads is gone the
//! moment it has answered, and a crash in one never takes the window down.
use ocrd_core::i18n::{self, t};
use ocrd_core::ports::Image;
use ocrd_core::provider::Job;
use ocrd_win::program::Helper;
use ocrd_win::work::Stop;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

/// A full screen of small print takes a slow computer some ten seconds.
const LIMIT: Duration = Duration::from_secs(120);

/// Started ahead of time, so that its models are loaded when the picture is ready.
enum Ahead {
    Nothing,
    Ready(String, Helper),
    /// A picture has come already; whatever is started from now on would be left over.
    Late,
}
static AHEAD: Mutex<Ahead> = Mutex::new(Ahead::Nothing);

/// Forgets what was started for a picture that never came, or allows a new start.
pub fn reset(open: bool) {
    // Letting go of an engine ends it.
    *AHEAD.lock().unwrap_or_else(|e| e.into_inner()) = if open { Ahead::Nothing } else { Ahead::Late };
}

fn start(engine: &str) -> Result<Helper, String> {
    let exe = ocrd_win::paths::exe_dir().unwrap_or_default().join("ocrd-ocr.exe");
    Helper::start(Command::new(&exe).arg(engine).stdin(Stdio::piped()).stdout(Stdio::piped()))
}

/// Loads an engine while the user is still choosing an area. It ends by itself when this process does.
pub fn prepare(engine: &str) {
    let Ok(helper) = start(engine) else { return };
    let mut a = AHEAD.lock().unwrap_or_else(|e| e.into_inner());
    if !matches!(*a, Ahead::Late) {
        *a = Ahead::Ready(engine.into(), helper);
    }
}

/// Blocks until the text is there or `stop` is set.
pub fn read(engine: &str, image: &Image, job: &Job, stop: &Stop) -> Result<String, String> {
    let ahead = std::mem::replace(&mut *AHEAD.lock().unwrap_or_else(|e| e.into_inner()), Ahead::Late);
    let ready = match ahead {
        Ahead::Ready(e, h) if e == engine => Some(h),
        // Letting go of another engine ends it.
        _ => None,
    };
    let helper = ready.map_or_else(|| start(engine), Ok)?;
    let lost = || t("The recognition program ended unexpectedly.").to_string();
    let ask = |helper| answer(helper, Some((image, job)), stop);
    match ask(helper)? {
        Some(r) => r,
        // Our models need some memory. When the computer has none left, Windows takes that from
        // the program without a word; its own recognition needs less.
        None if engine.starts_with("paddle") && !stop.is_set() => ask(start("system")?)?.unwrap_or_else(|| Err(lost())),
        None => Err(lost()),
    }
}

/// Hands over the picture, if there is one, and takes the answer. `None` if there was none.
#[allow(clippy::type_complexity)]
fn answer(mut helper: Helper, question: Option<(&Image, &Job)>, stop: &Stop) -> Result<Option<Result<String, String>>, String> {
    let (out, late) = helper.attend(LIMIT, stop, |child, _| {
        let to = child.stdin.take();
        if let (Some(mut to), Some((image, job))) = (to, question) {
            let head = json!({ "width": image.width, "height": image.height, "lang": job.from, "paragraphs": job.paragraphs, "scale": job.screen, "ui": i18n::current() });
            // A failure to write shows up as a missing answer.
            let _ = to.write_all(format!("{head}\n").as_bytes()).and_then(|_| to.write_all(&image.bgra));
        }
        let mut out = String::new();
        if let Some(mut from) = child.stdout.take() {
            let _ = from.read_to_string(&mut out);
        }
        let _ = child.wait();
        out
    });
    if late {
        return Err(t("The program took too long.").into());
    }
    let Ok(v) = serde_json::from_str::<Value>(out.trim()) else { return Ok(None) };
    Ok(Some(match v["text"].as_str() {
        Some(s) => Ok(s.into()),
        None => Err(v["error"].as_str().unwrap_or_default().into()),
    }))
}

/// Languages the recognition of the system can read here.
pub fn system_languages() -> Vec<&'static str> {
    let codes = start("languages").and_then(|h| answer(h, None, &Stop::default())).ok().flatten().and_then(Result::ok).unwrap_or_default();
    codes.split_whitespace().filter_map(|c| ocrd_core::lang::find(c).map(|l| l.code)).collect()
}
