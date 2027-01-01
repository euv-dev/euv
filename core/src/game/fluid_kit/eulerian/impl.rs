use super::*;

#[cfg(not(target_arch = "wasm32"))]
// SAFETY: `EngineWorkerPool::parallel_for_chunks` assigns strictly disjoint row spans `[y0..y1)` to each worker.
unsafe impl Sync for MacRgbaMutView {}

#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`MacRgbaMutView`].
impl MacRgbaMutView {
    /// Returns the base mutable byte pointer while capturing the `Sync` wrapper by reference.
    ///
    /// # Returns
    ///
    /// - `*mut u8` - Base pointer to destination RGBA8 bytes.
    #[must_use]
    pub(crate) fn ptr(&self) -> *mut u8 {
        let Self { ptr } = *self;
        ptr
    }
}

/// Default Eulerian MAC fluid solver configuration (MacCormack + Conjugate Gradient).
impl Default for MacFluidConfig {
    /// Returns a balanced default `MacFluidConfig` for interactive smoke plumes and liquid canvases.
    ///
    /// # Returns
    ///
    /// - `Self` - Default configuration.
    fn default() -> Self {
        Self {
            cell_size_m: MAC_DEFAULT_CELL_SIZE_M,
            advection: AdvectionScheme::MacCormack,
            pressure_solver: PressureSolverMode::ConjugateGradient,
            pressure_iterations: MAC_DEFAULT_PRESSURE_ITERS,
            thermal_buoyancy: MAC_DEFAULT_THERMAL_BUOYANCY,
            ambient_temperature: 0.0,
            dye_gravity: MAC_DEFAULT_DYE_GRAVITY,
            vorticity_epsilon: MAC_DEFAULT_VORTICITY_EPSILON,
            dye_dissipation: MAC_DEFAULT_DYE_DISSIPATION,
            temperature_dissipation: MAC_DEFAULT_TEMP_DISSIPATION,
            velocity_damping: 0.02,
        }
    }
}

/// Sanitization helpers for `MacFluidConfig`.
impl MacFluidConfig {
    /// Returns a clamped finite copy of this MAC configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Validated configuration.
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            cell_size_m: mac_sanitize_f32(self.get_cell_size_m(), MAC_DEFAULT_CELL_SIZE_M)
                .clamp(0.01, 10.0),
            advection: self.get_advection(),
            pressure_solver: self.get_pressure_solver(),
            pressure_iterations: self.get_pressure_iterations().clamp(4, 256),
            thermal_buoyancy: mac_sanitize_f32(
                self.get_thermal_buoyancy(),
                MAC_DEFAULT_THERMAL_BUOYANCY,
            )
            .clamp(-50.0, 50.0),
            ambient_temperature: mac_sanitize_f32(self.get_ambient_temperature(), 0.0),
            dye_gravity: mac_sanitize_f32(self.get_dye_gravity(), MAC_DEFAULT_DYE_GRAVITY)
                .clamp(-50.0, 50.0),
            vorticity_epsilon: mac_sanitize_f32(
                self.get_vorticity_epsilon(),
                MAC_DEFAULT_VORTICITY_EPSILON,
            )
            .clamp(0.0, 20.0),
            dye_dissipation: mac_sanitize_f32(
                self.get_dye_dissipation(),
                MAC_DEFAULT_DYE_DISSIPATION,
            )
            .clamp(0.0, 10.0),
            temperature_dissipation: mac_sanitize_f32(
                self.get_temperature_dissipation(),
                MAC_DEFAULT_TEMP_DISSIPATION,
            )
            .clamp(0.0, 10.0),
            velocity_damping: mac_sanitize_f32(self.get_velocity_damping(), 0.02).clamp(0.0, 10.0),
        }
    }
}

/// Pre-allocation constructor for `MacScratch2D`.
impl MacScratch2D {
    /// Allocates all 2D MAC advection, curl, and CG buffers once at grid construction.
    ///
    /// # Arguments
    ///
    /// - `usize` - Horizontal cell count `nx`.
    /// - `usize` - Vertical cell count `ny`.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated 2D scratch buffers.
    pub(crate) fn preallocate(nx: usize, ny: usize) -> Self {
        let cells: usize = nx * ny;
        let u_len: usize = (nx + 1) * ny;
        let v_len: usize = nx * (ny + 1);
        let max_len: usize = u_len.max(v_len).max(cells);
        Self {
            u_scratch: vec![0.0; u_len],
            u_aux: vec![0.0; u_len],
            v_scratch: vec![0.0; v_len],
            v_aux: vec![0.0; v_len],
            scalar_scratch: vec![0.0; cells],
            scalar_aux: vec![0.0; cells],
            clamp_lo: vec![0.0; max_len],
            clamp_hi: vec![0.0; max_len],
            curl: vec![0.0; cells],
            cg_r: vec![0.0; cells],
            cg_p: vec![0.0; cells],
            cg_ap: vec![0.0; cells],
        }
    }
}

/// Pre-allocation constructor for `MacScratch3D`.
impl MacScratch3D {
    /// Allocates all 3D MAC advection, vorticity, and CG buffers once at grid construction.
    ///
    /// # Arguments
    ///
    /// - `usize` - Cell count along X.
    /// - `usize` - Cell count along Y.
    /// - `usize` - Cell count along Z.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated 3D scratch buffers.
    pub(crate) fn preallocate(nx: usize, ny: usize, nz: usize) -> Self {
        let cells: usize = nx * ny * nz;
        let u_len: usize = (nx + 1) * ny * nz;
        let v_len: usize = nx * (ny + 1) * nz;
        let w_len: usize = nx * ny * (nz + 1);
        Self {
            u_scratch: vec![0.0; u_len],
            u_aux: vec![0.0; u_len],
            v_scratch: vec![0.0; v_len],
            v_aux: vec![0.0; v_len],
            w_scratch: vec![0.0; w_len],
            w_aux: vec![0.0; w_len],
            scalar_scratch: vec![0.0; cells],
            scalar_aux: vec![0.0; cells],
            vort_x: vec![0.0; cells],
            vort_y: vec![0.0; cells],
            vort_z: vec![0.0; cells],
            vort_mag: vec![0.0; cells],
            cg_r: vec![0.0; cells],
            cg_p: vec![0.0; cells],
            cg_ap: vec![0.0; cells],
        }
    }
}

