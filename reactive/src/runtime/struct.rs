use super::*;

/// Compact 28-byte intrusive doubly-linked edge connecting a reactive source to a subscriber in O(1).
#[derive(Clone, Copy, CustomDebug, Data)]
pub(crate) struct ReactiveEdge {
    /// Packed source tag (`bit 31`: `0` = signal, `1` = memo; low 31 bits = arena index; `EDGE_NONE` when free).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) source_tag: u32,
    /// Packed subscriber tag (`bit 31`: `0` = memo, `1` = effect; low 31 bits = arena index).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) sub_tag: u32,
    /// Previous edge index in the source's subscriber doubly-linked list (`EDGE_NONE` at head).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) prev_sub: u32,
    /// Next edge index in the source's subscriber doubly-linked list (`EDGE_NONE` at tail).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_sub: u32,
    /// Previous edge index in the subscriber's dependency doubly-linked list (`EDGE_NONE` at head).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) prev_dep: u32,
    /// Next edge index in the subscriber's dependency doubly-linked list (`EDGE_NONE` at tail).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_dep: u32,
    /// Subscriber tracking epoch stamped on the most recent visit of this edge.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) epoch: u32,
}

/// Active observer tracking frame pushed onto `ReactiveRuntime::observer_stack` for epoch mark-and-sweep tracking.
#[derive(Clone, Copy, CustomDebug, Data)]
pub(crate) struct ObserverFrame {
    /// Packed subscriber tag (`bit 31`: `0` = memo, `1` = effect; low 31 bits = arena index).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) sub_tag: u32,
    /// Generation snapshot verifying the subscriber slot was not recycled mid-execution.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) generation: u32,
    /// Current tracking epoch; edges not stamped with `epoch` are detached in `finish_tracking`.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) epoch: u32,
    /// Next expected dependency edge index along the subscriber's intrusive list (`EDGE_NONE` at end).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) cursor_edge: u32,
    /// Most recently visited edge index enabling O(1) deduplication of consecutive reads.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) last_edge: u32,
    /// Count of distinct edges stamped with `epoch` during this pass (`== dep_count` skips sweep in O(1)).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) visited_count: u32,
}

/// Storage entry for a small-buffer-optimized signal inside the reactive arena.
#[derive(CustomDebug, Data)]
pub(crate) struct SignalEntry {
    /// Generation counter for this slot.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) generation: u32,
    /// Monotonic version counter incremented on every write.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) version: u64,
    /// Type-erased 24-byte SBO signal payload; empty when slot is free.
    #[debug(skip)]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) value: SignalSlot,
    /// Head edge index of this signal's intrusive subscriber list (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) sub_head: u32,
    /// Tail edge index of this signal's intrusive subscriber list (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) sub_tail: u32,
    /// Active subscriber count for O(1) degree checks.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) sub_count: u32,
    /// `ReactiveRuntime::clean_epoch` stamped when all reachable subscribers were already marked dirty/scheduled.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) notified_epoch: u64,
    /// Owning scope arena index (`EDGE_NONE` when detached).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) owner_scope: u32,
    /// Previous signal slot index in the owning scope's intrusive list (`EDGE_NONE` at head).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) prev_in_scope: u32,
    /// Next signal slot index in the owning scope's intrusive list (`EDGE_NONE` at tail).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_in_scope: u32,
}

/// Storage entry for a lazy memoized derived computation inside the reactive arena.
#[derive(CustomDebug, Data)]
pub(crate) struct MemoEntry {
    /// Generation counter for this slot.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) generation: u32,
    /// Whether this memo slot is currently alive (kept true while `compute` is temporarily taken for execution).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) alive: bool,
    /// Monotonic version counter incremented when computed value changes.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) version: u64,
    /// Current push-pull evaluation state.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) state: NodeState,
    /// Cached 24-byte SBO computed value; empty when uninitialized or freed.
    #[debug(skip)]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) value: SignalSlot,
    /// Type-erased recomputation closure returning `changed`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) compute: Option<MemoComputeFn>,
    /// Head edge index of this memo's intrusive dependency list (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_head: u32,
    /// Tail edge index of this memo's intrusive dependency list (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_tail: u32,
    /// Active upstream dependency count.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_count: u32,
    /// Monotonic dependency-tracking epoch incremented on every recomputation.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_epoch: u32,
    /// Whether this memo's dependencies are mirrored in `ReactiveRuntime::edge_index`.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_indexed: bool,
    /// Head edge index of this memo's intrusive subscriber list (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) sub_head: u32,
    /// Tail edge index of this memo's intrusive subscriber list (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) sub_tail: u32,
    /// Active downstream subscriber count.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) sub_count: u32,
    /// Topological depth level used to evaluate memos before effects in order.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) depth: u32,
    /// Optional enclosing host isolation context captured at memo creation.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) owner_isolation: Option<ReactiveIsolationContext>,
    /// Owning scope arena index (`EDGE_NONE` when detached).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) owner_scope: u32,
    /// Previous memo slot index in the owning scope's intrusive list (`EDGE_NONE` at head).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) prev_in_scope: u32,
    /// Next memo slot index in the owning scope's intrusive list (`EDGE_NONE` at tail).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_in_scope: u32,
}

