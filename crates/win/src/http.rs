//! WinHTTP client: system TLS, proxy settings, HTTP/2 and decompression without a bundled stack.
//! One short-lived thread per request. WinHTTP runs in its asynchronous mode, because only there
//! may a request be given up while it is on its way: whichever server does not answer, the thread
//! ends as soon as it is told to.
use crate::work::{self, Bell, Running, Stop};
use crate::{Wide, from_wide};
use ocrd_core::config::Proxy;
use ocrd_core::i18n::t;
use ocrd_core::ports::{Http, HttpEvent, HttpRequest};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::GetLastError;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::core::{PCWSTR, w};

/// A session or a connection. Neither is used by WinHTTP on its own account.
struct Handle(*mut c_void);
// SAFETY: WinHTTP allows all threads to use a session, and it is closed only when nobody has it.
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            let _ = unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

/// The news [`callback`] understands. Each flag has the value of the status it stands for.
const NEWS: u32 = WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE | WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE | WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE | WINHTTP_CALLBACK_STATUS_READ_COMPLETE | WINHTTP_CALLBACK_STATUS_REQUEST_ERROR | WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING;

/// What WinHTTP tells about one request, on whatever thread it likes.
struct Exchange {
    /// How the operation that was started last has ended: with a number, or with an error.
    done: Mutex<Option<Result<u32, u32>>>,
    /// The request is gone, and with it every use of our buffers.
    closed: AtomicBool,
    news: Bell,
}
impl Exchange {
    fn tell(&self, r: Result<u32, u32>) {
        *self.done.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
        self.news.ring();
    }
}

unsafe extern "system" fn callback(_: *mut c_void, context: usize, status: u32, info: *mut c_void, size: u32) {
    if context == 0 {
        return;
    }
    let raw = context as *const Exchange;
    if status == WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING {
        // SAFETY: takes back the share `Request::open` gave away. This is the last call there is.
        let x = unsafe { Arc::from_raw(raw) };
        x.closed.store(true, Ordering::Release);
        x.news.ring();
        return;
    }
    // SAFETY: WinHTTP holds a share until the call above.
    let x = unsafe { &*raw };
    match status {
        WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE | WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE => x.tell(Ok(0)),
        WINHTTP_CALLBACK_STATUS_READ_COMPLETE => x.tell(Ok(size)),
        // SAFETY: these two come with a number and with a WINHTTP_ASYNC_RESULT.
        WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE if !info.is_null() => x.tell(Ok(unsafe { *(info as *const u32) })),
        WINHTTP_CALLBACK_STATUS_REQUEST_ERROR if !info.is_null() => x.tell(Err(unsafe { (*(info as *const WINHTTP_ASYNC_RESULT)).dwError })),
        _ => {}
    }
}

enum Halt {
    Stopped,
    Failed(u32),
}
impl Halt {
    fn text(self, stage: &str) -> String {
        match self {
            Halt::Stopped => STOPPED.into(),
            Halt::Failed(code) if stage.is_empty() => message(code),
            Halt::Failed(code) => format!("{} ({stage})", message(code)),
        }
    }
}
/// The answer to a request that was given up. Nobody reads it.
const STOPPED: &str = "stopped";