/// Default `32 × 32` incompressible 2D MAC fluid grid.
impl Default for MacFluidGrid2D {
    /// Creates a `32 × 32` `MacFluidGrid2D` with `MacFluidConfig::default()`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready pre-allocated 2D MAC grid solver.
    fn default() -> Self {
        Self::from_config(32, 32, MacFluidConfig::default())
    }
}

/// Simulation, injection, obstacle masking, projection, and visualization API for `MacFluidGrid2D`.
impl MacFluidGrid2D {
    /// Constructs a pre-allocated `MacFluidGrid2D` with dimensions `(nx, ny)` and physical config `config`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Horizontal cell count `nx`.
    /// - `usize` - Vertical cell count `ny`.
    /// - `MacFluidConfig` - Physical and numerical solver configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated zero-steady-state-allocation 2D MAC solver.
    #[must_use]
    pub fn from_config(nx: usize, ny: usize, config: MacFluidConfig) -> Self {
        let clean: MacFluidConfig = config.sanitized();
        let cx: usize = nx.clamp(MAC_MIN_GRID_DIM, MAC_MAX_GRID_DIM_2D);
        let cy: usize = ny.clamp(MAC_MIN_GRID_DIM, MAC_MAX_GRID_DIM_2D);
        let cells: usize = cx * cy;
        let ambient: f32 = clean.get_ambient_temperature();
        Self {
            nx: cx,
            ny: cy,
            config: clean,
            u: vec![0.0; (cx + 1) * cy],
            v: vec![0.0; cx * (cy + 1)],
            pressure: vec![0.0; cells],
            divergence: vec![0.0; cells],
            dye: vec![0.0; cells],
            temperature: vec![ambient; cells],
            solid: vec![0; cells],
            scratch: MacScratch2D::preallocate(cx, cy),
            sim_time_secs: 0.0,
        }
    }

    /// Clears velocities, dye, pressure, and temperature back to rest while keeping solid obstacles intact.
    pub fn reset(&mut self) {
        let ambient: f32 = self.get_config().get_ambient_temperature();
        self.get_mut_u().fill(0.0);
        self.get_mut_v().fill(0.0);
        self.get_mut_pressure().fill(0.0);
        self.get_mut_divergence().fill(0.0);
        self.get_mut_dye().fill(0.0);
        self.get_mut_temperature().fill(ambient);
        self.set_sim_time_secs(0.0);
    }

    /// Marks or clears a rectangular obstacle region in cell coordinates `[min_x..=max_x] × [min_y..=max_y]`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Minimum column index.
    /// - `usize` - Minimum row index.
    /// - `usize` - Maximum column index (inclusive).
    /// - `usize` - Maximum row index (inclusive).
    /// - `bool` - `true` to mark cells solid, `false` to restore fluid.
    pub fn set_solid_rect(
        &mut self,
        min_x: usize,
        min_y: usize,
        max_x: usize,
        max_y: usize,
        is_solid: bool,
    ) {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let x0: usize = min_x.min(max_x).min(nx - 1);
        let x1: usize = min_x.max(max_x).min(nx - 1);
        let y0: usize = min_y.min(max_y).min(ny - 1);
        let y1: usize = min_y.max(max_y).min(ny - 1);
        let flag: u8 = u8::from(is_solid);
        let mut solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut dye: Vec<f32> = take(self.get_mut_dye());
        for j in y0..=y1 {
            for i in x0..=x1 {
                let idx: usize = j * nx + i;
                solid[idx] = flag;
                if is_solid {
                    dye[idx] = 0.0;
                }
            }
        }
        let dims: MacDims2D = MacDims2D::new(nx, ny, self.get_config().get_cell_size_m());
        mac_enforce_solid_2d(dims, &solid, &mut u, &mut v);
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_dye(dye);
    }

    /// Marks or clears a circular obstacle disk in cell-center coordinates.
    ///
    /// # Arguments
    ///
    /// - `f32` - Disk center X in grid cells.
    /// - `f32` - Disk center Y in grid cells.
    /// - `f32` - Disk radius in grid cells.
    /// - `bool` - `true` to mark cells solid, `false` to restore fluid.
    pub fn set_solid_circle(&mut self, cx: f32, cy: f32, radius_cells: f32, is_solid: bool) {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let r_sq: f32 = radius_cells.max(0.0) * radius_cells.max(0.0);
        let flag: u8 = u8::from(is_solid);
        let mut solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut dye: Vec<f32> = take(self.get_mut_dye());
        for j in 0..ny {
            let dy: f32 = (j as f32 + 0.5) - cy;
            for i in 0..nx {
                let dx: f32 = (i as f32 + 0.5) - cx;
                if dx * dx + dy * dy <= r_sq {
                    let idx: usize = j * nx + i;
                    solid[idx] = flag;
                    if is_solid {
                        dye[idx] = 0.0;
                    }
                }
            }
        }
        let dims: MacDims2D = MacDims2D::new(nx, ny, self.get_config().get_cell_size_m());
        mac_enforce_solid_2d(dims, &solid, &mut u, &mut v);
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_dye(dye);
    }

    /// Injects velocity, dye concentration, and heat into fluid cells within a circular nozzle footprint.
    ///
    /// # Arguments
    ///
    /// - `Vec2` - Nozzle center `(cx, cy)` in grid-cell coordinates.
    /// - `f32` - Nozzle radius in grid cells.
    /// - `Vec2` - Velocity impulse `(dvx, dvy)` added in meters per second.
    /// - `f32` - Dye concentration increment.
    /// - `f32` - Temperature increment above ambient.
    pub fn inject_source(
        &mut self,
        center_cell: Vec2,
        radius_cells: f32,
        velocity_delta: Vec2,
        dye_amount: f32,
        heat_amount: f32,
    ) {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let safe_r: f32 = mac_sanitize_f32(radius_cells, 2.0).max(0.75);
        let cx: f32 = mac_sanitize_f32(center_cell.get_x(), nx as f32 * 0.5);
        let cy: f32 = mac_sanitize_f32(center_cell.get_y(), ny as f32 * 0.5);
        let dvx: f32 = mac_sanitize_f32(velocity_delta.get_x(), 0.0);
        let dvy: f32 = mac_sanitize_f32(velocity_delta.get_y(), 0.0);
        let safe_dye: f32 = mac_sanitize_f32(dye_amount, 0.0);
        let safe_heat: f32 = mac_sanitize_f32(heat_amount, 0.0);
        let solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut dye: Vec<f32> = take(self.get_mut_dye());
        let mut temp: Vec<f32> = take(self.get_mut_temperature());
        let u_stride: usize = nx + 1;
        for j in 0..ny {
            let py: f32 = j as f32 + 0.5;
            let dy: f32 = py - cy;
            for i in 0..nx {
                let idx: usize = j * nx + i;
                if solid[idx] != 0 {
                    continue;
                }
                let px: f32 = i as f32 + 0.5;
                let dist: f32 = ((px - cx) * (px - cx) + dy * dy).sqrt();
                if dist <= safe_r {
                    let w: f32 = 1.0 - dist / safe_r;
                    dye[idx] = (dye[idx] + safe_dye * w).clamp(0.0, 10.0);
                    temp[idx] = (temp[idx] + safe_heat * w).clamp(-50.0, 100.0);
                    u[j * u_stride + i] += dvx * w * 0.5;
                    u[j * u_stride + i + 1] += dvx * w * 0.5;
                    v[idx] += dvy * w * 0.5;
                    v[idx + nx] += dvy * w * 0.5;
                }
            }
        }
        let dims: MacDims2D = MacDims2D::new(nx, ny, self.get_config().get_cell_size_m());
        mac_enforce_solid_2d(dims, &solid, &mut u, &mut v);
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_dye(dye);
        self.set_temperature(temp);
    }

