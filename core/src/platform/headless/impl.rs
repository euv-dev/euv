use super::*;

/// Default `HeadlessPlatform` at 1.0x scale and Light theme.
impl Default for HeadlessPlatform {
    /// Creates a clean offscreen headless platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `HeadlessPlatform`.
    fn default() -> Self {
        Self {
            emulated_kind: PlatformKind::Headless,
            scale_factor: 1.0,
            safe_area: SafeAreaInsets::default(),
            theme: ThemeMode::Light,
            refresh_rate_hz: FALLBACK_REFRESH_RATE_HZ,
            next_id: 1,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard: None,
            pump_paused: false,
            wait_calls: 0,
            capture_last_frame: false,
            active_present_mode: PresentMode::VSync,
            storage: PlatformStorageHandle::in_memory(),
            last_a11y_tree: None,
            a11y_announcements: Vec::new(),
            a11y_preferences: A11yPreferences::default(),
            pending_a11y_actions: Vec::new(),
        }
    }
}

/// Configuration and event injection helpers for `HeadlessPlatform`.
impl HeadlessPlatform {
    /// Creates a headless platform emulating a specific target platform's form factor and DPI.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target platform to emulate.
    /// - `f32` - Simulated DPI scale factor.
    /// - `SafeAreaInsets` - Simulated safe-area insets.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured headless backend.
    #[must_use]
    pub fn emulating(platform: PlatformKind, scale_factor: f32, safe_area: SafeAreaInsets) -> Self {
        let mut backend: Self = Self::default();
        backend.set_emulated_kind(platform);
        backend.set_scale_factor(scale_factor.max(0.5));
        backend.set_safe_area(safe_area);
        backend
    }

    /// Builder configuring initial simulated OS accessibility preferences.
    ///
    /// # Arguments
    ///
    /// - `Self` - Headless platform builder.
    /// - `A11yPreferences` - Simulated accessibility preferences.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated headless backend.
    #[must_use]
    pub fn with_a11y_preferences(mut self, prefs: A11yPreferences) -> Self {
        self.set_a11y_preferences(prefs.sanitized());
        self
    }

    /// Injects a synthetic assistive-technology action to be drained by `App::step_frame`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `NodeId` - Target scene node identifier.
    /// - `A11yAction` - Semantic accessibility action to enqueue.
    pub fn inject_a11y_action(&mut self, target: NodeId, action: A11yAction) {
        self.get_mut_pending_a11y_actions()
            .push(A11yActionRequest::new(target, action));
    }

    /// Returns the last synchronized `A11yTree` snapshot recorded by this headless backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Headless platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<&A11yTree>` - Most recently synchronized accessibility tree.
    #[must_use]
    pub fn last_a11y_tree_snapshot(&self) -> Option<&A11yTree> {
        let Self { last_a11y_tree, .. } = self;
        last_a11y_tree.as_ref()
    }

    /// Drains all recorded live accessibility announcements for test assertions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    ///
    /// # Returns
    ///
    /// - `Vec<A11yAnnouncement>` - Recorded announcements in emission order.
    pub fn take_a11y_announcements(&mut self) -> Vec<A11yAnnouncement> {
        let queue: &mut Vec<A11yAnnouncement> = self.get_mut_a11y_announcements();
        let mut out: Vec<A11yAnnouncement> = Vec::with_capacity(queue.len());
        out.append(queue);
        out
    }

    /// Overrides the simulated hardware refresh rate in Hertz for deterministic high-refresh testing.
    ///
    /// # Arguments
    ///
    /// - `Self` - Headless platform builder.
    /// - `f32` - Simulated display refresh rate in Hertz (`24.0`..=`480.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated headless backend.
    #[must_use]
    pub fn with_refresh_rate_hz(mut self, hz: f32) -> Self {
        let pacing: FramePacingConfig = compute_frame_pacing(hz);
        self.set_refresh_rate_hz(pacing.get_preferred_hz());
        self
    }

