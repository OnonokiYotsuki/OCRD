//! API keys at rest, encrypted for the current Windows account with DPAPI.
use crate::sys::*;
use ocrd_core::{ports::Secrets, text};
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::core::PCWSTR;

const PREFIX: &str = "enc:";
pub struct Dpapi;

fn call(data: &[u8], seal: bool) -> Option<Vec<u8>> {
    let input = Blob { size: u32::try_from(data.len()).ok()?, data: data.as_ptr() as *mut u8 };
    let mut out = Blob::default();
    let none = std::ptr::null::<Blob>();
    // SAFETY: `input` describes `data`, which outlives the call and is only read. The result is
    // memory of the system with the length it reports, or null when there is nothing in it.
    unsafe {
        if seal { CryptProtectData(&input, PCWSTR::null(), none, none as _, none as _, CRYPTPROTECT_UI_FORBIDDEN, &mut out) } else { CryptUnprotectData(&input, std::ptr::null_mut(), none, none as _, none as _, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }.ok().ok()?;
        if out.data.is_null() {
            return Some(vec![]);
        }
        let v = std::slice::from_raw_parts(out.data, out.size as usize).to_vec();
        LocalFree(Some(HLOCAL(out.data as *mut _)));
        Some(v)
    }
}

impl Secrets for Dpapi {
    fn seal(&self, plain: &str) -> Option<String> {
        Some(format!("{PREFIX}{}", text::base64(&call(plain.as_bytes(), true)?)))
    }
    fn open(&self, sealed: &str) -> Option<String> {
        String::from_utf8(call(&text::unbase64(sealed.strip_prefix(PREFIX)?), false)?).ok()
    }
}

/// Values without the prefix were typed into the file by hand and are used as they are.
pub fn reveal(v: &str) -> String {
    if v.starts_with(PREFIX) { Dpapi.open(v).unwrap_or_default() } else { v.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let s = Dpapi.seal("sk-密钥").unwrap();
        assert!(!s.contains("sk-"));
        assert_eq!((reveal(&s), reveal("plain"), reveal("enc:AAAA")), ("sk-密钥".into(), "plain".into(), String::new()));
        let nothing = Dpapi.seal("").unwrap();
        assert_eq!((Dpapi.open(&nothing).as_deref(), Dpapi.open("enc:"), Dpapi.open("enc:%%%")), (Some(""), None, None));
    }
}
