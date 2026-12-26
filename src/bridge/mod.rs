//! cxx-qt `QObject` models exposed to QML.
//!
//! Design contract for every bridge module:
//! - Rust domain state (`src/app`) is the source of truth; bridges only adapt.
//! - Convert/validate at the Qt boundary (`QString`/model indices) before mutation.
//! - Never panic across the FFI boundary; invalid input is a no-op.
//! - Emit Qt signals / model notifications only for real state changes.
//! - Keep model/view notifications balanced (`begin/endInsertRows`, etc.).
//! - Persist through `SettingsStore` by merging only the owning field.

mod store;

pub mod calendar;
pub mod counter;
pub mod launcher;
pub mod todo;

pub use calendar::qobject::CalendarModel;
pub use counter::qobject::CounterModel;
pub use launcher::qobject::LauncherModel;
pub use todo::qobject::TodoModel;
