use super::*;

/// Android Choreographer, EGL timing, and adaptive upload telemetry helpers for `AndroidPresentTelemetry`.
impl AndroidPresentTelemetry {
    /// Initializes Android presentation telemetry for `path` and `refresh_hz`.
    ///
    /// # Arguments
    ///
    /// - `MobilePresentPath` - Active initial presentation path.
    /// - `f32` - Active Android display refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured Android telemetry state.
    #[must_use]
    pub fn for_path(path: MobilePresentPath, refresh_hz: f32) -> Self {
        Self {
            base: MobilePresentTelemetry::for_host(path, refresh_hz, false),
            choreographer_frame_time_ns: 0,
            egl_presentation_time_ns: None,
            egl_swap_duration_us: 0,
            egl_extension_present_time: false,
            egl_extension_swap_damage: false,
            direct_gpu_frames: 0,
            multi_rect_uploads: 0,
            merged_bbox_uploads: 0,
            full_frame_uploads: 0,
        }
    }

    /// Records a real Android `Choreographer.FrameCallback.doFrame` VSync timestamp.
    ///
    /// # Arguments
    ///
    /// - `u64` - `frameTimeNanos` received from `Choreographer`.
    /// - `f32` - Active display refresh rate in Hertz.
    pub fn record_choreographer_frame(&mut self, frame_time_ns: u64, refresh_hz: f32) {
        let effective_hz: f32 = if refresh_hz.is_finite() && refresh_hz >= MIN_REFRESH_RATE_HZ {
            refresh_hz
        } else {
            compute_frame_pacing(refresh_hz).get_preferred_hz()
        };
        let frame_interval_ns: u64 =
            ((1_000_000_000.0_f64 / f64::from(effective_hz)).round() as u64).max(1);
        let target_ns: Option<u64> = if frame_time_ns > 0 {
            Some(frame_time_ns.saturating_add(frame_interval_ns))
        } else {
            None
        };
        self.set_choreographer_frame_time_ns(frame_time_ns);
        self.get_mut_base().set_display_mode_hz(effective_hz);
        self.get_mut_base()
            .record_vsync_callback(frame_time_ns, target_ns);
    }

    /// Records a zero-CPU-mirror direct GLES 3.0 frame presentation onto `EGLSurface`.
    ///
    /// # Arguments
    ///
    /// - `&DirectGpuFrameBatch` - Direct GPU primitive and atlas batch rendered this frame.
    /// - `Option<u64>` - Real `eglPresentationTimeANDROID` / swap monotonic timestamp (`None` when unobservable).
    /// - `u64` - Measured swap duration in microseconds.
    pub fn record_direct_gpu_present(
        &mut self,
        batch: &DirectGpuFrameBatch,
        egl_present_ns: Option<u64>,
        swap_us: u64,
    ) {
        self.record_direct_gpu_submission_metrics(
            batch.get_instance_upload_bytes() as u64,
            batch.get_primitives().len() as u32,
            batch.get_draw_ranges().len() as u32,
            egl_present_ns,
            swap_us,
        );
    }

    /// Records zero-copy direct GLES 3.0 frame metrics without allocating an intermediate `DirectGpuFrameBatch`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Total instance and incremental atlas bytes uploaded this frame.
    /// - `u32` - Total 64-byte `GpuPrimitiveInstance` records submitted this frame.
    /// - `u32` - Total GPU draw calls submitted this frame.
    /// - `Option<u64>` - Real `eglPresentationTimeANDROID` / swap monotonic timestamp (`None` when unobservable).
    /// - `u64` - Measured swap duration in microseconds.
    pub fn record_direct_gpu_submission_metrics(
        &mut self,
        upload_bytes: u64,
        primitive_count: u32,
        draw_call_count: u32,
        egl_present_ns: Option<u64>,
        swap_us: u64,
    ) {
        self.set_egl_presentation_time_ns(egl_present_ns);
        self.set_egl_swap_duration_us(swap_us);
        self.set_direct_gpu_frames(self.get_direct_gpu_frames().saturating_add(1));
        self.get_mut_base().record_presented_frame(
            MobilePresentPath::GpuDirect,
            MobileUploadStrategy::DirectGpu,
            upload_bytes,
            primitive_count,
            draw_call_count,
            egl_present_ns,
        );
    }

