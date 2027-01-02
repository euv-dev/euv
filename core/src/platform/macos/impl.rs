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
            macos_install_theme_observer();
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
                active_present_mode: PresentMode::VSync,
                last_system_poll: Instant::now(),
            }
        })
    }
}

/// AppKit system event injection and deferred-reveal helpers for `MacOsPlatform`.
impl MacOsPlatform {
    /// Clamps a physical Metal drawable or texture dimension into `[1, MACOS_METAL_MAX_TEXTURE_DIM]` so Metal never aborts on zero or oversized dimensions.
    ///
    /// # Arguments
    ///
    /// - `u32` - Requested physical dimension in pixels.
    ///
    /// # Returns
    ///
    /// - `u32` - Safe Metal dimension in `[1, 16384]`.
    #[must_use]
    pub fn clamp_metal_drawable_dimension(dim: u32) -> u32 {
        dim.clamp(1, MACOS_METAL_MAX_TEXTURE_DIM)
    }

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
        let layer_obj: *mut c_void = layer_ptr as *mut c_void;
        let tx_sel: *mut c_void = objc_sel(OBJC_SEL_PRESENTS_WITH_TRANSACTION);
        if objc_send_bool1(layer_obj, objc_sel(OBJC_SEL_RESPONDS_TO_SELECTOR), tx_sel) {
            driver.set_present_with_transaction(objc_send_bool0(layer_obj, tx_sel));
        }
        let MacOsWindowRecord {
            metal_driver,
            cached_glyph_atlas,
            cached_image_atlas,
            ..
        } = rec;
        *metal_driver = Some(Arc::new(RwLock::new(driver)));
        *cached_glyph_atlas = (0, 0, 0);
        *cached_image_atlas = (0, 0, 0);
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
            let layer_obj: *mut c_void = layer_ptr as *mut c_void;
            let sync_sel: *mut c_void = objc_sel(OBJC_SEL_SET_DISPLAY_SYNC_ENABLED);
            if objc_responds_to(layer_obj, sync_sel) {
                objc_send_void_bool(layer_obj, sync_sel, enabled);
            }
        }
        let MacOsWindowRecord { metal_driver, .. } = rec;
        if let Some(driver_arc) = metal_driver.as_ref()
            && let Ok(mut drv) = driver_arc.try_write()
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
            let (driver_arc, ns_window, should_reveal): (
                Arc<RwLock<NativeGpuDriver>>,
                usize,
                bool,
            ) = {
                let rec: &MacOsWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let MacOsWindowRecord { metal_driver, .. } = rec;
                let arc: Arc<RwLock<NativeGpuDriver>> = metal_driver.clone().ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_MACOS_METAL_DIRECT_UNAVAILABLE.to_string())
                })?;
                (
                    arc,
                    rec.get_ns_window(),
                    !rec.get_revealed() && rec.get_config().get_visible(),
                )
            };
            let (presented_time_ns, gpu_exec_ns): (u64, u64) = {
                let mut drv: RwLockWriteGuard<'_, NativeGpuDriver> = safe_rwlock_write(&driver_arc)
                    .ok_or_else(|| {
                        PlatformError::SurfaceError(ERR_SURFACE_LOCK_CONTENDED.to_string())
                    })?;
                let _: usize = drv.submit_batches(width, height, clear_color, batches)?;
                (drv.get_last_presented_time_ns(), drv.get_last_gpu_exec_ns())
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

    /// Applies a `FullscreenMode` transition to `id`, optionally returning a retained `NSWindow*` address instead of invoking `toggleFullScreen:` inline.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
    /// - `FullscreenMode` - Requested fullscreen mode.
    /// - `bool` - When `true`, defers `toggleFullScreen:` so the caller can invoke it outside `&mut self` with the live-resize trampoline installed.
    ///
    /// # Returns
    ///
    /// - `Result<Option<usize>, PlatformError>` - Retained `NSWindow*` pointer address when `toggleFullScreen:` was deferred, or `Ok(None)` when handled inline.
    fn apply_fullscreen_command(
        &mut self,
        id: WindowId,
        mode: FullscreenMode,
        defer_toggle: bool,
    ) -> Result<Option<usize>, PlatformError> {
        let mut pending_resize: Option<(u32, u32, f32)> = None;
        let mut pending_safe: Option<SafeAreaInsets> = None;
        let mut deferred_toggle: Option<usize> = None;
        {
            let record: &mut MacOsWindowRecord = self
                .get_mut_windows()
                .get_mut(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let win_ptr: *mut c_void = record.get_ns_window() as *mut c_void;
            let view_ptr: *mut c_void = record.get_ns_view() as *mut c_void;
            let layer_ptr: *mut c_void = record.get_metal_layer() as *mut c_void;
            if !win_ptr.is_null() {
                let cur_mask: usize = objc_send_usize0(win_ptr, objc_sel(OBJC_SEL_STYLE_MASK));
                let in_space_fs: bool = (cur_mask & NS_WINDOW_STYLE_FULLSCREEN) != 0;
                let mut recorded_mode: FullscreenMode = mode;
                match mode {
                    FullscreenMode::Borderless => {
                        if in_space_fs {
                            recorded_mode = FullscreenMode::Exclusive;
                        } else {
                            if record.get_saved_windowed_frame().is_none()
                                && (cur_mask & NS_WINDOW_STYLE_TITLED) != 0
                            {
                                let cur_frame: Option<CgRect> =
                                    macos_objc_rect(win_ptr, objc_sel(OBJC_SEL_FRAME));
                                record.set_saved_windowed_frame(cur_frame);
                                record.set_saved_style_mask(cur_mask);
                            }
                            if let Some(screen_frame) = macos_screen_frame_for_window(win_ptr) {
                                macos_set_immersive_presentation(true);
                                objc_send_void_isize(
                                    win_ptr,
                                    objc_sel(OBJC_SEL_SET_STYLE_MASK),
                                    NS_WINDOW_STYLE_BORDERLESS as isize,
                                );
                                macos_set_window_frame(win_ptr, screen_frame);
                                let _: *mut c_void = objc_send_ptr1(
                                    win_ptr,
                                    objc_sel(OBJC_SEL_MAKE_KEY_FRONT),
                                    null_mut(),
                                );
                            }
                        }
                        let next_safe: SafeAreaInsets =
                            macos_fullscreen_safe_area_for_window(win_ptr);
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
                            if defer_toggle {
                                let retained: *mut c_void =
                                    objc_send_ptr0(win_ptr, objc_sel(OBJC_SEL_RETAIN));
                                if !retained.is_null() {
                                    deferred_toggle = Some(retained as usize);
                                }
                            } else {
                                let _: *mut c_void = objc_send_ptr1(
                                    win_ptr,
                                    objc_sel(OBJC_SEL_TOGGLE_FULLSCREEN),
                                    null_mut(),
                                );
                            }
                        }
                        let next_safe: SafeAreaInsets =
                            macos_fullscreen_safe_area_for_window(win_ptr);
                        if record.get_state().get_safe_area() != next_safe {
                            record.get_mut_state().set_safe_area(next_safe);
                            pending_safe = Some(next_safe);
                        }
                    }
                    FullscreenMode::Windowed => {
                        macos_set_immersive_presentation(false);
                        let mut default_titled_mask: usize =
                            if record.get_config().get_decorations() {
                                let base_mask: usize =
                                    NS_WINDOW_STYLE_TITLED | NS_WINDOW_STYLE_CLOSABLE;
                                let chrome_mask: usize = base_mask | NS_WINDOW_STYLE_MINIATURIZABLE;
                                chrome_mask | NS_WINDOW_STYLE_FULL_SIZE_CONTENT
                            } else {
                                NS_WINDOW_STYLE_BORDERLESS
                            };
                        if record.get_config().get_resizable() {
                            default_titled_mask |= NS_WINDOW_STYLE_RESIZABLE;
                        }
                        if in_space_fs {
                            record.set_saved_windowed_frame(None);
                            if defer_toggle {
                                let retained: *mut c_void =
                                    objc_send_ptr0(win_ptr, objc_sel(OBJC_SEL_RETAIN));
                                if !retained.is_null() {
                                    deferred_toggle = Some(retained as usize);
                                }
                            } else {
                                let _: *mut c_void = objc_send_ptr1(
                                    win_ptr,
                                    objc_sel(OBJC_SEL_TOGGLE_FULLSCREEN),
                                    null_mut(),
                                );
                            }
                        } else if let Some(saved_frame) = record.get_saved_windowed_frame() {
                            let raw_saved_mask: usize = record.get_saved_style_mask();
                            let restore_mask: usize = if (raw_saved_mask & NS_WINDOW_STYLE_TITLED)
                                == 0
                                && record.get_config().get_decorations()
                            {
                                default_titled_mask
                            } else {
                                raw_saved_mask
                            };
                            record.set_saved_windowed_frame(None);
                            objc_send_void_isize(
                                win_ptr,
                                objc_sel(OBJC_SEL_SET_STYLE_MASK),
                                restore_mask as isize,
                            );
                            if (restore_mask & NS_WINDOW_STYLE_TITLED) != 0 {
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
                            let _: *mut c_void = objc_send_ptr1(
                                win_ptr,
                                objc_sel(OBJC_SEL_MAKE_KEY_FRONT),
                                null_mut(),
                            );
                        } else if record.get_config().get_decorations()
                            && (cur_mask & NS_WINDOW_STYLE_TITLED) == 0
                        {
                            objc_send_void_isize(
                                win_ptr,
                                objc_sel(OBJC_SEL_SET_STYLE_MASK),
                                default_titled_mask as isize,
                            );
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
                                let _: *mut c_void =
                                    objc_send_ptr1(win_ptr, objc_sel(OBJC_SEL_SET_TITLE), ns_title);
                            }
                            let fallback_w: f64 =
                                f64::from(record.get_config().get_width().max(640));
                            let fallback_h: f64 =
                                f64::from(record.get_config().get_height().max(480));
                            let fallback_frame: CgRect = CgRect {
                                origin: CgPoint { x: 120.0, y: 120.0 },
                                size: CgSize {
                                    width: fallback_w,
                                    height: fallback_h,
                                },
                            };
                            macos_set_window_frame(win_ptr, fallback_frame);
                            let _: *mut c_void = objc_send_ptr1(
                                win_ptr,
                                objc_sel(OBJC_SEL_MAKE_KEY_FRONT),
                                null_mut(),
                            );
                        }
                        let next_safe: SafeAreaInsets = if record.get_config().get_decorations() {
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
                    let prev_h: u32 = record.get_state().get_logical_height().round() as u32;
                    let prev_scale: f32 = record.get_state().get_scale_factor();
                    if span_width != prev_w
                        || span_height != prev_h
                        || (scale - prev_scale).abs() > 0.01
                    {
                        let clamped_scale: f32 = clamp_viewport_scale(scale);
                        let phys_w: u32 =
                            compute_lossless_physical_dim(f64::from(span_width), clamped_scale);
                        let phys_h: u32 =
                            compute_lossless_physical_dim(f64::from(span_height), clamped_scale);
                        macos_sync_metal_layer_metrics(
                            layer_ptr as usize,
                            phys_w,
                            phys_h,
                            clamped_scale,
                        );
                        record.get_mut_state().set_logical_width(span_width as f32);
                        record
                            .get_mut_state()
                            .set_logical_height(span_height as f32);
                        record.get_mut_state().set_scale_factor(clamped_scale);
                        record.get_mut_state().set_physical_width(phys_w);
                        record.get_mut_state().set_physical_height(phys_h);
                        pending_resize = Some((span_width, span_height, clamped_scale));
                    }
                }
                record.get_mut_config().set_fullscreen(recorded_mode);
                record.get_mut_state().set_fullscreen(recorded_mode);
            } else {
                record.get_mut_config().set_fullscreen(mode);
                record.get_mut_state().set_fullscreen(mode);
            }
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
        Ok(deferred_toggle)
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
                let scale: f32 = clamp_viewport_scale(if record.get_ns_window() != 0 {
                    macos_window_backing_scale(record.get_ns_window() as *mut c_void)
                } else {
                    record.get_state().get_scale_factor()
                });
                let phys_w: u32 = compute_lossless_physical_dim(f64::from(width_val), scale);
                let phys_h: u32 = compute_lossless_physical_dim(f64::from(height_val), scale);
                macos_sync_metal_layer_metrics(record.get_metal_layer(), phys_w, phys_h, scale);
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
            WindowCommand::ToggleMaximize(id) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let win_ptr: *mut c_void = record.get_ns_window() as *mut c_void;
                if !win_ptr.is_null() {
                    let _: *mut c_void =
                        objc_send_ptr1(win_ptr, objc_sel(OBJC_SEL_ZOOM), null_mut());
                }
                Ok(())
            }
            WindowCommand::SetFullscreen(id, mode) => {
                let _: Option<usize> = self.apply_fullscreen_command(id, mode, false)?;
                Ok(())
            }
            WindowCommand::Close(id) => {
                let mut record: MacOsWindowRecord = self
                    .get_mut_windows()
                    .remove(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                macos_with_autorelease_pool(|| {
                    macos_clear_ime_for_window(record.get_ns_window());
                    {
                        let MacOsWindowRecord {
                            metal_driver,
                            cached_glyph_atlas,
                            cached_image_atlas,
                            ..
                        } = &mut record;
                        *metal_driver = None;
                        *cached_glyph_atlas = (0, 0, 0);
                        *cached_image_atlas = (0, 0, 0);
                    }
                    if record.get_ns_view() != 0
                        && MACOS_PRIMARY_CONTENT_VIEW.load(Ordering::Acquire) as usize
                            == record.get_ns_view()
                    {
                        let _: bool = macos_webview_destroy();
                        MACOS_PRIMARY_CONTENT_VIEW.store(null_mut(), Ordering::Release);
                    }
                    if record.get_ns_window() != 0 {
                        let win_ptr: *mut c_void = record.get_ns_window() as *mut c_void;
                        let set_del_sel: *mut c_void = objc_sel(OBJC_SEL_SET_DELEGATE);
                        if objc_responds_to(win_ptr, set_del_sel) {
                            let _: *mut c_void = objc_send_ptr1(win_ptr, set_del_sel, null_mut());
                        }
                        let close_sel: *mut c_void = objc_sel(OBJC_SEL_CLOSE);
                        if objc_responds_to(win_ptr, close_sel) {
                            let _: *mut c_void = objc_send_ptr0(win_ptr, close_sel);
                        }
                        let _: *mut c_void = objc_send_ptr0(win_ptr, objc_sel(OBJC_SEL_RELEASE));
                    }
                    if record.get_ns_delegate() != 0 {
                        let _: *mut c_void = objc_send_ptr0(
                            record.get_ns_delegate() as *mut c_void,
                            objc_sel(OBJC_SEL_RELEASE),
                        );
                    }
                    if self.get_windows().is_empty() {
                        if self.get_display_link() != 0 {
                            macos_destroy_display_link(self.get_display_link());
                            self.set_display_link(0);
                        }
                        if self.get_cached_color_space() != 0 {
                            macos_release_color_space(self.get_cached_color_space());
                            self.set_cached_color_space(0);
                        }
                    }
                });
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
                MACOS_ACTIVE_CURSOR_CODE.store(macos_encode_cursor(cursor), Ordering::Release);
                macos_apply_cursor(cursor);
                Ok(())
            }
            WindowCommand::SetPointerLock(id, locked) => {
                let record: &mut MacOsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if record.get_pointer_locked() != locked {
                    record.set_pointer_locked(locked);
                    macos_set_pointer_lock(locked);
                    self.get_mut_pending_events()
                        .push(WindowEvent::PointerLockChanged(id, locked));
                }
                Ok(())
            }
            WindowCommand::SetIme(id, enabled, cursor_rect) => {
                let record: &MacOsWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                macos_set_ime_state(
                    record.get_ns_window(),
                    record.get_ns_view(),
                    enabled,
                    cursor_rect,
                );
                Ok(())
            }
            WindowCommand::SetStatusBarStyle(id, _) => {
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
                let clamped_scale: f32 = clamp_viewport_scale(scale);
                let phys_w: u32 = compute_lossless_physical_dim(log_w, clamped_scale);
                let phys_h: u32 = compute_lossless_physical_dim(log_h, clamped_scale);
                macos_sync_metal_layer_metrics(metal_layer, phys_w, phys_h, clamped_scale);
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
            let metal_driver: Option<Arc<RwLock<NativeGpuDriver>>> = if want_direct_metal {
                let mut drv: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
                if drv.get_device_handle() != 0 && drv.get_pipeline_handle() != 0 {
                    drv.attach_metal_layer(metal_layer);
                    Some(Arc::new(RwLock::new(drv)))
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
                    pointer_inside: false,
                    pointer_locked: false,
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
                    cached_glyph_atlas: (0, 0, 0),
                    cached_image_atlas: (0, 0, 0),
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
            macos_pump_events(self.get_mut_windows(), &mut pumped);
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
                self.get_mut_windows(),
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
            let mut leave_events: Vec<WindowId> = Vec::new();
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
                let view_ptr: *mut c_void = rec.get_ns_view() as *mut c_void;
                if !win_ptr.is_null() {
                    let is_mini: bool =
                        objc_send_bool0(win_ptr, objc_sel(OBJC_SEL_IS_MINIATURIZED));
                    if is_mini {
                        any_miniaturized = true;
                        if rec.get_pointer_inside() {
                            rec.set_pointer_inside(false);
                            leave_events.push(*id);
                        }
                        continue;
                    }
                    if app_hidden {
                        if rec.get_pointer_inside() {
                            rec.set_pointer_inside(false);
                            leave_events.push(*id);
                        }
                        continue;
                    }
                    let is_visible: bool = objc_send_bool0(win_ptr, objc_sel(OBJC_SEL_IS_VISIBLE));
                    if !rec.get_revealed() && is_visible {
                        rec.set_revealed(true);
                    }
                    if rec.get_revealed() && rec.get_config().get_visible() && !is_visible {
                        rec.set_pointer_inside(false);
                        closed_ids.push(*id);
                        continue;
                    }
                    let is_key: bool = objc_send_bool0(win_ptr, objc_sel(OBJC_SEL_IS_KEY_WINDOW));
                    if is_key != rec.get_state().get_focused() {
                        rec.get_mut_state().set_focused(is_key);
                        if !is_key {
                            rec.set_pointer_inside(false);
                        }
                        focus_events.push((*id, is_key));
                    }
                    if rec.get_pointer_inside()
                        && !view_ptr.is_null()
                        && !macos_live_cursor_inside_unoccluded_window(
                            win_ptr,
                            view_ptr,
                            rec.get_state().get_logical_width(),
                            rec.get_state().get_logical_height(),
                        )
                    {
                        rec.set_pointer_inside(false);
                        leave_events.push(*id);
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
                let layer_ptr: *mut c_void = rec.get_metal_layer() as *mut c_void;
                let responds_sel: *mut c_void = objc_sel(OBJC_SEL_RESPONDS_TO_SELECTOR);
                let in_live_sel: *mut c_void = objc_sel(OBJC_SEL_IN_LIVE_RESIZE);
                let in_live_resize: bool = !win_ptr.is_null()
                    && objc_send_bool1(win_ptr, responds_sel, in_live_sel)
                    && objc_send_bool0(win_ptr, in_live_sel);
                let tx_sel: *mut c_void = objc_sel(OBJC_SEL_PRESENTS_WITH_TRANSACTION);
                if !in_live_resize
                    && !layer_ptr.is_null()
                    && objc_send_bool1(layer_ptr, responds_sel, tx_sel)
                    && objc_send_bool0(layer_ptr, tx_sel)
                {
                    objc_send_void_bool(
                        layer_ptr,
                        objc_sel(OBJC_SEL_SET_PRESENTS_WITH_TRANSACTION),
                        false,
                    );
                    let MacOsWindowRecord { metal_driver, .. } = rec;
                    if let Some(driver_arc) = metal_driver.as_ref()
                        && let Ok(mut drv) = driver_arc.try_write()
                    {
                        drv.set_present_with_transaction(false);
                    }
                }
                if let Some((lw_f64, lh_f64)) = macos_view_logical_size_f64(view_ptr) {
                    let width_val: u32 = lw_f64.round().max(1.0) as u32;
                    let height_val: u32 = lh_f64.round().max(1.0) as u32;
                    let prev_w: u32 = rec.get_state().get_logical_width().round() as u32;
                    let prev_h: u32 = rec.get_state().get_logical_height().round() as u32;
                    let prev_pw: u32 = rec.get_state().get_physical_width();
                    let prev_ph: u32 = rec.get_state().get_physical_height();
                    let prev_scale: f32 = rec.get_state().get_scale_factor();
                    let scale: f32 = clamp_viewport_scale(macos_window_backing_scale(win_ptr));
                    let phys_w: u32 = compute_lossless_physical_dim(lw_f64, scale);
                    let phys_h: u32 = compute_lossless_physical_dim(lh_f64, scale);
                    if width_val != prev_w
                        || height_val != prev_h
                        || phys_w != prev_pw
                        || phys_h != prev_ph
                        || (scale - prev_scale).abs() > 0.01
                    {
                        macos_sync_metal_layer_metrics(
                            rec.get_metal_layer(),
                            phys_w,
                            phys_h,
                            scale,
                        );
                        rec.get_mut_config().set_width(width_val);
                        rec.get_mut_config().set_height(height_val);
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
            let theme_notified: bool = MACOS_SYSTEM_THEME_DIRTY.swap(false, Ordering::AcqRel);
            let immediate_poll: bool = theme_notified || became_active;
            if immediate_poll || self.should_poll_slow_system_state() {
                self.mark_slow_system_polled();
                let cur_theme: ThemeMode = macos_system_theme();
                if cur_theme != self.get_last_theme() {
                    self.set_last_theme(cur_theme);
                    for rec in self.get_mut_windows().values_mut() {
                        rec.get_mut_state().set_system_theme(cur_theme);
                    }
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
            let mut dropped_events: Vec<WindowEvent> = Vec::new();
            macos_drain_pending_file_drops(self.get_windows(), &mut dropped_events);
            self.get_mut_pending_events().extend(dropped_events);
            for id in leave_events.into_iter() {
                if self.get_pending_events().last() != Some(&WindowEvent::PointerLeave(id)) {
                    self.get_mut_pending_events()
                        .push(WindowEvent::PointerLeave(id));
                }
            }
            let pending_close_addrs: Vec<usize> = macos_drain_pending_close_windows();
            for close_addr in pending_close_addrs.into_iter() {
                if let Some((&wid, _)) =
                    self.get_windows()
                        .iter()
                        .find(|(_, rec): &(&WindowId, &MacOsWindowRecord)| {
                            rec.get_ns_window() == close_addr
                        })
                    && !closed_ids.contains(&wid)
                {
                    closed_ids.push(wid);
                }
            }
            for id in closed_ids.into_iter() {
                self.get_mut_pending_events()
                    .push(WindowEvent::CloseRequested(id));
            }
            drain_events_preserving_capacity(self.get_mut_pending_events())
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
                macos_wait_next_event(self.get_mut_windows(), &mut waited);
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
                macos_wait_next_event_timeout(
                    self.get_mut_windows(),
                    &mut waited,
                    Some(timeout_ms),
                );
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
        if submission.get_width() == 0 || submission.get_height() == 0 {
            return Ok(GpuPresentReceipt::new(true, 0, 0, 0, 0, false));
        }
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
        let (driver_arc, ns_window, metal_layer, live_scale, was_software_cg, should_reveal): (
            Arc<RwLock<NativeGpuDriver>>,
            usize,
            usize,
            f32,
            bool,
            bool,
        ) = {
            let rec: &MacOsWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let MacOsWindowRecord { metal_driver, .. } = rec;
            let Some(arc) = metal_driver.clone() else {
                return Ok(GpuPresentReceipt::default());
            };
            let win_ptr: usize = rec.get_ns_window();
            let scale: f32 = clamp_viewport_scale(if win_ptr != 0 {
                macos_window_backing_scale(win_ptr as *mut c_void)
            } else {
                rec.get_state().get_scale_factor()
            });
            (
                arc,
                win_ptr,
                rec.get_metal_layer(),
                scale,
                rec.get_presentation_path() == MacOsPresentationPath::SoftwareCgImage,
                !rec.get_revealed() && rec.get_config().get_visible(),
            )
        };
        let (mut glyph_cache, mut image_cache): ((u64, u32, u32), (u64, u32, u32)) = {
            let rec: &MacOsWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            (rec.get_cached_glyph_atlas(), rec.get_cached_image_atlas())
        };
        let (blur_draws, presented_time_ns, gpu_exec_ns): (usize, u64, u64) =
            macos_with_autorelease_pool(|| -> Result<(usize, u64, u64), PlatformError> {
                if metal_layer != 0 {
                    if was_software_cg {
                        let _: *mut c_void = objc_send_ptr1(
                            metal_layer as *mut c_void,
                            objc_sel(OBJC_SEL_SET_CONTENTS),
                            null_mut(),
                        );
                    }
                    macos_sync_metal_layer_metrics(
                        metal_layer,
                        submission.get_width(),
                        submission.get_height(),
                        live_scale,
                    );
                }
                let mut drv: RwLockWriteGuard<'_, NativeGpuDriver> = safe_rwlock_write(&driver_arc)
                    .ok_or_else(|| {
                        PlatformError::SurfaceError(ERR_SURFACE_LOCK_CONTENDED.to_string())
                    })?;
                upload_metal_submission_atlases(
                    &mut drv,
                    submission,
                    &mut glyph_cache,
                    &mut image_cache,
                );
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
                Ok((
                    submission.get_blur_passes().len(),
                    drv.get_last_presented_time_ns(),
                    drv.get_last_gpu_exec_ns(),
                ))
            })?;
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
        rec.set_cached_glyph_atlas(glyph_cache);
        rec.set_cached_image_atlas(image_cache);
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
        read_system_clipboard().or_else(|| {
            let Self {
                clipboard_cache, ..
            } = self;
            clipboard_cache.clone()
        })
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

    /// Synchronizes the compiled accessibility tree JSON snapshot to the native macOS accessibility bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental accessibility diff.
    fn sync_accessibility(&mut self, _id: WindowId, tree: &A11yTree, _diff: &A11yTreeDiff) {
        let payload: String = tree.to_bridge_json(PlatformKind::MacOs);
        let _: bool = dispatch_native_action(NATIVE_ACTION_A11Y_TREE, "", &payload);
    }

    /// Dispatches a VoiceOver live accessibility announcement on macOS.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, _id: WindowId, announcement: &A11yAnnouncement) {
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_A11Y_ANNOUNCE,
            announcement.get_politeness().as_str(),
            announcement.get_message(),
        );
    }

    /// Queries live macOS accessibility preferences from `NSWorkspace.sharedWorkspace`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `A11yPreferences` - Active macOS accessibility preferences snapshot.
    fn accessibility_preferences(&self) -> A11yPreferences {
        macos_query_a11y_preferences()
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

    /// Returns the atomic disk JSON preference storage handle (`~/Library/Application Support/euv/prefs.json` or `EUV_PREFS_PATH`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Persistent disk JSON storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        PlatformStorageHandle::disk_json()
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
            && let Ok(mut drv) = driver_arc.try_write()
        {
            drv.set_present_with_transaction(active);
        }
    }

    /// Updates both `NSWindow.backgroundColor` and `CAMetalLayer.backgroundColor` (plus `opaque = YES`) for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
    /// - `Color` - Effective opaque sRGB background color.
    fn set_window_background_color(&mut self, id: WindowId, color: Color) {
        let Some((ns_window, metal_layer)) = self
            .get_windows()
            .get(&id)
            .map(|rec: &MacOsWindowRecord| (rec.get_ns_window(), rec.get_metal_layer()))
        else {
            return;
        };
        macos_with_autorelease_pool(|| {
            macos_apply_window_background_color(ns_window, metal_layer, color);
        });
    }

    /// Updates the cached UTF-8 text and UTF-16 selection range queried by AppKit `NSTextInputClient` callbacks for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
    /// - `&str` - Active focused input text (empty when masked or unfocused).
    /// - `usize` - Selection start offset in UTF-16 code units.
    /// - `usize` - Selection length in UTF-16 code units.
    fn sync_ime_context(
        &mut self,
        id: WindowId,
        text: &str,
        sel_utf16_start: usize,
        sel_utf16_len: usize,
    ) {
        let Some(ns_window) = self
            .get_windows()
            .get(&id)
            .map(MacOsWindowRecord::get_ns_window)
        else {
            return;
        };
        macos_sync_ime_context(ns_window, text, sel_utf16_start, sel_utf16_len);
    }

    /// Executes `cmd` immediately unless it triggers a synchronous macOS resize transition (`ToggleMaximize` or space fullscreen `SetFullscreen`), in which case a retained `NativeModalToken` is returned for out-of-borrow dispatch.
    ///
    /// # Arguments
    ///
    /// - `WindowCommand` - Pending window command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<Option<(WindowId, NativeModalToken)>, PlatformError>` - Optional deferred modal token and window handle, or `Ok(None)` when already applied.
    fn apply_command_or_defer_modal(
        &mut self,
        cmd: WindowCommand,
    ) -> Result<Option<(WindowId, NativeModalToken)>, PlatformError> {
        match cmd {
            WindowCommand::ToggleMaximize(id) => {
                let record: &MacOsWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let win_ptr: *mut c_void = record.get_ns_window() as *mut c_void;
                if win_ptr.is_null() {
                    return Ok(None);
                }
                let retained: *mut c_void = objc_send_ptr0(win_ptr, objc_sel(OBJC_SEL_RETAIN));
                if retained.is_null() {
                    Ok(None)
                } else {
                    Ok(Some((id, NativeModalToken::MacOsZoom(retained as usize))))
                }
            }
            WindowCommand::SetFullscreen(id, mode) => {
                let deferred: Option<usize> = self.apply_fullscreen_command(id, mode, true)?;
                Ok(deferred.map(|addr: usize| (id, NativeModalToken::MacOsToggleFullscreen(addr))))
            }
            other => {
                self.apply_command(other)?;
                Ok(None)
            }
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
        macos_sync_metal_layer_metrics(rec.get_metal_layer(), safe_pw, safe_ph, safe_scale);
        rec.get_mut_config().set_width(safe_lw);
        rec.get_mut_config().set_height(safe_lh);
        rec.get_mut_state().set_logical_width(safe_lw as f32);
        rec.get_mut_state().set_logical_height(safe_lh as f32);
        rec.get_mut_state().set_scale_factor(safe_scale);
        rec.get_mut_state().set_physical_width(safe_pw);
        rec.get_mut_state().set_physical_height(safe_ph);
    }
}

/// `PlatformStorage` implementation backed by macOS atomic JSON preference storage.
impl PlatformStorage for MacOsPlatform {
    /// Reads a key from persistent macOS JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - macOS platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.persistent_storage().get(key)
    }

    /// Persists a key-value pair into macOS JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.persistent_storage().set(key, value)
    }

    /// Removes `key` from macOS JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        self.persistent_storage().remove(key)
    }

    /// Clears all keys from macOS JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable macOS platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.persistent_storage().clear()
    }
}

/// Extended static associated API wrappers on `MacOsPlatform`.
impl MacOsPlatform {
    /// Returns the monotonic tick count emitted by the active macOS `CVDisplayLink`.
    ///
    /// # Returns
    ///
    /// - `u64` - Total `CVDisplayLink` callbacks observed in this process.
    #[must_use]
    pub fn display_link_tick_count() -> u64 {
        macos_display_link_tick_count()
    }

    /// Validates that an AppKit pointer event belongs to `target_window_ptr`, lands inside content bounds, and is not occluded by another macOS window.
    ///
    /// # Arguments
    ///
    /// - `usize` - Raw `NSEvent.window` pointer (`0` for unassociated screen-space events).
    /// - `usize` - Raw target `NSWindow*` pointer.
    /// - `isize` - Target `NSWindow.windowNumber`.
    /// - `isize` - Frontmost `NSWindow` number at the event's screen point.
    /// - `Point` - Converted logical coordinates in top-left content view space.
    /// - `Size` - Content view logical dimensions in points.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when the event targets this exact unoccluded window within its content bounds.
    #[must_use]
    pub fn pointer_event_targets_unoccluded_window(
        event_window_ptr: usize,
        target_window_ptr: usize,
        target_window_number: isize,
        topmost_window_number: isize,
        ui_point: Point,
        logical_size: Size,
    ) -> bool {
        macos_pointer_event_targets_unoccluded_window(
            event_window_ptr,
            target_window_ptr,
            target_window_number,
            topmost_window_number,
            ui_point,
            logical_size,
        )
    }
}

/// Deterministic teardown closing all remaining macOS windows and platform-level handles when dropped.
impl Drop for MacOsPlatform {
    /// Closes every open macOS window and releases cached `CVDisplayLink` and `CGColorSpace` resources.
    fn drop(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        if self.get_display_link() != 0 {
            macos_destroy_display_link(self.get_display_link());
            self.set_display_link(0);
        }
        if self.get_cached_color_space() != 0 {
            macos_release_color_space(self.get_cached_color_space());
            self.set_cached_color_space(0);
        }
    }
}
