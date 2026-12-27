use super::*;

/// Drains the Objective-C autorelease pool when leaving the guarded iOS presentation scope.
impl Drop for IosAutoreleasePoolGuard {
    /// Pops the Objective-C autorelease pool allocated for this scope.
    fn drop(&mut self) {
        let Self { pool } = self;
        ios_autorelease_pool_pop(*pool);
    }
}

/// `CADisplayLink` and `MTLDrawable.addPresentedHandler` telemetry helpers for `IosPresentTelemetry`.
impl IosPresentTelemetry {
    /// Creates an initialized iOS/iPadOS telemetry state with honest simulator observability tagging.
    ///
    /// # Arguments
    ///
    /// - `MobilePresentPath` - Active initial presentation channel.
    /// - `f32` - Active display refresh rate in Hertz (`60.0` or `120.0` ProMotion).
    /// - `bool` - `true` when executing on iOS Simulator where hardware `presentedTime` is unobservable.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured iOS/iPadOS telemetry state.
    #[must_use]
    pub fn for_host(path: MobilePresentPath, refresh_hz: f32, is_simulator: bool) -> Self {
        Self {
            base: MobilePresentTelemetry::for_host(path, refresh_hz, is_simulator),
            display_link_timestamp_ns: 0,
            display_link_target_timestamp_ns: None,
            metal_presented_time_ns: None,
            metal_gpu_exec_us: 0,
            is_simulator,
            direct_gpu_frames: 0,
            gpu_upload_frames: 0,
            software_cg_frames: 0,
        }
    }

    /// Records `CADisplayLink.timestamp` and `CADisplayLink.targetTimestamp` in seconds.
    ///
    /// # Arguments
    ///
    /// - `f64` - Actual `CADisplayLink.timestamp` in seconds.
    /// - `f64` - Target `CADisplayLink.targetTimestamp` in seconds.
    pub fn record_display_link_tick(&mut self, timestamp_secs: f64, target_timestamp_secs: f64) {
        let cb_ns: u64 = ios_cf_time_secs_to_ns(timestamp_secs).unwrap_or(0);
        let target_ns: Option<u64> = ios_cf_time_secs_to_ns(target_timestamp_secs);
        self.set_display_link_timestamp_ns(cb_ns);
        self.set_display_link_target_timestamp_ns(target_ns);
        self.get_mut_base().record_vsync_callback(cb_ns, target_ns);
    }

    /// Records `MTLDrawable.presentedTime` from `addPresentedHandler:`, marking simulator or zero values unobservable.
    ///
    /// # Arguments
    ///
    /// - `f64` - `MTLDrawable.presentedTime` in seconds (`0.0` when unobservable).
    pub fn record_metal_presented_time(&mut self, presented_time_secs: f64) {
        let ns: Option<u64> = if self.get_is_simulator() {
            None
        } else {
            ios_cf_time_secs_to_ns(presented_time_secs)
        };
        self.set_metal_presented_time_ns(ns);
        self.get_mut_base().record_compositor_present_timestamp(ns);
    }

    /// Records a direct Metal drawable presentation (`cpu_mirror_active = false`, `upload_strategy = DirectGpu`).
    ///
    /// # Arguments
    ///
    /// - `&DirectGpuFrameBatch` - Submitted direct Metal primitive batch.
    /// - `u64` - Measured Metal GPU execution duration in microseconds.
    /// - `Option<u64>` - Physical-device `MTLDrawable.presentedTime` in nanoseconds (`None` on simulator).
    pub fn record_direct_metal_present(
        &mut self,
        batch: &DirectGpuFrameBatch,
        gpu_exec_us: u64,
        presented_ns: Option<u64>,
    ) {
        self.record_direct_metal_submission(
            batch.get_instance_upload_bytes() as u64,
            batch.get_primitives().len() as u32,
            batch.get_draw_ranges().len() as u32,
            gpu_exec_us,
            presented_ns,
        );
    }