    /// Records a `GpuUpload` GLES 3.0 texture-upload fallback frame using `plan`.
    ///
    /// # Arguments
    ///
    /// - `&AdaptiveUploadPlan` - Selected multi-rect, merged-bbox, or full-frame upload plan.
    /// - `Option<u64>` - Real `eglPresentationTimeANDROID` / swap monotonic timestamp (`None` when unobservable).
    /// - `u64` - Measured upload and swap duration in microseconds.
    pub fn record_gpu_upload_present(
        &mut self,
        plan: &AdaptiveUploadPlan,
        egl_present_ns: Option<u64>,
        swap_us: u64,
    ) {
        self.set_egl_presentation_time_ns(egl_present_ns);
        self.set_egl_swap_duration_us(swap_us);
        match plan.get_strategy() {
            MobileUploadStrategy::MultiRect => {
                self.set_multi_rect_uploads(self.get_multi_rect_uploads().saturating_add(1));
            }
            MobileUploadStrategy::MergedBbox => {
                self.set_merged_bbox_uploads(self.get_merged_bbox_uploads().saturating_add(1));
            }
            MobileUploadStrategy::FullFrame => {
                self.set_full_frame_uploads(self.get_full_frame_uploads().saturating_add(1));
            }
            MobileUploadStrategy::DirectGpu | MobileUploadStrategy::None => {}
        }
        self.get_mut_base().record_presented_frame(
            MobilePresentPath::GpuUpload,
            plan.get_strategy(),
            plan.get_total_upload_bytes() as u64,
            0,
            1,
            egl_present_ns,
        );
    }

    /// Records an `ANativeWindow_lock` CPU software fallback presentation.
    ///
    /// # Arguments
    ///
    /// - `&AdaptiveUploadPlan` - Executed dirty-rect or full-frame copy plan.
    /// - `u64` - Measured lock, copy, and unlock duration in microseconds.
    pub fn record_software_present(&mut self, plan: &AdaptiveUploadPlan, copy_us: u64) {
        self.set_egl_swap_duration_us(copy_us);
        self.get_mut_base().record_presented_frame(
            MobilePresentPath::Software,
            plan.get_strategy(),
            plan.get_total_upload_bytes() as u64,
            0,
            0,
            None,
        );
    }

    /// Records an EGL context or surface fault and updates `failover` immediately while retaining the last valid frame.
    ///
    /// # Arguments
    ///
    /// - `MobileSurfaceFault` - Observed EGL or `ANativeWindow` fault.
    /// - `&mut MobileFailoverController` - Active Android failover controller.
    ///
    /// # Returns
    ///
    /// - `MobileFailoverAction` - Deterministic failover action preserving zero blank frames.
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

/// Default initialization for `AndroidPlatform`.
impl Default for AndroidPlatform {
    /// Creates an Android NDK platform backend awaiting `ANativeWindow` attachment.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Android backend.
    fn default() -> Self {
        Self {
            next_id: 1,
            attached_native_window: 0,
            density_scale: 2.5,
            refresh_rate_hz: FALLBACK_REFRESH_RATE_HZ,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard_cache: None,
            pump_paused: false,
            present_telemetry: AndroidPresentTelemetry::for_path(
                MobilePresentPath::GpuDirect,
                FALLBACK_REFRESH_RATE_HZ,
            ),
            failover: MobileFailoverController::default(),
            theme: ThemeMode::Light,
            storage: if resolve_default_prefs_path().is_some() {
                PlatformStorageHandle::disk_json()
            } else {
                PlatformStorageHandle::in_memory()
            },
        }
    }
}

/// Android NDK lifecycle binding methods for `AndroidPlatform`.
impl AndroidPlatform {
    /// Updates the host-reported Android night mode (`UI_MODE_NIGHT_YES`) and enqueues `ThemeChanged` events when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `bool` - `true` when Android `UI_MODE_NIGHT_YES` is active.
    pub fn set_system_dark_mode(&mut self, is_dark: bool) {
        let next_mode: ThemeMode = if is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        if next_mode == self.get_theme() {
            return;
        }
        self.set_theme(next_mode);
        let window_ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for wid in &window_ids {
            if let Some(rec) = self.get_mut_windows().get_mut(wid) {
                rec.get_mut_state().set_system_theme(next_mode);
            }
            self.get_mut_pending_events()
                .push(WindowEvent::ThemeChanged(*wid, next_mode));
        }
        if window_ids.is_empty() {
            self.get_mut_pending_events()
                .push(WindowEvent::System(SystemEvent::ThemeChanged(next_mode)));
        }
    }

