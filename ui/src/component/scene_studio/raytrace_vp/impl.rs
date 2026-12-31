use super::*;

/// Runtime initialization, camera orbiting, and rendering helpers for `RaytraceViewportRuntime`.
impl RaytraceViewportRuntime {
    /// Creates a new `RaytraceViewportRuntime` and immediately renders an initial crisp pass for `preset`.
    ///
    /// # Arguments
    ///
    /// - `EuvRaytracePreset` - Initial built-in scene preset.
    /// - `RtIntegratorMode` - Initial ray-tracing integrator mode.
    /// - `bool` - Whether SVGF spatial denoising is initially enabled.
    /// - `u32` - Framebuffer width in pixels.
    /// - `u32` - Framebuffer height in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized runtime with its first RGBA8 frame populated.
    #[must_use]
    pub(crate) fn initialize(
        preset: EuvRaytracePreset,
        integrator: RtIntegratorMode,
        denoiser: bool,
        width: u32,
        height: u32,
    ) -> Self {
        let auto_res: bool = width == 0
            || height == 0
            || (width == RT_VP_DEFAULT_RENDER_W && height == RT_VP_DEFAULT_RENDER_H);
        let eff_w: u32 = if width == 0 {
            RT_VP_DEFAULT_RENDER_W
        } else {
            width
        };
        let eff_h: u32 = if height == 0 {
            RT_VP_DEFAULT_RENDER_H
        } else {
            height
        };
        let safe_w: u32 = eff_w.clamp(RT_VP_MIN_CUSTOM_W, RT_VP_MAX_CUSTOM_W);
        let safe_h: u32 = eff_h.clamp(RT_VP_MIN_CUSTOM_H, RT_VP_MAX_CUSTOM_H);
        let aspect: f32 = (safe_w as f32) / (safe_h as f32);
        let (_, yaw, pitch, dist, _): (Vec3, f32, f32, f32, f32) = default_raytrace_orbit(preset);
        let mut svgf: SvgfConfig = SvgfConfig::default();
        svgf.set_demodulate_albedo(true);
        let mut cfg: RaytraceConfig = RaytraceConfig::new(safe_w, safe_h);
        let _: &mut RaytraceConfig = cfg
            .set_tile_size(RT_VP_TILE_SIZE)
            .set_integrator(integrator)
            .set_svgf(svgf)
            .set_enable_denoiser(denoiser);
        let mut runtime: Self = Self {
            session: RaytraceSession::new(cfg),
            scene: build_raytrace_preset_scene(preset, aspect, yaw, pitch, dist),
            preset,
            orbit_yaw: yaw,
            orbit_pitch: pitch,
            orbit_distance: dist,
            dragging: false,
            last_pointer: Point::default(),
            auto_resolution: auto_res,
            cached_image: None,
        };
        if !auto_res {
            let _: RaytraceStats = runtime.render_initial_passes();
        }
        runtime
    }

    /// Rebuilds the scene for `preset` and resets orbit camera and progressive accumulation.
    ///
    /// # Arguments
    ///
    /// - `EuvRaytracePreset` - Target scene preset.
    ///
    /// # Returns
    ///
    /// - `RaytraceStats` - Updated telemetry snapshot after the fresh initial pass.
    pub(crate) fn select_preset(&mut self, preset: EuvRaytracePreset) -> RaytraceStats {
        let (_, yaw, pitch, dist, _): (Vec3, f32, f32, f32, f32) = default_raytrace_orbit(preset);
        let cfg: RaytraceConfig = self.get_session().get_config();
        let aspect: f32 = (cfg.get_width() as f32) / (cfg.get_height().max(1) as f32);
        self.set_preset(preset);
        self.set_orbit_yaw(yaw);
        self.set_orbit_pitch(pitch);
        self.set_orbit_distance(dist);
        self.set_scene(build_raytrace_preset_scene(
            preset, aspect, yaw, pitch, dist,
        ));
        self.get_mut_session().reset();
        self.render_initial_passes()
    }

