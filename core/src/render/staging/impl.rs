use super::*;

/// Default AAA staging belt initialization using `4 MiB` and `1.5 ms` frame caps.
impl Default for GpuUploadBelt {
    /// Creates a `GpuUploadBelt` configured with `GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME` and `GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized staging belt ready for per-frame uploads.
    fn default() -> Self {
        Self {
            max_bytes_per_frame: GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,
            max_time_us_per_frame: GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
            frame_bytes_used: 0,
            frame_time_us_used: 0,
            frame_index: 0,
            next_ticket_id: 1,
            pending_tickets: VecDeque::new(),
        }
    }
}

/// Frame-budgeted scheduling and accounting routines for `GpuUploadBelt`.
impl GpuUploadBelt {
    /// Resets per-frame byte and microsecond counters and advances the triple-buffered staging ring index.
    pub fn begin_frame(&mut self) {
        self.set_frame_bytes_used(0);
        self.set_frame_time_us_used(0);
        let next_frame: u64 = self.get_frame_index().wrapping_add(1);
        self.set_frame_index(next_frame);
    }

    /// Enqueues a resource upload ticket onto the staging belt.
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
        self.get_mut_pending_tickets().push_back(ticket);
        ticket
    }

    /// Attempts to charge `byte_size` and `elapsed_us` against the active frame budget ceilings.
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
        if next_bytes > self.get_max_bytes_per_frame() || next_us > self.get_max_time_us_per_frame()
        {
            return false;
        }
        self.set_frame_bytes_used(next_bytes);
        self.set_frame_time_us_used(next_us);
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

    /// Drains queued upload tickets that fit within the remaining frame byte budget into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuUploadTicket>` - Destination list receiving dispatched upload tickets.
    ///
    /// # Returns
    ///
    /// - `usize` - Total bytes drained into `out`.
    pub fn drain_within_budget(&mut self, out: &mut Vec<GpuUploadTicket>) -> usize {
        let mut drained_bytes: usize = 0;
        loop {
            let next_size: Option<usize> = self
                .get_pending_tickets()
                .front()
                .map(|ticket: &GpuUploadTicket| ticket.get_byte_size());
            let Some(byte_size) = next_size else {
                break;
            };
            if !self.try_consume_budget(byte_size, 0) {
                break;
            }
            if let Some(ticket) = self.get_mut_pending_tickets().pop_front() {
                drained_bytes = drained_bytes.saturating_add(ticket.get_byte_size());
                out.push(ticket);
            }
        }
        drained_bytes
    }
}
