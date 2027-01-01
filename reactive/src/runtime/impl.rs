use super::*;

/// Panic-safe tracking guard helpers.
impl TrackingGuard {
    /// Creates an armed `TrackingGuard` protecting the newly pushed observer frame.
    ///
    /// # Returns
    ///
    /// - `Self` - Armed unwind guard.
    #[must_use]
    #[inline(always)]
    pub(crate) fn new() -> Self {
        Self { active: true }
    }

    /// Disarms the guard before normal completion pops the tracking frame explicitly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard reference.
    #[inline(always)]
    pub(crate) fn disarm(&mut self) {
        let Self { active } = self;
        *active = false;
    }
}

/// Unwind cleanup popping any leaked observer frame if a reactive computation panics.
impl Drop for TrackingGuard {
    /// Pops the leaked frame from `observer_stack` and resyncs `TRACKING_ACTIVE` when unwinding while armed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    fn drop(&mut self) {
        let Self { active } = self;
        if *active {
            with_runtime(
                |runtime_ref: &mut ReactiveRuntime| {
                    runtime_ref.abort_tracking();
                },
                (),
            );
        }
    }
}

/// Shared borrow nesting guard helpers for zero-clone `Signal::with_ref` / `Memo::with_ref`.
impl RefBorrowGuard {
    /// Increments the thread-local shared borrow nesting depth and returns a panic-safe guard.
    ///
    /// # Returns
    ///
    /// - `Self` - Guard restoring the prior borrow depth and flushing deferred tracks on outermost drop.
    #[must_use]
    #[inline(always)]
    pub(crate) fn enter() -> Self {
        let prev_depth: u32 = REF_BORROW_DEPTH
            .try_with(|depth: &Cell<u32>| {
                let prev: u32 = depth.get();
                depth.set(prev.saturating_add(1));
                prev
            })
            .unwrap_or(0);
        Self { prev_depth }
    }
}

/// Restores shared borrow depth and flushes deferred nested dependency tracks on outermost exit.
impl Drop for RefBorrowGuard {
    /// Decrements shared borrow depth and replays deferred tracks once depth returns to zero.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    #[inline]
    fn drop(&mut self) {
        let Self { prev_depth } = *self;
        let _: Result<(), _> = REF_BORROW_DEPTH.try_with(|depth: &Cell<u32>| {
            depth.set(prev_depth);
        });
        if prev_depth == 0 {
            flush_pending_ref_tracks();
        }
    }
}

/// Untracked scope guard helpers supporting both normal and nested shared-borrow contexts.
impl UntrackedGuard {
    /// Suspends dependency tracking and pushes an untracked observer sentinel when unborrowed.
    ///
    /// # Returns
    ///
    /// - `Self` - Guard restoring tracking state on scope exit or panic unwind.
    #[must_use]
    #[inline]
    pub(crate) fn enter() -> Self {
        let prev_active: bool = set_tracking_active(false);
        let pushed_frame: bool = if ref_borrow_depth() == 0 {
            with_runtime(
                |runtime_ref: &mut ReactiveRuntime| {
                    runtime_ref.get_mut_observer_stack().push(None);
                    true
                },
                false,
            )
        } else {
            false
        };
        Self {
            prev_active,
            pushed_frame,
        }
    }
}

/// Restores tracking state when exiting an `untracked(...)` block.
impl Drop for UntrackedGuard {
    /// Pops any pushed untracked sentinel frame and restores `TRACKING_ACTIVE`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    #[inline]
    fn drop(&mut self) {
        let Self {
            prev_active,
            pushed_frame,
        } = *self;
        if pushed_frame {
            with_runtime(
                |runtime_ref: &mut ReactiveRuntime| {
                    let _: Option<Option<ObserverFrame>> =
                        runtime_ref.get_mut_observer_stack().pop();
                    runtime_ref.sync_tracking_active();
                },
                (),
            );
        } else {
            let _: bool = set_tracking_active(prev_active);
        }
    }
}

/// Panic-safe batch-depth guard helpers for `batch(...)`.
impl BatchGuard {
    /// Increments `ReactiveRuntime::batch_depth` and returns an armed unwind guard.
    ///
    /// # Returns
    ///
    /// - `Self` - Armed batch depth guard.
    #[must_use]
    #[inline]
    pub(crate) fn enter() -> Self {
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                let next_depth: u32 = runtime_ref.get_batch_depth().saturating_add(1);
                runtime_ref.set_batch_depth(next_depth);
            },
            (),
        );
        Self { active: true }
    }

    /// Disarms the guard on normal exit, decrements `batch_depth`, and reports whether an outer flush is needed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable armed batch guard.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `batch_depth` reached zero.
    #[inline]
    pub(crate) fn finish(&mut self) -> bool {
        let Self { active } = self;
        if !*active {
            return false;
        }
        *active = false;
        with_runtime(
            |render_target: &mut ReactiveRuntime| {
                let next_depth: u32 = render_target.get_batch_depth().saturating_sub(1);
                render_target.set_batch_depth(next_depth);
                next_depth == 0
            },
            false,
        )
    }
}

/// Decrements `ReactiveRuntime::batch_depth` if a `batch(...)` closure unwinds before normal exit.
impl Drop for BatchGuard {
    /// Releases the incremented batch depth on panic unwind.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable batch guard being dropped.
    #[inline]
    fn drop(&mut self) {
        let Self { active } = self;
        if !*active {
            return;
        }
        *active = false;
        with_runtime(
            |render_target: &mut ReactiveRuntime| {
                let next_depth: u32 = render_target.get_batch_depth().saturating_sub(1);
                render_target.set_batch_depth(next_depth);
            },
            (),
        );
    }
}

/// Panic-safe effect flush guard helpers for `flush_effects()`.
impl FlushGuard {
    /// Creates an armed flush guard paired with `ReactiveRuntime::set_flushing(true)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Armed flush guard.
    #[must_use]
    #[inline]
    pub(crate) const fn new() -> Self {
        Self { active: true }
    }

    /// Disarms the guard once `flush_effects` has already cleared `flushing`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable flush guard.
    #[inline]
    pub(crate) fn disarm(&mut self) {
        let Self { active } = self;
        *active = false;
    }
}

/// Resets `ReactiveRuntime::flushing` if an effect panics during `flush_effects()`.
impl Drop for FlushGuard {
    /// Clears `ReactiveRuntime::flushing` on panic unwind so future flushes remain unblocked.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable flush guard being dropped.
    #[inline]
    fn drop(&mut self) {
        let Self { active } = self;
        if !*active {
            return;
        }
        *active = false;
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                runtime_ref.set_flushing(false);
            },
            (),
        );
    }
}

/// Panic-safe effect callback restoration helpers.
impl EffectRestoreGuard {
    /// Creates an armed guard holding `callback` for effect slot `id`.
    ///
    /// # Arguments
    ///
    /// - `EffectId` - Effect slot identifier.
    /// - `EffectCallback` - Owned effect callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Armed callback restore guard.
    #[must_use]
    #[inline(always)]
    pub(crate) fn new(id: EffectId, callback: EffectCallback) -> Self {
        Self {
            id,
            callback: Some(callback),
        }
    }

    /// Disarms the guard and extracts the owned callback for normal single-borrow restoration.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard reference.
    ///
    /// # Returns
    ///
    /// - `Option<EffectCallback>` - Extracted effect callback.
    #[inline(always)]
    pub(crate) fn take(&mut self) -> Option<EffectCallback> {
        let Self { callback, .. } = self;
        callback.take()
    }
}

/// Restores an owned `EffectCallback` back into its arena slot if execution unwinds.
impl Drop for EffectRestoreGuard {
    /// Restores the taken effect callback if the slot is still live with a matching generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    fn drop(&mut self) {
        let Self { id, callback } = self;
        let Some(cb) = callback.take() else {
            return;
        };
        let slot: SlotId = id.slot();
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                if let Some(entry) = runtime_ref.get_mut_effects().get_mut(slot.as_usize())
                    && entry.get_generation() == slot.get_generation()
                    && entry.get_alive()
                {
                    entry.set_callback(Some(cb));
                }
            },
            (),
        );
    }
}

/// Panic-safe memo compute restoration helpers.
impl MemoRestoreGuard {
    /// Creates an armed guard holding `compute` for memo slot `id`.
    ///
    /// # Arguments
    ///
    /// - `MemoId` - Memo slot identifier.
    /// - `MemoComputeFn` - Owned memo recomputation closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Armed memo restore guard.
    #[must_use]
    #[inline(always)]
    pub(crate) fn new(id: MemoId, compute: MemoComputeFn) -> Self {
        Self {
            id,
            compute: Some(compute),
        }
    }

    /// Disarms the guard and extracts the owned compute closure for normal single-borrow restoration.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard reference.
    ///
    /// # Returns
    ///
    /// - `Option<MemoComputeFn>` - Extracted memo compute closure.
    #[inline(always)]
    pub(crate) fn take(&mut self) -> Option<MemoComputeFn> {
        let Self { compute, .. } = self;
        compute.take()
    }
}

/// Restores an owned `MemoComputeFn` back into its arena slot if recomputation unwinds.
impl Drop for MemoRestoreGuard {
    /// Restores the taken memo compute closure if the slot is still live with a matching generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    fn drop(&mut self) {
        let Self { id, compute } = self;
        let Some(func) = compute.take() else {
            return;
        };
        let slot: SlotId = id.slot();
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                if let Some(entry) = runtime_ref.get_mut_memos().get_mut(slot.as_usize())
                    && entry.get_generation() == slot.get_generation()
                    && entry.get_alive()
                {
                    entry.set_compute(Some(func));
                }
            },
            (),
        );
    }
}

/// Default initialization for `ReactiveRuntime`.
impl Default for ReactiveRuntime {
    /// Creates an empty reactive runtime with slim 32-slot (~12 KiB) cold-start arena preallocation.
    ///
    /// # Returns
    ///
    /// - `Self` - The initialized runtime instance.
    fn default() -> Self {
        Self {
            signals: Vec::with_capacity(INITIAL_ARENA_CAPACITY),
            free_signals: Vec::new(),
            memos: Vec::with_capacity(INITIAL_ARENA_CAPACITY),
            free_memos: Vec::new(),
            effects: Vec::with_capacity(INITIAL_ARENA_CAPACITY),
            free_effects: Vec::new(),
            scopes: Vec::with_capacity(INITIAL_ARENA_CAPACITY),
            free_scopes: Vec::new(),
            edges: Vec::with_capacity(INITIAL_ARENA_CAPACITY),
            free_edges: Vec::new(),
            edge_index: ReactiveEdgeIndex::default(),
            edge_alloc_count: 0,
            observer_stack: Vec::new(),
            scope_stack: Vec::new(),
            pending_effects: Vec::new(),
            dirty_queue: Vec::with_capacity(INITIAL_DIRTY_QUEUE_CAPACITY),
            check_scratch: Vec::new(),
            flush_batch_scratch: Vec::new(),
            flush_sort_scratch: Vec::new(),
            scope_stack_scratch: Vec::new(),
            dispose_effects_scratch: Vec::new(),
            dispose_memos_scratch: Vec::new(),
            dispose_signals_scratch: Vec::new(),
            batch_depth: 0,
            flushing: false,
            clock: 0,
            clean_epoch: 1,
            global_states: HashMap::new(),
            named_global_states: HashMap::new(),
            event_channels: HashMap::new(),
            initial_generation: 1,
        }
    }
}

/// Core arena, O(1) intrusive edge slab, and epoch-tracking operations for `ReactiveRuntime`.
impl ReactiveRuntime {
    /// Computes the next starting slot generation strictly greater than every generation issued in the current epoch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active reactive runtime prior to reset.
    ///
    /// # Returns
    ///
    /// - `u32` - Non-zero starting generation guaranteeing zero handle aliasing across `ReactiveRuntime::reset()`.
    #[must_use]
    pub(crate) fn next_epoch_generation(&self) -> u32 {
        let mut max_gen: u32 = self.get_initial_generation();
        for entry in self.get_signals().iter() {
            max_gen = max_gen.max(entry.get_generation());
        }
        for entry in self.get_memos().iter() {
            max_gen = max_gen.max(entry.get_generation());
        }
        for entry in self.get_effects().iter() {
            max_gen = max_gen.max(entry.get_generation());
        }
        for entry in self.get_scopes().iter() {
            max_gen = max_gen.max(entry.get_generation());
        }
        let next: u32 = max_gen.wrapping_add(1);
        if next == 0 { 1 } else { next }
    }
    /// Synchronizes the thread-local `TRACKING_ACTIVE` fast flag with the top of `observer_stack`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    #[inline(always)]
    pub(crate) fn sync_tracking_active(&self) {
        let active: bool = matches!(self.get_observer_stack().last(), Some(Some(_)));
        let _: bool = set_tracking_active(active);
    }

    /// Extracts a zero-allocation `DirtyTarget` from a source's intrusive subscriber list head.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    /// - `u32` - Source's `sub_head` edge index (`EDGE_NONE` when empty).
    ///
    /// # Returns
    ///
    /// - `DirtyTarget` - Inline 0/1/2 subscriber fast-path target or `DirtyTarget::Many`.
    #[must_use]
    #[inline(always)]
    pub(crate) fn dirty_target_from_head(&self, sub_head: u32) -> DirtyTarget {
        if sub_head == EDGE_NONE {
            return DirtyTarget::Empty;
        }
        let edges: &[ReactiveEdge] = self.get_edges();
        let first_edge: &ReactiveEdge = &edges[sub_head as usize];
        let next_idx: u32 = first_edge.get_next_sub();
        if next_idx == EDGE_NONE {
            return DirtyTarget::One(first_edge.get_sub_tag());
        }
        let second_edge: &ReactiveEdge = &edges[next_idx as usize];
        if second_edge.get_next_sub() == EDGE_NONE {
            return DirtyTarget::Two(first_edge.get_sub_tag(), second_edge.get_sub_tag());
        }
        DirtyTarget::Many
    }

    /// Advances `clean_epoch` so subsequent signal writes propagate freshly to newly cleaned memos or unscheduled effects.
    #[inline(always)]
    pub(crate) fn bump_clean_epoch(&mut self) {
        let next: u64 = self.get_clean_epoch().wrapping_add(1).max(1);
        self.set_clean_epoch(next);
    }

    /// Allocates a new SBO signal slot storing `initial_value` without heap allocation for payloads `<= 24 B`.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Initial signal value.
    ///
    /// # Returns
    ///
    /// - `SignalId` - Handle for the newly created signal.
    pub(crate) fn create_signal<ValueType>(&mut self, initial_value: ValueType) -> SignalId
    where
        ValueType: 'static,
    {
        let id: SignalId = self.create_detached_signal(initial_value);
        if let Some(scope_id) = self.get_scope_stack().last().copied() {
            self.attach_signal_to_scope(scope_id, id);
        }
        id
    }

    /// Allocates a new root-lifetime SBO signal in the arena without binding it to the active transient `Scope`.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Initial signal value.
    ///
    /// # Returns
    ///
    /// - `SignalId` - Newly allocated detached signal identifier.
    pub(crate) fn create_detached_signal<ValueType>(&mut self, initial_value: ValueType) -> SignalId
    where
        ValueType: 'static,
    {
        let slot_val: SignalSlot = SignalSlot::new(initial_value);
        if let Some(index) = self.get_mut_free_signals().pop() {
            let entry: &mut SignalEntry = &mut self.get_mut_signals()[index as usize];
            let raw_gen: u32 = entry.get_generation().wrapping_add(1);
            let next_gen: u32 = if raw_gen == 0 { 1 } else { raw_gen };
            entry.set_generation(next_gen);
            entry.set_version(0);
            entry.set_value(slot_val);
            entry.set_sub_head(EDGE_NONE);
            entry.set_sub_tail(EDGE_NONE);
            entry.set_sub_count(0);
            entry.set_notified_epoch(0);
            entry.set_owner_scope(EDGE_NONE);
            entry.set_prev_in_scope(EDGE_NONE);
            entry.set_next_in_scope(EDGE_NONE);
            SignalId::from_slot(SlotId::new(index, next_gen))
        } else {
            let index: u32 = self.get_signals().len() as u32;
            let init_gen: u32 = self.get_initial_generation();
            self.get_mut_signals().push(SignalEntry {
                generation: init_gen,
                version: 0,
                value: slot_val,
                sub_head: EDGE_NONE,
                sub_tail: EDGE_NONE,
                sub_count: 0,
                notified_epoch: 0,
                owner_scope: EDGE_NONE,
                prev_in_scope: EDGE_NONE,
                next_in_scope: EDGE_NONE,
            });
            SignalId::from_slot(SlotId::new(index, init_gen))
        }
    }

