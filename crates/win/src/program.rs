//! Programs on this computer that answer like a service: recognition engines the user has
//! installed, and plugins written in any language. Such a program gets its input, prints its
//! answer and ends; nothing of it stays behind, not even when it starts others or hangs.
use crate::work::{self, Bell, Stop};
use ocrd_core::i18n::t;
use ocrd_core::ports::{HttpEvent, PICTURE, Program};
use std::ffi::c_void;
use std::io::{Read, Write};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread::{Scope, ScopedJoinHandle};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Globalization::{CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar};
use windows::Win32::System::JobObjects::*;

/// Where a program is. See [`Program::names`].
pub fn find(names: &[String], dir: &str) -> Option<PathBuf> {
    names.iter().map(|n| expand(n)).find_map(|n| {
        if n.trim().is_empty() {
            return None;
        }
        let with_ending = |p: PathBuf| {
            // A file without an ending is a script for other systems, as npm puts next to the real one.
            let ends = if p.extension().is_some() { vec![p.clone()] } else { ["exe", "cmd", "bat"].iter().map(|e| p.with_extension(e)).collect() };
            ends.into_iter().find(|p| p.is_file())
        };
        let path = Path::new(&n);
        if path.is_absolute() {
            return with_ending(path.into());
        }
        let own = (!dir.is_empty()).then(|| with_ending(Path::new(dir).join(path))).flatten();
        own.or_else(|| std::env::split_paths(&std::env::var_os("PATH")?).filter(|d| !d.as_os_str().is_empty()).find_map(|d| with_ending(d.join(path))))
    })
}

/// Puts in the variables of the environment.
fn expand(s: &str) -> String {
    let mut out = String::new();
    let mut parts = s.split('%');
    out.push_str(parts.next().unwrap_or_default());
    while let Some(name) = parts.next() {
        match (std::env::var(name), parts.next()) {
            (Ok(v), Some(rest)) => out.push_str(&(v + rest)),
            (_, rest) => out.push_str(&format!("%{name}{}", rest.map_or(String::new(), |r| format!("%{r}")))),
        }
    }
    out
}

/// Everything that is started in it ends with it.
struct Group(HANDLE);
// SAFETY: any thread may use the handle of a job, which is closed when nobody has it any more.
unsafe impl Send for Group {}
unsafe impl Sync for Group {}
impl Group {
    fn new() -> Option<Group> {
        unsafe {
            let g = Group(CreateJobObjectW(None, None).ok()?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(g.0, JobObjectExtendedLimitInformation, &limits as *const _ as *const c_void, size_of_val(&limits) as u32).ok()?;
            Some(g)
        }
    }
    fn end(&self) {
        let _ = unsafe { TerminateJobObject(self.0, 1) };
    }
}
impl Drop for Group {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Runs something beside the caller. `None`, without having run it, if the system has no thread left.
fn beside<'s, T: Send + 's>(s: &'s Scope<'s, '_>, f: impl FnOnce() -> T + Send + 's) -> Option<ScopedJoinHandle<'s, T>> {
    std::thread::Builder::new().spawn_scoped(s, f).ok()
}

/// A program that was started, with whatever it starts itself. Nothing of that outlives this.
pub struct Helper {
    pub child: Child,
    group: Group,
}
impl Helper {
    /// Without a window of its own.
    pub fn start(c: &mut Command) -> Result<Helper, String> {
        const NO_WINDOW: u32 = 0x0800_0000;
        let name = c_name(c.get_program());
        // First the group: a program that cannot be ended must not run.
        let group = Group::new().ok_or_else(|| format!("{name}: {}", std::io::Error::last_os_error()))?;
        let mut child = c.creation_flags(NO_WINDOW).spawn().map_err(|e| format!("{name}: {e}"))?;
        let joined = unsafe { AssignProcessToJobObject(group.0, HANDLE(child.as_raw_handle())) };
        // One that has ended already cannot join, and need not.
        if let Err(e) = joined.or_else(|e| if matches!(child.try_wait(), Ok(Some(_))) { Ok(()) } else { Err(e) }) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{name}: {}", e.message()));
        }
        Ok(Helper { child, group })
    }
    /// Runs `f`, which talks to the program. The program is ended when nobody waits for it any more
    /// or the time is up, which also brings `f` to its end. Returns whether the time was up.
    pub fn attend<R>(&mut self, time: Duration, stop: &Stop, f: impl FnOnce(&mut Child, &(dyn Fn() + Sync)) -> R) -> (R, bool) {
        let (over, bell) = (AtomicBool::new(false), Bell::new(true));
        let group = &self.group;
        std::thread::scope(|s| {
            let watcher = beside(s, || {
                let until = Instant::now() + time;
                loop {
                    let left = until.saturating_duration_since(Instant::now());
                    if over.load(Ordering::Acquire) {
                        return false;
                    }
                    if stop.is_set() || left.is_zero() {
                        group.end();
                        return !stop.is_set();
                    }
                    work::wait([&bell, stop.bell()], Some(left));
                }
            });
            // Nothing runs that nobody can end.
            if watcher.is_none() {
                group.end();
            }
            let r = f(&mut self.child, &|| group.end());
            over.store(true, Ordering::Release);
            bell.ring();
            (r, watcher.and_then(|w| w.join().ok()).unwrap_or(false))
        })
    }
}
fn c_name(program: &std::ffi::OsStr) -> String {
    Path::new(program).file_name().unwrap_or(program).to_string_lossy().into_owned()
}

