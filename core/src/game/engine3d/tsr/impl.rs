use super::*;

/// Default empty `TsrUpscaler` with identity previous view-projection matrix.
impl Default for TsrUpscaler {
    /// Creates an empty `TsrUpscaler` ready to accumulate temporal history on the first frame.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized TSR upscaler.
    fn default() -> Self {
        Self {
            history_width: 0,
            history_height: 0,
            has_history: false,
            prev_view_projection: Mat4::identity(),
            accumulated_frames: 0,
            history_rgba: Vec::new(),
            history_inv_w: Vec::new(),
            next_inv_w: Vec::new(),
        }
    }
}

/// Color-space helpers and analytical motion-vector temporal reconstruction for `TsrUpscaler`.
impl TsrUpscaler {
    /// Invalidates accumulated temporal history cleanly on camera cuts, teleports, or resolution changes.
    pub fn invalidate_history(&mut self) {
        self.set_has_history(false);
        self.set_accumulated_frames(0);
    }

    /// Converts linear-like normalized RGB `[0.0, 255.0]` into YCoCg opponent color space for tight variance clipping.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Input `[r, g, b]` channel triple.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Opponent `[y, co, cg]` triple.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn rgb_to_ycocg(rgb: [f32; 3]) -> [f32; 3] {
        let luma_y: f32 = 0.25 * rgb[0] + 0.50 * rgb[1] + 0.25 * rgb[2];
        let chroma_co: f32 = 0.50 * rgb[0] - 0.50 * rgb[2];
        let chroma_cg: f32 = -0.25 * rgb[0] + 0.50 * rgb[1] - 0.25 * rgb[2];
        [luma_y, chroma_co, chroma_cg]
    }

    /// Converts YCoCg opponent color space back into clamped `[0.0, 255.0]` RGB channels.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Opponent `[y, co, cg]` triple.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Clamped `[r, g, b]` channel triple.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn ycocg_to_rgb(ycocg: [f32; 3]) -> [f32; 3] {
        let tmp: f32 = ycocg[0] - ycocg[2];
        let red_ch: f32 = (tmp + ycocg[1]).clamp(0.0, 255.0);
        let green_ch: f32 = (ycocg[0] + ycocg[2]).clamp(0.0, 255.0);
        let blue_ch: f32 = (tmp - ycocg[1]).clamp(0.0, 255.0);
        [red_ch, green_ch, blue_ch]
    }

    /// Samples an RGBA8 image bilinearly at fractional pixel coordinates `(fx, fy)` returning `[r, g, b]` in `[0.0, 255.0]`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source RGBA8 pixel buffer.
    /// - `usize` - Image width in pixels.
    /// - `usize` - Image height in pixels.
    /// - `f32` - Fractional horizontal pixel center coordinate.
    /// - `f32` - Fractional vertical pixel center coordinate.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Bilinearly filtered `[r, g, b]`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn sample_rgba_bilinear(
        rgba: &[u8],
        width: usize,
        height: usize,
        fx: f32,
        fy: f32,
    ) -> [f32; 3] {
        let max_x: usize = width.saturating_sub(1);
        let max_y: usize = height.saturating_sub(1);
        let cx: f32 = fx.clamp(0.0, max_x as f32);
        let cy: f32 = fy.clamp(0.0, max_y as f32);
        let x0: usize = cx as usize;
        let y0: usize = cy as usize;
        let x1: usize = (x0 + 1).min(max_x);
        let y1: usize = (y0 + 1).min(max_y);
        let tx: f32 = cx - (x0 as f32);
        let ty: f32 = cy - (y0 as f32);
        let w00: f32 = (1.0 - tx) * (1.0 - ty);
        let w10: f32 = tx * (1.0 - ty);
        let w01: f32 = (1.0 - tx) * ty;
        let w11: f32 = tx * ty;
        let o00: usize = (y0 * width + x0) * 4;
        let o10: usize = (y0 * width + x1) * 4;
        let o01: usize = (y1 * width + x0) * 4;
        let o11: usize = (y1 * width + x1) * 4;
        let red_ch: f32 = (rgba[o00] as f32) * w00
            + (rgba[o10] as f32) * w10
            + (rgba[o01] as f32) * w01
            + (rgba[o11] as f32) * w11;
        let green_ch: f32 = (rgba[o00 + 1] as f32) * w00
            + (rgba[o10 + 1] as f32) * w10
            + (rgba[o01 + 1] as f32) * w01
            + (rgba[o11 + 1] as f32) * w11;
        let blue_ch: f32 = (rgba[o00 + 2] as f32) * w00
            + (rgba[o10 + 2] as f32) * w10
            + (rgba[o01 + 2] as f32) * w01
            + (rgba[o11 + 2] as f32) * w11;
        [red_ch, green_ch, blue_ch]
    }

    /// Reconstructs a full-resolution temporally super-resolved RGBA8 frame from a sub-native render and reverse-Z depth buffer.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Sub-native rendered RGBA8 frame (`src_width * src_height * 4`).
    /// - `&[f32]` - Sub-native reverse-Z `1/w` depth buffer (`src_width * src_height`).
    /// - `&TsrFrameParams` - Per-frame camera basis, projection, jitter, and sharpening configuration.
    /// - `&mut Vec<u8>` - Destination full-resolution RGBA8 output buffer populated in-place without redundant allocations.
    pub fn upscale_rgba(
        &mut self,
        src_rgba: &[u8],
        src_depth: &[f32],
        params: &TsrFrameParams,
        out_rgba: &mut Vec<u8>,
    ) {
        let src_w: usize = params.get_src_width().max(1);
        let src_h: usize = params.get_src_height().max(1);
        let dst_w: usize = params.get_dst_width().max(1);
        let dst_h: usize = params.get_dst_height().max(1);
        let src_pixels: usize = src_w * src_h;
        let dst_pixels: usize = dst_w * dst_h;
        let dst_bytes: usize = dst_pixels * 4;
        if src_rgba.len() < src_pixels * 4 || src_depth.len() < src_pixels {
            out_rgba.clear();
            return;
        }
        if self.get_history_width() != dst_w || self.get_history_height() != dst_h {
            self.set_history_width(dst_w);
            self.set_history_height(dst_h);
            self.set_has_history(false);
            self.set_accumulated_frames(0);
            let Self {
                history_rgba,
                history_inv_w,
                next_inv_w,
                ..
            } = self;
            history_rgba.resize(dst_bytes, 0);
            history_inv_w.resize(dst_pixels, 0.0);
            next_inv_w.resize(dst_pixels, 0.0);
        }
        out_rgba.clear();
        if out_rgba.capacity() < dst_bytes {
            out_rgba.reserve_exact(dst_bytes - out_rgba.capacity());
        }
        let has_hist: bool = self.get_has_history();
        let prev_vp: Mat4 = self.get_prev_view_projection();
        let inv_dst_w: f32 = 1.0 / (dst_w as f32);
        let inv_dst_h: f32 = 1.0 / (dst_h as f32);
        let scale_x: f32 = (src_w as f32) * inv_dst_w;
        let scale_y: f32 = (src_h as f32) * inv_dst_h;
        let (jit_x, jit_y): (f32, f32) = params.get_jitter_offset();
        let sharpness: f32 = params.get_sharpness().clamp(0.0, 0.5);
        let cam_pos: Vec3 = params.get_camera_position();
        let cam_fwd: Vec3 = params.get_camera_forward();
        let cam_right_s: Vec3 = params.get_camera_right_scaled();
        let cam_up_s: Vec3 = params.get_camera_up_scaled();
        let dst_w_f: f32 = dst_w as f32;
        let dst_h_f: f32 = dst_h as f32;
        let src_w_max: usize = src_w.saturating_sub(1);
        let src_h_max: usize = src_h.saturating_sub(1);
        let dst_w_max: usize = dst_w.saturating_sub(1);
        let dst_h_max: usize = dst_h.saturating_sub(1);
        {
            let Self {
                history_rgba,
                history_inv_w,
                next_inv_w,
                ..
            } = self;
            let hist_rgba_ref: &[u8] = history_rgba.as_slice();
            let hist_depth_ref: &[f32] = history_inv_w.as_slice();
            let out_base: usize = out_rgba.as_mut_ptr() as usize;
            let next_depth_base: usize = next_inv_w.as_mut_ptr() as usize;
            parallel_for_ranges(dst_h, TSR_PARALLEL_ROW_GRAIN, |y0: usize, y1: usize| {
                for dst_y in y0..y1 {
                    let row_out: usize = dst_y * dst_w;
                    let ndc_y: f32 = 1.0 - 2.0 * (((dst_y as f32) + 0.5) * inv_dst_h);
                    let row_ray_base: Vec3 = cam_fwd.add(cam_up_s.scale(ndc_y));
                    let sy_f: f32 = ((dst_y as f32) + 0.5) * scale_y - 0.5 - jit_y;
                    let iy: usize = (sy_f.round().max(0.0) as usize).min(src_h_max);
                    let iy_up: usize = iy.saturating_sub(1);
                    let iy_dn: usize = (iy + 1).min(src_h_max);
                    for dst_x in 0..dst_w {
                        let sx_f: f32 = ((dst_x as f32) + 0.5) * scale_x - 0.5 - jit_x;
                        let ix: usize = (sx_f.round().max(0.0) as usize).min(src_w_max);
                        let ix_lt: usize = ix.saturating_sub(1);
                        let ix_rt: usize = (ix + 1).min(src_w_max);
                        let cur_rgb: [f32; 3] =
                            Self::sample_rgba_bilinear(src_rgba, src_w, src_h, sx_f, sy_f);
                        let c_idx: usize = iy * src_w + ix;
                        let up_idx: usize = iy_up * src_w + ix;
                        let dn_idx: usize = iy_dn * src_w + ix;
                        let lt_idx: usize = iy * src_w + ix_lt;
                        let rt_idx: usize = iy * src_w + ix_rt;
                        let tap_indices: [usize; 5] = [c_idx, up_idx, dn_idx, lt_idx, rt_idx];
                        let mut dilated_inv_w: f32 = 0.0;
                        let mut sum_r: f32 = 0.0;
                        let mut sum_g: f32 = 0.0;
                        let mut sum_b: f32 = 0.0;
                        let mut min_r: f32 = 255.0;
                        let mut max_r: f32 = 0.0;
                        let mut min_g: f32 = 255.0;
                        let mut max_g: f32 = 0.0;
                        let mut min_b: f32 = 255.0;
                        let mut max_b: f32 = 0.0;
                        for &d_idx in tap_indices.iter() {
                            let d_val: f32 = src_depth[d_idx];
                            if d_val > dilated_inv_w {
                                dilated_inv_w = d_val;
                            }
                            let p_off: usize = d_idx * 4;
                            let nr: f32 = src_rgba[p_off] as f32;
                            let ng: f32 = src_rgba[p_off + 1] as f32;
                            let nb: f32 = src_rgba[p_off + 2] as f32;
                            sum_r += nr;
                            sum_g += ng;
                            sum_b += nb;
                            min_r = min_r.min(nr);
                            max_r = max_r.max(nr);
                            min_g = min_g.min(ng);
                            max_g = max_g.max(ng);
                            min_b = min_b.min(nb);
                            max_b = max_b.max(nb);
                        }
                        let mut final_rgb: [f32; 3] = cur_rgb;
                        if has_hist {
                            let ndc_x: f32 = 2.0 * (((dst_x as f32) + 0.5) * inv_dst_w) - 1.0;
                            let ray_dir: Vec3 = row_ray_base.add(cam_right_s.scale(ndc_x));
                            let cur_depth: f32 = if dilated_inv_w > 1.0e-6 {
                                1.0 / dilated_inv_w
                            } else {
                                380.0
                            };
                            let world_pt: Vec3 = cam_pos.add(ray_dir.scale(cur_depth));
                            let prev_clip: [f32; 4] = prev_vp.mul_point4(world_pt);
                            if prev_clip[3] > 0.15 {
                                let prev_inv_w: f32 = 1.0 / prev_clip[3];
                                let prev_nx: f32 = prev_clip[0] * prev_inv_w;
                                let prev_ny: f32 = prev_clip[1] * prev_inv_w;
                                if (-1.0..=1.0).contains(&prev_nx)
                                    && (-1.0..=1.0).contains(&prev_ny)
                                {
                                    let prev_ox: f32 = (prev_nx * 0.5 + 0.5) * dst_w_f - 0.5;
                                    let prev_oy: f32 = (0.5 - prev_ny * 0.5) * dst_h_f - 0.5;
                                    let px_i: usize =
                                        (prev_ox.round().max(0.0) as usize).min(dst_w_max);
                                    let py_i: usize =
                                        (prev_oy.round().max(0.0) as usize).min(dst_h_max);
                                    let prev_stored_inv_w: f32 =
                                        hist_depth_ref[py_i * dst_w + px_i];
                                    let depth_match: bool = if dilated_inv_w <= 1.0e-6 {
                                        prev_stored_inv_w <= 1.0e-5
                                    } else if prev_stored_inv_w <= 1.0e-6 {
                                        false
                                    } else {
                                        let rel_diff: f32 = (dilated_inv_w - prev_stored_inv_w)
                                            .abs()
                                            / dilated_inv_w.max(prev_stored_inv_w);
                                        rel_diff <= TSR_DISOCCLUSION_REL_DEPTH
                                    };
                                    if depth_match {
                                        let mut sum_y: f32 = 0.0;
                                        let mut sum_co: f32 = 0.0;
                                        let mut sum_cg: f32 = 0.0;
                                        let mut sq_y: f32 = 0.0;
                                        let mut sq_co: f32 = 0.0;
                                        let mut sq_cg: f32 = 0.0;
                                        for &d_idx in tap_indices.iter() {
                                            let p_off: usize = d_idx * 4;
                                            let ycc: [f32; 3] = Self::rgb_to_ycocg([
                                                src_rgba[p_off] as f32,
                                                src_rgba[p_off + 1] as f32,
                                                src_rgba[p_off + 2] as f32,
                                            ]);
                                            sum_y += ycc[0];
                                            sum_co += ycc[1];
                                            sum_cg += ycc[2];
                                            sq_y += ycc[0] * ycc[0];
                                            sq_co += ycc[1] * ycc[1];
                                            sq_cg += ycc[2] * ycc[2];
                                        }
                                        let hist_rgb: [f32; 3] = Self::sample_rgba_bilinear(
                                            hist_rgba_ref,
                                            dst_w,
                                            dst_h,
                                            prev_ox,
                                            prev_oy,
                                        );
                                        let inv_five: f32 = 0.2;
                                        let mean_y: f32 = sum_y * inv_five;
                                        let mean_co: f32 = sum_co * inv_five;
                                        let mean_cg: f32 = sum_cg * inv_five;
                                        let std_y: f32 =
                                            (sq_y * inv_five - mean_y * mean_y).max(0.0).sqrt();
                                        let std_co: f32 =
                                            (sq_co * inv_five - mean_co * mean_co).max(0.0).sqrt();
                                        let std_cg: f32 =
                                            (sq_cg * inv_five - mean_cg * mean_cg).max(0.0).sqrt();
                                        let motion_px: f32 = (prev_ox - (dst_x as f32))
                                            .abs()
                                            .max((prev_oy - (dst_y as f32)).abs());
                                        let motion_t: f32 = (motion_px * 0.12).clamp(0.0, 1.0);
                                        let gamma: f32 = 1.25 - 0.35 * motion_t;
                                        let hist_ycc: [f32; 3] = Self::rgb_to_ycocg(hist_rgb);
                                        let clamped_ycc: [f32; 3] = [
                                            hist_ycc[0].clamp(
                                                mean_y - gamma * std_y,
                                                mean_y + gamma * std_y,
                                            ),
                                            hist_ycc[1].clamp(
                                                mean_co - gamma * std_co,
                                                mean_co + gamma * std_co,
                                            ),
                                            hist_ycc[2].clamp(
                                                mean_cg - gamma * std_cg,
                                                mean_cg + gamma * std_cg,
                                            ),
                                        ];
                                        let clamped_rgb: [f32; 3] = Self::ycocg_to_rgb(clamped_ycc);
                                        let hist_w: f32 = TSR_BASE_HISTORY_WEIGHT
                                            + (TSR_MOTION_HISTORY_WEIGHT - TSR_BASE_HISTORY_WEIGHT)
                                                * motion_t;
                                        let cur_w: f32 = 1.0 - hist_w;
                                        final_rgb = [
                                            cur_rgb[0] * cur_w + clamped_rgb[0] * hist_w,
                                            cur_rgb[1] * cur_w + clamped_rgb[1] * hist_w,
                                            cur_rgb[2] * cur_w + clamped_rgb[2] * hist_w,
                                        ];
                                    }
                                }
                            }
                        }
                        if sharpness > 0.005 {
                            let avg_r: f32 = sum_r * 0.2;
                            let avg_g: f32 = sum_g * 0.2;
                            let avg_b: f32 = sum_b * 0.2;
                            let sharp_r: f32 = (final_rgb[0] + (final_rgb[0] - avg_r) * sharpness)
                                .clamp(min_r, max_r);
                            let sharp_g: f32 = (final_rgb[1] + (final_rgb[1] - avg_g) * sharpness)
                                .clamp(min_g, max_g);
                            let sharp_b: f32 = (final_rgb[2] + (final_rgb[2] - avg_b) * sharpness)
                                .clamp(min_b, max_b);
                            final_rgb = [sharp_r, sharp_g, sharp_b];
                        }
                        let dst_idx: usize = row_out + dst_x;
                        let out_off: usize = dst_idx * 4;
                        // SAFETY: `parallel_for_ranges` partitions `0..dst_h` into strictly disjoint rows;
                        // `out_rgba` has capacity `>= dst_bytes` and `next_inv_w` has length `dst_pixels`.
                        unsafe {
                            (out_base as *mut u8).add(out_off).cast::<[u8; 4]>().write([
                                final_rgb[0].round().clamp(0.0, 255.0) as u8,
                                final_rgb[1].round().clamp(0.0, 255.0) as u8,
                                final_rgb[2].round().clamp(0.0, 255.0) as u8,
                                255,
                            ]);
                            *(next_depth_base as *mut f32).add(dst_idx) = dilated_inv_w;
                        }
                    }
                }
            });
            // SAFETY: Every byte in `0..dst_bytes` was initialized by disjoint row bands above.
            unsafe {
                out_rgba.set_len(dst_bytes);
            }
            history_rgba.copy_from_slice(out_rgba.as_slice());
            swap(history_inv_w, next_inv_w);
        }
        self.set_prev_view_projection(params.get_view_projection());
        self.set_has_history(true);
        self.set_accumulated_frames(self.get_accumulated_frames().saturating_add(1));
    }
}

