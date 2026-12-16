use super::*;

#[cfg(not(target_arch = "wasm32"))]
// SAFETY: `EngineWorkerPool::parallel_for_chunks` assigns disjoint row ranges `[y0..y1)` to each worker.
unsafe impl Sync for FluidRgbaMutView {}

#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`FluidRgbaMutView`].
impl FluidRgbaMutView {
    /// Writes one RGBA8 pixel at `pixel_index` into the underlying output buffer.
    ///
    /// # Arguments
    ///
    /// - `usize` - Global linear pixel index (`py * width + px`).
    /// - `[u8; 4]` - Encoded RGBA8 pixel bytes.
    pub(crate) unsafe fn write_rgba(&self, pixel_index: usize, rgba: [u8; 4]) {
        let Self { ptr } = *self;
        let base: usize = pixel_index * 4;
        // SAFETY: Caller guarantees `pixel_index` is uniquely owned by this worker and in bounds.
        unsafe {
            ptr.add(base).write(rgba[0]);
            ptr.add(base + 1).write(rgba[1]);
            ptr.add(base + 2).write(rgba[2]);
            ptr.add(base + 3).write(rgba[3]);
        }
    }
}

/// Simulation initialization, interaction, and rasterization helpers for `FluidViewportRuntime`.
impl FluidViewportRuntime {
    /// Builds a warmed Ocean + Buoyant Hull + Wake heightfield triple for `ocean_preset`.
    ///
    /// # Arguments
    ///
    /// - `OceanPreset` - Sea-state preset.
    ///
    /// # Returns
    ///
    /// - `(OceanSurface3D, BuoyantHull3D, WaveHeightfield2D)` - Warmed ocean simulation triple.
    #[must_use]
    fn build_ocean_bundle(
        ocean_preset: OceanPreset,
    ) -> (OceanSurface3D, BuoyantHull3D, WaveHeightfield2D) {
        let mut ocean: OceanSurface3D = OceanSurface3D::from_preset(ocean_preset);
        let mut hull: BuoyantHull3D = BuoyantHull3D::box_hull(
            Vec3::new(0.0, 0.35, 0.0),
            Vec3::new(1.8, 0.55, 0.9),
            BuoyantHullConfig::default(),
        );
        let mut wake: WaveHeightfield2D =
            WaveHeightfield2D::from_config(WaveHeightfieldConfig::with_grid(48, 32, 0.25));
        wake.inject_splash(0.0, 0.0, 1.1, 0.65);
        for _ in 0..8usize {
            ocean.step(FLUID_VP_STEP_DT);
            hull.step_on_ocean(&ocean, FLUID_VP_STEP_DT);
            wake.step(FLUID_VP_STEP_DT);
        }
        (ocean, hull, wake)
    }

    /// Builds a lazily warmed 2D PBF/SPH liquid solver on first `SphLiquid` access.
    ///
    /// # Returns
    ///
    /// - `SphLiquidSolver3D` - Warmed SPH solver with initial collapsing liquid column.
    #[must_use]
    fn build_sph_solver() -> SphLiquidSolver3D {
        let mut sph: SphLiquidSolver3D =
            SphLiquidSolver3D::from_config(SphSolverConfig::default_2d());
        let _: usize = sph.spawn_box_block(
            Vec3::new(-1.05, 0.14, 0.0),
            Vec3::new(0.65, 1.32, 0.0),
            0.08,
        );
        for _ in 0..12usize {
            sph.step(FLUID_VP_STEP_DT);
        }
        sph
    }

