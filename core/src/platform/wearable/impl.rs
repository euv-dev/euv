use super::*;

/// Canonical identifier and discriminant helpers for `WearableVendor`.
impl WearableVendor {
    /// Returns the canonical lowercase vendor string identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Vendor identifier string.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::WearOs => WEARABLE_VENDOR_WEAR_OS,
            Self::WatchOs => WEARABLE_VENDOR_WATCH_OS,
            Self::HarmonyWatch => WEARABLE_VENDOR_HARMONY_WATCH,
            Self::HyperOsVela => WEARABLE_VENDOR_HYPEROS_VELA,
            Self::OppoColorOsWatch => WEARABLE_VENDOR_OPPO_WATCH,
            Self::VivoBlueOsWatch => WEARABLE_VENDOR_VIVO_WATCH,
            Self::GarminConnectIq => WEARABLE_VENDOR_GARMIN,
            Self::AmazfitZeppOs => WEARABLE_VENDOR_ZEPP_OS,
            Self::GenericWearable => WEARABLE_VENDOR_GENERIC,
        }
    }

    /// Parses a canonical wearable vendor identifier or ecosystem alias into a `WearableVendor`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Wearable vendor identifier or alias (case-insensitive).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching `WearableVendor`, if recognized.
    #[must_use]
    pub fn from_str_id(name: &str) -> Option<Self> {
        let lower: String = name.trim().to_ascii_lowercase();
        match lower.as_str() {
            WEARABLE_VENDOR_WEAR_OS
            | WEARABLE_ALIAS_SAMSUNG_WATCH
            | WEARABLE_ALIAS_GALAXY_WATCH
            | WEARABLE_ALIAS_PIXEL_WATCH => Some(Self::WearOs),
            WEARABLE_VENDOR_WATCH_OS | WEARABLE_ALIAS_APPLE_WATCH => Some(Self::WatchOs),
            WEARABLE_VENDOR_HARMONY_WATCH
            | WEARABLE_ALIAS_HARMONY_WEARABLE
            | WEARABLE_ALIAS_HUAWEI_WATCH => Some(Self::HarmonyWatch),
            WEARABLE_VENDOR_HYPEROS_VELA | WEARABLE_ALIAS_VELA | WEARABLE_ALIAS_MI_WATCH => {
                Some(Self::HyperOsVela)
            }
            WEARABLE_VENDOR_OPPO_WATCH | WEARABLE_ALIAS_OPPO | WEARABLE_ALIAS_COLOROS_WATCH => {
                Some(Self::OppoColorOsWatch)
            }
            WEARABLE_VENDOR_VIVO_WATCH
            | WEARABLE_ALIAS_VIVO
            | WEARABLE_ALIAS_BLUEOS
            | WEARABLE_ALIAS_BLUEOS_WATCH
            | WEARABLE_ALIAS_VIVO_BLUEOS => Some(Self::VivoBlueOsWatch),
            WEARABLE_VENDOR_GARMIN => Some(Self::GarminConnectIq),
            WEARABLE_VENDOR_ZEPP_OS | WEARABLE_ALIAS_AMAZFIT => Some(Self::AmazfitZeppOs),
            WEARABLE_VENDOR_GENERIC | WEARABLE_ALIAS_GENERIC => Some(Self::GenericWearable),
            _ => None,
        }
    }

    /// Returns the target runtime and host ecosystem description for this smartwatch vendor.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Runtime ecosystem descriptor string.
    #[must_use]
    pub const fn runtime_ecosystem(&self) -> &'static str {
        match *self {
            Self::WearOs => WEARABLE_RUNTIME_WEAR_OS,
            Self::WatchOs => WEARABLE_RUNTIME_WATCH_OS,
            Self::HarmonyWatch => WEARABLE_RUNTIME_HARMONY_WATCH,
            Self::HyperOsVela => WEARABLE_RUNTIME_HYPEROS_VELA,
            Self::OppoColorOsWatch => WEARABLE_RUNTIME_OPPO_WATCH,
            Self::VivoBlueOsWatch => WEARABLE_RUNTIME_VIVO_WATCH,
            Self::GarminConnectIq => WEARABLE_RUNTIME_GARMIN,
            Self::AmazfitZeppOs => WEARABLE_RUNTIME_ZEPP_OS,
            Self::GenericWearable => WEARABLE_RUNTIME_GENERIC,
        }
    }

    /// Returns a compact ABI tag byte identifying this vendor inside `RawWindowHandle::WearableSurface`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable vendor variant.
    ///
    /// # Returns
    ///
    /// - `u8` - Stable numeric vendor tag.
    #[must_use]
    pub const fn tag(&self) -> u8 {
        match *self {
            Self::WearOs => 1,
            Self::WatchOs => 2,
            Self::HarmonyWatch => 3,
            Self::HyperOsVela => 4,
            Self::OppoColorOsWatch => 5,
            Self::VivoBlueOsWatch => 6,
            Self::GarminConnectIq => 7,
            Self::AmazfitZeppOs => 8,
            Self::GenericWearable => 9,
        }
    }

    /// Returns all supported smartwatch vendor adapters.
    ///
    /// # Returns
    ///
    /// - `[Self; 9]` - Complete array of wearable vendor variants.
    #[must_use]
    pub const fn all_vendors() -> [Self; 9] {
        [
            Self::WearOs,
            Self::WatchOs,
            Self::HarmonyWatch,
            Self::HyperOsVela,
            Self::OppoColorOsWatch,
            Self::VivoBlueOsWatch,
            Self::GarminConnectIq,
            Self::AmazfitZeppOs,
            Self::GenericWearable,
        ]
    }
}