    /// Registers or replaces a root-lifetime global state signal keyed by `TypeId::of::<T>()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reactive runtime.
    /// - `ValueType` - Initial or replacement global state value.
    ///
    /// # Returns
    ///
    /// - `(SignalId, bool, Option<ValueType>, SignalSlot)` - Tuple of `(signal_id, should_flush, previous_value, previous_slot)` so drops happen after releasing `&mut ReactiveRuntime`.
    pub(crate) fn provide_global_state<ValueType>(
        &mut self,
        initial: ValueType,
    ) -> (SignalId, bool, Option<ValueType>, SignalSlot)
    where
        ValueType: 'static,
    {
        let key: TypeId = TypeId::of::<ValueType>();
        if let Some(existing_id) = self.get_global_states().get(&key).copied() {
            let slot: SlotId = existing_id.slot();
            let alive: bool = self
                .get_signals()
                .get(slot.as_usize())
                .map(|event_ref: &SignalEntry| {
                    event_ref.get_generation() == slot.get_generation()
                        && event_ref.get_value().is_some()
                })
                .unwrap_or(false);
            if alive {
                let (_, flush, old_val, old_slot): (bool, bool, Option<ValueType>, SignalSlot) =
                    self.write_signal(existing_id, initial);
                return (existing_id, flush, old_val, old_slot);
            }
        }
        let id: SignalId = self.create_detached_signal(initial);
        let _: Option<SignalId> = self.get_mut_global_states().insert(key, id);
        (id, false, None, SignalSlot::empty())
    }

    /// Looks up a registered root-lifetime global state signal keyed by `TypeId::of::<T>()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    ///
    /// # Returns
    ///
    /// - `Option<SignalId>` - Registered signal handle if present.
    pub(crate) fn lookup_global_state<ValueType>(&self) -> Option<SignalId>
    where
        ValueType: 'static,
    {
        self.get_global_states()
            .get(&TypeId::of::<ValueType>())
            .copied()
    }

    /// Looks up a registered global state signal or initializes it lazily with `init`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reactive runtime.
    /// - `CallbackFn` - Lazy initializer invoked only when absent.
    ///
    /// # Returns
    ///
    /// - `SignalId` - Existing or newly created global state signal handle.
    pub(crate) fn get_or_init_global_state<ValueType, CallbackFn>(
        &mut self,
        init: CallbackFn,
    ) -> SignalId
    where
        ValueType: 'static,
        CallbackFn: FnOnce() -> ValueType,
    {
        let key: TypeId = TypeId::of::<ValueType>();
        if let Some(existing_id) = self.get_global_states().get(&key).copied() {
            return existing_id;
        }
        let id: SignalId = self.create_detached_signal(init());
        let _: Option<SignalId> = self.get_mut_global_states().insert(key, id);
        id
    }

    /// Registers or replaces a string-keyed root-lifetime named global state signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reactive runtime.
    /// - `&str` - Global state channel name.
    /// - `ValueType` - Initial or replacement value.
    ///
    /// # Returns
    ///
    /// - `(SignalId, bool, Option<ValueType>, SignalSlot)` - Tuple of `(signal_id, should_flush, previous_value, previous_slot)` so drops happen after releasing `&mut ReactiveRuntime`.
    pub(crate) fn provide_named_global_state<ValueType>(
        &mut self,
        name: &str,
        initial: ValueType,
    ) -> (SignalId, bool, Option<ValueType>, SignalSlot)
    where
        ValueType: 'static,
    {
        if let Some(existing_id) = self.get_named_global_states().get(name).copied() {
            let slot: SlotId = existing_id.slot();
            let alive: bool = self
                .get_signals()
                .get(slot.as_usize())
                .map(|event_ref: &SignalEntry| {
                    event_ref.get_generation() == slot.get_generation()
                        && event_ref.get_value().is_some()
                })
                .unwrap_or(false);
            if alive {
                let (_, flush, old_val, old_slot): (bool, bool, Option<ValueType>, SignalSlot) =
                    self.write_signal(existing_id, initial);
                return (existing_id, flush, old_val, old_slot);
            }
        }
        let id: SignalId = self.create_detached_signal(initial);
        let _: Option<SignalId> = self
            .get_mut_named_global_states()
            .insert(name.to_string(), id);
        (id, false, None, SignalSlot::empty())
    }

    /// Looks up a string-keyed named global state signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    /// - `&str` - Global state channel name.
    ///
    /// # Returns
    ///
    /// - `Option<SignalId>` - Registered signal handle if present.
    pub(crate) fn lookup_named_global_state(&self, name: &str) -> Option<SignalId> {
        self.get_named_global_states().get(name).copied()
    }

    /// Looks up or allocates the detached event channel signal for custom event type `E`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reactive runtime.
    ///
    /// # Returns
    ///
    /// - `SignalId` - Detached `Signal<(u64, Option<E>)>` channel identifier.
    pub(crate) fn ensure_event_channel<ErrorType>(&mut self) -> SignalId
    where
        ErrorType: CustomEvent,
    {
        let key: TypeId = TypeId::of::<ErrorType>();
        if let Some(existing_id) = self.get_event_channels().get(&key).copied() {
            return existing_id;
        }
        let initial: (u64, Option<ErrorType>) = (0, None);
        let id: SignalId = self.create_detached_signal(initial);
        let _: Option<SignalId> = self.get_mut_event_channels().insert(key, id);
        id
    }

    /// Reads a signal value via cloning inside the arena and records dependency tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `SignalId` - Signal identifier to read.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Cloned signal value if the slot is alive and matches type `T`.
    #[inline]
    pub(crate) fn read_signal_cloned<ValueType>(&mut self, id: SignalId) -> Option<ValueType>
    where
        ValueType: Clone + 'static,
    {
        if !self.get_observer_stack().is_empty() {
            self.track_dependency(DependencyId::Signal(id));
        }
        let slot: SlotId = id.slot();
        let entry: &SignalEntry = self.get_signals().get(slot.as_usize())?;
        if entry.get_generation() != slot.get_generation() {
            return None;
        }
        entry.get_value().downcast_ref::<ValueType>().cloned()
    }

    /// Reads a signal value without recording any reactive dependency.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    /// - `SignalId` - Signal identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Cloned signal value if alive and matching type `T`.
    #[inline]
    pub(crate) fn read_signal_untracked<ValueType>(&self, id: SignalId) -> Option<ValueType>
    where
        ValueType: Clone + 'static,
    {
        let slot: SlotId = id.slot();
        let entry: &SignalEntry = self.get_signals().get(slot.as_usize())?;
        if entry.get_generation() != slot.get_generation() {
            return None;
        }
        entry.get_value().downcast_ref::<ValueType>().cloned()
    }

    /// Returns whether a live signal slot currently has one or more active subscribers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    /// - `SignalId` - Signal identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - True when the signal is alive and observed by at least one subscriber.
    #[inline]
    pub(crate) fn signal_has_subscribers(&self, id: SignalId) -> bool {
        let slot: SlotId = id.slot();
        self.get_signals()
            .get(slot.as_usize())
            .map(|entry: &SignalEntry| {
                entry.get_generation() == slot.get_generation()
                    && entry.get_value().is_some()
                    && entry.get_sub_head() != EDGE_NONE
            })
            .unwrap_or(false)
    }

    /// Returns whether a live signal slot stores its payload inline in the 24-byte SBO buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    /// - `SignalId` - Signal identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when alive and stored inline without heap allocation.
    #[inline]
    pub(crate) fn signal_is_inline(&self, id: SignalId) -> bool {
        let slot: SlotId = id.slot();
        self.get_signals()
            .get(slot.as_usize())
            .map(|entry: &SignalEntry| {
                entry.get_generation() == slot.get_generation() && entry.get_value().is_inline()
            })
            .unwrap_or(false)
    }

    /// Returns the number of live edges currently linked in the intrusive dependency edge slab.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of live dependency edges.
    #[must_use]
    pub(crate) fn live_edge_count(&self) -> usize {
        self.get_edges()
            .len()
            .saturating_sub(self.get_free_edges().len())
    }

    /// Returns the number of active subscribers attached to signal `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    /// - `SignalId` - Signal identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `usize` - Active subscriber count, or `0` if disposed.
    #[must_use]
    pub(crate) fn signal_subscriber_count(&self, id: SignalId) -> usize {
        let slot: SlotId = id.slot();
        self.get_signals()
            .get(slot.as_usize())
            .filter(|entry: &&SignalEntry| {
                entry.get_generation() == slot.get_generation() && entry.get_value().is_some()
            })
            .map(|entry: &SignalEntry| entry.get_sub_count() as usize)
            .unwrap_or(0)
    }

    /// Returns the number of active upstream dependencies tracked by effect `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    /// - `EffectId` - Effect identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `usize` - Active dependency count, or `0` if disposed.
    #[must_use]
    pub(crate) fn effect_dependency_count(&self, id: EffectId) -> usize {
        let slot: SlotId = id.slot();
        self.get_effects()
            .get(slot.as_usize())
            .filter(|entry: &&EffectEntry| {
                entry.get_generation() == slot.get_generation() && entry.get_alive()
            })
            .map(|entry: &EffectEntry| entry.get_dep_count() as usize)
            .unwrap_or(0)
    }