    /// Records a direct `NativeGpuDriver` Metal submission without requiring a `DirectGpuFrameBatch` mirror (`cpu_mirror_active = false`, `upload_strategy = DirectGpu`).
    ///
    /// # Arguments
    ///
    /// - `u64` - Uploaded instance and dirty-atlas byte count for the submitted frame.
    /// - `u32` - Total 64-byte `GpuPrimitiveInstance` records submitted.
    /// - `u32` - Number of GPU draw calls emitted for this frame.
    /// - `u64` - Measured Metal GPU execution duration in microseconds.
    /// - `Option<u64>` - Physical-device `MTLDrawable.presentedTime` in nanoseconds (`None` on simulator).
    pub fn record_direct_metal_submission(
        &mut self,
        upload_bytes: u64,
        primitive_count: u32,
        draw_calls: u32,
        gpu_exec_us: u64,
        presented_ns: Option<u64>,
    ) {
        let effective_ns: Option<u64> = if self.get_is_simulator() {
            None
        } else {
            presented_ns.filter(|ns: &u64| *ns > 0)
        };
        self.set_metal_gpu_exec_us(gpu_exec_us);
        self.set_metal_presented_time_ns(effective_ns);
        self.set_direct_gpu_frames(self.get_direct_gpu_frames().saturating_add(1));
        self.get_mut_base().record_presented_frame(
            MobilePresentPath::GpuDirect,
            MobileUploadStrategy::DirectGpu,
            upload_bytes,
            primitive_count,
            draw_calls,
            effective_ns,
        );
    }

    /// Records a Metal texture-upload fallback presentation (`cpu_mirror_active = true`).
    ///
    /// # Arguments
    ///
    /// - `&AdaptiveUploadPlan` - Selected multi-rect, merged-bbox, or full-frame upload plan.
    /// - `Option<u64>` - Physical-device `MTLDrawable.presentedTime` in nanoseconds (`None` on simulator).
    pub fn record_metal_upload_present(
        &mut self,
        plan: &AdaptiveUploadPlan,
        presented_ns: Option<u64>,
    ) {
        let effective_ns: Option<u64> = if self.get_is_simulator() {
            None
        } else {
            presented_ns.filter(|ns: &u64| *ns > 0)
        };
        self.set_metal_presented_time_ns(effective_ns);
        self.set_gpu_upload_frames(self.get_gpu_upload_frames().saturating_add(1));
        self.get_mut_base().record_presented_frame(
            MobilePresentPath::GpuUpload,
            plan.get_strategy(),
            plan.get_total_upload_bytes() as u64,
            0,
            1,
            effective_ns,
        );
    }

    /// Records a CoreGraphics `CGImage` software fallback presentation (`cpu_mirror_active = true`).
    ///
    /// # Arguments
    ///
    /// - `&AdaptiveUploadPlan` - Executed copy plan.
    pub fn record_cg_software_present(&mut self, plan: &AdaptiveUploadPlan) {
        self.set_software_cg_frames(self.get_software_cg_frames().saturating_add(1));
        self.get_mut_base().record_presented_frame(
            MobilePresentPath::Software,
            plan.get_strategy(),
            plan.get_total_upload_bytes() as u64,
            0,
            0,
            None,
        );
    }

    /// Records a Metal device/drawable fault and triggers immediate failover without blank frames.
    ///
    /// # Arguments
    ///
    /// - `MobileSurfaceFault` - Observed Metal surface or device fault.
    /// - `&mut MobileFailoverController` - Active iOS failover controller.
    ///
    /// # Returns
    ///
    /// - `MobileFailoverAction` - Deterministic failover action preserving the last valid frame.
    pub fn record_fault_with_failover(
        &mut self,
        fault: MobileSurfaceFault,
        failover: &mut MobileFailoverController,
    ) -> MobileFailoverAction {
        let prev_prevented: u64 = failover.get_blank_frames_prevented();
        let action: MobileFailoverAction = failover.handle_fault(fault);
        let prevented: bool = failover.get_blank_frames_prevented() > prev_prevented;
        self.get_mut_base().record_fault(fault, prevented);
        self.get_mut_base()
            .set_active_path(failover.get_active_path());
        self.get_mut_base()
            .set_cpu_mirror_active(failover.cpu_mirror_active());
        action
    }
}

