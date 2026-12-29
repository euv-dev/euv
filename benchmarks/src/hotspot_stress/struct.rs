use super::*;

/// Measured latency percentiles, throughput, allocation counts, memory, and subsystem detail for one hotspot stress benchmark.
#[derive(Clone, Debug, Default, Deserialize, Getter, PartialEq, Serialize)]
pub struct HotspotStressEntry {
    /// Canonical benchmark name.
    pub(crate) name: String,
    /// Owning subsystem label (`layout`, `scene`, `render`, `reactive`, or `visual`).
    pub(crate) subsystem: String,
    /// Number of measured iterations.
    #[get(type(copy))]
    pub(crate) iterations: usize,
    /// Median (p50) latency per iteration in microseconds.
    #[get(type(copy))]
    pub(crate) p50_us: f64,
    /// 95th percentile latency per iteration in microseconds.
    #[get(type(copy))]
    pub(crate) p95_us: f64,
    /// 99th percentile latency per iteration in microseconds.
    #[get(type(copy))]
    pub(crate) p99_us: f64,
    /// Maximum single-iteration latency in microseconds.
    #[get(type(copy))]
    pub(crate) max_us: f64,
    /// Arithmetic mean latency per iteration in microseconds.
    #[get(type(copy))]
    pub(crate) mean_us: f64,
    /// Effective sustained throughput (`1_000_000 / mean_us`).
    #[get(type(copy))]
    pub(crate) effective_fps: f64,
    /// Mean heap allocations per iteration.
    #[get(type(copy))]
    pub(crate) allocs_per_op: f64,
    /// Mean heap bytes allocated per iteration.
    #[get(type(copy))]
    pub(crate) bytes_per_op: f64,
    /// Peak positive live heap bytes observed during the measured window.
    #[get(type(copy))]
    pub(crate) peak_live_bytes: u64,
    /// Deterministic verification checksum or quality summary metadata.
    pub(crate) detail: String,
}

/// Complete serialized report produced by `run_filtered_hotspot_stress_suite`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct HotspotStressReport {
    /// Whether in-process `CountingAllocator` tracking was compiled in.
    #[get(type(copy))]
    pub(crate) allocation_tracking: bool,
    /// Ordered hotspot stress results across all selected subsystems.
    pub(crate) entries: Vec<HotspotStressEntry>,
}

/// Visual quality summary computed directly from rendered RGBA8 framebuffers.
#[derive(Clone, Copy, Debug, Default, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct VisualQualityMetrics {
    /// Normalized Sobel edge sharpness score at 1x DPI.
    #[get(type(copy))]
    pub(crate) sharpness_1x: f64,
    /// Normalized Sobel edge sharpness score at 2x HiDPI.
    #[get(type(copy))]
    pub(crate) sharpness_2x: f64,
    /// Fraction of non-background edge pixels exhibiting smooth intermediate AA coverage.
    #[get(type(copy))]
    pub(crate) aa_edge_smoothness: f64,
    /// Structural similarity index (SSIM) comparing candidate partial/incremental render vs full reference.
    #[get(type(copy))]
    pub(crate) ssim: f64,
    /// Peak signal-to-noise ratio (PSNR in dB) comparing candidate vs full reference.
    #[get(type(copy))]
    pub(crate) psnr_db: f64,
    /// Total RGBA8 framebuffer byte footprint at 2x HiDPI.
    #[get(type(copy))]
    pub(crate) framebuffer_bytes_2x: usize,
}

/// Quantitative far-horizon edge aliasing, temporal flicker, near-field sharpness, and GPU prep metrics for 3D `/water`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Getter, PartialEq, Serialize)]
pub struct Water3dHorizonMetrics {
    /// Maximum vertical 1px luminance discontinuity across the level (`roll=0`) horizon seam.
    #[get(type(copy))]
    pub(crate) level_seam_max_jump: f64,
    /// Mean vertical 1px luminance jump along the level (`roll=0`) horizon seam.
    #[get(type(copy))]
    pub(crate) level_seam_mean_jump: f64,
    /// Mean second-derivative horizontal jaggedness energy along the tilted (`8 deg`) horizon band.
    #[get(type(copy))]
    pub(crate) tilted_jaggedness: f64,
    /// Count of sharp un-antialiased stair-step pixels (`|dL/dy| > 14` with no intermediate AA step) along the tilted horizon.
    #[get(type(copy))]
    pub(crate) tilted_step_spikes: usize,
    /// Mean per-pixel frame-to-frame luminance delta in the far-water band across consecutive 60Hz ticks.
    #[get(type(copy))]
    pub(crate) far_water_temporal_flicker: f64,
    /// Maximum per-pixel frame-to-frame luminance spike in the far-water band across ticks.
    #[get(type(copy))]
    pub(crate) far_water_max_flicker: f64,
    /// Mean per-pixel frame-to-frame luminance delta across the full frame.
    #[get(type(copy))]
    pub(crate) full_frame_temporal_flicker: f64,
    /// Maximum per-pixel frame-to-frame luminance delta across the full frame.
    #[get(type(copy))]
    pub(crate) full_frame_max_flicker: f64,
    /// Fraction of full-frame pixel transitions exceeding a 24-luma flicker spike threshold.
    #[get(type(copy))]
    pub(crate) full_frame_spike_ratio: f64,
    /// Mean per-pixel frame-to-frame luminance delta in the sky band above the horizon.
    #[get(type(copy))]
    pub(crate) sky_temporal_flicker: f64,
    /// Maximum per-pixel frame-to-frame luminance delta in the sky band.
    #[get(type(copy))]
    pub(crate) sky_max_flicker: f64,
    /// Peak single-tick mean sky-band luminance jump (catches periodic sky-LUT rebake pops).
    #[get(type(copy))]
    pub(crate) peak_step_sky_flicker: f64,
    /// Mean per-pixel frame-to-frame luminance delta in the mid-water band (boat, buoys, wake).
    #[get(type(copy))]
    pub(crate) mid_water_temporal_flicker: f64,
    /// Maximum per-pixel frame-to-frame luminance delta in the mid-water band.
    #[get(type(copy))]
    pub(crate) mid_water_max_flicker: f64,
    /// Mean per-pixel frame-to-frame luminance delta in the near-water foreground band.
    #[get(type(copy))]
    pub(crate) near_water_temporal_flicker: f64,
    /// Maximum per-pixel frame-to-frame luminance delta in the near-water foreground band.
    #[get(type(copy))]
    pub(crate) near_water_max_flicker: f64,
    /// Highest mean per-pixel temporal luminance delta among an 8x6 spatial tile grid.
    #[get(type(copy))]
    pub(crate) worst_tile_flicker: f64,
    /// Column index (`0..8`) of the highest-flicker spatial tile.
    #[get(type(copy))]
    pub(crate) worst_tile_x: usize,
    /// Row index (`0..6`) of the highest-flicker spatial tile.
    #[get(type(copy))]
    pub(crate) worst_tile_y: usize,
    /// Sobel edge sharpness in the near-field water and boat region (`y > horizon + 40px`).
    #[get(type(copy))]
    pub(crate) near_water_sharpness: f64,
    /// Mean latency in microseconds for `LiquidOpticalRenderer::build_gpu_ocean_pass_into`.
    #[get(type(copy))]
    pub(crate) gpu_pass_prep_us: f64,
    /// Number of projected maritime vertices emitted in `GpuOceanScenePass`.
    #[get(type(copy))]
    pub(crate) gpu_boat_verts: usize,
}
