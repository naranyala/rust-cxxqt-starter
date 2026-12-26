use super::{Computed, Effect, NodeKind, Runtime, Signal};
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

#[test]
fn signal_reads_writes_and_equality_guard() {
    let rt = Runtime::new();
    let count = rt.signal(1_i32);
    assert_eq!(count.get(), 1);
    assert!(!count.set(1));
    assert!(count.set(2));
    assert_eq!(count.get(), 2);
    assert!(count.update(|value| value + 3));
    assert_eq!(count.get(), 5);
    assert!(!count.update(|value| *value));
}

#[test]
fn computed_is_memoized_until_dependencies_change() {
    let rt = Runtime::new();
    let a = rt.signal(2_i32);
    let b = rt.signal(3_i32);
    let runs = Rc::new(Cell::new(0_usize));
    let runs_clone = Rc::clone(&runs);
    let (a_clone, b_clone) = (a.clone(), b.clone());
    let sum = rt.computed(move |_| {
        runs_clone.set(runs_clone.get() + 1);
        a_clone.get() + b_clone.get()
    });
    assert_eq!(
        runs.get(),
        0,
        "computed must not evaluate before first read"
    );
    assert_eq!(sum.get(), 5);
    assert_eq!(sum.get(), 5);
    assert_eq!(runs.get(), 1);
    a.set(10);
    assert_eq!(
        runs.get(),
        2,
        "dirty computed recomputes once on invalidation"
    );
    assert_eq!(sum.get(), 13);
    assert_eq!(sum.get(), 13);
    assert_eq!(runs.get(), 2);
}

#[test]
fn computed_equality_guard_suppresses_downstream_work() {
    let rt = Runtime::new();
    let a = rt.signal(1_i32);
    let b = rt.signal(2_i32);
    let is_positive = rt.computed({
        let (a, b) = (a.clone(), b.clone());
        move |_| a.get() + b.get() > 0
    });
    let effect_runs = Rc::new(Cell::new(0_usize));
    let effect_runs_clone = Rc::clone(&effect_runs);
    let is_positive_clone = is_positive.clone();
    let _effect = rt.effect(move |_| {
        effect_runs_clone.set(effect_runs_clone.get() + 1);
        let _ = is_positive_clone.get();
    });
    assert_eq!(effect_runs.get(), 1);

    // Both signals change, but the derived boolean does not.
    rt.batch(|| {
        a.set(5);
        b.set(6);
    });
    assert!(is_positive.get());
    assert_eq!(effect_runs.get(), 1);
}

#[test]
fn computed_chains_and_effect_outputs() {
    let rt = Runtime::new();
    let first = rt.signal("Ada".to_owned());
    let last = rt.signal("Lovelace".to_owned());
    let full: Computed<String> = rt.computed({
        let (first, last) = (first.clone(), last.clone());
        move |_| format!("{} {}", first.get(), last.get()).trim().to_owned()
    });
    let shout: Computed<String> = rt.computed({
        let full = full.clone();
        move |_| full.get().to_uppercase()
    });
    let observed = rt.signal(String::new());
    let effect_runs = Rc::new(Cell::new(0_usize));
    let _effect = rt.effect({
        let (shout, observed, effect_runs) =
            (shout.clone(), observed.clone(), Rc::clone(&effect_runs));
        move |_| {
            effect_runs.set(effect_runs.get() + 1);
            observed.set(shout.get());
        }
    });
    assert_eq!(observed.get(), "ADA LOVELACE");
    assert_eq!(effect_runs.get(), 1);

    first.set("Grace".to_owned());
    assert_eq!(shout.get(), "GRACE LOVELACE");
    assert_eq!(observed.get(), "GRACE LOVELACE");
    assert_eq!(effect_runs.get(), 2);
}

