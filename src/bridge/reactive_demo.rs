//! Reactive-runtime demo QObject bridge.
//!
//! Shows how a Qt-facing model can be driven by the signal graph in
//! `src/reactive/`: QML writes input strings, the runtime recomputes derived
//! values and effects automatically, and this bridge syncs only changed Qt
//! properties and emits only their change signals.
//!
//! The effect never captures `Pin<&mut QObject>`: it writes reactive output
//! signals instead, so no self-referential pointer or borrow crosses FFI.

use crate::reactive::{Computed, Effect, Runtime, Signal};
use core::cell::Cell;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::rc::Rc;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, first, READ, NOTIFY = first_changed)]
        #[qproperty(QString, last, READ, NOTIFY = last_changed)]
        #[qproperty(QString, full_name, cxx_name = "fullName", READ, NOTIFY = full_name_changed)]
        #[qproperty(QString, status, READ, NOTIFY = status_changed)]
        #[qproperty(i32, effect_runs, cxx_name = "effectRuns", READ, NOTIFY = effect_runs_changed)]
        #[qproperty(i32, computed_runs, cxx_name = "computedRuns", READ, NOTIFY = computed_runs_changed)]
        #[qproperty(i32, graph_edges, cxx_name = "graphEdges", READ, NOTIFY = graph_edges_changed)]
        type ReactiveDemoModel = super::ReactiveDemoModelRust;

        #[qsignal]
        #[cxx_name = "firstChanged"]
        fn first_changed(self: Pin<&mut ReactiveDemoModel>);
        #[qsignal]
        #[cxx_name = "lastChanged"]
        fn last_changed(self: Pin<&mut ReactiveDemoModel>);
        #[qsignal]
        #[cxx_name = "fullNameChanged"]
        fn full_name_changed(self: Pin<&mut ReactiveDemoModel>);
        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut ReactiveDemoModel>);
        #[qsignal]
        #[cxx_name = "effectRunsChanged"]
        fn effect_runs_changed(self: Pin<&mut ReactiveDemoModel>);
        #[qsignal]
        #[cxx_name = "computedRunsChanged"]
        fn computed_runs_changed(self: Pin<&mut ReactiveDemoModel>);
        #[qsignal]
        #[cxx_name = "graphEdgesChanged"]
        fn graph_edges_changed(self: Pin<&mut ReactiveDemoModel>);

        #[qinvokable]
        #[cxx_name = "setFirst"]
        fn set_first(self: Pin<&mut ReactiveDemoModel>, value: QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setLast"]
        fn set_last(self: Pin<&mut ReactiveDemoModel>, value: QString) -> bool;
        #[qinvokable]
        #[cxx_name = "batchUpdate"]
        fn batch_update(self: Pin<&mut ReactiveDemoModel>, first: QString, last: QString) -> bool;
    }
}

/// Maximum characters accepted for either name at the Qt boundary.
const MAX_INPUT_CHARS: usize = 64;

