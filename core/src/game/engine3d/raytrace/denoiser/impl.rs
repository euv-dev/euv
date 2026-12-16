use super::*;

#[cfg(not(target_arch = "wasm32"))]
// SAFETY: `EngineWorkerPool::parallel_for_chunks` assigns disjoint row ranges `y0..y1` to each worker.
unsafe impl Sync for VarianceRowMutView {}

#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`VarianceRowMutView`].
impl VarianceRowMutView {
    /// Returns the base mutable variance pointer while capturing the `Sync` wrapper by reference.
    ///
    /// # Returns
    ///
    /// - `*mut f32` - Base pointer to the pre-allocated variance buffer.
    #[must_use]
    pub(crate) fn ptr(&self) -> *mut f32 {
        let Self { var_ptr } = *self;
        var_ptr
    }
}

#[cfg(not(target_arch = "wasm32"))]
// SAFETY: `EngineWorkerPool::parallel_for_chunks` assigns disjoint row ranges `y0..y1` to each worker.
unsafe impl Sync for SvgfRowMutView {}

#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`SvgfRowMutView`].
impl SvgfRowMutView {
    /// Returns the base mutable `(color, variance)` pointers while capturing the `Sync` wrapper by reference.
    ///
    /// # Returns
    ///
    /// - `(*mut Vec3, *mut f32)` - Base pointers to destination color and variance buffers.
    #[must_use]
    pub(crate) fn ptrs(&self) -> (*mut Vec3, *mut f32) {
        let Self { color_ptr, var_ptr } = *self;
        (color_ptr, var_ptr)
    }
}

/// Persistent G-buffer allocation, clearing, and per-pixel update helpers for `RtGBuffer`.
impl RtGBuffer {
    /// Allocates a new `RtGBuffer` sized for `width x height` pixels.
    ///
    /// # Arguments
    ///
    /// - `u32` - Viewport width in pixels.
    /// - `u32` - Viewport height in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated G-buffer.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let len: usize = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            albedo: vec![Vec3::zero(); len],
            normal: vec![Vec3::zero(); len],
            depth: vec![RT_SKY_DEPTH; len],
            hit_mask: vec![0; len],
        }
    }

    /// Resizes the G-buffer in place and clears all channels to default miss values.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable G-buffer reference.
    /// - `u32` - New viewport width in pixels.
    /// - `u32` - New viewport height in pixels.
    pub fn resize(&mut self, width: u32, height: u32) {
        let len: usize = (width as usize).saturating_mul(height as usize);
        self.set_width(width);
        self.set_height(height);
        self.get_mut_albedo().resize(len, Vec3::zero());
        self.get_mut_normal().resize(len, Vec3::zero());
        self.get_mut_depth().resize(len, RT_SKY_DEPTH);
        self.get_mut_hit_mask().resize(len, 0);
        self.clear();
    }

    /// Resets all G-buffer channels in place with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable G-buffer reference.
    pub fn clear(&mut self) {
        self.get_mut_albedo().fill(Vec3::zero());
        self.get_mut_normal().fill(Vec3::zero());
        self.get_mut_depth().fill(RT_SKY_DEPTH);
        self.get_mut_hit_mask().fill(0);
    }

    /// Writes primary G-buffer attributes for a single pixel index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable G-buffer reference.
    /// - `usize` - Linear pixel index (`py * width + px`).
    /// - `Vec3` - Primary surface albedo.
    /// - `Vec3` - Primary world-space shading normal.
    /// - `f32` - Primary linear hit distance.
    /// - `bool` - Whether the primary ray hit geometry.
    pub fn set_pixel(
        &mut self,
        pixel_index: usize,
        albedo: Vec3,
        normal: Vec3,
        depth: f32,
        hit: bool,
    ) {
        if pixel_index >= self.get_depth().len() {
            return;
        }
        self.get_mut_albedo()[pixel_index] = albedo;
        self.get_mut_normal()[pixel_index] = normal;
        self.get_mut_depth()[pixel_index] = depth;
        self.get_mut_hit_mask()[pixel_index] = if hit { 1 } else { 0 };
    }
}