#[test]
fn batch_coalesces_writes_and_nested_batches() {
    let rt = Runtime::new();
    let a = rt.signal(0_i32);
    let b = rt.signal(0_i32);
    let sum = rt.computed({
        let (a, b) = (a.clone(), b.clone());
        move |_| a.get() + b.get()
    });
    let observed = Rc::new(RefCell::new(Vec::new()));
    let observed_clone = Rc::clone(&observed);
    let _effect = rt.effect(move |_| observed_clone.borrow_mut().push(sum.get()));
    assert_eq!(*observed.borrow(), vec![0]);

    rt.batch(|| {
        a.set(1);
        rt.batch(|| {
            b.set(2);
        });
        a.set(10);
        assert_eq!(
            *observed.borrow(),
            vec![0],
            "no effect before outer batch ends"
        );
    });
    assert_eq!(*observed.borrow(), vec![0, 12]);
    assert_eq!(rt.stats().batches, 1);
}

#[test]
fn dependencies_are_tracked_dynamically() {
    let rt = Runtime::new();
    let use_a = rt.signal(true);
    let a = rt.signal("a".to_owned());
    let b = rt.signal("b".to_owned());
    let picks = Rc::new(RefCell::new(Vec::new()));
    let picks_clone = Rc::clone(&picks);
    let _effect = rt.effect({
        let (use_a, a, b, picks) = (use_a.clone(), a.clone(), b.clone(), picks_clone);
        move |_| {
            let chosen = if use_a.get() { a.get() } else { b.get() };
            picks.borrow_mut().push(chosen);
        }
    });
    assert_eq!(*picks.borrow(), vec!["a"]);

    b.set("B".to_owned());
    assert_eq!(picks.borrow().len(), 1, "b was not tracked yet");

    use_a.set(false);
    assert_eq!(*picks.borrow(), vec!["a", "B"]);
    a.set("A".to_owned());
    assert_eq!(picks.borrow().len(), 2, "a is no longer tracked");
    b.set("BB".to_owned());
    assert_eq!(*picks.borrow(), vec!["a", "B", "BB"]);
}

#[test]
fn disposing_effect_removes_edges_and_stops_updates() {
    let rt = Runtime::new();
    let value = rt.signal(0_i32);
    let runs = Rc::new(Cell::new(0_usize));
    let runs_clone = Rc::clone(&runs);
    let effect = rt.effect({
        let (value, runs) = (value.clone(), Rc::clone(&runs_clone));
        move |_| {
            runs.set(runs.get() + 1);
            let _ = value.get();
        }
    });
    assert_eq!(runs.get(), 1);
    assert_eq!(rt.stats().edges, 1);

    assert!(effect.is_active());
    effect.dispose();
    assert!(!effect.is_active());
    assert_eq!(rt.stats().edges, 0);

    value.set(1);
    assert_eq!(runs.get(), 1);
}

#[test]
fn multiple_effects_run_in_registration_order() {
    let rt = Runtime::new();
    let value = rt.signal(0_i32);
    let log = Rc::new(RefCell::new(Vec::new()));
    let _first = rt.effect({
        let (value, log) = (value.clone(), Rc::clone(&log));
        move |_| log.borrow_mut().push(format!("first:{}", value.get()))
    });
    let _second = rt.effect({
        let (value, log) = (value.clone(), Rc::clone(&log));
        move |_| log.borrow_mut().push(format!("second:{}", value.get()))
    });
    assert_eq!(*log.borrow(), vec!["first:0", "second:0"]);
    value.set(7);
    assert_eq!(
        *log.borrow(),
        vec!["first:0", "second:0", "first:7", "second:7"]
    );
}

#[test]
fn separate_runtimes_are_independent() {
    let one = Runtime::new();
    let two = Runtime::new();
    let a = one.signal(1_i32);
    let b = two.signal(1_i32);
    let observed_one = one.signal(0_i32);
    let observed_two = two.signal(0_i32);
    let _one = one.effect({
        let (a, observed) = (a.clone(), observed_one.clone());
        move |_| {
            observed.set(a.get());
        }
    });
    let _two = two.effect({
        let (b, observed) = (b.clone(), observed_two.clone());
        move |_| {
            observed.set(b.get());
        }
    });
    a.set(2);
    assert_eq!(observed_one.get(), 2);
    assert_eq!(observed_two.get(), 1);
    assert_eq!(one.stats().signals, 2);
    assert_eq!(two.stats().signals, 2);
}

