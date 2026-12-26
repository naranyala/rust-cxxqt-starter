//! Single-threaded reactive graph runtime.
//!
//! The runtime is an arena of signal, computed, and effect nodes. It has no Qt
//! dependency and lives on the GUI thread; `Rc`/`RefCell` make it `!Send` and
//! `!Sync` by construction so no lock is ever held across the C++/Rust bridge.
//!
//! Dependency tracking is automatic: reading a `Signal` or `Computed` while a
//! `Computed` or `Effect` is evaluating records an edge. Writes mark downstream
//! computations dirty, recompute affected `Computed` values eagerly, and run
//! `Effect`s once per batch. Equality guards suppress no-op notifications.

use std::any::Any;
use std::cell::{Ref, RefCell, RefMut};
use std::collections::VecDeque;
use std::rc::Rc;

/// Safety valve for accidental effect -> signal -> effect cycles.
const MAX_FLUSH_STEPS: usize = 10_000;

/// Internal node identifier (arena index).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct NodeId(u64);

impl NodeId {
    fn index(self) -> usize {
        self.0 as usize
    }
}

/// Opaque identifier for a signal node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SignalId(pub(crate) NodeId);

/// Opaque identifier for a computed node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ComputedId(pub(crate) NodeId);

/// Opaque identifier for an effect node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EffectId(pub(crate) NodeId);

/// Public category of a node in [`Runtime::describe`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Signal,
    Computed,
    Effect,
}

/// Diagnostic snapshot of a single node in the reactive graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeInfo {
    pub index: usize,
    pub kind: NodeKind,
    pub name: Option<String>,
    pub dependencies: Vec<usize>,
    pub dependents: Vec<usize>,
    pub dirty: bool,
    pub active: bool,
    pub paused: bool,
}

type ComputeFn = Rc<dyn Fn(&Runtime) -> Box<dyn Any>>;
type EqualsFn = Rc<dyn Fn(&dyn Any, &dyn Any) -> bool>;
type EffectFn = Rc<dyn Fn(&Runtime)>;
type CleanupFn = Box<dyn FnOnce()>;

pub(crate) fn default_equals<T: PartialEq + 'static>() -> EqualsFn {
    Rc::new(
        |a, b| match (a.downcast_ref::<T>(), b.downcast_ref::<T>()) {
            (Some(a), Some(b)) => a == b,
            _ => false,
        },
    )
}

pub(crate) fn typed_equals<T: 'static>(equals: impl Fn(&T, &T) -> bool + 'static) -> EqualsFn {
    Rc::new(
        move |a, b| match (a.downcast_ref::<T>(), b.downcast_ref::<T>()) {
            (Some(a), Some(b)) => equals(a, b),
            _ => false,
        },
    )
}

enum NodeKindData {
    Signal {
        value: Rc<dyn Any>,
        equals: EqualsFn,
    },
    Computed {
        value: Option<Rc<dyn Any>>,
        dirty: bool,
        compute: ComputeFn,
        equals: EqualsFn,
    },
    Effect {
        run: EffectFn,
        active: bool,
        paused: bool,
    },
}

struct Node {
    kind: NodeKindData,
    name: Option<String>,
    dependencies: Vec<NodeId>,
    dependents: Vec<NodeId>,
    cleanups: Vec<CleanupFn>,
}

impl Node {
    fn new(kind: NodeKindData) -> Self {
        Self {
            kind,
            name: None,
            dependencies: Vec::new(),
            dependents: Vec::new(),
            cleanups: Vec::new(),
        }
    }
}

#[derive(Default)]
pub(crate) struct Inner {
    nodes: Vec<Node>,
    observer_stack: Vec<NodeId>,
    computing: Vec<NodeId>,
    batch_depth: usize,
    flushing: bool,
    recompute_queue: VecDeque<NodeId>,
    effect_queue: VecDeque<NodeId>,
    scheduled_effects: VecDeque<NodeId>,
    batches: usize,
}

