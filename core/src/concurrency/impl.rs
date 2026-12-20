use super::*;

/// Priority-ordered cross-platform streaming queue operations on `AssetStreamingQueue`.
impl AssetStreamingQueue {
    /// Returns the process-wide `AssetStreamingQueue` singleton across all targets.
    ///
    /// # Returns
    ///
    /// - `&'static Self` - Shared process-wide asset streaming queue.
    #[must_use]
    pub fn global() -> &'static Self {
        GLOBAL_ASSET_STREAMING_QUEUE.get_or_init(Self::new)
    }

    /// Creates a new empty `AssetStreamingQueue`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty streaming queue instance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_ticket_id: AtomicU64::new(1),
            pending: RwLock::new(Vec::new()),
        }
    }

    /// Enqueues `asset_id` with default scheduling priority (`ASSET_STREAM_DEFAULT_PRIORITY`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    /// - `&str` - Logical asset identifier.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic ticket identifier (`0` if `asset_id` is empty).
    pub fn enqueue(&self, asset_id: &str) -> u64 {
        self.enqueue_with_priority(asset_id, ASSET_STREAM_DEFAULT_PRIORITY)
    }

    /// Enqueues `asset_id` with explicit priority (higher priority dequeues first; FIFO on equal priority).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    /// - `&str` - Logical asset identifier.
    /// - `i32` - Scheduling priority.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic ticket identifier (`0` if `asset_id` is empty or lock acquisition failed).
    pub fn enqueue_with_priority(&self, asset_id: &str, priority: i32) -> u64 {
        let trimmed: &str = asset_id.trim();
        if trimmed.is_empty() {
            return 0;
        }
        let Self {
            next_ticket_id,
            pending,
        } = self;
        let Some(mut guard) = safe_rwlock_write(pending) else {
            return 0;
        };
        if guard.len() >= ASSET_STREAM_QUEUE_MAX_CAPACITY {
            let _: Option<AssetStreamTicket> = guard.pop();
        }
        let ticket_id: u64 = next_ticket_id.fetch_add(1, Ordering::Relaxed);
        let ticket: AssetStreamTicket =
            AssetStreamTicket::new(ticket_id, trimmed.to_string(), priority);
        let insert_idx: usize = guard
            .iter()
            .position(|existing: &AssetStreamTicket| existing.get_priority() < priority)
            .unwrap_or(guard.len());
        guard.insert(insert_idx, ticket);
        ticket_id
    }

    /// Removes and returns the highest-priority pending `AssetStreamTicket`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `Option<AssetStreamTicket>` - Next highest-priority ticket, or `None` when empty.
    #[must_use]
    pub fn pop_next(&self) -> Option<AssetStreamTicket> {
        let Self { pending, .. } = self;
        let mut guard: RwLockWriteGuard<'_, Vec<AssetStreamTicket>> = safe_rwlock_write(pending)?;
        if guard.is_empty() {
            None
        } else {
            Some(guard.remove(0))
        }
    }

    /// Cancels a pending ticket by ID, returning `true` when found and removed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    /// - `u64` - Ticket identifier returned by `enqueue` or `enqueue_with_priority`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a pending ticket was cancelled.
    pub fn cancel(&self, ticket_id: u64) -> bool {
        let Self { pending, .. } = self;
        let Some(mut guard) = safe_rwlock_write(pending) else {
            return false;
        };
        if let Some(pos) = guard
            .iter()
            .position(|ticket: &AssetStreamTicket| ticket.get_ticket_id() == ticket_id)
        {
            let _: AssetStreamTicket = guard.remove(pos);
            true
        } else {
            false
        }
    }

    /// Returns the number of currently queued tickets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Pending ticket count.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        let Self { pending, .. } = self;
        safe_rwlock_read(pending)
            .map(|guard: RwLockReadGuard<'_, Vec<AssetStreamTicket>>| guard.len())
            .unwrap_or(0)
    }

    /// Returns `true` when zero tickets are queued.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the queue is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pending_count() == 0
    }

    /// Discards all pending tickets from the queue.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue reference.
    pub fn clear(&self) {
        let Self { pending, .. } = self;
        if let Some(mut guard) = safe_rwlock_write(pending) {
            guard.clear();
        }
    }
}

/// Default construction creating an empty `AssetStreamingQueue`.
impl Default for AssetStreamingQueue {
    /// Creates an empty streaming queue.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty streaming queue.
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_arch = "wasm32")]
/// Cross-platform `EngineWorkerPool::global()` parity for WebAssembly targets.
impl EngineWorkerPool {
    /// Returns the process-wide single-lane `EngineWorkerPool` on WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `&'static EngineWorkerPool` - Shared process-wide worker pool.
    #[must_use]
    pub fn global() -> &'static EngineWorkerPool {
        WASM_GLOBAL_ENGINE_WORKER_POOL.get_or_init(EngineWorkerPool::default)
    }
}
