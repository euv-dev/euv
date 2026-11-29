use super::*;

/// Default initialization for `LinuxPlatform`.
impl Default for LinuxPlatform {
    /// Creates an empty Linux X11 / Wayland platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Linux backend.
    fn default() -> Self {
        Self {
            next_id: 1,
            x11_lib: 0,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard_cache: None,
            pump_paused: false,
        }
    }
}

/// X11/Wayland system event injection and Wayland VSync/output callbacks for `LinuxPlatform`.
impl LinuxPlatform {
    /// Enqueues a normalized Linux `SystemEvent` to be drained on the next `poll_events()` tick.
    ///
    /// # Arguments
    ///
    /// - `SystemEvent` - System event to enqueue.
    pub fn push_system_event(&mut self, event: SystemEvent) {
        self.get_mut_pending_events()
            .push(WindowEvent::System(event));
    }

    /// Records a Wayland `wl_output.mode` refresh rate in millihertz (e.g. `240000` -> `240Hz`) for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Wayland window identifier.
    /// - `u32` - Output refresh rate in millihertz.
    pub fn on_wayland_output_mode(&mut self, id: WindowId, refresh_milli_hz: u32) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            rec.set_wayland_output_refresh_milli_hz(refresh_milli_hz);
            let hz: f32 = ((refresh_milli_hz as f32) / 1000.0)
                .clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ);
            rec.get_mut_state()
                .get_mut_display()
                .set_refresh_rate_hz(hz.round() as u32);
        }
    }

    /// Handles a Wayland `wl_surface::frame` done callback and schedules a redraw when active.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Wayland window identifier.
    pub fn on_wayland_frame_callback(&mut self, id: WindowId) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            rec.set_wayland_frame_callback_pending(false);
        }
        if !self.get_pump_paused() {
            self.get_mut_pending_events()
                .push(WindowEvent::RedrawRequested(id));
        }
    }

    /// Records a Wayland `wp_presentation` feedback timestamp in nanoseconds for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Wayland window identifier.
    /// - `u64` - Compositor presentation timestamp in nanoseconds.
    pub fn on_wayland_presentation_feedback(&mut self, id: WindowId, timestamp_ns: u64) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            rec.set_wayland_presentation_time_ns(timestamp_ns);
        }
    }
}

