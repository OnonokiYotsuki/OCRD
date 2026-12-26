//! Work in the background: a signal that ends it early, and a count of what is still running, so
//! that a process knows when nothing of a closed window is left.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_FAILED};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Wakes a thread that waits. What has happened is always written down somewhere else.
pub(crate) struct Bell(HANDLE);
// SAFETY: events are made to be used by several threads, and the handle is closed only once
// nobody has the bell any more.
unsafe impl Send for Bell {}
unsafe impl Sync for Bell {}
impl Bell {
    /// `stays` for one that goes on ringing for everybody who comes later.
    pub fn new(stays: bool) -> Bell {
        Bell(unsafe { CreateEventW(None, stays, false, None) }.unwrap_or_default())
    }
    pub fn ring(&self) {
        let _ = unsafe { SetEvent(self.0) };
    }
}
impl Drop for Bell {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
}

/// Returns when one of the bells rings, when the time is up, and now and then for no reason:
/// whoever waits looks for itself what has happened.
pub(crate) fn wait<const N: usize>(bells: [&Bell; N], time: Option<Duration>) {
    // Rounded up, or the last part of a millisecond would be spent going in circles.
    let ms = time.map_or(INFINITE, |t| t.as_micros().div_ceil(1000).min(INFINITE as u128 - 1) as u32);
    if unsafe { WaitForMultipleObjects(&bells.map(|b| b.0), false, ms) } == WAIT_FAILED {
        // The system had no event left for one of them. Slower, but nothing is missed.
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Tells work in the background that nobody needs its result any more. It is noticed at once, even
/// by a thread that is waiting for a server or a program.
#[derive(Clone)]
pub struct Stop(Arc<(AtomicBool, Bell)>);
impl Default for Stop {
    fn default() -> Stop {
        Stop(Arc::new((AtomicBool::new(false), Bell::new(true))))
    }
}
impl Stop {
    pub fn set(&self) {
        self.0.0.store(true, Ordering::Release);
        self.0.1.ring();
    }
    pub fn is_set(&self) -> bool {
        self.0.0.load(Ordering::Acquire)
    }
    /// Sleeps for that long, or until there is no reason to go on. Returns whether there is one.
    pub fn pause(&self, time: Duration) -> bool {
        let until = Instant::now() + time;
        while !self.is_set() {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return true;
            }
            wait([self.bell()], Some(left));
        }
        false
    }
    pub(crate) fn bell(&self) -> &Bell {
        &self.0.1
    }
}

/// What is on its way for one window, by the number of the request.
#[derive(Clone, Default)]
pub struct Running(Arc<Mutex<HashMap<u64, Stop>>>);
impl Running {
    pub fn begin(&self, id: u64) -> Stop {
        let stop = Stop::default();
        if let Some(old) = lock(&self.0).insert(id, stop.clone()) {
            old.set();
        }
        stop
    }
    /// Forgets one that has come to its end.
    pub fn end(&self, id: u64) {
        lock(&self.0).remove(&id);
    }
    pub fn cancel(&self, id: u64) {
        if let Some(stop) = lock(&self.0).remove(&id) {
            stop.set();
        }
    }
    /// Returns whether there was anything to cancel.
    pub fn cancel_all(&self) -> bool {
        let all = std::mem::take(&mut *lock(&self.0));
        all.values().for_each(Stop::set);
        !all.is_empty()
    }
}

static AT_WORK: Mutex<usize> = Mutex::new(0);
static ENDED: Condvar = Condvar::new();

struct Busy;
impl Busy {
    fn new() -> Busy {
        *lock(&AT_WORK) += 1;
        Busy
    }
}
impl Drop for Busy {
    fn drop(&mut self) {
        *lock(&AT_WORK) -= 1;
        ENDED.notify_all();
    }
}

/// Runs something on a thread of its own that [`settled`] knows about. Returns false, without
/// having run it, if the system has no thread left.
pub fn spawn(f: impl FnOnce() + Send + 'static) -> bool {
    let busy = Busy::new();
    let run = move || {
        let _busy = busy;
        f();
    };
    std::thread::Builder::new().spawn(run).is_ok()
}

/// Waits until everything started with [`spawn`] has ended, but not longer than that.
pub fn settled(patience: Duration) -> bool {
    let (left, _) = ENDED.wait_timeout_while(lock(&AT_WORK), patience, |n| *n > 0).unwrap_or_else(|e| e.into_inner());
    *left == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stop_wakes_whoever_waits() {
        let stop = Stop::default();
        assert!(stop.pause(Duration::from_millis(5)));
        let (other, started) = (stop.clone(), Instant::now());
        let t = std::thread::spawn(move || other.pause(Duration::from_secs(20)));
        std::thread::sleep(Duration::from_millis(20));
        stop.set();
        assert!(!t.join().unwrap() && started.elapsed() < Duration::from_secs(2));
        // It stays set for those who come later.
        assert!(!stop.pause(Duration::from_secs(20)) && started.elapsed() < Duration::from_secs(2));
    }
    #[test]
    fn requests_are_cancelled_one_by_one_or_together() {
        let r = Running::default();
        let (a, b, c) = (r.begin(1), r.begin(2), r.begin(3));
        r.cancel(1);
        r.end(2);
        assert!(a.is_set() && !b.is_set() && !c.is_set());
        // A number that is used again takes the place of the old request.
        let d = r.begin(3);
        assert!(c.is_set() && !d.is_set());
        assert!(r.cancel_all() && d.is_set() && !b.is_set() && !r.cancel_all());
    }
}
