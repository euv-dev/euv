use super::*;

/// Canonical identifier and ABI tag helpers for `QuickAppVendor`.
impl QuickAppVendor {
    /// Returns the canonical lowercase QuickApp vendor identifier string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical vendor identifier.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::Alliance => QUICKAPP_VENDOR_ALLIANCE,
            Self::Huawei => QUICKAPP_VENDOR_HUAWEI,
        }
    }

    /// Parses a QuickApp vendor identifier or OEM alliance alias into a `QuickAppVendor`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Vendor identifier or alias (case-insensitive).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching `QuickAppVendor`, if recognized.
    #[must_use]
    pub fn from_str_id(name: &str) -> Option<Self> {
        let lower: String = name.trim().to_ascii_lowercase();
        match lower.as_str() {
            QUICKAPP_VENDOR_ALLIANCE
            | QUICKAPP_ALIAS_ALLIANCE
            | QUICKAPP_ALIAS_XIAOMI
            | QUICKAPP_ALIAS_OPPO
            | QUICKAPP_ALIAS_VIVO
            | QUICKAPP_ALIAS_HONOR => Some(Self::Alliance),
            QUICKAPP_VENDOR_HUAWEI | QUICKAPP_ALIAS_HUAWEI => Some(Self::Huawei),
            _ => None,
        }
    }

    /// Returns a compact ABI tag byte stored in `RawWindowHandle::MiniAppCanvas`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp vendor variant.
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric vendor discriminant (`101` Alliance, `102` Huawei).
    #[must_use]
    pub const fn tag(&self) -> u8 {
        match *self {
            Self::Alliance => 101,
            Self::Huawei => 102,
        }
    }

    /// Returns both supported QuickApp runtime vendors.
    ///
    /// # Returns
    ///
    /// - `[Self; 2]` - `[Alliance, Huawei]`.
    #[must_use]
    pub const fn all_vendors() -> [Self; 2] {
        [Self::Alliance, Self::Huawei]
    }
}

/// Manifest feature name helpers for `QuickAppFeatureModule`.
impl QuickAppFeatureModule {
    /// Returns the canonical `manifest.json` `"features"` name string (e.g. `"system.router"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp feature module variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Manifest feature identifier.
    #[must_use]
    pub const fn manifest_name(&self) -> &'static str {
        match *self {
            Self::Router => QUICKAPP_FEATURE_ROUTER,
            Self::Storage => QUICKAPP_FEATURE_STORAGE,
            Self::Clipboard => QUICKAPP_FEATURE_CLIPBOARD,
            Self::Device => QUICKAPP_FEATURE_DEVICE,
            Self::Network => QUICKAPP_FEATURE_NETWORK,
            Self::Vibrator => QUICKAPP_FEATURE_VIBRATOR,
            Self::Prompt => QUICKAPP_FEATURE_PROMPT,
            Self::Share => QUICKAPP_FEATURE_SHARE,
            Self::Sensor => QUICKAPP_FEATURE_SENSOR,
        }
    }

    /// Returns the complete baseline set of QuickApp manifest features required by EUV hosts.
    ///
    /// # Returns
    ///
    /// - `[Self; 9]` - All 9 core QuickApp system features.
    #[must_use]
    pub const fn core_features() -> [Self; 9] {
        [
            Self::Router,
            Self::Storage,
            Self::Clipboard,
            Self::Device,
            Self::Network,
            Self::Vibrator,
            Self::Prompt,
            Self::Share,
            Self::Sensor,
        ]
    }
}

/// Default `QuickAppDeviceMetrics` modeling a 1080x2400@3x QuickApp Alliance device.
impl Default for QuickAppDeviceMetrics {
    /// Creates default QuickApp Alliance display metrics.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `QuickAppDeviceMetrics`.
    fn default() -> Self {
        Self::for_vendor(QuickAppVendor::Alliance)
    }
}

