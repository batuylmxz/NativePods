//! Real transport over the installed MagicAAP driver.
use crate::{h2::{self, H2}, media::EarMedia};
use std::sync::{atomic::Ordering, mpsc, OnceLock};
use std::time::Instant;
use winpods_core::sync::{Guard, Origin};
use winpods_core::{catalog::MODELS, catalog::Model, diag, protocol::*, Bud, Mode, AapTransport, Command, DeviceState};
use std::{ptr::{null, null_mut}, sync::{Arc, Mutex}, thread, time::Duration};
use windows_sys::{core::GUID, Win32::{Devices::DeviceAndDriverInstallation::*, Foundation::*, Storage::FileSystem::*, System::{Threading::CreateEventW, IO::*}}};

const INTERFACES: [u128; 3] = [
    0x9eec98bb_3c54_45d4_a843_7900c4635e08,
    0x74ec2172_0bad_4d01_8f77_997b2be0722a,
    0x1ff31936_572e_4b36_a2bf_b2409b1aa6f4,
];

fn paths() -> Vec<Vec<u16>> {
    let mut found = Vec::new();
    for id in INTERFACES {
        let guid = GUID::from_u128(id);
        let mut len = 0u32;
        unsafe {
            if CM_Get_Device_Interface_List_SizeW(&mut len, &guid, null(), 0) != 0 || len < 2 { continue; }
            let mut list = vec![0u16; len as usize];
            if CM_Get_Device_Interface_ListW(&guid, null(), list.as_mut_ptr(), len, 0) != 0 { continue; }
            found.extend(list.split(|c| *c == 0).filter(|p| !p.is_empty()).map(|p| [p, &[0]].concat()));
        }
    }
    found
}

/// One overlapped read or write, waited to completion.
fn io(handle: HANDLE, buf: *mut u8, len: usize, write: bool, timeout: u32) -> Option<usize> {
    unsafe {
        let mut o: OVERLAPPED = std::mem::zeroed();
        o.hEvent = CreateEventW(null(), 1, 0, null());
        let mut n = 0u32;
        let started = if write {
            WriteFile(handle, buf as _, len as u32, null_mut(), &mut o)
        } else {
            ReadFile(handle, buf as _, len as u32, null_mut(), &mut o)
        };
        let ok = (started != 0 || GetLastError() == ERROR_IO_PENDING) && {
            let done = GetOverlappedResultEx(handle, &o, &mut n, timeout, 0) != 0;
            if !done {
                // Timed out or failed: cancel and drain before the buffer goes away.
                CancelIoEx(handle, &o);
                GetOverlappedResult(handle, &o, &mut n, 1);
            }
            done
        };
        CloseHandle(o.hEvent);
        ok.then_some(n as usize)
    }
}

fn write(handle: HANDLE, packet: &[u8]) -> bool {
    let mut data = packet.to_vec();
    diag::packet("TX", packet);
    io(handle, data.as_mut_ptr(), data.len(), true, 2000).is_some()
}

type Job = (Vec<u8>, mpsc::Sender<bool>);
static QUEUE: OnceLock<mpsc::Sender<Job>> = OnceLock::new();
static MODE: Mutex<Guard> = Mutex::new(Guard::new());
static SHARED: OnceLock<Arc<Mutex<Option<HANDLE>>>> = OnceLock::new();

/// Aborts the pending MagicAAP read, so the reader thread closes the session.
pub fn release() {
    let Some(shared) = SHARED.get() else { return };
    // The reader clears the slot under this lock before it closes the handle.
    if let Some(handle) = *shared.lock().unwrap() { unsafe { CancelIoEx(handle, null()) }; }
}

/// Every AAP write goes through one queue and one writer thread.
fn send_packet(packet: &[u8]) -> bool {
    let Some(queue) = QUEUE.get() else { return false };
    let (reply, result) = mpsc::channel();
    queue.send((packet.to_vec(), reply)).is_ok() && result.recv_timeout(Duration::from_secs(2)).unwrap_or(false)
}

fn writer(shared: Arc<Mutex<Option<HANDLE>>>) {
    let (sender, jobs) = mpsc::channel::<Job>();
    if QUEUE.set(sender).is_err() { return; }
    thread::spawn(move || {
        for (packet, reply) in jobs {
            let sent = shared.lock().unwrap().is_some_and(|h| write(h, &packet));
            let _ = reply.send(sent);
            thread::sleep(Duration::from_millis(20));
        }
    });
}

