//! Checking GitHub Releases for newer versions and replacing the installed binaries safely.
use crate::jobs::{Net, worded};
use crate::post::{Msg, Post};
use ocrd_core::i18n::t;
use ocrd_core::plugin::Package;
use ocrd_core::ports::{HttpEvent, HttpRequest};
use ocrd_core::text::{now_ms, sha256_of};
use ocrd_core::update::{self, CHECK_INTERVAL_MS, LATEST_API, LATEST_PAGE, Release};
use ocrd_win::http::WinHttp;
use ocrd_win::work::Stop;
use ocrd_win::{paths, process, secrets};
use std::fs::File;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MAX_PACKAGE: usize = 128 << 20;

fn update_http_error(status: u16) -> String {
    match status {
        403 | 429 => t("Too many requests at the moment. Try again in a while.").into(),
        _ => worded(&format!("HTTP {status}")),
    }
}

fn user_agent() -> (String, String) {
    ("User-Agent".into(), format!("ocrd/{}", env!("CARGO_PKG_VERSION")))
}

/// Checks GitHub's web `/releases/latest` endpoint first (not subject to the 60 req/hr unauthenticated
/// `api.github.com` IP limit, which shared proxies frequently exhaust), then falls back to the REST API.
pub fn check(http: &WinHttp, stop: &Stop) -> Result<Option<Release>, String> {
    if let Some(found) = check_via_web(http, stop) {
        return Ok(found);
    }
    if stop.is_set() {
        return Err("stopped".into());
    }
    check_via_api(http, stop)
}

fn check_via_web(http: &WinHttp, stop: &Stop) -> Option<Option<Release>> {
    // 1. HEAD /releases/latest: WinHTTP disables redirects on HEAD, so GitHub's 302 Location gives the tag with 0 body bytes.
    let head_req = HttpRequest {
        method: "HEAD".into(),
        url: LATEST_PAGE.into(),
        headers: vec![user_agent()],
        timeout_ms: 15_000,
        ..Default::default()
    };
    let mut tag = http.fetch_with_headers(&head_req, stop).ok().and_then(|(status, headers, _)| {
        if !(300..400).contains(&status) {
            return None;
        }
        headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("location")).and_then(|(_, v)| update::tag_from_redirect(v))
    });

    // 2. If a proxy followed the redirect or blocked HEAD, GET /releases/latest with Accept: application/json returns {"tag_name": ...}.
    if tag.is_none() && !stop.is_set() {
        let web_req = HttpRequest {
            method: "GET".into(),
            url: LATEST_PAGE.into(),
            headers: vec![("Accept".into(), "application/json".into()), user_agent()],
            timeout_ms: 15_000,
            ..Default::default()
        };
        tag = http.fetch_all(&web_req, 256 << 10, stop).ok().and_then(|(status, body)| {
            if !(200..300).contains(&status) {
                return None;
            }
            update::parse_latest_tag(&String::from_utf8_lossy(&body))
        });
    }

    let tag = tag?;
    if !update::is_newer(&tag, env!("CARGO_PKG_VERSION")) {
        return Some(None);
    }
    let mut release = update::release_from_tag(&tag, None)?;
    // Best-effort SHA-256 extraction from the release tag page (also exempt from API rate limits).
    if !stop.is_set() {
        let page_req = HttpRequest {
            method: "GET".into(),
            url: release.url.clone(),
            headers: vec![user_agent()],
            timeout_ms: 15_000,
            ..Default::default()
        };
        if let Ok((status, body)) = http.fetch_all(&page_req, 2 << 20, stop)
            && (200..300).contains(&status)
        {
            release.sha256 = update::extract_sha256(&String::from_utf8_lossy(&body), &update::asset_name(&release.version));
        }
    }
    Some(Some(release))
}

fn check_via_api(http: &WinHttp, stop: &Stop) -> Result<Option<Release>, String> {
    let req = HttpRequest {
        method: "GET".into(),
        url: LATEST_API.into(),
        headers: vec![("Accept".into(), "application/vnd.github+json".into()), user_agent()],
        timeout_ms: 15_000,
        ..Default::default()
    };
    let (status, body) = http.fetch_all(&req, 2 << 20, stop)?;
    if !(200..300).contains(&status) {
        return Err(update_http_error(status));
    }
    let release = update::parse_release(&String::from_utf8_lossy(&body))?;
    Ok(update::is_newer(&release.version, env!("CARGO_PKG_VERSION")).then_some(release))
}