/// Default 60Hz `AdaptiveFrameGovernor`.
impl Default for AdaptiveFrameGovernor {
    /// Creates a 60Hz closed-loop frame pacing governor with `[0.50, 1.00]` TSR/DRS scale bounds.
    ///
    /// # Returns
    ///
    /// - `Self` - Default frame pacing governor.
    fn default() -> Self {
        Self::for_target_hz(60.0)
    }
}

/// Damped PI + asymmetric hysteresis frame-time stabilization for `AdaptiveFrameGovernor`.
impl AdaptiveFrameGovernor {
    /// Creates a closed-loop `AdaptiveFrameGovernor` targeting `target_hz` (`30.0..=1000.0` Hz).
    ///
    /// # Arguments
    ///
    /// - `f32` - Desired display refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized closed-loop frame governor.
    #[must_use]
    pub fn for_target_hz(target_hz: f32) -> Self {
        let clamped_hz: f32 = if target_hz.is_finite() {
            target_hz.clamp(30.0, 1000.0)
        } else {
            60.0
        };
        let budget_ms: f32 = 1000.0 / clamped_hz;
        Self {
            target_hz: clamped_hz,
            min_scale: TSR_MIN_SCALE,
            max_scale: TSR_MAX_SCALE,
            current_scale: 1.0,
            rt_stride_bias: 0,
            lod_bias: 1.0,
            ema_frame_ms: budget_ms * 0.75,
            ema_jitter_ms: 0.0,
            p99_est_ms: budget_ms * 0.85,
            last_frame_ms: budget_ms * 0.75,
            under_budget_streak: 0,
            over_budget_streak: 0,
            hysteresis_frames: GOVERNOR_DEFAULT_HYSTERESIS_FRAMES,
            total_frames: 0,
        }
    }

