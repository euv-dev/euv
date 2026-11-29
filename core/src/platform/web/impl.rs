use super::*;

/// Default initialization for `WebPlatform`.
impl Default for WebPlatform {
    /// Creates an empty browser WebAssembly platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized web platform.
    fn default() -> Self {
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

    /// Returns the active browser graphics context tier (`WebGpu`, `WebGl2`, or `Canvas2d`) for `id`.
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
    /// Updates the measured browser `requestAnimationFrame` refresh rate across open web windows.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable web platform backend.
    /// - `f32` - Measured browser presentation rate in Hertz.
    pub fn update_refresh_rate_hz(&mut self, hz: f32) {
        let pacing: FramePacingConfig = compute_frame_pacing(hz);
        let preferred_hz: f32 = pacing.get_preferred_hz();
        self.set_refresh_rate_hz(preferred_hz);
        let rounded: u32 = preferred_hz.round() as u32;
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
                if let Some(doc) = window().and_then(|w: Window| w.document()) {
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
                let w: u32 = width.max(1);
                let h: u32 = height.max(1);
                let live_dpr: f32 = window()
                    .map(|bw: Window| (bw.device_pixel_ratio() as f32).clamp(0.5, 4.5))
                    .unwrap_or_else(|| rec.get_state().get_scale_factor().max(1.0));
                rec.get_mut_state().set_scale_factor(live_dpr);
                let dpr_f64: f64 = live_dpr as f64;
                let (css_w, css_h): (f64, f64) = {
                    let WebWindowRecord { canvas, .. } = rec;
                    if let Some(el) = canvas.as_ref() {
                        let rect: DomRect = el.get_bounding_client_rect();
                        if rect.width() >= 1.0
                            && rect.height() >= 1.0
                            && (rect.width() - (w as f64)).abs() <= 1.5
                            && (rect.height() - (h as f64)).abs() <= 1.5
                        {
                            (rect.width(), rect.height())
                        } else {
                            (w as f64, h as f64)
                        }
                    } else {
                        (w as f64, h as f64)
                    }
                };
                let phys_w: u32 = (css_w * dpr_f64).round().max(1.0) as u32;
                let phys_h: u32 = (css_h * dpr_f64).round().max(1.0) as u32;
                let WebWindowRecord { canvas, .. } = rec;
                if let Some(el) = canvas.as_ref() {
                    if el.width() != phys_w {
                        el.set_width(phys_w);
                    }
                    if el.height() != phys_h {
                        el.set_height(phys_h);
                    }
                    let css_style: String = format!(
                        "{WEB_CANVAS_STYLE_PREFIX}{WEB_CURSOR_POINTER}{WEB_CANVAS_STYLE_SUFFIX}"
                    );
                    drop(el.set_attribute(WEB_ATTR_STYLE, &css_style));
                }
                rec.get_mut_config().set_width(w);
                rec.get_mut_config().set_height(h);
                rec.get_mut_state()
                    .set_logical_width((phys_w as f32) / live_dpr);
                rec.get_mut_state()
                    .set_logical_height((phys_h as f32) / live_dpr);
                rec.get_mut_state().set_physical_width(phys_w);
                rec.get_mut_state().set_physical_height(phys_h);
                self.sync_safe_area();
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
                    resize_observer,
                    ..
                } = rec;
                if let Some(obs) = resize_observer {
                    web_disconnect_resize_observer(&obs);
                }
                if let Some(el) = canvas {
                    el.remove();
                }
                Ok(())
            }
            WindowCommand::SetCursor(id, cursor) => {
                let rec: &WebWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let css_cursor: &str = match cursor {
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
                };
                let WebWindowRecord { canvas, .. } = rec;
                if let Some(el) = canvas.as_ref() {
                    let css_style: String =
                        format!("{WEB_CANVAS_STYLE_PREFIX}{css_cursor}{WEB_CANVAS_STYLE_SUFFIX}");
                    drop(el.set_attribute(WEB_ATTR_STYLE, &css_style));
                }
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetIme(id, _, _)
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
        let surface: WebCanvasSurface = web_create_canvas(config, dpr)?;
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
        self.get_mut_windows().insert(
            id,
            WebWindowRecord {
                config: config.clone(),
                state,
                canvas_id: raw_id as u32,
                context_kind: surface.context_kind,
                canvas: Some(surface.canvas),
                webgpu_ctx: surface.webgpu_ctx,
                gl2: surface.gl2,
                gl2_program: surface.gl2_program,
                gl2_texture: surface.gl2_texture,
                gl2_tex_width: 0,
                gl2_tex_height: 0,
                ctx2d: surface.ctx2d,
                resize_observer: None,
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
        let cur_locale: String = web_navigator_locale();
        if cur_locale != *self.get_last_locale() {
            self.set_last_locale(cur_locale.clone());
            self.get_mut_pending_events()
                .push(WindowEvent::System(SystemEvent::LocaleChanged(cur_locale)));
        }
        if let Some(motion) = web_take_pending_device_motion() {
            self.get_mut_pending_events()
                .push(WindowEvent::System(SystemEvent::DeviceMotion(motion)));
        }
        take(self.get_mut_pending_events())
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
        let WebWindowRecord {
            gl2,
            gl2_program,
            gl2_texture,
            gl2_tex_width,
            gl2_tex_height,
            ctx2d,
            ..
        } = rec;
        if let (Some(gl), Some(prog), Some(tex)) =
            (gl2.as_ref(), gl2_program.as_ref(), gl2_texture.as_ref())
        {
            web_present_gl2_region(
                gl,
                prog,
                tex,
                gl2_tex_width,
                gl2_tex_height,
                framebuffer,
                damage,
            )?;
            return Ok(());
        }
        if let Some(ctx) = ctx2d.as_ref() {
            web_present_image_data_region(ctx, framebuffer, damage)?;
        }
        Ok(())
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
}