/// Progressive temporal accumulation, variance tracking, and motion reset for `TemporalAccumulator`.
impl TemporalAccumulator {
    /// Creates a pre-allocated `TemporalAccumulator` for `width x height` pixels.
    ///
    /// # Arguments
    ///
    /// - `u32` - Viewport width in pixels.
    /// - `u32` - Viewport height in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated temporal accumulator.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let len: usize = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            radiance: vec![Vec3::zero(); len],
            moment_1: vec![0.0; len],
            moment_2: vec![0.0; len],
            sample_counts: vec![0; len],
            camera_fingerprint: 0,
            scene_revision: 0,
            max_history_samples: 0,
            reset_count: 0,
        }
    }

    /// Resizes all accumulation buffers and resets accumulated samples to zero.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable accumulator reference.
    /// - `u32` - New viewport width in pixels.
    /// - `u32` - New viewport height in pixels.
    pub fn resize(&mut self, width: u32, height: u32) {
        let len: usize = (width as usize).saturating_mul(height as usize);
        self.set_width(width);
        self.set_height(height);
        self.get_mut_radiance().resize(len, Vec3::zero());
        self.get_mut_moment_1().resize(len, 0.0);
        self.get_mut_moment_2().resize(len, 0.0);
        self.get_mut_sample_counts().resize(len, 0);
        self.reset_accumulation();
    }

    /// Clears all accumulated radiance, luminance moments, and sample counts in place with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable accumulator reference.
    pub fn reset_accumulation(&mut self) {
        self.get_mut_radiance().fill(Vec3::zero());
        self.get_mut_moment_1().fill(0.0);
        self.get_mut_moment_2().fill(0.0);
        self.get_mut_sample_counts().fill(0);
        let next_resets: u64 = self.get_reset_count().saturating_add(1);
        self.set_reset_count(next_resets);
    }

    /// Synchronizes camera and scene fingerprints, automatically resetting accumulation whenever either changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable accumulator reference.
    /// - `u64` - Current `RtCamera::motion_fingerprint()`.
    /// - `u64` - Current `RaytraceScene::get_revision()`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when motion or scene mutation triggered an accumulation reset.
    pub fn sync_motion(&mut self, camera_fingerprint: u64, scene_revision: u64) -> bool {
        if self.get_camera_fingerprint() == camera_fingerprint
            && self.get_scene_revision() == scene_revision
        {
            return false;
        }
        self.set_camera_fingerprint(camera_fingerprint);
        self.set_scene_revision(scene_revision);
        self.reset_accumulation();
        true
    }

    /// Incorporates a new HDR radiance sample at `pixel_index`, updating running mean radiance and luminance moments (`M1`, `M2`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable accumulator reference.
    /// - `usize` - Linear pixel index.
    /// - `Vec3` - Sanitized linear HDR RGB sample radiance.
    pub fn accumulate_pixel(&mut self, pixel_index: usize, sample_radiance: Vec3) {
        if pixel_index >= self.get_sample_counts().len() {
            return;
        }
        let max_hist: u32 = self.get_max_history_samples();
        let prev_n: u32 = self.get_sample_counts()[pixel_index];
        let next_n: u32 = if max_hist > 0 {
            prev_n.saturating_add(1).min(max_hist)
        } else {
            prev_n.saturating_add(1)
        };
        let alpha: f32 = 1.0 / (next_n.max(1) as f32);
        let luma: f32 = rgb_luminance(sample_radiance);
        let Self {
            radiance,
            moment_1,
            moment_2,
            sample_counts,
            ..
        } = self;
        if prev_n == 0 {
            radiance[pixel_index] = sample_radiance;
            moment_1[pixel_index] = luma;
            moment_2[pixel_index] = luma * luma;
        } else {
            radiance[pixel_index] = radiance[pixel_index].lerp(sample_radiance, alpha);
            moment_1[pixel_index] += alpha * (luma - moment_1[pixel_index]);
            moment_2[pixel_index] += alpha * (luma * luma - moment_2[pixel_index]);
        }
        sample_counts[pixel_index] = next_n;
    }

    /// Returns the tracked temporal luminance variance `max(0, M2 - M1^2)` for `pixel_index`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accumulator reference.
    /// - `usize` - Linear pixel index.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative temporal variance estimate.
    #[must_use]
    pub fn pixel_variance(&self, pixel_index: usize) -> f32 {
        if pixel_index >= self.get_moment_1().len() {
            return 0.0;
        }
        let m1: f32 = self.get_moment_1()[pixel_index];
        let m2: f32 = self.get_moment_2()[pixel_index];
        (m2 - m1 * m1).max(0.0)
    }

    /// Writes per-pixel temporal (or 3x3 spatial fallback at `spp <= 1`) luminance variance into `out_variance` with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accumulator reference.
    /// - `&RtGBuffer` - Primary G-buffer used for edge-aware 1-spp spatial variance fallback.
    /// - `&mut [f32]` - Pre-allocated output variance slice (`len == width * height`).
    pub fn write_variance_into(&self, gbuffer: &RtGBuffer, out_variance: &mut [f32]) {
        let w: usize = self.get_width() as usize;
        let h: usize = self.get_height() as usize;
        let len: usize = w.saturating_mul(h);
        if out_variance.len() < len || len == 0 {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if h >= 16 && len >= 4096 {
            let view: VarianceRowMutView = VarianceRowMutView {
                var_ptr: out_variance.as_mut_ptr(),
            };
            global_engine_worker_pool().parallel_for_chunks(
                h,
                8,
                |y0: usize, y1: usize, _: usize| {
                    let offset: usize = y0 * w;
                    let slice_len: usize = (y1 - y0) * w;
                    // SAFETY: Workers receive strictly disjoint row spans `[y0..y1)` within `len`.
                    let row_out: &mut [f32] =
                        unsafe { from_raw_parts_mut(view.ptr().add(offset), slice_len) };
                    eval_variance_row_band(self, gbuffer, y0, y1, row_out);
                },
            );
            return;
        }
        eval_variance_row_band(self, gbuffer, 0, h, &mut out_variance[..len]);
    }

    /// Computes the average temporal variance across all accumulated pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accumulator reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Mean pixel luminance variance.
    #[must_use]
    pub fn average_variance(&self) -> f32 {
        let len: usize = self.get_moment_1().len();
        if len == 0 {
            return 0.0;
        }
        let mut sum: f32 = 0.0;
        for idx in 0..len {
            sum += self.pixel_variance(idx);
        }
        sum / (len as f32)
    }

    /// Computes the average accumulated sample count per pixel across the viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accumulator reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Mean samples per pixel (`spp`).
    #[must_use]
    pub fn average_samples_per_pixel(&self) -> f32 {
        let counts: &[u32] = self.get_sample_counts().as_slice();
        if counts.is_empty() {
            return 0.0;
        }
        let mut sum: u64 = 0;
        for &c in counts {
            sum = sum.saturating_add(c as u64);
        }
        (sum as f32) / (counts.len() as f32)
    }
}

