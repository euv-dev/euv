use super::*;

/// Automatic drain of per-tick macOS Objective-C autorelease pools.
impl Drop for MacOsAutoreleasePoolGuard {
    /// Pops the Objective-C autorelease pool created when this guard was constructed.
    fn drop(&mut self) {
        let Self { pool } = self;
        macos_pop_autorelease_pool(*pool);
    }
}

/// Default initialization for `MacOsPlatform`.
impl Default for MacOsPlatform {
    /// Creates an empty macOS native platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized macOS backend.
    fn default() -> Self {
        macos_with_autorelease_pool(|| -> Self {
            let initial_theme: ThemeMode = macos_system_theme();
            let initial_low_power: bool = macos_low_power_mode();
            let initial_pb: isize = macos_pasteboard_change_count();
            let initial_hz: f32 = macos_display_refresh_rate_hz();
            Self {
                next_id: 1,
                windows: HashMap::new(),
                pending_events: Vec::new(),
                clipboard_cache: None,
                cached_color_space: 0,
                last_app_active: true,
                last_miniaturized: false,
                last_low_power: initial_low_power,
                last_pasteboard_count: initial_pb,
                last_theme: initial_theme,
                last_app_hidden: false,
                pump_paused: false,
                display_link: 0,
                cached_refresh_hz: initial_hz,
                active_present_mode: PresentMode::Immediate,
                last_system_poll: Instant::now(),
            }
        })
    }
}

/// AppKit system event injection and deferred-reveal helpers for `MacOsPlatform`.
impl MacOsPlatform {
    /// Enqueues a normalized macOS `SystemEvent` to be drained on the next `poll_events()` tick.
    ///
    /// # Arguments
    ///
    /// - `SystemEvent` - System event to enqueue.
    pub fn push_system_event(&mut self, event: SystemEvent) {
        self.get_mut_pending_events()
            .push(WindowEvent::System(event));
    }

    /// Reveals `id` if it is configured visible and has not yet been ordered front after Frame 1.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the window was revealed by this call.
    pub fn reveal_window_after_first_present(&mut self, id: WindowId) -> bool {
        macos_with_autorelease_pool(|| -> bool {
            let Some(rec) = self.get_mut_windows().get_mut(&id) else {
                return false;
            };
            if rec.get_revealed() || !rec.get_config().get_visible() {
                return false;
            }
            macos_reveal_native_window(rec.get_ns_window());
            rec.set_revealed(true);
            true
        })
    }

    /// Returns whether the last system metadata poll is older than `MACOS_SYSTEM_POLL_INTERVAL_MS`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when throttled system queries (pasteboard, appearance, low-power) are due.
    #[must_use]
    fn should_poll_slow_system_state(&self) -> bool {
        let Self {
            last_system_poll, ..
        } = self;
        last_system_poll.elapsed() >= Duration::from_millis(MACOS_SYSTEM_POLL_INTERVAL_MS)
    }

    /// Resets the slow system metadata poll timestamp to now.
    fn mark_slow_system_polled(&mut self) {
        let Self {
            last_system_poll, ..
        } = self;
        *last_system_poll = Instant::now();
    }

    /// Selects the canonical macOS presentation path (`GpuDirect` on `Auto`/`Hardware` when Metal is ready; `SoftwareCgImage` fallback otherwise).
    ///
    /// # Arguments
    ///
    /// - `RenderMode` - Requested render pipeline mode.
    /// - `bool` - Whether native Metal device, pipeline, and `CAMetalLayer` are ready.
    ///
    /// # Returns
    ///
    /// - `MacOsPresentationPath` - Selected presentation path (`GpuDirect` has `cpu_mirror_active = false`).
    #[must_use]
    pub fn select_presentation_path(
        render_mode: RenderMode,
        metal_ready: bool,
    ) -> MacOsPresentationPath {
        if metal_ready && render_mode != RenderMode::Software {
            MacOsPresentationPath::GpuDirect
        } else {
            MacOsPresentationPath::SoftwareCgImage
        }
    }

    /// Returns whether a CPU software framebuffer mirror is currently active on macOS window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target macOS window identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` when presenting directly via `CAMetalLayer`/`CAMetalDrawable`; `true` on `CGImage`/`CALayer` fallback.
    #[must_use]
    pub fn cpu_mirror_active(&self, id: WindowId) -> bool {
        self.get_windows()
            .get(&id)
            .map(MacOsWindowRecord::get_cpu_mirror_active)
            .unwrap_or(true)
    }

    /// Returns the most recent macOS presentation telemetry snapshot for window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target macOS window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<MacOsPresentTelemetry>` - Latest presentation telemetry, if the window exists.
    #[must_use]
    pub fn last_present_telemetry(&self, id: WindowId) -> Option<MacOsPresentTelemetry> {
        self.get_windows()
            .get(&id)
            .map(MacOsWindowRecord::get_last_telemetry)
    }

    /// Attaches a live `NativeGpuDriver` (Metal) directly to `id`'s `CAMetalLayer` for zero-CPU-mirror `GpuDirect` presentation.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target macOS window identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Metal direct presentation is initialized and bound to `CAMetalLayer`.
    pub fn attach_metal_direct_driver(&mut self, id: WindowId) -> bool {
        let Some(rec) = self.get_mut_windows().get_mut(&id) else {
            return false;
        };
        let layer_ptr: usize = rec.get_metal_layer();
        if layer_ptr == 0 {
            rec.set_presentation_path(MacOsPresentationPath::SoftwareCgImage);
            rec.set_cpu_mirror_active(true);
            return false;
        }
        let mut driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
        let ready: bool = driver.get_device_handle() != 0 && driver.get_pipeline_handle() != 0;
        if !ready {
            rec.set_presentation_path(MacOsPresentationPath::SoftwareCgImage);
            rec.set_cpu_mirror_active(true);
            return false;
        }
        driver.attach_metal_layer(layer_ptr);
        let MacOsWindowRecord { metal_driver, .. } = rec;
        *metal_driver = Some(Arc::new(Mutex::new(driver)));
        rec.set_presentation_path(MacOsPresentationPath::GpuDirect);
        rec.set_cpu_mirror_active(false);
        let mut tel: MacOsPresentTelemetry = rec.get_last_telemetry();
        tel.set_path(MacOsPresentationPath::GpuDirect);
        tel.set_cpu_mirror_active(false);
        rec.set_last_telemetry(tel);
        true
    }

