//! Counter QObject bridge.
//!
//! Thin adapter over `app::counter::Counter`. The domain decides whether a
//! mutation is valid; this layer converts values for QML, emits only real
//! property changes, and persists the counter value.

use crate::app::counter::Counter;
use crate::bridge::store::SettingsStore;
use core::pin::Pin;
use cxx_qt::CxxQtType;

#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i64, count, READ, NOTIFY = count_changed)]
        #[qproperty(bool, can_undo, cxx_name = "canUndo", READ, NOTIFY = can_undo_changed)]
        #[qproperty(bool, can_redo, cxx_name = "canRedo", READ, NOTIFY = can_redo_changed)]
        type CounterModel = super::CounterModelRust;

        #[qsignal]
        #[cxx_name = "countChanged"]
        fn count_changed(self: Pin<&mut CounterModel>);

        #[qsignal]
        #[cxx_name = "canUndoChanged"]
        fn can_undo_changed(self: Pin<&mut CounterModel>);

        #[qsignal]
        #[cxx_name = "canRedoChanged"]
        fn can_redo_changed(self: Pin<&mut CounterModel>);

        #[qinvokable]
        fn increment(self: Pin<&mut CounterModel>);
        #[qinvokable]
        fn decrement(self: Pin<&mut CounterModel>);
        #[qinvokable]
        fn reset(self: Pin<&mut CounterModel>);
        #[qinvokable]
        fn undo(self: Pin<&mut CounterModel>);
        #[qinvokable]
        fn redo(self: Pin<&mut CounterModel>);
    }
}

pub struct CounterModelRust {
    count: i64,
    can_undo: bool,
    can_redo: bool,
    counter: Counter,
    store: SettingsStore,
}

impl Default for CounterModelRust {
    fn default() -> Self {
        let (store, settings) = SettingsStore::load();
        let counter = Counter::new(settings.count);
        Self {
            count: display_value(counter.value()),
            can_undo: counter.can_undo(),
            can_redo: counter.can_redo(),
            counter,
            store,
        }
    }
}

fn display_value(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

impl qobject::CounterModel {
    pub fn increment(self: Pin<&mut Self>) {
        self.apply(Counter::increment);
    }

    pub fn decrement(self: Pin<&mut Self>) {
        self.apply(Counter::decrement);
    }

    pub fn reset(self: Pin<&mut Self>) {
        self.apply(Counter::reset);
    }

    pub fn undo(self: Pin<&mut Self>) {
        self.apply(Counter::undo);
    }

    pub fn redo(self: Pin<&mut Self>) {
        self.apply(Counter::redo);
    }

    /// Apply a domain mutation and sync only the Qt state that actually changed.
    ///
    /// This keeps the bridge thin: Rust domain owns the rules, Qt owns
    /// notifications. No signals/persistence happen for no-op mutations.
    fn apply(mut self: Pin<&mut Self>, change: impl FnOnce(&mut Counter) -> bool) {
        let changed = change(&mut self.as_mut().rust_mut().counter);
        if !changed {
            return;
        }

        let (value, can_undo, can_redo, prev_count, prev_can_undo, prev_can_redo) = {
            let model = self.as_ref();
            let rust = model.rust();
            (
                rust.counter.value(),
                rust.counter.can_undo(),
                rust.counter.can_redo(),
                rust.count,
                rust.can_undo,
                rust.can_redo,
            )
        };
        let next_count = display_value(value);

        // Update Qt-facing state first, then emit only real transitions.
        {
            let mut rust = self.as_mut().rust_mut();
            rust.count = next_count;
            rust.can_undo = can_undo;
            rust.can_redo = can_redo;
        }
        if prev_count != next_count {
            self.as_mut().count_changed();
        }
        if prev_can_undo != can_undo {
            self.as_mut().can_undo_changed();
        }
        if prev_can_redo != can_redo {
            self.as_mut().can_redo_changed();
        }

        self.as_ref()
            .rust()
            .store
            .update(|settings| settings.count = value);
    }
}
