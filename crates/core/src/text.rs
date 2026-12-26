//! Codecs and text clean-up shared by the providers and the UI.

pub fn url_encode(s: &[u8]) -> String {
    let mut o = String::with_capacity(s.len() * 2);
    for &c in s {
        if c.is_ascii_alphanumeric() || b"-_.~".contains(&c) {
            o.push(c as char);
        } else {
            o.push('%');
            o.push(char::from(b"0123456789ABCDEF"[(c >> 4) as usize]));
            o.push(char::from(b"0123456789ABCDEF"[(c & 15) as usize]));
        }
    }
    o
}

pub fn hex(b: &[u8]) -> String {
    b.iter().flat_map(|c| [b"0123456789abcdef"[(c >> 4) as usize] as char, b"0123456789abcdef"[(c & 15) as usize] as char]).collect()
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(b: &[u8]) -> String {
    let mut o = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            o.push(if i <= c.len() { B64[(v >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    o
}

pub fn unbase64(s: &str) -> Vec<u8> {
    let (mut v, mut bits, mut o) = (0u32, 0, Vec::with_capacity(s.len() * 3 / 4));
    for c in s.bytes() {
        let d = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        v = v << 6 | d as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            o.push((v >> bits) as u8);
        }
    }
    o
}

pub fn html_unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.into();
    }
    [("&quot;", "\""), ("&#39;", "'"), ("&#x27;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&nbsp;", " "), ("&amp;", "&")]
        .iter()
        .fold(s.to_string(), |s, (a, b)| s.replace(a, b))
}

pub fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF)
}

/// Appends the next line of a paragraph: undoes hyphenation and puts no space between CJK characters.
pub fn glue(out: &mut String, line: &str) {
    let Some(next) = line.chars().next() else { return };
    let mut back = out.chars().rev();
    if let Some(prev) = back.next() {
        if prev == '-' && back.next().is_some_and(char::is_alphabetic) && next.is_lowercase() {
            out.pop();
        } else if !(is_cjk(prev) && is_cjk(next)) {
            out.push(' ');
        }
    }
    out.push_str(line);
}

/// SHA-256 in hexadecimal digits.
pub fn sha256_of(mut from: impl std::io::Read) -> std::io::Result<String> {
    use sha2::Digest;
    let (mut h, mut b) = (sha2::Sha256::new(), vec![0; 1 << 16]);
    loop {
        match from.read(&mut b)? {
            0 => return Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            n => h.update(&b[..n]),
        }
    }
}

/// Splits a command line: spaces separate, double quotes keep together.
pub fn words(s: &str) -> Vec<String> {
    let (mut out, mut word, mut quoted, mut open) = (vec![], String::new(), false, false);
    for c in s.chars() {
        match c {
            '"' => (quoted, open) = (!quoted, true),
            c if c.is_whitespace() && !quoted => {
                if open || !word.is_empty() {
                    out.push(std::mem::take(&mut word));
                }
                open = false;
            }
            c => word.push(c),
        }
    }
    if open || !word.is_empty() {
        out.push(word);
    }
    out
}

/// Joins all lines; only blank lines keep paragraphs apart.
pub fn join_lines(s: &str) -> String {
    let lines: Vec<&str> = s.lines().map(str::trim).collect();
    let paragraphs = lines.split(|l| l.is_empty()).filter(|b| !b.is_empty()).map(|b| {
        let mut out = String::new();
        b.iter().for_each(|l| glue(&mut out, l));
        out
    });
    paragraphs.collect::<Vec<_>>().join("\n\n")
}

/// Recognised text from CJK engines comes with a space between every glyph; drop those only.
/// Recognition finds only some of the thin gaps between Chinese and Latin words. Text is set one
/// way or the other, so a single gap in a line means that there are gaps everywhere.
pub fn even_gaps(line: &str) -> String {
    let c: Vec<char> = line.chars().collect();
    let word = |c: char| is_cjk(c) && c.is_alphabetic();
    let meet = |a: char, b: char| word(a) && b.is_ascii_alphanumeric() || a.is_ascii_alphanumeric() && word(b);
    if !c.windows(3).any(|w| w[1] == ' ' && meet(w[0], w[2])) {
        return line.into();
    }
    let mut out = String::with_capacity(line.len() + 8);
    for (i, &x) in c.iter().enumerate() {
        if i > 0 && meet(c[i - 1], x) {
            out.push(' ');
        }
        out.push(x);
    }
    out
}
pub fn tighten_cjk(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    (0..c.len())
        .filter(|&i| !(c[i] == ' ' && i > 0 && i + 1 < c.len() && (is_cjk(c[i - 1]) && is_cjk(c[i + 1]))))
        .map(|i| c[i])
        .collect()
}

