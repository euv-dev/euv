use super::*;

/// Default construction for [`ResourceActivityFlag`].
impl Default for ResourceActivityFlag {
    /// Creates an idle [`ResourceActivityFlag`] at generation `0`.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle lock-free resource activity flag.
    fn default() -> Self {
        Self::new()
    }
}

/// Lock-free atomic state and transition polling methods for [`ResourceActivityFlag`].
impl ResourceActivityFlag {
    /// Creates a new idle lock-free [`ResourceActivityFlag`].
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized activity flag.
    #[must_use]
    pub fn new() -> Self {
        Self {
            packed: Arc::new(AtomicU64::new(RESOURCE_ACTIVITY_IDLE as u64)),
        }
    }

    /// Reads the current `RESOURCE_ACTIVITY_*` bitmask without locking or blocking.
    ///
    /// # Returns
    ///
    /// - `u8` - Current active bitmask.
    #[must_use]
    #[inline(always)]
    pub fn state(&self) -> u8 {
        let Self { packed } = self;
        (packed.load(Ordering::Acquire) & 0xFF) as u8
    }

    /// Returns `true` when any activity bit is set.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when active, `false` when idle.
    #[must_use]
    #[inline(always)]
    pub fn is_active(&self) -> bool {
        self.state() != RESOURCE_ACTIVITY_IDLE
    }

    /// Returns `true` when every bit in `mask` is currently active.
    ///
    /// # Arguments
    ///
    /// - `u8` - Bitmask of `RESOURCE_ACTIVITY_*` flags to test.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all bits in `mask` are set.
    #[must_use]
    #[inline(always)]
    pub fn has_flag(&self, mask: u8) -> bool {
        (self.state() & mask) == mask
    }

    /// Replaces the activity bitmask atomically and bumps the generation counter when the value changes.
    ///
    /// # Arguments
    ///
    /// - `u8` - Replacement bitmask value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the bitmask changed.
    pub fn set_state(&self, next: u8) -> bool {
        let Self { packed } = self;
        let mut cur: u64 = packed.load(Ordering::Acquire);
        loop {
            let cur_bits: u8 = (cur & 0xFF) as u8;
            if cur_bits == next {
                return false;
            }
            let next_gen: u64 = (cur >> 8).wrapping_add(1);
            let desired: u64 = (next_gen << 8) | (next as u64);
            match packed.compare_exchange_weak(cur, desired, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => return true,
                Err(observed) => cur = observed,
            }
        }
    }

    /// Sets or clears the bits in `mask` atomically and bumps the generation counter when the mask changes.
    ///
    /// # Arguments
    ///
    /// - `u8` - Bitmask of `RESOURCE_ACTIVITY_*` flags to update.
    /// - `bool` - `true` to set bits, `false` to clear bits.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the bitmask changed.
    pub fn set_flag(&self, mask: u8, active: bool) -> bool {
        let Self { packed } = self;
        let mut cur: u64 = packed.load(Ordering::Acquire);
        loop {
            let cur_bits: u8 = (cur & 0xFF) as u8;
            let next_bits: u8 = if active {
                cur_bits | mask
            } else {
                cur_bits & !mask
            };
            if cur_bits == next_bits {
                return false;
            }
            let next_gen: u64 = (cur >> 8).wrapping_add(1);
            let desired: u64 = (next_gen << 8) | (next_bits as u64);
            match packed.compare_exchange_weak(cur, desired, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => return true,
                Err(observed) => cur = observed,
            }
        }
    }

    /// Reads the monotonic transition generation counter without locking.
    ///
    /// # Returns
    ///
    /// - `u64` - Current generation token.
    #[must_use]
    #[inline(always)]
    pub fn generation(&self) -> u64 {
        let Self { packed } = self;
        packed.load(Ordering::Acquire) >> 8
    }