    /// Collects the ordered `(edge_index, source_tag)` list currently linked to effect `id` for diagnostics and testing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    /// - `EffectId` - Effect identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `Vec<(u32, u32)>` - Active `(edge_index, source_tag)` pairs in dependency order.
    #[must_use]
    pub(crate) fn effect_edge_snapshot(&self, id: EffectId) -> Vec<(u32, u32)> {
        let slot: SlotId = id.slot();
        let Some(entry) = self.get_effects().get(slot.as_usize()) else {
            return Vec::new();
        };
        if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
            return Vec::new();
        }
        let edges: &[ReactiveEdge] = self.get_edges();
        let mut out: Vec<(u32, u32)> = Vec::with_capacity(entry.get_dep_count() as usize);
        let mut cur: u32 = entry.get_dep_head();
        while cur != EDGE_NONE {
            let edge: &ReactiveEdge = &edges[cur as usize];
            out.push((cur, edge.get_source_tag()));
            cur = edge.get_next_dep();
        }
        out
    }

    /// Completes dirty propagation and clock update after mutating a signal slot, skipping redundant subscriber walks within the same `clean_epoch`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Mutated signal arena slot index.
    /// - `u32` - Head edge index of the signal's subscriber list (`EDGE_NONE` when empty).
    /// - `u64` - Previous `SignalEntry::notified_epoch` value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the signal had at least one subscriber.
    #[inline(always)]
    fn finish_signal_write(&mut self, idx: usize, sub_head: u32, prev_notified: u64) -> bool {
        let next_clock: u64 = self.get_clock().wrapping_add(1);
        self.set_clock(next_clock);
        if sub_head == EDGE_NONE {
            return false;
        }
        let cur_epoch: u64 = self.get_clean_epoch();
        if prev_notified == cur_epoch {
            return true;
        }
        let target: DirtyTarget = self.dirty_target_from_head(sub_head);
        self.propagate_signal_dirty(idx, target);
        if let Some(entry) = self.get_mut_signals().get_mut(idx) {
            entry.set_notified_epoch(cur_epoch);
        }
        true
    }

    /// Replaces a signal's stored value in place, propagates dirtiness downstream, and returns the displaced payload so callers drop it after releasing `&mut ReactiveRuntime`.
    ///
    /// # Arguments
    ///
    /// - `SignalId` - Signal identifier to update.
    /// - `ValueType` - Replacement value.
    ///
    /// # Returns
    ///
    /// - `(bool, bool, Option<ValueType>, SignalSlot)` - Tuple `(updated, should_flush, previous_value, previous_slot)`.
    #[inline]
    pub(crate) fn write_signal<ValueType>(
        &mut self,
        id: SignalId,
        value: ValueType,
    ) -> (bool, bool, Option<ValueType>, SignalSlot)
    where
        ValueType: 'static,
    {
        let slot: SlotId = id.slot();
        let idx: usize = slot.as_usize();
        let (sub_head, prev_notified, old_val, old_slot): (
            u32,
            u64,
            Option<ValueType>,
            SignalSlot,
        ) = {
            let Some(entry) = self.get_mut_signals().get_mut(idx) else {
                return (false, false, Some(value), SignalSlot::empty());
            };
            let stale: bool = entry.get_generation() != slot.get_generation();
            if stale || entry.get_value().is_empty() {
                return (false, false, Some(value), SignalSlot::empty());
            }
            let (prev_val, prev_slot): (Option<ValueType>, SignalSlot) =
                entry.get_mut_value().swap_value(value);
            let next_ver: u64 = entry.get_version().wrapping_add(1);
            entry.set_version(next_ver);
            (
                entry.get_sub_head(),
                entry.get_notified_epoch(),
                prev_val,
                prev_slot,
            )
        };
        if !self.finish_signal_write(idx, sub_head, prev_notified) {
            return (true, false, old_val, old_slot);
        }
        let should_flush: bool = self.get_batch_depth() == 0
            && !self.get_flushing()
            && !self.get_pending_effects().is_empty();
        (true, should_flush, old_val, old_slot)
    }

    /// Writes a signal value and propagates dirtiness without checking flush state, returning whether subscribers existed.
    ///
    /// # Arguments
    ///
    /// - `SignalId` - Signal identifier to update.
    /// - `ValueType` - Replacement value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the signal was alive and had at least one downstream subscriber.
    #[inline]
    fn write_signal_no_flush<ValueType>(&mut self, id: SignalId, value: ValueType) -> bool
    where
        ValueType: 'static,
    {
        let slot: SlotId = id.slot();
        let idx: usize = slot.as_usize();
        let (sub_head, prev_notified): (u32, u64) = {
            let Some(entry) = self.get_mut_signals().get_mut(idx) else {
                return false;
            };
            let stale: bool = entry.get_generation() != slot.get_generation();
            if stale || entry.get_value().is_empty() {
                return false;
            }
            entry.get_mut_value().replace(value);
            let next_ver: u64 = entry.get_version().wrapping_add(1);
            entry.set_version(next_ver);
            (entry.get_sub_head(), entry.get_notified_epoch())
        };
        self.finish_signal_write(idx, sub_head, prev_notified)
    }

    /// Atomically updates an optional deselected and newly selected `Selector` signal pair in one runtime borrow.
    ///
    /// # Arguments
    ///
    /// - `Option<SignalId>` - Previously selected key signal to set to `false`, if any.
    /// - `Option<SignalId>` - Newly selected key signal to set to `true`, if any.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one signal had subscribers and effects must be flushed now.
    pub(crate) fn write_selector_pair(
        &mut self,
        old_id: Option<SignalId>,
        new_id: Option<SignalId>,
    ) -> bool {
        let mut any_subs: bool = false;
        if let Some(id) = old_id
            && self.write_signal_no_flush(id, false)
        {
            any_subs = true;
        }
        if let Some(id) = new_id
            && self.write_signal_no_flush(id, true)
        {
            any_subs = true;
        }
        any_subs
            && self.get_batch_depth() == 0
            && !self.get_flushing()
            && !self.get_pending_effects().is_empty()
    }

    /// Writes a new signal value in place only when it differs from the stored value, returning the displaced value so callers drop it after releasing `&mut ReactiveRuntime`.
    ///
    /// # Arguments
    ///
    /// - `SignalId` - Signal identifier to update.
    /// - `ValueType` - Candidate value compared using `PartialEq`.
    ///
    /// # Returns
    ///
    /// - `(bool, bool, Option<ValueType>)` - Tuple `(changed, should_flush, dropped_value)`.
    #[inline]
    pub(crate) fn write_signal_if_changed<ValueType>(
        &mut self,
        id: SignalId,
        value: ValueType,
    ) -> (bool, bool, Option<ValueType>)
    where
        ValueType: PartialEq + 'static,
    {
        let slot: SlotId = id.slot();
        let idx: usize = slot.as_usize();
        let (sub_head, prev_notified, old_val): (u32, u64, ValueType) = {
            let Some(entry) = self.get_mut_signals().get_mut(idx) else {
                return (false, false, Some(value));
            };
            if entry.get_generation() != slot.get_generation() {
                return (false, false, Some(value));
            }
            let Some(current) = entry.get_mut_value().downcast_mut::<ValueType>() else {
                return (false, false, Some(value));
            };
            if *current == value {
                return (false, false, Some(value));
            }
            let previous: ValueType = replace(current, value);
            let next_ver: u64 = entry.get_version().wrapping_add(1);
            entry.set_version(next_ver);
            (entry.get_sub_head(), entry.get_notified_epoch(), previous)
        };
        if !self.finish_signal_write(idx, sub_head, prev_notified) {
            return (true, false, Some(old_val));
        }
        let should_flush: bool = self.get_batch_depth() == 0
            && !self.get_flushing()
            && !self.get_pending_effects().is_empty();
        (true, should_flush, Some(old_val))
    }

    /// Mutates a live signal value in place without cloning, propagating dirtiness downstream only when `updater` returns `true`.
    ///
    /// # Arguments
    ///
    /// - `SignalId` - Signal identifier to mutate.
    /// - `UpdateFn` - Mutator closure returning `true` when the value changed.
    ///
    /// # Returns
    ///
    /// - `(Option<bool>, bool)` - Tuple `(Some(changed) | None, should_flush)`.
    #[inline]
    pub(crate) fn update_signal_in_place<ValueType, UpdateFn>(
        &mut self,
        id: SignalId,
        updater: UpdateFn,
    ) -> (Option<bool>, bool)
    where
        ValueType: 'static,
        UpdateFn: FnOnce(&mut ValueType) -> bool,
    {
        let slot: SlotId = id.slot();
        let idx: usize = slot.as_usize();
        let (sub_head, prev_notified): (u32, u64) = {
            let Some(entry) = self.get_mut_signals().get_mut(idx) else {
                return (None, false);
            };
            if entry.get_generation() != slot.get_generation() {
                return (None, false);
            }
            let Some(current) = entry.get_mut_value().downcast_mut::<ValueType>() else {
                return (None, false);
            };
            if !updater(current) {
                return (Some(false), false);
            }
            let next_ver: u64 = entry.get_version().wrapping_add(1);
            entry.set_version(next_ver);
            (entry.get_sub_head(), entry.get_notified_epoch())
        };
        if !self.finish_signal_write(idx, sub_head, prev_notified) {
            return (Some(true), false);
        }
        let should_flush: bool = self.get_batch_depth() == 0
            && !self.get_flushing()
            && !self.get_pending_effects().is_empty();
        (Some(true), should_flush)
    }

    /// Allocates a new lazy memo slot with an in-place SBO computation closure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `CallbackFn` - Memo computation closure mutating the cached `SignalSlot` in place and returning `changed`.
    ///
    /// # Returns
    ///
    /// - `MemoId` - Handle for the newly created lazy memo.
    pub(crate) fn create_memo<CallbackFn>(&mut self, compute: CallbackFn) -> MemoId
    where
        CallbackFn: FnMut(&mut SignalSlot) -> bool + 'static,
    {
        let depth: u32 = (self.get_observer_stack().len() as u32).saturating_add(1);
        let owner_isolation: Option<ReactiveIsolationContext> = capture_host_isolation_context();
        let compute_box: MemoComputeFn = Box::new(compute);
        let id: MemoId = if let Some(index) = self.get_mut_free_memos().pop() {
            let entry: &mut MemoEntry = &mut self.get_mut_memos()[index as usize];
            let next_gen: u32 = entry.get_generation().wrapping_add(1);
            entry.set_generation(next_gen);
            entry.set_alive(true);
            entry.set_version(0);
            entry.set_state(NodeState::Dirty);
            entry.set_value(SignalSlot::empty());
            entry.set_compute(Some(compute_box));
            entry.set_dep_head(EDGE_NONE);
            entry.set_dep_tail(EDGE_NONE);
            entry.set_dep_count(0);
            entry.set_dep_epoch(0);
            entry.set_dep_indexed(false);
            entry.set_sub_head(EDGE_NONE);
            entry.set_sub_tail(EDGE_NONE);
            entry.set_sub_count(0);
            entry.set_depth(depth);
            entry.set_owner_isolation(owner_isolation);
            entry.set_owner_scope(EDGE_NONE);
            entry.set_prev_in_scope(EDGE_NONE);
            entry.set_next_in_scope(EDGE_NONE);
            MemoId::from_slot(SlotId::new(index, next_gen))
        } else {
            let index: u32 = self.get_memos().len() as u32;
            let init_gen: u32 = self.get_initial_generation();
            self.get_mut_memos().push(MemoEntry {
                generation: init_gen,
                alive: true,
                version: 0,
                state: NodeState::Dirty,
                value: SignalSlot::empty(),
                compute: Some(compute_box),
                dep_head: EDGE_NONE,
                dep_tail: EDGE_NONE,
                dep_count: 0,
                dep_epoch: 0,
                dep_indexed: false,
                sub_head: EDGE_NONE,
                sub_tail: EDGE_NONE,
                sub_count: 0,
                depth,
                owner_isolation,
                owner_scope: EDGE_NONE,
                prev_in_scope: EDGE_NONE,
                next_in_scope: EDGE_NONE,
            });
            MemoId::from_slot(SlotId::new(index, init_gen))
        };
        if let Some(scope_id) = self.get_scope_stack().last().copied() {
            self.attach_memo_to_scope(scope_id, id);
        }
        id
    }

    /// Allocates a new effect slot ready for initial execution.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `CallbackFn` - Effect callback closure.
    ///
    /// # Returns
    ///
    /// - `EffectId` - Handle for the newly created effect.
    pub(crate) fn create_effect<CallbackFn>(&mut self, callback: CallbackFn) -> EffectId
    where
        CallbackFn: FnMut() + 'static,
    {
        let depth: u32 = (self.get_observer_stack().len() as u32).saturating_add(1);
        let owner_isolation: Option<ReactiveIsolationContext> = capture_host_isolation_context();
        let callback_box: EffectCallback = Box::new(callback);
        let id: EffectId = if let Some(index) = self.get_mut_free_effects().pop() {
            let entry: &mut EffectEntry = &mut self.get_mut_effects()[index as usize];
            let next_gen: u32 = entry.get_generation().wrapping_add(1);
            entry.set_generation(next_gen);
            entry.set_alive(true);
            entry.set_scheduled(false);
            entry.set_callback(Some(callback_box));
            entry.set_dep_head(EDGE_NONE);
            entry.set_dep_tail(EDGE_NONE);
            entry.set_dep_count(0);
            entry.set_dep_epoch(0);
            entry.set_dep_indexed(false);
            entry.set_depth(depth);
            entry.set_frozen_depth(0);
            entry.set_pending_while_frozen(false);
            entry.set_owner_isolation(owner_isolation);
            entry.set_owner_scope(EDGE_NONE);
            entry.set_prev_in_scope(EDGE_NONE);
            entry.set_next_in_scope(EDGE_NONE);
            EffectId::from_slot(SlotId::new(index, next_gen))
        } else {
            let index: u32 = self.get_effects().len() as u32;
            let init_gen: u32 = self.get_initial_generation();
            self.get_mut_effects().push(EffectEntry {
                generation: init_gen,
                alive: true,
                scheduled: false,
                callback: Some(callback_box),
                dep_head: EDGE_NONE,
                dep_tail: EDGE_NONE,
                dep_count: 0,
                dep_epoch: 0,
                dep_indexed: false,
                depth,
                frozen_depth: 0,
                pending_while_frozen: false,
                owner_isolation,
                owner_scope: EDGE_NONE,
                prev_in_scope: EDGE_NONE,
                next_in_scope: EDGE_NONE,
            });
            EffectId::from_slot(SlotId::new(index, init_gen))
        };
        if let Some(scope_id) = self.get_scope_stack().last().copied() {
            self.attach_effect_to_scope(scope_id, id);
        }
        id
    }

    /// Creates a new ownership scope optionally linked to the active parent scope.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `bool` - When `true`, attaches to the active scope on `scope_stack`; when `false`, creates a detached root scope.
    ///
    /// # Returns
    ///
    /// - `ScopeId` - Identifier for the newly created scope.
    pub(crate) fn create_scope_with_parent(&mut self, attach_to_parent: bool) -> ScopeId {
        let parent_opt: Option<ScopeId> = if attach_to_parent {
            self.get_scope_stack().last().copied()
        } else {
            None
        };
        let live_parent: Option<ScopeId> = parent_opt.filter(|parent_id: &ScopeId| {
            let parent_slot: SlotId = parent_id.slot();
            self.get_scopes()
                .get(parent_slot.as_usize())
                .is_some_and(|parent: &ScopeEntry| {
                    parent.get_generation() == parent_slot.get_generation() && parent.get_alive()
                })
        });
        let id: ScopeId = if let Some(index) = self.get_mut_free_scopes().pop() {
            let entry: &mut ScopeEntry = &mut self.get_mut_scopes()[index as usize];
            let next_gen: u32 = entry.get_generation().wrapping_add(1);
            entry.set_generation(next_gen);
            entry.set_alive(true);
            entry.set_frozen(false);
            entry.set_parent(live_parent);
            entry.set_signal_head(EDGE_NONE);
            entry.set_memo_head(EDGE_NONE);
            entry.set_effect_head(EDGE_NONE);
            entry.set_child_head(EDGE_NONE);
            entry.set_prev_sibling(EDGE_NONE);
            entry.set_next_sibling(EDGE_NONE);
            entry.set_cleanups(None);
            ScopeId::from_slot(SlotId::new(index, next_gen))
        } else {
            let index: u32 = self.get_scopes().len() as u32;
            let init_gen: u32 = self.get_initial_generation();
            self.get_mut_scopes().push(ScopeEntry {
                generation: init_gen,
                alive: true,
                frozen: false,
                parent: live_parent,
                signal_head: EDGE_NONE,
                memo_head: EDGE_NONE,
                effect_head: EDGE_NONE,
                child_head: EDGE_NONE,
                prev_sibling: EDGE_NONE,
                next_sibling: EDGE_NONE,
                cleanups: None,
            });
            ScopeId::from_slot(SlotId::new(index, init_gen))
        };
        if let Some(parent_id) = live_parent {
            let parent_idx: usize = parent_id.slot().as_usize();
            let child_idx: u32 = id.slot().get_index();
            let scopes: &mut Vec<ScopeEntry> = self.get_mut_scopes();
            if parent_idx < scopes.len() {
                let old_head: u32 = scopes[parent_idx].get_child_head();
                scopes[parent_idx].set_child_head(child_idx);
                scopes[child_idx as usize].set_prev_sibling(EDGE_NONE);
                scopes[child_idx as usize].set_next_sibling(old_head);
                if old_head != EDGE_NONE {
                    scopes[old_head as usize].set_prev_sibling(child_idx);
                }
            }
        }
        id
    }

    /// Creates a new ownership scope and optionally links it to the active parent scope.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    ///
    /// # Returns
    ///
    /// - `ScopeId` - Identifier for the newly created scope.
    pub(crate) fn create_scope(&mut self) -> ScopeId {
        self.create_scope_with_parent(true)
    }

    /// Registers a cleanup callback on the currently active scope.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `CallbackFn` - Cleanup closure invoked when the active scope disposes.
    pub(crate) fn register_cleanup<CallbackFn>(&mut self, cleanup: CallbackFn)
    where
        CallbackFn: FnOnce() + 'static,
    {
        if let Some(scope_id) = self.get_scope_stack().last().copied() {
            let slot: SlotId = scope_id.slot();
            if let Some(entry) = self.get_mut_scopes().get_mut(slot.as_usize())
                && entry.get_generation() == slot.get_generation()
                && entry.get_alive()
            {
                entry
                    .get_mut_cleanups()
                    .get_or_insert_with(|| Box::new(Vec::new()))
                    .push(Box::new(cleanup));
            }
        }
    }

    /// Begins an epoch-stamped dependency-tracking pass for `subscriber`, pushing an `ObserverFrame`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `SubscriberId` - Memo or effect beginning execution.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the subscriber is alive and a tracking frame was pushed.
    pub(crate) fn begin_tracking(&mut self, subscriber: SubscriberId) -> bool {
        let frame: ObserverFrame = match subscriber {
            SubscriberId::Memo(memo_id) => {
                let slot: SlotId = memo_id.slot();
                let Self { memos, edges, .. } = self;
                let Some(entry) = memos.get_mut(slot.as_usize()) else {
                    return false;
                };
                if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
                    return false;
                }
                let dep_head: u32 = entry.get_dep_head();
                let mut next_epoch: u32 = entry.get_dep_epoch().wrapping_add(1);
                if next_epoch == 0 {
                    let mut cur: u32 = dep_head;
                    while cur != EDGE_NONE {
                        let edge: &mut ReactiveEdge = &mut edges[cur as usize];
                        edge.set_epoch(0);
                        cur = edge.get_next_dep();
                    }
                    next_epoch = 1;
                }
                entry.set_dep_epoch(next_epoch);
                ObserverFrame {
                    sub_tag: encode_memo_sub_tag(slot.get_index()),
                    generation: slot.get_generation(),
                    epoch: next_epoch,
                    cursor_edge: dep_head,
                    last_edge: EDGE_NONE,
                    visited_count: 0,
                }
            }
            SubscriberId::Effect(effect_id) => {
                let slot: SlotId = effect_id.slot();
                let Self { effects, edges, .. } = self;
                let Some(entry) = effects.get_mut(slot.as_usize()) else {
                    return false;
                };
                if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
                    return false;
                }
                let dep_head: u32 = entry.get_dep_head();
                let mut next_epoch: u32 = entry.get_dep_epoch().wrapping_add(1);
                if next_epoch == 0 {
                    let mut cur: u32 = dep_head;
                    while cur != EDGE_NONE {
                        let edge: &mut ReactiveEdge = &mut edges[cur as usize];
                        edge.set_epoch(0);
                        cur = edge.get_next_dep();
                    }
                    next_epoch = 1;
                }
                entry.set_dep_epoch(next_epoch);
                ObserverFrame {
                    sub_tag: encode_effect_sub_tag(slot.get_index()),
                    generation: slot.get_generation(),
                    epoch: next_epoch,
                    cursor_edge: dep_head,
                    last_edge: EDGE_NONE,
                    visited_count: 0,
                }
            }
        };
        self.get_mut_observer_stack().push(Some(frame));
        let _: bool = set_tracking_active(true);
        true
    }

    /// Pops the top tracking frame without sweeping dependencies (used on panic unwind or recursive borrow bailout).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    pub(crate) fn abort_tracking(&mut self) {
        let _: Option<Option<ObserverFrame>> = self.get_mut_observer_stack().pop();
        self.sync_tracking_active();
    }

    /// Finds an existing live edge `(source_tag, sub_tag)` in O(1) using `edge_index` or the shorter `<= 16` adjacency list.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    /// - `u32` - Packed source tag.
    /// - `u32` - Packed subscriber tag.
    /// - `u32` - Subscriber's `dep_head` edge index.
    /// - `u32` - Subscriber's current `dep_count`.
    /// - `bool` - Whether the subscriber is indexed in `edge_index`.
    ///
    /// # Returns
    ///
    /// - `u32` - Existing edge slab index or `EDGE_NONE` when absent.
    #[must_use]
    fn find_existing_edge(
        &self,
        source_tag: u32,
        sub_tag: u32,
        sub_dep_head: u32,
        sub_dep_count: u32,
        sub_dep_indexed: bool,
    ) -> u32 {
        if sub_dep_head == EDGE_NONE {
            return EDGE_NONE;
        }
        let (src_sub_head, src_sub_count): (u32, u32) = if is_memo_source_tag(source_tag) {
            let Some(entry) = self.get_memos().get(decode_edge_tag_index(source_tag)) else {
                return EDGE_NONE;
            };
            (entry.get_sub_head(), entry.get_sub_count())
        } else {
            let Some(entry) = self.get_signals().get(decode_edge_tag_index(source_tag)) else {
                return EDGE_NONE;
            };
            (entry.get_sub_head(), entry.get_sub_count())
        };
        if src_sub_head == EDGE_NONE {
            return EDGE_NONE;
        }
        if sub_dep_indexed {
            let key: u64 = edge_index_key(source_tag, sub_tag);
            return self
                .get_edge_index()
                .get(&key)
                .copied()
                .unwrap_or(EDGE_NONE);
        }
        let edges: &[ReactiveEdge] = self.get_edges();
        if sub_dep_count <= src_sub_count {
            let mut cur: u32 = sub_dep_head;
            while cur != EDGE_NONE {
                let edge: &ReactiveEdge = &edges[cur as usize];
                if edge.get_source_tag() == source_tag {
                    return cur;
                }
                cur = edge.get_next_dep();
            }
        } else {
            let mut cur: u32 = src_sub_head;
            while cur != EDGE_NONE {
                let edge: &ReactiveEdge = &edges[cur as usize];
                if edge.get_sub_tag() == sub_tag {
                    return cur;
                }
                cur = edge.get_next_sub();
            }
        }
        EDGE_NONE
    }

    /// Allocates or recycles an intrusive edge and links it in O(1) into both the source subscriber list and subscriber dependency list.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `u32` - Packed source tag.
    /// - `u32` - Packed subscriber tag.
    /// - `u32` - Existing dependency edge before which the new edge should be inserted (`EDGE_NONE` appends at tail).
    /// - `u32` - Tracking epoch stamped onto the new edge.
    ///
    /// # Returns
    ///
    /// - `u32` - Allocated edge slab index.
    fn link_edge(&mut self, source_tag: u32, sub_tag: u32, before_dep: u32, epoch: u32) -> u32 {
        let Self {
            signals,
            memos,
            effects,
            edges,
            free_edges,
            edge_index,
            edge_alloc_count,
            ..
        } = self;
        let edge_idx: u32 = if let Some(recycled) = free_edges.pop() {
            recycled
        } else {
            let next_idx: u32 = edges.len() as u32;
            edges.push(ReactiveEdge {
                source_tag: EDGE_NONE,
                sub_tag: EDGE_NONE,
                prev_sub: EDGE_NONE,
                next_sub: EDGE_NONE,
                prev_dep: EDGE_NONE,
                next_dep: EDGE_NONE,
                epoch: 0,
            });
            next_idx
        };
        *edge_alloc_count = edge_alloc_count.wrapping_add(1);
        let src_idx: usize = decode_edge_tag_index(source_tag);
        let prev_sub: u32 = if is_memo_source_tag(source_tag) {
            let memo: &mut MemoEntry = &mut memos[src_idx];
            let tail: u32 = memo.get_sub_tail();
            if tail == EDGE_NONE {
                memo.set_sub_head(edge_idx);
            }
            memo.set_sub_tail(edge_idx);
            let next_count: u32 = memo.get_sub_count().saturating_add(1);
            memo.set_sub_count(next_count);
            tail
        } else {
            let sig: &mut SignalEntry = &mut signals[src_idx];
            let tail: u32 = sig.get_sub_tail();
            if tail == EDGE_NONE {
                sig.set_sub_head(edge_idx);
            }
            sig.set_sub_tail(edge_idx);
            let next_count: u32 = sig.get_sub_count().saturating_add(1);
            sig.set_sub_count(next_count);
            sig.set_notified_epoch(0);
            tail
        };
        if prev_sub != EDGE_NONE {
            edges[prev_sub as usize].set_next_sub(edge_idx);
        }
        let (prev_dep, next_dep): (u32, u32) = if before_dep != EDGE_NONE {
            let before_prev: u32 = edges[before_dep as usize].get_prev_dep();
            edges[before_dep as usize].set_prev_dep(edge_idx);
            if before_prev != EDGE_NONE {
                edges[before_prev as usize].set_next_dep(edge_idx);
            }
            (before_prev, before_dep)
        } else {
            let sub_idx: usize = decode_edge_tag_index(sub_tag);
            let tail: u32 = if is_effect_sub_tag(sub_tag) {
                effects[sub_idx].get_dep_tail()
            } else {
                memos[sub_idx].get_dep_tail()
            };
            if tail != EDGE_NONE {
                edges[tail as usize].set_next_dep(edge_idx);
            }
            (tail, EDGE_NONE)
        };
        let edge: &mut ReactiveEdge = &mut edges[edge_idx as usize];
        edge.set_source_tag(source_tag);
        edge.set_sub_tag(sub_tag);
        edge.set_prev_sub(prev_sub);
        edge.set_next_sub(EDGE_NONE);
        edge.set_prev_dep(prev_dep);
        edge.set_next_dep(next_dep);
        edge.set_epoch(epoch);
        let sub_idx: usize = decode_edge_tag_index(sub_tag);
        let (now_indexed, promoted_head): (bool, u32) = if is_effect_sub_tag(sub_tag) {
            let eff: &mut EffectEntry = &mut effects[sub_idx];
            if prev_dep == EDGE_NONE {
                eff.set_dep_head(edge_idx);
            }
            if next_dep == EDGE_NONE {
                eff.set_dep_tail(edge_idx);
            }
            let next_count: u32 = eff.get_dep_count().saturating_add(1);
            eff.set_dep_count(next_count);
            if eff.get_dep_indexed() {
                (true, EDGE_NONE)
            } else if next_count > EDGE_INDEX_THRESHOLD {
                eff.set_dep_indexed(true);
                (false, eff.get_dep_head())
            } else {
                (false, EDGE_NONE)
            }
        } else {
            let memo: &mut MemoEntry = &mut memos[sub_idx];
            if prev_dep == EDGE_NONE {
                memo.set_dep_head(edge_idx);
            }
            if next_dep == EDGE_NONE {
                memo.set_dep_tail(edge_idx);
            }
            let next_count: u32 = memo.get_dep_count().saturating_add(1);
            memo.set_dep_count(next_count);
            if memo.get_dep_indexed() {
                (true, EDGE_NONE)
            } else if next_count > EDGE_INDEX_THRESHOLD {
                memo.set_dep_indexed(true);
                (false, memo.get_dep_head())
            } else {
                (false, EDGE_NONE)
            }
        };
        if now_indexed {
            let key: u64 = edge_index_key(source_tag, sub_tag);
            let _: Option<u32> = edge_index.insert(key, edge_idx);
        } else if promoted_head != EDGE_NONE {
            let mut cur: u32 = promoted_head;
            while cur != EDGE_NONE {
                let cur_edge: &ReactiveEdge = &edges[cur as usize];
                let key: u64 = edge_index_key(cur_edge.get_source_tag(), sub_tag);
                let _: Option<u32> = edge_index.insert(key, cur);
                cur = cur_edge.get_next_dep();
            }
        }
        edge_idx
    }

    /// Unlinks edge `edge_idx` from both source and subscriber doubly-linked lists in O(1) and returns it to `free_edges`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `u32` - Edge slab index to unlink and recycle.
    fn unlink_edge(&mut self, edge_idx: u32) {
        let Self {
            signals,
            memos,
            effects,
            edges,
            free_edges,
            edge_index,
            observer_stack,
            ..
        } = self;
        let Some(edge_copy) = edges.get(edge_idx as usize).copied() else {
            return;
        };
        let source_tag: u32 = edge_copy.get_source_tag();
        if source_tag == EDGE_NONE {
            return;
        }
        let sub_tag: u32 = edge_copy.get_sub_tag();
        let prev_sub: u32 = edge_copy.get_prev_sub();
        let next_sub: u32 = edge_copy.get_next_sub();
        let prev_dep: u32 = edge_copy.get_prev_dep();
        let next_dep: u32 = edge_copy.get_next_dep();
        let edge_epoch: u32 = edge_copy.get_epoch();
        if prev_sub != EDGE_NONE {
            edges[prev_sub as usize].set_next_sub(next_sub);
        }
        if next_sub != EDGE_NONE {
            edges[next_sub as usize].set_prev_sub(prev_sub);
        }
        let src_idx: usize = decode_edge_tag_index(source_tag);
        if is_memo_source_tag(source_tag) {
            if let Some(memo) = memos.get_mut(src_idx) {
                if memo.get_sub_head() == edge_idx {
                    memo.set_sub_head(next_sub);
                }
                if memo.get_sub_tail() == edge_idx {
                    memo.set_sub_tail(prev_sub);
                }
                let next_count: u32 = memo.get_sub_count().saturating_sub(1);
                memo.set_sub_count(next_count);
            }
        } else if let Some(sig) = signals.get_mut(src_idx) {
            if sig.get_sub_head() == edge_idx {
                sig.set_sub_head(next_sub);
            }
            if sig.get_sub_tail() == edge_idx {
                sig.set_sub_tail(prev_sub);
            }
            let next_count: u32 = sig.get_sub_count().saturating_sub(1);
            sig.set_sub_count(next_count);
        }
        if prev_dep != EDGE_NONE {
            edges[prev_dep as usize].set_next_dep(next_dep);
        }
        if next_dep != EDGE_NONE {
            edges[next_dep as usize].set_prev_dep(prev_dep);
        }
        let sub_idx: usize = decode_edge_tag_index(sub_tag);
        let was_indexed: bool = if is_effect_sub_tag(sub_tag) {
            if let Some(eff) = effects.get_mut(sub_idx) {
                if eff.get_dep_head() == edge_idx {
                    eff.set_dep_head(next_dep);
                }
                if eff.get_dep_tail() == edge_idx {
                    eff.set_dep_tail(prev_dep);
                }
                let next_count: u32 = eff.get_dep_count().saturating_sub(1);
                eff.set_dep_count(next_count);
                let indexed: bool = eff.get_dep_indexed();
                if next_count == 0 {
                    eff.set_dep_indexed(false);
                }
                indexed
            } else {
                false
            }
        } else if let Some(memo) = memos.get_mut(sub_idx) {
            if memo.get_dep_head() == edge_idx {
                memo.set_dep_head(next_dep);
            }
            if memo.get_dep_tail() == edge_idx {
                memo.set_dep_tail(prev_dep);
            }
            let next_count: u32 = memo.get_dep_count().saturating_sub(1);
            memo.set_dep_count(next_count);
            let indexed: bool = memo.get_dep_indexed();
            if next_count == 0 {
                memo.set_dep_indexed(false);
            }
            indexed
        } else {
            false
        };
        if was_indexed {
            let key: u64 = edge_index_key(source_tag, sub_tag);
            let _: Option<u32> = edge_index.remove(&key);
        }
        for frame_opt in observer_stack.iter_mut() {
            if let Some(frame) = frame_opt.as_mut()
                && frame.get_sub_tag() == sub_tag
            {
                if frame.get_cursor_edge() == edge_idx {
                    frame.set_cursor_edge(next_dep);
                }
                if frame.get_last_edge() == edge_idx {
                    frame.set_last_edge(EDGE_NONE);
                }
                if edge_epoch == frame.get_epoch() {
                    let next_visited: u32 = frame.get_visited_count().saturating_sub(1);
                    frame.set_visited_count(next_visited);
                }
            }
        }
        let dead_edge: &mut ReactiveEdge = &mut edges[edge_idx as usize];
        dead_edge.set_source_tag(EDGE_NONE);
        dead_edge.set_sub_tag(EDGE_NONE);
        dead_edge.set_prev_sub(EDGE_NONE);
        dead_edge.set_next_sub(EDGE_NONE);
        dead_edge.set_prev_dep(EDGE_NONE);
        dead_edge.set_next_dep(EDGE_NONE);
        dead_edge.set_epoch(0);
        free_edges.push(edge_idx);
    }

    /// Records `dependency` on the currently executing observer using O(1) epoch stamping without tail-truncation thrashing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `DependencyId` - The dependency accessed during evaluation.
    pub(crate) fn track_dependency(&mut self, dependency: DependencyId) {
        let Some(Some(frame)) = self.get_observer_stack().last().copied() else {
            return;
        };
        let sub_tag: u32 = frame.get_sub_tag();
        let sub_gen: u32 = frame.get_generation();
        let epoch: u32 = frame.get_epoch();
        let cursor_edge: u32 = frame.get_cursor_edge();
        let last_edge: u32 = frame.get_last_edge();
        let source_tag: u32 = match dependency {
            DependencyId::Signal(sig_id) => {
                let slot: SlotId = sig_id.slot();
                let Some(entry) = self.get_signals().get(slot.as_usize()) else {
                    return;
                };
                if entry.get_generation() != slot.get_generation() || entry.get_value().is_empty() {
                    return;
                }
                encode_signal_source_tag(slot.get_index())
            }
            DependencyId::Memo(memo_id) => {
                let slot: SlotId = memo_id.slot();
                let Some(entry) = self.get_memos().get(slot.as_usize()) else {
                    return;
                };
                if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
                    return;
                }
                encode_memo_source_tag(slot.get_index())
            }
        };
        let (sub_dep_head, sub_dep_count, sub_dep_indexed): (u32, u32, bool) =
            if is_effect_sub_tag(sub_tag) {
                let Some(entry) = self.get_effects().get(decode_edge_tag_index(sub_tag)) else {
                    return;
                };
                if entry.get_generation() != sub_gen || !entry.get_alive() {
                    return;
                }
                (
                    entry.get_dep_head(),
                    entry.get_dep_count(),
                    entry.get_dep_indexed(),
                )
            } else {
                let Some(entry) = self.get_memos().get(decode_edge_tag_index(sub_tag)) else {
                    return;
                };
                if entry.get_generation() != sub_gen || !entry.get_alive() {
                    return;
                }
                (
                    entry.get_dep_head(),
                    entry.get_dep_count(),
                    entry.get_dep_indexed(),
                )
            };
        if cursor_edge != EDGE_NONE {
            let edge: &mut ReactiveEdge = &mut self.get_mut_edges()[cursor_edge as usize];
            if edge.get_source_tag() == source_tag {
                let first_visit: bool = edge.get_epoch() != epoch;
                edge.set_epoch(epoch);
                let next_dep: u32 = edge.get_next_dep();
                if let Some(Some(top)) = self.get_mut_observer_stack().last_mut() {
                    top.set_cursor_edge(next_dep);
                    top.set_last_edge(cursor_edge);
                    if first_visit {
                        let next_visited: u32 = top.get_visited_count().saturating_add(1);
                        top.set_visited_count(next_visited);
                    }
                }
                return;
            }
            if last_edge != EDGE_NONE
                && self.get_edges()[last_edge as usize].get_source_tag() == source_tag
            {
                return;
            }
            let lookahead: u32 = self.get_edges()[cursor_edge as usize].get_next_dep();
            if lookahead != EDGE_NONE {
                let next_edge: &mut ReactiveEdge = &mut self.get_mut_edges()[lookahead as usize];
                if next_edge.get_source_tag() == source_tag {
                    let first_visit: bool = next_edge.get_epoch() != epoch;
                    next_edge.set_epoch(epoch);
                    let after_lookahead: u32 = next_edge.get_next_dep();
                    if let Some(Some(top)) = self.get_mut_observer_stack().last_mut() {
                        top.set_cursor_edge(after_lookahead);
                        top.set_last_edge(lookahead);
                        if first_visit {
                            let next_visited: u32 = top.get_visited_count().saturating_add(1);
                            top.set_visited_count(next_visited);
                        }
                    }
                    return;
                }
            }
        } else if last_edge != EDGE_NONE
            && self.get_edges()[last_edge as usize].get_source_tag() == source_tag
        {
            return;
        }
        let existing_edge: u32 = self.find_existing_edge(
            source_tag,
            sub_tag,
            sub_dep_head,
            sub_dep_count,
            sub_dep_indexed,
        );
        if existing_edge != EDGE_NONE {
            let edge: &mut ReactiveEdge = &mut self.get_mut_edges()[existing_edge as usize];
            let first_visit: bool = edge.get_epoch() != epoch;
            let existing_next: u32 = edge.get_next_dep();
            if first_visit {
                edge.set_epoch(epoch);
            }
            if let Some(Some(top)) = self.get_mut_observer_stack().last_mut() {
                top.set_last_edge(existing_edge);
                if first_visit {
                    top.set_cursor_edge(existing_next);
                    let next_visited: u32 = top.get_visited_count().saturating_add(1);
                    top.set_visited_count(next_visited);
                }
            }
            return;
        }
        let new_edge: u32 = self.link_edge(source_tag, sub_tag, cursor_edge, epoch);
        if let Some(Some(top)) = self.get_mut_observer_stack().last_mut() {
            top.set_last_edge(new_edge);
            let next_visited: u32 = top.get_visited_count().saturating_add(1);
            top.set_visited_count(next_visited);
        }
    }

    /// Pops the top tracking frame and sweeps only truly unvisited edges (`edge.epoch != current_epoch`), exiting in O(1) when all edges were visited.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    pub(crate) fn finish_tracking(&mut self) {
        let popped: Option<Option<ObserverFrame>> = self.get_mut_observer_stack().pop();
        self.sync_tracking_active();
        let Some(Some(frame)) = popped else {
            return;
        };
        let sub_tag: u32 = frame.get_sub_tag();
        let sub_gen: u32 = frame.get_generation();
        let epoch: u32 = frame.get_epoch();
        let visited_count: u32 = frame.get_visited_count();
        let (dep_head, dep_count): (u32, u32) = if is_effect_sub_tag(sub_tag) {
            let Some(entry) = self.get_effects().get(decode_edge_tag_index(sub_tag)) else {
                return;
            };
            if entry.get_generation() != sub_gen || !entry.get_alive() {
                return;
            }
            (entry.get_dep_head(), entry.get_dep_count())
        } else {
            let Some(entry) = self.get_memos().get(decode_edge_tag_index(sub_tag)) else {
                return;
            };
            if entry.get_generation() != sub_gen || !entry.get_alive() {
                return;
            }
            (entry.get_dep_head(), entry.get_dep_count())
        };
        if visited_count >= dep_count {
            return;
        }
        let mut cur: u32 = dep_head;
        while cur != EDGE_NONE {
            let (next_dep, edge_epoch): (u32, u32) = {
                let edge: &ReactiveEdge = &self.get_edges()[cur as usize];
                (edge.get_next_dep(), edge.get_epoch())
            };
            if edge_epoch != epoch {
                self.unlink_edge(cur);
            }
            cur = next_dep;
        }
    }

    /// Drains pending effects into the reusable batch buffer while preserving `pending_effects` capacity and tracking depth order.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `Vec<(u32, EffectId)>` - Reusable caller-owned batch buffer returned from the prior flush step.
    ///
    /// # Returns
    ///
    /// - `FlushStep` - Next single effect, batch with sortedness flag, or `FlushStep::Done`.
    pub(crate) fn drain_pending_flush_step(
        &mut self,
        mut batch: Vec<(u32, EffectId)>,
    ) -> FlushStep {
        let pending_len: usize = self.get_pending_effects().len();
        if pending_len == 0 {
            set_has_pending_effects(false);
            if batch.capacity() > self.get_flush_batch_scratch().capacity() {
                self.set_flush_batch_scratch(batch);
            }
            self.set_flushing(false);
            return FlushStep::Done;
        }
        if pending_len == 1 {
            if batch.capacity() > self.get_flush_batch_scratch().capacity() {
                self.set_flush_batch_scratch(batch);
            }
            if let Some(eff_id) = self.get_mut_pending_effects().pop() {
                set_has_pending_effects(false);
                return FlushStep::Single(eff_id);
            }
            set_has_pending_effects(false);
            self.set_flushing(false);
            return FlushStep::Done;
        }
        if batch.capacity() < self.get_flush_batch_scratch().capacity() {
            batch = take(self.get_mut_flush_batch_scratch());
        }
        let Self {
            effects,
            pending_effects,
            flush_sort_scratch,
            ..
        } = self;
        batch.clear();
        if batch.capacity() < pending_effects.len() {
            batch.reserve(pending_effects.len() - batch.capacity());
        }
        let mut prev_depth: u32 = 0;
        let mut min_depth: u32 = u32::MAX;
        let mut max_depth: u32 = 0;
        let mut is_sorted: bool = true;
        for eff_id in pending_effects.drain(..) {
            let slot: SlotId = eff_id.slot();
            if let Some(entry) = effects.get(slot.as_usize())
                && entry.get_generation() == slot.get_generation()
                && entry.get_alive()
            {
                let depth: u32 = entry.get_depth();
                if depth < prev_depth {
                    is_sorted = false;
                }
                if depth < min_depth {
                    min_depth = depth;
                }
                if depth > max_depth {
                    max_depth = depth;
                }
                prev_depth = depth;
                batch.push((depth, eff_id));
            }
        }
        set_has_pending_effects(false);
        if !is_sorted && batch.len() > 24 && max_depth.saturating_sub(min_depth) <= 255 {
            let span: usize = (max_depth - min_depth) as usize + 1;
            let mut counts: [usize; 256] = [0; 256];
            for &(depth, _) in batch.iter() {
                counts[(depth - min_depth) as usize] += 1;
            }
            let mut offset: usize = 0;
            for count_slot in counts.iter_mut().take(span) {
                let c_val: usize = *count_slot;
                *count_slot = offset;
                offset += c_val;
            }
            let total_len: usize = batch.len();
            flush_sort_scratch.clear();
            flush_sort_scratch.resize(total_len, batch[0]);
            for &(depth, eff_id) in batch.iter() {
                let bucket: usize = (depth - min_depth) as usize;
                let dst: usize = counts[bucket];
                counts[bucket] = dst + 1;
                flush_sort_scratch[dst] = (depth, eff_id);
            }
            swap(&mut batch, flush_sort_scratch);
            is_sorted = true;
        }
        if batch.is_empty() {
            if batch.capacity() > self.get_flush_batch_scratch().capacity() {
                self.set_flush_batch_scratch(batch);
            }
            self.set_flushing(false);
            FlushStep::Done
        } else {
            FlushStep::Batch(batch, is_sorted)
        }
    }

    /// Extracts upstream `MemoId` dependencies for `NodeState::Check` memo slot `memo_idx` without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `usize` - Memo arena slot index.
    ///
    /// # Returns
    ///
    /// - `Option<MemoCheckDeps>` - Snapshot of upstream memo dependencies, or `None` when zero upstream memos exist.
    pub(crate) fn collect_check_memos(&mut self, memo_idx: usize) -> Option<MemoCheckDeps> {
        let Self {
            memos,
            edges,
            check_scratch,
            ..
        } = self;
        let dep_head: u32 = memos.get(memo_idx)?.get_dep_head();
        let mut inline_buf: [MemoId; 4] = [MemoId::default(); 4];
        let mut inline_len: usize = 0;
        let mut spill_start: Option<usize> = None;
        let mut cur: u32 = dep_head;
        while cur != EDGE_NONE {
            let edge: &ReactiveEdge = &edges[cur as usize];
            let source_tag: u32 = edge.get_source_tag();
            if is_memo_source_tag(source_tag) {
                let src_idx: usize = decode_edge_tag_index(source_tag);
                if let Some(parent_entry) = memos.get(src_idx) {
                    let parent_memo: MemoId = MemoId::from_slot(SlotId::new(
                        src_idx as u32,
                        parent_entry.get_generation(),
                    ));
                    if spill_start.is_some() {
                        check_scratch.push(parent_memo);
                    } else if inline_len < inline_buf.len() {
                        inline_buf[inline_len] = parent_memo;
                        inline_len += 1;
                    } else {
                        let start: usize = check_scratch.len();
                        check_scratch.extend_from_slice(&inline_buf);
                        check_scratch.push(parent_memo);
                        spill_start = Some(start);
                    }
                }
            }
            cur = edge.get_next_dep();
        }
        if let Some(start) = spill_start {
            Some(MemoCheckDeps::Spill(start, check_scratch.len()))
        } else if inline_len == 0 {
            None
        } else {
            Some(MemoCheckDeps::Inline(inline_buf, inline_len as u8))
        }
    }

    /// Propagates dirty flags downstream from a signal using inline fast paths for 1..=2 subscribers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `usize` - Signal arena slot index (used only for `DirtyTarget::Many`).
    /// - `DirtyTarget` - Pre-extracted subscriber dispatch target.
    #[inline]
    pub(crate) fn propagate_signal_dirty(&mut self, signal_idx: usize, target: DirtyTarget) {
        match target {
            DirtyTarget::Empty => {}
            DirtyTarget::One(sub_tag) => {
                self.mark_single_subscriber_dirty(sub_tag, false);
            }
            DirtyTarget::Two(first, second) => {
                self.mark_single_subscriber_dirty(first, false);
                self.mark_single_subscriber_dirty(second, false);
            }
            DirtyTarget::Many => {
                self.mark_signal_subscribers_dirty(signal_idx);
            }
        }
    }

    /// Propagates dirty flags downstream from a recomputed memo using inline fast paths for 1..=2 subscribers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `usize` - Memo arena slot index (used only for `DirtyTarget::Many`).
    /// - `DirtyTarget` - Pre-extracted subscriber dispatch target.
    #[inline]
    pub(crate) fn propagate_memo_dirty(&mut self, memo_idx: usize, target: DirtyTarget) {
        match target {
            DirtyTarget::Empty => {}
            DirtyTarget::One(sub_tag) => {
                self.mark_single_subscriber_dirty(sub_tag, true);
            }
            DirtyTarget::Two(first, second) => {
                self.mark_single_subscriber_dirty(first, true);
                self.mark_single_subscriber_dirty(second, true);
            }
            DirtyTarget::Many => {
                self.mark_memo_subscribers_dirty(memo_idx);
            }
        }
    }

    /// Schedules a single dirty effect without touching `dirty_queue`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `u32` - Packed effect subscriber tag to schedule or flag while frozen.
    /// - `bool` - `true` when propagating from a pulled memo recomputation.
    #[inline(always)]
    fn schedule_dirty_effect(&mut self, sub_tag: u32, from_memo: bool) {
        let Self {
            effects,
            observer_stack,
            pending_effects,
            ..
        } = self;
        if from_memo
            && !observer_stack.is_empty()
            && observer_stack.iter().any(|frame: &Option<ObserverFrame>| {
                matches!(frame, Some(active) if active.get_sub_tag() == sub_tag)
            })
        {
            return;
        }
        let eff_idx: usize = decode_edge_tag_index(sub_tag);
        if let Some(entry) = effects.get_mut(eff_idx)
            && entry.get_alive()
        {
            if entry.get_frozen_depth() > 0 {
                entry.set_pending_while_frozen(true);
            } else if !entry.get_scheduled() {
                entry.set_scheduled(true);
                let was_empty: bool = pending_effects.is_empty();
                let eff_id: EffectId =
                    EffectId::from_slot(SlotId::new(eff_idx as u32, entry.get_generation()));
                pending_effects.push(eff_id);
                set_has_pending_effects(true);
                if was_empty {
                    notify_host_work_scheduled();
                }
            }
        }
    }

    /// Marks a single direct subscriber dirty and walks linear 1-subscriber memo chains in registers before spilling to `dirty_queue`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `u32` - Packed direct downstream subscriber tag.
    /// - `bool` - `true` when propagating from a pulled memo recomputation.
    #[inline]
    fn mark_single_subscriber_dirty(&mut self, first_sub: u32, from_memo: bool) {
        let mut cur_sub: u32 = first_sub;
        let mut target_state: NodeState = NodeState::Dirty;
        loop {
            if is_effect_sub_tag(cur_sub) {
                self.schedule_dirty_effect(cur_sub, from_memo);
                return;
            }
            let idx: usize = decode_edge_tag_index(cur_sub);
            let sub_head: u32 = {
                let Some(entry) = self.get_mut_memos().get_mut(idx) else {
                    return;
                };
                if !entry.get_alive() {
                    return;
                }
                let cur_state: NodeState = entry.get_state();
                let check_covered: bool =
                    cur_state == NodeState::Check && target_state == NodeState::Check;
                if cur_state == NodeState::Dirty || check_covered {
                    return;
                }
                entry.set_state(target_state);
                entry.get_sub_head()
            };
            let next_target: DirtyTarget = self.dirty_target_from_head(sub_head);
            match next_target {
                DirtyTarget::Empty => return,
                DirtyTarget::One(next_sub) => {
                    cur_sub = next_sub;
                    target_state = NodeState::Check;
                }
                DirtyTarget::Two(first, second) => {
                    let dq: &mut Vec<(u32, NodeState)> = self.get_mut_dirty_queue();
                    dq.clear();
                    dq.push((first, NodeState::Check));
                    dq.push((second, NodeState::Check));
                    self.drain_dirty_queue(from_memo);
                    return;
                }
                DirtyTarget::Many => {
                    let Self {
                        edges, dirty_queue, ..
                    } = self;
                    dirty_queue.clear();
                    let mut cur_edge: u32 = sub_head;
                    while cur_edge != EDGE_NONE {
                        let edge: &ReactiveEdge = &edges[cur_edge as usize];
                        dirty_queue.push((edge.get_sub_tag(), NodeState::Check));
                        cur_edge = edge.get_next_sub();
                    }
                    self.drain_dirty_queue(from_memo);
                    return;
                }
            }
        }
    }

    /// Propagates dirty flags downstream from signal slot `signal_idx`, scheduling direct effects inline and queuing downstream memos in strict BFS order.
    ///
    /// # Arguments
    ///
    /// - `usize` - Signal arena slot index.
    pub(crate) fn mark_signal_subscribers_dirty(&mut self, signal_idx: usize) {
        let Self {
            signals,
            effects,
            edges,
            pending_effects,
            dirty_queue,
            ..
        } = self;
        dirty_queue.clear();
        let was_empty: bool = pending_effects.is_empty();
        let mut scheduled_any: bool = false;
        if let Some(entry) = signals.get(signal_idx) {
            let mut cur: u32 = entry.get_sub_head();
            while cur != EDGE_NONE {
                let edge: &ReactiveEdge = &edges[cur as usize];
                let sub_tag: u32 = edge.get_sub_tag();
                if is_effect_sub_tag(sub_tag) {
                    let eff_idx: usize = decode_edge_tag_index(sub_tag);
                    if let Some(eff_entry) = effects.get_mut(eff_idx)
                        && eff_entry.get_alive()
                    {
                        if eff_entry.get_frozen_depth() > 0 {
                            eff_entry.set_pending_while_frozen(true);
                        } else if !eff_entry.get_scheduled() {
                            eff_entry.set_scheduled(true);
                            let eff_id: EffectId = EffectId::from_slot(SlotId::new(
                                eff_idx as u32,
                                eff_entry.get_generation(),
                            ));
                            pending_effects.push(eff_id);
                            set_has_pending_effects(true);
                            scheduled_any = true;
                        }
                    }
                } else {
                    dirty_queue.push((sub_tag, NodeState::Dirty));
                }
                cur = edge.get_next_sub();
            }
        }
        if scheduled_any && was_empty {
            notify_host_work_scheduled();
        }
        if !dirty_queue.is_empty() {
            self.drain_dirty_queue(false);
        }
    }

    /// Propagates dirty flags downstream from memo slot `memo_idx` in strict BFS order using the reusable scratch queue.
    ///
    /// # Arguments
    ///
    /// - `usize` - Memo arena slot index.
    pub(crate) fn mark_memo_subscribers_dirty(&mut self, memo_idx: usize) {
        let Self {
            memos,
            effects,
            edges,
            observer_stack,
            pending_effects,
            dirty_queue,
            ..
        } = self;
        dirty_queue.clear();
        let check_running: bool = !observer_stack.is_empty();
        let was_empty: bool = pending_effects.is_empty();
        let mut scheduled_any: bool = false;
        if let Some(entry) = memos.get(memo_idx) {
            let mut cur: u32 = entry.get_sub_head();
            while cur != EDGE_NONE {
                let edge: &ReactiveEdge = &edges[cur as usize];
                let sub_tag: u32 = edge.get_sub_tag();
                if is_effect_sub_tag(sub_tag) {
                    let is_running: bool = check_running
                        && observer_stack.iter().any(|frame: &Option<ObserverFrame>| {
                            matches!(frame, Some(active) if active.get_sub_tag() == sub_tag)
                        });
                    if !is_running {
                        let eff_idx: usize = decode_edge_tag_index(sub_tag);
                        if let Some(eff_entry) = effects.get_mut(eff_idx)
                            && eff_entry.get_alive()
                        {
                            if eff_entry.get_frozen_depth() > 0 {
                                eff_entry.set_pending_while_frozen(true);
                            } else if !eff_entry.get_scheduled() {
                                eff_entry.set_scheduled(true);
                                let eff_id: EffectId = EffectId::from_slot(SlotId::new(
                                    eff_idx as u32,
                                    eff_entry.get_generation(),
                                ));
                                pending_effects.push(eff_id);
                                set_has_pending_effects(true);
                                scheduled_any = true;
                            }
                        }
                    }
                } else {
                    dirty_queue.push((sub_tag, NodeState::Dirty));
                }
                cur = edge.get_next_sub();
            }
        }
        if scheduled_any && was_empty {
            notify_host_work_scheduled();
        }
        if !dirty_queue.is_empty() {
            self.drain_dirty_queue(true);
        }
    }

    /// Drains the reusable `dirty_queue` in strict FIFO BFS order, marking downstream memos and scheduling effects inline with zero allocations.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` when propagating from a pulled memo recomputation (skipping currently executing effects on `observer_stack`).
    fn drain_dirty_queue(&mut self, from_memo: bool) {
        let Self {
            memos,
            effects,
            edges,
            observer_stack,
            pending_effects,
            dirty_queue,
            ..
        } = self;
        let check_running: bool = from_memo && !observer_stack.is_empty();
        let was_empty: bool = pending_effects.is_empty();
        let mut scheduled_any: bool = false;
        let mut head: usize = 0;
        while head < dirty_queue.len() {
            let (sub_tag, target_state): (u32, NodeState) = dirty_queue[head];
            head += 1;
            if is_effect_sub_tag(sub_tag) {
                if check_running
                    && observer_stack.iter().any(|frame: &Option<ObserverFrame>| {
                        matches!(frame, Some(active) if active.get_sub_tag() == sub_tag)
                    })
                {
                    continue;
                }
                let eff_idx: usize = decode_edge_tag_index(sub_tag);
                if let Some(entry) = effects.get_mut(eff_idx)
                    && entry.get_alive()
                {
                    if entry.get_frozen_depth() > 0 {
                        entry.set_pending_while_frozen(true);
                    } else if !entry.get_scheduled() {
                        entry.set_scheduled(true);
                        let eff_id: EffectId = EffectId::from_slot(SlotId::new(
                            eff_idx as u32,
                            entry.get_generation(),
                        ));
                        pending_effects.push(eff_id);
                        set_has_pending_effects(true);
                        scheduled_any = true;
                    }
                }
            } else {
                let memo_idx: usize = decode_edge_tag_index(sub_tag);
                if let Some(entry) = memos.get_mut(memo_idx) {
                    if !entry.get_alive() {
                        continue;
                    }
                    let cur_state: NodeState = entry.get_state();
                    let check_covered: bool =
                        cur_state == NodeState::Check && target_state == NodeState::Check;
                    if cur_state == NodeState::Dirty || check_covered {
                        continue;
                    }
                    entry.set_state(target_state);
                    let mut cur_edge: u32 = entry.get_sub_head();
                    while cur_edge != EDGE_NONE {
                        let edge: &ReactiveEdge = &edges[cur_edge as usize];
                        let down_tag: u32 = edge.get_sub_tag();
                        if is_effect_sub_tag(down_tag) {
                            let is_running: bool = check_running
                                && observer_stack.iter().any(|frame: &Option<ObserverFrame>| {
                                    matches!(frame, Some(active) if active.get_sub_tag() == down_tag)
                                });
                            if !is_running {
                                let eff_idx: usize = decode_edge_tag_index(down_tag);
                                if let Some(eff_entry) = effects.get_mut(eff_idx)
                                    && eff_entry.get_alive()
                                {
                                    if eff_entry.get_frozen_depth() > 0 {
                                        eff_entry.set_pending_while_frozen(true);
                                    } else if !eff_entry.get_scheduled() {
                                        eff_entry.set_scheduled(true);
                                        let eff_id: EffectId = EffectId::from_slot(SlotId::new(
                                            eff_idx as u32,
                                            eff_entry.get_generation(),
                                        ));
                                        pending_effects.push(eff_id);
                                        set_has_pending_effects(true);
                                        scheduled_any = true;
                                    }
                                }
                            }
                        } else {
                            dirty_queue.push((down_tag, NodeState::Check));
                        }
                        cur_edge = edge.get_next_sub();
                    }
                }
            }
        }
        dirty_queue.clear();
        if scheduled_any && was_empty {
            notify_host_work_scheduled();
        }
    }

    /// Detaches a subscriber from all upstream dependencies in strict O(deg_in) time (O(1) per edge).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `SubscriberId` - Subscriber whose dependency links should be cleared.
    pub(crate) fn clear_dependencies(&mut self, subscriber: SubscriberId) {
        match subscriber {
            SubscriberId::Memo(memo_id) => {
                let slot: SlotId = memo_id.slot();
                let idx: usize = slot.as_usize();
                loop {
                    let head: u32 = match self.get_memos().get(idx) {
                        Some(entry) if entry.get_generation() == slot.get_generation() => {
                            entry.get_dep_head()
                        }
                        _ => break,
                    };
                    if head == EDGE_NONE {
                        break;
                    }
                    self.unlink_edge(head);
                }
            }
            SubscriberId::Effect(effect_id) => {
                let slot: SlotId = effect_id.slot();
                let idx: usize = slot.as_usize();
                loop {
                    let head: u32 = match self.get_effects().get(idx) {
                        Some(entry) if entry.get_generation() == slot.get_generation() => {
                            entry.get_dep_head()
                        }
                        _ => break,
                    };
                    if head == EDGE_NONE {
                        break;
                    }
                    self.unlink_edge(head);
                }
            }
        }
    }

    /// Disposes a signal slot, unlinks all subscriber edges in O(deg_out), and returns its `SignalSlot` for drop outside borrows.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `SignalId` - Signal identifier to dispose.
    ///
    /// # Returns
    ///
    /// - `SignalSlot` - Previously stored signal payload (or empty slot if already disposed).
    pub(crate) fn dispose_signal(&mut self, id: SignalId) -> SignalSlot {
        let slot: SlotId = id.slot();
        let idx: usize = slot.as_usize();
        let is_live: bool = self
            .get_signals()
            .get(idx)
            .is_some_and(|entry: &SignalEntry| {
                entry.get_generation() == slot.get_generation() && entry.get_value().is_some()
            });
        if !is_live {
            return SignalSlot::empty();
        }
        self.unlink_signal_from_scope(idx);
        loop {
            let head: u32 = self.get_signals()[idx].get_sub_head();
            if head == EDGE_NONE {
                break;
            }
            self.unlink_edge(head);
        }
        let dropped: SignalSlot = {
            let entry: &mut SignalEntry = &mut self.get_mut_signals()[idx];
            let taken: SignalSlot = entry.get_mut_value().take();
            let next_gen: u32 = entry.get_generation().wrapping_add(1);
            entry.set_generation(next_gen);
            taken
        };
        self.get_mut_free_signals().push(slot.get_index());
        dropped
    }

    /// Disposes a memo slot, unlinking all incoming and outgoing edges in O(deg), and returns its cached `SignalSlot`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `MemoId` - Memo identifier to dispose.
    ///
    /// # Returns
    ///
    /// - `SignalSlot` - Previously cached memo payload (or empty slot if already disposed).
    pub(crate) fn dispose_memo(&mut self, id: MemoId) -> SignalSlot {
        let slot: SlotId = id.slot();
        let idx: usize = slot.as_usize();
        let is_live: bool = self.get_memos().get(idx).is_some_and(|entry: &MemoEntry| {
            entry.get_generation() == slot.get_generation() && entry.get_alive()
        });
        if !is_live {
            return SignalSlot::empty();
        }
        self.unlink_memo_from_scope(idx);
        self.clear_dependencies(SubscriberId::Memo(id));
        loop {
            let head: u32 = self.get_memos()[idx].get_sub_head();
            if head == EDGE_NONE {
                break;
            }
            self.unlink_edge(head);
        }
        let dropped: SignalSlot = {
            let entry: &mut MemoEntry = &mut self.get_mut_memos()[idx];
            entry.set_alive(false);
            let taken: SignalSlot = entry.get_mut_value().take();
            entry.set_compute(None);
            entry.set_owner_isolation(None);
            let next_gen: u32 = entry.get_generation().wrapping_add(1);
            entry.set_generation(next_gen);
            taken
        };
        self.get_mut_free_memos().push(slot.get_index());
        dropped
    }

    /// Disposes an effect slot and unlinks all dependency edges in O(deg_in).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `EffectId` - Effect identifier to dispose.
    pub(crate) fn dispose_effect(&mut self, id: EffectId) {
        let slot: SlotId = id.slot();
        let idx: usize = slot.as_usize();
        let is_live: bool = self
            .get_effects()
            .get(idx)
            .is_some_and(|entry: &EffectEntry| {
                entry.get_generation() == slot.get_generation() && entry.get_alive()
            });
        if !is_live {
            return;
        }
        self.unlink_effect_from_scope(idx);
        self.clear_dependencies(SubscriberId::Effect(id));
        if let Some(entry) = self.get_mut_effects().get_mut(idx) {
            entry.set_alive(false);
            entry.set_scheduled(false);
            entry.set_frozen_depth(0);
            entry.set_pending_while_frozen(false);
            entry.set_callback(None);
            entry.set_owner_isolation(None);
            let next_gen: u32 = entry.get_generation().wrapping_add(1);
            entry.set_generation(next_gen);
            self.get_mut_free_effects().push(slot.get_index());
        }
    }

    /// Collects all resources belonging to a scope and marks them disposed, returning cleanup closures.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `ScopeId` - Scope identifier to dispose recursively.
    ///
    /// # Returns
    ///
    /// - `Vec<Box<dyn FnOnce()>>` - Cleanup callbacks to execute outside the runtime borrow.
    pub(crate) fn dispose_scope_collect(&mut self, id: ScopeId) -> Vec<Box<dyn FnOnce()>> {
        let mut all_cleanups: Vec<Box<dyn FnOnce()>> = Vec::new();
        let root_slot: SlotId = id.slot();
        let root_idx: usize = root_slot.as_usize();
        let is_live: bool = self
            .get_scopes()
            .get(root_idx)
            .is_some_and(|entry: &ScopeEntry| {
                entry.get_generation() == root_slot.get_generation() && entry.get_alive()
            });
        if !is_live {
            return all_cleanups;
        }
        self.unlink_scope_from_parent(root_idx);
        let Self {
            signals,
            memos,
            effects,
            scopes,
            free_scopes,
            scope_stack_scratch,
            dispose_effects_scratch,
            dispose_memos_scratch,
            dispose_signals_scratch,
            ..
        } = self;
        dispose_effects_scratch.clear();
        dispose_memos_scratch.clear();
        dispose_signals_scratch.clear();
        scope_stack_scratch.clear();
        scope_stack_scratch.push(id);
        while let Some(current_id) = scope_stack_scratch.pop() {
            let slot: SlotId = current_id.slot();
            let s_idx: usize = slot.as_usize();
            let Some(entry) = scopes.get_mut(s_idx) else {
                continue;
            };
            if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
                continue;
            }
            entry.set_alive(false);
            entry.set_frozen(false);
            entry.set_parent(None);
            let child_head: u32 = entry.get_child_head();
            let effect_head: u32 = entry.get_effect_head();
            let memo_head: u32 = entry.get_memo_head();
            let signal_head: u32 = entry.get_signal_head();
            entry.set_child_head(EDGE_NONE);
            entry.set_effect_head(EDGE_NONE);
            entry.set_memo_head(EDGE_NONE);
            entry.set_signal_head(EDGE_NONE);
            entry.set_prev_sibling(EDGE_NONE);
            entry.set_next_sibling(EDGE_NONE);
            let next_gen: u32 = entry.get_generation().wrapping_add(1);
            entry.set_generation(next_gen);
            if let Some(mut boxed_cleanups) = entry.get_mut_cleanups().take() {
                if all_cleanups.is_empty() {
                    all_cleanups = *boxed_cleanups;
                } else {
                    all_cleanups.append(&mut boxed_cleanups);
                }
            }
            free_scopes.push(slot.get_index());
            let mut cur_child: u32 = child_head;
            while cur_child != EDGE_NONE {
                let c_entry: &mut ScopeEntry = &mut scopes[cur_child as usize];
                let next_c: u32 = c_entry.get_next_sibling();
                c_entry.set_prev_sibling(EDGE_NONE);
                c_entry.set_next_sibling(EDGE_NONE);
                c_entry.set_parent(None);
                if c_entry.get_alive() {
                    scope_stack_scratch.push(ScopeId::from_slot(SlotId::new(
                        cur_child,
                        c_entry.get_generation(),
                    )));
                }
                cur_child = next_c;
            }
            let mut cur_eff: u32 = effect_head;
            while cur_eff != EDGE_NONE {
                let e_entry: &mut EffectEntry = &mut effects[cur_eff as usize];
                let next_e: u32 = e_entry.get_next_in_scope();
                e_entry.set_owner_scope(EDGE_NONE);
                e_entry.set_prev_in_scope(EDGE_NONE);
                e_entry.set_next_in_scope(EDGE_NONE);
                if e_entry.get_alive() {
                    dispose_effects_scratch.push(EffectId::from_slot(SlotId::new(
                        cur_eff,
                        e_entry.get_generation(),
                    )));
                }
                cur_eff = next_e;
            }
            let mut cur_memo: u32 = memo_head;
            while cur_memo != EDGE_NONE {
                let m_entry: &mut MemoEntry = &mut memos[cur_memo as usize];
                let next_m: u32 = m_entry.get_next_in_scope();
                m_entry.set_owner_scope(EDGE_NONE);
                m_entry.set_prev_in_scope(EDGE_NONE);
                m_entry.set_next_in_scope(EDGE_NONE);
                if m_entry.get_alive() {
                    dispose_memos_scratch.push(MemoId::from_slot(SlotId::new(
                        cur_memo,
                        m_entry.get_generation(),
                    )));
                }
                cur_memo = next_m;
            }
            let mut cur_sig: u32 = signal_head;
            while cur_sig != EDGE_NONE {
                let sg_entry: &mut SignalEntry = &mut signals[cur_sig as usize];
                let next_s: u32 = sg_entry.get_next_in_scope();
                sg_entry.set_owner_scope(EDGE_NONE);
                sg_entry.set_prev_in_scope(EDGE_NONE);
                sg_entry.set_next_in_scope(EDGE_NONE);
                if sg_entry.get_value().is_some() {
                    dispose_signals_scratch.push(SignalId::from_slot(SlotId::new(
                        cur_sig,
                        sg_entry.get_generation(),
                    )));
                }
                cur_sig = next_s;
            }
        }
        while let Some(eff) = self.get_mut_dispose_effects_scratch().pop() {
            self.dispose_effect(eff);
        }
        while let Some(memo) = self.get_mut_dispose_memos_scratch().pop() {
            let _: SignalSlot = self.dispose_memo(memo);
        }
        while let Some(sig) = self.get_mut_dispose_signals_scratch().pop() {
            let _: SignalSlot = self.dispose_signal(sig);
        }
        all_cleanups
    }

    /// Returns a snapshot of edge slab counts and arena capacities for telemetry and regression tests.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    ///
    /// # Returns
    ///
    /// - `ReactiveGraphMetrics` - Snapshot of edge counts and arena capacities.
    #[must_use]
    pub fn graph_metrics(&self) -> ReactiveGraphMetrics {
        ReactiveGraphMetrics::new(
            self.live_edge_count(),
            self.get_edge_alloc_count(),
            self.get_signals().capacity(),
            self.get_memos().capacity(),
            self.get_effects().capacity(),
            self.get_scopes().capacity(),
        )
    }

    /// Computes live diagnostic statistics for the runtime arena.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reference to the reactive runtime.
    ///
    /// # Returns
    ///
    /// - `ReactiveStats` - Snapshot of live node counts and write clock.
    #[must_use]
    pub fn stats(&self) -> ReactiveStats {
        let live_signals: usize = self
            .get_signals()
            .iter()
            .filter(|entry: &&SignalEntry| entry.get_value().is_some())
            .count();
        let live_memos: usize = self
            .get_memos()
            .iter()
            .filter(|entry: &&MemoEntry| entry.get_alive())
            .count();
        let live_effects: usize = self
            .get_effects()
            .iter()
            .filter(|entry: &&EffectEntry| entry.get_alive())
            .count();
        let live_scopes: usize = self
            .get_scopes()
            .iter()
            .filter(|entry: &&ScopeEntry| entry.get_alive())
            .count();
        ReactiveStats::new(
            live_signals,
            live_memos,
            live_effects,
            live_scopes,
            self.get_clock(),
        )
    }

    /// Unlinks scope slot `scope_idx` from its parent scope's intrusive child list in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `usize` - Child scope arena index.
    fn unlink_scope_from_parent(&mut self, scope_idx: usize) {
        let scopes: &mut Vec<ScopeEntry> = self.get_mut_scopes();
        let Some(parent_id) = scopes.get(scope_idx).and_then(ScopeEntry::get_parent) else {
            return;
        };
        let prev_s: u32 = scopes[scope_idx].get_prev_sibling();
        let next_s: u32 = scopes[scope_idx].get_next_sibling();
        scopes[scope_idx].set_prev_sibling(EDGE_NONE);
        scopes[scope_idx].set_next_sibling(EDGE_NONE);
        scopes[scope_idx].set_parent(None);
        if prev_s != EDGE_NONE {
            scopes[prev_s as usize].set_next_sibling(next_s);
        } else {
            let p_slot: SlotId = parent_id.slot();
            if let Some(parent) = scopes.get_mut(p_slot.as_usize())
                && parent.get_generation() == p_slot.get_generation()
                && parent.get_child_head() == scope_idx as u32
            {
                parent.set_child_head(next_s);
            }
        }
        if next_s != EDGE_NONE {
            scopes[next_s as usize].set_prev_sibling(prev_s);
        }
    }

    /// Unlinks signal slot `sig_idx` from its owning scope's intrusive signal list in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `usize` - Signal arena index.
    fn unlink_signal_from_scope(&mut self, sig_idx: usize) {
        let Self {
            signals, scopes, ..
        } = self;
        let owner: u32 = signals[sig_idx].get_owner_scope();
        if owner == EDGE_NONE {
            return;
        }
        let prev_i: u32 = signals[sig_idx].get_prev_in_scope();
        let next_i: u32 = signals[sig_idx].get_next_in_scope();
        signals[sig_idx].set_owner_scope(EDGE_NONE);
        signals[sig_idx].set_prev_in_scope(EDGE_NONE);
        signals[sig_idx].set_next_in_scope(EDGE_NONE);
        if prev_i != EDGE_NONE {
            signals[prev_i as usize].set_next_in_scope(next_i);
        } else if let Some(scope) = scopes.get_mut(owner as usize)
            && scope.get_signal_head() == sig_idx as u32
        {
            scope.set_signal_head(next_i);
        }
        if next_i != EDGE_NONE {
            signals[next_i as usize].set_prev_in_scope(prev_i);
        }
    }

    /// Unlinks memo slot `memo_idx` from its owning scope's intrusive memo list in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `usize` - Memo arena index.
    fn unlink_memo_from_scope(&mut self, memo_idx: usize) {
        let Self { memos, scopes, .. } = self;
        let owner: u32 = memos[memo_idx].get_owner_scope();
        if owner == EDGE_NONE {
            return;
        }
        let prev_i: u32 = memos[memo_idx].get_prev_in_scope();
        let next_i: u32 = memos[memo_idx].get_next_in_scope();
        memos[memo_idx].set_owner_scope(EDGE_NONE);
        memos[memo_idx].set_prev_in_scope(EDGE_NONE);
        memos[memo_idx].set_next_in_scope(EDGE_NONE);
        if prev_i != EDGE_NONE {
            memos[prev_i as usize].set_next_in_scope(next_i);
        } else if let Some(scope) = scopes.get_mut(owner as usize)
            && scope.get_memo_head() == memo_idx as u32
        {
            scope.set_memo_head(next_i);
        }
        if next_i != EDGE_NONE {
            memos[next_i as usize].set_prev_in_scope(prev_i);
        }
    }

    /// Unlinks effect slot `eff_idx` from its owning scope's intrusive effect list in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `usize` - Effect arena index.
    fn unlink_effect_from_scope(&mut self, eff_idx: usize) {
        let Self {
            effects, scopes, ..
        } = self;
        let owner: u32 = effects[eff_idx].get_owner_scope();
        if owner == EDGE_NONE {
            return;
        }
        let prev_i: u32 = effects[eff_idx].get_prev_in_scope();
        let next_i: u32 = effects[eff_idx].get_next_in_scope();
        effects[eff_idx].set_owner_scope(EDGE_NONE);
        effects[eff_idx].set_prev_in_scope(EDGE_NONE);
        effects[eff_idx].set_next_in_scope(EDGE_NONE);
        if prev_i != EDGE_NONE {
            effects[prev_i as usize].set_next_in_scope(next_i);
        } else if let Some(scope) = scopes.get_mut(owner as usize)
            && scope.get_effect_head() == eff_idx as u32
        {
            scope.set_effect_head(next_i);
        }
        if next_i != EDGE_NONE {
            effects[next_i as usize].set_prev_in_scope(prev_i);
        }
    }

    /// Attaches a signal identifier to an active scope entry in O(1) with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `ScopeId` - Target scope identifier.
    /// - `SignalId` - Signal identifier to attach.
    fn attach_signal_to_scope(&mut self, scope_id: ScopeId, signal_id: SignalId) {
        let slot: SlotId = scope_id.slot();
        let s_idx: usize = slot.as_usize();
        let sig_idx: u32 = signal_id.slot().get_index();
        let Self {
            signals, scopes, ..
        } = self;
        if let Some(entry) = scopes.get_mut(s_idx)
            && entry.get_generation() == slot.get_generation()
            && entry.get_alive()
        {
            let old_head: u32 = entry.get_signal_head();
            entry.set_signal_head(sig_idx);
            signals[sig_idx as usize].set_owner_scope(slot.get_index());
            signals[sig_idx as usize].set_prev_in_scope(EDGE_NONE);
            signals[sig_idx as usize].set_next_in_scope(old_head);
            if old_head != EDGE_NONE {
                signals[old_head as usize].set_prev_in_scope(sig_idx);
            }
        }
    }

    /// Attaches a memo identifier to an active scope entry in O(1) with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `ScopeId` - Target scope identifier.
    /// - `MemoId` - Memo identifier to attach.
    fn attach_memo_to_scope(&mut self, scope_id: ScopeId, memo_id: MemoId) {
        let slot: SlotId = scope_id.slot();
        let s_idx: usize = slot.as_usize();
        let memo_idx: u32 = memo_id.slot().get_index();
        let Self { memos, scopes, .. } = self;
        if let Some(entry) = scopes.get_mut(s_idx)
            && entry.get_generation() == slot.get_generation()
            && entry.get_alive()
        {
            let old_head: u32 = entry.get_memo_head();
            entry.set_memo_head(memo_idx);
            memos[memo_idx as usize].set_owner_scope(slot.get_index());
            memos[memo_idx as usize].set_prev_in_scope(EDGE_NONE);
            memos[memo_idx as usize].set_next_in_scope(old_head);
            if old_head != EDGE_NONE {
                memos[old_head as usize].set_prev_in_scope(memo_idx);
            }
        }
    }

    /// Attaches an effect identifier to an active scope entry in O(1) with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `ScopeId` - Target scope identifier.
    /// - `EffectId` - Effect identifier to attach.
    fn attach_effect_to_scope(&mut self, scope_id: ScopeId, effect_id: EffectId) {
        let slot: SlotId = scope_id.slot();
        let s_idx: usize = slot.as_usize();
        let eff_idx: u32 = effect_id.slot().get_index();
        let Self {
            effects, scopes, ..
        } = self;
        let scope_is_frozen: bool = if let Some(entry) = scopes.get_mut(s_idx)
            && entry.get_generation() == slot.get_generation()
            && entry.get_alive()
        {
            let old_head: u32 = entry.get_effect_head();
            entry.set_effect_head(eff_idx);
            effects[eff_idx as usize].set_owner_scope(slot.get_index());
            effects[eff_idx as usize].set_prev_in_scope(EDGE_NONE);
            effects[eff_idx as usize].set_next_in_scope(old_head);
            if old_head != EDGE_NONE {
                effects[old_head as usize].set_prev_in_scope(eff_idx);
            }
            entry.get_frozen()
        } else {
            false
        };
        if scope_is_frozen {
            let eff: &mut EffectEntry = &mut effects[eff_idx as usize];
            let next_d: u32 = eff.get_frozen_depth().saturating_add(1);
            eff.set_frozen_depth(next_d);
        }
    }

    /// Applies a freeze or resume transition to an intrusive scope effect list with zero allocation.
    ///
    /// # Arguments
    ///
    /// - `u32` - Head effect slot index in the scope's intrusive list (`EDGE_NONE` when empty).
    /// - `bool` - `true` to increment freeze depth; `false` to decrement and schedule pending effects.
    /// - `&mut [EffectEntry]` - Mutable effect arena slice.
    /// - `&mut Vec<EffectId>` - Pending effect queue receiving any resumed dirty effects.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one resumed effect was newly scheduled.
    #[inline]
    fn apply_scope_effects_frozen(
        effect_head: u32,
        freeze: bool,
        effects: &mut [EffectEntry],
        pending_effects: &mut Vec<EffectId>,
    ) -> bool {
        let mut any_resumed_dirty: bool = false;
        let mut cur: u32 = effect_head;
        while cur != EDGE_NONE {
            let eff: &mut EffectEntry = &mut effects[cur as usize];
            let next_eff: u32 = eff.get_next_in_scope();
            if eff.get_alive() {
                if freeze {
                    let next_d: u32 = eff.get_frozen_depth().saturating_add(1);
                    eff.set_frozen_depth(next_d);
                } else {
                    let next_d: u32 = eff.get_frozen_depth().saturating_sub(1);
                    eff.set_frozen_depth(next_d);
                    if next_d == 0 && eff.get_pending_while_frozen() {
                        eff.set_pending_while_frozen(false);
                        if !eff.get_scheduled() {
                            eff.set_scheduled(true);
                            pending_effects
                                .push(EffectId::from_slot(SlotId::new(cur, eff.get_generation())));
                            set_has_pending_effects(true);
                            any_resumed_dirty = true;
                        }
                    }
                }
            }
            cur = next_eff;
        }
        any_resumed_dirty
    }

    /// Recursively freezes or resumes `id` and all nested child scopes, coalescing any pending dirty effects on resume.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the reactive runtime.
    /// - `ScopeId` - Root scope identifier to freeze or resume.
    /// - `bool` - `true` to freeze; `false` to resume.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when resuming scheduled one or more deferred effects that require flushing.
    pub(crate) fn set_scope_frozen(&mut self, id: ScopeId, freeze: bool) -> bool {
        let Self {
            scopes,
            effects,
            pending_effects,
            scope_stack_scratch,
            batch_depth,
            flushing,
            clean_epoch,
            ..
        } = self;
        let root_slot: SlotId = id.slot();
        let Some(root_entry) = scopes.get_mut(root_slot.as_usize()) else {
            return false;
        };
        let inactive: bool =
            root_entry.get_generation() != root_slot.get_generation() || !root_entry.get_alive();
        if inactive || root_entry.get_frozen() == freeze {
            return false;
        }
        root_entry.set_frozen(freeze);
        if !freeze {
            *clean_epoch = clean_epoch.wrapping_add(1).max(1);
        }
        let root_child_head: u32 = root_entry.get_child_head();
        let root_effect_head: u32 = root_entry.get_effect_head();
        if root_child_head == EDGE_NONE && root_effect_head == EDGE_NONE {
            return false;
        }
        let was_empty: bool = pending_effects.is_empty();
        let mut any_resumed_dirty: bool = if root_effect_head == EDGE_NONE {
            false
        } else {
            Self::apply_scope_effects_frozen(root_effect_head, freeze, effects, pending_effects)
        };
        if root_child_head == EDGE_NONE {
            if any_resumed_dirty && was_empty {
                notify_host_work_scheduled();
            }
            return any_resumed_dirty && *batch_depth == 0 && !*flushing;
        }
        scope_stack_scratch.clear();
        let mut cur_child: u32 = root_child_head;
        while cur_child != EDGE_NONE {
            let child_entry: &ScopeEntry = &scopes[cur_child as usize];
            if child_entry.get_alive() {
                scope_stack_scratch.push(ScopeId::from_slot(SlotId::new(
                    cur_child,
                    child_entry.get_generation(),
                )));
            }
            cur_child = child_entry.get_next_sibling();
        }
        while let Some(cur_id) = scope_stack_scratch.pop() {
            let slot: SlotId = cur_id.slot();
            if let Some(entry) = scopes.get(slot.as_usize())
                && entry.get_generation() == slot.get_generation()
                && entry.get_alive()
            {
                let c_head: u32 = entry.get_child_head();
                let e_head: u32 = entry.get_effect_head();
                let mut sub_child: u32 = c_head;
                while sub_child != EDGE_NONE {
                    let sub_entry: &ScopeEntry = &scopes[sub_child as usize];
                    if sub_entry.get_alive() {
                        scope_stack_scratch.push(ScopeId::from_slot(SlotId::new(
                            sub_child,
                            sub_entry.get_generation(),
                        )));
                    }
                    sub_child = sub_entry.get_next_sibling();
                }
                if e_head != EDGE_NONE
                    && Self::apply_scope_effects_frozen(e_head, freeze, effects, pending_effects)
                {
                    any_resumed_dirty = true;
                }
            }
        }
        if any_resumed_dirty && was_empty {
            notify_host_work_scheduled();
        }
        any_resumed_dirty && *batch_depth == 0 && !*flushing
    }

    /// Returns whether scope `id` is currently alive and frozen.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    /// - `ScopeId` - Scope identifier to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the scope is frozen.
    #[inline]
    pub(crate) fn is_scope_frozen(&self, id: ScopeId) -> bool {
        let slot: SlotId = id.slot();
        self.get_scopes()
            .get(slot.as_usize())
            .map(|entry: &ScopeEntry| {
                entry.get_generation() == slot.get_generation()
                    && entry.get_alive()
                    && entry.get_frozen()
            })
            .unwrap_or(false)
    }

    /// Returns the currently active reactive `ScopeId` on the top of the scope stack, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    ///
    /// # Returns
    ///
    /// - `Option<ScopeId>` - Active scope identifier or `None` outside `Scope::run`/`Scope::enter`.
    #[must_use]
    #[inline(always)]
    pub(crate) fn active_scope_id(&self) -> Option<ScopeId> {
        self.get_scope_stack().last().copied()
    }

    /// Returns `true` when `candidate` equals `root` or is a live descendant scope of `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    /// - `ScopeId` - Scope identifier to test.
    /// - `ScopeId` - Subtree root scope identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `candidate` belongs to `root`'s scope hierarchy.
    #[must_use]
    pub(crate) fn scope_in_subtree(&self, candidate: ScopeId, root: ScopeId) -> bool {
        if candidate == root {
            return true;
        }
        let scopes: &[ScopeEntry] = self.get_scopes();
        let max_steps: usize = scopes.len();
        let mut cur: ScopeId = candidate;
        let mut steps: usize = 0;
        while steps < max_steps {
            let slot: SlotId = cur.slot();
            let Some(entry) = scopes.get(slot.as_usize()) else {
                return false;
            };
            let inactive: bool =
                entry.get_generation() != slot.get_generation() || !entry.get_alive();
            if inactive {
                return false;
            }
            let Some(parent_id) = entry.get_parent() else {
                return false;
            };
            if parent_id == root {
                let root_slot: SlotId = root.slot();
                return scopes
                    .get(root_slot.as_usize())
                    .is_some_and(|root_entry: &ScopeEntry| {
                        root_entry.get_generation() == root_slot.get_generation()
                            && root_entry.get_alive()
                    });
            }
            cur = parent_id;
            steps += 1;
        }
        false
    }

    /// Returns `true` when `id` itself or any live ancestor scope is currently frozen.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive runtime reference.
    /// - `ScopeId` - Scope identifier to test.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `id` is suspended by freezing.
    #[must_use]
    pub(crate) fn scope_effectively_frozen(&self, id: ScopeId) -> bool {
        let scopes: &[ScopeEntry] = self.get_scopes();
        let max_steps: usize = scopes.len();
        let mut cur: ScopeId = id;
        let mut steps: usize = 0;
        while steps < max_steps {
            let slot: SlotId = cur.slot();
            let Some(entry) = scopes.get(slot.as_usize()) else {
                return false;
            };
            let inactive: bool =
                entry.get_generation() != slot.get_generation() || !entry.get_alive();
            if inactive {
                return false;
            }
            if entry.get_frozen() {
                return true;
            }
            let Some(parent_id) = entry.get_parent() else {
                return false;
            };
            cur = parent_id;
            steps += 1;
        }
        false
    }
}