    /// Updates the integrator mode and SVGF denoiser flag, resetting accumulation when either changed.
    ///
    /// # Arguments
    ///
    /// - `RtIntegratorMode` - Desired integrator algorithm.
    /// - `bool` - Desired SVGF denoiser enabled flag.
    ///
    /// # Returns
    ///
    /// - `RaytraceStats` - Updated telemetry snapshot after re-rendering.
    pub(crate) fn apply_mode_and_denoiser(
        &mut self,
        integrator: RtIntegratorMode,
        denoiser: bool,
    ) -> RaytraceStats {
        let mut cfg: RaytraceConfig = self.get_session().get_config();
        let changed: bool =
            cfg.get_integrator() != integrator || cfg.get_enable_denoiser() != denoiser;
        if !changed {
            return self.get_session().get_stats();
        }
        cfg.set_integrator(integrator);
        cfg.set_enable_denoiser(denoiser);
        self.set_session(RaytraceSession::new(cfg));
        self.render_initial_passes()
    }

    /// Dynamically adapts the internal ray-tracing resolution to the live viewport bounds, physical `scale_factor`, and fullscreen state when `auto_resolution` is active, deferring the initial trace until real bounds are known.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Live logical canvas bounds.
    /// - `f32` - Live display `scale_factor`.
    /// - `bool` - Whether the viewport is in fullscreen mode.
    ///
    /// # Returns
    ///
    /// - `Option<RaytraceStats>` - Fresh telemetry whenever an initial or resized trace ran.
    pub(crate) fn sync_viewport_resolution(
        &mut self,
        bounds: Rect,
        scale_factor: f32,
        fullscreen: bool,
    ) -> Option<RaytraceStats> {
        let missing_frame: bool = {
            let Self { cached_image, .. } = self;
            cached_image.is_none()
        };
        if !self.get_auto_resolution() || bounds.get_width() < 32.0 || bounds.get_height() < 32.0 {
            if missing_frame {
                return Some(self.render_initial_passes());
            }
            return None;
        }
        let (target_w, target_h): (u32, u32) =
            compute_raytrace_target_dims(bounds, scale_factor, fullscreen);
        let cfg: RaytraceConfig = self.get_session().get_config();
        if cfg.get_width() == target_w && cfg.get_height() == target_h && !missing_frame {
            return None;
        }
        if cfg.get_width() != target_w || cfg.get_height() != target_h {
            let aspect: f32 = (target_w as f32) / (target_h.max(1) as f32);
            let preset: EuvRaytracePreset = self.get_preset();
            let yaw: f32 = self.get_orbit_yaw();
            let pitch: f32 = self.get_orbit_pitch();
            let dist: f32 = self.get_orbit_distance();
            self.get_mut_session().resize(target_w, target_h);
            update_raytrace_preset_camera(self.get_mut_scene(), preset, aspect, yaw, pitch, dist);
        }
        Some(self.render_initial_passes())
    }

    /// Applies an incremental pointer-drag orbit delta in logical pixels and renders an immediate interactive preview pass without rebuilding the scene BVH.
    ///
    /// # Arguments
    ///
    /// - `f32` - Horizontal pointer delta in logical pixels.
    /// - `f32` - Vertical pointer delta in logical pixels.
    ///
    /// # Returns
    ///
    /// - `RaytraceStats` - Telemetry snapshot after rendering the orbited camera view.
    pub(crate) fn orbit_by(&mut self, delta_x: f32, delta_y: f32) -> RaytraceStats {
        let next_yaw: f32 = self.get_orbit_yaw() - delta_x * RT_VP_ORBIT_YAW_RAD_PER_PX;
        let next_pitch: f32 = (self.get_orbit_pitch() + delta_y * RT_VP_ORBIT_PITCH_RAD_PER_PX)
            .clamp(RT_VP_ORBIT_MIN_PITCH, RT_VP_ORBIT_MAX_PITCH);
        self.set_orbit_yaw(next_yaw);
        self.set_orbit_pitch(next_pitch);
        let mut cfg: RaytraceConfig = self.get_session().get_config();
        let aspect: f32 = (cfg.get_width() as f32) / (cfg.get_height().max(1) as f32);
        let preset: EuvRaytracePreset = self.get_preset();
        let dist: f32 = self.get_orbit_distance();
        update_raytrace_preset_camera(
            self.get_mut_scene(),
            preset,
            aspect,
            next_yaw,
            next_pitch,
            dist,
        );
        let mut svgf: SvgfConfig = cfg.get_svgf();
        svgf.set_iterations(RT_VP_INTERACTIVE_SVGF_ITERS);
        cfg.set_svgf(svgf);
        self.get_mut_session().set_config(cfg);
        self.get_mut_session().reset();
        self.render_pass()
    }

