//! Volume, default device switching and microphone guard (Windows Core Audio).
use std::{sync::{atomic::AtomicBool, Mutex}, thread, time::{Duration, Instant}};
use nativepods_core::sync::{Guard, Origin};
use windows::core::{interface, IUnknown, IUnknown_Vtbl, Result, GUID, HRESULT, HSTRING, PCWSTR};
use windows::Win32::{Devices::FunctionDiscovery::PKEY_Device_FriendlyName, Media::Audio::{Endpoints::IAudioEndpointVolume, *}, System::Com::*};

// Not in the Windows SDK, so officially unverifiable. Both GUIDs match the third-party
// com-policy-config 0.6.0 crate. Only the last method is called.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn m0(&self); fn m1(&self); fn m2(&self); fn m3(&self); fn m4(&self);
    fn m5(&self); fn m6(&self); fn m7(&self); fn m8(&self); fn m9(&self);
    fn set_default_endpoint(&self, id: PCWSTR, role: ERole) -> HRESULT;
}

#[derive(serde::Serialize)]
pub struct Dev { id: String, name: String, active: bool }

#[derive(serde::Serialize)]
pub struct Audio { volume: u8, outputs: Vec<Dev>, inputs: Vec<Dev> }

static GUARD: Mutex<Option<String>> = Mutex::new(None);

fn enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
    }
}

fn info(device: &IMMDevice) -> Result<(String, String)> {
    unsafe {
        let raw = device.GetId()?;
        let id = raw.to_string().unwrap_or_default();
        CoTaskMemFree(Some(raw.0 as *const _));
        let name = device.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
        Ok((id, name))
    }
}

fn list(flow: EDataFlow) -> Result<Vec<Dev>> {
    let all = enumerator()?;
    unsafe {
        let current = all.GetDefaultAudioEndpoint(flow, eConsole).and_then(|d| info(&d)).map(|i| i.0).unwrap_or_default();
        let devices = all.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
        (0..devices.GetCount()?)
            .map(|n| info(&devices.Item(n)?).map(|(id, name)| Dev { active: id == current, id, name }))
            .collect()
    }
}

fn volume() -> Result<IAudioEndpointVolume> {
    unsafe { enumerator()?.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None) }
}

/// The simulator must never change the real system.
pub fn demo() -> bool { std::env::args().any(|a| a == "--demo") }