impl Inner {
    fn register_dependency(&mut self, dep: NodeId, observer: NodeId) {
        if !self.nodes[dep.index()].dependents.contains(&observer) {
            self.nodes[dep.index()].dependents.push(observer);
        }
        if !self.nodes[observer.index()].dependencies.contains(&dep) {
            self.nodes[observer.index()].dependencies.push(dep);
        }
    }

    fn clear_dependencies(&mut self, observer: NodeId) {
        let deps = std::mem::take(&mut self.nodes[observer.index()].dependencies);
        for dep in deps {
            self.nodes[dep.index()]
                .dependents
                .retain(|&id| id != observer);
        }
    }

    fn schedule_effect(&mut self, id: NodeId) {
        if self.is_active_effect(id) && !self.scheduled_effects.contains(&id) {
            self.scheduled_effects.push_back(id);
            self.effect_queue.push_back(id);
        }
    }

    fn schedule_recompute(&mut self, id: NodeId) {
        if !self.recompute_queue.contains(&id) {
            self.recompute_queue.push_back(id);
        }
    }

    fn clear_pending(&mut self) {
        self.recompute_queue.clear();
        self.effect_queue.clear();
        self.scheduled_effects.clear();
    }

    fn is_computed(&self, id: NodeId) -> bool {
        matches!(self.nodes[id.index()].kind, NodeKindData::Computed { .. })
    }

    fn is_dirty_computed(&self, id: NodeId) -> bool {
        matches!(
            self.nodes[id.index()].kind,
            NodeKindData::Computed { dirty: true, .. }
        )
    }

    fn is_active_effect(&self, id: NodeId) -> bool {
        matches!(
            self.nodes[id.index()].kind,
            NodeKindData::Effect {
                active: true,
                paused: false,
                ..
            }
        )
    }
}

/// Snapshot of graph size and batch count (useful for diagnostics/demos).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuntimeStats {
    pub signals: usize,
    pub computed: usize,
    pub effects: usize,
    pub edges: usize,
    pub batches: usize,
}

/// A handle to a single-threaded reactive graph.
///
/// Cloneable with `Rc` semantics; all clones share the same node arena.
/// Because it owns an `Rc`, it is `!Send` and `!Sync`.
#[derive(Clone, Default)]
pub struct Runtime {
    pub(crate) inner: Rc<RefCell<Inner>>,
}

