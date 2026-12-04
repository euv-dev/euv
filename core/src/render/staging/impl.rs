use super::*;

/// Default AAA staging belt initialization using `4 MiB` and `1.5 ms` frame caps.
impl Default for GpuUploadBelt {
    /// Creates a `GpuUploadBelt` configured with `GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME` and `GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized staging belt ready for per-frame uploads.
    fn default() -> Self {
        Self::with_caps(
            GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,
            GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
        )
    }
}

/// Frame-budgeted scheduling, triple-buffered ring recycling, and mip-slicing routines for `GpuUploadBelt`.
impl GpuUploadBelt {
    /// Creates a `GpuUploadBelt` with explicit per-frame byte and microsecond hard ceilings.
    ///
    /// # Arguments
    ///
    /// - `usize` - Hard per-frame upload byte budget ceiling (clamped to at least `1`).
    /// - `u64` - Hard per-frame upload CPU time ceiling in microseconds (clamped to at least `1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized triple-buffered staging belt.
    #[must_use]
    pub fn with_caps(max_bytes_per_frame: usize, max_time_us_per_frame: u64) -> Self {
        let cap_bytes: usize = max_bytes_per_frame.max(1);
        let cap_us: u64 = max_time_us_per_frame.max(1);
        let ring_cap: usize = cap_bytes.max(GPU_UPLOAD_BELT_RING_SLOT_BYTES);
        let ring_slots: [GpuStagingRingSlot; GPU_UPLOAD_BELT_RING_SLOTS] = [
            GpuStagingRingSlot::new(0, 0, 0, ring_cap, true),
            GpuStagingRingSlot::new(1, 0, 0, ring_cap, true),
            GpuStagingRingSlot::new(2, 0, 0, ring_cap, true),
        ];
        Self {
            max_bytes_per_frame: cap_bytes,
            max_time_us_per_frame: cap_us,
            frame_bytes_used: 0,
            frame_time_us_used: 0,
            frame_index: 0,
            next_ticket_id: 1,
            pending_tickets: VecDeque::new(),
            ring_slots,
            completed_fence: 0,
            deferred_count: 0,
            frame_cap_hits: 0,
            total_bytes_uploaded: 0,
            total_tickets_dispatched: 0,
            pending_mip_uploads: Vec::new(),
        }
    }

    /// Returns the active triple-buffered staging ring slot index (`0..GPU_UPLOAD_BELT_RING_SLOTS`).
    ///
    /// # Returns
    ///
    /// - `u8` - Active staging ring slot index for the current frame.
    #[must_use]
    pub fn active_ring_slot(&self) -> u8 {
        (self.get_frame_index() % (GPU_UPLOAD_BELT_RING_SLOTS as u64)) as u8
    }

    /// Advances the confirmed GPU completion fence and recycles all staging ring slots whose fence has retired.
    ///
    /// # Arguments
    ///
    /// - `u64` - Monotonic frame fence value confirmed completed by the GPU timeline.
    pub fn signal_gpu_fence(&mut self, completed_frame: u64) {
        let next_fence: u64 = self.get_completed_fence().max(completed_frame);
        self.set_completed_fence(next_fence);
        let mut slots: [GpuStagingRingSlot; GPU_UPLOAD_BELT_RING_SLOTS] = self.get_ring_slots();
        for slot in slots.iter_mut() {
            if slot.get_fence_value() <= next_fence {
                slot.set_bytes_allocated(0);
                slot.set_retired(true);
            }
        }
        self.set_ring_slots(slots);
    }

    /// Resets per-frame byte and microsecond counters, advances the triple-buffered staging ring index, and retires completed ring slots.
    pub fn begin_frame(&mut self) {
        self.set_frame_bytes_used(0);
        self.set_frame_time_us_used(0);
        let next_frame: u64 = self.get_frame_index().wrapping_add(1);
        self.set_frame_index(next_frame);
        let auto_retired_fence: u64 = next_frame.saturating_sub(GPU_UPLOAD_BELT_RING_SLOTS as u64);
        if auto_retired_fence > self.get_completed_fence() {
            self.signal_gpu_fence(auto_retired_fence);
        }
        let slot_idx: usize = (next_frame % (GPU_UPLOAD_BELT_RING_SLOTS as u64)) as usize;
        let mut slots: [GpuStagingRingSlot; GPU_UPLOAD_BELT_RING_SLOTS] = self.get_ring_slots();
        if slots[slot_idx].get_retired()
            || slots[slot_idx].get_fence_value() <= self.get_completed_fence()
        {
            slots[slot_idx].set_bytes_allocated(0);
            slots[slot_idx].set_fence_value(next_frame);
            slots[slot_idx].set_retired(false);
        }
        self.set_ring_slots(slots);
    }

