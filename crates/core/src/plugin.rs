//! Reads original `.potext` packages: a zip with `info.json`, `main.js` and an icon.
use crate::registry::{Field, Kind, Provider};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Plugin {
    pub id: String,
    /// "translate", "recognize", "collection" or "tts"; also the entry function's name.
    pub kind: String,
    pub info: Value,
    pub script: String,
    /// Folder it is installed in, for plugins that ship helper files.
    pub dir: String,
}

/// A zip archive held in memory. Offline dictionaries unpack to hundreds of megabytes, so files
/// are streamed out instead of being collected.
pub struct Package<'a> {
    bytes: &'a [u8],
    pub files: Vec<Entry>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub size: usize,
    deflated: bool,
    at: usize,
    packed: usize,
}

const MAX_UNPACKED: usize = 3 << 30;

impl<'a> Package<'a> {
    /// Rejects archives with entries that would escape the target folder.
    pub fn open(z: &'a [u8]) -> Result<Package<'a>, String> {
        let bad = || "damaged package".to_string();
        let u16_at = |i: usize| z.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or_else(bad);
        let u32_at = |i: usize| z.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or_else(bad);
        let eocd = (0..z.len().saturating_sub(21)).rev().take(66_000).find(|&i| z[i..].starts_with(b"PK\x05\x06")).ok_or_else(bad)?;
        let (count, mut at) = (u16_at(eocd + 10)?, u32_at(eocd + 16)?);
        let mut files = Vec::new();
        let mut total = 0usize;
        for _ in 0..count {
            if u32_at(at)? != 0x02014b50 {
                return Err(bad());
            }
            let (method, packed, size) = (u16_at(at + 10)?, u32_at(at + 20)?, u32_at(at + 24)?);
            let (n, extra, comment, local) = (u16_at(at + 28)?, u16_at(at + 30)?, u16_at(at + 32)?, u32_at(at + 42)?);
            let name = String::from_utf8_lossy(z.get(at + 46..at + 46 + n).ok_or_else(bad)?).replace('\\', "/");
            at += 46 + n + extra + comment;
            if name.ends_with('/') {
                continue;
            }
            if name.starts_with('/') || name.contains(':') || name.split('/').any(|p| p == "..") {
                return Err(format!("unsafe path in package: {name}"));
            }
            total = total.saturating_add(size);
            if total > MAX_UNPACKED {
                return Err("package is too large".into());
            }
            if method != 0 && method != 8 {
                return Err("unsupported compression".into());
            }
            let start = local + 30 + u16_at(local + 26)? + u16_at(local + 28)?;
            z.get(start..start + packed).ok_or_else(bad)?;
            files.push(Entry { name, size, deflated: method == 8, at: start, packed });
        }
        Ok(Package { bytes: z, files })
    }

    pub fn copy(&self, e: &Entry, out: &mut dyn std::io::Write) -> Result<(), String> {
        use miniz_oxide::inflate::stream::{InflateState, inflate};
        use miniz_oxide::{DataFormat, MZFlush, MZStatus};
        let mut raw = &self.bytes[e.at..e.at + e.packed];
        if !e.deflated {
            return out.write_all(raw).map_err(|e| e.to_string());
        }
        let bad = || "damaged package".to_string();
        let mut state = InflateState::new_boxed(DataFormat::Raw);
        let (mut buf, mut written) = (vec![0u8; 64 << 10], 0);
        loop {
            let r = inflate(&mut state, raw, &mut buf, MZFlush::None);
            raw = &raw[r.bytes_consumed..];
            written += r.bytes_written;
            // The announced size is what was checked against the limit.
            if written > e.size {
                return Err(bad());
            }
            out.write_all(&buf[..r.bytes_written]).map_err(|e| e.to_string())?;
            match r.status {
                Ok(MZStatus::StreamEnd) if written == e.size => return Ok(()),
                Ok(MZStatus::Ok) if r.bytes_consumed + r.bytes_written > 0 => {}
                _ => return Err(bad()),
            }
        }
    }

    /// A small text file of the package.
    pub fn text(&self, name: &str) -> Result<String, String> {
        let e = self.files.iter().find(|f| f.name == name && f.size < 32 << 20).ok_or_else(|| format!("{name} ?"))?;
        let mut out = Vec::new();
        self.copy(e, &mut out)?;
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
}

/// Builds an archive that [`Package`] and every other zip program can read.
pub fn pack(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let le = |v: usize, n: usize| v.to_le_bytes()[..n].to_vec();
    let (mut z, mut directory) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let packed = miniz_oxide::deflate::compress_to_vec(data, 6);
        // Version 2.0, UTF-8 names, deflate, 1 January 2024, 00:00.
        let common = [vec![20, 0, 0, 8, 8, 0, 0, 0, 0x21, 0x58], le(crate::png::crc32(data) as usize, 4), le(packed.len(), 4), le(data.len(), 4), le(name.len(), 2), le(0, 2)].concat();
        directory.extend([b"PK\x01\x02\x14\0".to_vec(), common.clone(), vec![0; 10], le(z.len(), 4), name.clone().into()].concat());
        z.extend([b"PK\x03\x04".to_vec(), common, name.clone().into(), packed].concat());
    }
    let start = z.len();
    z.extend(&directory);
    z.extend([b"PK\x05\x06\0\0\0\0".to_vec(), le(files.len(), 2), le(files.len(), 2), le(directory.len(), 4), le(start, 4), vec![0, 0]].concat());
    z
}

impl Plugin {
    pub fn parse(info: &str, script: String, dir: String) -> Result<Plugin, String> {
        let info: Value = serde_json::from_str(info.trim_start_matches('\u{FEFF}')).map_err(|e| format!("info.json: {e}"))?;
        let get = |k: &str| info[k].as_str().unwrap_or_default().to_string();
        let (id, kind) = (get("id"), get("plugin_type"));
        if !id.starts_with("plugin") || id.contains(['/', '\\', ':']) || !["translate", "recognize", "collection", "tts"].contains(&kind.as_str()) {
            return Err("not a valid plugin".into());
        }
        Ok(Plugin { id, kind, info, script, dir })
    }

