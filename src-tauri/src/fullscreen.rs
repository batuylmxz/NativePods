//! Overlays stay hidden while a game, video or presentation fills the screen.
use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*, UI::{Shell::SHQueryUserNotificationState, WindowsAndMessaging::*}};

pub fn active() -> bool {
    unsafe {
        let mut state = 0;
        // 2 = fullscreen app, 3 = exclusive Direct3D, 4 = presentation.
        if SHQueryUserNotificationState(&mut state) == 0 && (2..=4).contains(&state) { return true; }
        // Borderless fullscreen: a window without a title bar covering its whole monitor.
        let window = GetForegroundWindow();
        let mut class = [0u16; 32];
        let length = GetClassNameW(window, class.as_mut_ptr(), 32).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..length]);
        if window == 0 || class == "Progman" || class == "WorkerW" { return false; }
        if GetWindowLongPtrW(window, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION { return false; }
        let mut rect: RECT = std::mem::zeroed();
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetWindowRect(window, &mut rect) == 0 || GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info) == 0 { return false; }
        let screen = info.rcMonitor;
        rect.left <= screen.left && rect.top <= screen.top && rect.right >= screen.right && rect.bottom >= screen.bottom
    }
}
