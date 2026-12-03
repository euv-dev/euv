use super::*;

/// Default persistent incremental R8 GPU glyph atlas initialized at `1024x512`.
impl Default for IncrementalGpuGlyphAtlas {
    /// Creates an empty persistent R8 GPU glyph atlas with zero eagerly packed glyphs.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized incremental GPU glyph atlas.
    fn default() -> Self {
        let width: u32 = GPU_GLYPH_ATLAS_INITIAL_WIDTH;
        let height: u32 = GPU_GLYPH_ATLAS_INITIAL_HEIGHT;
        Self {
            width,
            height,
            pixels: vec![0u8; (width as usize).saturating_mul(height as usize)],
            cursor_x: GPU_GLYPH_ATLAS_PAD_PX,
            cursor_y: GPU_GLYPH_ATLAS_PAD_PX,
            shelf_height: 0,
            placements: HashMap::new(),
            pending_dirty_rects: Vec::new(),
            synced_revision: 0,
            synced_entry_count: 0,
            needs_full_upload: false,
            total_uploaded_bytes: 0,
        }
    }
}

/// Incremental glyph shelf packing, UV lookup, and GPU sub-rectangle upload for `IncrementalGpuGlyphAtlas`.
impl IncrementalGpuGlyphAtlas {
    /// Looks up the cached GPU UV placement for `key` if already packed.
    ///
    /// # Arguments
    ///
    /// - `GlyphKey` - Rasterized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `Option<GpuGlyphPlacement>` - Placement coordinates and normalized UV rect when present.
    #[must_use]
    pub fn placement(&self, key: GlyphKey) -> Option<GpuGlyphPlacement> {
        self.get_placements().get(&key).copied()
    }

    /// Packs a single rasterized glyph into the persistent R8 shelf and queues its dirty sub-rect for GPU upload.
    ///
    /// # Arguments
    ///
    /// - `GlyphKey` - Unique glyph cache key.
    /// - `&RasterizedGlyph` - Rasterized alpha coverage bitmap.
    ///
    /// # Returns
    ///
    /// - `GpuGlyphPlacement` - Resolved atlas placement and normalized UV rectangle.
    pub fn insert_or_get(&mut self, key: GlyphKey, glyph: &RasterizedGlyph) -> GpuGlyphPlacement {
        if let Some(existing) = self.get_placements().get(&key).copied() {
            return existing;
        }
        let glyph_w: u32 = glyph.get_width();
        let glyph_h: u32 = glyph.get_height();
        if glyph_w == 0 || glyph_h == 0 {
            let empty: GpuGlyphPlacement = GpuGlyphPlacement::new(0, 0, 0, 0, [0, 0, 0, 0]);
            let _: Option<GpuGlyphPlacement> = self.get_mut_placements().insert(key, empty);
            return empty;
        }
        if self
            .get_cursor_x()
            .saturating_add(glyph_w)
            .saturating_add(GPU_GLYPH_ATLAS_PAD_PX)
            > self.get_width()
        {
            self.set_cursor_x(GPU_GLYPH_ATLAS_PAD_PX);
            let next_y: u32 = self
                .get_cursor_y()
                .saturating_add(self.get_shelf_height())
                .saturating_add(GPU_GLYPH_ATLAS_PAD_PX);
            self.set_cursor_y(next_y);
            self.set_shelf_height(0);
        }
        if self
            .get_cursor_y()
            .saturating_add(glyph_h)
            .saturating_add(GPU_GLYPH_ATLAS_PAD_PX)
            > self.get_height()
        {
            let next_h: u32 = (self.get_height().saturating_mul(2)).min(GPU_GLYPH_ATLAS_MAX_DIM);
            if next_h > self.get_height() {
                self.grow_height(next_h);
            } else {
                self.reset_shelves();
            }
        }
        let dst_x: u32 = self.get_cursor_x();
        let dst_y: u32 = self.get_cursor_y();
        let atlas_w: u32 = self.get_width();
        let atlas_h: u32 = self.get_height();
        let coverage: &[u8] = glyph.get_coverage().as_slice();
        let pixel_count: usize = (glyph_w as usize).saturating_mul(glyph_h as usize);
        let is_color: bool = pixel_count > 0 && coverage.len() >= pixel_count.saturating_mul(4);
        {
            let pixels: &mut Vec<u8> = self.get_mut_pixels();
            for row_idx in 0..glyph_h {
                let dst_row: usize = ((dst_y + row_idx) as usize).saturating_mul(atlas_w as usize);
                for col_idx in 0..glyph_w {
                    let cov: u8 = if is_color {
                        let src_idx: usize =
                            ((row_idx as usize) * (glyph_w as usize) + (col_idx as usize)) * 4 + 3;
                        coverage.get(src_idx).copied().unwrap_or(0)
                    } else {
                        let src_idx: usize =
                            (row_idx as usize) * (glyph_w as usize) + (col_idx as usize);
                        coverage.get(src_idx).copied().unwrap_or(0)
                    };
                    let dst_idx: usize = dst_row + ((dst_x + col_idx) as usize);
                    if let Some(slot) = pixels.get_mut(dst_idx) {
                        *slot = cov;
                    }
                }
            }
        }
        let uv_rect: [u16; 4] =
            encode_glyph_atlas_uv(dst_x, dst_y, glyph_w, glyph_h, atlas_w, atlas_h);
        let placement: GpuGlyphPlacement =
            GpuGlyphPlacement::new(dst_x, dst_y, glyph_w, glyph_h, uv_rect);
        let _: Option<GpuGlyphPlacement> = self.get_mut_placements().insert(key, placement);
        self.set_cursor_x(
            dst_x
                .saturating_add(glyph_w)
                .saturating_add(GPU_GLYPH_ATLAS_PAD_PX),
        );
        self.set_shelf_height(self.get_shelf_height().max(glyph_h));
        self.get_mut_pending_dirty_rects()
            .push(PixelDirtyRect::new(dst_x, dst_y, glyph_w, glyph_h));
        placement
    }

