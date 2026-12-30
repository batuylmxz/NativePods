use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    pub ble_id: u16,
    pub anc: bool,
    pub adaptive: bool,
    pub conversation: bool,
}

const fn m(id: &'static str, name: &'static str, ble_id: u16, anc: bool, adaptive: bool) -> Model {
    Model { id, name, ble_id, anc, adaptive, conversation: adaptive }
}

pub const MODELS: &[Model] = &[
    m("airpods-pro-2", "AirPods Pro 2", 0x2014, true, true),
    m("airpods-pro-2-usbc", "AirPods Pro 2 (USB-C)", 0x2024, true, true),
    m("airpods-pro-3", "AirPods Pro 3", 0x2027, true, true),
    m("airpods-pro-1", "AirPods Pro", 0x200E, true, false),
    m("airpods-4-anc", "AirPods 4 (ANC)", 0x201B, true, true),
    m("airpods-4", "AirPods 4", 0x2019, false, false),
    m("airpods-3", "AirPods 3", 0x2013, false, false),
    m("airpods-2", "AirPods 2", 0x200F, false, false),
    m("airpods-1", "AirPods 1", 0x2002, false, false),
    m("airpods-max", "AirPods Max", 0x200A, true, false),
];
