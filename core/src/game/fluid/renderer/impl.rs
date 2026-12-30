use super::*;

/// Default empty pre-warmed photorealistic ocean & origami boat optical renderer.
impl Default for LiquidOpticalRenderer {
    /// Creates a `LiquidOpticalRenderer` ready to render photorealistic ocean scenes with zero steady-state allocations.
    ///
    /// # Returns
    ///
    /// - `Self` - Default optical liquid renderer.
    fn default() -> Self {
        let init_w: usize = 96;
        let init_h: usize = 72;
        let len: usize = init_w * init_h;
        Self {
            field_w: init_w,
            field_h: init_h,
            flow_u: vec![0.0; len],
            flow_v: vec![0.0; len],
            foam: vec![0.0; len],
            wake_tmp: vec![0.0; len],
            wake_rgba8: vec![0; len * 4],
            hdr_rgb: Vec::new(),
            bloom_a: Vec::new(),
            bloom_b: Vec::new(),
            sky_lut: Vec::new(),
            sky_lut_a: Vec::new(),
            sky_lut_b: Vec::new(),
            sky_lut_work: Vec::new(),
            refl_lut: Vec::new(),
            refl_lut_a: Vec::new(),
            refl_lut_b: Vec::new(),
            refl_lut_work: Vec::new(),
            aces_lut: build_aces_srgb_lut(),
            last_sky_lut_time: -1.0e9,
            sky_lut_t0: -1.0e9,
            sky_lut_t1: -1.0e9,
            sky_lut_work_time: -1.0e9,
            sky_lut_work_row: 0,
            refl_lut_work_row: 0,
            last_sky_sun_dir: [0.0, 0.0, 0.0],
            last_width: 0,
            last_height: 0,
            cam_initialized: false,
            cam_last_sim_time: 0.0,
            cam_roll_rad: 0.0,
            cam_horizon_v: OCEAN_HORIZON_V,
            cam_agitation: 1.0,
            cam_sway_x: 0.0,
            cam_sway_angle: 0.0,
            last_wake_sim_time: -1.0e9,
            last_wake_agitation: 1.0,
            last_wake_fill_shift: 0.0,
            last_wake_active: false,
            last_wake_field_dims: (0, 0),
            last_wake_particle_count: 0,
            last_wake_bubble_count: 0,
            wake_neutral_ready: false,
        }
    }
}

/// Interactive PBF wake extraction, 3D origami paper boat projection, multi-threaded perspective ocean shading, and quarter-res HDR bloom compositing for `LiquidOpticalRenderer`.
impl LiquidOpticalRenderer {
    /// Resolves lossless 1:1 physical optical render dimensions `(render_w, render_h)` without dropping DPR or clamping desktop/4K/5K/ultrawide sizes.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target viewport physical width in device pixels.
    /// - `u32` - Target viewport physical height in device pixels.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Native 1:1 physical optical RGBA8 `(width, height)` clamped only to `[FLUID_RENDER_MIN_DIM, FLUID_RENDER_MAX_DIM]`.
    #[must_use]
    pub fn resolve_render_dimensions(viewport_w: u32, viewport_h: u32) -> (u32, u32) {
        Self::resolve_render_dimensions_with_scale(
            viewport_w,
            viewport_h,
            FLUID_DEFAULT_RESOLUTION_SCALE,
        )
    }

