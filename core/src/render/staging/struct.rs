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
}
