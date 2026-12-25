//! Implements the core build system for the query-based compiler
//!
//! Our implementation is inspired by the verifying step traces described in
//! the [Build systems à la carte: Theory and practice] paper. However, the
//! implementation has two key differences: we only retain the latest step
//! trace for any given query; and more significantly, we use structural
//! equality instead of hashing to compare cached and fresh values.
//!
//! Unlike traditional phase-based compilation, query-based compilers are
//! designed to have its intermediate states be observed directly using a
//! convenient API.
//!
//! The build system is designed to be pure and hermetic—the current state of
//! the workspace e.g. file contents are stored in-memory to make dependency
//! tracking easier to manage.
//!
//! Our implementation also borrows a few techniques used by [salsa] such as
//! using global query lock for ordering query reads and input writes, and
//! future-promise-based work deduplication. These techniques enable parallel
//! computation with cancellation and work deduplication!
//!
//! [Build systems à la carte: Theory and practice]: https://www.cambridge.org/core/journals/journal-of-functional-programming/article/build-systems-a-la-carte-theory-and-practice/097CE52C750E69BD16B78C318754C7A4
//! [salsa]: https://github.com/salsa-rs/salsa

mod graph;
mod promise;

use std::cell::RefCell;
use std::hash::{BuildHasher, Hash};
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use building_types::{
    ModuleFiles, ModuleNameId, ModuleNameInterner, QueryError, QueryKey, QueryProxy, QueryResult,
};
use checking::{CheckedInterface, CheckedModule};
use documenting::DocumentedModule;
use files::{FileId, ForeignFileCandidates, ForeignFileId};
use foreign_javascript::{ForeignModule, ForeignValidation};
use graph::SnapshotGraph;
use indexing::{IndexedInterface, IndexedModule};
use line_index::LineIndex;
use lowering::{GroupedModule, LoweredInterface, LoweredModule};
use parking_lot::{ArcRwLockReadGuard, Mutex, RawRwLock, RwLock, RwLockUpgradableReadGuard};
use parsing::FullParsedModule;
use promise::{Future, Promise, Resolution};
use resolving::{ExportedModule, ResolvedModule};
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use stabilizing::StabilizedModule;
use thread_local::ThreadLocal;

#[derive(Debug, Clone, Copy)]
struct Trace {
    /// Timestamp of when the query was last called.
    built: usize,
    /// Timestamp of when the query was last recomputed.
    changed: usize,
}

#[derive(Debug, Default)]
enum DerivedState<T> {
    #[default]
    NotComputed,
    InProgress {
        id: SnapshotId,
        waiters: Mutex<Vec<Waiter<T>>>,
    },
    Computed {
        computed: T,
        trace: Trace,
        dependencies: Arc<[QueryKey]>,
    },
}

impl<T> DerivedState<T> {
    fn in_progress(id: SnapshotId) -> DerivedState<T> {
        DerivedState::InProgress { id, waiters: Mutex::default() }
    }
}

impl<T: Clone> DerivedState<T> {
    fn fork(&self) -> DerivedState<T> {
        match self {
            DerivedState::Computed { computed, trace, dependencies } => DerivedState::Computed {
                computed: T::clone(computed),
                trace: *trace,
                dependencies: Arc::clone(dependencies),
            },
            DerivedState::NotComputed => DerivedState::NotComputed,
            DerivedState::InProgress { .. } => {
                unreachable!("invariant violated: forked during a query")
            }
        }
    }
}

#[derive(Debug)]
struct Waiter<T> {
    id: SnapshotId,
    promise: Promise<T>,
}

#[derive(Debug, Clone)]
struct InputState<T> {
    value: T,
    changed: usize,
}

const SHARDS: usize = 16;
const SHARD_MASK: usize = SHARDS - 1;

/// A [`SHARDS`]-way sharded [`FxHashMap`] with individual [`RwLock`].
struct Shards<K, V> {
    inner: [RwLock<FxHashMap<K, V>>; SHARDS],
}

impl<K, V> Default for Shards<K, V> {
    fn default() -> Shards<K, V> {
        Shards { inner: std::array::from_fn(|_| RwLock::new(FxHashMap::default())) }
    }
}

impl<K, V> Shards<K, V>
where
    K: Hash,
{
    fn shard(&self, key: &K) -> &RwLock<FxHashMap<K, V>> {
        let hash = FxBuildHasher.hash_one(key);
        &self.inner[(hash as usize) & SHARD_MASK]
    }

    fn remove(&self, key: &K) -> Option<V>
    where
        K: Eq,
    {
        self.shard(key).write().remove(key)
    }
}

impl<K, V> Shards<K, V>
where
    K: Copy + Hash + Eq,
{
    fn fork(&self, fork: impl Fn(&V) -> V) -> Shards<K, V> {
        let inner = self.inner.each_ref().map(|shard| {
            let shard = shard.read();
            RwLock::new(shard.iter().map(|(&key, value)| (key, fork(value))).collect())
        });
        Shards { inner }
    }
}

impl<K, V> Shards<K, V>
where
    K: Send + 'static,
    V: Send + 'static,
{
    fn drop_in(&mut self, scope: &rayon::Scope<'_>) {
        for shard in &mut self.inner {
            let shard = std::mem::take(shard.get_mut());
            scope.spawn(move |_| drop(shard));
        }
    }
}

#[derive(Default)]
struct Slot<V> {
    inner: RwLock<V>,
}

impl<V> Slot<V>
where
    V: Default + Send + 'static,
{
    fn drop_in(&mut self, scope: &rayon::Scope<'_>) {
        let value = std::mem::take(self.inner.get_mut());
        scope.spawn(move |_| drop(value));
    }
}

trait DerivedTable<K, V> {
    type Entries: DerivedEntries<K, V>;

    fn entries(&self, key: &K) -> &RwLock<Self::Entries>;
}

trait DerivedEntries<K, V> {
    fn get(&self, key: &K) -> Option<&DerivedState<V>>;

    fn get_mut(&mut self, key: &K) -> Option<&mut DerivedState<V>>;

    fn insert(&mut self, key: K, state: DerivedState<V>);

    fn remove(&mut self, key: &K) -> Option<DerivedState<V>>;
}

impl<K, V> DerivedTable<K, V> for Shards<K, DerivedState<V>>
where
    K: Hash + Eq,
{
    type Entries = FxHashMap<K, DerivedState<V>>;

    fn entries(&self, key: &K) -> &RwLock<FxHashMap<K, DerivedState<V>>> {
        self.shard(key)
    }
}

impl<K, V> DerivedEntries<K, V> for FxHashMap<K, DerivedState<V>>
where
    K: Hash + Eq,
{
    fn get(&self, key: &K) -> Option<&DerivedState<V>> {
        FxHashMap::get(self, key)
    }

    fn get_mut(&mut self, key: &K) -> Option<&mut DerivedState<V>> {
        FxHashMap::get_mut(self, key)
    }

    fn insert(&mut self, key: K, state: DerivedState<V>) {
        FxHashMap::insert(self, key, state);
    }

    fn remove(&mut self, key: &K) -> Option<DerivedState<V>> {
        FxHashMap::remove(self, key)
    }
}

impl<V> DerivedTable<(), V> for Slot<DerivedState<V>> {
    type Entries = DerivedState<V>;

    fn entries(&self, _: &()) -> &RwLock<DerivedState<V>> {
        &self.inner
    }
}

impl<V> DerivedEntries<(), V> for DerivedState<V> {
    fn get(&self, _: &()) -> Option<&DerivedState<V>> {
        match self {
            DerivedState::NotComputed => None,
            state => Some(state),
        }
    }

    fn get_mut(&mut self, _: &()) -> Option<&mut DerivedState<V>> {
        match self {
            DerivedState::NotComputed => None,
            state => Some(state),
        }
    }

    fn insert(&mut self, _: (), state: DerivedState<V>) {
        *self = state;
    }

    fn remove(&mut self, _: &()) -> Option<DerivedState<V>> {
        match std::mem::take(self) {
            DerivedState::NotComputed => None,
            state => Some(state),
        }
    }
}

#[derive(Default)]
struct InputStorage {
    content: Shards<FileId, InputState<Arc<str>>>,
    foreign: Shards<FileId, InputState<ForeignFileCandidates>>,
    foreign_content: Shards<ForeignFileId, InputState<Arc<str>>>,
    module: Shards<ModuleNameId, InputState<ModuleFiles>>,
}

#[derive(Default)]
struct DerivedStorage {
    line_index: Shards<FileId, DerivedState<Arc<LineIndex>>>,
    foreign_module: Shards<ForeignFileId, DerivedState<Option<Arc<ForeignModule>>>>,
    foreign_validation: Shards<FileId, DerivedState<Arc<ForeignValidation>>>,
    parsed: Shards<FileId, DerivedState<FullParsedModule>>,
    stabilized: Shards<FileId, DerivedState<Arc<StabilizedModule>>>,
    indexed: Shards<FileId, DerivedState<Arc<IndexedModule>>>,
    indexed_interface: Shards<FileId, DerivedState<Arc<IndexedInterface>>>,
    lowered: Shards<FileId, DerivedState<Arc<LoweredModule>>>,
    lowered_interface: Shards<FileId, DerivedState<Arc<LoweredInterface>>>,
    grouped: Shards<FileId, DerivedState<Arc<GroupedModule>>>,
    resolved: Shards<FileId, DerivedState<Arc<ResolvedModule>>>,
    exported: Shards<FileId, DerivedState<Arc<ExportedModule>>>,
    bracketed: Shards<FileId, DerivedState<Arc<sugar::Bracketed>>>,
    sectioned: Shards<FileId, DerivedState<Arc<sugar::Sectioned>>>,
    checked_core: Slot<DerivedState<Arc<checking::CheckedCore>>>,
    checked: Shards<FileId, DerivedState<Arc<CheckedModule>>>,
    checked_interface: Shards<FileId, DerivedState<Arc<CheckedInterface>>>,
    frontend_errors: Shards<FileId, DerivedState<bool>>,
    documented: Shards<FileId, DerivedState<Arc<DocumentedModule>>>,
    functional_core: Slot<DerivedState<Arc<functional::FunctionalCore>>>,
    functional:
        Shards<FileId, DerivedState<functional::ModuleResult<Arc<functional::tree::Module>>>>,
    javascript: Shards<FileId, DerivedState<javascript::ModuleResult<Arc<javascript::Module>>>>,
    source_map: Shards<FileId, DerivedState<javascript::ModuleResult<javascript::SourceMap>>>,
}

impl DerivedStorage {
    fn fork(&self) -> DerivedStorage {
        DerivedStorage {
            line_index: self.line_index.fork(DerivedState::fork),
            foreign_module: self.foreign_module.fork(DerivedState::fork),
            foreign_validation: self.foreign_validation.fork(DerivedState::fork),
            parsed: self.parsed.fork(DerivedState::fork),
            stabilized: self.stabilized.fork(DerivedState::fork),
            indexed: self.indexed.fork(DerivedState::fork),
            indexed_interface: self.indexed_interface.fork(DerivedState::fork),
            lowered: self.lowered.fork(DerivedState::fork),
            lowered_interface: self.lowered_interface.fork(DerivedState::fork),
            grouped: self.grouped.fork(DerivedState::fork),
            resolved: self.resolved.fork(DerivedState::fork),
            exported: self.exported.fork(DerivedState::fork),
            bracketed: self.bracketed.fork(DerivedState::fork),
            sectioned: self.sectioned.fork(DerivedState::fork),
            checked_core: Slot { inner: RwLock::new(self.checked_core.inner.read().fork()) },
            checked: self.checked.fork(DerivedState::fork),
            checked_interface: self.checked_interface.fork(DerivedState::fork),
            frontend_errors: self.frontend_errors.fork(DerivedState::fork),
            documented: self.documented.fork(DerivedState::fork),
            functional_core: Slot { inner: RwLock::new(self.functional_core.inner.read().fork()) },
            functional: self.functional.fork(DerivedState::fork),
            javascript: self.javascript.fork(DerivedState::fork),
            source_map: self.source_map.fork(DerivedState::fork),
        }
    }
}

impl Drop for DerivedStorage {
    fn drop(&mut self) {
        // Derived values are trees of many small allocations; releasing every
        // module's values on one thread dominates teardown of a large build.
        rayon::scope(|scope| {
            let DerivedStorage {
                line_index,
                foreign_module,
                foreign_validation,
                parsed,
                stabilized,
                indexed,
                indexed_interface,
                lowered,
                lowered_interface,
                grouped,
                resolved,
                exported,
                bracketed,
                sectioned,
                checked_core,
                checked,
                checked_interface,
                frontend_errors,
                documented,
                functional_core,
                functional,
                javascript,
                source_map,
            } = self;
            line_index.drop_in(scope);
            foreign_module.drop_in(scope);
            foreign_validation.drop_in(scope);
            parsed.drop_in(scope);
            stabilized.drop_in(scope);
            indexed.drop_in(scope);
            indexed_interface.drop_in(scope);
            lowered.drop_in(scope);
            lowered_interface.drop_in(scope);
            grouped.drop_in(scope);
            resolved.drop_in(scope);
            exported.drop_in(scope);
            bracketed.drop_in(scope);
            sectioned.drop_in(scope);
            checked_core.drop_in(scope);
            checked.drop_in(scope);
            checked_interface.drop_in(scope);
            frontend_errors.drop_in(scope);
            documented.drop_in(scope);
            functional_core.drop_in(scope);
            functional.drop_in(scope);
            javascript.drop_in(scope);
            source_map.drop_in(scope);
        });
    }
}

#[derive(Default)]
struct InternedStorage {
    module: ModuleNameInterner,
    checking: checking::CoreInterners,
}

fn query_references_file(query: QueryKey, file_id: FileId) -> bool {
    match query {
        QueryKey::Content(id)
        | QueryKey::LineIndex(id)
        | QueryKey::Foreign(id)
        | QueryKey::ForeignValidation(id)
        | QueryKey::Parsed(id)
        | QueryKey::Stabilized(id)
        | QueryKey::Indexed(id)
        | QueryKey::IndexedInterface(id)
        | QueryKey::Lowered(id)
        | QueryKey::LoweredInterface(id)
        | QueryKey::Grouped(id)
        | QueryKey::Resolved(id)
        | QueryKey::Exported(id)
        | QueryKey::Bracketed(id)
        | QueryKey::Sectioned(id)
        | QueryKey::Checked(id)
        | QueryKey::CheckedInterface(id)
        | QueryKey::FrontendErrors(id)
        | QueryKey::Documented(id)
        | QueryKey::Functional(id)
        | QueryKey::JavaScript(id)
        | QueryKey::SourceMap(id) => id == file_id,
        QueryKey::ForeignContent(_)
        | QueryKey::ForeignModule(_)
        | QueryKey::Module(_)
        | QueryKey::CheckedCore
        | QueryKey::FunctionalCore => false,
    }
}

fn computed_trace<K, V, Table>(table: &Table, key: &K) -> Option<Trace>
where
    Table: DerivedTable<K, V>,
{
    let entries = table.entries(key).read();
    match entries.get(key) {
        Some(DerivedState::Computed { trace, .. }) => Some(*trace),
        _ => None,
    }
}

