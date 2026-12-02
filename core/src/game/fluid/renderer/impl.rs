use super::*;

/// Default empty pre-warmed optical liquid renderer.
impl Default for LiquidOpticalRenderer {
    /// Creates a `LiquidOpticalRenderer` ready to allocate field scratch buffers on first render.
    ///
    /// # Returns
    ///
    /// - `Self` - Default optical liquid renderer.
    fn default() -> Self {
        Self::new_renderer()
    }
}

/// Continuous normalized scalar field splatting, Neumann wall-mirroring, sub-cell gravity-ray hydrostatic depth & wave-normal propagation, and parallel glass-aquarium optical shading for `LiquidOpticalRenderer`.
impl LiquidOpticalRenderer {
    /// Constructs a new `LiquidOpticalRenderer` with pre-allocated default field storage.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready optical liquid renderer.
    #[must_use]
    pub fn new_renderer() -> Self {
        let init_w: usize = 144;
        let init_h: usize = 108;
        let len: usize = init_w * init_h;
        Self {
            field_w: init_w,
            field_h: init_h,
            phi: vec![0.0; len],
            phi_tmp: vec![0.0; len],
            flow_u: vec![0.0; len],
            flow_v: vec![0.0; len],
            foam: vec![0.0; len],
            grad_x: vec![0.0; len],
            grad_y: vec![0.0; len],
            surf_depth: vec![0.0; len],
            surf_nx: vec![0.0; len],
            surf_ny: vec![0.0; len],
            caustic: vec![0.0; len],
            last_width: 0,
            last_height: 0,
        }
    }

    /// Computes capped optical render dimensions `(render_w, render_h)` preserving viewport aspect ratio for arbitrary resize and fullscreen modes.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target viewport width in logical pixels.
    /// - `u32` - Target viewport height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Optimal internal optical RGBA8 `(width, height)` clamped to `[FLUID_RENDER_MIN_DIM, FLUID_RENDER_MAX_DIM]`.
    #[must_use]
    pub fn resolve_render_dimensions(viewport_w: u32, viewport_h: u32) -> (u32, u32) {
        let vw: f32 = (viewport_w.max(FLUID_RENDER_MIN_DIM)) as f32;
        let vh: f32 = (viewport_h.max(FLUID_RENDER_MIN_DIM)) as f32;
        let max_dim: f32 = FLUID_RENDER_MAX_DIM as f32;
        let dim_scale: f32 = (max_dim / vw.max(vh)).min(1.0);
        let area_scale: f32 = (FLUID_RENDER_MAX_PIXELS / (vw * vh).max(1.0))
            .sqrt()
            .min(1.0);
        let scale: f32 = dim_scale.min(area_scale);
        let rw: u32 =
            ((vw * scale).round() as u32).clamp(FLUID_RENDER_MIN_DIM, FLUID_RENDER_MAX_DIM);
        let rh: u32 =
            ((vh * scale).round() as u32).clamp(FLUID_RENDER_MIN_DIM, FLUID_RENDER_MAX_DIM);
        (rw, rh)
    }

    /// Ensures internal scalar field arrays match `(fw, fh)` without reallocating when dimensions are unchanged.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable optical renderer.
    /// - `usize` - Target field width in cells.
    /// - `usize` - Target field height in cells.
    fn ensure_field_capacity(&mut self, fw: usize, fh: usize) {
        let len: usize = fw * fh;
        if self.get_field_w() == fw && self.get_field_h() == fh && self.get_phi().len() == len {
            return;
        }
        self.set_field_w(fw);
        self.set_field_h(fh);
        let Self {
            phi,
            phi_tmp,
            flow_u,
            flow_v,
            foam,
            grad_x,
            grad_y,
            surf_depth,
            surf_nx,
            surf_ny,
            caustic,
            ..
        } = self;
        phi.resize(len, 0.0);
        phi_tmp.resize(len, 0.0);
        flow_u.resize(len, 0.0);
        flow_v.resize(len, 0.0);
        foam.resize(len, 0.0);
        grad_x.resize(len, 0.0);
        grad_y.resize(len, 0.0);
        surf_depth.resize(len, 0.0);
        surf_nx.resize(len, 0.0);
        surf_ny.resize(len, 0.0);
        caustic.resize(len, 0.0);
    }

