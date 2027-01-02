use super::*;

/// Default initialization for `WebPlatform`.
impl Default for WebPlatform {
    /// Creates an empty browser WebAssembly platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized web platform.
    fn default() -> Self {
        web_attach_dark_mode_listener();
        web_attach_viewport_listeners();
        web_attach_system_state_listeners();
        web_attach_audio_unlock_listeners();
        web_attach_pointer_lock_listeners();
        let initial_hidden: bool = web_document_hidden();
        Self {
            next_id: 1,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard_cache: None,
            last_hidden: initial_hidden,
            last_online: web_navigator_online(),
            last_theme: web_system_theme(),
            last_locale: web_navigator_locale(),
            last_safe_area: SafeAreaInsets::default(),
            refresh_rate_hz: FALLBACK_REFRESH_RATE_HZ,
            pump_paused: initial_hidden,
            needs_frame: true,
            raf_scheduled: false,
            raf_handle: 0,
            storage: PlatformStorageHandle::web_local_storage(),
            last_pointer_locked: web_is_pointer_locked(),
        }
    }
}

/// Browser system event injection, demand-driven `rAF`, and `ResizeObserver` helpers for `WebPlatform`.
impl WebPlatform {
    /// Marks the web surface dirty so the demand-driven `requestAnimationFrame` scheduler wakes immediately.
    pub fn request_demand_frame(&mut self) {
        self.set_needs_frame(true);
    }

    /// Marks the web surface idle so `requestAnimationFrame` sleeps at 0 Hz until input, signal, or animation wakes it.
    pub fn mark_frame_idle(&mut self) {
        self.set_needs_frame(false);
        self.set_raf_scheduled(false);
        self.set_raf_handle(0);
        let _: bool = take_frame_needed();
    }

    /// Returns whether a new `requestAnimationFrame` callback should be scheduled right now.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when unpaused, dirty, and no `rAF` callback is already pending.
    #[must_use]
    pub fn should_schedule_raf(&self) -> bool {
        !self.get_pump_paused()
            && (self.get_needs_frame() || is_frame_needed())
            && !self.get_raf_scheduled()
    }

    /// Schedules a demand-driven `window.requestAnimationFrame(callback)` only if dirty and not already armed.
    ///
    /// # Arguments
    ///
    /// - `&Function` - JavaScript `requestAnimationFrame` callback function.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a new `rAF` callback was scheduled.
    pub fn schedule_demand_raf(&mut self, callback: &Function) -> bool {
        if !self.should_schedule_raf() {
            return false;
        }
        if let Some(win) = window()
            && let Ok(handle) = win.request_animation_frame(callback)
        {
            self.set_raf_scheduled(true);
            self.set_raf_handle(handle);
            return true;
        }
        false
    }

    /// Cancels any pending browser `requestAnimationFrame` callback so hidden/idle tabs burn zero CPU.
    pub fn cancel_pending_raf(&mut self) {
        let handle: i32 = self.get_raf_handle();
        if handle != 0 {
            if let Some(win) = window() {
                drop(win.cancel_animation_frame(handle));
            }
            self.set_raf_handle(0);
        }
        self.set_raf_scheduled(false);
    }

    /// Attaches a `ResizeObserver` to the canvas backing `id` so resize events arrive without layout polling.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window handle.
    /// - `&Function` - Callback invoked when the canvas box changes.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `ResizeObserver` was created and attached.
    pub fn attach_resize_observer(&mut self, id: WindowId, callback: &Function) -> bool {
        let Some(rec) = self.get_mut_windows().get_mut(&id) else {
            return false;
        };
        let WebWindowRecord {
            canvas,
            resize_observer,
            ..
        } = rec;
        if let Some(prev) = resize_observer.take() {
            web_disconnect_resize_observer(&prev);
        }
        if let Some(el) = canvas.as_ref()
            && let Some(obs) = web_attach_resize_observer(el, callback)
        {
            *resize_observer = Some(obs);
            return true;
        }
        false
    }

    /// Returns the active browser graphics context tier (`WebGl2` or `Canvas2d`) for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Web window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WebCanvasContextKind>` - Active context kind if `id` exists.
    #[must_use]
    pub fn canvas_context_kind(&self, id: WindowId) -> Option<WebCanvasContextKind> {
        self.get_windows()
            .get(&id)
            .map(WebWindowRecord::get_context_kind)
    }

    /// Returns the active Web presentation mode (`GpuDirect`, `GpuUpload`, or `Software`) for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Web window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WebPresentationMode>` - Active presentation mode.
    #[must_use]
    pub fn presentation_mode(&self, id: WindowId) -> Option<WebPresentationMode> {
        self.get_windows()
            .get(&id)
            .map(WebWindowRecord::get_presentation_mode)
    }

    /// Returns whether a CPU software framebuffer mirror is currently active on Web window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Web window identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` on `GpuDirect`; `true` on `GpuUpload` or `Software`.
    #[must_use]
    pub fn cpu_mirror_active(&self, id: WindowId) -> bool {
        self.get_windows()
            .get(&id)
            .map(WebWindowRecord::get_cpu_mirror_active)
            .unwrap_or(true)
    }

    /// Returns the latest truthful browser presentation telemetry snapshot for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Web window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WebPresentTelemetry>` - Latest presentation telemetry with `SubmissionProxy` timing tag.
    #[must_use]
    pub fn last_present_telemetry(&self, id: WindowId) -> Option<WebPresentTelemetry> {
        self.get_windows()
            .get(&id)
            .map(WebWindowRecord::get_last_telemetry)
    }

