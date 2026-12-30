//! Tray flyout: created on demand, destroyed on blur so it costs nothing while hidden.
use std::{sync::Mutex, thread, time::{Duration, Instant}};
use tauri::{window::{Effect, EffectsBuilder}, AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, WindowEvent};

const SIZE: (f64, f64) = (328.0, 76.0);
static SHOWN: Mutex<Option<Instant>> = Mutex::new(None);
static CLOSED: Mutex<Option<Instant>> = Mutex::new(None);

pub fn toggle(app: &AppHandle, at: PhysicalPosition<f64>) {
    if let Some(open) = app.get_webview_window("flyout") {
        let _ = open.destroy();
        return;
    }
    // The click that blurred (and closed) the flyout must not reopen it.
    if CLOSED.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(300)) { return; }
    let app = app.clone();
    thread::spawn(move || {
        let builder = WebviewWindowBuilder::new(&app, "flyout", WebviewUrl::default())
            .title("WinPods").inner_size(SIZE.0, SIZE.1).decorations(false).resizable(false)
            .always_on_top(true).skip_taskbar(true).visible(false).transparent(true).shadow(true)
            .effects(EffectsBuilder::new().effect(Effect::Acrylic).build());
        let Ok(window) = builder.build() else { return };
        if let Ok(Some(m)) = app.monitor_from_point(at.x, at.y) {
            let (area, scale) = (m.work_area(), m.scale_factor());
            let (left, top) = (area.position.x as f64, area.position.y as f64);
            let (width, height) = (area.size.width as f64, area.size.height as f64);
            let w = (SIZE.0 * scale).min(width);
            let h = (SIZE.1 * scale).min(height - 16.0);
            let x = (at.x - w / 2.0).clamp(left, left + width - w);
            let y = if at.y > top + height / 2.0 { top + height - h - 8.0 } else { top + 8.0 };
            // Move first so the size is applied with the target monitor's DPI.
            let _ = window.set_position(PhysicalPosition::new(x, y));
            let _ = window.set_size(LogicalSize::new(w / scale, h / scale));
        }
        let handle = window.clone();
        window.on_window_event(move |event| {
            // Windows sends a passing blur while the window is being shown.
            let settling = SHOWN.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(300));
            if matches!(event, WindowEvent::Focused(false)) && !settling {
                *CLOSED.lock().unwrap() = Some(Instant::now());
                let _ = handle.destroy();
            }
        });
        *SHOWN.lock().unwrap() = Some(Instant::now());
        let _ = window.show();
        let _ = window.set_focus();
    });
}

#[tauri::command]
pub fn open_main(app: AppHandle) { crate::tray::show(&app); }