#[test]
fn computed_cycle_is_detected() {
    let rt = Runtime::new();
    let cell: Rc<RefCell<Option<Computed<i32>>>> = Rc::new(RefCell::new(None));
    let cell_clone = Rc::clone(&cell);
    let cyclic = rt.computed(move |_| {
        let value = cell_clone
            .borrow()
            .as_ref()
            .expect("computed initialized before read")
            .get();
        value + 1
    });
    *cell.borrow_mut() = Some(cyclic.clone());

    let result = catch_unwind(AssertUnwindSafe(|| cyclic.get()));
    assert!(result.is_err(), "self-referential computed must panic");
    // The guard must restore the observer stack for subsequent work.
    let safe = rt.signal(3_i32);
    assert_eq!(safe.get(), 3);
    assert_eq!(rt.stats().computed, 1);
}

#[test]
fn effect_signal_cycle_is_bounded() {
    let rt = Runtime::new();
    let value = rt.signal(0_i32);
    let effect_signal = value.clone();
    let trigger = value.clone();
    let _watch = rt.watch(
        move |_| value.get(),
        move |_, next| {
            effect_signal.set(*next + 1);
        },
    );
    assert!(catch_unwind(AssertUnwindSafe(|| trigger.set(1))).is_err());
    // Flush guard clears pending work so the runtime is not wedged.
    assert_eq!(rt.stats().effects, 1);
}

#[test]
fn panic_inside_batch_discards_pending_effects() {
    let rt = Runtime::new();
    let value = rt.signal(0_i32);
    let runs = Rc::new(Cell::new(0_usize));
    let runs_clone = Rc::clone(&runs);
    let _effect = rt.effect({
        let (value, runs) = (value.clone(), Rc::clone(&runs_clone));
        move |_| {
            runs.set(runs.get() + 1);
            let _ = value.get();
        }
    });
    assert_eq!(runs.get(), 1);

    let result = catch_unwind(AssertUnwindSafe(|| {
        rt.batch(|| {
            value.set(1);
            panic!("abort batch");
        });
    }));
    assert!(result.is_err());
    assert_eq!(runs.get(), 1, "effects must not run during unwinding");
    assert_eq!(value.get(), 1);

    value.set(2);
    assert_eq!(runs.get(), 2, "runtime remains usable after a batch panic");
}

#[test]
fn effect_writing_output_signal_does_not_self_subscribe() {
    let rt = Runtime::new();
    let input = rt.signal(1_i32);
    let output = rt.signal(0_i32);
    let runs = Rc::new(Cell::new(0_usize));
    let _effect = rt.effect({
        let (input, output, runs) = (input.clone(), output.clone(), Rc::clone(&runs));
        move |_| {
            runs.set(runs.get() + 1);
            output.update(|count| count.saturating_add(1));
            let _ = input.get();
        }
    });
    assert_eq!(runs.get(), 1);
    assert_eq!(output.get(), 1);
    assert_eq!(rt.stats().edges, 1);

    input.set(2);
    assert_eq!(runs.get(), 2);
    assert_eq!(output.get(), 2);
}

#[test]
fn runtime_stats_report_graph_shape() {
    let rt = Runtime::new();
    let a = rt.signal(1_i32);
    let b = rt.signal(2_i32);
    let sum = rt.computed({
        let (a, b) = (a.clone(), b.clone());
        move |_| a.get() + b.get()
    });
    let _effect = rt.effect(move |_| {
        let _ = sum.get();
    });
    assert_eq!(
        rt.stats(),
        super::RuntimeStats {
            signals: 2,
            computed: 1,
            effects: 1,
            edges: 3,
            batches: 0,
        }
    );
}