pub fn rehandshake() {
    for packet in [&HANDSHAKE[..], &SUBSCRIBE[..], &FEATURES[..]] {
        send_packet(packet);
        thread::sleep(Duration::from_millis(200));
    }
}

const UNKNOWN: Model = Model { id: "unknown", name: "Unknown AirPods", ble_id: 0, anc: false, adaptive: false, conversation: false };

pub struct Device { state: Arc<Mutex<DeviceState>> }

impl Device {
    pub fn start() -> Self {
        let bud = Bud { battery: None, in_ear: false };
        let initial = DeviceState {
            model: UNKNOWN, connected: false, left: bud.clone(), right: bud, case_battery: None, lid_open: false,
            mode: Mode::Unknown, volume: 0, conversation: false, playing: false, mock: false,
            status: "Waiting for AirPods".into(), charging: [false; 3], in_case: [false; 2], controls: Default::default(),
        };
        let state = Arc::new(Mutex::new(initial));
        let handle = Arc::new(Mutex::new(None));
        let (s, h) = (state.clone(), handle.clone());
        let _ = SHARED.set(handle.clone());
        writer(handle);
        thread::spawn(move || run(s, h));
        Device { state }
    }
}

fn disconnected(s: &mut DeviceState, why: &str) {
    s.connected = false;
    s.status = why.into();
    s.left.battery = None;
    s.right.battery = None;
    s.case_battery = None;
    s.charging = [false; 3];
    s.in_case = [false; 2];
    s.controls.clear();
    s.mode = Mode::Unknown;
    s.conversation = false;
    s.left.in_ear = false;
    s.right.in_ear = false;
    if !crate::pairing::paired() {
        s.model = UNKNOWN;
        s.status = "Not paired".into();
    }
}

fn run(state: Arc<Mutex<DeviceState>>, shared: Arc<Mutex<Option<HANDLE>>>) {
    let mut media = EarMedia::default();
    loop {
        if crate::link::manual_disconnect() {
            disconnected(&mut state.lock().unwrap(), "Disconnected");
            thread::sleep(Duration::from_millis(500));
            continue;
        }
        let mut why = String::from("AirPods or MagicAAP driver not found");
        let mut candidates = paths();
        let name = |p: &[u16]| String::from_utf16_lossy(p).trim_end_matches('\0').to_lowercase();
        // Apple devices first.
        candidates.sort_by_key(|p| !name(p).contains("vid&0001004c"));
        diag::devices(candidates.iter().map(|p| name(p)).collect());
        for path in candidates {
            let handle = unsafe {
                CreateFileW(path.as_ptr(), 0x8000_0000 | 0x4000_0000, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, FILE_FLAG_OVERLAPPED, 0)
            };
            if handle == INVALID_HANDLE_VALUE {
                why = match unsafe { GetLastError() } {
                    ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION | ERROR_BUSY => "MagicAAP in use by another app".into(),
                    code => format!("Could not open MagicAAP (error {code})"),
                };
                continue;
            }
            *shared.lock().unwrap() = Some(handle);
            // The read below must already be pending when AirPods answer, so send from a second thread.
            thread::spawn(|| {
                thread::sleep(Duration::from_millis(150));
                for (packet, pause) in [(&HANDSHAKE[..], 300), (&FEATURES[..], 200), (&SUBSCRIBE[..], 3000), (&SUBSCRIBE[..], 0)] {
                    send_packet(packet);
                    thread::sleep(Duration::from_millis(pause));
                }
            });
            let ready = true;
            if ready {
                state.lock().unwrap().status = "Waiting for handshake reply".into();
                if h2::GESTURES.load(Ordering::Relaxed) { send_packet(&h2::HEAD_START); }
                let mut extras = H2::default();
                let mut buf = [0u8; 2048];
                let (mut framer, mut confirmed) = (Framer::default(), false);
                while let Some(n) = (!crate::link::manual_disconnect()).then(|| io(handle, buf.as_mut_ptr(), buf.len(), false, if confirmed { u32::MAX } else { 4000 })).flatten() {
                    if n == 0 { break; }
                    diag::packet("RX", &buf[..n]);
                    for frame in framer.push(&buf[..n]) {
                        if !confirmed && !is_response(&frame) { continue; }
                        extras.packet(&frame);
                        let (before, after) = {
                            let mut s = state.lock().unwrap();
                            // A packet already in flight must not bring "Connected" back.
                            if crate::link::manual_disconnect() { continue; }
                            if !confirmed {
                                confirmed = true;
                                if let Some(model) = model_from_path(&name(&path)) { s.model = model; }
                            }
                            let before = s.left.in_ear as usize + s.right.in_ear as usize;
                            s.connected = true;
                                                        let old_mode = s.mode;
                            parse(&frame, &mut s);
                            let waiting = s.left.battery.is_none() && s.right.battery.is_none() && s.case_battery.is_none();
                            s.status = if waiting { "Connected, waiting for battery" } else { "Connected" }.into();
                            if s.mode != old_mode {
                                let (byte, now) = (mode_byte(s.mode), Instant::now());
                                let mut guard = MODE.lock().unwrap();
                                // An echo of our own UI change keeps its "ui" tag.
                                if !guard.is_from(Origin::Ui, byte, now) { guard.record(Origin::Aap, byte, now); }
                            }
                            (before, s.left.in_ear as usize + s.right.in_ear as usize)
                        };
                        media.changed(before, after);
                    }
                }
                *shared.lock().unwrap() = None;
                crate::audio::duck(false);
            }
            *shared.lock().unwrap() = None;
            unsafe { CloseHandle(handle) };
        }
        if crate::link::manual_disconnect() { why = "Disconnected".into(); }
        disconnected(&mut state.lock().unwrap(), &why);
        thread::sleep(Duration::from_secs(3));
    }
}