/// More than any answer needs. A program that goes on printing is ended.
const MOST: usize = 32 << 20;

pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}
/// Runs a program to its end and collects what it prints.
pub fn output(c: &mut Command, time: Duration, stop: &Stop) -> Result<Output, String> {
    let mut helper = Helper::start(c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()))?;
    let ((stdout, stderr, status), late) = helper.attend(time, stop, |child, end| {
        let (out, err) = (child.stdout.take(), child.stderr.take());
        let (out, err) = std::thread::scope(|s| {
            let other = beside(s, || all(err, end));
            if other.is_none() {
                end();
            }
            (all(out, end), other.and_then(|t| t.join().ok()).flatten())
        });
        (out, err, child.wait())
    });
    if stop.is_set() {
        return Err("stopped".into());
    }
    if late {
        return Err(t("The program took too long.").into());
    }
    let (Some(stdout), Some(stderr)) = (stdout, stderr) else { return Err(t("The answer is too large.").into()) };
    Ok(Output { stdout: decode(&stdout), stderr: decode(&stderr), code: status.ok().and_then(|s| s.code()).unwrap_or(-1) })
}
/// Everything there is to read. `None` if that is too much, and then the program is ended.
fn all(from: Option<impl Read>, end: &(dyn Fn() + Sync)) -> Option<Vec<u8>> {
    let mut got = Vec::new();
    if let Some(from) = from {
        let _ = from.take(MOST as u64 + 1).read_to_end(&mut got);
    }
    if got.len() > MOST {
        end();
        return None;
    }
    Some(got)
}

/// The picture as a file, for programs that want one.
struct Shown(PathBuf);
impl Drop for Shown {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
impl Shown {
    fn new(png: &[u8]) -> std::io::Result<Shown> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let f = Shown(std::env::temp_dir().join(format!("ocrd-{}-{}.png", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed))));
        std::fs::write(&f.0, png)?;
        Ok(f)
    }
}

/// Text in UTF-8, or in the code page that older programs use.
fn decode(b: &[u8]) -> String {
    if let Ok(s) = std::str::from_utf8(b) {
        return s.into();
    }
    unsafe {
        let mut w = vec![0u16; b.len()];
        let n = MultiByteToWideChar(CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), b, Some(&mut w));
        String::from_utf16_lossy(&w[..n.max(0) as usize])
    }
}

/// Hands text on as soon as it is certain in which encoding it is.
#[derive(Default)]
struct Decoder {
    rest: Vec<u8>,
    old: bool,
}
impl Decoder {
    fn push(&mut self, b: &[u8], end: bool) -> Vec<u8> {
        self.rest.extend(b);
        if !self.old {
            match std::str::from_utf8(&self.rest) {
                Ok(_) => return std::mem::take(&mut self.rest),
                // Cut in the middle of a character.
                Err(e) if e.error_len().is_none() && !end => {
                    let tail = self.rest.split_off(e.valid_up_to());
                    return std::mem::replace(&mut self.rest, tail);
                }
                Err(_) => self.old = true,
            }
        }
        let n = if end { self.rest.len() } else { self.rest.iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1) };
        let tail = self.rest.split_off(n);
        decode(&std::mem::replace(&mut self.rest, tail)).into_bytes()
    }
}