#[test]
fn handles_can_be_created_and_disposed_via_public_api() {
    let rt: Runtime = Default::default();
    let signal: Signal<i32> = rt.signal(4);
    let computed: Computed<i32> = rt.computed({
        let signal = signal.clone();
        move |_| signal.get() * 2
    });
    let effect: Effect = rt.effect({
        let computed = computed.clone();
        move |_| {
            let _ = computed.get();
        }
    });
    assert_eq!(computed.get(), 8);
    assert!(signal.set(5));
    assert_eq!(computed.get(), 10);
    effect.dispose();
    assert_eq!(rt.stats().edges, 1); // signal -> computed remains
}

#[test]
fn peek_does_not_register_dependencies() {
    let rt = Runtime::new();
    let a = rt.signal(1_i32);
    let b = rt.signal(10_i32);
    let doubled = a.map(|value| value * 2);
    let observed = Rc::new(RefCell::new(Vec::new()));
    let _effect = rt.effect({
        let (a, doubled, b, observed) =
            (a.clone(), doubled.clone(), b.clone(), Rc::clone(&observed));
        move |_| {
            observed
                .borrow_mut()
                .push((a.peek(), doubled.peek(), b.get()));
        }
    });
    assert_eq!(*observed.borrow(), vec![(1, 2, 10)]);

    a.set(2);
    assert_eq!(observed.borrow().len(), 1, "peeked nodes are not tracked");
    b.set(20);
    assert_eq!(*observed.borrow(), vec![(1, 2, 10), (2, 4, 20)]);
}

#[test]
fn untracked_blocks_tracking_and_restores_stack_on_panic() {
    let rt = Runtime::new();
    let a = rt.signal(1_i32);
    let b = rt.signal(10_i32);
    let runs = Rc::new(Cell::new(0_usize));
    let _effect = rt.effect({
        let (a, b, runs) = (a.clone(), b.clone(), Rc::clone(&runs));
        move |rt| {
            runs.set(runs.get() + 1);
            let _ = rt.untracked(|| a.get());
            let _ = b.get();
        }
    });
    assert_eq!(runs.get(), 1);
    assert_eq!(rt.stats().edges, 1);
    a.set(2);
    assert_eq!(runs.get(), 1);
    b.set(20);
    assert_eq!(runs.get(), 2);

    let recovery = Rc::new(Cell::new(0_usize));
    let _recover = rt.effect({
        let (b, recovery) = (b.clone(), Rc::clone(&recovery));
        move |rt| {
            recovery.set(recovery.get() + 1);
            let panicked = catch_unwind(AssertUnwindSafe(|| {
                rt.untracked(|| -> i32 { panic!("inner panic") })
            }));
            assert!(panicked.is_err());
            let _ = b.get();
        }
    });
    assert_eq!(rt.stats().edges, 2);
    b.set(21);
    assert_eq!(runs.get(), 3);
    assert_eq!(recovery.get(), 2, "observer stack was restored after panic");
}

#[test]
fn watch_delivers_previous_and_next_only_on_changes() {
    let rt = Runtime::new();
    let a = rt.signal(1_i32);
    let b = rt.signal(2_i32);
    let sum = rt.computed({
        let (a, b) = (a.clone(), b.clone());
        move |_| a.get() + b.get()
    });
    let changes = Rc::new(RefCell::new(Vec::new()));
    let handle = rt.watch(
        {
            let sum = sum.clone();
            move |_| sum.get()
        },
        {
            let changes = Rc::clone(&changes);
            move |old, new| changes.borrow_mut().push((*old, *new))
        },
    );
    assert!(changes.borrow().is_empty(), "watch skips the initial run");

    a.set(2);
    assert_eq!(*changes.borrow(), vec![(3, 4)]);
    rt.batch(|| {
        b.set(3);
        a.set(10);
    });
    assert_eq!(*changes.borrow(), vec![(3, 4), (4, 13)]);
    assert!(!a.set(10));
    assert_eq!(changes.borrow().len(), 2);

    // Equality guards on derived values suppress the watch callback.
    let positive = rt.computed({
        let a = a.clone();
        move |_| a.get() > 0
    });
    let positive_changes = Rc::new(Cell::new(0_usize));
    let positive_counter = Rc::clone(&positive_changes);
    let _positive_watch = rt.watch(
        move |_| positive.get(),
        move |_, _| positive_counter.set(positive_counter.get() + 1),
    );
    assert_eq!(positive_changes.get(), 0);
    a.set(20);
    assert_eq!(positive_changes.get(), 0);
    assert_eq!(changes.borrow().len(), 3, "sum watch still observes `a`");

    handle.dispose();
    b.set(100);
    assert_eq!(changes.borrow().len(), 3, "disposed watch stops observing");
}

