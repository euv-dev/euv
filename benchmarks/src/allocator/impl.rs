use super::*;

/// Lock-free allocation recording helpers for `CountingAllocator`.
impl CountingAllocator {
    /// Records one completed heap allocation when tracking is active.
    ///
    /// # Arguments
    ///
    /// - `usize` - Allocated byte size from `Layout::size`.
    #[inline(always)]
    fn record_alloc(size: usize) {
        if ALLOC_TRACK_DEPTH.load(Ordering::Relaxed) == 0
            || !ALLOC_THREAD_IN_SCOPE
                .try_with(|flag: &Cell<bool>| flag.get())
                .unwrap_or(false)
        {
            return;
        }
        let bytes: u64 = size as u64;
        let signed: i64 = size as i64;
        let _: u64 = ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        let _: u64 = BYTES_ALLOCATED.fetch_add(bytes, Ordering::Relaxed);
        let _: i64 = LIVE_ALLOCS_DELTA.fetch_add(1, Ordering::Relaxed);
        let next_live: i64 = LIVE_BYTES_DELTA
            .fetch_add(signed, Ordering::Relaxed)
            .saturating_add(signed);
        if next_live > 0 {
            let _: u64 = PEAK_LIVE_BYTES.fetch_max(next_live as u64, Ordering::Relaxed);
        }
    }

    /// Records one completed heap deallocation when tracking is active.
    ///
    /// # Arguments
    ///
    /// - `usize` - Deallocated byte size from `Layout::size`.
    #[inline(always)]
    fn record_dealloc(size: usize) {
        if ALLOC_TRACK_DEPTH.load(Ordering::Relaxed) == 0
            || !ALLOC_THREAD_IN_SCOPE
                .try_with(|flag: &Cell<bool>| flag.get())
                .unwrap_or(false)
        {
            return;
        }
        let bytes: u64 = size as u64;
        let signed: i64 = size as i64;
        let _: u64 = FREE_COUNT.fetch_add(1, Ordering::Relaxed);
        let _: u64 = BYTES_FREED.fetch_add(bytes, Ordering::Relaxed);
        let _: i64 = LIVE_ALLOCS_DELTA.fetch_sub(1, Ordering::Relaxed);
        let _: i64 = LIVE_BYTES_DELTA.fetch_sub(signed, Ordering::Relaxed);
    }

    /// Records one completed heap reallocation when tracking is active.
    ///
    /// # Arguments
    ///
    /// - `usize` - Previous byte size from `Layout::size`.
    /// - `usize` - New requested byte size.
    #[inline(always)]
    fn record_realloc(old_size: usize, new_size: usize) {
        if ALLOC_TRACK_DEPTH.load(Ordering::Relaxed) == 0
            || !ALLOC_THREAD_IN_SCOPE
                .try_with(|flag: &Cell<bool>| flag.get())
                .unwrap_or(false)
        {
            return;
        }
        let _: u64 = ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        let _: u64 = FREE_COUNT.fetch_add(1, Ordering::Relaxed);
        let _: u64 = BYTES_ALLOCATED.fetch_add(new_size as u64, Ordering::Relaxed);
        let _: u64 = BYTES_FREED.fetch_add(old_size as u64, Ordering::Relaxed);
        let delta: i64 = (new_size as i64).saturating_sub(old_size as i64);
        let next_live: i64 = LIVE_BYTES_DELTA
            .fetch_add(delta, Ordering::Relaxed)
            .saturating_add(delta);
        if next_live > 0 {
            let _: u64 = PEAK_LIVE_BYTES.fetch_max(next_live as u64, Ordering::Relaxed);
        }
    }
}

/// Global allocator delegation with relaxed fast-path counting for `CountingAllocator`.
unsafe impl GlobalAlloc for CountingAllocator {
    /// Allocates memory through the system allocator and records bytes when tracking is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Counting allocator reference.
    /// - `Layout` - Requested memory layout.
    ///
    /// # Returns
    ///
    /// - `*mut u8` - Pointer to allocated memory or null on allocation failure.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr: *mut u8 = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            Self::record_alloc(layout.size());
        }
        ptr
    }

    /// Deallocates memory through the system allocator and records freed bytes when tracking is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Counting allocator reference.
    /// - `*mut u8` - Pointer to previously allocated memory.
    /// - `Layout` - Original allocation layout.
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        Self::record_dealloc(layout.size());
        unsafe { System.dealloc(ptr, layout) };
    }

    /// Allocates zero-initialized memory through the system allocator and records bytes when tracking is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Counting allocator reference.
    /// - `Layout` - Requested memory layout.
    ///
    /// # Returns
    ///
    /// - `*mut u8` - Pointer to zeroed memory or null on allocation failure.
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr: *mut u8 = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            Self::record_alloc(layout.size());
        }
        ptr
    }

    /// Reallocates memory through the system allocator and records byte deltas when tracking is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Counting allocator reference.
    /// - `*mut u8` - Pointer to previously allocated memory.
    /// - `Layout` - Previous allocation layout.
    /// - `usize` - New requested byte size.
    ///
    /// # Returns
    ///
    /// - `*mut u8` - Pointer to reallocated memory or null on failure.
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let next: *mut u8 = unsafe { System.realloc(ptr, layout, new_size) };
        if !next.is_null() {
            Self::record_realloc(layout.size(), new_size);
        }
        next
    }
}