    /// Explicitly increments the generation token to trigger immediate UI-side re-sync.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly incremented generation token.
    pub fn bump_generation(&self) -> u64 {
        let Self { packed } = self;
        let prev: u64 = packed.fetch_add(1u64 << 8, Ordering::AcqRel);
        (prev >> 8).wrapping_add(1) & 0x00FF_FFFF_FFFF_FFFF
    }

    /// Returns `Some(current_bits)` and advances `last_generation` only when the atomic generation changed since the caller's previous check.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Caller-owned last observed generation token.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Latest activity bitmask when a transition occurred, or `None` when unchanged.
    #[inline(always)]
    pub fn poll_changed(&self, last_generation: &mut u64) -> Option<u8> {
        let Self { packed } = self;
        let raw: u64 = packed.load(Ordering::Acquire);
        let cur_gen: u64 = raw >> 8;
        if cur_gen != *last_generation {
            *last_generation = cur_gen;
            Some((raw & 0xFF) as u8)
        } else {
            None
        }
    }
}

/// Default construction for [`FramePollPacer`].
impl Default for FramePollPacer {
    /// Creates a [`FramePollPacer`] using [`RESOURCE_DEFAULT_POLL_INTERVAL_MS`].
    ///
    /// # Returns
    ///
    /// - `Self` - Default frame poll pacer.
    fn default() -> Self {
        Self::new(RESOURCE_DEFAULT_POLL_INTERVAL_MS)
    }
}

/// Cadence gating methods for [`FramePollPacer`].
impl FramePollPacer {
    /// Creates a new [`FramePollPacer`] with a minimum steady-state cadence of `interval_ms` milliseconds.
    ///
    /// # Arguments
    ///
    /// - `u64` - Minimum steady-state polling interval in milliseconds (clamped to `>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured poll pacer.
    #[must_use]
    pub fn new(interval_ms: u64) -> Self {
        Self {
            interval_ms: interval_ms.max(1),
            last_poll_ms: 0,
            last_generation: 0,
            initialized: false,
        }
    }

    /// Returns `true` when the UI frame loop should poll now: immediately upon first call or generation change, or once `interval_ms` has elapsed.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current monotonic frame clock in milliseconds.
    /// - `u64` - Live generation token from [`ResourceActivityFlag::generation`].
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a status poll is due on this frame.
    #[must_use]
    pub fn should_poll(&self, now_ms: u64, live_generation: u64) -> bool {
        let Self {
            interval_ms,
            last_poll_ms,
            last_generation,
            initialized,
        } = *self;
        if !initialized || live_generation != last_generation {
            return true;
        }
        now_ms.saturating_sub(last_poll_ms) >= interval_ms
    }

    /// Records that a poll completed at `now_ms` for `live_generation`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Monotonic completion timestamp in milliseconds.
    /// - `u64` - Observed resource generation token.
    pub fn mark_polled(&mut self, now_ms: u64, live_generation: u64) {
        let Self {
            last_poll_ms,
            last_generation,
            initialized,
            ..
        } = self;
        *last_poll_ms = now_ms;
        *last_generation = live_generation;
        *initialized = true;
    }

    /// Checks whether a poll is due and atomically updates internal pacer state when returning `true`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current monotonic frame clock in milliseconds.
    /// - `u64` - Live resource generation token.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the caller should execute its throttled poll work this frame.
    pub fn try_acquire_poll(&mut self, now_ms: u64, live_generation: u64) -> bool {
        if self.should_poll(now_ms, live_generation) {
            self.mark_polled(now_ms, live_generation);
            true
        } else {
            false
        }
    }
}

/// Clone implementation for [`ResourceEventSender`] without requiring `T: Clone`.
impl<T> Clone for ResourceEventSender<T> {
    /// Clones this producer handle while referencing the same underlying event channel.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Existing producer handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Cloned producer handle.
    fn clone(&self) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { sender } = self;
            Self {
                sender: sender.clone(),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { queue } = self;
            Self {
                queue: Arc::clone(queue),
            }
        }
    }
}