    /// Records a browser `requestAnimationFrame` callback strictly as `WebPresentTimingSource::SubmissionProxy` (never fake compositor proof).
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window identifier.
    pub fn record_raf_submission_proxy(&mut self, id: WindowId) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
            tel.set_present_timing_source(WebPresentTimingSource::SubmissionProxy);
            tel.set_raf_callback_count(tel.get_raf_callback_count().saturating_add(1));
            rec.set_last_telemetry(tel);
        }
    }

    /// Renders GPU primitive `batches` directly via WebGL2 uber-shader (`GpuDirect`, `cpu_mirror_active = false`, `upload_bytes = 0`).
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window identifier.
    /// - `u32` - Physical surface width in pixels.
    /// - `u32` - Physical surface height in pixels.
    /// - `Color` - Surface clear color.
    /// - `&[GpuBatch]` - Ordered GPU primitive draw batches.
    ///
    /// # Returns
    ///
    /// - `Result<WebPresentTelemetry, PlatformError>` - Direct GPU presentation telemetry (`cpu_mirror_active = false`).
    pub fn present_gl2_direct_batches(
        &mut self,
        id: WindowId,
        width: u32,
        height: u32,
        clear_color: Color,
        batches: &[GpuBatch],
    ) -> Result<WebPresentTelemetry, PlatformError> {
        if !web_batches_support_gl2_direct(batches) {
            return Err(PlatformError::SurfaceError(
                ERR_WEB_GL2_DIRECT_MISSING.to_string(),
            ));
        }
        let rec: &mut WebWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if web_reconcile_gl2_context(rec) == WebGl2ContextHealth::Lost {
            return Err(PlatformError::SurfaceError(
                ERR_WEB_GL2_CONTEXT_LOST.to_string(),
            ));
        }
        let drawn: u32 = {
            let WebWindowRecord {
                canvas,
                gl2,
                gl2_direct_program,
                gl2_direct_view_loc,
                gl2_direct_rect_loc,
                gl2_direct_color_loc,
                ..
            } = rec;
            let (Some(gl), Some(prog)) = (gl2.as_ref(), gl2_direct_program.as_ref()) else {
                return Err(PlatformError::SurfaceError(
                    ERR_WEB_GL2_DIRECT_MISSING.to_string(),
                ));
            };
            if let Some(el) = canvas.as_ref() {
                if el.width() != width.max(1) {
                    el.set_width(width.max(1));
                }
                if el.height() != height.max(1) {
                    el.set_height(height.max(1));
                }
            }
            web_draw_gl2_direct_batches(
                gl,
                prog,
                &WebGl2DirectUniforms {
                    view_loc: gl2_direct_view_loc.as_ref(),
                    rect_loc: gl2_direct_rect_loc.as_ref(),
                    color_loc: gl2_direct_color_loc.as_ref(),
                },
                (width, height),
                clear_color,
                batches,
            )
        };
        let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
        tel.set_mode(WebPresentationMode::GpuDirect);
        tel.set_cpu_mirror_active(false);
        tel.set_upload_bytes(0);
        tel.set_primitive_count(drawn);
        tel.set_present_timing_source(WebPresentTimingSource::SubmissionProxy);
        tel.set_active_canvas_generation(rec.get_active_canvas_generation());
        rec.set_presentation_mode(WebPresentationMode::GpuDirect);
        rec.set_cpu_mirror_active(false);
        rec.set_last_telemetry(tel);
        Ok(tel)
    }

    /// Starts an independent-canvas handoff to `target_mode`, creating a hidden sibling `<canvas>` whenever switching context families (`WebGl2` <-> `Canvas2d`).
    ///
    /// NEVER calls `getContext("2d")` and `getContext("webgl2")` on the same `<canvas>`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window identifier.
    /// - `WebPresentationMode` - Candidate presentation mode.
    ///
    /// # Returns
    ///
    /// - `Result<bool, PlatformError>` - `Ok(true)` when a hidden standby `<canvas>` was allocated; `Ok(false)` when mode switched in-place on the same WebGL2 context.
    pub fn begin_canvas_handoff(
        &mut self,
        id: WindowId,
        target_mode: WebPresentationMode,
    ) -> Result<bool, PlatformError> {
        let rec: &mut WebWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let target_ctx_kind: WebCanvasContextKind = match target_mode {
            WebPresentationMode::GpuDirect | WebPresentationMode::GpuUpload => {
                WebCanvasContextKind::WebGl2
            }
            WebPresentationMode::Software => WebCanvasContextKind::Canvas2d,
        };
        if rec.get_context_kind() == target_ctx_kind {
            if target_mode == WebPresentationMode::GpuDirect
                && rec.gl2_instanced.is_none()
                && rec.gl2_direct_program.is_none()
            {
                return Err(PlatformError::SurfaceError(
                    ERR_WEB_GL2_DIRECT_MISSING.to_string(),
                ));
            }
            let cpu_mirror: bool = target_mode != WebPresentationMode::GpuDirect;
            rec.set_presentation_mode(target_mode);
            rec.set_cpu_mirror_active(cpu_mirror);
            let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
            tel.set_mode(target_mode);
            tel.set_cpu_mirror_active(cpu_mirror);
            tel.set_present_timing_source(WebPresentTimingSource::SubmissionProxy);
            rec.set_last_telemetry(tel);
            return Ok(false);
        }
        let phys_w: u32 = rec.get_state().get_physical_width().max(1);
        let phys_h: u32 = rec.get_state().get_physical_height().max(1);
        let next_gen: u64 = rec.get_active_canvas_generation().saturating_add(1);
        let parent_el: Option<Element> = rec
            .canvas
            .as_ref()
            .and_then(|char_item: &HtmlCanvasElement| char_item.parent_element());
        let standby_surface: WebCanvasSurface = match web_create_independent_standby_canvas(
            parent_el.as_ref(),
            target_mode,
            phys_w,
            phys_h,
        ) {
            Ok(surface) => surface,
            Err(err) => {
                let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
                tel.set_handoff_aborts(tel.get_handoff_aborts().saturating_add(1));
                rec.set_last_telemetry(tel);
                return Err(err);
            }
        };
        let WebWindowRecord { standby_canvas, .. } = rec;
        if let Some(prev) = standby_canvas.take() {
            web_detach_gl2_context_listeners(
                &prev.canvas,
                prev.gl2_lost_listener.as_ref(),
                prev.gl2_restored_listener.as_ref(),
            );
            prev.canvas.remove();
        }
        *standby_canvas = Some(WebStandbyCanvasTarget {
            generation: next_gen,
            target_mode,
            context_kind: standby_surface.context_kind,
            canvas: standby_surface.canvas,
            gl2: standby_surface.gl2,
            gl2_instanced: standby_surface.gl2_instanced,
            gl2_direct_program: standby_surface.gl2_direct_program,
            gl2_direct_view_loc: standby_surface.gl2_direct_view_loc,
            gl2_direct_rect_loc: standby_surface.gl2_direct_rect_loc,
            gl2_direct_color_loc: standby_surface.gl2_direct_color_loc,
            gl2_program: standby_surface.gl2_program,
            gl2_texture: standby_surface.gl2_texture,
            gl2_view_loc: standby_surface.gl2_view_loc,
            gl2_max_tex_dim: standby_surface.gl2_max_tex_dim,
            gl2_tex_width: 0,
            gl2_tex_height: 0,
            gl2_context_lost: standby_surface.gl2_context_lost,
            gl2_context_restored: standby_surface.gl2_context_restored,
            gl2_lost_listener: standby_surface.gl2_lost_listener,
            gl2_restored_listener: standby_surface.gl2_restored_listener,
            ctx2d: standby_surface.ctx2d,
            ready: false,
            ready_width: 0,
            ready_height: 0,
            ready_scene_version: 0,
        });
        Ok(true)
    }

    /// Pre-warms the hidden standby `<canvas>` with a complete candidate first frame matching `(width, height, scene_version)`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window identifier.
    /// - `Option<&Framebuffer>` - Rendered CPU framebuffer for `GpuUpload` or `Software` standby pre-warming.
    /// - `Option<&[GpuBatch]>` - GPU batches for `GpuDirect` standby pre-warming.
    /// - `Color` - Clear color for `GpuDirect` pre-warming.
    /// - `u64` - Active scene version bound to this candidate first frame.
    ///
    /// # Returns
    ///
    /// - `Result<bool, PlatformError>` - `Ok(true)` when the standby canvas rendered cleanly and is ready for frame-boundary swap.
    pub fn prewarm_standby_canvas(
        &mut self,
        id: WindowId,
        framebuffer: Option<&Framebuffer>,
        batches: Option<&[GpuBatch]>,
        clear_color: Color,
        scene_version: u64,
    ) -> Result<bool, PlatformError> {
        let rec: &mut WebWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let rec_state: WindowState = rec.get_state();
        let phys_w: u32 = rec_state.get_physical_width().max(1);
        let phys_h: u32 = rec_state.get_physical_height().max(1);
        let WebWindowRecord { standby_canvas, .. } = rec;
        let Some(standby) = standby_canvas.as_mut() else {
            return Ok(false);
        };
        let warm_res: Result<(), PlatformError> = match standby.target_mode {
            WebPresentationMode::GpuDirect => {
                let slice: &[GpuBatch] = batches.unwrap_or(&[]);
                if !web_batches_support_gl2_direct(slice) {
                    Err(PlatformError::SurfaceError(
                        ERR_WEB_GL2_DIRECT_MISSING.to_string(),
                    ))
                } else if let (Some(gl), Some(prog)) =
                    (standby.gl2.as_ref(), standby.gl2_direct_program.as_ref())
                {
                    let _: u32 = web_draw_gl2_direct_batches(
                        gl,
                        prog,
                        &WebGl2DirectUniforms {
                            view_loc: standby.gl2_direct_view_loc.as_ref(),
                            rect_loc: standby.gl2_direct_rect_loc.as_ref(),
                            color_loc: standby.gl2_direct_color_loc.as_ref(),
                        },
                        (phys_w, phys_h),
                        clear_color,
                        slice,
                    );
                    Ok(())
                } else {
                    Err(PlatformError::SurfaceError(
                        ERR_WEB_GL2_DIRECT_MISSING.to_string(),
                    ))
                }
            }
            WebPresentationMode::GpuUpload => {
                if let Some(frame_pixels) = framebuffer {
                    let mut tmp: WebWindowRecord = WebWindowRecord {
                        config: WindowConfig::default(),
                        state: rec_state,
                        canvas_id: 0,
                        context_kind: standby.context_kind,
                        presentation_mode: WebPresentationMode::GpuUpload,
                        cpu_mirror_active: true,
                        active_canvas_generation: standby.generation,
                        canvas: Some(standby.canvas.clone()),
                        webgpu_available: false,
                        gl2: standby.gl2.clone(),
                        gl2_instanced: None,
                        gl2_direct_program: None,
                        gl2_direct_view_loc: None,
                        gl2_direct_rect_loc: None,
                        gl2_direct_color_loc: None,
                        gl2_program: standby.gl2_program.clone(),
                        gl2_texture: standby.gl2_texture.clone(),
                        gl2_view_loc: standby.gl2_view_loc.clone(),
                        gl2_max_tex_dim: standby.gl2_max_tex_dim,
                        gl2_tex_width: standby.gl2_tex_width,
                        gl2_tex_height: standby.gl2_tex_height,
                        gl2_context_lost: Rc::clone(&standby.gl2_context_lost),
                        gl2_context_restored: Rc::clone(&standby.gl2_context_restored),
                        gl2_lost_listener: None,
                        gl2_restored_listener: None,
                        ctx2d: None,
                        standby_canvas: None,
                        last_telemetry: WebPresentTelemetry::default(),
                        resize_observer: None,
                        tiled_canvases: Vec::new(),
                        active_tile_grid: (0, 0),
                        cached_glyph_r8_atlas: None,
                        cached_glyph_r8_rev: 0,
                        cached_image_rgba8_atlas: None,
                        cached_image_rgba8_rev: 0,
                        active_cursor: WEB_CURSOR_DEFAULT,
                        ime_enabled: false,
                        ime_rect: Rect::default(),
                        last_canvas_css_style: String::new(),
                    };
                    let uploaded: Option<u64> =
                        web_present_gl2_region(&mut tmp, frame_pixels, DamageRegion::full())?;
                    standby.gl2_tex_width = tmp.get_gl2_tex_width();
                    standby.gl2_tex_height = tmp.get_gl2_tex_height();
                    if uploaded.is_some() {
                        Ok(())
                    } else {
                        Err(PlatformError::SurfaceError(
                            ERR_WEB_GL2_CONTEXT_MISSING.to_string(),
                        ))
                    }
                } else {
                    Err(PlatformError::SurfaceError(
                        ERR_WEB_PRESENT_FAILED.to_string(),
                    ))
                }
            }
            WebPresentationMode::Software => {
                if let (Some(ctx2d), Some(framebuffer_primary)) =
                    (standby.ctx2d.as_ref(), framebuffer)
                {
                    let _: u64 = web_present_image_data_region(
                        Some(&standby.canvas),
                        ctx2d,
                        framebuffer_primary,
                        DamageRegion::full(),
                    )?;
                    Ok(())
                } else {
                    Err(PlatformError::SurfaceError(
                        ERR_WEB_CONTEXT_2D_MISSING.to_string(),
                    ))
                }
            }
        };
        match warm_res {
            Ok(()) => {
                standby.ready = true;
                standby.ready_width = phys_w;
                standby.ready_height = phys_h;
                standby.ready_scene_version = scene_version;
                Ok(true)
            }
            Err(err) => {
                self.abort_canvas_handoff(id);
                Err(err)
            }
        }
    }

    /// Atomically swaps visibility/z-index from the active `<canvas>` to the pre-warmed standby `<canvas>` at a frame boundary and retires the old canvas only after commit.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window identifier.
    /// - `u32` - Current expected physical surface width.
    /// - `u32` - Current expected physical surface height.
    /// - `u64` - Current expected scene revision.
    ///
    /// # Returns
    ///
    /// - `Result<bool, PlatformError>` - `Ok(true)` when atomic swap committed; `Ok(false)` when standby was missing, stale, or mismatched (keeping old canvas active).
    pub fn commit_canvas_handoff_at_frame_boundary(
        &mut self,
        id: WindowId,
        expected_width: u32,
        expected_height: u32,
        expected_scene_version: u64,
    ) -> Result<bool, PlatformError> {
        let rec: &mut WebWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let WebWindowRecord { standby_canvas, .. } = rec;
        let is_valid: bool = standby_canvas
            .as_ref()
            .map(|source_val: &WebStandbyCanvasTarget| {
                source_val.ready
                    && source_val.ready_width == expected_width.max(1)
                    && source_val.ready_height == expected_height.max(1)
                    && source_val.ready_scene_version == expected_scene_version
            })
            .unwrap_or(false);
        if !is_valid {
            self.abort_canvas_handoff(id);
            return Ok(false);
        }
        let Some(standby) = standby_canvas.take() else {
            return Ok(false);
        };
        let cursor_css: &'static str = rec.get_active_cursor();
        let active_style: String = if let Some(win) = window()
            && let Some(doc) = win.document()
        {
            let geom: WebViewportCssGeometry = web_query_viewport_css_geometry(
                &win,
                &doc,
                f64::from(rec.get_state().get_logical_width()),
                f64::from(rec.get_state().get_logical_height()),
            );
            web_format_canvas_style(geom, cursor_css)
        } else {
            format!("{WEB_CANVAS_STYLE_PREFIX}{cursor_css}{WEB_CANVAS_STYLE_SUFFIX}")
        };
        drop(standby.canvas.set_attribute(WEB_ATTR_STYLE, &active_style));
        drop(
            standby
                .canvas
                .set_attribute(WEB_ATTR_CANVAS_ROLE, WEB_CANVAS_ROLE_ACTIVE),
        );
        let old_canvas: Option<HtmlCanvasElement> = rec.canvas.replace(standby.canvas);
        if let Some(prev) = old_canvas {
            web_detach_gl2_context_listeners(
                &prev,
                rec.gl2_lost_listener.as_ref(),
                rec.gl2_restored_listener.as_ref(),
            );
            drop(prev.set_attribute(WEB_ATTR_STYLE, WEB_STANDBY_CANVAS_STYLE));
            drop(prev.set_attribute(WEB_ATTR_CANVAS_ROLE, WEB_CANVAS_ROLE_STANDBY));
            prev.remove();
        }
        let cpu_mirror: bool = standby.target_mode != WebPresentationMode::GpuDirect;
        rec.set_context_kind(standby.context_kind);
        rec.set_presentation_mode(standby.target_mode);
        rec.set_cpu_mirror_active(cpu_mirror);
        rec.set_active_canvas_generation(standby.generation);
        rec.gl2 = standby.gl2;
        rec.gl2_instanced = standby.gl2_instanced;
        rec.gl2_direct_program = standby.gl2_direct_program;
        rec.gl2_direct_view_loc = standby.gl2_direct_view_loc;
        rec.gl2_direct_rect_loc = standby.gl2_direct_rect_loc;
        rec.gl2_direct_color_loc = standby.gl2_direct_color_loc;
        rec.gl2_program = standby.gl2_program;
        rec.gl2_texture = standby.gl2_texture;
        rec.gl2_view_loc = standby.gl2_view_loc;
        rec.set_gl2_max_tex_dim(standby.gl2_max_tex_dim);
        rec.set_gl2_tex_width(standby.gl2_tex_width);
        rec.set_gl2_tex_height(standby.gl2_tex_height);
        rec.gl2_context_lost = standby.gl2_context_lost;
        rec.gl2_context_restored = standby.gl2_context_restored;
        rec.gl2_lost_listener = standby.gl2_lost_listener;
        rec.gl2_restored_listener = standby.gl2_restored_listener;
        rec.ctx2d = standby.ctx2d;
        for tile_rec in rec.tiled_canvases.drain(..) {
            tile_rec.canvas.remove();
        }
        rec.set_active_tile_grid((0, 0));
        let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
        tel.set_mode(standby.target_mode);
        tel.set_cpu_mirror_active(cpu_mirror);
        tel.set_present_timing_source(WebPresentTimingSource::SubmissionProxy);
        tel.set_active_canvas_generation(standby.generation);
        tel.set_handoff_swaps_completed(tel.get_handoff_swaps_completed().saturating_add(1));
        rec.set_last_telemetry(tel);
        Ok(true)
    }

    /// Aborts any pending standby canvas handoff, removing the hidden candidate `<canvas>` without disturbing the active canvas.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window identifier.
    pub fn abort_canvas_handoff(&mut self, id: WindowId) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            let WebWindowRecord { standby_canvas, .. } = rec;
            if let Some(prev) = standby_canvas.take() {
                web_detach_gl2_context_listeners(
                    &prev.canvas,
                    prev.gl2_lost_listener.as_ref(),
                    prev.gl2_restored_listener.as_ref(),
                );
                prev.canvas.remove();
                let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
                tel.set_handoff_aborts(tel.get_handoff_aborts().saturating_add(1));
                rec.set_last_telemetry(tel);
            }
        }
    }

    /// Updates the measured browser `requestAnimationFrame` refresh rate across open web windows with zero artificial upper Hz cap.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform backend.
    /// - `f32` - Measured browser presentation rate in Hertz.
    pub fn update_refresh_rate_hz(&mut self, hz: f32) {
        if !hz.is_finite() || hz <= 0.0 {
            return;
        }
        let preferred_hz: f32 = hz.max(MIN_REFRESH_RATE_HZ);
        self.set_refresh_rate_hz(preferred_hz);
        let rounded: u32 = preferred_hz.round().max(1.0) as u32;
        for rec in self.get_mut_windows().values_mut() {
            rec.get_mut_state()
                .get_mut_display()
                .set_refresh_rate_hz(rounded);
        }
    }

    /// Re-queries CSS `env(safe-area-inset-*)` and dispatches `WindowEvent::SafeAreaChanged` when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform backend.
    pub fn sync_safe_area(&mut self) {
        let measured: SafeAreaInsets = web_query_safe_area_insets();
        if measured != self.get_last_safe_area() {
            self.set_last_safe_area(measured);
            let mut updates: Vec<(WindowId, SafeAreaInsets)> =
                Vec::with_capacity(self.get_windows().len());
            for (&wid, rec) in self.get_mut_windows().iter_mut() {
                let effective: SafeAreaInsets =
                    if rec.get_state().get_fullscreen() == FullscreenMode::Windowed {
                        measured
                    } else {
                        SafeAreaInsets::default()
                    };
                rec.get_mut_state().set_safe_area(effective);
                updates.push((wid, effective));
            }
            for (wid, effective) in updates.into_iter() {
                self.get_mut_pending_events()
                    .push(WindowEvent::SafeAreaChanged(wid, effective));
            }
        }
    }

    /// Returns the authoritative lossless `ViewportMetrics` for web window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<ViewportMetrics>` - Exact viewport metrics when `id` exists.
    #[must_use]
    pub fn window_viewport_metrics(&self, id: WindowId) -> Option<ViewportMetrics> {
        let rec: &WebWindowRecord = self.get_windows().get(&id)?;
        let ws: WindowState = rec.get_state();
        Some(ViewportMetrics::from_exact(
            f64::from(ws.get_logical_width()),
            f64::from(ws.get_logical_height()),
            ws.get_physical_width(),
            ws.get_physical_height(),
            ws.get_scale_factor(),
        ))
    }

    /// Plans a lossless 1:1 physical `TiledSurfacePlan` for web window `id` respecting its active GPU `MAX_TEXTURE_SIZE`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target web window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<TiledSurfacePlan>` - Single-surface or tiled surface plan when `id` exists.
    #[must_use]
    pub fn window_tiled_surface_plan(&self, id: WindowId) -> Option<TiledSurfacePlan> {
        let rec: &WebWindowRecord = self.get_windows().get(&id)?;
        let metrics: ViewportMetrics = self.window_viewport_metrics(id)?;
        let max_dim: u32 = if rec.get_gl2_max_tex_dim() > 0 {
            rec.get_gl2_max_tex_dim()
                .clamp(256, WEB_GL2_MAX_SINGLE_SURFACE_DIM)
        } else {
            DEFAULT_MAX_TEXTURE_DIM
        };
        let max_area: u64 = u64::from(max_dim)
            .saturating_mul(u64::from(max_dim))
            .max(DEFAULT_MAX_SURFACE_AREA);
        let limits: SurfaceTileLimit = SurfaceTileLimit::new(max_dim, max_area);
        Some(metrics.plan_tiled_surface(limits))
    }

    /// Enqueues a browser `SystemEvent` (e.g. from DOM visibility/focus/online/hashchange listeners).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform backend.
    /// - `SystemEvent` - System event to enqueue.
    pub fn push_system_event(&mut self, event: SystemEvent) {
        match &event {
            SystemEvent::Background => {
                self.set_pump_paused(true);
            }
            SystemEvent::Foreground => {
                self.set_pump_paused(false);
            }
            _ => {}
        }
        self.get_mut_pending_events()
            .push(WindowEvent::System(event));
    }
}