    /// Completes an interactive orbit drag by restoring full settled SVGF quality and refining the camera view up to `RT_VP_INITIAL_SAMPLES`.
    ///
    /// # Returns
    ///
    /// - `Option<RaytraceStats>` - Updated telemetry if additional anti-aliased samples were rendered.
    pub(crate) fn finish_orbit_and_refine(&mut self) -> Option<RaytraceStats> {
        let mut cfg: RaytraceConfig = self.get_session().get_config();
        let mut svgf: SvgfConfig = cfg.get_svgf();
        svgf.set_iterations(RT_VP_SETTLED_SVGF_ITERS);
        cfg.set_svgf(svgf);
        self.get_mut_session().set_config(cfg);
        let completed: u32 = self.get_session().get_stats().get_completed_passes();
        if completed >= RT_VP_INITIAL_SAMPLES {
            return Some(self.render_pass());
        }
        let needed: u32 = RT_VP_INITIAL_SAMPLES.saturating_sub(completed);
        Some(self.render_samples_batch(needed))
    }

    /// Accumulates additional jittered progressive passes up to `RT_VP_MAX_SPP` and refreshes `cached_image`.
    ///
    /// # Returns
    ///
    /// - `Option<RaytraceStats>` - Updated telemetry if convergence had not yet reached `RT_VP_MAX_SPP`.
    pub(crate) fn refine_progressive(&mut self) -> Option<RaytraceStats> {
        let completed: u32 = self.get_session().get_stats().get_completed_passes();
        if completed >= RT_VP_MAX_SPP {
            return None;
        }
        let remaining: u32 = RT_VP_MAX_SPP.saturating_sub(completed);
        let batch: u32 = remaining.min(RT_VP_REFINE_STEP_SAMPLES);
        Some(self.render_samples_batch(batch))
    }

    /// Renders a crystal-clear denoised initial ReactiveRuntime::batch (`RT_VP_INITIAL_SAMPLES`) for Frame 0 or camera/preset resets.
    ///
    /// # Returns
    ///
    /// - `RaytraceStats` - Telemetry reported by `RaytraceSession::render_samples`.
    pub(crate) fn render_initial_passes(&mut self) -> RaytraceStats {
        self.render_samples_batch(RT_VP_INITIAL_SAMPLES)
    }

    /// Renders `samples` anti-aliased jittered passes with a single SVGF denoise + AgX tonemap and refreshes `cached_image`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Number of jittered full-frame samples to accumulate (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `RaytraceStats` - Updated telemetry snapshot.
    pub(crate) fn render_samples_batch(&mut self, samples: u32) -> RaytraceStats {
        let Self {
            session,
            scene,
            cached_image,
            ..
        } = self;
        let stats: RaytraceStats = session.render_samples(scene, samples.max(1));
        let cfg: RaytraceConfig = session.get_config();
        let pixels: Vec<u8> = session.rgba8_slice().to_vec();
        *cached_image = Some(ImageBuffer::new(cfg.get_width(), cfg.get_height(), pixels));
        stats
    }

    /// Renders one full progressive sample pass and refreshes the cached `ImageBuffer`.
    ///
    /// # Returns
    ///
    /// - `RaytraceStats` - Telemetry reported by `RaytraceSession::render_full_pass`.
    pub(crate) fn render_pass(&mut self) -> RaytraceStats {
        self.render_samples_batch(1)
    }

    /// Clones the latest rendered `ImageBuffer` if available.
    ///
    /// # Returns
    ///
    /// - `Option<ImageBuffer>` - Cloned zero-copy shared image handle.
    #[must_use]
    pub(crate) fn image_clone(&self) -> Option<ImageBuffer> {
        let Self { cached_image, .. } = self;
        cached_image.clone()
    }
}