    /// Returns `true` when the active staging ring slot has retired its prior fence and can accept `byte_size` bytes.
    ///
    /// # Arguments
    ///
    /// - `usize` - Proposed upload allocation size in bytes.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the active ring slot can accommodate `byte_size`.
    #[must_use]
    pub fn can_allocate_in_active_ring(&self, byte_size: usize) -> bool {
        let slot_idx: usize = self.active_ring_slot() as usize;
        let slots: [GpuStagingRingSlot; GPU_UPLOAD_BELT_RING_SLOTS] = self.get_ring_slots();
        let slot: GpuStagingRingSlot = slots[slot_idx];
        let fence_ready: bool = slot.get_fence_value() <= self.get_frame_index()
            && (slot.get_retired()
                || slot.get_fence_value() == self.get_frame_index()
                || slot.get_fence_value() <= self.get_completed_fence());
        fence_ready
            && slot.get_bytes_allocated().saturating_add(byte_size) <= slot.get_capacity_bytes()
    }

    /// Enqueues a resource upload ticket onto the staging belt ordered by `StreamPriority` (and mip-tail first within equal priority).
    ///
    /// # Arguments
    ///
    /// - `u32` - Target resource identifier (texture slot or mesh ID).
    /// - `GpuUploadKind` - Resource category.
    /// - `StreamPriority` - Scheduling priority lane.
    /// - `usize` - Payload byte size.
    /// - `u8` - Target mipmap level.
    ///
    /// # Returns
    ///
    /// - `GpuUploadTicket` - Created upload ticket snapshot.
    pub fn enqueue(
        &mut self,
        resource_id: u32,
        kind: GpuUploadKind,
        priority: StreamPriority,
        byte_size: usize,
        mip_level: u8,
    ) -> GpuUploadTicket {
        let ticket_id: u64 = self.get_next_ticket_id();
        self.set_next_ticket_id(ticket_id.wrapping_add(1));
        let ticket: GpuUploadTicket =
            GpuUploadTicket::new(ticket_id, resource_id, kind, priority, byte_size, mip_level);
        let queue: &mut VecDeque<GpuUploadTicket> = self.get_mut_pending_tickets();
        let insert_pos: usize = queue
            .iter()
            .position(|existing: &GpuUploadTicket| {
                priority < existing.get_priority()
                    || (priority == existing.get_priority()
                        && kind == GpuUploadKind::TextureMip
                        && existing.get_kind() == GpuUploadKind::TextureMip
                        && mip_level > existing.get_mip_level())
            })
            .unwrap_or(queue.len());
        queue.insert(insert_pos, ticket);
        let total_deferred: usize = self
            .get_pending_tickets()
            .len()
            .saturating_add(self.get_pending_mip_uploads().len());
        self.set_deferred_count(total_deferred);
        ticket
    }