/// Hardware preset factory and geometry helpers for `WearableProfile`.
impl WearableProfile {
    /// Returns a realistic canonical display and hardware profile preset for `vendor`.
    ///
    /// # Arguments
    ///
    /// - `WearableVendor` - Target smartwatch vendor ecosystem.
    ///
    /// # Returns
    ///
    /// - `Self` - Preconfigured wearable hardware profile.
    #[must_use]
    pub const fn for_vendor(vendor: WearableVendor) -> Self {
        match vendor {
            WearableVendor::WearOs => Self {
                vendor,
                shape: WearableShape::Round,
                logical_width: 227,
                logical_height: 227,
                scale_factor: 2.0,
                chin_height_dp: 0.0,
                refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
                has_rotary_crown: true,
                supports_aod: true,
            },
            WearableVendor::WatchOs => Self {
                vendor,
                shape: WearableShape::Squircle,
                logical_width: 205,
                logical_height: 251,
                scale_factor: 2.0,
                chin_height_dp: 0.0,
                refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
                has_rotary_crown: true,
                supports_aod: true,
            },
            WearableVendor::HarmonyWatch => Self {
                vendor,
                shape: WearableShape::Round,
                logical_width: 233,
                logical_height: 233,
                scale_factor: 2.0,
                chin_height_dp: 0.0,
                refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
                has_rotary_crown: true,
                supports_aod: true,
            },
            WearableVendor::HyperOsVela => Self {
                vendor,
                shape: WearableShape::Round,
                logical_width: 233,
                logical_height: 233,
                scale_factor: 2.0,
                chin_height_dp: 0.0,
                refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
                has_rotary_crown: true,
                supports_aod: true,
            },
            WearableVendor::OppoColorOsWatch => Self {
                vendor,
                shape: WearableShape::Squircle,
                logical_width: 201,
                logical_height: 238,
                scale_factor: 2.0,
                chin_height_dp: 0.0,
                refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
                has_rotary_crown: true,
                supports_aod: true,
            },
            WearableVendor::VivoBlueOsWatch => Self::vivo_watch_round(),
            WearableVendor::GarminConnectIq => Self {
                vendor,
                shape: WearableShape::Round,
                logical_width: 208,
                logical_height: 208,
                scale_factor: 2.0,
                chin_height_dp: 0.0,
                refresh_rate_hz: 30.0,
                has_rotary_crown: false,
                supports_aod: true,
            },
            WearableVendor::AmazfitZeppOs => Self {
                vendor,
                shape: WearableShape::Round,
                logical_width: 240,
                logical_height: 240,
                scale_factor: 2.0,
                chin_height_dp: 0.0,
                refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
                has_rotary_crown: true,
                supports_aod: true,
            },
            WearableVendor::GenericWearable => Self {
                vendor,
                shape: WearableShape::Rectangular,
                logical_width: 184,
                logical_height: 224,
                scale_factor: 2.0,
                chin_height_dp: 0.0,
                refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
                has_rotary_crown: false,
                supports_aod: true,
            },
        }
    }