    /// Applies one separable 5-tap binomial Gaussian pass (`[1, 4, 6, 4, 1] / 16`) with clamped Neumann boundaries across `src` using `tmp`.
    ///
    /// # Arguments
    ///
    /// - `&mut [f32]` - Input and output field slice.
    /// - `&mut [f32]` - Horizontal pass scratch slice.
    /// - `usize` - Field width in cells.
    /// - `usize` - Field height in cells.
    fn blur_field_separable(src: &mut [f32], tmp: &mut [f32], width_val: usize, height_val: usize) {
        if width_val < 5 || height_val < 5 {
            return;
        }
        let inv16: f32 = 1.0 / 16.0;
        for pos_y in 0..height_val {
            let row: usize = pos_y * width_val;
            tmp[row] = (src[row] * 11.0 + src[row + 1] * 4.0 + src[row + 2]) * inv16;
            tmp[row + 1] =
                (src[row] * 5.0 + src[row + 1] * 6.0 + src[row + 2] * 4.0 + src[row + 3]) * inv16;
            for pos_x in 2..(width_val - 2) {
                let idx: usize = row + pos_x;
                tmp[idx] = (src[idx - 2]
                    + src[idx - 1] * 4.0
                    + src[idx] * 6.0
                    + src[idx + 1] * 4.0
                    + src[idx + 2])
                    * inv16;
            }
            let r2: usize = row + width_val - 2;
            tmp[r2] = (src[r2 - 2] + src[r2 - 1] * 4.0 + src[r2] * 6.0 + src[r2 + 1] * 5.0) * inv16;
            let r1: usize = row + width_val - 1;
            tmp[r1] = (src[r1 - 2] + src[r1 - 1] * 4.0 + src[r1] * 11.0) * inv16;
        }
        for coord_y in 0..height_val {
            let ym2: usize = coord_y.saturating_sub(2) * width_val;
            let ym1: usize = coord_y.saturating_sub(1) * width_val;
            let y0: usize = coord_y * width_val;
            let yp1: usize = (coord_y + 1).min(height_val - 1) * width_val;
            let yp2: usize = (coord_y + 2).min(height_val - 1) * width_val;
            for coord_x in 0..width_val {
                src[y0 + coord_x] = (tmp[ym2 + coord_x]
                    + tmp[ym1 + coord_x] * 4.0
                    + tmp[y0 + coord_x] * 6.0
                    + tmp[yp1 + coord_x] * 4.0
                    + tmp[yp2 + coord_x])
                    * inv16;
            }
        }
    }

    /// Accumulates one isotropic particle kernel at field coordinates `(fx, fy)` into `(phi, flow_u, flow_v, foam)`.
    ///
    /// # Arguments
    ///
    /// - `(&mut [f32], &mut [f32], &mut [f32], &mut [f32])` - Target `(phi, flow_u, flow_v, foam)` slices.
    /// - `(usize, usize)` - Field `(fw, fh)` dimensions.
    /// - `(f32, f32)` - Particle center `(fx, fy)` in field cells.
    /// - `(f32, f32)` - Splat radii `(splat_rx, splat_ry)` in field cells.
    /// - `(f32, f32, f32, f32)` - `(norm_w, vx, vy, foam_emit)` weights.
    #[inline(always)]
    fn splat_kernel_at(
        buffers: (&mut [f32], &mut [f32], &mut [f32], &mut [f32]),
        dims: (usize, usize),
        center: (f32, f32),
        radii: (f32, f32),
        payload: (f32, f32, f32, f32),
    ) {
        let (phi, flow_u, flow_v, foam): (&mut [f32], &mut [f32], &mut [f32], &mut [f32]) = buffers;
        let (fw, fh): (usize, usize) = dims;
        let (fx, fy): (f32, f32) = center;
        let (splat_rx, splat_ry): (f32, f32) = radii;
        let (norm_w, vx_i, vy_i, foam_emit): (f32, f32, f32, f32) = payload;
        let irx: i32 = splat_rx.ceil() as i32;
        let iry: i32 = splat_ry.ceil() as i32;
        let fw_i: i32 = fw as i32;
        let fh_i: i32 = fh as i32;
        let cx: i32 = fx.round() as i32;
        let cy: i32 = fy.round() as i32;
        let x0: i32 = (cx - irx).max(0);
        let x1: i32 = (cx + irx).min(fw_i - 1);
        let y0: i32 = (cy - iry).max(0);
        let y1: i32 = (cy + iry).min(fh_i - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }
        let inv_rx: f32 = 1.0 / splat_rx;
        let inv_ry: f32 = 1.0 / splat_ry;
        for gy_i in y0..=y1 {
            let dy: f32 = ((gy_i as f32) - fy) * inv_ry;
            let dy2: f32 = dy * dy;
            if dy2 >= 1.0 {
                continue;
            }
            let row: usize = (gy_i as usize) * fw;
            for gx_i in x0..=x1 {
                let dx: f32 = ((gx_i as f32) - fx) * inv_rx;
                let q2: f32 = dx * dx + dy2;
                if q2 < 1.0 {
                    let omt: f32 = 1.0 - q2;
                    let w_kern: f32 = omt * omt * norm_w;
                    let idx: usize = row + (gx_i as usize);
                    phi[idx] += w_kern;
                    flow_u[idx] += w_kern * vx_i;
                    flow_v[idx] += w_kern * vy_i;
                    if foam_emit > 0.0 {
                        foam[idx] += w_kern * foam_emit;
                    }
                }
            }
        }
    }