/// `WindowController` implementation for Browser WebAssembly.
impl WindowController for WebPlatform {
    /// Applies a `WindowCommand` against the browser document and `HTMLCanvasElement`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut WebWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if let Some(doc) = window().and_then(|width_val: Window| width_val.document()) {
                    doc.set_title(&title);
                }
                rec.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let rec: &mut WebWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let span_width: u32 = width.max(1);
                let height_val: u32 = height.max(1);
                let live_dpr: f32 = window()
                    .map(|border_width: Window| {
                        let raw: f64 = border_width.device_pixel_ratio();
                        if raw.is_finite() && raw > 0.0 {
                            (raw as f32).clamp(WEB_DPR_MIN, WEB_DPR_MAX)
                        } else {
                            1.0
                        }
                    })
                    .unwrap_or_else(|| {
                        rec.get_state()
                            .get_scale_factor()
                            .clamp(WEB_DPR_MIN, WEB_DPR_MAX)
                    });
                rec.get_mut_state().set_scale_factor(live_dpr);
                let dpr_f64: f64 = live_dpr as f64;
                let geom: WebViewportCssGeometry = if let Some(win) = window()
                    && let Some(doc) = win.document()
                {
                    let queried: WebViewportCssGeometry = web_query_viewport_css_geometry(
                        &win,
                        &doc,
                        span_width as f64,
                        height_val as f64,
                    );
                    let vw: f64 = queried.get_width();
                    let vh: f64 = queried.get_height();
                    if vw >= 1.0
                        && vh >= 1.0
                        && (vw - (span_width as f64)).abs() <= 1.5
                        && (vh - (height_val as f64)).abs() <= 1.5
                    {
                        queried
                    } else {
                        WebViewportCssGeometry::new(
                            span_width as f64,
                            height_val as f64,
                            queried.get_offset_left(),
                            queried.get_offset_top(),
                            false,
                        )
                    }
                } else {
                    let WebWindowRecord { canvas, .. } = rec;
                    if let Some(el) = canvas.as_ref() {
                        let rect: DomRect = el.get_bounding_client_rect();
                        if rect.width() >= 1.0
                            && rect.height() >= 1.0
                            && (rect.width() - (span_width as f64)).abs() <= 1.5
                            && (rect.height() - (height_val as f64)).abs() <= 1.5
                        {
                            WebViewportCssGeometry::new(rect.width(), rect.height(), 0.0, 0.0, true)
                        } else {
                            WebViewportCssGeometry::new(
                                span_width as f64,
                                height_val as f64,
                                0.0,
                                0.0,
                                true,
                            )
                        }
                    } else {
                        WebViewportCssGeometry::new(
                            span_width as f64,
                            height_val as f64,
                            0.0,
                            0.0,
                            true,
                        )
                    }
                };
                let css_w: f64 = geom.get_width();
                let css_h: f64 = geom.get_height();
                let phys_w: u32 = (css_w * dpr_f64)
                    .round()
                    .clamp(1.0, WEB_CANVAS_MAX_PHYS_DIM) as u32;
                let phys_h: u32 = (css_h * dpr_f64)
                    .round()
                    .clamp(1.0, WEB_CANVAS_MAX_PHYS_DIM) as u32;
                let cursor_css: &'static str = rec.get_active_cursor();
                let WebWindowRecord {
                    canvas,
                    last_canvas_css_style,
                    ..
                } = rec;
                if let Some(el) = canvas.as_ref() {
                    if el.width() != phys_w {
                        el.set_width(phys_w);
                    }
                    if el.height() != phys_h {
                        el.set_height(phys_h);
                    }
                    let css_style: String = web_format_canvas_style(geom, cursor_css);
                    if *last_canvas_css_style != css_style {
                        *last_canvas_css_style = css_style.clone();
                        drop(el.set_attribute(WEB_ATTR_STYLE, &css_style));
                    }
                }
                rec.get_mut_config().set_width(span_width);
                rec.get_mut_config().set_height(height_val);
                rec.get_mut_state().set_logical_width(css_w as f32);
                rec.get_mut_state().set_logical_height(css_h as f32);
                rec.get_mut_state().set_physical_width(phys_w);
                rec.get_mut_state().set_physical_height(phys_h);
                self.sync_safe_area();
                self.get_mut_pending_events()
                    .push(WindowEvent::Resized(id, span_width, height_val, live_dpr));
                Ok(())
            }
            WindowCommand::SetFullscreen(id, mode) => {
                let want_fs: bool = mode != FullscreenMode::Windowed;
                let next_safe: SafeAreaInsets = if want_fs {
                    SafeAreaInsets::default()
                } else {
                    web_query_safe_area_insets()
                };
                {
                    let rec: &mut WebWindowRecord = self
                        .get_mut_windows()
                        .get_mut(&id)
                        .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                    rec.get_mut_config().set_fullscreen(mode);
                    rec.get_mut_state().set_fullscreen(mode);
                    rec.get_mut_state().set_safe_area(next_safe);
                }
                self.set_last_safe_area(next_safe);
                self.get_mut_pending_events()
                    .push(WindowEvent::SafeAreaChanged(id, next_safe));
                web_set_fullscreen(want_fs);
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let rec: &mut WebWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().get_mut_render().set_mode(mode);
                Ok(())
            }
            WindowCommand::RequestRedraw(id) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                self.set_needs_frame(true);
                self.get_mut_pending_events()
                    .push(WindowEvent::RedrawRequested(id));
                Ok(())
            }
            WindowCommand::Close(id) => {
                let rec: WebWindowRecord = self
                    .get_mut_windows()
                    .remove(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let WebWindowRecord {
                    canvas,
                    gl2_lost_listener,
                    gl2_restored_listener,
                    standby_canvas,
                    resize_observer,
                    tiled_canvases,
                    ..
                } = rec;
                if let Some(obs) = resize_observer {
                    web_disconnect_resize_observer(&obs);
                }
                if let Some(prev_standby) = standby_canvas {
                    web_detach_gl2_context_listeners(
                        &prev_standby.canvas,
                        prev_standby.gl2_lost_listener.as_ref(),
                        prev_standby.gl2_restored_listener.as_ref(),
                    );
                    prev_standby.canvas.remove();
                }
                for tile_canvas in tiled_canvases {
                    tile_canvas.canvas.remove();
                }
                if let Some(el) = canvas {
                    web_detach_gl2_context_listeners(
                        &el,
                        gl2_lost_listener.as_ref(),
                        gl2_restored_listener.as_ref(),
                    );
                    el.remove();
                }
                if self.get_windows().is_empty() {
                    self.cancel_pending_raf();
                    let _: bool = web_webview_destroy();
                }
                Ok(())
            }
            WindowCommand::SetCursor(id, cursor) => {
                let rec: &mut WebWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let css_cursor: &'static str = match cursor {
                    CursorIcon::Default => WEB_CURSOR_DEFAULT,
                    CursorIcon::Pointer => WEB_CURSOR_POINTER,
                    CursorIcon::Text => WEB_CURSOR_TEXT,
                    CursorIcon::Crosshair => WEB_CURSOR_CROSSHAIR,
                    CursorIcon::NotAllowed => WEB_CURSOR_NOT_ALLOWED,
                    CursorIcon::Grab => WEB_CURSOR_GRAB,
                    CursorIcon::Grabbing => WEB_CURSOR_GRABBING,
                    CursorIcon::Move => WEB_CURSOR_MOVE,
                    CursorIcon::EwResize => WEB_CURSOR_EW_RESIZE,
                    CursorIcon::NsResize => WEB_CURSOR_NS_RESIZE,
                    CursorIcon::ColResize => WEB_CURSOR_COL_RESIZE,
                    CursorIcon::RowResize => WEB_CURSOR_ROW_RESIZE,
                    CursorIcon::EResize => WEB_CURSOR_E_RESIZE,
                    CursorIcon::WResize => WEB_CURSOR_W_RESIZE,
                };
                if rec.get_active_cursor() == css_cursor {
                    return Ok(());
                }
                rec.set_active_cursor(css_cursor);
                let lw: f64 = f64::from(rec.get_state().get_logical_width());
                let lh: f64 = f64::from(rec.get_state().get_logical_height());
                let WebWindowRecord {
                    canvas,
                    last_canvas_css_style,
                    ..
                } = rec;
                if let Some(el) = canvas.as_ref() {
                    last_canvas_css_style.clear();
                    if !web_set_canvas_cursor_style(el, css_cursor) {
                        let _: bool = web_sync_canvas_css_geometry(
                            el,
                            css_cursor,
                            lw,
                            lh,
                            Some(last_canvas_css_style),
                        );
                    }
                }
                Ok(())
            }
            WindowCommand::SetPointerLock(id, locked) => {
                let rec: &WebWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if locked {
                    let WebWindowRecord { canvas, .. } = rec;
                    if let Some(el) = canvas.as_ref() {
                        let _: bool = web_request_pointer_lock(el);
                    }
                } else {
                    let _: bool = web_exit_pointer_lock();
                }
                Ok(())
            }
            WindowCommand::SetIme(id, enabled, rect) => {
                let rec: &mut WebWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let was_enabled: bool = rec.get_ime_enabled();
                let _: &mut WebWindowRecord = rec.set_ime_enabled(enabled);
                let _: &mut WebWindowRecord = rec.set_ime_rect(rect);
                if enabled != was_enabled {
                    let action: &str = if enabled {
                        IME_ACTION_SHOW
                    } else {
                        IME_ACTION_HIDE
                    };
                    let rect_csv: String = if enabled {
                        format!(
                            "{:.2},{:.2},{:.2},{:.2}",
                            rect.get_x(),
                            rect.get_y(),
                            rect.get_width(),
                            rect.get_height()
                        )
                    } else {
                        String::new()
                    };
                    let _: bool = dispatch_native_action(NATIVE_ACTION_IME, action, &rect_csv);
                }
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetStatusBarStyle(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for Browser WebAssembly.
impl PlatformBackend for WebPlatform {
    /// Returns `PlatformKind::Web`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::Web`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::Web
    }

    /// Returns browser capability flags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Web capability flags.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(PlatformKind::Web)
    }

    /// Creates a browser canvas surface configured with device pixel ratio and dark mode detection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initial window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let dpr: f32 = web_device_pixel_ratio();
        let reuse_existing: bool = self.get_windows().is_empty();
        let surface: WebCanvasSurface = web_create_canvas(config, dpr, reuse_existing)?;
        let raw_id: u64 = self.get_next_id();
        let id: WindowId = WindowId::new(raw_id);
        self.set_next_id(raw_id.wrapping_add(1));
        let mut state: WindowState = WindowState::from_config(id, config, dpr);
        let phys_w: u32 = surface.canvas.width().max(1);
        let phys_h: u32 = surface.canvas.height().max(1);
        state.set_physical_width(phys_w);
        state.set_physical_height(phys_h);
        state.set_logical_width((phys_w as f32) / dpr);
        state.set_logical_height((phys_h as f32) / dpr);
        state.set_system_theme(web_system_theme());
        let safe_area: SafeAreaInsets = if config.get_fullscreen() == FullscreenMode::Windowed {
            web_query_safe_area_insets()
        } else {
            SafeAreaInsets::default()
        };
        state.set_safe_area(safe_area);
        state
            .get_mut_display()
            .set_refresh_rate_hz(self.get_refresh_rate_hz().round() as u32);
        self.set_last_safe_area(safe_area);
        self.set_needs_frame(true);
        let _: bool = web_attach_device_motion_listeners();
        let cpu_mirror: bool = surface.presentation_mode != WebPresentationMode::GpuDirect;
        self.get_mut_windows().insert(
            id,
            WebWindowRecord {
                config: config.clone(),
                state,
                canvas_id: raw_id as u32,
                context_kind: surface.context_kind,
                presentation_mode: surface.presentation_mode,
                cpu_mirror_active: cpu_mirror,
                active_canvas_generation: 1,
                canvas: Some(surface.canvas),
                webgpu_available: surface.webgpu_available,
                gl2: surface.gl2,
                gl2_instanced: surface.gl2_instanced,
                gl2_direct_program: surface.gl2_direct_program,
                gl2_direct_view_loc: surface.gl2_direct_view_loc,
                gl2_direct_rect_loc: surface.gl2_direct_rect_loc,
                gl2_direct_color_loc: surface.gl2_direct_color_loc,
                gl2_program: surface.gl2_program,
                gl2_texture: surface.gl2_texture,
                gl2_view_loc: surface.gl2_view_loc,
                gl2_max_tex_dim: surface.gl2_max_tex_dim,
                gl2_tex_width: 0,
                gl2_tex_height: 0,
                gl2_context_lost: surface.gl2_context_lost,
                gl2_context_restored: surface.gl2_context_restored,
                gl2_lost_listener: surface.gl2_lost_listener,
                gl2_restored_listener: surface.gl2_restored_listener,
                ctx2d: surface.ctx2d,
                standby_canvas: None,
                last_telemetry: WebPresentTelemetry {
                    mode: surface.presentation_mode,
                    cpu_mirror_active: cpu_mirror,
                    upload_bytes: 0,
                    primitive_count: 0,
                    present_timing_source: WebPresentTimingSource::SubmissionProxy,
                    active_canvas_generation: 1,
                    handoff_swaps_completed: 0,
                    handoff_aborts: 0,
                    raf_callback_count: 0,
                },
                resize_observer: None,
                tiled_canvases: Vec::new(),
                active_tile_grid: (0, 0),
                cached_glyph_r8_atlas: None,
                cached_glyph_r8_rev: 0,
                cached_image_rgba8_atlas: None,
                cached_image_rgba8_rev: 0,
                active_cursor: WEB_CURSOR_DEFAULT,
                ime_enabled: false,
                ime_rect: Rect::default(),
                last_canvas_css_style: String::new(),
            },
        );
        Ok(state)
    }

    /// Queries live `WindowState` for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Window state if open.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows().get(&id).map(WebWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::WebCanvas` for WebGPU / WebGL2 surface binding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Web canvas handle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::WebCanvas {
                canvas_id: rec.get_canvas_id(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Drains queued web events and polls live browser visibility, connectivity, theme, and locale transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        let cur_hidden: bool = web_document_hidden();
        if cur_hidden != self.get_last_hidden() {
            self.set_last_hidden(cur_hidden);
            self.set_pump_paused(cur_hidden);
            let lc_ev: SystemEvent = if cur_hidden {
                SystemEvent::Background
            } else {
                SystemEvent::Foreground
            };
            self.get_mut_pending_events()
                .push(WindowEvent::System(lc_ev));
        }
        let cur_online: bool = web_navigator_online();
        if cur_online != self.get_last_online() {
            self.set_last_online(cur_online);
            let net: NetworkStatus = if cur_online {
                NetworkStatus::Online
            } else {
                NetworkStatus::Offline
            };
            self.get_mut_pending_events()
                .push(WindowEvent::System(SystemEvent::NetworkStatusChanged(net)));
        }
        let cur_theme: ThemeMode = web_system_theme();
        if cur_theme != self.get_last_theme() {
            self.set_last_theme(cur_theme);
            if let Some(&wid) = self.get_windows().keys().next() {
                self.get_mut_pending_events()
                    .push(WindowEvent::ThemeChanged(wid, cur_theme));
            } else {
                self.get_mut_pending_events()
                    .push(WindowEvent::System(SystemEvent::ThemeChanged(cur_theme)));
            }
        }
        if let Some(cur_locale) = web_poll_changed_locale(self.get_last_locale().as_str()) {
            self.set_last_locale(cur_locale.clone());
            self.get_mut_pending_events()
                .push(WindowEvent::System(SystemEvent::LocaleChanged(cur_locale)));
        }
        if web_take_safe_area_dirty() {
            self.sync_safe_area();
            for rec in self.get_mut_windows().values_mut() {
                let cursor_css: &'static str = rec.get_active_cursor();
                let lw: f64 = f64::from(rec.get_state().get_logical_width());
                let lh: f64 = f64::from(rec.get_state().get_logical_height());
                let WebWindowRecord {
                    canvas,
                    last_canvas_css_style,
                    ..
                } = rec;
                if let Some(el) = canvas.as_ref() {
                    let _: bool = web_sync_canvas_css_geometry(
                        el,
                        cursor_css,
                        lw,
                        lh,
                        Some(last_canvas_css_style),
                    );
                }
            }
        }
        let next_locked: bool = web_take_pointer_lock_dirty().unwrap_or_else(web_is_pointer_locked);
        if next_locked != self.get_last_pointer_locked() {
            self.set_last_pointer_locked(next_locked);
            let target_ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
            for wid in target_ids {
                self.get_mut_pending_events()
                    .push(WindowEvent::PointerLockChanged(wid, next_locked));
            }
        }
        if let Some(motion) = web_take_pending_device_motion() {
            self.get_mut_pending_events()
                .push(WindowEvent::System(SystemEvent::DeviceMotion(motion)));
        }
        drain_events_preserving_capacity(self.get_mut_pending_events())
    }

    /// Pauses or resumes the browser `requestAnimationFrame` pump flag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `bool` - `true` when hidden/backgrounded; `false` when foregrounded.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
        if paused {
            self.cancel_pending_raf();
        } else {
            self.set_needs_frame(true);
        }
    }

    /// Returns whether the web `requestAnimationFrame` pump is currently paused for background freeze.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when paused in background.
    fn is_frame_pump_paused(&self) -> bool {
        self.get_pump_paused()
    }

    /// Blits `framebuffer` directly onto the browser WebGL2 or Canvas2D context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `WindowId` - Window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Presentation status.
    fn present_framebuffer(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
    ) -> Result<(), PlatformError> {
        self.present_framebuffer_region(id, framebuffer, DamageRegion::full())
    }

    /// Blits only the damaged physical rectangle of `framebuffer` onto the browser WebGL2 texture or Canvas2D fallback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `WindowId` - Window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    /// - `DamageRegion` - Damaged physical pixel region.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Presentation status.
    fn present_framebuffer_region(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
        damage: DamageRegion,
    ) -> Result<(), PlatformError> {
        let rec: &mut WebWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let gl2_attempt: Option<u64> = match web_present_gl2_region(rec, framebuffer, damage) {
            Ok(Some(upload_bytes)) => Some(upload_bytes),
            Ok(None) => None,
            Err(err) => {
                console::error_1(&JsValue::from_str(&format!(
                    "[euv] WebGL2 framebuffer present error; falling back to Canvas2D: {err}"
                )));
                rec.set_gl2(None);
                None
            }
        };
        if let Some(upload_bytes) = gl2_attempt {
            let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
            tel.set_mode(WebPresentationMode::GpuUpload);
            tel.set_cpu_mirror_active(true);
            tel.set_upload_bytes(upload_bytes);
            tel.set_primitive_count(0);
            tel.set_present_timing_source(WebPresentTimingSource::SubmissionProxy);
            tel.set_active_canvas_generation(rec.get_active_canvas_generation());
            rec.set_presentation_mode(WebPresentationMode::GpuUpload);
            rec.set_cpu_mirror_active(true);
            rec.set_last_telemetry(tel);
            return Ok(());
        }
        let uploaded_2d: Option<u64> = {
            let WebWindowRecord {
                canvas,
                ctx2d,
                active_tile_grid,
                ..
            } = rec;
            if let Some(ctx) = ctx2d.as_ref() {
                let bytes: u64 =
                    web_present_image_data_region(canvas.as_ref(), ctx, framebuffer, damage)?;
                let cols: u32 = framebuffer.get_width().div_ceil(WEB_TILED_BLIT_CHUNK_DIM);
                let rows: u32 = framebuffer.get_height().div_ceil(WEB_TILED_BLIT_CHUNK_DIM);
                web_sync_canvas_tiled_attr(canvas.as_ref(), active_tile_grid, cols, rows);
                Some(bytes)
            } else {
                None
            }
        };
        if let Some(upload_bytes) = uploaded_2d {
            let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
            tel.set_mode(WebPresentationMode::Software);
            tel.set_cpu_mirror_active(true);
            tel.set_upload_bytes(upload_bytes);
            tel.set_primitive_count(0);
            tel.set_present_timing_source(WebPresentTimingSource::SubmissionProxy);
            tel.set_active_canvas_generation(rec.get_active_canvas_generation());
            rec.set_presentation_mode(WebPresentationMode::Software);
            rec.set_cpu_mirror_active(true);
            rec.set_last_telemetry(tel);
            return Ok(());
        }
        let fb_w: u32 = framebuffer.get_width().max(1);
        let fb_h: u32 = framebuffer.get_height().max(1);
        let handoff_gen: u64 = rec.get_active_canvas_generation().wrapping_add(1);
        let _: bool = self.begin_canvas_handoff(id, WebPresentationMode::Software)?;
        let warmed: bool = self.prewarm_standby_canvas(
            id,
            Some(framebuffer),
            None,
            COLOR_TRANSPARENT,
            handoff_gen,
        )?;
        if warmed {
            let _: bool =
                self.commit_canvas_handoff_at_frame_boundary(id, fb_w, fb_h, handoff_gen)?;
        }
        Ok(())
    }

    /// Presents compiled 64-byte GPU batches directly via WebGL2 `gl.draw_arrays_instanced` uber-shader with incremental glyph/image atlases, falling back cleanly when backdrop blur or tiled Canvas2D is required.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `WindowId` - Window handle.
    /// - `&GpuFrameSubmission` - Direct-GPU frame payload.
    ///
    /// # Returns
    ///
    /// - `Result<GpuPresentReceipt, PlatformError>` - WebGL2 direct instanced presentation receipt.
    fn present_gpu_frame(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            if web_reconcile_gl2_context(rec) == WebGl2ContextHealth::Lost {
                return Ok(GpuPresentReceipt::new(false, 0, 0, 0, 0, true));
            }
            if let Some((draw_calls, drawn_primitives)) =
                web_draw_gl2_instanced_submission(rec, submission)?
            {
                let mut tel: WebPresentTelemetry = rec.get_last_telemetry();
                tel.set_mode(WebPresentationMode::GpuDirect);
                tel.set_cpu_mirror_active(false);
                tel.set_upload_bytes(0);
                tel.set_primitive_count(drawn_primitives);
                tel.set_present_timing_source(WebPresentTimingSource::SubmissionProxy);
                tel.set_active_canvas_generation(rec.get_active_canvas_generation());
                rec.set_presentation_mode(WebPresentationMode::GpuDirect);
                rec.set_cpu_mirror_active(false);
                rec.set_last_telemetry(tel);
                return Ok(GpuPresentReceipt::new(
                    true,
                    draw_calls.max(1),
                    drawn_primitives as usize,
                    0,
                    0,
                    false,
                ));
            }
        }
        let batches: &[GpuBatch] = submission.get_batches().as_slice();
        if !web_batches_support_gl2_direct(batches) {
            return Ok(GpuPresentReceipt::default());
        }
        match self.present_gl2_direct_batches(
            id,
            submission.get_width(),
            submission.get_height(),
            submission.get_clear_color(),
            batches,
        ) {
            Ok(tel) => Ok(GpuPresentReceipt::new(
                true,
                batches.len(),
                tel.get_primitive_count() as usize,
                0,
                0,
                false,
            )),
            Err(_) => Ok(GpuPresentReceipt::default()),
        }
    }

    /// Reads cached clipboard text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Clipboard contents.
    fn read_clipboard(&self) -> Option<String> {
        let Self {
            clipboard_cache, ..
        } = self;
        clipboard_cache.clone()
    }

    /// Writes `text` into clipboard cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `&str` - Clipboard text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Write status.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.set_clipboard_cache(Some(text.to_string()));
        let _: bool = write_system_clipboard(text);
        Ok(())
    }

    /// Returns `true` so the browser DOM ARIA mirror (`#euv-a11y-root`) stays synchronized with live scene updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Web platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `true` on Web targets.
    fn a11y_consumer_active(&self) -> bool {
        true
    }

    /// Synchronizes the compiled accessibility tree to the visually hidden browser DOM ARIA mirror.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Web platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental diff payload.
    fn sync_accessibility(&mut self, _id: WindowId, tree: &A11yTree, diff: &A11yTreeDiff) {
        web_sync_a11y_dom(tree, diff);
    }

    /// Drains interactive assistive actions invoked on the browser DOM ARIA mirror (`#euv-a11y-root`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Web platform.
    ///
    /// # Returns
    ///
    /// - `Vec<A11yActionRequest>` - Ordered queued assistive actions.
    fn poll_accessibility_actions(&mut self) -> Vec<A11yActionRequest> {
        web_drain_a11y_actions()
    }

    /// Emits a polite or assertive screen-reader live announcement via DOM `aria-live` regions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Web platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, _id: WindowId, announcement: &A11yAnnouncement) {
        web_announce_a11y(announcement);
    }

    /// Queries live browser accessibility preferences (`prefers-reduced-motion`, `prefers-contrast`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `A11yPreferences` - Active browser accessibility preferences snapshot.
    fn accessibility_preferences(&self) -> A11yPreferences {
        web_query_a11y_preferences()
    }

    /// Queries the browser's live dark/light appearance preference.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active appearance mode.
    fn system_theme(&self) -> ThemeMode {
        web_system_theme()
    }

    /// Returns the persistent browser `window.localStorage` handle (with in-memory fallback when restricted).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable browser storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        self.get_storage().clone()
    }

    /// Returns the measured browser display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active browser presentation cadence in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        self.get_refresh_rate_hz()
    }

    /// Synchronizes the foreground `<canvas>` backing store and inline CSS geometry immediately when viewport dimensions, orientation, or `visualViewport` offsets change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `WindowId` - Target window identifier.
    /// - `u32` - Updated logical CSS width.
    /// - `u32` - Updated logical CSS height.
    /// - `u32` - Updated physical surface width in device pixels.
    /// - `u32` - Updated physical surface height in device pixels.
    /// - `f32` - Updated display DPR scale factor.
    fn sync_live_resize_surface(
        &mut self,
        id: WindowId,
        logical_width: u32,
        logical_height: u32,
        physical_width: u32,
        physical_height: u32,
        scale_factor: f32,
    ) {
        let Some(rec) = self.get_mut_windows().get_mut(&id) else {
            return;
        };
        let safe_lw: u32 = logical_width.max(1);
        let safe_lh: u32 = logical_height.max(1);
        let safe_pw: u32 = physical_width.max(1);
        let safe_ph: u32 = physical_height.max(1);
        let safe_scale: f32 = scale_factor.clamp(WEB_DPR_MIN, WEB_DPR_MAX);
        rec.get_mut_state().set_logical_width(safe_lw as f32);
        rec.get_mut_state().set_logical_height(safe_lh as f32);
        rec.get_mut_state().set_physical_width(safe_pw);
        rec.get_mut_state().set_physical_height(safe_ph);
        rec.get_mut_state().set_scale_factor(safe_scale);
        let cursor_css: &'static str = rec.get_active_cursor();
        let WebWindowRecord {
            canvas,
            last_canvas_css_style,
            ..
        } = rec;
        if let Some(el) = canvas.as_ref() {
            if el.width() != safe_pw {
                el.set_width(safe_pw);
            }
            if el.height() != safe_ph {
                el.set_height(safe_ph);
            }
            let _: bool = web_sync_canvas_css_geometry(
                el,
                cursor_css,
                f64::from(safe_lw),
                f64::from(safe_lh),
                Some(last_canvas_css_style),
            );
        }
    }

    /// Synchronizes browser root CSS `--euv-bg`, `<html>` background/color-scheme, and `localStorage` launch-background entries to eliminate reload flashes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `WindowId` - Target window identifier.
    /// - `Color` - Opaque sRGB root surface color.
    fn set_window_background_color(&mut self, _id: WindowId, color: Color) {
        if color.get_alpha() != 255 {
            return;
        }
        let r: u8 = color.get_red();
        let g: u8 = color.get_green();
        let b: u8 = color.get_blue();
        let hex_css: String = format!("#{r:02X}{g:02X}{b:02X}");
        let luma: u32 = 2126_u32 * u32::from(r) + 7152_u32 * u32::from(g) + 722_u32 * u32::from(b);
        let is_dark: bool = luma < 1_280_000;
        let dark_flag: &str = if is_dark { "1" } else { "0" };
        let scheme: &str = if is_dark {
            WEB_LAUNCH_COLOR_SCHEME_DARK
        } else {
            WEB_LAUNCH_COLOR_SCHEME_LIGHT
        };
        if let Some(win) = window() {
            if let Ok(Some(ls)) = win.local_storage() {
                let _: Result<(), JsValue> = ls.set_item(WEB_LAUNCH_BG_STORAGE_KEY, &hex_css);
                let _: Result<(), JsValue> = ls.set_item(WEB_LAUNCH_DARK_STORAGE_KEY, dark_flag);
            }
            if let Some(doc) = win.document()
                && let Some(root_el) = doc.document_element()
            {
                let root_style: String = format!(
                    "{WEB_LAUNCH_BG_CSS_VAR}:{hex_css};{WEB_LAUNCH_BG_BODY_PROP}:{hex_css};{WEB_LAUNCH_COLOR_SCHEME_PROP}:{scheme};"
                );
                let _: Result<(), JsValue> = root_el.set_attribute(WEB_ATTR_STYLE, &root_style);
            }
        }
    }
}

