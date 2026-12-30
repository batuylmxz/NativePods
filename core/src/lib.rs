pub mod catalog;
pub mod config;
pub mod diag;
pub mod mock;
pub mod sync;
pub mod protocol;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Mode { Unknown, Off, NoiseCancellation, Transparency, Adaptive }

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum Side { Left, Right }

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bud { pub battery: Option<u8>, pub in_ear: bool }

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceState {
    pub model: catalog::Model,
    pub connected: bool,
    pub left: Bud,
    pub right: Bud,
    pub case_battery: Option<u8>,
    pub lid_open: bool,
    pub mode: Mode,
    pub volume: u8,
    pub conversation: bool,
    pub playing: bool,
    pub mock: bool,
    pub status: String,
    pub charging: [bool; 3],
    pub in_case: [bool; 2],
    pub controls: std::collections::BTreeMap<u8, u8>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum Command {
    SetMode(Mode),
    SetVolume(u8),
    SetConversation(bool),
    ToggleEar(Side),
    ToggleLid,
    PlayPause,
    Handoff,
    HeadGestures(bool),
    Control([u8; 2]),
    SelectModel(String),
}

/// Implemented by the simulator now and by the MagicAAP bridge in Phase 6.
pub trait AapTransport: Send {
    fn state(&self) -> DeviceState;
    /// Coarse BLE levels, used only until exact AAP values arrive.
    fn ble_battery(&mut self, _left: Option<u8>, _right: Option<u8>, _case: Option<u8>) {}
    fn apply(&mut self, command: Command) -> Result<(), String>;
}