    /// Returns the hardware display profile for circular vivo BlueOS Watch models (vivo Watch 3 / 5, 466x466px @ 2.0x).
    ///
    /// # Returns
    ///
    /// - `Self` - Preconfigured circular vivo BlueOS Watch profile.
    #[must_use]
    pub const fn vivo_watch_round() -> Self {
        Self {
            vendor: WearableVendor::VivoBlueOsWatch,
            shape: WearableShape::Round,
            logical_width: 233,
            logical_height: 233,
            scale_factor: 2.0,
            chin_height_dp: 0.0,
            refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
            has_rotary_crown: true,
            supports_aod: true,
        }
    }

    /// Returns the hardware display profile for squircle vivo BlueOS Watch GT models (390x450px @ 2.0x).
    ///
    /// # Returns
    ///
    /// - `Self` - Preconfigured squircle vivo BlueOS Watch GT profile.
    #[must_use]
    pub const fn vivo_watch_gt() -> Self {
        Self {
            vendor: WearableVendor::VivoBlueOsWatch,
            shape: WearableShape::Squircle,
            logical_width: 195,
            logical_height: 225,
            scale_factor: 2.0,
            chin_height_dp: 0.0,
            refresh_rate_hz: WEARABLE_INTERACTIVE_REFRESH_HZ,
            has_rotary_crown: true,
            supports_aod: true,
        }
    }

    /// Computes inscribed safe-area insets for this wearable display profile.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable profile reference.
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Shape-aware safe-area insets in logical dp.
    #[must_use]
    pub fn safe_area_insets(&self) -> SafeAreaInsets {
        compute_wearable_safe_area(
            self.get_shape(),
            self.get_logical_width() as f32,
            self.get_logical_height() as f32,
            self.get_chin_height_dp(),
        )
    }

    /// Computes compact viewport UI scale for this wearable display profile.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable profile reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Compact viewport scaling multiplier.
    #[must_use]
    pub fn compact_scale(&self) -> f32 {
        compute_wearable_compact_scale(
            self.get_logical_width() as f32,
            self.get_logical_height() as f32,
        )
    }
}

/// Default `WearablePlatform` configured for `WearableVendor::WearOs`.
impl Default for WearablePlatform {
    /// Creates a default Wear OS circular smartwatch platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Default wearable platform backend.
    fn default() -> Self {
        Self::for_vendor(WearableVendor::WearOs)
    }
}

/// Vendor constructors, rotary crown translation, AOD lifecycle, and wrist/palm gesture handling for `WearablePlatform`.
impl WearablePlatform {
    /// Updates the wearable interactive display refresh rate without imposing any artificial upper ceiling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform backend.
    /// - `f32` - Reported hardware interactive display refresh rate in Hertz.
    pub fn update_refresh_rate_hz(&mut self, hz: f32) {
        if !hz.is_finite() || hz < MIN_REFRESH_RATE_HZ {
            return;
        }
        self.get_mut_profile().set_refresh_rate_hz(hz);
        let rounded_hz: u32 = hz.round() as u32;
        for rec in self.get_mut_windows().values_mut() {
            rec.get_mut_state()
                .get_mut_display()
                .set_refresh_rate_hz(rounded_hz);
        }
    }

    /// Creates a `WearablePlatform` using the canonical display and hardware profile for `vendor`.
    ///
    /// # Arguments
    ///
    /// - `WearableVendor` - Target smartwatch vendor ecosystem.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured wearable platform backend.
    #[must_use]
    pub fn for_vendor(vendor: WearableVendor) -> Self {
        Self::from_profile(WearableProfile::for_vendor(vendor))
    }

    /// Creates a `WearablePlatform` preconfigured for vivo BlueOS Watch (466x466 round dial).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured vivo BlueOS Watch platform backend.
    #[must_use]
    pub fn vivo_blueos() -> Self {
        Self::from_profile(WearableProfile::vivo_watch_round())
    }

