use super::*;

/// Releases all owned COM interfaces and DXGI waitable handles when `Win32D3d11SwapChain` is dropped.
impl Drop for Win32D3d11SwapChain {
    /// Releases D3D11/DXGI COM resources in reverse dependency order and closes any waitable handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable swapchain being destroyed.
    fn drop(&mut self) {
        let Self { scene, blur, .. } = self;
        if let Some(scene_pipe) = scene.take() {
            win32_d3d11_release_scene_pipeline(&scene_pipe);
        }
        if let Some(blur_pipe) = blur.take() {
            win32_d3d11_release_blur_pipeline(&blur_pipe);
        }
        win32_close_handle(self.get_waitable_handle());
        win32_com_release(self.get_external_srv());
        win32_com_release(self.get_external_tex());
        win32_com_release(self.get_image_srv());
        win32_com_release(self.get_image_tex());
        win32_com_release(self.get_glyph_rgba8_srv());
        win32_com_release(self.get_glyph_rgba8_tex());
        win32_com_release(self.get_glyph_r8_srv());
        win32_com_release(self.get_glyph_r8_tex());
        win32_com_release(self.get_sampler_state());
        win32_com_release(self.get_rasterizer_state());
        win32_com_release(self.get_opaque_blend_state());
        win32_com_release(self.get_blend_state());
        win32_com_release(self.get_instance_srv());
        win32_com_release(self.get_instance_buffer());
        win32_com_release(self.get_constant_buffer());
        win32_com_release(self.get_pixel_shader());
        win32_com_release(self.get_vertex_shader());
        win32_com_release(self.get_rtv());
        win32_com_release(self.get_swap_chain2());
        win32_com_release(self.get_swap_chain());
        win32_com_release(self.get_context());
        win32_com_release(self.get_device());
    }
}

/// Default initialization for `WindowsPlatform`.
impl Default for WindowsPlatform {
    /// Creates an empty Windows Win32 platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Windows platform.
    fn default() -> Self {
        Self {
            next_id: 1,
            class_registered: false,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard_cache: None,
            pump_paused: false,
            wake_event: win32_create_wake_event(),
            active_present_mode: PresentMode::VSync,
        }
    }
}

/// Win32 system event injection and GPU/GDI presentation telemetry helpers for `WindowsPlatform`.
impl WindowsPlatform {
    /// Enqueues a normalized Windows `SystemEvent` to be drained on the next `poll_events()` tick.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform backend.
    /// - `SystemEvent` - System event to enqueue.
    pub fn push_system_event(&mut self, event: SystemEvent) {
        self.get_mut_pending_events()
            .push(WindowEvent::System(event));
    }

    /// Selects the canonical Windows presentation path (`GpuDirect` when DXGI swapchain is available and mode is not `Software`; `SoftwareGdi` otherwise).
    ///
    /// # Arguments
    ///
    /// - `RenderMode` - Requested render pipeline mode.
    /// - `bool` - Whether native DXGI/D3D11/D3D12 swapchain is available.
    ///
    /// # Returns
    ///
    /// - `WindowsPresentationPath` - Selected presentation path (`GpuDirect` has `cpu_mirror_active = false`).
    #[must_use]
    pub fn select_presentation_path(
        render_mode: RenderMode,
        dxgi_ready: bool,
    ) -> WindowsPresentationPath {
        if dxgi_ready && render_mode != RenderMode::Software {
            WindowsPresentationPath::GpuDirect
        } else {
            WindowsPresentationPath::SoftwareGdi
        }
    }

    /// Returns whether a CPU software framebuffer mirror is currently active on Windows window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Windows window identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` on native DXGI swapchain `GpuDirect`; `true` on GDI software fallback.
    #[must_use]
    pub fn cpu_mirror_active(&self, id: WindowId) -> bool {
        self.get_windows()
            .get(&id)
            .map(WindowsWindowRecord::get_cpu_mirror_active)
            .unwrap_or(true)
    }

    /// Returns the most recent Windows presentation telemetry snapshot for window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Windows window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WindowsPresentTelemetry>` - Latest presentation telemetry, if the window exists.
    #[must_use]
    pub fn last_present_telemetry(&self, id: WindowId) -> Option<WindowsPresentTelemetry> {
        self.get_windows()
            .get(&id)
            .map(WindowsWindowRecord::get_last_telemetry)
    }

    /// Signals the Win32 kernel wakeup event so a thread blocked in `MsgWaitForMultipleObjects` resumes immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Windows platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the wakeup event was signaled.
    pub fn wake_event_loop(&self) -> bool {
        win32_signal_wake_event(self.get_wake_event())
    }

