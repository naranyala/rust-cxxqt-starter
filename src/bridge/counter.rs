//! Counter QObject bridge, driven by `crate::reactive`.
//!
//! `Signal<Counter>` is the source of truth. `Computed` properties derive the
//! Qt-facing count and undo/redo flags, an `Effect` persists real changes, and
//! `sync()` projects the published view into Qt properties + change signals.

use crate::app::counter::Counter;
use crate::bridge::reactive_adapter::{ReactiveView, apply_state};
use crate::bridge::store::SettingsStore;
use crate::reactive::{Runtime, Signal};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CounterView {
    count: i64,
    can_undo: bool,
    can_redo: bool,
}

pub struct CounterModelRust {
    count: i64,
    can_undo: bool,
    can_redo: bool,
    rt: Runtime,
    state: Signal<Counter>,
    view: ReactiveView<CounterView>,
}

impl Default for CounterModelRust {
    fn default() -> Self {
        let (store, settings) = SettingsStore::load();
        let rt = Runtime::new();
        let state = rt.signal(Counter::new(settings.count));
        let count_value = rt.computed({
            let state = state.clone();
            move |_| display_value(state.get().value())
        });
        let can_undo_value = rt.computed({
            let state = state.clone();
            move |_| state.get().can_undo()
        });
        let can_redo_value = rt.computed({
            let state = state.clone();
            move |_| state.get().can_redo()
        });
        let view = ReactiveView::new(
            &rt,
            {
                let (count_value, can_undo_value, can_redo_value) = (
                    count_value.clone(),
                    can_undo_value.clone(),
                    can_redo_value.clone(),
                );
                move |_| CounterView {
                    count: count_value.get(),
                    can_undo: can_undo_value.get(),
                    can_redo: can_redo_value.get(),
                }
            },
            {
                let store = store.clone();
                move |view: CounterView| {
                    store.update(|settings| {
                        settings.count = u64::try_from(view.count).unwrap_or(u64::MAX);
                    });
                }
            },
        );
        let initial = view.get();
        Self {
            count: initial.count,
            can_undo: initial.can_undo,
            can_redo: initial.can_redo,
            rt,
            state,
            view,
        }
    }
}

fn display_value(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

impl CounterModelRust {
    fn apply(&self, change: impl FnOnce(&mut Counter)) -> bool {
        self.rt.batch(|| apply_state(&self.state, change))
    }
}

impl qobject::CounterModel {
    pub fn increment(self: Pin<&mut Self>) {
        self.apply(|counter| {
            counter.increment();
        });
    }

    pub fn decrement(self: Pin<&mut Self>) {
        self.apply(|counter| {
            counter.decrement();
        });
    }

    pub fn reset(self: Pin<&mut Self>) {
        self.apply(|counter| {
            counter.reset();
        });
    }

    pub fn undo(self: Pin<&mut Self>) {
        self.apply(|counter| {
            counter.undo();
        });
    }

    pub fn redo(self: Pin<&mut Self>) {
        self.apply(|counter| {
            counter.redo();
        });
    }

    fn apply(mut self: Pin<&mut Self>, change: impl FnOnce(&mut Counter)) {
        if self.as_ref().rust().apply(change) {
            self.as_mut().sync();
        }
    }

    /// Emit only the Qt property signals whose derived values actually changed.
    fn sync(mut self: Pin<&mut Self>) {
        let next = self.as_ref().rust().view.get();
        let previous = {
            let model = self.as_ref();
            let rust = model.rust();
            (rust.count, rust.can_undo, rust.can_redo)
        };
        {
            let mut rust = self.as_mut().rust_mut();
            rust.count = next.count;
            rust.can_undo = next.can_undo;
            rust.can_redo = next.can_redo;
        }
        if previous.0 != next.count {
            self.as_mut().count_changed();
        }
        if previous.1 != next.can_undo {
            self.as_mut().can_undo_changed();
        }
        if previous.2 != next.can_redo {
            self.as_mut().can_redo_changed();
        }
    }
}
