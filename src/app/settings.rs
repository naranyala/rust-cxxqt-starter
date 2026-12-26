//! Persisted application settings.

use crate::utilities::{JsonStore, config_path};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub count: u64,
    pub todos: Vec<Todo>,
    pub selected_date: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

pub fn settings_path() -> Result<PathBuf> {
    config_path(
        "com",
        "RustCxxQtStarter",
        "Rust cxx-qt Starter",
        "settings.json",
    )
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
                todos: vec![Todo {
                    text: "Task".to_owned(),
                    done: true,
                }],
                selected_date: Some("2026-12-21".to_owned()),
            },
        )
        .unwrap();
        assert_eq!(
            load(&path).unwrap(),
            Settings {
                count: 42,
                todos: vec![Todo {
                    text: "Task".to_owned(),
                    done: true,
                }],
                selected_date: Some("2026-12-21".to_owned()),
            }
        );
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
    fn missing_fields_fall_back_to_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, br#"{"count": 7}"#).unwrap();
        assert_eq!(
            load(&path).unwrap(),
            Settings {
                count: 7,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn invalid_settings_are_reported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, b"invalid json").unwrap();
        assert!(load(&path).is_err());
    }
}
