use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FormFactor { Earbuds, InEarPro, OverEar, Unknown }
use FormFactor::*;

/// Registry entry. `id` is the model key, `name` the display name, `asset` the file prefix in public/models.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    pub ble_id: u16,
    pub form: FormFactor,
    pub anc: bool,
    pub adaptive: bool,
    pub transparency: bool,
    pub conversation: bool,
    pub case_battery: bool,
    pub separate_buds: bool,
    pub asset: &'static str,
}

const fn m(id: &'static str, name: &'static str, ble_id: u16, form: FormFactor, anc: bool, adaptive: bool, asset: &'static str) -> Model {
    let buds = !matches!(form, OverEar);
    Model { id, name, ble_id, form, anc, adaptive, transparency: anc, conversation: adaptive, case_battery: buds, separate_buds: buds, asset }
}

pub const UNKNOWN: Model = Model { id: "unknown", name: "AirPods", ble_id: 0, form: Unknown, anc: false, adaptive: false, transparency: false, conversation: false, case_battery: true, separate_buds: true, asset: "" };

pub const MODELS: &[Model] = &[
    m("airpods-pro-2", "AirPods Pro 2", 0x2014, InEarPro, true, true, "airpods_pro_2"),
    m("airpods-pro-2-usbc", "AirPods Pro 2 (USB-C)", 0x2024, InEarPro, true, true, "airpods_pro_2"),
    m("airpods-pro-3", "AirPods Pro 3", 0x2027, InEarPro, true, true, "airpods_pro_3"),
    m("airpods-pro-1", "AirPods Pro", 0x200E, InEarPro, true, false, "airpods_pro_1"),
    m("airpods-4-anc", "AirPods 4 (ANC)", 0x201B, Earbuds, true, true, "airpods_4_anc"),
    m("airpods-4", "AirPods 4", 0x2019, Earbuds, false, false, "airpods_4"),
    m("airpods-3", "AirPods 3", 0x2013, Earbuds, false, false, "airpods_3"),
    m("airpods-2", "AirPods 2", 0x200F, Earbuds, false, false, "airpods_2"),
    m("airpods-1", "AirPods 1", 0x2002, Earbuds, false, false, "airpods_1"),
    m("airpods-max", "AirPods Max", 0x200A, OverEar, true, false, "airpods_max"),
    m("airpods-max-usbc", "AirPods Max (USB-C)", 0x201F, OverEar, true, false, "airpods_max"),
];
