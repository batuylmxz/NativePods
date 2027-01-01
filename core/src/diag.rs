//! Capped raw packet log and device candidates, for debugging on real hardware.
use std::{collections::VecDeque, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};

static PACKETS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static DEVICES: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn packet(direction: &str, bytes: &[u8]) {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
    append(&format!("{ms} {direction} {}", hex.join(" ")));
    let mut log = PACKETS.lock().unwrap();
    if log.len() == 50 { log.pop_front(); }
    log.push_back(format!("{ms} {direction} {}", hex.join(" ")));
}

/// %APPDATA%\NativePods\nativepods.log, rotated at about 1 MB.
fn append(line: &str) {
    use std::io::Write;
    let Some(base) = std::env::var_os("APPDATA") else { return };
    let dir = std::path::PathBuf::from(base).join("NativePods");
    let path = dir.join("nativepods.log");
    let _ = std::fs::create_dir_all(&dir);
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 1_000_000) { let _ = std::fs::rename(&path, dir.join("nativepods.old.log")); }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) { let _ = writeln!(file, "{line}"); }
}

pub fn devices(found: Vec<String>) { *DEVICES.lock().unwrap() = found; }

pub fn report() -> String {
    let packets: Vec<String> = PACKETS.lock().unwrap().iter().cloned().collect();
    format!("Device candidates:\n{}\n\nPackets (oldest first):\n{}", DEVICES.lock().unwrap().join("\n"), packets.join("\n"))
}
