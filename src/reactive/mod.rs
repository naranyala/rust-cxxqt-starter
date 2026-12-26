//! Signal-based reactivity runtime (SolidJS-style, GUI-thread local).
//!
//! A [`Runtime`] owns a graph of [`Signal`] inputs, lazily memoized
//! [`Computed`] derivations, and [`Effect`] observers. Reading a signal or
//! computed inside a computed/effect automatically records a dependency;
//! writing a signal invalidates downstream computations and schedules effects
//! once per [`Runtime::batch`]. Equality guards suppress no-op notifications.
//!
//! The graph is `!Send` / `!Sync` by construction (`Rc<RefCell<...>>`), which
//! makes it a natural fit for a Qt GUI thread and prevents accidentally holding
//! a reactive borrow across an FFI call or thread boundary.
//!
//! ```rust
//! use rust_cxxqt_starter::reactive::Runtime;
//!
//! let rt = Runtime::new();
//! let first = rt.signal("Ada".to_owned());
//! let last = rt.signal("Lovelace".to_owned());
//! let full = rt.computed({
//!     let (first, last) = (first.clone(), last.clone());
//!     move |_| format!("{} {}", first.get(), last.get())
//! });
//! let observed = rt.signal(String::new());
//! let _effect = rt.effect({
//!     let (full, observed) = (full.clone(), observed.clone());
//!     move |_| { observed.set(full.get()); }
//! });
//!
//! assert_eq!(observed.get(), "Ada Lovelace");
//! rt.batch(|| {
//!     first.set("Grace".to_owned());
//!     last.set("Hopper".to_owned());
//! });
//! assert_eq!(full.get(), "Grace Hopper");
//! assert_eq!(observed.get(), "Grace Hopper");
//! ```

mod runtime;

#[cfg(test)]
mod tests;

pub use runtime::{ComputedId, EffectId, NodeInfo, NodeKind, Runtime, RuntimeStats, SignalId};

use std::marker::PhantomData;
use std::rc::Rc;

/// A writable reactive value.
///
/// `Clone` is required for [`Signal::get`] so readers never hold a borrow into
/// the runtime arena across an FFI boundary. Equality is pluggable:
/// [`Runtime::signal`] uses `PartialEq`, while [`Runtime::signal_with`] accepts
/// any predicate.
pub struct Signal<T> {
    runtime: Runtime,
    id: SignalId,
    _marker: PhantomData<T>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            runtime: self.runtime.clone(),
            id: self.id,
            _marker: PhantomData,
        }
    }
}

impl<T: 'static> Signal<T> {
    pub(crate) fn new(runtime: Runtime, id: SignalId) -> Self {
        Self {
            runtime,
            id,
            _marker: PhantomData,
        }
    }

    /// Handle of the underlying graph node.
    pub fn id(&self) -> SignalId {
        self.id
    }

    /// Runtime this signal belongs to.
    pub fn runtime(&self) -> &Runtime {
        &self.runtime
    }

    /// Attach a diagnostic name to the node (visible in [`Runtime::describe`]).
    pub fn named(self, name: impl Into<String>) -> Self {
        self.runtime.set_name(self.id.0, name.into());
        self
    }

    /// Write a new value. Returns `true` only if the equality guard sees a change.
    pub fn set(&self, value: T) -> bool {
        self.runtime.set_signal(self.id.0, value)
    }
}

impl<T: Clone + 'static> Signal<T> {
    /// Read the value and register the current observer as a dependent.
    pub fn get(&self) -> T {
        self.runtime.get_value(self.id.0)
    }

    /// Read the value without registering a dependency.
    pub fn peek(&self) -> T {
        self.runtime.get_untracked(self.id.0)
    }

    /// Derive a new value from the current one; returns `true` if it changed.
    pub fn update(&self, f: impl FnOnce(&T) -> T) -> bool {
        let current = self.runtime.get_untracked(self.id.0);
        self.set(f(&current))
    }

    /// Create a memoized derivation of this signal.
    pub fn map<U, F>(&self, f: F) -> Computed<U>
    where
        U: Clone + PartialEq + 'static,
        F: Fn(T) -> U + 'static,
    {
        let source = self.clone();
        self.runtime.computed(move |_| f(source.get()))
    }
}

/// A lazily memoized derivation of one or more reactive values.
///
/// Recomputes only when dirty and notifies dependents only when the produced
/// value differs from the previous one (equality guard).
pub struct Computed<T> {
    runtime: Runtime,
    id: ComputedId,
    _marker: PhantomData<T>,
}

impl<T> Clone for Computed<T> {
    fn clone(&self) -> Self {
        Self {
            runtime: self.runtime.clone(),
            id: self.id,
            _marker: PhantomData,
        }
    }
}