/// Preset and logical-size helpers for `QuickAppDeviceMetrics`.
impl QuickAppDeviceMetrics {
    /// Creates canonical display metrics for `vendor`.
    ///
    /// # Arguments
    ///
    /// - `QuickAppVendor` - QuickApp runtime vendor.
    ///
    /// # Returns
    ///
    /// - `Self` - Preset device metrics.
    #[must_use]
    pub const fn for_vendor(vendor: QuickAppVendor) -> Self {
        Self {
            vendor,
            screen_width_px: QUICKAPP_DEFAULT_SCREEN_W_PX,
            screen_height_px: QUICKAPP_DEFAULT_SCREEN_H_PX,
            screen_density: QUICKAPP_DEFAULT_DENSITY,
            design_width: QUICKAPP_DESIGN_WIDTH_PX,
            status_bar_height_px: QUICKAPP_DEFAULT_STATUS_BAR_PX,
            nav_bar_height_px: QUICKAPP_DEFAULT_NAV_BAR_PX,
            theme: ThemeMode::Light,
        }
    }

    /// Computes logical viewport width in dp (`screen_width_px / screen_density`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Device metrics reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Logical viewport width in dp (`>= 1`).
    #[must_use]
    pub fn logical_width(&self) -> u32 {
        let delta_val: f32 = self.get_screen_density().max(0.75);
        ((self.get_screen_width_px().max(1) as f32) / delta_val)
            .round()
            .max(1.0) as u32
    }

    /// Computes logical viewport height in dp (`screen_height_px / screen_density`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Device metrics reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Logical viewport height in dp (`>= 1`).
    #[must_use]
    pub fn logical_height(&self) -> u32 {
        let delta_val: f32 = self.get_screen_density().max(0.75);
        ((self.get_screen_height_px().max(1) as f32) / delta_val)
            .round()
            .max(1.0) as u32
    }
}

/// Default `QuickAppPlatform` configured for QuickApp Alliance (`QuickAppVendor::Alliance`).
impl Default for QuickAppPlatform {
    /// Creates a default QuickApp Alliance host adapter.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `QuickAppPlatform`.
    fn default() -> Self {
        Self::for_vendor(QuickAppVendor::Alliance)
    }
}

/// Vendor constructors, touch/IME/lifecycle handlers, and `@system.*` command queue helpers for `QuickAppPlatform`.
impl QuickAppPlatform {
    /// Creates a `QuickAppPlatform` configured for `vendor`.
    ///
    /// # Arguments
    ///
    /// - `QuickAppVendor` - QuickApp runtime vendor (`Alliance` or `Huawei`).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured QuickApp backend.
    #[must_use]
    pub fn for_vendor(vendor: QuickAppVendor) -> Self {
        Self::from_metrics(QuickAppDeviceMetrics::for_vendor(vendor))
    }

    /// Creates a `QuickAppPlatform` from explicit `@system.device` screen metrics.
    ///
    /// # Arguments
    ///
    /// - `QuickAppDeviceMetrics` - Reported device screen metrics.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured QuickApp backend.
    #[must_use]
    pub fn from_metrics(device_metrics: QuickAppDeviceMetrics) -> Self {
        let safe_area: SafeAreaInsets = resolve_quickapp_safe_area(&device_metrics);
        Self {
            device_metrics,
            safe_area,
            next_id: 1,
            primary_window: None,
            windows: HashMap::new(),
            touch_tracker: TouchPointerTracker::default(),
            pending_events: Vec::new(),
            outbound_commands: Vec::new(),
            storage: HashMap::new(),
            route_stack: vec![QUICKAPP_DEFAULT_ROUTE.to_string()],
            clipboard: None,
            pump_paused: false,
            capture_last_frame: false,
            refresh_rate_hz: HIGH_REFRESH_DEFAULT_HZ,
        }
    }