impl Runtime {
    /// Create an empty reactive runtime.
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn inner(&self) -> Ref<'_, Inner> {
        self.inner.borrow()
    }

    pub(crate) fn inner_mut(&self) -> RefMut<'_, Inner> {
        self.inner.borrow_mut()
    }

    fn add_node(&self, kind: NodeKindData) -> NodeId {
        let mut inner = self.inner_mut();
        let id = NodeId(inner.nodes.len() as u64);
        inner.nodes.push(Node::new(kind));
        id
    }

    pub(crate) fn set_name(&self, id: NodeId, name: String) {
        self.inner_mut().nodes[id.index()].name = Some(name);
    }

    pub(crate) fn add_effect(&self, run: EffectFn) -> EffectId {
        EffectId(self.add_node(NodeKindData::Effect {
            run,
            active: true,
            paused: false,
        }))
    }

    pub(crate) fn add_signal<T: 'static>(&self, value: T, equals: EqualsFn) -> SignalId {
        SignalId(self.add_node(NodeKindData::Signal {
            value: Rc::new(value),
            equals,
        }))
    }

    pub(crate) fn add_computed<T, F>(&self, compute: F, equals: EqualsFn) -> ComputedId
    where
        T: 'static,
        F: Fn(&Runtime) -> T + 'static,
    {
        let compute: ComputeFn = Rc::new(move |rt| Box::new(compute(rt)) as Box<dyn Any>);
        ComputedId(self.add_node(NodeKindData::Computed {
            value: None,
            dirty: true,
            compute,
            equals,
        }))
    }

    /// Coalesce multiple signal writes into a single propagation/effect pass.
    ///
    /// Nested batches are supported; effects flush when the outermost batch
    /// finishes normally. If the closure panics, pending work is discarded to
    /// avoid running effects during unwinding.
    pub fn batch<R>(&self, f: impl FnOnce() -> R) -> R {
        self.batch_with(true, f)
    }

    fn batch_with<R>(&self, count: bool, f: impl FnOnce() -> R) -> R {
        self.inner_mut().batch_depth += 1;
        let guard = BatchGuard {
            rt: self.clone(),
            completed: false,
            count,
        };
        let result = f();
        guard.complete();
        result
    }

    /// Read a signal or (lazily if needed) a computed value, registering the
    /// current observer as a dependent.
    pub(crate) fn get_value<T: Clone + 'static>(&self, id: NodeId) -> T {
        let value = self.get_untracked(id);
        let observer = self.inner().observer_stack.last().copied();
        if let Some(observer) = observer {
            self.inner_mut().register_dependency(id, observer);
        }
        value
    }

    /// Read a value without registering a dependency (used by `Signal::update`,
    /// `peek`, and `Runtime::untracked`, so writing to an output signal inside
    /// an effect cannot self-subscribe).
    pub(crate) fn get_untracked<T: Clone + 'static>(&self, id: NodeId) -> T {
        if self.inner().is_computed(id) {
            self.recompute_computed(id);
        }
        let inner = self.inner();
        let node = &inner.nodes[id.index()];
        let any = match &node.kind {
            NodeKindData::Signal { value, .. } => value.as_ref(),
            NodeKindData::Computed {
                value: Some(value), ..
            } => value.as_ref(),
            _ => unreachable!("computed value was not initialized"),
        };
        any.downcast_ref::<T>()
            .expect("reactive node read with the wrong type")
            .clone()
    }

    /// Write a signal value. Returns `true` only when the node's equality guard
    /// considers it a change.
    pub(crate) fn set_signal<T: 'static>(&self, id: NodeId, value: T) -> bool {
        let value: Rc<dyn Any> = Rc::new(value);
        let equals = {
            let inner = self.inner();
            let NodeKindData::Signal { equals, .. } = &inner.nodes[id.index()].kind else {
                unreachable!("signal handle points to a non-signal node");
            };
            Rc::clone(equals)
        };
        let changed = {
            let mut inner = self.inner_mut();
            let node = &mut inner.nodes[id.index()];
            let NodeKindData::Signal { value: current, .. } = &mut node.kind else {
                unreachable!("signal handle points to a non-signal node");
            };
            if equals(current.as_ref(), value.as_ref()) {
                false
            } else {
                *current = value;
                true
            }
        };
        if changed {
            self.on_value_changed(id);
        }
        changed
    }

    /// Recompute a dirty computed node; returns `true` if its value changed.
    pub(crate) fn recompute_computed(&self, id: NodeId) -> bool {
        let dirty = self.inner().is_dirty_computed(id);
        if !dirty {
            return false;
        }
        assert!(
            !self.inner().computing.contains(&id),
            "reactive cycle detected while recomputing a computed node"
        );

        let compute = {
            let mut inner = self.inner_mut();
            inner.clear_dependencies(id);
            inner.computing.push(id);
            inner.observer_stack.push(id);
            let NodeKindData::Computed { compute, .. } = &inner.nodes[id.index()].kind else {
                unreachable!();
            };
            Rc::clone(compute)
        };
        let guard = ComputeGuard {
            rt: self.clone(),
            id,
        };
        self.run_cleanups(id);
        let new_value = compute(self);
        let changed = {
            let mut inner = self.inner_mut();
            let node = &mut inner.nodes[id.index()];
            let NodeKindData::Computed {
                value,
                dirty,
                equals,
                ..
            } = &mut node.kind
            else {
                unreachable!();
            };
            *dirty = false;
            match value.as_ref() {
                Some(old) if equals(new_value.as_ref(), old.as_ref()) => false,
                _ => {
                    *value = Some(Rc::from(new_value));
                    true
                }
            }
        };
        // Pop the observer stack before propagating/flushing so downstream
        // effects cannot inherit this computed's observer frame.
        drop(guard);
        if changed {
            self.on_value_changed(id);
        }
        changed
    }

    /// A signal or computed produced a new value: mark downstream computed
    /// nodes dirty, schedule effects that directly observe `id`, and flush if idle.
    ///
    /// Effects downstream of a computed are scheduled only if that computed
    /// actually produces a new value during its own recomputation.
    fn on_value_changed(&self, id: NodeId) {
        {
            let mut inner = self.inner_mut();
            let mut stack = vec![id];
            while let Some(changed) = stack.pop() {
                let dependents = inner.nodes[changed.index()].dependents.clone();
                for dep in dependents {
                    match &mut inner.nodes[dep.index()].kind {
                        NodeKindData::Computed { dirty, .. } => {
                            if !*dirty {
                                *dirty = true;
                                inner.schedule_recompute(dep);
                                stack.push(dep);
                            }
                        }
                        NodeKindData::Effect { .. } if changed == id => {
                            inner.schedule_effect(dep);
                        }
                        NodeKindData::Effect { .. } => {}
                        NodeKindData::Signal { .. } => unreachable!("signal cannot observe a node"),
                    }
                }
            }
        }
        if Self::can_flush_now(&self.inner()) {
            self.flush();
        }
    }

    pub(crate) fn run_effect_initial(&self, id: NodeId) {
        let run = {
            let mut inner = self.inner_mut();
            inner.clear_dependencies(id);
            inner.observer_stack.push(id);
            let NodeKindData::Effect { run, .. } = &inner.nodes[id.index()].kind else {
                unreachable!();
            };
            Rc::clone(run)
        };
        self.batch_with(false, || {
            let guard = ComputeGuard {
                rt: self.clone(),
                id,
            };
            self.run_cleanups(id);
            run(self);
            drop(guard);
        });
    }

    pub(crate) fn dispose_effect(&self, id: NodeId) {
        let mut inner = self.inner_mut();
        inner.clear_dependencies(id);
        inner.scheduled_effects.retain(|&n| n != id);
        inner.effect_queue.retain(|&n| n != id);
        if let NodeKindData::Effect { active, .. } = &mut inner.nodes[id.index()].kind {
            *active = false;
        }
        drop(inner);
        self.run_cleanups(id);
    }

    pub(crate) fn pause_effect(&self, id: NodeId) {
        let mut inner = self.inner_mut();
        inner.scheduled_effects.retain(|&n| n != id);
        inner.effect_queue.retain(|&n| n != id);
        if let NodeKindData::Effect { paused, .. } = &mut inner.nodes[id.index()].kind {
            *paused = true;
        }
    }

    pub(crate) fn resume_effect(&self, id: NodeId) {
        if let NodeKindData::Effect {
            active: true,
            paused,
            ..
        } = &mut self.inner_mut().nodes[id.index()].kind
        {
            *paused = false;
        }
    }

    pub(crate) fn is_paused_effect(&self, id: NodeId) -> bool {
        matches!(
            self.inner().nodes[id.index()].kind,
            NodeKindData::Effect { paused: true, .. }
        )
    }

    pub(crate) fn is_active_effect(&self, id: NodeId) -> bool {
        self.inner().is_active_effect(id)
    }

    /// Register a cleanup callback for the currently evaluating effect or
    /// computed. Cleanups run before each rerun and on `Effect::dispose`.
    pub(crate) fn register_cleanup(&self, cleanup: CleanupFn) {
        let observer = self.inner().observer_stack.last().copied();
        let Some(observer) = observer else {
            drop(cleanup);
            panic!("on_cleanup must be called inside an effect or computed");
        };
        self.inner_mut().nodes[observer.index()]
            .cleanups
            .push(cleanup);
    }

    fn run_cleanups(&self, id: NodeId) {
        let cleanups = std::mem::take(&mut self.inner_mut().nodes[id.index()].cleanups);
        for cleanup in cleanups {
            cleanup();
        }
    }

    fn can_flush_now(inner: &Inner) -> bool {
        inner.batch_depth == 0 && !inner.flushing && inner.computing.is_empty()
    }

    /// Propagate pending changes and run affected effects until quiescent.
    pub fn flush(&self) {
        if self.inner().flushing {
            return;
        }
        self.inner_mut().flushing = true;
        let guard = FlushGuard { rt: self.clone() };
        let mut steps = 0;
        loop {
            steps += 1;
            assert!(
                steps <= MAX_FLUSH_STEPS,
                "reactive flush exceeded {MAX_FLUSH_STEPS} steps (effect cycle?)"
            );

            enum Work {
                Recompute(NodeId),
                Effect(NodeId),
            }
            let work = {
                let mut inner = self.inner_mut();
                if let Some(id) = inner.recompute_queue.pop_front() {
                    Some(Work::Recompute(id))
                } else if let Some(id) = inner.effect_queue.pop_front() {
                    inner.scheduled_effects.retain(|&n| n != id);
                    Some(Work::Effect(id))
                } else {
                    None
                }
            };
            let Some(work) = work else { break };

            match work {
                Work::Recompute(id) => {
                    if self.inner().is_dirty_computed(id) {
                        self.recompute_computed(id);
                    }
                }
                Work::Effect(id) => {
                    if !self.inner().is_active_effect(id) {
                        continue;
                    }
                    let run = {
                        let mut inner = self.inner_mut();
                        inner.clear_dependencies(id);
                        inner.observer_stack.push(id);
                        let NodeKindData::Effect { run, .. } = &inner.nodes[id.index()].kind else {
                            unreachable!();
                        };
                        Rc::clone(run)
                    };
                    let effect_guard = ComputeGuard {
                        rt: self.clone(),
                        id,
                    };
                    self.run_cleanups(id);
                    run(self);
                    drop(effect_guard);
                }
            }
        }
        drop(guard);
    }

    /// Run `f` with dependency tracking temporarily disabled.
    ///
    /// Reads inside `f` do not subscribe the active observer; the observer
    /// stack is restored even if `f` panics.
    pub fn untracked<R>(&self, f: impl FnOnce() -> R) -> R {
        let saved = std::mem::take(&mut self.inner_mut().observer_stack);
        let guard = UntrackedGuard {
            rt: self.clone(),
            saved,
        };
        let result = f();
        drop(guard);
        result
    }

    /// Run `f` and roll back signal values and graph nodes if `f` panics.
    ///
    /// On rollback, computed nodes are marked dirty, cleanups and pending work
    /// are discarded, and the observer/batch stacks are reset so the runtime
    /// remains usable. Handles created inside a failed transaction are
    /// invalidated. Returns `std::thread::Result<R>` (the panic payload on
    /// failure).
    pub fn transaction<R>(&self, f: impl FnOnce() -> R) -> std::thread::Result<R> {
        let (node_count, snapshot) = {
            let inner = self.inner();
            let values = inner
                .nodes
                .iter()
                .enumerate()
                .filter_map(|(index, node)| match &node.kind {
                    NodeKindData::Signal { value, .. } => {
                        Some((NodeId(index as u64), Rc::clone(value)))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            (inner.nodes.len(), values)
        };
        // A transaction is atomic: writes coalesce and effects flush only on
        // commit; a panic discards pending work before rolling back.
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.batch_with(false, f)));
        if result.is_err() {
            let mut inner = self.inner_mut();
            for index in node_count..inner.nodes.len() {
                let deps = std::mem::take(&mut inner.nodes[index].dependencies);
                let removed = NodeId(index as u64);
                for dep in deps {
                    inner.nodes[dep.index()]
                        .dependents
                        .retain(|&id| id != removed);
                }
            }
            inner.nodes.truncate(node_count);
            for (id, value) in snapshot {
                if let NodeKindData::Signal { value: current, .. } =
                    &mut inner.nodes[id.index()].kind
                {
                    *current = value;
                }
            }
            for node in &mut inner.nodes {
                if let NodeKindData::Computed { dirty, .. } = &mut node.kind {
                    *dirty = true;
                }
                node.cleanups.clear();
            }
            inner.clear_pending();
            inner.observer_stack.clear();
            inner.computing.clear();
            inner.batch_depth = 0;
            inner.flushing = false;
        }
        result
    }

    /// Graph statistics for diagnostics and demos.
    pub fn stats(&self) -> RuntimeStats {
        let inner = self.inner();
        let mut stats = RuntimeStats {
            batches: inner.batches,
            ..RuntimeStats::default()
        };
        for node in &inner.nodes {
            match node.kind {
                NodeKindData::Signal { .. } => stats.signals += 1,
                NodeKindData::Computed { .. } => stats.computed += 1,
                NodeKindData::Effect { .. } => stats.effects += 1,
            }
            stats.edges += node.dependencies.len();
        }
        stats
    }

    /// Detailed, node-by-node description of the graph (for debugging/UI).
    pub fn describe(&self) -> Vec<NodeInfo> {
        let inner = self.inner();
        inner
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let (kind, dirty, active, paused) = match &node.kind {
                    NodeKindData::Signal { .. } => (NodeKind::Signal, false, true, false),
                    NodeKindData::Computed { dirty, .. } => {
                        (NodeKind::Computed, *dirty, true, false)
                    }
                    NodeKindData::Effect { active, paused, .. } => {
                        (NodeKind::Effect, false, *active, *paused)
                    }
                };
                NodeInfo {
                    index,
                    kind,
                    name: node.name.clone(),
                    dependencies: node.dependencies.iter().map(|id| id.index()).collect(),
                    dependents: node.dependents.iter().map(|id| id.index()).collect(),
                    dirty,
                    active,
                    paused,
                }
            })
            .collect()
    }
}

