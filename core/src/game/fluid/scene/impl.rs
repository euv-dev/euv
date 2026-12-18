use super::*;

/// Default handheld gyroscope liquid water game scene.
impl Default for GyroLiquidGameScene {
    /// Creates a `GyroLiquidGameScene` configured with `GyroLiquidConfig::default()`.
    ///
    /// # Returns
    ///
    /// - `Self` - Shareable liquid water game scene handle.
    fn default() -> Self {
        Self::with_config(GyroLiquidConfig::default())
    }
}

/// Internal state construction and telemetry refresh helpers for `GyroLiquidSceneState`.
impl GyroLiquidSceneState {
    /// Constructs an initialized `GyroLiquidSceneState` with pre-warmed snapshots and bounded frame pool.
    ///
    /// # Arguments
    ///
    /// - `GyroLiquidConfig` - Physical simulation configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready scene state.
    #[must_use]
    pub(crate) fn with_config(config: GyroLiquidConfig) -> Self {
        let solver: LiquidFluidSolver = LiquidFluidSolver::with_config(config);
        let mut init_snap: FluidSimSnapshot = FluidSimSnapshot::default();
        solver.capture_snapshot_into(&mut init_snap);
        let snapshots: DoubleBufferedSnapshot<FluidSimSnapshot> =
            DoubleBufferedSnapshot::new(init_snap);
        let renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
        let frame_pool: RenderBufferPool = RenderBufferPool::with_capacity(FLUID_SCENE_POOL_SLOTS);
        let mut state: Self = Self {
            solver,
            snapshots,
            renderer,
            frame_pool,
            frame_fence: 0,
            sensor_mode: FluidSensorMode::Auto,
            device_motion_signal: None,
            manual_motion_sample: None,
            sensor_active: false,
            last_viewport_bounds: Rect::new(0.0, 0.0, 640.0, 480.0),
            last_sim_ms: 0.0,
            last_render_ms: 0.0,
            stats: GyroLiquidStats::default(),
            resolution_scale: FLUID_DEFAULT_RESOLUTION_SCALE,
            sim_revision: 1,
            cached_frame: None,
            cached_sim_rev: u64::MAX,
            cached_alpha_milli: i32::MIN,
            cached_dims: (0, 0),
        };
        state.refresh_stats();
        state
    }

    /// Bumps the monotonic simulation revision so the next optical render regenerates `cached_frame`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene state.
    pub(crate) fn bump_sim_revision(&mut self) {
        let next_rev: u64 = self.get_sim_revision().wrapping_add(1);
        self.set_sim_revision(next_rev);
    }

    /// Recomputes `GyroLiquidStats` from current solver, renderer, and sensor fields.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene state.
    pub(crate) fn refresh_stats(&mut self) {
        let solver: &LiquidFluidSolver = self.get_solver();
        let config_spec: GyroLiquidConfig = solver.get_config();
        let ren: &LiquidOpticalRenderer = self.get_renderer();
        let next: GyroLiquidStats = GyroLiquidStats {
            particle_count: solver.get_particle_count(),
            bubble_count: solver.get_bubble_count(),
            buoyant_body_count: solver.get_buoyant_body_count(),
            kinetic_energy_mj: solver.get_kinetic_energy_mj(),
            gravity_x: solver.get_gravity_x(),
            gravity_y: solver.get_gravity_y(),
            gravity_z: solver.get_gravity_z(),
            tilt_angle_deg: solver.get_active_roll_rad().to_degrees(),
            peak_wave_height_m: solver.get_peak_wave_height_m(),
            sim_time_ms: self.get_last_sim_ms(),
            render_time_ms: self.get_last_render_ms(),
            sensor_mode: self.get_sensor_mode(),
            sensor_active: self.get_sensor_active(),
            vessel_width_m: config_spec.get_vessel_width_m(),
            vessel_height_m: config_spec.get_vessel_height_m(),
            fill_ratio: config_spec.get_fill_ratio(),
            render_width: ren.get_last_width(),
            render_height: ren.get_last_height(),
        };
        self.set_stats(next);
    }

