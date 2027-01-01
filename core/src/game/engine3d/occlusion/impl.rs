use super::*;

/// Conservative reverse-Z Hierarchical Z-Buffer construction, occluder pre-pass stamping, and O(1) occlusion queries for `HiZPyramid`.
impl HiZPyramid {
    /// Creates an empty `HiZPyramid` sized for `(viewport_width, viewport_height)` using `8x8` base cells.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target viewport width in pixels.
    /// - `usize` - Target viewport height in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated reverse-Z Hi-Z pyramid marked invalid until populated.
    #[must_use]
    pub fn new(viewport_width: usize, viewport_height: usize) -> Self {
        let mut pyramid: Self = Self {
            viewport_width: 0,
            viewport_height: 0,
            cell_size_px: HIZ_BASE_CELL_PX,
            valid: false,
            levels: Vec::new(),
            level_dims: Vec::new(),
        };
        pyramid.ensure_dimensions(viewport_width, viewport_height);
        pyramid
    }

    /// Ensures internal mip buffers match `(viewport_width, viewport_height)` without reallocating when dimensions are unchanged.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target viewport width in pixels.
    /// - `usize` - Target viewport height in pixels.
    pub fn ensure_dimensions(&mut self, viewport_width: usize, viewport_height: usize) {
        let safe_w: usize = viewport_width.max(1);
        let safe_h: usize = viewport_height.max(1);
        let cell_px: usize = self.get_cell_size_px().max(1);
        if self.get_viewport_width() == safe_w
            && self.get_viewport_height() == safe_h
            && !self.levels_slice().is_empty()
        {
            return;
        }
        self.set_viewport_width(safe_w);
        self.set_viewport_height(safe_h);
        self.set_cell_size_px(cell_px);
        self.set_valid(false);
        let Self {
            levels, level_dims, ..
        } = self;
        levels.clear();
        level_dims.clear();
        let mut cur_w: usize = safe_w.div_ceil(cell_px).max(1);
        let mut cur_h: usize = safe_h.div_ceil(cell_px).max(1);
        loop {
            level_dims.push((cur_w, cur_h));
            levels.push(vec![0.0; cur_w * cur_h]);
            if cur_w == 1 && cur_h == 1 {
                break;
            }
            cur_w = cur_w.div_ceil(2).max(1);
            cur_h = cur_h.div_ceil(2).max(1);
        }
    }

    /// Clears base level cells to reverse-Z far (`0.0`) and invalidates the pyramid prior to same-frame occluder stamping.
    pub fn clear_for_prepass(&mut self) {
        self.set_valid(false);
        let Self { levels, .. } = self;
        if let Some(base_level) = levels.first_mut() {
            base_level.fill(0.0);
        }
    }

    /// Returns the number of mip levels currently allocated in this Hi-Z pyramid.
    ///
    /// # Returns
    ///
    /// - `usize` - Mip level count (`0` when uninitialized).
    #[must_use]
    pub fn mip_count(&self) -> usize {
        self.levels_slice().len()
    }

    /// Returns an immutable slice of all mip buffers.
    ///
    /// # Returns
    ///
    /// - `&[Vec<f32>]` - Mip level depth arrays.
    #[must_use]
    fn levels_slice(&self) -> &[Vec<f32>] {
        let Self { levels, .. } = self;
        levels.as_slice()
    }

    /// Builds the full conservative reverse-Z Hi-Z mip pyramid directly from a rendered reverse-Z `depth_buffer`.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Full-resolution reverse-Z `1/w` depth buffer (`0.0` = sky/far).
    /// - `usize` - Viewport width in pixels.
    /// - `usize` - Viewport height in pixels.
    pub fn build_from_depth_buffer(
        &mut self,
        depth_buffer: &[f32],
        viewport_width: usize,
        viewport_height: usize,
    ) {
        if viewport_width == 0
            || viewport_height == 0
            || depth_buffer.len() < viewport_width.saturating_mul(viewport_height)
        {
            self.set_valid(false);
            return;
        }
        self.ensure_dimensions(viewport_width, viewport_height);
        let cell_px: usize = self.get_cell_size_px().max(1);
        let (base_w, base_h): (usize, usize) = {
            let Self { level_dims, .. } = self;
            level_dims.first().copied().unwrap_or((1, 1))
        };
        {
            let Self { levels, .. } = self;
            if let Some(level0) = levels.first_mut() {
                for cell_y in 0..base_h {
                    let py_start: usize = cell_y * cell_px;
                    let py_end: usize = (py_start + cell_px).min(viewport_height);
                    let cell_row_off: usize = cell_y * base_w;
                    for cell_x in 0..base_w {
                        let px_start: usize = cell_x * cell_px;
                        let px_end: usize = (px_start + cell_px).min(viewport_width);
                        let mut min_inv_w: f32 = f32::INFINITY;
                        for pixel_y in py_start..py_end {
                            let row_off: usize = pixel_y * viewport_width;
                            let span: &[f32] =
                                &depth_buffer[(row_off + px_start)..(row_off + px_end)];
                            for &depth_val in span.iter() {
                                if depth_val < min_inv_w {
                                    min_inv_w = depth_val;
                                }
                            }
                            if min_inv_w <= 0.0 {
                                min_inv_w = 0.0;
                                break;
                            }
                        }
                        level0[cell_row_off + cell_x] = if min_inv_w.is_finite() {
                            min_inv_w
                        } else {
                            0.0
                        };
                    }
                }
            }
        }
        self.rebuild_mips();
    }