    /// Builds a lazily warmed 2D MAC Eulerian dye solver on first `MacDye` access.
    ///
    /// # Returns
    ///
    /// - `MacFluidGrid2D` - Warmed MAC grid with opposing thermal dye jets.
    #[must_use]
    fn build_mac_solver() -> MacFluidGrid2D {
        let mut mac: MacFluidGrid2D = MacFluidGrid2D::from_config(
            FLUID_VP_MAC_NX,
            FLUID_VP_MAC_NY,
            MacFluidConfig::default(),
        );
        mac.set_solid_circle(
            (FLUID_VP_MAC_NX as f32) * 0.5,
            (FLUID_VP_MAC_NY as f32) * 0.5,
            (FLUID_VP_MAC_NY as f32) * 0.11,
            true,
        );
        mac.inject_source(
            Vec2::new(
                (FLUID_VP_MAC_NX as f32) * 0.145,
                (FLUID_VP_MAC_NY as f32) * 0.44,
            ),
            (FLUID_VP_MAC_NY as f32) * 0.155,
            Vec2::new(38.0, 6.5),
            4.2,
            24.0,
        );
        mac.inject_source(
            Vec2::new(
                (FLUID_VP_MAC_NX as f32) * 0.855,
                (FLUID_VP_MAC_NY as f32) * 0.56,
            ),
            (FLUID_VP_MAC_NY as f32) * 0.155,
            Vec2::new(-38.0, -6.5),
            3.8,
            4.0,
        );
        mac.inject_source(
            Vec2::new(
                (FLUID_VP_MAC_NX as f32) * 0.34,
                (FLUID_VP_MAC_NY as f32) * 0.185,
            ),
            (FLUID_VP_MAC_NY as f32) * 0.12,
            Vec2::new(18.0, 22.0),
            2.6,
            16.0,
        );
        mac.inject_source(
            Vec2::new(
                (FLUID_VP_MAC_NX as f32) * 0.66,
                (FLUID_VP_MAC_NY as f32) * 0.815,
            ),
            (FLUID_VP_MAC_NY as f32) * 0.12,
            Vec2::new(-18.0, -22.0),
            2.6,
            2.0,
        );
        for _ in 0..14usize {
            mac.step(FLUID_VP_STEP_DT);
        }
        mac
    }

    /// Lazily initializes and returns a mutable reference to the SPH liquid solver.
    ///
    /// # Returns
    ///
    /// - `&mut SphLiquidSolver3D` - Mutable reference to the resident SPH solver.
    fn ensure_sph_mut(&mut self) -> &mut SphLiquidSolver3D {
        let Self { sph, .. } = self;
        sph.get_or_insert_with(Self::build_sph_solver)
    }

    /// Lazily initializes and returns a mutable reference to the MAC Eulerian dye solver.
    ///
    /// # Returns
    ///
    /// - `&mut MacFluidGrid2D` - Mutable reference to the resident MAC solver.
    fn ensure_mac_mut(&mut self) -> &mut MacFluidGrid2D {
        let Self { mac, .. } = self;
        mac.get_or_insert_with(Self::build_mac_solver)
    }

    /// Creates an initialized `FluidViewportRuntime` warming only the active solver and deferring the initial rasterization until real viewport bounds are known.
    ///
    /// # Arguments
    ///
    /// - `EuvFluidSolverKind` - Initial active solver mode.
    /// - `OceanPreset` - Initial ocean sea-state preset.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-render multi-solver fluid runtime with lazy secondary solvers.
    #[must_use]
    pub(crate) fn initialize(solver: EuvFluidSolverKind, ocean_preset: OceanPreset) -> Self {
        let (ocean, hull, wake): (OceanSurface3D, BuoyantHull3D, WaveHeightfield2D) =
            Self::build_ocean_bundle(ocean_preset);
        let sph: Option<SphLiquidSolver3D> = if solver == EuvFluidSolverKind::SphLiquid {
            Some(Self::build_sph_solver())
        } else {
            None
        };
        let mac: Option<MacFluidGrid2D> = if solver == EuvFluidSolverKind::MacDye {
            Some(Self::build_mac_solver())
        } else {
            None
        };
        Self {
            solver,
            ocean_preset,
            ocean,
            hull,
            wake,
            sph,
            mac,
            render_width: FLUID_VP_DEFAULT_W,
            render_height: FLUID_VP_DEFAULT_H,
            sph_scalar_scratch: Vec::new(),
            rgba_scratch: Vec::new(),
            cached_image: None,
            telemetry_line: String::new(),
            dragging: false,
            last_pointer: Point::default(),
            last_bounds: Rect::new(0.0, 0.0, 640.0, 360.0),
        }
    }