/// One request. Its handle is used and closed by one thread only; others ask that thread to stop.
struct Request<'a> {
    handle: *mut c_void,
    exchange: Arc<Exchange>,
    stop: &'a Stop,
}
impl Request<'_> {
    fn open<'a>(connection: &Handle, method: &str, path: &str, flags: WINHTTP_OPEN_REQUEST_FLAGS, stop: &'a Stop) -> Result<Request<'a>, String> {
        unsafe {
            let handle = WinHttpOpenRequest(connection.0, Wide::new(method).ptr(), Wide::new(path).ptr(), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags);
            if handle.is_null() {
                return Err(Halt::Failed(GetLastError().0).text("open"));
            }
            let exchange = Arc::new(Exchange { done: Mutex::new(None), closed: AtomicBool::new(false), news: Bell::new(false) });
            // The share of WinHTTP, which it gives back when the handle is gone.
            let context = Arc::into_raw(exchange.clone());
            if let Err(e) = WinHttpSetOption(Some(handle), WINHTTP_OPTION_CONTEXT_VALUE, Some(&(context as usize).to_ne_bytes())) {
                let _ = WinHttpCloseHandle(handle);
                drop(Arc::from_raw(context));
                return Err(Halt::Failed(code(&e)).text("open"));
            }
            Ok(Request { handle, exchange, stop })
        }
    }
    fn context(&self) -> usize {
        Arc::as_ptr(&self.exchange) as usize
    }
    /// Starts one operation and waits for its end, or for the wish to stop.
    fn step(&self, start: impl FnOnce(*mut c_void) -> windows::core::Result<()>) -> Result<u32, Halt> {
        if self.stop.is_set() {
            return Err(Halt::Stopped);
        }
        start(self.handle).map_err(|e| Halt::Failed(code(&e)))?;
        loop {
            if let Some(r) = self.exchange.done.lock().unwrap_or_else(|e| e.into_inner()).take() {
                return r.map_err(Halt::Failed);
            }
            if self.stop.is_set() {
                return Err(Halt::Stopped);
            }
            work::wait([&self.exchange.news, self.stop.bell()], None);
        }
    }
}
impl Drop for Request<'_> {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.handle) };
        // Until WinHTTP says so, it may still read what we send and write to where we read.
        while !self.exchange.closed.load(Ordering::Acquire) {
            work::wait([&self.exchange.news], None);
        }
    }
}

pub type Sink = Arc<dyn Fn(u64, HttpEvent) + Send + Sync>;

/// More than that is no answer to anything a plugin or a service is asked.
pub const MOST: usize = 64 << 20;
/// The same for an answer that arrives bit by bit and is shown as it grows.
const STREAM: usize = 16 << 20;

#[derive(Clone)]
pub struct WinHttp {
    session: Arc<Handle>,
    login: Option<Arc<(String, String)>>,
    running: Running,
    sink: Sink,
}

/// Status, headers and body.
pub type Whole = (u16, Vec<(String, String)>, Vec<u8>);

impl WinHttp {
    /// `password` is the already unsealed proxy password.
    pub fn new(proxy: &Proxy, password: &str, sink: Sink) -> WinHttp {
        let address = Wide::new(proxy.address.trim().trim_start_matches("http://").trim_end_matches('/'));
        let bypass = Wide::new(&format!("<local>;localhost;127.0.0.1;{}", proxy.bypass));
        let custom = proxy.mode == "custom" && !proxy.address.trim().is_empty();
        let (kind, a, b) = match proxy.mode.as_str() {
            _ if custom => (WINHTTP_ACCESS_TYPE_NAMED_PROXY, address.ptr(), bypass.ptr()),
            "none" => (WINHTTP_ACCESS_TYPE_NO_PROXY, PCWSTR::null(), PCWSTR::null()),
            _ => (WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null()),
        };
        let session = unsafe { WinHttpOpen(w!("Mozilla/5.0 (Windows NT 10.0; Win64; x64)"), kind, a, b, WINHTTP_FLAG_ASYNC) };
        for (option, value) in [
            (WINHTTP_OPTION_DECOMPRESSION, WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE),
            (WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL, WINHTTP_PROTOCOL_FLAG_HTTP2),
            // One round trip less for every new connection to a server with TLS 1.2.
            (WINHTTP_OPTION_TLS_FALSE_START, 1),
        ] {
            unsafe {
                let _ = WinHttpSetOption(Some(session), option, Some(&value.to_le_bytes()));
            }
        }
        // Requests take it over. It is told about nothing else, so nothing is lost in between.
        unsafe { WinHttpSetStatusCallback(session, Some(callback), NEWS, 0) };
        let login = (custom && !proxy.user.is_empty()).then(|| Arc::new((proxy.user.clone(), password.to_string())));
        WinHttp { session: Arc::new(Handle(session)), login, running: Default::default(), sink }
    }

    /// Another client that uses the same connections. `running` is where its requests are listed.
    pub fn over(&self, sink: Sink, running: Running) -> WinHttp {
        WinHttp { session: self.session.clone(), login: self.login.clone(), running, sink }
    }
    /// Connects to a server (`https://host`), so that the next request finds the connection ready.
    /// All it is told is that somebody asks whether it has an icon.
    pub fn connect(&self, server: &str, stop: &Stop) {
        let r = HttpRequest { method: "HEAD".into(), url: format!("{server}/favicon.ico"), timeout_ms: 8_000, ..Default::default() };
        let _ = self.request(&r, stop, None, &mut |_| true);
    }