    /// Runs standalone incompressible pressure projection (`div(u) -> 0`) without advancing advection.
    pub fn project_incompressible(&mut self) {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let cfg: MacFluidConfig = self.get_config();
        let dims: MacDims2D = MacDims2D::new(nx, ny, cfg.get_cell_size_m());
        let solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut pressure: Vec<f32> = take(self.get_mut_pressure());
        let mut divergence: Vec<f32> = take(self.get_mut_divergence());
        let mut scratch: MacScratch2D = take(self.get_mut_scratch());
        mac_project_2d(
            dims,
            cfg,
            &solid,
            (&mut u, &mut v),
            (&mut pressure, &mut divergence),
            &mut scratch,
        );
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_pressure(pressure);
        self.set_divergence(divergence);
        self.set_scratch(scratch);
    }

    /// Advances the 2D Eulerian MAC fluid grid (advection, buoyancy, vorticity confinement, solid walls, and incompressible projection) with zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame step duration in seconds.
    pub fn step(&mut self, dt_secs: f32) {
        let dt: f32 = mac_sanitize_f32(dt_secs, 0.0).clamp(0.0, MAC_MAX_DT_SECS);
        if dt <= 1e-6 {
            return;
        }
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let cfg: MacFluidConfig = self.get_config();
        let dx: f32 = cfg.get_cell_size_m();
        let dims: MacDims2D = MacDims2D::new(nx, ny, dx);
        let solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut pressure: Vec<f32> = take(self.get_mut_pressure());
        let mut divergence: Vec<f32> = take(self.get_mut_divergence());
        let mut dye: Vec<f32> = take(self.get_mut_dye());
        let mut temp: Vec<f32> = take(self.get_mut_temperature());
        let mut scratch: MacScratch2D = take(self.get_mut_scratch());
        let mut u_scratch: Vec<f32> = take(scratch.get_mut_u_scratch());
        let mut u_aux: Vec<f32> = take(scratch.get_mut_u_aux());
        let mut v_scratch: Vec<f32> = take(scratch.get_mut_v_scratch());
        let mut v_aux: Vec<f32> = take(scratch.get_mut_v_aux());
        let mut s_scratch: Vec<f32> = take(scratch.get_mut_scalar_scratch());
        let mut s_aux: Vec<f32> = take(scratch.get_mut_scalar_aux());
        let mut clamp_lo: Vec<f32> = take(scratch.get_mut_clamp_lo());
        let mut clamp_hi: Vec<f32> = take(scratch.get_mut_clamp_hi());
        let mut curl: Vec<f32> = take(scratch.get_mut_curl());
        mac_advect_field_2d(
            dims,
            cfg.get_advection(),
            dt,
            (nx + 1, ny, 0.0, 0.5),
            (&u, &v),
            &u,
            (&mut u_scratch, &mut u_aux, &mut clamp_lo, &mut clamp_hi),
        );
        mac_advect_field_2d(
            dims,
            cfg.get_advection(),
            dt,
            (nx, ny + 1, 0.5, 0.0),
            (&u, &v),
            &v,
            (&mut v_scratch, &mut v_aux, &mut clamp_lo, &mut clamp_hi),
        );
        mac_advect_field_2d(
            dims,
            cfg.get_advection(),
            dt,
            (nx, ny, 0.5, 0.5),
            (&u, &v),
            &dye,
            (&mut s_scratch, &mut s_aux, &mut clamp_lo, &mut clamp_hi),
        );
        swap(&mut dye, &mut s_scratch);
        mac_advect_field_2d(
            dims,
            cfg.get_advection(),
            dt,
            (nx, ny, 0.5, 0.5),
            (&u, &v),
            &temp,
            (&mut s_scratch, &mut s_aux, &mut clamp_lo, &mut clamp_hi),
        );
        swap(&mut temp, &mut s_scratch);
        swap(&mut u, &mut u_scratch);
        swap(&mut v, &mut v_scratch);
        let vel_retain: f32 = (-cfg.get_velocity_damping() * dt).exp().clamp(0.0, 1.0);
        let dye_retain: f32 = (-cfg.get_dye_dissipation() * dt).exp().clamp(0.0, 1.0);
        let temp_retain: f32 = (-cfg.get_temperature_dissipation() * dt)
            .exp()
            .clamp(0.0, 1.0);
        let ambient: f32 = cfg.get_ambient_temperature();
        for val in u.iter_mut() {
            *val *= vel_retain;
        }
        for val in v.iter_mut() {
            *val *= vel_retain;
        }
        for idx in 0..(nx * ny) {
            if solid[idx] != 0 {
                dye[idx] = 0.0;
                temp[idx] = ambient;
            } else {
                dye[idx] = (dye[idx] * dye_retain).max(0.0);
                temp[idx] = ambient + (temp[idx] - ambient) * temp_retain;
            }
        }
        let buoy: f32 = cfg.get_thermal_buoyancy();
        let dye_g: f32 = cfg.get_dye_gravity();
        for j in 1..ny {
            let row_c: usize = j * nx;
            let row_prev: usize = (j - 1) * nx;
            for i in 0..nx {
                if solid[row_prev + i] == 0 && solid[row_c + i] == 0 {
                    let avg_t: f32 = 0.5 * (temp[row_prev + i] + temp[row_c + i]);
                    let avg_d: f32 = 0.5 * (dye[row_prev + i] + dye[row_c + i]);
                    let f_y: f32 = buoy * (avg_t - ambient) - dye_g * avg_d;
                    v[row_c + i] += f_y * dt;
                }
            }
        }
        let vort_eps: f32 = cfg.get_vorticity_epsilon();
        if vort_eps > 0.0 {
            let u_stride: usize = nx + 1;
            let inv_2dx: f32 = 0.5 / dx;
            curl.fill(0.0);
            for j in 1..(ny - 1) {
                for i in 1..(nx - 1) {
                    let idx: usize = j * nx + i;
                    if solid[idx] != 0 {
                        continue;
                    }
                    let v_r: f32 = 0.5 * (v[j * nx + i + 1] + v[(j + 1) * nx + i + 1]);
                    let v_l: f32 = 0.5 * (v[j * nx + i - 1] + v[(j + 1) * nx + i - 1]);
                    let u_t: f32 =
                        0.5 * (u[(j + 1) * u_stride + i] + u[(j + 1) * u_stride + i + 1]);
                    let u_b: f32 =
                        0.5 * (u[(j - 1) * u_stride + i] + u[(j - 1) * u_stride + i + 1]);
                    curl[idx] = (v_r - v_l - (u_t - u_b)) * inv_2dx;
                }
            }
            for j in 1..(ny - 1) {
                for i in 1..(nx - 1) {
                    let idx: usize = j * nx + i;
                    if solid[idx] != 0 {
                        continue;
                    }
                    let dw_dx: f32 = (curl[idx + 1].abs() - curl[idx - 1].abs()) * inv_2dx;
                    let dw_dy: f32 = (curl[idx + nx].abs() - curl[idx - nx].abs()) * inv_2dx;
                    let len: f32 = (dw_dx * dw_dx + dw_dy * dw_dy).sqrt();
                    if len > 1e-5 {
                        let nx_v: f32 = dw_dx / len;
                        let ny_v: f32 = dw_dy / len;
                        let omega: f32 = curl[idx];
                        let fx: f32 = vort_eps * dx * (ny_v * omega) * dt;
                        let fy: f32 = vort_eps * dx * (-nx_v * omega) * dt;
                        u[j * u_stride + i] += 0.5 * fx;
                        u[j * u_stride + i + 1] += 0.5 * fx;
                        v[idx] += 0.5 * fy;
                        v[idx + nx] += 0.5 * fy;
                    }
                }
            }
        }
        scratch.set_u_scratch(u_scratch);
        scratch.set_u_aux(u_aux);
        scratch.set_v_scratch(v_scratch);
        scratch.set_v_aux(v_aux);
        scratch.set_scalar_scratch(s_scratch);
        scratch.set_scalar_aux(s_aux);
        scratch.set_clamp_lo(clamp_lo);
        scratch.set_clamp_hi(clamp_hi);
        scratch.set_curl(curl);
        mac_project_2d(
            dims,
            cfg,
            &solid,
            (&mut u, &mut v),
            (&mut pressure, &mut divergence),
            &mut scratch,
        );
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_pressure(pressure);
        self.set_divergence(divergence);
        self.set_dye(dye);
        self.set_temperature(temp);
        self.set_scratch(scratch);
        let next_t: f32 = self.get_sim_time_secs() + dt;
        self.set_sim_time_secs(next_t);
    }