    /// Samples a scalar `field` of size `(fw, fh)` bilinearly at fractional cell coordinates `(fx, fy)`.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Scalar field slice.
    /// - `usize` - Field width in cells.
    /// - `usize` - Field height in cells.
    /// - `f32` - Fractional x-coordinate in cells.
    /// - `f32` - Fractional y-coordinate in cells.
    ///
    /// # Returns
    ///
    /// - `f32` - Bilinearly interpolated scalar value.
    #[inline(always)]
    #[must_use]
    fn sample_bilinear(field: &[f32], fw: usize, fh: usize, fx: f32, fy: f32) -> f32 {
        let cx: f32 = fx.clamp(0.0, (fw.saturating_sub(1)) as f32);
        let cy: f32 = fy.clamp(0.0, (fh.saturating_sub(1)) as f32);
        let x0: usize = cx as usize;
        let y0: usize = cy as usize;
        let x1: usize = (x0 + 1).min(fw.saturating_sub(1));
        let y1: usize = (y0 + 1).min(fh.saturating_sub(1));
        let tx: f32 = cx - (x0 as f32);
        let ty: f32 = cy - (y0 as f32);
        let r0: usize = y0 * fw;
        let r1: usize = y1 * fw;
        let v0: f32 = field[r0 + x0] * (1.0 - tx) + field[r0 + x1] * tx;
        let v1: f32 = field[r1 + x0] * (1.0 - tx) + field[r1 + x1] * tx;
        v0 * (1.0 - ty) + v1 * ty
    }

