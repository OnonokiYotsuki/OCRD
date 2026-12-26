//! Reads text aloud with the voices installed in Windows.
use crate::sys::*;
use ocrd_core::{lang, ports::Speech};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};
use windows::Media::SpeechSynthesis::SpeechSynthesizer;
use windows::Storage::Streams::DataReader;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::HSTRING;

/// The wave data currently playing. The system reads from it while it plays, so it may only change
/// after the playback was stopped, and with the lock held from there on.
static PLAYING: Mutex<Vec<u8>> = Mutex::new(Vec::new());
/// Counts wishes. A voice that needed so long that something else was wanted meanwhile stays silent.
static TURN: AtomicU32 = AtomicU32::new(0);

/// Silence, and the buffer to fill next.
fn silence() -> MutexGuard<'static, Vec<u8>> {
    let mut slot = PLAYING.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let _ = PlaySoundW(std::ptr::null(), Default::default(), 0);
    }
    *slot = Vec::new();
    slot
}

pub struct SystemSpeech;

fn synthesize(text: &str, code: &str) -> windows::core::Result<Option<Vec<u8>>> {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let Some(info) = lang::find(code) else { return Ok(None) };
    let synth = SpeechSynthesizer::new()?;
    let tag = info.tag.to_lowercase();
    let primary = tag.split('-').next().unwrap_or_default();
    let voices: Vec<_> = SpeechSynthesizer::AllVoices()?.into_iter().map(|v| (v.Language().map(|l| l.to_string_lossy().to_lowercase()).unwrap_or_default(), v)).collect();
    let Some((_, voice)) = voices.iter().find(|(l, _)| *l == tag).or_else(|| voices.iter().find(|(l, _)| l.split('-').next() == Some(primary))) else { return Ok(None) };
    synth.SetVoice(voice)?;
    let stream = synth.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.join()?;
    let size = stream.Size()? as u32;
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    reader.LoadAsync(size)?.join()?;
    let mut data = vec![0; size as usize];
    reader.ReadBytes(&mut data)?;
    Ok(Some(data))
}

impl Speech for SystemSpeech {
    fn speak(&self, text: &str, code: &str) -> Result<(), String> {
        let turn = TURN.fetch_add(1, Ordering::AcqRel) + 1;
        let text: String = text.chars().take(5000).collect();
        let data = synthesize(&text, code).map_err(|e| e.message().to_string())?.ok_or_else(|| format!("{} {}", ocrd_core::i18n::t("No voice is installed for"), lang::name(code, ocrd_core::i18n::current())))?;
        let mut slot = silence();
        if TURN.load(Ordering::Acquire) != turn {
            return Ok(());
        }
        *slot = data;
        // SAFETY: the buffer stays as it is until `silence` has ended the playback.
        unsafe {
            let _ = PlaySoundW(slot.as_ptr() as *const _, Default::default(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
        }
        Ok(())
    }
    fn stop(&self) {
        // Asking the system for silence opens its sound device; not without a reason.
        if TURN.load(Ordering::Acquire) > 0 {
            TURN.fetch_add(1, Ordering::AcqRel);
            drop(silence());
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn makes_wave_data() {
        // Machines without any voice are allowed; what a voice returns must be playable.
        for (text, code) in [("Hello", "en"), ("你好", "zh_cn")] {
            if let Some(d) = super::synthesize(text, code).unwrap() {
                assert!(d.starts_with(b"RIFF") && d.len() > 4000, "{code}: {} bytes", d.len());
                println!("{code}: {} bytes", d.len());
            }
        }
        assert!(super::synthesize("x", "xx").unwrap().is_none());
    }
    #[test]
    fn stopping_silences_a_voice_that_is_not_ready_yet() {
        use super::*;
        // Nothing but silence is played here, whatever the order of the calls.
        let t = std::thread::spawn(|| SystemSpeech.speak(" ", "en"));
        while TURN.load(Ordering::Acquire) == 0 {
            std::thread::yield_now();
        }
        SystemSpeech.stop();
        let _ = t.join().unwrap();
        assert!(PLAYING.lock().unwrap().is_empty());
    }
}
