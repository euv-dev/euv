use super::*;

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
        }
    }
}

/// Win32 system event injection helpers for `WindowsPlatform`.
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
                let w: u32 = width.max(1);
                let h: u32 = height.max(1);
                win32_set_size(rec.get_hwnd(), w, h);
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
                let rec: WindowsWindowRecord = self
                    .get_mut_windows()
                    .remove(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                win32_destroy(rec.get_hwnd());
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
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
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
        let Self {
            windows,
            pending_events,
            ..
        } = self;
        win32_pump_messages(windows, pending_events);
        take(pending_events)
    }

    /// Blocks via Win32 `WaitMessage` with zero CPU usage until an OS message arrives, then drains all messages.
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
            win32_wait_for_message();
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
        let dirty_rect: Option<Rect> = if damage.get_full_damage() {
            None
        } else {
            damage.bounds_rect()
        };
        let (hwnd, should_reveal): (usize, bool) = self
            .get_windows()
            .get(&id)
            .map(|rec: &WindowsWindowRecord| {
                (
                    rec.get_hwnd(),
                    !rec.get_revealed() && rec.get_config().get_visible(),
                )
            })
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let res: Result<(), PlatformError> = win32_present_dib(hwnd, framebuffer, dirty_rect);
        if res.is_ok() && should_reveal {
            win32_set_visible(hwnd, true);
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

    /// Returns default system theme mode.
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
}
