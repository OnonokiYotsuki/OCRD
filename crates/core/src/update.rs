//! Release metadata and version comparison for in-app updates.
use serde_json::Value;

pub const REPO: &str = "https://github.com/ZBound/OCRD";
pub const RELEASES_URL: &str = "https://github.com/ZBound/OCRD/releases";
pub const LATEST_PAGE: &str = "https://github.com/ZBound/OCRD/releases/latest";
pub const LATEST_API: &str = "https://api.github.com/repos/ZBound/OCRD/releases/latest";
/// One day between automatic background checks.
pub const CHECK_INTERVAL_MS: i64 = 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub version: String,
    pub url: String,
    pub asset: String,
    pub size: u64,
    pub sha256: Option<String>,
    pub notes: String,
}

/// Parses `major.minor.patch`, tolerating a leading `v` or a trailing pre-release label.
pub fn parse_version(s: &str) -> Option<(u32, u32, u32)> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    let core = s.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    parts.next().is_none().then_some((major, minor, patch))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// Packs a version into a `usize` for a window message, or 0 if it does not fit.
pub fn pack_version(v: &str) -> usize {
    let Some((a, b, c)) = parse_version(v) else { return 0 };
    if a > 1023 || b > 1023 || c > 1023 {
        return 0;
    }
    ((a as usize) << 20) | ((b as usize) << 10) | (c as usize)
}

pub fn unpack_version(packed: usize) -> Option<String> {
    if packed == 0 {
        return None;
    }
    Some(format!("{}.{}.{}", (packed >> 20) & 0x3FF, (packed >> 10) & 0x3FF, packed & 0x3FF))
}

/// Canonical Windows x64 release archive filename for `version`.
pub fn asset_name(version: &str) -> String {
    format!("ocrd-{version}-x64.zip")
}

/// Extracts a release tag from a GitHub `/releases/latest` redirect `Location` header.
pub fn tag_from_redirect(location: &str) -> Option<String> {
    let trimmed = location.trim().split(['?', '#']).next()?;
    let tag = trimmed.rsplit_once("/releases/tag/")?.1.trim_end_matches('/');
    if tag.is_empty() || tag.contains('/') || parse_version(tag).is_none() {
        return None;
    }
    Some(tag.to_string())
}

/// Extracts `tag_name` from GitHub's `/releases/latest` JSON response (`Accept: application/json`).
pub fn parse_latest_tag(text: &str) -> Option<String> {
    let v: Value = serde_json::from_str(text).ok()?;
    let tag = v["tag_name"].as_str()?.trim();
    if tag.is_empty() || tag.contains('/') || parse_version(tag).is_none() {
        return None;
    }
    Some(tag.to_string())
}

/// Builds a [`Release`] for a known GitHub release tag without hitting the rate-limited API.
pub fn release_from_tag(tag: &str, sha256: Option<String>) -> Option<Release> {
    let (a, b, c) = parse_version(tag)?;
    let version = format!("{a}.{b}.{c}");
    let name = asset_name(&version);
    Some(Release {
        url: format!("{REPO}/releases/tag/{tag}"),
        asset: format!("{REPO}/releases/download/{tag}/{name}"),
        version,
        size: 0,
        sha256,
        notes: String::new(),
    })
}

/// Parses the JSON returned by GitHub's `/releases/latest` endpoint.
pub fn parse_release(text: &str) -> Result<Release, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("invalid release metadata: {e}"))?;
    let tag = v["tag_name"].as_str().ok_or("missing tag_name")?;
    let (a, b, c) = parse_version(tag).ok_or_else(|| format!("invalid version: {tag}"))?;
    let version = format!("{a}.{b}.{c}");
    let url = v["html_url"].as_str().filter(|u| u.starts_with(REPO)).unwrap_or(RELEASES_URL).to_string();
    let notes = v["body"].as_str().unwrap_or_default().to_string();
    let assets = v["assets"].as_array().ok_or("release has no assets")?;
    let chosen = assets
        .iter()
        .find(|a| {
            let name = a["name"].as_str().unwrap_or_default().to_ascii_lowercase();
            name.starts_with("ocrd-") && name.ends_with("-x64.zip") && !name.ends_with("-src.zip")
        })
        .ok_or("no Windows x64 package in this release")?;
    let asset_name = chosen["name"].as_str().unwrap_or_default();
    let asset = chosen["browser_download_url"].as_str().ok_or("missing download URL")?;
    if !asset.starts_with(&format!("{REPO}/releases/download/")) {
        return Err("unexpected download address".into());
    }
    let size = chosen["size"].as_u64().unwrap_or(0);
    let sha256 = extract_sha256(&notes, asset_name);
    Ok(Release { version, url, asset: asset.into(), size, sha256, notes })
}