    /// Whether its script speaks of `run`, the function that starts programs.
    pub fn starts_programs(&self) -> bool {
        let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$');
        self.script.match_indices("run").any(|(i, w)| !part(self.script[..i].chars().next_back()) && !part(self.script[i + w.len()..].chars().next()))
    }

    /// Presents the plugin as an ordinary provider. TTS plugins have no counterpart yet.
    pub fn provider(self) -> Option<Provider> {
        let kind = match self.kind.as_str() {
            "translate" => Kind::Translate,
            "recognize" => Kind::Recognize,
            "collection" => Kind::Collect,
            _ => return None,
        };
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let name = text(&self.info["display"]);
        let fields = self.info["needs"].as_array().into_iter().flatten().map(|n| Field {
            key: text(&n["key"]),
            label: n["display"].clone(),
            default: String::new(),
            hint: String::new(),
            secret: ["key", "secret", "token", "password"].iter().any(|w| text(&n["key"]).to_lowercase().contains(w)),
            optional: true,
            unless: String::new(), multiline: false, file: false,
        });
        Some(Provider {
            id: self.id.clone(),
            kind,
            glyph: name.chars().take(1).collect(),
            name: Value::String(name),
            color: 0x7C3AED,
            note: Value::Null, site: text(&self.info["homepage"]),
            fields: fields.collect(),
            languages: self.info["language"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), text(v))).collect(),
            spec: Value::Null,
            words_only: false,
            dir: self.dir.clone(),
            plugin: Some(std::sync::Arc::new(self)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zip(name: &str, data: &[u8]) -> Vec<u8> {
        pack(&[(name.into(), data.to_vec())])
    }

    #[test]
    fn unzips_and_blocks_traversal() {
        // Longer than the output buffer, so it takes several rounds.
        let body: String = (0..60_000).map(|i| format!("{i},")).collect();
        let z = zip("main.js", body.as_bytes());
        assert_eq!(Package::open(&z).unwrap().text("main.js").unwrap(), body);
        assert!(Package::open(&zip("../evil.js", b"a")).err().unwrap().contains("unsafe"));
        assert!(Package::open(b"not a zip").is_err());
        let mut lies = z.clone();
        let size = z.windows(4).rposition(|w| w == (body.len() as u32).to_le_bytes()).unwrap();
        lies[size..size + 4].copy_from_slice(&10u32.to_le_bytes());
        assert!(Package::open(&lies).unwrap().text("main.js").is_err());
    }

    #[test]
    fn plugin_becomes_provider() {
        let info = r#"{"id":"plugin.com.x","plugin_type":"translate","display":"Lingva","needs":[{"key":"apiKey","display":"Key"}],"language":{"en":"en","zh_cn":"zh"}}"#;
        let p = Plugin::parse(info, "s".into(), "d".into()).unwrap().provider().unwrap();
        assert_eq!((p.id.as_str(), p.language("zh_cn"), p.fields[0].secret), ("plugin.com.x", Some("zh"), true));
        let starts = |script: &str| Plugin::parse(info, script.into(), String::new()).unwrap().starts_programs();
        assert!(starts("await utils.run('a.exe')") && starts("const { run } = utils") && starts("({run:e})") && starts("run") && !starts("truncate(running, _run, 'prune', $run)"));
        assert!(Plugin::parse(r#"{"id":"plugin/../x","plugin_type":"translate"}"#, String::new(), String::new()).is_err());
    }
}