impl AapTransport for Device {
    fn state(&self) -> DeviceState { self.state.lock().unwrap().clone() }

    fn ble_battery(&mut self, left: Option<u8>, right: Option<u8>, case: Option<u8>) {
        let mut s = self.state.lock().unwrap();
        s.left.battery = s.left.battery.or(left);
        s.right.battery = s.right.battery.or(right);
        s.case_battery = s.case_battery.or(case);
    }

    fn apply(&mut self, command: Command) -> Result<(), String> {
        let packet = match command {
            Command::SelectModel(id) => {
                self.state.lock().unwrap().model = *MODELS.iter().find(|m| m.id == id).ok_or("Unknown model")?;
                return Ok(());
            }
            Command::HeadGestures(on) => {
                h2::GESTURES.store(on, Ordering::Relaxed);
                send_packet(if on { &h2::HEAD_START[..] } else { &h2::HEAD_STOP[..] });
                return Ok(());
            }
            Command::Control([id, value]) => control(id, value),
            Command::SetMode(mode) => {
                let (byte, now) = (mode_byte(mode), Instant::now());
                let mut guard = MODE.lock().unwrap();
                // Never send a mode straight back to the AirPods that just reported it.
                if guard.is_from(Origin::Aap, byte, now) || !guard.record(Origin::Ui, byte, now) { return Ok(()); }
                control(0x0D, mode_byte(mode))
            }
            Command::SetConversation(on) => control(0x28, if on { 1 } else { 2 }),
            _ => return Err("Only available in demo mode".into()),
        };
        if !send_packet(&packet) { return Err("AirPods are not connected".into()); }
        parse(&packet, &mut self.state.lock().unwrap());
        Ok(())
    }
}

const SETUP_URL: &str = "https://help.magicpods.app/fun-magicaap-community/";

/// Apple product id from a Bluetooth device path, e.g. "..._VID&0001004c_PID&2027#...".
fn model_from_path(path: &str) -> Option<Model> {
    let at = path.find("vid&0001004c_pid&")? + "vid&0001004c_pid&".len();
    let id = u16::from_str_radix(path.get(at..at + 4)?, 16).ok()?;
    MODELS.iter().find(|m| m.ble_id == id).copied()
}

/// Interface presence only: it is also absent while no AirPods are connected.
#[tauri::command]
pub fn driver_present() -> bool { !paths().is_empty() }

#[tauri::command]
pub fn diagnostics() -> String { diag::report() }

/// Opens the official instructions. WinPods never installs or changes drivers itself.
#[tauri::command]
pub fn open_driver_setup() { let _ = std::process::Command::new("explorer").arg(SETUP_URL).spawn(); }

#[tauri::command]
pub fn open_log() {
    let path = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("WinPods").join("winpods.log");
    let _ = std::process::Command::new("notepad").arg(path).spawn();
}
