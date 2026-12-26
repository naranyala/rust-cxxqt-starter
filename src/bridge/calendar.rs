//! Calendar QObject bridge, driven by `crate::reactive`.
//!
//! `Signal<Calendar>` holds the validated selection. A `Computed` derives the
//! Qt-facing ISO date string, an `Effect` persists real changes, and `sync()`
//! emits `selectedDateChanged` only when the published view actually differs.

use crate::app::calendar::{Calendar, iso_date_is_valid};
use crate::bridge::reactive_adapter::{ReactiveView, apply_state};
use crate::bridge::store::SettingsStore;
use crate::reactive::{Runtime, Signal};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(
            QString,
            selected_date,
            cxx_name = "selectedDate",
            READ,
            NOTIFY = selected_date_changed
        )]
        type CalendarModel = super::CalendarModelRust;

        #[qsignal]
        #[cxx_name = "selectedDateChanged"]
        fn selected_date_changed(self: Pin<&mut CalendarModel>);

        #[qinvokable]
        #[cxx_name = "setSelectedDate"]
        fn select_date(self: Pin<&mut CalendarModel>, value: QString) -> bool;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CalendarView {
    selected_date: String,
}

pub struct CalendarModelRust {
    selected_date: QString,
    rt: Runtime,
    state: Signal<Calendar>,
    view: ReactiveView<CalendarView>,
}

impl Default for CalendarModelRust {
    fn default() -> Self {
        let (store, settings) = SettingsStore::load();
        let rt = Runtime::new();
        let state = rt.signal(Calendar::new(settings.selected_date));
        let selected_date_value = rt.computed({
            let state = state.clone();
            move |_| state.get().selected_date().unwrap_or("").to_owned()
        });
        let view = ReactiveView::new(
            &rt,
            {
                let selected_date_value = selected_date_value.clone();
                move |_| CalendarView {
                    selected_date: selected_date_value.get(),
                }
            },
            {
                let store = store.clone();
                move |view: CalendarView| {
                    store.update(|settings| settings.selected_date = Some(view.selected_date));
                }
            },
        );
        let initial = view.get();
        Self {
            selected_date: QString::from(&initial.selected_date),
            rt,
            state,
            view,
        }
    }
}

impl CalendarModelRust {
    fn apply(&self, change: impl FnOnce(&mut Calendar)) -> bool {
        self.rt.batch(|| apply_state(&self.state, change))
    }
}

impl qobject::CalendarModel {
    /// Returns `true` when a valid, new date was selected.
    ///
    /// Invalid format and no-op selections are ignored (no signal, no save).
    pub fn select_date(mut self: Pin<&mut Self>, value: QString) -> bool {
        // Normalize at the boundary; domain validates the canonical ISO shape.
        let selected = value.to_string().trim().to_owned();
        if !iso_date_is_valid(&selected) {
            return false;
        }
        if self.as_ref().rust().apply(|calendar| {
            calendar.set_selected_date(&selected);
        }) {
            self.as_mut().sync();
            true
        } else {
            false
        }
    }

    fn sync(mut self: Pin<&mut Self>) {
        let next = self.as_ref().rust().view.get();
        let previous = self.as_ref().rust().selected_date.to_string();
        self.as_mut().rust_mut().selected_date = QString::from(&next.selected_date);
        if previous != next.selected_date {
            self.as_mut().selected_date_changed();
        }
    }
}