/// Finds a 64-character hex SHA-256 digest matching `asset_name` in release notes.
pub fn extract_sha256(notes: &str, asset_name: &str) -> Option<String> {
    let want = asset_name.to_ascii_lowercase();
    let is_hex64 = |tok: &str| tok.len() == 64 && tok.bytes().all(|b| b.is_ascii_hexdigit());
    for line in notes.lines() {
        let low = line.to_ascii_lowercase();
        if !want.is_empty() && !low.contains(&want) {
            continue;
        }
        if let Some(hex) = line.split(|c: char| !c.is_ascii_hexdigit()).find(|t| is_hex64(t)) {
            return Some(hex.to_ascii_lowercase());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert_eq!(parse_version("v0.5.0"), Some((0, 5, 0)));
        assert_eq!(parse_version("1.2.3-beta.1"), Some((1, 2, 3)));
        assert_eq!(parse_version("bad"), None);
        assert!(is_newer("v0.5.0", "0.4.0"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("0.4.0", "v0.4.0"));
        assert!(!is_newer("0.3.9", "0.4.0"));
        assert_eq!(unpack_version(pack_version("v1.23.45")).as_deref(), Some("1.23.45"));
    }

    #[test]
    fn parses_github_release_and_checksum() {
        let hash = "04FDB4C8B0DAA30A5A0DD7B4AB70E78792BE362151A515B4E0FFFB613ED12B8E";
        let json = serde_json::json!({
            "tag_name": "v0.5.0",
            "html_url": "https://github.com/ZBound/OCRD/releases/tag/v0.5.0",
            "body": format!("Release notes\n```text\n{hash}  ocrd-0.5.0-x64.zip\n```"),
            "assets": [
                {
                    "name": "ocrd-0.5.0-src.zip",
                    "size": 1000,
                    "browser_download_url": "https://github.com/ZBound/OCRD/releases/download/v0.5.0/ocrd-0.5.0-src.zip"
                },
                {
                    "name": "ocrd-0.5.0-x64.zip",
                    "size": 16000000,
                    "browser_download_url": "https://github.com/ZBound/OCRD/releases/download/v0.5.0/ocrd-0.5.0-x64.zip"
                }
            ]
        })
        .to_string();
        let r = parse_release(&json).unwrap();
        assert_eq!(r.version, "0.5.0");
        assert_eq!(r.size, 16_000_000);
        assert_eq!(r.sha256.as_deref(), Some(hash.to_ascii_lowercase().as_str()));
        assert!(r.asset.ends_with("/ocrd-0.5.0-x64.zip"));
    }

    #[test]
    fn rejects_untrusted_download_url() {
        let json = serde_json::json!({
            "tag_name": "v0.5.0",
            "assets": [{
                "name": "ocrd-0.5.0-x64.zip",
                "size": 10,
                "browser_download_url": "https://evil.test/ocrd-0.5.0-x64.zip"
            }]
        })
        .to_string();
        assert!(parse_release(&json).is_err());
    }

    #[test]
    fn parses_redirect_web_json_and_html_checksum() {
        assert_eq!(tag_from_redirect("https://github.com/ZBound/OCRD/releases/tag/v0.5.1").as_deref(), Some("v0.5.1"));
        assert_eq!(tag_from_redirect("/ZBound/OCRD/releases/tag/v0.5.1?foo=1").as_deref(), Some("v0.5.1"));
        assert_eq!(tag_from_redirect("https://github.com/ZBound/OCRD/releases"), None);
        assert_eq!(parse_latest_tag(r#"{"id":1,"tag_name":"v0.5.1"}"#).as_deref(), Some("v0.5.1"));

        let hash = "420DB3A334576E6D6533A82659E8D424BB693899EA6328660EF86AE1571A703F";
        let html = format!("<pre><code>{hash}  ocrd-0.5.1-x64.zip</code></pre>");
        let sha = extract_sha256(&html, &asset_name("0.5.1"));
        assert_eq!(sha.as_deref(), Some(hash.to_ascii_lowercase().as_str()));

        let r = release_from_tag("v0.5.1", sha).unwrap();
        assert_eq!(r.version, "0.5.1");
        assert_eq!(r.url, "https://github.com/ZBound/OCRD/releases/tag/v0.5.1");
        assert_eq!(r.asset, "https://github.com/ZBound/OCRD/releases/download/v0.5.1/ocrd-0.5.1-x64.zip");
    }
}