    /// Enqueues an incremental texture mipmap level upload payload ordered by priority (`Critical` mip-tails first, then higher mip promotions), deduplicating matching `(texture_slot, mip_level)` entries.
    ///
    /// # Arguments
    ///
    /// - `StreamPriority` - Scheduling priority lane (`Critical` for mip-tails, `VisibleHigh`/`PrefetchMedium` for high-res promotions).
    /// - `GpuTextureMipUpload` - Incremental RGBA8 texture mipmap payload.
    ///
    /// # Returns
    ///
    /// - `GpuUploadTicket` - Assigned upload reservation ticket.
    pub fn enqueue_mip_upload(
        &mut self,
        priority: StreamPriority,
        upload: GpuTextureMipUpload,
    ) -> GpuUploadTicket {
        let slot: u32 = upload.get_texture_slot();
        let mip: u8 = upload.get_mip_level();
        let byte_size: usize = upload.get_rgba8().len();
        if let Some(existing_idx) =
            self.get_pending_mip_uploads()
                .iter()
                .position(|slice: &GpuStagedMipSlice| {
                    slice.get_upload().get_texture_slot() == slot
                        && slice.get_upload().get_mip_level() == mip
                })
        {
            let existing_priority: StreamPriority =
                self.get_pending_mip_uploads()[existing_idx].get_priority();
            let existing_id: u64 = self.get_pending_mip_uploads()[existing_idx].get_ticket_id();
            let upgraded: StreamPriority = if priority < existing_priority {
                priority
            } else {
                existing_priority
            };
            self.get_mut_pending_mip_uploads()[existing_idx].set_priority(upgraded);
            self.get_mut_pending_mip_uploads()[existing_idx].set_upload(upload);
            return GpuUploadTicket::new(
                existing_id,
                slot,
                GpuUploadKind::TextureMip,
                upgraded,
                byte_size,
                mip,
            );
        }
        let ticket_id: u64 = self.get_next_ticket_id();
        self.set_next_ticket_id(ticket_id.wrapping_add(1));
        let slice: GpuStagedMipSlice = GpuStagedMipSlice {
            ticket_id,
            priority,
            upload,
        };
        let insert_pos: usize = self
            .get_pending_mip_uploads()
            .iter()
            .position(|existing: &GpuStagedMipSlice| {
                priority < existing.get_priority()
                    || (priority == existing.get_priority()
                        && mip > existing.get_upload().get_mip_level())
            })
            .unwrap_or(self.get_pending_mip_uploads().len());
        self.get_mut_pending_mip_uploads().insert(insert_pos, slice);
        let total_deferred: usize = self
            .get_pending_tickets()
            .len()
            .saturating_add(self.get_pending_mip_uploads().len());
        self.set_deferred_count(total_deferred);
        GpuUploadTicket::new(
            ticket_id,
            slot,
            GpuUploadKind::TextureMip,
            priority,
            byte_size,
            mip,
        )
    }

    /// Attempts to charge `byte_size` and `elapsed_us` against the active frame byte, microsecond, and staging ring ceilings.
    ///
    /// # Arguments
    ///
    /// - `usize` - Payload bytes to charge.
    /// - `u64` - Upload CPU time in microseconds to charge.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the charge fits within both byte and microsecond ceilings.
    pub fn try_consume_budget(&mut self, byte_size: usize, elapsed_us: u64) -> bool {
        let next_bytes: usize = self.get_frame_bytes_used().saturating_add(byte_size);
        let next_us: u64 = self.get_frame_time_us_used().saturating_add(elapsed_us);
        if next_bytes > self.get_max_bytes_per_frame()
            || next_us > self.get_max_time_us_per_frame()
            || !self.can_allocate_in_active_ring(byte_size)
        {
            self.set_frame_cap_hits(self.get_frame_cap_hits().saturating_add(1));
            return false;
        }
        self.set_frame_bytes_used(next_bytes);
        self.set_frame_time_us_used(next_us);
        self.set_total_bytes_uploaded(
            self.get_total_bytes_uploaded()
                .saturating_add(byte_size as u64),
        );
        let slot_idx: usize = self.active_ring_slot() as usize;
        let mut slots: [GpuStagingRingSlot; GPU_UPLOAD_BELT_RING_SLOTS] = self.get_ring_slots();
        let next_alloc: usize = slots[slot_idx]
            .get_bytes_allocated()
            .saturating_add(byte_size);
        slots[slot_idx].set_bytes_allocated(next_alloc);
        slots[slot_idx].set_fence_value(self.get_frame_index());
        slots[slot_idx].set_retired(false);
        self.set_ring_slots(slots);
        true
    }

    /// Returns the remaining upload byte allowance for the active frame.
    ///
    /// # Returns
    ///
    /// - `usize` - Remaining upload bytes permitted this frame.
    #[must_use]
    pub fn remaining_bytes(&self) -> usize {
        self.get_max_bytes_per_frame()
            .saturating_sub(self.get_frame_bytes_used())
    }

    /// Returns the remaining upload microsecond allowance for the active frame.
    ///
    /// # Returns
    ///
    /// - `u64` - Remaining upload microseconds permitted this frame.
    #[must_use]
    pub fn remaining_time_us(&self) -> u64 {
        self.get_max_time_us_per_frame()
            .saturating_sub(self.get_frame_time_us_used())
    }

