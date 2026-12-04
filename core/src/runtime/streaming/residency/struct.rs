use super::*;

/// Memory and per-frame time ceilings governing `AssetStreamCoordinator` decode and residency pools.
#[derive(Clone, Copy, Data, Debug, Eq, Hash, New, PartialEq)]
pub struct AssetStreamBudget {
    /// Maximum resident decoded asset RAM footprint in bytes.
    #[get(type(copy))]
    pub(crate) ram_budget_bytes: usize,
    /// Maximum resident GPU texture and mesh VRAM footprint in bytes.
    #[get(type(copy))]
    pub(crate) vram_budget_bytes: usize,
    /// Maximum main-thread cooperative decode budget per frame in microseconds.
    #[get(type(copy))]
    pub(crate) max_decode_us_per_frame: u64,
    /// Maximum GPU upload payload per frame in bytes.
    #[get(type(copy))]
    pub(crate) max_gpu_upload_bytes_per_frame: usize,
    /// Maximum GPU upload CPU time per frame in microseconds.
    #[get(type(copy))]
    pub(crate) max_gpu_upload_us_per_frame: u64,
}