    /// Blocks until the answer is there or `stop` is set; `on` receives the status and pieces of the
    /// body and returns false when it has enough.
    pub fn fetch(&self, r: &HttpRequest, stop: &Stop, on: &mut dyn FnMut(HttpEvent) -> bool) -> Result<(), String> {
        self.request(r, stop, None, on)
    }

    fn request(&self, r: &HttpRequest, stop: &Stop, head: Option<&mut String>, on: &mut dyn FnMut(HttpEvent) -> bool) -> Result<(), String> {
        let (https, host, port, path) = split_url(&r.url).ok_or("invalid address")?;
        let length = u32::try_from(r.body.len()).map_err(|_| "too much to send")?;
        // WinHTTP writes to it while we wait, so it has to outlive the request: `h` goes first.
        let mut buf = vec![0u8; 16 << 10];
        let connection = Handle(unsafe { WinHttpConnect(self.session.0, Wide::new(&host).ptr(), port, 0) });
        if connection.0.is_null() {
            return Err(Halt::Failed(unsafe { GetLastError().0 }).text("connect"));
        }
        let flags = WINHTTP_FLAG_ESCAPE_DISABLE | if https { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let h = Request::open(&connection, &r.method, &path, flags, stop)?;
        unsafe {
            if r.method == "HEAD" {
                let _ = WinHttpSetOption(Some(h.handle), WINHTTP_OPTION_DISABLE_FEATURE, Some(&WINHTTP_DISABLE_REDIRECTS.to_le_bytes()));
            }
            let _ = WinHttpSetTimeouts(h.handle, 8_000, 8_000, 30_000, r.timeout_ms.clamp(1000, i32::MAX as u32) as i32);
            if let Some(l) = &self.login {
                for (option, v) in [(WINHTTP_OPTION_PROXY_USERNAME, &l.0), (WINHTTP_OPTION_PROXY_PASSWORD, &l.1)] {
                    let b: Vec<u8> = v.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
                    let _ = WinHttpSetOption(Some(h.handle), option, Some(&b));
                }
            }
            // A key that was copied with the end of its line would end the header too.
            let line = |s: &str| s.chars().filter(|c| !c.is_control()).collect::<String>();
            let headers: String = r.headers.iter().map(|(k, v)| format!("{}: {}\r\n", line(k), line(v))).collect();
            if !headers.is_empty() {
                let w: Vec<u16> = headers.encode_utf16().collect();
                WinHttpAddRequestHeaders(h.handle, &w, WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE).map_err(|e| Halt::Failed(code(&e)).text("headers"))?;
            }
            let body = (!r.body.is_empty()).then_some(r.body.as_ptr() as *const c_void);
            h.step(|x| WinHttpSendRequest(x, None, body, length, length, h.context())).map_err(|e| e.text(""))?;
            h.step(|x| WinHttpReceiveResponse(x, std::ptr::null_mut())).map_err(|e| e.text(""))?;
            let (mut status, mut size) = (0u32, 4u32);
            WinHttpQueryHeaders(h.handle, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut status as *mut u32 as *mut c_void), &mut size, std::ptr::null_mut()).map_err(|e| Halt::Failed(code(&e)).text("status"))?;
            if let Some(head) = head {
                let mut size = 0;
                let _ = WinHttpQueryHeaders(h.handle, WINHTTP_QUERY_RAW_HEADERS_CRLF, PCWSTR::null(), None, &mut size, std::ptr::null_mut());
                let mut raw = vec![0u16; size as usize / 2];
                if WinHttpQueryHeaders(h.handle, WINHTTP_QUERY_RAW_HEADERS_CRLF, PCWSTR::null(), Some(raw.as_mut_ptr() as *mut c_void), &mut size, std::ptr::null_mut()).is_ok() {
                    *head = String::from_utf16_lossy(&raw[..(size as usize / 2).min(raw.len())]);
                }
            }
            if !on(HttpEvent::Head(status as u16)) {
                return Ok(());
            }
            loop {
                // Ends as soon as something has arrived, which keeps streams responsive.
                let there = h.step(|x| WinHttpQueryDataAvailable(x, std::ptr::null_mut())).map_err(|e| e.text("read"))?;
                if there == 0 {
                    return Ok(());
                }
                let (to, want) = (buf.as_mut_ptr() as *mut c_void, (there as usize).min(buf.len()) as u32);
                let n = h.step(|x| WinHttpReadData(x, to, want, std::ptr::null_mut())).map_err(|e| e.text("read"))?;
                if n == 0 || !on(HttpEvent::Data(buf[..(n as usize).min(buf.len())].to_vec())) {
                    return Ok(());
                }
            }
        }
    }

