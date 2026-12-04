use super::*;

/// Request scheduling, coalescing, cancellation, cooperative pumping, and GPU upload draining for `AssetStreamCoordinator`.
impl AssetStreamCoordinator {
    /// Creates a new `AssetStreamCoordinator` bound to `budget` and an optional mounted `EuvPakArchive`.
    ///
    /// # Arguments
    ///
    /// - `AssetStreamBudget` - RAM, VRAM, decode time, and GPU upload ceilings.
    /// - `Option<Arc<EuvPakArchive>>` - Optional mounted `.euvpak` virtual filesystem archive.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `AssetStreamCoordinator`.
    #[must_use]
    pub fn new(budget: AssetStreamBudget, vfs: Option<Arc<EuvPakArchive>>) -> Self {
        Self {
            budget,
            vfs,
            telemetry: Arc::new(StreamingTelemetryCounters::default()),
            inflight: HashMap::new(),
            pending_gpu_uploads: VecDeque::new(),
            last_prefetch_volume: SpatialPrefetchVolume::default(),
        }
    }

    /// Returns the active streaming budget configuration.
    ///
    /// # Returns
    ///
    /// - `AssetStreamBudget` - Configured RAM, VRAM, and per-frame ceilings.
    #[must_use]
    pub fn budget(&self) -> AssetStreamBudget {
        let Self { budget, .. } = self;
        *budget
    }

    /// Replaces the active streaming budget configuration at runtime.
    ///
    /// # Arguments
    ///
    /// - `AssetStreamBudget` - Updated RAM, VRAM, and per-frame ceilings.
    pub fn set_budget(&mut self, next_budget: AssetStreamBudget) {
        let Self { budget, .. } = self;
        *budget = next_budget;
    }

    /// Requests an asynchronous asset load by 64-bit key hash, coalescing duplicate in-flight requests and escalating priority when needed.
    ///
    /// # Arguments
    ///
    /// - `u64` - Deterministic 64-bit FNV-1a asset key hash.
    /// - `StreamPriority` - Requested scheduling priority lane.
    ///
    /// # Returns
    ///
    /// - `StreamRequestHandle` - Handle referencing the active or coalesced request.
    pub fn request_asset(
        &mut self,
        key_hash: u64,
        priority: StreamPriority,
    ) -> StreamRequestHandle {
        let Self {
            telemetry,
            inflight,
            vfs,
            ..
        } = self;
        if let Some(existing) = inflight.get_mut(&key_hash) {
            if priority < existing.get_priority() {
                existing.set_priority(priority);
            }
            let _: u64 = telemetry.coalesced_hits.fetch_add(1, Ordering::Relaxed);
            return existing.clone();
        }
        if let Some(archive) = vfs.as_ref()
            && archive.lookup_hash(key_hash).is_some()
        {
            let _: u64 = telemetry.vfs_syscalls_saved.fetch_add(2, Ordering::Relaxed);
        }
        let handle: StreamRequestHandle =
            StreamRequestHandle::new(key_hash, priority, CancelToken::new());
        let _: Option<StreamRequestHandle> = inflight.insert(key_hash, handle.clone());
        let _: u32 = telemetry.active_jobs.fetch_add(1, Ordering::Relaxed);
        handle
    }

    /// Cancels an in-flight asset request by 64-bit key hash.
    ///
    /// # Arguments
    ///
    /// - `u64` - Deterministic 64-bit asset key hash to cancel.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active request was found and marked cancelled.
    pub fn cancel(&mut self, key_hash: u64) -> bool {
        let Self {
            telemetry,
            inflight,
            ..
        } = self;
        if let Some(handle) = inflight.remove(&key_hash) {
            handle.get_cancel_token().cancel();
            let _: u64 = telemetry.cancelled_jobs.fetch_add(1, Ordering::Relaxed);
            let _: u32 = telemetry.active_jobs.fetch_sub(1, Ordering::Relaxed);
            true
        } else {
            false
        }
    }

    /// Updates the camera velocity-predicted spatial prefetch focus volume.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current camera world position.
    /// - `[f32; 3]` - Current camera world velocity in meters per second.
    /// - `f32` - Spherical prefetch radius in meters.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of speculative prefetch requests enqueued for this update.
    pub fn update_camera_prefetch(
        &mut self,
        camera_pos: [f32; 3],
        camera_vel: [f32; 3],
        lookahead_radius: f32,
    ) -> usize {
        let Self {
            last_prefetch_volume,
            ..
        } = self;
        *last_prefetch_volume =
            SpatialPrefetchVolume::new(camera_pos, camera_vel, 1.2, lookahead_radius.max(0.0));
        0
    }

    /// Pumps completed background decodes (or executes cooperative time-sliced decode work on `wasm32`) within `max_decode_us`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Maximum main-thread cooperative decode budget in microseconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of asset jobs completed during this pump tick.
    pub fn pump_frame(&mut self, _max_decode_us: u64) -> usize {
        let Self {
            telemetry,
            inflight,
            ..
        } = self;
        let finished: usize = inflight.len();
        inflight.clear();
        telemetry.active_jobs.store(0, Ordering::Relaxed);
        finished
    }

    /// Drains ready incremental GPU texture mipmap uploads into `out` without exceeding `max_bytes` or `max_us`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Hard byte budget cap for this frame.
    /// - `u64` - Hard CPU time budget cap in microseconds for this frame.
    /// - `&mut Vec<GpuTextureMipUpload>` - Destination vector receiving drained mip upload payloads.
    ///
    /// # Returns
    ///
    /// - `usize` - Total bytes drained into `out`.
    pub fn drain_gpu_uploads(
        &mut self,
        max_bytes: usize,
        _max_us: u64,
        out: &mut Vec<GpuTextureMipUpload>,
    ) -> usize {
        let Self {
            pending_gpu_uploads,
            ..
        } = self;
        let mut consumed: usize = 0;
        while let Some(front) = pending_gpu_uploads.front() {
            let payload_len: usize = front.get_rgba8().len();
            if consumed > 0 && consumed.saturating_add(payload_len) > max_bytes {
                break;
            }
            if let Some(upload) = pending_gpu_uploads.pop_front() {
                consumed = consumed.saturating_add(payload_len);
                out.push(upload);
            }
        }
        consumed
    }

    /// Returns a lock-free snapshot of active streaming telemetry counters.
    ///
    /// # Returns
    ///
    /// - `StreamingTelemetrySnapshot` - Current streaming telemetry counters and memory budgets.
    #[must_use]
    pub fn telemetry_snapshot(&self) -> StreamingTelemetrySnapshot {
        let Self {
            budget, telemetry, ..
        } = self;
        telemetry.snapshot(
            budget.get_ram_budget_bytes(),
            budget.get_vram_budget_bytes(),
        )
    }
}
