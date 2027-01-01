//! Crash-safe settings file.
use serde::{Deserialize, Serialize};
use std::{fs, io::{self, Write}, path::Path};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config { pub schema_version: u32, pub volume_cap_enabled: bool, pub volume_cap: u8, pub airpods_volume: Option<u8>, pub low_latency: bool, pub auto_pause: bool, pub auto_resume: bool, pub micro_fade: bool, pub popup_enabled: bool, pub hud_position: u8, pub low_toast: u8, pub popup_compact: bool, pub solid: bool, pub onboarding_completed: bool, pub last_update_check_unix: Option<u64>, pub dismissed_update_version: Option<String> }

impl Default for Config {
    fn default() -> Self { Config { schema_version: 1, volume_cap_enabled: true, volume_cap: 60, airpods_volume: None, low_latency: false, auto_pause: true, auto_resume: true, micro_fade: true, popup_enabled: true, hud_position: 0, low_toast: 20, popup_compact: true, solid: true, onboarding_completed: false, last_update_check_unix: None, dismissed_update_version: None } }
}

pub fn load(path: &Path) -> Config {
    let Ok(text) = fs::read_to_string(path) else { return Config::default() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        let _ = fs::rename(path, path.with_extension("json.bak"));
        let fresh = Config::default();
        let _ = save(path, &fresh);
        fresh
    })
}

pub fn save(path: &Path, config: &Config) -> io::Result<()> {
    if let Some(dir) = path.parent() { fs::create_dir_all(dir)?; }
    let tmp = path.with_extension("json.tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&serde_json::to_vec_pretty(config)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    #[test]
    fn appearance_defaults_to_solid_and_keeps_glass() {
        assert!(super::Config::default().solid);
        assert!(serde_json::from_str::<super::Config>("{}").unwrap().solid);
        assert!(!serde_json::from_str::<super::Config>(r#"{"solid":false}"#).unwrap().solid);
    }

    #[test]
    fn broken_file_is_backed_up() {
        let dir = std::env::temp_dir().join("nativepods-config-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(&path, "{oops").unwrap();
        assert_eq!(super::load(&path), super::Config::default());
        assert!(dir.join("config.json.bak").exists());
    }
}
