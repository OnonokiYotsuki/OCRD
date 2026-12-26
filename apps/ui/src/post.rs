//! Results from worker threads, delivered to the window that asked for them.
use crate::win::WM_WAKE;
use ocrd_core::ports::HttpEvent;
use ocrd_win::work;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub enum Msg {
    Http(u64, HttpEvent),
    Script(u64, Result<String, String>),
    /// What a streaming plugin has so far.
    Partial(u64, String),
    Selection(Option<String>),
    /// Something went wrong in a side task such as reading aloud.
    Note(String),
    /// Chosen in a file dialog.
    File(std::path::PathBuf),
    Restored(Result<Box<ocrd_core::config::Config>, String>),
    /// Names of the backups on the server.
    Backups(Result<Vec<String>, String>),
    /// Languages the recognition of Windows knows.
    Languages(Vec<&'static str>),
    /// The id of a plugin that was just installed.
    Installed(Result<String, String>),
    /// Bytes of the models of a service that have arrived.
    Progress(String, u64),
    Fetched(String, Result<(), String>),
    /// A program chosen for an option: service, option, path.
    Chosen(String, String, String),
    /// Result of checking GitHub Releases for a newer version.
    UpdateChecked(Result<Option<ocrd_core::update::Release>, String>),
    /// Downloaded and total bytes of an update package.
    UpdateProgress(u64, u64),
    /// Path to an unpacked update ready to be applied, or an error.
    UpdateReady(Result<std::path::PathBuf, String>),
}

/// Clonable sender. Many messages in a row wake the window only once.
#[derive(Clone)]
pub struct Post {
    tx: Sender<Msg>,
    window: Arc<AtomicIsize>,
    pending: Arc<AtomicBool>,
}
pub struct Inbox {
    pub rx: Receiver<Msg>,
    pending: Arc<AtomicBool>,
}

pub fn pair() -> (Post, Inbox) {
    let (tx, rx) = channel();
    let pending = Arc::new(AtomicBool::new(false));
    (Post { tx, window: Default::default(), pending: pending.clone() }, Inbox { rx, pending })
}

impl Post {
    pub fn attach(&self, h: HWND) {
        self.window.store(h.0 as isize, Ordering::Release);
        self.pending.store(false, Ordering::Release);
        self.wake();
    }
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        self.wake();
    }
    fn wake(&self) {
        let h = self.window.load(Ordering::Acquire);
        if h != 0 && !self.pending.swap(true, Ordering::AcqRel) {
            unsafe {
                let _ = PostMessageW(Some(HWND(h as *mut _)), WM_WAKE, WPARAM(0), LPARAM(0));
            }
        }
    }
    /// Runs `f` on its own thread and posts what it returns.
    pub fn task(&self, f: impl FnOnce() -> Option<Msg> + Send + 'static) {
        let (me, f) = (self.clone(), Arc::new(Mutex::new(Some(f))));
        let run = move || {
            let f = f.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(m) = f.and_then(|f| f()) {
                me.send(m);
            }
        };
        // Without a thread it takes the window's own time, which beats an answer that never comes.
        if !work::spawn(run.clone()) {
            run();
        }
    }
}
impl Inbox {
    pub fn drain(&self) -> Vec<Msg> {
        self.pending.store(false, Ordering::Release);
        self.rx.try_iter().collect()
    }
}
