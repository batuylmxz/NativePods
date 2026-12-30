//! Window edges and frosted glass. CSS draws the edge; DWM only rounds windows that are blurred.
use tauri::window::{Effect, EffectsBuilder};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_BORDER_COLOR: u32 = 34;
const DWMWCP_DONOTROUND: u32 = 1;
const DWMWCP_ROUND: u32 = 2;
const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;

fn set(window: &tauri::WebviewWindow, attribute: u32, value: u32) {
    let Ok(handle) = window.hwnd() else { return };
    // Fails harmlessly on Windows 10, which has neither attribute.
    unsafe { DwmSetWindowAttribute(handle.0 as isize, attribute as _, &value as *const u32 as _, 4); }
}

pub fn strip(window: &tauri::WebviewWindow) {
    set(window, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND);
    set(window, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE);
}

/// Acrylic fills the whole window rectangle, so DWM has to round it while the blur is on.
/// Returns whether the blur was applied.
#[tauri::command]
pub fn set_glass(window: tauri::WebviewWindow, on: bool) -> bool {
    let frosted = on && window.set_effects(EffectsBuilder::new().effect(Effect::Acrylic).build()).is_ok();
    if !frosted { let _ = window.set_effects(None); }
    set(&window, DWMWA_WINDOW_CORNER_PREFERENCE, if frosted { DWMWCP_ROUND } else { DWMWCP_DONOTROUND });
    frosted
}
