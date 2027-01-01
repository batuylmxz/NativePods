//! Watches volume and mode: AirPods volume memory, safety cap and HUD.
use crate::{audio, hud, Transport};
use std::{path::PathBuf, sync::{atomic::Ordering, Mutex}, thread, time::{Duration, Instant}};
use tauri::{AppHandle, Manager};
use nativepods_core::{config::{self, Config}, sync::Origin, Mode};

static CONFIG: Mutex<Option<Config>> = Mutex::new(None);

fn path() -> PathBuf {
    // Same folder the uninstaller offers to delete.
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("io.github.nativepods").join("config.json")
}

pub fn update(change: impl FnOnce(&mut Config)) -> Config {
    let mut slot = CONFIG.lock().unwrap();
    let config = slot.get_or_insert_with(|| config::load(&path()));
    let before = config.clone();
    change(config);
    if *config != before { let _ = config::save(&path(), config); }
    config.clone()
}

#[tauri::command]
pub fn get_config() -> Config { update(|_| {}) }

#[tauri::command]
pub fn set_option(name: String, value: u8) {
    update(|c| match name.as_str() {
        "auto_pause" => c.auto_pause = value != 0,
        "auto_resume" => c.auto_resume = value != 0,
        "micro_fade" => c.micro_fade = value != 0,
        "popup_enabled" => c.popup_enabled = value != 0,
        "onboarding_completed" => c.onboarding_completed = value != 0,
        "popup_compact" => c.popup_compact = value != 0,
        "solid" => c.solid = value != 0,
        "hud_position" => c.hud_position = value.min(2),
        "low_toast" => c.low_toast = value.min(50),
        _ => {}
    });
}

#[tauri::command]
pub fn set_cap(enabled: bool, cap: u8) {
    update(|c| { c.volume_cap_enabled = enabled; c.volume_cap = cap.clamp(10, 100); });
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let (mut on_airpods, mut last, mut mode) = (false, None::<u8>, None::<Mode>);
        let mut pending: Option<(u8, Instant)> = None;
        loop {
            thread::sleep(Duration::from_millis(150));
            let state = app.state::<Transport>().lock().unwrap().state();
            if state.connected {
                if mode.is_some_and(|m| m != state.mode && m != Mode::Unknown) {
                    hud::show(&app, match state.mode { Mode::Unknown => "Unknown", Mode::Off => "Off", Mode::Transparency => "Transparency", Mode::Adaptive => "Adaptive", Mode::NoiseCancellation => "Noise Cancellation" }.into());
                }
                mode = Some(state.mode);
            } else {
                mode = None;
            }
            // Fades and ducking are temporary: never remember or announce them.
            if state.mock { continue; }
            if audio::FADING.load(Ordering::SeqCst) || audio::ducked() { continue; }
            let (Some(level), name) = (audio::level(), audio::default_name()) else { continue };
            if name.is_empty() { continue; }
            let airpods = name.to_lowercase().contains("airpods");
            if airpods != on_airpods {
                on_airpods = airpods;
                pending = None;
                last = Some(level);
                if airpods {
                    let c = update(|_| {});
                    let mut target = c.airpods_volume.unwrap_or(level);
                    if c.volume_cap_enabled { target = target.min(c.volume_cap); }
                    let _ = audio::set_level(target, Origin::SafeCap);
                    last = Some(target);
                }
                continue;
            }
            if last.is_some_and(|v| v != level) {
                let origin = audio::origin_of(level);
                if matches!(origin, Origin::Ui | Origin::Windows) {
                                        if airpods { pending = Some((level, Instant::now())); }
                }
            }
            last = Some(level);
            if let Some((value, at)) = pending {
                if at.elapsed() > Duration::from_secs(1) {
                    update(|c| c.airpods_volume = Some(value));
                    pending = None;
                }
            }
        }
    });
}