fn switch(id: &str) -> Result<()> {
    if demo() { return Ok(()); }
    let wide = HSTRING::from(id);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let policy: IPolicyConfig = CoCreateInstance(&GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9), None, CLSCTX_ALL)?;
        for role in [eConsole, eMultimedia, eCommunications] {
            policy.set_default_endpoint(PCWSTR(wide.as_ptr()), role).ok()?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn audio_state() -> std::result::Result<Audio, String> {
    let read = || -> Result<Audio> {
        let level = unsafe { volume()?.GetMasterVolumeLevelScalar()? };
        Ok(Audio { volume: (level * 100.0).round() as u8, outputs: list(eRender)?, inputs: list(eCapture)? })
    };
    read().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_volume(value: u8) -> std::result::Result<(), String> {
    set_level(value, Origin::Ui).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_device(id: String) -> std::result::Result<(), String> {
    switch(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_mic_guard(id: Option<String>) {
    *GUARD.lock().unwrap() = id;
}

/// Puts the chosen microphone back whenever Windows makes the AirPods mic the default.
pub fn guard() {
    thread::spawn(|| loop {
        thread::sleep(Duration::from_secs(2));
        let Some(wanted) = GUARD.lock().unwrap().clone() else { continue };
        if list(eCapture).is_ok_and(|l| l.iter().any(|d| d.active && d.name.to_lowercase().contains("airpods"))) {
            let _ = switch(&wanted);
        }
    });
}

static BEFORE_DUCK: Mutex<Option<f32>> = Mutex::new(None);

/// Lowers the volume to 30% of its level, or restores it.
pub fn duck(on: bool) {
    let Ok(endpoint) = volume() else { return };
    let mut saved = BEFORE_DUCK.lock().unwrap();
    unsafe {
        if on && saved.is_none() {
            if let Ok(level) = endpoint.GetMasterVolumeLevelScalar() {
                *saved = Some(level);
                ORIGIN.lock().unwrap().record(Origin::Fade, (level * 30.0).round() as u8, Instant::now());
                let _ = endpoint.SetMasterVolumeLevelScalar(level * 0.3, std::ptr::null());
            }
        } else if !on {
            if let Some(level) = saved.take() {
                ORIGIN.lock().unwrap().record(Origin::Fade, (level * 100.0).round() as u8, Instant::now());
                let _ = endpoint.SetMasterVolumeLevelScalar(level, std::ptr::null());
            }
        }
    }
}

pub static FADING: AtomicBool = AtomicBool::new(false);
static ORIGIN: Mutex<Guard> = Mutex::new(Guard::new());

pub fn level() -> Option<u8> {
    let value = unsafe { volume().ok()?.GetMasterVolumeLevelScalar().ok()? };
    Some((value * 100.0).round() as u8)
}

pub fn set_level(value: u8, origin: Origin) -> Result<()> {
    let value = value.min(100);
    if demo() { return Ok(()); }
    if !ORIGIN.lock().unwrap().record(origin, value, Instant::now()) { return Ok(()); }
    unsafe { volume()?.SetMasterVolumeLevelScalar(value as f32 / 100.0, std::ptr::null()) }
}

pub fn origin_of(value: u8) -> Origin {
    ORIGIN.lock().unwrap().origin_of(value, Instant::now(), Origin::Windows)
}

/// Ramps the volume over about 150 ms.
pub fn fade(from: u8, to: u8) {
    for step in 1..=10i32 {
        let value = from as i32 + (to as i32 - from as i32) * step / 10;
        let _ = set_level(value as u8, Origin::Fade);
        thread::sleep(Duration::from_millis(15));
    }
}

pub fn ducked() -> bool { BEFORE_DUCK.lock().unwrap().is_some() }

pub fn default_name() -> String {
    list(eRender).ok().and_then(|l| l.into_iter().find(|d| d.active)).map(|d| d.name).unwrap_or_default()
}

/// Makes the stereo AirPods endpoint the default output again.
pub fn use_airpods_output() -> bool {
    let Ok(all) = list(eRender) else { return false };
    all.iter()
        .find(|d| { let n = d.name.to_lowercase(); n.contains("airpods") && !n.contains("hands-free") })
        .is_some_and(|d| switch(&d.id).is_ok())
}

#[derive(serde::Serialize)]
pub struct Link { present: bool, hfp: bool }

/// HFP is assumed while any app is recording from the AirPods microphone.
#[tauri::command]
pub fn link_state() -> Link {
    let is_airpods = |d: &Dev| d.name.to_lowercase().contains("airpods");
    let present = list(eRender).is_ok_and(|l| l.iter().any(is_airpods));
    let recording = |id: &str| -> Result<bool> {
        unsafe {
            let wide = HSTRING::from(id);
            let manager: IAudioSessionManager2 = enumerator()?.GetDevice(PCWSTR(wide.as_ptr()))?.Activate(CLSCTX_ALL, None)?;
            let sessions = manager.GetSessionEnumerator()?;
            for i in 0..sessions.GetCount()? {
                if sessions.GetSession(i)?.GetState()? == AudioSessionStateActive { return Ok(true); }
            }
            Ok(false)
        }
    };
    let hfp = list(eCapture).is_ok_and(|l| l.iter().filter(|d| is_airpods(d)).any(|d| recording(&d.id).unwrap_or(false)));
    Link { present, hfp }
}

/// Any active AirPods playback device, stereo or hands-free.
pub fn airpods_present() -> bool {
    list(eRender).is_ok_and(|l| l.iter().any(|d| d.name.to_lowercase().contains("airpods")))
}

pub fn airpods_output() -> Option<String> {
    list(eRender).ok()?.into_iter()
        .find(|d| { let n = d.name.to_lowercase(); n.contains("airpods") && !n.contains("hands-free") })
        .map(|d| d.id)
}

/// 0 = left only, 50 = centred, 100 = right only.
#[tauri::command]
pub fn set_balance(value: u8) {
    if demo() { return; }
    let Ok(endpoint) = volume() else { return };
    let v = value.min(100) as f32 / 50.0;
    unsafe {
        let Ok(master) = endpoint.GetMasterVolumeLevelScalar() else { return };
        for (channel, gain) in [(0, (2.0 - v).min(1.0)), (1, v.min(1.0))] {
            let _ = endpoint.SetChannelVolumeLevelScalar(channel, master * gain, std::ptr::null());
        }
    }
}
