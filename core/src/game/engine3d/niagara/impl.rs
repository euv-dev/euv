use super::*;

/// Default glowing neon spark emitter preset for `NiagaraEmitterConfig3D`.
impl Default for NiagaraEmitterConfig3D {
    /// Creates a glowing neon spark burst configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default 3D Niagara emitter configuration.
    fn default() -> Self {
        Self {
            origin: Vec3::new(0.0, 0.5, 0.0),
            base_velocity: Vec3::new(0.0, 2.2, 2.5),
            velocity_spread: 1.6,
            min_lifetime: 0.35,
            max_lifetime: 0.95,
            start_size_m: 0.22,
            end_size_m: 0.04,
            start_color: Color::rgba(56, 189, 248, 235),
            end_color: Color::rgba(168, 85, 247, 0),
            drag: 1.4,
            turbulence: 1.8,
            restitution: 0.45,
            emissive_boost: 1.4,
        }
    }
}

/// Default 2,048-slot `NiagaraSystem3D`.
impl Default for NiagaraSystem3D {
    /// Creates a pre-allocated 2,048-slot `NiagaraSystem3D` with Earth gravity.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready zero-allocation 3D particle system.
    fn default() -> Self {
        Self::with_capacity(NIAGARA_DEFAULT_CAPACITY)
    }
}