/// Fluent prop builders for `EuvRaytraceViewport`.
impl EuvRaytraceViewport {
    /// Binds a controlled scene preset signal synchronized with keyboard `1/2/3`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport descriptor.
    /// - `Signal<EuvRaytracePreset>` - Controlled scene preset signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn preset_sig(mut self, preset_sig: Signal<EuvRaytracePreset>) -> Self {
        self.set_preset_sig(Some(preset_sig));
        self
    }

    /// Binds a controlled integrator mode signal synchronized with keyboard `M`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport descriptor.
    /// - `Signal<RtIntegratorMode>` - Controlled integrator mode signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn integrator_sig(mut self, integrator_sig: Signal<RtIntegratorMode>) -> Self {
        self.set_integrator_sig(Some(integrator_sig));
        self
    }

    /// Binds a controlled SVGF denoiser toggle signal synchronized with keyboard `D`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport descriptor.
    /// - `Signal<bool>` - Controlled denoiser toggle signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn denoiser_sig(mut self, denoiser_sig: Signal<bool>) -> Self {
        self.set_denoiser_sig(Some(denoiser_sig));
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

    /// Binds an optional reactive telemetry output signal populated after each render pass.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport descriptor.
    /// - `Signal<RaytraceStats>` - Output telemetry signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn stats_sig(mut self, stats_sig: Signal<RaytraceStats>) -> Self {
        self.set_stats_sig(Some(stats_sig));
        self
    }
}

