//! Reads the text in one picture and exits. Recognition needs far more memory than everything
//! else, so it lives in a process of its own and the system gets all of it back right away.
//!
//! `ocrd-ocr <engine>` loads the engine at once, then reads a request from standard input: a line
//! of JSON (`width`, `height`, `lang`, `ui`, `paragraphs`, `scale` of the screen) followed by the BGRA pixels. The answer is a line of
//! JSON with either `text` or `error`. Closing the input without a request ends the process.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use ocrd_core::i18n;
use ocrd_core::layout::Reading;
use ocrd_core::ports::{Image, Ocr};
use ocrd_engine::Reader;
use serde_json::{Value, json};
use std::io::{BufRead, Read, Write};
use std::path::PathBuf;

/// Languages whose script the bundled models read; the engine of the system gets the others.
const READS: &[&str] = &["zh_cn", "zh_tw", "yue", "en", "ja", "fr", "es", "pt_pt", "pt_br", "de", "it", "id", "ms", "vi", "pl", "nl", "tr", "sv", "nb_no", "nn_no"];

fn models() -> PathBuf {
    std::env::var_os("OCRD_MODELS").map(PathBuf::from).unwrap_or_else(|| ocrd_win::paths::exe_dir().unwrap_or_default().join("models"))
}

fn request() -> Option<(Value, Image)> {
    let mut from = std::io::stdin().lock();
    let mut head = String::new();
    from.read_line(&mut head).ok()?;
    let head: Value = serde_json::from_str(&head).ok()?;
    let side = |k: &str| head[k].as_u64().filter(|n| (1..=32_768).contains(n));
    let (width, height) = (side("width")? as u32, side("height")? as u32);
    let mut bgra = vec![0; width as usize * height as usize * 4];
    from.read_exact(&mut bgra).ok()?;
    Some((head, Image { width, height, bgra }))
}

fn main() {
    let engine = std::env::args().nth(1).unwrap_or_default();
    if engine == "languages" {
        let _ = writeln!(std::io::stdout(), "{}", json!({ "text": ocrd_win::ocr::languages().join(" ") }));
        return;
    }
    // The picture usually arrives while the models are still loading.
    let nets = match engine.as_str() {
        "paddle" => Some(models()),
        "paddle-medium" => Some(ocrd_win::paths::home().join("models").join("PP-OCRv6_medium")),
        _ => None,
    };
    let reader = nets.and_then(|d| std::thread::Builder::new().spawn(move || Reader::open(&d, &models().join("keys.txt"))).ok());
    let Some((head, image)) = request() else { return };
    i18n::set(head["ui"].as_str().unwrap_or("en"), "");
    let lang = head["lang"].as_str().unwrap_or("auto");
    let system = || ocrd_win::ocr::SystemOcr.recognize(&image, lang);
    let result = match reader {
        Some(r) if lang == "auto" || READS.contains(&lang) => {
            let own = r.join().unwrap_or_else(|_| Err("out of memory".into())).and_then(|r| r.text(&image, head["scale"].as_f64().unwrap_or(1.0) as f32));
            match own {
                // Damaged installation or not enough memory: better a plain result than none.
                Err(e) => system().map_err(|_| e),
                // Probably a script the models do not know, such as Hangul or Cyrillic.
                Ok((r, unread)) if unread > 0.4 => {
                    let letters = |r: &Reading| r.lines.chars().filter(|c| c.is_alphabetic()).count();
                    Ok(system().ok().filter(|o| letters(o) > letters(&r)).unwrap_or(r))
                }
                Ok((s, _)) => Ok(s),
            }
        }
        _ => system(),
    };
    let answer = match result {
        Ok(r) => json!({ "text": if head["paragraphs"] == true { r.paragraphs } else { r.lines } }),
        Err(error) => json!({ "error": error }),
    };
    let _ = writeln!(std::io::stdout(), "{answer}");
    // Skips the orderly teardown of large thread pools and models.
    std::process::exit(0);
}
