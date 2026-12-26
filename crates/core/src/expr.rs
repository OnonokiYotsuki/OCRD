//! `${...}` templates used by provider manifests.
//!
//! The language is deliberately tiny: names, string literals, `+`, `==`, `!=`, `?:` and a fixed
//! set of functions. That is enough to express every request-signing scheme the bundled
//! services need without embedding a script engine.
use crate::text;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Digest;

type Bytes = Vec<u8>;

pub trait Scope {
    fn get(&self, name: &str) -> Option<Bytes>;
}
impl<F: Fn(&str) -> Option<Bytes>> Scope for F {
    fn get(&self, name: &str) -> Option<Bytes> {
        self(name)
    }
}

/// Whether an address is on this computer or in the local network.
pub fn is_local(url: &str) -> bool {
    let host = url.split_once("://").map_or(url, |(_, r)| r).trim_start_matches('[');
    let host = host.split(['/', ']']).next().unwrap_or_default();
    let host = if host.matches(':').count() == 1 { host.split(':').next().unwrap_or_default() } else { host };
    let ip = host.parse::<std::net::Ipv4Addr>().is_ok_and(|ip| ip.is_private() || ip.is_loopback() || ip.is_link_local());
    ip || host == "::1" || host == "localhost" || [".local", ".lan", ".localhost"].iter().any(|e| host.ends_with(e))
}

