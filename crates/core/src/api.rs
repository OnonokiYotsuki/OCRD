//! The local HTTP interface other tools use to drive ocrd, compatible with the original routes.
use crate::protocol::Command;

const MAX: usize = 1 << 20;

#[derive(Debug, PartialEq)]
pub struct Reply {
    pub status: u16,
    pub body: &'static str,
    pub command: Option<Command>,
}
impl Reply {
    pub fn to_bytes(&self) -> Vec<u8> {
        let reason = match self.status {
            200 => "OK",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            _ => "Payload Too Large",
        };
        format!("HTTP/1.1 {} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", self.status, self.body.len(), self.body).into_bytes()
    }
}
fn reply(status: u16, body: &'static str) -> Option<Reply> {
    Some(Reply { status, body, command: None })
}

/// Parses a buffered request; `None` means more bytes are needed.
///
/// Web pages can reach localhost too, so anything that carries an `Origin` or that was not
/// addressed to the loopback name (DNS rebinding) is refused. A picture in a page is asked for
/// without an `Origin`, but browsers say where such a request comes from; `none` is the address bar.
pub fn handle(buf: &[u8]) -> Option<Reply> {
    let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
        return if buf.len() > 16 << 10 { reply(413, "headers too large") } else { None };
    };
    let head = String::from_utf8_lossy(&buf[..end]);
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (_, target) = (first.next(), first.next().unwrap_or_default());
    let (mut length, mut host, mut origin) = (0usize, String::new(), false);
    for (k, v) in lines.filter_map(|l| l.split_once(':')) {
        match k.to_ascii_lowercase().as_str() {
            "content-length" => match v.trim().parse() {
                Ok(n) => length = n,
                Err(_) => return reply(400, "bad content-length"),
            },
            "host" => host = v.trim().to_ascii_lowercase(),
            "origin" => origin = true,
            "sec-fetch-site" => origin |= v.trim() != "none",
            _ => {}
        }
    }
    let name = host.rsplit_once(':').map_or(host.as_str(), |(h, _)| h);
    if origin || !["127.0.0.1", "localhost", ""].contains(&name) {
        return reply(403, "browser requests are not allowed");
    }
    if length > MAX {
        return reply(413, "body too large");
    }
    let body = &buf[end + 4..];
    if body.len() < length {
        return None;
    }
    let command = match target.split('?').next().unwrap_or_default() {
        "/" | "/translate" => {
            let text = String::from_utf8_lossy(&body[..length]).trim().to_string();
            if text.is_empty() {
                return reply(400, "empty text");
            }
            Command::Text { text }
        }
        "/config" => Command::Settings,
        "/selection_translate" => Command::Selection,
        "/input_translate" => Command::Input,
        "/ocr_recognize" => Command::CaptureText,
        "/ocr_translate" => Command::CaptureTranslate,
        _ => return reply(404, "unknown route"),
    };
    Some(Reply { status: 200, body: "ok", command: Some(command) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &str) -> (u16, Option<Command>) {
        let r = handle(s.as_bytes()).expect("complete");
        (r.status, r.command)
    }

    #[test]
    fn routes() {
        assert_eq!(run("GET /selection_translate HTTP/1.1\r\nHost: 127.0.0.1:60828\r\n\r\n"), (200, Some(Command::Selection)));
        assert_eq!(run("GET /ocr_translate?screenshot=true HTTP/1.1\r\n\r\n"), (200, Some(Command::CaptureTranslate)));
        assert_eq!(run("POST /translate HTTP/1.1\r\nContent-Length: 6\r\n\r\n你好"), (200, Some(Command::Text { text: "你好".into() })));
        assert_eq!(run("GET /nope HTTP/1.1\r\n\r\n").0, 404);
    }

    #[test]
    fn waits_for_the_whole_request() {
        assert_eq!(handle(b"POST / HTTP/1.1\r\nContent-Le"), None);
        assert_eq!(handle(b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\nabc"), None);
    }

    #[test]
    fn refuses_browsers_and_floods() {
        assert_eq!(run("POST / HTTP/1.1\r\nHost: localhost:1\r\nOrigin: https://evil.test\r\nContent-Length: 1\r\n\r\na").0, 403);
        assert_eq!(run("GET /input_translate HTTP/1.1\r\nHost: evil.test\r\n\r\n").0, 403);
        assert_eq!(run("GET /ocr_translate HTTP/1.1\r\nHost: 127.0.0.1:1\r\nSec-Fetch-Site: cross-site\r\nSec-Fetch-Dest: image\r\n\r\n").0, 403);
        assert_eq!(run("GET /ocr_translate HTTP/1.1\r\nHost: 127.0.0.1:1\r\nSec-Fetch-Site: none\r\n\r\n").0, 200);
        assert_eq!(run("POST / HTTP/1.1\r\nContent-Length: 99999999\r\n\r\n").0, 413);
        assert_eq!(handle(&vec![b'a'; 20 << 10]).unwrap().status, 413);
    }
}