impl<T: 'static> Computed<T> {
    pub(crate) fn new(runtime: Runtime, id: ComputedId) -> Self {
        Self {
            runtime,
            id,
            _marker: PhantomData,
        }
    }

    /// Handle of the underlying graph node.
    pub fn id(&self) -> ComputedId {
        self.id
    }

    /// Runtime this computed value belongs to.
    pub fn runtime(&self) -> &Runtime {
        &self.runtime
    }

    /// Attach a diagnostic name to the node (visible in [`Runtime::describe`]).
    pub fn named(self, name: impl Into<String>) -> Self {
        self.runtime.set_name(self.id.0, name.into());
        self
    }
}

impl<T: Clone + 'static> Computed<T> {
    /// Read the value, recomputing if dirty and registering the observer.
    pub fn get(&self) -> T {
        self.runtime.get_value(self.id.0)
    }

    /// Read the value, recomputing if dirty, without registering a dependency.
    pub fn peek(&self) -> T {
        self.runtime.get_untracked(self.id.0)
    }

    /// Create a memoized derivation of this computed value.
    pub fn map<U, F>(&self, f: F) -> Computed<U>
    where
        U: Clone + PartialEq + 'static,
        F: Fn(T) -> U + 'static,
    {
        let source = self.clone();
        self.runtime.computed(move |_| f(source.get()))
    }
}

type SetterFn<T> = Rc<dyn Fn(&Runtime, T)>;

/// A two-way derived value: reads from a `Computed`, writes through a setter.
///
/// Useful for Qt writable properties backed by several input signals. The
/// setter runs inside [`Runtime::batch`], so writing multiple source signals
/// produces a single effect pass.
pub struct WritableComputed<T> {
    computed: Computed<T>,
    set: SetterFn<T>,
}

impl<T> Clone for WritableComputed<T> {
    fn clone(&self) -> Self {
        Self {
            computed: self.computed.clone(),
            set: Rc::clone(&self.set),
        }
    }
}

impl<T: Clone + PartialEq + 'static> WritableComputed<T> {
    /// Attach a diagnostic name to the underlying computed node.
    pub fn named(self, name: impl Into<String>) -> Self {
        self.computed
            .runtime
            .set_name(self.computed.id.0, name.into());
        self
    }

    /// Read the derived value and register the current observer.
    pub fn get(&self) -> T {
        self.computed.get()
    }

    /// Read the derived value without registering a dependency.
    pub fn peek(&self) -> T {
        self.computed.peek()
    }

    /// Apply the setter in a batch; returns `true` if the derived value changed.
    pub fn set(&self, value: T) -> bool {
        let before = self.computed.peek();
        let rt = self.computed.runtime();
        rt.batch(|| (self.set)(rt, value));
        self.computed.peek() != before
    }

    /// Derive a new value from the current one and write it through the setter.
    pub fn update(&self, f: impl FnOnce(&T) -> T) -> bool {
        let current = self.peek();
        self.set(f(&current))
    }

    /// Access the underlying computed handle.
    pub fn computed(&self) -> &Computed<T> {
        &self.computed
    }
}

/// An automatic observer that reruns whenever its tracked dependencies change.
///
/// An effect stays active until [`Effect::dispose`] is called, even if the
/// handle is dropped. Dropping the [`Runtime`] releases all graph nodes.
pub struct Effect {
    runtime: Runtime,
    id: EffectId,
}

impl Clone for Effect {
    fn clone(&self) -> Self {
        Self {
            runtime: self.runtime.clone(),
            id: self.id,
        }
    }
}

impl Effect {
    pub(crate) fn new(runtime: Runtime, id: EffectId) -> Self {
        Self { runtime, id }
    }

    /// Handle of the underlying graph node.
    pub fn id(&self) -> EffectId {
        self.id
    }

    /// Runtime this effect belongs to.
    pub fn runtime(&self) -> &Runtime {
        &self.runtime
    }

    /// Attach a diagnostic name to the node (visible in [`Runtime::describe`]).
    pub fn named(self, name: impl Into<String>) -> Self {
        self.runtime.set_name(self.id.0, name.into());
        self
    }

    /// Whether the effect will still rerun on dependency changes.
    pub fn is_active(&self) -> bool {
        self.runtime.is_active_effect(self.id.0)
    }

    /// Whether the effect is temporarily paused.
    pub fn is_paused(&self) -> bool {
        self.runtime.is_paused_effect(self.id.0)
    }

    /// Suppress scheduled and future reruns without disposing the effect.
    pub fn pause(&self) {
        self.runtime.pause_effect(self.id.0);
    }

    /// Re-enable future reruns (does not immediately rerun).
    pub fn resume(&self) {
        self.runtime.resume_effect(self.id.0);
    }