    /// Updates the QuickApp host display refresh rate without imposing any artificial upper ceiling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `f32` - Reported host hardware display refresh rate in Hertz.
    pub fn update_refresh_rate_hz(&mut self, hz: f32) {
        if !hz.is_finite() || hz < MIN_REFRESH_RATE_HZ {
            return;
        }
        self.set_refresh_rate_hz(hz);
        let rounded_hz: u32 = hz.round() as u32;
        for rec in self.get_mut_windows().values_mut() {
            rec.get_mut_state()
                .get_mut_display()
                .set_refresh_rate_hz(rounded_hz);
        }
    }

    /// Enables or disables retaining a cloned snapshot of the last presented framebuffer.
    ///
    /// # Arguments
    ///
    /// - `Self` - QuickApp platform value.
    /// - `bool` - `true` to capture snapshots on each present; `false` for zero-clone production mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated QuickApp platform backend.
    #[must_use]
    pub fn with_capture_last_frame(mut self, enabled: bool) -> Self {
        self.set_capture_last_frame(enabled);
        self
    }

    /// Returns the last presented framebuffer snapshot for `id` when `capture_last_frame` is enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    /// - `WindowId` - Canvas window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&Framebuffer>` - Cloned framebuffer reference when capture is enabled and `id` exists.
    #[must_use]
    pub fn last_framebuffer(&self, id: WindowId) -> Option<&Framebuffer> {
        if !self.get_capture_last_frame() {
            return None;
        }
        self.get_windows()
            .get(&id)
            .map(QuickAppWindowRecord::get_last_frame)
    }

    /// Returns the primary QuickApp canvas `WindowId`, if created.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<WindowId>` - Primary window handle.
    #[must_use]
    pub fn primary_window_id(&self) -> Option<WindowId> {
        let Self { primary_window, .. } = self;
        *primary_window
    }

    /// Drains all queued outbound `@system.*` host commands for execution by the UX shell.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    ///
    /// # Returns
    ///
    /// - `Vec<QuickAppHostCommand>` - Ordered host commands.
    pub fn drain_host_commands(&mut self) -> Vec<QuickAppHostCommand> {
        take(self.get_mut_outbound_commands())
    }