/// Delta arithmetic for `RawAllocCounters`.
impl RawAllocCounters {
    /// Computes an `AllocationSnapshot` delta relative to an earlier `before` counter capture.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Later counter snapshot.
    /// - `RawAllocCounters` - Earlier baseline counter snapshot.
    ///
    /// # Returns
    ///
    /// - `AllocationSnapshot` - Exact allocation and byte delta between `before` and `self`.
    #[must_use]
    pub fn delta_since(&self, before: RawAllocCounters) -> AllocationSnapshot {
        let alloc_count: u64 = self
            .get_alloc_count()
            .saturating_sub(before.get_alloc_count());
        let free_count: u64 = self
            .get_free_count()
            .saturating_sub(before.get_free_count());
        let bytes_allocated: u64 = self
            .get_bytes_allocated()
            .saturating_sub(before.get_bytes_allocated());
        let bytes_freed: u64 = self
            .get_bytes_freed()
            .saturating_sub(before.get_bytes_freed());
        let signed_live_bytes: i64 = self
            .get_live_bytes_delta()
            .saturating_sub(before.get_live_bytes_delta());
        let signed_live_allocs: i64 = self
            .get_live_allocs_delta()
            .saturating_sub(before.get_live_allocs_delta());
        let live_bytes_delta: u64 = if signed_live_bytes > 0 {
            signed_live_bytes as u64
        } else {
            0
        };
        let live_allocs_delta: u64 = if signed_live_allocs > 0 {
            signed_live_allocs as u64
        } else {
            0
        };
        let peak_live_bytes: u64 = self.get_peak_live_bytes().max(live_bytes_delta);
        AllocationSnapshot::new(
            alloc_count,
            free_count,
            bytes_allocated,
            bytes_freed,
            live_bytes_delta,
            live_allocs_delta,
            peak_live_bytes,
        )
    }
}

/// Atomic acquisition and release for the allocation scope serializer.
impl AllocationScopeLockGuard {
    /// Acquires the outer scope serializer using an allocator-free atomic compare-exchange loop.
    ///
    /// # Returns
    ///
    /// - `Self` - RAII guard releasing the serializer on drop.
    pub(crate) fn acquire() -> Self {
        while ALLOC_SCOPE_LOCK
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            spin_loop();
        }
        Self
    }
}

/// Automatic serializer release for `AllocationScopeLockGuard`.
impl Drop for AllocationScopeLockGuard {
    /// Releases the outer scope serializer for the next waiting thread.
    fn drop(&mut self) {
        ALLOC_SCOPE_LOCK.store(false, Ordering::Release);
    }
}

/// Scoped allocation tracking lifecycle for `AllocationScopeGuard`.
impl AllocationScopeGuard {
    /// Enters a serialized allocation tracking scope, resetting live-delta and peak counters on outermost entry.
    ///
    /// # Returns
    ///
    /// - `Self` - Active RAII scope guard that disables tracking on drop.
    #[must_use]
    pub fn enter() -> Self {
        let already_in_scope: bool = ALLOC_THREAD_IN_SCOPE.with(|flag: &Cell<bool>| flag.get());
        if already_in_scope {
            let _: usize = ALLOC_TRACK_DEPTH.fetch_add(1, Ordering::AcqRel);
            let start_counters: RawAllocCounters = snapshot_raw_alloc_counters();
            return Self {
                _lock_guard: None,
                owns_scope: false,
                start_counters,
                _thread_bound: null(),
            };
        }
        let lock_guard: AllocationScopeLockGuard = AllocationScopeLockGuard::acquire();
        ALLOC_THREAD_IN_SCOPE.with(|flag: &Cell<bool>| flag.set(true));
        LIVE_BYTES_DELTA.store(0, Ordering::Relaxed);
        LIVE_ALLOCS_DELTA.store(0, Ordering::Relaxed);
        PEAK_LIVE_BYTES.store(0, Ordering::Relaxed);
        let _: usize = ALLOC_TRACK_DEPTH.fetch_add(1, Ordering::AcqRel);
        fence(Ordering::SeqCst);
        let start_counters: RawAllocCounters = snapshot_raw_alloc_counters();
        Self {
            _lock_guard: Some(lock_guard),
            owns_scope: true,
            start_counters,
            _thread_bound: null(),
        }
    }

    /// Returns the cumulative `AllocationSnapshot` recorded since this guard was entered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active allocation scope guard.
    ///
    /// # Returns
    ///
    /// - `AllocationSnapshot` - Elapsed allocation counts and bytes inside this scope.
    #[must_use]
    pub fn elapsed_snapshot(&self) -> AllocationSnapshot {
        let Self { start_counters, .. } = *self;
        fence(Ordering::SeqCst);
        snapshot_raw_alloc_counters().delta_since(start_counters)
    }
}

/// Automatic scope teardown for `AllocationScopeGuard`.
impl Drop for AllocationScopeGuard {
    /// Decrements the active tracking depth and releases thread scope ownership on drop.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dropping allocation scope guard.
    fn drop(&mut self) {
        let Self { owns_scope, .. } = *self;
        fence(Ordering::SeqCst);
        let _: usize = ALLOC_TRACK_DEPTH.fetch_sub(1, Ordering::AcqRel);
        if owns_scope {
            ALLOC_THREAD_IN_SCOPE.with(|flag: &Cell<bool>| flag.set(false));
        }
    }
}