/// `WindowController` implementation for Linux X11 / Wayland.
impl WindowController for LinuxPlatform {
    /// Applies a `WindowCommand` onto the native X11 or Wayland window.
    ///
    /// # Arguments
    ///
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut LinuxWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if !rec.get_is_wayland() {
                    linux_x11_set_title(rec.get_display(), rec.get_window(), &title);
                }
                rec.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let rec: &mut LinuxWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let w: u32 = width.max(1);
                let h: u32 = height.max(1);
                if !rec.get_is_wayland() {
                    linux_x11_resize(rec.get_display(), rec.get_window(), w, h);
                }
                let scale: f32 = rec.get_state().get_scale_factor();
                rec.get_mut_config().set_width(w);
                rec.get_mut_config().set_height(h);
                rec.get_mut_state().set_logical_width(w as f32);
                rec.get_mut_state().set_logical_height(h as f32);
                rec.get_mut_state()
                    .set_physical_width(((w as f32) * scale).round() as u32);
                rec.get_mut_state()
                    .set_physical_height(((h as f32) * scale).round() as u32);
                Ok(())
            }
            WindowCommand::Close(id) => {
                let rec: LinuxWindowRecord = self
                    .get_mut_windows()
                    .remove(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if rec.get_is_wayland() {
                    linux_wayland_disconnect(rec.get_display());
                } else {
                    linux_x11_destroy(rec.get_display(), rec.get_window());
                }
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let rec: &mut LinuxWindowRecord = self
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
                let rec: &mut LinuxWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_fullscreen(mode);
                rec.get_mut_state().set_fullscreen(mode);
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetCursor(id, _)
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

/// `PlatformBackend` implementation for native Linux.
impl PlatformBackend for LinuxPlatform {
    /// Returns `PlatformKind::Linux`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::Linux`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::Linux
    }

    /// Returns Linux desktop capabilities.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Linux capability flags.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(PlatformKind::Linux)
    }

    /// Opens an X11 or Wayland window via dynamic `dlopen`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initial window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let native: LinuxNativeWindowHandle = linux_create_native_window(config)?;
        if !native.get_is_wayland() {
            self.set_x11_lib(native.get_lib());
        }
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let mut state: WindowState =
            WindowState::from_config(id, config, native.get_scale_factor());
        let hz: f32 = if native.get_is_wayland() {
            linux_display_refresh_rate_hz(null_mut(), 0)
        } else {
            linux_display_refresh_rate_hz(
                native.get_display() as *mut c_void,
                native.get_window() as usize,
            )
        };
        state
            .get_mut_display()
            .set_refresh_rate_hz(hz.round() as u32);
        self.get_mut_windows().insert(
            id,
            LinuxWindowRecord {
                config: config.clone(),
                state,
                is_wayland: native.get_is_wayland(),
                display: native.get_display(),
                window: native.get_window(),
                gc: native.get_gc(),
                visual: native.get_visual(),
                depth: native.get_depth(),
                wm_delete_atom: native.get_wm_delete_atom(),
                revealed: native.get_is_wayland(),
                mit_shm_available: native.get_mit_shm_available(),
                wayland_vulkan_wsi: native.get_wayland_vulkan_wsi(),
                wayland_output_refresh_milli_hz: 0,
                wayland_presentation_time_ns: 0,
                wayland_frame_callback_pending: false,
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
            .map(LinuxWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::Xlib` or `RawWindowHandle::Wayland` for Vulkan/EGL surface binding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Native Linux display/window handle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => {
                if rec.get_is_wayland() {
                    RawWindowHandle::Wayland {
                        surface: rec.get_window() as usize,
                        display: rec.get_display(),
                    }
                } else {
                    RawWindowHandle::Xlib {
                        window: rec.get_window(),
                        display: rec.get_display(),
                    }
                }
            }
            None => RawWindowHandle::Headless,
        }
    }

    /// Pumps pending X11 events and drains queued Linux events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        let Self {
            windows,
            pending_events,
            ..
        } = self;
        linux_x11_pump_events(windows, pending_events);
        take(pending_events)
    }

    /// Blocks on Wayland `wl_display_dispatch` or X11 `XNextEvent` with zero CPU usage until an OS event wakes the connection.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Events received upon wake.
    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        let Self {
            windows,
            pending_events,
            ..
        } = self;
        if pending_events.is_empty() && !windows.is_empty() {
            linux_x11_wait_events(windows, pending_events);
        }
        take(pending_events)
    }

    /// Updates Linux background frame-pump pause state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `bool` - `true` when paused in background; `false` when active.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the Linux frame pump is currently paused for background freeze.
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

    /// Presents `framebuffer` to the active Linux window surface via X11 `XCreateImage` + `XPutImage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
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
        self.present_framebuffer_region(id, framebuffer, DamageRegion::full())
    }

    /// Presents `framebuffer` (or only `damage`) onto the active Linux X11 or Wayland window and maps X11 windows after Frame 1.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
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
        let (res, should_map, display, window): (Result<(), PlatformError>, bool, usize, u64) = {
            let rec: &LinuxWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let present_res: Result<(), PlatformError> =
                linux_x11_present_framebuffer(rec, framebuffer, dirty_rect);
            (
                present_res,
                !rec.get_is_wayland() && !rec.get_revealed() && rec.get_config().get_visible(),
                rec.get_display(),
                rec.get_window(),
            )
        };
        if res.is_ok() && should_map {
            linux_x11_map_window(display, window);
            if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                rec.set_revealed(true);
            }
        }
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

    /// Writes `text` to clipboard cache.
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

    /// Returns active system theme mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active appearance mode.
    fn system_theme(&self) -> ThemeMode {
        ThemeMode::Light
    }

    /// Queries the native Linux display refresh rate via XRandR or `EUV_REFRESH_RATE_HZ`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active display refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        if let Some(wl_milli_hz) = self
            .get_windows()
            .values()
            .find(|rec: &&LinuxWindowRecord| {
                rec.get_is_wayland() && rec.get_wayland_output_refresh_milli_hz() >= 24_000
            })
            .map(LinuxWindowRecord::get_wayland_output_refresh_milli_hz)
        {
            return ((wl_milli_hz as f32) / 1000.0).clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ);
        }
        let (display, window): (*mut c_void, usize) = self
            .get_windows()
            .values()
            .find(|rec: &&LinuxWindowRecord| !rec.get_is_wayland())
            .map(|rec: &LinuxWindowRecord| {
                (rec.get_display() as *mut c_void, rec.get_window() as usize)
            })
            .unwrap_or((null_mut(), 0));
        linux_display_refresh_rate_hz(display, window)
    }
}