pub fn render(template: &str, scope: &dyn Scope) -> Result<String, String> {
    render_bytes(template, scope).map(|b| String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

/// Like [`render`] but keeps raw digest bytes intact, so HMAC keys can be chained.
pub fn render_bytes(template: &str, scope: &dyn Scope) -> Result<Bytes, String> {
    let mut out = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find("${") {
        out.extend_from_slice(&rest.as_bytes()[..start]);
        let mut p = Parser { s: rest.as_bytes(), i: start + 2, scope };
        let v = p.ternary()?;
        p.ws();
        if p.peek() != Some(b'}') {
            return Err(format!("expected '}}' in template near: {}", rest[start..].chars().take(40).collect::<String>()));
        }
        out.extend(v);
        rest = &rest[p.i + 1..];
    }
    out.extend_from_slice(rest.as_bytes());
    Ok(out)
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    scope: &'a dyn Scope,
}

fn truthy(v: &[u8]) -> bool {
    !v.is_empty() && v != b"false" && v != b"0"
}
fn flag(b: bool) -> Bytes {
    if b { b"true".to_vec() } else { Vec::new() }
}
fn mac<M: Mac + KeyInit>(key: &[u8], msg: &[u8]) -> Bytes {
    let mut m = <M as KeyInit>::new_from_slice(key).expect("HMAC accepts any key length");
    m.update(msg);
    m.finalize().into_bytes().to_vec()
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.peek().is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, t: &str) -> bool {
        self.ws();
        let hit = self.s[self.i.min(self.s.len())..].starts_with(t.as_bytes());
        if hit {
            self.i += t.len();
        }
        hit
    }

    fn ternary(&mut self) -> Result<Bytes, String> {
        let c = self.compare()?;
        if !self.eat("?") {
            return Ok(c);
        }
        let a = self.ternary()?;
        if !self.eat(":") {
            return Err("expected ':'".into());
        }
        let b = self.ternary()?;
        Ok(if truthy(&c) { a } else { b })
    }
    fn compare(&mut self) -> Result<Bytes, String> {
        let a = self.sum()?;
        if self.eat("==") {
            return Ok(flag(a == self.sum()?));
        }
        if self.eat("!=") {
            return Ok(flag(a != self.sum()?));
        }
        Ok(a)
    }
    fn sum(&mut self) -> Result<Bytes, String> {
        let mut a = self.atom()?;
        while self.eat("+") {
            a.extend(self.atom()?);
        }
        Ok(a)
    }
    fn atom(&mut self) -> Result<Bytes, String> {
        self.ws();
        match self.peek() {
            Some(b'(') => {
                self.i += 1;
                let v = self.ternary()?;
                if self.eat(")") { Ok(v) } else { Err("expected ')'".into()) }
            }
            Some(q @ (b'\'' | b'"')) => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    let c = self.peek().ok_or("unterminated string")?;
                    self.i += 1;
                    match c {
                        _ if c == q => return Ok(v),
                        b'\\' => {
                            let e = self.peek().ok_or("unterminated string")?;
                            self.i += 1;
                            v.push(match e {
                                b'n' => b'\n',
                                b't' => b'\t',
                                b'r' => b'\r',
                                e => e,
                            });
                        }
                        c => v.push(c),
                    }
                }
            }
            Some(c) if c.is_ascii_alphanumeric() || c == b'_' => {
                let start = self.i;
                while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'.') {
                    self.i += 1;
                }
                let name = String::from_utf8_lossy(&self.s[start..self.i]).into_owned();
                if name.bytes().all(|c| c.is_ascii_digit()) {
                    return Ok(name.into_bytes());
                }
                if !self.eat("(") {
                    return Ok(self.scope.get(&name).unwrap_or_default());
                }
                let mut args = Vec::new();
                if !self.eat(")") {
                    loop {
                        args.push(self.ternary()?);
                        if self.eat(",") {
                            continue;
                        }
                        if self.eat(")") {
                            break;
                        }
                        return Err(format!("expected ',' or ')' in {name}()"));
                    }
                }
                self.call(&name, args)
            }
            _ => Err("expected a value".into()),
        }
    }

    fn call(&self, name: &str, args: Vec<Bytes>) -> Result<Bytes, String> {
        let raw = |i: usize| args.get(i).map(Vec::as_slice).unwrap_or_default();
        let s = |i: usize| String::from_utf8_lossy(raw(i)).into_owned();
        let n = |i: usize| s(i).parse::<usize>().unwrap_or(0);
        Ok(match name {
            "md5" => md5::Md5::digest(raw(0)).to_vec(),
            "sha1" => sha1::Sha1::digest(raw(0)).to_vec(),
            "sha256" => sha2::Sha256::digest(raw(0)).to_vec(),
            "hmac_md5" => mac::<Hmac<md5::Md5>>(raw(0), raw(1)),
            "hmac_sha1" => mac::<Hmac<sha1::Sha1>>(raw(0), raw(1)),
            "hmac_sha256" => mac::<Hmac<sha2::Sha256>>(raw(0), raw(1)),
            "hex" => text::hex(raw(0)).into_bytes(),
            "base64" => text::base64(raw(0)).into_bytes(),
            "base64url" => text::base64(raw(0)).trim_end_matches('=').replace('+', "-").replace('/', "_").into_bytes(),
            "unbase64" => text::unbase64(&s(0)),
            "url" => text::url_encode(raw(0)).into_bytes(),
            "json" => serde_json::Value::String(s(0)).to_string().into_bytes(),
            "lower" => s(0).to_lowercase().into_bytes(),
            "upper" => s(0).to_uppercase().into_bytes(),
            "trim" => s(0).trim().as_bytes().to_vec(),
            "rstrip" => s(0).trim_end_matches(s(1).as_str()).as_bytes().to_vec(),
            "html" => s(0).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\n', "<br>").into_bytes(),
            "gt" => flag(n(0) > n(1)),
            "len" => s(0).chars().count().to_string().into_bytes(),
            "substr" => s(0).chars().skip(n(1)).take(if args.len() > 2 { n(2) } else { usize::MAX }).collect::<String>().into_bytes(),
            "last" => {
                let c: Vec<char> = s(0).chars().collect();
                c[c.len().saturating_sub(n(1))..].iter().collect::<String>().into_bytes()
            }
            "replace" => s(0).replace(&s(1), &s(2)).into_bytes(),
            "part" => s(0).split(&s(1)).nth(n(2)).unwrap_or_default().as_bytes().to_vec(),
            "has" => flag(s(0).contains(&s(1))),
            "ends" => flag(raw(0).ends_with(raw(1))),
            "starts" => flag(raw(0).starts_with(raw(1))),
            "local" => flag(is_local(&s(0))),
            "or" => args.iter().find(|a| !a.is_empty()).cloned().unwrap_or_default(),
            "uuid" => text::uuid().into_bytes(),
            "nonce" => text::nonce(n(0).max(1), b"abcdefghijklmnopqrstuvwxyz0123456789").into_bytes(),
            "digits" => text::nonce(n(0).max(1), b"123456789").into_bytes(),
            "now" => (text::now_ms() / 1000).to_string().into_bytes(),
            "now_ms" => text::now_ms().to_string().into_bytes(),
            "add" => (s(0).parse::<i64>().unwrap_or(0) + s(1).parse::<i64>().unwrap_or(0)).to_string().into_bytes(),
            "http_date" => {
                let t = s(0).parse().unwrap_or(0);
                let (y, mo, d, h, mi, se) = text::utc(t);
                let day = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][t.div_euclid(86400).rem_euclid(7) as usize];
                let month = &"JanFebMarAprMayJunJulAugSepOctNovDec"[mo as usize * 3 - 3..mo as usize * 3];
                format!("{day}, {d:02} {month} {y} {h:02}:{mi:02}:{se:02} GMT").into_bytes()
            }
            // utc(seconds, "YMDTHNSZ"): Y M D H N S are zero-padded fields, the rest is literal.
            "utc" => {
                let (y, mo, d, h, mi, se) = text::utc(s(0).parse().unwrap_or(0));
                s(1).chars()
                    .map(|c| match c {
                        'Y' => format!("{y:04}"),
                        'M' => format!("{mo:02}"),
                        'D' => format!("{d:02}"),
                        'H' => format!("{h:02}"),
                        'N' => format!("{mi:02}"),
                        'S' => format!("{se:02}"),
                        c => c.to_string(),
                    })
                    .collect::<String>()
                    .into_bytes()
            }
            // Fills the prompt placeholders the original Pot has always used.
            "fill" => {
                let v = |k: &str| self.scope.get(k).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
                s(0).replace("$detect", &v("detected")).replace("$from", &v("from")).replace("$to", &v("to")).replace("$text", &v("text")).into_bytes()
            }
            _ => return Err(format!("unknown function {name}()")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(t: &str) -> String {
        render(t, &|n: &str| match n {
            "text" => Some("hi ${x}".into()),
            "config.key" => Some("k".into()),
            "to" => Some("English".into()),
            _ => None,
        })
        .unwrap()
    }

    #[test]
    fn templates() {
        assert_eq!(eval("a${ 'b' + config.key }c"), "abkc");
        assert_eq!(eval("${text}"), "hi ${x}");
        for (u, want) in [("http://localhost:11434/v1", "true"), ("192.168.1.9:80", "true"), ("http://[::1]:80/v1", "true"), ("https://api.x.ai/v1", ""), ("http://172.40.0.1", "")] {
            assert_eq!(eval(&format!("${{local('{u}')}}")), want, "{u}");
        }
        assert_eq!(eval("${config.key == 'k' ? 'yes' : 'no'}|${missing ? 1 : 2}|${or(missing, 'd')}"), "yes|2|d");
        assert_eq!(eval("${'a\\n\\'}'}"), "a\n'}");
        assert_eq!(eval("${fill('to $to: $text')}"), "to English: hi ${x}");
        assert_eq!(eval("${last('abcdef', 2)}${substr('abcdef', 1, 2)}${part('id.secret', '.', 1)}"), "efbcsecret");
        assert_eq!(eval("${utc(1551113065, 'Y-M-DTH:N:SZ')}"), "2019-02-25T16:44:25Z");
        assert_eq!(eval("${http_date(784111777)}"), "Sun, 06 Nov 1994 08:49:37 GMT");
        assert_eq!(eval("${gt(len('abcd'), 3) ? rstrip('a//', '/') : 'n'}${html('<a>')}"), "a&lt;a&gt;");
        assert!(render("${nope(1)}", &|_: &str| None).is_err());
        assert!(render("${'a'", &|_: &str| None).is_err());
    }

    #[test]
    fn digests_match_published_vectors() {
        assert_eq!(eval("${hex(md5('abc'))}"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(eval("${hex(sha1('abc'))}"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(eval("${hex(sha256('abc'))}"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(eval("${hex(hmac_sha256('key', 'The quick brown fox jumps over the lazy dog'))}"), "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8");
        assert_eq!(eval("${hex(hmac_sha1('key', 'The quick brown fox jumps over the lazy dog'))}"), "de7c9b85b8b78aa6bc8a7a36f70a90701c9db4d9");
    }
}
