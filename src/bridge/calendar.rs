//! Calendar QObject bridge.
//!
//! Exposes a validated ISO-date selection to QML. Invalid or no-op selections
//! do not emit signals and do not touch persistence.

use crate::app::calendar::Calendar;
use crate::bridge::store::SettingsStore;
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

pub struct CalendarModelRust {
    selected_date: QString,
    calendar: Calendar,
    store: SettingsStore,
}

impl Default for CalendarModelRust {
    fn default() -> Self {
        let (store, settings) = SettingsStore::load();
        let calendar = Calendar::new(settings.selected_date);
        Self {
            selected_date: QString::from(calendar.selected_date().unwrap_or("")),
            calendar,
            store,
        }
    }
}

impl qobject::CalendarModel {
    /// Returns `true` when a valid, new date was selected.
    ///
    /// Invalid format and no-op selections are ignored (no signal, no save).
    pub fn select_date(mut self: Pin<&mut Self>, value: QString) -> bool {
        // Normalize at the boundary; domain validates the canonical ISO shape.
        let selected = value.to_string().trim().to_owned();
        let changed = self
            .as_mut()
            .rust_mut()
            .calendar
            .set_selected_date(&selected);
        if !changed {
            return false;
        }

        {
            let mut rust = self.as_mut().rust_mut();
            rust.selected_date = QString::from(&selected);
            rust.store
                .update(|settings| settings.selected_date = Some(selected.clone()));
        }
        self.as_mut().selected_date_changed();
        true
    }
}