    /// Creates a `WearablePlatform` from a custom `WearableProfile`.
    ///
    /// # Arguments
    ///
    /// - `WearableProfile` - Custom smartwatch display and input profile.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured wearable platform backend.
    #[must_use]
    pub fn from_profile(profile: WearableProfile) -> Self {
        let safe_area: SafeAreaInsets = profile.safe_area_insets();
        let compact_scale: f32 = profile.compact_scale();
        Self {
            profile,
            ambient_mode: WearableAmbientMode::Interactive,
            compact_scale,
            safe_area,
            crown_accumulator: 0.0,
            crown_scroll_step: WEARABLE_CROWN_PIXELS_PER_DETENT,
            next_id: 1,
            primary_window: None,
            windows: HashMap::new(),
            touch_tracker: TouchPointerTracker::default(),
            pending_events: Vec::new(),
            storage: HashMap::new(),
            route_stack: vec![WEARABLE_DEFAULT_ROUTE.to_string()],
            theme: ThemeMode::Dark,
            pump_paused: false,
            haptic_detent_count: 0,
            capture_last_frame: false,
        }
    }

    /// Enables or disables retaining a cloned snapshot of the last presented framebuffer.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to capture snapshots on each present; `false` for zero-clone production mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated wearable platform backend.
    #[must_use]
    pub fn with_capture_last_frame(mut self, enabled: bool) -> Self {
        self.set_capture_last_frame(enabled);
        self
    }