    /// Dynamically adapts the shared HiDPI framebuffer resolution across all fluid solvers to match `bounds`, `scale_factor`, and fullscreen mode, performing the first rasterization once real bounds are known.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Live logical canvas bounds.
    /// - `f32` - Active display physical `scale_factor`.
    /// - `bool` - Whether the viewport is currently presented in fullscreen mode.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Updated HUD telemetry whenever a first or resized frame was rasterized.
    pub(crate) fn sync_viewport_resolution(
        &mut self,
        bounds: Rect,
        scale_factor: f32,
        fullscreen: bool,
    ) -> Option<String> {
        let missing_frame: bool = {
            let Self { cached_image, .. } = self;
            cached_image.is_none()
        };
        if bounds.get_width() < 32.0 || bounds.get_height() < 32.0 {
            if missing_frame {
                return Some(self.refresh_frame());
            }
            return None;
        }
        let (target_w, target_h): (u32, u32) =
            compute_fluid_target_dims(bounds, scale_factor, fullscreen);
        if self.get_render_width() == target_w
            && self.get_render_height() == target_h
            && !missing_frame
        {
            return None;
        }
        self.set_render_width(target_w);
        self.set_render_height(target_h);
        Some(self.refresh_frame())
    }

    /// Resets only the currently active fluid solver and refreshes the cached preview image.
    ///
    /// # Returns
    ///
    /// - `String` - Updated HUD telemetry string.
    pub(crate) fn reset_active_solver(&mut self) -> String {
        let solver: EuvFluidSolverKind = self.get_solver();
        let preset: OceanPreset = self.get_ocean_preset();
        match solver {
            EuvFluidSolverKind::OceanBuoyancy => {
                let (ocean, hull, wake): (OceanSurface3D, BuoyantHull3D, WaveHeightfield2D) =
                    Self::build_ocean_bundle(preset);
                self.set_ocean(ocean);
                self.set_hull(hull);
                self.set_wake(wake);
            }
            EuvFluidSolverKind::SphLiquid => {
                let fresh_sph: SphLiquidSolver3D = Self::build_sph_solver();
                let Self { sph, .. } = self;
                *sph = Some(fresh_sph);
            }
            EuvFluidSolverKind::MacDye => {
                let fresh_mac: MacFluidGrid2D = Self::build_mac_solver();
                let Self { mac, .. } = self;
                *mac = Some(fresh_mac);
            }
        }
        self.refresh_frame()
    }

    /// Updates the ocean preset and re-renders when `preset` changed.
    ///
    /// # Arguments
    ///
    /// - `OceanPreset` - Desired sea-state preset.
    ///
    /// # Returns
    ///
    /// - `String` - Updated HUD telemetry string.
    pub(crate) fn apply_ocean_preset(&mut self, preset: OceanPreset) -> String {
        if self.get_ocean_preset() == preset {
            return self.get_telemetry_line().clone();
        }
        self.set_ocean_preset(preset);
        let mut ocean: OceanSurface3D = OceanSurface3D::from_preset(preset);
        for _ in 0..6usize {
            ocean.step(FLUID_VP_STEP_DT);
        }
        self.set_ocean(ocean);
        self.refresh_frame()
    }

    /// Triggers an interactive wave, droplet burst, or dual-jet dye pulse and advances simulation steps.
    ///
    /// # Returns
    ///
    /// - `String` - Updated HUD telemetry string.
    pub(crate) fn pulse_active_solver(&mut self) -> String {
        match self.get_solver() {
            EuvFluidSolverKind::OceanBuoyancy => {
                let Self {
                    ocean, hull, wake, ..
                } = self;
                wake.inject_splash(0.0, 0.0, 1.4, 0.9);
                for _ in 0..5usize {
                    ocean.step(FLUID_VP_STEP_DT);
                    hull.step_on_ocean(ocean, FLUID_VP_STEP_DT);
                    wake.step(FLUID_VP_STEP_DT);
                }
            }
            EuvFluidSolverKind::SphLiquid => {
                let sph_solver: &mut SphLiquidSolver3D = self.ensure_sph_mut();
                let _: usize =
                    sph_solver.spawn_sphere_cluster(Vec3::new(0.0, 1.5, 0.0), 0.32, 0.09);
                for _ in 0..4usize {
                    sph_solver.step(FLUID_VP_STEP_DT);
                }
            }
            EuvFluidSolverKind::MacDye => {
                let mac_solver: &mut MacFluidGrid2D = self.ensure_mac_mut();
                mac_solver.inject_source(
                    Vec2::new(
                        (FLUID_VP_MAC_NX as f32) * 0.11,
                        (FLUID_VP_MAC_NY as f32) * 0.45,
                    ),
                    (FLUID_VP_MAC_NY as f32) * 0.10,
                    Vec2::new(28.0, 5.0),
                    4.0,
                    22.0,
                );
                mac_solver.inject_source(
                    Vec2::new(
                        (FLUID_VP_MAC_NX as f32) * 0.89,
                        (FLUID_VP_MAC_NY as f32) * 0.55,
                    ),
                    (FLUID_VP_MAC_NY as f32) * 0.10,
                    Vec2::new(-28.0, -5.0),
                    3.6,
                    12.0,
                );
                for _ in 0..4usize {
                    mac_solver.step(FLUID_VP_STEP_DT);
                }
            }
        }
        self.refresh_frame()
    }