#[test]
fn on_cleanup_runs_before_rerun_and_on_dispose() {
    let rt = Runtime::new();
    let value = rt.signal(0_i32);
    let log = Rc::new(RefCell::new(Vec::new()));
    let effect = rt.effect({
        let (value, log) = (value.clone(), Rc::clone(&log));
        move |rt| {
            let current = value.get();
            log.borrow_mut().push(format!("run:{current}"));
            rt.on_cleanup({
                let log = Rc::clone(&log);
                move || log.borrow_mut().push(format!("cleanup:{current}"))
            });
        }
    });
    assert_eq!(*log.borrow(), vec!["run:0"]);

    value.set(1);
    assert_eq!(*log.borrow(), vec!["run:0", "cleanup:0", "run:1"]);
    effect.dispose();
    assert_eq!(
        *log.borrow(),
        vec!["run:0", "cleanup:0", "run:1", "cleanup:1"]
    );
    value.set(2);
    assert_eq!(log.borrow().len(), 4);

    assert!(
        catch_unwind(AssertUnwindSafe(|| rt.on_cleanup(|| {}))).is_err(),
        "on_cleanup outside an observer must panic"
    );
}

#[test]
fn on_cleanup_runs_before_computed_recompute() {
    let rt = Runtime::new();
    let value = rt.signal(1_i32);
    let log = Rc::new(RefCell::new(Vec::new()));
    let doubled = rt.computed({
        let (value, log) = (value.clone(), Rc::clone(&log));
        move |rt| {
            let current = value.get();
            log.borrow_mut().push(format!("compute:{current}"));
            rt.on_cleanup({
                let log = Rc::clone(&log);
                move || log.borrow_mut().push(format!("cleanup:{current}"))
            });
            current * 2
        }
    });
    assert_eq!(doubled.get(), 2);
    assert_eq!(*log.borrow(), vec!["compute:1"]);

    value.set(2);
    assert_eq!(doubled.get(), 4);
    assert_eq!(*log.borrow(), vec!["compute:1", "cleanup:1", "compute:2"]);
}

#[test]
fn custom_equality_for_signals_and_computeds() {
    let rt = Runtime::new();
    let measurement = rt.signal_with(1.0_f64, |a, b| (a - b).abs() < 0.01);
    let effects = Rc::new(Cell::new(0_usize));
    let _effect = rt.effect({
        let (measurement, effects) = (measurement.clone(), Rc::clone(&effects));
        move |_| {
            effects.set(effects.get() + 1);
            let _ = measurement.get();
        }
    });
    assert_eq!(effects.get(), 1);
    assert!(!measurement.set(1.005));
    assert_eq!(effects.get(), 1);
    assert!(measurement.set(1.5));
    assert_eq!(effects.get(), 2);

    let label = rt.signal("Ada".to_owned());
    let upper = rt.computed_with(
        {
            let label = label.clone();
            move |_| label.get().to_uppercase()
        },
        |a: &String, b: &String| a.trim() == b.trim(),
    );
    let label_effects = Rc::new(Cell::new(0_usize));
    let _label_effect = rt.effect({
        let (upper, label_effects) = (upper.clone(), Rc::clone(&label_effects));
        move |_| {
            label_effects.set(label_effects.get() + 1);
            let _ = upper.get();
        }
    });
    assert_eq!(label_effects.get(), 1);
    label.set("ada ".to_owned());
    assert_eq!(label_effects.get(), 1, "custom equality suppresses effects");
    label.set("Grace".to_owned());
    assert_eq!(upper.peek(), "GRACE");
    assert_eq!(label_effects.get(), 2);
}