    /// Configures custom TSR/DRS resolution scale bounds `(min_scale, max_scale)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Minimum resolution scale (`0.40..=1.0`).
    /// - `f32` - Maximum resolution scale (`min_scale..=1.25`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated governor.
    #[must_use]
    pub fn with_scale_bounds(mut self, min_scale: f32, max_scale: f32) -> Self {
        let lo: f32 = min_scale.clamp(0.40, 1.0);
        let hi: f32 = max_scale.clamp(lo, 1.25);
        self.set_min_scale(lo);
        self.set_max_scale(hi);
        self.set_current_scale(self.get_current_scale().clamp(lo, hi));
        self
    }

    /// Quantizes a raw resolution scale onto `GOVERNOR_SCALE_QUANTUM` steps to eliminate buffer reallocation churn.
    ///
    /// # Arguments
    ///
    /// - `f32` - Unquantized resolution scale.
    /// - `f32` - Minimum scale clamp.
    /// - `f32` - Maximum scale clamp.
    ///
    /// # Returns
    ///
    /// - `f32` - Quantized scale within `[min_scale, max_scale]`.
    #[must_use]
    fn quantize_scale(raw: f32, min_scale: f32, max_scale: f32) -> f32 {
        let stepped: f32 = (raw / GOVERNOR_SCALE_QUANTUM).round() * GOVERNOR_SCALE_QUANTUM;
        stepped.clamp(min_scale, max_scale)
    }