/// Default SVGF edge-stopping configuration constructor for `SvgfConfig`.
impl Default for SvgfConfig {
    /// Creates a balanced 4-iteration À-Trous SVGF configuration preserving crisp normals and depth edges.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `SvgfConfig`.
    fn default() -> Self {
        Self {
            iterations: SVGF_DEFAULT_ITERATIONS,
            phi_normal: SVGF_DEFAULT_PHI_NORMAL,
            phi_depth: SVGF_DEFAULT_PHI_DEPTH,
            phi_luma: SVGF_DEFAULT_PHI_LUMA,
            variance_floor: 1.0e-4,
            demodulate_albedo: false,
        }
    }
}

/// Zero-allocation multi-pass À-Trous wavelet spatial denoising for `SvgfDenoiser`.
impl SvgfDenoiser {
    /// Creates a pre-allocated `SvgfDenoiser` for `width x height` pixels with the specified `config`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Viewport width in pixels.
    /// - `u32` - Viewport height in pixels.
    /// - `SvgfConfig` - Edge-stopping and iteration parameters.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated denoiser ready for zero-alloc `denoise()` calls.
    #[must_use]
    pub fn new(width: u32, height: u32, config: SvgfConfig) -> Self {
        let len: usize = (width as usize).saturating_mul(height as usize);
        Self {
            config,
            width,
            height,
            ping_color: vec![Vec3::zero(); len],
            pong_color: vec![Vec3::zero(); len],
            ping_variance: vec![0.0; len],
            pong_variance: vec![0.0; len],
            ping_luma: vec![0.0; len],
            depth_grad: vec![0.015; len],
        }
    }