fn normalize(input: QString) -> String {
    input
        .to_string()
        .trim()
        .chars()
        .take(MAX_INPUT_CHARS)
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct GraphState {
    first: String,
    last: String,
    full_name: String,
    status: String,
    effect_runs: i32,
    computed_runs: i32,
    graph_edges: i32,
}

pub struct ReactiveDemoModelRust {
    // Qt-facing property fields (generated READ accessors read these directly).
    first: QString,
    last: QString,
    full_name: QString,
    status: QString,
    effect_runs: i32,
    computed_runs: i32,
    graph_edges: i32,

    // Reactive graph state.
    rt: Runtime,
    first_signal: Signal<String>,
    last_signal: Signal<String>,
    full_name_computed: Computed<String>,
    status_signal: Signal<String>,
    effect_runs_signal: Signal<i32>,
    computed_runs_counter: Rc<Cell<i32>>,
    _effect: Effect,
}

impl Default for ReactiveDemoModelRust {
    fn default() -> Self {
        let rt = Runtime::new();
        let first_signal = rt.signal(String::new());
        let last_signal = rt.signal(String::new());
        let computed_runs_counter = Rc::new(Cell::new(0_i32));
        let computed_runs = Rc::clone(&computed_runs_counter);
        let full_name_computed = rt.computed({
            let (first, last) = (first_signal.clone(), last_signal.clone());
            move |_| {
                computed_runs.set(computed_runs.get().saturating_add(1));
                format!("{} {}", first.get(), last.get()).trim().to_owned()
            }
        });
        let status_signal = rt.signal("Enter a name".to_owned());
        let effect_runs_signal = rt.signal(0_i32);
        let effect = rt.effect({
            let (full_name, status, effect_runs) = (
                full_name_computed.clone(),
                status_signal.clone(),
                effect_runs_signal.clone(),
            );
            move |_| {
                let name = full_name.get();
                let next = if name.is_empty() {
                    "Enter a name"
                } else if name.chars().count() > 20 {
                    "Long name"
                } else {
                    "Ready"
                };
                status.set(next.to_owned());
                effect_runs.update(|runs| runs.saturating_add(1));
            }
        });

        let mut model = Self {
            first: QString::default(),
            last: QString::default(),
            full_name: QString::default(),
            status: QString::from("Enter a name"),
            effect_runs: 0,
            computed_runs: 0,
            graph_edges: 0,
            rt,
            first_signal,
            last_signal,
            full_name_computed,
            status_signal,
            effect_runs_signal,
            computed_runs_counter,
            _effect: effect,
        };
        let state = model.graph_state();
        model.apply_state(&state);
        model
    }
}

impl ReactiveDemoModelRust {
    /// Read all derived values from the reactive graph.
    fn graph_state(&self) -> GraphState {
        GraphState {
            first: self.first_signal.get(),
            last: self.last_signal.get(),
            full_name: self.full_name_computed.get(),
            status: self.status_signal.get(),
            effect_runs: self.effect_runs_signal.get(),
            computed_runs: self.computed_runs_counter.get(),
            graph_edges: i32::try_from(self.rt.stats().edges).unwrap_or(i32::MAX),
        }
    }

    fn apply_state(&mut self, state: &GraphState) {
        self.first = QString::from(&state.first);
        self.last = QString::from(&state.last);
        self.full_name = QString::from(&state.full_name);
        self.status = QString::from(&state.status);
        self.effect_runs = state.effect_runs;
        self.computed_runs = state.computed_runs;
        self.graph_edges = state.graph_edges;
    }
}

impl qobject::ReactiveDemoModel {
    /// Sync Qt-facing state from the graph, emitting only real transitions.
    fn sync(mut self: Pin<&mut Self>) {
        let state = self.as_ref().rust().graph_state();
        let previous = {
            let model = self.as_ref();
            let rust = model.rust();
            (
                rust.first.to_string(),
                rust.last.to_string(),
                rust.full_name.to_string(),
                rust.status.to_string(),
                rust.effect_runs,
                rust.computed_runs,
                rust.graph_edges,
            )
        };
        self.as_mut().rust_mut().apply_state(&state);

        if previous.0 != state.first {
            self.as_mut().first_changed();
        }
        if previous.1 != state.last {
            self.as_mut().last_changed();
        }
        if previous.2 != state.full_name {
            self.as_mut().full_name_changed();
        }
        if previous.3 != state.status {
            self.as_mut().status_changed();
        }
        if previous.4 != state.effect_runs {
            self.as_mut().effect_runs_changed();
        }
        if previous.5 != state.computed_runs {
            self.as_mut().computed_runs_changed();
        }
        if previous.6 != state.graph_edges {
            self.as_mut().graph_edges_changed();
        }
    }

    pub fn set_first(mut self: Pin<&mut Self>, value: QString) -> bool {
        let next = normalize(value);
        let changed = {
            let rust = self.as_mut().rust_mut();
            if rust.first_signal.get() == next {
                false
            } else {
                rust.rt.batch(|| {
                    rust.first_signal.set(next);
                });
                true
            }
        };
        if changed {
            self.as_mut().sync();
        }
        changed
    }

    pub fn set_last(mut self: Pin<&mut Self>, value: QString) -> bool {
        let next = normalize(value);
        let changed = {
            let rust = self.as_mut().rust_mut();
            if rust.last_signal.get() == next {
                false
            } else {
                rust.rt.batch(|| {
                    rust.last_signal.set(next);
                });
                true
            }
        };
        if changed {
            self.as_mut().sync();
        }
        changed
    }

    /// Update both inputs inside one `Runtime::batch` so effects run once.
    pub fn batch_update(mut self: Pin<&mut Self>, first: QString, last: QString) -> bool {
        let (first, last) = (normalize(first), normalize(last));
        let changed = {
            let rust = self.as_mut().rust_mut();
            let first_changed = rust.first_signal.get() != first;
            let last_changed = rust.last_signal.get() != last;
            if !first_changed && !last_changed {
                false
            } else {
                rust.rt.batch(|| {
                    rust.first_signal.set(first);
                    rust.last_signal.set(last);
                });
                true
            }
        };
        if changed {
            self.as_mut().sync();
        }
        changed
    }
}