    /// Computes the maximum absolute discrete velocity divergence `max |div(u)|` across all fluid cells.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum `|div(u)|` in `s^-1`.
    #[must_use]
    pub fn max_divergence(&self) -> f32 {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let inv_dx: f32 = 1.0 / self.get_config().get_cell_size_m();
        let u: &[f32] = self.get_u();
        let v: &[f32] = self.get_v();
        let solid: &[u8] = self.get_solid();
        let u_stride: usize = nx + 1;
        let mut max_div: f32 = 0.0;
        for j in 0..ny {
            let row_c: usize = j * nx;
            let row_u: usize = j * u_stride;
            for i in 0..nx {
                if solid[row_c + i] != 0 {
                    continue;
                }
                let div: f32 = ((u[row_u + i + 1] - u[row_u + i])
                    + (v[(j + 1) * nx + i] - v[row_c + i]))
                    .abs()
                    * inv_dx;
                if div > max_div {
                    max_div = div;
                }
            }
        }
        max_div
    }

    /// Samples the bilinearly interpolated velocity `(u, v)` at continuous cell coordinates `(gx, gy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Continuous X cell coordinate in `[0, nx]`.
    /// - `f32` - Continuous Y cell coordinate in `[0, ny]`.
    ///
    /// # Returns
    ///
    /// - `Vec2` - Velocity vector in meters per second.
    #[must_use]
    pub fn sample_velocity(&self, gx: f32, gy: f32) -> Vec2 {
        let dims: MacDims2D = MacDims2D::new(
            self.get_nx(),
            self.get_ny(),
            self.get_config().get_cell_size_m(),
        );
        mac_sample_vel_2d(dims, self.get_u(), self.get_v(), gx, gy)
    }

    /// Samples the bilinearly interpolated dye concentration at continuous cell coordinates `(gx, gy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Continuous X cell coordinate.
    /// - `f32` - Continuous Y cell coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative dye density.
    #[must_use]
    pub fn sample_dye(&self, gx: f32, gy: f32) -> f32 {
        let (val, _, _): (f32, f32, f32) = mac_sample_2d_with_bounds(
            self.get_dye(),
            self.get_nx(),
            self.get_ny(),
            gx - 0.5,
            gy - 0.5,
        );
        val.max(0.0)
    }