    /// Applies an interactive pointer splash or velocity stir at normalized coordinates `(u, v)` with motion `(du, dv)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized horizontal coordinate in `[0.0, 1.0]`.
    /// - `f32` - Normalized vertical coordinate in `[0.0, 1.0]`.
    /// - `f32` - Normalized horizontal drag delta.
    /// - `f32` - Normalized vertical drag delta.
    ///
    /// # Returns
    ///
    /// - `String` - Updated HUD telemetry string.
    pub(crate) fn interact_at(&mut self, u: f32, v: f32, du: f32, dv: f32) -> String {
        match self.get_solver() {
            EuvFluidSolverKind::OceanBuoyancy => {
                let wx: f32 = (u - 0.5) * 8.0;
                let wz: f32 = (v - 0.5) * 4.5;
                let Self {
                    ocean, hull, wake, ..
                } = self;
                wake.inject_splash(wx, wz, 0.9, 0.65);
                ocean.step(FLUID_VP_STEP_DT);
                hull.step_on_ocean(ocean, FLUID_VP_STEP_DT);
                wake.step(FLUID_VP_STEP_DT);
            }
            EuvFluidSolverKind::SphLiquid => {
                let sx: f32 = (u - 0.5) * 2.8;
                let sy: f32 = ((1.0 - v) * 2.0).clamp(0.15, 1.9);
                let sph_solver: &mut SphLiquidSolver3D = self.ensure_sph_mut();
                let _: bool = sph_solver.spawn_particle(
                    Vec3::new(sx, sy, 0.0),
                    Vec3::new(du * 12.0, -dv * 12.0, 0.0),
                );
                sph_solver.step(FLUID_VP_STEP_DT);
            }
            EuvFluidSolverKind::MacDye => {
                let gx: f32 = u * (FLUID_VP_MAC_NX as f32);
                let gy: f32 = v * (FLUID_VP_MAC_NY as f32);
                let vel: Vec2 = Vec2::new(
                    (du * 95.0).clamp(-35.0, 35.0),
                    (dv * 95.0).clamp(-35.0, 35.0),
                );
                let mac_solver: &mut MacFluidGrid2D = self.ensure_mac_mut();
                mac_solver.inject_source(
                    Vec2::new(gx, gy),
                    (FLUID_VP_MAC_NY as f32) * 0.075,
                    vel,
                    3.2,
                    16.0,
                );
                mac_solver.step(FLUID_VP_STEP_DT);
            }
        }
        self.refresh_frame()
    }

