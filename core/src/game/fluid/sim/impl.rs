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
        let item_count: usize = src.get_particle_count().min(FLUID_MAX_PARTICLES);
        let b_count: usize = src.get_buoyant_body_count().min(FLUID_MAX_BUOYANT_BODIES);
        let bub_count: usize = src.get_bubble_count().min(FLUID_MAX_BUBBLES);
        self.set_vessel_width_m(src.get_vessel_width_m());
        self.set_vessel_height_m(src.get_vessel_height_m());
        self.set_kernel_radius_m(src.get_kernel_radius_m());
        self.set_particle_count(item_count);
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
        self.get_mut_pos_x()[..item_count].copy_from_slice(&src.get_pos_x()[..item_count]);
        self.get_mut_pos_y()[..item_count].copy_from_slice(&src.get_pos_y()[..item_count]);
        self.get_mut_vel_x()[..item_count].copy_from_slice(&src.get_vel_x()[..item_count]);
        self.get_mut_vel_y()[..item_count].copy_from_slice(&src.get_vel_y()[..item_count]);
        self.get_mut_density_ratio()[..item_count]
            .copy_from_slice(&src.get_density_ratio()[..item_count]);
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
        let blend_factor: f32 = alpha.clamp(0.0, 1.0);
        let omt: f32 = 1.0 - blend_factor;
        let n_prev: usize = self.get_particle_count();
        let n_next: usize = next.get_particle_count().min(FLUID_MAX_PARTICLES);
        let dw: f32 = (self.get_vessel_width_m() - next.get_vessel_width_m()).abs();
        let dh: f32 = (self.get_vessel_height_m() - next.get_vessel_height_m()).abs();
        if n_prev != n_next || dw > 1.0e-4 || dh > 1.0e-4 {
            out.copy_from_snapshot(next);
            return;
        }
        let b_next: usize = next.get_buoyant_body_count().min(FLUID_MAX_BUOYANT_BODIES);
        let bub_next: usize = next.get_bubble_count().min(FLUID_MAX_BUBBLES);
        out.set_kernel_radius_m(next.get_kernel_radius_m());
        out.set_particle_count(n_next);
        out.set_buoyant_body_count(b_next);
        out.set_bubble_count(bub_next);
        if out.get_pos_x().len() < FLUID_MAX_PARTICLES {
            out.get_mut_pos_x().resize(FLUID_MAX_PARTICLES, 0.0);
            out.get_mut_pos_y().resize(FLUID_MAX_PARTICLES, 0.0);
            out.get_mut_vel_x().resize(FLUID_MAX_PARTICLES, 0.0);
            out.get_mut_vel_y().resize(FLUID_MAX_PARTICLES, 0.0);
            out.get_mut_density_ratio().resize(FLUID_MAX_PARTICLES, 1.0);
        }
        if out.get_buoyant_bodies().len() < FLUID_MAX_BUOYANT_BODIES {
            out.get_mut_buoyant_bodies()
                .resize(FLUID_MAX_BUOYANT_BODIES, BuoyantBody::default());
        }
        if out.get_bubbles().len() < FLUID_MAX_BUBBLES {
            out.get_mut_bubbles()
                .resize(FLUID_MAX_BUBBLES, FluidBubble::default());
        }
        out.get_mut_buoyant_bodies()[..b_next]
            .copy_from_slice(&next.get_buoyant_bodies()[..b_next]);
        out.get_mut_bubbles()[..bub_next].copy_from_slice(&next.get_bubbles()[..bub_next]);
        out.set_vessel_width_m(
            self.get_vessel_width_m() * omt + next.get_vessel_width_m() * blend_factor,
        );
        out.set_vessel_height_m(
            self.get_vessel_height_m() * omt + next.get_vessel_height_m() * blend_factor,
        );
        out.set_gravity_x(self.get_gravity_x() * omt + next.get_gravity_x() * blend_factor);
        out.set_gravity_y(self.get_gravity_y() * omt + next.get_gravity_y() * blend_factor);
        out.set_gravity_z(self.get_gravity_z() * omt + next.get_gravity_z() * blend_factor);
        out.set_sim_time_secs(
            self.get_sim_time_secs() * omt + next.get_sim_time_secs() * blend_factor,
        );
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
            bubbles: obubbles,
            ..
        } = out;
        for item_index in 0..n_next {
            opx[item_index] = px0[item_index] * omt + px1[item_index] * blend_factor;
            opy[item_index] = py0[item_index] * omt + py1[item_index] * blend_factor;
            ovx[item_index] = vx0[item_index] * omt + vx1[item_index] * blend_factor;
            ovy[item_index] = vy0[item_index] * omt + vy1[item_index] * blend_factor;
            odr[item_index] = dr0[item_index] * omt + dr1[item_index] * blend_factor;
        }
        let b_count: usize = next
            .get_buoyant_body_count()
            .min(self.get_buoyant_body_count())
            .min(FLUID_MAX_BUOYANT_BODIES);
        let b0: &[BuoyantBody] = self.get_buoyant_bodies();
        let b1: &[BuoyantBody] = next.get_buoyant_bodies();
        for idx in 0..b_count {
            let mut body: BuoyantBody = b1[idx];
            body.set_x(b0[idx].get_x() * omt + b1[idx].get_x() * blend_factor);
            body.set_y(b0[idx].get_y() * omt + b1[idx].get_y() * blend_factor);
            body.set_vx(b0[idx].get_vx() * omt + b1[idx].get_vx() * blend_factor);
            body.set_vy(b0[idx].get_vy() * omt + b1[idx].get_vy() * blend_factor);
            let raw_angle_diff: f32 = b1[idx].get_angle() - b0[idx].get_angle();
            let da: f32 = if raw_angle_diff.is_finite() {
                (raw_angle_diff + PI).rem_euclid(TAU) - PI
            } else {
                0.0
            };
            body.set_angle(b0[idx].get_angle() + da * blend_factor);
            obodies[idx] = body;
        }
        let bub_count: usize = next
            .get_bubble_count()
            .min(self.get_bubble_count())
            .min(FLUID_MAX_BUBBLES);
        let bub0: &[FluidBubble] = self.get_bubbles();
        let bub1: &[FluidBubble] = next.get_bubbles();
        for idx in 0..bub_count {
            let prev_b: FluidBubble = bub0[idx];
            let next_b: FluidBubble = bub1[idx];
            let continuous: bool = next_b.get_age() >= prev_b.get_age()
                && (next_b.get_x() - prev_b.get_x()).abs() < 0.08
                && (next_b.get_y() - prev_b.get_y()).abs() < 0.08;
            if continuous {
                let mut blended: FluidBubble = next_b;
                blended.set_x(prev_b.get_x() * omt + next_b.get_x() * blend_factor);
                blended.set_y(prev_b.get_y() * omt + next_b.get_y() * blend_factor);
                blended.set_vx(prev_b.get_vx() * omt + next_b.get_vx() * blend_factor);
                blended.set_vy(prev_b.get_vy() * omt + next_b.get_vy() * blend_factor);
                blended.set_age(prev_b.get_age() * omt + next_b.get_age() * blend_factor);
                obubbles[idx] = blended;
            }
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
            neighbor_w: vec![0.0; FLUID_MAX_PARTICLES * FLUID_MAX_NEIGHBORS],
            neighbor_gf: vec![0.0; FLUID_MAX_PARTICLES * FLUID_MAX_NEIGHBORS],
            settled_gravity_x: 0.0,
            settled_gravity_y: STANDARD_GRAVITY_MPS2,
            last_max_speed_mps: 0.0,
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
        let config_spec: GyroLiquidConfig = self.get_config();
        let width_val: f32 = config_spec.get_vessel_width_m().clamp(0.06, 0.24);
        let h_vessel: f32 = config_spec.get_vessel_height_m().clamp(0.06, 0.24);
        let fill: f32 = config_spec
            .get_fill_ratio()
            .clamp(FLUID_MIN_FILL_RATIO, FLUID_MAX_FILL_RATIO);
        let item_count: usize = self.get_particle_count().clamp(64, FLUID_MAX_PARTICLES);
        let water_area: f32 = fill * width_val * h_vessel;
        let particle_area: f32 = water_area / (item_count as f32);
        let d0: f32 = particle_area.sqrt();
        let height_val: f32 = (d0 * FLUID_KERNEL_RADIUS_MULT).max(0.0025);
        let h2: f32 = height_val * height_val;
        let h4: f32 = h2 * h2;
        let h5: f32 = h4 * height_val;
        let h8: f32 = h4 * h4;
        let poly6_coeff: f32 = 4.0 / (PI * h8);
        let spiky_grad_coeff: f32 = -30.0 / (PI * h5);
        let dq: f32 = FLUID_SCORR_DQ_RATIO * height_val;
        let w_dq: f32 = poly6_2d(dq * dq, h2, poly6_coeff).max(1.0e-6);
        let gw: usize = ((width_val / height_val).ceil() as usize).clamp(4, 64);
        let gh: usize = ((h_vessel / height_val).ceil() as usize).clamp(4, 64);
        let (final_gw, final_gh): (usize, usize) = if gw * gh > FLUID_MAX_GRID_CELLS {
            (64, FLUID_MAX_GRID_CELLS / 64)
        } else {
            (gw, gh)
        };
        self.set_rest_spacing_m(d0);
        self.set_particle_area_m2(particle_area);
        self.set_particle_mass_kgpm(WATER_REST_DENSITY_KGM3 * particle_area);
        self.set_kernel_radius_m(height_val);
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
        let mut config_spec: GyroLiquidConfig = self.get_config();
        let fill: f32 = config_spec
            .get_fill_ratio()
            .clamp(FLUID_MIN_FILL_RATIO, FLUID_MAX_FILL_RATIO);
        config_spec.set_fill_ratio(fill);
        let width_val: f32 = config_spec.get_vessel_width_m().clamp(0.06, 0.24);
        let h_vessel: f32 = config_spec.get_vessel_height_m().clamp(0.06, 0.24);
        config_spec.set_vessel_width_m(width_val);
        config_spec.set_vessel_height_m(h_vessel);
        self.set_config(config_spec);
        let target_n: usize = (((config_spec.get_base_particle_count() as f32) * (fill / 0.50))
            .round() as usize)
            .clamp(120, FLUID_MAX_PARTICLES);
        self.set_particle_count(target_n);
        self.recompute_kernel_constants();
        let d0: f32 = self.get_rest_spacing_m();
        let pad: f32 = d0 * 0.54;
        let usable_w: f32 = (width_val - 2.0 * pad).max(d0 * 2.0);
        let usable_h: f32 = (h_vessel - 2.0 * pad).max(d0 * 2.0);
        let cols: usize = ((usable_w / d0).round() as usize).max(4);
        let col_step: f32 = usable_w / (cols as f32);
        let rows: usize = target_n.div_ceil(cols);
        let pool_h: f32 = (usable_h * fill).clamp(d0 * 1.5, usable_h);
        let row_step: f32 = pool_h / (rows.max(1) as f32);
        let corner_r: f32 = width_val.min(h_vessel) * FLUID_CORNER_RADIUS_RATIO;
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
                lambda,
                ..
            } = self;
            for item_index in 0..target_n {
                let row: usize = item_index / cols;
                let col: usize = item_index % cols;
                let rem_in_row: usize = if row + 1 == rows {
                    target_n - row * cols
                } else {
                    cols
                };
                let row_span_w: f32 = (rem_in_row as f32) * col_step;
                let row_x0: f32 = (width_val - row_span_w) * 0.5;
                let stagger: f32 = if rem_in_row == cols {
                    if (row & 1) == 1 {
                        0.22 * col_step
                    } else {
                        -0.22 * col_step
                    }
                } else {
                    0.0
                };
                let rx: f32 = row_x0 + (col as f32 + 0.5) * col_step + stagger;
                let ry: f32 = h_vessel - pad - (row as f32 + 0.5) * row_step;
                let (cx, cy, _, _, _): (f32, f32, f32, f32, bool) =
                    clamp_to_rounded_vessel(rx, ry, width_val, h_vessel, pad, corner_r);
                pos_x[item_index] = cx;
                pos_y[item_index] = cy;
                pred_x[item_index] = cx;
                pred_y[item_index] = cy;
                vel_x[item_index] = 0.0;
                vel_y[item_index] = 0.0;
                density[item_index] = WATER_REST_DENSITY_KGM3;
                vorticity[item_index] = 0.0;
                lambda[item_index] = 0.0;
            }
        }
        self.set_rng_state(FLUID_RNG_SEED);
        self.set_bubble_count(0);
        self.set_shake_accel_x(0.0);
        self.set_shake_accel_y(0.0);
        self.set_linear_accel_x(0.0);
        self.set_linear_accel_y(0.0);
        self.set_angular_vel_cw(0.0);
        self.set_prev_angular_vel_cw(0.0);
        self.set_angular_accel_cw(0.0);
        self.reset_buoyant_bodies();
        self.relax_positions_silent(FLUID_HYDROSTATIC_RELAX_ITERS);
        let n_zero: usize = self.get_particle_count();
        self.get_mut_vel_x()[..n_zero].fill(0.0);
        self.get_mut_vel_y()[..n_zero].fill(0.0);
        self.get_mut_vorticity()[..n_zero].fill(0.0);
        self.set_kinetic_energy_mj(0.0);
        self.set_peak_wave_height_m(0.0);
    }

    /// Runs `passes` silent position-only PBF constraint iterations without modifying velocities so initial or resized pools start in hydrostatic equilibrium.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `u32` - Number of silent PBF position relaxation passes.
    fn relax_positions_silent(&mut self, passes: u32) {
        let item_count: usize = self.get_particle_count();
        if item_count == 0 || passes == 0 {
            return;
        }
        let config_spec: GyroLiquidConfig = self.get_config();
        let width_val: f32 = config_spec.get_vessel_width_m();
        let h_vessel: f32 = config_spec.get_vessel_height_m();
        let d0: f32 = self.get_rest_spacing_m();
        let pad: f32 = d0 * 0.52;
        let corner_r: f32 = width_val.min(h_vessel) * FLUID_CORNER_RADIUS_RATIO;
        let height_val: f32 = self.get_kernel_radius_m();
        let h2: f32 = height_val * height_val;
        let inv_h: f32 = 1.0 / height_val.max(1.0e-5);
        let poly6_c: f32 = self.get_poly6_coeff();
        let spiky_c: f32 = self.get_spiky_grad_coeff();
        let inv_w_dq: f32 = 1.0 / self.get_w_dq().max(1.0e-6);
        let a_p: f32 = self.get_particle_area_m2();
        let m_p: f32 = self.get_particle_mass_kgpm();
        let cfm_eps: f32 = FLUID_CFM_RELAXATION_FACTOR / a_p.max(1.0e-9);
        let scorr_scale: f32 = -FLUID_SCORR_K * a_p;
        let self_poly6: f32 = m_p * poly6_2d(0.0, h2, poly6_c);
        let gw: i32 = self.get_grid_w() as i32;
        let gh: i32 = self.get_grid_h() as i32;
        let gw_u: usize = gw as usize;
        for _ in 0..passes {
            self.rebuild_spatial_grid();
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
                let search_r2: f32 = h2 * 1.15;
                for item_index in 0..item_count {
                    let xi: f32 = pred_x[item_index];
                    let yi: f32 = pred_y[item_index];
                    let cx: i32 = ((xi * inv_h).floor() as i32).clamp(0, gw - 1);
                    let cy: i32 = ((yi * inv_h).floor() as i32).clamp(0, gh - 1);
                    let x0: i32 = (cx - 1).max(0);
                    let x1: i32 = (cx + 1).min(gw - 1);
                    let y0: i32 = (cy - 1).max(0);
                    let y1: i32 = (cy + 1).min(gh - 1);
                    let base: usize = item_index * FLUID_MAX_NEIGHBORS;
                    let mut count: usize = 0;
                    for ny in y0..=y1 {
                        let row_off: usize = (ny as usize) * gw_u;
                        for nx in x0..=x1 {
                            let cid: usize = row_off + (nx as usize);
                            let source_val: usize = cell_starts[cid] as usize;
                            let event_ref: usize = cell_starts[cid + 1] as usize;
                            for &raw_j in &sorted_indices[source_val..event_ref] {
                                let inner_index: usize = raw_j as usize;
                                if item_index == inner_index {
                                    continue;
                                }
                                let dx: f32 = xi - pred_x[inner_index];
                                let dy: f32 = yi - pred_y[inner_index];
                                if dx * dx + dy * dy < search_r2 {
                                    neighbor_indices[base + count] = inner_index as u16;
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
                    neighbor_counts[item_index] = count as u8;
                }
            }
            let Self {
                pos_x,
                pos_y,
                pred_x,
                pred_y,
                lambda,
                density,
                corr_x,
                corr_y,
                neighbor_indices,
                neighbor_counts,
                neighbor_w,
                neighbor_gf,
                buoyant_bodies,
                buoyant_body_count,
                ..
            } = self;
            for outer_index in 0..item_count {
                let xi: f32 = pred_x[outer_index];
                let yi: f32 = pred_y[outer_index];
                let base: usize = outer_index * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[outer_index] as usize;
                let mut rho: f32 = self_poly6;
                let mut grad_ix: f32 = 0.0;
                let mut grad_iy: f32 = 0.0;
                let mut sum_grad_sq: f32 = 0.0;
                for local_n in 0..cnt {
                    let slot: usize = base + local_n;
                    let col_index: usize = neighbor_indices[slot] as usize;
                    let dx: f32 = xi - pred_x[col_index];
                    let dy: f32 = yi - pred_y[col_index];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 {
                        let w_val: f32 = poly6_2d(r2, h2, poly6_c);
                        neighbor_w[slot] = w_val;
                        rho += m_p * w_val;
                        if r2 > 1.0e-12 {
                            let red_val: f32 = r2.sqrt();
                            let gf: f32 = a_p * spiky_grad_factor_2d(red_val, height_val, spiky_c);
                            neighbor_gf[slot] = gf;
                            let gx_ij: f32 = gf * dx;
                            let gy_ij: f32 = gf * dy;
                            grad_ix += gx_ij;
                            grad_iy += gy_ij;
                            sum_grad_sq += gx_ij * gx_ij + gy_ij * gy_ij;
                        } else {
                            neighbor_gf[slot] = 0.0;
                        }
                    } else {
                        neighbor_w[slot] = 0.0;
                        neighbor_gf[slot] = 0.0;
                    }
                }
                density[outer_index] = rho;
                let c_val: f32 = (rho / WATER_REST_DENSITY_KGM3 - 1.0).max(0.0);
                sum_grad_sq += grad_ix * grad_ix + grad_iy * grad_iy;
                lambda[outer_index] = if c_val > 0.0 {
                    -c_val / (sum_grad_sq + cfm_eps)
                } else {
                    0.0
                };
            }
            let max_disp: f32 = d0 * 0.35;
            for step_index in 0..item_count {
                let xi: f32 = pred_x[step_index];
                let yi: f32 = pred_y[step_index];
                let lam_i: f32 = lambda[step_index];
                let base: usize = step_index * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[step_index] as usize;
                let mut dpx: f32 = 0.0;
                let mut dpy: f32 = 0.0;
                for local_n in 0..cnt {
                    let slot: usize = base + local_n;
                    let gf: f32 = neighbor_gf[slot];
                    if gf != 0.0 {
                        let sub_index: usize = neighbor_indices[slot] as usize;
                        let dx: f32 = xi - pred_x[sub_index];
                        let dy: f32 = yi - pred_y[sub_index];
                        let ratio: f32 = neighbor_w[slot] * inv_w_dq;
                        let ratio2: f32 = ratio * ratio;
                        let s_corr: f32 = scorr_scale * ratio2 * ratio2;
                        let pressure_mag: f32 = (lam_i + lambda[sub_index] + s_corr) * gf;
                        dpx += pressure_mag * dx;
                        dpy += pressure_mag * dy;
                    }
                }
                let disp2: f32 = dpx * dpx + dpy * dpy;
                if disp2 > max_disp * max_disp {
                    let scale: f32 = max_disp / disp2.sqrt();
                    dpx *= scale;
                    dpy *= scale;
                }
                corr_x[step_index] = dpx;
                corr_y[step_index] = dpy;
            }
            let b_cnt: usize = *buoyant_body_count;
            for cursor_index in 0..item_count {
                let mut nx: f32 = pred_x[cursor_index] + corr_x[cursor_index];
                let mut ny: f32 = pred_y[cursor_index] + corr_y[cursor_index];
                for body in buoyant_bodies.iter().take(b_cnt) {
                    let dx: f32 = nx - body.get_x();
                    let dy: f32 = ny - body.get_y();
                    let min_dist: f32 = body.get_radius() + d0 * 0.36;
                    let d2: f32 = dx * dx + dy * dy;
                    if d2 < min_dist * min_dist && d2 > 1.0e-12 {
                        let dist: f32 = d2.sqrt();
                        let push: f32 = (min_dist - dist) * 0.65 / dist;
                        nx += dx * push;
                        ny += dy * push;
                    }
                }
                let (cx, cy, _, _, _): (f32, f32, f32, f32, bool) =
                    clamp_to_rounded_vessel(nx, ny, width_val, h_vessel, pad, corner_r);
                pred_x[cursor_index] = cx;
                pred_y[cursor_index] = cy;
                pos_x[cursor_index] = cx;
                pos_y[cursor_index] = cy;
            }
        }
    }

    /// Initializes the default floating orb (`450 kg/m³`) and ice cube (`917 kg/m³`) near the free surface.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    pub fn reset_buoyant_bodies(&mut self) {
        let config_spec: GyroLiquidConfig = self.get_config();
        if !config_spec.get_buoyant_bodies_enabled() {
            self.set_buoyant_body_count(0);
            return;
        }
        let width_val: f32 = config_spec.get_vessel_width_m();
        let height_val: f32 = config_spec.get_vessel_height_m();
        let fill: f32 = config_spec.get_fill_ratio();
        let surface_y: f32 =
            (height_val * (1.0 - fill)).clamp(height_val * 0.14, height_val * 0.82);
        let min_dim: f32 = width_val.min(height_val);
        let orb_r: f32 = (min_dim * 0.076).clamp(0.0052, 0.0102);
        let ice_r: f32 = (min_dim * 0.084).clamp(0.0058, 0.0115);
        let orb: BuoyantBody = BuoyantBody::with_pose(
            BuoyantBodyKind::FloatingOrb,
            [
                width_val * 0.33,
                (surface_y - orb_r * 0.10).clamp(orb_r * 1.4, height_val - orb_r * 1.4),
            ],
            0.0,
            orb_r,
            FLOATING_ORB_DENSITY_KGM3,
            0.45,
        );
        let ice: BuoyantBody = BuoyantBody::with_pose(
            BuoyantBodyKind::IceCube,
            [
                width_val * 0.67,
                (surface_y + ice_r * 0.42).clamp(ice_r * 1.4, height_val - ice_r * 1.4),
            ],
            0.18,
            ice_r,
            ICE_DENSITY_KGM3,
            0.917,
        );
        let bodies: &mut [BuoyantBody] = self.get_mut_buoyant_bodies();
        bodies[0] = orb;
        bodies[1] = ice;
        self.set_buoyant_body_count(2);
    }

    /// Adapts physical vessel aspect ratio to match a resized or fullscreen viewport and returns `true` when vessel dimensions changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Target viewport `width / height` aspect ratio.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when physical vessel width/height changed and snapshots should sync discontinuously.
    pub(crate) fn adapt_vessel_aspect_changed(&mut self, aspect_w_over_h: f32) -> bool {
        if !aspect_w_over_h.is_finite() || aspect_w_over_h <= 0.0 {
            return false;
        }
        let clamped_aspect: f32 = aspect_w_over_h.clamp(0.42, 2.45);
        let old_cfg: GyroLiquidConfig = self.get_config();
        let old_w: f32 = old_cfg.get_vessel_width_m();
        let old_h: f32 = old_cfg.get_vessel_height_m();
        let cur_aspect: f32 = old_w / old_h.max(1.0e-4);
        if (cur_aspect - clamped_aspect).abs() < 0.015 {
            return false;
        }
        let target_area: f32 = DEFAULT_VESSEL_WIDTH_M * DEFAULT_VESSEL_HEIGHT_M;
        let new_w: f32 = (target_area * clamped_aspect).sqrt().clamp(0.068, 0.19);
        let new_h: f32 = (target_area / new_w).clamp(0.068, 0.19);
        let mut next_cfg: GyroLiquidConfig = old_cfg;
        next_cfg.set_vessel_width_m(new_w);
        next_cfg.set_vessel_height_m(new_h);
        self.set_config(next_cfg);
        let is_upright_calm: bool = self.get_kinetic_energy_mj() < 0.65
            && self.get_gravity_x().abs() < 1.2
            && self.get_gravity_y() > 7.5
            && self.get_shake_accel_x().abs() < 0.2
            && self.get_shake_accel_y().abs() < 0.2;
        if is_upright_calm {
            let saved_gx: f32 = self.get_gravity_x();
            let saved_gy: f32 = self.get_gravity_y();
            let saved_gz: f32 = self.get_gravity_z();
            let saved_roll: f32 = self.get_virtual_roll_rad();
            let saved_pitch: f32 = self.get_virtual_pitch_rad();
            let saved_time: f32 = self.get_sim_time_secs();
            self.reset_water();
            self.set_gravity_x(saved_gx);
            self.set_gravity_y(saved_gy);
            self.set_gravity_z(saved_gz);
            self.set_virtual_roll_rad(saved_roll);
            self.set_prev_virtual_roll_rad(saved_roll);
            self.set_virtual_pitch_rad(saved_pitch);
            self.set_sim_time_secs(saved_time);
            return true;
        }
        let sx: f32 = new_w / old_w.max(1.0e-4);
        let sy: f32 = new_h / old_h.max(1.0e-4);
        self.recompute_kernel_constants();
        let item_count: usize = self.get_particle_count();
        let d0: f32 = self.get_rest_spacing_m();
        let pad: f32 = d0 * 0.55;
        let corner_r: f32 = new_w.min(new_h) * FLUID_CORNER_RADIUS_RATIO;
        {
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
            for item_index in 0..item_count {
                let (cx, cy, _, _, _): (f32, f32, f32, f32, bool) = clamp_to_rounded_vessel(
                    pos_x[item_index] * sx,
                    pos_y[item_index] * sy,
                    new_w,
                    new_h,
                    pad,
                    corner_r,
                );
                pos_x[item_index] = cx;
                pos_y[item_index] = cy;
                pred_x[item_index] = cx;
                pred_y[item_index] = cy;
            }
            let min_dim: f32 = new_w.min(new_h);
            let b_cnt: usize = *buoyant_body_count;
            for body in buoyant_bodies.iter_mut().take(b_cnt) {
                let new_r: f32 = match body.get_kind() {
                    BuoyantBodyKind::FloatingOrb => (min_dim * 0.076).clamp(0.0052, 0.0102),
                    BuoyantBodyKind::IceCube => (min_dim * 0.084).clamp(0.0058, 0.0115),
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
        self.relax_positions_silent(4);
        true
    }

    /// Adapts physical vessel aspect ratio to match a resized or fullscreen viewport while preserving total physical water area and live wave motion.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Target viewport `width / height` aspect ratio.
    pub fn adapt_vessel_aspect(&mut self, aspect_w_over_h: f32) {
        let _: bool = self.adapt_vessel_aspect_changed(aspect_w_over_h);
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
        let mut config_spec: GyroLiquidConfig = self.get_config();
        config_spec.set_fill_ratio(clamped);
        self.set_config(config_spec);
        self.reset_water();
    }

    /// Updates the relative viscosity multiplier (`0.2..=6.0`, where `1.0` = 20 °C pure water).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Relative viscosity scale factor.
    pub fn set_viscosity(&mut self, viscosity_scale: f32) {
        let mut config_spec: GyroLiquidConfig = self.get_config();
        config_spec.set_viscosity_scale(viscosity_scale.clamp(0.2, 6.0));
        self.set_config(config_spec);
    }

    /// Updates the relative surface tension multiplier (`0.0..=3.0`, where `1.0` = `0.0728 N/m`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Relative surface tension scale factor.
    pub fn set_surface_tension(&mut self, surface_tension_scale: f32) {
        let mut config_spec: GyroLiquidConfig = self.get_config();
        config_spec.set_surface_tension_scale(surface_tension_scale.clamp(0.0, 3.0));
        self.set_config(config_spec);
    }

    /// Enables or disables Archimedes buoyant floating bodies (orb & ice cube).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `bool` - Whether floating buoyant objects are active.
    pub fn set_buoyant_bodies_enabled(&mut self, enabled: bool) {
        let mut config_spec: GyroLiquidConfig = self.get_config();
        let prev: bool = config_spec.get_buoyant_bodies_enabled();
        config_spec.set_buoyant_bodies_enabled(enabled);
        self.set_config(config_spec);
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
        let config_spec: GyroLiquidConfig = self.get_config();
        let width_val: f32 = config_spec.get_vessel_width_m();
        let height_val: f32 = config_spec.get_vessel_height_m();
        let sx: f32 = norm_x.clamp(0.0, 1.0) * width_val;
        let sy: f32 = norm_y.clamp(0.0, 1.0) * height_val;
        let radius: f32 = (width_val.min(height_val) * FLUID_STIR_RADIUS_RATIO).max(0.012);
        let r2_max: f32 = radius * radius;
        let svx: f32 = vel_x_mps.clamp(-2.0, 2.0);
        let svy: f32 = vel_y_mps.clamp(-2.0, 2.0);
        let item_count: usize = self.get_particle_count();
        let Self {
            pos_x,
            pos_y,
            vel_x,
            vel_y,
            buoyant_bodies,
            buoyant_body_count,
            ..
        } = self;
        for item_index in 0..item_count {
            let dx: f32 = pos_x[item_index] - sx;
            let dy: f32 = pos_y[item_index] - sy;
            let d2: f32 = dx * dx + dy * dy;
            if d2 < r2_max {
                let falloff: f32 = 1.0 - (d2 / r2_max).sqrt();
                let gain: f32 = falloff * falloff * 0.52;
                vel_x[item_index] = (vel_x[item_index] + (svx - vel_x[item_index]) * gain)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                vel_y[item_index] = (vel_y[item_index] + (svy - vel_y[item_index]) * gain)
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
                let gain: f32 = falloff * 0.42;
                body.set_vx(body.get_vx() + (svx - body.get_vx()) * gain);
                body.set_vy(body.get_vy() + (svy - body.get_vy()) * gain);
                let torque_kick: f32 = (dx * svy - dy * svx) / (br * br + 1.0e-4);
                body.set_omega((body.get_omega() + torque_kick * 0.32).clamp(-14.0, 14.0));
            }
        }
    }

    /// Feeds a sanitized 6-DOF `DeviceMotionSample` into the non-inertial solver frame with MEMS stationary deadzones and adaptive gravity micro-jitter smoothing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `DeviceMotionSample` - Screen-aligned hardware or synthetic sensor sample.
    /// - `f32` - Timestep in seconds used to estimate Euler angular acceleration `α = dΩ/dt`.
    pub fn apply_device_motion(&mut self, sample: DeviceMotionSample, dt: f32) {
        let clean: DeviceMotionSample = sample.sanitized();
        let safe_dt: f32 = dt.clamp(1.0e-5, FLUID_MAX_STEP_DT);
        let raw_gx: f32 = clean.get_gravity_x();
        let raw_gy: f32 = clean.get_gravity_y();
        let raw_gz: f32 = clean.get_gravity_z();
        let cur_gx: f32 = self.get_gravity_x();
        let cur_gy: f32 = self.get_gravity_y();
        let cur_gz: f32 = self.get_gravity_z();
        let dg: f32 =
            ((raw_gx - cur_gx).powi(2) + (raw_gy - cur_gy).powi(2) + (raw_gz - cur_gz).powi(2))
                .sqrt();
        let g_blend: f32 = if dg <= FLUID_SENSOR_GRAVITY_DEADZONE_MPS2 {
            0.0
        } else if dg >= 1.25 {
            1.0
        } else {
            let base_blend: f32 = 1.0 - (-FLUID_SENSOR_GRAVITY_DAMP_HZ * safe_dt).exp();
            let ramp: f32 = ((dg - FLUID_SENSOR_GRAVITY_DEADZONE_MPS2)
                / (1.25 - FLUID_SENSOR_GRAVITY_DEADZONE_MPS2))
                .clamp(0.0, 1.0);
            base_blend + (1.0 - base_blend) * ramp
        };
        let gx: f32 = cur_gx + (raw_gx - cur_gx) * g_blend;
        let gy: f32 = cur_gy + (raw_gy - cur_gy) * g_blend;
        let gz: f32 = cur_gz + (raw_gz - cur_gz) * g_blend;
        let lx: f32 =
            fluid_sensor_deadzone(clean.get_linear_accel_x(), FLUID_SENSOR_LIN_DEADZONE_MPS2)
                .clamp(-FLUID_MAX_LINEAR_ACCEL_MPS2, FLUID_MAX_LINEAR_ACCEL_MPS2);
        let ly: f32 =
            fluid_sensor_deadzone(clean.get_linear_accel_y(), FLUID_SENSOR_LIN_DEADZONE_MPS2)
                .clamp(-FLUID_MAX_LINEAR_ACCEL_MPS2, FLUID_MAX_LINEAR_ACCEL_MPS2);
        let omega_cw: f32 =
            fluid_sensor_deadzone(-clean.get_gyro_z(), FLUID_SENSOR_GYRO_DEADZONE_RAD_S)
                .clamp(-FLUID_MAX_OMEGA_RAD_S, FLUID_MAX_OMEGA_RAD_S);
        let prev_omega: f32 = self.get_angular_vel_cw();
        let smoothed_alpha: f32 = if omega_cw.abs() < 1.0e-5 && prev_omega.abs() < 1.0e-5 {
            self.get_angular_accel_cw() * 0.40
        } else {
            let raw_alpha: f32 = ((omega_cw - prev_omega) / safe_dt)
                .clamp(-FLUID_MAX_ALPHA_RAD_S2, FLUID_MAX_ALPHA_RAD_S2);
            self.get_angular_accel_cw() * 0.65 + raw_alpha * 0.35
        };
        self.set_gravity_x(gx);
        self.set_gravity_y(gy);
        self.set_gravity_z(gz);
        self.set_linear_accel_x(lx);
        self.set_linear_accel_y(ly);
        self.set_prev_angular_vel_cw(prev_omega);
        self.set_angular_vel_cw(omega_cw);
        self.set_angular_accel_cw(if smoothed_alpha.abs() < 0.02 {
            0.0
        } else {
            smoothed_alpha
        });
        self.set_active_roll_rad(gx.atan2(gy));
    }

    /// Updates gravity, angular velocity `Ω`, and Euler acceleration `α` from desktop virtual tilt angles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Timestep in seconds.
    pub fn sync_virtual_motion(&mut self, dt: f32) {
        let safe_dt: f32 = dt.clamp(1.0e-5, FLUID_MAX_STEP_DT);
        let roll: f32 = self.get_virtual_roll_rad();
        let pitch: f32 = self.get_virtual_pitch_rad();
        let cos_p: f32 = pitch.cos();
        let gx: f32 = STANDARD_GRAVITY_MPS2 * cos_p * roll.sin();
        let gy: f32 = STANDARD_GRAVITY_MPS2 * cos_p * roll.cos();
        let gz: f32 = -STANDARD_GRAVITY_MPS2 * pitch.sin();
        let prev_roll: f32 = self.get_prev_virtual_roll_rad();
        let raw_d_roll: f32 = roll - prev_roll;
        let d_roll: f32 = if raw_d_roll.is_finite() {
            (raw_d_roll + PI).rem_euclid(TAU) - PI
        } else {
            0.0
        };
        let omega_cw: f32 = if d_roll.abs() < 1.0e-5 {
            0.0
        } else {
            (d_roll / safe_dt).clamp(-FLUID_MAX_OMEGA_RAD_S, FLUID_MAX_OMEGA_RAD_S)
        };
        let prev_omega: f32 = self.get_angular_vel_cw();
        let smoothed_alpha: f32 = if omega_cw.abs() < 1.0e-5 && prev_omega.abs() < 1.0e-5 {
            0.0
        } else {
            let raw_alpha: f32 = ((omega_cw - prev_omega) / safe_dt)
                .clamp(-FLUID_MAX_ALPHA_RAD_S2, FLUID_MAX_ALPHA_RAD_S2);
            self.get_angular_accel_cw() * 0.55 + raw_alpha * 0.45
        };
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
        let item_count: usize = self.get_particle_count();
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
        for item_index in 0..item_count {
            let cx: i32 = ((pred_x[item_index] * inv_h).floor() as i32).clamp(0, max_cx);
            let cy: i32 = ((pred_y[item_index] * inv_h).floor() as i32).clamp(0, max_cy);
            let cid: usize = (cy as usize) * gw + (cx as usize);
            particle_cells[item_index] = cid as u32;
            cell_counts[cid] += 1;
        }
        let mut prefix: u32 = 0;
        for char_item in 0..total_cells {
            cell_starts[char_item] = prefix;
            cell_cursors[char_item] = prefix;
            prefix += cell_counts[char_item];
        }
        cell_starts[total_cells] = prefix;
        for (outer_index, &cell) in particle_cells.iter().enumerate().take(item_count) {
            let cid: usize = cell as usize;
            let dst: usize = cell_cursors[cid] as usize;
            cell_cursors[cid] = (dst as u32) + 1;
            sorted_indices[dst] = outer_index as u32;
        }
    }

    /// Evaluates fluid density and average velocity at world coordinate `(qx, qy)` using the active spatial grid.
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
        let height_val: f32 = self.get_kernel_radius_m();
        let h2: f32 = height_val * height_val;
        let inv_h: f32 = 1.0 / height_val.max(1.0e-5);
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
                let source_val: usize = cell_starts[cid] as usize;
                let event_ref: usize = cell_starts[cid + 1] as usize;
                for &raw_j in &sorted_indices[source_val..event_ref] {
                    let inner_index: usize = raw_j as usize;
                    let dx: f32 = qx - pred_x[inner_index];
                    let dy: f32 = qy - pred_y[inner_index];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 {
                        let w_val: f32 = poly6_2d(r2, h2, poly6_c);
                        rho += m_p * w_val;
                        w_sum += w_val;
                        u_sum += w_val * vel_x[inner_index];
                        v_sum += w_val * vel_y[inner_index];
                    }
                }
            }
        }
        let inv_w: f32 = if w_sum > 1.0e-5 { 1.0 / w_sum } else { 0.0 };
        (rho / WATER_REST_DENSITY_KGM3, u_sum * inv_w, v_sum * inv_w)
    }

    /// Executes one full SI PBF substep: non-inertial prediction, fused-kernel Jacobi density constraints with early convergence exit, Laplacian surface tension, speed-gated interior vorticity, XSPH viscosity, calm damping, and buoyant rigid-body coupling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid solver.
    /// - `f32` - Substep delta time in seconds.
    /// - `bool` - Whether to rebuild the CSR spatial hash grid and neighbor list before solving.
    fn run_substep(&mut self, sub_dt: f32, rebuild_neighbors: bool) {
        let config_spec: GyroLiquidConfig = self.get_config();
        let item_count: usize = self.get_particle_count();
        let width_val: f32 = config_spec.get_vessel_width_m();
        let h_vessel: f32 = config_spec.get_vessel_height_m();
        let cx_tank: f32 = width_val * 0.5;
        let cy_tank: f32 = h_vessel * 0.5;
        let d0: f32 = self.get_rest_spacing_m();
        let pad: f32 = d0 * 0.52;
        let corner_r: f32 = width_val.min(h_vessel) * FLUID_CORNER_RADIUS_RATIO;
        let gx: f32 = self.get_gravity_x();
        let gy: f32 = self.get_gravity_y();
        let lin_x: f32 = self.get_linear_accel_x() + self.get_shake_accel_x();
        let lin_y: f32 = self.get_linear_accel_y() + self.get_shake_accel_y();
        let omega: f32 = self.get_angular_vel_cw();
        let omega2: f32 = omega * omega;
        let alpha: f32 = self.get_angular_accel_cw();
        let frame_calm: bool =
            lin_x.hypot(lin_y) < 0.05 && omega.abs() < 0.02 && alpha.abs() < 0.08;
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
            for item_index in 0..item_count {
                let rx: f32 = pos_x[item_index] - cx_tank;
                let ry: f32 = pos_y[item_index] - cy_tank;
                let vx: f32 = vel_x[item_index];
                let vy: f32 = vel_y[item_index];
                let ax: f32 = gx - lin_x + omega2 * rx + alpha * ry + 2.0 * omega * vy;
                let ay: f32 = gy - lin_y + omega2 * ry - alpha * rx - 2.0 * omega * vx;
                let nvx: f32 = (vx + ax * sub_dt)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                let nvy: f32 = (vy + ay * sub_dt)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                vel_x[item_index] = nvx;
                vel_y[item_index] = nvy;
                let (px, py, _, _, _): (f32, f32, f32, f32, bool) = clamp_to_rounded_vessel(
                    pos_x[item_index] + nvx * sub_dt,
                    pos_y[item_index] + nvy * sub_dt,
                    width_val,
                    h_vessel,
                    pad,
                    corner_r,
                );
                pred_x[item_index] = px;
                pred_y[item_index] = py;
            }
        }
        if rebuild_neighbors {
            self.rebuild_spatial_grid();
        }
        let height_val: f32 = self.get_kernel_radius_m();
        let h2: f32 = height_val * height_val;
        let inv_h: f32 = 1.0 / height_val.max(1.0e-5);
        let poly6_c: f32 = self.get_poly6_coeff();
        let spiky_c: f32 = self.get_spiky_grad_coeff();
        let inv_w_dq: f32 = 1.0 / self.get_w_dq().max(1.0e-6);
        let a_p: f32 = self.get_particle_area_m2();
        let m_p: f32 = self.get_particle_mass_kgpm();
        let cfm_eps: f32 = FLUID_CFM_RELAXATION_FACTOR / a_p.max(1.0e-9);
        let scorr_scale: f32 = -FLUID_SCORR_K * a_p;
        let lap_gain: f32 = FLUID_SURFACE_LAPLACIAN_GAIN * config_spec.get_surface_tension_scale();
        let meniscus_gain: f32 =
            FLUID_WALL_MENISCUS_STRENGTH * config_spec.get_surface_tension_scale();
        let gw: i32 = self.get_grid_w() as i32;
        let gh: i32 = self.get_grid_h() as i32;
        let gw_u: usize = gw as usize;
        let base_iters: u32 = config_spec.get_solver_iterations().clamp(2, 6);
        let iters: u32 = if frame_calm
            && self.get_sim_time_secs() > 0.6
            && self.get_kinetic_energy_mj() < 0.05
            && self.get_bubble_count() == 0
        {
            base_iters.min(2)
        } else {
            base_iters
        };
        let g_mag: f32 = (gx * gx + gy * gy).sqrt();
        let (up_x, up_y): (f32, f32) = if g_mag > 0.25 {
            (-gx / g_mag, -gy / g_mag)
        } else {
            (0.0, -1.0)
        };
        let wall_meniscus_band: f32 = d0 * 1.35;
        let self_poly6: f32 = m_p * poly6_2d(0.0, h2, poly6_c);
        let inv_rho0: f32 = 1.0 / WATER_REST_DENSITY_KGM3;
        let ap_spiky_c: f32 = a_p * spiky_c;
        if rebuild_neighbors {
            let Self {
                pred_x,
                pred_y,
                cell_starts,
                sorted_indices,
                neighbor_indices,
                neighbor_counts,
                ..
            } = self;
            let search_r2: f32 = h2 * 1.04;
            for outer_index in 0..item_count {
                let xi: f32 = pred_x[outer_index];
                let yi: f32 = pred_y[outer_index];
                let cx: i32 = ((xi * inv_h).floor() as i32).clamp(0, gw - 1);
                let cy: i32 = ((yi * inv_h).floor() as i32).clamp(0, gh - 1);
                let x0: i32 = (cx - 1).max(0);
                let x1: i32 = (cx + 1).min(gw - 1);
                let y0: i32 = (cy - 1).max(0);
                let y1: i32 = (cy + 1).min(gh - 1);
                let base: usize = outer_index * FLUID_MAX_NEIGHBORS;
                let mut count: usize = 0;
                for ny in y0..=y1 {
                    let row_off: usize = (ny as usize) * gw_u;
                    for nx in x0..=x1 {
                        let cid: usize = row_off + (nx as usize);
                        let source_val: usize = cell_starts[cid] as usize;
                        let event_ref: usize = cell_starts[cid + 1] as usize;
                        for &raw_j in &sorted_indices[source_val..event_ref] {
                            let inner_index: usize = raw_j as usize;
                            if outer_index == inner_index {
                                continue;
                            }
                            let dx: f32 = xi - pred_x[inner_index];
                            let dy: f32 = yi - pred_y[inner_index];
                            if dx * dx + dy * dy < search_r2 {
                                neighbor_indices[base + count] = inner_index as u16;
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
                neighbor_counts[outer_index] = count as u8;
            }
        }
        for iter_idx in 0..iters {
            let Self {
                pred_x,
                pred_y,
                lambda,
                density,
                corr_x,
                corr_y,
                neighbor_indices,
                neighbor_counts,
                neighbor_w,
                neighbor_gf,
                buoyant_bodies,
                buoyant_body_count,
                ..
            } = self;
            let mut max_c_val: f32 = 0.0;
            for step_index in 0..item_count {
                let xi: f32 = pred_x[step_index];
                let yi: f32 = pred_y[step_index];
                let base: usize = step_index * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[step_index] as usize;
                let mut rho: f32 = self_poly6;
                let mut grad_ix: f32 = 0.0;
                let mut grad_iy: f32 = 0.0;
                let mut sum_grad_sq: f32 = 0.0;
                for local_k in 0..cnt {
                    let slot: usize = base + local_k;
                    let col_index: usize = neighbor_indices[slot] as usize;
                    let dx: f32 = xi - pred_x[col_index];
                    let dy: f32 = yi - pred_y[col_index];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 {
                        let diff_h2: f32 = h2 - r2;
                        let w_val: f32 = poly6_c * diff_h2 * diff_h2 * diff_h2;
                        rho += m_p * w_val;
                        neighbor_w[slot] = w_val;
                        if r2 > 1.0e-12 {
                            let r_val: f32 = r2.sqrt();
                            let h_minus_r: f32 = height_val - r_val;
                            let gf: f32 = ap_spiky_c * h_minus_r * h_minus_r / r_val;
                            neighbor_gf[slot] = gf;
                            let gx_ij: f32 = gf * dx;
                            let gy_ij: f32 = gf * dy;
                            grad_ix += gx_ij;
                            grad_iy += gy_ij;
                            sum_grad_sq += gx_ij * gx_ij + gy_ij * gy_ij;
                        } else {
                            neighbor_gf[slot] = 0.0;
                        }
                    } else {
                        neighbor_w[slot] = 0.0;
                        neighbor_gf[slot] = 0.0;
                    }
                }
                density[step_index] = rho;
                let c_val: f32 = (rho * inv_rho0 - 1.0).max(0.0);
                if c_val > max_c_val {
                    max_c_val = c_val;
                }
                sum_grad_sq += grad_ix * grad_ix + grad_iy * grad_iy;
                lambda[step_index] = if c_val > 0.0 {
                    -c_val / (sum_grad_sq + cfm_eps)
                } else {
                    0.0
                };
            }
            let max_disp: f32 = d0 * 0.42;
            let max_disp2: f32 = max_disp * max_disp;
            for cursor_index in 0..item_count {
                let xi: f32 = pred_x[cursor_index];
                let yi: f32 = pred_y[cursor_index];
                let lam_i: f32 = lambda[cursor_index];
                let is_surface: bool = density[cursor_index] < WATER_REST_DENSITY_KGM3 * 0.86;
                let base: usize = cursor_index * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[cursor_index] as usize;
                let mut dpx: f32 = 0.0;
                let mut dpy: f32 = 0.0;
                let mut lap_x: f32 = 0.0;
                let mut lap_y: f32 = 0.0;
                let mut lap_w: f32 = 0.0;
                for local_k in 0..cnt {
                    let slot: usize = base + local_k;
                    let w_r: f32 = neighbor_w[slot];
                    if w_r > 0.0 {
                        let sub_index: usize = neighbor_indices[slot] as usize;
                        let dx: f32 = xi - pred_x[sub_index];
                        let dy: f32 = yi - pred_y[sub_index];
                        let gf: f32 = neighbor_gf[slot];
                        if gf != 0.0 {
                            let ratio: f32 = w_r * inv_w_dq;
                            let ratio2: f32 = ratio * ratio;
                            let s_corr: f32 = scorr_scale * ratio2 * ratio2;
                            let pressure_mag: f32 = (lam_i + lambda[sub_index] + s_corr) * gf;
                            dpx += pressure_mag * dx;
                            dpy += pressure_mag * dy;
                        }
                        if is_surface && lap_gain > 0.0 {
                            lap_x -= dx * w_r;
                            lap_y -= dy * w_r;
                            lap_w += w_r;
                        }
                    }
                }
                if is_surface && lap_w > 1.0e-5 {
                    let inv_lw: f32 = 1.0 / lap_w;
                    let cx_shift: f32 = lap_x * inv_lw;
                    let cy_shift: f32 = lap_y * inv_lw;
                    let tan_x: f32 = -up_y;
                    let tan_y: f32 = up_x;
                    let proj_tan: f32 = cx_shift * tan_x + cy_shift * tan_y;
                    let proj_up: f32 = (cx_shift * up_x + cy_shift * up_y).min(0.0);
                    dpx += (tan_x * proj_tan * 0.45 + up_x * proj_up) * lap_gain;
                    dpy += (tan_y * proj_tan * 0.45 + up_y * proj_up) * lap_gain;
                }
                if is_surface && meniscus_gain > 0.0 && !frame_calm {
                    let near_left: bool = xi - pad < wall_meniscus_band;
                    let near_right: bool = (width_val - pad) - xi < wall_meniscus_band;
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
                if disp2 > max_disp2 {
                    let scale: f32 = max_disp / disp2.sqrt();
                    dpx *= scale;
                    dpy *= scale;
                }
                corr_x[cursor_index] = dpx;
                corr_y[cursor_index] = dpy;
            }
            let b_cnt: usize = *buoyant_body_count;
            for item_index_primary in 0..item_count {
                let mut nx: f32 = pred_x[item_index_primary] + corr_x[item_index_primary];
                let mut ny: f32 = pred_y[item_index_primary] + corr_y[item_index_primary];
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
                    clamp_to_rounded_vessel(nx, ny, width_val, h_vessel, pad, corner_r);
                pred_x[item_index_primary] = cx;
                pred_y[item_index_primary] = cy;
            }
            if iter_idx >= 1 && max_c_val < 0.015 {
                break;
            }
        }
        let inv_sub_dt: f32 = 1.0 / sub_dt.max(1.0e-5);
        let visc_scale: f32 = config_spec.get_viscosity_scale();
        let xsph_c: f32 = (FLUID_BASE_XSPH_COEFF * visc_scale).clamp(0.012, 0.32);
        let surf_xsph_c: f32 = (xsph_c + FLUID_SURFACE_XSPH_BOOST).clamp(0.04, 0.38);
        let base_damp: f32 = (-sub_dt * FLUID_VISCOUS_DAMP_PER_SEC * visc_scale.sqrt()).exp();
        let settle_damp: f32 = (-sub_dt * FLUID_REST_SETTLE_DAMP_PER_SEC).exp();
        let vort_min_spd2: f32 = FLUID_VORTICITY_MIN_SPEED_MPS * FLUID_VORTICITY_MIN_SPEED_MPS;
        let creep_eps: f32 = if frame_calm { d0 * 0.0045 } else { 0.0 };
        let creep_eps2: f32 = creep_eps * creep_eps;
        let mut max_spd2: f32 = 0.0;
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
            for item_index_secondary in 0..item_count {
                let mut dx_step: f32 = pred_x[item_index_secondary] - pos_x[item_index_secondary];
                let mut dy_step: f32 = pred_y[item_index_secondary] - pos_y[item_index_secondary];
                if creep_eps2 > 0.0 && dx_step * dx_step + dy_step * dy_step <= creep_eps2 {
                    dx_step = 0.0;
                    dy_step = 0.0;
                    pred_x[item_index_secondary] = pos_x[item_index_secondary];
                    pred_y[item_index_secondary] = pos_y[item_index_secondary];
                }
                let mut vx: f32 = (dx_step * inv_sub_dt)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                let mut vy: f32 = (dy_step * inv_sub_dt)
                    .clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                let (_, _, wn_x, wn_y, hit): (f32, f32, f32, f32, bool) = clamp_to_rounded_vessel(
                    pred_x[item_index_secondary],
                    pred_y[item_index_secondary],
                    width_val,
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
                        let vn_out: f32 = if vn < -0.22 {
                            -vn * FLUID_WALL_RESTITUTION
                        } else {
                            0.0
                        };
                        vx = tx * vt + wn_x * vn_out;
                        vy = ty * vt + wn_y * vn_out;
                    }
                }
                let spd2: f32 = vx * vx + vy * vy;
                if spd2 > max_spd2 {
                    max_spd2 = spd2;
                }
                vel_x[item_index_secondary] = vx;
                vel_y[item_index_secondary] = vy;
            }
            let any_fast_vort: bool = max_spd2 > vort_min_spd2;
            for item_index_next in 0..item_count {
                let xi: f32 = pred_x[item_index_next];
                let yi: f32 = pred_y[item_index_next];
                let vxi: f32 = vel_x[item_index_next];
                let vyi: f32 = vel_y[item_index_next];
                let is_surface: bool = density[item_index_next] < WATER_REST_DENSITY_KGM3 * 0.88;
                let need_curl: bool = any_fast_vort && !is_surface;
                let base: usize = item_index_next * FLUID_MAX_NEIGHBORS;
                let cnt: usize = neighbor_counts[item_index_next] as usize;
                let mut curl: f32 = 0.0;
                let mut xsph_x: f32 = 0.0;
                let mut xsph_y: f32 = 0.0;
                for &raw_j in &neighbor_indices[base..(base + cnt)] {
                    let peer_index: usize = raw_j as usize;
                    let dx: f32 = xi - pred_x[peer_index];
                    let dy: f32 = yi - pred_y[peer_index];
                    let r2: f32 = dx * dx + dy * dy;
                    if r2 < h2 && r2 > 1.0e-12 {
                        let dvx: f32 = vel_x[peer_index] - vxi;
                        let dvy: f32 = vel_y[peer_index] - vyi;
                        let w_val: f32 = poly6_2d(r2, h2, poly6_c);
                        let rho_j: f32 = density[peer_index].max(WATER_REST_DENSITY_KGM3 * 0.50);
                        let weight: f32 = (m_p / rho_j) * w_val;
                        xsph_x += dvx * weight;
                        xsph_y += dvy * weight;
                        if need_curl {
                            let rect_val: f32 = r2.sqrt();
                            let gf: f32 = a_p * spiky_grad_factor_2d(rect_val, height_val, spiky_c);
                            curl += dvx * (gf * dy) - dvy * (gf * dx);
                        }
                    }
                }
                vorticity[item_index_next] = curl;
                let eff_xsph: f32 = if is_surface { surf_xsph_c } else { xsph_c };
                dvx_scratch[item_index_next] = eff_xsph * xsph_x;
                dvy_scratch[item_index_next] = eff_xsph * xsph_y;
            }
            for item_index_alt in 0..item_count {
                let vxi: f32 = vel_x[item_index_alt];
                let vyi: f32 = vel_y[item_index_alt];
                let spd2: f32 = vxi * vxi + vyi * vyi;
                let allow_vort: bool = any_fast_vort
                    && density[item_index_alt] >= WATER_REST_DENSITY_KGM3 * 0.88
                    && spd2 > vort_min_spd2;
                let (vort_fx, vort_fy): (f32, f32) = if allow_vort {
                    let xi: f32 = pred_x[item_index_alt];
                    let yi: f32 = pred_y[item_index_alt];
                    let wi: f32 = vorticity[item_index_alt];
                    let base: usize = item_index_alt * FLUID_MAX_NEIGHBORS;
                    let cnt: usize = neighbor_counts[item_index_alt] as usize;
                    let mut eta_x: f32 = 0.0;
                    let mut eta_y: f32 = 0.0;
                    for &raw_j in &neighbor_indices[base..(base + cnt)] {
                        let inner_index_primary: usize = raw_j as usize;
                        let dx: f32 = xi - pred_x[inner_index_primary];
                        let dy: f32 = yi - pred_y[inner_index_primary];
                        let r2: f32 = dx * dx + dy * dy;
                        if r2 < h2 && r2 > 1.0e-12 {
                            let row_val: f32 = r2.sqrt();
                            let gf: f32 = a_p * spiky_grad_factor_2d(row_val, height_val, spiky_c);
                            let abs_wj: f32 = vorticity[inner_index_primary].abs();
                            eta_x += abs_wj * gf * dx;
                            eta_y += abs_wj * gf * dy;
                        }
                    }
                    let eta_mag: f32 = (eta_x * eta_x + eta_y * eta_y).sqrt();
                    if eta_mag > 1.0e-4 {
                        let inv_eta: f32 = 1.0 / eta_mag;
                        let nx_v: f32 = eta_x * inv_eta;
                        let ny_v: f32 = eta_y * inv_eta;
                        (
                            ny_v * wi * FLUID_VORTICITY_EPSILON * sub_dt,
                            -nx_v * wi * FLUID_VORTICITY_EPSILON * sub_dt,
                        )
                    } else {
                        (0.0, 0.0)
                    }
                } else {
                    (0.0, 0.0)
                };
                let damp: f32 = if frame_calm && spd2 < 0.0020 {
                    base_damp * settle_damp
                } else {
                    base_damp
                };
                let mut out_vx: f32 = (vxi + dvx_scratch[item_index_alt] + vort_fx) * damp;
                let mut out_vy: f32 = (vyi + dvy_scratch[item_index_alt] + vort_fy) * damp;
                if frame_calm && (out_vx * out_vx + out_vy * out_vy) < 1.0e-6 {
                    out_vx = 0.0;
                    out_vy = 0.0;
                }
                vel_x[item_index_alt] =
                    out_vx.clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                vel_y[item_index_alt] =
                    out_vy.clamp(-FLUID_MAX_PARTICLE_SPEED_MPS, FLUID_MAX_PARTICLE_SPEED_MPS);
                pos_x[item_index_alt] = pred_x[item_index_alt];
                pos_y[item_index_alt] = pred_y[item_index_alt];
            }
        }
        self.set_last_max_speed_mps(max_spd2.sqrt());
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
        let config_spec: GyroLiquidConfig = self.get_config();
        let width_val: f32 = config_spec.get_vessel_width_m();
        let h_vessel: f32 = config_spec.get_vessel_height_m();
        let cx_tank: f32 = width_val * 0.5;
        let cy_tank: f32 = h_vessel * 0.5;
        let corner_r: f32 = width_val.min(h_vessel) * FLUID_CORNER_RADIUS_RATIO;
        let gx: f32 = self.get_gravity_x();
        let gy: f32 = self.get_gravity_y();
        let lin_x: f32 = self.get_linear_accel_x() + self.get_shake_accel_x();
        let lin_y: f32 = self.get_linear_accel_y() + self.get_shake_accel_y();
        let omega_frame: f32 = self.get_angular_vel_cw();
        let omega2: f32 = omega_frame * omega_frame;
        let alpha_frame: f32 = self.get_angular_accel_cw();
        let frame_calm: bool =
            lin_x.hypot(lin_y) < 0.05 && omega_frame.abs() < 0.02 && alpha_frame.abs() < 0.08;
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
                let qx: f32 = (bx + ox).clamp(0.001, width_val - 0.001);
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
            let drag_coeff: f32 = 1.1 + f_sub * (7.5 * config_spec.get_viscosity_scale().sqrt());
            let mut nvx: f32 = vx + (ax_net + rel_x * drag_coeff) * sub_dt;
            let mut nvy: f32 = vy + (ay_net + rel_y * drag_coeff) * sub_dt;
            if frame_calm && nvx.hypot(nvy) < 0.018 && ax_net.hypot(ay_net) < 0.45 {
                let calm_body_damp: f32 = (-sub_dt * 6.0).exp();
                nvx *= calm_body_damp;
                nvy *= calm_body_damp;
            }
            nvx = nvx.clamp(-2.0, 2.0);
            nvy = nvy.clamp(-2.0, 2.0);
            let br: f32 = body.get_radius();
            let (cx, cy, wn_x, wn_y, hit): (f32, f32, f32, f32, bool) = clamp_to_rounded_vessel(
                body.get_x() + nvx * sub_dt,
                body.get_y() + nvy * sub_dt,
                width_val,
                h_vessel,
                br * 1.04,
                corner_r,
            );
            if hit {
                let vn: f32 = nvx * wn_x + nvy * wn_y;
                if vn < 0.0 {
                    nvx -= 1.25 * vn * wn_x;
                    nvy -= 1.25 * vn * wn_y;
                }
            }
            let ang_damp: f32 = (-sub_dt * (1.8 + f_sub * 5.2)).exp();
            let mut next_omega: f32 =
                ((body.get_omega() + torque_acc * sub_dt * 1.5) * ang_damp).clamp(-14.0, 14.0);
            if frame_calm && next_omega.abs() < 0.03 {
                next_omega = 0.0;
            }
            body.set_x(cx);
            body.set_y(cy);
            body.set_vx(nvx);
            body.set_vy(nvy);
            body.set_omega(next_omega);
            body.set_angle(body.get_angle() + next_omega * sub_dt);
            body.set_submerged_fraction(f_sub);
        }
        for item_index in 0..b_cnt {
            for inner_index in (item_index + 1)..b_cnt {
                let dx: f32 = updated[inner_index].get_x() - updated[item_index].get_x();
                let dy: f32 = updated[inner_index].get_y() - updated[item_index].get_y();
                let min_d: f32 =
                    updated[item_index].get_radius() + updated[inner_index].get_radius();
                let d2: f32 = dx * dx + dy * dy;
                if d2 < min_d * min_d && d2 > 1.0e-12 {
                    let dist: f32 = d2.sqrt();
                    let nx: f32 = dx / dist;
                    let ny: f32 = dy / dist;
                    let pen: f32 = (min_d - dist) * 0.5;
                    updated[item_index].set_x(updated[item_index].get_x() - nx * pen);
                    updated[item_index].set_y(updated[item_index].get_y() - ny * pen);
                    updated[inner_index].set_x(updated[inner_index].get_x() + nx * pen);
                    updated[inner_index].set_y(updated[inner_index].get_y() + ny * pen);
                    let rvx: f32 = updated[inner_index].get_vx() - updated[item_index].get_vx();
                    let rvy: f32 = updated[inner_index].get_vy() - updated[item_index].get_vy();
                    let rel_n: f32 = rvx * nx + rvy * ny;
                    if rel_n < 0.0 {
                        let imp: f32 = -0.65 * rel_n;
                        updated[item_index].set_vx(updated[item_index].get_vx() - nx * imp);
                        updated[item_index].set_vy(updated[item_index].get_vy() - ny * imp);
                        updated[inner_index].set_vx(updated[inner_index].get_vx() + nx * imp);
                        updated[inner_index].set_vy(updated[inner_index].get_vy() + ny * imp);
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
        let config_spec: GyroLiquidConfig = self.get_config();
        let width_val: f32 = config_spec.get_vessel_width_m();
        let h_vessel: f32 = config_spec.get_vessel_height_m();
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
        let mut item_index: usize = 0;
        while item_index < active {
            let bub: FluidBubble = self.get_bubbles()[item_index];
            let next_age: f32 = bub.get_age() + dt;
            if next_age >= bub.get_lifetime() {
                active -= 1;
                let last: FluidBubble = self.get_bubbles()[active];
                self.get_mut_bubbles()[item_index] = last;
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
            let nx: f32 = (bub.get_x() + nvx * dt).clamp(d0 * 0.5, width_val - d0 * 0.5);
            let ny: f32 = (bub.get_y() + nvy * dt).clamp(d0 * 0.5, h_vessel - d0 * 0.5);
            let mut updated_bub: FluidBubble = bub;
            updated_bub.set_x(nx);
            updated_bub.set_y(ny);
            updated_bub.set_vx(nvx);
            updated_bub.set_vy(nvy);
            updated_bub.set_age(next_age);
            updated_bub.set_foam_factor(next_foam);
            self.get_mut_bubbles()[item_index] = updated_bub;
            item_index += 1;
        }
        let item_count: usize = self.get_particle_count();
        let mut rng: u64 = self.get_rng_state();
        let mut spawned: usize = 0;
        let max_spawn_per_step: usize = 6;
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
        for idx in (0..item_count).step_by(3) {
            if active >= FLUID_MAX_BUBBLES || spawned >= max_spawn_per_step {
                break;
            }
            let spd2: f32 = vel_x[idx] * vel_x[idx] + vel_y[idx] * vel_y[idx];
            let near_surface: bool = density[idx] < WATER_REST_DENSITY_KGM3 * 0.84;
            let high_vort: bool = vorticity[idx].abs() > 16.0;
            if spd2 > speed_thresh2 && (near_surface || high_vort) {
                let r_roll: f32 = fluid_next_rand_f32(&mut rng);
                if r_roll < 0.24 {
                    let jitter_x: f32 = (fluid_next_rand_f32(&mut rng) - 0.5) * d0 * 0.7;
                    let jitter_y: f32 = (fluid_next_rand_f32(&mut rng) - 0.5) * d0 * 0.7;
                    let rad: f32 = d0 * (0.26 + fluid_next_rand_f32(&mut rng) * 0.36);
                    let life: f32 = 0.55 + fluid_next_rand_f32(&mut rng) * 0.95;
                    let foam_val: f32 = if near_surface { 0.82 } else { 0.12 };
                    bubbles[active] = FluidBubble::spawn(
                        [
                            (pos_x[idx] + jitter_x).clamp(d0 * 0.5, width_val - d0 * 0.5),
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
        let clamped_dt: f32 = dt.clamp(1.0e-5, FLUID_MAX_STEP_DT);
        let base_substeps: u32 = self.get_config().get_substeps().clamp(2, 4);
        let lin_mag: f32 = (self.get_linear_accel_x() + self.get_shake_accel_x())
            .hypot(self.get_linear_accel_y() + self.get_shake_accel_y());
        let gx: f32 = self.get_gravity_x();
        let gy: f32 = self.get_gravity_y();
        let gravity_changed: bool = (gx - self.get_settled_gravity_x()).abs() > 0.02
            || (gy - self.get_settled_gravity_y()).abs() > 0.02;
        let b_cnt: usize = self.get_buoyant_body_count();
        let mut bodies_settled: bool = true;
        for body in self.get_buoyant_bodies().iter().take(b_cnt) {
            let target_sub: f32 =
                (body.get_density_kgm3() / WATER_REST_DENSITY_KGM3).clamp(0.1, 0.95);
            let sub_err: f32 = (body.get_submerged_fraction() - target_sub).abs();
            if body.get_vx().abs() + body.get_vy().abs() >= 0.012
                || body.get_omega().abs() >= 0.03
                || sub_err > 0.28
            {
                bodies_settled = false;
                break;
            }
        }
        let is_settled_rest: bool = self.get_sim_time_secs() > 0.5
            && self.get_kinetic_energy_mj() < 0.02
            && self.get_last_max_speed_mps() < 0.025
            && self.get_bubble_count() == 0
            && lin_mag < 0.05
            && self.get_angular_vel_cw().abs() < 0.02
            && self.get_angular_accel_cw().abs() < 0.08
            && !gravity_changed
            && bodies_settled;
        let shake_decay: f32 = (-clamped_dt * FLUID_SHAKE_DECAY_PER_SEC).exp();
        if is_settled_rest {
            let next_sx: f32 = self.get_shake_accel_x() * shake_decay;
            let next_sy: f32 = self.get_shake_accel_y() * shake_decay;
            self.set_shake_accel_x(if next_sx.abs() < 0.01 { 0.0 } else { next_sx });
            self.set_shake_accel_y(if next_sy.abs() < 0.01 { 0.0 } else { next_sy });
            self.set_sim_time_secs(self.get_sim_time_secs() + clamped_dt);
            return;
        }
        let max_spd: f32 = self.get_last_max_speed_mps();
        let fast_linear_or_speed: bool = lin_mag > 12.0 || max_spd > 1.15;
        let high_energy_motion: bool =
            fast_linear_or_speed || self.get_angular_accel_cw().abs() > 8.0;
        let active_slosh: bool = lin_mag > 1.5
            || max_spd > 0.45
            || self.get_kinetic_energy_mj() > 2.0
            || self.get_angular_vel_cw().abs() > 0.25
            || gravity_changed;
        let substeps: u32 = if high_energy_motion {
            base_substeps
        } else if active_slosh {
            base_substeps.min(2)
        } else {
            1
        };
        let sub_dt: f32 = clamped_dt / (substeps as f32);
        let grid_disp_limit: f32 = self.get_kernel_radius_m() * 0.22;
        for step_idx in 0..substeps {
            let need_rebuild: bool =
                step_idx == 0 || self.get_last_max_speed_mps() * sub_dt > grid_disp_limit;
            self.run_substep(sub_dt, need_rebuild);
        }
        self.set_settled_gravity_x(gx);
        self.set_settled_gravity_y(gy);
        let next_sx: f32 = self.get_shake_accel_x() * shake_decay;
        let next_sy: f32 = self.get_shake_accel_y() * shake_decay;
        self.set_shake_accel_x(if next_sx.abs() < 0.01 { 0.0 } else { next_sx });
        self.set_shake_accel_y(if next_sy.abs() < 0.01 { 0.0 } else { next_sy });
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
        let item_count: usize = self.get_particle_count();
        if item_count == 0 {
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
        for item_index in 0..item_count {
            let v2: f32 =
                vel_x[item_index] * vel_x[item_index] + vel_y[item_index] * vel_y[item_index];
            ke_sum += 0.5 * m_p * v2;
            let proj: f32 = pos_x[item_index] * up_x + pos_y[item_index] * up_y;
            avg_proj += proj;
            if proj < min_proj {
                min_proj = proj;
            }
            if proj > max_proj {
                max_proj = proj;
            }
        }
        let mean_proj: f32 = avg_proj / (item_count as f32);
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
        let config_spec: GyroLiquidConfig = self.get_config();
        let item_count: usize = self.get_particle_count().min(FLUID_MAX_PARTICLES);
        let b_cnt: usize = self.get_buoyant_body_count().min(FLUID_MAX_BUOYANT_BODIES);
        let bub_cnt: usize = self.get_bubble_count().min(FLUID_MAX_BUBBLES);
        dst.set_vessel_width_m(config_spec.get_vessel_width_m());
        dst.set_vessel_height_m(config_spec.get_vessel_height_m());
        dst.set_kernel_radius_m(self.get_kernel_radius_m());
        dst.set_particle_count(item_count);
        dst.set_buoyant_body_count(b_cnt);
        dst.set_bubble_count(bub_cnt);
        dst.set_gravity_x(self.get_gravity_x());
        dst.set_gravity_y(self.get_gravity_y());
        dst.set_gravity_z(self.get_gravity_z());
        dst.set_sim_time_secs(self.get_sim_time_secs());
        let inv_rho0: f32 = 1.0 / WATER_REST_DENSITY_KGM3;
        dst.get_mut_pos_x()[..item_count].copy_from_slice(&self.get_pos_x()[..item_count]);
        dst.get_mut_pos_y()[..item_count].copy_from_slice(&self.get_pos_y()[..item_count]);
        dst.get_mut_vel_x()[..item_count].copy_from_slice(&self.get_vel_x()[..item_count]);
        dst.get_mut_vel_y()[..item_count].copy_from_slice(&self.get_vel_y()[..item_count]);
        let src_dens: &[f32] = self.get_density();
        let dst_ratio: &mut [f32] = dst.get_mut_density_ratio();
        for item_index in 0..item_count {
            dst_ratio[item_index] = src_dens[item_index] * inv_rho0;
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
        let item_count: usize = self.get_particle_count();
        if item_count == 0 {
            let config_spec: GyroLiquidConfig = self.get_config();
            return (
                config_spec.get_vessel_width_m() * 0.5,
                config_spec.get_vessel_height_m() * 0.5,
            );
        }
        let px: &[f32] = self.get_pos_x();
        let py: &[f32] = self.get_pos_y();
        let mut sx: f32 = 0.0;
        let mut sy: f32 = 0.0;
        for item_index in 0..item_count {
            sx += px[item_index];
            sy += py[item_index];
        }
        let inv_n: f32 = 1.0 / (item_count as f32);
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
        let config_spec: GyroLiquidConfig = self.get_config();
        let width_val: f32 = config_spec.get_vessel_width_m();
        let height_val: f32 = config_spec.get_vessel_height_m();
        let item_count: usize = self.get_particle_count();
        let px: &[f32] = self.get_pos_x();
        let py: &[f32] = self.get_pos_y();
        let vx: &[f32] = self.get_vel_x();
        let vy: &[f32] = self.get_vel_y();
        for item_index in 0..item_count {
            if !px[item_index].is_finite()
                || !py[item_index].is_finite()
                || !vx[item_index].is_finite()
                || !vy[item_index].is_finite()
                || px[item_index] < -1.0e-3
                || px[item_index] > width_val + 1.0e-3
                || py[item_index] < -1.0e-3
                || py[item_index] > height_val + 1.0e-3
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
                || body.get_x() > width_val + 1.0e-3
                || body.get_y() < -1.0e-3
                || body.get_y() > height_val + 1.0e-3
            {
                return true;
            }
        }
        false
    }
}
