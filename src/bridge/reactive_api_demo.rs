//! Showcase bridge for the extended reactivity APIs.
//!
//! Each section of `qml/examples/ReactiveApiExample.qml` is driven by a
//! different API of [`crate::reactive`]:
//!
//! | QML section | API |
//! | --- | --- |
//! | writable full name | [`Runtime::writable`] ([`WritableComputed`]) |
//! | upper name / greeting | [`Signal::map`], [`Runtime::zip`] |
//! | transition log | [`Runtime::watch`] |
//! | cleanup log | [`Runtime::on_cleanup`] |
//! | run counters | [`Runtime::untracked`], [`Signal::peek`] |
//! | measurement | [`Runtime::signal_with`] (custom equality) |
//! | tick / pause | [`Effect::pause`] / [`Effect::resume`] |
//! | commit / rollback | [`Runtime::transaction`] |
//! | graph text | [`Runtime::describe`], `named()` |
//!
//! As in every bridge here, effects never capture `Pin<&mut QObject>`: they
//! only write reactive signals, and [`ReactiveApiDemoModel::sync`] projects the
//! resulting snapshot into Qt properties, emitting only real changes.
//!
//! [`WritableComputed`]: crate::reactive::WritableComputed

use crate::reactive::{Computed, Effect, NodeKind, Runtime, Signal, WritableComputed};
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
        #[qproperty(QString, first_name, cxx_name = "firstName", READ, NOTIFY = first_name_changed)]
        #[qproperty(QString, last_name, cxx_name = "lastName", READ, NOTIFY = last_name_changed)]
        #[qproperty(QString, full_name, cxx_name = "fullName", READ, NOTIFY = full_name_changed)]
        #[qproperty(QString, upper_name, cxx_name = "upperName", READ, NOTIFY = upper_name_changed)]
        #[qproperty(QString, greeting, READ, NOTIFY = greeting_changed)]
        #[qproperty(QString, watch_log, cxx_name = "watchLog", READ, NOTIFY = watch_log_changed)]
        #[qproperty(QString, cleanup_log, cxx_name = "cleanupLog", READ, NOTIFY = cleanup_log_changed)]
        #[qproperty(QString, runs_text, cxx_name = "runsText", READ, NOTIFY = runs_text_changed)]
        #[qproperty(f64, measurement, READ, NOTIFY = measurement_changed)]
        #[qproperty(QString, epsilon_status, cxx_name = "epsilonStatus", READ, NOTIFY = epsilon_status_changed)]
        #[qproperty(bool, paused, READ, NOTIFY = paused_changed)]
        #[qproperty(QString, pause_status, cxx_name = "pauseStatus", READ, NOTIFY = pause_status_changed)]
        #[qproperty(QString, transaction_status, cxx_name = "transactionStatus", READ, NOTIFY = transaction_status_changed)]
        #[qproperty(QString, graph_text, cxx_name = "graphText", READ, NOTIFY = graph_text_changed)]
        type ReactiveApiDemoModel = super::ReactiveApiDemoModelRust;

        #[qsignal]
        #[cxx_name = "firstNameChanged"]
        fn first_name_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "lastNameChanged"]
        fn last_name_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "fullNameChanged"]
        fn full_name_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "upperNameChanged"]
        fn upper_name_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "greetingChanged"]
        fn greeting_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "watchLogChanged"]
        fn watch_log_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "cleanupLogChanged"]
        fn cleanup_log_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "runsTextChanged"]
        fn runs_text_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "measurementChanged"]
        fn measurement_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "epsilonStatusChanged"]
        fn epsilon_status_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "pausedChanged"]
        fn paused_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "pauseStatusChanged"]
        fn pause_status_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "transactionStatusChanged"]
        fn transaction_status_changed(self: Pin<&mut ReactiveApiDemoModel>);
        #[qsignal]
        #[cxx_name = "graphTextChanged"]
        fn graph_text_changed(self: Pin<&mut ReactiveApiDemoModel>);

        #[qinvokable]
        #[cxx_name = "setFirst"]
        fn set_first(self: Pin<&mut ReactiveApiDemoModel>, value: QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setLast"]
        fn set_last(self: Pin<&mut ReactiveApiDemoModel>, value: QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setFullName"]
        fn set_full_name(self: Pin<&mut ReactiveApiDemoModel>, value: QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setMeasurement"]
        fn set_measurement(self: Pin<&mut ReactiveApiDemoModel>, value: f64) -> bool;
        #[qinvokable]
        fn tick(self: Pin<&mut ReactiveApiDemoModel>);
        #[qinvokable]
        #[cxx_name = "togglePause"]
        fn toggle_pause(self: Pin<&mut ReactiveApiDemoModel>) -> bool;
        #[qinvokable]
        #[cxx_name = "runTransactionCommit"]
        fn run_transaction_commit(self: Pin<&mut ReactiveApiDemoModel>) -> bool;
        #[qinvokable]
        #[cxx_name = "runTransactionRollback"]
        fn run_transaction_rollback(self: Pin<&mut ReactiveApiDemoModel>) -> bool;
    }
}

/// Maximum characters accepted for name inputs at the Qt boundary.
const MAX_INPUT_CHARS: usize = 64;

/// Epsilon of the custom-equality measurement signal (shown in QML).
const EPSILON: f64 = 0.01;

fn normalize(input: QString) -> String {
    input
        .to_string()
        .trim()
        .chars()
        .take(MAX_INPUT_CHARS)
        .collect()
}

/// Append one entry to a newline-separated reactive log signal.
fn append_log(log: &Signal<String>, entry: impl AsRef<str>) {
    log.update(|current| {
        if current.is_empty() {
            entry.as_ref().to_owned()
        } else {
            format!("{current}\n{}", entry.as_ref())
        }
    });
}

/// Render [`Runtime::describe`] as one line per graph node.
fn describe_graph(rt: &Runtime) -> String {
    rt.describe()
        .iter()
        .map(|node| {
            let kind = match node.kind {
                NodeKind::Signal => "signal",
                NodeKind::Computed => "computed",
                NodeKind::Effect => "effect",
            };
            let name = node
                .name
                .clone()
                .unwrap_or_else(|| format!("#{}", node.index));
            let mut flags = String::new();
            if node.dirty {
                flags.push_str(" dirty");
            }
            if node.paused {
                flags.push_str(" paused");
            }
            if matches!(node.kind, NodeKind::Effect) && !node.active {
                flags.push_str(" disposed");
            }
            format!(
                "{name} [{kind}] deps:{} dependents:{}{flags}",
                node.dependencies.len(),
                node.dependents.len()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Snapshot of every Qt-facing value published by the graph.
#[derive(Clone, Debug, PartialEq)]
struct DemoView {
    first_name: String,
    last_name: String,
    full_name: String,
    upper_name: String,
    greeting: String,
    watch_log: String,
    cleanup_log: String,
    runs_text: String,
    measurement: f64,
    epsilon_status: String,
    paused: bool,
    pause_status: String,
    transaction_status: String,
    graph_text: String,
}

impl DemoView {
    fn placeholder() -> Self {
        Self {
            first_name: String::new(),
            last_name: String::new(),
            full_name: String::new(),
            upper_name: String::new(),
            greeting: String::new(),
            watch_log: String::new(),
            cleanup_log: String::new(),
            runs_text: String::new(),
            measurement: 1.0,
            epsilon_status: String::new(),
            paused: false,
            pause_status: String::new(),
            transaction_status: String::new(),
            graph_text: String::new(),
        }
    }
}

pub struct ReactiveApiDemoModelRust {
    // Qt-facing property fields (generated READ accessors read these directly).
    first_name: QString,
    last_name: QString,
    full_name: QString,
    upper_name: QString,
    greeting: QString,
    watch_log: QString,
    cleanup_log: QString,
    runs_text: QString,
    measurement: f64,
    epsilon_status: QString,
    paused: bool,
    pause_status: QString,
    transaction_status: QString,
    graph_text: QString,
    cached: DemoView,

    // Reactive graph state.
    rt: Runtime,
    first: Signal<String>,
    last: Signal<String>,
    full: WritableComputed<String>,
    upper: Computed<String>,
    greeting_computed: Computed<String>,
    watch_log_signal: Signal<String>,
    cleanup_log_signal: Signal<String>,
    runs_text_computed: Computed<String>,
    measurement_signal: Signal<f64>,
    epsilon_status_computed: Computed<String>,
    tick: Signal<i32>,
    pause_runs: Signal<i32>,
    pause_effect: Effect,
    transaction_status_signal: Signal<String>,
    _effects: Vec<Effect>,
}

impl Default for ReactiveApiDemoModelRust {
    fn default() -> Self {
        let rt = Runtime::new();

        let first = rt.signal("Ada".to_owned()).named("first");
        let last = rt.signal("Lovelace".to_owned()).named("last");

        // `Runtime::writable`: one derived string in, both sources out.
        let full = rt
            .writable(
                {
                    let (first, last) = (first.clone(), last.clone());
                    move |_| format!("{} {}", first.get(), last.get()).trim().to_owned()
                },
                {
                    let (first, last) = (first.clone(), last.clone());
                    move |_, value: String| {
                        let mut parts = value.splitn(2, ' ');
                        first.set(parts.next().unwrap_or("").trim().to_owned());
                        last.set(parts.next().unwrap_or("").trim().to_owned());
                    }
                },
            )
            .named("fullName");

        // `Signal::map` and `Runtime::zip` derive two more values.
        let upper = full
            .computed()
            .map(|name: String| name.to_uppercase())
            .named("upperName");
        let greeting = rt
            .zip(&first, &last, |a, b| {
                if a.is_empty() && b.is_empty() {
                    String::new()
                } else {
                    format!("Hello, {a} {b}!")
                }
            })
            .named("greeting");

        // `Runtime::watch`: old -> new transitions of the writable name.
        let watch_log_signal = rt.signal(String::new()).named("watchLog");
        let watch_effect = rt.watch(
            {
                let full = full.clone();
                move |_| full.get()
            },
            {
                let watch_log_signal = watch_log_signal.clone();
                move |old, new| append_log(&watch_log_signal, format!("{old} -> {new}"))
            },
        );

        // `Runtime::on_cleanup`: logs before every rerun and on dispose.
        let cleanup_log_signal = rt.signal(String::new()).named("cleanupLog");
        let cleanup_runs = rt.signal(0_i32).named("cleanupRuns");
        let cleanup_effect = rt.effect({
            let (full, cleanup_runs, cleanup_log_signal) = (
                full.clone(),
                cleanup_runs.clone(),
                cleanup_log_signal.clone(),
            );
            move |rt| {
                let _ = full.get();
                cleanup_runs.update(|runs| runs.saturating_add(1));
                let run = cleanup_runs.peek();
                rt.on_cleanup({
                    let cleanup_log_signal = cleanup_log_signal.clone();
                    move || append_log(&cleanup_log_signal, format!("cleanup before run {run}"))
                });
            }
        });

        // `Runtime::untracked` + `Signal::peek`: `first`/`last` are read
        // without subscribing, so this observer never reruns.
        let untracked_runs = rt.signal(0_i32).named("untrackedRuns");
        let untracked_effect = rt.effect({
            let (first, last, untracked_runs) =
                (first.clone(), last.clone(), untracked_runs.clone());
            move |rt| {
                let _ = rt.untracked(|| first.get());
                let _ = last.peek();
                untracked_runs.update(|runs| runs.saturating_add(1));
            }
        });

        // Fully tracked control observer: reacts to both name signals.
        let tracked_runs = rt.signal(0_i32).named("trackedRuns");
        let tracked_effect = rt.effect({
            let (first, last, tracked_runs) = (first.clone(), last.clone(), tracked_runs.clone());
            move |_| {
                let _ = first.get();
                let _ = last.get();
                tracked_runs.update(|runs| runs.saturating_add(1));
            }
        });

        let runs_text_computed = rt
            .computed({
                let (tracked_runs, untracked_runs, cleanup_runs) = (
                    tracked_runs.clone(),
                    untracked_runs.clone(),
                    cleanup_runs.clone(),
                );
                move |_| {
                    format!(
                        "tracked observer: {} · untracked observer: {} · cleanup observer: {}",
                        tracked_runs.get(),
                        untracked_runs.get(),
                        cleanup_runs.get()
                    )
                }
            })
            .named("runsText");

        // `Runtime::signal_with`: writes within EPSILON of the stored value
        // are ignored, so the effect below does not rerun for them.
        let measurement_signal = rt
            .signal_with(1.0_f64, |a, b| (a - b).abs() < EPSILON)
            .named("measurement");
        let measurement_changes = rt.signal(0_i32).named("measurementChanges");
        let measurement_effect = rt.effect({
            let (measurement_signal, measurement_changes) =
                (measurement_signal.clone(), measurement_changes.clone());
            move |_| {
                let _ = measurement_signal.get();
                measurement_changes.update(|runs| runs.saturating_add(1));
            }
        });
        let epsilon_status_computed = rt
            .computed({
                let (measurement_signal, measurement_changes) =
                    (measurement_signal.clone(), measurement_changes.clone());
                move |_| {
                    format!(
                        "stored {:.3} · applied writes: {}",
                        measurement_signal.get(),
                        measurement_changes.get()
                    )
                }
            })
            .named("epsilonStatus");

        // `Effect::pause` / `Effect::resume` gate this observer.
        let tick = rt.signal(0_i32).named("tick");
        let pause_runs = rt.signal(0_i32).named("pauseRuns");
        let pause_effect = rt.effect({
            let (tick, pause_runs) = (tick.clone(), pause_runs.clone());
            move |_| {
                let _ = tick.get();
                pause_runs.update(|runs| runs.saturating_add(1));
            }
        });

        let transaction_status_signal = rt
            .signal("no transaction yet".to_owned())
            .named("transactionStatus");

        let mut model = Self {
            first_name: QString::default(),
            last_name: QString::default(),
            full_name: QString::default(),
            upper_name: QString::default(),
            greeting: QString::default(),
            watch_log: QString::default(),
            cleanup_log: QString::default(),
            runs_text: QString::default(),
            measurement: 1.0,
            epsilon_status: QString::default(),
            paused: false,
            pause_status: QString::default(),
            transaction_status: QString::default(),
            graph_text: QString::default(),
            cached: DemoView::placeholder(),
            rt,
            first,
            last,
            full,
            upper,
            greeting_computed: greeting,
            watch_log_signal,
            cleanup_log_signal,
            runs_text_computed,
            measurement_signal,
            epsilon_status_computed,
            tick,
            pause_runs,
            pause_effect,
            transaction_status_signal,
            _effects: vec![
                watch_effect,
                cleanup_effect,
                untracked_effect,
                tracked_effect,
                measurement_effect,
            ],
        };

        // Publish the initial snapshot without emitting change signals (the
        // object is not observable from QML yet).
        let view = model.view();
        model.apply_view(&view);
        model.cached = view;
        model
    }
}

impl ReactiveApiDemoModelRust {
    /// Read the whole graph and return the snapshot to publish.
    fn view(&self) -> DemoView {
        let paused = self.pause_effect.is_paused();
        DemoView {
            first_name: self.first.get(),
            last_name: self.last.get(),
            full_name: self.full.get(),
            upper_name: self.upper.get(),
            greeting: self.greeting_computed.get(),
            watch_log: self.watch_log_signal.get(),
            cleanup_log: self.cleanup_log_signal.get(),
            runs_text: self.runs_text_computed.get(),
            measurement: self.measurement_signal.get(),
            epsilon_status: self.epsilon_status_computed.get(),
            paused,
            pause_status: format!(
                "{} runs · {}",
                self.pause_runs.get(),
                if paused { "paused" } else { "active" }
            ),
            transaction_status: self.transaction_status_signal.get(),
            graph_text: describe_graph(&self.rt),
        }
    }

    /// Copy a snapshot into the Qt-facing fields (no signals emitted).
    fn apply_view(&mut self, view: &DemoView) {
        self.first_name = QString::from(&view.first_name);
        self.last_name = QString::from(&view.last_name);
        self.full_name = QString::from(&view.full_name);
        self.upper_name = QString::from(&view.upper_name);
        self.greeting = QString::from(&view.greeting);
        self.watch_log = QString::from(&view.watch_log);
        self.cleanup_log = QString::from(&view.cleanup_log);
        self.runs_text = QString::from(&view.runs_text);
        self.measurement = view.measurement;
        self.epsilon_status = QString::from(&view.epsilon_status);
        self.paused = view.paused;
        self.pause_status = QString::from(&view.pause_status);
        self.transaction_status = QString::from(&view.transaction_status);
        self.graph_text = QString::from(&view.graph_text);
    }
}

impl qobject::ReactiveApiDemoModel {
    /// Publish the snapshot and emit only the properties that really changed.
    fn sync(mut self: Pin<&mut Self>) {
        let (previous, next) = {
            let this = self.as_ref();
            let rust = this.rust();
            (rust.cached.clone(), rust.view())
        };

        if previous.first_name != next.first_name {
            self.as_mut().rust_mut().first_name = QString::from(&next.first_name);
            self.as_mut().first_name_changed();
        }
        if previous.last_name != next.last_name {
            self.as_mut().rust_mut().last_name = QString::from(&next.last_name);
            self.as_mut().last_name_changed();
        }
        if previous.full_name != next.full_name {
            self.as_mut().rust_mut().full_name = QString::from(&next.full_name);
            self.as_mut().full_name_changed();
        }
        if previous.upper_name != next.upper_name {
            self.as_mut().rust_mut().upper_name = QString::from(&next.upper_name);
            self.as_mut().upper_name_changed();
        }
        if previous.greeting != next.greeting {
            self.as_mut().rust_mut().greeting = QString::from(&next.greeting);
            self.as_mut().greeting_changed();
        }
        if previous.watch_log != next.watch_log {
            self.as_mut().rust_mut().watch_log = QString::from(&next.watch_log);
            self.as_mut().watch_log_changed();
        }
        if previous.cleanup_log != next.cleanup_log {
            self.as_mut().rust_mut().cleanup_log = QString::from(&next.cleanup_log);
            self.as_mut().cleanup_log_changed();
        }
        if previous.runs_text != next.runs_text {
            self.as_mut().rust_mut().runs_text = QString::from(&next.runs_text);
            self.as_mut().runs_text_changed();
        }
        if previous.measurement != next.measurement {
            self.as_mut().rust_mut().measurement = next.measurement;
            self.as_mut().measurement_changed();
        }
        if previous.epsilon_status != next.epsilon_status {
            self.as_mut().rust_mut().epsilon_status = QString::from(&next.epsilon_status);
            self.as_mut().epsilon_status_changed();
        }
        if previous.paused != next.paused {
            self.as_mut().rust_mut().paused = next.paused;
            self.as_mut().paused_changed();
        }
        if previous.pause_status != next.pause_status {
            self.as_mut().rust_mut().pause_status = QString::from(&next.pause_status);
            self.as_mut().pause_status_changed();
        }
        if previous.transaction_status != next.transaction_status {
            self.as_mut().rust_mut().transaction_status = QString::from(&next.transaction_status);
            self.as_mut().transaction_status_changed();
        }
        if previous.graph_text != next.graph_text {
            self.as_mut().rust_mut().graph_text = QString::from(&next.graph_text);
            self.as_mut().graph_text_changed();
        }

        self.as_mut().rust_mut().cached = next;
    }

    pub fn set_first(mut self: Pin<&mut Self>, value: QString) -> bool {
        let next = normalize(value);
        let changed = {
            let this = self.as_ref();
            let rust = this.rust();
            rust.rt.batch(|| rust.first.set(next))
        };
        if changed {
            self.as_mut().sync();
        }
        changed
    }

    pub fn set_last(mut self: Pin<&mut Self>, value: QString) -> bool {
        let next = normalize(value);
        let changed = {
            let this = self.as_ref();
            let rust = this.rust();
            rust.rt.batch(|| rust.last.set(next))
        };
        if changed {
            self.as_mut().sync();
        }
        changed
    }

    /// Write through the `WritableComputed`: one string in, both sources out.
    pub fn set_full_name(mut self: Pin<&mut Self>, value: QString) -> bool {
        let next = normalize(value);
        let changed = {
            let this = self.as_ref();
            let rust = this.rust();
            rust.full.set(next)
        };
        self.as_mut().sync();
        changed
    }

    /// Write the epsilon-compared measurement; returns whether it was applied.
    pub fn set_measurement(mut self: Pin<&mut Self>, value: f64) -> bool {
        let applied = {
            let this = self.as_ref();
            let rust = this.rust();
            rust.measurement_signal.set(value)
        };
        self.as_mut().sync();
        applied
    }

    /// Drive the pausable observer.
    pub fn tick(mut self: Pin<&mut Self>) {
        {
            let this = self.as_ref();
            let rust = this.rust();
            rust.tick.update(|value| value.saturating_add(1));
        }
        self.as_mut().sync();
    }

    /// Pause or resume the tick observer; returns the new paused state.
    pub fn toggle_pause(mut self: Pin<&mut Self>) -> bool {
        let paused = {
            let this = self.as_ref();
            let rust = this.rust();
            if rust.pause_effect.is_paused() {
                rust.pause_effect.resume();
                false
            } else {
                rust.pause_effect.pause();
                true
            }
        };
        self.as_mut().sync();
        paused
    }

    /// Commit a transaction: both writes land and effects flush once.
    pub fn run_transaction_commit(mut self: Pin<&mut Self>) -> bool {
        let status = {
            let this = self.as_ref();
            let rust = this.rust();
            let (first, last) = (rust.first.clone(), rust.last.clone());
            match rust.rt.transaction(move || {
                first.set("Grace".to_owned());
                last.set("Hopper".to_owned());
            }) {
                Ok(()) => "committed: Grace Hopper".to_owned(),
                Err(_) => "commit failed unexpectedly".to_owned(),
            }
        };
        self.as_ref().rust().transaction_status_signal.set(status);
        self.as_mut().sync();
        true
    }

    /// Roll back a transaction that panics: writes and new nodes are undone.
    pub fn run_transaction_rollback(mut self: Pin<&mut Self>) -> bool {
        let status = {
            let this = self.as_ref();
            let rust = this.rust();
            let (first, last) = (rust.first.clone(), rust.last.clone());
            let rt = rust.rt.clone();
            let outcome = rust.rt.transaction(move || {
                first.set("Rollback".to_owned());
                last.set("Attempt".to_owned());
                // Node created inside the transaction: removed on rollback.
                let _temporary = rt.effect(|_| {});
                panic!("intentional rollback demo");
            });
            if outcome.is_err() {
                format!(
                    "rolled back: first={}, last={}",
                    rust.first.peek(),
                    rust.last.peek()
                )
            } else {
                "unexpected: transaction committed".to_owned()
            }
        };
        self.as_ref().rust().transaction_status_signal.set(status);
        self.as_mut().sync();
        true
    }
}