    /// Renders the 2D dye, heat, and solid obstacle field into an RGBA8 pixel buffer (`nx * ny * 4` bytes).
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Destination RGBA8 buffer of length `>= nx * ny * 4`.
    pub fn render_dye_rgba8(&self, out_rgba: &mut [u8]) {
        let total: usize = self.get_nx() * self.get_ny();
        if out_rgba.len() < total * 4 {
            return;
        }
        let dye: &[f32] = self.get_dye();
        let temp: &[f32] = self.get_temperature();
        let solid: &[u8] = self.get_solid();
        let ambient: f32 = self.get_config().get_ambient_temperature();
        for idx in 0..total {
            let base: usize = idx * 4;
            if solid[idx] != 0 {
                out_rgba[base] = 52;
                out_rgba[base + 1] = 60;
                out_rgba[base + 2] = 74;
                out_rgba[base + 3] = 255;
            } else {
                let d: f32 = dye[idx].clamp(0.0, 1.0);
                let h: f32 = ((temp[idx] - ambient) * 0.25).clamp(0.0, 1.0);
                let r: f32 = (0.06 + d * 0.24 + h * 0.72).clamp(0.0, 1.0);
                let g: f32 = (0.10 + d * 0.62 + h * 0.28).clamp(0.0, 1.0);
                let b: f32 = (0.16 + d * 0.78 - h * 0.12).clamp(0.0, 1.0);
                out_rgba[base] = (r * 255.0).round() as u8;
                out_rgba[base + 1] = (g * 255.0).round() as u8;
                out_rgba[base + 2] = (b * 255.0).round() as u8;
                out_rgba[base + 3] = 255;
            }
        }
    }

    /// Renders the 2D dye, heat, vorticity curl, and smooth obstacle field into a crisp high-resolution RGBA8 framebuffer using bicubic Catmull-Rom interpolation.
    ///
    /// # Arguments
    ///
    /// - `u32` - Destination image width in pixels (`>= 1`).
    /// - `u32` - Destination image height in pixels (`>= 1`).
    /// - `&mut [u8]` - Destination RGBA8 buffer of length `>= width * height * 4`.
    pub fn render_dye_rgba8_scaled(&self, width: u32, height: u32, out_rgba: &mut [u8]) {
        let out_w: usize = width.max(1) as usize;
        let out_h: usize = height.max(1) as usize;
        let total: usize = out_w.saturating_mul(out_h);
        if total == 0 || out_rgba.len() < total.saturating_mul(4) {
            return;
        }
        let (curl_grid, speed_grid): (Vec<f32>, Vec<f32>) = mac_precompute_curl_speed_2d(self);
        let curl_slice: &[f32] = curl_grid.as_slice();
        let speed_slice: &[f32] = speed_grid.as_slice();
        #[cfg(not(target_arch = "wasm32"))]
        if out_h >= 32 && total >= 4096 {
            let view: MacRgbaMutView = MacRgbaMutView {
                ptr: out_rgba.as_mut_ptr(),
            };
            global_engine_worker_pool().parallel_for_chunks(
                out_h,
                8,
                |y0: usize, y1: usize, _: usize| {
                    let byte_offset: usize = y0 * out_w * 4;
                    let byte_len: usize = (y1 - y0) * out_w * 4;
                    // SAFETY: Each worker receives strictly disjoint output rows `[y0..y1)`.
                    let row_rgba: &mut [u8] =
                        unsafe { from_raw_parts_mut(view.ptr().add(byte_offset), byte_len) };
                    mac_shade_scaled_row_band(
                        self,
                        (curl_slice, speed_slice),
                        (out_w, out_h),
                        (y0, y1),
                        row_rgba,
                    );
                },
            );
            return;
        }
        mac_shade_scaled_row_band(
            self,
            (curl_slice, speed_slice),
            (out_w, out_h),
            (0, out_h),
            &mut out_rgba[..total * 4],
        );
    }
}

/// Default `16 × 16 × 16` incompressible 3D MAC fluid grid.
impl Default for MacFluidGrid3D {
    /// Creates a `16 × 16 × 16` `MacFluidGrid3D` with `MacFluidConfig::default()`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready pre-allocated 3D MAC grid solver.
    fn default() -> Self {
        Self::from_config(16, 16, 16, MacFluidConfig::default())
    }
}

/// Simulation, injection, obstacle masking, projection, and query API for `MacFluidGrid3D`.
impl MacFluidGrid3D {
    /// Constructs a pre-allocated `MacFluidGrid3D` with dimensions `(nx, ny, nz)` and physical config `config`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Cell count along X.
    /// - `usize` - Cell count along Y.
    /// - `usize` - Cell count along Z.
    /// - `MacFluidConfig` - Physical and numerical solver configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated zero-steady-state-allocation 3D MAC solver.
    #[must_use]
    pub fn from_config(nx: usize, ny: usize, nz: usize, config: MacFluidConfig) -> Self {
        let clean: MacFluidConfig = config.sanitized();
        let cx: usize = nx.clamp(MAC_MIN_GRID_DIM, MAC_MAX_GRID_DIM_3D);
        let cy: usize = ny.clamp(MAC_MIN_GRID_DIM, MAC_MAX_GRID_DIM_3D);
        let cz: usize = nz.clamp(MAC_MIN_GRID_DIM, MAC_MAX_GRID_DIM_3D);
        let cells: usize = cx * cy * cz;
        let ambient: f32 = clean.get_ambient_temperature();
        Self {
            nx: cx,
            ny: cy,
            nz: cz,
            config: clean,
            u: vec![0.0; (cx + 1) * cy * cz],
            v: vec![0.0; cx * (cy + 1) * cz],
            w: vec![0.0; cx * cy * (cz + 1)],
            pressure: vec![0.0; cells],
            divergence: vec![0.0; cells],
            dye: vec![0.0; cells],
            temperature: vec![ambient; cells],
            solid: vec![0; cells],
            scratch: MacScratch3D::preallocate(cx, cy, cz),
            sim_time_secs: 0.0,
        }
    }

    /// Marks or clears an axis-aligned 3D solid obstacle box in cell coordinates `[min..=max]`.
    ///
    /// # Arguments
    ///
    /// - `[usize; 3]` - Inclusive minimum cell coordinates `[x0, y0, z0]`.
    /// - `[usize; 3]` - Inclusive maximum cell coordinates `[x1, y1, z1]`.
    /// - `bool` - `true` to mark cells solid, `false` to restore fluid.
    pub fn set_solid_box(&mut self, min_cell: [usize; 3], max_cell: [usize; 3], is_solid: bool) {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let nz: usize = self.get_nz();
        let x0: usize = min_cell[0].min(max_cell[0]).min(nx - 1);
        let x1: usize = min_cell[0].max(max_cell[0]).min(nx - 1);
        let y0: usize = min_cell[1].min(max_cell[1]).min(ny - 1);
        let y1: usize = min_cell[1].max(max_cell[1]).min(ny - 1);
        let z0: usize = min_cell[2].min(max_cell[2]).min(nz - 1);
        let z1: usize = min_cell[2].max(max_cell[2]).min(nz - 1);
        let flag: u8 = u8::from(is_solid);
        let plane: usize = nx * ny;
        let mut solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut w: Vec<f32> = take(self.get_mut_w());
        let mut dye: Vec<f32> = take(self.get_mut_dye());
        for k in z0..=z1 {
            for j in y0..=y1 {
                for i in x0..=x1 {
                    let idx: usize = k * plane + j * nx + i;
                    solid[idx] = flag;
                    if is_solid {
                        dye[idx] = 0.0;
                    }
                }
            }
        }
        let dims: MacDims3D = MacDims3D::new(nx, ny, nz, self.get_config().get_cell_size_m());
        mac_enforce_solid_3d(dims, &solid, (&mut u, &mut v, &mut w));
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_w(w);
        self.set_dye(dye);
    }

