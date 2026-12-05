use super::*;

/// Simulation initialization, interaction, and rasterization helpers for `FluidViewportRuntime`.
impl FluidViewportRuntime {
    /// Creates an initialized `FluidViewportRuntime` with vivid settled initial states across Ocean, SPH, and MAC solvers.
    ///
    /// # Arguments
    ///
    /// - `EuvFluidSolverKind` - Initial active solver mode.
    /// - `OceanPreset` - Initial ocean sea-state preset.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-render multi-solver fluid runtime.
    #[must_use]
    pub(crate) fn initialize(solver: EuvFluidSolverKind, ocean_preset: OceanPreset) -> Self {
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
        let mut sph: SphLiquidSolver3D =
            SphLiquidSolver3D::from_config(SphSolverConfig::default_2d());
        let _: usize =
            sph.spawn_box_block(Vec3::new(-0.9, 0.15, 0.0), Vec3::new(0.55, 1.25, 0.0), 0.09);
        for _ in 0..10usize {
            sph.step(FLUID_VP_STEP_DT);
        }
        let mut mac: MacFluidGrid2D = MacFluidGrid2D::from_config(
            FLUID_VP_MAC_NX,
            FLUID_VP_MAC_NY,
            MacFluidConfig::default(),
        );
        mac.set_solid_circle(
            (FLUID_VP_MAC_NX as f32) * 0.5,
            (FLUID_VP_MAC_NY as f32) * 0.5,
            4.5,
            true,
        );
        mac.inject_source(
            Vec2::new(12.0, (FLUID_VP_MAC_NY as f32) * 0.5),
            5.0,
            Vec2::new(22.0, 2.5),
            3.2,
            18.0,
        );
        mac.inject_source(
            Vec2::new(
                (FLUID_VP_MAC_NX as f32) - 12.0,
                (FLUID_VP_MAC_NY as f32) * 0.5,
            ),
            5.0,
            Vec2::new(-22.0, -2.5),
            2.8,
            6.0,
        );
        for _ in 0..8usize {
            mac.step(FLUID_VP_STEP_DT);
        }
        let max_bytes: usize = (FLUID_VP_OCEAN_W as usize) * (FLUID_VP_OCEAN_H as usize) * 4;
        let mut runtime: Self = Self {
            solver,
            ocean_preset,
            ocean,
            hull,
            wake,
            sph,
            mesher: LiquidSurfaceMesher::default(),
            mac,
            rgba_scratch: vec![0; max_bytes],
            cached_image: None,
            telemetry_line: String::new(),
            dragging: false,
            last_pointer: Point::default(),
            last_bounds: Rect::new(0.0, 0.0, 320.0, 180.0),
        };
        let _: String = runtime.refresh_frame();
        runtime
    }