    /// Presents a compiled `DirectGpuFrameBatch` directly via dynamically loaded D3D11 (`DrawInstanced`) and DXGI 1.6 waitable swapchain.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform backend.
    /// - `WindowId` - Target Windows window identifier.
    /// - `&DirectGpuFrameBatch` - Compiled 64-byte `GpuPrimitiveInstance` batch and atlas updates.
    ///
    /// # Returns
    ///
    /// - `Result<WindowsPresentTelemetry, PlatformError>` - Direct GPU telemetry (`cpu_mirror_active = false`) on success, or `Err` so caller falls back cleanly to 1:1 `SetDIBitsToDevice`.
    pub fn present_direct_gpu_batch(
        &mut self,
        id: WindowId,
        batch: &DirectGpuFrameBatch,
    ) -> Result<WindowsPresentTelemetry, PlatformError> {
        let (hwnd, dxgi_cfg, existing_sc): (
            usize,
            Win32DxgiSwapChainConfig,
            Option<Arc<RwLock<Win32D3d11SwapChain>>>,
        ) = {
            let rec: &WindowsWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let WindowsWindowRecord { d3d11, .. } = rec;
            (rec.get_hwnd(), rec.get_dxgi_config(), d3d11.clone())
        };
        let swapchain_arc: Arc<RwLock<Win32D3d11SwapChain>> = match existing_sc {
            Some(sc) => sc,
            None => {
                let created: Win32D3d11SwapChain = win32_d3d11_create_swapchain(
                    hwnd,
                    batch.get_viewport_width(),
                    batch.get_viewport_height(),
                    dxgi_cfg,
                )
                .ok_or_else(|| PlatformError::SurfaceError(ERR_WIN32_D3D11_PRESENT.to_string()))?;
                let wrapped: Arc<RwLock<Win32D3d11SwapChain>> = Arc::new(RwLock::new(created));
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    let WindowsWindowRecord { d3d11, .. } = rec;
                    *d3d11 = Some(wrapped.clone());
                }
                wrapped
            }
        };
        let (sync_qpc_time, present_count): (u64, u32) = {
            let mut guard: RwLockWriteGuard<'_, Win32D3d11SwapChain> =
                safe_rwlock_write(&swapchain_arc).ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_SURFACE_LOCK_CONTENDED.to_string())
                })?;
            win32_d3d11_present_batch(&mut guard, batch)?
        };
        self.present_gpu_direct(id, sync_qpc_time, present_count)
    }

    /// Returns `true` when a DXGI `HRESULT` indicates device removal or reset requiring swapchain recreation.
    ///
    /// # Arguments
    ///
    /// - `i32` - DXGI `HRESULT` returned by `ResizeBuffers` or `Present`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `DXGI_ERROR_DEVICE_REMOVED` or `DXGI_ERROR_DEVICE_RESET`.
    #[must_use]
    pub fn is_dxgi_device_lost_hr(hr: i32) -> bool {
        win32_dxgi_hr_is_device_lost(hr)
    }

    /// Presents a complete `GpuFrameSubmission` directly on D3D11 + DXGI 1.6 including `DirectGpuScenePass` (`OceanFluid` + `World3d`), dirty-subrect atlas uploads, and uncapped tearing presentation.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Windows window identifier.
    /// - `&GpuFrameSubmission` - Direct-GPU batches, optional scene pass, and incremental atlas updates.
    ///
    /// # Returns
    ///
    /// - `Result<(WindowsPresentTelemetry, usize, usize), PlatformError>` - Direct GPU telemetry plus `(draw_calls, uploaded_instances)`.
    pub fn present_direct_gpu_submission(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<(WindowsPresentTelemetry, usize, usize), PlatformError> {
        let (hwnd, dxgi_cfg, existing_sc): (
            usize,
            Win32DxgiSwapChainConfig,
            Option<Arc<RwLock<Win32D3d11SwapChain>>>,
        ) = {
            let rec: &WindowsWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let WindowsWindowRecord { d3d11, .. } = rec;
            (rec.get_hwnd(), rec.get_dxgi_config(), d3d11.clone())
        };
        let swapchain_arc: Arc<RwLock<Win32D3d11SwapChain>> = match existing_sc {
            Some(sc) => sc,
            None => {
                let created: Win32D3d11SwapChain = win32_d3d11_create_swapchain(
                    hwnd,
                    submission.get_width(),
                    submission.get_height(),
                    dxgi_cfg,
                )
                .ok_or_else(|| PlatformError::SurfaceError(ERR_WIN32_D3D11_PRESENT.to_string()))?;
                let wrapped: Arc<RwLock<Win32D3d11SwapChain>> = Arc::new(RwLock::new(created));
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    let WindowsWindowRecord { d3d11, .. } = rec;
                    *d3d11 = Some(wrapped.clone());
                }
                wrapped
            }
        };
        let (sync_qpc_time, present_count, draw_calls, uploaded_instances): (
            u64,
            u32,
            usize,
            usize,
        ) = {
            let mut guard: RwLockWriteGuard<'_, Win32D3d11SwapChain> =
                safe_rwlock_write(&swapchain_arc).ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_SURFACE_LOCK_CONTENDED.to_string())
                })?;
            win32_d3d11_present_submission(&mut guard, submission)?
        };
        let telemetry: WindowsPresentTelemetry =
            self.present_gpu_direct(id, sync_qpc_time, present_count)?;
        Ok((telemetry, draw_calls, uploaded_instances))
    }

    /// Records a native DXGI/D3D11/D3D12 GPU swapchain direct present (`cpu_mirror_active = false`, `upload_bytes = 0`) with explicit DXGI timing telemetry.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Windows window identifier.
    /// - `u64` - `DXGI_FRAME_STATISTICS.SyncQPCTime` tick (`0` when unavailable).
    /// - `u32` - `DXGI_FRAME_STATISTICS.PresentCount` counter.
    ///
    /// # Returns
    ///
    /// - `Result<WindowsPresentTelemetry, PlatformError>` - Direct GPU presentation telemetry (`cpu_mirror_active = false`).
    pub fn present_gpu_direct(
        &mut self,
        id: WindowId,
        dxgi_sync_qpc_time: u64,
        dxgi_present_count: u32,
    ) -> Result<WindowsPresentTelemetry, PlatformError> {
        let (hwnd, should_reveal, dxgi_ready): (usize, bool, bool) = {
            let rec: &WindowsWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            (
                rec.get_hwnd(),
                !rec.get_revealed() && rec.get_config().get_visible(),
                rec.get_dxgi_config().get_dxgi_available() && rec.get_hwnd() != 0,
            )
        };
        if !dxgi_ready {
            if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                let mut failed: WindowsPresentTelemetry = rec.get_last_telemetry();
                failed.set_failed_frames(failed.get_failed_frames().saturating_add(1));
                rec.set_last_telemetry(failed);
            }
            return Err(PlatformError::SurfaceError(
                ERR_WIN32_DXGI_UNAVAILABLE.to_string(),
            ));
        }
        if should_reveal {
            win32_set_visible(hwnd, true);
        }
        let timing_source: WindowsPresentTimingSource = if dxgi_sync_qpc_time > 0 {
            WindowsPresentTimingSource::DxgiFrameStatistics
        } else {
            WindowsPresentTimingSource::SubmissionProxy
        };
        let rec: &mut WindowsWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if should_reveal {
            rec.set_revealed(true);
        }
        let mut tel: WindowsPresentTelemetry = rec.get_last_telemetry();
        tel.set_path(WindowsPresentationPath::GpuDirect);
        tel.set_cpu_mirror_active(false);
        tel.set_timing_source(timing_source);
        tel.set_dxgi_sync_qpc_time(dxgi_sync_qpc_time);
        tel.set_dxgi_present_count(dxgi_present_count);
        tel.set_upload_bytes(0);
        tel.set_dirty_rect_count(0);
        tel.set_direct_gpu_frames(tel.get_direct_gpu_frames().saturating_add(1));
        rec.set_presentation_path(WindowsPresentationPath::GpuDirect);
        rec.set_cpu_mirror_active(false);
        rec.set_last_telemetry(tel);
        Ok(tel)
    }

    /// Presents `framebuffer` (or only `damage` on 1:1 surfaces) over GDI `StretchDIBits` software fallback (`cpu_mirror_active = true`).
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Windows window identifier.
    /// - `&Framebuffer` - Rendered RGBA8 CPU framebuffer.
    /// - `DamageRegion` - Damaged pixel region updated this frame.
    ///
    /// # Returns
    ///
    /// - `Result<WindowsPresentTelemetry, PlatformError>` - Software GDI telemetry (`cpu_mirror_active = true`).
    pub fn present_gdi_fallback(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
        damage: DamageRegion,
    ) -> Result<WindowsPresentTelemetry, PlatformError> {
        let (hwnd, should_reveal, force_full): (usize, bool, bool) = self
            .get_windows()
            .get(&id)
            .map(|rec: &WindowsWindowRecord| {
                let is_gdi: bool =
                    rec.get_presentation_path() == WindowsPresentationPath::SoftwareGdi;
                (
                    rec.get_hwnd(),
                    !rec.get_revealed() && rec.get_config().get_visible(),
                    !rec.get_revealed() || !is_gdi,
                )
            })
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let dirty_rect: Option<Rect> = if damage.get_full_damage() || force_full {
            None
        } else {
            damage.bounds_rect()
        };
        let upload_bytes: u64 = if let Some(red_val) = dirty_rect {
            let fb_w: u32 = framebuffer.get_width();
            let fb_h: u32 = framebuffer.get_height();
            let x0: u32 = (red_val.get_x().floor().max(0.0) as u32).min(fb_w);
            let y0: u32 = (red_val.get_y().floor().max(0.0) as u32).min(fb_h);
            let x1: u32 =
                ((red_val.get_x() + red_val.get_width()).ceil().max(0.0) as u32).min(fb_w);
            let y1: u32 =
                ((red_val.get_y() + red_val.get_height()).ceil().max(0.0) as u32).min(fb_h);
            if x1 > x0 && y1 > y0 {
                u64::from(x1 - x0)
                    .saturating_mul(u64::from(y1 - y0))
                    .saturating_mul(4)
            } else {
                0
            }
        } else {
            framebuffer.get_pixels().len() as u64
        };
        let dirty_count: u32 = if damage.get_full_damage() {
            1
        } else {
            damage
                .active_rect_count()
                .max(usize::from(dirty_rect.is_some())) as u32
        };
        let res: Result<(), PlatformError> = if hwnd == 0 {
            Err(PlatformError::SurfaceError(
                ERR_WIN32_GDI_SURFACE_MISSING.to_string(),
            ))
        } else {
            win32_present_dib(hwnd, framebuffer, dirty_rect)
        };
        if let Err(err) = res {
            if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                let mut failed: WindowsPresentTelemetry = rec.get_last_telemetry();
                failed.set_path(WindowsPresentationPath::SoftwareGdi);
                failed.set_cpu_mirror_active(true);
                failed.set_failed_frames(failed.get_failed_frames().saturating_add(1));
                rec.set_presentation_path(WindowsPresentationPath::SoftwareGdi);
                rec.set_cpu_mirror_active(true);
                rec.set_last_telemetry(failed);
            }
            return Err(err);
        }
        if should_reveal {
            win32_set_visible(hwnd, true);
        }
        let rec: &mut WindowsWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if should_reveal {
            rec.set_revealed(true);
        }
        let mut tel: WindowsPresentTelemetry = rec.get_last_telemetry();
        tel.set_path(WindowsPresentationPath::SoftwareGdi);
        tel.set_cpu_mirror_active(true);
        tel.set_timing_source(WindowsPresentTimingSource::SubmissionProxy);
        tel.set_dxgi_sync_qpc_time(0);
        tel.set_dxgi_present_count(0);
        tel.set_upload_bytes(upload_bytes);
        tel.set_dirty_rect_count(dirty_count);
        tel.set_software_fallback_frames(tel.get_software_fallback_frames().saturating_add(1));
        rec.set_presentation_path(WindowsPresentationPath::SoftwareGdi);
        rec.set_cpu_mirror_active(true);
        rec.set_last_telemetry(tel);
        Ok(tel)
    }
}