    /// Resolves the active hardware `DeviceMotionSample` from explicit injection, bound reactive signal, or thread-local sensor stream.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene state reference.
    ///
    /// # Returns
    ///
    /// - `Option<DeviceMotionSample>` - Active sensor sample when live hardware input should drive this tick.
    #[must_use]
    pub(crate) fn resolve_active_sensor_sample(&self) -> Option<DeviceMotionSample> {
        if self.get_sensor_mode() == FluidSensorMode::VirtualTilt {
            return None;
        }
        if let Some(manual) = self.get_manual_motion_sample() {
            return Some(manual);
        }
        if let Some(sig) = self.get_device_motion_signal() {
            let sample: DeviceMotionSample = sig.get_untracked();
            if sample.get_sensor_active() || self.get_sensor_mode() == FluidSensorMode::LiveHardware
            {
                return Some(sample);
            }
        }
        let latest: DeviceMotionSample = latest_device_motion();
        if latest.get_sensor_active() {
            return Some(latest);
        }
        if self.get_sensor_mode() == FluidSensorMode::LiveHardware {
            return Some(latest);
        }
        None
    }
}

/// Interactive physics controls, sensor bindings, telemetry inspection, and offscreen pooled rendering on `GyroLiquidGameScene`.
impl GyroLiquidGameScene {
    /// Creates a new `GyroLiquidGameScene` with custom physical `config`.
    ///
    /// # Arguments
    ///
    /// - `GyroLiquidConfig` - Physical container, fill ratio, viscosity, and solver configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Shareable liquid water game scene handle.
    #[must_use]
    pub fn with_config(config: GyroLiquidConfig) -> Self {
        Self {
            inner: Rc::new(RefCell::new(GyroLiquidSceneState::with_config(config))),
        }
    }

