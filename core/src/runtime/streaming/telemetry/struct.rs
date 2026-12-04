use super::*;

/// Lock-free point-in-time snapshot of VFS, async decode, residency, and eviction telemetry.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, PartialEq)]
pub struct StreamingTelemetrySnapshot {
    /// Number of in-flight decode or load jobs currently queued or executing.
    #[get(type(copy))]
    pub(crate) active_jobs: u32,
    /// Total duplicate asset requests coalesced onto an existing in-flight or resident entry.
    #[get(type(copy))]
    pub(crate) coalesced_hits: u64,
    /// Total queued jobs cancelled before completion.
    #[get(type(copy))]
    pub(crate) cancelled_jobs: u64,
    /// Current decoded asset RAM usage in bytes.
    #[get(type(copy))]
    pub(crate) ram_used_bytes: usize,
    /// Configured decoded asset RAM ceiling in bytes.
    #[get(type(copy))]
    pub(crate) ram_budget_bytes: usize,
    /// Current resident GPU VRAM usage in bytes.
    #[get(type(copy))]
    pub(crate) vram_used_bytes: usize,
    /// Configured GPU VRAM ceiling in bytes.
    #[get(type(copy))]
    pub(crate) vram_budget_bytes: usize,
    /// Count of textures currently resident at the `MipTail` tier.
    #[get(type(copy))]
    pub(crate) textures_mip_tail: u32,
    /// Count of textures currently resident at the `MidMip` tier.
    #[get(type(copy))]
    pub(crate) textures_mid_mip: u32,
    /// Count of textures currently resident at the `FullRes` tier.
    #[get(type(copy))]
    pub(crate) textures_full_res: u32,
    /// Cumulative cold texture evictions demoted safely back to `MipTail`.
    #[get(type(copy))]
    pub(crate) evictions_to_mip_tail: u64,
    /// Observed 99th-percentile single-job decode duration in microseconds.
    #[get(type(copy))]
    pub(crate) decode_p99_us: u64,
    /// Estimated loose-file OS syscalls saved by `.euvpak` virtual filesystem lookups.
    #[get(type(copy))]
    pub(crate) vfs_syscalls_saved: u64,
}

/// Lock-free atomic counters backing `StreamingTelemetrySnapshot`.
#[derive(Debug)]
pub struct StreamingTelemetryCounters {
    /// Atomic count of currently active decode jobs.
    pub(crate) active_jobs: AtomicU32,
    /// Atomic count of coalesced duplicate requests.
    pub(crate) coalesced_hits: AtomicU64,
    /// Atomic count of cancelled jobs.
    pub(crate) cancelled_jobs: AtomicU64,
    /// Atomic decoded RAM usage in bytes.
    pub(crate) ram_used_bytes: AtomicUsize,
    /// Atomic resident VRAM usage in bytes.
    pub(crate) vram_used_bytes: AtomicUsize,
    /// Atomic count of textures resident at `MipTail`.
    pub(crate) textures_mip_tail: AtomicU32,
    /// Atomic count of textures resident at `MidMip`.
    pub(crate) textures_mid_mip: AtomicU32,
    /// Atomic count of textures resident at `FullRes`.
    pub(crate) textures_full_res: AtomicU32,
    /// Atomic count of evictions demoted to `MipTail`.
    pub(crate) evictions_to_mip_tail: AtomicU64,
    /// Atomic observed decode `p99` latency in microseconds.
    pub(crate) decode_p99_us: AtomicU64,
    /// Atomic count of VFS syscalls avoided via `.euvpak`.
    pub(crate) vfs_syscalls_saved: AtomicU64,
    /// Lock-free ring buffer storing recent single-job decode durations in microseconds.
    pub(crate) decode_samples_us: [AtomicU64; STREAMING_DECODE_SAMPLE_WINDOW],
    /// Monotonic write cursor into `decode_samples_us`.
    pub(crate) decode_sample_count: AtomicUsize,
}