    /// Rasterizes the active fluid solver into `cached_image` and updates `telemetry_line`.
    ///
    /// # Returns
    ///
    /// - `String` - Newly formatted HUD telemetry line.
    pub(crate) fn refresh_frame(&mut self) -> String {
        let solver: EuvFluidSolverKind = self.get_solver();
        let out_w: u32 = self.get_render_width().max(FLUID_VP_MIN_W);
        let out_h: u32 = self.get_render_height().max(FLUID_VP_MIN_H);
        let bytes_len: usize = (out_w as usize)
            .saturating_mul(out_h as usize)
            .saturating_mul(4);
        let (img, telemetry): (ImageBuffer, String) = match solver {
            EuvFluidSolverKind::OceanBuoyancy => {
                let mut buf: Vec<u8> = take(self.get_mut_rgba_scratch());
                if buf.len() < bytes_len {
                    buf.resize(bytes_len, 255);
                }
                rasterize_ocean_and_wake(
                    self.get_ocean(),
                    self.get_hull(),
                    self.get_wake(),
                    out_w,
                    out_h,
                    &mut buf[..bytes_len],
                );
                let image: ImageBuffer = ImageBuffer::new(out_w, out_h, buf[..bytes_len].to_vec());
                self.set_rgba_scratch(buf);
                let line: String = format!(
                    "{out_w}x{out_h} · {} · {:?} · Hull Y {:.2}m · Wake E {:.2}",
                    fluid_solver_label(solver),
                    self.get_ocean_preset(),
                    self.get_hull().get_position().get_y(),
                    self.get_wake().total_wave_energy()
                );
                (image, line)
            }
            EuvFluidSolverKind::SphLiquid => {
                let _: &mut SphLiquidSolver3D = self.ensure_sph_mut();
                let mut buf: Vec<u8> = take(self.get_mut_rgba_scratch());
                if buf.len() < bytes_len {
                    buf.resize(bytes_len, 255);
                }
                let mut scalar_buf: Vec<f32> = take(self.get_mut_sph_scalar_scratch());
                let stats: SphSolverStats = {
                    let Self { sph, .. } = self;
                    if let Some(sph_ref) = sph.as_ref() {
                        rasterize_sph_basin_hd(
                            sph_ref,
                            out_w,
                            out_h,
                            &mut scalar_buf,
                            &mut buf[..bytes_len],
                        );
                        sph_ref.stats()
                    } else {
                        SphSolverStats::default()
                    }
                };
                let image: ImageBuffer = ImageBuffer::new(out_w, out_h, buf[..bytes_len].to_vec());
                self.set_sph_scalar_scratch(scalar_buf);
                self.set_rgba_scratch(buf);
                let line: String = format!(
                    "{out_w}x{out_h} · {} · {} particles · KE {:.2} J",
                    fluid_solver_label(solver),
                    stats.get_particle_count(),
                    stats.get_kinetic_energy()
                );
                (image, line)
            }
            EuvFluidSolverKind::MacDye => {
                let _: &mut MacFluidGrid2D = self.ensure_mac_mut();
                let mut buf: Vec<u8> = take(self.get_mut_rgba_scratch());
                if buf.len() < bytes_len {
                    buf.resize(bytes_len, 255);
                }
                let max_div: f32 = {
                    let Self { mac, .. } = self;
                    if let Some(mac_ref) = mac.as_ref() {
                        mac_ref.render_dye_rgba8_scaled(out_w, out_h, &mut buf[..bytes_len]);
                        mac_ref.max_divergence()
                    } else {
                        0.0
                    }
                };
                let image: ImageBuffer = ImageBuffer::new(out_w, out_h, buf[..bytes_len].to_vec());
                self.set_rgba_scratch(buf);
                let line: String = format!(
                    "{out_w}x{out_h} · {} · {}x{} Grid · Max |div u| {:.4}",
                    fluid_solver_label(solver),
                    FLUID_VP_MAC_NX,
                    FLUID_VP_MAC_NY,
                    max_div
                );
                (image, line)
            }
        };
        self.set_cached_image(Some(img));
        self.set_telemetry_line(telemetry.clone());
        telemetry
    }

    /// Clones the latest rendered fluid `ImageBuffer` if present.
    ///
    /// # Returns
    ///
    /// - `Option<ImageBuffer>` - Cloned shared image handle.
    #[must_use]
    pub(crate) fn image_clone(&self) -> Option<ImageBuffer> {
        let Self { cached_image, .. } = self;
        cached_image.clone()
    }
}

