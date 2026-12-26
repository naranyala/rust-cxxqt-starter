//! Shared reactive-to-Qt projection helper for the workspace bridges.
//!
//! Every reactive bridge follows the same pipeline:
//!
//! ```text
//! Signal<Domain> -> Computed<Qt-facing values> -> Effect -> Signal<View>
//!                                              -> Effect -> SettingsStore
//!                                                             │
//! QML invokable -> Runtime::batch -> Signal<Domain> ......... │
//!                                                             ▼
//! QObject sync(): compare View with cached Qt fields, emit only real changes
//! ```
//!
//! Effects never capture `Pin<&mut QObject>`, so no self-referential pointer
//! or borrow crosses the cxx-qt FFI boundary. `SettingsStore` persistence is
//! driven by an effect (skipping the initial load), and Qt property/model
//! notifications are driven by comparing the published `View` snapshot against
//! the QObject's cached fields after each batch.

use crate::reactive::{Effect, Runtime, Signal};

/// A derived snapshot published by the reactive graph for Qt consumption.
pub(crate) struct ReactiveView<S>
where
    S: Clone + PartialEq + 'static,
{
    value: Signal<S>,
    _effects: Vec<Effect>,
}

impl<S> ReactiveView<S>
where
    S: Clone + PartialEq + 'static,
{
    /// Publish `project` into an output signal without persistence.
    pub(crate) fn from_project(rt: &Runtime, project: impl Fn(&Runtime) -> S + 'static) -> Self {
        let initial = project(rt);
        let value = rt.signal(initial);
        let view_effect = rt.effect({
            let value = value.clone();
            move |rt| {
                value.set(project(rt));
            }
        });
        Self {
            value,
            _effects: vec![view_effect],
        }
    }

    /// Publish `project` into an output signal and persist via `persist`.
    ///
    /// The persist effect observes the published snapshot on its initial run so
    /// the dependency edge exists, but skips saving the state loaded from
    /// `settings.json`. Every later real snapshot change calls `persist`.
    pub(crate) fn new(
        rt: &Runtime,
        project: impl Fn(&Runtime) -> S + 'static,
        persist: impl Fn(S) + 'static,
    ) -> Self {
        let view = Self::from_project(rt, project);
        let persist_effect = rt.watch(
            {
                let value = view.value.clone();
                move |_| value.get()
            },
            move |_, next| persist(next.clone()),
        );
        Self {
            value: view.value,
            _effects: vec![view._effects[0].clone(), persist_effect],
        }
    }

    /// Read the current snapshot without registering a reactive dependency.
    pub(crate) fn get(&self) -> S {
        self.value.get()
    }
}

/// Mutate a clonable domain state inside its signal.
///
/// Returns `true` only when the domain state actually changed; the signal's
/// `PartialEq` guard suppresses no-op writes and all downstream work.
pub(crate) fn apply_state<D>(state: &Signal<D>, change: impl FnOnce(&mut D)) -> bool
where
    D: Clone + PartialEq + 'static,
{
    state.update(|current| {
        let mut next = current.clone();
        change(&mut next);
        next
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct State {
        items: Vec<i32>,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct View {
        total: i32,
        count: i32,
    }

    #[test]
    fn view_publishes_derived_snapshot_and_persists_only_changes() {
        let rt = Runtime::new();
        let state = rt.signal(State { items: vec![1, 2] });
        let total = rt.computed({
            let state = state.clone();
            move |_| state.get().items.iter().sum()
        });
        let count = rt.computed({
            let state = state.clone();
            move |_| i32::try_from(state.get().items.len()).unwrap_or(i32::MAX)
        });
        let saved = Rc::new(RefCell::new(Vec::new()));
        let view = ReactiveView::new(
            &rt,
            {
                let (total, count) = (total.clone(), count.clone());
                move |_| View {
                    total: total.get(),
                    count: count.get(),
                }
            },
            {
                let saved = Rc::clone(&saved);
                move |snapshot: View| saved.borrow_mut().push(snapshot)
            },
        );

        assert_eq!(view.get(), View { total: 3, count: 2 });
        assert!(saved.borrow().is_empty(), "initial load must not be saved");

        assert!(apply_state(&state, |s| s.items.push(4)));
        assert_eq!(view.get(), View { total: 7, count: 3 });
        assert_eq!(*saved.borrow(), vec![View { total: 7, count: 3 }]);

        // No-op writes never reach the view or persistence effects.
        assert!(!apply_state(&state, |_| {}));
        assert_eq!(saved.borrow().len(), 1);

        rt.batch(|| {
            apply_state(&state, |s| s.items.push(5));
            apply_state(&state, |s| s.items.push(6));
        });
        assert_eq!(
            view.get(),
            View {
                total: 18,
                count: 5
            }
        );
        assert_eq!(saved.borrow().len(), 2);
        assert_eq!(
            saved.borrow()[1],
            View {
                total: 18,
                count: 5
            }
        );
    }
}