/// Default initialization detecting iPhone (`Ios`) vs iPad (`IpadOs`) at runtime via UIKit.
impl Default for IosPlatform {
    /// Creates an initialized iOS / iPadOS UIKit platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured UIKit backend.
    fn default() -> Self {
        let hz: f32 = ios_display_refresh_rate_hz();
        let is_sim: bool = ios_is_simulator_target();
        Self {
            resolved_kind: ios_detect_platform_kind(),
            next_id: 1,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard_cache: None,
            display_link: 0,
            refresh_rate_hz: hz,
            pump_paused: false,
            cached_color_space: 0,
            metal_driver: None,
            present_telemetry: IosPresentTelemetry::for_host(
                MobilePresentPath::GpuDirect,
                hz,
                is_sim,
            ),
            failover: MobileFailoverController::default(),
            cached_glyph_atlas: (0, 0, 0),
            cached_image_atlas: (0, 0, 0),
            last_theme: ios_system_theme(),
            storage: PlatformStorageHandle::apple_user_defaults(),
        }
    }
}

/// UIKit system event injection and display-link lifecycle helpers for `IosPlatform`.
impl IosPlatform {
    /// Encodes a `DirectGpuFrameBatch` directly onto the window's `CAMetalLayer` drawable via `NativeGpuDriver` with zero CPU mirror.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Active UIKit window identifier.
    /// - `&mut NativeGpuDriver` - Live Apple Metal GPU driver.
    /// - `&DirectGpuFrameBatch` - Zero-CPU-mirror direct GPU primitive and atlas batch.
    /// - `Color` - Surface clear color.
    ///
    /// # Returns
    ///
    /// - `Result<bool, PlatformError>` - `Ok(true)` when encoded directly onto `CAMetalDrawable`, `Ok(false)` when fallback is required.
    pub fn present_direct_metal_batch(
        &mut self,
        id: WindowId,
        driver: &mut NativeGpuDriver,
        batch: &DirectGpuFrameBatch,
        clear_color: Color,
    ) -> Result<bool, PlatformError> {
        let layer_ptr: usize = self
            .get_windows()
            .get(&id)
            .map(IosWindowRecord::get_metal_layer)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if layer_ptr == 0 || driver.get_device_handle() == 0 || driver.get_pipeline_handle() == 0 {
            let Self {
                present_telemetry,
                failover,
                ..
            } = self;
            let _: MobileFailoverAction = present_telemetry
                .record_fault_with_failover(MobileSurfaceFault::SurfaceLost, failover);
            return Ok(false);
        }
        if driver.get_surface_layer_handle() != layer_ptr {
            driver.attach_metal_layer(layer_ptr);
        }
        if let Some(glyph_atlas) = batch.glyph_r8_atlas_ref()
            && glyph_atlas.get_width() > 0
            && glyph_atlas.get_height() > 0
        {
            let _: bool = driver.upload_texture_dirty_rect(
                GpuAtlasPixelFormat::R8Unorm,
                0,
                (glyph_atlas.get_width(), glyph_atlas.get_height()),
                (0, 0, glyph_atlas.get_width(), glyph_atlas.get_height()),
                glyph_atlas.get_pixels().as_slice(),
                glyph_atlas.get_width() as usize,
            );
        }
        if let Some(img_atlas) = batch.image_rgba8_atlas_ref()
            && img_atlas.get_width() > 0
            && img_atlas.get_height() > 0
        {
            let _: bool = driver.upload_texture_dirty_rect(
                GpuAtlasPixelFormat::Rgba8Unorm,
                2,
                (img_atlas.get_width(), img_atlas.get_height()),
                (0, 0, img_atlas.get_width(), img_atlas.get_height()),
                img_atlas.get_pixels().as_slice(),
                (img_atlas.get_width() as usize).saturating_mul(4),
            );
        }
        let gpu_batches: Vec<GpuBatch> = ios_direct_gpu_batches_from_frame(batch);
        let submit_res: Result<usize, PlatformError> = driver.submit_batches(
            batch.get_viewport_width(),
            batch.get_viewport_height(),
            clear_color,
            &gpu_batches,
        );
        if submit_res.is_err() {
            let Self {
                present_telemetry,
                failover,
                ..
            } = self;
            let _: MobileFailoverAction = present_telemetry
                .record_fault_with_failover(MobileSurfaceFault::SubmitFailed, failover);
            return Ok(false);
        }
        let presented_ns: u64 = driver.get_last_presented_time_ns();
        let gpu_exec_us: u64 = driver.get_last_gpu_exec_ns() / 1_000;
        self.get_mut_failover().mark_frame_presented();
        self.get_mut_present_telemetry()
            .record_direct_metal_present(
                batch,
                gpu_exec_us,
                if presented_ns > 0 {
                    Some(presented_ns)
                } else {
                    None
                },
            );
        Ok(true)
    }