    /// Translates QuickApp `<canvas>` touch coordinates (in `750px` design space) into EUV logical dp pointer events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `i32` - Normalized touch action (`ANDROID_ACTION_DOWN`..`ANDROID_ACTION_CANCEL`).
    /// - `&[(i32, f32, f32)]` - Touch tuples `(pointer_id, design_x, design_y)`.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized pointer events also enqueued for `poll_events()`.
    pub fn handle_design_touch(
        &mut self,
        action: i32,
        design_touches: &[(i32, f32, f32)],
    ) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let metrics: QuickAppDeviceMetrics = self.get_device_metrics();
        let mut logical: Vec<(i32, f32, f32)> = Vec::with_capacity(design_touches.len());
        for &(pid, dx, dy) in design_touches.iter() {
            logical.push((
                pid,
                quickapp_design_px_to_dp(dx, &metrics),
                quickapp_design_px_to_dp(dy, &metrics),
            ));
        }
        let events: Vec<WindowEvent> = self
            .get_mut_touch_tracker()
            .handle_android_motion(wid, action, 0, &logical);
        self.get_mut_pending_events().extend(events.clone());
        events
    }

    /// Dispatches UTF-8 text received from a QuickApp `<input>` bridge into EUV `TextInput` / `Ime` events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `String` - Committed UTF-8 text.
    pub fn handle_ime_commit(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        self.get_mut_pending_events()
            .push(WindowEvent::Ime(wid, ImeEvent::Commit(text.clone())));
        self.get_mut_pending_events()
            .push(WindowEvent::TextInput(wid, text));
    }

    /// Enqueues a 6-DOF `DeviceMotionSample` received from `@system.sensor`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `DeviceMotionSample` - Accelerometer/gyroscope motion sample.
    pub fn handle_device_motion(&mut self, sample: DeviceMotionSample) {
        self.get_mut_pending_events()
            .push(WindowEvent::System(SystemEvent::DeviceMotion(sample)));
    }

    /// Updates physical screen dimensions and display density and emits `WindowEvent::Resized`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `u32` - Updated physical screen width in pixels.
    /// - `u32` - Updated physical screen height in pixels.
    /// - `f32` - Updated screen density scale factor.
    pub fn handle_resize(&mut self, width_px: u32, height_px: u32, density: f32) {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let delta_val: f32 = clamp_viewport_scale(density);
        let pw: u32 = width_px.max(1);
        let ph: u32 = height_px.max(1);
        self.get_mut_device_metrics()
            .set_screen_width_px(pw)
            .set_screen_height_px(ph)
            .set_screen_density(delta_val);
        let exact_lw: f32 = ((pw as f32) / delta_val).max(1.0);
        let exact_lh: f32 = ((ph as f32) / delta_val).max(1.0);
        let lw: u32 = exact_lw.round().max(1.0) as u32;
        let lh: u32 = exact_lh.round().max(1.0) as u32;
        for rec in self.get_mut_windows().values_mut() {
            rec.get_mut_state()
                .set_logical_width(exact_lw)
                .set_logical_height(exact_lh)
                .set_physical_width(pw)
                .set_physical_height(ph)
                .set_scale_factor(delta_val);
        }
        self.get_mut_pending_events()
            .push(WindowEvent::Resized(wid, lw, lh, delta_val));
        self.get_mut_pending_events()
            .push(WindowEvent::System(SystemEvent::Resize {
                width: exact_lw,
                height: exact_lh,
                scale_factor: delta_val,
            }));
    }

    /// Translates a QuickApp `app.ux` / `page.ux` lifecycle callback into canonical EUV `SystemEvent`s.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `QuickAppLifecycleHook` - QuickApp lifecycle hook payload.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized events also enqueued for `poll_events()`.
    pub fn handle_lifecycle_hook(&mut self, hook: QuickAppLifecycleHook) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let mut emitted: Vec<WindowEvent> = Vec::new();
        match hook {
            QuickAppLifecycleHook::OnCreate { deep_link } => {
                self.set_pump_paused(false);
                if let Some(uri) = deep_link
                    && !uri.is_empty()
                {
                    emitted.push(WindowEvent::System(SystemEvent::DeepLink(uri)));
                }
            }
            QuickAppLifecycleHook::OnShow => {
                self.set_pump_paused(false);
                emitted.push(WindowEvent::System(SystemEvent::Appear));
                emitted.push(WindowEvent::System(SystemEvent::Foreground));
            }
            QuickAppLifecycleHook::OnHide => {
                self.set_pump_paused(true);
                let cancels: Vec<WindowEvent> =
                    self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid);
                emitted.extend(cancels);
                emitted.push(WindowEvent::System(SystemEvent::Disappear));
                emitted.push(WindowEvent::System(SystemEvent::Background));
            }
            QuickAppLifecycleHook::OnDestroy => {
                self.set_pump_paused(true);
                let cancels: Vec<WindowEvent> =
                    self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid);
                emitted.extend(cancels);
                emitted.push(WindowEvent::System(SystemEvent::Terminate));
            }
            QuickAppLifecycleHook::OnBackPress => {
                emitted.push(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
                ));
                emitted.push(WindowEvent::System(SystemEvent::BackPressed));
            }
            QuickAppLifecycleHook::OnConfigurationChanged { theme, locale } => {
                self.get_mut_device_metrics().set_theme(theme);
                emitted.push(WindowEvent::ThemeChanged(wid, theme));
                emitted.push(WindowEvent::System(SystemEvent::ThemeChanged(theme)));
                if !locale.trim().is_empty() {
                    emitted.push(WindowEvent::System(SystemEvent::LocaleChanged(locale)));
                }
            }
            QuickAppLifecycleHook::OnMemoryWarning(level) => {
                let pressure: MemoryPressure = if level >= 2 {
                    MemoryPressure::Critical
                } else if level > 0 {
                    MemoryPressure::Warning
                } else {
                    MemoryPressure::Normal
                };
                emitted.push(WindowEvent::System(SystemEvent::MemoryWarning(pressure)));
            }
            QuickAppLifecycleHook::OnKeyboardChanged { visible, height_px } => {
                let density: f32 = self.get_device_metrics().get_screen_density().max(0.75);
                let height_dp: f32 = if visible {
                    (height_px as f32) / density
                } else {
                    0.0
                };
                emitted.push(WindowEvent::System(
                    SystemEvent::KeyboardVisibilityChanged {
                        visible,
                        height: height_dp,
                    },
                ));
            }
            QuickAppLifecycleHook::OnNetworkChanged(status) => {
                emitted.push(WindowEvent::System(SystemEvent::NetworkStatusChanged(
                    status,
                )));
            }
        }
        self.get_mut_pending_events().extend(emitted.clone());
        emitted
    }
}

