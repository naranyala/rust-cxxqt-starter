//! cxx-qt `QObject` models exposed to QML.
//!
//! Design contract for every bridge module:
//! - Rust domain state (`src/app`) lives in a `reactive::Signal`; bridges only adapt.
//! - `Computed` derives Qt-facing values; `Effect`s publish a view snapshot and
//!   persist real state changes through `SettingsStore`.
//! - Convert/validate at the Qt boundary (`QString`/model indices) before mutation.
//! - Never panic across the FFI boundary; invalid input is a no-op.
//! - Emit Qt signals / model notifications only for real state changes.
//! - Keep model/view notifications balanced (`begin/endInsertRows`, etc.).
//! - Persist through `SettingsStore` by merging only the owning field.

mod reactive_adapter;
mod store;

pub mod calendar;
pub mod counter;
pub mod launcher;
pub mod reactive_api_demo;
pub mod reactive_demo;
pub mod todo;

pub use calendar::qobject::CalendarModel;
pub use counter::qobject::CounterModel;
pub use launcher::qobject::LauncherModel;
pub use reactive_api_demo::qobject::ReactiveApiDemoModel;
pub use reactive_demo::qobject::ReactiveDemoModel;
pub use todo::qobject::TodoModel;