    /// Records `CADisplayLink` actual and target timestamps into iOS presentation telemetry.
    ///
    /// # Arguments
    ///
    /// - `f64` - `CADisplayLink.timestamp` in seconds.
    /// - `f64` - `CADisplayLink.targetTimestamp` in seconds.
    pub fn record_display_link_timing(&mut self, timestamp_secs: f64, target_timestamp_secs: f64) {
        self.get_mut_present_telemetry()
            .record_display_link_tick(timestamp_secs, target_timestamp_secs);
    }

    /// Records `MTLDrawable.presentedTime` from `addPresentedHandler:` with simulator honesty.
    ///
    /// # Arguments
    ///
    /// - `f64` - `MTLDrawable.presentedTime` in seconds.
    pub fn record_metal_presented_time(&mut self, presented_time_secs: f64) {
        self.get_mut_present_telemetry()
            .record_metal_presented_time(presented_time_secs);
    }

    /// Handles a Metal device/surface fault immediately without waiting for perf comparisons while preventing blank frames.
    ///
    /// # Arguments
    ///
    /// - `MobileSurfaceFault` - Observed Metal fault category.
    ///
    /// # Returns
    ///
    /// - `MobileFailoverAction` - Deterministic failover instruction.
    pub fn handle_metal_fault(&mut self, fault: MobileSurfaceFault) -> MobileFailoverAction {
        let Self {
            present_telemetry,
            failover,
            ..
        } = self;
        present_telemetry.record_fault_with_failover(fault, failover)
    }

    /// Attaches a host `CADisplayLink*` pointer, unlocking ProMotion refresh range and automatic background pause.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform backend.
    /// - `usize` - Raw `CADisplayLink*` pointer (`0` to detach).
    pub fn attach_display_link(&mut self, display_link: usize) {
        self.set_display_link(display_link);
        if display_link != 0 {
            uikit_configure_display_link_refresh(display_link, self.get_refresh_rate_hz());
            uikit_set_display_link_paused(display_link, self.get_pump_paused());
        }
    }

    /// Updates live safe-area insets across open UIKit windows and enqueues `WindowEvent::SafeAreaChanged`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform backend.
    /// - `SafeAreaInsets` - Resolved safe-area insets in logical points.
    pub fn update_safe_area(&mut self, insets: SafeAreaInsets) {
        let mut ids: Vec<WindowId> = Vec::with_capacity(self.get_windows().len());
        for (&wid, rec) in self.get_mut_windows().iter_mut() {
            rec.get_mut_state().set_safe_area(insets);
            ids.push(wid);
        }
        for wid in ids.into_iter() {
            self.get_mut_pending_events()
                .push(WindowEvent::SafeAreaChanged(wid, insets));
        }
    }

    /// Resets transient per-scene UIKit session state on same-process scene disconnect and reconnect.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform backend.
    pub fn reset_session(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        self.teardown_platform_handles();
        self.set_pump_paused(false);
        self.get_mut_pending_events().clear();
    }

    /// Releases cached iOS `CADisplayLink`, `CGColorSpaceRef`, and Metal GPU driver handles.
    fn teardown_platform_handles(&mut self) {
        {
            let Self {
                metal_driver,
                cached_glyph_atlas,
                cached_image_atlas,
                ..
            } = self;
            *metal_driver = None;
            *cached_glyph_atlas = (0, 0, 0);
            *cached_image_atlas = (0, 0, 0);
        }
        if self.get_display_link() != 0 {
            ios_teardown_display_link(self.get_display_link());
            self.set_display_link(0);
        }
        if self.get_cached_color_space() != 0 {
            ios_release_color_space(self.get_cached_color_space());
            self.set_cached_color_space(0);
        }
    }

    /// Enqueues a normalized UIKit `SystemEvent` to be drained on the next `poll_events()` tick.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform backend.
    /// - `SystemEvent` - System event forwarded from `UIApplicationDelegate` / `UISceneDelegate`.
    pub fn push_system_event(&mut self, event: SystemEvent) {
        match &event {
            SystemEvent::Background | SystemEvent::Terminate => self.set_frame_pump_paused(true),
            SystemEvent::Appear | SystemEvent::Foreground => self.set_frame_pump_paused(false),
            _ => {}
        }
        self.get_mut_pending_events()
            .push(WindowEvent::System(event));
    }
}