/// `WindowController` implementation for `QuickAppPlatform`.
impl WindowController for QuickAppPlatform {
    /// Applies a `WindowCommand` against the QuickApp `<canvas>` window record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut QuickAppWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_title(title.clone());
                self.get_mut_outbound_commands()
                    .push(QuickAppHostCommand::SetTitleBar(title));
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
                Ok(())
            }
            WindowCommand::SetIme(id, enabled, rect) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                self.get_mut_outbound_commands()
                    .push(QuickAppHostCommand::ShowKeyboard { enabled, rect });
                Ok(())
            }
            WindowCommand::SetSize(id, _, _)
            | WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetFullscreen(id, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetCursor(id, _)
            | WindowCommand::SetStatusBarStyle(id, _)
            | WindowCommand::SetRenderMode(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for `QuickAppPlatform`.
impl PlatformBackend for QuickAppPlatform {
    /// Returns `PlatformKind::QuickApp`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::QuickApp`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::QuickApp
    }

    /// Returns QuickApp capability flags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - QuickApp capability matrix.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(PlatformKind::QuickApp)
    }

    /// Creates a QuickApp `<canvas>` window sized to the normalized logical screen dimensions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Created QuickApp window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let metrics: QuickAppDeviceMetrics = self.get_device_metrics();
        let mut qa_cfg: WindowConfig = config.clone();
        qa_cfg.set_size(metrics.logical_width(), metrics.logical_height());
        let mut state: WindowState =
            WindowState::from_config(id, &qa_cfg, metrics.get_screen_density());
        state.set_safe_area(self.get_safe_area());
        state.set_system_theme(metrics.get_theme());
        state
            .get_mut_display()
            .set_refresh_rate_hz(self.get_refresh_rate_hz().round() as u32);
        let record: QuickAppWindowRecord = QuickAppWindowRecord {
            config: qa_cfg,
            state,
            canvas_id: id.get_value() as u32,
            last_frame: Framebuffer::allocate(1, 1),
            present_count: 0,
        };
        self.get_mut_windows().insert(id, record);
        if self.primary_window_id().is_none() {
            self.set_primary_window(Some(id));
        }
        Ok(state)
    }

    /// Queries live `WindowState` for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Window state if alive.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows()
            .get(&id)
            .map(QuickAppWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::MiniAppCanvas` tagged with the active `QuickAppVendor`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - QuickApp canvas handle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::MiniAppCanvas {
                canvas_id: rec.get_canvas_id(),
                vendor_tag: self.get_device_metrics().get_vendor().tag(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Drains queued QuickApp touch, IME, back-press, and lifecycle events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        drain_events_preserving_capacity(self.get_mut_pending_events())
    }

    /// Pauses or resumes the QuickApp canvas frame pump flag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `bool` - `true` to pause for background freeze.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the QuickApp frame pump is paused.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Pause state.
    fn is_frame_pump_paused(&self) -> bool {
        self.get_pump_paused()
    }

    /// Stores `framebuffer` and queues `QuickAppHostCommand::PresentCanvas`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `WindowId` - Window identifier.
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
        let rec: &mut QuickAppWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if capture {
            rec.set_last_frame(framebuffer.clone());
        }
        rec.set_present_count(rec.get_present_count().wrapping_add(1));
        self.get_mut_outbound_commands()
            .push(QuickAppHostCommand::PresentCanvas {
                width: framebuffer.get_width(),
                height: framebuffer.get_height(),
            });
        Ok(())
    }

    /// Reads mirrored `@system.clipboard` text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Cached clipboard string.
    fn read_clipboard(&self) -> Option<String> {
        let Self { clipboard, .. } = self;
        clipboard.clone()
    }

    /// Writes `text` to clipboard cache and queues `QuickAppHostCommand::ClipboardSet`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `&str` - Clipboard text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Write status.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.set_clipboard(Some(text.to_string()));
        self.get_mut_outbound_commands()
            .push(QuickAppHostCommand::ClipboardSet(text.to_string()));
        Ok(())
    }

    /// Returns active QuickApp appearance mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active appearance mode.
    fn system_theme(&self) -> ThemeMode {
        self.get_device_metrics().get_theme()
    }

    /// Returns a persistent QuickApp preference storage handle backed by mirrored `@system.storage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        PlatformStorageHandle::from_shared_map(Arc::new(RwLock::new(self.get_storage().clone())))
    }

    /// Reads a key from mirrored QuickApp `@system.storage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn read_persisted_value(&self, key: &str) -> Option<String> {
        self.storage_get(key)
    }

    /// Persists a key-value pair and emits `QuickAppHostCommand::StorageSet`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn write_persisted_value(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.storage_set(key, value)
    }

    /// Removes a key and emits `QuickAppHostCommand::StorageDelete`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn remove_persisted_value(&mut self, key: &str) -> Result<(), PlatformError> {
        self.storage_remove(key)
    }

    /// Clears mirrored storage and emits `QuickAppHostCommand::StorageClear`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn clear_persisted_values(&mut self) -> Result<(), PlatformError> {
        self.storage_clear()
    }

    /// Returns the uncapped QuickApp host display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active host display refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        self.get_refresh_rate_hz()
    }
}

