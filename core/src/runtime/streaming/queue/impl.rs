use super::*;

/// Atomic cancellation operations for `CancelToken`.
impl CancelToken {
    /// Signals cancellation so queued or in-flight work can abort cooperatively.
    pub fn cancel(&self) {
        let Self { state, .. } = self;
        state.store(1, Ordering::Release);
    }

    /// Returns `true` when `cancel` has been signaled on this token.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this token has been cancelled.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        let Self { state, .. } = self;
        state.load(Ordering::Acquire) != 0
    }
}

/// Default empty 4-lane priority work-stealing queue.
impl Default for PriorityStreamQueue {
    /// Creates an empty `PriorityStreamQueue`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized empty 4-lane queue.
    fn default() -> Self {
        Self {
            inner: RwLock::new(PriorityQueueInner::default()),
            non_empty_mask: AtomicU8::new(0),
            queued_count: AtomicUsize::new(0),
            next_generation: AtomicU64::new(1),
            shutdown: AtomicBool::new(false),
            #[cfg(not(target_arch = "wasm32"))]
            native_waiters: RwLock::new(Vec::new()),
            #[cfg(not(target_arch = "wasm32"))]
            wake_generation: AtomicU64::new(0),
            #[cfg(all(test, not(target_arch = "wasm32")))]
            wait_write_lock_checks: AtomicUsize::new(0),
            #[cfg(all(test, not(target_arch = "wasm32")))]
            wait_park_calls: AtomicUsize::new(0),
        }
    }
}

/// Coalescing, reprioritization, work-stealing pop, and atomic cancellation routines for `PriorityStreamQueue`.
impl PriorityStreamQueue {
    /// Recomputes the 4-bit lock-free lane occupancy mask and queued count from `inner`.
    ///
    /// # Arguments
    ///
    /// - `&PriorityQueueInner` - Locked inner queue state.
    fn sync_lane_atomics(&self, guard: &PriorityQueueInner) {
        let Self {
            non_empty_mask,
            queued_count,
            ..
        } = self;
        let mut mask: u8 = 0;
        let mut total: usize = 0;
        for (lane_idx, lane) in guard.lanes.iter().enumerate() {
            let len: usize = lane.len();
            if len > 0 {
                mask |= 1u8 << (lane_idx as u8);
                total = total.saturating_add(len);
            }
        }
        non_empty_mask.store(mask, Ordering::Release);
        queued_count.store(total, Ordering::Relaxed);
    }