    /// Reconstructs continuous gap-free liquid density, Neumann wall contact, sub-cell hydrostatic depth, overhead wave normals, and physical wave-focused caustics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable optical renderer.
    /// - `&FluidSimSnapshot` - Interpolated simulation snapshot to reconstruct.
    fn build_optical_fields(&mut self, snapshot: &FluidSimSnapshot) {
        let fw: usize = self.get_field_w();
        let fh: usize = self.get_field_h();
        let len: usize = fw * fh;
        let vw: f32 = snapshot.get_vessel_width_m().max(1.0e-4);
        let vh: f32 = snapshot.get_vessel_height_m().max(1.0e-4);
        let item_count: usize = snapshot.get_particle_count().min(FLUID_MAX_PARTICLES);
        let h_m: f32 = snapshot.get_kernel_radius_m().max(0.003);
        let d0_m: f32 = (h_m / FLUID_KERNEL_RADIUS_MULT).max(0.0012);
        let r_splat_m: f32 = d0_m * 2.72;
        let scale_x: f32 = ((fw.saturating_sub(1)) as f32) / vw;
        let scale_y: f32 = ((fh.saturating_sub(1)) as f32) / vh;
        let splat_rx: f32 = (r_splat_m * scale_x).clamp(3.2, 18.5);
        let splat_ry: f32 = (r_splat_m * scale_y).clamp(3.2, 18.5);
        let cell_dx: f32 = (d0_m * scale_x).max(0.35);
        let cell_dy: f32 = (d0_m * scale_y).max(0.35);
        let kernel_sum_est: f32 = FRAC_PI_3 * (splat_rx / cell_dx) * (splat_ry / cell_dy);
        let norm_w: f32 = (1.30 / kernel_sum_est.max(1.0)).clamp(0.04, 0.55);
        let px: &[f32] = snapshot.get_pos_x();
        let py: &[f32] = snapshot.get_pos_y();
        let vx: &[f32] = snapshot.get_vel_x();
        let vy: &[f32] = snapshot.get_vel_y();
        let dens_ratio: &[f32] = snapshot.get_density_ratio();
        let fw_i: i32 = fw as i32;
        let fh_i: i32 = fh as i32;
        let gx_grav: f32 = snapshot.get_gravity_x();
        let gy_grav: f32 = snapshot.get_gravity_y();
        let g_mag: f32 = (gx_grav * gx_grav + gy_grav * gy_grav).sqrt();
        let (up_x, up_y): (f32, f32) = if g_mag > 0.25 {
            (-gx_grav / g_mag, -gy_grav / g_mag)
        } else {
            (0.0, -1.0)
        };
        let Self {
            phi,
            phi_tmp,
            flow_u,
            flow_v,
            foam,
            grad_x,
            grad_y,
            surf_depth,
            surf_nx,
            surf_ny,
            caustic,
            ..
        } = self;
        phi[..len].fill(0.0);
        flow_u[..len].fill(0.0);
        flow_v[..len].fill(0.0);
        foam[..len].fill(0.0);
        surf_depth[..len].fill(0.0);
        surf_nx[..len].fill(0.0);
        surf_ny[..len].fill(0.0);
        caustic[..len].fill(0.0);
        let wall_mirror_m: f32 = r_splat_m * 0.92;
        for item_index in 0..item_count {
            let pxi: f32 = px[item_index];
            let pyi: f32 = py[item_index];
            let vxi: f32 = vx[item_index];
            let vyi: f32 = vy[item_index];
            let fx: f32 = pxi * scale_x;
            let fy: f32 = pyi * scale_y;
            let spd2: f32 = vxi * vxi + vyi * vyi;
            let foam_emit: f32 = if spd2 > 0.11 && dens_ratio[item_index] < 0.86 {
                ((spd2.sqrt() - 0.32) * 1.10).clamp(0.0, 0.90)
            } else {
                0.0
            };
            Self::splat_kernel_at(
                (phi, flow_u, flow_v, foam),
                (fw, fh),
                (fx, fy),
                (splat_rx, splat_ry),
                (norm_w, vxi, vyi, foam_emit),
            );
            if pxi < wall_mirror_m {
                Self::splat_kernel_at(
                    (phi, flow_u, flow_v, foam),
                    (fw, fh),
                    (-pxi * scale_x, fy),
                    (splat_rx, splat_ry),
                    (norm_w * 0.88, -vxi, vyi, 0.0),
                );
            } else if vw - pxi < wall_mirror_m {
                Self::splat_kernel_at(
                    (phi, flow_u, flow_v, foam),
                    (fw, fh),
                    ((2.0 * vw - pxi) * scale_x, fy),
                    (splat_rx, splat_ry),
                    (norm_w * 0.88, -vxi, vyi, 0.0),
                );
            }
            if pyi < wall_mirror_m {
                Self::splat_kernel_at(
                    (phi, flow_u, flow_v, foam),
                    (fw, fh),
                    (fx, -pyi * scale_y),
                    (splat_rx, splat_ry),
                    (norm_w * 0.88, vxi, -vyi, 0.0),
                );
            } else if vh - pyi < wall_mirror_m {
                Self::splat_kernel_at(
                    (phi, flow_u, flow_v, foam),
                    (fw, fh),
                    (fx, (2.0 * vh - pyi) * scale_y),
                    (splat_rx, splat_ry),
                    (norm_w * 0.88, vxi, -vyi, 0.0),
                );
            }
        }
        for idx in 0..len {
            let p_w: f32 = phi[idx];
            if p_w > 0.04 {
                let inv_p: f32 = 1.0 / p_w;
                flow_u[idx] *= inv_p;
                flow_v[idx] *= inv_p;
            } else {
                flow_u[idx] = 0.0;
                flow_v[idx] = 0.0;
            }
        }
        let bub_cnt: usize = snapshot.get_bubble_count().min(FLUID_MAX_BUBBLES);
        for bub in snapshot.get_bubbles().iter().take(bub_cnt) {
            if bub.get_foam_factor() > 0.35 {
                let bx: usize =
                    ((bub.get_x() * scale_x).round() as i32).clamp(0, fw_i - 1) as usize;
                let by: usize =
                    ((bub.get_y() * scale_y).round() as i32).clamp(0, fh_i - 1) as usize;
                let fade: f32 =
                    (1.0 - bub.get_age() / bub.get_lifetime().max(0.05)).clamp(0.0, 1.0);
                foam[by * fw + bx] += bub.get_foam_factor() * fade * 0.58;
            }
        }
        Self::blur_field_separable(phi, phi_tmp, fw, fh);
        Self::blur_field_separable(phi, phi_tmp, fw, fh);
        Self::blur_field_separable(phi, phi_tmp, fw, fh);
        Self::blur_field_separable(flow_u, phi_tmp, fw, fh);
        Self::blur_field_separable(flow_u, phi_tmp, fw, fh);
        Self::blur_field_separable(flow_v, phi_tmp, fw, fh);
        Self::blur_field_separable(flow_v, phi_tmp, fw, fh);
        Self::blur_field_separable(foam, phi_tmp, fw, fh);
        let dx_m: f32 = vw / ((fw.saturating_sub(1)).max(1) as f32);
        let dy_m: f32 = vh / ((fh.saturating_sub(1)).max(1) as f32);
        let inv_2dx: f32 = 0.5 / dx_m.max(1.0e-5);
        let inv_2dy: f32 = 0.5 / dy_m.max(1.0e-5);
        for pos_y in 0..fh {
            let ym: usize = pos_y.saturating_sub(1) * fw;
            let y0: usize = pos_y * fw;
            let yp: usize = (pos_y + 1).min(fh - 1) * fw;
            for pos_x in 0..fw {
                let xm: usize = pos_x.saturating_sub(1);
                let xp: usize = (pos_x + 1).min(fw - 1);
                let idx: usize = y0 + pos_x;
                grad_x[idx] = (phi[y0 + xp] - phi[y0 + xm]) * inv_2dx;
                grad_y[idx] = (phi[yp + pos_x] - phi[ym + pos_x]) * inv_2dy;
            }
        }
        let raw_step_fx: f32 = up_x * scale_x;
        let raw_step_fy: f32 = up_y * scale_y;
        let step_cell_mag: f32 = raw_step_fx.hypot(raw_step_fy).max(1.0e-4);
        let step_fx: f32 = raw_step_fx / step_cell_mag;
        let step_fy: f32 = raw_step_fy / step_cell_mag;
        let step_m: f32 = ((step_fx * dx_m).hypot(step_fy * dy_m)).max(1.0e-5);
        let max_march: usize = fw.max(fh) + 4;
        let max_fx_f: f32 = (fw.saturating_sub(1)) as f32;
        let max_fy_f: f32 = (fh.saturating_sub(1)) as f32;
        let tan_x: f32 = -up_y;
        let tan_y: f32 = up_x;
        for coord_y in 0..fh {
            let row: usize = coord_y * fw;
            for coord_x in 0..fw {
                let idx: usize = row + coord_x;
                let p0: f32 = phi[idx];
                if p0 <= FLUID_ISO_LOW * 0.82 {
                    continue;
                }
                if p0 <= FLUID_ISO_MID {
                    surf_depth[idx] = 0.0;
                    let gx_s: f32 = -grad_x[idx];
                    let gy_s: f32 = -grad_y[idx];
                    let g_len: f32 = gx_s.hypot(gy_s);
                    if g_len > 1.0e-3 {
                        let nx_u: f32 = gx_s / g_len;
                        let ny_u: f32 = gy_s / g_len;
                        let tan_comp: f32 = nx_u * tan_x + ny_u * tan_y;
                        surf_nx[idx] = tan_x * tan_comp;
                        surf_ny[idx] = tan_y * tan_comp;
                    }
                    continue;
                }
                let mut sx_prev: f32 = coord_x as f32;
                let mut sy_prev: f32 = coord_y as f32;
                let mut p_prev: f32 = p0;
                let mut found_surface: bool = false;
                let mut marched_m: f32 = 0.0;
                let mut hit_sx: f32 = sx_prev;
                let mut hit_sy: f32 = sy_prev;
                for step_i in 1..=max_march {
                    let sx_cur: f32 = sx_prev + step_fx;
                    let sy_cur: f32 = sy_prev + step_fy;
                    let out_x: bool = sx_cur < 0.0 || sx_cur > max_fx_f;
                    let out_y: bool = sy_cur < 0.0 || sy_cur > max_fy_f;
                    if out_x || out_y {
                        marched_m = (step_i as f32) * step_m;
                        hit_sx = sx_cur.clamp(0.0, max_fx_f);
                        hit_sy = sy_cur.clamp(0.0, max_fy_f);
                        break;
                    }
                    let p_cur: f32 = Self::sample_bilinear(phi, fw, fh, sx_cur, sy_cur);
                    if p_cur <= FLUID_ISO_MID {
                        let frac: f32 = ((p_prev - FLUID_ISO_MID) / (p_prev - p_cur).max(1.0e-4))
                            .clamp(0.0, 1.0);
                        marched_m = (((step_i - 1) as f32) + frac) * step_m;
                        hit_sx = sx_prev + step_fx * frac;
                        hit_sy = sy_prev + step_fy * frac;
                        found_surface = true;
                        break;
                    }
                    sx_prev = sx_cur;
                    sy_prev = sy_cur;
                    p_prev = p_cur;
                }
                surf_depth[idx] = marched_m;
                if found_surface {
                    let gx_s: f32 = -Self::sample_bilinear(grad_x, fw, fh, hit_sx, hit_sy);
                    let gy_s: f32 = -Self::sample_bilinear(grad_y, fw, fh, hit_sx, hit_sy);
                    let g_len: f32 = gx_s.hypot(gy_s);
                    if g_len > 1.0e-3 {
                        let nx_u: f32 = gx_s / g_len;
                        let ny_u: f32 = gy_s / g_len;
                        let tan_comp: f32 = nx_u * tan_x + ny_u * tan_y;
                        let cleaned_tan: f32 = if tan_comp.abs() < 0.008 {
                            0.0
                        } else {
                            tan_comp
                        };
                        surf_nx[idx] = tan_x * cleaned_tan;
                        surf_ny[idx] = tan_y * cleaned_tan;
                    }
                }
            }
        }
        Self::blur_field_separable(surf_nx, phi_tmp, fw, fh);
        Self::blur_field_separable(surf_ny, phi_tmp, fw, fh);
        for sample_y in 0..fh {
            let ym: usize = sample_y.saturating_sub(1) * fw;
            let y0: usize = sample_y * fw;
            let yp: usize = (sample_y + 1).min(fh - 1) * fw;
            for sample_x in 0..fw {
                let xm: usize = sample_x.saturating_sub(1);
                let xp: usize = (sample_x + 1).min(fw - 1);
                let idx: usize = y0 + sample_x;
                if phi[idx] <= FLUID_ISO_LOW * 0.85 {
                    caustic[idx] = 0.0;
                    continue;
                }
                let dnx_dx: f32 = (surf_nx[y0 + xp] - surf_nx[y0 + xm]) * 0.5;
                let dny_dy: f32 = (surf_ny[yp + sample_x] - surf_ny[ym + sample_x]) * 0.5;
                let conv: f32 = (-(dnx_dx + dny_dy) * 5.2).max(0.0);
                let flow_mag: f32 = flow_u[idx].hypot(flow_v[idx]);
                let slope_mag: f32 = surf_nx[idx].hypot(surf_ny[idx]);
                caustic[idx] = (conv + slope_mag * 0.65 + flow_mag * 0.18).clamp(0.0, 1.25);
            }
        }
        Self::blur_field_separable(caustic, phi_tmp, fw, fh);
    }