/// `PlatformStorage` implementation backed by `@system.storage` commands.
impl PlatformStorage for QuickAppPlatform {
    /// Reads `key` from mirrored `@system.storage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value, if present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key).cloned()
    }

    /// Persists `(key, value)` and emits `QuickAppHostCommand::StorageSet`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `&str` - Storage key.
    /// - `&str` - Value to store.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Storage status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        let _: Option<String> = self
            .get_mut_storage()
            .insert(key.to_string(), value.to_string());
        self.get_mut_outbound_commands()
            .push(QuickAppHostCommand::StorageSet {
                key: key.to_string(),
                value: value.to_string(),
            });
        Ok(())
    }

    /// Removes `key` and emits `QuickAppHostCommand::StorageDelete`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        let _: Option<String> = self.get_mut_storage().remove(key);
        self.get_mut_outbound_commands()
            .push(QuickAppHostCommand::StorageDelete(key.to_string()));
        Ok(())
    }

    /// Clears storage and emits `QuickAppHostCommand::StorageClear`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_mut_storage().clear();
        self.get_mut_outbound_commands()
            .push(QuickAppHostCommand::StorageClear);
        Ok(())
    }
}

/// `PlatformNavigation` implementation backed by `@system.router` commands.
impl PlatformNavigation for QuickAppPlatform {
    /// Pushes `route` and emits `QuickAppHostCommand::RouterPush`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `&str` - Target page route URI.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_to(&mut self, route: &str) -> Result<(), PlatformError> {
        if host_navigate_to(self.get_mut_route_stack(), route) {
            self.get_mut_outbound_commands()
                .push(QuickAppHostCommand::RouterPush(route.to_string()));
        }
        Ok(())
    }

    /// Pops `delta` entries and emits `QuickAppHostCommand::RouterBack`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    /// - `u32` - Pages to navigate back.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_back(&mut self, delta: u32) -> Result<(), PlatformError> {
        let steps: u32 = host_navigate_back(self.get_mut_route_stack(), delta);
        self.get_mut_outbound_commands()
            .push(QuickAppHostCommand::RouterBack(steps));
        Ok(())
    }

    /// Returns the currently active QuickApp page route URI.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active page route.
    fn current_route(&self) -> &str {
        host_current_route(self.get_route_stack().as_slice(), QUICKAPP_DEFAULT_ROUTE)
    }
}

