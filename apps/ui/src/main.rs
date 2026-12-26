//! `ocrd-ui.exe`: everything visible. The process lives as long as its window; after a popup it
//! waits two minutes for the next one, because its connections are worth more than its memory.
#![windows_subsystem = "windows"]

mod backup;
mod capture;
mod edit;
mod gfx;
mod jobs;
mod menu;
mod models;
mod paint;
mod plugins;
mod popup;
mod post;
mod reader;
mod ready;
mod script;
mod settings;
mod text;
mod theme;
mod ui;
mod update;
mod win;

use ocrd_core::protocol::Command;
use ocrd_win::work;
use std::io::Read;

static TRACE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
static TRACED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("OCRD_TRACE").is_some());
/// Notes a time for the performance tests, if `OCRD_TRACE` names a file for them.
pub fn trace(what: &str, since: std::time::Instant) {
    if *TRACED {
        let line = format!("{what} {:.2}\n", since.elapsed().as_secs_f64() * 1000.0);
        TRACE.lock().unwrap().push_str(&line);
    }
}
/// Notes when something happened, in milliseconds.
pub fn mark(what: &str) {
    if *TRACED {
        let line = format!("at {what} {}\n", ocrd_core::text::now_ms());
        TRACE.lock().unwrap().push_str(&line);
    }
}
/// Writes the notes down. Not done while something moves: the disk may take longer than a frame.
pub fn keep_trace() {
    use std::io::Write;
    let notes = std::mem::take(&mut *TRACE.lock().unwrap());
    if let Some(p) = std::env::var_os("OCRD_TRACE").filter(|_| !notes.is_empty())
        && let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(p)
    {
        let _ = f.write_all(notes.as_bytes());
    }
}

fn command() -> Option<Command> {
    let mut args = std::env::args().skip(1);
    let first = args.next().unwrap_or_default();
    Some(match first.as_str() {
        "--stdin" => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).ok()?;
            return Command::decode(&s);
        }
        "selection" => Command::Selection,
        "input" => Command::Input,
        "translate" => Command::Text { text: args.collect::<Vec<_>>().join(" ") },
        "capture-translate" => Command::CaptureTranslate,
        "capture-text" => Command::CaptureText,
        "history" => Command::History,
        "about" => Command::About,
        _ => Command::Settings,
    })
}

fn show(cmd: Command) {
    if matches!(cmd, Command::CaptureTranslate | Command::CaptureText) {
        popup::prepare(cmd == Command::CaptureTranslate);
        if let Some(shot) = capture::pick() {
            popup::run(cmd, Some(shot));
        }
        reader::reset(false);
    } else {
        popup::run(cmd, None);
    }
    keep_trace();
}

fn main() {
    if std::env::args().nth(1).is_some_and(|a| a == "plugin") {
        std::process::exit(plugins::try_out(std::env::args().skip(2)));
    }
    if std::env::args().nth(1).is_some_and(|a| a == "check-update") {
        update::check_background();
        return;
    }
    let Some(mut cmd) = command() else { return };
    if std::env::args().nth(1).is_none_or(|a| a != "--stdin") && ocrd_win::process::hand_over(&cmd) {
        return;
    }
    if cmd.is_settings() {
        settings::run(cmd);
        // Half a backup or half a plugin would be worse than some seconds without a window.
        work::settled(std::time::Duration::from_secs(60));
    } else {
        loop {
            show(cmd);
            match ready::wait() {
                Some(next) => cmd = next,
                None => break,
            }
        }
    }
    keep_trace();
    // Requests that nobody waits for any more end with the process.
    std::process::exit(0);
}
