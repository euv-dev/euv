use super::*;

/// Construction helpers for `BuoyantBody`.
impl BuoyantBody {
    /// Creates a stationary `BuoyantBody` positioned at `pos` with physical radius and material density.
    ///
    /// # Arguments
    ///
    /// - `BuoyantBodyKind` - Visual and physical body classification.
    /// - `[f32; 2]` - Initial center `[x_m, y_m]` inside the vessel.
    /// - `f32` - Initial orientation angle in radians.
    /// - `f32` - Characteristic radius in meters.
    /// - `f32` - Material density in `kg/m³`.
    /// - `f32` - Initial submerged volume fraction in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed buoyant body.
    #[must_use]
    pub fn with_pose(
        kind: BuoyantBodyKind,
        pos: [f32; 2],
        angle: f32,
        radius: f32,
        density_kgm3: f32,
        submerged_fraction: f32,
    ) -> Self {
        Self {
            kind,
            x: pos[0],
            y: pos[1],
            vx: 0.0,
            vy: 0.0,
            angle,
            omega: 0.0,
            radius,
            density_kgm3,
            submerged_fraction,
        }
    }
}

/// Construction helpers for `FluidBubble`.
impl FluidBubble {
    /// Spawns a freshly entrained foam or rising micro-bubble at `pos` with initial velocity `vel`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 2]` - Initial position `[x_m, y_m]` inside the vessel.
    /// - `[f32; 2]` - Initial velocity `[vx_mps, vy_mps]`.
    /// - `f32` - Bubble radius in meters.
    /// - `f32` - Maximum lifetime in seconds.
    /// - `f32` - Initial foam factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Newly spawned fluid bubble.
    #[must_use]
    pub fn spawn(
        pos: [f32; 2],
        vel: [f32; 2],
        radius: f32,
        lifetime: f32,
        foam_factor: f32,
    ) -> Self {
        Self {
            x: pos[0],
            y: pos[1],
            vx: vel[0],
            vy: vel[1],
            radius,
            age: 0.0,
            lifetime,
            foam_factor,
        }
    }
}

/// Default handheld physical glass vessel liquid configuration.
impl Default for GyroLiquidConfig {
    /// Creates the default physical handheld water configuration (`12 cm × 9 cm`, 48% filled, 20 °C water).
    ///
    /// # Returns
    ///
    /// - `Self` - Default liquid configuration.
    fn default() -> Self {
        Self {
            vessel_width_m: DEFAULT_VESSEL_WIDTH_M,
            vessel_height_m: DEFAULT_VESSEL_HEIGHT_M,
            fill_ratio: FLUID_DEFAULT_FILL_RATIO,
            viscosity_scale: 1.0,
            surface_tension_scale: 1.0,
            buoyant_bodies_enabled: true,
            substeps: FLUID_DEFAULT_SUBSTEPS,
            solver_iterations: FLUID_DEFAULT_SOLVER_ITERS,
            base_particle_count: FLUID_BASE_PARTICLES_HALF_FILL,
        }
    }
}

/// Default pre-allocated empty simulation snapshot ready for zero-allocation double buffering.
impl Default for FluidSimSnapshot {
    /// Allocates a fixed-capacity `FluidSimSnapshot` so subsequent captures perform zero heap allocations.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated fluid simulation snapshot.
    fn default() -> Self {
        Self {
            vessel_width_m: DEFAULT_VESSEL_WIDTH_M,
            vessel_height_m: DEFAULT_VESSEL_HEIGHT_M,
            kernel_radius_m: 0.008,
            particle_count: 0,
            bubble_count: 0,
            buoyant_body_count: 0,
            gravity_x: 0.0,
            gravity_y: STANDARD_GRAVITY_MPS2,
            gravity_z: 0.0,
            sim_time_secs: 0.0,
            pos_x: vec![0.0; FLUID_MAX_PARTICLES],
            pos_y: vec![0.0; FLUID_MAX_PARTICLES],
            vel_x: vec![0.0; FLUID_MAX_PARTICLES],
            vel_y: vec![0.0; FLUID_MAX_PARTICLES],
            density_ratio: vec![1.0; FLUID_MAX_PARTICLES],
            buoyant_bodies: vec![BuoyantBody::default(); FLUID_MAX_BUOYANT_BODIES],
            bubbles: vec![FluidBubble::default(); FLUID_MAX_BUBBLES],
        }
    }
}

/// Zero-allocation render-time snapshot interpolation for `FluidSimSnapshot`.
impl InterpolatableState for FluidSimSnapshot {
    /// Returns a newly interpolated `FluidSimSnapshot` at normalized fraction `alpha`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previous fixed-step snapshot.
    /// - `&Self` - Current fixed-step snapshot.
    /// - `f32` - Interpolation alpha in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated snapshot.
    fn interpolate(&self, next: &Self, alpha: f32) -> Self {
        let mut out: Self = Self::default();
        self.interpolate_into(next, alpha, &mut out);
        out
    }

    /// Copies all active lanes from `src` into `self` without heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable destination snapshot.
    /// - `&Self` - Source snapshot to copy.
    fn copy_from_snapshot(&mut self, src: &Self) {
        let n: usize = src.get_particle_count().min(FLUID_MAX_PARTICLES);
        let b_count: usize = src.get_buoyant_body_count().min(FLUID_MAX_BUOYANT_BODIES);
        let bub_count: usize = src.get_bubble_count().min(FLUID_MAX_BUBBLES);
        self.set_vessel_width_m(src.get_vessel_width_m());
        self.set_vessel_height_m(src.get_vessel_height_m());
        self.set_kernel_radius_m(src.get_kernel_radius_m());
        self.set_particle_count(n);
        self.set_buoyant_body_count(b_count);
        self.set_bubble_count(bub_count);
        self.set_gravity_x(src.get_gravity_x());
        self.set_gravity_y(src.get_gravity_y());
        self.set_gravity_z(src.get_gravity_z());
        self.set_sim_time_secs(src.get_sim_time_secs());
        if self.get_pos_x().len() < FLUID_MAX_PARTICLES {
            self.get_mut_pos_x().resize(FLUID_MAX_PARTICLES, 0.0);
            self.get_mut_pos_y().resize(FLUID_MAX_PARTICLES, 0.0);
            self.get_mut_vel_x().resize(FLUID_MAX_PARTICLES, 0.0);
            self.get_mut_vel_y().resize(FLUID_MAX_PARTICLES, 0.0);
            self.get_mut_density_ratio()
                .resize(FLUID_MAX_PARTICLES, 1.0);
        }
        if self.get_buoyant_bodies().len() < FLUID_MAX_BUOYANT_BODIES {
            self.get_mut_buoyant_bodies()
                .resize(FLUID_MAX_BUOYANT_BODIES, BuoyantBody::default());
        }
        if self.get_bubbles().len() < FLUID_MAX_BUBBLES {
            self.get_mut_bubbles()
                .resize(FLUID_MAX_BUBBLES, FluidBubble::default());
        }
        self.get_mut_pos_x()[..n].copy_from_slice(&src.get_pos_x()[..n]);
        self.get_mut_pos_y()[..n].copy_from_slice(&src.get_pos_y()[..n]);
        self.get_mut_vel_x()[..n].copy_from_slice(&src.get_vel_x()[..n]);
        self.get_mut_vel_y()[..n].copy_from_slice(&src.get_vel_y()[..n]);
        self.get_mut_density_ratio()[..n].copy_from_slice(&src.get_density_ratio()[..n]);
        self.get_mut_buoyant_bodies()[..b_count]
            .copy_from_slice(&src.get_buoyant_bodies()[..b_count]);
        self.get_mut_bubbles()[..bub_count].copy_from_slice(&src.get_bubbles()[..bub_count]);
    }

    /// Interpolates between `self` and `next` at `alpha` directly into `out` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previous fixed-step snapshot.
    /// - `&Self` - Current fixed-step snapshot.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    /// - `&mut Self` - Pre-allocated destination snapshot.
    fn interpolate_into(&self, next: &Self, alpha: f32, out: &mut Self) {
        let t: f32 = alpha.clamp(0.0, 1.0);
        let omt: f32 = 1.0 - t;
        let n_prev: usize = self.get_particle_count();
        let n_next: usize = next.get_particle_count().min(FLUID_MAX_PARTICLES);
        if n_prev != n_next {
            out.copy_from_snapshot(next);
            return;
        }
        out.copy_from_snapshot(next);
        out.set_vessel_width_m(self.get_vessel_width_m() * omt + next.get_vessel_width_m() * t);
        out.set_vessel_height_m(self.get_vessel_height_m() * omt + next.get_vessel_height_m() * t);
        out.set_gravity_x(self.get_gravity_x() * omt + next.get_gravity_x() * t);
        out.set_gravity_y(self.get_gravity_y() * omt + next.get_gravity_y() * t);
        out.set_gravity_z(self.get_gravity_z() * omt + next.get_gravity_z() * t);
        out.set_sim_time_secs(self.get_sim_time_secs() * omt + next.get_sim_time_secs() * t);
        let px0: &[f32] = self.get_pos_x();
        let py0: &[f32] = self.get_pos_y();
        let vx0: &[f32] = self.get_vel_x();
        let vy0: &[f32] = self.get_vel_y();
        let dr0: &[f32] = self.get_density_ratio();
        let px1: &[f32] = next.get_pos_x();
        let py1: &[f32] = next.get_pos_y();
        let vx1: &[f32] = next.get_vel_x();
        let vy1: &[f32] = next.get_vel_y();
        let dr1: &[f32] = next.get_density_ratio();
        let Self {
            pos_x: opx,
            pos_y: opy,
            vel_x: ovx,
            vel_y: ovy,
            density_ratio: odr,
            buoyant_bodies: obodies,
            ..
        } = out;
        for i in 0..n_next {
            opx[i] = px0[i] * omt + px1[i] * t;
            opy[i] = py0[i] * omt + py1[i] * t;
            ovx[i] = vx0[i] * omt + vx1[i] * t;
            ovy[i] = vy0[i] * omt + vy1[i] * t;
            odr[i] = dr0[i] * omt + dr1[i] * t;
        }
        let b_count: usize = next
            .get_buoyant_body_count()
            .min(self.get_buoyant_body_count())
            .min(FLUID_MAX_BUOYANT_BODIES);
        let b0: &[BuoyantBody] = self.get_buoyant_bodies();
        let b1: &[BuoyantBody] = next.get_buoyant_bodies();
        for idx in 0..b_count {
            let mut body: BuoyantBody = b1[idx];
            body.set_x(b0[idx].get_x() * omt + b1[idx].get_x() * t);
            body.set_y(b0[idx].get_y() * omt + b1[idx].get_y() * t);
            body.set_vx(b0[idx].get_vx() * omt + b1[idx].get_vx() * t);
            body.set_vy(b0[idx].get_vy() * omt + b1[idx].get_vy() * t);
            let mut da: f32 = b1[idx].get_angle() - b0[idx].get_angle();
            while da > PI {
                da -= TAU;
            }
            while da < -PI {
                da += TAU;
            }
            body.set_angle(b0[idx].get_angle() + da * t);
            obodies[idx] = body;
        }
    }
}

