use anyhow::Result;
use monograph_rust_qt::utilities::{JsonStore, config_path};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub count: u64,
    pub todos: Vec<Todo>,
    pub selected_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

pub fn settings_path() -> Result<PathBuf> {
    config_path("com", "Monograph", "Monograph Rust Qt", "settings.json")
}

pub fn load(path: &Path) -> Result<Settings> {
    JsonStore::new(path).load()
}

pub fn save(path: &Path, settings: &Settings) -> Result<()> {
    JsonStore::new(path).save(settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn settings_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config").join("settings.json");
        assert_eq!(load(&path).unwrap().count, 0);
        save(
            &path,
            &Settings {
                count: 42,
                ..Settings::default()
            },
        )
        .unwrap();
        assert_eq!(load(&path).unwrap().count, 42);
        save(
            &path,
            &Settings {
                count: 43,
                ..Settings::default()
            },
        )
        .unwrap();
        assert_eq!(load(&path).unwrap().count, 43);
    }

    #[test]
    fn invalid_settings_are_reported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, b"invalid json").unwrap();
        assert!(load(&path).is_err());
    }
}