/// Fluent prop builders for `EuvFluidViewport`.
impl EuvFluidViewport {
    /// Binds a controlled fluid solver mode signal synchronized with keyboard `1/2/3`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport descriptor.
    /// - `Signal<EuvFluidSolverKind>` - Controlled fluid solver signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn solver_sig(mut self, solver_sig: Signal<EuvFluidSolverKind>) -> Self {
        self.set_solver_sig(Some(solver_sig));
        self
    }

    /// Binds a controlled ocean preset signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport descriptor.
    /// - `Signal<OceanPreset>` - Controlled ocean preset signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn ocean_preset_sig(mut self, ocean_preset_sig: Signal<OceanPreset>) -> Self {
        self.set_ocean_preset_sig(Some(ocean_preset_sig));
        self
    }

    /// Binds a controlled fullscreen signal synchronized with `EuvGameViewportFrame` and keyboard `F`/`Esc`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport descriptor.
    /// - `Signal<bool>` - Controlled fullscreen toggle signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn fullscreen_sig(mut self, fullscreen_sig: Signal<bool>) -> Self {
        self.set_fullscreen_sig(Some(fullscreen_sig));
        self
    }

    /// Binds an optional output telemetry string signal updated after simulation steps.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport descriptor.
    /// - `Signal<String>` - Output telemetry string signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn status_sig(mut self, status_sig: Signal<String>) -> Self {
        self.set_status_sig(Some(status_sig));
        self
    }
}