/// Blocks until the program has ended. `on` receives what it prints and returns false to stop it.
pub fn run(p: &Program, input: &[u8], timeout_ms: u32, stop: &Stop, on: &mut dyn FnMut(HttpEvent) -> bool) -> Result<(), String> {
    let shown = p.names.first().map_or("", String::as_str);
    let exe = find(&p.names, &p.dir).ok_or_else(|| t("The program was not found: {}").replace("{}", shown))?;
    let picture = if p.picture.is_empty() { None } else { Some(Shown::new(&p.picture).map_err(|e| e.to_string())?) };
    let path = picture.as_ref().map_or(String::new(), |f| f.0.to_string_lossy().into_owned());
    let mut c = Command::new(&exe);
    c.args(p.args.iter().map(|a| a.replace(PICTURE, &path))).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // Python would otherwise print in the code page of the system.
    c.env("PYTHONUTF8", "1").env("PYTHONIOENCODING", "utf-8").envs(p.env.iter().map(|(k, v)| (k, v)));
    // Many programs look for their files where they are started.
    if let Some(d) = Some(Path::new(&p.dir)).filter(|d| d.is_dir()).or(exe.parent()) {
        c.current_dir(d);
    }
    let mut helper = Helper::start(&mut c)?;
    let input = if picture.is_some() { String::from_utf8_lossy(input).replace(PICTURE, &path.replace('\\', "/")).into_bytes() } else { input.to_vec() };
    let ((go, printed, complaints, status), late) = helper.attend(Duration::from_millis(timeout_ms as u64), stop, |child, end| {
        let (stdin, stdout, stderr) = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        std::thread::scope(|s| {
            let told = beside(s, move || {
                // A program that does not read its input closes it; that is its own business.
                if let Some(mut to) = stdin {
                    let _ = to.write_all(&input);
                }
            });
            let complaints = beside(s, move || {
                let (mut all, mut b) = (Vec::new(), [0; 4096]);
                let Some(mut from) = stderr else { return String::new() };
                while let Ok(n @ 1..) = from.read(&mut b) {
                    all.extend(&b[..n]);
                    // Only the end says what went wrong.
                    all.drain(..all.len().saturating_sub(16 << 10));
                }
                decode(&all)
            });
            if told.is_none() || complaints.is_none() {
                end();
            }
            let (mut decoder, mut b, mut printed, mut size) = (Decoder::default(), vec![0; 16 << 10], String::new(), 0);
            let (mut go, mut from) = (true, stdout);
            loop {
                let n = from.as_mut().map_or(0, |f| f.read(&mut b).unwrap_or(0));
                let text = decoder.push(&b[..n], n == 0);
                size += n;
                if !text.is_empty() {
                    if printed.len() < 2000 {
                        printed.push_str(&String::from_utf8_lossy(&text));
                    }
                    if go && printed.len() == text.len() {
                        go = on(HttpEvent::Head(200));
                    }
                    go = go && on(HttpEvent::Data(text));
                }
                if n == 0 || !go || size > MOST {
                    break;
                }
            }
            if !go || size > MOST {
                end();
            }
            let status = child.wait();
            // Something it has started may hold on to its output.
            end();
            (go.then_some(size <= MOST), printed, complaints.and_then(|t| t.join().ok()).unwrap_or_default(), status)
        })
    });
    match go {
        // Whoever asked has enough.
        None => return Ok(()),
        Some(false) => return Err(t("The answer is too large.").into()),
        Some(true) => {}
    }
    if late {
        return Err(t("The program took too long.").into());
    }
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => {
            let said = [complaints.trim(), printed.trim()].into_iter().find(|s| !s.is_empty()).unwrap_or_default();
            let tail: Vec<&str> = said.lines().rev().filter(|l| !l.trim().is_empty()).take(4).collect();
            let code = s.code().unwrap_or(-1);
            let what = t("{} ended with error {}").replacen("{}", &c_name(exe.as_os_str()), 1).replacen("{}", &code.to_string(), 1);
            Err(format!("{what}\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")).trim().into())
        }
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(line: &str) -> Program {
        Program { names: vec!["no-such-program".into(), "%SystemRoot%\\System32\\cmd.exe".into()], args: vec!["/d".into(), "/c".into(), line.into()], ..Default::default() }
    }
    fn ask(p: &Program, input: &str, ms: u32) -> (String, Result<(), String>) {
        let mut out = vec![];
        let r = run(p, input.as_bytes(), ms, &Stop::default(), &mut |e| { if let HttpEvent::Data(d) = e { out.extend(d) }; true });
        (String::from_utf8(out).unwrap().replace('\r', ""), r)
    }

    #[test]
    fn programs_answer_or_say_what_went_wrong() {
        // findstr repeats its input.
        let echo = Program { names: vec!["findstr".into()], args: vec!["^".into()], ..Default::default() };
        assert_eq!(ask(&echo, "你好\nworld\n", 9000), ("你好\nworld\n".into(), Ok(())));
        let (out, r) = ask(&cmd("echo half& echo broken 1>&2& exit 3"), "", 9000);
        assert_eq!(out, "half\n");
        let e = r.unwrap_err();
        assert!(e.contains("cmd.exe") && e.contains('3') && e.contains("broken") && !e.contains("half"), "{e}");
        let gone = Program { names: vec!["no-such-program".into()], ..Default::default() };
        assert!(ask(&gone, "", 9000).1.unwrap_err().contains("no-such-program"));
    }
    #[test]
    fn a_program_that_hangs_is_ended_with_all_it_started() {
        let t = Instant::now();
        let r = ask(&cmd("ping -n 30 127.0.0.1"), "", 400).1;
        assert!(r.is_err() && t.elapsed() < Duration::from_secs(5), "{r:?} {:?}", t.elapsed());
    }
    #[test]
    fn pictures_become_files_for_a_moment() {
        let p = Program { args: vec!["/d".into(), "/c".into(), "type".into(), PICTURE.into()], picture: b"PNG!".to_vec(), ..cmd("") };
        assert_eq!(ask(&p, "", 9000).0, "PNG!");
        assert!(std::fs::read_dir(std::env::temp_dir()).unwrap().flatten().all(|f| !f.file_name().to_string_lossy().starts_with(&format!("ocrd-{}-", std::process::id()))));
    }
    #[test]
    fn old_encodings_and_cut_characters() {
        let mut d = Decoder::default();
        let s = "你好".as_bytes();
        assert_eq!((d.push(&s[..4], false), d.push(&s[4..], false), d.push(b"", true)), ("你".as_bytes().to_vec(), "好".as_bytes().to_vec(), vec![]));
        assert_eq!(expand("%SystemRoot%\\x 100% %NOPE_NOPE%"), format!("{}\\x 100% %NOPE_NOPE%", std::env::var("SystemRoot").unwrap()));
    }
    /// Whether a process that was started with this in its command line still runs.
    fn alive(mark: &str) -> bool {
        let list = Command::new("wmic").args(["process", "where", "name='PING.EXE'", "get", "commandline"]).output();
        match list {
            Ok(o) if o.status.success() => decode(&o.stdout).contains(mark),
            // Newer systems come without wmic.
            _ => {
                let o = Command::new("powershell").args(["-NoProfile", "-Command", "(Get-CimInstance Win32_Process -Filter \"name='PING.EXE'\").CommandLine"]).output().unwrap();
                decode(&o.stdout).contains(mark)
            }
        }
    }
    #[test]
    fn being_told_to_stop_ends_a_program_at_once_with_all_it_started() {
        // A shell in a shell; only the innermost program runs for long. The size marks it as ours.
        let mark = format!("-l {}", 1000 + std::process::id() % 50_000);
        let line = format!("cmd /c ping -n 60 {mark} 127.0.0.1");
        let (stop, other) = (Stop::default(), Stop::default());
        let (own, begun) = (stop.clone(), other.clone());
        let t = std::thread::spawn(move || (run(&cmd(&line), b"", 60_000, &own, &mut |_| { begun.set(); true }), Instant::now()));
        other.pause(Duration::from_secs(5));
        assert!(!t.is_finished() && alive(&mark));
        let told = Instant::now();
        stop.set();
        let (_, ended) = t.join().unwrap();
        assert!(ended.duration_since(told) < Duration::from_secs(1), "{:?}", ended.duration_since(told));
        assert!(!alive(&mark));
    }
    #[test]
    fn output_is_collected_within_limits() {
        let shell = |line: &str| {
            let mut c = Command::new("cmd");
            c.args(["/d", "/c", line]);
            c
        };
        let soon = Duration::from_secs(20);
        let o = output(&mut shell("echo hi& echo no 1>&2& exit 3"), soon, &Stop::default()).unwrap();
        assert_eq!((o.stdout.trim(), o.stderr.trim(), o.code), ("hi", "no", 3));
        let started = Instant::now();
        assert!(output(&mut shell("cmd /c ping -n 60 127.0.0.1"), Duration::from_millis(300), &Stop::default()).is_err() && started.elapsed() < Duration::from_secs(5));
        // Something that never stops talking.
        let started = Instant::now();
        assert!(output(&mut shell("for /l %i in (0,0,1) do @type %SystemRoot%\\System32\\shell32.dll"), Duration::from_secs(60), &Stop::default()).is_err() && started.elapsed() < Duration::from_secs(30));
        assert!(output(&mut Command::new("no-such-program"), soon, &Stop::default()).err().unwrap().contains("no-such-program"));
    }
}