    /// Observes the completed `frame_ms` duration, updates smoothed telemetry, and smoothly adjusts `config` to lock target FPS without oscillation.
    ///
    /// # Arguments
    ///
    /// - `f32` - Measured frame duration in milliseconds.
    /// - `&mut RenderQualityConfig` - Active quality configuration adjusted in-place when dynamic scaling is enabled.
    ///
    /// # Returns
    ///
    /// - `FramePacingTelemetry3D` - Live pacing, utilization, and stability diagnostics.
    pub fn record_frame(
        &mut self,
        frame_ms: f32,
        config: &mut RenderQualityConfig,
    ) -> FramePacingTelemetry3D {
        let safe_ms: f32 = if frame_ms.is_finite() {
            frame_ms.clamp(0.05, 250.0)
        } else {
            16.67
        };
        let target_hz: f32 = self.get_target_hz().clamp(30.0, 1000.0);
        let budget_ms: f32 = 1000.0 / target_hz;
        let frames: u64 = self.get_total_frames();
        let next_ema: f32 = if frames == 0 {
            safe_ms
        } else {
            self.get_ema_frame_ms() * 0.82 + safe_ms * 0.18
        };
        let delta_jitter: f32 = if frames == 0 {
            0.0
        } else {
            (safe_ms - self.get_last_frame_ms()).abs()
        };
        let next_jitter: f32 = if frames == 0 {
            0.0
        } else {
            self.get_ema_jitter_ms() * 0.85 + delta_jitter * 0.15
        };
        let prev_p99: f32 = self.get_p99_est_ms();
        let next_p99: f32 = if safe_ms > prev_p99 {
            prev_p99 * 0.65 + safe_ms * 0.35
        } else {
            prev_p99 * 0.96 + safe_ms * 0.04
        };
        self.set_ema_frame_ms(next_ema);
        self.set_ema_jitter_ms(next_jitter);
        self.set_p99_est_ms(next_p99);
        self.set_last_frame_ms(safe_ms);
        self.set_total_frames(frames.saturating_add(1));
        if config.get_dynamic_resolution() {
            let min_s: f32 = self.get_min_scale();
            let max_s: f32 = self.get_max_scale();
            let mut cur_s: f32 = self.get_current_scale().clamp(min_s, max_s);
            let mut rt_bias: usize = self.get_rt_stride_bias();
            let mut lod_b: f32 = self.get_lod_bias();
            let over_hard: bool = safe_ms > budget_ms * 1.06 || next_ema > budget_ms * 1.01;
            let under_safe: bool = safe_ms < budget_ms * 0.84 && next_ema < budget_ms * 0.78;
            if over_hard {
                self.set_under_budget_streak(0);
                let next_over: u32 = self.get_over_budget_streak().saturating_add(1);
                self.set_over_budget_streak(next_over);
                let pressure: f32 = ((safe_ms.max(next_ema) / budget_ms) - 1.0).clamp(0.02, 1.5);
                let step_down: f32 = (pressure * 0.12).clamp(GOVERNOR_SCALE_QUANTUM, 0.10);
                let next_s: f32 = Self::quantize_scale(cur_s - step_down, min_s, max_s);
                if next_s < cur_s - 1.0e-4 {
                    cur_s = next_s;
                } else if next_over >= 3 {
                    if rt_bias < 3 {
                        rt_bias += 1;
                    }
                    lod_b = (lod_b + 0.10).clamp(0.75, 1.80);
                }
            } else if under_safe {
                self.set_over_budget_streak(0);
                let next_under: u32 = self.get_under_budget_streak().saturating_add(1);
                self.set_under_budget_streak(next_under);
                if next_under >= self.get_hysteresis_frames().max(2) {
                    self.set_under_budget_streak(0);
                    if lod_b > 1.02 {
                        lod_b = (lod_b - 0.08).max(1.0);
                    } else if rt_bias > 0 {
                        rt_bias -= 1;
                    } else {
                        cur_s = Self::quantize_scale(cur_s + GOVERNOR_SCALE_QUANTUM, min_s, max_s);
                    }
                }
            } else {
                self.set_over_budget_streak(0);
                self.set_under_budget_streak(0);
            }
            self.set_current_scale(cur_s);
            self.set_rt_stride_bias(rt_bias);
            self.set_lod_bias(lod_b);
            config.set_resolution_scale(cur_s);
            config.set_lod_bias(lod_b);
        }
        let util: f32 = next_ema / budget_ms.max(0.01);
        let jitter_penalty: f32 = (next_jitter / budget_ms.max(0.01)).clamp(0.0, 1.0);
        let overrun_penalty: f32 = (util - 1.0).clamp(0.0, 1.0);
        let stability: f32 = (1.0 - jitter_penalty * 0.65 - overrun_penalty * 0.55).clamp(0.0, 1.0);
        FramePacingTelemetry3D {
            budget_ms,
            ema_frame_ms: next_ema,
            p99_est_ms: next_p99,
            budget_utilization: util,
            effective_resolution_scale: self.get_current_scale(),
            effective_rt_stride_bias: self.get_rt_stride_bias(),
            effective_lod_bias: self.get_lod_bias(),
            stability_score: stability,
        }
    }
}
