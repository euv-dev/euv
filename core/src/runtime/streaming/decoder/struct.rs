use super::*;

/// Unified asynchronous asset streaming coordinator orchestrating `.euvpak` VFS reads, priority decoding, Clock-LRU residency, spatial prefetch, and frame-budgeted GPU uploads.
#[derive(Debug)]
pub struct AssetStreamCoordinator {
    /// Active memory and per-frame time ceilings.
    pub(crate) budget: AssetStreamBudget,
    /// Optional mounted `.euvpak` virtual filesystem archive.
    pub(crate) vfs: Option<Arc<EuvPakArchive>>,
    /// Lock-free atomic streaming telemetry counters.
    pub(crate) telemetry: Arc<StreamingTelemetryCounters>,
    /// Active request registry keyed by 64-bit asset hash for request coalescing.
    pub(crate) inflight: HashMap<u64, StreamRequestHandle>,
    /// Queued incremental GPU texture mipmap uploads awaiting budget-capped draining.
    pub(crate) pending_gpu_uploads: VecDeque<GpuTextureMipUpload>,
    /// Most recent velocity-predicted spatial prefetch focus volume.
    pub(crate) last_prefetch_volume: SpatialPrefetchVolume,
}