    /// Configures `CAMetalLayer.displaySyncEnabled` for window `id` (`true` for tear-free native VRR sync; `false` for uncapped non-blocking hardware throughput).
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target macOS window identifier.
    /// - `bool` - `true` to synchronize drawables to display VSync; `false` for uncapped non-blocking presentation.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Configuration status.
    pub fn set_display_sync_enabled(
        &mut self,
        id: WindowId,
        enabled: bool,
    ) -> Result<(), PlatformError> {
        let rec: &MacOsWindowRecord = self
            .get_windows()
            .get(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let layer_ptr: usize = rec.get_metal_layer();
        if layer_ptr != 0 {
            objc_send_void_bool(
                layer_ptr as *mut c_void,
                objc_sel(OBJC_SEL_SET_DISPLAY_SYNC_ENABLED),
                enabled,
            );
        }
        let MacOsWindowRecord { metal_driver, .. } = rec;
        if let Some(driver_arc) = metal_driver.as_ref()
            && let Ok(mut drv) = driver_arc.lock()
        {
            drv.set_display_sync_enabled(enabled);
        }
        Ok(())
    }

    /// Presents `batches` directly onto the window's `CAMetalLayer` / `CAMetalDrawable` via Metal render pass (`cpu_mirror_active = false`) and captures `MTLDrawable.addPresentedHandler:` `presentedTime` telemetry.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target macOS window handle.
    /// - `u32` - Physical surface width in pixels.
    /// - `u32` - Physical surface height in pixels.
    /// - `Color` - Render pass clear color.
    /// - `&[GpuBatch]` - Coalesced GPU primitive draw batches.
    ///
    /// # Returns
    ///
    /// - `Result<MacOsPresentTelemetry, PlatformError>` - Direct Metal presentation telemetry (`cpu_mirror_active = false`).
    pub fn present_metal_direct(
        &mut self,
        id: WindowId,
        width: u32,
        height: u32,
        clear_color: Color,
        batches: &[GpuBatch],
    ) -> Result<MacOsPresentTelemetry, PlatformError> {
        macos_with_autorelease_pool(|| -> Result<MacOsPresentTelemetry, PlatformError> {
            let needs_attach: bool = {
                let rec: &MacOsWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.metal_driver.is_none()
            };
            if needs_attach && !self.attach_metal_direct_driver(id) {
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    let mut failed: MacOsPresentTelemetry = rec.get_last_telemetry();
                    failed.set_failed_frames(failed.get_failed_frames().saturating_add(1));
                    rec.set_last_telemetry(failed);
                }
                return Err(PlatformError::SurfaceError(
                    ERR_MACOS_METAL_DIRECT_UNAVAILABLE.to_string(),
                ));
            }
            let (driver_arc, ns_window, should_reveal): (Arc<Mutex<NativeGpuDriver>>, usize, bool) = {
                let rec: &MacOsWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let MacOsWindowRecord { metal_driver, .. } = rec;
                let arc: Arc<Mutex<NativeGpuDriver>> = metal_driver.clone().ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_MACOS_METAL_DIRECT_UNAVAILABLE.to_string())
                })?;
                (
                    arc,
                    rec.get_ns_window(),
                    !rec.get_revealed() && rec.get_config().get_visible(),
                )
            };
            let (presented_time_ns, gpu_exec_ns): (u64, u64) = match driver_arc.lock() {
                Ok(mut drv) => {
                    let _: usize = drv.submit_batches(width, height, clear_color, batches)?;
                    (drv.get_last_presented_time_ns(), drv.get_last_gpu_exec_ns())
                }
                Err(_) => {
                    return Err(PlatformError::SurfaceError(
                        ERR_MACOS_METAL_DIRECT_UNAVAILABLE.to_string(),
                    ));
                }
            };
            if should_reveal {
                macos_reveal_native_window(ns_window);
            }
            let timing_source: MacOsPresentTimingSource = if presented_time_ns > 0 {
                MacOsPresentTimingSource::CompositorMeasured
            } else {
                MacOsPresentTimingSource::SubmissionProxy
            };
            let rec: &mut MacOsWindowRecord = self
                .get_mut_windows()
                .get_mut(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            if should_reveal {
                rec.set_revealed(true);
            }
            let mut tel: MacOsPresentTelemetry = rec.get_last_telemetry();
            tel.set_path(MacOsPresentationPath::GpuDirect);
            tel.set_cpu_mirror_active(false);
            tel.set_timing_source(timing_source);
            tel.set_presented_time_ns(presented_time_ns);
            tel.set_gpu_exec_ns(gpu_exec_ns);
            tel.set_upload_bytes(0);
            tel.set_direct_gpu_frames(tel.get_direct_gpu_frames().saturating_add(1));
            rec.set_presentation_path(MacOsPresentationPath::GpuDirect);
            rec.set_cpu_mirror_active(false);
            rec.set_last_telemetry(tel);
            Ok(tel)
        })
    }

    /// Presents `framebuffer` over the cleanly separated `CGImage` / `CALayer` software fallback (`cpu_mirror_active = true`).
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target macOS window handle.
    /// - `&Framebuffer` - Rendered RGBA8 CPU framebuffer.
    ///
    /// # Returns
    ///
    /// - `Result<MacOsPresentTelemetry, PlatformError>` - Software fallback presentation telemetry (`cpu_mirror_active = true`).
    pub fn present_software_fallback(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
    ) -> Result<MacOsPresentTelemetry, PlatformError> {
        macos_with_autorelease_pool(|| -> Result<MacOsPresentTelemetry, PlatformError> {
            let (layer_ptr, ns_window, should_reveal, recorded_scale): (usize, usize, bool, f32) =
                self.get_windows()
                    .get(&id)
                    .map(|rec: &MacOsWindowRecord| {
                        (
                            rec.get_metal_layer(),
                            rec.get_ns_window(),
                            !rec.get_revealed() && rec.get_config().get_visible(),
                            rec.get_state().get_scale_factor(),
                        )
                    })
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            if layer_ptr == 0 {
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    let mut failed: MacOsPresentTelemetry = rec.get_last_telemetry();
                    failed.set_path(MacOsPresentationPath::SoftwareCgImage);
                    failed.set_cpu_mirror_active(true);
                    failed.set_failed_frames(failed.get_failed_frames().saturating_add(1));
                    rec.set_presentation_path(MacOsPresentationPath::SoftwareCgImage);
                    rec.set_cpu_mirror_active(true);
                    rec.set_last_telemetry(failed);
                }
                return Err(PlatformError::SurfaceError(
                    ERR_MACOS_LAYER_MISSING.to_string(),
                ));
            }
            let live_scale: f32 = if ns_window != 0 {
                macos_window_backing_scale(ns_window as *mut c_void)
            } else {
                recorded_scale
            };
            if live_scale.is_finite() && live_scale > 0.0 {
                objc_send_void_f64(
                    layer_ptr as *mut c_void,
                    objc_sel(OBJC_SEL_SET_CONTENTS_SCALE),
                    live_scale as f64,
                );
            }
            let mut color_space: usize = self.get_cached_color_space();
            if color_space == 0 {
                color_space = macos_create_device_rgb_space();
                self.set_cached_color_space(color_space);
            }
            macos_present_cg_image(layer_ptr, color_space, framebuffer)?;
            if should_reveal {
                macos_reveal_native_window(ns_window);
            }
            let upload_bytes: u64 = framebuffer.get_pixels().len() as u64;
            let rec: &mut MacOsWindowRecord = self
                .get_mut_windows()
                .get_mut(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            if should_reveal {
                rec.set_revealed(true);
            }
            let mut tel: MacOsPresentTelemetry = rec.get_last_telemetry();
            tel.set_path(MacOsPresentationPath::SoftwareCgImage);
            tel.set_cpu_mirror_active(true);
            tel.set_timing_source(MacOsPresentTimingSource::SubmissionProxy);
            tel.set_presented_time_ns(0);
            tel.set_gpu_exec_ns(0);
            tel.set_upload_bytes(upload_bytes);
            tel.set_software_fallback_frames(tel.get_software_fallback_frames().saturating_add(1));
            rec.set_presentation_path(MacOsPresentationPath::SoftwareCgImage);
            rec.set_cpu_mirror_active(true);
            rec.set_last_telemetry(tel);
            Ok(tel)
        })
    }
}