    /// Conservatively stamps a closed solid occluder triangle into Level 0 Hi-Z cells that lie 100% inside the triangle footprint.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Triangle vertex screen X coordinates `(sx0, sx1, sx2)`.
    /// - `[f32; 3]` - Triangle vertex screen Y coordinates `(sy0, sy1, sy2)`.
    /// - `[f32; 3]` - Triangle vertex reverse-Z `1/w` values `(inv_w0, inv_w1, inv_w2)`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn stamp_occluder_triangle_conservative(
        &mut self,
        screen_x: [f32; 3],
        screen_y: [f32; 3],
        inv_w: [f32; 3],
    ) {
        let area: f32 = (screen_x[1] - screen_x[0]) * (screen_y[2] - screen_y[0])
            - (screen_y[1] - screen_y[0]) * (screen_x[2] - screen_x[0]);
        if area >= -1.0 {
            return;
        }
        let cell_px: usize = self.get_cell_size_px().max(1);
        let cell_f: f32 = cell_px as f32;
        let (base_w, base_h): (usize, usize) = {
            let Self { level_dims, .. } = self;
            match level_dims.first().copied() {
                Some(dims) => dims,
                None => return,
            }
        };
        let min_px: f32 = screen_x[0].min(screen_x[1]).min(screen_x[2]);
        let max_px: f32 = screen_x[0].max(screen_x[1]).max(screen_x[2]);
        let min_py: f32 = screen_y[0].min(screen_y[1]).min(screen_y[2]);
        let max_py: f32 = screen_y[0].max(screen_y[1]).max(screen_y[2]);
        let cell_x0: usize = ((min_px / cell_f).floor().max(0.0) as usize).min(base_w);
        let cell_x1: usize =
            ((max_px / cell_f).floor().max(0.0) as usize).min(base_w.saturating_sub(1));
        let cell_y0: usize = ((min_py / cell_f).floor().max(0.0) as usize).min(base_h);
        let cell_y1: usize =
            ((max_py / cell_f).floor().max(0.0) as usize).min(base_h.saturating_sub(1));
        let out_of_x_bounds: bool = cell_x0 > cell_x1 || cell_x0 >= base_w;
        let out_of_y_bounds: bool = cell_y0 > cell_y1 || cell_y0 >= base_h;
        if out_of_x_bounds || out_of_y_bounds {
            return;
        }
        let inv_area: f32 = 1.0 / area;
        let dw0_dx: f32 = (screen_y[1] - screen_y[2]) * inv_area;
        let dw1_dx: f32 = (screen_y[2] - screen_y[0]) * inv_area;
        let dw2_dx: f32 = -(dw0_dx + dw1_dx);
        let dw0_dy: f32 = (screen_x[2] - screen_x[1]) * inv_area;
        let dw1_dy: f32 = (screen_x[0] - screen_x[2]) * inv_area;
        let dw2_dy: f32 = -(dw0_dy + dw1_dy);
        let d_inv_w_dx: f32 = dw0_dx * inv_w[0] + dw1_dx * inv_w[1] + dw2_dx * inv_w[2];
        let d_inv_w_dy: f32 = dw0_dy * inv_w[0] + dw1_dy * inv_w[1] + dw2_dy * inv_w[2];
        let tri_min_inv_w: f32 = inv_w[0].min(inv_w[1]).min(inv_w[2]).max(0.0);
        let Self { levels, .. } = self;
        let Some(level0) = levels.first_mut() else {
            return;
        };
        let dx_step_w0: f32 = dw0_dx * cell_f;
        let dx_step_w1: f32 = dw1_dx * cell_f;
        let dx_step_w2: f32 = dw2_dx * cell_f;
        let dx_step_iw: f32 = d_inv_w_dx * cell_f;
        let dy_step_w0: f32 = dw0_dy * cell_f;
        let dy_step_w1: f32 = dw1_dy * cell_f;
        let dy_step_w2: f32 = dw2_dy * cell_f;
        let dy_step_iw: f32 = d_inv_w_dy * cell_f;
        let bias_w0: f32 = dw0_dx.min(0.0) * cell_f + dw0_dy.min(0.0) * cell_f;
        let bias_w1: f32 = dw1_dx.min(0.0) * cell_f + dw1_dy.min(0.0) * cell_f;
        let bias_w2: f32 = dw2_dx.min(0.0) * cell_f + dw2_dy.min(0.0) * cell_f;
        let bias_iw: f32 = d_inv_w_dx.min(0.0) * cell_f + d_inv_w_dy.min(0.0) * cell_f;
        let px_start: f32 = (cell_x0 * cell_px) as f32;
        let py_start: f32 = (cell_y0 * cell_px) as f32;
        let max_step_i: i32 = (cell_x1 - cell_x0) as i32;
        let max_step_f: f32 = max_step_i as f32;
        let edge_steps: [f32; 3] = [dx_step_w0, dx_step_w1, dx_step_w2];
        let inv_edge_steps: [f32; 3] = [
            if dx_step_w0.abs() > 1.0e-12 {
                -1.0 / dx_step_w0
            } else {
                0.0
            },
            if dx_step_w1.abs() > 1.0e-12 {
                -1.0 / dx_step_w1
            } else {
                0.0
            },
            if dx_step_w2.abs() > 1.0e-12 {
                -1.0 / dx_step_w2
            } else {
                0.0
            },
        ];
        let mut w0_row: f32 = ((screen_x[1] - px_start) * (screen_y[2] - py_start)
            - (screen_y[1] - py_start) * (screen_x[2] - px_start))
            * inv_area;
        let mut w1_row: f32 = ((screen_x[2] - px_start) * (screen_y[0] - py_start)
            - (screen_y[2] - py_start) * (screen_x[0] - px_start))
            * inv_area;
        let mut w2_row: f32 = 1.0 - w0_row - w1_row;
        let mut inv_w_row: f32 = w0_row * inv_w[0] + w1_row * inv_w[1] + w2_row * inv_w[2];
        let mut row_off: usize = cell_y0 * base_w;
        for _cell_y in cell_y0..=cell_y1 {
            let edge_vals: [f32; 3] = [w0_row + bias_w0, w1_row + bias_w1, w2_row + bias_w2];
            let mut lo_f: f32 = 0.0;
            let mut hi_f: f32 = max_step_f;
            for idx in 0..3 {
                let val: f32 = edge_vals[idx];
                let step_v: f32 = edge_steps[idx];
                if step_v > 1.0e-12 {
                    lo_f = lo_f.max((val * inv_edge_steps[idx]).floor() - 1.0);
                } else if step_v < -1.0e-12 {
                    hi_f = hi_f.min((val * inv_edge_steps[idx]).ceil() + 1.0);
                } else if val < 0.0 {
                    hi_f = -1.0;
                }
            }
            if lo_f <= hi_f {
                let start_step: usize = (lo_f.max(0.0) as usize).min(max_step_i as usize);
                let end_step: usize = (hi_f.min(max_step_f) as usize).min(max_step_i as usize);
                let step_f: f32 = start_step as f32;
                let mut w0_tl: f32 = w0_row + dx_step_w0 * step_f;
                let mut w1_tl: f32 = w1_row + dx_step_w1 * step_f;
                let mut w2_tl: f32 = w2_row + dx_step_w2 * step_f;
                let mut inv_w_tl: f32 = inv_w_row + dx_step_iw * step_f;
                for step_idx in start_step..=end_step {
                    if w0_tl + bias_w0 >= 0.0 && w1_tl + bias_w1 >= 0.0 && w2_tl + bias_w2 >= 0.0 {
                        let inv_w_cell_min: f32 = (inv_w_tl + bias_iw).max(tri_min_inv_w);
                        let cell_slot: &mut f32 = &mut level0[row_off + cell_x0 + step_idx];
                        if inv_w_cell_min > *cell_slot {
                            *cell_slot = inv_w_cell_min;
                        }
                    }
                    w0_tl += dx_step_w0;
                    w1_tl += dx_step_w1;
                    w2_tl += dx_step_w2;
                    inv_w_tl += dx_step_iw;
                }
            }
            w0_row += dy_step_w0;
            w1_row += dy_step_w1;
            w2_row += dy_step_w2;
            inv_w_row += dy_step_iw;
            row_off += base_w;
        }
    }

    /// Rebuilds all coarser mip levels (`1..mip_count`) from Level 0 using conservative 2x2 minimum reduction and marks the pyramid valid.
    pub fn rebuild_mips(&mut self) {
        let mip_len: usize = self.mip_count();
        if mip_len == 0 {
            self.set_valid(false);
            return;
        }
        {
            let Self {
                levels, level_dims, ..
            } = self;
            for mip_idx in 1..mip_len {
                let (src_w, src_h): (usize, usize) = level_dims[mip_idx - 1];
                let (dst_w, dst_h): (usize, usize) = level_dims[mip_idx];
                let (left_slice, right_slice): (&mut [Vec<f32>], &mut [Vec<f32>]) =
                    levels.split_at_mut(mip_idx);
                let src_level: &[f32] = left_slice[mip_idx - 1].as_slice();
                let dst_level: &mut [f32] = right_slice[0].as_mut_slice();
                for dst_y in 0..dst_h {
                    let sy0: usize = (dst_y * 2).min(src_h.saturating_sub(1));
                    let sy1: usize = (sy0 + 1).min(src_h.saturating_sub(1));
                    let row0: usize = sy0 * src_w;
                    let row1: usize = sy1 * src_w;
                    let dst_row: usize = dst_y * dst_w;
                    let mut dst_x: usize = 0;
                    #[cfg(target_arch = "aarch64")]
                    {
                        let vec_end: usize = (src_w / 2).min(dst_w) & !3usize;
                        if vec_end > 0 {
                            // SAFETY: `dst_x + 4 <= vec_end <= dst_w` and `(dst_x * 2) + 8 <= src_w`, with `sy0, sy1 < src_h`, so all 8-float deinterleaved source loads and 4-float destination stores stay strictly in bounds.
                            unsafe {
                                let p0: *const f32 = src_level.as_ptr().add(row0);
                                let p1: *const f32 = src_level.as_ptr().add(row1);
                                let dp: *mut f32 = dst_level.as_mut_ptr().add(dst_row);
                                while dst_x < vec_end {
                                    let sx: usize = dst_x * 2;
                                    let top_pair: core::arch::aarch64::float32x4x2_t =
                                        core::arch::aarch64::vld2q_f32(p0.add(sx));
                                    let bot_pair: core::arch::aarch64::float32x4x2_t =
                                        core::arch::aarch64::vld2q_f32(p1.add(sx));
                                    let min_t: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(top_pair.0, top_pair.1);
                                    let min_b: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(bot_pair.0, bot_pair.1);
                                    core::arch::aarch64::vst1q_f32(
                                        dp.add(dst_x),
                                        core::arch::aarch64::vminq_f32(min_t, min_b),
                                    );
                                    dst_x += 4;
                                }
                            }
                        }
                    }
                    while dst_x < dst_w {
                        let sx0: usize = (dst_x * 2).min(src_w.saturating_sub(1));
                        let sx1: usize = (sx0 + 1).min(src_w.saturating_sub(1));
                        let min_top: f32 = src_level[row0 + sx0].min(src_level[row0 + sx1]);
                        let min_bot: f32 = src_level[row1 + sx0].min(src_level[row1 + sx1]);
                        dst_level[dst_row + dst_x] = min_top.min(min_bot);
                        dst_x += 1;
                    }
                }
            }
        }
        self.set_valid(true);
    }

    /// Tests whether `world_bounds` is 100% occluded by closer geometry already recorded in this conservative reverse-Z Hi-Z pyramid.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Candidate world-space bounding box.
    /// - `&Mat4` - Active frame view-projection matrix.
    /// - `f32` - Camera near clip distance in meters.
    ///
    /// # Returns
    ///
    /// Projects the eight corners of `world_bounds` incrementally in one base `mul_point4` plus seven clip-space additions.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Candidate world-space axis-aligned bounding box.
    /// - `&Mat4` - Active frame view-projection matrix.
    /// - `f32` - Viewport width in pixels.
    /// - `f32` - Viewport height in pixels.
    /// - `f32` - Camera near clip distance in meters.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32, f32, f32, f32)>` - `(min_sx, max_sx, min_sy, max_sy, nearest_inv_w)` when all corners lie past `near_plane`, or `None` when intersecting/behind the near plane or non-finite.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn project_bounds_screen(
        world_bounds: AxisAlignedBox3D,
        view_proj: &Mat4,
        viewport_w: f32,
        viewport_h: f32,
        near_plane: f32,
    ) -> Option<(f32, f32, f32, f32, f32)> {
        let min_pt: Vec3 = world_bounds.get_min();
        let max_pt: Vec3 = world_bounds.get_max();
        let ex: f32 = max_pt.get_x() - min_pt.get_x();
        let ey: f32 = max_pt.get_y() - min_pt.get_y();
        let ez: f32 = max_pt.get_z() - min_pt.get_z();
        if !(ex.is_finite()
            && ey.is_finite()
            && ez.is_finite()
            && ex >= 0.0
            && ey >= 0.0
            && ez >= 0.0)
        {
            return None;
        }
        let m: [f32; 16] = view_proj.get_elements();
        let c000: [f32; 4] = view_proj.mul_point4(min_pt);
        let dx: [f32; 4] = [m[0] * ex, m[1] * ex, m[2] * ex, m[3] * ex];
        let dy: [f32; 4] = [m[4] * ey, m[5] * ey, m[6] * ey, m[7] * ey];
        let dz: [f32; 4] = [m[8] * ez, m[9] * ez, m[10] * ez, m[11] * ez];
        let c100: [f32; 4] = [
            c000[0] + dx[0],
            c000[1] + dx[1],
            c000[2] + dx[2],
            c000[3] + dx[3],
        ];
        let c010: [f32; 4] = [
            c000[0] + dy[0],
            c000[1] + dy[1],
            c000[2] + dy[2],
            c000[3] + dy[3],
        ];
        let c110: [f32; 4] = [
            c100[0] + dy[0],
            c100[1] + dy[1],
            c100[2] + dy[2],
            c100[3] + dy[3],
        ];
        let c001: [f32; 4] = [
            c000[0] + dz[0],
            c000[1] + dz[1],
            c000[2] + dz[2],
            c000[3] + dz[3],
        ];
        let c101: [f32; 4] = [
            c100[0] + dz[0],
            c100[1] + dz[1],
            c100[2] + dz[2],
            c100[3] + dz[3],
        ];
        let c011: [f32; 4] = [
            c010[0] + dz[0],
            c010[1] + dz[1],
            c010[2] + dz[2],
            c010[3] + dz[3],
        ];
        let c111: [f32; 4] = [
            c110[0] + dz[0],
            c110[1] + dz[1],
            c110[2] + dz[2],
            c110[3] + dz[3],
        ];
        let safe_near: f32 = near_plane.max(0.15);
        let half_w: f32 = viewport_w * 0.5;
        let half_h: f32 = viewport_h * 0.5;
        #[cfg(target_arch = "aarch64")]
        {
            let w0_arr: [f32; 4] = [c000[3], c100[3], c010[3], c110[3]];
            let w1_arr: [f32; 4] = [c001[3], c101[3], c011[3], c111[3]];
            let x0_arr: [f32; 4] = [c000[0], c100[0], c010[0], c110[0]];
            let x1_arr: [f32; 4] = [c001[0], c101[0], c011[0], c111[0]];
            let y0_arr: [f32; 4] = [c000[1], c100[1], c010[1], c110[1]];
            let y1_arr: [f32; 4] = [c001[1], c101[1], c011[1], c111[1]];
            // SAFETY: NEON is mandatory on `aarch64` and all inputs are valid 16-byte stack arrays.
            unsafe {
                let w0_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(w0_arr.as_ptr());
                let w1_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(w1_arr.as_ptr());
                let near_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(safe_near);
                let inf_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(f32::INFINITY);
                let ok0: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vcgtq_f32(w0_v, near_v),
                    core::arch::aarch64::vcltq_f32(w0_v, inf_v),
                );
                let ok1: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vcgtq_f32(w1_v, near_v),
                    core::arch::aarch64::vcltq_f32(w1_v, inf_v),
                );
                let all_ok: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vandq_u32(ok0, ok1);
                if core::arch::aarch64::vminvq_u32(all_ok) == 0 {
                    return None;
                }
                let iw0: core::arch::aarch64::float32x4_t = Renderer3D::neon_rcp_4x(w0_v);
                let iw1: core::arch::aarch64::float32x4_t = Renderer3D::neon_rcp_4x(w1_v);
                let hw_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(half_w);
                let hh_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(half_h);
                let x0_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(x0_arr.as_ptr());
                let x1_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(x1_arr.as_ptr());
                let y0_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(y0_arr.as_ptr());
                let y1_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(y1_arr.as_ptr());
                let sx0: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    hw_v,
                    core::arch::aarch64::vmulq_f32(x0_v, iw0),
                    hw_v,
                );
                let sx1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    hw_v,
                    core::arch::aarch64::vmulq_f32(x1_v, iw1),
                    hw_v,
                );
                let sy0: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmsq_f32(
                    hh_v,
                    core::arch::aarch64::vmulq_f32(y0_v, iw0),
                    hh_v,
                );
                let sy1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmsq_f32(
                    hh_v,
                    core::arch::aarch64::vmulq_f32(y1_v, iw1),
                    hh_v,
                );
                let min_sx: f32 =
                    core::arch::aarch64::vminvq_f32(core::arch::aarch64::vminq_f32(sx0, sx1));
                let max_sx: f32 =
                    core::arch::aarch64::vmaxvq_f32(core::arch::aarch64::vmaxq_f32(sx0, sx1));
                let min_sy: f32 =
                    core::arch::aarch64::vminvq_f32(core::arch::aarch64::vminq_f32(sy0, sy1));
                let max_sy: f32 =
                    core::arch::aarch64::vmaxvq_f32(core::arch::aarch64::vmaxq_f32(sy0, sy1));
                let nearest_inv_w: f32 =
                    core::arch::aarch64::vmaxvq_f32(core::arch::aarch64::vmaxq_f32(iw0, iw1));
                Some((min_sx, max_sx, min_sy, max_sy, nearest_inv_w))
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            let mut min_sx: f32 = f32::INFINITY;
            let mut max_sx: f32 = f32::NEG_INFINITY;
            let mut min_sy: f32 = f32::INFINITY;
            let mut max_sy: f32 = f32::NEG_INFINITY;
            let mut nearest_inv_w: f32 = 0.0;
            for clip in [c000, c100, c010, c110, c001, c101, c011, c111] {
                if !clip[3].is_finite() || clip[3] <= safe_near {
                    return None;
                }
                let inv_w: f32 = 1.0 / clip[3];
                if inv_w > nearest_inv_w {
                    nearest_inv_w = inv_w;
                }
                let sx: f32 = (clip[0] * inv_w) * half_w + half_w;
                let sy: f32 = half_h - clip[1] * inv_w * half_h;
                min_sx = min_sx.min(sx);
                max_sx = max_sx.max(sx);
                min_sy = min_sy.min(sy);
                max_sy = max_sy.max(sy);
            }
            Some((min_sx, max_sx, min_sy, max_sy, nearest_inv_w))
        }
    }

    /// Evaluates conservative Hi-Z occlusion from pre-projected screen bounds `(min_sx, max_sx, min_sy, max_sy, nearest_inv_w)`.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32, f32, f32, f32)` - Pre-projected screen rectangle and nearest reverse-Z `1/w`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when guaranteed completely hidden behind closer occluders.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    pub(crate) fn is_projected_occluded(&self, projected: (f32, f32, f32, f32, f32)) -> bool {
        if !self.get_valid() || self.mip_count() == 0 {
            return false;
        }
        let (min_sx, max_sx, min_sy, max_sy, nearest_inv_w): (f32, f32, f32, f32, f32) = projected;
        let vp_w: f32 = self.get_viewport_width() as f32;
        let vp_h: f32 = self.get_viewport_height() as f32;
        let out_x: bool = max_sx < 0.0 || min_sx >= vp_w;
        let out_y: bool = max_sy < 0.0 || min_sy >= vp_h;
        if out_x || out_y {
            return false;
        }
        let max_x_bound: f32 = (vp_w - 1.0).max(0.0);
        let max_y_bound: f32 = (vp_h - 1.0).max(0.0);
        let clamped_x0: f32 = safe_clamp_f32(min_sx, 0.0, max_x_bound);
        let clamped_x1: f32 = safe_clamp_f32(max_sx, 0.0, max_x_bound);
        let clamped_y0: f32 = safe_clamp_f32(min_sy, 0.0, max_y_bound);
        let clamped_y1: f32 = safe_clamp_f32(max_sy, 0.0, max_y_bound);
        let cell_px: usize = self.get_cell_size_px().max(1);
        let mut cx0: usize = (clamped_x0 as usize) / cell_px;
        let mut cx1: usize = (clamped_x1 as usize) / cell_px;
        let mut cy0: usize = (clamped_y0 as usize) / cell_px;
        let mut cy1: usize = (clamped_y1 as usize) / cell_px;
        let Self {
            levels, level_dims, ..
        } = self;
        let max_mip: usize = levels.len().saturating_sub(1);
        let mut mip_idx: usize = 0;
        while mip_idx < max_mip && ((cx1 - cx0) > 1 || (cy1 - cy0) > 1) {
            cx0 >>= 1;
            cx1 >>= 1;
            cy0 >>= 1;
            cy1 >>= 1;
            mip_idx += 1;
        }
        let (mip_w, mip_h): (usize, usize) = level_dims[mip_idx];
        let level_data: &[f32] = levels[mip_idx].as_slice();
        let safe_x0: usize = cx0.min(mip_w.saturating_sub(1));
        let safe_x1: usize = cx1.min(mip_w.saturating_sub(1));
        let safe_y0: usize = cy0.min(mip_h.saturating_sub(1));
        let safe_y1: usize = cy1.min(mip_h.saturating_sub(1));
        let mut hiz_min_inv_w: f32 = f32::INFINITY;
        for cell_y in safe_y0..=safe_y1 {
            let row_off: usize = cell_y * mip_w;
            for cell_x in safe_x0..=safe_x1 {
                let sample: f32 = level_data[row_off + cell_x];
                if sample < hiz_min_inv_w {
                    hiz_min_inv_w = sample;
                }
            }
        }
        let test_inv_w: f32 =
            nearest_inv_w * HIZ_CONSERVATIVE_INV_W_SCALE + HIZ_CONSERVATIVE_INV_W_EPS;
        hiz_min_inv_w.is_finite() && test_inv_w < hiz_min_inv_w
    }

    /// Tests both micro-area and conservative Hi-Z occlusion from a single incremental bounds projection.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Candidate world-space bounding box.
    /// - `&Mat4` - Active frame view-projection matrix.
    /// - `f32` - Camera near clip distance in meters.
    /// - `f32` - Minimum projected screen area threshold in square pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when culled by either micro-area threshold or conservative Hi-Z occlusion.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    pub(crate) fn is_bounds_micro_or_occluded(
        &self,
        world_bounds: AxisAlignedBox3D,
        view_proj: &Mat4,
        near_plane: f32,
        min_area_px: f32,
    ) -> bool {
        let vp_w: f32 = self.get_viewport_width() as f32;
        let vp_h: f32 = self.get_viewport_height() as f32;
        let Some(proj) =
            Self::project_bounds_screen(world_bounds, view_proj, vp_w, vp_h, near_plane)
        else {
            return false;
        };
        let area_px: f32 = (proj.1 - proj.0).max(0.0) * (proj.3 - proj.2).max(0.0);
        area_px < min_area_px || self.is_projected_occluded(proj)
    }

    /// Returns `true` when `world_bounds` is conservatively occluded by this Hi-Z pyramid.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Candidate world-space bounding box.
    /// - `&Mat4` - Active frame view-projection matrix.
    /// - `f32` - Camera near clip distance in meters.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when guaranteed completely hidden behind closer occluders.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    pub fn is_bounds_occluded(
        &self,
        world_bounds: AxisAlignedBox3D,
        view_proj: &Mat4,
        near_plane: f32,
    ) -> bool {
        if !self.get_valid() || self.mip_count() == 0 {
            return false;
        }
        let vp_w: f32 = self.get_viewport_width() as f32;
        let vp_h: f32 = self.get_viewport_height() as f32;
        let Some(proj) =
            Self::project_bounds_screen(world_bounds, view_proj, vp_w, vp_h, near_plane)
        else {
            return false;
        };
        self.is_projected_occluded(proj)
    }

    /// Estimates the projected screen-space bounding area in square pixels of `world_bounds` for micro-cluster culling.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Candidate world-space bounding box.
    /// - `&Mat4` - Active frame view-projection matrix.
    /// - `f32` - Viewport width in pixels.
    /// - `f32` - Viewport height in pixels.
    /// - `f32` - Camera near clip distance in meters.
    ///
    /// # Returns
    ///
    /// - `f32` - Projected screen area in square pixels (`f32::INFINITY` if intersecting near plane).
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    pub fn projected_screen_area_px(
        world_bounds: AxisAlignedBox3D,
        view_proj: &Mat4,
        viewport_w: f32,
        viewport_h: f32,
        near_plane: f32,
    ) -> f32 {
        match Self::project_bounds_screen(
            world_bounds,
            view_proj,
            viewport_w,
            viewport_h,
            near_plane,
        ) {
            Some(proj) => (proj.1 - proj.0).max(0.0) * (proj.3 - proj.2).max(0.0),
            None => f32::INFINITY,
        }
    }

    /// Samples the conservative minimum reverse-Z `1/w` stored at mip `mip_level` cell `(cell_x, cell_y)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target mip level index.
    /// - `usize` - Cell X coordinate.
    /// - `usize` - Cell Y coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Stored reverse-Z depth (`0.0` when out of bounds or invalid).
    #[must_use]
    pub fn sample_mip_cell(&self, mip_level: usize, cell_x: usize, cell_y: usize) -> f32 {
        let Self {
            levels, level_dims, ..
        } = self;
        let Some(&(mip_w, mip_h)) = level_dims.get(mip_level) else {
            return 0.0;
        };
        if cell_x >= mip_w || cell_y >= mip_h {
            return 0.0;
        }
        levels[mip_level][cell_y * mip_w + cell_x]
    }
}

