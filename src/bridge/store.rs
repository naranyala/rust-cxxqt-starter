use crate::app::settings::{self, Settings};
use std::path::PathBuf;

/// Location and persistence helper for the shared `settings.json` file.
///
/// Each model owns its domain state and merges only its own field when saving,
/// so models never need a shared global state object. Reloading before each
/// write merges changes made by other models that share the same file.
#[derive(Clone, Debug, Default)]
pub(crate) struct SettingsStore {
    path: Option<PathBuf>,
}

impl SettingsStore {
    /// Load the persisted settings once and remember the file path for saving.
    ///
    /// A missing file yields defaults and a writable path. An unreadable or
    /// invalid file yields defaults with persistence disabled so the file is
    /// not overwritten.
    pub(crate) fn load() -> (Self, Settings) {
        let (path, settings) = match settings::settings_path() {
            Ok(path) => match settings::load(&path) {
                Ok(settings) => (Some(path), settings),
                Err(error) => {
                    log::warn!("Settings unavailable; changes will not be saved: {error:#}");
                    (None, Settings::default())
                }
            },
            Err(error) => {
                log::warn!("Settings path unavailable; changes will not be saved: {error:#}");
                (None, Settings::default())
            }
        };
        (Self { path }, settings)
    }

    /// Reload the file, apply `change`, and save atomically.
    ///
    /// No-op when persistence is disabled (e.g. invalid settings file on load).
    pub(crate) fn update(&self, change: impl FnOnce(&mut Settings)) {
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
