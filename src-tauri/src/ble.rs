//! Case-lid popup from Apple's BLE proximity advertisement.
use crate::Transport;
use nativepods_core::catalog::{Model, MODELS, UNKNOWN};
use std::{sync::{atomic::{AtomicU64, Ordering::SeqCst}, Mutex}, thread, time::{Duration, Instant}};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use windows::{Devices::Bluetooth::Advertisement::*, Foundation::TypedEventHandler, Storage::Streams::DataReader};

#[derive(Clone, serde::Serialize)]
pub struct Popup { pub model: Model, pub name: String, pub left: Option<u8>, pub right: Option<u8>, pub case_level: Option<u8> }

static POPUP: Mutex<Option<Popup>> = Mutex::new(None);
static SEQ: AtomicU64 = AtomicU64::new(0);

#[tauri::command]
pub fn get_popup() -> Option<Popup> { POPUP.lock().unwrap().clone() }

#[tauri::command]
pub fn close_popup(window: tauri::WebviewWindow) { let _ = window.close(); }

pub fn open_popup(app: &AppHandle, popup: Popup) {
    if crate::fullscreen::active() { return; }
    *POPUP.lock().unwrap() = Some(popup);
    let app = app.clone();
    let seq = SEQ.fetch_add(1, SeqCst) + 1;
    thread::spawn(move || {
        let existing = app.get_webview_window("popup");
        let is_new = existing.is_none();
        let window = match existing {
            Some(window) => window,
            None => {
                let builder = WebviewWindowBuilder::new(&app, "popup", WebviewUrl::default())
                    .title("NativePods").inner_size(310.0, 318.0).decorations(false).resizable(false)
                    .always_on_top(true).skip_taskbar(true).focused(false).transparent(true).shadow(false);
                let Ok(window) = builder.build() else { return };
                crate::dwm::strip(&window);
                window
            }
        };
        place(&app, &window);
        // The page restarts its own timers; a new window does so on load.
        if !is_new { let _ = app.emit_to("popup", "popup", ()); }
        // Safety net only; the page closes itself after its fade-out.
        thread::sleep(Duration::from_secs(8));
        if SEQ.load(SeqCst) == seq {
            if let Some(window) = app.get_webview_window("popup") { let _ = window.close(); }
        }
    });
}

/// Sizes the popup for the chosen style: a small click-through capsule, or the large card.
fn place(app: &AppHandle, window: &tauri::WebviewWindow) {
    let config = crate::monitor::get_config();
    let (width, height) = if config.popup_compact { (340.0, 100.0) } else { (310.0, 318.0) };
    // The capsule follows the HUD position setting; the card is always centred.
    let share = match (config.popup_compact, config.hud_position) { (true, 1) => 0.0, (true, 2) => 1.0, _ => 0.5 };
    let _ = window.set_ignore_cursor_events(config.popup_compact);
    if let Ok(Some(m)) = app.primary_monitor() {
        let (area, scale) = (m.work_area(), m.scale_factor());
        let x = area.position.x as f64 + (area.size.width as f64 - width * scale) * share;
        let _ = window.set_position(tauri::PhysicalPosition::new(x, area.position.y as f64));
    }
    let _ = window.set_size(tauri::LogicalSize::new(width, height));
}

/// Returns the lid counter when the data is an open-lid message for the selected model.
fn decode(d: &[u8], model: u16) -> Option<(u8, Popup)> {
    if d.len() != 27 || d[0] != 0x07 || u16::from_le_bytes([d[3], d[4]]) != model || d[8] & 0x08 != 0 { return None; }
    let level = |n: u8| (n <= 10).then_some(n * 10);
    let (current, other) = (level(d[6] & 0x0F), level(d[6] >> 4));
    let (left, right) = if d[5] & 0x20 != 0 { (current, other) } else { (other, current) };
    Some((d[8] & 0x07, Popup { model: UNKNOWN, name: String::new(), left, right, case_level: level(d[7] & 0x0F) }))
}