/// `PlatformStorage` implementation backed by browser `window.localStorage`.
impl PlatformStorage for WebPlatform {
    /// Reads a key from browser `window.localStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Web platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key)
    }

    /// Persists a key-value pair into browser `window.localStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.get_storage().set(key, value)
    }

    /// Removes `key` from browser `window.localStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        self.get_storage().remove(key)
    }

    /// Clears browser `window.localStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_storage().clear()
    }
}

/// Static associated API wrappers on `WebPlatform`.
impl WebPlatform {
    /// Reads real browser CSS `env(safe-area-inset-*)` values via computed `padding-*` on a hidden probe, returning `0.0` whenever the browser reports no safe area.
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Exact browser-reported safe-area insets (`0.0` on every edge without a real safe area).
    #[must_use]
    pub fn query_safe_area_insets() -> SafeAreaInsets {
        web_query_safe_area_insets()
    }

    /// Requests or exits browser Fullscreen API cleanly on `document.documentElement` with Safari WebKit fallback.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to enter fullscreen; `false` to exit fullscreen.
    pub fn set_fullscreen(enabled: bool) {
        web_set_fullscreen(enabled)
    }

    /// Checks whether the browser exposes `navigator.gpu` for WebGPU hardware acceleration.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `navigator.gpu` is present and non-null.
    #[must_use]
    pub fn has_webgpu() -> bool {
        web_has_webgpu()
    }