/// Pops the observer/computing stack; marks computed dirty on panic.
struct ComputeGuard {
    rt: Runtime,
    id: NodeId,
}

impl Drop for ComputeGuard {
    fn drop(&mut self) {
        let mut inner = self.rt.inner_mut();
        inner.observer_stack.pop();
        inner.computing.pop();
        if std::thread::panicking()
            && inner.is_computed(self.id)
            && let NodeKindData::Computed { dirty, .. } = &mut inner.nodes[self.id.index()].kind
        {
            *dirty = true;
        }
    }
}

/// Ends a batch and flushes pending work when the outermost batch completes.
struct BatchGuard {
    rt: Runtime,
    completed: bool,
    count: bool,
}

impl BatchGuard {
    fn complete(mut self) {
        self.completed = true;
    }
}

impl Drop for BatchGuard {
    fn drop(&mut self) {
        let mut inner = self.rt.inner_mut();
        inner.batch_depth = inner.batch_depth.saturating_sub(1);
        if inner.batch_depth == 0 {
            if self.count {
                inner.batches += 1;
            }
            if self.completed {
                drop(inner);
                self.rt.flush();
            } else if !inner.flushing {
                inner.clear_pending();
            }
        }
    }
}

/// Restores the observer stack after `Runtime::untracked`, including on panic.
struct UntrackedGuard {
    rt: Runtime,
    saved: Vec<NodeId>,
}

impl Drop for UntrackedGuard {
    fn drop(&mut self) {
        self.rt.inner_mut().observer_stack = std::mem::take(&mut self.saved);
    }
}

/// Ensures the flushing flag is always cleared and pending work discarded on panic.
struct FlushGuard {
    rt: Runtime,
}

impl Drop for FlushGuard {
    fn drop(&mut self) {
        let mut inner = self.rt.inner_mut();
        inner.flushing = false;
        if std::thread::panicking() {
            inner.clear_pending();
            inner.observer_stack.clear();
            inner.computing.clear();
            inner.batch_depth = 0;
        }
    }
}