    /// Synchronizes all newly rasterized entries from `atlas` into this persistent incremental GPU atlas.
    ///
    /// # Arguments
    ///
    /// - `&GlyphAtlas` - Source CPU glyph cache.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of newly packed glyphs added during this sync.
    pub fn sync_from_glyph_atlas(&mut self, atlas: &GlyphAtlas) -> usize {
        let rev: u64 = atlas.get_revision();
        let entry_count: usize = atlas.len();
        if rev == self.get_synced_revision() && entry_count == self.get_synced_entry_count() {
            return 0;
        }
        if entry_count < self.get_synced_entry_count() {
            self.reset_shelves();
        }
        let mut added: usize = 0;
        for (key, glyph) in atlas.get_entries().iter() {
            if !self.get_placements().contains_key(key) {
                let _: GpuGlyphPlacement = self.insert_or_get(*key, glyph);
                added += 1;
            }
        }
        self.set_synced_revision(rev);
        self.set_synced_entry_count(entry_count);
        added
    }

    /// Drains all queued dirty glyph sub-rectangles pending GPU texture upload.
    ///
    /// # Returns
    ///
    /// - `Vec<PixelDirtyRect>` - Dirty sub-rectangles accumulated since the last flush.
    pub fn take_dirty_rects(&mut self) -> Vec<PixelDirtyRect> {
        if self.get_needs_full_upload() {
            self.set_needs_full_upload(false);
            self.get_mut_pending_dirty_rects().clear();
            return vec![PixelDirtyRect::new(
                0,
                0,
                self.get_width(),
                self.get_height(),
            )];
        }
        take(self.get_mut_pending_dirty_rects())
    }

    /// Uploads all pending dirty R8 sub-rectangles into `driver`'s resident GPU glyph texture slot 0.
    ///
    /// # Arguments
    ///
    /// - `&mut NativeGpuDriver` - Target hardware GPU driver.
    ///
    /// # Returns
    ///
    /// - `usize` - Total R8 texel bytes uploaded to the GPU texture during this flush.
    pub fn flush_to_driver(&mut self, driver: &mut NativeGpuDriver) -> usize {
        let dirty_rects: Vec<PixelDirtyRect> = self.take_dirty_rects();
        if dirty_rects.is_empty() {
            return 0;
        }
        let atlas_w: u32 = self.get_width();
        let atlas_h: u32 = self.get_height();
        let row_stride: usize = atlas_w as usize;
        let mut uploaded_bytes: usize = 0;
        let pixels_slice: &[u8] = self.get_pixels().as_slice();
        for rect in dirty_rects.iter() {
            let Some(clamped) = rect.clamp_to(atlas_w, atlas_h) else {
                continue;
            };
            let start_offset: usize = (clamped.get_y() as usize)
                .saturating_mul(row_stride)
                .saturating_add(clamped.get_x() as usize);
            if start_offset >= pixels_slice.len() {
                continue;
            }
            let _: bool = driver.upload_texture_dirty_rect(
                GpuAtlasPixelFormat::R8Unorm,
                0,
                (atlas_w, atlas_h),
                (
                    clamped.get_x(),
                    clamped.get_y(),
                    clamped.get_width(),
                    clamped.get_height(),
                ),
                &pixels_slice[start_offset..],
                row_stride,
            );
            uploaded_bytes = uploaded_bytes.saturating_add(clamped.area_pixels());
        }
        self.set_total_uploaded_bytes(
            self.get_total_uploaded_bytes()
                .saturating_add(uploaded_bytes as u64),
        );
        uploaded_bytes
    }