    /// Unsubscribe the effect, drop its dependency edges, and run its cleanups.
    pub fn dispose(&self) {
        self.runtime.dispose_effect(self.id.0);
    }
}

impl Runtime {
    /// Create a signal initialized with `value`, compared with `PartialEq`.
    pub fn signal<T: PartialEq + 'static>(&self, value: T) -> Signal<T> {
        Signal::new(
            self.clone(),
            self.add_signal(value, runtime::default_equals::<T>()),
        )
    }

    /// Create a signal with a custom equality predicate.
    pub fn signal_with<T: 'static>(
        &self,
        value: T,
        equals: impl Fn(&T, &T) -> bool + 'static,
    ) -> Signal<T> {
        Signal::new(
            self.clone(),
            self.add_signal(value, runtime::typed_equals(equals)),
        )
    }

    /// Create a computed value using `compute`, which may read other signals or
    /// computed values via the passed [`Runtime`].
    pub fn computed<T, F>(&self, compute: F) -> Computed<T>
    where
        T: Clone + PartialEq + 'static,
        F: Fn(&Runtime) -> T + 'static,
    {
        Computed::new(
            self.clone(),
            self.add_computed(compute, runtime::default_equals::<T>()),
        )
    }

    /// Create a computed value with a custom equality predicate.
    pub fn computed_with<T, F, E>(&self, compute: F, equals: E) -> Computed<T>
    where
        T: Clone + 'static,
        F: Fn(&Runtime) -> T + 'static,
        E: Fn(&T, &T) -> bool + 'static,
    {
        Computed::new(
            self.clone(),
            self.add_computed(compute, runtime::typed_equals(equals)),
        )
    }

    /// Register an effect and run it immediately to discover dependencies.
    pub fn effect<F>(&self, run: F) -> Effect
    where
        F: Fn(&Runtime) + 'static,
    {
        let id = self.add_effect(Rc::new(run));
        let effect = Effect::new(self.clone(), id);
        self.run_effect_initial(id.0);
        effect
    }

    /// Observe a derived value and call `on_change(previous, next)` on every
    /// real change after the initial run.
    ///
    /// Dependencies are tracked through `derive`, so the callback fires only
    /// when the derived value changes. Returns the underlying [`Effect`], which
    /// can be paused, named, or disposed.
    ///
    /// ```rust
    /// use rust_cxxqt_starter::reactive::Runtime;
    /// use std::cell::RefCell;
    /// use std::rc::Rc;
    ///
    /// let rt = Runtime::new();
    /// let value = rt.signal(1_i32);
    /// let source = value.clone();
    /// let changes = Rc::new(RefCell::new(Vec::new()));
    /// let log = Rc::clone(&changes);
    /// let _watch = rt.watch(
    ///     move |_| source.get() * 2,
    ///     move |old, new| log.borrow_mut().push((*old, *new)),
    /// );
    /// assert!(changes.borrow().is_empty());
    /// value.set(2);
    /// assert_eq!(*changes.borrow(), vec![(2, 4)]);
    /// ```
    pub fn watch<T, F, E>(&self, derive: F, on_change: E) -> Effect
    where
        T: Clone + PartialEq + 'static,
        F: Fn(&Runtime) -> T + 'static,
        E: Fn(&T, &T) + 'static,
    {
        let previous: Rc<std::cell::RefCell<Option<T>>> = Rc::new(std::cell::RefCell::new(None));
        self.effect(move |rt| {
            let next = derive(rt);
            let old = previous.replace(Some(next.clone()));
            if let Some(old) = old
                && old != next
            {
                on_change(&old, &next);
            }
        })
    }

    /// Combine two signals into a memoized derivation.
    pub fn zip<A, B, C>(
        &self,
        a: &Signal<A>,
        b: &Signal<B>,
        f: impl Fn(A, B) -> C + 'static,
    ) -> Computed<C>
    where
        A: Clone + 'static,
        B: Clone + 'static,
        C: Clone + PartialEq + 'static,
    {
        let (a, b) = (a.clone(), b.clone());
        self.computed(move |_| f(a.get(), b.get()))
    }

    /// Create a writable derived value backed by `get` and `set`.
    pub fn writable<T, G, S>(&self, get: G, set: S) -> WritableComputed<T>
    where
        T: Clone + PartialEq + 'static,
        G: Fn(&Runtime) -> T + 'static,
        S: Fn(&Runtime, T) + 'static,
    {
        WritableComputed {
            computed: self.computed(get),
            set: Rc::new(set),
        }
    }

    /// Register a cleanup callback for the currently evaluating effect or
    /// computed. Panics when called outside a reactive observer.
    ///
    /// Cleanups run before each rerun and when the effect is disposed.
    pub fn on_cleanup(&self, cleanup: impl FnOnce() + 'static) {
        self.register_cleanup(Box::new(cleanup));
    }
}