#[test]
fn map_and_zip_create_memoized_derivations() {
    let rt = Runtime::new();
    let first = rt.signal("Ada".to_owned());
    let last = rt.signal("Lovelace".to_owned());
    let upper_first = first.map(|name| name.to_uppercase());
    let full = rt.zip(&first, &last, |a, b| format!("{a} {b}"));
    let excited = full.map(|name| format!("{name}!"));
    assert_eq!(upper_first.get(), "ADA");
    assert_eq!(excited.get(), "Ada Lovelace!");

    let runs = Rc::new(Cell::new(0_usize));
    let _effect = rt.effect({
        let (excited, runs) = (excited.clone(), Rc::clone(&runs));
        move |_| {
            runs.set(runs.get() + 1);
            let _ = excited.get();
        }
    });
    assert_eq!(runs.get(), 1);
    first.set("Grace".to_owned());
    assert_eq!(excited.get(), "Grace Lovelace!");
    assert_eq!(runs.get(), 2);
    last.set("Hopper".to_owned());
    assert_eq!(excited.get(), "Grace Hopper!");
    assert_eq!(runs.get(), 3);
    assert_eq!(rt.stats().computed, 3);
}

#[test]
fn writable_computed_routes_writes_to_sources() {
    let rt = Runtime::new();
    let first = rt.signal("Ada".to_owned()).named("first");
    let last = rt.signal("Lovelace".to_owned()).named("last");
    let full = rt.writable(
        {
            let (first, last) = (first.clone(), last.clone());
            move |_| format!("{} {}", first.get(), last.get()).trim().to_owned()
        },
        {
            let (first, last) = (first.clone(), last.clone());
            move |_, value: String| {
                let mut parts = value.splitn(2, ' ');
                let next_first = parts.next().unwrap_or("").to_owned();
                let next_last = parts.next().unwrap_or("").to_owned();
                first.set(next_first);
                last.set(next_last);
            }
        },
    );
    assert_eq!(full.get(), "Ada Lovelace");

    let runs = Rc::new(Cell::new(0_usize));
    let _effect = rt.effect({
        let (full, runs) = (full.clone(), Rc::clone(&runs));
        move |_| {
            runs.set(runs.get() + 1);
            let _ = full.get();
        }
    });
    assert_eq!(runs.get(), 1);

    assert!(full.set("Grace Hopper".to_owned()));
    assert_eq!(first.peek(), "Grace");
    assert_eq!(last.peek(), "Hopper");
    assert_eq!(full.get(), "Grace Hopper");
    assert_eq!(runs.get(), 2, "setter writes coalesce into one effect run");

    assert!(!full.set("Grace Hopper".to_owned()));
    assert_eq!(runs.get(), 2);
    assert!(full.update(|name| format!("{name} Jr")));
    assert_eq!(full.get(), "Grace Hopper Jr");
    assert_eq!(runs.get(), 3);
}

#[test]
fn explicit_flush_runs_pending_effects_inside_batch() {
    let rt = Runtime::new();
    let value = rt.signal(0_i32);
    let log = Rc::new(RefCell::new(Vec::new()));
    let _effect = rt.effect({
        let (value, log) = (value.clone(), Rc::clone(&log));
        move |_| log.borrow_mut().push(value.get())
    });
    assert_eq!(*log.borrow(), vec![0]);

    rt.batch(|| {
        value.set(1);
        assert_eq!(*log.borrow(), vec![0]);
        rt.flush();
        assert_eq!(*log.borrow(), vec![0, 1]);
        value.set(2);
    });
    assert_eq!(*log.borrow(), vec![0, 1, 2]);
}