    /// Requests browser Pointer Lock on `canvas` for continuous raw relative mouse deltas.
    ///
    /// # Arguments
    ///
    /// - `&HtmlCanvasElement` - Target active `<canvas>` element.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `requestPointerLock` was invoked successfully.
    pub fn request_pointer_lock(canvas: &HtmlCanvasElement) -> bool {
        web_request_pointer_lock(canvas)
    }

    /// Releases any active browser Pointer Lock on the current document.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `exitPointerLock` was invoked successfully.
    pub fn exit_pointer_lock() -> bool {
        web_exit_pointer_lock()
    }

    /// Returns whether the browser currently holds an active pointer lock (`document.pointerLockElement != null`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while pointer lock is active.
    #[must_use]
    pub fn is_pointer_locked() -> bool {
        web_is_pointer_locked()
    }

    /// Extracts raw relative mouse movement `(movementX, movementY)` from a DOM `PointerEvent`.
    ///
    /// # Arguments
    ///
    /// - `&web_sys::PointerEvent` - Browser DOM pointer event.
    ///
    /// # Returns
    ///
    /// - `Option<Point>` - Raw relative movement delta when pointer-locked or non-zero movement is reported.
    #[must_use]
    pub fn extract_dom_pointer_raw_delta(event: &web_sys::PointerEvent) -> Option<Point> {
        web_extract_pointer_raw_delta(event)
    }