    /// Binds a reactive `Signal<DeviceMotionSample>` (e.g. from `use_device_motion()`) so live hardware sensor updates drive the liquid seamlessly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `Signal<DeviceMotionSample>` - Reactive device motion signal.
    pub fn bind_device_motion(&self, signal: Signal<DeviceMotionSample>) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style.set_device_motion_signal(Some(signal));
        }
    }

    /// Injects an explicit `DeviceMotionSample` (useful for live custom bridges or deterministic testing) and clears it when passed `None`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `Option<DeviceMotionSample>` - Hardware or synthetic motion sample.
    pub fn set_device_motion(&self, sample: Option<DeviceMotionSample>) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style.set_manual_motion_sample(sample);
        }
    }

    /// Selects the sensor input mode (`Auto`, `LiveHardware`, or `VirtualTilt`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `FluidSensorMode` - Desired sensor driving mode.
    pub fn set_sensor_mode(&self, mode: FluidSensorMode) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style.set_sensor_mode(mode);
            node_style.refresh_stats();
        }
    }

    /// Sets virtual desktop/simulator tilt angles (`roll_rad`, `pitch_rad`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `f32` - In-plane roll angle in radians (`0.0` = upright, `+π/2` = clockwise right-down).
    /// - `f32` - Out-of-plane pitch angle in radians (`0.0` = upright vertical, `+π/2` = face-up flat).
    pub fn set_virtual_tilt(&self, roll_rad: f32, pitch_rad: f32) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style
                .get_mut_solver()
                .set_virtual_tilt(roll_rad, pitch_rad);
            node_style.refresh_stats();
        }
    }

    /// Rotates the virtual container angle by `delta_rad` radians (positive clockwise in screen space).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `f32` - Rotation increment in radians.
    pub fn rotate_container_by(&self, delta_rad: f32) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style.get_mut_solver().rotate_container_by(delta_rad);
            node_style.refresh_stats();
        }
    }

    /// Injects a physical linear frame shake acceleration impulse `(ax, ay)` in `m/s²`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `f32` - Horizontal shake acceleration in `m/s²`.
    /// - `f32` - Vertical shake acceleration in `m/s²`.
    pub fn apply_shake_impulse(&self, ax: f32, ay: f32) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style.get_mut_solver().apply_shake_impulse(ax, ay);
        }
    }

    /// Applies a direct pointer/touch stirring wake impulse at normalized vessel coordinates `(norm_x, norm_y)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `f32` - Normalized x-coordinate in `[0.0, 1.0]`.
    /// - `f32` - Normalized y-coordinate in `[0.0, 1.0]`.
    /// - `f32` - Stir velocity x-component in `m/s`.
    /// - `f32` - Stir velocity y-component in `m/s`.
    pub fn apply_stir_impulse(&self, norm_x: f32, norm_y: f32, vel_x_mps: f32, vel_y_mps: f32) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style
                .get_mut_solver()
                .apply_stir_impulse(norm_x, norm_y, vel_x_mps, vel_y_mps);
        }
    }

    /// Updates the liquid fill ratio (`0.20..=0.85`) and captures a discontinuous snapshot cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `f32` - Target fill fraction in `[0.20, 0.85]`.
    pub fn set_fill_ratio(&self, fill_ratio: f32) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style.get_mut_solver().set_fill_ratio(fill_ratio);
            let GyroLiquidSceneState {
                solver, snapshots, ..
            } = &mut *node_style;
            snapshots.capture_discontinuous_into(|dst: &mut FluidSimSnapshot| {
                solver.capture_snapshot_into(dst);
            });
            node_style.bump_sim_revision();
            node_style.refresh_stats();
        }
    }

    /// Updates the relative liquid viscosity (`0.2..=6.0`, where `1.0` = 20 °C pure water).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `f32` - Relative viscosity multiplier.
    pub fn set_viscosity(&self, viscosity: f32) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style.get_mut_solver().set_viscosity(viscosity);
        }
    }

    /// Updates the relative liquid surface tension (`0.0..=3.0`, where `1.0` = `0.0728 N/m`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `f32` - Relative surface tension multiplier.
    pub fn set_surface_tension(&self, surface_tension: f32) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style
                .get_mut_solver()
                .set_surface_tension(surface_tension);
        }
    }

    /// Enables or disables Archimedes buoyant floating objects (orb + ice cube).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `bool` - Whether floating buoyant objects are active.
    pub fn set_buoyant_bodies_enabled(&self, enabled: bool) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style
                .get_mut_solver()
                .set_buoyant_bodies_enabled(enabled);
            let GyroLiquidSceneState {
                solver, snapshots, ..
            } = &mut *node_style;
            snapshots.capture_discontinuous_into(|dst: &mut FluidSimSnapshot| {
                solver.capture_snapshot_into(dst);
            });
            node_style.bump_sim_revision();
            node_style.refresh_stats();
        }
    }

    /// Resets the water, buoyant objects, bubbles, and virtual tilt to a calm upright resting pool.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    pub fn reset_water(&self) {
        if let Ok(mut node_style) = self.get_inner().try_borrow_mut() {
            node_style.get_mut_solver().set_virtual_tilt(0.0, 0.0);
            node_style.get_mut_solver().set_prev_virtual_roll_rad(0.0);
            node_style.get_mut_solver().reset_water();
            node_style.get_mut_renderer().set_cam_initialized(false);
            let GyroLiquidSceneState {
                solver, snapshots, ..
            } = &mut *node_style;
            snapshots.capture_discontinuous_into(|dst: &mut FluidSimSnapshot| {
                solver.capture_snapshot_into(dst);
            });
            node_style.bump_sim_revision();
            node_style.refresh_stats();
        }
    }

    /// Returns the latest read-only `GyroLiquidStats` telemetry snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    ///
    /// # Returns
    ///
    /// - `GyroLiquidStats` - Current live telemetry struct.
    #[must_use]
    pub fn stats(&self) -> GyroLiquidStats {
        self.get_inner()
            .try_borrow()
            .map(|node_style: Ref<'_, GyroLiquidSceneState>| node_style.get_stats())
            .unwrap_or_default()
    }

    /// Returns the liquid center of mass `(x_m, y_m)` in SI meters inside the physical vessel.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Center of mass in meters.
    #[must_use]
    pub fn center_of_mass(&self) -> (f32, f32) {
        self.get_inner()
            .try_borrow()
            .map(|node_style: Ref<'_, GyroLiquidSceneState>| {
                node_style.get_solver().center_of_mass()
            })
            .unwrap_or((DEFAULT_VESSEL_WIDTH_M * 0.5, DEFAULT_VESSEL_HEIGHT_M * 0.5))
    }

    /// Copies the currently active buoyant bodies for inspection or HUD overlays.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    ///
    /// # Returns
    ///
    /// - `Vec<BuoyantBody>` - Active buoyant rigid body states.
    #[must_use]
    pub fn buoyant_bodies(&self) -> Vec<BuoyantBody> {
        self.get_inner()
            .try_borrow()
            .map(|node_style: Ref<'_, GyroLiquidSceneState>| {
                let cnt: usize = node_style.get_solver().get_buoyant_body_count();
                node_style.get_solver().get_buoyant_bodies()[..cnt].to_vec()
            })
            .unwrap_or_default()
    }

    /// Returns `true` if any active particle or buoyant body has NaN/Inf state or escaped container bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether solver state is invalid or escaped.
    #[must_use]
    pub fn has_invalid_or_escaped_state(&self) -> bool {
        self.get_inner()
            .try_borrow()
            .map(|node_style: Ref<'_, GyroLiquidSceneState>| {
                node_style.get_solver().has_invalid_or_escaped_state()
            })
            .unwrap_or(false)
    }

    /// Returns the active explicit optical resolution scale multiplier (`1.0` default = lossless 1:1 physical pixels).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    ///
    /// # Returns
    ///
    /// - `f32` - Active resolution scale multiplier in `[FLUID_MIN_RESOLUTION_SCALE, FLUID_MAX_RESOLUTION_SCALE]`.
    #[must_use]
    pub fn resolution_scale(&self) -> f32 {
        self.get_inner()
            .try_borrow()
            .map(|state_guard: Ref<'_, GyroLiquidSceneState>| state_guard.get_resolution_scale())
            .unwrap_or(FLUID_DEFAULT_RESOLUTION_SCALE)
    }

    /// Configures an explicit user optical resolution scale multiplier (`1.0` = lossless native 1:1 physical pixels).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `f32` - Desired quality scale multiplier clamped to `[FLUID_MIN_RESOLUTION_SCALE, FLUID_MAX_RESOLUTION_SCALE]`.
    pub fn set_resolution_scale(&self, scale: f32) {
        let safe_scale: f32 = if scale.is_finite() && scale > 0.0 {
            scale.clamp(FLUID_MIN_RESOLUTION_SCALE, FLUID_MAX_RESOLUTION_SCALE)
        } else {
            FLUID_DEFAULT_RESOLUTION_SCALE
        };
        if let Ok(mut state_guard) = self.get_inner().try_borrow_mut() {
            state_guard.set_resolution_scale(safe_scale);
            state_guard.bump_sim_revision();
        }
    }

    /// Renders the interpolated liquid scene directly into the internal `RenderBufferPool` for offscreen inspection or custom blitting.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Liquid game scene handle.
    /// - `u32` - Target viewport width in logical pixels.
    /// - `u32` - Target viewport height in logical pixels.
    /// - `f32` - Interpolation alpha in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Option<PooledFrameLease>` - Rendered zero-copy RGBA8 frame lease.
    #[must_use]
    pub fn render_to_pooled_frame(
        &self,
        viewport_w: u32,
        viewport_h: u32,
        alpha: f32,
    ) -> Option<PooledFrameLease> {
        let mut node_style: RefMut<'_, GyroLiquidSceneState> =
            self.get_inner().try_borrow_mut().ok()?;
        let vw: u32 = viewport_w.max(FLUID_RENDER_MIN_DIM);
        let vh: u32 = viewport_h.max(FLUID_RENDER_MIN_DIM);
        if node_style
            .get_mut_solver()
            .adapt_vessel_aspect_changed((vw as f32) / (vh as f32))
        {
            let GyroLiquidSceneState {
                solver, snapshots, ..
            } = &mut *node_style;
            snapshots.capture_discontinuous_into(|dst: &mut FluidSimSnapshot| {
                solver.capture_snapshot_into(dst);
            });
        }
        let next_fence: u64 = node_style.get_frame_fence().saturating_add(1);
        node_style.set_frame_fence(next_fence);
        #[cfg(not(target_arch = "wasm32"))]
        let t0: Instant = Instant::now();
        let lease: Option<PooledFrameLease> = {
            let GyroLiquidSceneState {
                snapshots,
                renderer,
                frame_pool,
                ..
            } = &mut *node_style;
            let snap: &FluidSimSnapshot = snapshots.sample_cached(alpha);
            renderer.render_snapshot_into_pool(snap, vw, vh, frame_pool, next_fence)
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let elapsed_ms: f32 = (t0.elapsed().as_nanos() as f32) * 1.0e-6;
            node_style.set_last_render_ms(elapsed_ms);
        }
        node_style.refresh_stats();
        lease
    }
}