/// Runs a quiet one-shot check in a short-lived `ocrd-ui.exe check-update` process.
pub fn check_background() {
    let cfg = paths::load_config();
    if cfg.update.check != "auto" {
        return;
    }
    let now = now_ms();
    if now.saturating_sub(cfg.update.checked_at) < CHECK_INTERVAL_MS {
        return;
    }
    let http = WinHttp::new(&cfg.proxy, &secrets::reveal(&cfg.proxy.password), Arc::new(|_, _| {}));
    if let Ok(found) = check(&http, &Stop::default()) {
        let _ = paths::update_config(|c| c.update.checked_at = now);
        if let Some(release) = found.filter(|r| r.version != cfg.update.skip) {
            let packed = update::pack_version(&release.version);
            if packed != 0 {
                let _ = process::tell_daemon(process::WM_UPDATE, packed);
            }
        }
    }
}

/// Downloads the release archive, checks its SHA-256 (when published) and unpacks it to a staging folder.
pub fn download(release: Release, net: &Net, post: &Post) -> Stop {
    let stop = Stop::default();
    let (net, out, halt) = (net.clone(), post.clone(), stop.clone());
    post.task(move || Some(Msg::UpdateReady(fetch_and_stage(&release, &net, &out, &halt))));
    stop
}

fn fetch_and_stage(release: &Release, net: &Net, post: &Post, stop: &Stop) -> Result<PathBuf, String> {
    let io = |e: std::io::Error| e.to_string();
    let target = paths::exe_dir().ok_or("cannot locate installation folder")?;
    ensure_writable(&target)?;

    let updates = paths::home().join("updates");
    std::fs::create_dir_all(&updates).map_err(io)?;
    let part = updates.join(format!("ocrd-{}.zip.part", release.version));
    let mut file = File::create(&part).map_err(io)?;
    let mut received: u64 = 0;
    let mut told = Instant::now();
    let mut bad = None;

    let req = HttpRequest {
        method: "GET".into(),
        url: release.asset.clone(),
        headers: vec![("User-Agent".into(), format!("ocrd/{}", env!("CARGO_PKG_VERSION")))],
        timeout_ms: 60_000,
        ..Default::default()
    };
    let sent = net.get().fetch(&req, stop, &mut |e| {
        match e {
            HttpEvent::Head(s) if !(200..300).contains(&s) => bad = Some(update_http_error(s)),
            HttpEvent::Data(d) => {
                received += d.len() as u64;
                if received as usize > MAX_PACKAGE {
                    bad = Some(t("The answer is too large.").into());
                } else if let Err(e) = file.write_all(&d) {
                    bad = Some(e.to_string());
                } else if told.elapsed() > Duration::from_millis(100) {
                    told = Instant::now();
                    post.send(Msg::UpdateProgress(received, release.size));
                }
            }
            HttpEvent::Head(_) | HttpEvent::End(_) => {}
        }
        bad.is_none()
    });
    drop(file);

    if stop.is_set() {
        let _ = std::fs::remove_file(&part);
        return Err(String::new());
    }
    if let Some(e) = bad {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    if let Err(e) = sent {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    post.send(Msg::UpdateProgress(received, release.size.max(received)));

    let bytes = std::fs::read(&part).map_err(io)?;
    let _ = std::fs::remove_file(&part);
    if let Some(want) = &release.sha256 {
        let got = sha256_of(&bytes[..]).map_err(io)?;
        if got != *want {
            return Err(t("The update package failed verification.").into());
        }
    }

    let stage = updates.join(format!("stage-{}", release.version));
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage).map_err(io)?;
    unpack_release(&bytes, &stage)?;
    Ok(stage)
}

fn ensure_writable(dir: &Path) -> Result<(), String> {
    let probe = dir.join(format!(".ocrd-update-probe-{}", std::process::id()));
    let ok = File::create(&probe).is_ok();
    let _ = std::fs::remove_file(&probe);
    if ok {
        Ok(())
    } else {
        Err(t("Cannot write to the installation folder. Download the update from the release page instead.").into())
    }
}

fn unpack_release(bytes: &[u8], stage: &Path) -> Result<(), String> {
    let package = Package::open(bytes)?;
    let top = package
        .files
        .iter()
        .filter_map(|f| f.name.strip_suffix("ocrd.exe"))
        .filter(|t| t.is_empty() || (t.ends_with('/') && t.matches('/').count() == 1))
        .min_by_key(|t| t.len())
        .ok_or_else(|| t("The update package is incomplete.").to_string())?
        .to_string();
    let required = ["ocrd.exe", "ocrd-ui.exe", "ocrd-ocr.exe"];
    if !required.iter().all(|r| package.files.iter().any(|f| f.name == format!("{top}{r}"))) {
        return Err(t("The update package is incomplete.").into());
    }
    for e in &package.files {
        let Some(rel) = e.name.strip_prefix(&top) else { continue };
        if rel.is_empty() {
            continue;
        }
        let dest = stage.join(rel);
        std::fs::create_dir_all(dest.parent().unwrap_or(stage)).map_err(|e| e.to_string())?;
        let mut out = std::io::BufWriter::new(File::create(&dest).map_err(|e| e.to_string())?);
        package.copy(e, &mut out)?;
        out.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Launches a detached helper script that waits for `ocrd` processes to exit, replaces the
/// installation in place (with rollback on error), and starts the updated `ocrd.exe`.
pub fn apply_and_restart(stage: &Path) -> Result<(), String> {
    let target = paths::exe_dir().ok_or("cannot locate installation folder")?;
    ensure_writable(&target)?;
    let script = stage.parent().unwrap_or(stage).join("apply-update.ps1");
    let body = r#"param([string]$Stage, [string]$Target)
$ErrorActionPreference = 'Stop'
$exes = @('ocrd.exe', 'ocrd-ui.exe', 'ocrd-ocr.exe')
for ($i = 0; $i -lt 75; $i++) {
    $busy = Get-Process -Name 'ocrd', 'ocrd-ui', 'ocrd-ocr' -ErrorAction SilentlyContinue | Where-Object {
        try { $_.Path -and $_.Path.StartsWith($Target, [System.StringComparison]::OrdinalIgnoreCase) } catch { $false }
    }
    if (-not $busy) { break }
    Start-Sleep -Milliseconds 200
}
$backed = @()
try {
    foreach ($e in $exes) {
        $p = Join-Path $Target $e
        if (Test-Path $p) {
            $b = "$p.old"
            if (Test-Path $b) { Remove-Item $b -Force -ErrorAction SilentlyContinue }
            Move-Item -Path $p -Destination $b -Force
            $backed += ,@($p, $b)
        }
    }
    Get-ChildItem -Path $Stage -Force | ForEach-Object {
        if ($_.Name -ieq 'portable') { return }
        Copy-Item -Path $_.FullName -Destination $Target -Recurse -Force
    }
    foreach ($pair in $backed) { Remove-Item $pair[1] -Force -ErrorAction SilentlyContinue }
} catch {
    foreach ($pair in $backed) {
        if (Test-Path $pair[1]) { Move-Item -Path $pair[1] -Destination $pair[0] -Force -ErrorAction SilentlyContinue }
    }
    exit 1
}
Start-Process -FilePath (Join-Path $Target 'ocrd.exe') -WorkingDirectory $Target
Remove-Item -Path $Stage -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path $MyInvocation.MyCommand.Path -Force -ErrorAction SilentlyContinue
"#;
    std::fs::write(&script, body).map_err(|e| e.to_string())?;
    const NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
        .arg(&script)
        .arg(stage)
        .arg(&target)
        .creation_flags(NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    process::close_for_update();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ocrd_core::plugin::pack;

    #[test]
    fn unpacks_valid_release_and_rejects_incomplete() {
        let dir = std::env::temp_dir().join(format!("ocrd-upd-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let bad = pack(&[("ocrd-0.5.0-x64/ocrd.exe".into(), b"a".to_vec())]);
        assert!(unpack_release(&bad, &dir).is_err());

        let good = pack(&[
            ("ocrd-0.5.0-x64/ocrd.exe".into(), b"daemon".to_vec()),
            ("ocrd-0.5.0-x64/ocrd-ui.exe".into(), b"ui".to_vec()),
            ("ocrd-0.5.0-x64/ocrd-ocr.exe".into(), b"ocr".to_vec()),
            ("ocrd-0.5.0-x64/README.md".into(), b"hi".to_vec()),
        ]);
        unpack_release(&good, &dir).unwrap();
        assert_eq!(std::fs::read(dir.join("ocrd.exe")).unwrap(), b"daemon");
        assert_eq!(std::fs::read(dir.join("README.md")).unwrap(), b"hi");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