    /// Configures initial simulated OS light/dark appearance mode on builder startup.
    ///
    /// # Arguments
    ///
    /// - `Self` - Headless platform builder.
    /// - `bool` - `true` for `ThemeMode::Dark`; `false` for `ThemeMode::Light`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated headless backend.
    #[must_use]
    pub fn with_system_dark_mode(mut self, is_dark: bool) -> Self {
        self.set_theme(if is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        });
        self
    }

    /// Simulates a live OS light/dark appearance change, updating `system_theme()` and enqueueing `ThemeChanged` events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `bool` - `true` for `ThemeMode::Dark`; `false` for `ThemeMode::Light`.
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

    /// Enqueues a synthetic `WindowEvent` to be consumed on the next `poll_events()` call.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `WindowEvent` - Synthetic event to inject.
    pub fn push_event(&mut self, event: WindowEvent) {
        self.get_mut_pending_events().push(event);
    }

    /// Enqueues a synthetic `SystemEvent` wrapped as `WindowEvent::System` for deterministic testing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `SystemEvent` - System event to inject.
    pub fn push_system_event(&mut self, event: SystemEvent) {
        self.get_mut_pending_events()
            .push(WindowEvent::System(event));
    }

    /// Returns a reference to the last presented `Framebuffer` for `id` when `capture_last_frame` is enabled.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&Framebuffer>` - Most recently captured pixel buffer, or `None` when snapshot capture is disabled.
    #[must_use]
    pub fn last_framebuffer(&self, id: WindowId) -> Option<&Framebuffer> {
        if !self.get_capture_last_frame() {
            return None;
        }
        self.get_windows()
            .get(&id)
            .map(HeadlessWindowRecord::get_last_frame)
    }
}