/// Hierarchical cluster DAG construction and continuous UE5 Nanite screen-error cuts for `NaniteClusterDag`.
impl NaniteClusterDag {
    /// Builds a bottom-up hierarchical `NaniteClusterDag` over the meshlets of `mesh`.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source mesh containing partitioned `Meshlet3D` clusters.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready Nanite cluster DAG for continuous LOD cuts and culling.
    #[must_use]
    pub fn from_mesh(mesh: &Mesh3D) -> Self {
        let meshlets: &[Meshlet3D] = mesh.get_meshlets().as_slice();
        if meshlets.is_empty() {
            return Self::default();
        }
        let mut nodes: Vec<NaniteClusterNode> = Vec::with_capacity(meshlets.len() * 2);
        for meshlet in meshlets.iter() {
            nodes.push(NaniteClusterNode {
                first_tri: meshlet.get_first_tri(),
                tri_count: meshlet.get_tri_count(),
                bounds: meshlet.get_bounds(),
                cone_axis: meshlet.get_cone_axis(),
                cone_cutoff: meshlet.get_cone_cutoff(),
                cluster_error: 0.0,
                parent_error: f32::INFINITY,
                lod_level: 0,
                child_start: 0,
                child_count: 0,
            });
        }
        let mut level_start: usize = 0;
        let mut level_end: usize = nodes.len();
        let mut level_count: usize = 1;
        let mut cur_lod: u8 = 0;
        while level_end - level_start > 1 {
            let next_start: usize = nodes.len();
            let next_lod: u8 = cur_lod.saturating_add(1);
            let mut cursor: usize = level_start;
            while cursor < level_end {
                let group_end: usize = (cursor + NANITE_DAG_BRANCH_FACTOR).min(level_end);
                let first_child: NaniteClusterNode = nodes[cursor];
                let mut merged_bounds: AxisAlignedBox3D = first_child.get_bounds();
                let mut axis_sum: Vec3 = Vec3::zero();
                let mut min_tri: u32 = first_child.get_first_tri();
                let mut max_tri_end: u32 = min_tri.saturating_add(first_child.get_tri_count());
                let mut max_child_err: f32 = 0.0;
                for child in nodes[cursor..group_end].iter() {
                    merged_bounds.expand_box(child.get_bounds());
                    axis_sum = axis_sum.add(child.get_cone_axis());
                    let c_start: u32 = child.get_first_tri();
                    let c_end: u32 = c_start.saturating_add(child.get_tri_count());
                    min_tri = min_tri.min(c_start);
                    max_tri_end = max_tri_end.max(c_end);
                    max_child_err = max_child_err.max(child.get_cluster_error());
                }
                let cone_axis: Vec3 = if axis_sum.length_sq() > 1.0e-6 {
                    axis_sum.normalize()
                } else {
                    Vec3::new(0.0, 1.0, 0.0)
                };
                let mut cone_cutoff: f32 = 1.0;
                for child in nodes[cursor..group_end].iter() {
                    let dot_axis: f32 = child.get_cone_axis().dot(cone_axis);
                    cone_cutoff = cone_cutoff.min(dot_axis * child.get_cone_cutoff().max(0.0));
                }
                let group_error: f32 =
                    max_child_err.max(merged_bounds.radius() * 0.04 * (next_lod as f32));
                for child in nodes[cursor..group_end].iter_mut() {
                    child.set_parent_error(group_error);
                }
                nodes.push(NaniteClusterNode {
                    first_tri: min_tri,
                    tri_count: max_tri_end.saturating_sub(min_tri),
                    bounds: merged_bounds,
                    cone_axis,
                    cone_cutoff: cone_cutoff.clamp(-1.0, 1.0),
                    cluster_error: group_error,
                    parent_error: f32::INFINITY,
                    lod_level: next_lod,
                    child_start: cursor as u32,
                    child_count: (group_end - cursor) as u16,
                });
                cursor = group_end;
            }
            level_start = next_start;
            level_end = nodes.len();
            level_count += 1;
            cur_lod = next_lod;
        }
        Self {
            nodes,
            root_start: level_start,
            level_count,
        }
    }