#[test]
fn transaction_rolls_back_signals_and_nodes_on_panic() {
    let rt = Runtime::new();
    let a = rt.signal(1_i32);
    let b = rt.signal(2_i32);
    let sum = rt.computed({
        let (a, b) = (a.clone(), b.clone());
        move |_| a.get() + b.get()
    });
    let log = Rc::new(RefCell::new(Vec::new()));
    let _effect = rt.effect({
        let (sum, log) = (sum.clone(), Rc::clone(&log));
        move |_| log.borrow_mut().push(sum.get())
    });
    assert_eq!(*log.borrow(), vec![3]);

    let cleanup_ran = Rc::new(Cell::new(false));
    let outcome = rt.transaction(|| {
        a.set(10);
        b.set(20);
        let _temp = rt.effect(move |_| {});
        rt.effect({
            let flag = Rc::clone(&cleanup_ran);
            move |rt| {
                let flag = Rc::clone(&flag);
                rt.on_cleanup(move || flag.set(true));
            }
        });
        assert_eq!(sum.get(), 30);
        panic!("abort transaction");
    });
    assert!(outcome.is_err());
    assert_eq!(a.peek(), 1);
    assert_eq!(b.peek(), 2);
    assert_eq!(sum.get(), 3, "dirty computed recomputes after rollback");
    assert_eq!(*log.borrow(), vec![3, 3]);
    assert!(
        !cleanup_ran.get(),
        "cleanups from failed transaction are discarded"
    );
    assert_eq!(
        rt.stats(),
        super::RuntimeStats {
            signals: 2,
            computed: 1,
            effects: 1,
            edges: 3, // a -> sum, b -> sum, sum -> effect
            batches: 0,
        }
    );

    a.set(5);
    assert_eq!(sum.get(), 7);
    assert_eq!(*log.borrow(), vec![3, 3, 7]);
}

#[test]
fn effect_pause_and_resume() {
    let rt = Runtime::new();
    let value = rt.signal(0_i32);
    let log = Rc::new(RefCell::new(Vec::new()));
    let effect = rt.effect({
        let (value, log) = (value.clone(), Rc::clone(&log));
        move |_| log.borrow_mut().push(value.get())
    });
    assert_eq!(*log.borrow(), vec![0]);

    effect.pause();
    assert!(effect.is_paused());
    assert!(!effect.is_active());
    value.set(1);
    assert_eq!(*log.borrow(), vec![0]);

    effect.resume();
    assert!(!effect.is_paused());
    assert!(effect.is_active());
    assert_eq!(*log.borrow(), vec![0], "resume does not immediately rerun");
    value.set(2);
    assert_eq!(*log.borrow(), vec![0, 2]);

    effect.pause();
    effect.dispose();
    assert!(!effect.is_active());
}

#[test]
fn named_nodes_and_describe_report_graph() {
    let rt = Runtime::new();
    let a = rt.signal(1_i32).named("a");
    let b = rt.signal(2_i32).named("b");
    let sum = rt
        .computed({
            let (a, b) = (a.clone(), b.clone());
            move |_| a.get() + b.get()
        })
        .named("sum");
    let effect = rt
        .effect({
            let sum = sum.clone();
            move |_| {
                let _ = sum.get();
            }
        })
        .named("observer");

    let graph = rt.describe();
    assert_eq!(graph.len(), 4);
    let sum_info = graph
        .iter()
        .find(|node| node.name.as_deref() == Some("sum"))
        .unwrap();
    assert_eq!(sum_info.kind, NodeKind::Computed);
    assert!(!sum_info.dirty);
    assert_eq!(sum_info.dependencies.len(), 2);
    assert_eq!(sum_info.dependents.len(), 1);
    let observer = graph
        .iter()
        .find(|node| node.name.as_deref() == Some("observer"))
        .unwrap();
    assert_eq!(observer.kind, NodeKind::Effect);
    assert!(observer.active);
    assert!(!observer.paused);

    a.set(10);
    let sum_info = rt
        .describe()
        .into_iter()
        .find(|node| node.name.as_deref() == Some("sum"))
        .unwrap();
    assert!(!sum_info.dirty, "eager recompute leaves the graph clean");
    effect.pause();
    let observer = rt
        .describe()
        .into_iter()
        .find(|node| node.name.as_deref() == Some("observer"))
        .unwrap();
    assert!(observer.paused);
}