    /// Resizes internal ping-pong scratch buffers to match `width x height`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable denoiser reference.
    /// - `u32` - New viewport width.
    /// - `u32` - New viewport height.
    pub fn resize(&mut self, width: u32, height: u32) {
        let len: usize = (width as usize).saturating_mul(height as usize);
        let Self {
            width: w_ref,
            height: h_ref,
            ping_color,
            pong_color,
            ping_variance,
            pong_variance,
            ping_luma,
            depth_grad,
            ..
        } = self;
        *w_ref = width;
        *h_ref = height;
        ping_color.resize(len, Vec3::zero());
        pong_color.resize(len, Vec3::zero());
        ping_variance.resize(len, 0.0);
        pong_variance.resize(len, 0.0);
        ping_luma.resize(len, 0.0);
        depth_grad.resize(len, 0.015);
    }

    /// Executes multi-pass edge-stopping À-Trous wavelet spatial filtering with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable denoiser owning pre-allocated ping-pong buffers.
    /// - `&[Vec3]` - Input noisy or temporally accumulated HDR radiance buffer.
    /// - `&[f32]` - Per-pixel luminance variance buffer guiding `phi_luma`.
    /// - `&RtGBuffer` - Primary G-buffer supplying world normals, linear depth, albedo, and hit mask.
    /// - `&mut [Vec3]` - Destination denoised HDR radiance slice (`len == width * height`).
    pub fn denoise(
        &mut self,
        input_radiance: &[Vec3],
        input_variance: &[f32],
        gbuffer: &RtGBuffer,
        output: &mut [Vec3],
    ) {
        let w: usize = self.get_width() as usize;
        let h: usize = self.get_height() as usize;
        let len: usize = w.saturating_mul(h);
        if len == 0
            || input_radiance.len() < len
            || input_variance.len() < len
            || output.len() < len
            || gbuffer.get_normal().len() < len
            || gbuffer.get_depth().len() < len
            || gbuffer.get_hit_mask().len() < len
        {
            return;
        }
        let cfg: SvgfConfig = self.get_config();
        let iterations: u32 = cfg.get_iterations().clamp(1, SVGF_MAX_ITERATIONS);
        let demod: bool = cfg.get_demodulate_albedo();
        let albedos: &[Vec3] = gbuffer.get_albedo().as_slice();
        let hit_mask: &[u8] = gbuffer.get_hit_mask().as_slice();
        let Self {
            ping_color,
            pong_color,
            ping_variance,
            pong_variance,
            ping_luma,
            depth_grad,
            ..
        } = self;
        let depths: &[f32] = gbuffer.get_depth().as_slice();
        for pixel_idx in 0..len {
            let raw_color: Vec3 = input_radiance[pixel_idx];
            let demod_color: Vec3 = if demod && hit_mask[pixel_idx] != 0 {
                let alb: Vec3 = albedos[pixel_idx];
                Vec3::new(
                    raw_color.get_x() / alb.get_x().max(SVGF_ALBEDO_DEMOD_FLOOR),
                    raw_color.get_y() / alb.get_y().max(SVGF_ALBEDO_DEMOD_FLOOR),
                    raw_color.get_z() / alb.get_z().max(SVGF_ALBEDO_DEMOD_FLOOR),
                )
            } else {
                raw_color
            };
            ping_color[pixel_idx] = demod_color;
            ping_variance[pixel_idx] = input_variance[pixel_idx].max(0.0);
            ping_luma[pixel_idx] = rgb_luminance(demod_color);
        }
        for row_idx in 0..h {
            let row_base: usize = row_idx * w;
            for col_idx in 0..w {
                let pixel_idx: usize = row_base + col_idx;
                depth_grad[pixel_idx] = if hit_mask[pixel_idx] != 0 {
                    estimate_depth_gradient(depths, hit_mask, [w, h], [col_idx, row_idx])
                } else {
                    0.015
                };
            }
        }
        for pass in 0..iterations {
            let step: isize = 1_isize << pass;
            if pass > 0 {
                for pixel_idx in 0..len {
                    ping_luma[pixel_idx] = rgb_luminance(ping_color[pixel_idx]);
                }
            }
            let src_color: &[Vec3] = ping_color.as_slice();
            let src_var: &[f32] = ping_variance.as_slice();
            let src_luma: &[f32] = ping_luma.as_slice();
            let grad_slice: &[f32] = depth_grad.as_slice();
            #[cfg(not(target_arch = "wasm32"))]
            if h >= 16 && len >= 4096 {
                let row_view: SvgfRowMutView = SvgfRowMutView {
                    color_ptr: pong_color.as_mut_ptr(),
                    var_ptr: pong_variance.as_mut_ptr(),
                };
                global_engine_worker_pool().parallel_for_chunks(
                    h,
                    8,
                    |row_start: usize, row_end: usize, _: usize| {
                        let offset: usize = row_start * w;
                        let slice_len: usize = (row_end - row_start) * w;
                        let (color_ptr, var_ptr): (*mut Vec3, *mut f32) = row_view.ptrs();
                        // SAFETY: Workers receive strictly disjoint row spans `[row_start..row_end)` within `len`.
                        let (dst_color, dst_var): (&mut [Vec3], &mut [f32]) = unsafe {
                            (
                                from_raw_parts_mut(color_ptr.add(offset), slice_len),
                                from_raw_parts_mut(var_ptr.add(offset), slice_len),
                            )
                        };
                        eval_atrous_row_band(
                            cfg,
                            gbuffer,
                            (src_color, src_var, src_luma, grad_slice),
                            step,
                            (row_start, row_end),
                            (dst_color, dst_var),
                        );
                    },
                );
            } else {
                eval_atrous_row_band(
                    cfg,
                    gbuffer,
                    (src_color, src_var, src_luma, grad_slice),
                    step,
                    (0, h),
                    (&mut pong_color[..len], &mut pong_variance[..len]),
                );
            }
            #[cfg(target_arch = "wasm32")]
            {
                eval_atrous_row_band(
                    cfg,
                    gbuffer,
                    (src_color, src_var, src_luma, grad_slice),
                    step,
                    (0, h),
                    (&mut pong_color[..len], &mut pong_variance[..len]),
                );
            }
            swap(ping_color, pong_color);
            swap(ping_variance, pong_variance);
        }
        for idx in 0..len {
            let filtered: Vec3 = ping_color[idx];
            if demod && hit_mask[idx] != 0 {
                let alb: Vec3 = albedos[idx];
                output[idx] = Vec3::new(
                    (filtered.get_x() * alb.get_x().max(SVGF_ALBEDO_DEMOD_FLOOR)).max(0.0),
                    (filtered.get_y() * alb.get_y().max(SVGF_ALBEDO_DEMOD_FLOOR)).max(0.0),
                    (filtered.get_z() * alb.get_z().max(SVGF_ALBEDO_DEMOD_FLOOR)).max(0.0),
                );
            } else {
                output[idx] = Vec3::new(
                    filtered.get_x().max(0.0),
                    filtered.get_y().max(0.0),
                    filtered.get_z().max(0.0),
                );
            }
        }
    }
}