    /// Resolves optical render dimensions `(render_w, render_h)` applying an explicit user-configured `resolution_scale` (`1.0` = lossless 1:1 physical).
    ///
    /// # Arguments
    ///
    /// - `u32` - Target viewport physical width in device pixels.
    /// - `u32` - Target viewport physical height in device pixels.
    /// - `f32` - Explicit quality scale multiplier clamped to `[FLUID_MIN_RESOLUTION_SCALE, FLUID_MAX_RESOLUTION_SCALE]`.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Scaled optical RGBA8 `(width, height)` clamped strictly to `[FLUID_RENDER_MIN_DIM, FLUID_RENDER_MAX_DIM]`.
    #[must_use]
    pub fn resolve_render_dimensions_with_scale(
        viewport_w: u32,
        viewport_h: u32,
        resolution_scale: f32,
    ) -> (u32, u32) {
        let safe_scale: f32 = if resolution_scale.is_finite() && resolution_scale > 0.0 {
            resolution_scale.clamp(FLUID_MIN_RESOLUTION_SCALE, FLUID_MAX_RESOLUTION_SCALE)
        } else {
            FLUID_DEFAULT_RESOLUTION_SCALE
        };
        let rw: u32 = ((viewport_w as f32) * safe_scale)
            .round()
            .clamp(FLUID_RENDER_MIN_DIM as f32, FLUID_RENDER_MAX_DIM as f32)
            as u32;
        let rh: u32 = ((viewport_h as f32) * safe_scale)
            .round()
            .clamp(FLUID_RENDER_MIN_DIM as f32, FLUID_RENDER_MAX_DIM as f32)
            as u32;
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let max_w: f32 = 320.0;
            let max_h: f32 = 180.0;
            if rw > 320 || rh > 180 {
                let fit: f32 = (max_w / (rw as f32)).min(max_h / (rh as f32)).min(1.0);
                return (
                    ((rw as f32) * fit).round().clamp(32.0, max_w) as u32,
                    ((rh as f32) * fit).round().clamp(32.0, max_h) as u32,
                );
            }
        }
        (rw, rh)
    }

    /// Ensures internal PBF wake, linear HDR, and quarter-res bloom buffers match output dimensions without steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `usize` - Wake grid width in cells.
    /// - `usize` - Wake grid height in cells.
    /// - `usize` - Output width in pixels.
    /// - `usize` - Output height in pixels.
    fn ensure_buffers(&mut self, fw: usize, fh: usize, out_w: usize, out_h: usize) {
        let field_len: usize = fw * fh;
        let hdr_len: usize = out_w * out_h * 3;
        let bloom_len: usize = out_w.div_ceil(4) * out_h.div_ceil(4);
        self.set_field_w(fw);
        self.set_field_h(fh);
        let Self {
            flow_u,
            flow_v,
            foam,
            wake_tmp,
            hdr_rgb,
            bloom_a,
            bloom_b,
            ..
        } = self;
        if flow_u.len() != field_len {
            flow_u.resize(field_len, 0.0);
            flow_v.resize(field_len, 0.0);
            foam.resize(field_len, 0.0);
            wake_tmp.resize(field_len, 0.0);
        }
        if hdr_rgb.len() != hdr_len {
            hdr_rgb.resize(hdr_len, 0.0);
        }
        if bloom_a.len() != bloom_len {
            bloom_a.resize(bloom_len, [0.0, 0.0, 0.0]);
            bloom_b.resize(bloom_len, [0.0, 0.0, 0.0]);
        }
    }

    /// Applies one separable 3-tap box blur pass to smooth PBF interactive velocity and foam wakes.
    ///
    /// # Arguments
    ///
    /// - `&mut [f32]` - Input and output wake field slice.
    /// - `&mut [f32]` - Horizontal intermediate scratch slice.
    /// - `usize` - Field width in cells.
    /// - `usize` - Field height in cells.
    fn blur_wake_field(src: &mut [f32], tmp: &mut [f32], fw: usize, fh: usize) {
        if fw < 3 || fh < 3 {
            return;
        }
        let max_x: usize = fw - 1;
        let max_y: usize = fh - 1;
        for py in 0..fh {
            let row: usize = py * fw;
            let src_row: &[f32] = &src[row..(row + fw)];
            let tmp_row: &mut [f32] = &mut tmp[row..(row + fw)];
            tmp_row[0] = (src_row[0] * 3.0 + src_row[1]) * 0.25;
            for px in 1..max_x {
                tmp_row[px] = (src_row[px - 1] + src_row[px] * 2.0 + src_row[px + 1]) * 0.25;
            }
            tmp_row[max_x] = (src_row[max_x - 1] + src_row[max_x] * 3.0) * 0.25;
        }
        for py in 0..fh {
            let ym: usize = py.saturating_sub(1) * fw;
            let y0: usize = py * fw;
            let yp: usize = (py + 1).min(max_y) * fw;
            let r_m: &[f32] = &tmp[ym..(ym + fw)];
            let r_0: &[f32] = &tmp[y0..(y0 + fw)];
            let r_p: &[f32] = &tmp[yp..(yp + fw)];
            let dst_row: &mut [f32] = &mut src[y0..(y0 + fw)];
            for px in 0..fw {
                dst_row[px] = (r_m[px] + r_0[px] * 2.0 + r_p[px]) * 0.25;
            }
        }
    }

    /// Bakes primary spherical sky LUT rows `[row_start, row_end)` into `dst_lut` for `sun_dir` and `bake_time`.
    ///
    /// # Arguments
    ///
    /// - `&mut [[f32; 3]]` - Destination spherical sky LUT buffer (`len == SKY_LUT_W * SKY_LUT_H`).
    /// - `[f32; 3]` - Normalized 3D sun direction `[lx, ly, lz]`.
    /// - `f32` - Simulation timestamp in seconds for volumetric cloud drift.
    /// - `usize` - Inclusive starting LUT row index.
    /// - `usize` - Exclusive ending LUT row index.
    fn bake_sky_lut_rows(
        dst_lut: &mut [[f32; 3]],
        sun_dir: [f32; 3],
        bake_time: f32,
        row_start: usize,
        row_end: usize,
    ) {
        let clamped_end: usize = row_end.min(SKY_LUT_H);
        if row_start >= clamped_end {
            return;
        }
        let inv_sky_w: f32 = 1.0 / ((SKY_LUT_W - 1) as f32);
        let inv_sky_h: f32 = 1.0 / ((SKY_LUT_H - 1) as f32);
        let row_count: usize = clamped_end - row_start;
        if row_count <= 4 {
            for row_idx in row_start..clamped_end {
                let norm_v: f32 = (row_idx as f32) * inv_sky_h;
                let base_ry: f32 = norm_v * norm_v;
                let row: &mut [[f32; 3]] =
                    &mut dst_lut[(row_idx * SKY_LUT_W)..((row_idx + 1) * SKY_LUT_W)];
                for (col_idx, dst) in row.iter_mut().enumerate() {
                    let mut rx: f32 = (col_idx as f32) * inv_sky_w * 2.0 - 1.0;
                    let mut ry: f32 = base_ry;
                    let horiz_sq: f32 = rx * rx + ry * ry;
                    let rz: f32 = if horiz_sq >= 1.0 {
                        let inv_norm: f32 = 1.0 / horiz_sq.sqrt();
                        rx *= inv_norm;
                        ry *= inv_norm;
                        0.0
                    } else {
                        (1.0 - horiz_sq).sqrt()
                    };
                    *dst = eval_storm_sunset_sky([rx, ry, rz], sun_dir, bake_time, true);
                }
            }
            return;
        }
        let sky_ptr: RawAddr = RawAddr::from_mut_ptr(dst_lut.as_mut_ptr());
        let grain: usize = if row_count <= 16 { 4 } else { 12 };
        parallel_for_ranges(row_count, grain, |r0: usize, r1: usize| {
            let base: *mut [f32; 3] = sky_ptr.as_mut_ptr::<[f32; 3]>();
            for rel_row in r0..r1 {
                let row_idx: usize = row_start + rel_row;
                let norm_v: f32 = (row_idx as f32) * inv_sky_h;
                let base_ry: f32 = norm_v * norm_v;
                // SAFETY: `parallel_for_ranges` partitions `[row_start, clamped_end)` into disjoint rows of `dst_lut`.
                let row: &mut [[f32; 3]] =
                    unsafe { from_raw_parts_mut(base.add(row_idx * SKY_LUT_W), SKY_LUT_W) };
                for (col_idx, dst) in row.iter_mut().enumerate() {
                    let mut rx: f32 = (col_idx as f32) * inv_sky_w * 2.0 - 1.0;
                    let mut ry: f32 = base_ry;
                    let horiz_sq: f32 = rx * rx + ry * ry;
                    let rz: f32 = if horiz_sq >= 1.0 {
                        let inv_norm: f32 = 1.0 / horiz_sq.sqrt();
                        rx *= inv_norm;
                        ry *= inv_norm;
                        0.0
                    } else {
                        (1.0 - horiz_sq).sqrt()
                    };
                    *dst = eval_storm_sunset_sky([rx, ry, rz], sun_dir, bake_time, true);
                }
            }
        });
    }

    /// Bakes hemi-octahedral reflection LUT rows `[row_start, row_end)` into `dst_lut` for `sun_dir` and `bake_time`.
    ///
    /// # Arguments
    ///
    /// - `&mut [[f32; 3]]` - Destination reflection LUT buffer (`len == REFL_LUT_W * REFL_LUT_H`).
    /// - `[f32; 3]` - Normalized 3D sun direction `[lx, ly, lz]`.
    /// - `f32` - Simulation timestamp in seconds for volumetric cloud drift.
    /// - `usize` - Inclusive starting LUT row index.
    /// - `usize` - Exclusive ending LUT row index.
    fn bake_refl_lut_rows(
        dst_lut: &mut [[f32; 3]],
        sun_dir: [f32; 3],
        bake_time: f32,
        row_start: usize,
        row_end: usize,
    ) {
        let clamped_end: usize = row_end.min(REFL_LUT_H);
        if row_start >= clamped_end {
            return;
        }
        let inv_refl_w: f32 = 1.0 / ((REFL_LUT_W - 1) as f32);
        let inv_refl_h: f32 = 1.0 / ((REFL_LUT_H - 1) as f32);
        let row_count: usize = clamped_end - row_start;
        if row_count <= 4 {
            for row_idx in row_start..clamped_end {
                let sv: f32 = (row_idx as f32) * inv_refl_h * 2.0 - 1.0;
                let row: &mut [[f32; 3]] =
                    &mut dst_lut[(row_idx * REFL_LUT_W)..((row_idx + 1) * REFL_LUT_W)];
                for (col_idx, dst) in row.iter_mut().enumerate() {
                    let su: f32 = (col_idx as f32) * inv_refl_w * 2.0 - 1.0;
                    let oct_px: f32 = 0.5 * (su + sv);
                    let oct_pz: f32 = 0.5 * (su - sv);
                    let oct_py: f32 = (1.0 - oct_px.abs() - oct_pz.abs()).max(0.0);
                    let inv_norm: f32 =
                        1.0 / (oct_px * oct_px + oct_py * oct_py + oct_pz * oct_pz).sqrt();
                    *dst = eval_storm_sunset_sky(
                        [oct_px * inv_norm, oct_py * inv_norm, oct_pz * inv_norm],
                        sun_dir,
                        bake_time,
                        false,
                    );
                }
            }
            return;
        }
        let refl_ptr: RawAddr = RawAddr::from_mut_ptr(dst_lut.as_mut_ptr());
        let grain: usize = if row_count <= 12 { 4 } else { 16 };
        parallel_for_ranges(row_count, grain, |r0: usize, r1: usize| {
            let base: *mut [f32; 3] = refl_ptr.as_mut_ptr::<[f32; 3]>();
            for rel_row in r0..r1 {
                let row_idx: usize = row_start + rel_row;
                let sv: f32 = (row_idx as f32) * inv_refl_h * 2.0 - 1.0;
                // SAFETY: `parallel_for_ranges` partitions `[row_start, clamped_end)` into disjoint rows of `dst_lut`.
                let row: &mut [[f32; 3]] =
                    unsafe { from_raw_parts_mut(base.add(row_idx * REFL_LUT_W), REFL_LUT_W) };
                for (col_idx, dst) in row.iter_mut().enumerate() {
                    let su: f32 = (col_idx as f32) * inv_refl_w * 2.0 - 1.0;
                    let oct_px: f32 = 0.5 * (su + sv);
                    let oct_pz: f32 = 0.5 * (su - sv);
                    let oct_py: f32 = (1.0 - oct_px.abs() - oct_pz.abs()).max(0.0);
                    let inv_norm: f32 =
                        1.0 / (oct_px * oct_px + oct_py * oct_py + oct_pz * oct_pz).sqrt();
                    *dst = eval_storm_sunset_sky(
                        [oct_px * inv_norm, oct_py * inv_norm, oct_pz * inv_norm],
                        sun_dir,
                        bake_time,
                        false,
                    );
                }
            }
        });
    }

    /// Blends keyframe sky LUTs `(lut_a, lut_b)` by `alpha` into `dst` so volumetric clouds drift continuously every frame with zero periodic pop.
    ///
    /// # Arguments
    ///
    /// - `&mut [[f32; 3]]` - Active sampled LUT destination.
    /// - `&[[f32; 3]]` - Start keyframe LUT.
    /// - `&[[f32; 3]]` - End keyframe LUT.
    /// - `f32` - Linear interpolation weight in `[0.0, 1.0]`.
    fn blend_sky_lut_slices(
        dst: &mut [[f32; 3]],
        lut_a: &[[f32; 3]],
        lut_b: &[[f32; 3]],
        alpha: f32,
    ) {
        let om_a: f32 = 1.0 - alpha;
        for (out_px, (a_px, b_px)) in dst.iter_mut().zip(lut_a.iter().zip(lut_b.iter())) {
            out_px[0] = a_px[0] * om_a + b_px[0] * alpha;
            out_px[1] = a_px[1] * om_a + b_px[1] * alpha;
            out_px[2] = a_px[2] * om_a + b_px[2] * alpha;
        }
    }

    /// Maintains smoothly cross-faded spherical sky and ocean-reflection LUTs with amortized row-by-row background keyframe baking, eliminating periodic 10Hz sky pops and rebake frame-time spikes.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Normalized 3D sun direction `[lx, ly, lz]`.
    /// - `f32` - Monotonic simulation time in seconds.
    fn ensure_sky_luts(&mut self, sun_dir: [f32; 3], sim_time: f32) {
        let sky_len: usize = SKY_LUT_W * SKY_LUT_H;
        let refl_len: usize = REFL_LUT_W * REFL_LUT_H;
        let prev_sun: [f32; 3] = self.get_last_sky_sun_dir();
        let sun_delta: f32 = (sun_dir[0] - prev_sun[0]).abs()
            + (sun_dir[1] - prev_sun[1]).abs()
            + (sun_dir[2] - prev_sun[2]).abs();
        let last_time: f32 = self.get_last_sky_lut_time();
        let t0: f32 = self.get_sky_lut_t0();
        let t1: f32 = self.get_sky_lut_t1();
        let mut work_time: f32 = self.get_sky_lut_work_time();
        let mut sky_work_row: usize = self.get_sky_lut_work_row();
        let mut refl_work_row: usize = self.get_refl_lut_work_row();
        let Self {
            sky_lut,
            sky_lut_a,
            sky_lut_b,
            sky_lut_work,
            refl_lut,
            refl_lut_a,
            refl_lut_b,
            refl_lut_work,
            ..
        } = self;
        let needs_resize: bool = sky_lut.len() != sky_len
            || sky_lut_a.len() != sky_len
            || sky_lut_b.len() != sky_len
            || sky_lut_work.len() != sky_len
            || refl_lut.len() != refl_len
            || refl_lut_a.len() != refl_len
            || refl_lut_b.len() != refl_len
            || refl_lut_work.len() != refl_len;
        if needs_resize {
            sky_lut.resize(sky_len, [0.0, 0.0, 0.0]);
            sky_lut_a.resize(sky_len, [0.0, 0.0, 0.0]);
            sky_lut_b.resize(sky_len, [0.0, 0.0, 0.0]);
            sky_lut_work.resize(sky_len, [0.0, 0.0, 0.0]);
            refl_lut.resize(refl_len, [0.0, 0.0, 0.0]);
            refl_lut_a.resize(refl_len, [0.0, 0.0, 0.0]);
            refl_lut_b.resize(refl_len, [0.0, 0.0, 0.0]);
            refl_lut_work.resize(refl_len, [0.0, 0.0, 0.0]);
        }
        let cold_or_jump: bool = needs_resize
            || last_time < -1.0e8
            || sun_delta > 1.0e-3
            || sim_time < t0 - 1.0e-4
            || sim_time > t1 + SKY_LUT_REFRESH_INTERVAL_SECS;
        if cold_or_jump {
            let next_t1: f32 = sim_time + SKY_LUT_REFRESH_INTERVAL_SECS;
            Self::bake_sky_lut_rows(sky_lut_a.as_mut_slice(), sun_dir, sim_time, 0, SKY_LUT_H);
            Self::bake_sky_lut_rows(sky_lut_b.as_mut_slice(), sun_dir, next_t1, 0, SKY_LUT_H);
            Self::bake_refl_lut_rows(refl_lut_a.as_mut_slice(), sun_dir, sim_time, 0, REFL_LUT_H);
            Self::bake_refl_lut_rows(refl_lut_b.as_mut_slice(), sun_dir, next_t1, 0, REFL_LUT_H);
            sky_lut.copy_from_slice(sky_lut_a.as_slice());
            refl_lut.copy_from_slice(refl_lut_a.as_slice());
            self.set_sky_lut_t0(sim_time);
            self.set_sky_lut_t1(next_t1);
            self.set_sky_lut_work_time(next_t1 + SKY_LUT_REFRESH_INTERVAL_SECS);
            self.set_sky_lut_work_row(0);
            self.set_refl_lut_work_row(0);
            self.set_last_sky_sun_dir(sun_dir);
            self.set_last_sky_lut_time(sim_time);
            return;
        }
        let mut active_t0: f32 = t0;
        let mut active_t1: f32 = t1;
        if sim_time >= active_t1 {
            if sky_work_row < SKY_LUT_H {
                Self::bake_sky_lut_rows(
                    sky_lut_work.as_mut_slice(),
                    sun_dir,
                    work_time,
                    sky_work_row,
                    SKY_LUT_H,
                );
            }
            if refl_work_row < REFL_LUT_H {
                Self::bake_refl_lut_rows(
                    refl_lut_work.as_mut_slice(),
                    sun_dir,
                    work_time,
                    refl_work_row,
                    REFL_LUT_H,
                );
            }
            swap(sky_lut_a, sky_lut_b);
            swap(sky_lut_b, sky_lut_work);
            swap(refl_lut_a, refl_lut_b);
            swap(refl_lut_b, refl_lut_work);
            active_t0 = active_t1;
            active_t1 = work_time;
            work_time = active_t1 + SKY_LUT_REFRESH_INTERVAL_SECS;
            sky_work_row = 0;
            refl_work_row = 0;
        }
        if sky_work_row < SKY_LUT_H {
            let next_end: usize = (sky_work_row + SKY_LUT_ROWS_PER_FRAME).min(SKY_LUT_H);
            Self::bake_sky_lut_rows(
                sky_lut_work.as_mut_slice(),
                sun_dir,
                work_time,
                sky_work_row,
                next_end,
            );
            sky_work_row = next_end;
        }
        if refl_work_row < REFL_LUT_H {
            let next_end: usize = (refl_work_row + REFL_LUT_ROWS_PER_FRAME).min(REFL_LUT_H);
            Self::bake_refl_lut_rows(
                refl_lut_work.as_mut_slice(),
                sun_dir,
                work_time,
                refl_work_row,
                next_end,
            );
            refl_work_row = next_end;
        }
        if (sim_time - last_time).abs() > 1.0e-5 {
            let span: f32 = (active_t1 - active_t0).max(1.0e-4);
            let alpha: f32 = ((sim_time - active_t0) / span).clamp(0.0, 1.0);
            Self::blend_sky_lut_slices(
                sky_lut.as_mut_slice(),
                sky_lut_a.as_slice(),
                sky_lut_b.as_slice(),
                alpha,
            );
            Self::blend_sky_lut_slices(
                refl_lut.as_mut_slice(),
                refl_lut_a.as_slice(),
                refl_lut_b.as_slice(),
                alpha,
            );
        }
        self.set_sky_lut_t0(active_t0);
        self.set_sky_lut_t1(active_t1);
        self.set_sky_lut_work_time(work_time);
        self.set_sky_lut_work_row(sky_work_row);
        self.set_refl_lut_work_row(refl_work_row);
        self.set_last_sky_sun_dir(sun_dir);
        self.set_last_sky_lut_time(sim_time);
    }

    /// Extracts interactive PBF velocity/foam wake fields, global agitation energy, fill elevation shift, and wake activity flag from `snapshot`.
    ///
    /// # Arguments
    ///
    /// - `&FluidSimSnapshot` - Interpolated simulation snapshot.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, bool, bool)` - `(wave_agitation, fill_elevation_shift, has_active_wake, wake_rebuilt)`.
    fn build_wake_fields(&mut self, snapshot: &FluidSimSnapshot) -> (f32, f32, bool, bool) {
        let fw: usize = self.get_field_w();
        let fh: usize = self.get_field_h();
        let count: usize = snapshot.get_particle_count().min(FLUID_MAX_PARTICLES);
        let bub_cnt: usize = snapshot.get_bubble_count().min(FLUID_MAX_BUBBLES);
        let sim_time: f32 = snapshot.get_sim_time_secs();
        if sim_time > 0.0
            && (sim_time - self.get_last_wake_sim_time()).abs() < 1.0e-6
            && self.get_last_wake_field_dims() == (fw, fh)
            && self.get_last_wake_particle_count() == count
            && self.get_last_wake_bubble_count() == bub_cnt
        {
            return (
                self.get_last_wake_agitation(),
                self.get_last_wake_fill_shift(),
                self.get_last_wake_active(),
                false,
            );
        }
        let len: usize = fw * fh;
        let vw: f32 = snapshot.get_vessel_width_m().max(1.0e-4);
        let vh: f32 = snapshot.get_vessel_height_m().max(1.0e-4);
        let px_arr: &[f32] = snapshot.get_pos_x();
        let py_arr: &[f32] = snapshot.get_pos_y();
        let vx_arr: &[f32] = snapshot.get_vel_x();
        let vy_arr: &[f32] = snapshot.get_vel_y();
        let scale_x: f32 = ((fw.saturating_sub(1)) as f32) / vw;
        let scale_y: f32 = ((fh.saturating_sub(1)) as f32) / vh;
        let fw_i: i32 = fw as i32;
        let fh_i: i32 = fh as i32;
        let mut speed_acc: f32 = 0.0;
        let mut max_part_spd: f32 = 0.0;
        let mut y_acc: f32 = 0.0;
        let mut max_wake: f32 = 0.0;
        {
            let Self {
                flow_u,
                flow_v,
                foam,
                wake_tmp,
                ..
            } = self;
            flow_u[..len].fill(0.0);
            flow_v[..len].fill(0.0);
            foam[..len].fill(0.0);
            for idx in 0..count {
                let gx: usize =
                    ((px_arr[idx] * scale_x).round() as i32).clamp(0, fw_i - 1) as usize;
                let gy: usize =
                    ((py_arr[idx] * scale_y).round() as i32).clamp(0, fh_i - 1) as usize;
                let cell: usize = gy * fw + gx;
                let vx_i: f32 = vx_arr[idx];
                let vy_i: f32 = vy_arr[idx];
                let spd: f32 = vx_i.hypot(vy_i);
                speed_acc += spd;
                if spd > max_part_spd {
                    max_part_spd = spd;
                }
                y_acc += py_arr[idx] / vh;
                if spd > 0.52 {
                    let excess_ratio: f32 = (spd - 0.52) / spd;
                    let ex_vx: f32 = vx_i * excess_ratio;
                    let ex_vy: f32 = vy_i * excess_ratio;
                    let vel_l1: f32 = ex_vx.abs() + ex_vy.abs();
                    if vel_l1 > max_wake {
                        max_wake = vel_l1;
                    }
                    flow_u[cell] = (flow_u[cell] + ex_vx * 0.38).clamp(-2.0, 2.0);
                    flow_v[cell] = (flow_v[cell] + ex_vy * 0.38).clamp(-2.0, 2.0);
                }
                if spd > 0.92 {
                    foam[cell] = (foam[cell] + (spd - 0.92) * 0.52).clamp(0.0, 1.0);
                }
            }
            let avg_speed_pre: f32 = if count > 0 {
                speed_acc / (count as f32)
            } else {
                0.0
            };
            let bub_gate: f32 = fluid_smoothstep(0.24, 0.55, avg_speed_pre);
            if bub_cnt > 0 && bub_gate > 0.01 {
                max_wake = max_wake.max(bub_gate);
                for bub in snapshot.get_bubbles().iter().take(bub_cnt) {
                    let gx: usize =
                        ((bub.get_x() * scale_x).round() as i32).clamp(0, fw_i - 1) as usize;
                    let gy: usize =
                        ((bub.get_y() * scale_y).round() as i32).clamp(0, fh_i - 1) as usize;
                    let fade: f32 =
                        (1.0 - bub.get_age() / bub.get_lifetime().max(0.05)).clamp(0.0, 1.0);
                    foam[gy * fw + gx] = (foam[gy * fw + gx]
                        + bub.get_foam_factor() * fade * 0.28 * bub_gate)
                        .clamp(0.0, 1.0);
                }
            }
            if max_wake > 0.04 {
                Self::blur_wake_field(flow_u, wake_tmp, fw, fh);
                Self::blur_wake_field(flow_v, wake_tmp, fw, fh);
                Self::blur_wake_field(foam, wake_tmp, fw, fh);
                let wake_ramp: f32 = fluid_smoothstep(0.04, 0.16, max_wake);
                let border_span: f32 = 4.0;
                let max_x_f: f32 = (fw.saturating_sub(1)) as f32;
                let max_y_f: f32 = (fh.saturating_sub(1)) as f32;
                for gy in 0..fh {
                    let dy_edge: f32 = (gy as f32).min(max_y_f - (gy as f32));
                    let wy: f32 = fluid_smoothstep(0.0, border_span, dy_edge) * wake_ramp;
                    let row_off: usize = gy * fw;
                    for gx in 0..fw {
                        let dx_edge: f32 = (gx as f32).min(max_x_f - (gx as f32));
                        let edge_w: f32 = fluid_smoothstep(0.0, border_span, dx_edge) * wy;
                        let cell: usize = row_off + gx;
                        flow_u[cell] *= edge_w;
                        flow_v[cell] *= edge_w;
                        foam[cell] *= edge_w;
                    }
                }
            }
        }
        let avg_speed: f32 = if count > 0 {
            speed_acc / (count as f32)
        } else {
            0.0
        };
        let avg_y: f32 = if count > 0 {
            y_acc / (count as f32)
        } else {
            0.75
        };
        let storm_gate: f32 = fluid_smoothstep(0.26, 0.36, avg_speed);
        let peak_boost: f32 = (max_part_spd - 1.35).max(0.0) * 0.24 * storm_gate;
        let agitation: f32 =
            (1.0 + (avg_speed - 0.24).max(0.0) * 3.10 + peak_boost).clamp(1.0, 2.45);
        let fill_shift: f32 =
            ((avg_y - 0.74) * 0.08).clamp(-FLUID_CAM_MAX_FILL_SHIFT, FLUID_CAM_MAX_FILL_SHIFT);
        let has_active: bool = max_wake > 0.04;
        self.set_last_wake_sim_time(sim_time);
        self.set_last_wake_agitation(agitation);
        self.set_last_wake_fill_shift(fill_shift);
        self.set_last_wake_active(has_active);
        self.set_last_wake_field_dims((fw, fh));
        self.set_last_wake_particle_count(count);
        self.set_last_wake_bubble_count(bub_cnt);
        (agitation, fill_shift, has_active, true)
    }

    /// Applies dt-invariant exponential damping to camera horizon pitch, horizon roll, ocean agitation, and sailboat sway so high-frequency PBF particle slosh and IMU noise never jitter the camera across 60/120/180Hz+ renders.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid optical renderer.
    /// - `f32` - Interpolated snapshot simulation timestamp in seconds.
    /// - `f32` - Raw target camera roll angle in radians derived from interpolated gravity.
    /// - `f32` - Raw target normalized screen horizon Y coordinate.
    /// - `f32` - Raw target wave agitation multiplier.
    /// - `(f32, f32)` - Raw target sailboat sway `(sway_x, sway_angle)`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32, f32, f32)` - Damped `(roll_cos, roll_sin, horizon_v, agitation, sway_x, sway_angle)`.
    fn resolve_damped_camera_state(
        &mut self,
        sim_time: f32,
        raw_roll_rad: f32,
        raw_horizon_v: f32,
        raw_agitation: f32,
        raw_sway: (f32, f32),
    ) -> (f32, f32, f32, f32, f32, f32) {
        let target_roll: f32 = if raw_roll_rad.is_finite() {
            raw_roll_rad
        } else {
            0.0
        };
        let target_horizon: f32 = raw_horizon_v.clamp(0.46, 0.62);
        let target_agitation: f32 = raw_agitation.clamp(1.0, 2.45);
        let (target_sway_x, target_sway_angle): (f32, f32) = raw_sway;
        if !self.get_cam_initialized() || sim_time < self.get_cam_last_sim_time() - 0.05 {
            self.set_cam_initialized(true);
            self.set_cam_last_sim_time(sim_time);
            self.set_cam_roll_rad(target_roll);
            self.set_cam_horizon_v(target_horizon);
            self.set_cam_agitation(target_agitation);
            self.set_cam_sway_x(target_sway_x);
            self.set_cam_sway_angle(target_sway_angle);
        } else {
            let dt: f32 = (sim_time - self.get_cam_last_sim_time()).clamp(0.0, 0.05);
            if dt > 1.0e-6 {
                let raw_d_roll: f32 = target_roll - self.get_cam_roll_rad();
                let d_roll: f32 = if raw_d_roll.is_finite() {
                    (raw_d_roll + PI).rem_euclid(TAU) - PI
                } else {
                    0.0
                };
                if d_roll.abs() > FLUID_CAM_ROLL_DEADBAND_RAD {
                    let alpha_roll: f32 = 1.0 - (-FLUID_CAM_ROLL_DAMP_HZ * dt).exp();
                    let raw_next_roll: f32 = self.get_cam_roll_rad() + d_roll * alpha_roll;
                    let next_roll: f32 = if raw_next_roll.is_finite() {
                        (raw_next_roll + PI).rem_euclid(TAU) - PI
                    } else {
                        0.0
                    };
                    self.set_cam_roll_rad(next_roll);
                }
                let alpha_horizon: f32 = 1.0 - (-FLUID_CAM_HORIZON_DAMP_HZ * dt).exp();
                let next_horizon: f32 = self.get_cam_horizon_v()
                    + (target_horizon - self.get_cam_horizon_v()) * alpha_horizon;
                self.set_cam_horizon_v(next_horizon.clamp(0.46, 0.62));
                let curr_agit: f32 = self.get_cam_agitation();
                let agit_hz: f32 = if target_agitation >= curr_agit {
                    FLUID_CAM_AGITATION_DAMP_HZ * 1.85
                } else {
                    0.55
                };
                let alpha_agit: f32 = 1.0 - (-agit_hz * dt).exp();
                let next_agit: f32 = curr_agit + (target_agitation - curr_agit) * alpha_agit;
                self.set_cam_agitation(next_agit.clamp(1.0, 2.45));
                let alpha_boat: f32 = 1.0 - (-FLUID_CAM_BOAT_SWAY_DAMP_HZ * dt).exp();
                let next_sway_x: f32 =
                    self.get_cam_sway_x() + (target_sway_x - self.get_cam_sway_x()) * alpha_boat;
                let next_sway_angle: f32 = self.get_cam_sway_angle()
                    + (target_sway_angle - self.get_cam_sway_angle()) * alpha_boat;
                self.set_cam_sway_x(next_sway_x);
                self.set_cam_sway_angle(next_sway_angle);
                self.set_cam_last_sim_time(sim_time);
            }
        }
        let (roll_sin, roll_cos): (f32, f32) = self.get_cam_roll_rad().sin_cos();
        (
            roll_cos,
            roll_sin,
            self.get_cam_horizon_v(),
            self.get_cam_agitation(),
            self.get_cam_sway_x(),
            self.get_cam_sway_angle(),
        )
    }

    /// Projects a single world-space origami boat vertex onto rolled viewport pixel space `(sx, sy, depth)`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space vertex position `[wx, wy, wz]`.
    /// - `(f32, f32)` - Camera horizon roll `(roll_cos, roll_sin)`.
    /// - `(f32, f32, f32, f32)` - Viewport metrics `(aspect, horizon_v, out_w_f, out_h_f)`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32)` - Projected screen `(sx, sy_px, camera_depth)`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    fn project_boat_point(
        world: [f32; 3],
        roll_cs: (f32, f32),
        viewport: (f32, f32, f32, f32),
    ) -> (f32, f32, f32) {
        let (roll_cos, roll_sin): (f32, f32) = roll_cs;
        let (aspect, horizon_v, out_w_f, out_h_f): (f32, f32, f32, f32) = viewport;
        let cz: f32 = world[2].max(0.35);
        let rx_p: f32 = world[0] * (OCEAN_CAMERA_FOCAL / cz);
        let ry_p: f32 = (world[1] - OCEAN_CAMERA_HEIGHT_M) * (OCEAN_CAMERA_FOCAL / cz);
        let raw_dx: f32 = rx_p * roll_cos - ry_p * roll_sin;
        let raw_dy: f32 = rx_p * roll_sin + ry_p * roll_cos;
        let sx: f32 = (0.5 + raw_dx / (2.0 * aspect)) * out_w_f;
        let sy_px: f32 = (horizon_v - raw_dy * 0.5) * out_h_f;
        (sx, sy_px, cz)
    }

    /// Projects the 3D origami paper boat onto viewport coordinates `(out_w, out_h)` with live 4-point wave-coupled buoyancy heave, pitch, roll, backlit paper translucency, and camera roll alignment.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize)` - Output viewport `(out_w, out_h)` in pixels.
    /// - `(f32, f32, f32)` - `(sim_time, wave_agitation, horizon_v)`.
    /// - `(f32, f32)` - Active camera horizon `(roll_cos, roll_sin)`.
    /// - `[f32; 3]` - Normalized 3D sun direction `[lx, ly, lz]`.
    /// - `(f32, f32)` - Optional PBF sway `(sway_x, sway_angle)` derived from the buoyant body and tilt.
    /// - `&[f32; 8]` - Precomputed temporal wave phases `sim_time * speed[i]`.
    ///
    /// # Returns
    ///
    /// - `([f32; 5], [f32; 4], [ProjectedBoatTri; BOAT_TRI_COUNT])` - `([boat_sx, boat_wl_y, boat_wx, boat_wz, yaw_rad], boat_bbox, projected_tris)`.
    fn project_origami_boat(
        dims: (usize, usize),
        ocean_state: (f32, f32, f32),
        roll_cs: (f32, f32),
        sun_dir: [f32; 3],
        sway: (f32, f32),
        wave_phases: &[f32; 8],
    ) -> ([f32; 5], [f32; 4], [ProjectedBoatTri; BOAT_TRI_COUNT]) {
        let (out_w, out_h): (usize, usize) = dims;
        let (sim_time, agitation, horizon_v): (f32, f32, f32) = ocean_state;
        let (_roll_cos, roll_sin): (f32, f32) = roll_cs;
        let (sway_x, sway_angle): (f32, f32) = sway;
        let out_w_f: f32 = out_w.max(1) as f32;
        let out_h_f: f32 = out_h.max(1) as f32;
        let aspect: f32 = (out_w_f / out_h_f).max(0.25);
        let boat_z: f32 = OCEAN_BOAT_WORLD_Z;
        let roll_abs: f32 = roll_sin.abs();
        let roll_pos_fit: f32 = 1.0 - 0.56 * roll_abs;
        let roll_scale_fit: f32 = 1.0 - 0.22 * roll_abs;
        let boat_x: f32 = (1.44 * (aspect / 1.33).clamp(0.42, 1.25)) * roll_pos_fit + sway_x * 0.45;
        let boat_scale: f32 = 1.06 * (aspect / 1.33).clamp(0.70, 1.06) * roll_scale_fit;
        let yaw_rad: f32 =
            -(FRAC_PI_3 * 0.325) + (sim_time * 0.24).sin() * 0.020 + sway_angle * 0.12;
        let (sy, cy): (f32, f32) = yaw_rad.sin_cos();
        let half_len: f32 = 1.15 * boat_scale;
        let half_beam: f32 = 0.45 * boat_scale;
        let bow_h: f32 = eval_ocean_waves(
            boat_x - half_len * cy,
            boat_z - half_len * sy,
            wave_phases,
            agitation,
            0.01,
            4,
        )[0];
        let stern_h: f32 = eval_ocean_waves(
            boat_x + half_len * cy,
            boat_z + half_len * sy,
            wave_phases,
            agitation,
            0.01,
            4,
        )[0];
        let port_h: f32 = eval_ocean_waves(
            boat_x + half_beam * sy,
            boat_z - half_beam * cy,
            wave_phases,
            agitation,
            0.01,
            4,
        )[0];
        let stbd_h: f32 = eval_ocean_waves(
            boat_x - half_beam * sy,
            boat_z + half_beam * cy,
            wave_phases,
            agitation,
            0.01,
            4,
        )[0];
        let center_h: f32 = eval_ocean_waves(boat_x, boat_z, wave_phases, agitation, 0.01, 4)[0];
        let storm_t: f32 = ((agitation - 1.0) / 0.85).clamp(0.0, 1.0);
        let mean_h: f32 = center_h * 0.36 + (bow_h + stern_h) * 0.18 + (port_h + stbd_h) * 0.14;
        let boat_y: f32 = mean_h * (0.24 + 0.34 * storm_t) + 0.09 + 0.05 * storm_t;
        let length_slope: f32 = (stern_h - bow_h) / (2.0 * half_len).max(0.25);
        let beam_slope: f32 = (stbd_h - port_h) / (2.0 * half_beam).max(0.25);
        let roll_boat: f32 =
            (length_slope.atan() * (0.28 + 0.44 * storm_t) + sway_angle * 0.16).clamp(-0.42, 0.42);
        let pitch_boat: f32 = (-beam_slope.atan() * (0.24 + 0.40 * storm_t)).clamp(-0.36, 0.36);
        let (sr, cr): (f32, f32) = roll_boat.sin_cos();
        let (sp, cp): (f32, f32) = pitch_boat.sin_cos();
        let proj_vp: (f32, f32, f32, f32) = (aspect, horizon_v, out_w_f, out_h_f);
        let mut world_verts: [[f32; 3]; BOAT_VERT_COUNT] = [[0.0; 3]; BOAT_VERT_COUNT];
        let mut screen_verts: [(f32, f32, f32); BOAT_VERT_COUNT] =
            [(0.0, 0.0, 1.0); BOAT_VERT_COUNT];
        for (idx, local) in BOAT_LOCAL_VERTS.iter().enumerate() {
            let lx: f32 = local[0] * boat_scale;
            let ly: f32 = local[1] * boat_scale;
            let lz: f32 = local[2] * boat_scale;
            let x1: f32 = lx * cr - ly * sr;
            let y1: f32 = lx * sr + ly * cr;
            let z1: f32 = lz;
            let y2: f32 = y1 * cp - z1 * sp;
            let z2: f32 = y1 * sp + z1 * cp;
            let x2: f32 = x1;
            let wx: f32 = x2 * cy - z2 * sy + boat_x;
            let wy: f32 = y2 + boat_y;
            let wz: f32 = x2 * sy + z2 * cy + boat_z;
            world_verts[idx] = [wx, wy, wz];
            screen_verts[idx] = Self::project_boat_point([wx, wy, wz], roll_cs, proj_vp);
        }
        let (boat_sx, boat_wl_y, _): (f32, f32, f32) =
            Self::project_boat_point([boat_x, boat_y + 0.04, boat_z], roll_cs, proj_vp);
        let mut projected: [ProjectedBoatTri; BOAT_TRI_COUNT] =
            [ProjectedBoatTri::default(); BOAT_TRI_COUNT];
        let mut min_bx: f32 = out_w_f;
        let mut max_bx: f32 = 0.0;
        let mut min_by: f32 = out_h_f;
        let mut max_by: f32 = 0.0;
        for (tri_slot, &(i0, i1, i2, facet_kind)) in BOAT_TRIANGLES.iter().enumerate() {
            let p0: [f32; 3] = world_verts[i0];
            let p1: [f32; 3] = world_verts[i1];
            let p2: [f32; 3] = world_verts[i2];
            let s0: (f32, f32, f32) = screen_verts[i0];
            let s1: (f32, f32, f32) = screen_verts[i1];
            let s2: (f32, f32, f32) = screen_verts[i2];
            let area: f32 = edge_cross_2d(s0.0, s0.1, s1.0, s1.1, s2.0, s2.1);
            if area.abs() < 0.25 {
                continue;
            }
            let e1x: f32 = p1[0] - p0[0];
            let e1y: f32 = p1[1] - p0[1];
            let e1z: f32 = p1[2] - p0[2];
            let e2x: f32 = p2[0] - p0[0];
            let e2y: f32 = p2[1] - p0[1];
            let e2z: f32 = p2[2] - p0[2];
            let mut nx: f32 = e1y * e2z - e1z * e2y;
            let mut ny: f32 = e1z * e2x - e1x * e2z;
            let mut nz: f32 = e1x * e2y - e1y * e2x;
            let nlen: f32 = (nx * nx + ny * ny + nz * nz).sqrt().max(1.0e-5);
            nx /= nlen;
            ny /= nlen;
            nz /= nlen;
            let cen_x: f32 = (p0[0] + p1[0] + p2[0]) * (1.0 / 3.0);
            let cen_y: f32 = (p0[1] + p1[1] + p2[1]) * (1.0 / 3.0) - OCEAN_CAMERA_HEIGHT_M;
            let cen_z: f32 = (p0[2] + p1[2] + p2[2]) * (1.0 / 3.0);
            let view_dot: f32 = nx * (-cen_x) + ny * (-cen_y) + nz * (-cen_z);
            if view_dot < 0.0 {
                nx = -nx;
                ny = -ny;
                nz = -nz;
            }
            let ndl: f32 = nx * sun_dir[0] + ny * sun_dir[1] + nz * sun_dir[2];
            let diff_sun: f32 = (ndl * 0.68 + 0.32).clamp(0.10, 1.0);
            let back_trans: f32 = (-ndl).max(0.0);
            let is_thin_sail: bool = facet_kind == 2 || facet_kind == 5;
            let sss_gain: f32 = if is_thin_sail { 1.12 } else { 0.48 };
            let paper_sss: f32 = (0.20 + 0.80 * back_trans) * back_trans * sss_gain;
            let sky_hemi: f32 = (ny * 0.5 + 0.5).clamp(0.0, 1.0);
            let facet_shade: f32 = match facet_kind {
                0 => 1.02,
                1 => 0.92,
                2 => 1.00,
                3 => 0.44,
                4 => 0.74,
                5 => 0.84,
                6 => 0.82,
                _ => 0.90,
            };
            let sun_r: f32 = 1.00 * diff_sun + paper_sss * 1.42;
            let sun_g: f32 = 0.88 * diff_sun + paper_sss * 0.92;
            let sun_b: f32 = 0.72 * diff_sun + paper_sss * 0.38;
            let amb_r: f32 = 0.16 + 0.10 * sky_hemi;
            let amb_g: f32 = 0.22 + 0.13 * sky_hemi;
            let amb_b: f32 = 0.32 + 0.18 * sky_hemi;
            let base_rgb: [f32; 3] = [
                (0.96 * (sun_r * 0.84 + amb_r * 0.34)) * facet_shade,
                (0.93 * (sun_g * 0.84 + amb_g * 0.34)) * facet_shade,
                (0.89 * (sun_b * 0.84 + amb_b * 0.34)) * facet_shade,
            ];
            let t_min_x: f32 = s0.0.min(s1.0).min(s2.0);
            let t_max_x: f32 = s0.0.max(s1.0).max(s2.0);
            let t_min_y: f32 = s0.1.min(s1.1).min(s2.1);
            let t_max_y: f32 = s0.1.max(s1.1).max(s2.1);
            min_bx = min_bx.min(t_min_x);
            max_bx = max_bx.max(t_max_x);
            min_by = min_by.min(t_min_y);
            max_by = max_by.max(t_max_y);
            let inv_e0: f32 = 1.0 / (s2.0 - s1.0).hypot(s2.1 - s1.1).max(1.0e-4);
            let inv_e1: f32 = 1.0 / (s0.0 - s2.0).hypot(s0.1 - s2.1).max(1.0e-4);
            let inv_e2: f32 = 1.0 / (s1.0 - s0.0).hypot(s1.1 - s0.1).max(1.0e-4);
            projected[tri_slot] = ProjectedBoatTri {
                sx: [s0.0, s1.0, s2.0],
                sy: [s0.1, s1.1, s2.1],
                depth: [s0.2, s1.2, s2.2],
                local_y: [p0[1] - boat_y, p1[1] - boat_y, p2[1] - boat_y],
                inv_area: 1.0 / area,
                edge_inv_len: [inv_e0, inv_e1, inv_e2],
                area_sign: if area >= 0.0 { 1.0 } else { -1.0 },
                base_rgb,
                bbox: [t_min_x, t_max_x, t_min_y, t_max_y],
                facet_kind,
                valid: true,
            };
        }
        (
            [boat_sx, boat_wl_y, boat_x, boat_z, yaw_rad],
            [min_bx, max_bx, min_by, max_by],
            projected,
        )
    }

    /// Projects the floating 3D red-and-white coastal navigation marker buoy bobbing on mid-left ocean swells with directional sunlight and warm beacon glow.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize)` - Output dimensions `(out_w, out_h)` in pixels.
    /// - `(f32, f32, f32)` - Ocean state `(sim_time, agitation, horizon_v)`.
    /// - `(f32, f32)` - Horizon roll `(roll_cos, roll_sin)`.
    /// - `[f32; 3]` - Normalized 3D sun direction vector `[lx, ly, lz]`.
    /// - `&[f32; 8]` - Precomputed temporal wave phase offsets.
    ///
    /// # Returns
    ///
    /// - `([f32; 4], [ProjectedBoatTri; BUOY_TRI_COUNT])` - `(buoy_bbox, projected_buoy_tris)`.
    fn project_coastal_buoy(
        dims: (usize, usize),
        ocean_state: (f32, f32, f32),
        roll_cs: (f32, f32),
        sun_dir: [f32; 3],
        wave_phases: &[f32; 8],
    ) -> ([f32; 4], [ProjectedBoatTri; BUOY_TRI_COUNT]) {
        let (out_w, out_h): (usize, usize) = dims;
        let (sim_time, agitation, horizon_v): (f32, f32, f32) = ocean_state;
        let (_roll_cos, roll_sin): (f32, f32) = roll_cs;
        let out_w_f: f32 = out_w.max(1) as f32;
        let out_h_f: f32 = out_h.max(1) as f32;
        let aspect: f32 = (out_w_f / out_h_f).max(0.25);
        let buoy_z: f32 = OCEAN_BUOY_WORLD_Z;
        let roll_pos_fit: f32 = 1.0 - 0.50 * roll_sin.abs();
        let buoy_x: f32 = -0.39 * aspect * buoy_z * roll_pos_fit;
        let buoy_scale: f32 = 0.88 * (aspect / 1.33).clamp(0.72, 1.08);
        let wave_at_buoy: [f32; 4] =
            eval_ocean_waves(buoy_x, buoy_z, wave_phases, agitation, 0.02, 4);
        let storm_b: f32 = ((agitation - 1.0) / 0.85).clamp(0.0, 1.0);
        let pf_buoy: f32 = (1.0 - fluid_smoothstep(5.0, 24.0, buoy_z)) * (0.12 + 0.56 * storm_b);
        let buoy_y: f32 = wave_at_buoy[0] * pf_buoy * 0.88 - 0.04;
        let yaw_rad: f32 = 0.42 + (sim_time * 0.31).sin() * 0.14;
        let roll_buoy: f32 = (wave_at_buoy[1] * (0.52 + 0.34 * storm_b)
            + (sim_time * 1.15).sin() * (0.05 + 0.07 * storm_b))
            .clamp(-0.46, 0.46);
        let pitch_buoy: f32 = (-wave_at_buoy[2] * (0.48 + 0.32 * storm_b)
            + (sim_time * 0.92).cos() * (0.04 + 0.06 * storm_b))
            .clamp(-0.42, 0.42);
        let (sy, cy): (f32, f32) = yaw_rad.sin_cos();
        let (sr, cr): (f32, f32) = roll_buoy.sin_cos();
        let (sp, cp): (f32, f32) = pitch_buoy.sin_cos();
        let proj_vp: (f32, f32, f32, f32) = (aspect, horizon_v, out_w_f, out_h_f);
        let mut world_verts: [[f32; 3]; BUOY_VERT_COUNT] = [[0.0; 3]; BUOY_VERT_COUNT];
        let mut screen_verts: [(f32, f32, f32); BUOY_VERT_COUNT] =
            [(0.0, 0.0, 1.0); BUOY_VERT_COUNT];
        for (idx, local) in BUOY_LOCAL_VERTS.iter().enumerate() {
            let lx: f32 = local[0] * buoy_scale;
            let ly: f32 = local[1] * buoy_scale;
            let lz: f32 = local[2] * buoy_scale;
            let x1: f32 = lx * cr - ly * sr;
            let y1: f32 = lx * sr + ly * cr;
            let z1: f32 = lz;
            let y2: f32 = y1 * cp - z1 * sp;
            let z2: f32 = y1 * sp + z1 * cp;
            let x2: f32 = x1;
            let wx: f32 = x2 * cy - z2 * sy + buoy_x;
            let wy: f32 = y2 + buoy_y;
            let wz: f32 = x2 * sy + z2 * cy + buoy_z;
            world_verts[idx] = [wx, wy, wz];
            screen_verts[idx] = Self::project_boat_point([wx, wy, wz], roll_cs, proj_vp);
        }
        let beacon_pulse: f32 = 0.72 + 0.28 * (sim_time * 2.4).sin().max(0.0);
        let mut projected: [ProjectedBoatTri; BUOY_TRI_COUNT] =
            [ProjectedBoatTri::default(); BUOY_TRI_COUNT];
        let mut min_bx: f32 = out_w_f;
        let mut max_bx: f32 = 0.0;
        let mut min_by: f32 = out_h_f;
        let mut max_by: f32 = 0.0;
        for (tri_slot, &(i0, i1, i2, part_kind)) in BUOY_TRIANGLES.iter().enumerate() {
            let p0: [f32; 3] = world_verts[i0];
            let p1: [f32; 3] = world_verts[i1];
            let p2: [f32; 3] = world_verts[i2];
            let s0: (f32, f32, f32) = screen_verts[i0];
            let s1: (f32, f32, f32) = screen_verts[i1];
            let s2: (f32, f32, f32) = screen_verts[i2];
            let area: f32 = edge_cross_2d(s0.0, s0.1, s1.0, s1.1, s2.0, s2.1);
            if area.abs() < 0.15 {
                continue;
            }
            let e1x: f32 = p1[0] - p0[0];
            let e1y: f32 = p1[1] - p0[1];
            let e1z: f32 = p1[2] - p0[2];
            let e2x: f32 = p2[0] - p0[0];
            let e2y: f32 = p2[1] - p0[1];
            let e2z: f32 = p2[2] - p0[2];
            let mut nx: f32 = e1y * e2z - e1z * e2y;
            let mut ny: f32 = e1z * e2x - e1x * e2z;
            let mut nz: f32 = e1x * e2y - e1y * e2x;
            let nlen: f32 = (nx * nx + ny * ny + nz * nz).sqrt().max(1.0e-5);
            nx /= nlen;
            ny /= nlen;
            nz /= nlen;
            let cen_x: f32 = (p0[0] + p1[0] + p2[0]) * (1.0 / 3.0);
            let cen_y: f32 = (p0[1] + p1[1] + p2[1]) * (1.0 / 3.0) - OCEAN_CAMERA_HEIGHT_M;
            let cen_z: f32 = (p0[2] + p1[2] + p2[2]) * (1.0 / 3.0);
            let view_dot: f32 = nx * (-cen_x) + ny * (-cen_y) + nz * (-cen_z);
            if view_dot < 0.0 {
                nx = -nx;
                ny = -ny;
                nz = -nz;
            }
            let ndl: f32 = (nx * sun_dir[0] + ny * sun_dir[1] + nz * sun_dir[2]).clamp(-1.0, 1.0);
            let sun_w: f32 = (ndl * 0.72 + 0.28).clamp(0.14, 1.0);
            let sky_hemi: f32 = (ny * 0.5 + 0.5).clamp(0.0, 1.0);
            let avg_local_y: f32 = (p0[1] + p1[1] + p2[1]) * (1.0 / 3.0) - buoy_y;
            let wet_buoy: f32 = 1.0 - fluid_smoothstep(-0.05, 0.26, avg_local_y);
            let wet_mul: f32 = 1.0 - 0.48 * wet_buoy;
            let (albedo_r, albedo_g, albedo_b, emit_r, emit_g, emit_b): (
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
            ) = match part_kind {
                10 => (0.64, 0.14, 0.11, 0.0, 0.0, 0.0),
                11 => (0.82, 0.81, 0.78, 0.0, 0.0, 0.0),
                12 => (0.20, 0.24, 0.29, 0.0, 0.0, 0.0),
                _ => (
                    0.96,
                    0.74,
                    0.28,
                    0.52 * beacon_pulse,
                    0.34 * beacon_pulse,
                    0.09 * beacon_pulse,
                ),
            };
            let base_rgb: [f32; 3] = [
                albedo_r * (0.94 * sun_w + 0.18 + 0.09 * sky_hemi) * wet_mul + emit_r,
                albedo_g * (0.88 * sun_w + 0.22 + 0.11 * sky_hemi) * wet_mul + emit_g,
                albedo_b * (0.80 * sun_w + 0.28 + 0.15 * sky_hemi) * wet_mul + emit_b,
            ];
            let t_min_x: f32 = s0.0.min(s1.0).min(s2.0);
            let t_max_x: f32 = s0.0.max(s1.0).max(s2.0);
            let t_min_y: f32 = s0.1.min(s1.1).min(s2.1);
            let t_max_y: f32 = s0.1.max(s1.1).max(s2.1);
            min_bx = min_bx.min(t_min_x);
            max_bx = max_bx.max(t_max_x);
            min_by = min_by.min(t_min_y);
            max_by = max_by.max(t_max_y);
            let inv_e0: f32 = 1.0 / (s2.0 - s1.0).hypot(s2.1 - s1.1).max(1.0e-4);
            let inv_e1: f32 = 1.0 / (s0.0 - s2.0).hypot(s0.1 - s2.1).max(1.0e-4);
            let inv_e2: f32 = 1.0 / (s1.0 - s0.0).hypot(s1.1 - s0.1).max(1.0e-4);
            projected[tri_slot] = ProjectedBoatTri {
                sx: [s0.0, s1.0, s2.0],
                sy: [s0.1, s1.1, s2.1],
                depth: [s0.2, s1.2, s2.2],
                local_y: [p0[1], p1[1], p2[1]],
                inv_area: 1.0 / area,
                edge_inv_len: [inv_e0, inv_e1, inv_e2],
                area_sign: if area >= 0.0 { 1.0 } else { -1.0 },
                base_rgb,
                bbox: [t_min_x, t_max_x, t_min_y, t_max_y],
                facet_kind: part_kind,
                valid: true,
            };
        }
        ([min_bx, max_bx, min_by, max_by], projected)
    }

    /// Appends projected 3D maritime triangles into `out_verts` using exact perspective-correct hardware depth encoding `[ndc_x, ndc_y, ndc_z_01, depth_m]`.
    ///
    /// # Arguments
    ///
    /// - `&[ProjectedBoatTri]` - Projected maritime triangle slice.
    /// - `(f32, f32)` - Output framebuffer dimensions `(out_w_f, out_h_f)` in pixels.
    /// - `&[u8]` - Precomputed ACES filmic tone-mapping LUT.
    /// - `&mut Vec<GpuOceanBoatVertex>` - Destination GPU vertex buffer.
    fn append_projected_tris_to_gpu(
        tris: &[ProjectedBoatTri],
        dims: (f32, f32),
        aces_slice: &[u8],
        out_verts: &mut Vec<GpuOceanBoatVertex>,
    ) {
        let (out_w_f, out_h_f): (f32, f32) = dims;
        let depth_scale: f32 = BOAT_DEPTH_FAR_M / (BOAT_DEPTH_FAR_M - BOAT_DEPTH_NEAR_M);
        for tri in tris.iter() {
            if !tri.get_valid() {
                continue;
            }
            let sx_arr: [f32; 3] = tri.get_sx();
            let sy_arr: [f32; 3] = tri.get_sy();
            let depth_arr: [f32; 3] = tri.get_depth();
            let local_y_arr: [f32; 3] = tri.get_local_y();
            let base_rgb: [f32; 3] = tri.get_base_rgb();
            for corner in 0..3 {
                let wet_band: f32 =
                    1.0 - fluid_smoothstep(0.10, 0.23, (local_y_arr[corner] + 0.03).max(0.0));
                let col_r: f32 = f32::from(lut_aces_to_u8(
                    aces_slice,
                    base_rgb[0] * (1.0 - 0.62 * wet_band) + 0.012 * wet_band,
                )) / 255.0;
                let col_g: f32 = f32::from(lut_aces_to_u8(
                    aces_slice,
                    base_rgb[1] * (1.0 - 0.64 * wet_band) + 0.014 * wet_band,
                )) / 255.0;
                let col_b: f32 = f32::from(lut_aces_to_u8(
                    aces_slice,
                    base_rgb[2] * (1.0 - 0.66 * wet_band) + 0.016 * wet_band,
                )) / 255.0;
                let ndc_x: f32 = (sx_arr[corner] / out_w_f) * 2.0 - 1.0;
                let ndc_y: f32 = 1.0 - (sy_arr[corner] / out_h_f) * 2.0;
                let depth_m: f32 = depth_arr[corner].max(BOAT_DEPTH_NEAR_M);
                let cavity_bias: f32 = if tri.get_facet_kind() == 3 {
                    0.0004
                } else {
                    0.0
                };
                let ndc_z: f32 = (depth_scale * (1.0 - BOAT_DEPTH_NEAR_M / depth_m) + cavity_bias)
                    .clamp(0.001, 0.999);
                out_verts.push(GpuOceanBoatVertex::new(
                    [ndc_x, ndc_y, ndc_z, depth_m],
                    [col_r, col_g, col_b, 1.0],
                ));
            }
        }
    }

    /// Renders `snapshot` directly into an existing RGBA8 byte buffer `rgba_out` sized `(width, height)` with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&FluidSimSnapshot` - Interpolated simulation snapshot.
    /// - `u32` - Output width in pixels.
    /// - `u32` - Output height in pixels.
    /// - `&mut Vec<u8>` - Destination RGBA8 byte buffer resized only if needed.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Actual rendered `(width, height)` dimensions.
    pub fn render_snapshot_into_vec(
        &mut self,
        snapshot: &FluidSimSnapshot,
        width: u32,
        height: u32,
        rgba_out: &mut Vec<u8>,
    ) -> (u32, u32) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        let (out_w, out_h): (usize, usize) = {
            let clamped_w: u32 = width.clamp(32, 4096);
            let clamped_h: u32 = height.clamp(32, 4096);
            if clamped_w > 320 || clamped_h > 180 {
                let fit: f32 = (320.0 / (clamped_w as f32))
                    .min(180.0 / (clamped_h as f32))
                    .min(1.0);
                (
                    ((clamped_w as f32) * fit).round().clamp(32.0, 320.0) as usize,
                    ((clamped_h as f32) * fit).round().clamp(32.0, 180.0) as usize,
                )
            } else {
                (clamped_w as usize, clamped_h as usize)
            }
        };
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        let (out_w, out_h): (usize, usize) = (
            width.clamp(32, 4096) as usize,
            height.clamp(32, 4096) as usize,
        );
        let needed: usize = out_w * out_h * 4;
        if rgba_out.len() != needed {
            rgba_out.resize(needed, 255);
        }
        let fw: usize = (out_w / 6).clamp(FLUID_FIELD_MIN_DIM, FLUID_FIELD_MAX_W);
        let fh: usize = (out_h / 6).clamp(FLUID_FIELD_MIN_DIM, FLUID_FIELD_MAX_H);
        let bloom_w: usize = out_w.div_ceil(4);
        let bloom_h: usize = out_h.div_ceil(4);
        self.ensure_buffers(fw, fh, out_w, out_h);
        let (raw_agitation, fill_shift, has_active_wake, _): (f32, f32, bool, bool) =
            self.build_wake_fields(snapshot);
        let raw_gx: f32 = snapshot.get_gravity_x();
        let raw_gy: f32 = snapshot.get_gravity_y();
        let gx: f32 = if raw_gx.is_finite() { raw_gx } else { 0.0 };
        let gy: f32 = if raw_gy.is_finite() { raw_gy } else { 9.81 };
        let g_mag: f32 = gx.hypot(gy);
        let raw_roll_rad: f32 = if g_mag > 0.25 { gx.atan2(gy) } else { 0.0 };
        let sun_len: f32 = (OCEAN_SUN_RAW_X * OCEAN_SUN_RAW_X
            + OCEAN_SUN_RAW_Y * OCEAN_SUN_RAW_Y
            + OCEAN_SUN_RAW_Z * OCEAN_SUN_RAW_Z)
            .sqrt();
        let sun_dir: [f32; 3] = [
            OCEAN_SUN_RAW_X / sun_len,
            OCEAN_SUN_RAW_Y / sun_len,
            OCEAN_SUN_RAW_Z / sun_len,
        ];
        let raw_sim_time: f32 = snapshot.get_sim_time_secs();
        let sim_time: f32 = if raw_sim_time.is_finite() {
            raw_sim_time
        } else {
            0.0
        };
        self.ensure_sky_luts(sun_dir, sim_time);
        let mut wave_time_phases: [f32; 8] = [0.0; 8];
        let tau: f32 = PI * 2.0;
        let inv_tau: f32 = 1.0 / tau;
        for (slot, wave) in OCEAN_WAVE_SPECTRUM.iter().enumerate() {
            wave_time_phases[slot] = ((sim_time * wave[4]) * inv_tau).fract() * tau;
        }
        let raw_horizon_v: f32 = (OCEAN_HORIZON_V + fill_shift).clamp(0.46, 0.62);
        let raw_sway: (f32, f32) = if snapshot.get_buoyant_body_count() > 0 {
            let lead: BuoyantBody = snapshot.get_buoyant_bodies()[0];
            let vw: f32 = snapshot.get_vessel_width_m().max(1.0e-4);
            (
                (lead.get_x() / vw - 0.5) * 1.4,
                lead.get_angle().clamp(-0.6, 0.6),
            )
        } else {
            (0.0, 0.0)
        };
        let (roll_cos, roll_sin, horizon_v, agitation, sway_x, sway_angle): (
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = self.resolve_damped_camera_state(
            sim_time,
            raw_roll_rad,
            raw_horizon_v,
            raw_agitation,
            raw_sway,
        );
        let (boat_pose, boat_bbox, boat_tris): (
            [f32; 5],
            [f32; 4],
            [ProjectedBoatTri; BOAT_TRI_COUNT],
        ) = Self::project_origami_boat(
            (out_w, out_h),
            (sim_time, agitation, horizon_v),
            (roll_cos, roll_sin),
            sun_dir,
            (sway_x, sway_angle),
            &wave_time_phases,
        );
        let (boat_yaw_sin, boat_yaw_cos): (f32, f32) = boat_pose[4].sin_cos();
        let (buoy_bbox, buoy_tris): ([f32; 4], [ProjectedBoatTri; BUOY_TRI_COUNT]) =
            Self::project_coastal_buoy(
                (out_w, out_h),
                (sim_time, agitation, horizon_v),
                (roll_cos, roll_sin),
                sun_dir,
                &wave_time_phases,
            );
        let params: OceanShadeParams = OceanShadeParams {
            out_w,
            out_h,
            field_w: fw,
            field_h: fh,
            sim_time,
            wave_agitation: agitation,
            horizon_v,
            roll_cos,
            roll_sin,
            sun_dir,
            boat_screen_x: boat_pose[0],
            boat_waterline_y: boat_pose[1],
            boat_world_x: boat_pose[2],
            boat_world_z: boat_pose[3],
            boat_yaw_cos,
            boat_yaw_sin,
            boat_bbox,
            boat_tris,
            buoy_bbox,
            buoy_tris,
            wave_time_phases,
            has_active_wake,
        };
        let Self {
            flow_u,
            flow_v,
            foam,
            hdr_rgb,
            bloom_a,
            bloom_b,
            sky_lut,
            refl_lut,
            aces_lut,
            ..
        } = self;
        let wake: FluidWakeViews<'_> = FluidWakeViews {
            flow_u: flow_u.as_slice(),
            flow_v: flow_v.as_slice(),
            foam: foam.as_slice(),
            sky_lut: sky_lut.as_slice(),
            refl_lut: refl_lut.as_slice(),
        };
        let hdr_ptr: RawAddr = RawAddr::from_mut_ptr(hdr_rgb.as_mut_ptr());
        let bloom_ptr: RawAddr = RawAddr::from_mut_ptr(bloom_a.as_mut_ptr());
        let hdr_stride: usize = out_w * 3;
        parallel_for_ranges(out_h, FLUID_RENDER_BAND_ROWS, |r0: usize, r1: usize| {
            let hdr_base: *mut f32 = hdr_ptr.as_mut_ptr::<f32>();
            let bloom_base: *mut [f32; 3] = bloom_ptr.as_mut_ptr::<[f32; 3]>();
            for rev_y in r0..r1 {
                let pos_y: usize = out_h - 1 - rev_y;
                // SAFETY: `parallel_for_ranges` partitions `[0, out_h)` into disjoint scanlines within `hdr_rgb`.
                let hdr_row: &mut [f32] =
                    unsafe { from_raw_parts_mut(hdr_base.add(pos_y * hdr_stride), hdr_stride) };
                let bloom_row: Option<&mut [[f32; 3]]> = if (pos_y & 3) == 0 {
                    let by: usize = pos_y >> 2;
                    if by < bloom_h {
                        // SAFETY: `(pos_y & 3) == 0` maps each bloom row index `by` uniquely to a single scanline `pos_y`.
                        Some(unsafe { from_raw_parts_mut(bloom_base.add(by * bloom_w), bloom_w) })
                    } else {
                        None
                    }
                } else {
                    None
                };
                shade_ocean_scanline(&params, &wake, pos_y, hdr_row, bloom_row);
            }
        });
        blur_ocean_bloom(
            bloom_w,
            bloom_h,
            bloom_a.as_mut_slice(),
            bloom_b.as_mut_slice(),
        );
        let hdr_slice: &[f32] = hdr_rgb.as_slice();
        let bloom_slice: &[[f32; 3]] = bloom_a.as_slice();
        let aces_slice: &[u8] = aces_lut.as_slice();
        let rgba_ptr: RawAddr = RawAddr::from_mut_ptr(rgba_out.as_mut_ptr());
        let rgba_stride: usize = out_w * 4;
        parallel_for_ranges(out_h, 16, |y0: usize, y1: usize| {
            let rgba_base: *mut u8 = rgba_ptr.as_mut_ptr::<u8>();
            for pos_y in y0..y1 {
                let hdr_row: &[f32] = &hdr_slice[(pos_y * hdr_stride)..((pos_y + 1) * hdr_stride)];
                // SAFETY: `parallel_for_ranges` partitions `[0, out_h)` into disjoint RGBA8 scanlines.
                let rgba_row: &mut [u8] =
                    unsafe { from_raw_parts_mut(rgba_base.add(pos_y * rgba_stride), rgba_stride) };
                tonemap_ocean_scanline(
                    (out_w, out_h, bloom_w, bloom_h),
                    pos_y,
                    hdr_row,
                    bloom_slice,
                    aces_slice,
                    rgba_row,
                );
            }
        });
        self.set_last_width(out_w as u32);
        self.set_last_height(out_h as u32);
        (out_w as u32, out_h as u32)
    }

    /// Renders `snapshot` directly into a bounded zero-allocation `RenderBufferPool` slot tagged with `fence_id`.
    ///
    /// # Arguments
    ///
    /// - `&FluidSimSnapshot` - Interpolated simulation snapshot.
    /// - `u32` - Target viewport width in logical pixels.
    /// - `u32` - Target viewport height in logical pixels.
    /// - `&RenderBufferPool` - Bounded RGBA8 frame buffer pool.
    /// - `u64` - Fence identifier guarding slot reclamation.
    ///
    /// # Returns
    ///
    /// - `Option<PooledFrameLease>` - Rendered zero-copy frame lease, or `None` if all bounded pool slots are in flight.
    #[must_use]
    pub fn render_snapshot_into_pool(
        &mut self,
        snapshot: &FluidSimSnapshot,
        viewport_w: u32,
        viewport_h: u32,
        pool: &RenderBufferPool,
        fence_id: u64,
    ) -> Option<PooledFrameLease> {
        let (rw, rh): (u32, u32) = Self::resolve_render_dimensions(viewport_w, viewport_h);
        let mut lease: PooledFrameLease = pool.acquire(rw, rh, fence_id)?;
        let (aw, ah): (u32, u32) =
            self.render_snapshot_into_vec(snapshot, rw, rh, lease.get_mut_pixels());
        lease.set_dimensions(aw, ah);
        Some(lease)
    }

    /// Populates `out` with a hardware GPU ocean and origami boat scene pass using persistent `wake_rgba8` and stack-sorted boat triangles with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid optical renderer.
    /// - `&FluidSimSnapshot` - Interpolated PBF simulation snapshot.
    /// - `u32` - Target physical surface width in pixels.
    /// - `u32` - Target physical surface height in pixels.
    /// - `&mut GpuOceanScenePass` - Recycled destination GPU ocean scene pass populated in-place.
    pub fn build_gpu_ocean_pass_into(
        &mut self,
        snapshot: &FluidSimSnapshot,
        width: u32,
        height: u32,
        out: &mut GpuOceanScenePass,
    ) {
        let out_w: u32 = width.clamp(FLUID_RENDER_MIN_DIM, FLUID_RENDER_MAX_DIM);
        let out_h: u32 = height.clamp(FLUID_RENDER_MIN_DIM, FLUID_RENDER_MAX_DIM);
        let fw: usize = 96;
        let fh: usize = 72;
        let field_len: usize = fw * fh;
        let wake_byte_len: usize = field_len * 4;
        self.set_field_w(fw);
        self.set_field_h(fh);
        {
            let Self {
                flow_u,
                flow_v,
                foam,
                wake_tmp,
                wake_rgba8,
                ..
            } = self;
            if flow_u.len() != field_len {
                flow_u.resize(field_len, 0.0);
                flow_v.resize(field_len, 0.0);
                foam.resize(field_len, 0.0);
                wake_tmp.resize(field_len, 0.0);
            }
            if wake_rgba8.len() != wake_byte_len {
                wake_rgba8.resize(wake_byte_len, 0);
                self.set_wake_neutral_ready(false);
            }
        }
        let (raw_agitation, fill_shift, has_active_wake, wake_rebuilt): (f32, f32, bool, bool) =
            self.build_wake_fields(snapshot);
        let gx: f32 = snapshot.get_gravity_x();
        let gy: f32 = snapshot.get_gravity_y();
        let g_mag: f32 = gx.hypot(gy);
        let raw_roll_rad: f32 = if g_mag > 0.25 { gx.atan2(gy) } else { 0.0 };
        let sun_len: f32 = (OCEAN_SUN_RAW_X * OCEAN_SUN_RAW_X
            + OCEAN_SUN_RAW_Y * OCEAN_SUN_RAW_Y
            + OCEAN_SUN_RAW_Z * OCEAN_SUN_RAW_Z)
            .sqrt();
        let sun_dir: [f32; 3] = [
            OCEAN_SUN_RAW_X / sun_len,
            OCEAN_SUN_RAW_Y / sun_len,
            OCEAN_SUN_RAW_Z / sun_len,
        ];
        let sim_time: f32 = snapshot.get_sim_time_secs();
        let mut wave_time_phases: [f32; 8] = [0.0; 8];
        let tau: f32 = PI * 2.0;
        let inv_tau: f32 = 1.0 / tau;
        for (slot, wave) in OCEAN_WAVE_SPECTRUM.iter().enumerate() {
            wave_time_phases[slot] = ((sim_time * wave[4]) * inv_tau).fract() * tau;
        }
        let raw_horizon_v: f32 = (OCEAN_HORIZON_V + fill_shift).clamp(0.46, 0.62);
        let raw_sway: (f32, f32) = if snapshot.get_buoyant_body_count() > 0 {
            let lead: BuoyantBody = snapshot.get_buoyant_bodies()[0];
            let vw: f32 = snapshot.get_vessel_width_m().max(1.0e-4);
            (
                (lead.get_x() / vw - 0.5) * 1.4,
                lead.get_angle().clamp(-0.6, 0.6),
            )
        } else {
            (0.0, 0.0)
        };
        let (roll_cos, roll_sin, horizon_v, agitation, sway_x, sway_angle): (
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = self.resolve_damped_camera_state(
            sim_time,
            raw_roll_rad,
            raw_horizon_v,
            raw_agitation,
            raw_sway,
        );
        let (boat_pose, _, boat_tris): ([f32; 5], [f32; 4], [ProjectedBoatTri; BOAT_TRI_COUNT]) =
            Self::project_origami_boat(
                (out_w as usize, out_h as usize),
                (sim_time, agitation, horizon_v),
                (roll_cos, roll_sin),
                sun_dir,
                (sway_x, sway_angle),
                &wave_time_phases,
            );
        let boat_sx: f32 = boat_pose[0];
        let boat_wl_y: f32 = boat_pose[1];
        let (_, buoy_tris): ([f32; 4], [ProjectedBoatTri; BUOY_TRI_COUNT]) =
            Self::project_coastal_buoy(
                (out_w as usize, out_h as usize),
                (sim_time, agitation, horizon_v),
                (roll_cos, roll_sin),
                sun_dir,
                &wave_time_phases,
            );
        let out_needs_init: bool = out.wake_rgba8.len() != wake_byte_len
            || out.wake_width != (fw as u32)
            || out.wake_height != (fh as u32);
        if out.wake_rgba8.len() != wake_byte_len {
            out.wake_rgba8.resize(wake_byte_len, 0);
        }
        {
            let Self {
                flow_u,
                flow_v,
                foam,
                wake_rgba8,
                wake_neutral_ready,
                ..
            } = self;
            if has_active_wake {
                if wake_rebuilt || *wake_neutral_ready {
                    for idx in 0..field_len {
                        let off: usize = idx * 4;
                        let r_byte: u8 =
                            ((flow_u[idx] * 0.25 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                        let g_byte: u8 =
                            ((flow_v[idx] * 0.25 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                        let b_byte: u8 = (foam[idx].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                        wake_rgba8[off] = r_byte;
                        wake_rgba8[off + 1] = g_byte;
                        wake_rgba8[off + 2] = b_byte;
                        wake_rgba8[off + 3] = 255;
                    }
                    *wake_neutral_ready = false;
                }
                let copy_wake_data: bool = out_needs_init || wake_rebuilt;
                if copy_wake_data || !out.has_active_wake {
                    out.wake_rgba8.copy_from_slice(&wake_rgba8[..wake_byte_len]);
                }
            } else {
                if !*wake_neutral_ready {
                    for px in wake_rgba8[..wake_byte_len].as_chunks_mut::<4>().0 {
                        px[0] = 128;
                        px[1] = 128;
                        px[2] = 0;
                        px[3] = 255;
                    }
                    *wake_neutral_ready = true;
                }
                if out_needs_init || out.has_active_wake {
                    out.wake_rgba8.copy_from_slice(&wake_rgba8[..wake_byte_len]);
                }
            }
        }
        let out_w_f: f32 = out_w.max(1) as f32;
        let out_h_f: f32 = out_h.max(1) as f32;
        let aspect: f32 = (out_w_f / out_h_f).max(0.25);
        out.boat_vertices.clear();
        let aces_slice: &[u8] = self.get_aces_lut().as_slice();
        Self::append_projected_tris_to_gpu(
            &boat_tris,
            (out_w_f, out_h_f),
            aces_slice,
            &mut out.boat_vertices,
        );
        Self::append_projected_tris_to_gpu(
            &buoy_tris,
            (out_w_f, out_h_f),
            aces_slice,
            &mut out.boat_vertices,
        );
        self.set_last_width(out_w);
        self.set_last_height(out_h);
        out.target_width = out_w;
        out.target_height = out_h;
        out.sim_time = sim_time;
        out.agitation = agitation;
        out.horizon_v = horizon_v;
        out.roll_cos = roll_cos;
        out.roll_sin = roll_sin;
        out.aspect = aspect;
        out.sun_dir = sun_dir;
        out.boat_uv = [boat_sx / out_w_f, boat_wl_y / out_h_f];
        out.wake_width = fw as u32;
        out.wake_height = fh as u32;
        out.has_active_wake = has_active_wake;
    }

    /// Builds a hardware GPU ocean and origami boat scene pass descriptor from `snapshot` using persistent `wake_rgba8` storage and stack-sorted boat triangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid optical renderer.
    /// - `&FluidSimSnapshot` - Interpolated PBF simulation snapshot.
    /// - `u32` - Target physical surface width in pixels.
    /// - `u32` - Target physical surface height in pixels.
    ///
    /// # Returns
    ///
    /// - `GpuOceanScenePass` - Ready GPU ocean pass containing wake RGBA8 texels and depth-sorted NDC boat vertices.
    #[must_use]
    pub fn build_gpu_ocean_pass(
        &mut self,
        snapshot: &FluidSimSnapshot,
        width: u32,
        height: u32,
    ) -> GpuOceanScenePass {
        let mut out: GpuOceanScenePass = GpuOceanScenePass::default();
        self.build_gpu_ocean_pass_into(snapshot, width, height, &mut out);
        out
    }
}