/// `WindowController` implementation translating commands directly to Win32 APIs.
impl WindowController for WindowsPlatform {
    /// Applies a `WindowCommand` onto the target `HWND`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut WindowsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                win32_set_title(rec.get_hwnd(), &title);
                rec.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let rec: &mut WindowsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let width_val: u32 = width.max(1);
                let height_val: u32 = height.max(1);
                let scale: f32 = clamp_viewport_scale(rec.get_state().get_scale_factor());
                let phys_w: u32 = compute_lossless_physical_dim(f64::from(width_val), scale);
                let phys_h: u32 = compute_lossless_physical_dim(f64::from(height_val), scale);
                win32_set_size(rec.get_hwnd(), phys_w, phys_h);
                rec.get_mut_config().set_width(width_val);
                rec.get_mut_config().set_height(height_val);
                rec.get_mut_state().set_logical_width(width_val as f32);
                rec.get_mut_state().set_logical_height(height_val as f32);
                rec.get_mut_state().set_physical_width(phys_w);
                rec.get_mut_state().set_physical_height(phys_h);
                Ok(())
            }
            WindowCommand::SetAlwaysOnTop(id, on_top) => {
                let rec: &mut WindowsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                win32_set_topmost(rec.get_hwnd(), on_top);
                rec.get_mut_config().set_always_on_top(on_top);
                Ok(())
            }
            WindowCommand::SetVisible(id, visible) => {
                let rec: &mut WindowsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                win32_set_visible(rec.get_hwnd(), visible);
                rec.set_revealed(visible);
                rec.get_mut_config().set_visible(visible);
                Ok(())
            }
            WindowCommand::Close(id) => {
                let mut rec: WindowsWindowRecord = self
                    .get_mut_windows()
                    .remove(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                {
                    let WindowsWindowRecord { d3d11, .. } = &mut rec;
                    *d3d11 = None;
                }
                win32_destroy(rec.get_hwnd());
                if self.get_windows().is_empty() && self.get_wake_event() != 0 {
                    win32_close_handle(self.get_wake_event());
                    self.set_wake_event(0);
                }
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let rec: &mut WindowsWindowRecord = self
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
            WindowCommand::SetFullscreen(id, mode) => {
                let rec: &mut WindowsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let was_fs: bool = rec.get_state().get_fullscreen() != FullscreenMode::Windowed;
                let want_fs: bool = mode != FullscreenMode::Windowed;
                if was_fs != want_fs {
                    let hwnd: usize = rec.get_hwnd();
                    let mut saved_style: i32 = rec.get_saved_window_style();
                    let mut saved_placement: Win32WindowPlacement = rec.get_saved_placement();
                    win32_set_fullscreen(hwnd, want_fs, &mut saved_style, &mut saved_placement);
                    rec.set_saved_window_style(saved_style);
                    rec.set_saved_placement(saved_placement);
                }
                rec.get_mut_config().set_fullscreen(mode);
                rec.get_mut_state().set_fullscreen(mode);
                Ok(())
            }
            WindowCommand::ToggleMaximize(id) => {
                let rec: &mut WindowsWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                win32_toggle_maximize(rec.get_hwnd());
                Ok(())
            }
            WindowCommand::SetCursor(id, cursor) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                win32_apply_cursor(cursor);
                Ok(())
            }
            WindowCommand::SetPointerLock(id, locked) => {
                let (changed, hwnd): (bool, usize) = {
                    let rec: &mut WindowsWindowRecord = self
                        .get_mut_windows()
                        .get_mut(&id)
                        .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                    let prev_locked: bool = rec.get_pointer_locked();
                    rec.set_pointer_locked(locked);
                    (prev_locked != locked, rec.get_hwnd())
                };
                win32_set_pointer_lock(hwnd, locked);
                if changed {
                    self.get_mut_pending_events()
                        .push(WindowEvent::PointerLockChanged(id, locked));
                }
                Ok(())
            }
            WindowCommand::SetIme(id, enabled, rect) => {
                let rec: &WindowsWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                win32_set_ime(
                    rec.get_hwnd(),
                    enabled,
                    rect,
                    rec.get_state().get_scale_factor(),
                );
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetStatusBarStyle(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for native Windows.
impl PlatformBackend for WindowsPlatform {
    /// Returns `PlatformKind::Windows`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::Windows`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::Windows
    }

    /// Returns Windows desktop capabilities.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Windows capability flags.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(PlatformKind::Windows)
    }

    /// Creates a real Win32 `HWND`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initial window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let mut registered: bool = self.get_class_registered();
        let (hwnd, hinstance, scale): (usize, usize, f32) =
            win32_create_window(config, &mut registered)?;
        self.set_class_registered(registered);
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let mut state: WindowState = WindowState::from_config(id, config, scale);
        let hz: f32 = win32_display_refresh_rate_hz(hwnd);
        state
            .get_mut_display()
            .set_refresh_rate_hz(hz.round() as u32);
        let dxgi_config: Win32DxgiSwapChainConfig = win32_probe_dxgi_swapchain_config();
        let initial_path: WindowsPresentationPath = Self::select_presentation_path(
            config.get_render().get_mode(),
            dxgi_config.get_dxgi_available(),
        );
        let initial_cpu_mirror: bool = initial_path != WindowsPresentationPath::GpuDirect;
        self.get_mut_windows().insert(
            id,
            WindowsWindowRecord {
                config: config.clone(),
                state,
                hwnd,
                hinstance,
                revealed: false,
                saved_window_style: 0,
                saved_placement: Win32WindowPlacement::default(),
                dxgi_config,
                presentation_path: initial_path,
                cpu_mirror_active: initial_cpu_mirror,
                last_telemetry: WindowsPresentTelemetry {
                    path: initial_path,
                    cpu_mirror_active: initial_cpu_mirror,
                    timing_source: WindowsPresentTimingSource::Unobservable,
                    dxgi_sync_qpc_time: 0,
                    dxgi_present_count: 0,
                    upload_bytes: 0,
                    dirty_rect_count: 0,
                    direct_gpu_frames: 0,
                    software_fallback_frames: 0,
                    failed_frames: 0,
                },
                d3d11: None,
                pointer_locked: false,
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
        self.get_windows()
            .get(&id)
            .map(WindowsWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::Win32` for Direct3D / Vulkan surface binding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Win32 handle pair.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::Win32 {
                hwnd: rec.get_hwnd(),
                hinstance: rec.get_hinstance(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Pumps Win32 messages and drains pending events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        let mut tokens: Vec<NativeModalToken> = Vec::new();
        win32_dequeue_modal_tokens(&mut tokens);
        win32_dispatch_modal_tokens(&tokens);
        let Self {
            windows,
            pending_events,
            ..
        } = self;
        win32_drain_queued_events(windows, pending_events);
        drain_events_preserving_capacity(pending_events)
    }

    /// Phase-1 two-phase Win32 dequeue separating `MsgWaitForMultipleObjects`/`PeekMessageW` from modal `DispatchMessageW`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `NativeEventWait` - Non-blocking poll or blocking wait policy.
    ///
    /// # Returns
    ///
    /// - `NativeEventBatch` - Deferred Win32 modal tokens and already-queued events.
    fn dequeue_native_events(&mut self, wait: NativeEventWait) -> NativeEventBatch {
        if self.get_pending_events().is_empty() && !self.get_windows().is_empty() {
            let mut wait_handles: [isize; 1] = [0; 1];
            let mut handle_count: usize = 0;
            let wake_handle: isize = self.get_wake_event();
            if wake_handle != 0 {
                wait_handles[0] = wake_handle;
                handle_count = 1;
            }
            match wait {
                NativeEventWait::Poll => {}
                NativeEventWait::Infinite => {
                    let _: u32 =
                        win32_wait_for_events(&wait_handles[..handle_count], WIN32_WAIT_INFINITE);
                }
                NativeEventWait::Timeout(timeout_ms) => {
                    let _: u32 = win32_wait_for_events(&wait_handles[..handle_count], timeout_ms);
                }
            }
        }
        let mut modal_tokens: Vec<NativeModalToken> = Vec::new();
        win32_dequeue_modal_tokens(&mut modal_tokens);
        NativeEventBatch {
            events: Vec::new(),
            modal_tokens,
            needs_post_sync: true,
        }
    }

    /// Phase-3 post-modal Win32 drain merging events captured by `win32_wnd_proc`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `Vec<WindowEvent>` - Events collected before modal dispatch.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered pending window events.
    fn finish_native_events(&mut self, mut events: Vec<WindowEvent>) -> Vec<WindowEvent> {
        let Self {
            windows,
            pending_events,
            ..
        } = self;
        win32_drain_queued_events(windows, pending_events);
        events.extend(take(pending_events));
        events
    }

    /// Blocks via Win32 `MsgWaitForMultipleObjects` with zero CPU usage and zero idle wakeups until an OS message or explicit wakeup event arrives, then drains all messages.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Events received upon wake.
    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        if self.get_pending_events().is_empty() && !self.get_windows().is_empty() {
            let mut wait_handles: [isize; 1] = [0; 1];
            let mut handle_count: usize = 0;
            let wake_handle: isize = self.get_wake_event();
            if wake_handle != 0 {
                wait_handles[0] = wake_handle;
                handle_count = 1;
            }
            let _: u32 = win32_wait_for_events(&wait_handles[..handle_count], WIN32_WAIT_INFINITE);
        }
        self.poll_events()
    }

    /// Blocks via Win32 `MsgWaitForMultipleObjects` until an OS message/wakeup arrives or `timeout_ms` elapses.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `u32` - Maximum wait duration in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Events received upon wake (empty on timeout).
    fn wait_for_events_timeout(&mut self, timeout_ms: u32) -> Vec<WindowEvent> {
        if self.get_pending_events().is_empty() && !self.get_windows().is_empty() {
            let mut wait_handles: [isize; 1] = [0; 1];
            let mut handle_count: usize = 0;
            let wake_handle: isize = self.get_wake_event();
            if wake_handle != 0 {
                wait_handles[0] = wake_handle;
                handle_count = 1;
            }
            let _: u32 = win32_wait_for_events(&wait_handles[..handle_count], timeout_ms);
        }
        self.poll_events()
    }

    /// Updates Win32 background frame-pump pause state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `bool` - `true` when paused in background; `false` when active.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the Win32 frame pump is currently paused for background freeze.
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

    /// Blits `framebuffer` directly to the Win32 `HWND` via GDI `StretchDIBits`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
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

    /// Blits `framebuffer` (or only `damage` on 1:1 surfaces) onto the Win32 `HWND` and reveals the window after Frame 1.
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
        let _: WindowsPresentTelemetry = self.present_gdi_fallback(id, framebuffer, damage)?;
        Ok(())
    }

    /// Presents `submission` directly to the Win32 window's DXGI 1.6 / D3D11 swapchain without CPU RGBA mirroring.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `WindowId` - Window handle.
    /// - `&GpuFrameSubmission` - Direct-GPU primitive batches and atlas payloads.
    ///
    /// # Returns
    ///
    /// - `Result<GpuPresentReceipt, PlatformError>` - Direct GPU presentation receipt or unsupported fallback signal.
    fn present_gpu_frame(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        let has_hwnd: bool = self
            .get_windows()
            .get(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?
            .get_hwnd()
            != 0;
        if !has_hwnd {
            return Ok(GpuPresentReceipt::default());
        }
        if submission.get_width() == 0 || submission.get_height() == 0 {
            return Ok(GpuPresentReceipt::new(true, 0, 0, 0, 0, false));
        }
        match self.present_direct_gpu_submission(id, submission) {
            Ok((telemetry, draw_calls, uploaded_instances)) => Ok(GpuPresentReceipt::new(
                true,
                draw_calls,
                uploaded_instances,
                telemetry.get_dxgi_sync_qpc_time(),
                0,
                false,
            )),
            Err(PlatformError::SurfaceError(msg)) if msg == ERR_WIN32_D3D11_DEVICE_LOST => {
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    let WindowsWindowRecord { d3d11, .. } = rec;
                    *d3d11 = None;
                }
                Ok(GpuPresentReceipt::new(false, 0, 0, 0, 0, true))
            }
            Err(PlatformError::SurfaceError(_)) => Ok(GpuPresentReceipt::default()),
            Err(err) => Err(err),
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
        read_system_clipboard().or_else(|| {
            let Self {
                clipboard_cache, ..
            } = self;
            clipboard_cache.clone()
        })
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

    /// Synchronizes accessibility tree updates and notifies Win32 UIA/MSAA when focus moves.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental accessibility diff.
    fn sync_accessibility(&mut self, id: WindowId, tree: &A11yTree, diff: &A11yTreeDiff) {
        if diff.focus_transition().is_some()
            && let Some(rec) = self.get_windows().get(&id)
        {
            win32_notify_a11y_event(rec.get_hwnd(), WIN32_EVENT_OBJECT_FOCUS);
        }
        let payload: String = tree.to_bridge_json(PlatformKind::Windows);
        let _: bool = dispatch_native_action(NATIVE_ACTION_A11Y_TREE, "", &payload);
    }

    /// Signals a Win32 live-region accessibility announcement on `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, id: WindowId, announcement: &A11yAnnouncement) {
        if let Some(rec) = self.get_windows().get(&id) {
            win32_notify_a11y_event(rec.get_hwnd(), WIN32_EVENT_OBJECT_LIVEREGIONCHANGED);
        }
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_A11Y_ANNOUNCE,
            announcement.get_politeness().as_str(),
            announcement.get_message(),
        );
    }

    /// Queries live Windows accessibility preferences (`SPI_GETCLIENTAREAANIMATION`, `SPI_GETSCREENREADER`, High Contrast).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `A11yPreferences` - Active Windows accessibility preferences snapshot.
    fn accessibility_preferences(&self) -> A11yPreferences {
        win32_query_a11y_preferences()
    }

    /// Queries the active Windows light/dark application appearance via the Personalize registry key.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active appearance mode.
    fn system_theme(&self) -> ThemeMode {
        win32_system_theme()
    }

    /// Returns the atomic disk JSON preference storage handle (`%APPDATA%\euv\prefs.json` or `EUV_PREFS_PATH`).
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

    /// Queries the active Win32 monitor refresh rate via GDI `GetDeviceCaps`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active monitor refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        let hwnd: usize = self
            .get_windows()
            .values()
            .next()
            .map(WindowsWindowRecord::get_hwnd)
            .unwrap_or(0);
        win32_display_refresh_rate_hz(hwnd)
    }

    /// Configures DXGI swapchain presentation synchronization across all live Win32 windows (`Immediate` uncapped tearing, `Mailbox` zero-sync, or `VSync`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `PresentMode` - Requested presentation synchronization policy.
    fn set_present_mode(&mut self, mode: PresentMode) {
        self.set_active_present_mode(mode);
        for rec in self.get_mut_windows().values_mut() {
            let WindowsWindowRecord { d3d11, .. } = rec;
            if let Some(sc_arc) = d3d11.as_ref()
                && let Ok(mut sc) = sc_arc.try_write()
            {
                sc.set_present_mode(mode);
            }
        }
    }

    /// Returns the active Win32 presentation synchronization mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PresentMode` - Active Win32 presentation synchronization policy.
    fn present_mode(&self) -> PresentMode {
        self.get_active_present_mode()
    }

    /// Synchronizes Win32 DWM title-bar chrome and the cached `WM_ERASEBKGND` solid brush for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `WindowId` - Target window handle.
    /// - `Color` - Effective opaque theme or root background color.
    fn set_window_background_color(&mut self, id: WindowId, color: Color) {
        if let Some(rec) = self.get_windows().get(&id) {
            let hwnd: usize = rec.get_hwnd();
            if hwnd != 0 {
                win32_apply_window_background_color(hwnd as isize, color);
            }
        }
    }

    /// Resolves a managed `WindowId` matching raw Win32 `HWND` handle `native_window`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `usize` - Raw `HWND` address cast to `usize`.
    ///
    /// # Returns
    ///
    /// - `Option<WindowId>` - Matching managed window identifier when open.
    fn window_id_for_native_handle(&self, native_window: usize) -> Option<WindowId> {
        self.get_windows().iter().find_map(
            |(id, rec): (&WindowId, &WindowsWindowRecord)| -> Option<WindowId> {
                if rec.get_hwnd() == native_window {
                    Some(*id)
                } else {
                    None
                }
            },
        )
    }

    /// Immediately synchronizes `WindowsWindowRecord` logical/physical dimensions during synchronous `WM_SIZE` / `WM_DPICHANGED` live resize callbacks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `WindowId` - Target window handle.
    /// - `u32` - Logical width in DIPs.
    /// - `u32` - Logical height in DIPs.
    /// - `u32` - Physical width in device pixels.
    /// - `u32` - Physical height in device pixels.
    /// - `f32` - Active DPI scale factor.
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
        let safe_scale: f32 = clamp_viewport_scale(scale_factor);
        let safe_pw: u32 = physical_width.max(1);
        let safe_ph: u32 = physical_height.max(1);
        let safe_lw: u32 = logical_width.max(1);
        let safe_lh: u32 = logical_height.max(1);
        rec.get_mut_config().set_width(safe_lw);
        rec.get_mut_config().set_height(safe_lh);
        rec.get_mut_state().set_scale_factor(safe_scale);
        rec.get_mut_state()
            .set_logical_width(((safe_pw as f32) / safe_scale).max(1.0));
        rec.get_mut_state()
            .set_logical_height(((safe_ph as f32) / safe_scale).max(1.0));
        rec.get_mut_state().set_physical_width(safe_pw);
        rec.get_mut_state().set_physical_height(safe_ph);
    }
}

/// `PlatformStorage` implementation backed by Windows atomic JSON preference storage.
impl PlatformStorage for WindowsPlatform {
    /// Reads a key from persistent Windows JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Windows platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.persistent_storage().get(key)
    }

    /// Persists a key-value pair into Windows JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.persistent_storage().set(key, value)
    }

    /// Removes `key` from Windows JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        self.persistent_storage().remove(key)
    }

    /// Clears all keys from Windows JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Windows platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.persistent_storage().clear()
    }
}

/// Deterministic teardown closing all remaining Win32 windows and wake-event handles when dropped.
impl Drop for WindowsPlatform {
    /// Closes every open Win32 window and releases the kernel wake event if still open.
    fn drop(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        if self.get_wake_event() != 0 {
            win32_close_handle(self.get_wake_event());
            self.set_wake_event(0);
        }
    }
}