fn state_references_removed_file<T>(
    state: &DerivedState<T>,
    file_id: FileId,
    removed_modules: &FxHashSet<ModuleNameId>,
) -> bool {
    let DerivedState::Computed { dependencies, .. } = state else {
        return false;
    };
    let mut dependencies = dependencies.iter();
    dependencies.any(|dependency| {
        query_references_file(*dependency, file_id)
            || matches!(dependency, QueryKey::Module(module) if removed_modules.contains(module))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct SnapshotId(u32);

#[derive(Default)]
struct GlobalState {
    /// An atomic token that determines if query execution had been cancelled.
    cancelled: AtomicBool,
    /// A global read-write lock for enforcing the order of reads and writes.
    query_lock: Arc<RwLock<()>>,
    /// A counter that tracks the current revision of the query engine.
    revision: AtomicUsize,
    /// A counter that tracks the next [`SnapshotId`],
    snapshot: AtomicU32,
    /// A graph that tracks dependencies between [`SnapshotId`]
    graph: Mutex<SnapshotGraph>,
}

impl GlobalState {
    fn next_snapshot(&self) -> SnapshotId {
        SnapshotId(self.snapshot.fetch_add(1, Ordering::Relaxed))
    }
}

#[derive(Default)]
struct LocalState {
    inner: ThreadLocal<RefCell<LocalStateInner>>,
}

impl LocalState {
    fn with_query<T>(&self, query: QueryKey, f: impl FnOnce(&RefCell<LocalStateInner>) -> T) -> T {
        let local = self.inner.get_or_default();
        {
            let mut inner = local.borrow_mut();
            if let Some(parent) = inner.frames.last_mut() {
                parent.record(query);
            }
            inner.frames.push(QueryFrame::new(query));
        }
        let result = f(local);
        {
            let mut inner = local.borrow_mut();
            let frame = inner.frames.pop().expect("invariant violated: expected query frame");
            debug_assert_eq!(frame.query, query);
        }
        result
    }

    fn with_dependency(&self, dependency: QueryKey) {
        let mut inner = self.inner.get_or_default().borrow_mut();
        if let Some(frame) = inner.frames.last_mut() {
            frame.record(dependency);
        }
    }

    fn with_unavailable_dependency(&self, error: &QueryError) {
        let mut inner = self.inner.get_or_default().borrow_mut();
        if let Some(frame) = inner.frames.last_mut() {
            frame.record_unavailable(error);
        }
    }

    fn take_unavailable_dependency(local: &RefCell<LocalStateInner>) -> Option<QueryError> {
        let mut inner = local.borrow_mut();
        let frame = inner.frames.last_mut().expect("invariant violated: expected query frame");
        frame.unavailable_dependency.take()
    }

    fn dependencies(local: &RefCell<LocalStateInner>) -> Arc<[QueryKey]> {
        let inner = local.borrow();
        let dependencies = inner
            .frames
            .last()
            .expect("invariant violated: expected query frame")
            .dependencies
            .iter()
            .copied();
        dependencies.collect()
    }

    fn with_verifying<T>(local: &RefCell<LocalStateInner>, verify: impl FnOnce() -> T) -> T {
        LocalState::set_verifying(local, true);
        let result = verify();
        LocalState::set_verifying(local, false);
        result
    }

    fn set_verifying(local: &RefCell<LocalStateInner>, verifying: bool) {
        let mut inner = local.borrow_mut();
        let frame = inner.frames.last_mut().expect("invariant violated: expected query frame");
        frame.verifying = verifying;
    }

    fn is_verifying(local: &RefCell<LocalStateInner>) -> bool {
        let inner = local.borrow();
        inner.frames.iter().any(|frame| frame.verifying)
    }

    fn stack(local: &RefCell<LocalStateInner>) -> Arc<[QueryKey]> {
        let inner = local.borrow();
        let stack = inner.frames.iter().map(|frame| frame.query);
        stack.collect()
    }

    fn mark_in_progress(local: &RefCell<LocalStateInner>) {
        let mut inner = local.borrow_mut();
        let frame = inner.frames.last_mut().expect("invariant violated: expected query frame");
        frame.in_progress = true;
    }

    fn is_in_progress(local: &RefCell<LocalStateInner>) -> bool {
        let inner = local.borrow();
        let frame = inner.frames.last().expect("invariant violated: expected query frame");
        frame.in_progress
    }

    #[cfg(test)]
    fn contains_in_progress(&self, query: QueryKey) -> bool {
        let inner = self.inner.get_or_default().borrow();
        inner.frames.iter().any(|frame| frame.query == query && frame.in_progress)
    }
}

#[derive(Debug, Default)]
struct LocalStateInner {
    frames: Vec<QueryFrame>,
}

#[derive(Debug)]
struct QueryFrame {
    query: QueryKey,
    in_progress: bool,
    verifying: bool,
    dependencies: FxHashSet<QueryKey>,
    unavailable_dependency: Option<QueryError>,
}

impl QueryFrame {
    fn new(query: QueryKey) -> QueryFrame {
        let dependencies = FxHashSet::default();
        QueryFrame {
            query,
            in_progress: false,
            verifying: false,
            dependencies,
            unavailable_dependency: None,
        }
    }

    fn record(&mut self, dependency: QueryKey) {
        if !self.verifying {
            self.dependencies.insert(dependency);
        }
    }

    fn record_unavailable(&mut self, error: &QueryError) {
        if self.verifying || self.unavailable_dependency.is_some() {
            return;
        }
        self.unavailable_dependency = match error {
            QueryError::Unverifiable => Some(QueryError::Unverifiable),
            QueryError::Cancelled => Some(QueryError::Cancelled),
            _ => None,
        };
    }
}

struct QueryControl {
    _guard: Option<ArcRwLockReadGuard<RawRwLock, ()>>,
    id: SnapshotId,
    local: Arc<LocalState>,
    global: Arc<GlobalState>,
}

impl QueryControl {
    fn snapshot(&self) -> QueryControl {
        let _guard = Some(self.global.query_lock.read_arc_recursive());
        let local = Arc::new(LocalState::default());
        let global = Arc::clone(&self.global);
        let id = global.next_snapshot();
        QueryControl { _guard, id, local, global }
    }
}

impl Default for QueryControl {
    fn default() -> QueryControl {
        let _guard = None;
        let local = Arc::new(LocalState::default());
        let global = Arc::new(GlobalState::default());
        let id = global.next_snapshot();
        QueryControl { _guard, id, local, global }
    }
}

#[derive(Default)]
pub struct QueryEngine {
    input: Arc<InputStorage>,
    derived: Arc<DerivedStorage>,
    interned: Arc<InternedStorage>,
    control: QueryControl,
}

impl QueryEngine {
    pub fn fork(&self) -> QueryEngine {
        let _query_lock = self.control.global.query_lock.write();
        let input = Arc::new(InputStorage {
            content: self.input.content.fork(InputState::clone),
            foreign: self.input.foreign.fork(InputState::clone),
            foreign_content: self.input.foreign_content.fork(InputState::clone),
            module: self.input.module.fork(InputState::clone),
        });
        let derived = Arc::new(self.derived.fork());
        let interned = Arc::clone(&self.interned);
        let control = QueryControl::default();
        let revision = self.control.global.revision.load(Ordering::Relaxed);
        control.global.revision.store(revision, Ordering::Relaxed);
        QueryEngine { input, derived, interned, control }
    }

    /// Creates a snapshot of the [`QueryEngine`].
    ///
    /// Snapshots are read locks over the [`QueryEngine`] that must
    /// be sent across threads to perform query execution.
    ///
    /// As with read locks, keeping snapshots alive indefinitely is
    /// a logic error and will cause a deadlock on mutation or on a
    /// [cancellation request].
    ///
    /// [cancellation request]: QueryEngine::request_cancel
    pub fn snapshot(&self) -> QueryEngine {
        let input = self.input.clone();
        let derived = self.derived.clone();
        let interned = self.interned.clone();
        let control = self.control.snapshot();
        QueryEngine { input, derived, interned, control }
    }

    /// Creates a cancellation request for queries.
    ///
    /// Query cancellation is cooperative. A cancellation flag is read
    /// at some point during query execution. This function also waits
    /// for all snapshots to be dropped, as in the expected consequence
    /// of cancelling all queries running across all threads.
    pub fn request_cancel(&self) {
        self.control.global.cancelled.store(true, Ordering::Relaxed);
        let _query_lock = self.control.global.query_lock.write();
        self.control.global.cancelled.store(false, Ordering::Relaxed);
    }
}

impl QueryEngine {
    fn query<K, V, Table, TableFn, ComputeFn>(
        &self,
        query: QueryKey,
        key: K,
        table: TableFn,
        compute: ComputeFn,
    ) -> QueryResult<V>
    where
        K: Copy,
        TableFn: Fn(&DerivedStorage) -> &Table,
        Table: DerivedTable<K, V>,
        ComputeFn: Fn(&QueryEngine) -> QueryResult<V>,
        V: Eq + Clone,
    {
        let result = self.control.local.with_query(query, |local| {
            let result = panic::catch_unwind(AssertUnwindSafe(|| {
                self.query_core(key, &table, &compute, local)
            }));
            // If query execution fails at any given point, clean up the state.
            if !matches!(result, Ok(Ok(_))) && LocalState::is_in_progress(local) {
                let entries = table(&self.derived).entries(&key);
                let mut guard = entries.write();
                if let Some(state) = guard.remove(&key) {
                    if let DerivedState::InProgress { id, waiters } = state {
                        let mut waiters = waiters.into_inner();
                        if let Some(heir) = waiters.pop() {
                            self.hand_off_waiter_edges(id, heir.id, &waiters);
                            let waiters = Mutex::new(waiters);
                            guard.insert(key, DerivedState::InProgress { id: heir.id, waiters });
                            drop(guard);
                            heir.promise.transfer();
                        }
                    } else {
                        unreachable!("invariant violated: expected InProgress");
                    }
                }
            }
            result
        });
        if let Ok(Err(error)) = &result {
            self.control.local.with_unavailable_dependency(error);
        }
        result.unwrap_or_else(|payload| panic::resume_unwind(payload))
    }

    /// Fulfills the promises of an [`DerivedState::InProgress`] query and
    /// replaces it with a [`DerivedState::Computed`] result in the store.
    fn fulfill_and_store<K, V, Table, TableFn>(
        &self,
        key: K,
        table: &TableFn,
        computed: V,
        trace: Trace,
        dependencies: Arc<[QueryKey]>,
    ) where
        K: Copy,
        TableFn: Fn(&DerivedStorage) -> &Table,
        Table: DerivedTable<K, V>,
        V: Clone,
    {
        let entries = table(&self.derived).entries(&key);
        let mut guard = entries.write();
        if let Some(state) = guard.remove(&key) {
            if let DerivedState::InProgress { id, waiters } = state {
                let waiters = waiters.into_inner();
                self.remove_waiter_edges(id, &waiters);
                waiters.into_iter().for_each(|waiter| {
                    let computed = V::clone(&computed);
                    waiter.promise.fulfill(computed);
                });
            } else {
                unreachable!("invariant violated: expected InProgress");
            }
        }

        let state = DerivedState::Computed { computed, trace, dependencies };
        guard.insert(key, state);
    }

    fn remove_waiter_edges<T>(&self, to_id: SnapshotId, waiters: &[Waiter<T>]) {
        if waiters.is_empty() {
            return;
        }

        let mut graph = self.control.global.graph.lock();
        for waiter in waiters {
            graph.remove_edge(waiter.id, to_id);
        }
    }

    fn hand_off_waiter_edges<T>(
        &self,
        from_id: SnapshotId,
        heir_id: SnapshotId,
        waiters: &[Waiter<T>],
    ) {
        let mut graph = self.control.global.graph.lock();
        graph.remove_edge(heir_id, from_id);
        for waiter in waiters {
            graph.remove_edge(waiter.id, from_id);
            let added = graph.add_edge(waiter.id, heir_id);
            assert!(added, "invariant violated: heir has no outgoing edge");
        }
    }

    fn compute_core<K, V, Table, TableFn, ComputeFn>(
        &self,
        key: K,
        table: &TableFn,
        compute: &ComputeFn,
        revision: usize,
        previous: Option<(V, Trace)>,
        local: &RefCell<LocalStateInner>,
    ) -> QueryResult<V>
    where
        K: Copy,
        TableFn: Fn(&DerivedStorage) -> &Table,
        Table: DerivedTable<K, V>,
        ComputeFn: Fn(&QueryEngine) -> QueryResult<V>,
        V: Eq + Clone,
    {
        if self.control.global.cancelled.load(Ordering::Relaxed) {
            return Err(QueryError::Cancelled);
        }

        let computed = compute(self)?;

        if let Some(error) = LocalState::take_unavailable_dependency(local) {
            return Err(error);
        }

        // If the computed result is equal to the cached one, the changed
        // timestamp does not need to be updated. Likewise, we also insert
        // the previous value back into the cache. The latter is a niche,
        // but useful optimisation for when V = Arc<T>, since it enables
        // pointer equality.
        match previous {
            Some((previous, trace)) if computed == previous => {
                let trace = Trace { built: revision, changed: trace.changed };
                let dependencies = LocalState::dependencies(local);
                self.fulfill_and_store(key, table, V::clone(&previous), trace, dependencies);
                Ok(previous)
            }
            _ => {
                let trace = Trace { built: revision, changed: revision };
                let dependencies = LocalState::dependencies(local);
                self.fulfill_and_store(key, table, V::clone(&computed), trace, dependencies);
                Ok(computed)
            }
        }
    }

    /// Verifies the given dependencies, returning the timestamp of the latest
    /// change. Dependencies already verified in the current revision are read
    /// from their traces, and the others are executed.
    fn verify_core(&self, dependencies: &[QueryKey], revision: usize) -> QueryResult<usize> {
        let mut latest = 0;

        macro_rules! input_changed {
            ($field:ident, $key:expr) => {{
                let shard = self.input.$field.shard($key).read();
                if let Some(InputState { changed, .. }) = shard.get($key) {
                    latest = latest.max(*changed);
                }
            }};
        }

        macro_rules! derived_changed {
            ($field:ident) => {
                derived_changed!($field, &(), self.$field())
            };
            ($field:ident, $key:expr) => {
                derived_changed!($field, $key, self.$field(*$key))
            };
            ($field:ident, $key:expr, $query:expr) => {{
                let trace = match computed_trace(&self.derived.$field, $key) {
                    Some(trace) if trace.built == revision => Some(trace),
                    _ => {
                        let _ = $query?;
                        computed_trace(&self.derived.$field, $key)
                    }
                };
                if let Some(trace) = trace {
                    latest = latest.max(trace.changed);
                }
            }};
        }

        for dependency in dependencies {
            match dependency {
                QueryKey::Content(k) => input_changed!(content, k),
                QueryKey::LineIndex(k) => derived_changed!(line_index, k),
                QueryKey::Foreign(k) => input_changed!(foreign, k),
                QueryKey::ForeignContent(k) => input_changed!(foreign_content, k),
                QueryKey::ForeignModule(k) => derived_changed!(foreign_module, k),
                QueryKey::ForeignValidation(k) => derived_changed!(foreign_validation, k),
                QueryKey::Module(k) => input_changed!(module, k),
                QueryKey::Parsed(k) => derived_changed!(parsed, k),
                QueryKey::Stabilized(k) => derived_changed!(stabilized, k),
                QueryKey::Indexed(k) => derived_changed!(indexed, k),
                QueryKey::IndexedInterface(k) => derived_changed!(indexed_interface, k),
                QueryKey::Lowered(k) => derived_changed!(lowered, k),
                QueryKey::LoweredInterface(k) => derived_changed!(lowered_interface, k),
                QueryKey::Grouped(k) => derived_changed!(grouped, k),
                QueryKey::Resolved(k) => derived_changed!(resolved, k),
                QueryKey::Exported(k) => derived_changed!(exported, k),
                QueryKey::Bracketed(k) => derived_changed!(bracketed, k),
                QueryKey::Sectioned(k) => derived_changed!(sectioned, k),
                QueryKey::CheckedCore => derived_changed!(checked_core),
                QueryKey::Checked(k) => derived_changed!(checked, k),
                QueryKey::CheckedInterface(k) => derived_changed!(checked_interface, k),
                QueryKey::FrontendErrors(k) => derived_changed!(frontend_errors, k),
                QueryKey::Documented(k) => derived_changed!(documented, k),
                QueryKey::FunctionalCore => derived_changed!(functional_core),
                QueryKey::Functional(k) => derived_changed!(functional, k),
                QueryKey::JavaScript(k) => derived_changed!(javascript, k),
                QueryKey::SourceMap(k) => derived_changed!(source_map, k),
            }
        }

        Ok(latest)
    }

    fn create_future<T>(
        &self,
        to_id: SnapshotId,
        waiters: &Mutex<Vec<Waiter<T>>>,
        local: &RefCell<LocalStateInner>,
    ) -> QueryResult<Future<T>> {
        if LocalState::is_verifying(local) {
            return Err(QueryError::Unverifiable);
        }

        {
            let mut graph = self.control.global.graph.lock();
            let stack = LocalState::stack(local);
            if !graph.add_edge(self.control.id, to_id) {
                return Err(QueryError::Cycle { stack });
            }
        }

        let (future, promise) = Future::new();
        let waiter = Waiter { id: self.control.id, promise };
        waiters.lock().push(waiter);
        Ok(future)
    }

    fn wait_core<K, V, Table, TableFn, ComputeFn>(
        &self,
        key: K,
        table: &TableFn,
        compute: &ComputeFn,
        revision: usize,
        future: Future<V>,
        local: &RefCell<LocalStateInner>,
    ) -> QueryResult<V>
    where
        K: Copy,
        TableFn: Fn(&DerivedStorage) -> &Table,
        Table: DerivedTable<K, V>,
        ComputeFn: Fn(&QueryEngine) -> QueryResult<V>,
        V: Eq + Clone,
    {
        match future.wait() {
            Resolution::Fulfilled(computed) => Ok(computed),
            Resolution::Transferred => {
                LocalState::mark_in_progress(local);
                self.compute_core(key, table, compute, revision, None, local)
            }
            Resolution::Abandoned => Err(QueryError::Cancelled),
        }
    }

    fn query_core<K, V, Table, TableFn, ComputeFn>(
        &self,
        key: K,
        table: &TableFn,
        compute: &ComputeFn,
        local: &RefCell<LocalStateInner>,
    ) -> QueryResult<V>
    where
        K: Copy,
        TableFn: Fn(&DerivedStorage) -> &Table,
        Table: DerivedTable<K, V>,
        ComputeFn: Fn(&QueryEngine) -> QueryResult<V>,
        V: Eq + Clone,
    {
        if self.control.global.cancelled.load(Ordering::Relaxed) {
            return Err(QueryError::Cancelled);
        }

        let revision = self.control.global.revision.load(Ordering::Relaxed);
        let entries = table(&self.derived).entries(&key);

        // Certain query states can be checked with only a read lock, and this
        // is an extremely useful optimisation because it allows threads to
        // skip their turn on acquiring an upgradable read lock.
        //
        // For computed queries, we can skip dependency verification if the
        // cached value was built during the current revision.
        //
        // For in-progress queries, we can simply push to the internally mutable
        // vector of waiters and then wait on the future.
        let stale = {
            let guard = entries.read();
            match guard.get(&key).unwrap_or(&DerivedState::NotComputed) {
                DerivedState::Computed { computed, trace, .. } if trace.built == revision => {
                    return Ok(V::clone(computed));
                }
                DerivedState::InProgress { id, waiters } => {
                    let future = self.create_future(*id, waiters, local)?;

                    // Remember that Future::wait blocks the current thread!
                    drop(guard);

                    return self.wait_core(key, table, compute, revision, future, local);
                }
                DerivedState::Computed { trace, dependencies, .. } => {
                    Some((trace.built, Arc::clone(dependencies)))
                }
                DerivedState::NotComputed => None,
            }
        };

        let unchanged = match stale {
            Some((built, dependencies)) => {
                let verify = || self.verify_core(&dependencies, revision);
                match LocalState::with_verifying(local, verify) {
                    Ok(latest) => built >= latest,
                    Err(QueryError::Unverifiable) => false,
                    Err(error) => return Err(error),
                }
            }
            None => false,
        };

        // Instead of a write lock, we use an upgradable read lock for two reasons:
        // we want to ensure that only a single thread can observe the NotComputed
        // state for any given query while allowing read locks to be acquired for
        // the optimisation above.
        {
            let guard = entries.upgradable_read();
            match guard.get(&key).unwrap_or(&DerivedState::NotComputed) {
                DerivedState::NotComputed => {
                    // At the end of this block, threads waiting to acquire the
                    // upgradable read lock should read that the query is InProgress.
                    {
                        let mut guard = RwLockUpgradableReadGuard::upgrade(guard);
                        guard.insert(key, DerivedState::in_progress(self.control.id));
                        LocalState::mark_in_progress(local);
                    }

                    self.compute_core(key, table, compute, revision, None, local)
                }
                DerivedState::InProgress { id, waiters } => {
                    let future = self.create_future(*id, waiters, local)?;

                    // Remember that Future::wait blocks the current thread!
                    drop(guard);

                    self.wait_core(key, table, compute, revision, future, local)
                }
                DerivedState::Computed { computed, trace, .. } => {
                    let computed = V::clone(computed);
                    let trace = *trace;

                    // If the cached value was built during the current revision
                    // we can skip dependency verification entirely. This is also
                    // checked at the start of the query_core with a read lock.
                    if trace.built == revision {
                        return Ok(computed);
                    }

                    // If the cached value was built more recently the the
                    // latest change, we can update its built timestamp to
                    // the current revision. This allows the query to hit
                    // the fastest path if it's called in the same revision.
                    if unchanged {
                        if self.control.global.cancelled.load(Ordering::Relaxed) {
                            return Err(QueryError::Cancelled);
                        }
                        let mut guard = RwLockUpgradableReadGuard::upgrade(guard);
                        let Some(DerivedState::Computed { trace, .. }) = guard.get_mut(&key) else {
                            unreachable!("invariant violated: expected Computed");
                        };
                        trace.built = revision;
                        return Ok(computed);
                    }

                    // Same as NotComputed, see comment above.
                    {
                        let mut guard = RwLockUpgradableReadGuard::upgrade(guard);
                        guard.insert(key, DerivedState::in_progress(self.control.id));
                        LocalState::mark_in_progress(local);
                    }

                    self.compute_core(key, table, compute, revision, Some((computed, trace)), local)
                }
            }
        }
    }

    fn set_input<K, V, F>(&self, key: K, shards: F, value: V)
    where
        K: Hash + Eq + Copy,
        F: FnOnce(&InputStorage) -> &Shards<K, InputState<V>>,
        V: Eq,
    {
        let shard = shards(&self.input).shard(&key);
        {
            let guard = shard.read();
            if guard.get(&key).is_some_and(|state| state.value == value) {
                return;
            }
        }

        self.set_input_transaction(key, shard, value);
    }

    fn set_input_transaction<K, V>(
        &self,
        key: K,
        shard: &RwLock<FxHashMap<K, InputState<V>>>,
        value: V,
    ) where
        K: Hash + Eq + Copy,
        V: Eq,
    {
        self.control.global.cancelled.store(true, Ordering::Relaxed);
        let _query_lock = self.control.global.query_lock.write();

        let mut guard = shard.write();
        if guard.get(&key).is_some_and(|state| state.value == value) {
            self.control.global.cancelled.store(false, Ordering::Relaxed);
            return;
        }

        let changed = self.control.global.revision.fetch_add(1, Ordering::Relaxed);
        let state = InputState { value, changed: changed + 1 };
        guard.insert(key, state);

        self.control.global.cancelled.store(false, Ordering::Relaxed);
    }

    fn get_input<K, V, F>(&self, query: QueryKey, key: K, shards: F) -> Option<V>
    where
        K: Hash + Eq,
        F: FnOnce(&InputStorage) -> &Shards<K, InputState<V>>,
        V: Clone,
    {
        self.read_input(query, key, shards, V::clone)
    }

    fn read_input<K, V, F, R>(
        &self,
        query: QueryKey,
        key: K,
        shards: F,
        read: impl FnOnce(&V) -> R,
    ) -> Option<R>
    where
        K: Hash + Eq,
        F: FnOnce(&InputStorage) -> &Shards<K, InputState<V>>,
    {
        self.control.local.with_dependency(query);
        let shard = shards(&self.input).shard(&key);
        let guard = shard.read();
        guard.get(&key).map(|state| read(&state.value))
    }
}

impl QueryEngine {
    pub fn set_content(&self, id: FileId, content: impl Into<Arc<str>>) {
        self.set_input(id, |input| &input.content, content.into());
    }

    pub fn content(&self, id: FileId) -> QueryResult<Arc<str>> {
        self.get_input(QueryKey::Content(id), id, |input| &input.content)
            .ok_or(QueryError::MissingContent { file_id: id })
    }

    pub fn line_index(&self, id: FileId) -> QueryResult<Arc<LineIndex>> {
        self.query(
            QueryKey::LineIndex(id),
            id,
            |derived| &derived.line_index,
            |this| {
                let content = this.content(id)?;
                Ok(Arc::new(LineIndex::new(&content)))
            },
        )
    }

    fn remove_file_queries<T>(
        &self,
        file_id: FileId,
        removed_modules: &FxHashSet<ModuleNameId>,
        queries: &Shards<FileId, DerivedState<T>>,
    ) {
        for shard in &queries.inner {
            let mut queries = shard.write();
            let removed_query_file_ids = queries.iter().filter_map(|(query_file_id, state)| {
                let remove = matches!(state, DerivedState::InProgress { .. })
                    || *query_file_id == file_id
                    || state_references_removed_file(state, file_id, removed_modules);
                remove.then_some(*query_file_id)
            });
            let removed_query_file_ids = removed_query_file_ids.collect::<Vec<_>>();
            for query_file_id in removed_query_file_ids {
                let state = queries
                    .remove(&query_file_id)
                    .expect("invariant violated: expected removable query state");
                self.discard_query_state(state);
            }
        }
    }

    fn remove_core_query<T>(
        &self,
        file_id: FileId,
        removed_modules: &FxHashSet<ModuleNameId>,
        query: &Slot<DerivedState<T>>,
    ) {
        let mut state = query.inner.write();
        let remove = matches!(*state, DerivedState::InProgress { .. })
            || state_references_removed_file(&state, file_id, removed_modules);
        if remove {
            let state = std::mem::take(&mut *state);
            self.discard_query_state(state);
        }
    }

    fn discard_query_state<T>(&self, state: DerivedState<T>) {
        if let DerivedState::InProgress { id, waiters } = state {
            let waiters = waiters.into_inner();
            self.remove_waiter_edges(id, &waiters);
        }
    }

    pub fn remove_file(&self, file_id: FileId) {
        self.control.global.cancelled.store(true, Ordering::Relaxed);
        let _query_lock = self.control.global.query_lock.write();

        let changed = self.control.global.revision.fetch_add(1, Ordering::Relaxed) + 1;
        self.input.content.remove(&file_id);
        self.input.foreign.remove(&file_id);

        let mut removed_modules = FxHashSet::default();
        for shard in &self.input.module.inner {
            let mut modules = shard.write();
            modules.retain(|module, state| {
                if !state.value.remove(file_id) {
                    return true;
                }
                if !state.value.is_empty() {
                    state.changed = changed;
                    return true;
                }
                removed_modules.insert(*module);
                false
            });
        }

        macro_rules! remove_file_queries {
            ($($field:ident),* $(,)?) => {
                $(self.remove_file_queries(file_id, &removed_modules, &self.derived.$field);)*
            };
        }
        remove_file_queries!(
            line_index,
            foreign_validation,
            parsed,
            stabilized,
            indexed,
            indexed_interface,
            lowered,
            lowered_interface,
            grouped,
            resolved,
            exported,
            bracketed,
            sectioned,
            checked,
            checked_interface,
            frontend_errors,
            documented,
            functional,
            javascript,
            source_map,
        );

        self.remove_core_query(file_id, &removed_modules, &self.derived.checked_core);
        self.remove_core_query(file_id, &removed_modules, &self.derived.functional_core);

        self.control.global.cancelled.store(false, Ordering::Relaxed);
    }

    pub fn set_foreign_content(&self, id: ForeignFileId, content: impl Into<Arc<str>>) {
        self.set_input(id, |input| &input.foreign_content, content.into());
    }

    pub fn foreign_content(&self, id: ForeignFileId) -> Option<Arc<str>> {
        self.get_input(QueryKey::ForeignContent(id), id, |input| &input.foreign_content)
    }

    pub fn set_foreign_file(&self, source_id: FileId, foreign_id: ForeignFileId) {
        let mut candidates = self.foreign_files(source_id);
        candidates.insert(foreign_id);
        self.set_input(source_id, |input| &input.foreign, candidates);
    }

    pub fn remove_foreign_file(&self, foreign_id: ForeignFileId) {
        self.control.global.cancelled.store(true, Ordering::Relaxed);
        let _query_lock = self.control.global.query_lock.write();

        let changed = self.control.global.revision.fetch_add(1, Ordering::Relaxed) + 1;
        for shard in &self.input.foreign.inner {
            let mut associations = shard.write();
            for state in associations.values_mut() {
                if state.value.remove(foreign_id) {
                    state.changed = changed;
                }
            }
        }

        self.input.foreign_content.remove(&foreign_id);
        self.derived.foreign_module.remove(&foreign_id);
        let dependency = QueryKey::ForeignModule(foreign_id);
        for shard in &self.derived.foreign_validation.inner {
            let mut validations = shard.write();
            validations.retain(|_, state| {
                let DerivedState::Computed { dependencies, .. } = state else {
                    return true;
                };
                !dependencies.contains(&dependency)
            });
        }

        self.control.global.cancelled.store(false, Ordering::Relaxed);
    }

    pub fn foreign_file(&self, source_id: FileId) -> Option<ForeignFileId> {
        self.foreign_files(source_id).unique()
    }

    pub fn foreign_files(&self, source_id: FileId) -> ForeignFileCandidates {
        self.get_input(QueryKey::Foreign(source_id), source_id, |input| &input.foreign)
            .unwrap_or_default()
    }

    pub fn foreign_module(&self, id: ForeignFileId) -> QueryResult<Option<Arc<ForeignModule>>> {
        self.query(
            QueryKey::ForeignModule(id),
            id,
            |derived| &derived.foreign_module,
            |this| {
                let module = this
                    .foreign_content(id)
                    .map(|content| Arc::new(foreign_javascript::parse_module(id.kind(), &content)));
                Ok(module)
            },
        )
    }

    pub fn foreign_validation(&self, id: FileId) -> QueryResult<Arc<ForeignValidation>> {
        self.query(
            QueryKey::ForeignValidation(id),
            id,
            |derived| &derived.foreign_validation,
            |this| {
                let indexed = this.indexed(id)?;
                let candidates = this.foreign_files(id);
                let foreign = if let Some(foreign_id) = candidates.unique() {
                    this.foreign_module(foreign_id)?
                } else {
                    None
                };
                let validation =
                    foreign_javascript::validate_module(&indexed, candidates, foreign.as_deref());
                Ok(Arc::new(validation))
            },
        )
    }

    /// Registers `file_id` as a declaration of the module `name`, alongside any
    /// other file that already declares it.
    pub fn insert_module_file(&self, name: &str, file_id: FileId) {
        let id = self.interned.module.intern(name);
        let mut files = self.module_files_input(id);
        files.insert(file_id);
        self.set_input(id, |input| &input.module, files);
    }

    pub fn remove_module_file(&self, name: &str, file_id: FileId) {
        let Some(id) = self.interned.module.lookup(name) else {
            return;
        };
        let mut files = self.module_files_input(id);
        if files.remove(file_id) {
            self.set_input(id, |input| &input.module, files);
        }
    }

    pub fn module_file(&self, name: &str) -> Option<FileId> {
        let id = self.interned.module.intern(name);
        self.read_input(QueryKey::Module(id), id, |input| &input.module, ModuleFiles::primary)
            .flatten()
    }

    pub fn module_files(&self, name: &str) -> ModuleFiles {
        let id = self.interned.module.intern(name);
        self.module_files_input(id)
    }

    fn module_files_input(&self, id: ModuleNameId) -> ModuleFiles {
        self.get_input(QueryKey::Module(id), id, |input| &input.module).unwrap_or_default()
    }

    pub fn parsed(&self, id: FileId) -> QueryResult<FullParsedModule> {
        self.query(
            QueryKey::Parsed(id),
            id,
            |derived| &derived.parsed,
            |this| {
                let content = this.content(id)?;

                let lexed = lexing::lex(&content);
                let tokens = lexing::layout(&lexed);
                let parsed = parsing::parse(&lexed, &tokens);

                Ok(parsed)
            },
        )
    }

    pub fn stabilized(&self, id: FileId) -> QueryResult<Arc<StabilizedModule>> {
        self.query(
            QueryKey::Stabilized(id),
            id,
            |derived| &derived.stabilized,
            |this| {
                let (parsed, _) = this.parsed(id)?;
                let node = parsed.syntax_node();
                Ok(Arc::new(stabilizing::stabilize_module(&node)))
            },
        )
    }

    pub fn indexed(&self, id: FileId) -> QueryResult<Arc<IndexedModule>> {
        self.query(
            QueryKey::Indexed(id),
            id,
            |derived| &derived.indexed,
            |this| {
                let content = this.content(id)?;
                let (parsed, _) = this.parsed(id)?;
                let stabilized = this.stabilized(id)?;

                let module = parsed.cst();
                let indexed = indexing::index_module(&content, &module, &stabilized);

                Ok(Arc::new(indexed))
            },
        )
    }

    pub fn indexed_interface(&self, id: FileId) -> QueryResult<Arc<IndexedInterface>> {
        self.query(
            QueryKey::IndexedInterface(id),
            id,
            |derived| &derived.indexed_interface,
            |this| Ok(Arc::new(IndexedInterface::new(&*this.indexed(id)?))),
        )
    }

    pub fn lowered(&self, id: FileId) -> QueryResult<Arc<LoweredModule>> {
        self.query(
            QueryKey::Lowered(id),
            id,
            |derived| &derived.lowered,
            |this| {
                let content = this.content(id)?;
                let (parsed, _) = this.parsed(id)?;

                let prim = {
                    let prim_id = this.prim_id();
                    this.resolved(prim_id)?
                };

                let stabilized = this.stabilized(id)?;
                let indexed = this.indexed(id)?;
                let resolved = this.resolved(id)?;

                let module = parsed.cst();
                let lowered = lowering::lower_module(
                    id,
                    &content,
                    &module,
                    &prim,
                    &stabilized,
                    &indexed,
                    &resolved,
                );

                Ok(Arc::new(lowered))
            },
        )
    }

    pub fn lowered_interface(&self, id: FileId) -> QueryResult<Arc<LoweredInterface>> {
        self.query(
            QueryKey::LoweredInterface(id),
            id,
            |derived| &derived.lowered_interface,
            |this| {
                let lowered = this.lowered(id)?;
                let grouped = this.grouped(id)?;
                Ok(Arc::new(LoweredInterface::new(&lowered, &grouped)))
            },
        )
    }

    pub fn grouped(&self, id: FileId) -> QueryResult<Arc<GroupedModule>> {
        self.query(
            QueryKey::Grouped(id),
            id,
            |derived| &derived.grouped,
            |this| {
                let lowered = this.lowered(id)?;
                let indexed = this.indexed(id)?;
                let groups = lowering::group_module(&indexed, &lowered);
                Ok(Arc::new(groups))
            },
        )
    }

    pub fn resolved(&self, id: FileId) -> QueryResult<Arc<ResolvedModule>> {
        self.query(
            QueryKey::Resolved(id),
            id,
            |derived| &derived.resolved,
            |this| {
                let resolved = resolving::resolve_module(this, id)?;
                Ok(Arc::new(resolved))
            },
        )
    }

    pub fn exported(&self, id: FileId) -> QueryResult<Arc<ExportedModule>> {
        self.query(
            QueryKey::Exported(id),
            id,
            |derived| &derived.exported,
            |this| {
                let resolved = this.resolved(id)?;
                let exported = resolving::export_module(&resolved);
                Ok(Arc::new(exported))
            },
        )
    }

    pub fn bracketed(&self, id: FileId) -> QueryResult<Arc<sugar::Bracketed>> {
        self.query(
            QueryKey::Bracketed(id),
            id,
            |derived| &derived.bracketed,
            |this| {
                let lowered = this.lowered(id)?;
                let bracketed = sugar::bracketed(this, &lowered)?;
                Ok(Arc::new(bracketed))
            },
        )
    }

    pub fn sectioned(&self, id: FileId) -> QueryResult<Arc<sugar::Sectioned>> {
        self.query(
            QueryKey::Sectioned(id),
            id,
            |derived| &derived.sectioned,
            |this| {
                let lowered = this.lowered(id)?;
                let sectioned = sugar::sectioned(&lowered);
                Ok(Arc::new(sectioned))
            },
        )
    }

    pub fn checked_core(&self) -> QueryResult<Arc<checking::CheckedCore>> {
        self.query(
            QueryKey::CheckedCore,
            (),
            |derived| &derived.checked_core,
            |this| {
                let core = checking::CheckedCore::new(this)?;
                Ok(Arc::new(core))
            },
        )
    }

    pub fn checked(&self, id: FileId) -> QueryResult<Arc<CheckedModule>> {
        self.query(
            QueryKey::Checked(id),
            id,
            |derived| &derived.checked,
            |this| {
                let checked = checking::check_module(this, id)?;
                Ok(Arc::new(checked))
            },
        )
    }

    pub fn checked_interface(&self, id: FileId) -> QueryResult<Arc<CheckedInterface>> {
        self.query(
            QueryKey::CheckedInterface(id),
            id,
            |derived| &derived.checked_interface,
            |this| Ok(Arc::clone(&this.checked(id)?.interface)),
        )
    }

    pub fn frontend_errors(&self, id: FileId) -> QueryResult<bool> {
        self.query(
            QueryKey::FrontendErrors(id),
            id,
            |derived| &derived.frontend_errors,
            |this| checking::has_frontend_errors(this, id),
        )
    }

    pub fn functional_core(&self) -> QueryResult<Arc<functional::FunctionalCore>> {
        self.query(
            QueryKey::FunctionalCore,
            (),
            |derived| &derived.functional_core,
            |this| {
                let core = functional::FunctionalCore::new(this)?;
                Ok(Arc::new(core))
            },
        )
    }

    pub fn functional(
        &self,
        id: FileId,
    ) -> QueryResult<functional::ModuleResult<Arc<functional::tree::Module>>> {
        self.query(
            QueryKey::Functional(id),
            id,
            |derived| &derived.functional,
            |this| {
                let converted = functional::convert_module(this, id)?;
                Ok(converted.map(Arc::new))
            },
        )
    }

    pub fn javascript(
        &self,
        id: FileId,
    ) -> QueryResult<javascript::ModuleResult<Arc<javascript::Module>>> {
        self.query(
            QueryKey::JavaScript(id),
            id,
            |derived| &derived.javascript,
            |this| {
                let converted = javascript::convert_module(this, id)?;
                Ok(converted.map(Arc::new))
            },
        )
    }

    pub fn source_map(
        &self,
        id: FileId,
    ) -> QueryResult<javascript::ModuleResult<javascript::SourceMap>> {
        self.query(
            QueryKey::SourceMap(id),
            id,
            |derived| &derived.source_map,
            |this| {
                let module = this.javascript(id)?;
                let (parsed, _) = this.parsed(id)?;
                let stabilized = this.stabilized(id)?;
                let line_index = this.line_index(id)?;
                let root = parsed.syntax_node();
                Ok(module
                    .map(|module| javascript::source_map(&module, &root, &stabilized, &line_index)))
            },
        )
    }

    pub fn documented(&self, id: FileId) -> QueryResult<Arc<DocumentedModule>> {
        self.query(
            QueryKey::Documented(id),
            id,
            |derived| &derived.documented,
            |this| {
                let content = this.content(id)?;
                let (parsed, _) = this.parsed(id)?;
                let stabilized = this.stabilized(id)?;
                let indexed = this.indexed(id)?;
                Ok(documenting::document_module(&content, &parsed, &stabilized, &indexed))
            },
        )
    }
}

impl QueryEngine {
    pub fn prim_id(&self) -> FileId {
        self.module_file("Prim").expect("invariant violated: prim::configure")
    }

    pub fn interner_statistics(&self) -> checking::interners::InternerStatistics {
        self.interned.checking.statistics()
    }
}

impl QueryProxy for QueryEngine {
    type LineIndex = Arc<LineIndex>;

    type Parsed = FullParsedModule;

    type Stabilized = Arc<StabilizedModule>;

    type Indexed = Arc<IndexedModule>;

    type IndexedInterface = Arc<IndexedInterface>;

    type Lowered = Arc<LoweredModule>;

    type LoweredInterface = Arc<LoweredInterface>;

    type Grouped = Arc<GroupedModule>;

    type Resolved = Arc<ResolvedModule>;

    type Exported = Arc<ExportedModule>;

    type Bracketed = Arc<sugar::Bracketed>;

    type Sectioned = Arc<sugar::Sectioned>;

    type CheckedCore = Arc<checking::CheckedCore>;

    type Checked = Arc<checking::CheckedModule>;

    type CheckedInterface = Arc<CheckedInterface>;

    type FunctionalCore = Arc<functional::FunctionalCore>;

    fn content(&self, id: FileId) -> QueryResult<Arc<str>> {
        QueryEngine::content(self, id)
    }

    fn line_index(&self, id: FileId) -> QueryResult<Arc<LineIndex>> {
        QueryEngine::line_index(self, id)
    }

    fn parsed(&self, id: FileId) -> QueryResult<Self::Parsed> {
        QueryEngine::parsed(self, id)
    }

    fn stabilized(&self, id: FileId) -> QueryResult<Self::Stabilized> {
        QueryEngine::stabilized(self, id)
    }

    fn indexed(&self, id: FileId) -> QueryResult<Self::Indexed> {
        QueryEngine::indexed(self, id)
    }

    fn indexed_interface(&self, id: FileId) -> QueryResult<Self::IndexedInterface> {
        QueryEngine::indexed_interface(self, id)
    }

    fn lowered(&self, id: FileId) -> QueryResult<Self::Lowered> {
        QueryEngine::lowered(self, id)
    }

    fn lowered_interface(&self, id: FileId) -> QueryResult<Self::LoweredInterface> {
        QueryEngine::lowered_interface(self, id)
    }

    fn grouped(&self, id: FileId) -> QueryResult<Self::Grouped> {
        QueryEngine::grouped(self, id)
    }

    fn resolved(&self, id: FileId) -> QueryResult<Self::Resolved> {
        QueryEngine::resolved(self, id)
    }

    fn exported(&self, id: FileId) -> QueryResult<Self::Exported> {
        QueryEngine::exported(self, id)
    }

    fn bracketed(&self, id: FileId) -> QueryResult<Self::Bracketed> {
        QueryEngine::bracketed(self, id)
    }

    fn sectioned(&self, id: FileId) -> QueryResult<Self::Sectioned> {
        QueryEngine::sectioned(self, id)
    }

    fn checked_core(&self) -> QueryResult<Arc<checking::CheckedCore>> {
        QueryEngine::checked_core(self)
    }

    fn checked(&self, id: FileId) -> QueryResult<Arc<checking::CheckedModule>> {
        QueryEngine::checked(self, id)
    }

    fn checked_interface(&self, id: FileId) -> QueryResult<Self::CheckedInterface> {
        QueryEngine::checked_interface(self, id)
    }

    fn frontend_errors(&self, id: FileId) -> QueryResult<bool> {
        QueryEngine::frontend_errors(self, id)
    }

    fn functional_core(&self) -> QueryResult<Arc<functional::FunctionalCore>> {
        QueryEngine::functional_core(self)
    }

    fn prim_id(&self) -> FileId {
        QueryEngine::prim_id(self)
    }

    fn module_file(&self, name: &str) -> Option<FileId> {
        QueryEngine::module_file(self, name)
    }

    fn module_files(&self, name: &str) -> ModuleFiles {
        QueryEngine::module_files(self, name)
    }
}

impl functional::ExternalQueries for QueryEngine {
    fn functional(
        &self,
        file_id: FileId,
    ) -> QueryResult<functional::ModuleResult<Arc<functional::tree::Module>>> {
        QueryEngine::functional(self, file_id)
    }
}

impl javascript::ExternalQueries for QueryEngine {
    fn foreign_file(&self, file_id: FileId) -> QueryResult<Option<ForeignFileId>> {
        Ok(QueryEngine::foreign_file(self, file_id))
    }
}

impl javascript::ModuleQueries for QueryEngine {
    fn javascript(
        &self,
        file_id: FileId,
    ) -> QueryResult<javascript::ModuleResult<Arc<javascript::Module>>> {
        QueryEngine::javascript(self, file_id)
    }
}

impl checking::PrettyQueries for QueryEngine {
    #[inline]
    fn lookup_type(&self, id: checking::TypeId) -> &checking::Type {
        self.interned.checking.lookup_type(id)
    }

    #[inline]
    fn lookup_forall_binder(
        &self,
        id: checking::core::ForallBinderId,
    ) -> checking::core::ForallBinder {
        self.interned.checking.lookup_forall_binder(id)
    }

    #[inline]
    fn lookup_row_type(&self, id: checking::core::RowTypeId) -> &checking::core::RowType {
        self.interned.checking.lookup_row_type(id)
    }

    fn lookup_service_set(&self, id: checking::core::ServiceSetId) -> &checking::core::ServiceSet {
        self.interned.checking.lookup_service_set(id)
    }

    #[inline]
    fn lookup_integer(&self, id: checking::core::IntegerId) -> &num_bigint::BigInt {
        self.interned.checking.lookup_integer(id)
    }

    #[inline]
    fn lookup_smol_str(&self, id: checking::core::SmolStrId) -> &smol_str::SmolStr {
        self.interned.checking.lookup_smol_str(id)
    }

    #[inline]
    fn lookup_string_literal(
        &self,
        id: checking::core::StringLiteralId,
    ) -> &lowering::StringLiteral {
        self.interned.checking.lookup_string_literal(id)
    }
}

impl checking::ExternalQueries for QueryEngine {
    fn intern_type(&self, t: checking::Type) -> checking::TypeId {
        self.interned.checking.intern_type(t)
    }

    #[inline]
    fn lookup_type_flags(&self, id: checking::TypeId) -> checking::core::TypeFlags {
        self.interned.checking.lookup_type_flags(id)
    }

    fn intern_forall_binder(
        &self,
        binder: checking::core::ForallBinder,
    ) -> checking::core::ForallBinderId {
        self.interned.checking.intern_forall_binder(binder)
    }

    fn intern_row_type(&self, row: checking::core::RowType) -> checking::core::RowTypeId {
        self.interned.checking.intern_row_type(row)
    }

    fn intern_service_set(&self, set: checking::core::ServiceSet) -> checking::core::ServiceSetId {
        self.interned.checking.intern_service_set(set)
    }

    fn intern_integer(&self, integer: num_bigint::BigInt) -> checking::core::IntegerId {
        self.interned.checking.intern_integer(integer)
    }

    fn intern_smol_str(&self, s: smol_str::SmolStr) -> checking::core::SmolStrId {
        self.interned.checking.intern_smol_str(s)
    }

    fn intern_string_literal(&self, s: lowering::StringLiteral) -> checking::core::StringLiteralId {
        self.interned.checking.intern_string_literal(s)
    }
}

impl resolving::ExternalQueries for QueryEngine {}

impl sugar::ExternalQueries for QueryEngine {}

impl foreign_javascript::ForeignQueries for QueryEngine {
    fn foreign_validation(&self, id: FileId) -> QueryResult<Arc<ForeignValidation>> {
        QueryEngine::foreign_validation(self, id)
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier, mpsc};
    use std::time::Duration;

    use building_types::{QueryError, QueryResult};
    use files::{FileId, Files, ForeignFiles, ForeignSourceKind};
    use foreign_javascript::ForeignError;
    use parking_lot::Mutex;
    use resolving::ResolvedModule;
    use rustc_hash::FxHashSet;

    use crate::prim;

    use super::promise::Future;
    use super::{DerivedState, QueryEngine, QueryKey, SnapshotId, Waiter, computed_trace};

    #[derive(Debug)]
    struct Trace<'a> {
        built: usize,
        changed: usize,
        dependencies: &'a [QueryKey],
    }

    struct ShowTrace<'a, T>(&'a DerivedState<T>);

    impl<'a, T> Debug for ShowTrace<'a, T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match &self.0 {
                DerivedState::NotComputed => write!(f, "NotComputed"),
                DerivedState::InProgress { .. } => write!(f, "InProgress {{ .. }}"),
                DerivedState::Computed { trace, dependencies, .. } => f
                    .debug_struct("Trace")
                    .field("built", &trace.built)
                    .field("changed", &trace.changed)
                    .field("dependencies", dependencies)
                    .finish(),
            }
        }
    }

    impl<'a, 'b, T> PartialEq<Trace<'b>> for ShowTrace<'a, T> {
        fn eq(&self, other: &Trace<'b>) -> bool {
            match self.0 {
                DerivedState::NotComputed => false,
                DerivedState::InProgress { .. } => false,
                DerivedState::Computed { trace, dependencies, .. } => {
                    trace.built == other.built
                        && trace.changed == other.changed
                        && dependencies.len() == other.dependencies.len()
                        && dependencies
                            .iter()
                            .all(|dependency| other.dependencies.contains(dependency))
                }
            }
        }
    }

    #[test]
    fn test_equal_input_write_cost() {
        const SOURCE: FileId = FileId::new(0);
        const QUERY: FileId = FileId::new(1);

        let engine = QueryEngine::default();
        let initial_content: Arc<str> = Arc::from("module Main where\n\nvalue = 42");
        let equal_content: Arc<str> = Arc::from("module Main where\n\nvalue = 42");
        assert!(!Arc::ptr_eq(&initial_content, &equal_content));

        let recomputations = AtomicUsize::new(0);
        let compute = |engine: &QueryEngine| {
            recomputations.fetch_add(1, Ordering::Relaxed);
            engine.content(SOURCE)?;
            engine.parsed(SOURCE)
        };

        engine.set_content(SOURCE, initial_content);
        engine.query(QueryKey::Parsed(QUERY), QUERY, |derived| &derived.parsed, compute).unwrap();

        let revision_before = engine.control.global.revision.load(Ordering::Relaxed);
        let recomputations_before = recomputations.load(Ordering::Relaxed);

        engine.set_content(SOURCE, equal_content);
        engine.query(QueryKey::Parsed(QUERY), QUERY, |derived| &derived.parsed, compute).unwrap();

        let revision_after = engine.control.global.revision.load(Ordering::Relaxed);
        let recomputations_after = recomputations.load(Ordering::Relaxed);
        assert_eq!(
            (revision_after - revision_before, recomputations_after - recomputations_before),
            (0, 0)
        );

        engine.set_content(SOURCE, "module Main where\n\nvalue = 43");
        engine.query(QueryKey::Parsed(QUERY), QUERY, |derived| &derived.parsed, compute).unwrap();

        let revision_after_change = engine.control.global.revision.load(Ordering::Relaxed);
        let recomputations_after_change = recomputations.load(Ordering::Relaxed);
        assert_eq!(
            (
                revision_after_change - revision_after,
                recomputations_after_change - recomputations_after
            ),
            (1, 1)
        );
    }

    #[test]
    fn test_equal_input_write_does_not_cancel_live_snapshot() {
        const SOURCE: FileId = FileId::new(0);

        let engine = QueryEngine::default();
        let initial_content: Arc<str> = Arc::from("module Main where");
        let equal_content: Arc<str> = Arc::from("module Main where");
        assert!(!Arc::ptr_eq(&initial_content, &equal_content));

        engine.set_content(SOURCE, Arc::clone(&initial_content));
        let revision_before = engine.control.global.revision.load(Ordering::Relaxed);
        let snapshot = engine.snapshot();
        engine.set_content(SOURCE, equal_content);
        drop(snapshot);

        let revision_after = engine.control.global.revision.load(Ordering::Relaxed);
        let stored_content = engine.content(SOURCE).unwrap();
        assert_eq!(revision_after, revision_before);
        assert!(!engine.control.global.cancelled.load(Ordering::Relaxed));
        assert!(Arc::ptr_eq(&stored_content, &initial_content));
    }

    #[test]
    fn test_concurrent_input_writes_advance_revision_once() {
        const SOURCE: FileId = FileId::new(0);

        let engine = QueryEngine::default();
        engine.set_content(SOURCE, "module Main where\n\nvalue = 1");

        let revision_before = engine.control.global.revision.load(Ordering::Relaxed);
        let snapshot = engine.snapshot();
        let barrier = Barrier::new(3);
        let updated_a: Arc<str> = Arc::from("module Main where\n\nvalue = 2");
        let updated_b: Arc<str> = Arc::from("module Main where\n\nvalue = 2");
        assert!(!Arc::ptr_eq(&updated_a, &updated_b));

        std::thread::scope(|scope| {
            let setter_a = scope.spawn(|| {
                {
                    let shard = engine.input.content.shard(&SOURCE).read();
                    assert_eq!(
                        shard.get(&SOURCE).unwrap().value.as_ref(),
                        "module Main where\n\nvalue = 1"
                    );
                }
                barrier.wait();
                let shard = engine.input.content.shard(&SOURCE);
                engine.set_input_transaction(SOURCE, shard, updated_a);
            });
            let setter_b = scope.spawn(|| {
                {
                    let shard = engine.input.content.shard(&SOURCE).read();
                    assert_eq!(
                        shard.get(&SOURCE).unwrap().value.as_ref(),
                        "module Main where\n\nvalue = 1"
                    );
                }
                barrier.wait();
                let shard = engine.input.content.shard(&SOURCE);
                engine.set_input_transaction(SOURCE, shard, updated_b);
            });

            barrier.wait();
            drop(snapshot);
            setter_a.join().unwrap();
            setter_b.join().unwrap();
        });

        let revision_after = engine.control.global.revision.load(Ordering::Relaxed);
        let shard = engine.input.content.shard(&SOURCE).read();
        let state = shard.get(&SOURCE).unwrap();
        assert_eq!(revision_after, revision_before + 1);
        assert_eq!(state.changed, revision_after);
        assert_eq!(state.value.as_ref(), "module Main where\n\nvalue = 2");
    }

    #[test]
    fn test_equal_module_input_write_preserves_revision() {
        const MODULE_FILE: FileId = FileId::new(0);
        const DUPLICATE_FILE: FileId = FileId::new(1);

        let engine = QueryEngine::default();
        engine.insert_module_file("Main", MODULE_FILE);

        let module_name = engine.interned.module.lookup("Main").unwrap();
        let changed_before = {
            let shard = engine.input.module.shard(&module_name).read();
            shard.get(&module_name).unwrap().changed
        };
        let revision_before = engine.control.global.revision.load(Ordering::Relaxed);

        engine.insert_module_file("Main", MODULE_FILE);

        let changed_after = {
            let shard = engine.input.module.shard(&module_name).read();
            shard.get(&module_name).unwrap().changed
        };
        let revision_after = engine.control.global.revision.load(Ordering::Relaxed);
        assert_eq!(changed_after, changed_before);
        assert_eq!(revision_after, revision_before);

        engine.insert_module_file("Main", DUPLICATE_FILE);

        let changed_after_duplicate = {
            let shard = engine.input.module.shard(&module_name).read();
            shard.get(&module_name).unwrap().changed
        };
        let revision_after_duplicate = engine.control.global.revision.load(Ordering::Relaxed);
        assert_eq!(changed_after_duplicate, revision_after_duplicate);
        assert_eq!(revision_after_duplicate - revision_after, 1);
    }

    #[test]
    fn test_module_registration_invalidates_unresolved_import() {
        let engine = QueryEngine::default();
        let mut files = Files::default();

        let main = files.insert("Main.purs", "module Main where\n\nimport Library");
        let library = files.insert("Library.purs", "module Library where");

        engine.set_content(main, files.content(main));
        engine.set_content(library, files.content(library));

        let unresolved = engine.resolved(main).unwrap();
        assert!(!unresolved.unqualified.contains_key("Library"));

        engine.insert_module_file("Library", library);

        let resolved = engine.resolved(main).unwrap();
        assert!(resolved.unqualified.contains_key("Library"));
    }

    #[test]
    fn test_duplicate_module_registration_invalidates_resolved() {
        let engine = QueryEngine::default();
        let mut files = Files::default();

        let original = files.insert("Main.purs", "module Main where");
        let duplicate = files.insert("Duplicate.purs", "module Main where");
        engine.set_content(original, files.content(original));
        engine.set_content(duplicate, files.content(duplicate));
        let is_duplicated = |file_id| {
            let resolved = engine.resolved(file_id).unwrap();
            let mut errors = resolved.errors.iter();
            errors.any(|error| matches!(error, resolving::ResolvingError::DuplicateModule { .. }))
        };

        engine.insert_module_file("Main", original);
        assert!(!is_duplicated(original));

        engine.insert_module_file("Main", duplicate);
        assert!(is_duplicated(original));
        assert!(is_duplicated(duplicate));

        engine.remove_file(duplicate);
        assert!(!is_duplicated(original));
        assert_eq!(engine.module_file("Main"), Some(original));
    }

    #[test]
    fn test_remove_module_file() {
        let engine = QueryEngine::default();
        let mut files = Files::default();

        let main = files.insert("Main.purs", "module Main where\n\nimport Old\n\nvalue = imported");
        let library = files.insert("Library.purs", "module Old where\n\nimported = 42");
        let replacement = files.insert("Replacement.purs", "module Old where");

        engine.set_content(main, files.content(main));
        engine.set_content(library, files.content(library));
        engine.set_content(replacement, files.content(replacement));

        engine.insert_module_file("Old", library);

        let resolved = engine.resolved(main).unwrap();
        assert!(resolved.unqualified.contains_key("Old"));

        engine.remove_module_file("Old", library);
        engine.insert_module_file("New", library);

        assert_eq!(engine.module_file("Old"), None);
        assert_eq!(engine.module_file("New"), Some(library));

        let resolved = engine.resolved(main).unwrap();
        assert!(!resolved.unqualified.contains_key("Old"));

        engine.insert_module_file("Old", replacement);
        engine.remove_module_file("Old", library);

        assert_eq!(engine.module_file("Old"), Some(replacement));
    }

    #[test]
    fn test_remove_file() {
        let engine = QueryEngine::default();
        let mut files = Files::default();

        let main = files.insert("Main.purs", "module Main where\n\nimport Library\n\nvalue = life");
        let library = files.insert("Library.purs", "module Library where\n\nlife = 42");
        engine.set_content(main, files.content(main));
        engine.set_content(library, files.content(library));
        engine.insert_module_file("Main", main);
        engine.insert_module_file("Library", library);

        let resolved = engine.resolved(main).unwrap();
        assert!(resolved.unqualified.contains_key("Library"));

        engine.remove_file(library);
        assert_eq!(engine.module_file("Library"), None);
        assert_eq!(engine.parsed(library), Err(QueryError::MissingContent { file_id: library }));

        let resolved = engine.resolved(main).unwrap();
        assert!(!resolved.unqualified.contains_key("Library"));

        assert_eq!(files.remove("Library.purs"), Some(library));
        let replacement = files.insert("Library.purs", "module Library where\n\nlife = 43");
        assert_ne!(replacement, library);
        engine.set_content(replacement, files.content(replacement));
        engine.insert_module_file("Library", replacement);

        let resolved = engine.resolved(main).unwrap();
        assert!(resolved.unqualified.contains_key("Library"));
    }

    #[test]
    fn test_remove_file_discards_in_progress_waiter_edges() {
        let engine = QueryEngine::default();
        let file_id = FileId::new(0);
        engine.set_content(file_id, "module Main where");

        let computing = SnapshotId(1);
        let waiting = SnapshotId(2);
        let (_, promise) = Future::new();
        let waiter = Waiter { id: waiting, promise };
        let state = DerivedState::InProgress { id: computing, waiters: Mutex::new(vec![waiter]) };
        engine.derived.parsed.shard(&file_id).write().insert(file_id, state);
        assert!(engine.control.global.graph.lock().add_edge(waiting, computing));

        engine.remove_file(file_id);

        assert!(engine.control.global.graph.lock().add_edge(computing, waiting));
    }

    #[test]
    fn test_remove_files_discards_query_state() {
        let engine = QueryEngine::default();
        let mut files = Files::default();

        for number in 0..32 {
            let path = format!("Temporary{number}.purs");
            let module_name = format!("Temporary{number}");
            let content = format!("module {module_name} where");
            let file_id = files.insert(path.as_str(), content.as_str());
            engine.set_content(file_id, content);
            engine.insert_module_file(&module_name, file_id);
            engine.parsed(file_id).unwrap();

            engine.remove_file(file_id);
            assert_eq!(files.remove(&path), Some(file_id));
        }

        let content_states = engine.input.content.inner.iter().map(|shard| shard.read().len());
        let module_states = engine.input.module.inner.iter().map(|shard| shard.read().len());
        let parsed_states = engine.derived.parsed.inner.iter().map(|shard| shard.read().len());
        assert_eq!(content_states.sum::<usize>(), 0);
        assert_eq!(module_states.sum::<usize>(), 0);
        assert_eq!(parsed_states.sum::<usize>(), 0);
    }

    #[test]
    fn test_pointer_equality() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main where\n\nlife = 42");
        let content = files.content(id);

        engine.set_content(id, content);
        let index_a = engine.indexed(id).unwrap();
        let index_b = engine.indexed(id).unwrap();
        assert!(Arc::ptr_eq(&index_a, &index_b));

        let id = files.insert("./src/Main.purs", "module Main where\n\nlife = 42\n\n");
        let content = files.content(id);

        engine.set_content(id, content);
        let index_a = engine.indexed(id).unwrap();
        let index_b = engine.indexed(id).unwrap();
        assert!(Arc::ptr_eq(&index_a, &index_b));
    }

    #[test]
    fn test_foreign_inputs() {
        let engine = QueryEngine::default();
        let mut files = Files::default();
        let mut foreign_files = ForeignFiles::default();

        let source = "module Main where\n\nforeign import life :: Int";
        let source_id = files.insert("src/Main.purs", source);
        let first_id = foreign_files.insert(
            ForeignSourceKind::JavaScript,
            "src/Main.js",
            "export const life = 1;",
        );
        let second_id = foreign_files.insert(
            ForeignSourceKind::JavaScript,
            "src/Other.js",
            "export const life = 2;",
        );
        engine.set_content(source_id, source);

        assert_eq!(engine.foreign_file(source_id), None);

        engine.set_foreign_content(first_id, foreign_files.content(first_id));
        engine.set_foreign_file(source_id, first_id);
        assert_eq!(engine.foreign_file(source_id), Some(first_id));
        assert_eq!(engine.foreign_content(first_id).as_deref(), Some("export const life = 1;"));
        assert!(engine.foreign_validation(source_id).unwrap().errors.is_empty());

        engine.set_foreign_content(second_id, foreign_files.content(second_id));
        engine.set_foreign_file(source_id, second_id);
        engine.remove_foreign_file(first_id);
        assert_eq!(engine.foreign_file(source_id), Some(second_id));
        assert_eq!(engine.foreign_content(first_id), None);
        assert_eq!(engine.foreign_module(first_id).unwrap(), None);
        assert!(
            !engine.derived.foreign_validation.shard(&source_id).read().contains_key(&source_id)
        );
        assert!(engine.foreign_validation(source_id).unwrap().errors.is_empty());

        engine.remove_foreign_file(second_id);
        assert_eq!(engine.foreign_file(source_id), None);
        let validation = engine.foreign_validation(source_id).unwrap();
        assert!(matches!(validation.errors.as_ref(), [ForeignError::MissingModule { .. }]));
    }

    #[test]
    fn test_foreign_validation_invalidation() {
        let engine = QueryEngine::default();
        let mut files = Files::default();
        let mut foreign_files = ForeignFiles::default();

        let source_id =
            files.insert("src/Main.purs", "module Main where\n\nforeign import life :: Int");
        engine.set_content(source_id, files.content(source_id));

        let missing_module = engine.foreign_validation(source_id).unwrap();
        assert!(matches!(
            missing_module.errors.as_ref(),
            [ForeignError::MissingModule { name, .. }] if name == "life"
        ));

        let foreign_id = foreign_files.insert(
            ForeignSourceKind::JavaScript,
            "src/Main.js",
            "export const other = 42;",
        );
        engine.set_foreign_content(foreign_id, foreign_files.content(foreign_id));
        engine.set_foreign_file(source_id, foreign_id);

        let missing_implementation = engine.foreign_validation(source_id).unwrap();
        assert!(matches!(
            missing_implementation.errors.as_ref(),
            [ForeignError::MissingImplementation { name, .. }] if name == "life"
        ));

        engine.set_foreign_content(foreign_id, "export const life = 42;");
        let valid = engine.foreign_validation(source_id).unwrap();
        assert!(valid.errors.is_empty());

        engine.set_foreign_content(
            foreign_id,
            "// The implementation changed.\nexport const life = 43;",
        );
        let body_changed = engine.foreign_validation(source_id).unwrap();
        assert!(Arc::ptr_eq(&valid, &body_changed));

        engine.remove_foreign_file(foreign_id);
        assert_eq!(foreign_files.remove("src/Main.js"), Some(foreign_id));

        for number in 0..32 {
            let path = format!("src/Main-{number}.js");
            let foreign_id = foreign_files.insert(
                ForeignSourceKind::JavaScript,
                path.as_str(),
                "export const life = 42;",
            );
            engine.set_foreign_content(foreign_id, foreign_files.content(foreign_id));
            engine.set_foreign_file(source_id, foreign_id);

            let valid = engine.foreign_validation(source_id).unwrap();
            assert!(valid.errors.is_empty());

            engine.remove_foreign_file(foreign_id);
            assert_eq!(foreign_files.remove(&path), Some(foreign_id));
            assert!(
                !engine.input.foreign_content.shard(&foreign_id).read().contains_key(&foreign_id)
            );
            assert!(
                !engine.derived.foreign_module.shard(&foreign_id).read().contains_key(&foreign_id)
            );
            assert!(
                !engine
                    .derived
                    .foreign_validation
                    .shard(&source_id)
                    .read()
                    .contains_key(&source_id)
            );

            let missing_module = engine.foreign_validation(source_id).unwrap();
            assert!(matches!(
                missing_module.errors.as_ref(),
                [ForeignError::MissingModule { name, .. }] if name == "life"
            ));
        }
    }

    #[test]
    fn test_foreign_validation_rejects_javascript_and_jsx_candidates() {
        let engine = QueryEngine::default();
        let mut files = Files::default();
        let mut foreign_files = ForeignFiles::default();

        let source_id =
            files.insert("src/Main.purs", "module Main where\n\nforeign import life :: Int");
        engine.set_content(source_id, files.content(source_id));
        for kind in ForeignSourceKind::ALL {
            let path = format!("src/Main.{}", kind.extension());
            let foreign_id = foreign_files.insert(kind, path, "export const life = 42;");
            engine.set_foreign_content(foreign_id, foreign_files.content(foreign_id));
            engine.set_foreign_file(source_id, foreign_id);
        }

        assert_eq!(engine.foreign_file(source_id), None);
        let validation = engine.foreign_validation(source_id).unwrap();
        assert!(matches!(validation.errors.as_ref(), [ForeignError::AmbiguousModule { .. }]));
    }

    #[test]
    fn test_unparseable_foreign_modules_skip_export_validation() {
        let engine = QueryEngine::default();
        let mut files = Files::default();
        let mut foreign_files = ForeignFiles::default();

        let source = "module Main where\n\nforeign import _null :: Int\nforeign import registerVersionProvider :: Int";
        let source_id = files.insert("src/Main.purs", source);
        engine.set_content(source_id, files.content(source_id));

        let malformed_modules =
            ["export _null = null;", "export const registerVersionProvider u => u;"];
        for (index, content) in malformed_modules.into_iter().enumerate() {
            let path = format!("src/Main-{index}.js");
            let foreign_id = foreign_files.insert(ForeignSourceKind::JavaScript, path, content);
            engine.set_foreign_content(foreign_id, foreign_files.content(foreign_id));
            engine.set_foreign_file(source_id, foreign_id);

            let validation = engine.foreign_validation(source_id).unwrap();
            assert!(!validation.errors.is_empty());
            assert!(
                validation.errors.iter().all(|error| matches!(error, ForeignError::Parse { .. }))
            );
        }
    }

    #[test]
    fn test_backend_queries_cache_and_invalidate() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let main = files.insert("Main.purs", "module Main where\n\nlife = 42");
        engine.set_content(main, files.content(main));
        engine.insert_module_file("Main", main);

        let functional_initial = engine.functional(main).unwrap().unwrap();
        let javascript_initial = engine.javascript(main).unwrap().unwrap();
        let functional_repeated = engine.functional(main).unwrap().unwrap();
        let javascript_repeated = engine.javascript(main).unwrap().unwrap();
        assert!(Arc::ptr_eq(&functional_initial, &functional_repeated));
        assert!(Arc::ptr_eq(&javascript_initial, &javascript_repeated));

        {
            let shard = engine.derived.functional.shard(&main).read();
            let DerivedState::Computed { dependencies, .. } = shard.get(&main).unwrap() else {
                unreachable!("invariant violated: expected computed query");
            };
            assert!(dependencies.contains(&QueryKey::Exported(main)));
            assert!(dependencies.contains(&QueryKey::Indexed(main)));
            assert!(dependencies.contains(&QueryKey::Lowered(main)));
            assert!(dependencies.contains(&QueryKey::Grouped(main)));
            assert!(dependencies.contains(&QueryKey::Checked(main)));
            assert!(dependencies.contains(&QueryKey::FunctionalCore));
        }
        {
            let shard = engine.derived.javascript.shard(&main).read();
            let DerivedState::Computed { dependencies, .. } = shard.get(&main).unwrap() else {
                unreachable!("invariant violated: expected computed query");
            };
            let dependencies = dependencies.iter().copied().collect::<FxHashSet<_>>();
            let expected =
                FxHashSet::from_iter([QueryKey::Functional(main), QueryKey::Foreign(main)]);
            assert_eq!(dependencies, expected);
        }

        let unrelated = files.insert("Unrelated.purs", "module Unrelated where\n\nvalue = 1");
        engine.set_content(unrelated, files.content(unrelated));
        engine.insert_module_file("Unrelated", unrelated);

        let functional_after_unrelated = engine.functional(main).unwrap().unwrap();
        let javascript_after_unrelated = engine.javascript(main).unwrap().unwrap();
        assert!(Arc::ptr_eq(&functional_initial, &functional_after_unrelated));
        assert!(Arc::ptr_eq(&javascript_initial, &javascript_after_unrelated));

        engine.set_content(main, "module Main where\n\nlife = 43");

        let functional_changed = engine.functional(main).unwrap().unwrap();
        let javascript_changed = engine.javascript(main).unwrap().unwrap();
        assert!(!Arc::ptr_eq(&functional_initial, &functional_changed));
        assert!(!Arc::ptr_eq(&javascript_initial, &javascript_changed));
        assert_ne!(functional_initial, functional_changed);
        assert_ne!(javascript_initial, javascript_changed);
    }

    #[test]
    fn test_backend_queries_invalidate_conversion_errors() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let main = files.insert(
            "Main.purs",
            "module Main where\n\nimport Iris.StyleX (Props, Style, props)\n\npartialProps :: Style -> Props\npartialProps = props",
        );
        engine.set_content(main, files.content(main));
        engine.insert_module_file("Main", main);

        let functional_error = engine.functional(main).unwrap().unwrap_err();
        assert!(matches!(functional_error, functional::ModuleError::Unsupported { .. }));

        let javascript_error = engine.javascript(main).unwrap().unwrap_err();
        assert!(matches!(
            javascript_error,
            javascript::ModuleError::Functional(functional::ModuleError::Unsupported { .. })
        ));

        engine.set_content(main, "module Main where\n\nlife = 42");

        engine.functional(main).unwrap().unwrap();
        engine.javascript(main).unwrap().unwrap();
    }

    #[test]
    fn test_source_map_follows_positions_without_regenerating_javascript() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let main = files.insert("Main.purs", "module Main where\n\nlife = 42");
        engine.set_content(main, files.content(main));
        engine.insert_module_file("Main", main);

        let declaration_position = |engine: &QueryEngine| {
            let source_map = engine.source_map(main).unwrap().unwrap();
            source_map.mappings().iter().find_map(|mapping| mapping.source)
        };
        let changed_at = |engine: &QueryEngine| {
            let functional = computed_trace(&engine.derived.functional, &main).unwrap();
            let javascript = computed_trace(&engine.derived.javascript, &main).unwrap();
            let source_map = computed_trace(&engine.derived.source_map, &main).unwrap();
            (functional.changed, javascript.changed, source_map.changed)
        };

        let position_initial = declaration_position(&engine);
        let (functional_initial, javascript_initial, source_map_initial) = changed_at(&engine);
        assert_eq!(position_initial, Some(javascript::Position { line: 2, column: 0 }));

        engine.set_content(main, "module Main where\n\n\n  life = 42");

        let position_moved = declaration_position(&engine);
        let (functional_moved, javascript_moved, source_map_moved) = changed_at(&engine);
        assert_eq!(position_moved, Some(javascript::Position { line: 3, column: 2 }));
        assert_eq!(functional_moved, functional_initial);
        assert_eq!(javascript_moved, javascript_initial);
        assert!(source_map_moved > source_map_initial);
    }

    #[test]
    fn test_checked_core_sharing_and_invalidation() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let main = files.insert(
            "Main.purs",
            "module Main where\n\nimport Data.Eq (class Eq)\n\ndata Value = Value\n\nderive instance Eq Value",
        );
        engine.set_content(main, files.content(main));
        engine.insert_module_file("Main", main);

        let checked_initial = engine.checked(main).unwrap();
        let core_initial = engine.checked_core().unwrap();
        let core_repeated = engine.checked_core().unwrap();
        assert!(Arc::ptr_eq(&core_initial, &core_repeated));

        {
            let snapshot = engine.snapshot();
            let core_snapshot = snapshot.checked_core().unwrap();
            assert!(Arc::ptr_eq(&core_initial, &core_snapshot));
        }

        let unrelated = files.insert("Unrelated.purs", "module Unrelated where\n\nvalue = 2");
        engine.set_content(unrelated, files.content(unrelated));
        engine.insert_module_file("Unrelated", unrelated);

        let core_after_unrelated = engine.checked_core().unwrap();
        let checked_after_unrelated = engine.checked(main).unwrap();
        assert!(Arc::ptr_eq(&core_initial, &core_after_unrelated));
        assert!(Arc::ptr_eq(&checked_initial, &checked_after_unrelated));

        {
            let data_eq_name = engine.interned.module.lookup("Data.Eq").unwrap();
            let unrelated_name = engine.interned.module.lookup("Unrelated").unwrap();
            let state = engine.derived.checked_core.inner.read();
            let DerivedState::Computed { dependencies, .. } = &*state else {
                unreachable!("invariant violated: expected computed query");
            };
            assert!(dependencies.contains(&QueryKey::Module(data_eq_name)));
            assert!(dependencies.contains(&QueryKey::Indexed(core_initial.prim.prim_id)));
            assert!(dependencies.contains(&QueryKey::Resolved(core_initial.prim.prim_id)));
            assert!(!dependencies.contains(&QueryKey::Module(unrelated_name)));
            assert!(!dependencies.contains(&QueryKey::Content(unrelated)));
        }

        let data_eq = files.insert(
            "Data.Eq.purs",
            "module Data.Eq where\n\nclass Eq a where\n  eq :: a -> a -> Boolean",
        );
        engine.set_content(data_eq, files.content(data_eq));
        engine.insert_module_file("Data.Eq", data_eq);

        let core_with_eq = engine.checked_core().unwrap();
        assert!(!Arc::ptr_eq(&core_after_unrelated, &core_with_eq));
        assert!(core_with_eq.known_types.eq.is_some());
        assert!(core_with_eq.known_terms.eq.is_some());

        let checked_with_eq = engine.checked(main).unwrap();
        assert!(!Arc::ptr_eq(&checked_initial, &checked_with_eq));
        assert_ne!(checked_initial, checked_with_eq);

        let checked_trace_with_eq = {
            let shard = engine.derived.checked.shard(&main).read();
            let DerivedState::Computed { trace, dependencies, .. } = shard.get(&main).unwrap()
            else {
                unreachable!("invariant violated: expected computed query");
            };
            assert!(dependencies.contains(&QueryKey::CheckedCore));
            *trace
        };

        engine.set_content(
            data_eq,
            "module Data.Eq where\n\nclass Eq a where\n  eq :: a -> a -> Boolean\n\nclass Eq1 f where\n  eq1 :: forall a. Eq a => f a -> f a -> Boolean",
        );

        let checked_with_eq1 = engine.checked(main).unwrap();
        let (core_with_eq1, core_trace_with_eq1) = {
            let state = engine.derived.checked_core.inner.read();
            let DerivedState::Computed { computed, trace, .. } = &*state else {
                unreachable!("invariant violated: expected computed query");
            };
            (Arc::clone(computed), *trace)
        };
        let revision = engine.control.global.revision.load(Ordering::Relaxed);
        assert_eq!(core_trace_with_eq1.built, revision);
        assert!(!Arc::ptr_eq(&core_with_eq, &core_with_eq1));
        assert!(core_with_eq1.known_types.eq1.is_some());
        assert!(core_with_eq1.known_terms.eq1.is_some());

        let core_with_eq1_repeated = engine.checked_core().unwrap();
        assert!(Arc::ptr_eq(&core_with_eq1, &core_with_eq1_repeated));
        assert!(Arc::ptr_eq(&checked_with_eq, &checked_with_eq1));

        let checked_trace_with_eq1 = {
            let shard = engine.derived.checked.shard(&main).read();
            let DerivedState::Computed { trace, .. } = shard.get(&main).unwrap() else {
                unreachable!("invariant violated: expected computed query");
            };
            *trace
        };
        assert!(checked_trace_with_eq1.built > checked_trace_with_eq.built);
        assert_eq!(checked_trace_with_eq1.changed, checked_trace_with_eq.changed);
    }

    #[test]
    fn test_indexed_depends_on_source_text() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main where\n\nlife = 42");
        engine.set_content(id, files.content(id));
        let indexed = engine.indexed(id).unwrap();
        assert!(indexed.names.terms.lookup("life").is_some());

        let id = files.insert("./src/Main.purs", "module Main where\n\ntime = 42");
        engine.set_content(id, files.content(id));
        let indexed = engine.indexed(id).unwrap();
        assert!(indexed.names.terms.lookup("life").is_none());
        assert!(indexed.names.terms.lookup("time").is_some());
    }

    #[test]
    fn test_text_edit_preserves_structural_query_traces() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);
        let initial = engine.control.global.revision.load(Ordering::Relaxed) + 1;

        macro_rules! assert_trace {
            ($engine:expr, $field:ident($id:expr) => $trace:expr) => {{
                let shard = $engine.derived.$field.shard(&$id);
                let guard = shard.read();
                assert_eq!(ShowTrace(guard.get(&$id).unwrap()), $trace);
            }};
        }

        let id = files.insert("./src/Main.purs", "module Main where\n\nlife = 42");
        engine.set_content(id, files.content(id));
        let stabilized_a = engine.stabilized(id).unwrap();
        let indexed_a = engine.indexed(id).unwrap();

        assert_trace!(engine, parsed(id) => Trace {
            built: initial,
            changed: initial,
            dependencies: &[QueryKey::Content(id)]
        });
        assert_trace!(engine, stabilized(id) => Trace {
            built: initial,
            changed: initial,
            dependencies: &[QueryKey::Parsed(id)]
        });
        assert_trace!(engine, indexed(id) => Trace {
            built: initial,
            changed: initial,
            dependencies: &[QueryKey::Content(id), QueryKey::Parsed(id), QueryKey::Stabilized(id)]
        });

        let id = files.insert("./src/Main.purs", "module Main where\n\ntime = 42");
        engine.set_content(id, files.content(id));
        let stabilized_b = engine.stabilized(id).unwrap();
        let indexed_b = engine.indexed(id).unwrap();

        assert_trace!(engine, parsed(id) => Trace {
            built: initial + 1,
            changed: initial,
            dependencies: &[QueryKey::Content(id)]
        });
        assert_trace!(engine, stabilized(id) => Trace {
            built: initial + 1,
            changed: initial,
            dependencies: &[QueryKey::Parsed(id)]
        });
        assert_trace!(engine, indexed(id) => Trace {
            built: initial + 1,
            changed: initial + 1,
            dependencies: &[QueryKey::Content(id), QueryKey::Parsed(id), QueryKey::Stabilized(id)]
        });

        assert!(Arc::ptr_eq(&stabilized_a, &stabilized_b));
        assert!(!Arc::ptr_eq(&indexed_a, &indexed_b));
    }

    #[test]
    fn test_verifying_step_traces() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);
        let initial = engine.control.global.revision.load(Ordering::Relaxed) + 1;

        macro_rules! assert_trace {
            ($engine:expr, $field:ident($id:expr) => $trace:expr) => {{
                let shard = $engine.derived.$field.shard(&$id);
                let guard = shard.read();
                assert_eq!(ShowTrace(guard.get(&$id).unwrap()), $trace);
            }};
        }

        let id = files.insert("./src/Main.purs", "module Main where\n\nlife = 42");
        let content = files.content(id);

        engine.set_content(id, content);
        let indexed_a = engine.indexed(id).unwrap();
        let lowered_a = engine.lowered(id).unwrap();
        let resolved_a = engine.resolved(id).unwrap();
        let main = engine.interned.module.lookup("Main").unwrap();

        assert_trace!(engine, parsed(id) => Trace {
            built: initial,
            changed: initial,
            dependencies: &[QueryKey::Content(id)]
        });
        assert_trace!(engine, indexed(id) => Trace {
            built: initial,
            changed: initial,
            dependencies: &[QueryKey::Content(id), QueryKey::Parsed(id), QueryKey::Stabilized(id)]
        });
        assert_trace!(engine, resolved(id) => Trace {
            built: initial,
            changed: initial,
            dependencies: &[QueryKey::Indexed(id), QueryKey::Module(main)]
        });

        let id = files.insert("./src/Main.purs", "module Main where\n\n\n\nlife = 42");
        let content = files.content(id);

        engine.set_content(id, content);
        let indexed_b = engine.indexed(id).unwrap();
        let lowered_b = engine.lowered(id).unwrap();
        let resolved_b = engine.resolved(id).unwrap();

        assert_trace!(engine, parsed(id) => Trace {
            built: initial + 1,
            changed: initial + 1,
            dependencies: &[QueryKey::Content(id)]
        });
        assert_trace!(engine, indexed(id) => Trace {
            built: initial + 1,
            changed: initial,
            dependencies: &[QueryKey::Content(id), QueryKey::Parsed(id), QueryKey::Stabilized(id)]
        });
        assert_trace!(engine, resolved(id) => Trace {
            built: initial + 1,
            changed: initial,
            dependencies: &[QueryKey::Indexed(id), QueryKey::Module(main)]
        });

        let id = files.insert("./src/Main.purs", "module Main where\n\n\n\nlife = 42\n\n");
        let content = files.content(id);

        engine.set_content(id, content);
        let indexed_c = engine.indexed(id).unwrap();
        let lowered_c = engine.lowered(id).unwrap();
        let resolved_c = engine.resolved(id).unwrap();

        assert_trace!(engine, parsed(id) => Trace {
            built: initial + 2,
            changed: initial + 2,
            dependencies: &[QueryKey::Content(id)]
        });
        assert_trace!(engine, indexed(id) => Trace {
            built: initial + 2,
            changed: initial,
            dependencies: &[QueryKey::Content(id), QueryKey::Parsed(id), QueryKey::Stabilized(id)]
        });
        assert_trace!(engine, resolved(id) => Trace {
            built: initial + 2,
            changed: initial,
            dependencies: &[QueryKey::Indexed(id), QueryKey::Module(main)]
        });

        assert!(Arc::ptr_eq(&indexed_a, &indexed_b));
        assert!(Arc::ptr_eq(&indexed_b, &indexed_c));

        assert!(Arc::ptr_eq(&lowered_a, &lowered_b));
        assert!(Arc::ptr_eq(&lowered_b, &lowered_c));

        assert!(Arc::ptr_eq(&resolved_a, &resolved_b));
        assert!(Arc::ptr_eq(&resolved_b, &resolved_c));
    }

    #[test]
    fn test_body_edit_preserves_dependents() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let source = |identity: &str, constant: &str| {
            format!(
                "module Library where\n\n\
                 class Same a where\n  same :: a -> a -> Boolean\n\n\
                 instance Same Int where\n  same _ _ = true\n\n\
                 data Maybe a = Nothing | Just a\n\n\
                 infixl 4 choose as <|>\n\n\
                 identity :: forall a. a -> a\n\
                 identity value = {identity}\n\n\
                 choose :: forall a. Maybe a -> a -> a\n\
                 choose (Just value) _ = value\n\
                 choose Nothing value = value\n\n\
                 {constant}"
            )
        };
        let constant = "constant :: Int\nconstant = 1";

        let library = files.insert("Library.purs", source("value", constant));
        engine.set_content(library, files.content(library));
        engine.insert_module_file("Library", library);

        let main = files.insert(
            "Main.purs",
            "module Main where\n\nimport Library\n\n\
             result = identity (Just constant) <|> 2\n\n\
             equal = same result 1",
        );
        engine.set_content(main, files.content(main));
        engine.insert_module_file("Main", main);

        let library_checked = engine.checked(library).unwrap();
        let library_interface = engine.checked_interface(library).unwrap();
        let main_checked = engine.checked(main).unwrap();
        let main_functional = engine.functional(main).unwrap().unwrap();

        let body_queries = [
            QueryKey::Content(library),
            QueryKey::Parsed(library),
            QueryKey::Stabilized(library),
            QueryKey::Indexed(library),
            QueryKey::Lowered(library),
            QueryKey::Grouped(library),
            QueryKey::Checked(library),
        ];
        macro_rules! assert_reads_interface {
            ($field:ident) => {{
                let shard = engine.derived.$field.shard(&main).read();
                let DerivedState::Computed { dependencies, .. } = shard.get(&main).unwrap() else {
                    unreachable!("invariant violated: expected computed query");
                };
                assert!(body_queries.iter().all(|query| !dependencies.contains(query)));
            }};
        }
        assert_reads_interface!(bracketed);
        assert_reads_interface!(checked);
        assert_reads_interface!(functional);

        let edited = "let\n    local :: forall b. Same b => b -> b\n    local inner = inner\n  \
                      in if same (local 1) 1 then value else value";
        engine.set_content(library, source(edited, constant));

        assert!(!Arc::ptr_eq(&library_checked, &engine.checked(library).unwrap()));
        assert!(Arc::ptr_eq(&library_interface, &engine.checked_interface(library).unwrap()));
        assert!(Arc::ptr_eq(&main_checked, &engine.checked(main).unwrap()));
        assert!(Arc::ptr_eq(&main_functional, &engine.functional(main).unwrap().unwrap()));

        engine.set_content(library, source(edited, "constant :: Boolean\nconstant = true"));

        assert!(!Arc::ptr_eq(&library_interface, &engine.checked_interface(library).unwrap()));
        assert!(!engine.checked(main).unwrap().errors.is_empty());
    }

    #[test]
    fn test_local_state_cleanup() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main where\n\n\n\nlife = 42");
        let content = files.content(id);

        engine.set_content(id, content);
        let key = QueryKey::Parsed(id);

        let indexed_a = engine.indexed(id).unwrap();
        assert!(!engine.control.local.contains_in_progress(key));

        let indexed_b = engine.indexed(id).unwrap();
        assert!(!engine.control.local.contains_in_progress(key));

        assert_eq!(indexed_a, indexed_b);
    }

    #[test]
    fn test_nested_dependencies_are_deduplicated_and_isolated() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);
        let initial = engine.control.global.revision.load(Ordering::Relaxed) + 1;

        let parent = files.insert("./src/Parent.purs", "module Parent where");
        let child = files.insert("./src/Child.purs", "module Child where");
        engine.set_content(child, files.content(child));

        let parsed = engine
            .query(
                QueryKey::Parsed(parent),
                parent,
                |derived| &derived.parsed,
                |engine| {
                    let parsed = engine.parsed(child)?;
                    engine.parsed(child)?;
                    Ok(parsed)
                },
            )
            .unwrap();
        assert_eq!(parsed, engine.parsed(child).unwrap());

        let shard = engine.derived.parsed.shard(&parent);
        let guard = shard.read();
        assert_eq!(
            ShowTrace(guard.get(&parent).unwrap()),
            Trace { built: initial, changed: initial, dependencies: &[QueryKey::Parsed(child)] }
        );
    }

    #[test]
    fn test_recomputation_replaces_dependencies() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let parent = files.insert("./src/Parent.purs", "module Parent where");
        let child_a = files.insert("./src/ChildA.purs", "module ChildA where\n\nvalue = 1");
        let child_b = files.insert("./src/ChildB.purs", "module ChildB where\n\nvalue = 2");
        engine.set_content(child_a, files.content(child_a));
        engine.set_content(child_b, files.content(child_b));

        engine
            .query(
                QueryKey::Parsed(parent),
                parent,
                |derived| &derived.parsed,
                |engine| engine.parsed(child_a),
            )
            .unwrap();

        engine.set_content(child_a, "module ChildA where\n\nvalue = 3\nother = 4");
        let parsed_b = engine
            .query(
                QueryKey::Parsed(parent),
                parent,
                |derived| &derived.parsed,
                |engine| engine.parsed(child_b),
            )
            .unwrap();

        {
            let shard = engine.derived.parsed.shard(&parent);
            let guard = shard.read();
            let Some(DerivedState::Computed { dependencies, .. }) = guard.get(&parent) else {
                panic!("invariant violated: expected computed parent query");
            };
            assert_eq!(dependencies.as_ref(), &[QueryKey::Parsed(child_b)]);
        }

        engine.set_content(child_a, "module ChildA where\n\nvalue = 4\nother = 5\nthird = 6");
        let cached = engine
            .query(
                QueryKey::Parsed(parent),
                parent,
                |derived| &derived.parsed,
                |_| unreachable!("removed dependency should not cause recomputation"),
            )
            .unwrap();
        assert_eq!(cached, parsed_b);
    }

    #[test]
    fn test_query_completion_preserves_unrelated_waiter_edges() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let parent = files.insert("./src/Parent.purs", "module Parent where");
        let child = files.insert("./src/Child.purs", "module Child where");
        engine.set_content(child, files.content(child));
        let computed = engine.parsed(child).unwrap();

        let computing = SnapshotId(1);
        let waiting = SnapshotId(2);
        let shard = engine.derived.parsed.shard(&parent);
        shard.write().insert(parent, DerivedState::in_progress(computing));

        assert!(engine.control.global.graph.lock().add_edge(waiting, computing));
        engine.fulfill_and_store(
            parent,
            &|derived| &derived.parsed,
            computed,
            super::Trace { built: 19, changed: 19 },
            Arc::from([]),
        );
        assert!(!engine.control.global.graph.lock().add_edge(computing, waiting));
    }

    #[test]
    fn test_cancellation_cleanup() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main where\n\n\n\nlife = 42");
        let key = QueryKey::Indexed(id);

        let result =
            engine.query(key, id, |derived| &derived.indexed, |_| Err(QueryError::Cancelled));

        assert_eq!(result, Err(QueryError::Cancelled));

        // Observe that the storage has been edited.
        {
            let shard = engine.derived.indexed.shard(&id);
            assert!(!shard.read().contains_key(&id));
        }
    }

    #[test]
    fn test_cancellation_no_cleanup() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main where\n\n\n\nlife = 42");
        let key = QueryKey::Indexed(id);

        // Simulate the current thread starting a computation.
        {
            let shard = engine.derived.indexed.shard(&id);
            shard.write().insert(id, DerivedState::in_progress(engine.control.id));
        }

        // Finally, enable cancellation and run the query on another thread.
        engine.control.global.cancelled.store(true, Ordering::Relaxed);
        let result = std::thread::scope(|scope| {
            let runtime = engine.snapshot();
            let thread = scope.spawn(move || {
                runtime.query(key, id, |derived| &derived.indexed, |_| unreachable!("impossible."))
            });
            thread.join().unwrap()
        });

        assert_eq!(result, Err(QueryError::Cancelled));

        // Observe that the storage is not edited.
        {
            let shard = engine.derived.indexed.shard(&id);
            assert!(shard.read().contains_key(&id));
        }
    }

    #[test]
    fn test_cycle_detection() {
        const ID: FileId = FileId::new(0);
        const KEY: QueryKey = QueryKey::Resolved(ID);

        fn fake_query_a(engine: &QueryEngine) -> QueryResult<Arc<ResolvedModule>> {
            engine.query(QueryKey::Resolved(ID), ID, |derived| &derived.resolved, fake_query_a)
        }

        let engine = QueryEngine::default();
        let result = fake_query_a(&engine);
        assert_eq!(result, Err(QueryError::Cycle { stack: [KEY, KEY].into() }));
    }

    #[test]
    fn test_cycle_recovery() {
        const ID: FileId = FileId::new(0);

        fn fake_query_a(engine: &QueryEngine) -> QueryResult<Arc<ResolvedModule>> {
            engine.query(
                QueryKey::Resolved(ID),
                ID,
                |derived| &derived.resolved,
                |engine| fake_query_a(engine).map_err(|_| QueryError::Cancelled),
            )
        }

        let engine = QueryEngine::default();
        let result = fake_query_a(&engine);
        assert!(matches!(result, Err(QueryError::Cancelled)));
    }

    #[test]
    fn test_snapshot_cycle_detection() {
        const ID_A: FileId = FileId::new(0);
        const ID_B: FileId = FileId::new(1);

        fn fake_query_a(engine: &QueryEngine) -> QueryResult<Arc<ResolvedModule>> {
            engine.query(QueryKey::Resolved(ID_A), ID_A, |derived| &derived.resolved, fake_query_b)
        }

        fn fake_query_b(engine: &QueryEngine) -> QueryResult<Arc<ResolvedModule>> {
            engine.query(QueryKey::Resolved(ID_B), ID_B, |derived| &derived.resolved, fake_query_a)
        }

        let engine = QueryEngine::default();

        let snapshot = engine.snapshot();
        let thread = std::thread::spawn(move || fake_query_b(&snapshot));

        let result_a = fake_query_a(&engine);
        let result_b = thread.join().unwrap();

        assert!(result_a.is_err());
        assert!(result_b.is_err());

        // Either result can return `Cancelled`, but at least one of should be `Cycle`
        assert!(
            [result_a, result_b]
                .iter()
                .any(|result| matches!(result, Err(QueryError::Cycle { .. })))
        );
    }

    #[test]
    fn test_snapshot_cycle_recovery() {
        const ID_A: FileId = FileId::new(0);
        const ID_B: FileId = FileId::new(1);

        fn fake_query_a(engine: &QueryEngine) -> QueryResult<Arc<ResolvedModule>> {
            engine.query(
                QueryKey::Resolved(ID_A),
                ID_A,
                |derived| &derived.resolved,
                |engine| fake_query_b(engine).map_err(|_| QueryError::Cancelled),
            )
        }

        fn fake_query_b(engine: &QueryEngine) -> QueryResult<Arc<ResolvedModule>> {
            engine.query(
                QueryKey::Resolved(ID_B),
                ID_B,
                |derived| &derived.resolved,
                |engine| fake_query_a(engine).map_err(|_| QueryError::Cancelled),
            )
        }

        let engine = QueryEngine::default();

        let snapshot = engine.snapshot();
        let thread = std::thread::spawn(move || fake_query_b(&snapshot));

        let result_a = fake_query_a(&engine);
        let result_b = thread.join().unwrap();

        assert!(matches!(result_a, Err(QueryError::Cancelled)));
        assert!(matches!(result_b, Err(QueryError::Cancelled)));
    }

    #[test]
    fn test_resolving_cycle() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let main = files.insert("Main.purs", "module Main where\n\nimport Lib (b)\n\na = 123");
        let library = files.insert("Lib.purs", "module Lib where\n\nimport Main (a)\n\nb = 123");

        engine.set_content(main, files.content(main));
        engine.set_content(library, files.content(library));
        engine.insert_module_file("Main", main);
        engine.insert_module_file("Lib", library);

        let result_a = engine.resolved(main);
        assert_eq!(
            result_a,
            Err(QueryError::Cycle {
                stack: [
                    QueryKey::Resolved(main),
                    QueryKey::Resolved(library),
                    QueryKey::Resolved(main)
                ]
                .into()
            })
        );

        let result_b = engine.resolved(library);
        assert_eq!(
            result_b,
            Err(QueryError::Cycle {
                stack: [
                    QueryKey::Resolved(library),
                    QueryKey::Resolved(main),
                    QueryKey::Resolved(library)
                ]
                .into()
            })
        );
    }

    #[test]
    fn test_flipped_import_is_not_a_cycle() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let main = files.insert("Main.purs", "module Main where\n\nimport Lib (b)\n\na = 123");
        let library = files.insert("Lib.purs", "module Lib where\n\nb = 123");

        engine.set_content(main, files.content(main));
        engine.set_content(library, files.content(library));
        engine.insert_module_file("Main", main);
        engine.insert_module_file("Lib", library);

        engine.resolved(main).unwrap();
        engine.resolved(library).unwrap();

        engine.set_content(main, "module Main where\n\na = 123");
        engine.set_content(library, "module Lib where\n\nimport Main (a)\n\nb = 123");

        let resolved = engine.resolved(main).unwrap();
        assert!(!resolved.unqualified.contains_key("Lib"));
        let resolved = engine.resolved(library).unwrap();
        assert!(resolved.unqualified.contains_key("Main"));
    }

    #[test]
    fn test_bracketing_propagates_unverifiable_operator_module() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let main = files.insert(
            "Main.purs",
            "module Main where\n\nimport Lib (add, (+))\n\nx :: Int\nx = 1 + 2 + 3",
        );
        let library = files.insert(
            "Lib.purs",
            "module Lib where\n\nadd :: Int -> Int -> Int\nadd a _ = a\n\ninfixl 6 add as +",
        );

        engine.set_content(main, files.content(main));
        engine.set_content(library, files.content(library));
        engine.insert_module_file("Main", main);
        engine.insert_module_file("Lib", library);
        engine.lowered(main).unwrap();

        {
            let shard = engine.derived.lowered.shard(&library);
            shard.write().insert(library, DerivedState::in_progress(SnapshotId(u32::MAX)));
        }

        let result = engine.control.local.with_query(QueryKey::Checked(main), |local| {
            super::LocalState::with_verifying(local, || engine.bracketed(main))
        });
        assert_eq!(result.map(|_| ()), Err(QueryError::Unverifiable));

        {
            let shard = engine.derived.lowered.shard(&library);
            shard.write().remove(&library);
        }

        let bracketed = engine.bracketed(main).unwrap();
        assert_eq!(bracketed.expressions.len(), 1);
        assert!(bracketed.expressions.values().all(Result::is_ok));
    }

    #[test]
    fn test_unavailable_dependency_is_not_cached() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let parent = files.insert("./src/Parent.purs", "module Parent where");
        let child = files.insert("./src/Child.purs", "module Child where");
        engine.set_content(parent, files.content(parent));
        engine.set_content(child, files.content(child));

        {
            let shard = engine.derived.parsed.shard(&child);
            shard.write().insert(child, DerivedState::in_progress(SnapshotId(u32::MAX)));
        }

        let recover = |engine: &QueryEngine| {
            let _ = engine.parsed(child);
            engine.stabilized(parent)
        };
        let result = engine.control.local.with_query(QueryKey::Checked(parent), |local| {
            super::LocalState::with_verifying(local, || {
                engine.query(
                    QueryKey::Stabilized(child),
                    child,
                    |derived| &derived.stabilized,
                    recover,
                )
            })
        });
        assert_eq!(result.map(|_| ()), Err(QueryError::Unverifiable));

        let shard = engine.derived.stabilized.shard(&child);
        assert!(!shard.read().contains_key(&child));
    }

    #[test]
    fn test_panicking_query_releases_in_progress() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let parent = files.insert("./src/Parent.purs", "module Parent where");
        let child = files.insert("./src/Child.purs", "module Child where");
        engine.set_content(child, files.content(child));

        let panicked = catch_unwind(AssertUnwindSafe(|| {
            engine.query(
                QueryKey::Parsed(parent),
                parent,
                |derived| &derived.parsed,
                |_| panic!("compute panicked"),
            )
        }));
        assert!(panicked.is_err());

        let snapshot = engine.snapshot();
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = snapshot.query(
                QueryKey::Parsed(parent),
                parent,
                |derived| &derived.parsed,
                |engine| engine.parsed(child),
            );
            let _ = sender.send(result);
        });

        let result = receiver.recv_timeout(Duration::from_secs(5));
        assert_eq!(result, Ok(engine.parsed(child)));
    }

    #[test]
    fn test_failed_query_hands_off_to_waiter() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let parent = files.insert("./src/Parent.purs", "module Parent where");
        let child = files.insert("./src/Child.purs", "module Child where");
        engine.set_content(child, files.content(child));

        let has_waiter = |engine: &QueryEngine| {
            let shard = engine.derived.parsed.shard(&parent).read();
            match shard.get(&parent) {
                Some(DerivedState::InProgress { waiters, .. }) => !waiters.lock().is_empty(),
                _ => false,
            }
        };

        let (failing, waiting) = (engine.snapshot(), engine.snapshot());
        let barrier = Barrier::new(2);
        let (failed, waited) = std::thread::scope(|scope| {
            let failed = scope.spawn(|| {
                failing.query(
                    QueryKey::Parsed(parent),
                    parent,
                    |derived| &derived.parsed,
                    |engine| {
                        barrier.wait();
                        while !has_waiter(engine) {
                            std::thread::yield_now();
                        }
                        Err(QueryError::MissingContent { file_id: parent })
                    },
                )
            });
            barrier.wait();
            let waited = waiting.query(
                QueryKey::Parsed(parent),
                parent,
                |derived| &derived.parsed,
                |engine| engine.parsed(child),
            );
            (failed.join().unwrap(), waited)
        });
        drop((failing, waiting));

        assert_eq!(failed, Err(QueryError::MissingContent { file_id: parent }));
        assert_eq!(waited, engine.parsed(child));
    }

    #[test]
    fn test_grouped_identity() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main where\n\nx = y\ny = 1");
        let content = files.content(id);
        engine.set_content(id, content);

        let groups_a = engine.grouped(id).unwrap();
        let groups_b = engine.grouped(id).unwrap();
        assert!(Arc::ptr_eq(&groups_a, &groups_b));
    }

    #[test]
    fn test_exported_identity() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main (x) where\n\nx = 1\ny = 2");
        let content = files.content(id);
        engine.set_content(id, content);

        let exported_a = engine.exported(id).unwrap();
        let exported_b = engine.exported(id).unwrap();
        assert!(Arc::ptr_eq(&exported_a, &exported_b));
        let indexed = engine.indexed(id).unwrap();
        let x = indexed.names.terms.lookup("x").unwrap();
        assert_eq!(exported_a.local.as_ref(), &[x]);
        assert!(exported_a.indirect.is_empty());

        let shard = engine.derived.exported.shard(&id).read();
        let DerivedState::Computed { dependencies, .. } = shard.get(&id).unwrap() else {
            unreachable!("invariant violated: expected computed query");
        };
        assert_eq!(dependencies.as_ref(), &[QueryKey::Resolved(id)]);
    }

    #[test]
    fn test_lowered_identity() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main where\n\nx = 1");
        let content = files.content(id);
        engine.set_content(id, content);

        let lowered_a = engine.lowered(id).unwrap();
        let lowered_b = engine.lowered(id).unwrap();
        assert!(Arc::ptr_eq(&lowered_a, &lowered_b));
    }

    #[test]
    fn test_grouped_stable() {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let id = files.insert("./src/Main.purs", "module Main where\n\nx = 1");
        engine.set_content(id, files.content(id));
        let groups_a = engine.grouped(id).unwrap();

        let id = files.insert("./src/Main.purs", "module Main where\n\n\n\nx = 1");
        engine.set_content(id, files.content(id));
        let groups_b = engine.grouped(id).unwrap();

        assert_eq!(groups_a.term_scc, groups_b.term_scc);
        assert_eq!(groups_a.type_scc, groups_b.type_scc);
    }

    #[test]
    fn fork_reuses_queries_without_sharing_inputs() {
        let mut files = Files::default();
        let mut original = QueryEngine::default();
        prim::configure(&mut original, &mut files);
        let library = files.insert("Library.purs", "module Library where\n\nvalue = 1\n");
        original.set_content(library, files.content(library));
        original.insert_module_file("Library", library);
        let resolved = original.resolved(library).unwrap();

        let fork = original.fork();
        assert!(Arc::ptr_eq(&resolved, &fork.resolved(library).unwrap()));

        fork.set_content(library, "module Library where\n\nother = 1\n");
        let main = files.insert("Main.purs", "module Main where\n");
        fork.set_content(main, files.content(main));
        fork.insert_module_file("Main", main);
        assert!(fork.resolved(library).unwrap().locals.lookup_term("other").is_some());
        assert_eq!(fork.module_file("Main"), Some(main));

        assert_eq!(original.module_file("Main"), None);
        assert!(Arc::ptr_eq(&resolved, &original.resolved(library).unwrap()));

        original.set_content(library, "module Library where\n\nthird = 1\n");
        assert!(original.resolved(library).unwrap().locals.lookup_term("third").is_some());
        assert!(fork.resolved(library).unwrap().locals.lookup_term("third").is_none());
    }
}