    /// Injects 3D velocity, smoke/dye concentration, and heat within a spherical nozzle footprint.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Nozzle center in grid-cell coordinates.
    /// - `f32` - Nozzle radius in grid cells.
    /// - `Vec3` - Velocity impulse `(dvx, dvy, dvz)` in meters per second.
    /// - `f32` - Dye concentration increment.
    /// - `f32` - Temperature increment above ambient.
    pub fn inject_source(
        &mut self,
        center_cell: Vec3,
        radius_cells: f32,
        velocity_delta: Vec3,
        dye_amount: f32,
        heat_amount: f32,
    ) {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let nz: usize = self.get_nz();
        let safe_r: f32 = mac_sanitize_f32(radius_cells, 2.0).max(0.75);
        let cx: f32 = mac_sanitize_f32(center_cell.get_x(), nx as f32 * 0.5);
        let cy: f32 = mac_sanitize_f32(center_cell.get_y(), ny as f32 * 0.5);
        let cz: f32 = mac_sanitize_f32(center_cell.get_z(), nz as f32 * 0.5);
        let dvx: f32 = mac_sanitize_f32(velocity_delta.get_x(), 0.0);
        let dvy: f32 = mac_sanitize_f32(velocity_delta.get_y(), 0.0);
        let dvz: f32 = mac_sanitize_f32(velocity_delta.get_z(), 0.0);
        let safe_dye: f32 = mac_sanitize_f32(dye_amount, 0.0);
        let safe_heat: f32 = mac_sanitize_f32(heat_amount, 0.0);
        let plane: usize = nx * ny;
        let u_sx: usize = nx + 1;
        let u_plane: usize = u_sx * ny;
        let v_plane: usize = nx * (ny + 1);
        let solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut w: Vec<f32> = take(self.get_mut_w());
        let mut dye: Vec<f32> = take(self.get_mut_dye());
        let mut temp: Vec<f32> = take(self.get_mut_temperature());
        for k in 0..nz {
            let dz: f32 = (k as f32 + 0.5) - cz;
            for j in 0..ny {
                let dy: f32 = (j as f32 + 0.5) - cy;
                for i in 0..nx {
                    let idx: usize = k * plane + j * nx + i;
                    if solid[idx] != 0 {
                        continue;
                    }
                    let dx_c: f32 = (i as f32 + 0.5) - cx;
                    let dist: f32 = (dx_c * dx_c + dy * dy + dz * dz).sqrt();
                    if dist <= safe_r {
                        let weight: f32 = 1.0 - dist / safe_r;
                        dye[idx] = (dye[idx] + safe_dye * weight).clamp(0.0, 10.0);
                        temp[idx] = (temp[idx] + safe_heat * weight).clamp(-50.0, 100.0);
                        let u_i: usize = k * u_plane + j * u_sx + i;
                        u[u_i] += dvx * weight * 0.5;
                        u[u_i + 1] += dvx * weight * 0.5;
                        let v_i: usize = k * v_plane + j * nx + i;
                        v[v_i] += dvy * weight * 0.5;
                        v[v_i + nx] += dvy * weight * 0.5;
                        w[idx] += dvz * weight * 0.5;
                        w[idx + plane] += dvz * weight * 0.5;
                    }
                }
            }
        }
        let dims: MacDims3D = MacDims3D::new(nx, ny, nz, self.get_config().get_cell_size_m());
        mac_enforce_solid_3d(dims, &solid, (&mut u, &mut v, &mut w));
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_w(w);
        self.set_dye(dye);
        self.set_temperature(temp);
    }

    /// Runs standalone 3D incompressible pressure projection (`div(u) -> 0`) without advancing advection.
    pub fn project_incompressible(&mut self) {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let nz: usize = self.get_nz();
        let cfg: MacFluidConfig = self.get_config();
        let dims: MacDims3D = MacDims3D::new(nx, ny, nz, cfg.get_cell_size_m());
        let solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut w: Vec<f32> = take(self.get_mut_w());
        let mut pressure: Vec<f32> = take(self.get_mut_pressure());
        let mut divergence: Vec<f32> = take(self.get_mut_divergence());
        let mut scratch: MacScratch3D = take(self.get_mut_scratch());
        mac_project_3d(
            dims,
            cfg,
            &solid,
            (&mut u, &mut v, &mut w),
            (&mut pressure, &mut divergence),
            &mut scratch,
        );
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_w(w);
        self.set_pressure(pressure);
        self.set_divergence(divergence);
        self.set_scratch(scratch);
    }