/// Accumulates bytes and yields only complete UTF-8, so multi-byte characters split across
/// network chunks never turn into replacement characters.
#[derive(Default)]
pub struct Utf8Stream(Vec<u8>);

impl Utf8Stream {
    pub fn push(&mut self, bytes: &[u8]) -> String {
        self.0.extend_from_slice(bytes);
        let mut out = String::new();
        loop {
            match std::str::from_utf8(&self.0) {
                Ok(s) => {
                    out.push_str(s);
                    self.0.clear();
                    return out;
                }
                Err(e) => {
                    let ok = e.valid_up_to();
                    out.push_str(&String::from_utf8_lossy(&self.0[..ok]));
                    match e.error_len() {
                        None => {
                            self.0.drain(..ok);
                            return out;
                        }
                        Some(n) => {
                            out.push('\u{FFFD}');
                            self.0.drain(..ok + n);
                        }
                    }
                }
            }
        }
    }
}

/// Random identifier material for salts and request ids. Not for key generation.
pub fn nonce(len: usize, alphabet: &[u8]) -> String {
    if frozen().is_some() {
        return (0..len).map(|i| alphabet[i % alphabet.len()] as char).collect();
    }
    use std::hash::{BuildHasher, Hasher, RandomState};
    let mut pool = 0u64;
    (0..len)
        .map(|i| {
            if i % 8 == 0 {
                let mut h = RandomState::new().build_hasher();
                h.write_usize(i);
                pool = h.finish();
            }
            let c = alphabet[(pool & 0xFF) as usize % alphabet.len()];
            pool >>= 8;
            c as char
        })
        .collect()
}

pub fn uuid() -> String {
    let h = nonce(32, b"0123456789abcdef");
    format!("{}-{}-4{}-a{}-{}", &h[..8], &h[8..12], &h[13..16], &h[17..20], &h[20..])
}

/// UTC calendar fields for a unix timestamp: (year, month, day, hour, minute, second).
pub fn utc(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let (days, t) = (secs.div_euclid(86400), secs.rem_euclid(86400) as u32);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d, t / 3600, t / 60 % 60, t % 60)
}

thread_local!(static FROZEN: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) });
fn frozen() -> Option<i64> {
    FROZEN.get()
}
/// Pins the clock and the nonces on this thread, so request signatures can be compared with
/// known-good ones in tests.
#[doc(hidden)]
pub fn freeze(ms: Option<i64>) {
    FROZEN.set(ms);
}

pub fn now_ms() -> i64 {
    if let Some(t) = frozen() {
        return t;
    }
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codecs_round_trip() {
        for s in ["", "a", "ab", "abc", "你好，世界"] {
            assert_eq!(unbase64(&base64(s.as_bytes())), s.as_bytes());
        }
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(url_encode("a b/你".as_bytes()), "a%20b%2F%E4%BD%A0");
    }

    #[test]
    fn command_lines() {
        assert_eq!(words(r#"  --image_path={image} -l "chi sim" --x="a b" "" "#), ["--image_path={image}", "-l", "chi sim", "--x=a b", ""]);
        assert!(words("  ").is_empty());
    }
    #[test]
    fn joins_lines() {
        assert_eq!(join_lines("A trans-\nlation of\nthe text.\n\nNext\npart"), "A translation of the text.\n\nNext part");
        assert_eq!(join_lines("这是第一行\n这是第二行 end\nof"), "这是第一行这是第二行 end of");
    }

    #[test]
    fn utf8_split_across_chunks() {
        let mut s = Utf8Stream::default();
        let b = "你好🙂".as_bytes();
        let got: String = b.iter().map(|c| s.push(&[*c])).collect();
        assert_eq!(got, "你好🙂");
        assert_eq!(Utf8Stream::default().push(b"a\xFFb"), "a\u{FFFD}b");
    }

    #[test]
    fn calendar() {
        assert_eq!(utc(0), (1970, 1, 1, 0, 0, 0));
        assert_eq!(utc(1_551_113_065), (2019, 2, 25, 16, 44, 25));
        assert_eq!(utc(951_782_400), (2000, 2, 29, 0, 0, 0));
        assert_eq!(uuid().len(), 36);
    }

    #[test]
    fn gaps_between_scripts() {
        assert_eq!(even_gaps("用Rust重写了3 个模块，内存降到2 MB。"), "用 Rust 重写了 3 个模块，内存降到 2 MB。");
        assert_eq!(even_gaps("用Rust重写了3个模块，2 MB"), "用Rust重写了3个模块，2 MB");
    }
    #[test]
    fn cjk_spacing() {
        assert_eq!(tighten_cjk("你 好 world 再 见"), "你好 world 再见");
    }
}