    /// Grows backing atlas height while preserving existing pixel rows and re-normalizing cached UVs.
    ///
    /// # Arguments
    ///
    /// - `u32` - New atlas height in texels.
    fn grow_height(&mut self, next_height: u32) {
        let atlas_w: u32 = self.get_width();
        let next_len: usize = (atlas_w as usize).saturating_mul(next_height as usize);
        self.get_mut_pixels().resize(next_len, 0);
        self.set_height(next_height);
        self.set_needs_full_upload(true);
        for placement in self.get_mut_placements().values_mut() {
            let uv: [u16; 4] = encode_glyph_atlas_uv(
                placement.get_x(),
                placement.get_y(),
                placement.get_width(),
                placement.get_height(),
                atlas_w,
                next_height,
            );
            placement.set_uv_rect(uv);
        }
    }

    /// Clears all shelf placements and pixels, marking the atlas for a clean full upload.
    fn reset_shelves(&mut self) {
        self.get_mut_placements().clear();
        self.get_mut_pixels().fill(0);
        self.set_cursor_x(GPU_GLYPH_ATLAS_PAD_PX);
        self.set_cursor_y(GPU_GLYPH_ATLAS_PAD_PX);
        self.set_shelf_height(0);
        self.get_mut_pending_dirty_rects().clear();
        self.set_needs_full_upload(true);
    }
}

/// Default `RenderGraph` configured for `max_frames_in_flight = 2` pipelined CPU/GPU overlap.
impl Default for RenderGraph {
    /// Creates a `RenderGraph` with `2` frames in flight and empty dirty-span and glyph atlas caches.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized render-graph scheduler.
    fn default() -> Self {
        Self {
            max_frames_in_flight: RENDER_GRAPH_DEFAULT_MAX_IN_FLIGHT,
            dirty_coalescer: DirtySpanCoalescer::default(),
            gpu_glyph_atlas: IncrementalGpuGlyphAtlas::default(),
            last_plan: RenderGraphFramePlan::default(),
            last_receipt: RenderGraphExecutionReceipt::default(),
            executed_frames: 0,
        }
    }
}

/// Construction helpers for `RenderGraphFrameTarget`.
impl RenderGraphFrameTarget {
    /// Creates a frame target descriptor without an external offscreen texture.
    ///
    /// # Arguments
    ///
    /// - `u32` - Physical surface width in pixels.
    /// - `u32` - Physical surface height in pixels.
    /// - `Color` - Surface clear color.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured frame target descriptor.
    #[must_use]
    pub fn new(width: u32, height: u32, clear_color: Color) -> Self {
        Self {
            width,
            height,
            clear_color,
            external_texture_handle: 0,
        }
    }

    /// Attaches an external GPU texture handle for Pass 2 compositing.
    ///
    /// # Arguments
    ///
    /// - `usize` - External GPU texture handle (`0` disables Pass 2).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated frame target descriptor.
    #[must_use]
    pub fn with_external_texture(mut self, external_texture_handle: usize) -> Self {
        self.set_external_texture_handle(external_texture_handle);
        self
    }
}

/// Pass planning, coalesced dirty upload, Dual-Kawase blur orchestration, and submission for `RenderGraph`.
impl RenderGraph {
    /// Builds an explicit pass execution plan for the current frame.
    ///
    /// # Arguments
    ///
    /// - `RenderGraphFrameTarget` - Target surface dimensions and optional external texture handle.
    /// - `RenderGraphPlanCounts` - Active pass counts for Pass 0, Pass 1, and Pass 3.
    ///
    /// # Returns
    ///
    /// - `RenderGraphFramePlan` - Ordered render-graph pass schedule.
    #[must_use]
    pub fn plan_frame(
        &self,
        target: RenderGraphFrameTarget,
        counts: RenderGraphPlanCounts,
    ) -> RenderGraphFramePlan {
        let mut passes: Vec<RenderGraphPassKind> = Vec::with_capacity(5);
        if counts.get_has_compute_layout() {
            passes.push(RenderGraphPassKind::ComputeLayout);
        }
        if counts.get_dirty_span_count() > 0 || counts.get_atlas_dirty_rect_count() > 0 {
            passes.push(RenderGraphPassKind::BlitAndAtlasUpload);
        }
        if target.get_external_texture_handle() != 0 {
            passes.push(RenderGraphPassKind::OffscreenExternalTarget);
        }
        if counts.get_blur_pass_count() > 0 {
            passes.push(RenderGraphPassKind::DualKawaseBackdropBlur);
        }
        passes.push(RenderGraphPassKind::UberUiDirectAndIndirect);
        RenderGraphFramePlan {
            passes,
            width: target.get_width(),
            height: target.get_height(),
            dirty_span_count: counts.get_dirty_span_count(),
            atlas_dirty_rect_count: counts.get_atlas_dirty_rect_count(),
            blur_pass_count: counts
                .get_blur_pass_count()
                .min(RENDER_GRAPH_MAX_BLUR_PASSES),
            external_texture_handle: target.get_external_texture_handle(),
        }
    }