    /// Stamps crisp translucent rising underwater micro-bubbles within the aquarium interior cavity.
    ///
    /// # Arguments
    ///
    /// - `&FluidSimSnapshot` - Interpolated simulation snapshot containing active bubbles.
    /// - `usize` - Framebuffer width in pixels.
    /// - `usize` - Framebuffer height in pixels.
    /// - `&mut [u8]` - Destination RGBA8 framebuffer slice.
    fn stamp_rising_bubbles(
        snapshot: &FluidSimSnapshot,
        out_w: usize,
        out_h: usize,
        rgba: &mut [u8],
    ) {
        let bub_cnt: usize = snapshot.get_bubble_count().min(FLUID_MAX_BUBBLES);
        if bub_cnt == 0 {
            return;
        }
        let vw: f32 = snapshot.get_vessel_width_m().max(1.0e-4);
        let vh: f32 = snapshot.get_vessel_height_m().max(1.0e-4);
        let out_w_f: f32 = out_w as f32;
        let out_h_f: f32 = out_h as f32;
        let inner_x0: f32 = AQUARIUM_INNER_U0 * out_w_f;
        let inner_y0: f32 = AQUARIUM_INNER_V0 * out_h_f;
        let inner_w: f32 = (AQUARIUM_INNER_U1 - AQUARIUM_INNER_U0) * out_w_f;
        let inner_h: f32 = (AQUARIUM_INNER_V1 - AQUARIUM_INNER_V0) * out_h_f;
        let px_per_m_x: f32 = inner_w / vw;
        let px_per_m_y: f32 = inner_h / vh;
        let px_per_m: f32 = px_per_m_x.min(px_per_m_y);
        let min_x: i32 = (inner_x0.ceil() as i32).max(2);
        let max_x: i32 = ((inner_x0 + inner_w).floor() as i32).min((out_w as i32) - 2);
        let min_y: i32 = (inner_y0.ceil() as i32).max(2);
        let max_y: i32 = ((inner_y0 + inner_h).floor() as i32).min((out_h as i32) - 2);
        for bub in snapshot.get_bubbles().iter().take(bub_cnt) {
            let fade: f32 = (1.0 - bub.get_age() / bub.get_lifetime().max(0.05)).clamp(0.0, 1.0);
            if fade <= 0.04 {
                continue;
            }
            let cx: f32 = inner_x0 + bub.get_x() * px_per_m_x;
            let cy: f32 = inner_y0 + bub.get_y() * px_per_m_y;
            let rad_px: f32 = (bub.get_radius() * px_per_m).clamp(1.5, 5.0);
            let ir: i32 = (rad_px + 1.5).ceil() as i32;
            let x0: i32 = ((cx as i32) - ir).max(min_x);
            let x1: i32 = ((cx as i32) + ir).min(max_x);
            let y0: i32 = ((cy as i32) - ir).max(min_y);
            let y1: i32 = ((cy as i32) + ir).min(max_y);
            let inv_r: f32 = 1.0 / rad_px;
            let foam_f: f32 = bub.get_foam_factor();
            for py in y0..=y1 {
                let dy: f32 = ((py as f32) + 0.5 - cy) * inv_r;
                let dy2: f32 = dy * dy;
                if dy2 >= 1.2 {
                    continue;
                }
                let row: usize = (py as usize) * out_w * 4;
                for px in x0..=x1 {
                    let dx: f32 = ((px as f32) + 0.5 - cx) * inv_r;
                    let d2: f32 = dx * dx + dy2;
                    if d2 >= 1.05 {
                        continue;
                    }
                    let dist: f32 = d2.sqrt();
                    let edge: f32 = 1.0 - fluid_smoothstep(0.75, 1.02, dist);
                    let ring: f32 = fluid_smoothstep(0.45, 0.85, dist) * edge;
                    let spec_dx: f32 = dx + 0.36;
                    let spec_dy: f32 = dy + 0.38;
                    let spec: f32 = (1.0 - (spec_dx * spec_dx + spec_dy * spec_dy) * 3.8).max(0.0);
                    let alpha: f32 = ((ring * 0.45 + spec * 0.82 + foam_f * edge * 0.40) * fade)
                        .clamp(0.0, 0.88);
                    if alpha <= 0.01 {
                        continue;
                    }
                    let dst: usize = row + (px as usize) * 4;
                    let inv_a: f32 = 1.0 - alpha;
                    let tint_r: f32 = 220.0 + 35.0 * spec;
                    let tint_g: f32 = 246.0 + 9.0 * spec;
                    let tint_b: f32 = 255.0;
                    rgba[dst] = ((rgba[dst] as f32) * inv_a + tint_r * alpha) as u8;
                    rgba[dst + 1] = ((rgba[dst + 1] as f32) * inv_a + tint_g * alpha) as u8;
                    rgba[dst + 2] = ((rgba[dst + 2] as f32) * inv_a + tint_b * alpha) as u8;
                }
            }
        }
    }