/// Extended static associated API wrappers on `SvgfDenoiser`.
impl SvgfDenoiser {
    /// Computes the combined SVGF edge-stopping weight across normal, linear depth, and luminance variance.
    ///
    /// # Arguments
    ///
    /// - `[Vec3; 2]` - Pair of unit world-space normals `[normal_p, normal_q]`.
    /// - `[f32; 2]` - Pair of linear depths `[depth_p, depth_q]`.
    /// - `[f32; 2]` - Pair of pixel luminances `[luma_p, luma_q]`.
    /// - `f32` - Effective depth tolerance scale for the current à-trous step.
    /// - `f32` - Filtered local standard deviation `sqrt(variance)` at pixel `p`.
    /// - `SvgfConfig` - Edge-stopping tuning parameters.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative edge-stopping weight in `[0.0, 1.0]`.
    #[must_use]
    pub fn edge_stopping_weight(
        normals: [Vec3; 2],
        depths: [f32; 2],
        luminances: [f32; 2],
        depth_scale: f32,
        luma_sigma: f32,
        config: SvgfConfig,
    ) -> f32 {
        svgf_edge_stopping_weight(normals, depths, luminances, depth_scale, luma_sigma, config)
    }

    /// Computes the scalar population luminance variance across an HDR RGB image buffer.
    ///
    /// # Arguments
    ///
    /// - `&[Vec3]` - Linear HDR RGB pixel slice.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative luminance variance across all pixels.
    #[must_use]
    pub fn compute_image_luminance_variance(pixels: &[Vec3]) -> f32 {
        compute_image_luminance_variance(pixels)
    }
}