    /// Collects a whole response: status and body, which may have up to `most` bytes.
    pub fn fetch_all(&self, r: &HttpRequest, most: usize, stop: &Stop) -> Result<(u16, Vec<u8>), String> {
        self.collect(r, most, stop, None)
    }

    /// Like [`WinHttp::fetch_all`], with the response headers.
    pub fn fetch_with_headers(&self, r: &HttpRequest, stop: &Stop) -> Result<Whole, String> {
        let mut head = String::new();
        let (status, body) = self.collect(r, MOST, stop, Some(&mut head))?;
        let headers = head.lines().skip(1).filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().into(), v.trim().into()));
        Ok((status, headers.collect(), body))
    }

    fn collect(&self, r: &HttpRequest, most: usize, stop: &Stop, head: Option<&mut String>) -> Result<(u16, Vec<u8>), String> {
        let (mut status, mut body) = (0, Vec::new());
        self.request(r, stop, head, &mut |e| {
            match e {
                HttpEvent::Head(s) => status = s,
                HttpEvent::Data(d) => body.extend(d),
                HttpEvent::End(_) => {}
            }
            body.len() <= most
        })?;
        // Half of it would look like a damaged answer.
        if body.len() > most { Err(t("The answer is too large.").into()) } else { Ok((status, body)) }
    }
}

impl Http for WinHttp {
    fn send(&self, id: u64, request: HttpRequest) {
        let stop = self.running.begin(id);
        let me = self.clone();
        let started = work::spawn(move || {
            // A server that never stops talking must not fill the memory.
            let mut room = Some(STREAM);
            let mut on = |e| {
                if let HttpEvent::Data(d) = &e {
                    room = room.and_then(|r| r.checked_sub(d.len()));
                }
                let go = !stop.is_set() && room.is_some();
                if go {
                    (me.sink)(id, e);
                }
                go
            };
            let result = match &request.program {
                Some(p) => crate::program::run(p, &request.body, request.timeout_ms, &stop, &mut on),
                None => me.fetch(&request, &stop, &mut on),
            };
            if !stop.is_set() {
                me.running.end(id);
                let result = if room.is_none() { Err(t("The answer is too large.").into()) } else { result };
                (me.sink)(id, HttpEvent::End(result));
            }
        });
        if !started {
            self.running.end(id);
            (self.sink)(id, HttpEvent::End(Err(t("The computer has no memory left for this.").into())));
        }
    }
    fn cancel(&self, id: u64) {
        self.running.cancel(id);
    }
}

/// The number of a system error.
fn code(e: &windows::core::Error) -> u32 {
    e.code().0 as u32 & 0xFFFF
}

fn split_url(url: &str) -> Option<(bool, String, u16, String)> {
    let (scheme, rest) = url.trim().split_once("://")?;
    let https = scheme.eq_ignore_ascii_case("https");
    if !https && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let cut = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(cut);
    let authority = authority.rsplit('@').next()?;
    let (host, port) = match authority.rsplit_once(':').filter(|(_, p)| !p.contains(']')) {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (authority, if https { 443 } else { 80 }),
    };
    let path = path.split('#').next()?;
    let path = if path.starts_with('/') { path.to_string() } else { format!("/{path}") };
    (!host.is_empty()).then(|| (https, host.to_string(), port, path))
}

