#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use nativepods_core::{catalog::{Model, MODELS}, mock::Mock, AapTransport, Command, DeviceState};
use std::sync::Mutex;

mod audio;
mod ble;
mod device;
mod dwm;
mod pairing;
mod h2;
mod fix;
mod hud;
mod fullscreen;
mod hotkey;
mod lowlat;
mod link;
mod flyout;
mod monitor;
mod media;
mod tray;
mod update;

pub type Transport = Mutex<Box<dyn AapTransport>>;

#[tauri::command]
fn get_state(t: tauri::State<'_, Transport>) -> DeviceState {
    t.lock().unwrap().state()
}

#[tauri::command]
fn get_models() -> Vec<Model> {
    MODELS.to_vec()
}

#[tauri::command]
fn send(command: Command, t: tauri::State<'_, Transport>) -> Result<DeviceState, String> {
    let mut t = t.lock().unwrap();
    t.apply(command)?;
    Ok(t.state())
}

fn main() {
    let transport: Transport = Mutex::new(if std::env::args().any(|a| a == "--demo") {
        Box::new(Mock::default()) as Box<dyn AapTransport>
    } else {
        Box::new(device::Device::start())
    });
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| tray::show(app)))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--minimized"])))
        .manage(transport)
        .setup(|app| {
            if let Some(w) = tauri::Manager::get_webview_window(app.handle(), "main") { dwm::strip(&w); }
            link::start(app.handle().clone());
            pairing::watch();
            ble::watch(app.handle().clone());
            audio::guard();
            hud::create(app.handle())?;
            lowlat::start();
            hotkey::start(app.handle().clone());
            if std::env::args().any(|a| a == "--minimized") {
                // Load the page once so saved preferences apply, then stay in the tray only.
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(8));
                    if let Some(w) = tauri::Manager::get_webview_window(&handle, "main") {
                        if !w.is_visible().unwrap_or(true) { let _ = w.destroy(); }
                    }
                });
            } else {
                tray::show(app.handle());
            }
            monitor::start(app.handle().clone());
            Ok(tray::create(app.handle())?)
        })
        .invoke_handler(tauri::generate_handler![get_state, get_models, send, ble::get_popup, ble::close_popup, audio::audio_state, audio::set_volume, audio::set_device, audio::set_mic_guard, fix::fix_audio, hud::hud_hide, hud::test_hud, hud::preview_hud, lowlat::low_latency, lowlat::set_low_latency, hud::window_action, monitor::get_config, monitor::set_cap, monitor::set_option, audio::set_balance, ble::test_popup, device::driver_present, device::diagnostics, device::open_driver_setup, device::open_log, audio::link_state, fix::set_link, link::disconnect, link::link_status, flyout::open_main, dwm::set_glass, tray::get_autostart, tray::set_autostart, pairing::open_pairing, pairing::pair_scan, pairing::pair_status, pairing::pair_device, pairing::open_bluetooth_settings, update::check_for_updates, update::dismiss_update, update::open_release])
        .build(tauri::generate_context!())
        .expect("failed to start NativePods")
        .run(|_, event| {
            // Closing the window keeps the tray process alive.
            if let tauri::RunEvent::ExitRequested { api, code: None, .. } = event {
                api.prevent_exit();
            }
        });
}