    /// Records a real Android Choreographer VSync frame callback timestamp.
    ///
    /// # Arguments
    ///
    /// - `u64` - `frameTimeNanos` from `Choreographer.FrameCallback.doFrame`.
    pub fn record_choreographer_vsync(&mut self, frame_time_ns: u64) {
        let hz: f32 = self.get_refresh_rate_hz();
        self.get_mut_present_telemetry()
            .record_choreographer_frame(frame_time_ns, hz);
    }

    /// Records a direct GLES 3.0 GPU frame presentation (`cpu_mirror_active = false`).
    ///
    /// # Arguments
    ///
    /// - `&DirectGpuFrameBatch` - Submitted direct-GPU primitive batch.
    /// - `Option<u64>` - Real `eglPresentationTimeANDROID` / swap timestamp in nanoseconds.
    /// - `u64` - Measured swap duration in microseconds.
    pub fn record_direct_gpu_frame(
        &mut self,
        batch: &DirectGpuFrameBatch,
        egl_present_ns: Option<u64>,
        swap_us: u64,
    ) {
        self.get_mut_failover().mark_frame_presented();
        self.get_mut_present_telemetry()
            .record_direct_gpu_present(batch, egl_present_ns, swap_us);
    }

    /// Handles `EGL_CONTEXT_LOST` immediately without waiting for perf comparisons while retaining the last valid frame.
    ///
    /// # Returns
    ///
    /// - `MobileFailoverAction` - Deterministic failover action to a visually equivalent working fallback.
    pub fn handle_egl_context_lost(&mut self) -> MobileFailoverAction {
        let Self {
            present_telemetry,
            failover,
            ..
        } = self;
        present_telemetry.record_fault_with_failover(MobileSurfaceFault::ContextLost, failover)
    }

    /// Presents `framebuffer` to `ANativeWindow` using an adaptive multi-rect / merged-bbox / full-frame plan.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    /// - `&[PixelDirtyRect]` - Damaged pixel sub-rectangles for this frame.
    /// - `bool` - When `true`, forces a full-frame copy.
    ///
    /// # Returns
    ///
    /// - `Result<AdaptiveUploadPlan, PlatformError>` - Executed adaptive upload plan.
    pub fn present_framebuffer_rects(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
        dirty_rects: &[PixelDirtyRect],
        force_full: bool,
    ) -> Result<AdaptiveUploadPlan, PlatformError> {
        let plan: AdaptiveUploadPlan = select_adaptive_upload_plan(
            framebuffer.get_width(),
            framebuffer.get_height(),
            dirty_rects,
            force_full,
        );
        let rec: &mut AndroidWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let nw: usize = rec.get_native_window();
        let mut surf_w: u32 = rec.get_surface_width();
        let mut surf_h: u32 = rec.get_surface_height();
        let started: Instant = Instant::now();
        let res: Result<(), PlatformError> =
            android_present_native_window_plan(nw, framebuffer, &mut surf_w, &mut surf_h, &plan);
        rec.set_surface_width(surf_w);
        rec.set_surface_height(surf_h);
        if res.is_ok() {
            let copy_us: u64 = started.elapsed().as_micros() as u64;
            self.get_mut_failover().mark_frame_presented();
            self.get_mut_present_telemetry()
                .record_software_present(&plan, copy_us);
            Ok(plan)
        } else {
            let Self {
                present_telemetry,
                failover,
                ..
            } = self;
            let _: MobileFailoverAction = present_telemetry
                .record_fault_with_failover(MobileSurfaceFault::SubmitFailed, failover);
            Err(res.err().unwrap_or_else(|| {
                PlatformError::SurfaceError(ERR_ANDROID_LOCK_SURFACE.to_string())
            }))
        }
    }

    /// Attaches a live `ANativeWindow*` pointer received from `NativeActivity::onNativeWindowCreated` and hints the target refresh rate.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `usize` - Raw `ANativeWindow*` pointer.
    /// - `f32` - Device display density scale factor.
    pub fn attach_native_window(&mut self, native_window: usize, density_scale: f32) {
        let hz: f32 = self.get_refresh_rate_hz();
        self.set_attached_native_window(native_window);
        self.set_density_scale(clamp_viewport_scale(density_scale));
        self.get_mut_failover()
            .set_surface_valid(native_window != 0);
        for rec in self.get_mut_windows().values_mut() {
            rec.set_native_window(native_window);
            rec.set_surface_width(0);
            rec.set_surface_height(0);
        }
        let _: bool = android_set_native_window_frame_rate(native_window, hz);
    }