    /// Advances the 3D Eulerian MAC fluid grid (advection, thermal/dye buoyancy, 3D vorticity confinement, solid masking, and incompressible projection) with zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame step duration in seconds.
    pub fn step(&mut self, dt_secs: f32) {
        let dt: f32 = mac_sanitize_f32(dt_secs, 0.0).clamp(0.0, MAC_MAX_DT_SECS);
        if dt <= 1e-6 {
            return;
        }
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let nz: usize = self.get_nz();
        let cfg: MacFluidConfig = self.get_config();
        let dx: f32 = cfg.get_cell_size_m();
        let dims: MacDims3D = MacDims3D::new(nx, ny, nz, dx);
        let plane: usize = nx * ny;
        let total: usize = plane * nz;
        let solid: Vec<u8> = take(self.get_mut_solid());
        let mut u: Vec<f32> = take(self.get_mut_u());
        let mut v: Vec<f32> = take(self.get_mut_v());
        let mut w: Vec<f32> = take(self.get_mut_w());
        let mut pressure: Vec<f32> = take(self.get_mut_pressure());
        let mut divergence: Vec<f32> = take(self.get_mut_divergence());
        let mut dye: Vec<f32> = take(self.get_mut_dye());
        let mut temp: Vec<f32> = take(self.get_mut_temperature());
        let mut scratch: MacScratch3D = take(self.get_mut_scratch());
        let mut u_s: Vec<f32> = take(scratch.get_mut_u_scratch());
        let mut u_a: Vec<f32> = take(scratch.get_mut_u_aux());
        let mut v_s: Vec<f32> = take(scratch.get_mut_v_scratch());
        let mut v_a: Vec<f32> = take(scratch.get_mut_v_aux());
        let mut w_s: Vec<f32> = take(scratch.get_mut_w_scratch());
        let mut w_a: Vec<f32> = take(scratch.get_mut_w_aux());
        let mut s_s: Vec<f32> = take(scratch.get_mut_scalar_scratch());
        let mut s_a: Vec<f32> = take(scratch.get_mut_scalar_aux());
        let mut vx: Vec<f32> = take(scratch.get_mut_vort_x());
        let mut vy: Vec<f32> = take(scratch.get_mut_vort_y());
        let mut vz: Vec<f32> = take(scratch.get_mut_vort_z());
        let mut vmag: Vec<f32> = take(scratch.get_mut_vort_mag());
        mac_advect_field_3d(
            dims,
            cfg.get_advection(),
            dt,
            ((nx + 1, ny, nz), Vec3::new(0.0, 0.5, 0.5)),
            (&u, &v, &w),
            &u,
            (&mut u_s, &mut u_a),
        );
        mac_advect_field_3d(
            dims,
            cfg.get_advection(),
            dt,
            ((nx, ny + 1, nz), Vec3::new(0.5, 0.0, 0.5)),
            (&u, &v, &w),
            &v,
            (&mut v_s, &mut v_a),
        );
        mac_advect_field_3d(
            dims,
            cfg.get_advection(),
            dt,
            ((nx, ny, nz + 1), Vec3::new(0.5, 0.5, 0.0)),
            (&u, &v, &w),
            &w,
            (&mut w_s, &mut w_a),
        );
        mac_advect_field_3d(
            dims,
            cfg.get_advection(),
            dt,
            ((nx, ny, nz), Vec3::new(0.5, 0.5, 0.5)),
            (&u, &v, &w),
            &dye,
            (&mut s_s, &mut s_a),
        );
        swap(&mut dye, &mut s_s);
        mac_advect_field_3d(
            dims,
            cfg.get_advection(),
            dt,
            ((nx, ny, nz), Vec3::new(0.5, 0.5, 0.5)),
            (&u, &v, &w),
            &temp,
            (&mut s_s, &mut s_a),
        );
        swap(&mut temp, &mut s_s);
        swap(&mut u, &mut u_s);
        swap(&mut v, &mut v_s);
        swap(&mut w, &mut w_s);
        let vel_retain: f32 = (-cfg.get_velocity_damping() * dt).exp().clamp(0.0, 1.0);
        let dye_retain: f32 = (-cfg.get_dye_dissipation() * dt).exp().clamp(0.0, 1.0);
        let temp_retain: f32 = (-cfg.get_temperature_dissipation() * dt)
            .exp()
            .clamp(0.0, 1.0);
        let ambient: f32 = cfg.get_ambient_temperature();
        for val in u.iter_mut() {
            *val *= vel_retain;
        }
        for val in v.iter_mut() {
            *val *= vel_retain;
        }
        for val in w.iter_mut() {
            *val *= vel_retain;
        }
        for idx in 0..total {
            if solid[idx] != 0 {
                dye[idx] = 0.0;
                temp[idx] = ambient;
            } else {
                dye[idx] = (dye[idx] * dye_retain).max(0.0);
                temp[idx] = ambient + (temp[idx] - ambient) * temp_retain;
            }
        }
        let buoy: f32 = cfg.get_thermal_buoyancy();
        let dye_g: f32 = cfg.get_dye_gravity();
        let v_plane: usize = nx * (ny + 1);
        for k in 0..nz {
            let c_z: usize = k * plane;
            let v_z: usize = k * v_plane;
            for j in 1..ny {
                let c_row: usize = c_z + j * nx;
                let c_prev: usize = c_z + (j - 1) * nx;
                let v_row: usize = v_z + j * nx;
                for i in 0..nx {
                    if solid[c_prev + i] == 0 && solid[c_row + i] == 0 {
                        let avg_t: f32 = 0.5 * (temp[c_prev + i] + temp[c_row + i]);
                        let avg_d: f32 = 0.5 * (dye[c_prev + i] + dye[c_row + i]);
                        v[v_row + i] += (buoy * (avg_t - ambient) - dye_g * avg_d) * dt;
                    }
                }
            }
        }
        let vort_eps: f32 = cfg.get_vorticity_epsilon();
        if vort_eps > 0.0 && nx >= 3 && ny >= 3 && nz >= 3 {
            let u_sx: usize = nx + 1;
            let u_plane: usize = u_sx * ny;
            let inv_2dx: f32 = 0.5 / dx;
            vx.fill(0.0);
            vy.fill(0.0);
            vz.fill(0.0);
            vmag.fill(0.0);
            for k in 1..(nz - 1) {
                for j in 1..(ny - 1) {
                    for i in 1..(nx - 1) {
                        let idx: usize = k * plane + j * nx + i;
                        if solid[idx] != 0 {
                            continue;
                        }
                        let vel_xp: Vec3 = mac_sample_vel_3d(
                            dims,
                            (&u, &v, &w),
                            Vec3::new(i as f32 + 1.5, j as f32 + 0.5, k as f32 + 0.5),
                        );
                        let vel_xm: Vec3 = mac_sample_vel_3d(
                            dims,
                            (&u, &v, &w),
                            Vec3::new(i as f32 - 0.5, j as f32 + 0.5, k as f32 + 0.5),
                        );
                        let vel_yp: Vec3 = mac_sample_vel_3d(
                            dims,
                            (&u, &v, &w),
                            Vec3::new(i as f32 + 0.5, j as f32 + 1.5, k as f32 + 0.5),
                        );
                        let vel_ym: Vec3 = mac_sample_vel_3d(
                            dims,
                            (&u, &v, &w),
                            Vec3::new(i as f32 + 0.5, j as f32 - 0.5, k as f32 + 0.5),
                        );
                        let vel_zp: Vec3 = mac_sample_vel_3d(
                            dims,
                            (&u, &v, &w),
                            Vec3::new(i as f32 + 0.5, j as f32 + 0.5, k as f32 + 1.5),
                        );
                        let vel_zm: Vec3 = mac_sample_vel_3d(
                            dims,
                            (&u, &v, &w),
                            Vec3::new(i as f32 + 0.5, j as f32 + 0.5, k as f32 - 0.5),
                        );
                        let ox: f32 = ((vel_yp.get_z() - vel_ym.get_z())
                            - (vel_zp.get_y() - vel_zm.get_y()))
                            * inv_2dx;
                        let oy: f32 = ((vel_zp.get_x() - vel_zm.get_x())
                            - (vel_xp.get_z() - vel_xm.get_z()))
                            * inv_2dx;
                        let oz: f32 = ((vel_xp.get_y() - vel_xm.get_y())
                            - (vel_yp.get_x() - vel_ym.get_x()))
                            * inv_2dx;
                        vx[idx] = ox;
                        vy[idx] = oy;
                        vz[idx] = oz;
                        vmag[idx] = (ox * ox + oy * oy + oz * oz).sqrt();
                    }
                }
            }
            for k in 1..(nz - 1) {
                for j in 1..(ny - 1) {
                    for i in 1..(nx - 1) {
                        let idx: usize = k * plane + j * nx + i;
                        if solid[idx] != 0 {
                            continue;
                        }
                        let grad: Vec3 = Vec3::new(
                            (vmag[idx + 1] - vmag[idx - 1]) * inv_2dx,
                            (vmag[idx + nx] - vmag[idx - nx]) * inv_2dx,
                            (vmag[idx + plane] - vmag[idx - plane]) * inv_2dx,
                        );
                        let glen: f32 = grad.length();
                        if glen > 1e-5 {
                            let n_vec: Vec3 = grad.scale(1.0 / glen);
                            let omega: Vec3 = Vec3::new(vx[idx], vy[idx], vz[idx]);
                            let force: Vec3 = n_vec.cross(omega).scale(vort_eps * dx * dt);
                            let u_i: usize = k * u_plane + j * u_sx + i;
                            u[u_i] += 0.5 * force.get_x();
                            u[u_i + 1] += 0.5 * force.get_x();
                            let v_i: usize = k * v_plane + j * nx + i;
                            v[v_i] += 0.5 * force.get_y();
                            v[v_i + nx] += 0.5 * force.get_y();
                            w[idx] += 0.5 * force.get_z();
                            w[idx + plane] += 0.5 * force.get_z();
                        }
                    }
                }
            }
        }
        scratch.set_u_scratch(u_s);
        scratch.set_u_aux(u_a);
        scratch.set_v_scratch(v_s);
        scratch.set_v_aux(v_a);
        scratch.set_w_scratch(w_s);
        scratch.set_w_aux(w_a);
        scratch.set_scalar_scratch(s_s);
        scratch.set_scalar_aux(s_a);
        scratch.set_vort_x(vx);
        scratch.set_vort_y(vy);
        scratch.set_vort_z(vz);
        scratch.set_vort_mag(vmag);
        mac_project_3d(
            dims,
            cfg,
            &solid,
            (&mut u, &mut v, &mut w),
            (&mut pressure, &mut divergence),
            &mut scratch,
        );
        self.set_solid(solid);
        self.set_u(u);
        self.set_v(v);
        self.set_w(w);
        self.set_pressure(pressure);
        self.set_divergence(divergence);
        self.set_dye(dye);
        self.set_temperature(temp);
        self.set_scratch(scratch);
        let next_t: f32 = self.get_sim_time_secs() + dt;
        self.set_sim_time_secs(next_t);
    }

