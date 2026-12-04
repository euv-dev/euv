use super::*;

/// Queued resource upload reservation tracked by `GpuUploadBelt`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct GpuUploadTicket {
    /// Monotonic ticket identifier assigned on submission.
    #[get(type(copy))]
    pub(crate) ticket_id: u64,
    /// Target resource identifier (texture slot, mesh ID, or buffer handle).
    #[get(type(copy))]
    pub(crate) resource_id: u32,
    /// Category of GPU resource uploaded by this ticket.
    #[get(type(copy))]
    pub(crate) kind: GpuUploadKind,
    /// Scheduling priority lane.
    #[get(type(copy))]
    pub(crate) priority: StreamPriority,
    /// Payload byte size charged against the per-frame ceiling.
    #[get(type(copy))]
    pub(crate) byte_size: usize,
    /// Target mip level (`0` for base mip or non-texture resources).
    #[get(type(copy))]
    pub(crate) mip_level: u8,
}

/// Fence-gated staging ring slot tracking per-frame transient GPU upload allocations.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct GpuStagingRingSlot {
    /// Ring slot index in `0..GPU_UPLOAD_BELT_RING_SLOTS`.
    #[get(type(copy))]
    pub(crate) slot_index: u8,
    /// Monotonic frame fence value that must retire before this slot is overwritten.
    #[get(type(copy))]
    pub(crate) fence_value: u64,
    /// Active bytes allocated inside this ring slot during its bound frame.
    #[get(type(copy))]
    pub(crate) bytes_allocated: usize,
    /// Maximum byte capacity provisioned for this ring slot.
    #[get(type(copy))]
    pub(crate) capacity_bytes: usize,
    /// True once the GPU fence for this slot has completed and memory is recycled.
    #[get(type(copy))]
    pub(crate) retired: bool,
}

/// Telemetry counters exported by `GpuUploadBelt` for frame-budget diagnostics and HUD readouts.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, PartialEq)]
pub struct GpuUploadBeltTelemetry {
    /// Bytes uploaded during the active frame (`<= max_bytes_per_frame`).
    #[get(type(copy))]
    pub(crate) bytes_uploaded: usize,
    /// CPU microseconds spent staging uploads during the active frame (`<= max_time_us_per_frame`).
    #[get(type(copy))]
    pub(crate) time_us: u64,
    /// Count of remaining queued uploads deferred to future frames due to budget caps.
    #[get(type(copy))]
    pub(crate) deferred_count: usize,
    /// Cumulative number of budget cap hits encountered across frames.
    #[get(type(copy))]
    pub(crate) frame_cap_hits: u64,
    /// Cumulative bytes uploaded across the lifetime of this staging belt.
    #[get(type(copy))]
    pub(crate) total_bytes_uploaded: u64,
    /// Cumulative upload tickets dispatched across the lifetime of this staging belt.
    #[get(type(copy))]
    pub(crate) total_tickets_dispatched: u64,
    /// Active triple-buffered ring slot index (`0..=2`).
    #[get(type(copy))]
    pub(crate) active_ring_slot: u8,
    /// Highest GPU frame fence confirmed completed for ring recycling.
    #[get(type(copy))]
    pub(crate) completed_fence: u64,
}

/// Priority-scheduled texture mipmap upload slice staged inside `GpuUploadBelt`.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct GpuStagedMipSlice {
    /// Monotonic ticket identifier assigned when staged.
    #[get(type(copy))]
    pub(crate) ticket_id: u64,
    /// Scheduling priority lane (`Critical` for mip-tails, `VisibleHigh`/`PrefetchMedium` for promotions).
    #[get(type(copy))]
    pub(crate) priority: StreamPriority,
    /// Incremental RGBA8 texture mipmap upload payload.
    pub(crate) upload: GpuTextureMipUpload,
}

/// Triple-buffered frame-budgeted GPU upload staging belt enforcing `<= 4 MiB/frame` and `<= 1.5 ms/frame` upload ceilings.
#[derive(Clone, Data, Debug)]
pub struct GpuUploadBelt {
    /// Hard per-frame byte budget ceiling.
    #[get(type(copy))]
    pub(crate) max_bytes_per_frame: usize,
    /// Hard per-frame CPU upload time ceiling in microseconds.
    #[get(type(copy))]
    pub(crate) max_time_us_per_frame: u64,
    /// Bytes consumed during the active frame.
    #[get(type(copy))]
    pub(crate) frame_bytes_used: usize,
    /// Microseconds consumed during the active frame.
    #[get(type(copy))]
    pub(crate) frame_time_us_used: u64,
    /// Monotonic frame index cycling across triple-buffered staging rings.
    #[get(type(copy))]
    pub(crate) frame_index: u64,
    /// Next monotonic ticket identifier.
    #[get(type(copy))]
    pub(crate) next_ticket_id: u64,
    /// Queued upload tickets awaiting frame-budgeted dispatch.
    pub(crate) pending_tickets: VecDeque<GpuUploadTicket>,
    /// Triple-buffered fence-gated staging ring slots.
    #[get(type(copy))]
    pub(crate) ring_slots: [GpuStagingRingSlot; GPU_UPLOAD_BELT_RING_SLOTS],
    /// Highest GPU fence value confirmed completed.
    #[get(type(copy))]
    pub(crate) completed_fence: u64,
    /// Number of queued tickets and mip slices deferred at the end of the latest drain.
    #[get(type(copy))]
    pub(crate) deferred_count: usize,
    /// Cumulative number of byte or time cap hits recorded across frames.
    #[get(type(copy))]
    pub(crate) frame_cap_hits: u64,
    /// Cumulative total bytes dispatched through this staging belt.
    #[get(type(copy))]
    pub(crate) total_bytes_uploaded: u64,
    /// Cumulative total tickets dispatched through this staging belt.
    #[get(type(copy))]
    pub(crate) total_tickets_dispatched: u64,
    /// Priority-ordered incremental texture mipmap upload queue.
    pub(crate) pending_mip_uploads: Vec<GpuStagedMipSlice>,
}