/// `WindowController` implementation for `HeadlessPlatform`.
impl WindowController for HeadlessPlatform {
    /// Applies a `WindowCommand` against the in-memory headless window record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Success or `WindowNotFound`.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        let id: WindowId = match &command {
            WindowCommand::SetTitle(id, _)
            | WindowCommand::SetSize(id, _, _)
            | WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetFullscreen(id, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetCursor(id, _)
            | WindowCommand::SetPointerLock(id, _)
            | WindowCommand::SetIme(id, _, _)
            | WindowCommand::SetStatusBarStyle(id, _)
            | WindowCommand::RequestRedraw(id)
            | WindowCommand::SetRenderMode(id, _)
            | WindowCommand::Close(id) => *id,
        };
        match command {
            WindowCommand::Close(_) => {
                if self.get_mut_windows().remove(&id).is_none() {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    if let Some(encoded) =
                        AppGuestHostBridge::encode_window_command(&WindowCommand::Close(id))
                    {
                        let _: bool = GuestSdkHost::host_push_window_command(&encoded);
                    }
                }
                Ok(())
            }
            WindowCommand::RequestRedraw(_) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    if let Some(encoded) =
                        AppGuestHostBridge::encode_window_command(&WindowCommand::RequestRedraw(id))
                    {
                        let _: bool = GuestSdkHost::host_push_window_command(&encoded);
                    }
                }
                self.push_event(WindowEvent::RedrawRequested(id));
                Ok(())
            }
            WindowCommand::SetCursor(_, cursor) => {
                let record: &mut HeadlessWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                record.set_cursor(cursor);
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    GuestSdkHost::host_set_cursor(AppGuestHostBridge::cursor_icon_to_code(cursor));
                }
                Ok(())
            }
            WindowCommand::SetPointerLock(_, locked) => {
                let record: &mut HeadlessWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                record.set_pointer_locked(locked);
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    if let Some(encoded) = AppGuestHostBridge::encode_window_command(
                        &WindowCommand::SetPointerLock(id, locked),
                    ) {
                        let _: bool = GuestSdkHost::host_push_window_command(&encoded);
                    }
                }
                self.push_event(WindowEvent::PointerLockChanged(id, locked));
                Ok(())
            }
            WindowCommand::SetIme(_, enabled, rect) => {
                let record: &mut HeadlessWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                record.set_ime_active(enabled);
                record.set_ime_rect(rect);
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    let wire_rect: Rect = if enabled { rect } else { Rect::default() };
                    GuestSdkHost::host_set_ime_rect(wire_rect);
                }
                Ok(())
            }
            WindowCommand::SetStatusBarStyle(_, style) => {
                let record: &mut HeadlessWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                record.get_mut_config().set_status_bar(style);
                Ok(())
            }
            other => {
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    if let Some(encoded) = AppGuestHostBridge::encode_window_command(&other) {
                        let _: bool = GuestSdkHost::host_push_window_command(&encoded);
                    }
                }
                let resized_info: Option<(u32, u32, f32)> = {
                    let record: &mut HeadlessWindowRecord = self
                        .get_mut_windows()
                        .get_mut(&id)
                        .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                    let HeadlessWindowRecord { config, state, .. } = record;
                    let _: bool = host_apply_common_window_state(config, state, &other);
                    if let WindowCommand::SetSize(_, width, height) = other {
                        Some((width.max(1), height.max(1), state.get_scale_factor()))
                    } else {
                        None
                    }
                };
                if let Some((width_val, height_val, scale)) = resized_info {
                    self.push_event(WindowEvent::Resized(id, width_val, height_val, scale));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for `HeadlessPlatform`.
impl PlatformBackend for HeadlessPlatform {
    /// Returns the emulated `PlatformKind`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - Emulated platform kind.
    fn kind(&self) -> PlatformKind {
        self.get_emulated_kind()
    }

    /// Returns normalized capabilities for the emulated platform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Capability matrix.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(self.get_emulated_kind())
    }

    /// Allocates an offscreen window record with simulated DPI and safe-area insets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `&WindowConfig` - Window configuration.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Created window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let mut state: WindowState = WindowState::from_config(id, config, self.get_scale_factor());
        state.set_safe_area(self.get_safe_area());
        state.set_system_theme(self.get_theme());
        state
            .get_mut_display()
            .set_refresh_rate_hz(self.get_refresh_rate_hz().round() as u32);
        let record: HeadlessWindowRecord = HeadlessWindowRecord {
            config: config.clone(),
            state,
            cursor: CursorIcon::Default,
            last_frame: Framebuffer::allocate(1, 1),
            present_count: 0,
            ime_active: false,
            ime_rect: Rect::default(),
            pointer_locked: false,
        };
        self.get_mut_windows().insert(id, record);
        Ok(state)
    }

    /// Queries current `WindowState` for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Window state if alive.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows()
            .get(&id)
            .map(HeadlessWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::Headless`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Headless handle.
    fn raw_window_handle(&self, _id: WindowId) -> RawWindowHandle {
        RawWindowHandle::Headless
    }

    /// Drains injected synthetic events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        let queue: &mut Vec<WindowEvent> = self.get_mut_pending_events();
        if queue.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<WindowEvent> = Vec::with_capacity(queue.len());
        out.append(queue);
        out
    }

    /// Records a background wait invocation and drains any queued synthetic events immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        let next_calls: u64 = self.get_wait_calls().saturating_add(1);
        self.set_wait_calls(next_calls);
        self.poll_events()
    }

    /// Updates headless frame pump pause state for deterministic background freeze testing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `bool` - `true` when paused in background; `false` when active.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the headless frame pump is currently paused.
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

    /// Stores a copy of `framebuffer` inside the headless window record for pixel inspection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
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
        let capture: bool = self.get_capture_last_frame();
        let record: &mut HeadlessWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if capture {
            record.set_last_frame(framebuffer.clone());
        }
        record.set_present_count(record.get_present_count().wrapping_add(1));
        Ok(())
    }

    /// Accepts direct-GPU submissions on the headless test backend without requiring a physical swapchain.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `WindowId` - Target headless window identifier.
    /// - `&GpuFrameSubmission` - Coalesced direct-GPU frame submission.
    ///
    /// # Returns
    ///
    /// - `Result<GpuPresentReceipt, PlatformError>` - Presented direct-GPU receipt recording batch and primitive counts.
    fn present_gpu_frame(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        let record: &mut HeadlessWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        record.set_present_count(record.get_present_count().wrapping_add(1));
        Ok(GpuPresentReceipt::new(
            true,
            submission.get_batches().len(),
            submission.total_primitive_count(),
            0,
            0,
            false,
        ))
    }

    /// Reads the simulated clipboard string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored clipboard contents.
    fn read_clipboard(&self) -> Option<String> {
        let Self { clipboard, .. } = self;
        clipboard.clone()
    }

    /// Writes `text` into the simulated clipboard.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform.
    /// - `&str` - Clipboard text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Always succeeds.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.set_clipboard(Some(text.to_string()));
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool = write_system_clipboard(text);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: bool =
                dispatch_native_action(NATIVE_ACTION_CLIPBOARD, CLIPBOARD_ACTION_WRITE, text);
        }
        Ok(())
    }

    /// Forwards guest UTF-16 IME surrounding text and selection context over the ABI v2 window-command channel.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `WindowId` - Target window handle.
    /// - `&str` - Plain unmasked UTF-8 text buffer.
    /// - `usize` - UTF-16 selection start offset.
    /// - `usize` - UTF-16 selection length.
    fn sync_ime_context(
        &mut self,
        _id: WindowId,
        text: &str,
        sel_utf16_start: usize,
        sel_utf16_len: usize,
    ) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let encoded: Vec<u8> = AppGuestHostBridge::encode_ime_context_command(
                text,
                sel_utf16_start,
                sel_utf16_len,
            );
            let _: bool = GuestSdkHost::host_push_window_command(&encoded);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: (&str, usize, usize) = (text, sel_utf16_start, sel_utf16_len);
        }
    }

    /// Records the latest compiled accessibility snapshot on this headless test backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental diff payload.
    fn sync_accessibility(&mut self, _id: WindowId, tree: &A11yTree, _diff: &A11yTreeDiff) {
        let Self { last_a11y_tree, .. } = self;
        *last_a11y_tree = Some(tree.clone());
    }

    /// Appends a live accessibility announcement to the headless announcement log.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, _id: WindowId, announcement: &A11yAnnouncement) {
        self.get_mut_a11y_announcements().push(announcement.clone());
    }

    /// Returns the simulated OS accessibility preferences.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `A11yPreferences` - Simulated accessibility preferences.
    fn accessibility_preferences(&self) -> A11yPreferences {
        self.get_a11y_preferences().sanitized()
    }

    /// Drains injected synthetic accessibility actions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    ///
    /// # Returns
    ///
    /// - `Vec<A11yActionRequest>` - Pending accessibility actions.
    fn poll_accessibility_actions(&mut self) -> Vec<A11yActionRequest> {
        let queue: &mut Vec<A11yActionRequest> = self.get_mut_pending_a11y_actions();
        if queue.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<A11yActionRequest> = Vec::with_capacity(queue.len());
        out.append(queue);
        out
    }

    /// Returns the simulated OS theme mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Simulated theme mode.
    fn system_theme(&self) -> ThemeMode {
        self.get_theme()
    }

    /// Returns this headless backend's isolated (or injected) `PlatformStorageHandle`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        self.get_storage().clone()
    }

    /// Returns the simulated display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Simulated refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        self.get_refresh_rate_hz()
    }

    /// Configures the simulated swapchain presentation synchronization mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `PresentMode` - Requested presentation synchronization mode.
    fn set_present_mode(&mut self, mode: PresentMode) {
        self.set_active_present_mode(mode);
    }

    /// Returns the simulated swapchain presentation synchronization mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PresentMode` - Active simulated presentation synchronization mode.
    fn present_mode(&self) -> PresentMode {
        self.get_active_present_mode()
    }
}

/// `PlatformStorage` implementation backed by `HeadlessPlatform`'s isolated storage handle.
impl PlatformStorage for HeadlessPlatform {
    /// Reads a key from headless sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Headless platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key)
    }

    /// Writes a key-value pair into headless sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.get_storage().set(key, value)
    }

    /// Removes `key` from headless sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        self.get_storage().remove(key)
    }

    /// Clears all keys from headless sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable headless platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_storage().clear()
    }
}
