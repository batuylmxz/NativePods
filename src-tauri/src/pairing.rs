//! Pairing state, the on-demand Classic Bluetooth scan and PairAsync.
use std::{sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex}, thread, time::{Duration, Instant}};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use windows::{core::{Result, HSTRING}, Devices::{Bluetooth::BluetoothDevice, Enumeration::*}, Foundation::{AsyncStatus, TypedEventHandler}};

static PAIRED: AtomicBool = AtomicBool::new(true);
static SCANNING: AtomicBool = AtomicBool::new(false);
static PAIRING: AtomicBool = AtomicBool::new(false);
static FAILED: AtomicBool = AtomicBool::new(false);
static AUTO: AtomicBool = AtomicBool::new(false);
static KNOWN: Mutex<Vec<Dev>> = Mutex::new(Vec::new());
static FOUND: Mutex<Vec<DeviceInformation>> = Mutex::new(Vec::new());
static OFFERED: Mutex<Option<Instant>> = Mutex::new(None);

#[derive(Clone, serde::Serialize)]
pub struct Dev { id: String, name: String }

#[derive(serde::Serialize)]
pub struct Status { auto: bool, scanning: bool, pairing: bool, failed: bool, paired: Vec<Dev>, found: Vec<Dev> }

pub fn paired() -> bool { PAIRED.load(SeqCst) }

fn is_airpods(name: &str) -> bool { name.to_lowercase().contains("airpods") }

fn dev(d: &DeviceInformation) -> Result<Dev> {
    Ok(Dev { id: d.Id()?.to_string(), name: d.Name()?.to_string() })
}

/// Lists paired devices only, so it never starts a radio inquiry.
fn paired_airpods() -> Result<Vec<Dev>> {
    let selector = BluetoothDevice::GetDeviceSelectorFromPairingState(true)?;
    let all = DeviceInformation::FindAllAsyncAqsFilter(&selector)?.get()?;
    let mut list = Vec::new();
    for i in 0..all.Size()? {
        let d = dev(&all.GetAt(i)?)?;
        if is_airpods(&d.name) { list.push(d); }
    }
    Ok(list)
}

pub fn watch() {
    if crate::audio::demo() { return; }
    thread::spawn(|| loop {
        // A failed query keeps the last answer.
        if let Ok(list) = paired_airpods() {
            PAIRED.store(!list.is_empty(), SeqCst);
            let mut known = KNOWN.lock().unwrap();
            // A fresh pairing made anywhere ends a manual disconnect.
            if list.iter().any(|d| !known.iter().any(|k| k.id == d.id)) { crate::link::resume(); }
            *known = list;
        }
        thread::sleep(Duration::from_secs(2));
    });
}

fn open(app: &AppHandle, auto: bool) {
    AUTO.store(auto, SeqCst);
    let app = app.clone();
    thread::spawn(move || {
        if let Some(w) = app.get_webview_window("pair") {
            let _ = w.set_focus();
            return;
        }
        let builder = WebviewWindowBuilder::new(&app, "pair", WebviewUrl::default())
            .title("NativePods").inner_size(340.0, 380.0).center().decorations(false).resizable(false)
            .always_on_top(true).skip_taskbar(true).focused(!auto).transparent(true).shadow(false);
        if let Ok(window) = builder.build() { crate::dwm::strip(&window); }
    });
}

/// A strong advertisement while nothing is paired. Offered at most once every 10 minutes.
pub fn discovered(app: &AppHandle) {
    if crate::audio::demo() || crate::fullscreen::active() { return; }
    let mut offered = OFFERED.lock().unwrap();
    if offered.is_some_and(|t| t.elapsed() < Duration::from_secs(600)) { return; }
    *offered = Some(Instant::now());
    open(app, true);
}

#[tauri::command]
pub fn open_pairing(app: AppHandle) { open(&app, false); }