/// Default handheld SI Position-Based Fluids solver.
impl Default for LiquidFluidSolver {
    /// Creates a `LiquidFluidSolver` initialized with `GyroLiquidConfig::default()`.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated SI liquid solver ready for zero-alloc stepping.
    fn default() -> Self {
        Self::with_config(GyroLiquidConfig::default())
    }
}

/// SI Position-Based Fluids simulation, non-inertial frame kinematics, Archimedes buoyancy, and snapshot capture for `LiquidFluidSolver`.
impl LiquidFluidSolver {
    /// Creates a pre-allocated `LiquidFluidSolver` with `config` and initializes calm resting water.
    ///
    /// # Arguments
    ///
    /// - `GyroLiquidConfig` - Physical container, fill ratio, viscosity, and solver configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized liquid solver.
    #[must_use]
    pub fn with_config(config: GyroLiquidConfig) -> Self {
        let mut solver: Self = Self {
            config,
            particle_count: 0,
            rest_spacing_m: 0.003,
            particle_area_m2: 9.0e-6,
            particle_mass_kgpm: 0.009,
            kernel_radius_m: 0.0075,
            poly6_coeff: 1.0,
            spiky_grad_coeff: -1.0,
            w_dq: 1.0,
            gravity_x: 0.0,
            gravity_y: STANDARD_GRAVITY_MPS2,
            gravity_z: 0.0,
            linear_accel_x: 0.0,
            linear_accel_y: 0.0,
            shake_accel_x: 0.0,
            shake_accel_y: 0.0,
            angular_vel_cw: 0.0,
            prev_angular_vel_cw: 0.0,
            angular_accel_cw: 0.0,
            virtual_roll_rad: 0.0,
            virtual_pitch_rad: 0.0,
            prev_virtual_roll_rad: 0.0,
            active_roll_rad: 0.0,
            sim_time_secs: 0.0,
            rng_state: FLUID_RNG_SEED,
            kinetic_energy_mj: 0.0,
            peak_wave_height_m: 0.0,
            grid_w: 16,
            grid_h: 12,
            pos_x: vec![0.0; FLUID_MAX_PARTICLES],
            pos_y: vec![0.0; FLUID_MAX_PARTICLES],
            pred_x: vec![0.0; FLUID_MAX_PARTICLES],
            pred_y: vec![0.0; FLUID_MAX_PARTICLES],
            vel_x: vec![0.0; FLUID_MAX_PARTICLES],
            vel_y: vec![0.0; FLUID_MAX_PARTICLES],
            lambda: vec![0.0; FLUID_MAX_PARTICLES],
            density: vec![WATER_REST_DENSITY_KGM3; FLUID_MAX_PARTICLES],
            vorticity: vec![0.0; FLUID_MAX_PARTICLES],
            corr_x: vec![0.0; FLUID_MAX_PARTICLES],
            corr_y: vec![0.0; FLUID_MAX_PARTICLES],
            dvx_scratch: vec![0.0; FLUID_MAX_PARTICLES],
            dvy_scratch: vec![0.0; FLUID_MAX_PARTICLES],
            cell_counts: vec![0; FLUID_MAX_GRID_CELLS],
            cell_starts: vec![0; FLUID_MAX_GRID_CELLS + 1],
            cell_cursors: vec![0; FLUID_MAX_GRID_CELLS],
            particle_cells: vec![0; FLUID_MAX_PARTICLES],
            sorted_indices: vec![0; FLUID_MAX_PARTICLES],
            neighbor_indices: vec![0; FLUID_MAX_PARTICLES * FLUID_MAX_NEIGHBORS],
            neighbor_counts: vec![0; FLUID_MAX_PARTICLES],
            buoyant_bodies: vec![BuoyantBody::default(); FLUID_MAX_BUOYANT_BODIES],
            buoyant_body_count: 0,
            bubbles: vec![FluidBubble::default(); FLUID_MAX_BUBBLES],
            bubble_count: 0,
        };
        solver.reset_water();
        solver
    }