/// Non-blocking enqueue operations for [`ResourceEventSender`].
impl<T> ResourceEventSender<T> {
    /// Enqueues `event` into the associated [`BudgetedEventChannel`] without blocking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Producer handle reference.
    /// - `T` - Completion event payload.
    ///
    /// # Returns
    ///
    /// - `Result<(), T>` - `Ok(())` when accepted, or `Err(event)` if the native receiver was dropped.
    pub fn send(&self, event: T) -> Result<(), T> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { sender } = self;
            sender.send(event).map_err(|err: SendError<T>| err.0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { queue } = self;
            match queue.try_write() {
                Ok(mut guard) => {
                    guard.push_back(event);
                    Ok(())
                }
                Err(_) => Err(event),
            }
        }
    }

    /// Enqueues `event` into the associated [`BudgetedEventChannel`], returning `true` when accepted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Producer handle reference.
    /// - `T` - Completion event payload.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when enqueued cleanly.
    pub fn push(&self, event: T) -> bool {
        self.send(event).is_ok()
    }
}

/// Default construction for [`BudgetedEventChannel`].
impl<T> Default for BudgetedEventChannel<T> {
    /// Creates an empty [`BudgetedEventChannel`].
    ///
    /// # Returns
    ///
    /// - `Self` - Empty frame-budgeted event channel.
    fn default() -> Self {
        Self::new()
    }
}

/// Non-blocking enqueue and frame-budgeted drain operations for [`BudgetedEventChannel`].
impl<T> BudgetedEventChannel<T> {
    /// Creates a new frame-budgeted channel for delivering off-thread resource completions to the UI thread.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized channel.
    #[must_use]
    pub fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (sender, receiver): (Sender<T>, Receiver<T>) = channel();
            Self { sender, receiver }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                queue: Arc::new(RwLock::new(VecDeque::new())),
            }
        }
    }

    /// Enqueues one resource completion payload without blocking the producer.
    ///
    /// # Arguments
    ///
    /// - `T` - Completion event payload.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when accepted into the channel.
    pub fn push(&self, event: T) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { sender, .. } = self;
            sender.send(event).is_ok()
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { queue } = self;
            if let Ok(mut guard) = queue.try_write() {
                guard.push_back(event);
                true
            } else {
                false
            }
        }
    }

    /// Clones a cross-platform non-blocking [`ResourceEventSender`] handle for producers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Channel reference.
    ///
    /// # Returns
    ///
    /// - `ResourceEventSender<T>` - Cloned non-blocking sender handle.
    #[must_use]
    pub fn sender(&self) -> ResourceEventSender<T> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { sender, .. } = self;
            ResourceEventSender {
                sender: sender.clone(),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { queue } = self;
            ResourceEventSender {
                queue: Arc::clone(queue),
            }
        }
    }

    /// Drains queued events on the UI thread until empty, `max_items` reached, or `budget_us` elapsed.
    ///
    /// # Arguments
    ///
    /// - `usize` - Hard upper bound on events committed in this frame (clamped to `>= 1`).
    /// - `u64` - Maximum wall-clock microsecond budget for this frame (`0` disables time cutoff).
    /// - `F` - UI-thread commit callback receiving each drained event.
    ///
    /// # Returns
    ///
    /// - `ResourceDrainReceipt` - Count of drained events and whether remaining events were deferred for frame-rate protection.
    pub fn drain_within_budget<F>(
        &self,
        max_items: usize,
        budget_us: u64,
        mut on_event: F,
    ) -> ResourceDrainReceipt
    where
        F: FnMut(T),
    {
        let limit: usize = max_items.max(1);
        let started: MonotonicInstant = MonotonicInstant::now();
        let mut drained_count: usize = 0;
        let mut deferred_by_budget: bool = false;
        while drained_count < limit {
            if budget_us > 0
                && drained_count > 0
                && (started.elapsed().as_micros() as u64) >= budget_us
            {
                deferred_by_budget = true;
                break;
            }
            let next_event: Option<T> = {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let Self { receiver, .. } = self;
                    match receiver.try_recv() {
                        Ok(ev) => Some(ev),
                        Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => None,
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let Self { queue } = self;
                    queue
                        .try_write()
                        .ok()
                        .and_then(|mut guard: RwLockWriteGuard<'_, VecDeque<T>>| guard.pop_front())
                }
            };
            let Some(ev) = next_event else {
                break;
            };
            on_event(ev);
            drained_count += 1;
        }
        if !deferred_by_budget && drained_count >= limit {
            deferred_by_budget = true;
        }
        ResourceDrainReceipt::new(drained_count, deferred_by_budget)
    }
}