    /// Drains priority-ordered upload tickets that fit within both byte and microsecond frame ceilings into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuUploadTicket>` - Destination list receiving dispatched upload tickets.
    /// - `u64` - Explicit CPU microsecond cost charged per ticket (or `0` to estimate from byte size).
    ///
    /// # Returns
    ///
    /// - `usize` - Total bytes drained into `out`.
    pub fn drain_within_budget_timed(
        &mut self,
        out: &mut Vec<GpuUploadTicket>,
        cost_us_per_ticket: u64,
    ) -> usize {
        let mut drained_bytes: usize = 0;
        loop {
            let next_size: Option<usize> = self
                .get_pending_tickets()
                .front()
                .map(|ticket: &GpuUploadTicket| ticket.get_byte_size());
            let Some(byte_size) = next_size else {
                break;
            };
            let estimated_us: u64 = if cost_us_per_ticket > 0 {
                cost_us_per_ticket
            } else {
                (byte_size / GPU_UPLOAD_BELT_BYTES_PER_US_FLOOR) as u64
            };
            if !self.try_consume_budget(byte_size, estimated_us) {
                break;
            }
            if let Some(ticket) = self.get_mut_pending_tickets().pop_front() {
                drained_bytes = drained_bytes.saturating_add(ticket.get_byte_size());
                self.set_total_tickets_dispatched(
                    self.get_total_tickets_dispatched().saturating_add(1),
                );
                out.push(ticket);
            }
        }
        let deferred: usize = self
            .get_pending_tickets()
            .len()
            .saturating_add(self.get_pending_mip_uploads().len());
        self.set_deferred_count(deferred);
        drained_bytes
    }

    /// Drains queued upload tickets that fit within the remaining frame byte and time budget into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuUploadTicket>` - Destination list receiving dispatched upload tickets.
    ///
    /// # Returns
    ///
    /// - `usize` - Total bytes drained into `out`.
    pub fn drain_within_budget(&mut self, out: &mut Vec<GpuUploadTicket>) -> usize {
        self.drain_within_budget_timed(out, 0)
    }

    /// Drains priority-ordered incremental texture mipmap uploads into `out` while strictly respecting both `<= max_bytes_per_frame` and `<= max_time_us_per_frame`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuTextureMipUpload>` - Destination list receiving budget-compliant mip uploads for this frame.
    ///
    /// # Returns
    ///
    /// - `usize` - Total mipmap payload bytes drained into `out`.
    pub fn drain_mip_uploads_into(&mut self, out: &mut Vec<GpuTextureMipUpload>) -> usize {
        let mut drained_bytes: usize = 0;
        let mut dispatched: usize = 0;
        #[cfg(not(target_arch = "wasm32"))]
        let drain_start: Instant = Instant::now();
        let pending_len: usize = self.get_pending_mip_uploads().len();
        while dispatched < pending_len {
            let next_bytes: usize = self.get_pending_mip_uploads()[dispatched]
                .get_upload()
                .get_rgba8()
                .len();
            #[cfg(not(target_arch = "wasm32"))]
            let measured_us: u64 = drain_start.elapsed().as_micros() as u64;
            #[cfg(target_arch = "wasm32")]
            let measured_us: u64 = 0;
            let incremental_us: u64 = measured_us
                .saturating_sub(self.get_frame_time_us_used())
                .max((next_bytes / GPU_UPLOAD_BELT_BYTES_PER_US_FLOOR) as u64);
            if !self.try_consume_budget(next_bytes, incremental_us) {
                break;
            }
            drained_bytes = drained_bytes.saturating_add(next_bytes);
            dispatched += 1;
        }
        if dispatched > 0 {
            let mut moved_count: u64 = 0;
            for slice in self.get_mut_pending_mip_uploads().drain(0..dispatched) {
                out.push(slice.upload);
                moved_count = moved_count.saturating_add(1);
            }
            self.set_total_tickets_dispatched(
                self.get_total_tickets_dispatched()
                    .saturating_add(moved_count),
            );
        }
        let deferred: usize = self
            .get_pending_tickets()
            .len()
            .saturating_add(self.get_pending_mip_uploads().len());
        self.set_deferred_count(deferred);
        drained_bytes
    }

    /// Returns a copyable telemetry snapshot capturing active frame upload bytes, CPU microseconds, deferred items, cap hits, and active staging ring state.
    ///
    /// # Returns
    ///
    /// - `GpuUploadBeltTelemetry` - Current upload belt telemetry snapshot.
    #[must_use]
    pub fn telemetry_snapshot(&self) -> GpuUploadBeltTelemetry {
        GpuUploadBeltTelemetry {
            bytes_uploaded: self.get_frame_bytes_used(),
            time_us: self.get_frame_time_us_used(),
            deferred_count: self.get_deferred_count(),
            frame_cap_hits: self.get_frame_cap_hits(),
            total_bytes_uploaded: self.get_total_bytes_uploaded(),
            total_tickets_dispatched: self.get_total_tickets_dispatched(),
            active_ring_slot: self.active_ring_slot(),
            completed_fence: self.get_completed_fence(),
        }
    }
}
