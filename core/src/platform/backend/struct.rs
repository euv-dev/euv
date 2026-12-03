use super::*;

/// Self-contained direct-GPU frame submission passed from `AppRunner` to `PlatformBackend::present_gpu_frame`.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct GpuFrameSubmission {
    /// Authoritative physical surface width in pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Authoritative physical surface height in pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Active display scale factor (`[0.25, 16.0]`).
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Surface background clear color.
    #[get(type(copy))]
    pub(crate) clear_color: Color,
    /// Order-preserving 64-byte `GpuPrimitiveInstance` draw batches.
    pub(crate) batches: Vec<GpuBatch>,
    /// Active Dual-Kawase backdrop blur regions for Pass 3.
    pub(crate) blur_passes: Vec<GpuBackdropBlurPass>,
    /// Optional external 3D/Fluid GPU texture handle (`0` when absent).
    #[get(type(copy))]
    pub(crate) external_texture_handle: usize,
    /// Optional incremental R8 glyph atlas upload payload for direct GPU text rendering.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) glyph_atlas_r8: Option<DirectGpuAtlasUpload>,
    /// Dirty sub-rectangles inside `glyph_atlas_r8` pending incremental GPU upload.
    pub(crate) glyph_dirty_rects: Vec<PixelDirtyRect>,
    /// Optional packed RGBA8 image atlas payload for direct GPU image quad rendering.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) image_atlas_rgba8: Option<DirectGpuAtlasUpload>,
}

/// Hardware presentation telemetry and fault status returned by `PlatformBackend::present_gpu_frame`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct GpuPresentReceipt {
    /// True when the platform backend executed native direct GPU presentation without CPU RGBA mirroring.
    #[get(type(copy))]
    pub(crate) presented: bool,
    /// Number of hardware GPU draw calls submitted during presentation.
    #[get(type(copy))]
    pub(crate) draw_calls: usize,
    /// Number of 64-byte primitive instances uploaded to GPU memory.
    #[get(type(copy))]
    pub(crate) uploaded_instances: usize,
    /// Hardware presentation timestamp in nanoseconds (`0` when unobservable).
    #[get(type(copy))]
    pub(crate) presented_time_ns: u64,
    /// Measured GPU execution duration in nanoseconds (`0` when unobservable).
    #[get(type(copy))]
    pub(crate) gpu_exec_ns: u64,
    /// True when the GPU device or presentation surface was lost and requires automatic recovery.
    #[get(type(copy))]
    pub(crate) device_lost: bool,
}
