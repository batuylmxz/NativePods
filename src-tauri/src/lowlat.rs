//! Low Latency Mode: a silent shared-mode stream keeps the A2DP link awake.
//! No verified AAP command exists for this, so no packet bytes are sent.
use crate::{audio, fix, monitor};
use std::{sync::atomic::{AtomicBool, Ordering}, thread, time::Duration};
use windows::core::{Result, HSTRING, PCWSTR};
use windows::Win32::{Media::Audio::*, System::Com::*};

static ACTIVE: AtomicBool = AtomicBool::new(false);

fn open(id: &str) -> Result<(IAudioClient, IAudioRenderClient)> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let wide = HSTRING::from(id);
        let client: IAudioClient = all.GetDevice(PCWSTR(wide.as_ptr()))?.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let ready = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 2_000_000, 0, format, None);
        CoTaskMemFree(Some(format as *const _));
        ready?;
        let render: IAudioRenderClient = client.GetService()?;
        client.Start()?;
        Ok((client, render))
    }
}

fn feed(client: &IAudioClient, render: &IAudioRenderClient) -> Result<()> {
    unsafe {
        let free = client.GetBufferSize()? - client.GetCurrentPadding()?;
        render.GetBuffer(free)?;
        render.ReleaseBuffer(free, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)
    }
}

pub fn start() {
    thread::spawn(|| {
        let mut stream: Option<(IAudioClient, IAudioRenderClient)> = None;
        let mut tick = 0u32;
        loop {
            thread::sleep(Duration::from_millis(50));
            tick = tick.wrapping_add(1);
            // Re-evaluate once a second; this thread alone owns the stream.
            if tick % 20 == 0 {
                let wanted = monitor::get_config().low_latency && !audio::demo() && !fix::busy() && !crate::link::manual_disconnect();
                let target = if wanted { audio::airpods_output() } else { None };
                match (&stream, target) {
                    (None, Some(id)) => stream = open(&id).ok(),
                    (Some((client, _)), None) => { unsafe { let _ = client.Stop(); } stream = None; }
                    _ => {}
                }
            }
            if stream.as_ref().is_some_and(|(c, r)| feed(c, r).is_err()) { stream = None; }
            ACTIVE.store(stream.is_some(), Ordering::Relaxed);
        }
    });
}

#[tauri::command]
pub fn low_latency() -> (bool, &'static str) {
    let status = if ACTIVE.load(Ordering::Relaxed) { "Active (Keep-Alive)" } else { "Inactive" };
    (monitor::get_config().low_latency, status)
}

#[tauri::command]
pub fn set_low_latency(enabled: bool) { monitor::update(|c| c.low_latency = enabled); }