    /// Detaches the active `ANativeWindow*` pointer on `APP_CMD_TERM_WINDOW` and cancels dangling touches so backgrounded apps never wedge input or touch destroyed surfaces.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    pub fn detach_native_window(&mut self) {
        self.set_attached_native_window(0);
        self.get_mut_failover().set_surface_valid(false);
        let mut ids: Vec<WindowId> = Vec::with_capacity(self.get_windows().len());
        for (&wid, rec) in self.get_mut_windows().iter_mut() {
            rec.set_native_window(0);
            rec.set_surface_width(0);
            rec.set_surface_height(0);
            ids.push(wid);
        }
        for wid in ids.into_iter() {
            self.get_mut_pending_events()
                .push(WindowEvent::PointerCancel(wid, 0));
        }
    }

    /// Resets transient per-activity session state on same-process re-entry while preserving detected display metrics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    pub fn reset_session(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        self.detach_native_window();
        self.set_pump_paused(false);
        self.get_mut_pending_events().clear();
    }

    /// Updates the detected Android hardware display refresh rate (e.g. `90`/`120`/`144`+ Hz) and hints the attached surface.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `f32` - Active display refresh rate in Hertz.
    pub fn update_refresh_rate_hz(&mut self, hz: f32) {
        let preferred_hz: f32 = if hz.is_finite() && hz >= MIN_REFRESH_RATE_HZ {
            hz
        } else {
            compute_frame_pacing(hz).get_preferred_hz()
        };
        self.set_refresh_rate_hz(preferred_hz);
        let rounded_hz: u32 = preferred_hz.round() as u32;
        for rec in self.get_mut_windows().values_mut() {
            rec.get_mut_state()
                .get_mut_display()
                .set_refresh_rate_hz(rounded_hz);
        }
        let nw: usize = self.get_attached_native_window();
        let _: bool = android_set_native_window_frame_rate(nw, preferred_hz);
    }

    /// Updates live safe-area insets across open Android windows and enqueues `WindowEvent::SafeAreaChanged`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `SafeAreaInsets` - Resolved safe-area insets in logical dp.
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

    /// Enqueues a normalized Android `SystemEvent` to be drained on the next `poll_events()` tick.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform backend.
    /// - `SystemEvent` - System event forwarded from `Activity` / `Application` JNI hooks.
    pub fn push_system_event(&mut self, event: SystemEvent) {
        match &event {
            SystemEvent::Background | SystemEvent::Terminate => {
                self.set_pump_paused(true);
            }
            SystemEvent::Appear | SystemEvent::Foreground => {
                self.set_pump_paused(false);
            }
            _ => {}
        }
        self.get_mut_pending_events()
            .push(WindowEvent::System(event));
    }
}