/// SoA 3D particle emission, curl-noise kinematics, floor collision, and depth-tested billboard compositing for `NiagaraSystem3D`.
impl NiagaraSystem3D {
    /// Constructs a pre-allocated `NiagaraSystem3D` sized for `capacity` live 3D particles with zero runtime heap allocations.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum concurrent 3D particle slots (`>= 16`).
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated 3D Niagara particle pool.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap: usize = capacity.max(16);
        Self {
            capacity: cap,
            active_count: 0,
            gravity: Vec3::new(0.0, -9.81, 0.0),
            sim_time_secs: 0.0,
            ring_cursor: 0,
            rng_state: 0xD1B5_4A32_D192_ED03,
            pos_x: vec![0.0; cap],
            pos_y: vec![0.0; cap],
            pos_z: vec![0.0; cap],
            vel_x: vec![0.0; cap],
            vel_y: vec![0.0; cap],
            vel_z: vec![0.0; cap],
            age: vec![0.0; cap],
            lifetime: vec![0.0; cap],
            start_size: vec![0.0; cap],
            end_size: vec![0.0; cap],
            drag: vec![0.0; cap],
            turbulence: vec![0.0; cap],
            restitution: vec![0.0; cap],
            emissive_boost: vec![0.0; cap],
            start_color: vec![COLOR_TRANSPARENT; cap],
            end_color: vec![COLOR_TRANSPARENT; cap],
        }
    }

    /// Generates a deterministic pseudo-random `f32` in `[-1.0, 1.0)` advancing `state`.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Mutable PRNG state word.
    ///
    /// # Returns
    ///
    /// - `f32` - Signed pseudo-random scalar in `[-1.0, 1.0)`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    fn next_signed_f32(state: &mut u64) -> f32 {
        let next: u64 = state
            .wrapping_mul(NIAGARA_RNG_MULT)
            .wrapping_add(NIAGARA_RNG_INC);
        *state = next;
        let unit: f32 = ((next >> 40) as f32) * (1.0 / ((1_u32 << 24) as f32));
        unit * 2.0 - 1.0
    }

    /// Emits `count` 3D particles configured by `config` directly into the compacted SoA pool with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of particles to emit.
    /// - `&NiagaraEmitterConfig3D` - Emission origin, velocity, lifetime, and optical configuration.
    pub fn emit_burst(&mut self, count: usize, config: &NiagaraEmitterConfig3D) {
        let cap: usize = self.get_capacity();
        if cap == 0 || count == 0 {
            return;
        }
        let orig: Vec3 = config.get_origin();
        let base_v: Vec3 = config.get_base_velocity();
        let spread: f32 = config.get_velocity_spread().max(0.0);
        let min_life: f32 = config.get_min_lifetime().max(0.04);
        let life_span: f32 = (config.get_max_lifetime() - min_life).max(0.0);
        let s_size: f32 = config.get_start_size_m().max(0.01);
        let e_size: f32 = config.get_end_size_m().max(0.005);
        let s_col: Color = config.get_start_color();
        let e_col: Color = config.get_end_color();
        let drag_v: f32 = config.get_drag().max(0.0);
        let turb_v: f32 = config.get_turbulence().max(0.0);
        let rest_v: f32 = config.get_restitution().clamp(0.0, 0.95);
        let boost_v: f32 = config.get_emissive_boost().clamp(0.0, 4.0);
        let Self {
            active_count,
            ring_cursor,
            rng_state,
            pos_x,
            pos_y,
            pos_z,
            vel_x,
            vel_y,
            vel_z,
            age,
            lifetime,
            start_size,
            end_size,
            drag,
            turbulence,
            restitution,
            emissive_boost,
            start_color,
            end_color,
            ..
        } = self;
        let mut live: usize = *active_count;
        let mut cursor: usize = *ring_cursor;
        let mut rng: u64 = *rng_state;
        for _ in 0..count {
            let slot: usize = if live < cap {
                let assigned: usize = live;
                live += 1;
                assigned
            } else {
                let assigned: usize = cursor % cap;
                cursor = (assigned + 1) % cap;
                assigned
            };
            let rx: f32 = Self::next_signed_f32(&mut rng);
            let ry: f32 = Self::next_signed_f32(&mut rng);
            let rz: f32 = Self::next_signed_f32(&mut rng);
            let r_life: f32 = (Self::next_signed_f32(&mut rng) * 0.5 + 0.5).clamp(0.0, 1.0);
            pos_x[slot] = orig.get_x();
            pos_y[slot] = orig.get_y();
            pos_z[slot] = orig.get_z();
            vel_x[slot] = base_v.get_x() + rx * spread;
            vel_y[slot] = base_v.get_y() + ry * spread;
            vel_z[slot] = base_v.get_z() + rz * spread;
            age[slot] = 0.0;
            lifetime[slot] = min_life + life_span * r_life;
            start_size[slot] = s_size;
            end_size[slot] = e_size;
            drag[slot] = drag_v;
            turbulence[slot] = turb_v;
            restitution[slot] = rest_v;
            emissive_boost[slot] = boost_v;
            start_color[slot] = s_col;
            end_color[slot] = e_col;
        }
        *active_count = live;
        *ring_cursor = cursor;
        *rng_state = rng;
    }

    /// Advances all active 3D particles by `dt_secs` with gravity, drag, curl-noise turbulence, and ground bounce, returning remaining active count.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation timestep in seconds.
    /// - `f32` - Ground plane Y elevation in meters for bounce collision.
    ///
    /// # Returns
    ///
    /// - `usize` - Remaining active particle count.
    pub fn update(&mut self, dt_secs: f32, ground_y: f32) -> usize {
        self.update_with_roofs(dt_secs, ground_y, &[])
    }

    /// Advances all active 3D particles by `dt_secs` with gravity, drag, curl-noise turbulence, overhead roof/canopy rain occlusion, and ground bounce.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation timestep in seconds.
    /// - `f32` - Ground plane Y elevation in meters for bounce collision.
    /// - `&[AxisAlignedBox3D]` - World-space AABBs of overhead roofs, canopies, bus shelters, tunnels, and bridge decks blocking falling rain streaks.
    ///
    /// # Returns
    ///
    /// - `usize` - Remaining active particle count.
    pub fn update_with_roofs(
        &mut self,
        dt_secs: f32,
        ground_y: f32,
        roof_aabbs: &[AxisAlignedBox3D],
    ) -> usize {
        let safe_dt: f32 = dt_secs.clamp(0.0, 0.1);
        if safe_dt <= 0.0 || self.get_active_count() == 0 {
            return self.get_active_count();
        }
        let sim_t: f32 = self.get_sim_time_secs() + safe_dt;
        self.set_sim_time_secs(sim_t);
        let grav: Vec3 = self.get_gravity();
        let gx_dt: f32 = grav.get_x() * safe_dt;
        let gy_dt: f32 = grav.get_y() * safe_dt;
        let gz_dt: f32 = grav.get_z() * safe_dt;
        let Self {
            active_count,
            pos_x,
            pos_y,
            pos_z,
            vel_x,
            vel_y,
            vel_z,
            age,
            lifetime,
            start_size,
            end_size,
            drag,
            turbulence,
            restitution,
            emissive_boost,
            start_color,
            end_color,
            ..
        } = self;
        let mut live: usize = *active_count;
        let mut idx: usize = 0;
        while idx < live {
            let next_age: f32 = age[idx] + safe_dt;
            if next_age >= lifetime[idx] {
                live -= 1;
                if idx < live {
                    pos_x[idx] = pos_x[live];
                    pos_y[idx] = pos_y[live];
                    pos_z[idx] = pos_z[live];
                    vel_x[idx] = vel_x[live];
                    vel_y[idx] = vel_y[live];
                    vel_z[idx] = vel_z[live];
                    age[idx] = age[live];
                    lifetime[idx] = lifetime[live];
                    start_size[idx] = start_size[live];
                    end_size[idx] = end_size[live];
                    drag[idx] = drag[live];
                    turbulence[idx] = turbulence[live];
                    restitution[idx] = restitution[live];
                    emissive_boost[idx] = emissive_boost[live];
                    start_color[idx] = start_color[live];
                    end_color[idx] = end_color[live];
                }
                continue;
            }
            age[idx] = next_age;
            let px: f32 = pos_x[idx];
            let py: f32 = pos_y[idx];
            let pz: f32 = pos_z[idx];
            let turb: f32 = turbulence[idx];
            let (tx, ty, tz): (f32, f32, f32) = if turb > 1.0e-4 {
                let phase_x: f32 = py * 1.7 + sim_t * 3.1;
                let phase_y: f32 = pz * 1.7 - sim_t * 2.7;
                let phase_z: f32 = px * 1.7 + sim_t * 2.3;
                (
                    phase_x.sin() * turb * safe_dt,
                    phase_y.cos() * turb * 0.5 * safe_dt,
                    phase_z.sin() * turb * safe_dt,
                )
            } else {
                (0.0, 0.0, 0.0)
            };
            let damp: f32 = (1.0 - drag[idx] * safe_dt).clamp(0.0, 1.0);
            let mut nvx: f32 = (vel_x[idx] + gx_dt + tx) * damp;
            let mut nvy: f32 = (vel_y[idx] + gy_dt + ty) * damp;
            let mut nvz: f32 = (vel_z[idx] + gz_dt + tz) * damp;
            let npx: f32 = nvx * safe_dt + px;
            let mut npy: f32 = nvy * safe_dt + py;
            let npz: f32 = nvz * safe_dt + pz;
            if nvy < -8.0 && !roof_aabbs.is_empty() {
                let hit_roof: bool = roof_aabbs.iter().any(|roof: &AxisAlignedBox3D| {
                    let rmin: Vec3 = roof.get_min();
                    let rmax: Vec3 = roof.get_max();
                    let in_xz_next: bool = npx >= rmin.get_x()
                        && npx <= rmax.get_x()
                        && npz >= rmin.get_z()
                        && npz <= rmax.get_z();
                    let in_xz_prev: bool = px >= rmin.get_x()
                        && px <= rmax.get_x()
                        && pz >= rmin.get_z()
                        && pz <= rmax.get_z();
                    let under_or_hit: bool = npy <= rmax.get_y();
                    (in_xz_next || in_xz_prev) && under_or_hit
                });
                if hit_roof {
                    live -= 1;
                    if idx < live {
                        pos_x[idx] = pos_x[live];
                        pos_y[idx] = pos_y[live];
                        pos_z[idx] = pos_z[live];
                        vel_x[idx] = vel_x[live];
                        vel_y[idx] = vel_y[live];
                        vel_z[idx] = vel_z[live];
                        age[idx] = age[live];
                        lifetime[idx] = lifetime[live];
                        start_size[idx] = start_size[live];
                        end_size[idx] = end_size[live];
                        drag[idx] = drag[live];
                        turbulence[idx] = turbulence[live];
                        restitution[idx] = restitution[live];
                        emissive_boost[idx] = emissive_boost[live];
                        start_color[idx] = start_color[live];
                        end_color[idx] = end_color[live];
                    }
                    continue;
                }
            }
            if npy < ground_y {
                npy = ground_y;
                if nvy < 0.0 {
                    nvy = -nvy * restitution[idx];
                    nvx *= 0.84;
                    nvz *= 0.84;
                }
            }
            pos_x[idx] = npx;
            pos_y[idx] = npy;
            pos_z[idx] = npz;
            vel_x[idx] = nvx;
            vel_y[idx] = nvy;
            vel_z[idx] = nvz;
            idx += 1;
        }
        *active_count = live;
        live
    }

    /// Clears all live 3D particles in O(1) while retaining pre-allocated SoA capacities.
    pub fn clear(&mut self) {
        self.set_active_count(0);
        let Self { ring_cursor, .. } = self;
        *ring_cursor = 0;
    }

    /// Projects and depth-tests all active 3D Niagara particles onto `rgba_out` using the reverse-Z `depth_buffer`, returning rendered particle count.
    ///
    /// # Arguments
    ///
    /// - `&Mat4` - Active frame view-projection matrix.
    /// - `f32` - Projected viewport focal length in pixels.
    /// - `(usize, usize)` - Target framebuffer `(width, height)` in pixels.
    /// - `&[f32]` - Reverse-Z `1/w` depth buffer (`0.0` = sky, larger = nearer).
    /// - `&mut [u8]` - Target RGBA8 framebuffer updated with depth-tested glowing billboards.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of visible 3D particles composited onto the framebuffer.
    pub fn composite_depth_tested(
        &self,
        view_proj: &Mat4,
        focal_px: f32,
        dims: (usize, usize),
        depth_buffer: &[f32],
        rgba_out: &mut [u8],
    ) -> usize {
        let (width, height): (usize, usize) = dims;
        let live: usize = self.get_active_count();
        if live == 0
            || width == 0
            || height == 0
            || depth_buffer.len() < width * height
            || rgba_out.len() < width * height * 4
        {
            return 0;
        }
        let w_f: f32 = width as f32;
        let h_f: f32 = height as f32;
        let w_max: i32 = (width as i32) - 1;
        let h_max: i32 = (height as i32) - 1;
        let mut drawn: usize = 0;
        let Self {
            pos_x,
            pos_y,
            pos_z,
            age,
            lifetime,
            start_size,
            end_size,
            emissive_boost,
            start_color,
            end_color,
            ..
        } = self;
        for idx in 0..live {
            let world_pt: Vec3 = Vec3::new(pos_x[idx], pos_y[idx], pos_z[idx]);
            let clip: [f32; 4] = view_proj.mul_point4(world_pt);
            if clip[3] <= NIAGARA_NEAR_CLIP_M {
                continue;
            }
            let inv_w: f32 = 1.0 / clip[3];
            let sx: f32 = (clip[0] * inv_w * 0.5 + 0.5) * w_f;
            let sy: f32 = (0.5 - clip[1] * inv_w * 0.5) * h_f;
            let life_t: f32 = (age[idx] / lifetime[idx].max(1.0e-4)).clamp(0.0, 1.0);
            let world_rad: f32 = start_size[idx] + (end_size[idx] - start_size[idx]) * life_t;
            let px_rad: f32 =
                (world_rad * focal_px * inv_w).clamp(1.0, NIAGARA_MAX_BILLBOARD_RADIUS_PX);
            let x0: i32 = ((sx - px_rad).floor() as i32).max(0);
            let x1: i32 = ((sx + px_rad).ceil() as i32).min(w_max);
            let y0: i32 = ((sy - px_rad).floor() as i32).max(0);
            let y1: i32 = ((sy + px_rad).ceil() as i32).min(h_max);
            if x0 > x1 || y0 > y1 {
                continue;
            }
            let c0: Color = start_color[idx];
            let c1: Color = end_color[idx];
            let keep: f32 = 1.0 - life_t;
            let boost: f32 = emissive_boost[idx];
            let cr: f32 = ((c0.get_red() as f32) * keep + (c1.get_red() as f32) * life_t) * boost;
            let cg: f32 =
                ((c0.get_green() as f32) * keep + (c1.get_green() as f32) * life_t) * boost;
            let cb: f32 = ((c0.get_blue() as f32) * keep + (c1.get_blue() as f32) * life_t) * boost;
            let base_alpha: f32 =
                (((c0.get_alpha() as f32) * keep + (c1.get_alpha() as f32) * life_t) / 255.0)
                    .clamp(0.0, 1.0);
            if base_alpha <= 0.01 {
                continue;
            }
            let is_smoke: bool = boost <= 0.55;
            let spin: f32 = ((idx as f32) * 2.399_963 + life_t * 1.4).rem_euclid(TAU);
            let (sin_spin, cos_spin): (f32, f32) = spin.sin_cos();
            let inv_rad: f32 = 1.0 / px_rad.max(1.0);
            let inv_rad_sq: f32 = inv_rad * inv_rad;
            let mut wrote_any: bool = false;
            for py in y0..=y1 {
                let dy: f32 = (py as f32) + 0.5 - sy;
                let dy2: f32 = dy * dy;
                let row_off: usize = (py as usize) * width;
                for px in x0..=x1 {
                    let dx: f32 = (px as f32) + 0.5 - sx;
                    let norm_dist_sq: f32 = (dx * dx + dy2) * inv_rad_sq;
                    if norm_dist_sq >= 1.0 {
                        continue;
                    }
                    let pix_idx: usize = row_off + (px as usize);
                    if inv_w < depth_buffer[pix_idx] {
                        continue;
                    }
                    let (alpha, shade_mul): (f32, f32) = if is_smoke {
                        let norm_horiz: f32 = dx * inv_rad;
                        let norm_vert: f32 = dy * inv_rad;
                        let rot_horiz: f32 = norm_horiz * cos_spin - norm_vert * sin_spin;
                        let rot_vert: f32 = norm_horiz * sin_spin + norm_vert * cos_spin;
                        let wisp_primary: f32 = ((rot_horiz * 3.1 + rot_vert * 2.2 + (idx as f32))
                            .sin()
                            * (rot_horiz * 2.4 - rot_vert * 3.5 + life_t * 2.0).cos())
                            * 0.5
                            + 0.5;
                        let wisp_detail: f32 =
                            ((rot_horiz * 5.7 - rot_vert * 4.9 - (idx as f32) * 0.7).cos()) * 0.5
                                + 0.5;
                        let wisp: f32 = wisp_primary * 0.65 + wisp_detail * 0.35;
                        let rad_env: f32 = (1.0 - norm_dist_sq).powi(2);
                        let puff_alpha: f32 =
                            (base_alpha * rad_env * (0.42 + 0.78 * wisp) * 0.78).clamp(0.0, 0.85);
                        let top_lit: f32 =
                            (0.74 - norm_vert * 0.24 + wisp * 0.14).clamp(0.45, 1.15);
                        (puff_alpha, top_lit)
                    } else {
                        let falloff: f32 = (1.0 - norm_dist_sq) * (1.0 - norm_dist_sq);
                        ((base_alpha * falloff).clamp(0.0, 1.0), 1.0)
                    };
                    if alpha <= 0.006 {
                        continue;
                    }
                    let inv_alpha: f32 = 1.0 - alpha;
                    let off: usize = pix_idx * 4;
                    let out_red: f32 = ((rgba_out[off] as f32) * inv_alpha
                        + cr * shade_mul * alpha)
                        .clamp(0.0, 255.0);
                    let out_green: f32 = ((rgba_out[off + 1] as f32) * inv_alpha
                        + cg * shade_mul * alpha)
                        .clamp(0.0, 255.0);
                    let out_blue: f32 = ((rgba_out[off + 2] as f32) * inv_alpha
                        + cb * shade_mul * alpha)
                        .clamp(0.0, 255.0);
                    rgba_out[off] = out_red as u8;
                    rgba_out[off + 1] = out_green as u8;
                    rgba_out[off + 2] = out_blue as u8;
                    wrote_any = true;
                }
            }
            if wrote_any {
                drawn += 1;
            }
        }
        drawn
    }

    /// Appends hardware-instanced `GpuWorld3dInstance` records for all live, in-frustum 3D Niagara particles directly into `out_instances` with zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active 3D Niagara particle pool.
    /// - `Vec3` - Active camera world position in meters.
    /// - `f32` - Squared maximum draw distance in square meters.
    /// - `Option<&Frustum3D>` - Optional view frustum for sphere culling.
    /// - `&mut Vec<GpuWorld3dInstance>` - Destination per-frame instance buffer appended in place.
    ///
    /// # Returns
    ///
    /// - `u32` - Number of particle instances appended to `out_instances`.
    pub(crate) fn append_gpu_world3d_instances(
        &self,
        cam_pos: Vec3,
        draw_dist_sq: f32,
        frustum: Option<&Frustum3D>,
        out_instances: &mut Vec<GpuWorld3dInstance>,
    ) -> u32 {
        let live: usize = self.get_active_count();
        if live == 0 {
            return 0;
        }
        let Self {
            pos_x,
            pos_y,
            pos_z,
            vel_x,
            vel_y,
            vel_z,
            age,
            lifetime,
            start_size,
            end_size,
            emissive_boost,
            start_color,
            end_color,
            ..
        } = self;
        let mut emitted: u32 = 0;
        for slot in 0..live {
            let world_pos: Vec3 = Vec3::new(pos_x[slot], pos_y[slot], pos_z[slot]);
            let dist_sq: f32 = world_pos.sub(cam_pos).length_sq();
            if dist_sq > draw_dist_sq || dist_sq < NIAGARA_NEAR_CLIP_M * NIAGARA_NEAR_CLIP_M {
                continue;
            }
            let life_ratio: f32 = (age[slot] / lifetime[slot].max(1.0e-4)).clamp(0.0, 1.0);
            let keep_ratio: f32 = 1.0 - life_ratio;
            let base_rad: f32 = start_size[slot] + (end_size[slot] - start_size[slot]) * life_ratio;
            if base_rad <= 0.005 {
                continue;
            }
            let start_col: Color = start_color[slot];
            let end_col: Color = end_color[slot];
            let raw_alpha: f32 = (((start_col.get_alpha() as f32) * keep_ratio
                + (end_col.get_alpha() as f32) * life_ratio)
                / 255.0)
                .clamp(0.0, 1.0);
            let fade_in: f32 = (life_ratio / 0.14).clamp(0.0, 1.0);
            let fade_out: f32 = (keep_ratio * keep_ratio).clamp(0.0, 1.0);
            let alpha_norm: f32 = (raw_alpha * fade_in * (0.25 + 0.75 * fade_out)).clamp(0.0, 1.0);
            if alpha_norm <= 0.015 {
                continue;
            }
            let radius_meters: f32 = base_rad.max(0.04);
            if let Some(active_frustum) = frustum {
                let bounds: AxisAlignedBox3D = AxisAlignedBox3D::new(
                    world_pos.sub(Vec3::splat(radius_meters * 2.2)),
                    world_pos.add(Vec3::splat(radius_meters * 2.2)),
                );
                if !active_frustum.intersects_bounds(&bounds) {
                    continue;
                }
            }
            let red_srgb: f32 = (((start_col.get_red() as f32) * keep_ratio
                + (end_col.get_red() as f32) * life_ratio)
                / 255.0)
                .clamp(0.0, 1.0);
            let green_srgb: f32 = (((start_col.get_green() as f32) * keep_ratio
                + (end_col.get_green() as f32) * life_ratio)
                / 255.0)
                .clamp(0.0, 1.0);
            let blue_srgb: f32 = (((start_col.get_blue() as f32) * keep_ratio
                + (end_col.get_blue() as f32) * life_ratio)
                / 255.0)
                .clamp(0.0, 1.0);
            let red_lin: f32 = red_srgb * red_srgb;
            let green_lin: f32 = green_srgb * green_srgb;
            let blue_lin: f32 = blue_srgb * blue_srgb;
            let boost_val: f32 = emissive_boost[slot];
            let vel_vec: Vec3 = Vec3::new(vel_x[slot], vel_y[slot], vel_z[slot]);
            let speed_mps: f32 = vel_vec.length();
            let seed_val: f32 =
                (((slot as f32) * 0.754_877_7 + lifetime[slot] * 1.31).fract()).clamp(0.01, 0.99);
            let is_spark: bool = boost_val > 0.55;
            let (model_elems, emissive_scale): ([f32; 16], f32) = if is_spark {
                let axis_fwd: Vec3 = if speed_mps > 0.25 {
                    vel_vec.scale(1.0 / speed_mps)
                } else {
                    Vec3::new(0.0, 1.0, 0.0)
                };
                let stretch_len: f32 = radius_meters * (1.25 + (speed_mps * 0.12).min(3.2));
                let cross_rad: f32 = radius_meters * 0.65;
                (
                    [
                        cross_rad,
                        stretch_len,
                        life_ratio,
                        0.0,
                        0.0,
                        cross_rad,
                        0.0,
                        0.0,
                        axis_fwd.get_x(),
                        axis_fwd.get_y(),
                        axis_fwd.get_z(),
                        0.0,
                        world_pos.get_x(),
                        world_pos.get_y(),
                        world_pos.get_z(),
                        10.0,
                    ],
                    boost_val * (0.75 + alpha_norm * 0.65),
                )
            } else {
                let spin_dir: f32 = if (slot & 1) == 0 { 1.0 } else { -1.0 };
                let spin_rad: f32 = seed_val * TAU + spin_dir * life_ratio * 2.1;
                let puff_rad: f32 = radius_meters * 1.35;
                (
                    [
                        puff_rad,
                        spin_rad,
                        life_ratio,
                        0.0,
                        0.0,
                        puff_rad,
                        0.0,
                        0.0,
                        vel_vec.get_x(),
                        vel_vec.get_y(),
                        vel_vec.get_z(),
                        0.0,
                        world_pos.get_x(),
                        world_pos.get_y(),
                        world_pos.get_z(),
                        9.0,
                    ],
                    0.18 * boost_val,
                )
            };
            out_instances.push(GpuWorld3dInstance::new(
                model_elems,
                [red_lin, green_lin, blue_lin, alpha_norm],
                [
                    red_lin * emissive_scale,
                    green_lin * emissive_scale,
                    blue_lin * emissive_scale,
                    seed_val,
                ],
            ));
            emitted = emitted.saturating_add(1);
        }
        if emitted > 1 {
            let count: usize = emitted as usize;
            let start_off: usize = out_instances.len().saturating_sub(count);
            let slice: &mut [GpuWorld3dInstance] = &mut out_instances[start_off..];
            /// Applies an in-place cycle permutation to `slice` without allocating a copy buffer.
            ///
            /// # Arguments
            ///
            /// - `&mut [GpuWorld3dInstance]` - Particle instance slice reordered in place.
            /// - `&mut [usize]` - Source-index permutation consumed in place.
            fn apply_cycle_perm(slice: &mut [GpuWorld3dInstance], perm: &mut [usize]) {
                let count: usize = perm.len();
                for start_i in 0..count {
                    if perm[start_i] == start_i {
                        continue;
                    }
                    let saved: GpuWorld3dInstance = slice[start_i];
                    let mut cur: usize = start_i;
                    loop {
                        let next: usize = perm[cur];
                        perm[cur] = cur;
                        if next == start_i {
                            slice[cur] = saved;
                            break;
                        }
                        slice[cur] = slice[next];
                        cur = next;
                    }
                }
            }
            if count <= 256 {
                let mut keyed_stack: [(u32, usize); 256] = [(0, 0); 256];
                let mut scratch_stack: [(u32, usize); 256] = [(0, 0); 256];
                let mut perm_stack: [usize; 256] = [0; 256];
                for (rel_idx, inst) in slice.iter().enumerate() {
                    let model: [f32; 16] = inst.get_model();
                    let dx: f32 = model[12] - cam_pos.get_x();
                    let dy: f32 = model[13] - cam_pos.get_y();
                    let dz: f32 = model[14] - cam_pos.get_z();
                    let dist_sq: f32 = (dx * dx + dy * dy + dz * dz).max(0.0);
                    let inv_bits: u32 = u32::MAX - dist_sq.to_bits();
                    keyed_stack[rel_idx] = (inv_bits, rel_idx);
                }
                radix_sort_by_u64_key_slice(
                    &mut keyed_stack[..count],
                    &mut scratch_stack[..count],
                    |pair: &(u32, usize)| u64::from(pair.0),
                );
                for (dst_idx, &(_, src_idx)) in keyed_stack[..count].iter().enumerate() {
                    perm_stack[dst_idx] = src_idx;
                }
                apply_cycle_perm(slice, &mut perm_stack[..count]);
            } else {
                let mut keyed: Vec<(u32, usize)> = Vec::with_capacity(count);
                for (rel_idx, inst) in slice.iter().enumerate() {
                    let model: [f32; 16] = inst.get_model();
                    let dx: f32 = model[12] - cam_pos.get_x();
                    let dy: f32 = model[13] - cam_pos.get_y();
                    let dz: f32 = model[14] - cam_pos.get_z();
                    let dist_sq: f32 = (dx * dx + dy * dy + dz * dz).max(0.0);
                    let inv_bits: u32 = u32::MAX - dist_sq.to_bits();
                    keyed.push((inv_bits, rel_idx));
                }
                let mut key_scratch: Vec<(u32, usize)> = Vec::new();
                radix_sort_by_u64_key(
                    keyed.as_mut_slice(),
                    &mut key_scratch,
                    |pair: &(u32, usize)| u64::from(pair.0),
                );
                let mut perm: Vec<usize> = vec![0; count];
                for (dst_idx, &(_, src_idx)) in keyed.iter().enumerate() {
                    perm[dst_idx] = src_idx;
                }
                apply_cycle_perm(slice, perm.as_mut_slice());
            }
        }
        emitted
    }
}