/// Component rendering implementation for [`EuvRaytraceViewport`].
impl EuvRaytraceViewport {
    /// Renders `EuvRaytraceViewport` wrapped in `EuvGameViewportFrame` with pointer-drag orbiting and keyboard shortcuts (`1/2/3`, `M`, `D`, `R`, `F`/`Esc`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Raytrace viewport descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted viewport frame root handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let initial_preset: EuvRaytracePreset = self.get_preset();
        let render_w: u32 = self.get_render_width();
        let render_h: u32 = self.get_render_height();
        let raw_aspect: f32 = self.get_aspect_ratio();
        let aspect_val: f32 = if raw_aspect.is_finite() && raw_aspect > 0.1 {
            raw_aspect
        } else {
            RT_VP_DEFAULT_ASPECT
        };
        let raw_min_h: f32 = self.get_min_height();
        let min_h_val: f32 = if raw_min_h.is_finite() && raw_min_h > 32.0 {
            raw_min_h
        } else {
            RT_VP_DEFAULT_MIN_HEIGHT
        };
        let Self {
            preset_sig,
            integrator_sig,
            denoiser_sig,
            fullscreen_sig,
            stats_sig,
            title,
            ..
        } = self;
        let active_preset: Signal<EuvRaytracePreset> =
            preset_sig.unwrap_or_else(|| Signal::new(initial_preset));
        let active_mode: Signal<RtIntegratorMode> =
            integrator_sig.unwrap_or_else(|| Signal::new(RtIntegratorMode::PathTrace));
        let active_denoiser: Signal<bool> = denoiser_sig.unwrap_or_else(|| Signal::new(true));
        let active_fs: Signal<bool> = fullscreen_sig.unwrap_or_else(|| Signal::new(false));
        let active_stats: Signal<RaytraceStats> =
            stats_sig.unwrap_or_else(|| Signal::new(RaytraceStats::default()));
        let stage_title: String = if title.trim().is_empty() {
            RT_VP_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let init_preset: EuvRaytracePreset = active_preset.get_untracked();
        let init_mode: RtIntegratorMode = active_mode.get_untracked();
        let init_denoise: bool = active_denoiser.get_untracked();
        let runtime_init: RaytraceViewportRuntime = RaytraceViewportRuntime::initialize(
            init_preset,
            init_mode,
            init_denoise,
            render_w,
            render_h,
        );
        let init_stats: RaytraceStats = runtime_init.get_session().get_stats();
        let _: bool = active_stats.set_if_changed(init_stats);
        let runtime: Rc<RefCell<RaytraceViewportRuntime>> = Rc::new(RefCell::new(runtime_init));
        let canvas_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Interact::Cursor(CursorIcon::Grab)
                Interact::StopScroll(Toggle::On)
            },
        );
        let rt_paint: Rc<RefCell<RaytraceViewportRuntime>> = Rc::clone(&runtime);
        let paint_rt = move |bounds: Rect, canvas_dl: &mut DisplayList| {
            let live_scale: f32 = canvas_dl.get_scale_factor().clamp(0.5, 4.0);
            let is_fs: bool = active_fs.get_untracked();
            let mut snapshot: Option<(ImageBuffer, String)> = None;
            let mut synced_stats: Option<RaytraceStats> = None;
            if let Ok(mut guard) = rt_paint.try_borrow_mut() {
                synced_stats = guard.sync_viewport_resolution(bounds, live_scale, is_fs);
                if let Some(img) = guard.image_clone() {
                    let cfg: RaytraceConfig = guard.get_session().get_config();
                    let hud_base: String = format_raytrace_hud_line(
                        guard.get_preset(),
                        cfg.get_integrator(),
                        cfg.get_enable_denoiser(),
                        guard.get_session().get_stats(),
                    );
                    let hud: String =
                        format!("{}x{} · {hud_base}", img.get_width(), img.get_height());
                    snapshot = Some((img, hud));
                }
            }
            if let Some(fresh_stats) = synced_stats {
                let _: bool = active_stats.set_if_changed(fresh_stats);
            }
            if let Some((img, hud)) = snapshot {
                canvas_dl.push(DrawCommand::Image {
                    rect: bounds,
                    buffer: img,
                    radius: CornerRadius::all(0.0),
                    opacity: 1.0,
                });
                paint_raytrace_canvas_hud(canvas_dl, bounds, hud.as_str(), RT_VP_KEYS_HINT);
            }
        };
        let mut canvas_node: NodeId = NodeId::default();
        let stage_canvas: NodeId = view! {
            canvas {
                node_ref: canvas_node
                style: canvas_style
                focusable: true
                role: A11yRole::Canvas
                a11y_label: RT_VP_CANVAS_A11Y.to_string()
                painter: paint_rt
            }
        };
        let rt_down: Rc<RefCell<RaytraceViewportRuntime>> = Rc::clone(&runtime);
        let scene_down: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_pointer_down(canvas_node, move |ev: &Event| {
            let _: Vec<(EventHandler, Event)> = scene_down.with_write(
                |tree: &mut SceneTree| tree.update_focus(Some(canvas_node)),
                Vec::new(),
            );
            if let EventKind::PointerDown(pos) = ev.get_kind()
                && let Ok(mut guard) = rt_down.try_borrow_mut()
            {
                guard.set_dragging(true);
                guard.set_last_pointer(*pos);
            }
        });
        let rt_move: Rc<RefCell<RaytraceViewportRuntime>> = Rc::clone(&runtime);
        let scene_move: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_pointer_move(canvas_node, move |ev: &Event| {
            if let EventKind::PointerMove(pos) = ev.get_kind() {
                let stats_opt: Option<RaytraceStats> = rt_move.try_borrow_mut().ok().and_then(
                    |mut guard: RefMut<'_, RaytraceViewportRuntime>| {
                        if !guard.get_dragging() {
                            return None;
                        }
                        let cur: Point = *pos;
                        let prev: Point = guard.get_last_pointer();
                        let dx: f32 = cur.get_x() - prev.get_x();
                        let dy: f32 = cur.get_y() - prev.get_y();
                        if dx.abs() + dy.abs() < 1.5 {
                            return None;
                        }
                        guard.set_last_pointer(cur);
                        Some(guard.orbit_by(dx, dy))
                    },
                );
                if let Some(next_stats) = stats_opt {
                    let _: bool = active_stats.set_if_changed(next_stats);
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
        let rt_up: Rc<RefCell<RaytraceViewportRuntime>> = Rc::clone(&runtime);
        let scene_up: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_pointer_up(canvas_node, move |_: &Event| {
            let refined_stats: Option<RaytraceStats> = rt_up.try_borrow_mut().ok().and_then(
                |mut guard: RefMut<'_, RaytraceViewportRuntime>| {
                    let was_dragging: bool = guard.get_dragging();
                    guard.set_dragging(false);
                    if was_dragging {
                        guard.finish_orbit_and_refine()
                    } else {
                        None
                    }
                },
            );
            if let Some(st) = refined_stats {
                let _: bool = active_stats.set_if_changed(st);
                scene_up.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(canvas_node, DIRTY_PAINT);
                        Context::notify_frame_needed();
                    },
                    (),
                );
            }
        });
        let rt_cancel: Rc<RefCell<RaytraceViewportRuntime>> = Rc::clone(&runtime);
        ctx.on_pointer_cancel(canvas_node, move |_: &Event| {
            if let Ok(mut guard) = rt_cancel.try_borrow_mut() {
                guard.set_dragging(false);
            }
        });
        let rt_key: Rc<RefCell<RaytraceViewportRuntime>> = Rc::clone(&runtime);
        let scene_key: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_key(canvas_node, move |ev: &Event| {
            let EventKind::KeyDown(code, _) = ev.get_kind() else {
                return;
            };
            match code {
                KeyCode::Character('1') => {
                    let _: bool = active_preset.set_if_changed(EuvRaytracePreset::CornellBox);
                }
                KeyCode::Character('2') => {
                    let _: bool = active_preset.set_if_changed(EuvRaytracePreset::GlassGallery);
                }
                KeyCode::Character('3') => {
                    let _: bool = active_preset.set_if_changed(EuvRaytracePreset::LitOutdoor);
                }
                KeyCode::Character('m') | KeyCode::Character('M') => {
                    let next_m: RtIntegratorMode =
                        next_raytrace_integrator(active_mode.get_untracked());
                    let _: bool = active_mode.set_if_changed(next_m);
                }
                KeyCode::Character('d') | KeyCode::Character('D') => {
                    let next_d: bool = !active_denoiser.get_untracked();
                    let _: bool = active_denoiser.set_if_changed(next_d);
                }
                KeyCode::Space => {
                    let next_stats: Option<RaytraceStats> = rt_key.try_borrow_mut().ok().and_then(
                        |mut guard: RefMut<'_, RaytraceViewportRuntime>| guard.refine_progressive(),
                    );
                    if let Some(st) = next_stats {
                        let _: bool = active_stats.set_if_changed(st);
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
                    let cur_p: EuvRaytracePreset = active_preset.get_untracked();
                    let next_stats: Option<RaytraceStats> = rt_key.try_borrow_mut().ok().map(
                        |mut guard: RefMut<'_, RaytraceViewportRuntime>| guard.select_preset(cur_p),
                    );
                    if let Some(st) = next_stats {
                        let _: bool = active_stats.set_if_changed(st);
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
            .parts(parts.clone())
            .mount();
        let rt_sync: Rc<RefCell<RaytraceViewportRuntime>> = Rc::clone(&runtime);
        let scene_sync: SceneHandle = ctx.get_scene().clone();
        let prev_preset_cell: Cell<EuvRaytracePreset> = Cell::new(init_preset);
        let prev_mode_cell: Cell<RtIntegratorMode> = Cell::new(init_mode);
        let prev_denoise_cell: Cell<bool> = Cell::new(init_denoise);
        let prev_fs_cell: Cell<bool> = Cell::new(active_fs.get_untracked());
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let p: EuvRaytracePreset = active_preset.get();
                let m: RtIntegratorMode = active_mode.get();
                let d: bool = active_denoiser.get();
                let fs: bool = active_fs.get();
                let preset_changed: bool = prev_preset_cell.replace(p) != p;
                let mode_changed: bool = prev_mode_cell.replace(m) != m;
                let denoise_changed: bool = prev_denoise_cell.replace(d) != d;
                let fs_changed: bool = prev_fs_cell.replace(fs) != fs;
                if !preset_changed && !mode_changed && !denoise_changed && !fs_changed {
                    return;
                }
                if !preset_changed && !mode_changed && !denoise_changed && fs_changed {
                    scene_sync.with_write(
                        |tree: &mut SceneTree| {
                            tree.mark_dirty(canvas_node, DIRTY_PAINT);
                            Context::notify_frame_needed();
                        },
                        (),
                    );
                    return;
                }
                let next_stats: Option<RaytraceStats> = rt_sync.try_borrow_mut().ok().map(
                    |mut guard: RefMut<'_, RaytraceViewportRuntime>| {
                        if mode_changed || denoise_changed {
                            let _: RaytraceStats = guard.apply_mode_and_denoiser(m, d);
                        }
                        if preset_changed {
                            guard.select_preset(p)
                        } else {
                            guard.get_session().get_stats()
                        }
                    },
                );
                if let Some(st) = next_stats {
                    let _: bool = active_stats.set_if_changed(st);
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