/// Static associated API wrappers on `ReactiveRuntime`.
impl ReactiveRuntime {
    /// Flushes all pending reactive effects in topological depth order when not inside a batch.
    pub fn flush_effects() {
        flush_effects()
    }

    /// Coalesces multiple signal writes inside `operation` into a single reactive flush pass.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Closure executing reactive writes.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Value returned by `operation`.
    pub fn batch<CallbackFn, ReturnValue>(operation: CallbackFn) -> ReturnValue
    where
        CallbackFn: FnOnce() -> ReturnValue,
    {
        batch(operation)
    }

    /// Executes `operation` without tracking any reactive signal or memo reads (panic-safe and nested-`with_ref` safe).
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Closure whose reactive reads should remain untracked.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Value returned by `operation`.
    pub fn untracked<CallbackFn, ReturnValue>(operation: CallbackFn) -> ReturnValue
    where
        CallbackFn: FnOnce() -> ReturnValue,
    {
        untracked(operation)
    }

    /// Registers a cleanup callback on the currently active reactive scope.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Cleanup callback executed once when the active scope disposes.
    pub fn on_cleanup<CallbackFn>(cleanup: CallbackFn)
    where
        CallbackFn: FnOnce() + 'static,
    {
        on_cleanup(cleanup)
    }