    /// Returns the last presented framebuffer snapshot for `id` when `capture_last_frame` is enabled.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Watch window identifier.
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
            .map(WearableWindowRecord::get_last_frame)
    }

    /// Returns the primary watch window identifier, if created.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<WindowId>` - Primary watch window handle.
    #[must_use]
    pub fn primary_window_id(&self) -> Option<WindowId> {
        let Self { primary_window, .. } = self;
        *primary_window
    }

    /// Translates a rotary crown or rotating bezel rotation event into standard EUV scroll or focus `WindowEvent`s.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `WearableCrownInput` - Raw vendor crown/bezel detent delta and mode.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized standard EUV events also enqueued for `poll_events()`.
    pub fn handle_crown_input(&mut self, input: WearableCrownInput) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        if !input.get_detents().is_finite() || input.get_detents().abs() < 1e-5 {
            return Vec::new();
        }
        let mut emitted: Vec<WindowEvent> = Vec::new();
        match input.get_mode() {
            WearableCrownMode::Scroll => {
                let dy: f32 = input.get_detents() * self.get_crown_scroll_step();
                emitted.push(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
            }
            WearableCrownMode::FocusStep => {
                let prev: f32 = self.get_crown_accumulator();
                let base: f32 = if prev * input.get_detents() < 0.0 {
                    0.0
                } else {
                    prev
                };
                let total: f32 = base + input.get_detents();
                let whole: i32 = total.trunc() as i32;
                self.set_crown_accumulator(total - (whole as f32));
                let forward: bool = whole > 0;
                let steps: usize = whole.unsigned_abs().min(16) as usize;
                let mods: Modifiers = Modifiers::new(!forward, false, false, false);
                for _ in 0..steps {
                    emitted.push(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Tab, mods, false),
                    ));
                    emitted.push(WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(KeyCode::Tab, mods, false),
                    ));
                }
            }
            WearableCrownMode::DirectionalStep => {
                let prev: f32 = self.get_crown_accumulator();
                let base: f32 = if prev * input.get_detents() < 0.0 {
                    0.0
                } else {
                    prev
                };
                let total: f32 = base + input.get_detents();
                let whole: i32 = total.trunc() as i32;
                self.set_crown_accumulator(total - (whole as f32));
                let code: KeyCode = if whole > 0 {
                    KeyCode::ArrowDown
                } else {
                    KeyCode::ArrowUp
                };
                let steps: usize = whole.unsigned_abs().min(16) as usize;
                for _ in 0..steps {
                    emitted.push(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(code, Modifiers::default(), false),
                    ));
                    emitted.push(WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(code, Modifiers::default(), false),
                    ));
                }
            }
        }
        if input.get_haptic_detent() && !emitted.is_empty() {
            let next_h: u64 = self.get_haptic_detent_count().saturating_add(1);
            self.set_haptic_detent_count(next_h);
        }
        self.get_mut_pending_events().extend(emitted.clone());
        emitted
    }

    /// Transitions the watch into low-power Always-On Display (AOD) ambient mode, freezing interactive pumping.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized ambient transition events.
    pub fn enter_ambient(&mut self) -> Vec<WindowEvent> {
        if !self.get_profile().get_supports_aod() {
            return self.enter_screen_off();
        }
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        self.set_ambient_mode(WearableAmbientMode::AlwaysOnAmbient);
        self.set_pump_paused(true);
        let mut events: Vec<WindowEvent> =
            self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid);
        events.push(WindowEvent::System(SystemEvent::LowPowerModeChanged(true)));
        events.push(WindowEvent::System(SystemEvent::Inactive));
        self.get_mut_pending_events().extend(events.clone());
        events
    }

    /// Delivers a single low-power 1Hz AOD ambient redraw pulse while remaining in `AlwaysOnAmbient` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Option<WindowEvent>` - `RedrawRequested` event when currently in `AlwaysOnAmbient` mode.
    pub fn pulse_ambient_tick(&mut self) -> Option<WindowEvent> {
        if self.get_ambient_mode() != WearableAmbientMode::AlwaysOnAmbient {
            return None;
        }
        let wid: WindowId = self.primary_window_id()?;
        if let Some(rec) = self.get_mut_windows().get_mut(&wid) {
            rec.set_ambient_tick_count(rec.get_ambient_tick_count().saturating_add(1));
        }
        let window_event: WindowEvent = WindowEvent::RedrawRequested(wid);
        self.get_mut_pending_events().push(window_event.clone());
        Some(window_event)
    }

    /// Transitions the watch into full `ScreenOff` background freeze (0% CPU/GPU).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized background freeze events.
    pub fn enter_screen_off(&mut self) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        self.set_ambient_mode(WearableAmbientMode::ScreenOff);
        self.set_pump_paused(true);
        let mut events: Vec<WindowEvent> =
            self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid);
        events.push(WindowEvent::System(SystemEvent::Disappear));
        events.push(WindowEvent::System(SystemEvent::Background));
        self.get_mut_pending_events().extend(events.clone());
        events
    }

    /// Wakes the watch from `AlwaysOnAmbient` or `ScreenOff` back into full interactive mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized interactive resume events.
    pub fn exit_ambient(&mut self) -> Vec<WindowEvent> {
        self.set_ambient_mode(WearableAmbientMode::Interactive);
        self.set_pump_paused(false);
        let events: Vec<WindowEvent> = vec![
            WindowEvent::System(SystemEvent::LowPowerModeChanged(false)),
            WindowEvent::System(SystemEvent::Appear),
            WindowEvent::System(SystemEvent::Foreground),
        ];
        self.get_mut_pending_events().extend(events.clone());
        events
    }

    /// Translates physical wrist, palm-cover, double-pinch, and side-button hardware gestures into standard EUV events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `WearableHardwareGesture` - Hardware gesture detected by the watch OS.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized standard EUV window/system events.
    pub fn handle_hardware_gesture(
        &mut self,
        gesture: WearableHardwareGesture,
    ) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        match gesture {
            WearableHardwareGesture::WristRaise => self.exit_ambient(),
            WearableHardwareGesture::WristLower => {
                if self.get_profile().get_supports_aod() {
                    self.enter_ambient()
                } else {
                    self.enter_screen_off()
                }
            }
            WearableHardwareGesture::PalmCover => self.enter_screen_off(),
            WearableHardwareGesture::DoublePinch => {
                let events: Vec<WindowEvent> = vec![
                    WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
                    ),
                    WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
                    ),
                ];
                self.get_mut_pending_events().extend(events.clone());
                events
            }
            WearableHardwareGesture::SideButtonPress => {
                let events: Vec<WindowEvent> = vec![
                    WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
                    ),
                    WindowEvent::System(SystemEvent::BackPressed),
                ];
                self.get_mut_pending_events().extend(events.clone());
                events
            }
            WearableHardwareGesture::SideButtonLongPress => {
                let events: Vec<WindowEvent> = vec![WindowEvent::System(SystemEvent::Inactive)];
                self.get_mut_pending_events().extend(events.clone());
                events
            }
        }
    }
}