    /// Resets the currently active fluid solver and refreshes the cached preview image.
    ///
    /// # Returns
    ///
    /// - `String` - Updated HUD telemetry string.
    pub(crate) fn reset_active_solver(&mut self) -> String {
        let solver: EuvFluidSolverKind = self.get_solver();
        let preset: OceanPreset = self.get_ocean_preset();
        let fresh: Self = Self::initialize(solver, preset);
        match solver {
            EuvFluidSolverKind::OceanBuoyancy => {
                self.set_ocean(fresh.get_ocean().clone());
                self.set_hull(fresh.get_hull().clone());
                self.set_wake(fresh.get_wake().clone());
            }
            EuvFluidSolverKind::SphLiquid => {
                self.set_sph(fresh.get_sph().clone());
            }
            EuvFluidSolverKind::MacDye => {
                self.set_mac(fresh.get_mac().clone());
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
                self.get_mut_wake().inject_splash(0.0, 0.0, 1.4, 0.9);
                for _ in 0..5usize {
                    self.get_mut_ocean().step(FLUID_VP_STEP_DT);
                    let ocean_snap: OceanSurface3D = self.get_ocean().clone();
                    self.get_mut_hull()
                        .step_on_ocean(&ocean_snap, FLUID_VP_STEP_DT);
                    self.get_mut_wake().step(FLUID_VP_STEP_DT);
                }
            }
            EuvFluidSolverKind::SphLiquid => {
                let _: usize =
                    self.get_mut_sph()
                        .spawn_sphere_cluster(Vec3::new(0.0, 1.5, 0.0), 0.32, 0.09);
                for _ in 0..6usize {
                    self.get_mut_sph().step(FLUID_VP_STEP_DT);
                }
            }
            EuvFluidSolverKind::MacDye => {
                self.get_mut_mac().inject_source(
                    Vec2::new(10.0, (FLUID_VP_MAC_NY as f32) * 0.45),
                    5.5,
                    Vec2::new(26.0, 5.0),
                    4.0,
                    22.0,
                );
                self.get_mut_mac().inject_source(
                    Vec2::new(
                        (FLUID_VP_MAC_NX as f32) - 10.0,
                        (FLUID_VP_MAC_NY as f32) * 0.55,
                    ),
                    5.5,
                    Vec2::new(-26.0, -5.0),
                    3.6,
                    12.0,
                );
                for _ in 0..5usize {
                    self.get_mut_mac().step(FLUID_VP_STEP_DT);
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
                self.get_mut_wake().inject_splash(wx, wz, 0.9, 0.65);
                for _ in 0..3usize {
                    self.get_mut_ocean().step(FLUID_VP_STEP_DT);
                    let ocean_snap: OceanSurface3D = self.get_ocean().clone();
                    self.get_mut_hull()
                        .step_on_ocean(&ocean_snap, FLUID_VP_STEP_DT);
                    self.get_mut_wake().step(FLUID_VP_STEP_DT);
                }
            }
            EuvFluidSolverKind::SphLiquid => {
                let sx: f32 = (u - 0.5) * 2.8;
                let sy: f32 = ((1.0 - v) * 2.0).clamp(0.15, 1.9);
                let _: bool = self.get_mut_sph().spawn_particle(
                    Vec3::new(sx, sy, 0.0),
                    Vec3::new(du * 12.0, -dv * 12.0, 0.0),
                );
                for _ in 0..3usize {
                    self.get_mut_sph().step(FLUID_VP_STEP_DT);
                }
            }
            EuvFluidSolverKind::MacDye => {
                let gx: f32 = u * (FLUID_VP_MAC_NX as f32);
                let gy: f32 = v * (FLUID_VP_MAC_NY as f32);
                let vel: Vec2 = Vec2::new(
                    (du * 95.0).clamp(-35.0, 35.0),
                    (dv * 95.0).clamp(-35.0, 35.0),
                );
                self.get_mut_mac()
                    .inject_source(Vec2::new(gx, gy), 4.2, vel, 3.2, 16.0);
                for _ in 0..3usize {
                    self.get_mut_mac().step(FLUID_VP_STEP_DT);
                }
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
        let (img, telemetry): (ImageBuffer, String) = match solver {
            EuvFluidSolverKind::OceanBuoyancy => {
                let bytes_len: usize =
                    (FLUID_VP_OCEAN_W as usize) * (FLUID_VP_OCEAN_H as usize) * 4;
                let mut buf: Vec<u8> = take(self.get_mut_rgba_scratch());
                if buf.len() < bytes_len {
                    buf.resize(bytes_len, 255);
                }
                rasterize_ocean_and_wake(
                    self.get_ocean(),
                    self.get_hull(),
                    self.get_wake(),
                    FLUID_VP_OCEAN_W,
                    FLUID_VP_OCEAN_H,
                    &mut buf[..bytes_len],
                );
                let image: ImageBuffer = ImageBuffer::new(
                    FLUID_VP_OCEAN_W,
                    FLUID_VP_OCEAN_H,
                    buf[..bytes_len].to_vec(),
                );
                self.set_rgba_scratch(buf);
                let line: String = format!(
                    "{} · {:?} · Hull Y {:.2}m · Wake E {:.2}",
                    fluid_solver_label(solver),
                    self.get_ocean_preset(),
                    self.get_hull().get_position().get_y(),
                    self.get_wake().total_wave_energy()
                );
                (image, line)
            }
            EuvFluidSolverKind::SphLiquid => {
                let bytes_len: usize = (FLUID_VP_SPH_W as usize) * (FLUID_VP_SPH_H as usize) * 4;
                let mut buf: Vec<u8> = take(self.get_mut_rgba_scratch());
                if buf.len() < bytes_len {
                    buf.resize(bytes_len, 255);
                }
                let mut desc: LiquidRaster2DDesc = LiquidRaster2DDesc::default();
                desc.set_width(FLUID_VP_SPH_W as usize);
                desc.set_height(FLUID_VP_SPH_H as usize);
                desc.set_world_min(Vec2::new(-1.6, 0.0));
                desc.set_world_max(Vec2::new(1.6, 2.0));
                let sph_snap: SphLiquidSolver3D = self.get_sph().clone();
                self.get_mut_mesher().rasterize_2d_from_solver(
                    &sph_snap,
                    &desc,
                    &mut buf[..bytes_len],
                );
                let image: ImageBuffer =
                    ImageBuffer::new(FLUID_VP_SPH_W, FLUID_VP_SPH_H, buf[..bytes_len].to_vec());
                self.set_rgba_scratch(buf);
                let stats: SphSolverStats = self.get_sph().stats();
                let line: String = format!(
                    "{} · {} particles · KE {:.2} J",
                    fluid_solver_label(solver),
                    stats.get_particle_count(),
                    stats.get_kinetic_energy()
                );
                (image, line)
            }
            EuvFluidSolverKind::MacDye => {
                let bytes_len: usize = FLUID_VP_MAC_NX * FLUID_VP_MAC_NY * 4;
                let mut buf: Vec<u8> = take(self.get_mut_rgba_scratch());
                if buf.len() < bytes_len {
                    buf.resize(bytes_len, 255);
                }
                self.get_mac().render_dye_rgba8(&mut buf[..bytes_len]);
                let image: ImageBuffer = ImageBuffer::new(
                    FLUID_VP_MAC_NX as u32,
                    FLUID_VP_MAC_NY as u32,
                    buf[..bytes_len].to_vec(),
                );
                self.set_rgba_scratch(buf);
                let line: String = format!(
                    "{} · {}x{} Grid · Max |div u| {:.4}",
                    fluid_solver_label(solver),
                    FLUID_VP_MAC_NX,
                    FLUID_VP_MAC_NY,
                    self.get_mac().max_divergence()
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

/// Declarative `#[component]` implementation for `EuvFluidViewport`.
#[component]
/// Inherent implementation of [`EuvFluidViewport`].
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
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let opt_style: Option<Style> = self.get_style();
        let initial_solver: EuvFluidSolverKind = self.get_solver();
        let aspect_val: f32 = self.get_aspect_ratio();
        let min_h_val: f32 = self.get_min_height();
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
            Width(Length::Percent(100.0))
            Height(Length::Percent(100.0))
            CursorIcon::Crosshair
        };
        let rt_paint: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let paint_fluid = move |bounds: Rect, display_list: &mut DisplayList| {
            let snapshot: Option<(ImageBuffer, String)> = rt_paint.try_borrow_mut().ok().and_then(
                |mut guard: RefMut<'_, FluidViewportRuntime>| {
                    guard.set_last_bounds(bounds);
                    let img: ImageBuffer = guard.image_clone()?;
                    let hud: String = guard.get_telemetry_line().clone();
                    Some((img, hud))
                },
            );
            if let Some((img, hud)) = snapshot {
                display_list.push(DrawCommand::Image {
                    rect: bounds,
                    buffer: img,
                    radius: CornerRadius::all(0.0),
                });
                paint_raytrace_canvas_hud(display_list, bounds, hud.as_str(), FLUID_VP_KEYS_HINT);
            }
        };
        let mut canvas_node: NodeId = NodeId::default();
        let stage_canvas: NodeId = view! {
            canvas {
                node_ref: canvas_node
                style: canvas_style
                role: A11yRole::Canvas
                a11y_label: FLUID_VP_CANVAS_A11Y.to_string()
                painter: paint_fluid
            }
        };
        let rt_down: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let scene_down: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_down(canvas_node, move |ev: &UiEvent| {
            if let UiEventKind::PointerDown(pos) = ev.get_kind() {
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
                            notify_frame_needed();
                        },
                        (),
                    );
                }
            }
        });
        let rt_move: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let scene_move: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_move(canvas_node, move |ev: &UiEvent| {
            if let UiEventKind::PointerMove(pos) = ev.get_kind() {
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
                            notify_frame_needed();
                        },
                        (),
                    );
                }
            }
        });
        let rt_up: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        ctx.on_pointer_up(canvas_node, move |_: &UiEvent| {
            if let Ok(mut guard) = rt_up.try_borrow_mut() {
                guard.set_dragging(false);
            }
        });
        let rt_key: Rc<RefCell<FluidViewportRuntime>> = Rc::clone(&runtime);
        let scene_key: SceneHandle = ctx.get_scene().clone();
        ctx.on_key(canvas_node, move |ev: &UiEvent| {
            let UiEventKind::KeyDown(code, _) = ev.get_kind() else {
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
                                notify_frame_needed();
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
                                notify_frame_needed();
                            },
                            (),
                        );
                    }
                }
                KeyCode::Character('f') | KeyCode::Character('F') => {
                    let next_fs: bool = !active_fs.get_untracked();
                    let _: bool = active_fs.set_if_changed(next_fs);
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
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let s: EuvFluidSolverKind = active_solver.get();
                let o: OceanPreset = active_ocean.get();
                let solver_changed: bool = prev_solver_cell.replace(s) != s;
                let ocean_changed: bool = prev_ocean_cell.replace(o) != o;
                if !solver_changed && !ocean_changed {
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
                            notify_frame_needed();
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