/// Shows the "Connected" popup once, at the moment the AirPods connect.
fn announce(app: AppHandle) {
    thread::spawn(move || {
        let mut latch = nativepods_core::sync::ConnectLatch::new();
        let mut pending: Option<Instant> = None;
        loop {
            thread::sleep(Duration::from_millis(500));
            let s = app.state::<Transport>().lock().unwrap().state();
            if s.mock { continue; }
            let off = crate::link::manual_disconnect();
            let linked = !off && (s.connected || crate::audio::airpods_present());
            if latch.update(linked, off, Instant::now()) { pending = Some(Instant::now()); }
            if !linked { pending = None; }
            let Some(since) = pending else { continue };
            // Give the model and battery a moment to arrive.
            let ready = s.connected && (s.left.battery.is_some() || s.right.battery.is_some());
            if !ready && since.elapsed() < Duration::from_secs(5) { continue; }
            pending = None;
            if crate::monitor::get_config().popup_enabled {
                open_popup(&app, Popup { model: s.model, name: s.model.name.into(), left: s.left.battery, right: s.right.battery, case_level: s.case_battery });
            }
        }
    });
}

pub fn watch(app: AppHandle) {
    announce(app.clone());
    thread::spawn(move || { let _ = run(app); });
}

fn run(app: AppHandle) -> windows::core::Result<()> {
    let watcher = BluetoothLEAdvertisementWatcher::new()?;
    watcher.SetScanningMode(BluetoothLEScanningMode::Active)?;
    let mut last = None;
    let handler: TypedEventHandler<BluetoothLEAdvertisementWatcher, BluetoothLEAdvertisementReceivedEventArgs> = TypedEventHandler::new(move |_, args: &Option<BluetoothLEAdvertisementReceivedEventArgs>| {
        let Some(args) = args.as_ref() else { return Ok(()) };
        // Only very close devices, to avoid other people's AirPods.
        let rssi = args.RawSignalStrengthInDBm()?;
        if rssi < -60 { return Ok(()); }
        for item in args.Advertisement()?.ManufacturerData()? {
            if item.CompanyId()? != 0x004C { continue; }
            let buffer = item.Data()?;
            let mut bytes = vec![0u8; buffer.Length()? as usize];
            DataReader::FromBuffer(&buffer)?.ReadBytes(&mut bytes)?;
            if !crate::pairing::paired() {
                // Forget the old lid counter and cached levels; only offer to pair.
                last = None;
                *POPUP.lock().unwrap() = None;
                let known = bytes.len() > 4 && bytes[0] == 0x07 && MODELS.iter().any(|m| m.ble_id == u16::from_le_bytes([bytes[3], bytes[4]]));
                if known && rssi >= -50 { crate::pairing::discovered(&app); }
                continue;
            }
            let model = app.state::<Transport>().lock().unwrap().state().model;
            if let Some((lid, popup)) = decode(&bytes, model.ble_id) {
                // Lid messages only supply battery levels; the popup follows the connection.
                if last != Some(lid) {
                    last = Some(lid);
                    app.state::<Transport>().lock().unwrap().ble_battery(popup.left, popup.right, popup.case_level);
                }
            }
        }
        Ok(())
    });
    watcher.Received(&handler)?;
    loop {
        if watcher.Status()? != BluetoothLEAdvertisementWatcherStatus::Started {
            let _ = watcher.Start();
        }
        thread::sleep(Duration::from_secs(10));
    }
}

/// The connected AirPods with their real levels; neutral sample data only when nothing is connected.
#[tauri::command]
pub fn test_popup(app: AppHandle) {
    // The transport lock is released at the end of this statement, before the popup opens.
    let s = app.state::<Transport>().lock().unwrap().state();
    let popup = if s.connected {
        Popup { model: s.model, name: s.model.name.into(), left: s.left.battery, right: s.right.battery, case_level: s.case_battery }
    } else {
        Popup { model: UNKNOWN, name: UNKNOWN.name.into(), left: Some(80), right: Some(80), case_level: Some(60) }
    };
    open_popup(&app, popup);
}