    /// Executes Passes 0..4 against `driver`, updating real GPU timing, dirty-span savings, and completion fences.
    ///
    /// # Arguments
    ///
    /// - `&mut NativeGpuDriver` - Target hardware GPU driver.
    /// - `RenderGraphFrameTarget` - Surface dimensions, clear color, and optional external texture handle.
    /// - `&[GpuBatch]` - Coalesced 64-byte primitive batches for Pass 4.
    /// - `&[GpuBackdropBlurPass]` - Dual-Kawase backdrop blur regions for Pass 3.
    /// - `Option<(&mut GpuComputeLayoutEngine, &GpuComputeSceneInput)>` - Optional Pass 0 GPU compute layout workload.
    ///
    /// # Returns
    ///
    /// - `Result<RenderGraphExecutionReceipt, PlatformError>` - Detailed pass execution and timing receipt.
    pub fn execute_frame(
        &mut self,
        driver: &mut NativeGpuDriver,
        target: RenderGraphFrameTarget,
        batches: &[GpuBatch],
        blur_passes: &[GpuBackdropBlurPass],
        compute_work: Option<(&mut GpuComputeLayoutEngine, &GpuComputeSceneInput)>,
    ) -> Result<RenderGraphExecutionReceipt, PlatformError> {
        let width: u32 = target.get_width();
        let height: u32 = target.get_height();
        let clear_color: Color = target.get_clear_color();
        let external_texture_handle: usize = target.get_external_texture_handle();
        let mut flat_prims: Vec<GpuPrimitiveInstance> = Vec::new();
        for batch in batches.iter() {
            flat_prims.extend_from_slice(batch.get_primitives().as_slice());
        }
        let dirty_spans_count: usize = self
            .get_mut_dirty_coalescer()
            .diff_and_coalesce(flat_prims.as_slice())
            .len();
        let dirty_upload_bytes: usize = self.get_dirty_coalescer().get_last_dirty_bytes();
        let full_upload_bytes: usize = self.get_dirty_coalescer().get_last_full_bytes();
        let pending_atlas_rects: usize = self.get_gpu_glyph_atlas().get_pending_dirty_rects().len()
            + usize::from(self.get_gpu_glyph_atlas().get_needs_full_upload());
        let plan_counts: RenderGraphPlanCounts = RenderGraphPlanCounts::new(
            compute_work.is_some(),
            dirty_spans_count,
            pending_atlas_rects,
            blur_passes.len(),
        );
        let plan: RenderGraphFramePlan = self.plan_frame(target, plan_counts);
        let observed_completed: u64 = completed_gpu_fence();
        let mut gpu_compute_ns: u64 = last_gpu_compute_ns();
        let mut draw_calls: usize = 0;
        if let Some((compute_engine, compute_scene)) = compute_work {
            let comp_res: GpuComputeDispatchResult = compute_engine.dispatch(compute_scene, false);
            gpu_compute_ns = comp_res.get_gpu_compute_ns();
            draw_calls = draw_calls.saturating_add(comp_res.get_draw_calls());
        }
        let atlas_upload_bytes: usize = self.get_mut_gpu_glyph_atlas().flush_to_driver(driver);
        if external_texture_handle != 0 {
            driver.set_external_texture(external_texture_handle);
        }
        let blur_executed: usize =
            if !blur_passes.is_empty() && driver.supports_backdrop_blur_pass() {
                driver.execute_dual_kawase_blur_passes(width, height, blur_passes)
            } else {
                0
            };
        let ui_draws: usize = driver.submit_batches(width, height, clear_color, batches)?;
        draw_calls = draw_calls
            .saturating_add(ui_draws)
            .saturating_add(blur_executed.saturating_mul(2));
        let submitted_fence_id: u64 = submitted_gpu_fence().max(driver.get_submitted_frames());
        let gpu_render_ns: u64 = driver.get_last_gpu_exec_ns().max(last_gpu_render_ns());
        let receipt: RenderGraphExecutionReceipt = RenderGraphExecutionReceipt {
            executed_passes: plan.get_passes().clone(),
            submitted_fence_id,
            observed_completed_fence_id: observed_completed,
            dirty_upload_bytes,
            full_upload_bytes,
            atlas_upload_bytes,
            blur_passes_executed: blur_executed,
            draw_calls,
            gpu_compute_ns,
            gpu_render_ns,
        };
        self.set_last_plan(plan);
        self.set_last_receipt(receipt.clone());
        self.set_executed_frames(self.get_executed_frames().wrapping_add(1));
        Ok(receipt)
    }
}