/// `GameScene` integration driving fixed-step SI liquid physics, sensor ingestion, pointer stirring, and zero-copy pooled optical rendering inside `GameEngineHost`.
impl GameScene for GyroLiquidGameScene {
    /// Advances SI PBF liquid physics by one fixed timestep `dt` using live hardware sensors (or virtual tilt) plus pointer stirring and keyboard controls.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid scene handle.
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Real-time polled pointer and keyboard input state.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        let Ok(mut node_style) = self.get_inner().try_borrow_mut() else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        let t0: Instant = Instant::now();
        let safe_dt: f32 = if dt.is_finite() {
            dt.clamp(1.0e-5, FLUID_MAX_STEP_DT)
        } else {
            1.0e-5
        };
        let sensor_opt: Option<DeviceMotionSample> = node_style.resolve_active_sensor_sample();
        if let Some(sample) = sensor_opt {
            node_style.set_sensor_active(sample.get_sensor_active());
            node_style
                .get_mut_solver()
                .apply_device_motion(sample, safe_dt);
        } else {
            node_style.set_sensor_active(false);
            let stick: Point = input.get_virtual_axis();
            let roll_axis: f32 = input.axis(KeyCode::ArrowLeft, KeyCode::ArrowRight)
                + input.axis(
                    KeyCode::Character(FLUID_KEY_CHAR_LEFT),
                    KeyCode::Character(FLUID_KEY_CHAR_RIGHT),
                )
                + stick.get_x();
            let pitch_axis: f32 = input.axis(KeyCode::ArrowDown, KeyCode::ArrowUp)
                + input.axis(
                    KeyCode::Character(FLUID_KEY_CHAR_DOWN),
                    KeyCode::Character(FLUID_KEY_CHAR_UP),
                )
                - stick.get_y();
            if roll_axis.abs() > 0.01 {
                node_style.get_mut_solver().rotate_container_by(
                    roll_axis.clamp(-1.0, 1.0) * FLUID_KEY_ROLL_SPEED_RAD_S * safe_dt,
                );
            }
            if pitch_axis.abs() > 0.01 {
                let cur_roll: f32 = node_style.get_solver().get_virtual_roll_rad();
                let next_pitch: f32 = node_style.get_solver().get_virtual_pitch_rad()
                    + pitch_axis.clamp(-1.0, 1.0) * FLUID_KEY_PITCH_SPEED_RAD_S * safe_dt;
                node_style
                    .get_mut_solver()
                    .set_virtual_tilt(cur_roll, next_pitch);
            }
            node_style.get_mut_solver().sync_virtual_motion(safe_dt);
        }
        if input.is_key_just_pressed(KeyCode::Character(FLUID_KEY_CHAR_RESET))
            || input.is_key_just_pressed(KeyCode::Character(
                FLUID_KEY_CHAR_RESET.to_ascii_uppercase(),
            ))
        {
            node_style.get_mut_solver().set_virtual_tilt(0.0, 0.0);
            node_style.get_mut_solver().set_prev_virtual_roll_rad(0.0);
            node_style.get_mut_solver().reset_water();
        }
        if input.is_button_down(PointerButton::Primary) {
            let rect_bounds: Rect = node_style.get_last_viewport_bounds();
            let border_width: f32 = rect_bounds.get_width().max(1.0);
            let bh: f32 = rect_bounds.get_height().max(1.0);
            let ptr: Point = input.get_pointer_position();
            let delta: Point = input.get_pointer_delta();
            let nx: f32 = (ptr.get_x() - rect_bounds.get_x()) / border_width;
            let ny: f32 = (ptr.get_y() - rect_bounds.get_y()) / bh;
            if (0.0..=1.0).contains(&nx) && (0.0..=1.0).contains(&ny) {
                let d_mag: f32 = delta.get_x().hypot(delta.get_y());
                if d_mag > 0.25 {
                    let vw_m: f32 = node_style.get_solver().get_config().get_vessel_width_m();
                    let vh_m: f32 = node_style.get_solver().get_config().get_vessel_height_m();
                    let vx_mps: f32 = (delta.get_x() / border_width) * vw_m / safe_dt;
                    let vy_mps: f32 = (delta.get_y() / bh) * vh_m / safe_dt;
                    node_style
                        .get_mut_solver()
                        .apply_stir_impulse(nx, ny, vx_mps, vy_mps);
                }
            }
        }
        node_style.get_mut_solver().step(safe_dt);
        {
            let GyroLiquidSceneState {
                solver, snapshots, ..
            } = &mut *node_style;
            snapshots.capture_into(|dst: &mut FluidSimSnapshot| {
                solver.capture_snapshot_into(dst);
            });
        }
        node_style.bump_sim_revision();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let elapsed_ms: f32 = (t0.elapsed().as_nanos() as f32) * 1.0e-6;
            node_style.set_last_sim_ms(elapsed_ms);
        }
        node_style.refresh_stats();
    }

    /// Renders the photorealistic optical water into the bounded `RenderBufferPool` and blits it zero-copy into `ctx`, adapting cleanly to arbitrary resize and fullscreen bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable liquid scene handle.
    /// - `f32` - Render interpolation alpha in `[0.0, 1.0]`.
    /// - `&mut GameRenderContext<'_>` - Active viewport draw surface.
    fn render(&mut self, alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let Ok(mut node_style) = self.get_inner().try_borrow_mut() else {
            return;
        };
        let bounds: Rect = ctx.bounds;
        let vp_w: f32 = bounds.get_width().max(64.0);
        let vp_h: f32 = bounds.get_height().max(64.0);
        let dpr: f32 = clamp_viewport_scale(ctx.scale_factor());
        let raw_phys_w: u32 = compute_lossless_physical_dim(f64::from(vp_w), dpr);
        let raw_phys_h: u32 = compute_lossless_physical_dim(f64::from(vp_h), dpr);
        let res_scale: f32 = node_style.get_resolution_scale() * ctx.scene_workload_scale();
        let (mut target_phys_w, mut target_phys_h): (u32, u32) =
            LiquidOpticalRenderer::resolve_render_dimensions_with_scale(
                raw_phys_w, raw_phys_h, res_scale,
            );
        let max_pixels: u64 = if ctx.is_direct_gpu_active() {
            #[cfg(any(target_os = "ios", target_os = "android"))]
            {
                FLUID_DIRECT_GPU_MAX_PIXELS_MOBILE
            }
            #[cfg(target_arch = "wasm32")]
            {
                if vp_w.max(vp_h) >= FLUID_DESKTOP_VIEWPORT_MIN_DIM {
                    FLUID_DIRECT_GPU_MAX_PIXELS_DESKTOP
                } else {
                    FLUID_DIRECT_GPU_MAX_PIXELS_MOBILE
                }
            }
            #[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
            {
                FLUID_DIRECT_GPU_MAX_PIXELS_DESKTOP
            }
        } else {
            FLUID_SOFTWARE_FALLBACK_MAX_PIXELS
        };
        let total_px: u64 = (target_phys_w as u64).saturating_mul(target_phys_h as u64);
        if total_px > max_pixels {
            let cap_scale: f32 = ((max_pixels as f64) / (total_px as f64)).sqrt() as f32;
            target_phys_w = ((target_phys_w as f32) * cap_scale)
                .round()
                .clamp(FLUID_RENDER_MIN_DIM as f32, FLUID_RENDER_MAX_DIM as f32)
                as u32;
            target_phys_h = ((target_phys_h as f32) * cap_scale)
                .round()
                .clamp(FLUID_RENDER_MIN_DIM as f32, FLUID_RENDER_MAX_DIM as f32)
                as u32;
        }
        node_style.set_last_viewport_bounds(bounds);
        if node_style
            .get_mut_solver()
            .adapt_vessel_aspect_changed(vp_w / vp_h)
        {
            let GyroLiquidSceneState {
                solver, snapshots, ..
            } = &mut *node_style;
            snapshots.capture_discontinuous_into(|dst: &mut FluidSimSnapshot| {
                solver.capture_snapshot_into(dst);
            });
            node_style.bump_sim_revision();
        }
        let next_fence: u64 = node_style.get_frame_fence().saturating_add(1);
        node_style.set_frame_fence(next_fence);
        let sim_rev: u64 = node_style.get_sim_revision();
        let alpha_milli: i32 = (alpha.clamp(0.0, 1.0) * 1000.0).round() as i32;
        #[cfg(not(target_arch = "wasm32"))]
        let t0: Instant = Instant::now();
        if ctx.is_direct_gpu_active() {
            let mut ocean_pass: Box<GpuOceanScenePass> = take_recycled_ocean_scene_pass();
            {
                let GyroLiquidSceneState {
                    snapshots,
                    renderer,
                    ..
                } = &mut *node_style;
                let snap: &FluidSimSnapshot = snapshots.sample_cached(alpha);
                renderer.build_gpu_ocean_pass_into(
                    snap,
                    target_phys_w,
                    target_phys_h,
                    &mut ocean_pass,
                );
            }
            let dst_rect: Rect = Rect::new(0.0, 0.0, vp_w, vp_h);
            ctx.submit_gpu_scene_pass(dst_rect, DirectGpuScenePass::OceanFluid(ocean_pass));
        } else {
            let dst_rect: Rect = Rect::new(0.0, 0.0, vp_w, vp_h);
            let can_reuse: bool = node_style.get_cached_sim_rev() == sim_rev
                && node_style.get_cached_dims() == (target_phys_w, target_phys_h)
                && node_style.get_cached_alpha_milli() == alpha_milli;
            let reused_opt: Option<PooledFrameRef> = if can_reuse {
                let GyroLiquidSceneState { cached_frame, .. } = &*node_style;
                cached_frame.clone()
            } else {
                None
            };
            if let Some(cached_ref) = reused_opt {
                ctx.blit_pooled_frame_ref(dst_rect, &cached_ref);
            } else {
                node_style.set_cached_frame(None);
                let lease_opt: Option<PooledFrameLease> = {
                    let GyroLiquidSceneState {
                        snapshots,
                        renderer,
                        frame_pool,
                        ..
                    } = &mut *node_style;
                    let snap: &FluidSimSnapshot = snapshots.sample_cached(alpha);
                    renderer.render_snapshot_into_pool(
                        snap,
                        target_phys_w,
                        target_phys_h,
                        frame_pool,
                        next_fence,
                    )
                };
                if let Some(lease) = lease_opt {
                    ctx.blit_pooled_frame(dst_rect, &lease);
                    let cached_ref: PooledFrameRef = lease.to_frame_ref();
                    lease.submit_in_flight();
                    let _: usize = node_style.get_frame_pool().retire_fence(next_fence);
                    node_style.set_cached_frame(Some(cached_ref));
                    node_style.set_cached_sim_rev(sim_rev);
                    node_style.set_cached_dims((target_phys_w, target_phys_h));
                    node_style.set_cached_alpha_milli(alpha_milli);
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let elapsed_ms: f32 = (t0.elapsed().as_nanos() as f32) * 1.0e-6;
            node_style.set_last_render_ms(elapsed_ms);
        }
        node_style.refresh_stats();
    }
}