    /// Evaluates a continuous Nanite screen-error cut across this DAG with frustum, normal-cone, micro-area, and Hi-Z occlusion culling.
    ///
    /// # Arguments
    ///
    /// - `&NaniteCutContext<'_>` - Per-object camera, transform, frustum, Hi-Z, and screen-error parameters.
    /// - `&mut Vec<(usize, usize)>` - Reusable output triangle-range buffer cleared and populated in place.
    ///
    /// # Returns
    ///
    /// - `NaniteCutStats` - Drawn and per-stage culled cluster counts.
    pub fn select_cut(
        &self,
        context: &NaniteCutContext<'_>,
        out_ranges: &mut Vec<(usize, usize)>,
    ) -> NaniteCutStats {
        out_ranges.clear();
        let nodes: &[NaniteClusterNode] = self.get_nodes().as_slice();
        if nodes.is_empty() {
            return NaniteCutStats::default();
        }
        let mut stats: NaniteCutStats = NaniteCutStats::default();
        let mut stack: [usize; 128] = [0; 128];
        let mut sp: usize = 0;
        let root_start: usize = self.get_root_start().min(nodes.len());
        for root_idx in root_start..nodes.len() {
            if sp < stack.len() {
                stack[sp] = root_idx;
                sp += 1;
            }
        }
        let cam_pos: Vec3 = context.get_camera_position();
        let model_mat: Mat4 = context.get_model_matrix();
        let view_proj: Mat4 = context.get_view_projection();
        let normal_basis: [Vec3; 3] = context.get_normal_basis();
        let frustum: Frustum3D = context.get_frustum();
        let hiz_opt: Option<&HiZPyramid> = context.hiz_pyramid_ref();
        let cull_backface: bool = context.get_cull_backface();
        let focal_px: f32 = context.get_focal_px().max(1.0);
        let err_thresh: f32 = context.get_error_threshold_px().max(0.25);
        let near_plane: f32 = context.get_near_plane();
        let vp_w: f32 = context.get_viewport_width();
        let vp_h: f32 = context.get_viewport_height();
        let max_tris: usize = context.get_total_triangles();
        while sp > 0 {
            sp -= 1;
            let node_idx: usize = stack[sp];
            let node: NaniteClusterNode = nodes[node_idx];
            let world_bounds: AxisAlignedBox3D = model_mat.transform_bounds(node.get_bounds());
            if !frustum.intersects_bounds(&world_bounds) {
                stats.set_clusters_frustum_culled(stats.get_clusters_frustum_culled() + 1);
                continue;
            }
            let cutoff: f32 = node.get_cone_cutoff();
            if cull_backface && cutoff > 0.05 {
                let world_axis: Vec3 =
                    Mat4::transform_normal_with_basis(node.get_cone_axis(), normal_basis);
                let to_cluster: Vec3 = world_bounds.center().sub(cam_pos);
                let dist_len: f32 = to_cluster.length();
                let sin_alpha: f32 = (1.0 - cutoff * cutoff).max(0.0).sqrt();
                if to_cluster.dot(world_axis) > dist_len * sin_alpha + world_bounds.radius() {
                    stats.set_clusters_cone_culled(stats.get_clusters_cone_culled() + 1);
                    continue;
                }
            }
            if let Some(proj) =
                HiZPyramid::project_bounds_screen(world_bounds, &view_proj, vp_w, vp_h, near_plane)
            {
                let screen_area: f32 = (proj.1 - proj.0).max(0.0) * (proj.3 - proj.2).max(0.0);
                if screen_area < NANITE_MIN_SCREEN_AREA_PX {
                    stats.set_clusters_micro_culled(stats.get_clusters_micro_culled() + 1);
                    continue;
                }
                if let Some(hiz) = hiz_opt
                    && hiz.is_projected_occluded(proj)
                {
                    stats.set_clusters_hiz_culled(stats.get_clusters_hiz_culled() + 1);
                    continue;
                }
            }
            let dist: f32 = world_bounds.center().sub(cam_pos).length().max(0.5);
            let proj_error: f32 = (node.get_cluster_error() * focal_px) / dist;
            let child_count: usize = node.get_child_count() as usize;
            if child_count > 0 && proj_error > err_thresh {
                let child_start: usize = node.get_child_start() as usize;
                let child_end: usize = child_start.saturating_add(child_count).min(nodes.len());
                for child_idx in child_start..child_end {
                    if sp < stack.len() {
                        stack[sp] = child_idx;
                        sp += 1;
                    }
                }
            } else {
                let start_tri: usize = node.get_first_tri() as usize;
                let end_tri: usize = start_tri
                    .saturating_add(node.get_tri_count() as usize)
                    .min(max_tris);
                if start_tri < end_tri {
                    out_ranges.push((start_tri, end_tri));
                    stats.set_clusters_drawn(stats.get_clusters_drawn() + 1);
                }
            }
        }
        stats
    }
}

