//! Listening-mode pill, pre-created hidden at the top of the screen.
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

static SEQ: AtomicU64 = AtomicU64::new(0);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, "hud", WebviewUrl::default())
        .inner_size(290.0, 112.0).decorations(false).resizable(false).transparent(true).shadow(false)
        .always_on_top(true).skip_taskbar(true).focused(false).visible(false).build()?;
    crate::dwm::strip(&window);
    place(app, &window);
    window.set_ignore_cursor_events(true)?;
    let hwnd = window.hwnd()?.0 as isize;
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) as isize);
    }
    Ok(())
}

fn place(app: &AppHandle, window: &tauri::WebviewWindow) {
    let Ok(Some(m)) = app.primary_monitor() else { return };
    let area = m.work_area();
    let free = area.size.width as f64 - 290.0 * m.scale_factor();
    let share = match crate::monitor::get_config().hud_position { 1 => 0.0, 2 => 1.0, _ => 0.5 };
    let _ = window.set_position(tauri::PhysicalPosition::new(area.position.x as f64 + free * share, area.position.y as f64));
}

pub fn show(app: &AppHandle, text: String) {
    if crate::fullscreen::active() { return; }
    let seq = SEQ.fetch_add(1, Ordering::SeqCst) + 1;
    if let Some(window) = app.get_webview_window("hud") {
        if !window.is_visible().unwrap_or(false) { place(app, &window); }
        // Raw show and hide: neither may ever take focus from the current app.
        if let Ok(handle) = window.hwnd() {
            unsafe { SetWindowPos(handle.0 as isize, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW); }
        }
        let _ = app.emit_to("hud", "hud", (text, seq));
    }
}

#[tauri::command]
pub fn hud_hide(app: AppHandle, seq: u64) {
    if SEQ.load(Ordering::SeqCst) == seq {
        if let Some(Ok(handle)) = app.get_webview_window("hud").map(|w| w.hwnd()) {
            unsafe { ShowWindow(handle.0 as isize, SW_HIDE); }
        }
    }
}

#[tauri::command]
pub fn test_hud(app: AppHandle) { show(&app, "Noise Cancellation".into()); }

#[tauri::command]
pub fn window_action(window: tauri::WebviewWindow, action: String) {
    let _ = match action.as_str() {
        "minimize" => window.minimize(),
        "maximize" => if window.is_maximized().unwrap_or(false) { window.unmaximize() } else { window.maximize() },
        _ => window.close(),
    };
}

#[tauri::command]
pub fn preview_hud(app: AppHandle) {
    std::thread::spawn(move || {
        for mode in ["Transparency", "Adaptive", "Noise Cancellation"] {
            show(&app, mode.into());
            std::thread::sleep(std::time::Duration::from_millis(750));
        }
    });
}