    /// Returns diagnostic statistics for the current thread's reactive runtime.
    ///
    /// # Returns
    ///
    /// - `ReactiveStats` - Snapshot of live signals, memos, effects, scopes, and clock.
    #[must_use]
    pub fn global_stats() -> ReactiveStats {
        reactive_stats()
    }

    /// Returns edge slab and arena capacity metrics for the current thread's reactive runtime.
    ///
    /// # Returns
    ///
    /// - `ReactiveGraphMetrics` - Snapshot of live edge count, total edge allocations, and arena capacities.
    #[must_use]
    pub fn global_graph_metrics() -> ReactiveGraphMetrics {
        reactive_graph_metrics()
    }

    /// Resets the current thread's reactive runtime to an empty slim cold-start state.
    pub fn reset() {
        reset_reactive_runtime()
    }

    /// Installs process-wide `ReactiveHostHooks` shared across all threads when no thread override is set.
    ///
    /// # Arguments
    ///
    /// - `&'static ReactiveHostHooks` - Static host hook table reference.
    pub fn install_global_host_hooks(hooks: &'static ReactiveHostHooks) {
        let raw: *mut ReactiveHostHooks = from_ref(hooks).cast_mut();
        GLOBAL_REACTIVE_HOST_HOOKS.store(raw, Ordering::Release);
    }