/// Accessors and builder helpers for `NaniteCutContext`.
impl<'a> NaniteCutContext<'a> {
    /// Returns the optional borrowed `HiZPyramid` reference attached to this cut context.
    ///
    /// # Returns
    ///
    /// - `Option<&'a HiZPyramid>` - Optional active Hi-Z pyramid.
    #[must_use]
    pub fn hiz_pyramid_ref(&self) -> Option<&'a HiZPyramid> {
        let Self { hiz_pyramid, .. } = self;
        *hiz_pyramid
    }

    /// Attaches an optional conservative reverse-Z `HiZPyramid` to this cut context.
    ///
    /// # Arguments
    ///
    /// - `Option<&'a HiZPyramid>` - Optional Hi-Z pyramid for cluster occlusion culling.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated cut context.
    #[must_use]
    pub fn with_hiz(mut self, pyramid: Option<&'a HiZPyramid>) -> Self {
        let Self { hiz_pyramid, .. } = &mut self;
        *hiz_pyramid = pyramid;
        self
    }

    /// Creates a `NaniteCutContext` configured for an object transform, camera frustum, and viewport projection.
    ///
    /// # Arguments
    ///
    /// - `(Vec3, Frustum3D)` - `(camera_position, frustum)` active view camera state.
    /// - `(Mat4, Mat4, [Vec3; 3])` - `(model_matrix, view_projection, normal_basis)` transform matrices.
    /// - `bool` - Whether closed-mesh normal-cone backface culling is enabled.
    /// - `(f32, f32, f32, f32)` - `(focal_px, near_plane, viewport_width, viewport_height)`.
    /// - `usize` - Total triangles in the mesh.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready Nanite cut context with default error threshold.
    #[must_use]
    pub fn for_object(
        camera_state: (Vec3, Frustum3D),
        transforms: (Mat4, Mat4, [Vec3; 3]),
        cull_backface: bool,
        projection: (f32, f32, f32, f32),
        total_triangles: usize,
    ) -> Self {
        let (camera_position, frustum): (Vec3, Frustum3D) = camera_state;
        let (model_matrix, view_projection, normal_basis): (Mat4, Mat4, [Vec3; 3]) = transforms;
        let (focal_px, near_plane, viewport_width, viewport_height): (f32, f32, f32, f32) =
            projection;
        Self {
            camera_position,
            model_matrix,
            view_projection,
            normal_basis,
            frustum,
            hiz_pyramid: None,
            cull_backface,
            focal_px,
            error_threshold_px: NANITE_DEFAULT_ERROR_THRESHOLD_PX,
            near_plane,
            viewport_width,
            viewport_height,
            total_triangles,
        }
    }
}