/// `WindowController` implementation for `WearablePlatform`.
impl WindowController for WearablePlatform {
    /// Applies a `WindowCommand` against the smartwatch window record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `WindowCommand` - Command to execute.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut WearableWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let shape: WearableShape = self.get_profile().get_shape();
                let chin: f32 = self.get_profile().get_chin_height_dp();
                let safe: SafeAreaInsets = compute_wearable_safe_area(
                    shape,
                    width.max(1) as f32,
                    height.max(1) as f32,
                    chin,
                );
                let compact: f32 =
                    compute_wearable_compact_scale(width.max(1) as f32, height.max(1) as f32);
                self.set_safe_area(safe);
                self.set_compact_scale(compact);
                let scale: f32 = {
                    let rec: &mut WearableWindowRecord = self
                        .get_mut_windows()
                        .get_mut(&id)
                        .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                    let source_val: f32 = clamp_viewport_scale(rec.get_state().get_scale_factor());
                    let phys_w: u32 =
                        compute_lossless_physical_dim(f64::from(width.max(1)), source_val);
                    let phys_h: u32 =
                        compute_lossless_physical_dim(f64::from(height.max(1)), source_val);
                    rec.get_mut_config().set_size(width.max(1), height.max(1));
                    rec.get_mut_state()
                        .set_logical_width(width.max(1) as f32)
                        .set_logical_height(height.max(1) as f32)
                        .set_physical_width(phys_w)
                        .set_physical_height(phys_h)
                        .set_scale_factor(source_val)
                        .set_safe_area(safe);
                    source_val
                };
                self.get_mut_pending_events().push(WindowEvent::Resized(
                    id,
                    width.max(1),
                    height.max(1),
                    scale,
                ));
                self.get_mut_pending_events()
                    .push(WindowEvent::SafeAreaChanged(id, safe));
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let rec: &mut WearableWindowRecord = self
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
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetFullscreen(id, _)
            | WindowCommand::ToggleMaximize(id)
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

/// `PlatformBackend` implementation for `WearablePlatform`.
impl PlatformBackend for WearablePlatform {
    /// Returns `PlatformKind::Wearable`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::Wearable`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::Wearable
    }

    /// Returns smartwatch capabilities refined by the active hardware profile.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Wearable capability flags.
    fn capabilities(&self) -> PlatformCapabilities {
        let mut caps: PlatformCapabilities =
            PlatformCapabilities::for_platform(PlatformKind::Wearable);
        caps.rotary_input = self.get_profile().get_has_rotary_crown();
        caps.always_on_display = self.get_profile().get_supports_aod();
        caps
    }