/// Storage entry for a reactive side effect inside the reactive arena.
#[derive(CustomDebug, Data)]
pub(crate) struct EffectEntry {
    /// Generation counter for this slot.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) generation: u32,
    /// Whether this effect is currently alive.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) alive: bool,
    /// Whether this effect is queued for execution.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) scheduled: bool,
    /// Owned type-erased side-effect closure (temporarily taken during execution to avoid `Rc`/`RefCell` overhead).
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) callback: Option<EffectCallback>,
    /// Head edge index of this effect's intrusive dependency list (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_head: u32,
    /// Tail edge index of this effect's intrusive dependency list (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_tail: u32,
    /// Active upstream dependency count.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_count: u32,
    /// Monotonic dependency-tracking epoch incremented on every effect run.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_epoch: u32,
    /// Whether this effect's dependencies are mirrored in `ReactiveRuntime::edge_index`.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dep_indexed: bool,
    /// Execution priority depth so parent effects run before nested ones.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) depth: u32,
    /// Active freeze nesting depth (`> 0` suspends execution while tracking dirty notifications).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) frozen_depth: u32,
    /// Whether upstream signals or memos dirtied this effect while frozen.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) pending_while_frozen: bool,
    /// Optional enclosing host isolation context (`None` outside isolation domains, zero overhead).
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) owner_isolation: Option<ReactiveIsolationContext>,
    /// Owning scope arena index (`EDGE_NONE` when detached).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) owner_scope: u32,
    /// Previous effect slot index in the owning scope's intrusive list (`EDGE_NONE` at head).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) prev_in_scope: u32,
    /// Next effect slot index in the owning scope's intrusive list (`EDGE_NONE` at tail).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_in_scope: u32,
}

/// Compact intrusive ownership scope entry that disposes all owned reactive resources with zero per-scope `Vec` allocations.
#[derive(CustomDebug, Data)]
pub(crate) struct ScopeEntry {
    /// Generation counter for this scope slot.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) generation: u32,
    /// Whether this scope is alive.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) alive: bool,
    /// Whether this scope is currently frozen (`PageRetention::Freeze`).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) frozen: bool,
    /// Optional parent scope identifier for O(depth) zero-allocation ancestry and freeze queries.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) parent: Option<ScopeId>,
    /// Head slot index of signals owned by this scope (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) signal_head: u32,
    /// Head slot index of memos owned by this scope (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) memo_head: u32,
    /// Head slot index of effects owned by this scope (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) effect_head: u32,
    /// Head slot index of child scopes owned by this scope (`EDGE_NONE` when empty).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) child_head: u32,
    /// Previous sibling scope slot index in the parent scope's child list (`EDGE_NONE` at head).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) prev_sibling: u32,
    /// Next sibling scope slot index in the parent scope's child list (`EDGE_NONE` at tail).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_sibling: u32,
    /// Lazily boxed cleanup callbacks invoked when this scope is disposed (`None` when unused).
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) cleanups: Option<Box<ScopeCleanupList>>,
}

