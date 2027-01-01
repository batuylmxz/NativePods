use crate::Transport;
use nativepods_core::{Command, DeviceState, Mode};
use std::{sync::Mutex, thread, time::Duration};
use tauri::{image::Image, menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem}, tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent}, AppHandle, Manager, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;
use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

const MODES: [(&str, &str, Mode); 4] = [
    ("off", "Off", Mode::Off),
    ("transparency", "Transparency", Mode::Transparency),
    ("adaptive", "Adaptive", Mode::Adaptive),
    ("anc", "Noise Cancellation", Mode::NoiseCancellation),
];

/// The earbuds artwork of `icons/tray-black.svg`, pre-rendered as 80×56 straight RGBA:
/// four samples per tray pixel, 20×14 px in the middle of the battery ring.
const BUDS: &[u8; 80 * 56 * 4] = include_bytes!("../icons/tray-buds.rgba");

static UPDATER: Mutex<Option<thread::Thread>> = Mutex::new(None);

/// Redraws the tooltip and menu now instead of at the next tick.
pub fn refresh() {
    if let Some(t) = UPDATER.lock().unwrap().as_ref() { t.unpark(); }
}

/// Opens or recreates the window. Runs on its own thread to avoid a Windows deadlock.
pub fn show(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.show();
            let _ = w.unminimize();
            let _ = w.set_focus();
        } else if let Ok(builder) = WebviewWindowBuilder::from_config(&app, &app.config().app.windows[0]) {
            if let Ok(w) = builder.build() {
                crate::dwm::strip(&w);
                let _ = w.show();
            }
        }
    });
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool { app.autolaunch().is_enabled().unwrap_or(false) }

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let auto = app.autolaunch();
    if enabled { auto.enable() } else { auto.disable() }.map_err(|e| e.to_string())
}

fn light_taskbar() -> bool {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let name = wide("SystemUsesLightTheme");
    let (mut value, mut size) = (0u32, 4u32);
    let status = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), &mut value as *mut u32 as _, &mut size)
    };
    status == 0 && value == 1
}

/// The single tray icon: a battery ring around the earbuds.
/// The white artwork is dimmed on a light taskbar so that it stays visible.
fn glyph(light: bool, level: Option<u8>, charging: bool) -> Image<'static> {
    let ink = if light { 0u8 } else { 255 };
    let color = match level {
        _ if charging => [255, 214, 10],
        Some(v) if v <= 20 => [255, 69, 58],
        _ => [48, 209, 88],
    };
    let filled = level.map_or(0.0, |v| v as f32 / 100.0);
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for py in 0..32 {
        for px in 0..32 {
            let mut sum = [0u32; 4];
            for i in 0..16 {
                let x = px as f32 + ((i % 4) as f32 + 0.5) / 4.0;
                let y = py as f32 + ((i / 4) as f32 + 0.5) / 4.0;
                let radius = (x - 16.0).hypot(y - 16.0);
                let turn = ((x - 16.0).atan2(16.0 - y) / std::f32::consts::TAU).rem_euclid(1.0);
                let (bx, by) = ((x - 6.0) * 4.0, (y - 9.0) * 4.0);
                let bud = (bx >= 0.0 && bx < 80.0 && by >= 0.0 && by < 56.0).then(|| {
                    let o = (by as usize * 80 + bx as usize) * 4;
                    let shade = |v: u8| if light { (v as u16 * 2 / 5) as u8 } else { v };
                    [shade(BUDS[o]), shade(BUDS[o + 1]), shade(BUDS[o + 2]), BUDS[o + 3]]
                });
                let pixel = if (12.5..=16.0).contains(&radius) {
                    if turn < filled { Some([color[0], color[1], color[2], 255]) } else { Some([ink, ink, ink, 70]) }
                } else {
                    bud
                };
                if let Some(p) = pixel {
                    let a = p[3] as u32;
                    for c in 0..3 { sum[c] += p[c] as u32 * a; }
                    sum[3] += a;
                }
            }
            let weight = sum[3].max(1);
            rgba.extend([(sum[0] / weight) as u8, (sum[1] / weight) as u8, (sum[2] / weight) as u8, (sum[3] / 16) as u8]);
        }
    }
    Image::new_owned(rgba, 32, 32)
}