/// `WindowController` implementation translating commands directly to AppKit calls.
impl WindowController for MacOsPlatform {
    /// Applies `command` directly onto the native `NSWindow` via `objc_msgSend`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform backend.
    /// - `WindowCommand` - Command to execute.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let ns_title: *mut c_void = macos_ns_string(&title);
                if record.get_ns_window() != 0 && !ns_title.is_null() {
                    let _: *mut c_void = objc_send_ptr1(
                        record.get_ns_window() as *mut c_void,
                        objc_sel(OBJC_SEL_SET_TITLE),
                        ns_title,
                    );
                }
                record.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let width_val: u32 = width.max(1);
                let height_val: u32 = height.max(1);
                if record.get_ns_window() != 0 {
                    objc_send_void_size(
                        record.get_ns_window() as *mut c_void,
                        objc_sel(OBJC_SEL_SET_CONTENT_SIZE),
                        CgSize {
                            width: width_val as f64,
                            height: height_val as f64,
                        },
                    );
                }
                let scale: f32 = if record.get_ns_window() != 0 {
                    macos_window_backing_scale(record.get_ns_window() as *mut c_void)
                } else {
                    record.get_state().get_scale_factor()
                };
                let phys_w: u32 = ((width_val as f32) * scale).round().max(1.0) as u32;
                let phys_h: u32 = ((height_val as f32) * scale).round().max(1.0) as u32;
                let layer_ptr: *mut c_void = record.get_metal_layer() as *mut c_void;
                if !layer_ptr.is_null() {
                    objc_send_void_f64(
                        layer_ptr,
                        objc_sel(OBJC_SEL_SET_CONTENTS_SCALE),
                        scale as f64,
                    );
                    objc_send_void_size(
                        layer_ptr,
                        objc_sel(OBJC_SEL_SET_DRAWABLE_SIZE),
                        CgSize {
                            width: phys_w as f64,
                            height: phys_h as f64,
                        },
                    );
                }
                record.get_mut_config().set_width(width_val);
                record.get_mut_config().set_height(height_val);
                record.get_mut_state().set_logical_width(width_val as f32);
                record.get_mut_state().set_logical_height(height_val as f32);
                record.get_mut_state().set_scale_factor(scale);
                record.get_mut_state().set_physical_width(phys_w);
                record.get_mut_state().set_physical_height(phys_h);
                self.get_mut_pending_events()
                    .push(WindowEvent::Resized(id, width_val, height_val, scale));
                Ok(())
            }
            WindowCommand::SetAlwaysOnTop(id, on_top) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if record.get_ns_window() != 0 {
                    let level: isize = if on_top {
                        NS_FLOATING_WINDOW_LEVEL
                    } else {
                        NS_NORMAL_WINDOW_LEVEL
                    };
                    objc_send_void_isize(
                        record.get_ns_window() as *mut c_void,
                        objc_sel(OBJC_SEL_SET_LEVEL),
                        level,
                    );
                }
                record.get_mut_config().set_always_on_top(on_top);
                Ok(())
            }
            WindowCommand::SetVisible(id, visible) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if record.get_ns_window() != 0 {
                    let sel_name: &'static str = if visible {
                        OBJC_SEL_MAKE_KEY_FRONT
                    } else {
                        OBJC_SEL_ORDER_OUT
                    };
                    let _: *mut c_void = objc_send_ptr1(
                        record.get_ns_window() as *mut c_void,
                        objc_sel(sel_name),
                        null_mut(),
                    );
                }
                record.set_revealed(visible);
                record.get_mut_config().set_visible(visible);
                Ok(())
            }
            WindowCommand::SetFullscreen(id, mode) => {
                let mut pending_resize: Option<(u32, u32, f32)> = None;
                let mut pending_safe: Option<SafeAreaInsets> = None;
                {
                    let record: &mut MacOsWindowRecord = self
                        .get_mut_windows()
                        .get_mut(&id)
                        .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                    let win_ptr: *mut c_void = record.get_ns_window() as *mut c_void;
                    let view_ptr: *mut c_void = record.get_ns_view() as *mut c_void;
                    let layer_ptr: *mut c_void = record.get_metal_layer() as *mut c_void;
                    if !win_ptr.is_null() {
                        let cur_mask: usize =
                            objc_send_usize0(win_ptr, objc_sel(OBJC_SEL_STYLE_MASK));
                        let in_space_fs: bool = (cur_mask & NS_WINDOW_STYLE_FULLSCREEN) != 0;
                        match mode {
                            FullscreenMode::Borderless => {
                                if !in_space_fs {
                                    if record.get_saved_windowed_frame().is_none() {
                                        let cur_frame: Option<CgRect> =
                                            macos_objc_rect(win_ptr, objc_sel(OBJC_SEL_FRAME));
                                        record.set_saved_windowed_frame(cur_frame);
                                        record.set_saved_style_mask(cur_mask);
                                    }
                                    if let Some(screen_frame) =
                                        macos_screen_frame_for_window(win_ptr)
                                    {
                                        macos_set_immersive_presentation(true);
                                        objc_send_void_isize(
                                            win_ptr,
                                            objc_sel(OBJC_SEL_SET_STYLE_MASK),
                                            NS_WINDOW_STYLE_BORDERLESS as isize,
                                        );
                                        macos_set_window_frame(win_ptr, screen_frame);
                                    }
                                }
                                let next_safe: SafeAreaInsets = SafeAreaInsets::default();
                                if record.get_state().get_safe_area() != next_safe {
                                    record.get_mut_state().set_safe_area(next_safe);
                                    pending_safe = Some(next_safe);
                                }
                            }
                            FullscreenMode::Exclusive => {
                                if let Some(saved_frame) = record.get_saved_windowed_frame() {
                                    macos_set_immersive_presentation(false);
                                    let saved_mask: usize = record.get_saved_style_mask();
                                    objc_send_void_isize(
                                        win_ptr,
                                        objc_sel(OBJC_SEL_SET_STYLE_MASK),
                                        saved_mask as isize,
                                    );
                                    macos_set_window_frame(win_ptr, saved_frame);
                                    record.set_saved_windowed_frame(None);
                                }
                                if !in_space_fs {
                                    let _: *mut c_void = objc_send_ptr1(
                                        win_ptr,
                                        objc_sel(OBJC_SEL_TOGGLE_FULLSCREEN),
                                        null_mut(),
                                    );
                                }
                                let next_safe: SafeAreaInsets = SafeAreaInsets::default();
                                if record.get_state().get_safe_area() != next_safe {
                                    record.get_mut_state().set_safe_area(next_safe);
                                    pending_safe = Some(next_safe);
                                }
                            }
                            FullscreenMode::Windowed => {
                                macos_set_immersive_presentation(false);
                                if let Some(saved_frame) = record.get_saved_windowed_frame() {
                                    let saved_mask: usize = record.get_saved_style_mask();
                                    record.set_saved_windowed_frame(None);
                                    objc_send_void_isize(
                                        win_ptr,
                                        objc_sel(OBJC_SEL_SET_STYLE_MASK),
                                        saved_mask as isize,
                                    );
                                    if (saved_mask & NS_WINDOW_STYLE_TITLED) != 0 {
                                        objc_send_void_bool(
                                            win_ptr,
                                            objc_sel(OBJC_SEL_SET_TITLEBAR_TRANSPARENT),
                                            true,
                                        );
                                        objc_send_void_isize(
                                            win_ptr,
                                            objc_sel(OBJC_SEL_SET_TITLE_VISIBILITY),
                                            1,
                                        );
                                        let ns_title: *mut c_void =
                                            macos_ns_string(record.get_config().get_title());
                                        if !ns_title.is_null() {
                                            let _: *mut c_void = objc_send_ptr1(
                                                win_ptr,
                                                objc_sel(OBJC_SEL_SET_TITLE),
                                                ns_title,
                                            );
                                        }
                                    }
                                    macos_set_window_frame(win_ptr, saved_frame);
                                } else if in_space_fs
                                    && record.get_state().get_fullscreen()
                                        == FullscreenMode::Exclusive
                                {
                                    let _: *mut c_void = objc_send_ptr1(
                                        win_ptr,
                                        objc_sel(OBJC_SEL_TOGGLE_FULLSCREEN),
                                        null_mut(),
                                    );
                                }
                                let next_safe: SafeAreaInsets =
                                    if record.get_config().get_decorations() && !in_space_fs {
                                        SafeAreaInsets::new(28.0, 0.0, 0.0, 0.0)
                                    } else {
                                        SafeAreaInsets::default()
                                    };
                                if record.get_state().get_safe_area() != next_safe {
                                    record.get_mut_state().set_safe_area(next_safe);
                                    pending_safe = Some(next_safe);
                                }
                            }
                        }
                        if let Some((span_width, span_height)) = macos_view_logical_size(view_ptr) {
                            let scale: f32 = macos_window_backing_scale(win_ptr);
                            let prev_w: u32 = record.get_state().get_logical_width().round() as u32;
                            let prev_h: u32 =
                                record.get_state().get_logical_height().round() as u32;
                            let prev_scale: f32 = record.get_state().get_scale_factor();
                            if span_width != prev_w
                                || span_height != prev_h
                                || (scale - prev_scale).abs() > 0.01
                            {
                                let phys_w: u32 =
                                    ((span_width as f32) * scale).round().max(1.0) as u32;
                                let phys_h: u32 =
                                    ((span_height as f32) * scale).round().max(1.0) as u32;
                                if !layer_ptr.is_null() {
                                    objc_send_void_f64(
                                        layer_ptr,
                                        objc_sel(OBJC_SEL_SET_CONTENTS_SCALE),
                                        scale as f64,
                                    );
                                    objc_send_void_size(
                                        layer_ptr,
                                        objc_sel(OBJC_SEL_SET_DRAWABLE_SIZE),
                                        CgSize {
                                            width: phys_w as f64,
                                            height: phys_h as f64,
                                        },
                                    );
                                }
                                record.get_mut_state().set_logical_width(span_width as f32);
                                record
                                    .get_mut_state()
                                    .set_logical_height(span_height as f32);
                                record.get_mut_state().set_scale_factor(scale);
                                record.get_mut_state().set_physical_width(phys_w);
                                record.get_mut_state().set_physical_height(phys_h);
                                pending_resize = Some((span_width, span_height, scale));
                            }
                        }
                    }
                    record.get_mut_config().set_fullscreen(mode);
                    record.get_mut_state().set_fullscreen(mode);
                }
                if let Some(safe) = pending_safe {
                    self.get_mut_pending_events()
                        .push(WindowEvent::SafeAreaChanged(id, safe));
                }
                if let Some((weight_val, half_extent, scale)) = pending_resize {
                    self.get_mut_pending_events().push(WindowEvent::Resized(
                        id,
                        weight_val,
                        half_extent,
                        scale,
                    ));
                }
                Ok(())
            }
            WindowCommand::Close(id) => {
                let record: MacOsWindowRecord = self
                    .get_mut_windows()
                    .remove(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if record.get_ns_view() != 0
                    && MACOS_PRIMARY_CONTENT_VIEW.load(Ordering::Acquire) as usize
                        == record.get_ns_view()
                {
                    let _: bool = macos_webview_destroy();
                    MACOS_PRIMARY_CONTENT_VIEW.store(null_mut(), Ordering::Release);
                }
                if record.get_ns_window() != 0 {
                    let _: *mut c_void = objc_send_ptr1(
                        record.get_ns_window() as *mut c_void,
                        objc_sel(OBJC_SEL_SET_DELEGATE),
                        null_mut(),
                    );
                    let _: *mut c_void = objc_send_ptr0(
                        record.get_ns_window() as *mut c_void,
                        objc_sel(OBJC_SEL_CLOSE),
                    );
                }
                if record.get_ns_delegate() != 0 {
                    let _: *mut c_void = objc_send_ptr0(
                        record.get_ns_delegate() as *mut c_void,
                        objc_sel(OBJC_SEL_OBJC_RELEASE),
                    );
                }
                if self.get_windows().is_empty() && self.get_display_link() != 0 {
                    macos_destroy_display_link(self.get_display_link());
                    self.set_display_link(0);
                }
                Ok(())
            }
            WindowCommand::SetDecorations(id, decorations) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let mask: isize = if decorations {
                    (NS_WINDOW_STYLE_TITLED
                        | NS_WINDOW_STYLE_CLOSABLE
                        | NS_WINDOW_STYLE_MINIATURIZABLE
                        | NS_WINDOW_STYLE_RESIZABLE) as isize
                } else {
                    NS_WINDOW_STYLE_BORDERLESS as isize
                };
                if record.get_ns_window() != 0 {
                    objc_send_void_isize(
                        record.get_ns_window() as *mut c_void,
                        objc_sel(OBJC_SEL_SET_STYLE_MASK),
                        mask,
                    );
                }
                record.get_mut_config().set_decorations(decorations);
                Ok(())
            }
            WindowCommand::SetPosition(id, pos_x, pos_y) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                record.get_mut_config().set_position(Some((pos_x, pos_y)));
                Ok(())
            }
            WindowCommand::SetResizable(id, resizable) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                record.get_mut_config().set_resizable(resizable);
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                record.get_mut_config().get_mut_render().set_mode(mode);
                Ok(())
            }
            WindowCommand::RequestRedraw(id) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                self.get_mut_pending_events()
                    .push(WindowEvent::RedrawRequested(id));
                Ok(())
            }
            WindowCommand::SetCursor(id, cursor) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                let cls: *mut c_void = objc_class(OBJC_CLS_NS_CURSOR);
                if !cls.is_null() {
                    let sel_name: &'static str = match cursor {
                        CursorIcon::Pointer => OBJC_SEL_POINTING_HAND_CURSOR,
                        CursorIcon::Text => OBJC_SEL_IBEAM_CURSOR,
                        CursorIcon::Grab => OBJC_SEL_OPEN_HAND_CURSOR,
                        CursorIcon::Grabbing => OBJC_SEL_CLOSED_HAND_CURSOR,
                        CursorIcon::NotAllowed => OBJC_SEL_NOT_ALLOWED_CURSOR,
                        CursorIcon::Default
                        | CursorIcon::Crosshair
                        | CursorIcon::Move
                        | CursorIcon::EwResize
                        | CursorIcon::NsResize => OBJC_SEL_ARROW_CURSOR,
                    };
                    let ns_cursor: *mut c_void = objc_send_ptr0(cls, objc_sel(sel_name));
                    let _: *mut c_void = objc_send_ptr0(ns_cursor, objc_sel(OBJC_SEL_SET_CURSOR));
                }
                Ok(())
            }
            WindowCommand::SetIme(id, _, _) | WindowCommand::SetStatusBarStyle(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for native macOS.
impl PlatformBackend for MacOsPlatform {
    /// Returns `PlatformKind::MacOs`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform backend reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::MacOs`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::MacOs
    }

    /// Returns macOS desktop capability flags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform backend reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - macOS capabilities.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(PlatformKind::MacOs)
    }

    /// Creates a real AppKit `NSWindow` + `CAMetalLayer`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS backend.
    /// - `&WindowConfig` - Declarative window settings.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initial window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        macos_with_autorelease_pool(|| -> Result<WindowState, PlatformError> {
            let (ns_window, ns_view, metal_layer, ns_delegate): (usize, usize, usize, usize) =
                macos_create_native_window(config, self.get_active_present_mode())?;
            if self.get_display_link() == 0 {
                let display_list: usize = macos_create_display_link();
                self.set_display_link(display_list);
                if self.get_pump_paused() {
                    macos_set_display_link_paused(display_list, true);
                }
            }
            let id: WindowId = WindowId::new(self.get_next_id());
            self.set_next_id(self.get_next_id().wrapping_add(1));
            let win_ptr: *mut c_void = ns_window as *mut c_void;
            let scale: f32 = if !win_ptr.is_null() {
                macos_window_backing_scale(win_ptr)
            } else {
                macos_backing_scale_factor()
            };
            if metal_layer != 0 {
                let (log_w, log_h): (f64, f64) =
                    macos_view_logical_size_f64(ns_view as *mut c_void)
                        .unwrap_or((config.get_width() as f64, config.get_height() as f64));
                objc_send_void_f64(
                    metal_layer as *mut c_void,
                    objc_sel(OBJC_SEL_SET_CONTENTS_SCALE),
                    scale as f64,
                );
                objc_send_void_size(
                    metal_layer as *mut c_void,
                    objc_sel(OBJC_SEL_SET_DRAWABLE_SIZE),
                    CgSize {
                        width: (log_w * (scale as f64)).round().max(1.0),
                        height: (log_h * (scale as f64)).round().max(1.0),
                    },
                );
            }
            let screen_ptr: usize = macos_window_screen_ptr(win_ptr);
            let hz: f32 = macos_display_link_refresh_hz(self.get_display_link())
                .unwrap_or_else(|| macos_window_refresh_rate_hz(win_ptr))
                .max(macos_window_refresh_rate_hz(win_ptr));
            self.set_cached_refresh_hz(hz);
            let mut state: WindowState = WindowState::from_config(id, config, scale);
            state
                .get_mut_display()
                .set_refresh_rate_hz(hz.round() as u32);
            state.set_system_theme(macos_system_theme());
            if config.get_decorations() {
                state.set_safe_area(SafeAreaInsets::new(28.0, 0.0, 0.0, 0.0));
            }
            let want_direct_metal: bool =
                config.get_render().get_mode() != RenderMode::Software && metal_layer != 0;
            let metal_driver: Option<Arc<Mutex<NativeGpuDriver>>> = if want_direct_metal {
                let mut drv: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
                if drv.get_device_handle() != 0 && drv.get_pipeline_handle() != 0 {
                    drv.attach_metal_layer(metal_layer);
                    Some(Arc::new(Mutex::new(drv)))
                } else {
                    None
                }
            } else {
                None
            };
            let initial_path: MacOsPresentationPath = Self::select_presentation_path(
                config.get_render().get_mode(),
                metal_driver.is_some(),
            );
            let initial_cpu_mirror: bool = initial_path != MacOsPresentationPath::GpuDirect;
            self.get_mut_windows().insert(
                id,
                MacOsWindowRecord {
                    config: config.clone(),
                    state,
                    ns_window,
                    ns_view,
                    metal_layer,
                    ns_delegate,
                    revealed: false,
                    last_screen_ptr: screen_ptr,
                    saved_windowed_frame: None,
                    saved_style_mask: 0,
                    presentation_path: initial_path,
                    cpu_mirror_active: initial_cpu_mirror,
                    last_telemetry: MacOsPresentTelemetry {
                        path: initial_path,
                        cpu_mirror_active: initial_cpu_mirror,
                        timing_source: MacOsPresentTimingSource::Unobservable,
                        presented_time_ns: 0,
                        gpu_exec_ns: 0,
                        upload_bytes: 0,
                        direct_gpu_frames: 0,
                        software_fallback_frames: 0,
                        failed_frames: 0,
                    },
                    metal_driver,
                },
            );
            Ok(state)
        })
    }

    /// Returns live `WindowState` for `id`.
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
        self.get_windows()
            .get(&id)
            .map(MacOsWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::AppKit` carrying `NSWindow`, `NSView`, and `CAMetalLayer` pointers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Native AppKit pointers.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::AppKit {
                ns_window: rec.get_ns_window(),
                ns_view: rec.get_ns_view(),
                metal_layer: rec.get_metal_layer(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Pumps pending AppKit events, detects closed windows, and drains queued macOS window events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        let mut pumped: Vec<WindowEvent> = Vec::new();
        macos_with_autorelease_pool(|| {
            macos_pump_events(self.get_windows(), &mut pumped);
        });
        self.finish_native_events(pumped)
    }

    /// Phase-1 two-phase AppKit event dequeue separating `nextEventMatchingMask:` from modal `sendEvent:`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `NativeEventWait` - Non-blocking poll or kernel blocking wait policy.
    ///
    /// # Returns
    ///
    /// - `NativeEventBatch` - Translated events plus retained `NSEvent*` modal tokens.
    fn dequeue_native_events(&mut self, wait: NativeEventWait) -> NativeEventBatch {
        let mut events: Vec<WindowEvent> = Vec::new();
        let mut modal_tokens: Vec<NativeModalToken> = Vec::new();
        let effective_wait: NativeEventWait = if self.get_pending_events().is_empty() {
            wait
        } else {
            NativeEventWait::Poll
        };
        macos_with_autorelease_pool(|| {
            macos_dequeue_native_events(
                self.get_windows(),
                effective_wait,
                &mut events,
                &mut modal_tokens,
            );
        });
        NativeEventBatch {
            events,
            modal_tokens,
            needs_post_sync: true,
        }
    }

    /// Phase-3 post-modal AppKit synchronization scanning focus, resize, close, theme, and pasteboard transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `Vec<WindowEvent>` - Events collected during Phase-1 dequeue.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Combined ordered pending window events.
    fn finish_native_events(&mut self, pumped: Vec<WindowEvent>) -> Vec<WindowEvent> {
        macos_with_autorelease_pool(|| -> Vec<WindowEvent> {
            let mut resized_events: Vec<(WindowId, u32, u32, f32)> = Vec::new();
            let mut focus_events: Vec<(WindowId, bool)> = Vec::new();
            let mut closed_ids: Vec<WindowId> = Vec::new();
            let app_hidden: bool = macos_app_is_hidden();
            let mut any_miniaturized: bool = false;
            let mut primary_wid: Option<WindowId> = None;
            let mut updated_refresh_hz: Option<f32> = None;
            for (id, rec) in self.get_mut_windows().iter_mut() {
                if primary_wid.is_none() {
                    primary_wid = Some(*id);
                }
                let win_ptr: *mut c_void = rec.get_ns_window() as *mut c_void;
                if !win_ptr.is_null() {
                    let is_mini: bool =
                        objc_send_bool0(win_ptr, objc_sel(OBJC_SEL_IS_MINIATURIZED));
                    if is_mini {
                        any_miniaturized = true;
                        continue;
                    }
                    if app_hidden {
                        continue;
                    }
                    let is_visible: bool = objc_send_bool0(win_ptr, objc_sel(OBJC_SEL_IS_VISIBLE));
                    if !rec.get_revealed() && is_visible {
                        rec.set_revealed(true);
                    }
                    if rec.get_revealed() && rec.get_config().get_visible() && !is_visible {
                        closed_ids.push(*id);
                        continue;
                    }
                    let is_key: bool = objc_send_bool0(win_ptr, objc_sel(OBJC_SEL_IS_KEY_WINDOW));
                    if is_key != rec.get_state().get_focused() {
                        rec.get_mut_state().set_focused(is_key);
                        focus_events.push((*id, is_key));
                    }
                    let cur_screen: usize = macos_window_screen_ptr(win_ptr);
                    if cur_screen != 0 && cur_screen != rec.get_last_screen_ptr() {
                        rec.set_last_screen_ptr(cur_screen);
                        let screen_hz: f32 = macos_window_refresh_rate_hz(win_ptr);
                        rec.get_mut_state()
                            .get_mut_display()
                            .set_refresh_rate_hz(screen_hz.round() as u32);
                        updated_refresh_hz = Some(screen_hz);
                    }
                }
                let view_ptr: *mut c_void = rec.get_ns_view() as *mut c_void;
                if let Some((width_val, height_val)) = macos_view_logical_size(view_ptr) {
                    let prev_w: u32 = rec.get_state().get_logical_width().round() as u32;
                    let prev_h: u32 = rec.get_state().get_logical_height().round() as u32;
                    let prev_scale: f32 = rec.get_state().get_scale_factor();
                    let scale: f32 = macos_window_backing_scale(win_ptr);
                    if width_val != prev_w
                        || height_val != prev_h
                        || (scale - prev_scale).abs() > 0.01
                    {
                        let phys_w: u32 = ((width_val as f32) * scale).round().max(1.0) as u32;
                        let phys_h: u32 = ((height_val as f32) * scale).round().max(1.0) as u32;
                        let layer_ptr: *mut c_void = rec.get_metal_layer() as *mut c_void;
                        if !layer_ptr.is_null() {
                            objc_send_void_f64(
                                layer_ptr,
                                objc_sel(OBJC_SEL_SET_CONTENTS_SCALE),
                                scale as f64,
                            );
                            objc_send_void_size(
                                layer_ptr,
                                objc_sel(OBJC_SEL_SET_DRAWABLE_SIZE),
                                CgSize {
                                    width: phys_w as f64,
                                    height: phys_h as f64,
                                },
                            );
                        }
                        rec.get_mut_state().set_logical_width(width_val as f32);
                        rec.get_mut_state().set_logical_height(height_val as f32);
                        rec.get_mut_state().set_scale_factor(scale);
                        rec.get_mut_state().set_physical_width(phys_w);
                        rec.get_mut_state().set_physical_height(phys_h);
                        resized_events.push((*id, width_val, height_val, scale));
                    }
                }
            }
            if let Some(hz) = updated_refresh_hz {
                self.set_cached_refresh_hz(hz);
            }
            let was_background: bool = self.get_last_miniaturized() || self.get_last_app_hidden();
            let in_background: bool = any_miniaturized || app_hidden;
            self.set_last_miniaturized(any_miniaturized);
            self.set_last_app_hidden(app_hidden);
            if in_background != was_background {
                if in_background && let Some(wid) = primary_wid {
                    self.get_mut_pending_events()
                        .push(WindowEvent::PointerCancel(wid, 0));
                }
                let lc_ev: SystemEvent = if in_background {
                    SystemEvent::Background
                } else {
                    SystemEvent::Foreground
                };
                self.get_mut_pending_events()
                    .push(WindowEvent::System(lc_ev));
            }
            let app_active: bool = macos_app_is_active();
            let became_active: bool = app_active && !self.get_last_app_active();
            if app_active != self.get_last_app_active() {
                self.set_last_app_active(app_active);
                if !in_background {
                    let act_ev: SystemEvent = if app_active {
                        SystemEvent::Foreground
                    } else {
                        SystemEvent::Inactive
                    };
                    self.get_mut_pending_events()
                        .push(WindowEvent::System(act_ev));
                }
            }
            if became_active || self.should_poll_slow_system_state() {
                self.mark_slow_system_polled();
                let cur_theme: ThemeMode = macos_system_theme();
                if cur_theme != self.get_last_theme() {
                    self.set_last_theme(cur_theme);
                    if let Some(wid) = primary_wid {
                        self.get_mut_pending_events()
                            .push(WindowEvent::ThemeChanged(wid, cur_theme));
                    } else {
                        self.get_mut_pending_events()
                            .push(WindowEvent::System(SystemEvent::ThemeChanged(cur_theme)));
                    }
                }
                let cur_low_power: bool = macos_low_power_mode();
                if cur_low_power != self.get_last_low_power() {
                    self.set_last_low_power(cur_low_power);
                    self.get_mut_pending_events().push(WindowEvent::System(
                        SystemEvent::LowPowerModeChanged(cur_low_power),
                    ));
                }
                let cur_pb: isize = macos_pasteboard_change_count();
                let prev_pb: isize = self.get_last_pasteboard_count();
                if prev_pb >= 0 && cur_pb != prev_pb {
                    self.get_mut_pending_events()
                        .push(WindowEvent::System(SystemEvent::ClipboardChanged));
                }
                self.set_last_pasteboard_count(cur_pb);
            }
            for (id, focused) in focus_events.into_iter() {
                if !focused {
                    self.get_mut_pending_events()
                        .push(WindowEvent::PointerCancel(id, 0));
                }
                self.get_mut_pending_events()
                    .push(WindowEvent::Focused(id, focused));
            }
            for (id, span_width, span_height, scale) in resized_events.into_iter() {
                self.get_mut_pending_events().push(WindowEvent::Resized(
                    id,
                    span_width,
                    span_height,
                    scale,
                ));
            }
            self.get_mut_pending_events().extend(pumped);
            for id in closed_ids.into_iter() {
                self.get_mut_pending_events()
                    .push(WindowEvent::CloseRequested(id));
            }
            take(self.get_mut_pending_events())
        })
    }

    /// Blocks inside AppKit's kernel run loop until an OS event arrives, consuming zero CPU while backgrounded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Events received upon wake.
    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        macos_with_autorelease_pool(|| {
            if self.get_pending_events().is_empty() && !self.get_windows().is_empty() {
                let mut waited: Vec<WindowEvent> = Vec::new();
                macos_wait_next_event(self.get_windows(), &mut waited);
                self.get_mut_pending_events().extend(waited);
            }
        });
        self.poll_events()
    }

    /// Blocks in AppKit's event queue with zero CPU usage until an OS event arrives or `timeout_ms` elapses.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `u32` - Maximum wait duration in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Events received upon wake (empty on timeout).
    fn wait_for_events_timeout(&mut self, timeout_ms: u32) -> Vec<WindowEvent> {
        macos_with_autorelease_pool(|| {
            if self.get_pending_events().is_empty() && !self.get_windows().is_empty() {
                let mut waited: Vec<WindowEvent> = Vec::new();
                macos_wait_next_event_timeout(self.get_windows(), &mut waited, Some(timeout_ms));
                self.get_mut_pending_events().extend(waited);
            }
        });
        self.poll_events()
    }

    /// Updates macOS background frame-pump pause state and stops/starts `CVDisplayLink`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `bool` - `true` when paused in background; `false` when active.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
        macos_set_display_link_paused(self.get_display_link(), paused);
    }

    /// Returns whether the macOS frame pump is currently paused for background freeze.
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

    /// Blits the RGBA8 `Framebuffer` directly onto the window's `CALayer` via CoreGraphics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `WindowId` - Target window handle.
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
        let _: MacOsPresentTelemetry = self.present_software_fallback(id, framebuffer)?;
        Ok(())
    }

    /// Presents compiled 64-byte GPU primitive batches directly onto `CAMetalLayer` with incremental glyph atlas upload and Dual-Kawase blur.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `WindowId` - Target window handle.
    /// - `&GpuFrameSubmission` - Direct-GPU frame payload.
    ///
    /// # Returns
    ///
    /// - `Result<GpuPresentReceipt, PlatformError>` - Direct Metal presentation telemetry receipt.
    fn present_gpu_frame(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        let needs_attach: bool = {
            let rec: &MacOsWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            rec.metal_driver.is_none()
        };
        if needs_attach && !self.attach_metal_direct_driver(id) {
            return Ok(GpuPresentReceipt::default());
        }
        let (driver_arc, ns_window, should_reveal): (Arc<Mutex<NativeGpuDriver>>, usize, bool) = {
            let rec: &MacOsWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let MacOsWindowRecord { metal_driver, .. } = rec;
            let Some(arc) = metal_driver.clone() else {
                return Ok(GpuPresentReceipt::default());
            };
            (
                arc,
                rec.get_ns_window(),
                !rec.get_revealed() && rec.get_config().get_visible(),
            )
        };
        let (blur_draws, presented_time_ns, gpu_exec_ns): (usize, u64, u64) = match driver_arc
            .lock()
        {
            Ok(mut drv) => {
                if let Some(atlas) = submission.glyph_atlas_r8_ref()
                    && atlas.get_width() > 0
                    && atlas.get_height() > 0
                {
                    let atlas_w: u32 = atlas.get_width();
                    let atlas_h: u32 = atlas.get_height();
                    let stride: usize = atlas_w as usize;
                    let pixels: &[u8] = atlas.get_pixels().as_slice();
                    if submission.get_glyph_dirty_rects().is_empty() {
                        let _: bool = drv.upload_texture_dirty_rect(
                            GpuAtlasPixelFormat::R8Unorm,
                            0,
                            (atlas_w, atlas_h),
                            (0, 0, atlas_w, atlas_h),
                            pixels,
                            stride,
                        );
                    } else {
                        for rect in submission.get_glyph_dirty_rects().iter() {
                            if let Some(clamped) = rect.clamp_to(atlas_w, atlas_h) {
                                let off: usize = (clamped.get_y() as usize)
                                    .saturating_mul(stride)
                                    .saturating_add(clamped.get_x() as usize);
                                if off < pixels.len() {
                                    let _: bool = drv.upload_texture_dirty_rect(
                                        GpuAtlasPixelFormat::R8Unorm,
                                        0,
                                        (atlas_w, atlas_h),
                                        (
                                            clamped.get_x(),
                                            clamped.get_y(),
                                            clamped.get_width(),
                                            clamped.get_height(),
                                        ),
                                        &pixels[off..],
                                        stride,
                                    );
                                }
                            }
                        }
                    }
                }
                if let Some(atlas) = submission.image_atlas_rgba8_ref()
                    && atlas.get_width() > 0
                    && atlas.get_height() > 0
                {
                    let atlas_w: u32 = atlas.get_width();
                    let atlas_h: u32 = atlas.get_height();
                    let stride: usize = (atlas_w as usize).saturating_mul(4);
                    let pixels: &[u8] = atlas.get_pixels().as_slice();
                    if submission.get_image_dirty_rects().is_empty() {
                        let _: bool = drv.upload_texture_dirty_rect(
                            GpuAtlasPixelFormat::Rgba8Unorm,
                            2,
                            (atlas_w, atlas_h),
                            (0, 0, atlas_w, atlas_h),
                            pixels,
                            stride,
                        );
                    } else {
                        for rect in submission.get_image_dirty_rects().iter() {
                            if let Some(clamped) = rect.clamp_to(atlas_w, atlas_h) {
                                let off: usize = (clamped.get_y() as usize)
                                    .saturating_mul(stride)
                                    .saturating_add((clamped.get_x() as usize).saturating_mul(4));
                                if off < pixels.len() {
                                    let _: bool = drv.upload_texture_dirty_rect(
                                        GpuAtlasPixelFormat::Rgba8Unorm,
                                        2,
                                        (atlas_w, atlas_h),
                                        (
                                            clamped.get_x(),
                                            clamped.get_y(),
                                            clamped.get_width(),
                                            clamped.get_height(),
                                        ),
                                        &pixels[off..],
                                        stride,
                                    );
                                }
                            }
                        }
                    }
                }
                if submission.get_external_texture_handle() != 0 {
                    drv.set_external_texture(submission.get_external_texture_handle());
                }
                let _: usize = drv.submit_batches_with_scene_pass(
                    submission.get_width(),
                    submission.get_height(),
                    submission.get_clear_color(),
                    submission.get_batches().as_slice(),
                    submission.gpu_scene_pass_ref(),
                )?;
                (
                    submission.get_blur_passes().len(),
                    drv.get_last_presented_time_ns(),
                    drv.get_last_gpu_exec_ns(),
                )
            }
            Err(_) => {
                return Err(PlatformError::SurfaceError(
                    ERR_MACOS_METAL_DIRECT_UNAVAILABLE.to_string(),
                ));
            }
        };
        if should_reveal {
            macos_with_autorelease_pool(|| {
                macos_reveal_native_window(ns_window);
            });
        }
        let timing_source: MacOsPresentTimingSource = if presented_time_ns > 0 {
            MacOsPresentTimingSource::CompositorMeasured
        } else {
            MacOsPresentTimingSource::SubmissionProxy
        };
        let rec: &mut MacOsWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if should_reveal {
            rec.set_revealed(true);
        }
        let mut tel: MacOsPresentTelemetry = rec.get_last_telemetry();
        tel.set_path(MacOsPresentationPath::GpuDirect);
        tel.set_cpu_mirror_active(false);
        tel.set_timing_source(timing_source);
        tel.set_presented_time_ns(presented_time_ns);
        tel.set_gpu_exec_ns(gpu_exec_ns);
        tel.set_upload_bytes(0);
        tel.set_direct_gpu_frames(tel.get_direct_gpu_frames().saturating_add(1));
        rec.set_presentation_path(MacOsPresentationPath::GpuDirect);
        rec.set_cpu_mirror_active(false);
        rec.set_last_telemetry(tel);
        Ok(GpuPresentReceipt::new(
            true,
            submission
                .get_batches()
                .len()
                .saturating_add(blur_draws.saturating_mul(2)),
            submission.total_primitive_count(),
            presented_time_ns,
            gpu_exec_ns,
            false,
        ))
    }

    /// Reads cached clipboard text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Clipboard text if present.
    fn read_clipboard(&self) -> Option<String> {
        let Self {
            clipboard_cache, ..
        } = self;
        clipboard_cache.clone()
    }

    /// Writes `text` into the clipboard cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `&str` - Text to store.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Write status.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.set_clipboard_cache(Some(text.to_string()));
        let _: bool = write_system_clipboard(text);
        Ok(())
    }

    /// Queries macOS dark/light appearance directly from AppKit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active macOS system appearance.
    fn system_theme(&self) -> ThemeMode {
        macos_system_theme()
    }

    /// Queries the native macOS display refresh rate via `NSScreen.maximumFramesPerSecond`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active display refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        let cached: f32 = self.get_cached_refresh_hz();
        if let Some(dl_hz) = macos_display_link_refresh_hz(self.get_display_link()) {
            return dl_hz.max(cached);
        }
        if cached >= MIN_REFRESH_RATE_HZ {
            return cached;
        }
        let win_ptr: *mut c_void = self
            .get_windows()
            .values()
            .next()
            .map(|rec: &MacOsWindowRecord| rec.get_ns_window() as *mut c_void)
            .unwrap_or(null_mut());
        macos_window_refresh_rate_hz(win_ptr)
    }

    /// Configures `CAMetalLayer.displaySyncEnabled` across all open macOS windows to honor `mode`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `PresentMode` - Requested presentation synchronization policy.
    fn set_present_mode(&mut self, mode: PresentMode) {
        self.set_active_present_mode(mode);
        let sync_enabled: bool = metal_preferred_display_sync_enabled_for_mode(mode);
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for wid in ids.into_iter() {
            let _: Result<(), PlatformError> = self.set_display_sync_enabled(wid, sync_enabled);
        }
    }

    /// Returns the active macOS presentation synchronization mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PresentMode` - Active macOS presentation synchronization policy.
    fn present_mode(&self) -> PresentMode {
        self.get_active_present_mode()
    }

    /// Resolves a managed `WindowId` matching raw `NSWindow*` address `native_window`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `usize` - Raw `NSWindow*` pointer address.
    ///
    /// # Returns
    ///
    /// - `Option<WindowId>` - Matching window identifier when open.
    fn window_id_for_native_handle(&self, native_window: usize) -> Option<WindowId> {
        self.get_windows().iter().find_map(
            |(id, rec): (&WindowId, &MacOsWindowRecord)| -> Option<WindowId> {
                if rec.get_ns_window() == native_window {
                    Some(*id)
                } else {
                    None
                }
            },
        )
    }

    /// Updates `CAMetalLayer.presentsWithTransaction` and the attached Metal driver during interactive macOS live window resizing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `WindowId` - Target window handle.
    /// - `bool` - `true` while interactive live resize is active; `false` when finished.
    fn set_live_resize_active(&mut self, id: WindowId, active: bool) {
        let Some(rec) = self.get_mut_windows().get_mut(&id) else {
            return;
        };
        let layer_ptr: *mut c_void = rec.get_metal_layer() as *mut c_void;
        if !layer_ptr.is_null() {
            objc_send_void_bool(
                layer_ptr,
                objc_sel(OBJC_SEL_SET_PRESENTS_WITH_TRANSACTION),
                active,
            );
        }
        let MacOsWindowRecord { metal_driver, .. } = rec;
        if let Some(driver_arc) = metal_driver.as_ref()
            && let Ok(mut drv) = driver_arc.lock()
        {
            drv.set_present_with_transaction(active);
        }
    }

    /// Immediately updates `CAMetalLayer` scale/drawableSize and `MacOsWindowRecord` geometry during synchronous macOS live resize callbacks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `WindowId` - Target window handle.
    /// - `u32` - Logical content width in points.
    /// - `u32` - Logical content height in points.
    /// - `u32` - Physical surface width in pixels.
    /// - `u32` - Physical surface height in pixels.
    /// - `f32` - Display backing scale factor.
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
        let safe_scale: f32 = clamp_viewport_scale(scale_factor);
        let layer_ptr: *mut c_void = rec.get_metal_layer() as *mut c_void;
        if !layer_ptr.is_null() {
            objc_send_void_f64(
                layer_ptr,
                objc_sel(OBJC_SEL_SET_CONTENTS_SCALE),
                f64::from(safe_scale),
            );
            objc_send_void_size(
                layer_ptr,
                objc_sel(OBJC_SEL_SET_DRAWABLE_SIZE),
                CgSize {
                    width: f64::from(safe_pw),
                    height: f64::from(safe_ph),
                },
            );
        }
        rec.get_mut_config().set_width(safe_lw);
        rec.get_mut_config().set_height(safe_lh);
        rec.get_mut_state().set_logical_width(safe_lw as f32);
        rec.get_mut_state().set_logical_height(safe_lh as f32);
        rec.get_mut_state().set_scale_factor(safe_scale);
        rec.get_mut_state().set_physical_width(safe_pw);
        rec.get_mut_state().set_physical_height(safe_ph);
    }
}