/// `WindowController` implementation for iOS and iPadOS.
impl WindowController for IosPlatform {
    /// Applies a `WindowCommand` against the active UIKit window scene.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform.
    /// - `WindowCommand` - Command to execute.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Command execution result.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut IosWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let rec: &mut IosWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let scale: f32 = rec.get_state().get_scale_factor().clamp(0.25, 16.0);
                let phys_w: u32 = ((width.max(1) as f32) * scale).round().max(1.0) as u32;
                let phys_h: u32 = ((height.max(1) as f32) * scale).round().max(1.0) as u32;
                let layer_ptr: usize = rec.get_metal_layer();
                ios_sync_metal_layer_metrics(layer_ptr, phys_w, phys_h, scale);
                rec.get_mut_state().set_logical_width(width.max(1) as f32);
                rec.get_mut_state().set_logical_height(height.max(1) as f32);
                rec.get_mut_state().set_physical_width(phys_w);
                rec.get_mut_state().set_physical_height(phys_h);
                Ok(())
            }
            WindowCommand::SetStatusBarStyle(id, style) => {
                let rec: &mut IosWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_status_bar(style);
                Ok(())
            }
            WindowCommand::SetFullscreen(id, mode) => {
                let rec: &mut IosWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_fullscreen(mode);
                rec.get_mut_state().set_fullscreen(mode);
                let arg: &str = if mode == FullscreenMode::Windowed {
                    FULLSCREEN_ACTION_OFF
                } else {
                    FULLSCREEN_ACTION_ON
                };
                let _: bool = dispatch_native_action(NATIVE_ACTION_FULLSCREEN, arg, "");
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let rec: &mut IosWindowRecord = self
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
                self.get_mut_pending_events()
                    .push(WindowEvent::RedrawRequested(id));
                Ok(())
            }
            WindowCommand::Close(id) => {
                let rec: IosWindowRecord = self
                    .get_mut_windows()
                    .remove(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                ios_release_object(rec.get_ui_view());
                ios_release_object(rec.get_ui_window());
                if self.get_windows().is_empty() {
                    self.teardown_platform_handles();
                }
                Ok(())
            }
            WindowCommand::SetIme(id, enabled, rect) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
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
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetCursor(id, _)
            | WindowCommand::SetPointerLock(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation covering both iOS Phone and iPadOS Tablet scenes.
impl PlatformBackend for IosPlatform {
    /// Returns `PlatformKind::IpadOs` on iPad or `PlatformKind::Ios` on iPhone.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform backend reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - Detected Apple mobile/tablet platform.
    fn kind(&self) -> PlatformKind {
        self.get_resolved_kind()
    }

    /// Returns capability flags reflecting iPadOS (multi-window, hover, keyboard, Apple Pencil) vs iOS.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform backend reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Normalized capability flags.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(self.get_resolved_kind())
    }

    /// Creates a UIKit window scene with safe-area insets and ProMotion refresh metadata tailored to iPhone vs iPadOS.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initial window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let (ui_window, ui_view, metal_layer): (usize, usize, usize) = ios_create_native_handles();
        let is_ipad: bool = self.get_resolved_kind() == PlatformKind::IpadOs;
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let scale: f32 = ios_screen_scale();
        let hz: f32 = ios_display_refresh_rate_hz();
        self.set_refresh_rate_hz(hz);
        let mut state: WindowState = WindowState::from_config(id, config, scale);
        ios_sync_metal_layer_metrics(
            metal_layer,
            state.get_physical_width(),
            state.get_physical_height(),
            scale,
        );
        state
            .get_mut_display()
            .set_refresh_rate_hz(hz.round() as u32);
        state.set_system_theme(ios_system_theme());
        let safe_area: SafeAreaInsets = if is_ipad {
            SafeAreaInsets::new(
                IPADOS_DEFAULT_SAFE_TOP,
                0.0,
                IPADOS_DEFAULT_SAFE_BOTTOM,
                0.0,
            )
        } else {
            SafeAreaInsets::new(IOS_DEFAULT_SAFE_TOP, 0.0, IOS_DEFAULT_SAFE_BOTTOM, 0.0)
        };
        state.set_safe_area(safe_area);
        self.get_mut_windows().insert(
            id,
            IosWindowRecord {
                config: config.clone(),
                state,
                ui_window,
                ui_view,
                metal_layer,
                is_ipad,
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
    /// - `Option<WindowState>` - Live window state.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows().get(&id).map(IosWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::UiKit` carrying `UIWindow`, `UIView`, `CAMetalLayer`, and `is_ipad`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - UIKit surface handles.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::UiKit {
                ui_window: rec.get_ui_window(),
                ui_view: rec.get_ui_view(),
                metal_layer: rec.get_metal_layer(),
                is_ipad: rec.get_is_ipad(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Drains queued UIKit touch, Apple Pencil, keyboard, and lifecycle events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        let cur_theme: ThemeMode = ios_system_theme();
        if cur_theme != self.get_last_theme() {
            self.set_last_theme(cur_theme);
            let primary_wid: Option<WindowId> = self.get_windows().keys().next().copied();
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
        drain_events_preserving_capacity(self.get_mut_pending_events())
    }

    /// Pauses or resumes the attached UIKit `CADisplayLink` frame pump.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform backend.
    /// - `bool` - `true` to pause frame ticks in background; `false` to resume.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
        uikit_set_display_link_paused(self.get_display_link(), paused);
    }

    /// Returns whether the UIKit frame pump is currently paused for background freeze.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform backend reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when paused in background.
    fn is_frame_pump_paused(&self) -> bool {
        self.get_pump_paused()
    }

    /// Presents `framebuffer` directly onto the UIKit `CALayer` / `CAMetalLayer`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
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
        let layer_ptr: usize = self
            .get_windows()
            .get(&id)
            .map(IosWindowRecord::get_metal_layer)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let mut color_space: usize = self.get_cached_color_space();
        if color_space == 0 {
            color_space = ios_create_device_rgb_space();
            self.set_cached_color_space(color_space);
        }
        ios_present_cg_image(layer_ptr, color_space, framebuffer)
    }

    /// Presents compiled 64-byte GPU primitive batches directly onto the UIKit `CAMetalLayer` via `NativeGpuDriver`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform backend.
    /// - `WindowId` - Window handle.
    /// - `&GpuFrameSubmission` - Direct-GPU batches, blur passes, and incremental atlas uploads.
    ///
    /// # Returns
    ///
    /// - `Result<GpuPresentReceipt, PlatformError>` - Direct Metal presentation receipt.
    fn present_gpu_frame(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        let layer_ptr: usize = self
            .get_windows()
            .get(&id)
            .map(IosWindowRecord::get_metal_layer)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if layer_ptr == 0 {
            return Ok(GpuPresentReceipt::default());
        }
        if submission.get_width() == 0 || submission.get_height() == 0 {
            return Ok(GpuPresentReceipt::new(true, 0, 0, 0, 0, false));
        }
        let driver_arc: Arc<RwLock<NativeGpuDriver>> = {
            let Self {
                metal_driver,
                cached_glyph_atlas,
                cached_image_atlas,
                ..
            } = self;
            if let Some(existing) = metal_driver.clone() {
                existing
            } else {
                let mut drv: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
                if drv.get_device_handle() == 0 || drv.get_pipeline_handle() == 0 {
                    return Ok(GpuPresentReceipt::default());
                }
                drv.attach_metal_layer(layer_ptr);
                let created: Arc<RwLock<NativeGpuDriver>> = Arc::new(RwLock::new(drv));
                *metal_driver = Some(created.clone());
                *cached_glyph_atlas = (0, 0, 0);
                *cached_image_atlas = (0, 0, 0);
                created
            }
        };
        let mut glyph_cache: (u64, u32, u32) = self.get_cached_glyph_atlas();
        let mut image_cache: (u64, u32, u32) = self.get_cached_image_atlas();
        let (draw_calls, presented_ns, exec_ns): (usize, u64, u64) =
            ios_with_autorelease_pool(|| -> Result<(usize, u64, u64), PlatformError> {
                ios_sync_metal_layer_metrics(
                    layer_ptr,
                    submission.get_width(),
                    submission.get_height(),
                    submission.get_scale_factor(),
                );
                let mut drv: RwLockWriteGuard<'_, NativeGpuDriver> = safe_rwlock_write(&driver_arc)
                    .ok_or_else(|| {
                        PlatformError::SurfaceError(ERR_SURFACE_LOCK_CONTENDED.to_string())
                    })?;
                if drv.get_surface_layer_handle() != layer_ptr {
                    drv.attach_metal_layer(layer_ptr);
                }
                upload_metal_submission_atlases(
                    &mut drv,
                    submission,
                    &mut glyph_cache,
                    &mut image_cache,
                );
                if submission.get_external_texture_handle() != 0 {
                    drv.set_external_texture(submission.get_external_texture_handle());
                }
                let blur_draws: usize = submission.get_blur_passes().len();
                let ui_draws: usize = drv.submit_batches_with_scene_pass(
                    submission.get_width().clamp(1, IOS_METAL_MAX_TEXTURE_DIM),
                    submission.get_height().clamp(1, IOS_METAL_MAX_TEXTURE_DIM),
                    submission.get_clear_color(),
                    submission.get_batches().as_slice(),
                    submission.gpu_scene_pass_ref(),
                )?;
                Ok((
                    ui_draws.saturating_add(blur_draws.saturating_mul(2)),
                    drv.get_last_presented_time_ns(),
                    drv.get_last_gpu_exec_ns(),
                ))
            })?;
        self.set_cached_glyph_atlas(glyph_cache);
        self.set_cached_image_atlas(image_cache);
        Ok(GpuPresentReceipt::new(
            true,
            draw_calls,
            submission.total_primitive_count(),
            presented_ns,
            exec_ns,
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
    /// - `Option<String>` - Clipboard contents.
    fn read_clipboard(&self) -> Option<String> {
        let Self {
            clipboard_cache, ..
        } = self;
        clipboard_cache.clone()
    }

    /// Stores `text` in the clipboard cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform.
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

    /// Synchronizes the compiled accessibility tree JSON snapshot to the native UIKit VoiceOver bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental accessibility diff.
    fn sync_accessibility(&mut self, _id: WindowId, tree: &A11yTree, _diff: &A11yTreeDiff) {
        let payload: String = tree.to_bridge_json(self.get_resolved_kind());
        let _: bool = dispatch_native_action(NATIVE_ACTION_A11Y_TREE, "", &payload);
    }

    /// Dispatches a UIKit VoiceOver accessibility announcement (`UIAccessibilityAnnouncementNotification`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS/iPadOS platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, _id: WindowId, announcement: &A11yAnnouncement) {
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_A11Y_ANNOUNCE,
            announcement.get_politeness().as_str(),
            announcement.get_message(),
        );
    }

    /// Queries the live UIKit light/dark interface style.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active system appearance.
    fn system_theme(&self) -> ThemeMode {
        ios_system_theme()
    }

    /// Returns the persistent iOS `NSUserDefaults` storage handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable iOS storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        self.get_storage().clone()
    }

    /// Queries the native iOS / iPadOS ProMotion display maximum refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active display maximum refresh rate in Hertz (`120.0` on ProMotion devices).
    fn display_refresh_rate_hz(&self) -> f32 {
        ios_display_refresh_rate_hz()
    }
}

/// `PlatformStorage` implementation backed by iOS `NSUserDefaults.standardUserDefaults`.
impl PlatformStorage for IosPlatform {
    /// Reads a key from iOS `NSUserDefaults`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - iOS platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key)
    }

    /// Persists a key-value pair into iOS `NSUserDefaults`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.get_storage().set(key, value)
    }

    /// Removes `key` from iOS `NSUserDefaults`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        self.get_storage().remove(key)
    }

    /// Clears mirrored iOS preferences.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable iOS platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_storage().clear()
    }
}

/// Static associated API wrappers on `IosPlatform`.
impl IosPlatform {
    /// Returns `true` when compiled for an Apple iOS Simulator target (`target_abi = "sim"`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on iOS Simulator targets; `false` on physical devices.
    #[must_use]
    pub const fn is_simulator_target() -> bool {
        ios_is_simulator_target()
    }
}

/// Deterministic teardown releasing all remaining iOS UIKit windows and platform handles when dropped.
impl Drop for IosPlatform {
    /// Closes every open iOS window scene and releases `CADisplayLink`, color space, and Metal resources.
    fn drop(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        self.teardown_platform_handles();
    }
}
