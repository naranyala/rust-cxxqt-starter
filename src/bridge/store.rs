use crate::app::settings::{self, Settings};
use std::path::PathBuf;

/// Location and persistence helper for the shared `settings.json` file.
///
/// Each model owns its domain state and merges only its own field when saving,
/// so models never need a shared global state object.
#[derive(Clone, Debug, Default)]
pub struct SettingsStore {
    path: Option<PathBuf>,
}

impl SettingsStore {
    /// Load the persisted settings once and remember the file path for saving.
    ///
    /// A missing file yields defaults and a writable path. An unreadable or
    /// invalid file yields defaults with persistence disabled so the file is
    /// not overwritten.
    pub fn load() -> (Self, Settings) {
        match settings::settings_path().and_then(|path| {
            let settings = settings::load(&path)?;
            Ok((path, settings))
        }) {
            Ok((path, settings)) => (Self { path: Some(path) }, settings),
            Err(error) => {
                log::warn!("Settings unavailable; changes will not be saved: {error:#}");
                (Self::default(), Settings::default())
            }
        }
    }

    /// Reload the file, apply `change`, and save atomically.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) {
        let Some(path) = &self.path else {
            return;
        };
        let mut settings = match settings::load(path) {
            Ok(settings) => settings,
            Err(error) => {
                log::warn!("Could not save settings: {error:#}");
                return;
            }
        };
        change(&mut settings);
        if let Err(error) = settings::save(path, &settings) {
            log::warn!("Could not save settings: {error:#}");
        }
    }
}
