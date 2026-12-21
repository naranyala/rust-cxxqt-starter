use crate::app::counter::Counter;
use crate::bridge::store::SettingsStore;
use core::pin::Pin;
use cxx_qt::CxxQtType;

#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i64, count)]
        #[qproperty(bool, can_undo, cxx_name = "canUndo", READ, NOTIFY = can_undo_changed)]
        #[qproperty(bool, can_redo, cxx_name = "canRedo", READ, NOTIFY = can_redo_changed)]
        type CounterModel = super::CounterModelRust;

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

    fn apply(mut self: Pin<&mut Self>, change: impl FnOnce(&mut Counter) -> bool) {
        let changed = change(&mut self.as_mut().rust_mut().counter);
        if !changed {
            return;
        }
        let (value, can_undo, can_redo, previous_can_undo, previous_can_redo) = {
            let model = self.as_ref();
            let rust = model.rust();
            (
                rust.counter.value(),
                rust.counter.can_undo(),
                rust.counter.can_redo(),
                rust.can_undo,
                rust.can_redo,
            )
        };
        self.as_mut().set_count(display_value(value));
        self.as_mut().rust_mut().can_undo = can_undo;
        self.as_mut().rust_mut().can_redo = can_redo;
        if previous_can_undo != can_undo {
            self.as_mut().can_undo_changed();
        }
        if previous_can_redo != can_redo {
            self.as_mut().can_redo_changed();
        }
        self.store.update(|settings| settings.count = value);
    }
}
