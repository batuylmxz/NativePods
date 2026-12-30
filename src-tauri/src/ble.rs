//! Case-lid popup from Apple's BLE proximity advertisement.
use crate::Transport;
use winpods_core::catalog::MODELS;
use std::{sync::{atomic::{AtomicU64, Ordering::SeqCst}, Mutex}, thread, time::Duration};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use windows::{Devices::Bluetooth::Advertisement::*, Foundation::TypedEventHandler, Storage::Streams::DataReader};

#[derive(Clone, serde::Serialize)]
pub struct Popup { pub name: String, pub left: Option<u8>, pub right: Option<u8>, pub case_level: Option<u8> }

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
        if app.get_webview_window("popup").is_some() {
            // The page restarts its own timers.
            let _ = app.emit_to("popup", "popup", ());
        } else {
            // 8 px taller than the 310 px card: the gap above it.
            let mut builder = WebviewWindowBuilder::new(&app, "popup", WebviewUrl::default())
                .title("WinPods").inner_size(310.0, 318.0).decorations(false).resizable(false)
                .always_on_top(true).skip_taskbar(true).focused(false).transparent(true).shadow(false);
            if let Ok(Some(m)) = app.primary_monitor() {
                let (area, scale) = (m.work_area(), m.scale_factor());
                let x = area.position.x as f64 + (area.size.width as f64 - 310.0 * scale) / 2.0;
                builder = builder.position(x / scale, area.position.y as f64 / scale);
            }
            let Ok(window) = builder.build() else { return };
            crate::dwm::strip(&window);
        }
        // Safety net only; the page closes itself after its fade-out.
        thread::sleep(Duration::from_secs(8));
        if SEQ.load(SeqCst) == seq {
            if let Some(window) = app.get_webview_window("popup") { let _ = window.close(); }
        }
    });
}

/// Returns the lid counter when the data is an open-lid message for the selected model.
fn decode(d: &[u8], model: u16) -> Option<(u8, Popup)> {
    if d.len() != 27 || d[0] != 0x07 || u16::from_le_bytes([d[3], d[4]]) != model || d[8] & 0x08 != 0 { return None; }
    let level = |n: u8| (n <= 10).then_some(n * 10);
    let (current, other) = (level(d[6] & 0x0F), level(d[6] >> 4));
    let (left, right) = if d[5] & 0x20 != 0 { (current, other) } else { (other, current) };
    Some((d[8] & 0x07, Popup { name: String::new(), left, right, case_level: level(d[7] & 0x0F) }))
}

pub fn watch(app: AppHandle) {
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
            if let Some((lid, mut popup)) = decode(&bytes, model.ble_id) {
                if last != Some(lid) && crate::monitor::get_config().popup_enabled {
                    last = Some(lid);
                    popup.name = model.name.into();
                    app.state::<Transport>().lock().unwrap().ble_battery(popup.left, popup.right, popup.case_level);
                    open_popup(&app, popup);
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

#[tauri::command]
pub fn test_popup(app: AppHandle) {
    open_popup(&app, Popup { name: "AirPods Pro 2".into(), left: Some(80), right: Some(80), case_level: Some(60) });
}
