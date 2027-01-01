//! Lightweight update check against GitHub Releases. Nothing is downloaded or installed here.
use crate::monitor;
use serde::Serialize;
use std::{sync::Mutex, time::{Duration, SystemTime, UNIX_EPOCH}};

const GITHUB_REPO: &str = "batuylmxz/NativePods";
const AUTO_INTERVAL: u64 = 12 * 60 * 60;

#[derive(Clone, Serialize)]
pub struct UpdateInfo {
    status: &'static str,
    current_version: String,
    latest_version: Option<String>,
    release_url: Option<String>,
    published_at: Option<String>,
}

/// Last answer from GitHub, so a reopened window keeps its banner. The lock also serialises requests.
static LAST: Mutex<Option<UpdateInfo>> = Mutex::new(None);

fn parse(version: &str) -> Option<[u64; 3]> {
    let core = version.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next()?;
    let mut parts = [0; 3];
    for (i, part) in core.split('.').enumerate() {
        *parts.get_mut(i)? = part.parse().ok()?;
    }
    Some(parts)
}

fn fetch(current: &str) -> UpdateInfo {
    let mut info = UpdateInfo { status: "error", current_version: current.into(), latest_version: None, release_url: None, published_at: None };
    let response = ureq::get(&format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest"))
        .timeout(Duration::from_secs(7))
        .set("User-Agent", &format!("NativePods/{current}"))
        .set("Accept", "application/vnd.github+json")
        .call();
    let body = match response {
        Ok(r) => r.into_string(),
        Err(ureq::Error::Status(code, _)) => {
            info.status = match code { 404 => "no_releases", 403 | 429 => "rate_limited", _ => "error" };
            return info;
        }
        Err(ureq::Error::Transport(_)) => { info.status = "offline"; return info; }
    };
    let Ok(body) = body else { info.status = "offline"; return info };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) else { return info };
    let text = |key: &str| json[key].as_str().map(str::to_owned);
    let Some(tag) = text("tag_name") else { return info };
    let (Some(latest), Some(mine)) = (parse(&tag), parse(current)) else { return info };
    info.status = if latest > mine { "update_available" } else { "up_to_date" };
    info.latest_version = Some(tag.trim_start_matches(['v', 'V']).to_owned());
    info.release_url = text("html_url");
    info.published_at = text("published_at");
    info
}

fn check(current: &str, manual: bool) -> Option<UpdateInfo> {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if !manual {
        let checked = monitor::update(|_| {}).last_update_check_unix;
        // A timestamp in the future means the clock moved, so check again.
        if checked.is_some_and(|t| now >= t && now - t < AUTO_INTERVAL) {
            return last.clone();
        }
    }
    let info = fetch(current);
    // Being offline does not count, so a boot without network does not block the next 12 hours.
    if info.status != "offline" {
        monitor::update(|c| c.last_update_check_unix = Some(now));
    }
    if matches!(info.status, "up_to_date" | "update_available" | "no_releases") {
        *last = Some(info.clone());
    }
    Some(info)
}

/// Returns nothing when an automatic check is not due and there is no earlier answer.
#[tauri::command]
pub async fn check_for_updates(app: tauri::AppHandle, manual: bool) -> Option<UpdateInfo> {
    let current = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || check(&current, manual)).await.ok().flatten()
}

#[tauri::command]
pub fn dismiss_update(version: String) {
    monitor::update(|c| c.dismissed_update_version = Some(version));
}

#[tauri::command]
pub fn open_release(url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/") {
        return Err("Blocked: not a GitHub link".into());
    }
    std::process::Command::new("explorer").arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}