    /// Registers the calling native worker thread for explicit wake tokens.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue whose native waiter registry should include the caller.
    /// - `usize` - Worker index identifying the registering thread.
    #[cfg(not(target_arch = "wasm32"))]
    fn register_native_waiter(&self, worker_index: usize) {
        let current_thread: Thread = current();
        let Self { native_waiters, .. } = self;
        let registered: bool = {
            let guard: RwLockReadGuard<'_, Vec<(usize, Thread)>> = loop {
                if let Some(guard) = safe_rwlock_read(native_waiters) {
                    break guard;
                }
                yield_now();
            };
            guard
                .iter()
                .any(|(registered_index, registered_thread): &(usize, Thread)| {
                    *registered_index == worker_index
                        && registered_thread.id() == current_thread.id()
                })
        };
        if registered {
            return;
        }
        let mut guard: RwLockWriteGuard<'_, Vec<(usize, Thread)>> = loop {
            if let Some(guard) = safe_rwlock_write(native_waiters) {
                break guard;
            }
            yield_now();
        };
        let mut found: bool = false;
        for (registered_index, registered_thread) in guard.iter_mut() {
            if *registered_index == worker_index {
                if registered_thread.id() != current_thread.id() {
                    *registered_thread = current_thread.clone();
                }
                found = true;
                break;
            }
        }
        if !found {
            guard.push((worker_index, current_thread));
        }
    }

    /// Delivers park tokens to every registered native worker thread.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue whose registered native workers should be unparked.
    #[cfg(not(target_arch = "wasm32"))]
    fn notify_native_waiters(&self) {
        let Self { native_waiters, .. } = self;
        let guard: RwLockReadGuard<'_, Vec<(usize, Thread)>> = loop {
            if let Some(guard) = safe_rwlock_read(native_waiters) {
                break guard;
            }
            yield_now();
        };
        for (_, waiter) in guard.iter() {
            waiter.unpark();
        }
    }

    /// Advances the native wake epoch and wakes all registered workers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue whose workers should observe new work or shutdown state.
    #[cfg(not(target_arch = "wasm32"))]
    fn signal_native_waiters(&self) {
        let Self {
            wake_generation, ..
        } = self;
        let _: u64 = wake_generation.fetch_add(1, Ordering::Release);
        self.notify_native_waiters();
    }

    /// Parks the calling native worker for the bounded idle safety interval.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue supplying the native park timeout and test counters.
    #[cfg(not(target_arch = "wasm32"))]
    fn park_native_worker(&self) {
        #[cfg(test)]
        {
            let Self {
                wait_park_calls, ..
            } = self;
            let _: usize = wait_park_calls.fetch_add(1, Ordering::Relaxed);
        }
        park_timeout(Duration::from_micros(STREAM_QUEUE_PARK_TIMEOUT_US));
    }

    /// Enqueues or coalesces an asset streaming job using `StreamWorkItem` parameters, escalating lane priority and tier when a higher-urgency requester arrives.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue receiving the streaming job.
    /// - `StreamWorkItem` - Initial job specification (generation is assigned by the queue).
    /// - `&StreamingTelemetryCounters` - Lock-free telemetry counters updated atomically.
    ///
    /// # Returns
    ///
    /// - `(StreamRequestHandle, bool)` - Request handle paired with `true` when newly enqueued or `false` when coalesced.
    pub fn enqueue_or_coalesce(
        &self,
        item: StreamWorkItem,
        telemetry: &StreamingTelemetryCounters,
    ) -> (StreamRequestHandle, bool) {
        let key_hash: u64 = item.get_key_hash();
        let priority: StreamPriority = item.get_priority();
        let kind: StreamJobKind = item.get_kind();
        let target_tier: TextureResidencyTier = item.get_target_tier();
        let texture_slot: u32 = item.get_texture_slot();
        let is_srgb: bool = item.get_is_srgb();
        let Self {
            inner,
            next_generation,
            ..
        } = self;
        let mut guard: RwLockWriteGuard<'_, PriorityQueueInner> = loop {
            if let Some(guard) = safe_rwlock_write(inner) {
                break guard;
            }
        };
        if let Some(existing) = guard.active_entries.get_mut(&key_hash)
            && !existing.cancel_token.is_cancelled()
        {
            telemetry.add_coalesced_hit();
            let promoted_priority: bool = priority < existing.priority;
            let promoted_tier: bool = (target_tier as u8) > (existing.target_tier as u8);
            if promoted_priority {
                existing.priority = priority;
            }
            if promoted_tier {
                existing.target_tier = max_residency_tier(existing.target_tier, target_tier);
            }
            let effective_priority: StreamPriority = existing.priority;
            let effective_tier: TextureResidencyTier = existing.target_tier;
            let effective_kind: StreamJobKind = existing.kind;
            let effective_slot: u32 = existing.texture_slot;
            let effective_srgb: bool = existing.is_srgb;
            let token: CancelToken = existing.cancel_token.clone();
            if promoted_priority || promoted_tier {
                let gen_id: u64 = next_generation.fetch_add(1, Ordering::Relaxed);
                existing.generation = gen_id;
                let lane_idx: usize = stream_priority_lane_index(effective_priority);
                guard.lanes[lane_idx].push_back(StreamWorkItem {
                    key_hash,
                    priority: effective_priority,
                    kind: effective_kind,
                    target_tier: effective_tier,
                    texture_slot: effective_slot,
                    generation: gen_id,
                    cancel_token: token.clone(),
                    is_srgb: effective_srgb,
                });
                self.sync_lane_atomics(&guard);
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.signal_native_waiters();
                }
            }
            return (
                StreamRequestHandle::new(key_hash, effective_priority, token),
                false,
            );
        }
        let gen_id: u64 = next_generation.fetch_add(1, Ordering::Relaxed);
        let token: CancelToken = CancelToken::default();
        let entry: ActiveStreamEntry = ActiveStreamEntry {
            priority,
            generation: gen_id,
            cancel_token: token.clone(),
            kind,
            target_tier,
            texture_slot,
            is_srgb,
        };
        let _: Option<ActiveStreamEntry> = guard.active_entries.insert(key_hash, entry);
        let lane_idx: usize = stream_priority_lane_index(priority);
        guard.lanes[lane_idx].push_back(StreamWorkItem {
            key_hash,
            priority,
            kind,
            target_tier,
            texture_slot,
            generation: gen_id,
            cancel_token: token.clone(),
            is_srgb,
        });
        self.sync_lane_atomics(&guard);
        telemetry.inc_active_jobs();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.signal_native_waiters();
        }
        (StreamRequestHandle::new(key_hash, priority, token), true)
    }

    /// Dynamically reprioritizes an active queued job onto `new_priority` in O(1) using generation superseding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue whose active job should be reprioritized.
    /// - `u64` - Deterministic 64-bit asset key hash.
    /// - `StreamPriority` - Updated priority lane.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active non-cancelled job existed and was reprioritized.
    pub fn reprioritize(&self, key_hash: u64, new_priority: StreamPriority) -> bool {
        let Self {
            inner,
            next_generation,
            ..
        } = self;
        let mut guard: RwLockWriteGuard<'_, PriorityQueueInner> = loop {
            if let Some(guard) = safe_rwlock_write(inner) {
                break guard;
            }
        };
        let Some(existing) = guard.active_entries.get_mut(&key_hash) else {
            return false;
        };
        if existing.cancel_token.is_cancelled() {
            return false;
        }
        if existing.priority == new_priority {
            return true;
        }
        let gen_id: u64 = next_generation.fetch_add(1, Ordering::Relaxed);
        existing.priority = new_priority;
        existing.generation = gen_id;
        let item: StreamWorkItem = StreamWorkItem {
            key_hash,
            priority: new_priority,
            kind: existing.kind,
            target_tier: existing.target_tier,
            texture_slot: existing.texture_slot,
            generation: gen_id,
            cancel_token: existing.cancel_token.clone(),
            is_srgb: existing.is_srgb,
        };
        let lane_idx: usize = stream_priority_lane_index(new_priority);
        guard.lanes[lane_idx].push_back(item);
        self.sync_lane_atomics(&guard);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.signal_native_waiters();
        }
        true
    }

    /// Atomically cancels an active in-flight request, removing it from coalescing and signaling its `CancelToken`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Deterministic 64-bit asset key hash to cancel.
    /// - `&StreamingTelemetryCounters` - Lock-free telemetry counters.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active request was found and cancelled.
    pub fn cancel(&self, key_hash: u64, telemetry: &StreamingTelemetryCounters) -> bool {
        let Self { inner, .. } = self;
        let mut guard: RwLockWriteGuard<'_, PriorityQueueInner> = loop {
            if let Some(guard) = safe_rwlock_write(inner) {
                break guard;
            }
        };
        if let Some(removed) = guard.active_entries.remove(&key_hash) {
            removed.cancel_token.cancel();
            telemetry.add_cancelled_job();
            telemetry.dec_active_jobs();
            true
        } else {
            false
        }
    }

    /// Returns `true` when `(key_hash, generation)` is still the active non-cancelled request.
    ///
    /// # Arguments
    ///
    /// - `u64` - Asset key hash.
    /// - `u64` - Generation stamped when the work item was popped.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this job remains valid and uncancelled.
    #[must_use]
    pub fn is_active_generation(&self, key_hash: u64, generation: u64) -> bool {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, PriorityQueueInner> = loop {
            if let Some(guard) = safe_rwlock_read(inner) {
                break guard;
            }
        };
        guard
            .active_entries
            .get(&key_hash)
            .is_some_and(|entry: &ActiveStreamEntry| {
                entry.generation == generation && !entry.cancel_token.is_cancelled()
            })
    }

    /// Completes `(key_hash, generation)`, removing it from the coalescing registry and decrementing `active_jobs` exactly once.
    ///
    /// # Arguments
    ///
    /// - `u64` - Asset key hash.
    /// - `u64` - Generation stamped on the finished work item.
    /// - `&StreamingTelemetryCounters` - Lock-free telemetry counters.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the job was still active and completed cleanly, `false` if already cancelled or superseded.
    pub fn mark_completed(
        &self,
        key_hash: u64,
        generation: u64,
        telemetry: &StreamingTelemetryCounters,
    ) -> bool {
        let Self { inner, .. } = self;
        let mut guard: RwLockWriteGuard<'_, PriorityQueueInner> = loop {
            if let Some(guard) = safe_rwlock_write(inner) {
                break guard;
            }
        };
        let matches_live: bool =
            guard
                .active_entries
                .get(&key_hash)
                .is_some_and(|entry: &ActiveStreamEntry| {
                    entry.generation == generation && !entry.cancel_token.is_cancelled()
                });
        if matches_live {
            let _: Option<ActiveStreamEntry> = guard.active_entries.remove(&key_hash);
            telemetry.dec_active_jobs();
            true
        } else {
            false
        }
    }

    /// Pops one valid non-cancelled work item from `guard`, prioritizing urgent lanes first and stealing from lower lanes when upper lanes are empty.
    ///
    /// # Arguments
    ///
    /// - `&mut PriorityQueueInner` - Locked queue state.
    /// - `usize` - Worker lane affinity index used for balanced stealing among background lanes.
    ///
    /// # Returns
    ///
    /// - `Option<StreamWorkItem>` - Next live work item or `None` if all lanes are empty.
    fn pop_valid_from_guard(
        &self,
        guard: &mut PriorityQueueInner,
        worker_index: usize,
    ) -> Option<StreamWorkItem> {
        let mut result: Option<StreamWorkItem> = None;
        'outer: for lane_idx in 0..STREAM_PRIORITY_LANE_COUNT {
            while let Some(candidate) = if worker_index > 0 && lane_idx >= 2 {
                guard.lanes[lane_idx].pop_back()
            } else {
                guard.lanes[lane_idx].pop_front()
            } {
                if candidate.get_cancel_token().is_cancelled() {
                    continue;
                }
                let is_current: bool = guard
                    .active_entries
                    .get(&candidate.get_key_hash())
                    .is_some_and(|entry: &ActiveStreamEntry| {
                        entry.generation == candidate.get_generation()
                            && !entry.cancel_token.is_cancelled()
                    });
                if is_current {
                    result = Some(candidate);
                    break 'outer;
                }
            }
        }
        self.sync_lane_atomics(guard);
        result
    }

    /// Pops the highest-priority valid work item across all 4 lanes with a lock-free fast-path when empty.
    ///
    /// # Returns
    ///
    /// - `Option<StreamWorkItem>` - Highest-priority live work item or `None` when empty.
    #[must_use]
    pub fn pop_highest_priority(&self) -> Option<StreamWorkItem> {
        self.pop_or_steal(0)
    }

    /// Pops or steals the next highest-priority valid work item for `worker_index`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Worker thread index (`0` pops FIFO, helper workers steal from lower-lane tails for cache locality).
    ///
    /// # Returns
    ///
    /// - `Option<StreamWorkItem>` - Live work item ready for decoding or `None` when empty.
    #[must_use]
    pub fn pop_or_steal(&self, worker_index: usize) -> Option<StreamWorkItem> {
        let Self {
            non_empty_mask,
            inner,
            ..
        } = self;
        if non_empty_mask.load(Ordering::Acquire) == 0 {
            return None;
        }
        let mut guard: RwLockWriteGuard<'_, PriorityQueueInner> = loop {
            if let Some(guard) = safe_rwlock_write(inner) {
                break guard;
            }
        };
        self.pop_valid_from_guard(&mut guard, worker_index)
    }

    /// Parks native background worker threads until work arrives or shutdown is requested (non-blocking `pop_or_steal` on WebAssembly).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue polled by the worker.
    /// - `usize` - Worker thread index for work-stealing strategy.
    ///
    /// # Returns
    ///
    /// - `Option<StreamWorkItem>` - Live work item or `None` once shutdown is signaled and queues are drained.
    #[must_use]
    pub fn wait_pop_or_steal(&self, worker_index: usize) -> Option<StreamWorkItem> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.register_native_waiter(worker_index);
            let Self {
                inner,
                non_empty_mask,
                shutdown,
                wake_generation,
                ..
            } = self;
            let mut observed_generation: u64 = wake_generation.load(Ordering::Acquire);
            loop {
                if non_empty_mask.load(Ordering::Acquire) != 0 {
                    #[cfg(test)]
                    {
                        let Self {
                            wait_write_lock_checks,
                            ..
                        } = self;
                        let _: usize = wait_write_lock_checks.fetch_add(1, Ordering::Relaxed);
                    }
                    let Some(mut guard): Option<RwLockWriteGuard<'_, PriorityQueueInner>> =
                        safe_rwlock_write(inner)
                    else {
                        self.park_native_worker();
                        continue;
                    };
                    if let Some(item) = self.pop_valid_from_guard(&mut guard, worker_index) {
                        return Some(item);
                    }
                }
                if shutdown.load(Ordering::Acquire) && non_empty_mask.load(Ordering::Acquire) == 0 {
                    return None;
                }
                let current_generation: u64 = wake_generation.load(Ordering::Acquire);
                if current_generation != observed_generation {
                    observed_generation = current_generation;
                    continue;
                }
                self.park_native_worker();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.pop_or_steal(worker_index)
        }
    }

    /// Signals all parked background worker threads to exit cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue whose native workers should wake and observe shutdown.
    pub fn request_shutdown(&self) {
        let Self { shutdown, .. } = self;
        shutdown.store(true, Ordering::Release);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.signal_native_waiters();
        }
    }

    /// Returns `true` when shutdown has been signaled on this queue.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether queue shutdown was requested.
    #[must_use]
    pub fn is_shutdown(&self) -> bool {
        let Self { shutdown, .. } = self;
        shutdown.load(Ordering::Acquire)
    }

    /// Returns the number of currently queued entries in `priority` lane.
    ///
    /// # Arguments
    ///
    /// - `StreamPriority` - Priority lane to inspect.
    ///
    /// # Returns
    ///
    /// - `usize` - Current lane queue depth.
    #[must_use]
    pub fn lane_len(&self, priority: StreamPriority) -> usize {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, PriorityQueueInner> = loop {
            if let Some(guard) = safe_rwlock_read(inner) {
                break guard;
            }
        };
        guard.lanes[stream_priority_lane_index(priority)].len()
    }

    /// Returns the exact number of active coalesced in-flight requests.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of live in-flight request entries.
    #[must_use]
    pub fn active_count(&self) -> usize {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, PriorityQueueInner> = loop {
            if let Some(guard) = safe_rwlock_read(inner) {
                break guard;
            }
        };
        guard.active_entries.len()
    }

    /// Returns `true` when all 4 priority lanes are currently empty.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether all lanes are empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        let Self { non_empty_mask, .. } = self;
        non_empty_mask.load(Ordering::Acquire) == 0
    }
}
