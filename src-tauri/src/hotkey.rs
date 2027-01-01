//! Ctrl+Alt+N cycles the listening mode.
use crate::Transport;
use std::thread;
use tauri::{AppHandle, Manager};
use nativepods_core::{Command, Mode};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY}};

pub fn start(app: AppHandle) {
    thread::spawn(move || unsafe {
        if RegisterHotKey(0, 1, MOD_CONTROL | MOD_ALT, 'N' as u32) == 0 { return; }
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, 0, 0, 0) > 0 {
            if message.message != WM_HOTKEY { continue; }
            let transport = app.state::<Transport>();
            let mut t = transport.lock().unwrap();
            let s = t.state();
            if !s.model.anc { continue; }
            let next = match s.mode {
                Mode::Transparency if s.model.adaptive => Mode::Adaptive,
                Mode::Transparency | Mode::Adaptive => Mode::NoiseCancellation,
                _ => Mode::Transparency,
            };
            let _ = t.apply(Command::SetMode(next));
        }
    });
}
