use super::*;

/// Display formatting for `PlatformError`.
impl fmt::Display for PlatformError {
    /// Formats `PlatformError` into a human-readable diagnostic message.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error value.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, factor_val: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::WindowNotFound(id) => write!(factor_val, "{ERR_WINDOW_NOT_FOUND}: {id}"),
            Self::InitializationFailed(msg) => {
                write!(factor_val, "{ERR_NATIVE_INIT_FAILED}: {msg}")
            }
            Self::SurfaceError(msg) => write!(factor_val, "{ERR_SURFACE_UNAVAILABLE}: {msg}"),
            Self::Unsupported(msg) => write!(factor_val, "{msg}"),
        }
    }
}

/// Standard `Error` marker implementation for `PlatformError`.
impl Error for PlatformError {}

/// Helper accessors for `GpuFrameSubmission`.
impl GpuFrameSubmission {
    /// Returns a borrowed reference to the optional R8 glyph atlas upload payload.
    ///
    /// # Returns
    ///
    /// - `Option<&DirectGpuAtlasUpload>` - Borrowed R8 glyph atlas payload when present.
    #[must_use]
    pub fn glyph_atlas_r8_ref(&self) -> Option<&DirectGpuAtlasUpload> {
        let Self { glyph_atlas_r8, .. } = self;
        glyph_atlas_r8.as_ref()
    }

    /// Returns a borrowed reference to the optional packed RGBA8 image atlas upload payload.
    ///
    /// # Returns
    ///
    /// - `Option<&DirectGpuAtlasUpload>` - Borrowed RGBA8 image atlas payload when present.
    #[must_use]
    pub fn image_atlas_rgba8_ref(&self) -> Option<&DirectGpuAtlasUpload> {
        let Self {
            image_atlas_rgba8, ..
        } = self;
        image_atlas_rgba8.as_ref()
    }

    /// Attaches an optional R8 glyph atlas upload payload and its dirty sub-rectangles.
    ///
    /// # Arguments
    ///
    /// - `Option<DirectGpuAtlasUpload>` - Backing R8 glyph atlas upload payload.
    /// - `Vec<PixelDirtyRect>` - Dirty sub-rectangles pending GPU upload.
    pub fn set_glyph_atlas_payload(
        &mut self,
        atlas: Option<DirectGpuAtlasUpload>,
        dirty_rects: Vec<PixelDirtyRect>,
    ) {
        let Self {
            glyph_atlas_r8,
            glyph_dirty_rects,
            ..
        } = self;
        *glyph_atlas_r8 = atlas;
        *glyph_dirty_rects = dirty_rects;
    }

    /// Returns total 64-byte primitive instance count across all queued `GpuBatch` records.
    ///
    /// # Returns
    ///
    /// - `usize` - Total primitive instance count.
    #[must_use]
    pub fn total_primitive_count(&self) -> usize {
        self.get_batches()
            .iter()
            .map(|batch: &GpuBatch| {
                batch
                    .get_primitives()
                    .len()
                    .max(batch.get_instances().len())
            })
            .sum()
    }
}

/// Constructors for `GpuPresentReceipt`.
impl GpuPresentReceipt {
    /// Returns an unsupported no-op receipt indicating the platform falls back to framebuffer presentation.
    ///
    /// # Returns
    ///
    /// - `Self` - Receipt with `presented = false` and `device_lost = false`.
    #[must_use]
    pub fn unsupported() -> Self {
        Self::default()
    }
}