/// Thread-local arena storing all reactive signals, memos, effects, scopes, and O(1) intrusive dependency edges.
#[derive(CustomDebug, Data)]
pub struct ReactiveRuntime {
    /// Signal slot arena.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) signals: Vec<SignalEntry>,
    /// Free-list indices for recycled signal slots.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) free_signals: Vec<u32>,
    /// Memo slot arena.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) memos: Vec<MemoEntry>,
    /// Free-list indices for recycled memo slots.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) free_memos: Vec<u32>,
    /// Effect slot arena.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) effects: Vec<EffectEntry>,
    /// Free-list indices for recycled effect slots.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) free_effects: Vec<u32>,
    /// Scope slot arena.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) scopes: Vec<ScopeEntry>,
    /// Free-list indices for recycled scope slots.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) free_scopes: Vec<u32>,
    /// Intrusive doubly-linked dependency edge slab enabling O(1) subscribe and unsubscribe.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) edges: Vec<ReactiveEdge>,
    /// Free-list indices for recycled edge slab slots.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) free_edges: Vec<u32>,
    /// Lazy O(1) zero-SipHash open-addressed edge lookup index populated only for subscribers exceeding `EDGE_INDEX_THRESHOLD` dependencies.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) edge_index: ReactiveEdgeIndex,
    /// Monotonic counter of total edges linked (diagnostic metric for verifying zero edge thrash).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) edge_alloc_count: u64,
    /// Stack of currently executing observers and their epoch-tracking frames.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) observer_stack: Vec<Option<ObserverFrame>>,
    /// Stack of active ownership scopes.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) scope_stack: Vec<ScopeId>,
    /// Pending effects awaiting flush.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) pending_effects: Vec<EffectId>,
    /// Reusable scratch queue storing `(packed_sub_tag, target_state)` for zero-allocation dirty propagation.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dirty_queue: Vec<(u32, NodeState)>,
    /// Reusable cursor-sliced scratch stack for zero-allocation `NodeState::Check` verification of >4 memo deps.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) check_scratch: Vec<MemoId>,
    /// Reusable scratch buffer holding `(depth, EffectId)` batches across `flush_effects` runs.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) flush_batch_scratch: Vec<(u32, EffectId)>,
    /// Reusable counting-sort destination buffer enabling O(E + D) zero-allocation topological effect ordering.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) flush_sort_scratch: Vec<(u32, EffectId)>,
    /// Reusable DFS stack for zero-allocation scope disposal and freeze/resume traversals.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) scope_stack_scratch: Vec<ScopeId>,
    /// Reusable scratch list of effects collected during `dispose_scope_collect`.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dispose_effects_scratch: Vec<EffectId>,
    /// Reusable scratch list of memos collected during `dispose_scope_collect`.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dispose_memos_scratch: Vec<MemoId>,
    /// Reusable scratch list of signals collected during `dispose_scope_collect`.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dispose_signals_scratch: Vec<SignalId>,
    /// Active batch nesting depth; flush executes only when returning to zero.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) batch_depth: u32,
    /// Guard flag preventing recursive flush loops.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) flushing: bool,
    /// Global version clock incremented on every reactive write.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) clock: u64,
    /// Monotonic epoch incremented whenever any memo cleans, effect unschedules, or scope resumes, enabling O(1) skip of redundant signal fanout walks.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) clean_epoch: u64,
    /// Type-keyed root-lifetime global state signal registry.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) global_states: HashMap<TypeId, SignalId>,
    /// String-keyed root-lifetime named global state signal registry.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) named_global_states: HashMap<String, SignalId>,
    /// Type-keyed cross-component custom event channel signals.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) event_channels: HashMap<TypeId, SignalId>,
    /// Monotonic starting generation seeded past prior epochs on `ReactiveRuntime::reset()` to prevent cross-epoch handle aliasing.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) initial_generation: u32,
}

/// Snapshot of runtime diagnostic statistics for telemetry and benchmarking.
#[derive(Clone, Copy, Debug, Default, Eq, Getter, Hash, New, Ord, PartialEq, PartialOrd)]
pub struct ReactiveStats {
    /// Total live signals in the current thread runtime.
    #[get(type(copy))]
    pub(crate) live_signals: usize,
    /// Total live memos in the current thread runtime.
    #[get(type(copy))]
    pub(crate) live_memos: usize,
    /// Total live effects in the current thread runtime.
    #[get(type(copy))]
    pub(crate) live_effects: usize,
    /// Total live ownership scopes in the current thread runtime.
    #[get(type(copy))]
    pub(crate) live_scopes: usize,
    /// Global reactive write clock.
    #[get(type(copy))]
    pub(crate) clock: u64,
}

/// Snapshot of intrusive edge slab and arena capacity metrics for reactive graph diagnostics.
#[derive(Clone, Copy, Debug, Default, Eq, Getter, Hash, New, Ord, PartialEq, PartialOrd)]
pub struct ReactiveGraphMetrics {
    /// Number of currently linked dependency edges in the intrusive slab.
    #[get(type(copy))]
    pub(crate) live_edges: usize,
    /// Monotonic count of edge allocations since runtime initialization.
    #[get(type(copy))]
    pub(crate) edge_alloc_count: u64,
    /// Allocated capacity of the signal arena vector.
    #[get(type(copy))]
    pub(crate) signals_capacity: usize,
    /// Allocated capacity of the memo arena vector.
    #[get(type(copy))]
    pub(crate) memos_capacity: usize,
    /// Allocated capacity of the effect arena vector.
    #[get(type(copy))]
    pub(crate) effects_capacity: usize,
    /// Allocated capacity of the scope arena vector.
    #[get(type(copy))]
    pub(crate) scopes_capacity: usize,
}