    /// Sets or clears a per-thread `ReactiveHostHooks` override taking precedence over global hooks.
    ///
    /// # Arguments
    ///
    /// - `Option<ReactiveHostHooks>` - Thread-local hook override, or `None` to fall back to global hooks.
    pub fn set_thread_host_hooks(hooks: Option<ReactiveHostHooks>) {
        let _: Result<(), _> =
            THREAD_REACTIVE_HOST_HOOKS.try_with(|slot: &Cell<Option<ReactiveHostHooks>>| {
                slot.set(hooks);
            });
    }

    /// Returns whether the current thread has queued reactive effects awaiting flush.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one effect is pending flush.
    #[must_use]
    #[inline(always)]
    pub fn has_pending_effects() -> bool {
        has_pending_effects_fast()
    }

    /// Returns whether an active reactive ownership `Scope` is currently pushed on this thread's scope stack.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when reactive primitives created now automatically attach to an enclosing scope.
    #[must_use]
    #[inline]
    pub fn has_active_scope() -> bool {
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.active_scope_id().is_some(),
            false,
        )
    }

    /// Returns the active per-thread reactive runtime epoch incremented on every `ReactiveRuntime::reset()`.
    ///
    /// # Returns
    ///
    /// - `u64` - Active monotonic runtime epoch.
    #[must_use]
    #[inline(always)]
    pub fn current_epoch() -> u64 {
        current_runtime_epoch()
    }

    /// Returns whether an observer (`Effect` or `Memo`) is currently tracking reactive reads on this thread.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when dependency tracking is active.
    #[must_use]
    #[inline(always)]
    pub fn is_tracking_active() -> bool {
        is_tracking_active()
    }

    /// Returns the currently active ownership `ScopeId` on the scope stack, if any.
    ///
    /// # Returns
    ///
    /// - `Option<ScopeId>` - Active scope identifier or `None` outside `Scope::run`/`Scope::enter`.
    #[must_use]
    pub fn current_scope_id() -> Option<ScopeId> {
        with_runtime_ref(ReactiveRuntime::active_scope_id, None)
    }

    /// Returns `true` when `id` or any live ancestor scope is currently frozen.
    ///
    /// # Arguments
    ///
    /// - `ScopeId` - Scope identifier to test.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `id` is suspended by freezing.
    #[must_use]
    pub fn is_scope_effectively_frozen(id: ScopeId) -> bool {
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.scope_effectively_frozen(id),
            false,
        )
    }

    /// Returns `true` when `candidate` equals `root` or is a live descendant scope of `root`.
    ///
    /// # Arguments
    ///
    /// - `ScopeId` - Candidate scope identifier.
    /// - `ScopeId` - Subtree root scope identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `candidate` belongs to `root`'s scope hierarchy.
    #[must_use]
    pub fn is_scope_in_subtree(candidate: ScopeId, root: ScopeId) -> bool {
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.scope_in_subtree(candidate, root),
            false,
        )
    }

    /// Freezes all live unfrozen scopes in `scopes` and returns the subset newly frozen by this call.
    ///
    /// # Arguments
    ///
    /// - `&[ScopeId]` - Candidate scope identifiers to freeze.
    ///
    /// # Returns
    ///
    /// - `Vec<ScopeId>` - Scopes that transitioned from active to frozen.
    #[must_use]
    pub fn freeze_unfrozen_scopes(scopes: &[ScopeId]) -> Vec<ScopeId> {
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                let mut frozen: Vec<ScopeId> = Vec::new();
                for &sid in scopes.iter() {
                    if !runtime_ref.scope_effectively_frozen(sid) {
                        let _: bool = runtime_ref.set_scope_frozen(sid, true);
                        frozen.push(sid);
                    }
                }
                frozen
            },
            Vec::new(),
        )
    }

    /// Resumes all scopes in `scopes`, returning `true` when deferred dirty effects need flushing.
    ///
    /// # Arguments
    ///
    /// - `&[ScopeId]` - Scope identifiers to resume.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when resuming scheduled deferred effects.
    #[must_use]
    pub fn resume_scopes(scopes: &[ScopeId]) -> bool {
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                let mut any_dirty: bool = false;
                for &sid in scopes.iter() {
                    if runtime_ref.set_scope_frozen(sid, false) {
                        any_dirty = true;
                    }
                }
                any_dirty
            },
            false,
        )
    }
}