    /// Renders `snapshot` directly into an existing RGBA8 byte buffer `rgba_out` sized `(width, height)` with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable optical liquid renderer.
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
        let out_w: usize = width.max(32) as usize;
        let out_h: usize = height.max(32) as usize;
        let needed: usize = out_w * out_h * 4;
        if rgba_out.len() != needed {
            rgba_out.resize(needed, 255);
        }
        let fw: usize = (out_w / 3).clamp(FLUID_FIELD_MIN_DIM, FLUID_FIELD_MAX_W);
        let fh: usize = (out_h / 3).clamp(FLUID_FIELD_MIN_DIM, FLUID_FIELD_MAX_H);
        self.ensure_field_capacity(fw, fh);
        self.build_optical_fields(snapshot);
        let gx: f32 = snapshot.get_gravity_x();
        let gy: f32 = snapshot.get_gravity_y();
        let g_mag: f32 = (gx * gx + gy * gy).sqrt();
        let (up_x, up_y): (f32, f32) = if g_mag > 0.25 {
            (-gx / g_mag, -gy / g_mag)
        } else {
            (0.0, -1.0)
        };
        let b_cnt: usize = snapshot
            .get_buoyant_body_count()
            .min(FLUID_MAX_BUOYANT_BODIES);
        let mut bodies_copy: [BuoyantBody; FLUID_MAX_BUOYANT_BODIES] =
            [BuoyantBody::default(); FLUID_MAX_BUOYANT_BODIES];
        bodies_copy[..b_cnt].copy_from_slice(&snapshot.get_buoyant_bodies()[..b_cnt]);
        let min_px: f32 = (out_w.min(out_h)) as f32;
        let params: FluidShadeParams = FluidShadeParams {
            out_w,
            out_h,
            field_w: fw,
            field_h: fh,
            vessel_w: snapshot.get_vessel_width_m().max(1.0e-4),
            vessel_h: snapshot.get_vessel_height_m().max(1.0e-4),
            up_x,
            up_y,
            corner_px: (min_px * FLUID_CORNER_RADIUS_RATIO).clamp(8.0, 22.0),
            body_count: b_cnt,
            bodies: bodies_copy,
        };
        let fields: FluidFieldViews<'_> = FluidFieldViews {
            phi: self.get_phi().as_slice(),
            flow_u: self.get_flow_u().as_slice(),
            flow_v: self.get_flow_v().as_slice(),
            foam: self.get_foam().as_slice(),
            grad_x: self.get_grad_x().as_slice(),
            grad_y: self.get_grad_y().as_slice(),
            surf_depth: self.get_surf_depth().as_slice(),
            surf_nx: self.get_surf_nx().as_slice(),
            surf_ny: self.get_surf_ny().as_slice(),
            caustic: self.get_caustic().as_slice(),
        };
        let dst_ptr: usize = rgba_out.as_mut_ptr() as usize;
        let row_stride: usize = out_w * 4;
        parallel_for_ranges(out_h, FLUID_RENDER_BAND_ROWS, |y0: usize, y1: usize| {
            let base: *mut u8 = dst_ptr as *mut u8;
            for pos_y in y0..y1 {
                // SAFETY: `parallel_for_ranges` partitions `[0, out_h)` into disjoint scanline bands within `rgba_out`.
                let row_slice: &mut [u8] =
                    unsafe { from_raw_parts_mut(base.add(pos_y * row_stride), row_stride) };
                shade_fluid_scanline(&params, &fields, pos_y, row_slice);
            }
        });
        Self::stamp_rising_bubbles(snapshot, out_w, out_h, rgba_out.as_mut_slice());
        self.set_last_width(out_w as u32);
        self.set_last_height(out_h as u32);
        (out_w as u32, out_h as u32)
    }

    /// Renders `snapshot` directly into a bounded zero-allocation `RenderBufferPool` slot tagged with `fence_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable optical liquid renderer.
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
}
