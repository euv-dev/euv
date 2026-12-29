use super::*;

impl Drop for ExternalHttpHandlerTestGuard {
    fn drop(&mut self) {
        ReleaseUpdateController::register_http_handler(None);
    }
}

impl GuestApp for DemoGuestSdkApp {
    fn init(init: GuestHostInit) -> Self {
        Self {
            version: init.get_app_version().clone(),
            events_seen: 0,
            ticks_seen: 0,
            dirty: true,
            counter: 7,
            reject_restore: false,
        }
    }

    fn handle_event(&mut self, event: GuestHostEvent) {
        let Self {
            events_seen,
            dirty,
            counter,
            reject_restore,
            ..
        } = self;
        *events_seen = events_seen.saturating_add(1);
        *dirty = true;
        if let GuestHostEvent::Custom { channel, .. } = event {
            if channel == "bump" {
                *counter = counter.saturating_add(1);
            } else if channel == "reject_restore" {
                *reject_restore = true;
            }
        }
    }

    fn tick(&mut self, _dt_secs: f32, _now_ms: f64) -> GuestTickOutcome {
        let Self {
            ticks_seen, dirty, ..
        } = self;
        *ticks_seen = ticks_seen.saturating_add(1);
        let flags: u32 = if *dirty {
            GUEST_TICK_FLAG_NEEDS_RENDER
        } else {
            0
        };
        GuestTickOutcome::new(16, flags)
    }

    fn render(
        &mut self,
        width: f32,
        height: f32,
        scale_factor: f32,
        out: &mut DisplayList,
    ) -> bool {
        let Self { dirty, counter, .. } = self;
        if !*dirty {
            return false;
        }
        *dirty = false;
        out.set_viewport(Size::new(width, height));
        out.set_scale_factor(scale_factor);
        out.push(DrawCommand::Clear(Color::rgba(14, 22, 34, 255)));
        out.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(8.0, 8.0, (width - 16.0).max(1.0), (height - 16.0).max(1.0)),
            color: Color::rgba((*counter % 255) as u8, 120, 220, 255),
            radius: CornerRadius::all(8.0),
            border: Border::default(),
        });
        true
    }

    fn snapshot_state(&self) -> GuestSwapEnvelope {
        let Self {
            version,
            counter,
            events_seen,
            ..
        } = self;
        let payload: Vec<u8> = format!("{counter}:{events_seen}").into_bytes();
        GuestSwapEnvelope::new(
            1,
            version.clone(),
            payload,
            vec![GuestStreamHandle::new(
                42,
                "http".to_string(),
                "cursor-1".to_string(),
            )],
        )
    }

    fn restore_state(&mut self, envelope: GuestSwapEnvelope) -> Result<(), GuestAbiError> {
        let Self {
            counter,
            dirty,
            reject_restore,
            ..
        } = self;
        if *reject_restore || envelope.get_schema_version() != 1 {
            return Err(GuestAbiError::InvalidTag {
                kind: "schema_version",
                tag: envelope.get_schema_version(),
            });
        }
        let text: &str =
            from_utf8(envelope.get_state_bytes()).map_err(|_| GuestAbiError::InvalidUtf8)?;
        if let Some(first) = text.split(':').next()
            && let Ok(parsed) = first.parse::<u32>()
        {
            *counter = parsed;
        }
        *dirty = true;
        Ok(())
    }
}

impl GuestApp for AltGuestSdkApp {
    fn init(_init: GuestHostInit) -> Self {
        Self { marker: 1 }
    }

    fn handle_event(&mut self, _event: GuestHostEvent) {
        let Self { marker } = self;
        *marker = marker.saturating_add(1);
    }

    fn tick(&mut self, _dt_secs: f32, _now_ms: f64) -> GuestTickOutcome {
        GuestTickOutcome::new(16, 0)
    }

    fn render(
        &mut self,
        _width: f32,
        _height: f32,
        _scale_factor: f32,
        _out: &mut DisplayList,
    ) -> bool {
        false
    }

    fn snapshot_state(&self) -> GuestSwapEnvelope {
        GuestSwapEnvelope::new(1, "alt".to_string(), Vec::new(), Vec::new())
    }

    fn restore_state(&mut self, _envelope: GuestSwapEnvelope) -> Result<(), GuestAbiError> {
        Ok(())
    }
}

impl WindowController for EbMockGpuPlatform {
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        let Self { inner, .. } = self;
        inner.apply_command(command)
    }
}

impl PlatformBackend for EbMockGpuPlatform {
    fn kind(&self) -> PlatformKind {
        let Self { inner, .. } = self;
        inner.kind()
    }

    fn capabilities(&self) -> PlatformCapabilities {
        let Self { inner, .. } = self;
        inner.capabilities()
    }

    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let Self { inner, .. } = self;
        inner.create_window(config)
    }

    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        let Self { inner, .. } = self;
        inner.window_state(id)
    }

    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        let Self { inner, .. } = self;
        inner.raw_window_handle(id)
    }

    fn poll_events(&mut self) -> Vec<WindowEvent> {
        let Self { inner, .. } = self;
        inner.poll_events()
    }

    fn present_framebuffer(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
    ) -> Result<(), PlatformError> {
        let Self { inner, fb_fail, .. } = self;
        if fb_fail.get() {
            return Err(PlatformError::SurfaceError("mock-fb-fail".to_string()));
        }
        inner.present_framebuffer(id, framebuffer)
    }

    fn present_gpu_frame(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        let Self {
            inner, gpu_mode, ..
        } = self;
        match gpu_mode.get() {
            0 => inner.present_gpu_frame(id, submission),
            1 => Ok(GpuPresentReceipt::default()),
            2 => Err(PlatformError::SurfaceError("mock-gpu-surface".to_string())),
            _ => Err(PlatformError::Unsupported(
                "mock-gpu-unsupported".to_string(),
            )),
        }
    }

    fn read_clipboard(&self) -> Option<String> {
        let Self { inner, .. } = self;
        inner.read_clipboard()
    }

    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        let Self { inner, .. } = self;
        inner.write_clipboard(text)
    }

    fn system_theme(&self) -> ThemeMode {
        let Self { inner, .. } = self;
        inner.system_theme()
    }

    fn persistent_storage(&self) -> PlatformStorageHandle {
        let Self { inner, .. } = self;
        inner.persistent_storage()
    }

    fn display_refresh_rate_hz(&self) -> f32 {
        let Self { inner, .. } = self;
        inner.display_refresh_rate_hz()
    }
}