    /// Computes the maximum absolute discrete 3D velocity divergence `max |div(u)|` across all fluid cells.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum `|div(u)|` in `s^-1`.
    #[must_use]
    pub fn max_divergence(&self) -> f32 {
        let nx: usize = self.get_nx();
        let ny: usize = self.get_ny();
        let nz: usize = self.get_nz();
        let inv_dx: f32 = 1.0 / self.get_config().get_cell_size_m();
        let plane: usize = nx * ny;
        let u_sx: usize = nx + 1;
        let u_plane: usize = u_sx * ny;
        let v_plane: usize = nx * (ny + 1);
        let u: &[f32] = self.get_u();
        let v: &[f32] = self.get_v();
        let w: &[f32] = self.get_w();
        let solid: &[u8] = self.get_solid();
        let mut max_div: f32 = 0.0;
        for k in 0..nz {
            let c_z: usize = k * plane;
            let u_z: usize = k * u_plane;
            let v_z: usize = k * v_plane;
            for j in 0..ny {
                let c_row: usize = c_z + j * nx;
                let u_row: usize = u_z + j * u_sx;
                let v_row: usize = v_z + j * nx;
                for i in 0..nx {
                    let idx: usize = c_row + i;
                    if solid[idx] != 0 {
                        continue;
                    }
                    let div: f32 = ((u[u_row + i + 1] - u[u_row + i])
                        + (v[v_row + nx + i] - v[v_row + i])
                        + (w[idx + plane] - w[idx]))
                        .abs()
                        * inv_dx;
                    if div > max_div {
                        max_div = div;
                    }
                }
            }
        }
        max_div
    }

    /// Samples trilinearly interpolated 3D velocity `(u, v, w)` at continuous grid coordinates `(gx, gy, gz)`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Continuous grid coordinates in `[0, nx] × [0, ny] × [0, nz]`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Interpolated velocity vector in meters per second.
    #[must_use]
    pub fn sample_velocity(&self, coord: Vec3) -> Vec3 {
        let dims: MacDims3D = MacDims3D::new(
            self.get_nx(),
            self.get_ny(),
            self.get_nz(),
            self.get_config().get_cell_size_m(),
        );
        mac_sample_vel_3d(dims, (self.get_u(), self.get_v(), self.get_w()), coord)
    }

    /// Samples trilinearly interpolated 3D dye concentration at continuous grid coordinates `(gx, gy, gz)`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Continuous grid coordinates.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative dye density.
    #[must_use]
    pub fn sample_dye(&self, coord: Vec3) -> f32 {
        let (val, _, _): (f32, f32, f32) = mac_sample_3d_with_bounds(
            self.get_dye(),
            (self.get_nx(), self.get_ny(), self.get_nz()),
            coord.sub(Vec3::splat(0.5)),
        );
        val.max(0.0)
    }
}