/// `PlatformLifecycleBridge` implementation for `QuickAppPlatform`.
impl PlatformLifecycleBridge for QuickAppPlatform {
    /// Maps QuickApp `onHide` into unified freeze semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized freeze events.
    fn freeze_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(QuickAppLifecycleHook::OnHide)
    }

    /// Maps QuickApp `onShow` into unified resume semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized resume events.
    fn resume_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(QuickAppLifecycleHook::OnShow)
    }

    /// Maps QuickApp `onDestroy` into unified destroy semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable QuickApp platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized destroy events.
    fn destroy_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(QuickAppLifecycleHook::OnDestroy)
    }
}

/// `PlatformHostAdapter` implementation for `QuickAppPlatform`.
impl PlatformHostAdapter for QuickAppPlatform {
    /// Returns `DeviceFormFactor::MiniProgram`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - `DeviceFormFactor::MiniProgram`.
    fn device_form_factor(&self) -> DeviceFormFactor {
        DeviceFormFactor::MiniProgram
    }

    /// Returns `"quickapp-alliance"` or `"quickapp-huawei"`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - QuickApp platform reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical QuickApp vendor identifier.
    fn host_vendor_name(&self) -> &'static str {
        self.get_device_metrics().get_vendor().as_str()
    }
}

/// Unified host-channel capability and visual-equivalence queries for `QuickAppPlatform`.
impl QuickAppPlatform {
    /// Returns the truthful `HostChannelCapabilities` declared by this QuickApp runtime.
    ///
    /// QuickApp hosts expose a single `<canvas>` 2D channel by default (`supported_channels.len() == 1`, zero probing),
    /// and simulated/off-device profiles ALWAYS set `simulated_profile = true` and `direct_gpu_verified_on_device = false`.
    ///
    /// # Returns
    ///
    /// - `HostChannelCapabilities` - Declared QuickApp channels, visual gate, and honesty flags.
    #[must_use]
    pub fn host_channel_capabilities(&self) -> HostChannelCapabilities {
        let simulated: bool = !cfg!(target_arch = "wasm32");
        HostChannelCapabilities::from_host_declaration(
            self.host_vendor_name(),
            vec![HostRenderChannel::Canvas2d],
            HostRenderChannel::Canvas2d,
            HostVisualEquivalenceGate::default(),
            simulated,
            false,
        )
    }

    /// Resolves the QuickApp rendering channel under unified visual-equivalence and single-channel non-probing rules.
    ///
    /// # Arguments
    ///
    /// - `Option<HostRenderChannel>` - Optional requested channel.
    ///
    /// # Returns
    ///
    /// - `HostChannelSelection` - Resolved channel decision.
    #[must_use]
    pub fn select_render_channel(
        &self,
        requested: Option<HostRenderChannel>,
    ) -> HostChannelSelection {
        self.host_channel_capabilities().select_channel(requested)
    }
}