    /// Synchronizes `canvas`'s inline CSS dimensions and offsets with the live browser `visualViewport` or layout viewport.
    ///
    /// # Arguments
    ///
    /// - `&HtmlCanvasElement` - Target active `<canvas>` element.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the `<canvas>` inline CSS `style` attribute was updated.
    pub fn sync_canvas_viewport_css(canvas: &HtmlCanvasElement) -> bool {
        let cursor: String = web_read_canvas_cursor_style(canvas);
        let rect: DomRect = canvas.get_bounding_client_rect();
        web_sync_canvas_css_geometry(canvas, &cursor, rect.width(), rect.height(), None)
    }

    /// Starts continuous browser speech recognition (`SpeechRecognition` / `webkitSpeechRecognition`) forwarding transcripts and explicit `onerror` diagnostics.
    ///
    /// # Arguments
    ///
    /// - `&str` - BCP-47 language tag (e.g. `"en-US"` or `"zh-CN"`).
    /// - `Rc<dyn Fn(String, bool)>` - Result callback invoked with `(transcript, is_final)`.
    /// - `Rc<dyn Fn(String)>` - Error callback invoked with the browser `SpeechRecognitionErrorEvent.error` reason.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when browser speech recognition started cleanly.
    pub fn web_speech_start_continuous_stt_with_error(
        lang: &str,
        on_result: Rc<dyn Fn(String, bool)>,
        on_error: Rc<dyn Fn(String)>,
    ) -> bool {
        WebSpeechBridge::web_speech_start_continuous_stt_with_error(lang, on_result, on_error)
    }

    /// Stops any active browser continuous speech recognition session and releases its JS closures.
    pub fn web_speech_stop() {
        WebSpeechBridge::web_speech_stop();
    }
}

/// Deterministic teardown closing all remaining Web canvases and cancelling pending animation frames when dropped.
impl Drop for WebPlatform {
    /// Closes every open Web canvas window, cancels pending `requestAnimationFrame`, and removes the pooled WebView `<iframe>`.
    fn drop(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        self.cancel_pending_raf();
        let _: bool = web_webview_destroy();
    }
}