/// `WindowController` implementation for Android NDK.
impl WindowController for AndroidPlatform {
    /// Applies a `WindowCommand` to the active Android surface window.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut AndroidWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetStatusBarStyle(id, style) => {
                let rec: &mut AndroidWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_status_bar(style);
                Ok(())
            }
            WindowCommand::SetFullscreen(id, mode) => {
                let rec: &mut AndroidWindowRecord = self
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
                let rec: &mut AndroidWindowRecord = self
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
                if self.get_mut_windows().remove(&id).is_none() {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                if self.get_windows().is_empty() {
                    self.detach_native_window();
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
            WindowCommand::SetSize(id, _, _)
            | WindowCommand::SetPosition(id, _, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetCursor(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for native Android NDK.
impl PlatformBackend for AndroidPlatform {
    /// Returns `PlatformKind::Android`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::Android`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::Android
    }

    /// Returns Android mobile capabilities.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Android capability flags.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(PlatformKind::Android)
    }

    /// Binds a window record to the attached `ANativeWindow*` with Android safe-area cutouts and active refresh rate.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initial window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let scale: f32 = self.get_density_scale();
        let hz: f32 = self.get_refresh_rate_hz();
        let mut state: WindowState = WindowState::from_config(id, config, scale);
        state
            .get_mut_display()
            .set_refresh_rate_hz(hz.round() as u32);
        if let Some((pw, ph)) = android_query_window_size(self.get_attached_native_window()) {
            state.set_physical_width(pw);
            state.set_physical_height(ph);
            state.set_logical_width((pw as f32) / scale);
            state.set_logical_height((ph as f32) / scale);
        }
        state.set_safe_area(SafeAreaInsets::new(
            ANDROID_DEFAULT_SAFE_TOP,
            0.0,
            ANDROID_DEFAULT_SAFE_BOTTOM,
            0.0,
        ));
        let nw: usize = self.get_attached_native_window();
        let _: bool = android_set_native_window_frame_rate(nw, hz);
        self.get_mut_windows().insert(
            id,
            AndroidWindowRecord {
                config: config.clone(),
                state,
                native_window: nw,
                surface_width: 0,
                surface_height: 0,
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
    /// - `Option<WindowState>` - Window state if active.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows()
            .get(&id)
            .map(AndroidWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::AndroidNdk` carrying `ANativeWindow*` for Vulkan/EGL binding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Android NDK surface handle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::AndroidNdk {
                native_window: rec.get_native_window(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Drains queued Android NDK events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        drain_events_preserving_capacity(self.get_mut_pending_events())
    }

    /// Pauses or resumes the Android Choreographer / NDK frame pump flag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `bool` - `true` when backgrounded; `false` when resumed.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the Android frame pump is currently paused for background freeze.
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

    /// Blits `framebuffer` directly into the locked `ANativeWindow` hardware buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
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

    /// Blits `framebuffer` (or only `damage`) directly into the locked `ANativeWindow` hardware buffer.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    /// - `DamageRegion` - Damaged pixel region updated this frame.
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
        let dirty_rect: Option<Rect> = if damage.get_full_damage() {
            None
        } else {
            damage.bounds_rect()
        };
        let rec: &mut AndroidWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let nw: usize = rec.get_native_window();
        let mut surf_w: u32 = rec.get_surface_width();
        let mut surf_h: u32 = rec.get_surface_height();
        let res: Result<(), PlatformError> =
            android_present_native_window(nw, framebuffer, &mut surf_w, &mut surf_h, dirty_rect);
        rec.set_surface_width(surf_w);
        rec.set_surface_height(surf_h);
        res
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

    /// Synchronizes the compiled accessibility tree JSON snapshot to the Android TalkBack `AccessibilityNodeProvider` bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental accessibility diff.
    fn sync_accessibility(&mut self, _id: WindowId, tree: &A11yTree, _diff: &A11yTreeDiff) {
        let payload: String = tree.to_bridge_json(PlatformKind::Android);
        let _: bool = dispatch_native_action(NATIVE_ACTION_A11Y_TREE, "", &payload);
    }

    /// Dispatches an Android TalkBack live accessibility announcement via `EuvNativeBridge`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, _id: WindowId, announcement: &A11yAnnouncement) {
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_A11Y_ANNOUNCE,
            announcement.get_politeness().as_str(),
            announcement.get_message(),
        );
    }

    /// Returns active Android theme mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active appearance mode.
    fn system_theme(&self) -> ThemeMode {
        self.get_theme()
    }

    /// Returns the persistent Android preference storage handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable Android storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        self.get_storage().clone()
    }

    /// Returns the detected Android hardware display refresh rate in Hertz (`90.0`/`120.0`/`144.0`+).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        self.get_refresh_rate_hz()
    }
}

/// `PlatformStorage` implementation backed by Android app storage.
impl PlatformStorage for AndroidPlatform {
    /// Reads a key from Android preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Android platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key)
    }

    /// Persists a key-value pair into Android preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.get_storage().set(key, value)
    }

    /// Removes `key` from Android preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        self.get_storage().remove(key)
    }

    /// Clears Android preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Android platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_storage().clear()
    }
}

/// Static associated API wrappers on `AndroidPlatform`.
impl AndroidPlatform {
    /// Applies the requested refresh rate to the given Android `ANativeWindow` pointer when supported.
    ///
    /// # Arguments
    ///
    /// - `usize` - Raw `ANativeWindow*` pointer address.
    /// - `f32` - Desired frame rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Android accepted the frame-rate hint.
    #[must_use]
    pub fn set_native_window_frame_rate(native_window: usize, refresh_hz: f32) -> bool {
        android_set_native_window_frame_rate(native_window, refresh_hz)
    }

    /// Decodes a packed Android JNI touch batch byte slice into structured pointer entries.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Packed binary touch-batch payload from Java/Kotlin.
    ///
    /// # Returns
    ///
    /// - `Vec<AndroidTouchBatchEntry>` - Decoded pointer entries.
    #[must_use]
    pub fn decode_touch_batch(bytes: &[u8]) -> Vec<AndroidTouchBatchEntry> {
        android_decode_touch_batch(bytes)
    }
}

/// Deterministic teardown releasing all remaining Android window bindings when dropped.
impl Drop for AndroidPlatform {
    /// Closes every remaining Android window and detaches the active native surface pointer.
    fn drop(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        if self.get_attached_native_window() != 0 {
            self.detach_native_window();
        }
    }
}
