//! Manual Disconnect and Connect. Pairing is never touched.
//! Disconnect disables the audio services (so audio cannot come back by itself), then drops the radio link.
use crate::{audio, device, fix, pairing, Transport};
use std::{ptr::null_mut, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex, OnceLock}, thread, time::{Duration, Instant}};
use tauri::{AppHandle, Emitter, Manager};
use windows_sys::{core::GUID, Win32::{Devices::Bluetooth::*, Foundation::{CloseHandle, HANDLE}, System::IO::DeviceIoControl}};
use nativepods_core::Command;

/// From bthioctl.h. Input is the 8 byte Bluetooth address.
const IOCTL_BTH_DISCONNECT_DEVICE: u32 = 0x0041_000C;

/// Set by Disconnect, cleared by any explicit or outside reconnect.
static MANUAL_DISCONNECT: AtomicBool = AtomicBool::new(false);
static APP: OnceLock<AppHandle> = OnceLock::new();
static RUNNING: Mutex<Option<&'static str>> = Mutex::new(None);
static ERROR: Mutex<Option<(&'static str, Instant)>> = Mutex::new(None);

pub fn manual_disconnect() -> bool { MANUAL_DISCONNECT.load(SeqCst) }
pub fn resume() { MANUAL_DISCONNECT.store(false, SeqCst); }

#[derive(serde::Serialize)]
pub struct LinkStatus { action: &'static str, busy: bool, error: Option<&'static str> }

fn app_connected() -> bool {
    APP.get().is_some_and(|app| app.state::<Transport>().lock().unwrap().state().connected)
}

/// What the button offers: "disconnect", "connect" or "none".
fn status() -> LinkStatus {
    let running = *RUNNING.lock().unwrap();
    let action = running.unwrap_or_else(|| {
        if manual_disconnect() { "connect" }
        else if app_connected() || (!audio::demo() && audio::airpods_present()) { "disconnect" }
        else if pairing::paired() { "connect" }
        else { "none" }
    });
    let error = ERROR.lock().unwrap().filter(|(_, at)| at.elapsed() < Duration::from_secs(5)).map(|(text, _)| text);
    LinkStatus { action, busy: running.is_some(), error }
}

#[tauri::command]
pub fn link_status() -> LinkStatus { status() }

/// Refreshes every window and the tray at once.
fn notify() {
    if let Some(app) = APP.get() { let _ = app.emit("link", ()); }
    crate::tray::refresh();
}

/// Runs one action at a time, so repeated clicks do nothing.
fn run(action: &'static str, work: fn() -> Result<(), &'static str>) {
    if fix::BUSY.swap(true, SeqCst) { return; }
    *RUNNING.lock().unwrap() = Some(action);
    *ERROR.lock().unwrap() = None;
    notify();
    thread::spawn(move || {
        if let Err(text) = work() { *ERROR.lock().unwrap() = Some((text, Instant::now())); }
        *RUNNING.lock().unwrap() = None;
        fix::BUSY.store(false, SeqCst);
        notify();
    });
}

#[tauri::command]
pub fn disconnect() { run("disconnect", cut); }

pub fn connect() { run("connect", restore); }

pub fn toggle() {
    match status().action { "disconnect" => disconnect(), "connect" => connect(), _ => {} }
}

fn wait(limit: Duration, done: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while !done() {
        if start.elapsed() > limit { return false; }
        thread::sleep(Duration::from_millis(200));
    }
    true
}

/// Paired AirPods that currently hold a Bluetooth link.
fn linked() -> Vec<BLUETOOTH_DEVICE_INFO> {
    let mut list = Vec::new();
    unsafe {
        let mut search: BLUETOOTH_DEVICE_SEARCH_PARAMS = std::mem::zeroed();
        search.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32;
        search.fReturnConnected = 1;
        search.fReturnAuthenticated = 1;
        search.fReturnRemembered = 1;
        let mut info: BLUETOOTH_DEVICE_INFO = std::mem::zeroed();
        info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
        let find = BluetoothFindFirstDevice(&search, &mut info);
        if find == 0 { return list; }
        loop {
            if info.fConnected != 0 && String::from_utf16_lossy(&info.szName).to_lowercase().contains("airpods") { list.push(info); }
            if BluetoothFindNextDevice(find, &mut info) == 0 { break; }
        }
        BluetoothFindDeviceClose(find);
    }
    list
}

/// False if Windows refused. "Already in that state" counts as success.
fn set_service(info: &BLUETOOTH_DEVICE_INFO, short: u32, state: u32) -> bool {
    let guid = GUID::from_u128(((short as u128) << 96) | 0x0000_0000_0000_1000_8000_00805f9b34fb);
    let code = unsafe { BluetoothSetServiceState(0, info, &guid, state) };
    // 87 and 0x80070057 are "invalid parameter", returned when nothing has to change.
    code == 0 || code == 87 || code == 0x8007_0057
}

/// Asks every local radio to drop the link to this address.
fn drop_link(info: &BLUETOOTH_DEVICE_INFO) {
    unsafe {
        let address: u64 = info.Address.Anonymous.ullLong;
        let params = BLUETOOTH_FIND_RADIO_PARAMS { dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32 };
        let mut radio: HANDLE = 0;
        let find = BluetoothFindFirstRadio(&params, &mut radio);
        if find == 0 { return; }
        loop {
            let mut returned = 0u32;
            // A radio that does not hold this link just fails; the caller verifies the result.
            DeviceIoControl(radio, IOCTL_BTH_DISCONNECT_DEVICE, &address as *const u64 as _, 8, null_mut(), 0, &mut returned, null_mut());
            CloseHandle(radio);
            if BluetoothFindNextRadio(find, &mut radio) == 0 { break; }
        }
        BluetoothFindRadioClose(find);
    }
}

fn cut() -> Result<(), &'static str> {
    if audio::demo() {
        if app_connected() { handoff(); }
        MANUAL_DISCONNECT.store(true, SeqCst);
        return Ok(());
    }
    let targets = linked();
    if targets.is_empty() {
        return if app_connected() || audio::airpods_present() { Err("AirPods not found") } else { Ok(()) };
    }
    // From here the MagicAAP loop stays away and late packets are ignored.
    MANUAL_DISCONNECT.store(true, SeqCst);
    device::release();
    let mut disabled = Vec::new();
    let mut services_off = true;
    for info in &targets {
        for short in [AudioSinkServiceClassID_UUID16 as u32, HandsfreeServiceClassID_UUID16 as u32] {
            if set_service(info, short, 0) { disabled.push((*info, short)); } else { services_off = false; }
        }
        drop_link(info);
    }
    let link_down = wait(Duration::from_secs(4), || linked().is_empty());
    wait(Duration::from_secs(3), || !audio::airpods_present());
    match (services_off, link_down) {
        (true, true) => Ok(()),
        (true, false) => Err("Audio off, still linked"),
        (false, true) => Err("Off, but may reconnect"),
        (false, false) => {
            // Nothing worth keeping: put back what was switched off.
            for (info, short) in &disabled { set_service(info, *short, 1); }
            resume();
            Err("Couldn't disconnect")
        }
    }
}

fn restore() -> Result<(), &'static str> {
    resume();
    if audio::demo() {
        if !app_connected() { handoff(); }
        return Ok(());
    }
    // Disable then enable, the same cycle the project already used to connect.
    fix::set_services(&[(0, 1000), (1, 500)], true);
    if wait(Duration::from_secs(8), || app_connected() || audio::airpods_present()) { Ok(()) } else { Err("Couldn't connect") }
}

fn handoff() {
    if let Some(app) = APP.get() { let _ = app.state::<Transport>().lock().unwrap().apply(Command::Handoff); }
}

/// If the AirPods audio device comes back from outside NativePods, the manual hold ends.
pub fn start(app: AppHandle) {
    let _ = APP.set(app);
    if audio::demo() { return; }
    thread::spawn(|| {
        let mut seen = 0;
        loop {
            thread::sleep(Duration::from_secs(1));
            let idle = RUNNING.lock().unwrap().is_none();
            seen = if idle && manual_disconnect() && audio::airpods_present() { seen + 1 } else { 0 };
            if seen >= 2 {
                resume();
                notify();
            }
        }
    });
}