    /// Creates a watch surface window with automatic round/squircle inscribed safe-area insets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `&WindowConfig` - Declarative window configuration.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initialized watch window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let profile: WearableProfile = self.get_profile();
        let mut watch_cfg: WindowConfig = config.clone();
        watch_cfg.set_size(profile.get_logical_width(), profile.get_logical_height());
        let mut state: WindowState =
            WindowState::from_config(id, &watch_cfg, profile.get_scale_factor());
        state.set_safe_area(self.get_safe_area());
        state.set_system_theme(self.get_theme());
        state
            .get_mut_display()
            .set_refresh_rate_hz(profile.get_refresh_rate_hz().round() as u32);
        let record: WearableWindowRecord = WearableWindowRecord {
            config: watch_cfg,
            state,
            native_surface: 0,
            last_frame: Framebuffer::allocate(1, 1),
            present_count: 0,
            ambient_tick_count: 0,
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
    /// - `&Self` - Wearable platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Window state if alive.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows()
            .get(&id)
            .map(WearableWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::WearableSurface` tagged with the active `WearableVendor`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Wearable surface handle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::WearableSurface {
                native_handle: rec.get_native_surface(),
                vendor_tag: self.get_profile().get_vendor().tag(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Drains queued wearable input, rotary crown, gesture, and AOD lifecycle events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        drain_events_preserving_capacity(self.get_mut_pending_events())
    }

    /// Updates frame pump pause state for AOD / screen-off freeze.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `bool` - `true` to pause frame pumping.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the watch frame pump is paused.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Pause state.
    fn is_frame_pump_paused(&self) -> bool {
        self.get_pump_paused()
    }

    /// Presents `framebuffer` to the active watch window record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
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
        let rec: &mut WearableWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if capture {
            rec.set_last_frame(framebuffer.clone());
        }
        rec.set_present_count(rec.get_present_count().wrapping_add(1));
        Ok(())
    }

    /// Returns `None` because smartwatches do not expose a system clipboard.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Always `None`.
    fn read_clipboard(&self) -> Option<String> {
        None
    }

    /// Rejects clipboard writes cleanly as `Unsupported` on smartwatches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `&str` - Ignored clipboard text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - `Err(PlatformError::Unsupported(_))`.
    fn write_clipboard(&mut self, _text: &str) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported(format!(
            "Clipboard is unsupported on {}",
            self.get_profile().get_vendor().as_str()
        )))
    }

    /// Returns the active wearable OLED theme mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active watch theme mode.
    fn system_theme(&self) -> ThemeMode {
        self.get_theme()
    }

    /// Returns a persistent wearable preference storage handle backed by sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        PlatformStorageHandle::from_shared_map(Arc::new(RwLock::new(self.get_storage().clone())))
    }

    /// Reads a key from wearable local sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn read_persisted_value(&self, key: &str) -> Option<String> {
        self.storage_get(key)
    }

    /// Stores a key-value pair in wearable local sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn write_persisted_value(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.storage_set(key, value)
    }

    /// Removes a key from wearable local sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn remove_persisted_value(&mut self, key: &str) -> Result<(), PlatformError> {
        self.storage_remove(key)
    }

    /// Clears all keys from wearable local sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn clear_persisted_values(&mut self) -> Result<(), PlatformError> {
        self.storage_clear()
    }

    /// Returns `1.0` Hz during AOD ambient mode or the watch profile's interactive refresh rate otherwise.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active watch refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        if self.get_ambient_mode() == WearableAmbientMode::AlwaysOnAmbient {
            WEARABLE_AOD_REFRESH_HZ
        } else {
            self.get_profile().get_refresh_rate_hz()
        }
    }
}

/// `PlatformStorage` implementation for `WearablePlatform`.
impl PlatformStorage for WearablePlatform {
    /// Reads a key from wearable local sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value, if present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key).cloned()
    }

    /// Stores a key-value pair in wearable sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        let _: Option<String> = self
            .get_mut_storage()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    /// Removes `key` from wearable sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        let _: Option<String> = self.get_mut_storage().remove(key);
        Ok(())
    }

    /// Clears all keys from wearable sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_mut_storage().clear();
        Ok(())
    }
}

/// `PlatformNavigation` implementation for `WearablePlatform`.
impl PlatformNavigation for WearablePlatform {
    /// Navigates to `route` on the wearable page stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `&str` - Target route path.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_to(&mut self, route: &str) -> Result<(), PlatformError> {
        let _: bool = host_navigate_to(self.get_mut_route_stack(), route);
        Ok(())
    }

    /// Pops `delta` entries from the wearable navigation stack, keeping the root watch screen.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    /// - `u32` - Pages to pop.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_back(&mut self, delta: u32) -> Result<(), PlatformError> {
        let _: u32 = host_navigate_back(self.get_mut_route_stack(), delta);
        Ok(())
    }

    /// Returns the active wearable logical route path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active route string.
    fn current_route(&self) -> &str {
        host_current_route(self.get_route_stack().as_slice(), WEARABLE_DEFAULT_ROUTE)
    }
}

/// `PlatformLifecycleBridge` implementation for `WearablePlatform`.
impl PlatformLifecycleBridge for WearablePlatform {
    /// Freezes the watch surface into `ScreenOff` or `AlwaysOnAmbient` freeze state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized freeze events.
    fn freeze_surface(&mut self) -> Vec<WindowEvent> {
        self.enter_screen_off()
    }

    /// Wakes and resumes the watch surface into full interactive mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized resume events.
    fn resume_surface(&mut self) -> Vec<WindowEvent> {
        self.exit_ambient()
    }

    /// Cancels touches, pauses frame pumping, and emits `Terminate`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable wearable platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized destroy events.
    fn destroy_surface(&mut self) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        self.set_ambient_mode(WearableAmbientMode::ScreenOff);
        self.set_pump_paused(true);
        let mut events: Vec<WindowEvent> =
            self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid);
        events.push(WindowEvent::System(SystemEvent::Terminate));
        events
    }
}

/// `PlatformHostAdapter` implementation for `WearablePlatform`.
impl PlatformHostAdapter for WearablePlatform {
    /// Returns `DeviceFormFactor::Watch`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - `DeviceFormFactor::Watch`.
    fn device_form_factor(&self) -> DeviceFormFactor {
        DeviceFormFactor::Watch
    }

    /// Returns the canonical vendor identifier string (e.g. `"wearos"`, `"watchos"`, `"harmony-watch"`, `"hyperos-vela"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wearable platform reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Vendor string identifier.
    fn host_vendor_name(&self) -> &'static str {
        self.get_profile().get_vendor().as_str()
    }
}

/// Unified host-channel capability and visual-equivalence queries for `WearablePlatform`.
impl WearablePlatform {
    /// Returns the truthful `HostChannelCapabilities` for this smartwatch vendor profile.
    ///
    /// Single-channel wearable hosts (`GarminConnectIq`, `AmazfitZeppOs`, `HyperOsVela`, `VivoBlueOsWatch`, `GenericWearable`)
    /// declare a single channel and NEVER probe alternate modes; simulated/off-device profiles always report
    /// `simulated_profile = true` and `direct_gpu_verified_on_device = false`.
    ///
    /// # Returns
    ///
    /// - `HostChannelCapabilities` - Declared wearable channels, visual gate, and honesty flags.
    #[must_use]
    pub fn host_channel_capabilities(&self) -> HostChannelCapabilities {
        let has_live_surface: bool = self
            .get_windows()
            .values()
            .any(|rec: &WearableWindowRecord| rec.get_native_surface() != 0);
        let simulated: bool = !has_live_surface;
        let vendor: WearableVendor = self.get_profile().get_vendor();
        let (channels, preferred): (Vec<HostRenderChannel>, HostRenderChannel) = match vendor {
            WearableVendor::WearOs
            | WearableVendor::WatchOs
            | WearableVendor::HarmonyWatch
            | WearableVendor::OppoColorOsWatch => (
                vec![
                    HostRenderChannel::GpuDirect,
                    HostRenderChannel::SoftwareBuffer,
                ],
                if has_live_surface {
                    HostRenderChannel::GpuDirect
                } else {
                    HostRenderChannel::SoftwareBuffer
                },
            ),
            WearableVendor::HyperOsVela
            | WearableVendor::VivoBlueOsWatch
            | WearableVendor::GarminConnectIq
            | WearableVendor::AmazfitZeppOs
            | WearableVendor::GenericWearable => (
                vec![HostRenderChannel::SoftwareBuffer],
                HostRenderChannel::SoftwareBuffer,
            ),
        };
        let gpu_verified: bool =
            !simulated && channels.contains(&HostRenderChannel::GpuDirect) && has_live_surface;
        HostChannelCapabilities::from_host_declaration(
            self.host_vendor_name(),
            channels,
            preferred,
            HostVisualEquivalenceGate::default(),
            simulated,
            gpu_verified,
        )
    }

    /// Resolves the wearable rendering channel under unified visual-equivalence and single-channel non-probing rules.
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

    /// Computes shape-aware logical `SafeAreaInsets` for a smartwatch display.
    ///
    /// # Arguments
    ///
    /// - `WearableShape` - Physical watch screen geometry.
    /// - `f32` - Logical viewport width in dp.
    /// - `f32` - Logical viewport height in dp.
    /// - `f32` - Optional flat-tire bottom chin height in logical dp.
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Sanitized inscribed safe-area insets in logical dp.
    #[must_use]
    pub fn compute_safe_area(
        shape: WearableShape,
        logical_width: f32,
        logical_height: f32,
        chin_height_dp: f32,
    ) -> SafeAreaInsets {
        compute_wearable_safe_area(shape, logical_width, logical_height, chin_height_dp)
    }
}