#[tauri::command]
pub fn pair_scan(app: AppHandle) {
    if crate::audio::demo() || PAIRING.load(SeqCst) || SCANNING.swap(true, SeqCst) { return; }
    FAILED.store(false, SeqCst);
    FOUND.lock().unwrap().clear();
    thread::spawn(move || {
        if scan(&app).is_err() { FAILED.store(true, SeqCst); }
        SCANNING.store(false, SeqCst);
    });
}

/// 15 seconds at most, and only while the pairing window exists.
fn scan(app: &AppHandle) -> Result<()> {
    let selector = BluetoothDevice::GetDeviceSelectorFromPairingState(false)?;
    let watcher = DeviceInformation::CreateWatcherAqsFilter(&selector)?;
    let added: TypedEventHandler<DeviceWatcher, DeviceInformation> = TypedEventHandler::new(|_, d: &Option<DeviceInformation>| {
        if let Some(d) = d { FOUND.lock().unwrap().push(d.clone()); }
        Ok(())
    });
    // Names often arrive after the first report.
    let updated: TypedEventHandler<DeviceWatcher, DeviceInformationUpdate> = TypedEventHandler::new(|_, u: &Option<DeviceInformationUpdate>| {
        if let Some(u) = u {
            let id: HSTRING = u.Id()?;
            for d in FOUND.lock().unwrap().iter() {
                if d.Id()? == id { d.Update(u)?; }
            }
        }
        Ok(())
    });
    watcher.Added(&added)?;
    watcher.Updated(&updated)?;
    watcher.Start()?;
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(15) && !PAIRING.load(SeqCst) && app.get_webview_window("pair").is_some() {
        thread::sleep(Duration::from_millis(200));
    }
    watcher.Stop()
}

#[tauri::command]
pub fn pair_status() -> Status {
    let found = FOUND.lock().unwrap().iter().filter_map(|d| dev(d).ok()).filter(|d| is_airpods(&d.name)).collect();
    Status {
        auto: AUTO.load(SeqCst), scanning: SCANNING.load(SeqCst), pairing: PAIRING.load(SeqCst), failed: FAILED.load(SeqCst),
        paired: KNOWN.lock().unwrap().clone(), found,
    }
}

#[tauri::command]
pub fn pair_device(id: String) {
    let device = FOUND.lock().unwrap().iter().find(|d| d.Id().is_ok_and(|i| i.to_string() == id)).cloned();
    let Some(device) = device else { FAILED.store(true, SeqCst); return };
    if PAIRING.swap(true, SeqCst) { return; }
    FAILED.store(false, SeqCst);
    thread::spawn(move || {
        let ok = pair(&device).unwrap_or(false);
        FAILED.store(!ok, SeqCst);
        PAIRING.store(false, SeqCst);
        if ok { crate::fix::set_link(true); }
    });
}

/// Custom pairing: desktop apps get no system consent dialog, so confirm it here.
fn pair(device: &DeviceInformation) -> Result<bool> {
    let custom = device.Pairing()?.Custom()?;
    let accept: TypedEventHandler<DeviceInformationCustomPairing, DevicePairingRequestedEventArgs> = TypedEventHandler::new(|_, a: &Option<DevicePairingRequestedEventArgs>| {
        if let Some(a) = a { a.Accept()?; }
        Ok(())
    });
    let token = custom.PairingRequested(&accept)?;
    let result = (|| -> Result<bool> {
        let operation = custom.PairAsync(DevicePairingKinds::ConfirmOnly)?;
        let started = Instant::now();
        while operation.Status()? == AsyncStatus::Started {
            if started.elapsed() > Duration::from_secs(20) {
                operation.Cancel()?;
                return Ok(false);
            }
            thread::sleep(Duration::from_millis(100));
        }
        let status = operation.GetResults()?.Status()?;
        Ok(status == DevicePairingResultStatus::Paired || status == DevicePairingResultStatus::AlreadyPaired)
    })();
    let _ = custom.RemovePairingRequested(token);
    result
}

#[tauri::command]
pub fn open_bluetooth_settings() { let _ = std::process::Command::new("explorer").arg("ms-settings:bluetooth").spawn(); }