fn summary(s: &DeviceState) -> (String, String) {
    let part = |name: &str, v: Option<u8>, charging: bool| {
        format!("{name}: {}{}", v.map_or("—".into(), |v| format!("{v}%")), if charging { " ⚡" } else { "" })
    };
    let battery = [part("L", s.left.battery, s.charging[0]), part("R", s.right.battery, s.charging[1]), part("Case", s.case_battery, s.charging[2])].join(" • ");
    let single = s.connected && !s.model.separate_buds;
    let battery = if single { part("Battery", s.left.battery.or(s.right.battery), s.charging[0]) } else { battery };
    let place = |ear: bool, case: bool| if ear { "In Ear" } else if case { "In Case" } else { "Out" };
    let status = if single {
        "Connected".into()
    } else if s.connected {
        format!("Connected · L {} · R {}", place(s.left.in_ear, s.in_case[0]), place(s.right.in_ear, s.in_case[1]))
    } else {
        "Not connected".into()
    };
    (battery, status)
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let battery = MenuItem::new(app, "Battery", false, None::<&str>)?;
    let status = MenuItem::new(app, "Status", false, None::<&str>)?;
    let mut modes = Vec::new();
    for (id, label, mode) in MODES {
        modes.push((CheckMenuItem::with_id(app, id, label, false, false, None::<&str>)?, mode));
    }
    let open = MenuItem::with_id(app, "open", "Open NativePods", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let startup = CheckMenuItem::with_id(app, "startup", "Launch at startup", true, app.autolaunch().is_enabled().unwrap_or(false), None::<&str>)?;
    let test = MenuItem::with_id(app, "testpopup", "Test lid popup", true, None::<&str>)?;
    let fix = MenuItem::with_id(app, "fix", "Fix Audio", true, None::<&str>)?;
    let latency = CheckMenuItem::with_id(app, "latency", "Low Latency Mode", true, false, None::<&str>)?;
    let link = MenuItem::with_id(app, "link", "Connect / Disconnect", true, None::<&str>)?;
    let (a, b) = (PredefinedMenuItem::separator(app)?, PredefinedMenuItem::separator(app)?);
    let menu = Menu::with_items(app, &[&battery, &status, &a, &modes[0].0, &modes[1].0, &modes[2].0, &modes[3].0, &b, &link, &latency, &fix, &startup, &test, &open, &quit])?;
    let tray = TrayIconBuilder::new()
        .icon(glyph(light_taskbar(), None, false))
        .tooltip("NativePods")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, position, .. } => crate::flyout::toggle(tray.app_handle(), position),
            TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => show(tray.app_handle()),
            _ => {}
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "quit" => app.exit(0),
            "open" => show(app),
            "link" => crate::link::toggle(),
            "latency" => crate::lowlat::set_low_latency(!crate::monitor::get_config().low_latency),
            "fix" => crate::fix::fix_audio(),
            "startup" => {
                let auto = app.autolaunch();
                let _ = if auto.is_enabled().unwrap_or(false) { auto.disable() } else { auto.enable() };
            }
            "testpopup" => crate::ble::test_popup(app.clone()),
            id => {
                if let Some((_, _, mode)) = MODES.iter().find(|m| m.0 == id) {
                    let _ = app.state::<Transport>().lock().unwrap().apply(Command::SetMode(*mode));
                }
            }
        })
        .build(app)?;

    let app = app.clone();
    thread::spawn(move || {
        *UPDATER.lock().unwrap() = Some(thread::current());
        let mut last = None;
        let mut warned = false;
        loop {
            let s = app.state::<Transport>().lock().unwrap().state();
            let (levels, place) = summary(&s);
            let short = match s.mode { Mode::NoiseCancellation => "ANC", Mode::Transparency => "Transparency", Mode::Adaptive => "Adaptive", Mode::Off => "Off", Mode::Unknown => "Unknown" };
            let _ = tray.set_tooltip(Some(if s.connected {
                format!("{levels} | {short}")
            } else if let Some(v) = s.case_battery {
                format!("{} | Case: {v}%", s.status)
            } else {
                s.status.clone()
            }));
            let _ = battery.set_text(&levels);
            let _ = status.set_text(&place);
            let _ = startup.set_checked(app.autolaunch().is_enabled().unwrap_or(false));
            let _ = latency.set_checked(crate::monitor::get_config().low_latency);
            for (item, mode) in &modes {
                let supported = if *mode == Mode::Adaptive { s.model.adaptive } else { s.model.anc };
                let _ = item.set_enabled(s.connected && supported);
                let _ = item.set_checked(s.connected && s.mode == *mode);
            }
            let lowest = [s.left.battery, s.right.battery].into_iter().flatten().min();
            if let Some(v) = lowest {
                if v <= crate::monitor::get_config().low_toast && !warned && !s.mock {
                    let _ = app.notification().builder().title("NativePods").body(format!("AirPods battery low: {v}%")).show();
                    warned = true;
                } else if v > crate::monitor::get_config().low_toast + 5 {
                    warned = false;
                }
            }
            let pods_charging = s.charging[0] || s.charging[1];
            let key = (light_taskbar(), lowest, pods_charging);
            if last != Some(key) {
                let _ = tray.set_icon(Some(glyph(key.0, key.1, key.2)));
                last = Some(key);
            }
            thread::park_timeout(Duration::from_secs(1));
        }
    });
    Ok(())
}