/// Component rendering implementation for [`EuvFluidViewport`].
impl EuvFluidViewport {
    /// Renders `EuvFluidViewport` wrapped in `EuvGameViewportFrame` with pointer splash/stir and keyboard controls (`1/2/3`, `Space`, `R`, `F`/`Esc`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Fluid viewport descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted viewport frame root handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let opt_style: Option<Style> = self.get_style();
        let initial_solver: EuvFluidSolverKind = self.get_solver();
        let raw_aspect: f32 = self.get_aspect_ratio();
        let aspect_val: f32 = if raw_aspect.is_finite() && raw_aspect > 0.1 {
            raw_aspect
        } else {
            FLUID_VP_DEFAULT_ASPECT
        };
        let raw_min_h: f32 = self.get_min_height();
        let min_h_val: f32 = if raw_min_h.is_finite() && raw_min_h > 32.0 {
            raw_min_h
        } else {
            FLUID_VP_DEFAULT_MIN_HEIGHT
        };
        let Self {
            solver_sig,
            ocean_preset_sig,
            fullscreen_sig,
            status_sig,
            title,
            ..
        } = self;
        let active_solver: Signal<EuvFluidSolverKind> =
            solver_sig.unwrap_or_else(|| Signal::new(initial_solver));
        let active_ocean: Signal<OceanPreset> =
            ocean_preset_sig.unwrap_or_else(|| Signal::new(OceanPreset::CoastalSwell));
        let active_fs: Signal<bool> = fullscreen_sig.unwrap_or_else(|| Signal::new(false));
        let active_status: Signal<String> =
            status_sig.unwrap_or_else(|| Signal::new(String::new()));
        let stage_title: String = if title.trim().is_empty() {
            FLUID_VP_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let init_solver: EuvFluidSolverKind = active_solver.get_untracked();
        let init_ocean: OceanPreset = active_ocean.get_untracked();
        let runtime_init: FluidViewportRuntime =
            FluidViewportRuntime::initialize(init_solver, init_ocean);
        let init_telemetry: String = runtime_init.get_telemetry_line().clone();
        let _: bool = active_status.set_if_changed(init_telemetry);
        let runtime: Rc<RefCell<FluidViewportRuntime>> = Rc::new(RefCell::new(runtime_init));
        let canvas_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Interact::Cursor(CursorIcon::Crosshair)
            Interact::StopScroll(Toggle::On)
        };
        let rt_paint: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let paint_fluid = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_scale: f32 = display_list.get_scale_factor().clamp(0.5, 4.0);
            let is_fs: bool = active_fs.get_untracked();
            let mut synced_status: Option<String> = None;
            let snapshot: Option<(ImageBuffer, String)> = rt_paint.try_borrow_mut().ok().and_then(
                |mut guard: RefMut<'_, FluidViewportRuntime>| {
                    guard.set_last_bounds(bounds);
                    synced_status = guard.sync_viewport_resolution(bounds, live_scale, is_fs);
                    let img: ImageBuffer = guard.image_clone()?;
                    let hud: String = guard.get_telemetry_line().clone();
                    Some((img, hud))
                },
            );
            if let Some(fresh_status) = synced_status {
                let _: bool = active_status.set_if_changed(fresh_status);
            }
            if let Some((img, hud)) = snapshot {
                display_list.push(DrawCommand::Image {
                    rect: bounds,
                    buffer: img,
                    radius: CornerRadius::all(0.0),
                    opacity: 1.0,
                });
                paint_raytrace_canvas_hud(display_list, bounds, hud.as_str(), FLUID_VP_KEYS_HINT);
            }
        };
        let mut canvas_node: NodeId = NodeId::default();
        let stage_canvas: NodeId = view! {
            canvas {
                node_ref: canvas_node
                style: canvas_style
                focusable: true
                role: A11yRole::Canvas
                a11y_label: FLUID_VP_CANVAS_A11Y.to_string()
                painter: paint_fluid
            }
        };
        let rt_down: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let scene_down: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_down(canvas_node, move |ev: &Event| {
            let _: Vec<(EventHandler, Event)> = scene_down.with_write(
                |tree: &mut SceneTree| tree.update_focus(Some(canvas_node)),
                Vec::new(),
            );
            if let EventKind::PointerDown(pos) = ev.get_kind() {
                let status_opt: Option<String> = rt_down.try_borrow_mut().ok().map(
                    |mut guard: RefMut<'_, FluidViewportRuntime>| {
                        let cur: Point = *pos;
                        let bounds: Rect = guard.get_last_bounds();
                        guard.set_dragging(true);
                        guard.set_last_pointer(cur);
                        let (u, v): (f32, f32) = normalize_fluid_pointer(cur, bounds);
                        guard.interact_at(u, v, 0.12, -0.06)
                    },
                );
                if let Some(st) = status_opt {
                    let _: bool = active_status.set_if_changed(st);
                    scene_down.with_write(
                        |tree: &mut SceneTree| {
                            tree.mark_dirty(canvas_node, DIRTY_PAINT);
                            Context::notify_frame_needed();
                        },
                        (),
                    );
                }
            }
        });
        let rt_move: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let scene_move: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_move(canvas_node, move |ev: &Event| {
            if let EventKind::PointerMove(pos) = ev.get_kind() {
                let status_opt: Option<String> = rt_move.try_borrow_mut().ok().and_then(
                    |mut guard: RefMut<'_, FluidViewportRuntime>| {
                        if !guard.get_dragging() {
                            return None;
                        }
                        let cur: Point = *pos;
                        let prev: Point = guard.get_last_pointer();
                        let bounds: Rect = guard.get_last_bounds();
                        let dx: f32 = cur.get_x() - prev.get_x();
                        let dy: f32 = cur.get_y() - prev.get_y();
                        if dx.abs() + dy.abs() < 2.0 {
                            return None;
                        }
                        guard.set_last_pointer(cur);
                        let (u, v): (f32, f32) = normalize_fluid_pointer(cur, bounds);
                        let du: f32 = dx / bounds.get_width().max(1.0);
                        let dv: f32 = dy / bounds.get_height().max(1.0);
                        Some(guard.interact_at(u, v, du, dv))
                    },
                );
                if let Some(st) = status_opt {
                    let _: bool = active_status.set_if_changed(st);
                    scene_move.with_write(
                        |tree: &mut SceneTree| {
                            tree.mark_dirty(canvas_node, DIRTY_PAINT);
                            Context::notify_frame_needed();
                        },
                        (),
                    );
                }
            }
        });
        let rt_up: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        ctx.on_pointer_up(canvas_node, move |_: &Event| {
            if let Ok(mut guard) = rt_up.try_borrow_mut() {
                guard.set_dragging(false);
            }
        });
        let rt_cancel: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        ctx.on_pointer_cancel(canvas_node, move |_: &Event| {
            if let Ok(mut guard) = rt_cancel.try_borrow_mut() {
                guard.set_dragging(false);
            }
        });
        let rt_key: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let scene_key: SceneHandle = ctx.get_scene().clone();
        ctx.on_key(canvas_node, move |ev: &Event| {
            let EventKind::KeyDown(code, _) = ev.get_kind() else {
                return;
            };
            match code {
                KeyCode::Character('1') => {
                    let _: bool = active_solver.set_if_changed(EuvFluidSolverKind::OceanBuoyancy);
                }
                KeyCode::Character('2') => {
                    let _: bool = active_solver.set_if_changed(EuvFluidSolverKind::SphLiquid);
                }
                KeyCode::Character('3') => {
                    let _: bool = active_solver.set_if_changed(EuvFluidSolverKind::MacDye);
                }
                KeyCode::Space => {
                    let next_status: Option<String> = rt_key.try_borrow_mut().ok().map(
                        |mut guard: RefMut<'_, FluidViewportRuntime>| guard.pulse_active_solver(),
                    );
                    if let Some(st) = next_status {
                        let _: bool = active_status.set_if_changed(st);
                        scene_key.with_write(
                            |tree: &mut SceneTree| {
                                tree.mark_dirty(canvas_node, DIRTY_PAINT);
                                Context::notify_frame_needed();
                            },
                            (),
                        );
                    }
                }
                KeyCode::Character('r') | KeyCode::Character('R') => {
                    let next_status: Option<String> = rt_key.try_borrow_mut().ok().map(
                        |mut guard: RefMut<'_, FluidViewportRuntime>| guard.reset_active_solver(),
                    );
                    if let Some(st) = next_status {
                        let _: bool = active_status.set_if_changed(st);
                        scene_key.with_write(
                            |tree: &mut SceneTree| {
                                tree.mark_dirty(canvas_node, DIRTY_PAINT);
                                Context::notify_frame_needed();
                            },
                            (),
                        );
                    }
                }
                KeyCode::Character('f') | KeyCode::Character('F') => {
                    let next_fs: bool = !active_fs.get_untracked();
                    let _: bool = active_fs.set_if_changed(next_fs);
                }
                KeyCode::Escape if active_fs.get_untracked() => {
                    let _: bool = active_fs.set_if_changed(false);
                }
                _ => {}
            }
        });
        let frame_node: NodeId = EuvGameViewportFrame::new(stage_canvas, base_tokens)
            .aspect_ratio(aspect_val)
            .min_height(min_h_val)
            .fullscreen_sig(active_fs)
            .title(stage_title)
            .style(opt_style)
            .mount();
        let rt_sync: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let scene_sync: SceneHandle = ctx.get_scene().clone();
        let prev_solver_cell: Cell<EuvFluidSolverKind> = Cell::new(init_solver);
        let prev_ocean_cell: Cell<OceanPreset> = Cell::new(init_ocean);
        let prev_fs_cell: Cell<bool> = Cell::new(active_fs.get_untracked());
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let s: EuvFluidSolverKind = active_solver.get();
                let o: OceanPreset = active_ocean.get();
                let fs: bool = active_fs.get();
                let solver_changed: bool = prev_solver_cell.replace(s) != s;
                let ocean_changed: bool = prev_ocean_cell.replace(o) != o;
                let fs_changed: bool = prev_fs_cell.replace(fs) != fs;
                if !solver_changed && !ocean_changed && !fs_changed {
                    return;
                }
                if !solver_changed && !ocean_changed && fs_changed {
                    scene_sync.with_write(
                        |tree: &mut SceneTree| {
                            tree.mark_dirty(canvas_node, DIRTY_PAINT);
                            Context::notify_frame_needed();
                        },
                        (),
                    );
                    return;
                }
                let next_status: Option<String> = rt_sync.try_borrow_mut().ok().map(
                    |mut guard: RefMut<'_, FluidViewportRuntime>| {
                        if solver_changed {
                            guard.set_solver(s);
                        }
                        if ocean_changed {
                            let _: String = guard.apply_ocean_preset(o);
                        }
                        guard.refresh_frame()
                    },
                );
                if let Some(st) = next_status {
                    let _: bool = active_status.set_if_changed(st);
                    scene_sync.with_write(
                        |tree: &mut SceneTree| {
                            tree.mark_dirty(canvas_node, DIRTY_PAINT);
                            Context::notify_frame_needed();
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(frame_node, sync_scope);
            },
            (),
        );
        frame_node
    }
}
