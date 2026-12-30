//! "Fix Audio": restart the Bluetooth audio services, re-handshake, restore the output.
use crate::{audio, device};
use std::{sync::atomic::{AtomicBool, Ordering}, thread, time::Duration};
use windows_sys::{core::GUID, Win32::Devices::Bluetooth::*};

static BUSY: AtomicBool = AtomicBool::new(false);
pub fn busy() -> bool { BUSY.load(Ordering::SeqCst) }
fn set_services(states: &[(u32, u64)], include_paired: bool) {
    unsafe {
        let mut search: BLUETOOTH_DEVICE_SEARCH_PARAMS = std::mem::zeroed();
        search.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32;
        search.fReturnConnected = 1;
        search.fReturnAuthenticated = include_paired as i32;
        search.fReturnRemembered = include_paired as i32;
        let mut info: BLUETOOTH_DEVICE_INFO = std::mem::zeroed();
        info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
        let find = BluetoothFindFirstDevice(&search, &mut info);
        if find == 0 { return; }
        loop {
            if String::from_utf16_lossy(&info.szName).to_lowercase().contains("airpods") {
                for &(state, pause) in states {
                    for short in [AudioSinkServiceClassID_UUID16, HandsfreeServiceClassID_UUID16] {
                        // SDK short ids on the Bluetooth SIG base UUID.
                        let guid = GUID::from_u128(((short as u128) << 96) | 0x0000_0000_0000_1000_8000_00805f9b34fb);
                                                // Retry so a service is never left disabled.
                        for _ in 0..3 {
                            if BluetoothSetServiceState(0, &info, &guid, state) == 0 { break; }
                            thread::sleep(Duration::from_millis(500));
                        }
                    }
                    thread::sleep(Duration::from_millis(pause));
                }
            }
            if BluetoothFindNextDevice(find, &mut info) == 0 { break; }
        }
        BluetoothFindDeviceClose(find);
    }
}

#[tauri::command]
pub fn fix_audio() {
    if audio::demo() || BUSY.swap(true, Ordering::SeqCst) { return; }
    thread::spawn(|| {
        set_services(&[(0, 1500), (1, 500)], false);
        // The endpoint needs a few seconds to come back.
        for _ in 0..16 {
            thread::sleep(Duration::from_millis(500));
            if audio::use_airpods_output() { break; }
        }
        device::rehandshake();
        BUSY.store(false, Ordering::SeqCst);
    });
}

/// Connect (also "Switch Here") or disconnect by toggling the Bluetooth audio services.
#[tauri::command]
pub fn set_link(connect: bool) {
    if audio::demo() || BUSY.swap(true, Ordering::SeqCst) { return; }
    thread::spawn(move || {
        let states: &[(u32, u64)] = if connect { &[(0, 1000), (1, 500)] } else { &[(0, 0)] };
        set_services(states, true);
        BUSY.store(false, Ordering::SeqCst);
    });
}
