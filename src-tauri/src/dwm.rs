//! Turns off the Windows 11 border and corner clipping; the CSS surface draws its own edge.
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_BORDER_COLOR: u32 = 34;
const DWMWCP_DONOTROUND: u32 = 1;
const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;

pub fn strip(window: &tauri::WebviewWindow) {
    let Ok(handle) = window.hwnd() else { return };
    for (attribute, value) in [(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND), (DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE)] {
        // Fails harmlessly on Windows 10, which has neither attribute.
        unsafe { DwmSetWindowAttribute(handle.0 as isize, attribute as _, &value as *const u32 as _, 4); }
    }
}