/// WinHTTP's own message for its error range, the system's for everything else.
fn message(code: u32) -> String {
    use crate::sys::{FORMAT_MESSAGE_FROM_ANY, FormatMessageW};
    let mut b = [0u16; 400];
    let n = unsafe {
        let module = GetModuleHandleW(w!("winhttp.dll")).ok().map_or(std::ptr::null(), |m| m.0 as *const c_void);
        FormatMessageW(FORMAT_MESSAGE_FROM_ANY, module, code, 0, b.as_mut_ptr(), b.len() as u32, std::ptr::null())
    };
    if n == 0 { format!("network error {code}") } else { from_wide(&b).trim().to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::time::{Duration, Instant};

    #[test]
    fn urls() {
        assert_eq!(split_url("https://a.b/c?d=1#x"), Some((true, "a.b".into(), 443, "/c?d=1".into())));
        assert_eq!(split_url("http://127.0.0.1:8765"), Some((false, "127.0.0.1".into(), 8765, "/".into())));
        assert_eq!(split_url("https://a.b?x=1"), Some((true, "a.b".into(), 443, "/?x=1".into())));
        assert_eq!(split_url("ftp://a"), None);
    }

    #[test]
    fn talks_to_a_local_server() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut got = Vec::new();
            let mut b = [0; 4096];
            while !got.ends_with("你好".as_bytes()) {
                let n = s.read(&mut b).unwrap();
                got.extend(&b[..n]);
            }
            s.write_all(b"HTTP/1.1 201 Created\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n").unwrap();
            std::thread::sleep(std::time::Duration::from_millis(80));
            s.write_all(b"2\r\nde\r\n0\r\n\r\n").unwrap();
            String::from_utf8(got).unwrap()
        });
        let http = WinHttp::new(&Proxy { mode: "none".into(), ..Default::default() }, "", Arc::new(|_, _| {}));
        let req = HttpRequest { method: "POST".into(), url: format!("http://127.0.0.1:{port}/x?q=%20"), headers: vec![("X-Test".into(), "1".into()), ("X-Key".into(), "abc\r\nX-Other: 2\n".into())], body: "你好".into(), timeout_ms: 5000, ..Default::default() };
        let mut chunks = Vec::new();
        http.fetch(&req, &Stop::default(), &mut |e| { chunks.push(e); true }).unwrap();
        assert_eq!(chunks, vec![HttpEvent::Head(201), HttpEvent::Data(b"abc".to_vec()), HttpEvent::Data(b"de".to_vec())]);
        let got = server.join().unwrap();
        assert!(got.starts_with("POST /x?q=%20 HTTP/1.1\r\n") && got.contains("\r\nX-Test: 1\r\n") && got.contains("\r\nX-Key: abcX-Other: 2\r\n"), "{got}");
        let gone = HttpRequest { url: format!("http://127.0.0.1:{port}/"), method: "GET".into(), timeout_ms: 2000, ..Default::default() };
        assert!(!http.fetch_all(&gone, MOST, &Stop::default()).unwrap_err().is_empty());
    }

    /// What a server does to the first `n` who connect.
    fn server(n: usize, f: impl Fn(std::net::TcpStream) + Clone + Send + 'static) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let place = format!("127.0.0.1:{}", l.local_addr().unwrap().port());
        std::thread::spawn(move || {
            for s in l.incoming().take(n).flatten() {
                let f = f.clone();
                std::thread::spawn(move || f(s));
            }
        });
        place
    }
    /// Reads what is sent until the other side is gone.
    fn listen(mut s: std::net::TcpStream) {
        let mut b = [0; 4096];
        while matches!(s.read(&mut b), Ok(1..)) {}
    }
    fn client(sink: Sink) -> WinHttp {
        WinHttp::new(&Proxy { mode: "none".into(), ..Default::default() }, "", sink)
    }
    const SOON: Duration = Duration::from_secs(1);

    #[test]
    fn a_request_ends_when_it_is_told_to_whatever_the_server_does() {
        // Takes the request and says nothing; begins an answer and stops; does not even speak TLS.
        let mute = server(1, listen);
        let half = server(1, |mut s| {
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\nabc").unwrap();
            listen(s);
        });
        let no_tls = server(1, listen);
        let http = client(Arc::new(|_, _| {}));
        for (what, url, body) in [("mute", format!("http://{mute}/"), 0), ("half", format!("http://{half}/"), 0), ("no TLS", format!("https://{no_tls}/"), 100_000)] {
            let r = HttpRequest { method: "POST".into(), url, body: vec![b'x'; body], timeout_ms: 60_000, ..Default::default() };
            let (stop, http, other) = (Stop::default(), http.clone(), Stop::default());
            let (own, begun) = (stop.clone(), other.clone());
            let t = std::thread::spawn(move || {
                let r = http.fetch(&r, &own, &mut |_| { begun.set(); true });
                (r, Instant::now())
            });
            // Long enough to be right in the middle.
            other.pause(Duration::from_millis(150));
            assert!(!t.is_finished(), "{what}");
            let told = Instant::now();
            stop.set();
            let (r, ended) = t.join().unwrap();
            assert!(r.is_err() && ended.duration_since(told) < SOON, "{what}: {:?}", ended.duration_since(told));
            println!("{what}: {:?}", ended.duration_since(told));
        }
        // One that is told before it begins does not go out at all.
        let stop = Stop::default();
        stop.set();
        assert_eq!(http.fetch_all(&HttpRequest { method: "GET".into(), url: "http://127.0.0.1:9/".into(), ..Default::default() }, MOST, &stop), Err(STOPPED.into()));
    }

    #[test]
    fn a_server_that_never_stops_talking_is_hung_up_on() {
        let hung_up = Stop::default();
        let place = server(1, {
            let hung_up = hung_up.clone();
            move |mut s| {
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n");
                while s.write_all(&[b'x'; 64 << 10]).is_ok() {}
                hung_up.set();
            }
        });
        let (tx, rx) = std::sync::mpsc::channel();
        let http = client(Arc::new(move |_, e| drop(tx.send(e))));
        http.send(1, HttpRequest { method: "GET".into(), url: format!("http://{place}/"), timeout_ms: 5000, ..Default::default() });
        let mut size = 0;
        let end = loop {
            match rx.recv_timeout(Duration::from_secs(20)).unwrap() {
                HttpEvent::Data(d) => size += d.len(),
                HttpEvent::End(r) => break r,
                HttpEvent::Head(_) => {}
            }
        };
        assert!(end.is_err() && size <= STREAM && size > STREAM - (64 << 10), "{end:?} after {size}");
        assert!(!hung_up.pause(Duration::from_secs(5)), "still connected");
    }

    #[test]
    fn nothing_is_left_of_many_requests_that_were_given_up() {
        // Each is given up at another moment, some while they are being answered.
        const MANY: u64 = 120;
        let place = server(MANY as usize * 2, |mut s| {
            let mut b = [0; 4096];
            while matches!(s.read(&mut b), Ok(1..)) {
                std::thread::sleep(Duration::from_millis(3));
                if s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 40000\r\n\r\n").and_then(|_| s.write_all(&[b'x'; 40_000])).is_err() {
                    break;
                }
            }
        });
        let late = Arc::new(Mutex::new(Vec::new()));
        let gone = Arc::new(Mutex::new(std::collections::HashSet::new()));
        let http = client({
            let (late, gone) = (late.clone(), gone.clone());
            Arc::new(move |id, e| if gone.lock().unwrap().contains(&id) { late.lock().unwrap().push((id, e)) })
        });
        for id in 0..MANY {
            http.send(id, HttpRequest { method: "GET".into(), url: format!("http://{place}/{id}"), timeout_ms: 60_000, ..Default::default() });
            std::thread::sleep(Duration::from_micros(id * 131 % 7000));
            if id % 3 > 0 {
                http.cancel(id);
                // Events that were being delivered at that moment do not count.
                std::thread::sleep(Duration::from_micros(200));
                gone.lock().unwrap().insert(id);
            }
        }
        http.running.cancel_all();
        assert!(work::settled(Duration::from_secs(5)), "threads are left");
        assert!(late.lock().unwrap().is_empty(), "{:?}", late.lock().unwrap().len());
        // The session still works.
        let (status, body) = http.fetch_all(&HttpRequest { method: "GET".into(), url: format!("http://{place}/"), timeout_ms: 5000, ..Default::default() }, MOST, &Stop::default()).unwrap();
        assert_eq!((status, body.len()), (200, 40_000));
        // Half an answer is none.
        assert!(http.fetch_all(&HttpRequest { method: "GET".into(), url: format!("http://{place}/"), timeout_ms: 5000, ..Default::default() }, 30_000, &Stop::default()).is_err());
    }

    #[test]
    fn errors_have_words() {
        let http = client(Arc::new(|_, _| {}));
        let ask = |url: &str| http.fetch_all(&HttpRequest { method: "GET".into(), url: url.into(), timeout_ms: 1000, ..Default::default() }, MOST, &Stop::default()).unwrap_err();
        let mute = server(1, listen);
        let started = Instant::now();
        let late = ask(&format!("http://{mute}/"));
        assert!(!late.contains("network error") && started.elapsed() < Duration::from_secs(20), "{late}");
        assert_ne!(late, ask("http://127.0.0.1:9/"));
        assert_eq!(ask("nonsense"), "invalid address");
    }
}