/// Zero-SipHash open-addressed linear-probing lookup table for high-fanout reactive edges.
impl ReactiveEdgeIndex {
    /// Looks up the edge slab index mapped to composite `key`.
    ///
    /// # Arguments
    ///
    /// - `&u64` - Packed `(source_tag, sub_tag)` composite key.
    ///
    /// # Returns
    ///
    /// - `Option<&u32>` - Stored edge slab index when present.
    #[must_use]
    #[inline]
    pub(crate) fn get(&self, key: &u64) -> Option<&u32> {
        let Self { slots, .. } = self;
        let cap: usize = slots.len();
        if cap == 0 {
            return None;
        }
        let target: u64 = *key;
        let mask: usize = cap - 1;
        let shift: u32 = 64u32.saturating_sub(cap.trailing_zeros());
        let mut idx: usize = (target.wrapping_mul(EDGE_INDEX_HASH_MUL) >> shift) as usize & mask;
        loop {
            let slot_key: u64 = slots[idx].0;
            if slot_key == target {
                return Some(&slots[idx].1);
            }
            if slot_key == EDGE_INDEX_EMPTY {
                return None;
            }
            idx = (idx + 1) & mask;
        }
    }

    /// Inserts or overwrites `key -> value`, rehashing in-place when load reaches 70%.
    ///
    /// # Arguments
    ///
    /// - `u64` - Packed `(source_tag, sub_tag)` composite key.
    /// - `u32` - Edge slab index to store.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Previous edge slab index if `key` already existed.
    #[inline]
    pub(crate) fn insert(&mut self, key: u64, value: u32) -> Option<u32> {
        let needs_grow: bool = {
            let Self {
                slots, occupied, ..
            } = self;
            slots.is_empty() || (*occupied + 1) * 10 >= slots.len() * 7
        };
        if needs_grow {
            self.rehash();
        }
        let Self {
            slots,
            len,
            occupied,
        } = self;
        let cap: usize = slots.len();
        let mask: usize = cap - 1;
        let shift: u32 = 64u32.saturating_sub(cap.trailing_zeros());
        let mut idx: usize = (key.wrapping_mul(EDGE_INDEX_HASH_MUL) >> shift) as usize & mask;
        let mut first_tombstone: Option<usize> = None;
        loop {
            let slot_key: u64 = slots[idx].0;
            if slot_key == key {
                return Some(replace(&mut slots[idx].1, value));
            }
            if slot_key == EDGE_INDEX_EMPTY {
                let dst: usize = match first_tombstone {
                    Some(tomb) => tomb,
                    None => {
                        *occupied += 1;
                        idx
                    }
                };
                slots[dst] = (key, value);
                *len += 1;
                return None;
            }
            if slot_key == EDGE_INDEX_TOMBSTONE && first_tombstone.is_none() {
                first_tombstone = Some(idx);
            }
            idx = (idx + 1) & mask;
        }
    }