    /// Recomputes SI particle mass, kernel radius, and normalization coefficients from current vessel area and `particle_count`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    fn recompute_kernel_constants(&mut self) {
        let cfg: GyroLiquidConfig = self.get_config();
        let w: f32 = cfg.get_vessel_width_m().clamp(0.06, 0.24);
        let h_vessel: f32 = cfg.get_vessel_height_m().clamp(0.06, 0.24);
        let fill: f32 = cfg
            .get_fill_ratio()
            .clamp(FLUID_MIN_FILL_RATIO, FLUID_MAX_FILL_RATIO);
        let n: usize = self.get_particle_count().clamp(64, FLUID_MAX_PARTICLES);
        let water_area: f32 = fill * w * h_vessel;
        let particle_area: f32 = water_area / (n as f32);
        let d0: f32 = particle_area.sqrt();
        let h: f32 = (d0 * FLUID_KERNEL_RADIUS_MULT).max(0.0025);
        let h2: f32 = h * h;
        let h4: f32 = h2 * h2;
        let h5: f32 = h4 * h;
        let h8: f32 = h4 * h4;
        let poly6_coeff: f32 = 4.0 / (PI * h8);
        let spiky_grad_coeff: f32 = -30.0 / (PI * h5);
        let dq: f32 = FLUID_SCORR_DQ_RATIO * h;
        let w_dq: f32 = poly6_2d(dq * dq, h2, poly6_coeff).max(1.0e-6);
        let gw: usize = ((w / h).ceil() as usize).clamp(4, 64);
        let gh: usize = ((h_vessel / h).ceil() as usize).clamp(4, 64);
        let (final_gw, final_gh): (usize, usize) = if gw * gh > FLUID_MAX_GRID_CELLS {
            (64, FLUID_MAX_GRID_CELLS / 64)
        } else {
            (gw, gh)
        };
        self.set_rest_spacing_m(d0);
        self.set_particle_area_m2(particle_area);
        self.set_particle_mass_kgpm(WATER_REST_DENSITY_KGM3 * particle_area);
        self.set_kernel_radius_m(h);
        self.set_poly6_coeff(poly6_coeff);
        self.set_spiky_grad_coeff(spiky_grad_coeff);
        self.set_w_dq(w_dq);
        self.set_grid_w(final_gw);
        self.set_grid_h(final_gh);
    }

    /// Resets the liquid particles, buoyant objects, and bubbles to a calm hydrostatic pool matching the active fill ratio.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    pub fn reset_water(&mut self) {
        let mut cfg: GyroLiquidConfig = self.get_config();
        let fill: f32 = cfg
            .get_fill_ratio()
            .clamp(FLUID_MIN_FILL_RATIO, FLUID_MAX_FILL_RATIO);
        cfg.set_fill_ratio(fill);
        let w: f32 = cfg.get_vessel_width_m().clamp(0.06, 0.24);
        let h_vessel: f32 = cfg.get_vessel_height_m().clamp(0.06, 0.24);
        cfg.set_vessel_width_m(w);
        cfg.set_vessel_height_m(h_vessel);
        self.set_config(cfg);
        let target_n: usize = (((cfg.get_base_particle_count() as f32) * (fill / 0.50)).round()
            as usize)
            .clamp(120, FLUID_MAX_PARTICLES);
        self.set_particle_count(target_n);
        self.recompute_kernel_constants();
        let d0: f32 = self.get_rest_spacing_m();
        let pad: f32 = d0 * 0.65;
        let usable_w: f32 = (w - 2.0 * pad).max(d0 * 2.0);
        let cols: usize = ((usable_w / d0).floor() as usize).max(4);
        let col_step: f32 = usable_w / (cols as f32);
        let rows: usize = target_n.div_ceil(cols);
        let row_step: f32 = ((h_vessel - 2.0 * pad) * fill / (rows.max(1) as f32)).max(d0 * 0.82);
        let corner_r: f32 = w.min(h_vessel) * FLUID_CORNER_RADIUS_RATIO;
        let mut rng: u64 = FLUID_RNG_SEED;
        let Self {
            pos_x,
            pos_y,
            pred_x,
            pred_y,
            vel_x,
            vel_y,
            density,
            vorticity,
            lambda,
            ..
        } = self;
        for i in 0..target_n {
            let row: usize = i / cols;
            let col: usize = i % cols;
            let stagger: f32 = if (row & 1) == 1 { 0.5 * col_step } else { 0.0 };
            let jx: f32 = (fluid_next_rand_f32(&mut rng) - 0.5) * d0 * 0.08;
            let jy: f32 = (fluid_next_rand_f32(&mut rng) - 0.5) * d0 * 0.08;
            let rx: f32 = pad + (col as f32 + 0.5) * col_step + stagger + jx;
            let ry: f32 = h_vessel - pad - (row as f32 + 0.5) * row_step + jy;
            let (cx, cy, _, _, _): (f32, f32, f32, f32, bool) =
                clamp_to_rounded_vessel(rx, ry, w, h_vessel, pad, corner_r);
            pos_x[i] = cx;
            pos_y[i] = cy;
            pred_x[i] = cx;
            pred_y[i] = cy;
            vel_x[i] = 0.0;
            vel_y[i] = 0.0;
            density[i] = WATER_REST_DENSITY_KGM3;
            vorticity[i] = 0.0;
            lambda[i] = 0.0;
        }
        self.set_rng_state(rng);
        self.set_bubble_count(0);
        self.set_shake_accel_x(0.0);
        self.set_shake_accel_y(0.0);
        self.set_linear_accel_x(0.0);
        self.set_linear_accel_y(0.0);
        self.set_angular_vel_cw(0.0);
        self.set_prev_angular_vel_cw(0.0);
        self.set_angular_accel_cw(0.0);
        self.set_kinetic_energy_mj(0.0);
        self.set_peak_wave_height_m(0.0);
        self.reset_buoyant_bodies();
    }

    /// Initializes the default floating orb (`450 kg/m³`) and ice cube (`917 kg/m³`) near the free surface.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    pub fn reset_buoyant_bodies(&mut self) {
        let cfg: GyroLiquidConfig = self.get_config();
        if !cfg.get_buoyant_bodies_enabled() {
            self.set_buoyant_body_count(0);
            return;
        }
        let w: f32 = cfg.get_vessel_width_m();
        let h: f32 = cfg.get_vessel_height_m();
        let fill: f32 = cfg.get_fill_ratio();
        let surface_y: f32 = (h * (1.0 - fill)).clamp(h * 0.14, h * 0.82);
        let min_dim: f32 = w.min(h);
        let orb_r: f32 = (min_dim * 0.082).clamp(0.0055, 0.011);
        let ice_r: f32 = (min_dim * 0.090).clamp(0.0062, 0.0125);
        let orb: BuoyantBody = BuoyantBody::with_pose(
            BuoyantBodyKind::FloatingOrb,
            [w * 0.34, surface_y.clamp(orb_r * 1.4, h - orb_r * 1.4)],
            0.0,
            orb_r,
            FLOATING_ORB_DENSITY_KGM3,
            0.45,
        );
        let ice: BuoyantBody = BuoyantBody::with_pose(
            BuoyantBodyKind::IceCube,
            [
                w * 0.66,
                (surface_y + ice_r * 0.45).clamp(ice_r * 1.4, h - ice_r * 1.4),
            ],
            0.22,
            ice_r,
            ICE_DENSITY_KGM3,
            0.917,
        );
        let bodies: &mut [BuoyantBody] = self.get_mut_buoyant_bodies();
        bodies[0] = orb;
        bodies[1] = ice;
        self.set_buoyant_body_count(2);
    }

    /// Adapts physical vessel aspect ratio to match a resized or fullscreen viewport while preserving total physical water area and live wave motion.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Target viewport `width / height` aspect ratio.
    pub fn adapt_vessel_aspect(&mut self, aspect_w_over_h: f32) {
        if !aspect_w_over_h.is_finite() || aspect_w_over_h <= 0.0 {
            return;
        }
        let clamped_aspect: f32 = aspect_w_over_h.clamp(0.42, 2.45);
        let old_cfg: GyroLiquidConfig = self.get_config();
        let old_w: f32 = old_cfg.get_vessel_width_m();
        let old_h: f32 = old_cfg.get_vessel_height_m();
        let cur_aspect: f32 = old_w / old_h.max(1.0e-4);
        if (cur_aspect - clamped_aspect).abs() < 0.015 {
            return;
        }
        let target_area: f32 = DEFAULT_VESSEL_WIDTH_M * DEFAULT_VESSEL_HEIGHT_M;
        let new_w: f32 = (target_area * clamped_aspect).sqrt().clamp(0.068, 0.19);
        let new_h: f32 = (target_area / new_w).clamp(0.068, 0.19);
        let sx: f32 = new_w / old_w.max(1.0e-4);
        let sy: f32 = new_h / old_h.max(1.0e-4);
        let mut next_cfg: GyroLiquidConfig = old_cfg;
        next_cfg.set_vessel_width_m(new_w);
        next_cfg.set_vessel_height_m(new_h);
        self.set_config(next_cfg);
        self.recompute_kernel_constants();
        let n: usize = self.get_particle_count();
        let d0: f32 = self.get_rest_spacing_m();
        let pad: f32 = d0 * 0.55;
        let corner_r: f32 = new_w.min(new_h) * FLUID_CORNER_RADIUS_RATIO;
        let Self {
            pos_x,
            pos_y,
            pred_x,
            pred_y,
            buoyant_bodies,
            buoyant_body_count,
            bubbles,
            bubble_count,
            ..
        } = self;
        for i in 0..n {
            let (cx, cy, _, _, _): (f32, f32, f32, f32, bool) =
                clamp_to_rounded_vessel(pos_x[i] * sx, pos_y[i] * sy, new_w, new_h, pad, corner_r);
            pos_x[i] = cx;
            pos_y[i] = cy;
            pred_x[i] = cx;
            pred_y[i] = cy;
        }
        let min_dim: f32 = new_w.min(new_h);
        let b_cnt: usize = *buoyant_body_count;
        for body in buoyant_bodies.iter_mut().take(b_cnt) {
            let new_r: f32 = match body.get_kind() {
                BuoyantBodyKind::FloatingOrb => (min_dim * 0.082).clamp(0.0055, 0.011),
                BuoyantBodyKind::IceCube => (min_dim * 0.090).clamp(0.0062, 0.0125),
            };
            body.set_radius(new_r);
            let (bx, by, _, _, _): (f32, f32, f32, f32, bool) = clamp_to_rounded_vessel(
                body.get_x() * sx,
                body.get_y() * sy,
                new_w,
                new_h,
                new_r,
                corner_r,
            );
            body.set_x(bx);
            body.set_y(by);
        }
        let bub_cnt: usize = *bubble_count;
        for bub in bubbles.iter_mut().take(bub_cnt) {
            bub.set_x((bub.get_x() * sx).clamp(pad, new_w - pad));
            bub.set_y((bub.get_y() * sy).clamp(pad, new_h - pad));
        }
    }

    /// Updates the liquid fill ratio (`0.20..=0.85`) and rebuilds the resting fluid volume.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Desired liquid area fill fraction.
    pub fn set_fill_ratio(&mut self, fill_ratio: f32) {
        let clamped: f32 = fill_ratio.clamp(FLUID_MIN_FILL_RATIO, FLUID_MAX_FILL_RATIO);
        if (self.get_config().get_fill_ratio() - clamped).abs() < 0.005 {
            return;
        }
        let mut cfg: GyroLiquidConfig = self.get_config();
        cfg.set_fill_ratio(clamped);
        self.set_config(cfg);
        self.reset_water();
    }

    /// Updates the relative viscosity multiplier (`0.2..=6.0`, where `1.0` = 20 °C pure water).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Relative viscosity scale factor.
    pub fn set_viscosity(&mut self, viscosity_scale: f32) {
        let mut cfg: GyroLiquidConfig = self.get_config();
        cfg.set_viscosity_scale(viscosity_scale.clamp(0.2, 6.0));
        self.set_config(cfg);
    }

    /// Updates the relative surface tension multiplier (`0.0..=3.0`, where `1.0` = `0.0728 N/m`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Relative surface tension scale factor.
    pub fn set_surface_tension(&mut self, surface_tension_scale: f32) {
        let mut cfg: GyroLiquidConfig = self.get_config();
        cfg.set_surface_tension_scale(surface_tension_scale.clamp(0.0, 3.0));
        self.set_config(cfg);
    }

    /// Enables or disables Archimedes buoyant floating bodies (orb & ice cube).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `bool` - Whether floating buoyant objects are active.
    pub fn set_buoyant_bodies_enabled(&mut self, enabled: bool) {
        let mut cfg: GyroLiquidConfig = self.get_config();
        let prev: bool = cfg.get_buoyant_bodies_enabled();
        cfg.set_buoyant_bodies_enabled(enabled);
        self.set_config(cfg);
        if enabled && !prev {
            self.reset_buoyant_bodies();
        } else if !enabled {
            self.set_buoyant_body_count(0);
        }
    }

    /// Sets desktop/simulator virtual device tilt angles (`roll_rad`, `pitch_rad`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - In-plane roll angle in radians (`0` = upright, `+π/2` = clockwise right-down).
    /// - `f32` - Out-of-plane pitch angle in radians (`0` = vertical, `+π/2` = flat face-up).
    pub fn set_virtual_tilt(&mut self, roll_rad: f32, pitch_rad: f32) {
        if roll_rad.is_finite() {
            self.set_virtual_roll_rad(roll_rad);
        }
        if pitch_rad.is_finite() {
            self.set_virtual_pitch_rad(pitch_rad.clamp(-FRAC_PI_2 * 0.96, FRAC_PI_2 * 0.96));
        }
    }

    /// Rotates the virtual container angle smoothly by `delta_rad` (positive clockwise in screen space).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Angular rotation increment in radians.
    pub fn rotate_container_by(&mut self, delta_rad: f32) {
        if delta_rad.is_finite() {
            let next: f32 = self.get_virtual_roll_rad() + delta_rad;
            self.set_virtual_roll_rad(next);
        }
    }

    /// Injects a physical linear frame shake acceleration impulse `(ax, ay)` in `m/s²` (decays smoothly).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Horizontal shake acceleration in `m/s²`.
    /// - `f32` - Vertical shake acceleration in `m/s²`.
    pub fn apply_shake_impulse(&mut self, ax: f32, ay: f32) {
        if ax.is_finite() {
            let next_x: f32 = (self.get_shake_accel_x() + ax)
                .clamp(-FLUID_MAX_LINEAR_ACCEL_MPS2, FLUID_MAX_LINEAR_ACCEL_MPS2);
            self.set_shake_accel_x(next_x);
        }
        if ay.is_finite() {
            let next_y: f32 = (self.get_shake_accel_y() + ay)
                .clamp(-FLUID_MAX_LINEAR_ACCEL_MPS2, FLUID_MAX_LINEAR_ACCEL_MPS2);
            self.set_shake_accel_y(next_y);
        }
    }

    /// Applies a direct pointer/touch viscous wake stirring impulse inside normalized tank coordinates `[0, 1] × [0, 1]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Normalized horizontal coordinate in `[0.0, 1.0]`.
    /// - `f32` - Normalized vertical coordinate in `[0.0, 1.0]`.
    /// - `f32` - Stirring velocity x-component in `m/s`.
    /// - `f32` - Stirring velocity y-component in `m/s`.
    pub fn apply_stir_impulse(&mut self, norm_x: f32, norm_y: f32, vel_x_mps: f32, vel_y_mps: f32) {
        if !norm_x.is_finite()
            || !norm_y.is_finite()
            || !vel_x_mps.is_finite()
            || !vel_y_mps.is_finite()
        {
            return;
        }
        let cfg: GyroLiquidConfig = self.get_config();
        let w: f32 = cfg.get_vessel_width_m();
        let h: f32 = cfg.get_vessel_height_m();
        let sx: f32 = norm_x.clamp(0.0, 1.0) * w;
        let sy: f32 = norm_y.clamp(0.0, 1.0) * h;
        let radius: f32 = (w.min(h) * FLUID_STIR_RADIUS_RATIO).max(0.012);
        let r2_max: f32 = radius * radius;
        let svx: f32 = vel_x_mps.clamp(-2.2, 2.2);
        let svy: f32 = vel_y_mps.clamp(-2.2, 2.2);
        let n: usize = self.get_particle_count();
        let Self {
            pos_x,
            pos_y,
            vel_x,
            vel_y,
            buoyant_bodies,
            buoyant_body_count,
            ..
        } = self;
        for i in 0..n {
            let dx: f32 = pos_x[i] - sx;
            let dy: f32 = pos_y[i] - sy;
            let d2: f32 = dx * dx + dy * dy;
            if d2 < r2_max {
                let falloff: f32 = 1.0 - (d2 / r2_max).sqrt();
                let gain: f32 = falloff * falloff * 0.55;
                vel_x[i] = (vel_x[i] + (svx - vel_x[i]) * gain)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                vel_y[i] = (vel_y[i] + (svy - vel_y[i]) * gain)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
            }
        }
        let b_cnt: usize = *buoyant_body_count;
        for body in buoyant_bodies.iter_mut().take(b_cnt) {
            let dx: f32 = body.get_x() - sx;
            let dy: f32 = body.get_y() - sy;
            let d2: f32 = dx * dx + dy * dy;
            let br: f32 = radius + body.get_radius();
            if d2 < br * br {
                let falloff: f32 = 1.0 - (d2.sqrt() / br);
                let gain: f32 = falloff * 0.45;
                body.set_vx(body.get_vx() + (svx - body.get_vx()) * gain);
                body.set_vy(body.get_vy() + (svy - body.get_vy()) * gain);
                let torque_kick: f32 = (dx * svy - dy * svx) / (br * br + 1.0e-4);
                body.set_omega((body.get_omega() + torque_kick * 0.35).clamp(-16.0, 16.0));
            }
        }
    }

    /// Feeds a sanitized 6-DOF `DeviceMotionSample` directly into the non-inertial solver frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `DeviceMotionSample` - Screen-aligned hardware or synthetic sensor sample.
    /// - `f32` - Timestep in seconds used to estimate Euler angular acceleration `α = dΩ/dt`.
    pub fn apply_device_motion(&mut self, sample: DeviceMotionSample, dt: f32) {
        let clean: DeviceMotionSample = sample.sanitized();
        let safe_dt: f32 = dt.clamp(1.0 / 480.0, FLUID_MAX_STEP_DT);
        let gx: f32 = clean.get_gravity_x();
        let gy: f32 = clean.get_gravity_y();
        let gz: f32 = clean.get_gravity_z();
        let lx: f32 = clean
            .get_linear_accel_x()
            .clamp(-FLUID_MAX_LINEAR_ACCEL_MPS2, FLUID_MAX_LINEAR_ACCEL_MPS2);
        let ly: f32 = clean
            .get_linear_accel_y()
            .clamp(-FLUID_MAX_LINEAR_ACCEL_MPS2, FLUID_MAX_LINEAR_ACCEL_MPS2);
        let omega_cw: f32 =
            (-clean.get_gyro_z()).clamp(-FLUID_MAX_OMEGA_RAD_S, FLUID_MAX_OMEGA_RAD_S);
        let prev_omega: f32 = self.get_angular_vel_cw();
        let raw_alpha: f32 = ((omega_cw - prev_omega) / safe_dt)
            .clamp(-FLUID_MAX_ALPHA_RAD_S2, FLUID_MAX_ALPHA_RAD_S2);
        let smoothed_alpha: f32 = self.get_angular_accel_cw() * 0.65 + raw_alpha * 0.35;
        self.set_gravity_x(gx);
        self.set_gravity_y(gy);
        self.set_gravity_z(gz);
        self.set_linear_accel_x(lx);
        self.set_linear_accel_y(ly);
        self.set_prev_angular_vel_cw(prev_omega);
        self.set_angular_vel_cw(omega_cw);
        self.set_angular_accel_cw(smoothed_alpha);
        self.set_active_roll_rad(gx.atan2(gy));
    }

    /// Updates gravity, angular velocity `Ω`, and Euler acceleration `α` from desktop virtual tilt angles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Timestep in seconds.
    pub fn sync_virtual_motion(&mut self, dt: f32) {
        let safe_dt: f32 = dt.clamp(1.0 / 480.0, FLUID_MAX_STEP_DT);
        let roll: f32 = self.get_virtual_roll_rad();
        let pitch: f32 = self.get_virtual_pitch_rad();
        let cos_p: f32 = pitch.cos();
        let gx: f32 = STANDARD_GRAVITY_MPS2 * cos_p * roll.sin();
        let gy: f32 = STANDARD_GRAVITY_MPS2 * cos_p * roll.cos();
        let gz: f32 = -STANDARD_GRAVITY_MPS2 * pitch.sin();
        let prev_roll: f32 = self.get_prev_virtual_roll_rad();
        let mut d_roll: f32 = roll - prev_roll;
        while d_roll > PI {
            d_roll -= TAU;
        }
        while d_roll < -PI {
            d_roll += TAU;
        }
        let omega_cw: f32 = (d_roll / safe_dt).clamp(-FLUID_MAX_OMEGA_RAD_S, FLUID_MAX_OMEGA_RAD_S);
        let prev_omega: f32 = self.get_angular_vel_cw();
        let raw_alpha: f32 = ((omega_cw - prev_omega) / safe_dt)
            .clamp(-FLUID_MAX_ALPHA_RAD_S2, FLUID_MAX_ALPHA_RAD_S2);
        let smoothed_alpha: f32 = self.get_angular_accel_cw() * 0.55 + raw_alpha * 0.45;
        self.set_prev_virtual_roll_rad(roll);
        self.set_gravity_x(gx);
        self.set_gravity_y(gy);
        self.set_gravity_z(gz);
        self.set_linear_accel_x(0.0);
        self.set_linear_accel_y(0.0);
        self.set_prev_angular_vel_cw(prev_omega);
        self.set_angular_vel_cw(omega_cw);
        self.set_angular_accel_cw(smoothed_alpha);
        self.set_active_roll_rad(roll);
    }

    /// Rebuilds the flat zero-allocation counting-sort CSR spatial hash grid on predicted positions `(pred_x, pred_y)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    fn rebuild_spatial_grid(&mut self) {
        let n: usize = self.get_particle_count();
        let gw: usize = self.get_grid_w();
        let gh: usize = self.get_grid_h();
        let total_cells: usize = gw * gh;
        let inv_h: f32 = 1.0 / self.get_kernel_radius_m().max(1.0e-5);
        let max_cx: i32 = (gw as i32) - 1;
        let max_cy: i32 = (gh as i32) - 1;
        let Self {
            pred_x,
            pred_y,
            cell_counts,
            cell_starts,
            cell_cursors,
            particle_cells,
            sorted_indices,
            ..
        } = self;
        cell_counts[..total_cells].fill(0);
        for i in 0..n {
            let cx: i32 = ((pred_x[i] * inv_h).floor() as i32).clamp(0, max_cx);
            let cy: i32 = ((pred_y[i] * inv_h).floor() as i32).clamp(0, max_cy);
            let cid: usize = (cy as usize) * gw + (cx as usize);
            particle_cells[i] = cid as u32;
            cell_counts[cid] += 1;
        }
        let mut prefix: u32 = 0;
        for c in 0..total_cells {
            cell_starts[c] = prefix;
            cell_cursors[c] = prefix;
            prefix += cell_counts[c];
        }
        cell_starts[total_cells] = prefix;
        for (i, &cell) in particle_cells.iter().enumerate().take(n) {
            let cid: usize = cell as usize;
            let dst: usize = cell_cursors[cid] as usize;
            cell_cursors[cid] = (dst as u32) + 1;
            sorted_indices[dst] = i as u32;
        }
    }

    /// Evaluates fluid density, average velocity, and local curl at world coordinate `(qx, qy)` using the active spatial grid.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid solver reference.
    /// - `f32` - Query x-coordinate in meters.
    /// - `f32` - Query y-coordinate in meters.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32)` - Sampled `(density_ratio, fluid_vx, fluid_vy)`.
    #[must_use]
    fn sample_fluid_at(&self, qx: f32, qy: f32) -> (f32, f32, f32) {
        let h: f32 = self.get_kernel_radius_m();
        let h2: f32 = h * h;
        let inv_h: f32 = 1.0 / h.max(1.0e-5);
        let gw: i32 = self.get_grid_w() as i32;
        let gh: i32 = self.get_grid_h() as i32;
        let poly6_c: f32 = self.get_poly6_coeff();
        let m_p: f32 = self.get_particle_mass_kgpm();
        let cx: i32 = ((qx * inv_h).floor() as i32).clamp(0, gw - 1);
        let cy: i32 = ((qy * inv_h).floor() as i32).clamp(0, gh - 1);
        let x0: i32 = (cx - 1).max(0);
        let x1: i32 = (cx + 1).min(gw - 1);
        let y0: i32 = (cy - 1).max(0);
        let y1: i32 = (cy + 1).min(gh - 1);
        let Self {
            pred_x,
            pred_y,
            vel_x,
            vel_y,
            cell_starts,
            sorted_indices,
            ..
        } = self;
        let mut rho: f32 = 0.0;
        let mut w_sum: f32 = 0.0;
        let mut u_sum: f32 = 0.0;
        let mut v_sum: f32 = 0.0;
        for ny in y0..=y1 {
            let row_off: usize = (ny as usize) * (gw as usize);
            for nx in x0..=x1 {
                let cid: usize = row_off + (nx as usize);
                let s: usize = cell_starts[cid] as usize;
                let e: usize = cell_starts[cid + 1] as usize;
                for &raw_j in &sorted_indices[s..e] {
                    let j: usize = raw_j as usize;
                    let dx: f32 = qx - pred_x[j];
                    let dy: f32 = qy - pred_y[j];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 {
                        let w_val: f32 = poly6_2d(r2, h2, poly6_c);
                        rho += m_p * w_val;
                        w_sum += w_val;
                        u_sum += w_val * vel_x[j];
                        v_sum += w_val * vel_y[j];
                    }
                }
            }
        }
        let inv_w: f32 = if w_sum > 1.0e-5 { 1.0 / w_sum } else { 0.0 };
        (rho / WATER_REST_DENSITY_KGM3, u_sum * inv_w, v_sum * inv_w)
    }

    /// Executes one full SI PBF substep: non-inertial prediction, Jacobi density constraints, surface tension, vorticity confinement, XSPH viscosity, and buoyant rigid-body coupling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Substep delta time in seconds.
    fn run_substep(&mut self, sub_dt: f32) {
        let cfg: GyroLiquidConfig = self.get_config();
        let n: usize = self.get_particle_count();
        let w: f32 = cfg.get_vessel_width_m();
        let h_vessel: f32 = cfg.get_vessel_height_m();
        let cx_tank: f32 = w * 0.5;
        let cy_tank: f32 = h_vessel * 0.5;
        let d0: f32 = self.get_rest_spacing_m();
        let pad: f32 = d0 * 0.52;
        let corner_r: f32 = w.min(h_vessel) * FLUID_CORNER_RADIUS_RATIO;
        let gx: f32 = self.get_gravity_x();
        let gy: f32 = self.get_gravity_y();
        let lin_x: f32 = self.get_linear_accel_x() + self.get_shake_accel_x();
        let lin_y: f32 = self.get_linear_accel_y() + self.get_shake_accel_y();
        let omega: f32 = self.get_angular_vel_cw();
        let omega2: f32 = omega * omega;
        let alpha: f32 = self.get_angular_accel_cw();
        {
            let Self {
                pos_x,
                pos_y,
                pred_x,
                pred_y,
                vel_x,
                vel_y,
                ..
            } = self;
            for i in 0..n {
                let rx: f32 = pos_x[i] - cx_tank;
                let ry: f32 = pos_y[i] - cy_tank;
                let vx: f32 = vel_x[i];
                let vy: f32 = vel_y[i];
                let ax: f32 = gx - lin_x + omega2 * rx + alpha * ry + 2.0 * omega * vy;
                let ay: f32 = gy - lin_y + omega2 * ry - alpha * rx - 2.0 * omega * vx;
                let nvx: f32 = (vx + ax * sub_dt)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                let nvy: f32 = (vy + ay * sub_dt)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                vel_x[i] = nvx;
                vel_y[i] = nvy;
                let (px, py, _, _, _): (f32, f32, f32, f32, bool) = clamp_to_rounded_vessel(
                    pos_x[i] + nvx * sub_dt,
                    pos_y[i] + nvy * sub_dt,
                    w,
                    h_vessel,
                    pad,
                    corner_r,
                );
                pred_x[i] = px;
                pred_y[i] = py;
            }
        }
        self.rebuild_spatial_grid();
        let h: f32 = self.get_kernel_radius_m();
        let h2: f32 = h * h;
        let inv_h: f32 = 1.0 / h.max(1.0e-5);
        let poly6_c: f32 = self.get_poly6_coeff();
        let spiky_c: f32 = self.get_spiky_grad_coeff();
        let inv_w_dq: f32 = 1.0 / self.get_w_dq().max(1.0e-6);
        let a_p: f32 = self.get_particle_area_m2();
        let m_p: f32 = self.get_particle_mass_kgpm();
        let cfm_eps: f32 = FLUID_CFM_RELAXATION_FACTOR / a_p.max(1.0e-9);
        let scorr_scale: f32 = -FLUID_SCORR_K * a_p;
        let cohesion_gain: f32 = FLUID_COHESION_STRENGTH * cfg.get_surface_tension_scale();
        let meniscus_gain: f32 = FLUID_WALL_MENISCUS_STRENGTH * cfg.get_surface_tension_scale();
        let gw: i32 = self.get_grid_w() as i32;
        let gh: i32 = self.get_grid_h() as i32;
        let gw_u: usize = gw as usize;
        let iters: u32 = cfg.get_solver_iterations().clamp(2, 6);
        let g_mag: f32 = (gx * gx + gy * gy).sqrt();
        let (up_x, up_y): (f32, f32) = if g_mag > 0.25 {
            (-gx / g_mag, -gy / g_mag)
        } else {
            (0.0, -1.0)
        };
        let wall_meniscus_band: f32 = d0 * 1.45;
        let self_poly6: f32 = m_p * poly6_2d(0.0, h2, poly6_c);
        {
            let Self {
                pred_x,
                pred_y,
                cell_starts,
                sorted_indices,
                neighbor_indices,
                neighbor_counts,
                ..
            } = self;
            let search_r2: f32 = h2 * 1.18;
            for i in 0..n {
                let xi: f32 = pred_x[i];
                let yi: f32 = pred_y[i];
                let cx: i32 = ((xi * inv_h).floor() as i32).clamp(0, gw - 1);
                let cy: i32 = ((yi * inv_h).floor() as i32).clamp(0, gh - 1);
                let x0: i32 = (cx - 1).max(0);
                let x1: i32 = (cx + 1).min(gw - 1);
                let y0: i32 = (cy - 1).max(0);
                let y1: i32 = (cy + 1).min(gh - 1);
                let base: usize = i * FLUID_MAX_NEIGHBORS;
                let mut count: usize = 0;
                for ny in y0..=y1 {
                    let row_off: usize = (ny as usize) * gw_u;
                    for nx in x0..=x1 {
                        let cid: usize = row_off + (nx as usize);
                        let s: usize = cell_starts[cid] as usize;
                        let e: usize = cell_starts[cid + 1] as usize;
                        for &raw_j in &sorted_indices[s..e] {
                            let j: usize = raw_j as usize;
                            if i == j {
                                continue;
                            }
                            let dx: f32 = xi - pred_x[j];
                            let dy: f32 = yi - pred_y[j];
                            if dx * dx + dy * dy < search_r2 {
                                neighbor_indices[base + count] = j as u16;
                                count += 1;
                                if count == FLUID_MAX_NEIGHBORS {
                                    break;
                                }
                            }
                        }
                        if count == FLUID_MAX_NEIGHBORS {
                            break;
                        }
                    }
                    if count == FLUID_MAX_NEIGHBORS {
                        break;
                    }
                }
                neighbor_counts[i] = count as u8;
            }
        }
        for _ in 0..iters {
            let Self {
                pred_x,
                pred_y,
                lambda,
                density,
                corr_x,
                corr_y,
                neighbor_indices,
                neighbor_counts,
                buoyant_bodies,
                buoyant_body_count,
                ..
            } = self;
            for i in 0..n {
                let xi: f32 = pred_x[i];
                let yi: f32 = pred_y[i];
                let base: usize = i * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[i] as usize;
                let mut rho: f32 = self_poly6;
                let mut grad_ix: f32 = 0.0;
                let mut grad_iy: f32 = 0.0;
                let mut sum_grad_sq: f32 = 0.0;
                for &raw_j in &neighbor_indices[base..(base + cnt)] {
                    let j: usize = raw_j as usize;
                    let dx: f32 = xi - pred_x[j];
                    let dy: f32 = yi - pred_y[j];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 {
                        rho += m_p * poly6_2d(r2, h2, poly6_c);
                        if r2 > 1.0e-12 {
                            let r: f32 = r2.sqrt();
                            let gf: f32 = a_p * spiky_grad_factor_2d(r, h, spiky_c);
                            let gx_ij: f32 = gf * dx;
                            let gy_ij: f32 = gf * dy;
                            grad_ix += gx_ij;
                            grad_iy += gy_ij;
                            sum_grad_sq += gx_ij * gx_ij + gy_ij * gy_ij;
                        }
                    }
                }
                density[i] = rho;
                let c_val: f32 = (rho / WATER_REST_DENSITY_KGM3 - 1.0).max(0.0);
                sum_grad_sq += grad_ix * grad_ix + grad_iy * grad_iy;
                lambda[i] = if c_val > 0.0 {
                    -c_val / (sum_grad_sq + cfm_eps)
                } else {
                    0.0
                };
            }
            let max_disp: f32 = d0 * 0.48;
            for i in 0..n {
                let xi: f32 = pred_x[i];
                let yi: f32 = pred_y[i];
                let lam_i: f32 = lambda[i];
                let is_surface: bool = density[i] < WATER_REST_DENSITY_KGM3 * 0.88;
                let base: usize = i * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[i] as usize;
                let mut dpx: f32 = 0.0;
                let mut dpy: f32 = 0.0;
                for &raw_j in &neighbor_indices[base..(base + cnt)] {
                    let j: usize = raw_j as usize;
                    let dx: f32 = xi - pred_x[j];
                    let dy: f32 = yi - pred_y[j];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 && r2 > 1.0e-12 {
                        let r: f32 = r2.sqrt();
                        let w_r: f32 = poly6_2d(r2, h2, poly6_c);
                        let ratio: f32 = w_r * inv_w_dq;
                        let ratio2: f32 = ratio * ratio;
                        let s_corr: f32 = scorr_scale * ratio2 * ratio2;
                        let gf: f32 = a_p * spiky_grad_factor_2d(r, h, spiky_c);
                        let pressure_mag: f32 = (lam_i + lambda[j] + s_corr) * gf;
                        dpx += pressure_mag * dx;
                        dpy += pressure_mag * dy;
                        if cohesion_gain > 0.0 {
                            let q: f32 = r * inv_h;
                            let coh: f32 = surface_cohesion_weight(q) * cohesion_gain / r;
                            dpx += coh * dx;
                            dpy += coh * dy;
                        }
                    }
                }
                if is_surface && meniscus_gain > 0.0 {
                    let near_left: bool = xi - pad < wall_meniscus_band;
                    let near_right: bool = (w - pad) - xi < wall_meniscus_band;
                    let near_top: bool = yi - pad < wall_meniscus_band;
                    let near_bottom: bool = (h_vessel - pad) - yi < wall_meniscus_band;
                    if near_left || near_right {
                        dpy += up_y * meniscus_gain;
                    }
                    if near_top || near_bottom {
                        dpx += up_x * meniscus_gain;
                    }
                }
                let disp2: f32 = dpx * dpx + dpy * dpy;
                if disp2 > max_disp * max_disp {
                    let scale: f32 = max_disp / disp2.sqrt();
                    dpx *= scale;
                    dpy *= scale;
                }
                corr_x[i] = dpx;
                corr_y[i] = dpy;
            }
            let b_cnt: usize = *buoyant_body_count;
            for i in 0..n {
                let mut nx: f32 = pred_x[i] + corr_x[i];
                let mut ny: f32 = pred_y[i] + corr_y[i];
                for body in buoyant_bodies.iter().take(b_cnt) {
                    let dx: f32 = nx - body.get_x();
                    let dy: f32 = ny - body.get_y();
                    let min_dist: f32 = body.get_radius() + d0 * 0.36;
                    let d2: f32 = dx * dx + dy * dy;
                    if d2 < min_dist * min_dist {
                        if d2 > 1.0e-12 {
                            let dist: f32 = d2.sqrt();
                            let push: f32 = (min_dist - dist) * 0.65 / dist;
                            nx += dx * push;
                            ny += dy * push;
                        } else {
                            nx += min_dist * 0.5;
                        }
                    }
                }
                let (cx, cy, _, _, _): (f32, f32, f32, f32, bool) =
                    clamp_to_rounded_vessel(nx, ny, w, h_vessel, pad, corner_r);
                pred_x[i] = cx;
                pred_y[i] = cy;
            }
        }
        let inv_sub_dt: f32 = 1.0 / sub_dt.max(1.0e-5);
        let xsph_c: f32 = (FLUID_BASE_XSPH_COEFF * cfg.get_viscosity_scale()).clamp(0.004, 0.22);
        {
            let Self {
                pos_x,
                pos_y,
                pred_x,
                pred_y,
                vel_x,
                vel_y,
                density,
                vorticity,
                dvx_scratch,
                dvy_scratch,
                neighbor_indices,
                neighbor_counts,
                ..
            } = self;
            for i in 0..n {
                let mut vx: f32 = ((pred_x[i] - pos_x[i]) * inv_sub_dt)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                let mut vy: f32 = ((pred_y[i] - pos_y[i]) * inv_sub_dt)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                let (_, _, wn_x, wn_y, hit): (f32, f32, f32, f32, bool) = clamp_to_rounded_vessel(
                    pred_x[i],
                    pred_y[i],
                    w,
                    h_vessel,
                    pad + 1.0e-5,
                    corner_r,
                );
                if hit {
                    let vn: f32 = vx * wn_x + vy * wn_y;
                    if vn < 0.0 {
                        let tx: f32 = -wn_y;
                        let ty: f32 = wn_x;
                        let vt: f32 = (vx * tx + vy * ty) * FLUID_WALL_TANGENTIAL_KEEP;
                        let vn_out: f32 = -vn * FLUID_WALL_RESTITUTION;
                        vx = tx * vt + wn_x * vn_out;
                        vy = ty * vt + wn_y * vn_out;
                    }
                }
                vel_x[i] = vx;
                vel_y[i] = vy;
            }
            for i in 0..n {
                let xi: f32 = pred_x[i];
                let yi: f32 = pred_y[i];
                let vxi: f32 = vel_x[i];
                let vyi: f32 = vel_y[i];
                let base: usize = i * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[i] as usize;
                let mut curl: f32 = 0.0;
                let mut xsph_x: f32 = 0.0;
                let mut xsph_y: f32 = 0.0;
                for &raw_j in &neighbor_indices[base..(base + cnt)] {
                    let j: usize = raw_j as usize;
                    let dx: f32 = xi - pred_x[j];
                    let dy: f32 = yi - pred_y[j];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 && r2 > 1.0e-12 {
                        let r: f32 = r2.sqrt();
                        let dvx: f32 = vel_x[j] - vxi;
                        let dvy: f32 = vel_y[j] - vyi;
                        let w_val: f32 = poly6_2d(r2, h2, poly6_c);
                        let rho_j: f32 = density[j].max(WATER_REST_DENSITY_KGM3 * 0.45);
                        let weight: f32 = (m_p / rho_j) * w_val;
                        xsph_x += dvx * weight;
                        xsph_y += dvy * weight;
                        let gf: f32 = a_p * spiky_grad_factor_2d(r, h, spiky_c);
                        curl += dvx * (gf * dy) - dvy * (gf * dx);
                    }
                }
                vorticity[i] = curl;
                dvx_scratch[i] = xsph_c * xsph_x;
                dvy_scratch[i] = xsph_c * xsph_y;
            }
            for i in 0..n {
                let xi: f32 = pred_x[i];
                let yi: f32 = pred_y[i];
                let wi: f32 = vorticity[i];
                let base: usize = i * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[i] as usize;
                let mut eta_x: f32 = 0.0;
                let mut eta_y: f32 = 0.0;
                for &raw_j in &neighbor_indices[base..(base + cnt)] {
                    let j: usize = raw_j as usize;
                    let dx: f32 = xi - pred_x[j];
                    let dy: f32 = yi - pred_y[j];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 && r2 > 1.0e-12 {
                        let r: f32 = r2.sqrt();
                        let gf: f32 = a_p * spiky_grad_factor_2d(r, h, spiky_c);
                        let abs_wj: f32 = vorticity[j].abs();
                        eta_x += abs_wj * gf * dx;
                        eta_y += abs_wj * gf * dy;
                    }
                }
                let eta_mag: f32 = (eta_x * eta_x + eta_y * eta_y).sqrt();
                let (vort_fx, vort_fy): (f32, f32) = if eta_mag > 1.0e-4 {
                    let inv_eta: f32 = 1.0 / eta_mag;
                    let nx_v: f32 = eta_x * inv_eta;
                    let ny_v: f32 = eta_y * inv_eta;
                    (
                        ny_v * wi * FLUID_VORTICITY_EPSILON * sub_dt,
                        -nx_v * wi * FLUID_VORTICITY_EPSILON * sub_dt,
                    )
                } else {
                    (0.0, 0.0)
                };
                vel_x[i] = (vel_x[i] + dvx_scratch[i] + vort_fx)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                vel_y[i] = (vel_y[i] + dvy_scratch[i] + vort_fy)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                pos_x[i] = pred_x[i];
                pos_y[i] = pred_y[i];
            }
        }
        self.step_buoyant_bodies(sub_dt);
    }

    /// Integrates buoyant rigid bodies using 8-point submerged-volume Archimedes buoyancy, hydrodynamic drag, wave torque, and vessel collisions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Substep delta time in seconds.
    fn step_buoyant_bodies(&mut self, sub_dt: f32) {
        let b_cnt: usize = self.get_buoyant_body_count();
        if b_cnt == 0 {
            return;
        }
        let cfg: GyroLiquidConfig = self.get_config();
        let w: f32 = cfg.get_vessel_width_m();
        let h_vessel: f32 = cfg.get_vessel_height_m();
        let cx_tank: f32 = w * 0.5;
        let cy_tank: f32 = h_vessel * 0.5;
        let corner_r: f32 = w.min(h_vessel) * FLUID_CORNER_RADIUS_RATIO;
        let gx: f32 = self.get_gravity_x();
        let gy: f32 = self.get_gravity_y();
        let lin_x: f32 = self.get_linear_accel_x() + self.get_shake_accel_x();
        let lin_y: f32 = self.get_linear_accel_y() + self.get_shake_accel_y();
        let omega_frame: f32 = self.get_angular_vel_cw();
        let omega2: f32 = omega_frame * omega_frame;
        let alpha_frame: f32 = self.get_angular_accel_cw();
        let g_mag: f32 = (gx * gx + gy * gy).sqrt();
        let (gx_hat, gy_hat): (f32, f32) = if g_mag > 0.25 {
            (gx / g_mag, gy / g_mag)
        } else {
            (0.0, 1.0)
        };
        let mut updated: [BuoyantBody; FLUID_MAX_BUOYANT_BODIES] =
            [BuoyantBody::default(); FLUID_MAX_BUOYANT_BODIES];
        let mut fluid_probes: [(f32, f32, f32, f32); FLUID_MAX_BUOYANT_BODIES] =
            [(0.0, 0.0, 0.0, 0.0); FLUID_MAX_BUOYANT_BODIES];
        for idx in 0..b_cnt {
            let body: BuoyantBody = self.get_buoyant_bodies()[idx];
            updated[idx] = body;
            let bx: f32 = body.get_x();
            let by: f32 = body.get_y();
            let br: f32 = body.get_radius();
            let probe_r: f32 = br + self.get_kernel_radius_m() * 0.52;
            let mut sub_sum: f32 = 0.0;
            let mut u_sum: f32 = 0.0;
            let mut v_sum: f32 = 0.0;
            let mut torque_sum: f32 = 0.0;
            let mut sub_weight_sum: f32 = 0.0;
            let sample_offsets: [(f32, f32); 8] = [
                (probe_r, 0.0),
                (-probe_r, 0.0),
                (0.0, probe_r),
                (0.0, -probe_r),
                (probe_r * 0.707, probe_r * 0.707),
                (-probe_r * 0.707, probe_r * 0.707),
                (probe_r * 0.707, -probe_r * 0.707),
                (-probe_r * 0.707, -probe_r * 0.707),
            ];
            for (ox, oy) in sample_offsets {
                let qx: f32 = (bx + ox).clamp(0.001, w - 0.001);
                let qy: f32 = (by + oy).clamp(0.001, h_vessel - 0.001);
                let (rho_ratio, fu, fv): (f32, f32, f32) = self.sample_fluid_at(qx, qy);
                let occ: f32 = ((rho_ratio - 0.14) / 0.42).clamp(0.0, 1.0);
                sub_sum += occ;
                if occ > 0.01 {
                    u_sum += fu * occ;
                    v_sum += fv * occ;
                    sub_weight_sum += occ;
                    let f_buoy_x: f32 = -gx_hat * occ;
                    let f_buoy_y: f32 = -gy_hat * occ;
                    torque_sum += ox * f_buoy_y - oy * f_buoy_x;
                    let rel_u: f32 = fu - body.get_vx();
                    let rel_v: f32 = fv - body.get_vy();
                    torque_sum += (ox * rel_v - oy * rel_u) * occ * 0.35;
                }
            }
            let f_sub: f32 = (sub_sum / 8.0).clamp(0.0, 1.0);
            let (fu_avg, fv_avg): (f32, f32) = if sub_weight_sum > 1.0e-4 {
                (u_sum / sub_weight_sum, v_sum / sub_weight_sum)
            } else {
                (0.0, 0.0)
            };
            fluid_probes[idx] = (f_sub, fu_avg, fv_avg, torque_sum / (br + 1.0e-4));
        }
        for idx in 0..b_cnt {
            let body: &mut BuoyantBody = &mut updated[idx];
            let (f_sub, fu_avg, fv_avg, torque_acc): (f32, f32, f32, f32) = fluid_probes[idx];
            let rx: f32 = body.get_x() - cx_tank;
            let ry: f32 = body.get_y() - cy_tank;
            let vx: f32 = body.get_vx();
            let vy: f32 = body.get_vy();
            let eff_gx: f32 = gx - lin_x + omega2 * rx + alpha_frame * ry + 2.0 * omega_frame * vy;
            let eff_gy: f32 = gy - lin_y + omega2 * ry - alpha_frame * rx - 2.0 * omega_frame * vx;
            let rho_body: f32 = body.get_density_kgm3().max(100.0);
            let added_mass_rho: f32 = 0.5 * f_sub * WATER_REST_DENSITY_KGM3;
            let eff_inertia_rho: f32 = rho_body + added_mass_rho;
            let net_buoy_factor: f32 =
                (rho_body - f_sub * WATER_REST_DENSITY_KGM3) / eff_inertia_rho;
            let ax_net: f32 = eff_gx * net_buoy_factor;
            let ay_net: f32 = eff_gy * net_buoy_factor;
            let rel_x: f32 = fu_avg - vx;
            let rel_y: f32 = fv_avg - vy;
            let drag_coeff: f32 = 0.8 + f_sub * (6.8 * cfg.get_viscosity_scale().sqrt());
            let mut nvx: f32 = vx + (ax_net + rel_x * drag_coeff) * sub_dt;
            let mut nvy: f32 = vy + (ay_net + rel_y * drag_coeff) * sub_dt;
            nvx = nvx.clamp(-2.0, 2.0);
            nvy = nvy.clamp(-2.0, 2.0);
            let br: f32 = body.get_radius();
            let (cx, cy, wn_x, wn_y, hit): (f32, f32, f32, f32, bool) = clamp_to_rounded_vessel(
                body.get_x() + nvx * sub_dt,
                body.get_y() + nvy * sub_dt,
                w,
                h_vessel,
                br * 1.04,
                corner_r,
            );
            if hit {
                let vn: f32 = nvx * wn_x + nvy * wn_y;
                if vn < 0.0 {
                    nvx -= 1.35 * vn * wn_x;
                    nvy -= 1.35 * vn * wn_y;
                }
            }
            let ang_damp: f32 = (-sub_dt * (1.2 + f_sub * 4.2)).exp();
            let next_omega: f32 =
                ((body.get_omega() + torque_acc * sub_dt * 1.8) * ang_damp).clamp(-14.0, 14.0);
            body.set_x(cx);
            body.set_y(cy);
            body.set_vx(nvx);
            body.set_vy(nvy);
            body.set_omega(next_omega);
            body.set_angle(body.get_angle() + next_omega * sub_dt);
            body.set_submerged_fraction(f_sub);
        }
        for i in 0..b_cnt {
            for j in (i + 1)..b_cnt {
                let dx: f32 = updated[j].get_x() - updated[i].get_x();
                let dy: f32 = updated[j].get_y() - updated[i].get_y();
                let min_d: f32 = updated[i].get_radius() + updated[j].get_radius();
                let d2: f32 = dx * dx + dy * dy;
                if d2 < min_d * min_d && d2 > 1.0e-12 {
                    let dist: f32 = d2.sqrt();
                    let nx: f32 = dx / dist;
                    let ny: f32 = dy / dist;
                    let pen: f32 = (min_d - dist) * 0.5;
                    updated[i].set_x(updated[i].get_x() - nx * pen);
                    updated[i].set_y(updated[i].get_y() - ny * pen);
                    updated[j].set_x(updated[j].get_x() + nx * pen);
                    updated[j].set_y(updated[j].get_y() + ny * pen);
                    let rvx: f32 = updated[j].get_vx() - updated[i].get_vx();
                    let rvy: f32 = updated[j].get_vy() - updated[i].get_vy();
                    let rel_n: f32 = rvx * nx + rvy * ny;
                    if rel_n < 0.0 {
                        let imp: f32 = -0.68 * rel_n;
                        updated[i].set_vx(updated[i].get_vx() - nx * imp);
                        updated[i].set_vy(updated[i].get_vy() - ny * imp);
                        updated[j].set_vx(updated[j].get_vx() + nx * imp);
                        updated[j].set_vy(updated[j].get_vy() + ny * imp);
                    }
                }
            }
        }
        self.get_mut_buoyant_bodies()[..b_cnt].copy_from_slice(&updated[..b_cnt]);
    }

    /// Spawns aerated foam & buoyant micro-bubbles at energetic wave crests and advances rising bubbles against live gravity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Step delta time in seconds.
    fn step_bubbles_and_foam(&mut self, dt: f32) {
        let cfg: GyroLiquidConfig = self.get_config();
        let w: f32 = cfg.get_vessel_width_m();
        let h_vessel: f32 = cfg.get_vessel_height_m();
        let d0: f32 = self.get_rest_spacing_m();
        let gx: f32 = self.get_gravity_x();
        let gy: f32 = self.get_gravity_y();
        let g_mag: f32 = (gx * gx + gy * gy).sqrt();
        let (rise_x, rise_y): (f32, f32) = if g_mag > 0.25 {
            (-gx / g_mag, -gy / g_mag)
        } else {
            (0.0, -1.0)
        };
        let mut active: usize = self.get_bubble_count();
        let mut i: usize = 0;
        while i < active {
            let bub: FluidBubble = self.get_bubbles()[i];
            let next_age: f32 = bub.get_age() + dt;
            if next_age >= bub.get_lifetime() {
                active -= 1;
                let last: FluidBubble = self.get_bubbles()[active];
                self.get_mut_bubbles()[i] = last;
                continue;
            }
            let (rho_ratio, fu, fv): (f32, f32, f32) =
                self.sample_fluid_at(bub.get_x(), bub.get_y());
            let in_water: bool = rho_ratio > 0.34;
            let (nvx, nvy, next_foam): (f32, f32, f32) = if in_water {
                let target_vx: f32 = fu + rise_x * FLUID_BUBBLE_RISE_SPEED_MPS;
                let target_vy: f32 = fv + rise_y * FLUID_BUBBLE_RISE_SPEED_MPS;
                let blend: f32 = (dt * 7.0).min(1.0);
                (
                    bub.get_vx() + (target_vx - bub.get_vx()) * blend,
                    bub.get_vy() + (target_vy - bub.get_vy()) * blend,
                    (bub.get_foam_factor() * 0.94).max(0.0),
                )
            } else {
                let decay: f32 = (-dt * 4.5).exp();
                (
                    bub.get_vx() * decay + fu * 0.2,
                    bub.get_vy() * decay + fv * 0.2,
                    (bub.get_foam_factor() + dt * 2.4).min(1.0),
                )
            };
            let nx: f32 = (bub.get_x() + nvx * dt).clamp(d0 * 0.5, w - d0 * 0.5);
            let ny: f32 = (bub.get_y() + nvy * dt).clamp(d0 * 0.5, h_vessel - d0 * 0.5);
            let mut updated_bub: FluidBubble = bub;
            updated_bub.set_x(nx);
            updated_bub.set_y(ny);
            updated_bub.set_vx(nvx);
            updated_bub.set_vy(nvy);
            updated_bub.set_age(next_age);
            updated_bub.set_foam_factor(next_foam);
            self.get_mut_bubbles()[i] = updated_bub;
            i += 1;
        }
        let n: usize = self.get_particle_count();
        let mut rng: u64 = self.get_rng_state();
        let mut spawned: usize = 0;
        let max_spawn_per_step: usize = 8;
        let speed_thresh2: f32 = FLUID_FOAM_SPEED_THRESHOLD_MPS * FLUID_FOAM_SPEED_THRESHOLD_MPS;
        let Self {
            pos_x,
            pos_y,
            vel_x,
            vel_y,
            density,
            vorticity,
            bubbles,
            ..
        } = self;
        for idx in (0..n).step_by(3) {
            if active >= FLUID_MAX_BUBBLES || spawned >= max_spawn_per_step {
                break;
            }
            let spd2: f32 = vel_x[idx] * vel_x[idx] + vel_y[idx] * vel_y[idx];
            let near_surface: bool = density[idx] < WATER_REST_DENSITY_KGM3 * 0.84;
            let high_vort: bool = vorticity[idx].abs() > 14.0;
            if spd2 > speed_thresh2 && (near_surface || high_vort) {
                let r_roll: f32 = fluid_next_rand_f32(&mut rng);
                if r_roll < 0.26 {
                    let jitter_x: f32 = (fluid_next_rand_f32(&mut rng) - 0.5) * d0 * 0.8;
                    let jitter_y: f32 = (fluid_next_rand_f32(&mut rng) - 0.5) * d0 * 0.8;
                    let rad: f32 = d0 * (0.28 + fluid_next_rand_f32(&mut rng) * 0.42);
                    let life: f32 = 0.55 + fluid_next_rand_f32(&mut rng) * 1.1;
                    let foam_val: f32 = if near_surface { 0.85 } else { 0.12 };
                    bubbles[active] = FluidBubble::spawn(
                        [
                            (pos_x[idx] + jitter_x).clamp(d0 * 0.5, w - d0 * 0.5),
                            (pos_y[idx] + jitter_y).clamp(d0 * 0.5, h_vessel - d0 * 0.5),
                        ],
                        [vel_x[idx] * 0.6, vel_y[idx] * 0.6],
                        rad,
                        life,
                        foam_val,
                    );
                    active += 1;
                    spawned += 1;
                }
            }
        }
        self.set_rng_state(rng);
        self.set_bubble_count(active);
    }

    /// Advances the entire physical liquid simulation by `dt` seconds with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Fixed simulation timestep in seconds.
    pub fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let clamped_dt: f32 = dt.clamp(1.0 / 480.0, FLUID_MAX_STEP_DT);
        let substeps: u32 = self.get_config().get_substeps().clamp(2, 4);
        let sub_dt: f32 = clamped_dt / (substeps as f32);
        let shake_decay: f32 = (-clamped_dt * FLUID_SHAKE_DECAY_PER_SEC).exp();
        for _ in 0..substeps {
            self.run_substep(sub_dt);
        }
        self.set_shake_accel_x(self.get_shake_accel_x() * shake_decay);
        self.set_shake_accel_y(self.get_shake_accel_y() * shake_decay);
        self.step_bubbles_and_foam(clamped_dt);
        self.set_sim_time_secs(self.get_sim_time_secs() + clamped_dt);
        self.update_diagnostics();
    }

    /// Recomputes live fluid kinetic energy (`mJ/m`) and peak wave crest elevation relative to gravity-aligned mean level.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    fn update_diagnostics(&mut self) {
        let n: usize = self.get_particle_count();
        if n == 0 {
            self.set_kinetic_energy_mj(0.0);
            self.set_peak_wave_height_m(0.0);
            return;
        }
        let m_p: f32 = self.get_particle_mass_kgpm();
        let gx: f32 = self.get_gravity_x();
        let gy: f32 = self.get_gravity_y();
        let g_mag: f32 = (gx * gx + gy * gy).sqrt();
        let (up_x, up_y): (f32, f32) = if g_mag > 0.25 {
            (-gx / g_mag, -gy / g_mag)
        } else {
            (0.0, -1.0)
        };
        let mut ke_sum: f32 = 0.0;
        let mut min_proj: f32 = f32::INFINITY;
        let mut max_proj: f32 = f32::NEG_INFINITY;
        let mut avg_proj: f32 = 0.0;
        let Self {
            pos_x,
            pos_y,
            vel_x,
            vel_y,
            ..
        } = self;
        for i in 0..n {
            let v2: f32 = vel_x[i] * vel_x[i] + vel_y[i] * vel_y[i];
            ke_sum += 0.5 * m_p * v2;
            let proj: f32 = pos_x[i] * up_x + pos_y[i] * up_y;
            avg_proj += proj;
            if proj < min_proj {
                min_proj = proj;
            }
            if proj > max_proj {
                max_proj = proj;
            }
        }
        let mean_proj: f32 = avg_proj / (n as f32);
        let expected_half_span: f32 = (max_proj - min_proj) * 0.5;
        let wave_amp: f32 = ((max_proj - mean_proj) - expected_half_span).abs();
        self.set_kinetic_energy_mj(ke_sum * 1000.0);
        self.set_peak_wave_height_m(wave_amp);
    }

    /// Captures current particle, buoyant body, and bubble states directly into pre-allocated `dst` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid solver reference.
    /// - `&mut FluidSimSnapshot` - Pre-allocated destination snapshot.
    pub fn capture_snapshot_into(&self, dst: &mut FluidSimSnapshot) {
        let cfg: GyroLiquidConfig = self.get_config();
        let n: usize = self.get_particle_count().min(FLUID_MAX_PARTICLES);
        let b_cnt: usize = self.get_buoyant_body_count().min(FLUID_MAX_BUOYANT_BODIES);
        let bub_cnt: usize = self.get_bubble_count().min(FLUID_MAX_BUBBLES);
        dst.set_vessel_width_m(cfg.get_vessel_width_m());
        dst.set_vessel_height_m(cfg.get_vessel_height_m());
        dst.set_kernel_radius_m(self.get_kernel_radius_m());
        dst.set_particle_count(n);
        dst.set_buoyant_body_count(b_cnt);
        dst.set_bubble_count(bub_cnt);
        dst.set_gravity_x(self.get_gravity_x());
        dst.set_gravity_y(self.get_gravity_y());
        dst.set_gravity_z(self.get_gravity_z());
        dst.set_sim_time_secs(self.get_sim_time_secs());
        let inv_rho0: f32 = 1.0 / WATER_REST_DENSITY_KGM3;
        dst.get_mut_pos_x()[..n].copy_from_slice(&self.get_pos_x()[..n]);
        dst.get_mut_pos_y()[..n].copy_from_slice(&self.get_pos_y()[..n]);
        dst.get_mut_vel_x()[..n].copy_from_slice(&self.get_vel_x()[..n]);
        dst.get_mut_vel_y()[..n].copy_from_slice(&self.get_vel_y()[..n]);
        let src_dens: &[f32] = self.get_density();
        let dst_ratio: &mut [f32] = dst.get_mut_density_ratio();
        for i in 0..n {
            dst_ratio[i] = src_dens[i] * inv_rho0;
        }
        dst.get_mut_buoyant_bodies()[..b_cnt].copy_from_slice(&self.get_buoyant_bodies()[..b_cnt]);
        dst.get_mut_bubbles()[..bub_cnt].copy_from_slice(&self.get_bubbles()[..bub_cnt]);
    }

    /// Computes the liquid center of mass `(cx, cy)` in SI meters inside the vessel.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid solver reference.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Center of mass coordinates `(x_m, y_m)`.
    #[must_use]
    pub fn center_of_mass(&self) -> (f32, f32) {
        let n: usize = self.get_particle_count();
        if n == 0 {
            let cfg: GyroLiquidConfig = self.get_config();
            return (
                cfg.get_vessel_width_m() * 0.5,
                cfg.get_vessel_height_m() * 0.5,
            );
        }
        let px: &[f32] = self.get_pos_x();
        let py: &[f32] = self.get_pos_y();
        let mut sx: f32 = 0.0;
        let mut sy: f32 = 0.0;
        for i in 0..n {
            sx += px[i];
            sy += py[i];
        }
        let inv_n: f32 = 1.0 / (n as f32);
        (sx * inv_n, sy * inv_n)
    }

    /// Returns `true` if any active particle, buoyant body, or bubble has non-finite coordinates or escaped vessel bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid solver reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when NaN/Inf or out-of-bounds escape is detected.
    #[must_use]
    pub fn has_invalid_or_escaped_state(&self) -> bool {
        let cfg: GyroLiquidConfig = self.get_config();
        let w: f32 = cfg.get_vessel_width_m();
        let h: f32 = cfg.get_vessel_height_m();
        let n: usize = self.get_particle_count();
        let px: &[f32] = self.get_pos_x();
        let py: &[f32] = self.get_pos_y();
        let vx: &[f32] = self.get_vel_x();
        let vy: &[f32] = self.get_vel_y();
        for i in 0..n {
            if !px[i].is_finite()
                || !py[i].is_finite()
                || !vx[i].is_finite()
                || !vy[i].is_finite()
                || px[i] < -1.0e-3
                || px[i] > w + 1.0e-3
                || py[i] < -1.0e-3
                || py[i] > h + 1.0e-3
            {
                return true;
            }
        }
        let b_cnt: usize = self.get_buoyant_body_count();
        for body in self.get_buoyant_bodies().iter().take(b_cnt) {
            if !body.get_x().is_finite()
                || !body.get_y().is_finite()
                || !body.get_vx().is_finite()
                || !body.get_vy().is_finite()
                || !body.get_angle().is_finite()
                || body.get_x() < -1.0e-3
                || body.get_x() > w + 1.0e-3
                || body.get_y() < -1.0e-3
                || body.get_y() > h + 1.0e-3
            {
                return true;
            }
        }
        false
    }
}
