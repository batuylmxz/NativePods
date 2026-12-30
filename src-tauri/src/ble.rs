//! Case-lid popup from Apple's BLE proximity advertisement.
use crate::Transport;
use std::{sync::Mutex, thread, time::Duration};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use windows::{Devices::Bluetooth::Advertisement::*, Foundation::TypedEventHandler, Storage::Streams::DataReader};

#[derive(Clone, serde::Serialize)]
pub struct Popup { pub name: String, pub left: Option<u8>, pub right: Option<u8>, pub case_level: Option<u8> }

static POPUP: Mutex<Option<Popup>> = Mutex::new(None);

#[tauri::command]
pub fn get_popup() -> Option<Popup> { POPUP.lock().unwrap().clone() }

#[tauri::command]
pub fn close_popup(window: tauri::WebviewWindow) { let _ = window.close(); }

pub fn open_popup(app: &AppHandle, popup: Popup) {
    if crate::fullscreen::active() { return; }
    *POPUP.lock().unwrap() = Some(popup);
    let app = app.clone();
    thread::spawn(move || {
        if app.get_webview_window("popup").is_some() { return; }
        let mut builder = WebviewWindowBuilder::new(&app, "popup", WebviewUrl::default())
            .title("WinPods").inner_size(310.0, 310.0).decorations(false).resizable(false)
            .always_on_top(true).skip_taskbar(true).focused(false).transparent(true).shadow(false);
        if let Ok(Some(m)) = app.primary_monitor() {
            let size = m.size().to_logical::<f64>(m.scale_factor());
            builder = builder.position((size.width - 340.0) / 2.0, size.height - 390.0);
        }
        if let Ok(window) = builder.build() {
            thread::sleep(Duration::from_secs(12));
            let _ = window.close();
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
        if args.RawSignalStrengthInDBm()? < -60 { return Ok(()); }
        for item in args.Advertisement()?.ManufacturerData()? {
            if item.CompanyId()? != 0x004C { continue; }
            let buffer = item.Data()?;
            let mut bytes = vec![0u8; buffer.Length()? as usize];
            DataReader::FromBuffer(&buffer)?.ReadBytes(&mut bytes)?;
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