    /// Removes `key` from the index by marking its slot with a tombstone sentinel.
    ///
    /// # Arguments
    ///
    /// - `&u64` - Packed `(source_tag, sub_tag)` composite key to remove.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Removed edge slab index when present.
    #[inline]
    pub(crate) fn remove(&mut self, key: &u64) -> Option<u32> {
        let Self { slots, len, .. } = self;
        let cap: usize = slots.len();
        if cap == 0 {
            return None;
        }
        let target: u64 = *key;
        let mask: usize = cap - 1;
        let shift: u32 = 64u32.saturating_sub(cap.trailing_zeros());
        let mut idx: usize = (target.wrapping_mul(EDGE_INDEX_HASH_MUL) >> shift) as usize & mask;
        loop {
            let slot_key: u64 = slots[idx].0;
            if slot_key == target {
                let prev: u32 = slots[idx].1;
                slots[idx] = (EDGE_INDEX_TOMBSTONE, EDGE_NONE);
                *len = len.saturating_sub(1);
                return Some(prev);
            }
            if slot_key == EDGE_INDEX_EMPTY {
                return None;
            }
            idx = (idx + 1) & mask;
        }
    }

    /// Rebuilds the open-addressed table while purging tombstones and growing capacity when live occupancy exceeds 50%.
    fn rehash(&mut self) {
        let Self {
            slots,
            len,
            occupied,
        } = self;
        let cur_cap: usize = slots.len();
        let next_cap: usize = if cur_cap == 0 {
            EDGE_INDEX_INITIAL_CAP
        } else if (*len + 1) * 2 >= cur_cap {
            cur_cap.saturating_mul(2)
        } else {
            cur_cap
        };
        let mut next_slots: Vec<(u64, u32)> = vec![(EDGE_INDEX_EMPTY, EDGE_NONE); next_cap];
        let mask: usize = next_cap - 1;
        let shift: u32 = 64u32.saturating_sub(next_cap.trailing_zeros());
        let mut live_count: usize = 0;
        for &(slot_key, val) in slots.iter() {
            if slot_key == EDGE_INDEX_EMPTY || slot_key == EDGE_INDEX_TOMBSTONE {
                continue;
            }
            let mut idx: usize =
                (slot_key.wrapping_mul(EDGE_INDEX_HASH_MUL) >> shift) as usize & mask;
            while next_slots[idx].0 != EDGE_INDEX_EMPTY {
                idx = (idx + 1) & mask;
            }
            next_slots[idx] = (slot_key, val);
            live_count += 1;
        }
        *slots = next_slots;
        *len = live_count;
        *occupied = live_count;
    }
}