/// Default construction for [`ResourceIsolationPool`].
impl Default for ResourceIsolationPool {
    /// Creates a [`ResourceIsolationPool`] sized via [`recommended_background_worker_count`].
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized isolated background resource worker pool.
    fn default() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let total_cpus: usize = available_parallelism().map(usize::from).unwrap_or(4);
        #[cfg(target_arch = "wasm32")]
        let total_cpus: usize = 1;
        Self::with_workers(recommended_background_worker_count(total_cpus))
    }
}

/// Task dispatch and telemetry operations for [`ResourceIsolationPool`].
impl ResourceIsolationPool {
    /// Returns the process-wide global [`ResourceIsolationPool`] singleton shared by audio, voice, media, and disk I/O subsystems.
    ///
    /// # Returns
    ///
    /// - `&'static Self` - Global isolated resource worker pool.
    #[must_use]
    pub fn global() -> &'static Self {
        RESOURCE_ISOLATION_GLOBAL.get_or_init(Self::default)
    }

    /// Creates an isolated low-priority worker pool with `worker_count` persistent OS threads (clamped to `1..=RESOURCE_ISOLATION_MAX_WORKERS`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Requested background worker thread count.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready background resource pool.
    #[must_use]
    pub fn with_workers(worker_count: usize) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let count: usize = worker_count.clamp(1, RESOURCE_ISOLATION_MAX_WORKERS);
            let shared: Arc<ResourcePoolShared> = Arc::new(ResourcePoolShared {
                queues: Mutex::new(ResourceQueueState::default()),
                shutdown: AtomicBool::new(false),
                submitted: AtomicU64::new(0),
                completed: AtomicU64::new(0),
                in_flight: AtomicUsize::new(0),
            });
            let mut workers: Vec<JoinHandle<()>> = Vec::with_capacity(count);
            for idx in 0..count {
                let worker_shared: Arc<ResourcePoolShared> = Arc::clone(&shared);
                let allow_background: bool = count == 1 || idx > 0;
                let spawned: Result<JoinHandle<()>, io::Error> = Builder::new()
                    .name(format!("euv-resource-{idx}"))
                    .spawn(move || run_resource_worker_loop(worker_shared, allow_background));
                if let Ok(handle) = spawned {
                    workers.push(handle);
                }
            }
            Self {
                worker_count: workers.len(),
                shared,
                workers,
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: usize = worker_count;
            Self {
                worker_count: 0,
                submitted: AtomicU64::new(0),
                completed: AtomicU64::new(0),
            }
        }
    }

    /// Submits a background resource or media job onto the isolated low-priority worker pool without blocking the caller.
    ///
    /// # Arguments
    ///
    /// - `ResourcePriority` - Execution priority tier within the isolated pool.
    /// - `F` - Closure performing audio/media/model/disk work off the UI thread.
    pub fn submit<F>(&self, priority: ResourcePriority, job: F)
    where
        F: FnOnce() + Send + 'static,
    {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                shared, workers, ..
            } = self;
            let _: u64 = shared.submitted.fetch_add(1, Ordering::AcqRel);
            let _: usize = shared.in_flight.fetch_add(1, Ordering::AcqRel);
            let boxed: ResourceJob = Box::new(job);
            if workers.is_empty() {
                let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(boxed));
                let _: u64 = shared.completed.fetch_add(1, Ordering::AcqRel);
                let _: usize = shared.in_flight.fetch_sub(1, Ordering::AcqRel);
                return;
            }
            let wake_worker: Option<Thread> =
                if let Some(mut guard) = lock_resource_queue(&shared.queues) {
                    match priority {
                        ResourcePriority::Interactive => guard.interactive.push_back(boxed),
                        ResourcePriority::Media => guard.media.push_back(boxed),
                        ResourcePriority::Background => guard.background.push_back(boxed),
                    }
                    if priority == ResourcePriority::Background {
                        guard
                            .parked_workers
                            .iter()
                            .rposition(|(allow_bg, _): &(bool, Thread)| *allow_bg)
                            .map(|pos: usize| guard.parked_workers.swap_remove(pos).1)
                    } else if let Some(pos) = guard
                        .parked_workers
                        .iter()
                        .rposition(|(allow_bg, _): &(bool, Thread)| !*allow_bg)
                    {
                        Some(guard.parked_workers.swap_remove(pos).1)
                    } else {
                        guard
                            .parked_workers
                            .pop()
                            .map(|(_, thread): (bool, Thread)| thread)
                    }
                } else {
                    None
                };
            if let Some(worker) = wake_worker {
                worker.unpark();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                submitted,
                completed,
                ..
            } = self;
            let _: ResourcePriority = priority;
            let _: u64 = submitted.fetch_add(1, Ordering::AcqRel);
            let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(job));
            let _: u64 = completed.fetch_add(1, Ordering::AcqRel);
        }
    }

    /// Returns the number of live isolated OS worker threads owned by this pool.
    ///
    /// # Returns
    ///
    /// - `usize` - Active worker thread count.
    #[must_use]
    pub fn worker_count(&self) -> usize {
        let Self { worker_count, .. } = *self;
        worker_count
    }

    /// Returns the cumulative count of jobs submitted to this pool.
    ///
    /// # Returns
    ///
    /// - `u64` - Total submitted job count.
    #[must_use]
    pub fn submitted_count(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { shared, .. } = self;
            shared.submitted.load(Ordering::Acquire)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { submitted, .. } = self;
            submitted.load(Ordering::Acquire)
        }
    }

    /// Returns the cumulative count of jobs completed by this pool.
    ///
    /// # Returns
    ///
    /// - `u64` - Total completed job count.
    #[must_use]
    pub fn completed_count(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { shared, .. } = self;
            shared.completed.load(Ordering::Acquire)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { completed, .. } = self;
            completed.load(Ordering::Acquire)
        }
    }

    /// Returns the current number of queued or executing background resource jobs.
    ///
    /// # Returns
    ///
    /// - `usize` - Active in-flight job count.
    #[must_use]
    pub fn in_flight_count(&self) -> usize {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { shared, .. } = self;
            shared.in_flight.load(Ordering::Acquire)
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Graceful shutdown and worker join lifecycle for [`ResourceIsolationPool`].
impl Drop for ResourceIsolationPool {
    /// Signals pool shutdown, wakes all parked resource workers, and joins them cleanly.
    fn drop(&mut self) {
        let Self {
            shared, workers, ..
        } = self;
        shared.shutdown.store(true, Ordering::Release);
        let parked: Vec<(bool, Thread)> =
            if let Some(mut guard) = lock_resource_queue(&shared.queues) {
                take(&mut guard.parked_workers)
            } else {
                Vec::new()
            };
        for (_, worker) in parked.into_iter() {
            worker.unpark();
        }
        for handle in workers.drain(..) {
            let _: Result<(), Box<dyn Any + Send>> = handle.join();
        }
    }
}

/// Non-blocking snapshot reads and isolated background refreshes for [`CachedResourceSnapshot`].
impl<T> CachedResourceSnapshot<T>
where
    T: Clone + Send + Sync + 'static,
{
    /// Creates an empty non-blocking resource metadata cache with the specified `ttl_ms`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Minimum refresh interval in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty snapshot cache.
    #[must_use]
    pub fn new(ttl_ms: u64) -> Self {
        Self {
            inner: Arc::new(RwLock::new(CachedResourceEntry {
                value: None,
                updated_at_ms: 0,
            })),
            ttl_ms: ttl_ms.max(1),
            version: Arc::new(AtomicU64::new(0)),
            dirty: Arc::new(AtomicBool::new(true)),
            refreshing: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Reads the cached snapshot strictly via non-blocking `try_read`, guaranteeing zero UI-thread lock stalls.
    ///
    /// # Returns
    ///
    /// - `Option<T>` - Cloned cached snapshot when available without contention.
    #[must_use]
    pub fn try_get(&self) -> Option<T> {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, CachedResourceEntry<T>> = try_safe_rwlock_read(inner)?;
        guard.value.clone()
    }

    /// Stores a freshly computed snapshot immediately and clears the dirty flag.
    ///
    /// # Arguments
    ///
    /// - `T` - Updated resource snapshot value.
    /// - `u64` - Monotonic timestamp in milliseconds.
    pub fn store(&self, value: T, now_ms: u64) {
        let Self {
            inner,
            version,
            dirty,
            ..
        } = self;
        if let Some(mut guard) = safe_rwlock_write(inner) {
            guard.value = Some(value);
            guard.updated_at_ms = now_ms;
            dirty.store(false, Ordering::Release);
            let _: u64 = version.fetch_add(1, Ordering::AcqRel);
        }
    }

    /// Marks the cached snapshot dirty so the next `trigger_refresh_if_stale` call reloads it asynchronously.
    pub fn invalidate(&self) {
        let Self { dirty, .. } = self;
        dirty.store(true, Ordering::Release);
    }

    /// Returns the monotonic snapshot version counter incremented on every completed refresh.
    ///
    /// # Returns
    ///
    /// - `u64` - Current snapshot version.
    #[must_use]
    pub fn version(&self) -> u64 {
        let Self { version, .. } = self;
        version.load(Ordering::Acquire)
    }

    /// Returns `true` while an asynchronous background refresh is currently executing.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when refresh is in flight.
    #[must_use]
    pub fn is_refreshing(&self) -> bool {
        let Self { refreshing, .. } = self;
        refreshing.load(Ordering::Acquire)
    }

    /// Dispatches `loader` onto `pool` when the snapshot is empty, dirty, or older than `ttl_ms`, deduplicating concurrent refresh requests.
    ///
    /// # Arguments
    ///
    /// - `&ResourceIsolationPool` - Isolated background worker pool executing `loader`.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    /// - `F` - Off-thread loader closure producing the updated snapshot.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a background refresh job was scheduled.
    pub fn trigger_refresh_if_stale<F>(
        &self,
        pool: &ResourceIsolationPool,
        now_ms: u64,
        loader: F,
    ) -> bool
    where
        F: FnOnce() -> T + Send + 'static,
    {
        let Self {
            inner,
            ttl_ms,
            dirty,
            refreshing,
            ..
        } = self;
        let stale: bool = if dirty.load(Ordering::Acquire) {
            true
        } else if let Some(guard) = try_safe_rwlock_read(inner) {
            guard.value.is_none() || now_ms.saturating_sub(guard.updated_at_ms) >= *ttl_ms
        } else {
            false
        };
        if !stale {
            return false;
        }
        if refreshing.swap(true, Ordering::AcqRel) {
            return false;
        }
        let target: Self = self.clone();
        pool.submit(ResourcePriority::Background, move || {
            let loaded: Result<T, Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(loader));
            if let Ok(value) = loaded {
                target.store(value, now_ms);
            }
            let Self {
                refreshing: done_flag,
                ..
            } = &target;
            done_flag.store(false, Ordering::Release);
        });
        true
    }
}

/// Unified cross-platform asset loading across embedded registries, `.euvpak` VFS archives, native bundles, Web cache, and `guest-wasm`.
impl AssetLoader {
    /// Returns the process-wide unified [`AssetLoader`] singleton.
    ///
    /// # Returns
    ///
    /// - `&'static Self` - Shared process-wide asset loader.
    #[must_use]
    pub fn global() -> &'static Self {
        GLOBAL_ASSET_LOADER.get_or_init(Self::new)
    }

    /// Creates a new isolated [`AssetLoader`] instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty asset loader.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Normalizes a logical asset path by converting backslashes and stripping leading `./` or `/`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw asset path.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized relative asset key.
    #[must_use]
    fn normalize_key(path: &str) -> String {
        let mut normalized: String = path.trim().replace('\\', "/");
        while let Some(stripped) = normalized.strip_prefix("./") {
            normalized = stripped.to_string();
        }
        while let Some(stripped) = normalized.strip_prefix('/') {
            normalized = stripped.to_string();
        }
        normalized
    }

    /// Registers an embedded in-memory byte asset under `path` (highest lookup priority across all platforms).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `&str` - Logical asset path (e.g. `"assets/logo.png"`).
    /// - `Vec<u8>` - Raw asset byte payload.
    pub fn register_embedded(&self, path: &str, bytes: Vec<u8>) {
        let key: String = Self::normalize_key(path);
        if key.is_empty() {
            return;
        }
        let Self { state } = self;
        if let Some(mut guard) = safe_rwlock_write(state) {
            let _: Option<Vec<u8>> = guard.embedded.insert(key, bytes);
        }
    }

    /// Mounts a verified [`EuvPakArchive`] virtual filesystem archive for zero-copy O(1) cross-platform lookups.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `EuvPakArchive` - Verified `.euvpak` archive to mount.
    pub fn mount_pak(&self, archive: EuvPakArchive) {
        let Self { state } = self;
        if let Some(mut guard) = safe_rwlock_write(state) {
            guard.paks.push(Arc::new(archive));
        }
    }

    /// Configures the native filesystem root directory used for local bundle asset resolution.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `P` - Root directory path.
    pub fn set_asset_root<P>(&self, root: P)
    where
        P: Into<PathBuf>,
    {
        let Self { state } = self;
        if let Some(mut guard) = safe_rwlock_write(state) {
            guard.asset_root = Some(root.into());
        }
    }

    /// Configures the remote base URL prefix used for Web / CDN asset lookups.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `&str` - Base URL prefix (e.g. `"https://cdn.example.com/assets"`).
    pub fn set_base_url(&self, base_url: &str) {
        let trimmed: String = base_url.trim().trim_end_matches('/').to_string();
        let Self { state } = self;
        if let Some(mut guard) = safe_rwlock_write(state) {
            guard.base_url = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
        }
    }

    /// Returns the configured native asset root directory, if set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Configured root directory.
    #[must_use]
    pub fn asset_root(&self) -> Option<PathBuf> {
        let Self { state } = self;
        safe_rwlock_read(state)
            .and_then(|guard: RwLockReadGuard<'_, AssetLoaderState>| guard.asset_root.clone())
    }

    /// Returns the configured Web / CDN base URL prefix, if set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Configured base URL prefix.
    #[must_use]
    pub fn base_url(&self) -> Option<String> {
        let Self { state } = self;
        safe_rwlock_read(state)
            .and_then(|guard: RwLockReadGuard<'_, AssetLoaderState>| guard.base_url.clone())
    }

    /// Returns `true` when `path` can be resolved from embedded memory, any mounted `.euvpak` archive, or native filesystem.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `&str` - Logical asset path.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the asset exists in any registered backing source.
    #[must_use]
    pub fn exists(&self, path: &str) -> bool {
        let key: String = Self::normalize_key(path);
        if key.is_empty() {
            return false;
        }
        let Self { state } = self;
        let Some(guard) = safe_rwlock_read(state) else {
            return false;
        };
        if guard.embedded.contains_key(&key) {
            return true;
        }
        for archive in guard.paks.iter().rev() {
            if archive.lookup_path(&key).is_some() {
                return true;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(root) = &guard.asset_root
                && root.join(&key).is_file()
            {
                return true;
            }
            if Path::new(path).is_file() {
                return true;
            }
        }
        false
    }

    /// Loads raw asset bytes for `path` transparently across embedded memory, mounted `.euvpak` archives, native bundle files, and `guest-wasm` host fs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `&str` - Logical asset path.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Decoded raw asset bytes or descriptive error.
    pub fn load_bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        let key: String = Self::normalize_key(path);
        if key.is_empty() {
            return Err("asset path is empty".to_string());
        }
        let (paks, asset_root, base_url): (
            Vec<Arc<EuvPakArchive>>,
            Option<PathBuf>,
            Option<String>,
        ) = {
            let Self { state } = self;
            let guard: RwLockReadGuard<'_, AssetLoaderState> = safe_rwlock_read(state)
                .ok_or_else(|| "asset loader lock unavailable".to_string())?;
            if let Some(bytes) = guard.embedded.get(&key) {
                return Ok(bytes.clone());
            }
            (
                guard.paks.clone(),
                guard.asset_root.clone(),
                guard.base_url.clone(),
            )
        };
        for archive in paks.iter().rev() {
            if archive.lookup_path(&key).is_some() {
                return archive.read_path_decoded(&key);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: &Option<String> = &base_url;
            if let Some(root) = asset_root {
                let candidate: PathBuf = root.join(&key);
                if candidate.is_file() {
                    return fs::read(&candidate).map_err(|err: io::Error| {
                        format!("failed to read {}: {err}", candidate.display())
                    });
                }
            }
            let direct: &Path = Path::new(path);
            if direct.is_file() {
                return fs::read(direct).map_err(|err: io::Error| {
                    format!("failed to read {}: {err}", direct.display())
                });
            }
            Err(format!("asset not found: {key}"))
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Option<PathBuf>, &Option<String>) = (&asset_root, &base_url);
            let req: String = format!("read:{key}");
            let _: u64 = GuestSdkHost::host_fs_op(req.as_bytes());
            Err(format!("asset not preloaded in guest-wasm: {key}"))
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let _: &Option<PathBuf> = &asset_root;
            if let Some(prefix) = base_url {
                Err(format!(
                    "asset not cached locally (remote URL: {prefix}/{key})"
                ))
            } else {
                Err(format!("asset not found in web cache: {key}"))
            }
        }
    }

    /// Loads a UTF-8 text asset for `path` across all platforms.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `&str` - Logical asset path.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Decoded UTF-8 string or error.
    pub fn load_text(&self, path: &str) -> Result<String, String> {
        let bytes: Vec<u8> = self.load_bytes(path)?;
        from_utf8(&bytes)
            .map(str::to_owned)
            .map_err(|err: Utf8Error| format!("asset {path} is not valid UTF-8: {err}"))
    }

    /// Loads and decodes a PNG, JPEG, or BMP image asset for `path` across all platforms.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `&str` - Logical image asset path.
    ///
    /// # Returns
    ///
    /// - `Result<ImageAsset, String>` - Decoded RGBA8 [`ImageAsset`] or error.
    pub fn load_image(&self, path: &str) -> Result<ImageAsset, String> {
        let bytes: Vec<u8> = self.load_bytes(path)?;
        MediaCodecRegistry::decode_image(&bytes, path)
    }

    /// Loads and decodes a WAV audio asset for `path` across all platforms.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    /// - `&str` - Logical audio asset path.
    ///
    /// # Returns
    ///
    /// - `Result<AudioTrack, String>` - Decoded [`AudioTrack`] or error.
    pub fn load_audio(&self, path: &str) -> Result<AudioTrack, String> {
        let bytes: Vec<u8> = self.load_bytes(path)?;
        MediaCodecRegistry::decode_wav(&bytes, path)
    }

    /// Removes all registered embedded assets and mounted `.euvpak` archives from this loader.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loader reference.
    pub fn clear(&self) {
        let Self { state } = self;
        if let Some(mut guard) = safe_rwlock_write(state) {
            guard.embedded.clear();
            guard.paks.clear();
        }
    }
}