/// Panic-safe RAII guard that pops an active tracking frame from `observer_stack` on unwind.
#[derive(Debug)]
pub(crate) struct TrackingGuard {
    /// Remains `true` until normal completion disarms the guard before committing.
    pub(crate) active: bool,
}

/// Panic-safe RAII guard tracking nested shared `RefCell::try_borrow()` depth and flushing deferred reads on exit.
#[derive(Debug)]
pub(crate) struct RefBorrowGuard {
    /// Nesting depth prior to entering this shared read borrow.
    pub(crate) prev_depth: u32,
}

/// Panic-safe RAII guard temporarily suspending dependency tracking inside `untracked(...)`.
#[derive(Debug)]
pub(crate) struct UntrackedGuard {
    /// Previous `TRACKING_ACTIVE` flag restored on drop.
    pub(crate) prev_active: bool,
    /// Whether a `None` sentinel frame was pushed onto `observer_stack`.
    pub(crate) pushed_frame: bool,
}

/// Panic-safe RAII guard ensuring `ReactiveRuntime::batch_depth` always decrements even on unwind.
#[derive(Debug)]
pub(crate) struct BatchGuard {
    /// Whether the guard still owns the incremented batch depth (disarmed on normal exit before flush).
    pub(crate) active: bool,
}

/// Panic-safe RAII guard ensuring `ReactiveRuntime::flushing` always resets to `false` even if an effect unwinds.
#[derive(Debug)]
pub(crate) struct FlushGuard {
    /// Whether the guard still owns the active `flushing` flag.
    pub(crate) active: bool,
}

/// Panic-safe RAII guard restoring an owned `EffectCallback` back into its arena slot if execution unwinds.
#[derive(CustomDebug)]
pub(crate) struct EffectRestoreGuard {
    /// Target effect slot identifier.
    pub(crate) id: EffectId,
    /// Taken effect callback (`None` once restored on normal exit).
    #[debug(skip)]
    pub(crate) callback: Option<EffectCallback>,
}

/// Panic-safe RAII guard restoring an owned `MemoComputeFn` back into its arena slot if recomputation unwinds.
#[derive(CustomDebug)]
pub(crate) struct MemoRestoreGuard {
    /// Target memo slot identifier.
    pub(crate) id: MemoId,
    /// Taken memo computation closure (`None` once restored on normal exit).
    #[debug(skip)]
    pub(crate) compute: Option<MemoComputeFn>,
}

/// Pluggable host integration hooks decoupling `euv-reactive` from any GUI or platform runtime.
#[derive(Clone, Copy, CustomDebug, Data, Default)]
pub struct ReactiveHostHooks {
    /// Captures the active enclosing isolation context when creating a memo or effect.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) capture_isolation_context: Option<CaptureIsolationContextHook>,
    /// Runs a computation inside a captured isolation context, returning `Err(message)` on panic.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) run_isolated_in_context: Option<RunIsolatedInContextHook>,
    /// Reports a fault caught while executing a memo or effect inside a captured isolation context.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) report_isolated_fault: Option<ReportIsolatedFaultHook>,
    /// Reports a panic caught while executing a scope cleanup callback.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) report_cleanup_fault: Option<ReportCleanupFaultHook>,
    /// Returns `true` when `flush_effects()` should defer flushing (e.g. active host tree borrow).
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) is_flush_deferred: Option<fn() -> bool>,
    /// Invoked whenever `flush_effects()` defers flushing because `is_flush_deferred` returned `true`.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) on_flush_deferred: Option<fn()>,
    /// Invoked whenever reactive work (effect scheduling or scope resume) requires a host wake/frame.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) on_work_scheduled: Option<fn()>,
    /// Wraps a multi-effect flush batch so host bridges can coalesce scene mutations under one borrow.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) run_flush_batch: Option<RunFlushBatchHook>,
    /// Invoked when `ReactiveRuntime::reset()` resets thread-local state.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) on_runtime_reset: Option<fn()>,
}

/// Zero-SipHash open-addressed Fibonacci-hashed integer table mapping packed `(source_tag, sub_tag)` keys to edge slab indices.
#[derive(Clone, Debug, Default)]
pub(crate) struct ReactiveEdgeIndex {
    /// Power-of-two flat slot array storing `(key, edge_idx)` with `EDGE_INDEX_EMPTY`/`EDGE_INDEX_TOMBSTONE` sentinels.
    pub(crate) slots: Vec<(u64, u32)>,
    /// Number of currently live entries.
    pub(crate) len: usize,
    /// Number of live plus tombstone slots used to trigger load-factor rehashing.
    pub(crate) occupied: usize,
}
