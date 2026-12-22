use super::*;

/// Canonical `module.json5` metadata and form-factor mapping for `HarmonyDeviceType`.
impl HarmonyDeviceType {
    /// Returns the canonical HarmonyOS `module.json5` `deviceTypes` identifier string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS device type.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical `deviceType` string.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::Phone => HARMONY_DEVICE_PHONE,
            Self::Tablet => HARMONY_DEVICE_TABLET,
            Self::Pc2In1 => HARMONY_DEVICE_PC_2IN1,
            Self::Foldable => HARMONY_DEVICE_FOLDABLE,
            Self::Watch => HARMONY_DEVICE_WATCH,
            Self::Tv => HARMONY_DEVICE_TV,
            Self::Automotive => HARMONY_DEVICE_AUTOMOTIVE,
        }
    }

    /// Maps this HarmonyOS device category onto the unified cross-platform `DeviceFormFactor`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS device type.
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - Normalized EUV device form factor.
    #[must_use]
    pub const fn form_factor(&self) -> DeviceFormFactor {
        match *self {
            Self::Phone => DeviceFormFactor::Phone,
            Self::Tablet => DeviceFormFactor::Tablet,
            Self::Pc2In1 => DeviceFormFactor::Desktop,
            Self::Foldable => DeviceFormFactor::Foldable,
            Self::Watch => DeviceFormFactor::Watch,
            Self::Tv => DeviceFormFactor::Tv,
            Self::Automotive => DeviceFormFactor::Automotive,
        }
    }

    /// Parses a canonical HarmonyOS device type or alias (`"phone"`, `"tablet"`, `"2in1"`, `"pc"`, `"harmony-pc"`, `"foldable"`, `"wearable"`, `"watch"`, `"tv"`, `"car"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Case-insensitive device identifier or alias.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching `HarmonyDeviceType`, if recognized.
    #[must_use]
    pub fn from_str_id(name: &str) -> Option<Self> {
        let lower: String = name.trim().to_ascii_lowercase();
        match lower.as_str() {
            HARMONY_DEVICE_PHONE => Some(Self::Phone),
            HARMONY_DEVICE_TABLET => Some(Self::Tablet),
            HARMONY_DEVICE_PC_2IN1
            | HARMONY_ALIAS_PC
            | HARMONY_ALIAS_HARMONY_PC
            | HARMONY_ALIAS_DESKTOP => Some(Self::Pc2In1),
            HARMONY_DEVICE_FOLDABLE => Some(Self::Foldable),
            HARMONY_DEVICE_WATCH | HARMONY_ALIAS_WATCH => Some(Self::Watch),
            HARMONY_DEVICE_TV | HARMONY_ALIAS_VISION => Some(Self::Tv),
            HARMONY_DEVICE_AUTOMOTIVE | HARMONY_ALIAS_AUTOMOTIVE => Some(Self::Automotive),
            _ => None,
        }
    }

    /// Returns all 7 supported HarmonyOS / OpenHarmony device form factors.
    ///
    /// # Returns
    ///
    /// - `[Self; 7]` - Array covering Phone, Tablet, PC/2-in-1, Foldable, Watch, TV, and Automotive.
    #[must_use]
    pub const fn all_device_types() -> [Self; 7] {
        [
            Self::Phone,
            Self::Tablet,
            Self::Pc2In1,
            Self::Foldable,
            Self::Watch,
            Self::Tv,
            Self::Automotive,
        ]
    }
}

/// Hardware presets for `HarmonyDeviceProfile`.
impl HarmonyDeviceProfile {
    /// Returns the canonical viewport, density, refresh rate, and graphics API profile for `device_type`.
    ///
    /// # Arguments
    ///
    /// - `HarmonyDeviceType` - Target HarmonyOS device category.
    ///
    /// # Returns
    ///
    /// - `Self` - Preconfigured HarmonyOS device profile.
    #[must_use]
    pub const fn for_device_type(device_type: HarmonyDeviceType) -> Self {
        match device_type {
            HarmonyDeviceType::Phone => Self {
                device_type,
                logical_width: 390,
                logical_height: 844,
                density: 3.0,
                refresh_rate_hz: 120.0,
                graphics_api: HarmonyGraphicsApi::OpenGlEs3,
            },
            HarmonyDeviceType::Tablet => Self {
                device_type,
                logical_width: 960,
                logical_height: 640,
                density: 2.0,
                refresh_rate_hz: 120.0,
                graphics_api: HarmonyGraphicsApi::Vulkan,
            },
            HarmonyDeviceType::Pc2In1 => Self {
                device_type,
                logical_width: 1440,
                logical_height: 900,
                density: 2.0,
                refresh_rate_hz: 120.0,
                graphics_api: HarmonyGraphicsApi::Vulkan,
            },
            HarmonyDeviceType::Foldable => Self {
                device_type,
                logical_width: 712,
                logical_height: 800,
                density: 3.0,
                refresh_rate_hz: 120.0,
                graphics_api: HarmonyGraphicsApi::Vulkan,
            },
            HarmonyDeviceType::Watch => Self {
                device_type,
                logical_width: 233,
                logical_height: 233,
                density: 2.0,
                refresh_rate_hz: 60.0,
                graphics_api: HarmonyGraphicsApi::OpenGlEs3,
            },
            HarmonyDeviceType::Tv => Self {
                device_type,
                logical_width: 1920,
                logical_height: 1080,
                density: 2.0,
                refresh_rate_hz: 120.0,
                graphics_api: HarmonyGraphicsApi::Vulkan,
            },
            HarmonyDeviceType::Automotive => Self {
                device_type,
                logical_width: 1920,
                logical_height: 720,
                density: 1.5,
                refresh_rate_hz: 60.0,
                graphics_api: HarmonyGraphicsApi::OpenGlEs3,
            },
        }
    }
}

/// Default `HarmonyPlatform` configured for `HarmonyDeviceType::Phone`.
impl Default for HarmonyPlatform {
    /// Creates a default HarmonyOS smartphone platform backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `HarmonyPlatform`.
    fn default() -> Self {
        Self::for_device_type(HarmonyDeviceType::Phone)
    }
}

/// ArkUI XComponent binding, `avoidArea` safe-area, foldable transition, touch/key/IME, and UIAbility lifecycle hooks for `HarmonyPlatform`.
impl HarmonyPlatform {
    /// Creates a `HarmonyPlatform` configured for any of the 7 HarmonyOS device form factors.
    ///
    /// # Arguments
    ///
    /// - `HarmonyDeviceType` - Target HarmonyOS device category.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured HarmonyOS platform backend.
    #[must_use]
    pub fn for_device_type(device_type: HarmonyDeviceType) -> Self {
        let mut profile: HarmonyDeviceProfile = HarmonyDeviceProfile::for_device_type(device_type);
        let vsync_handle: usize = harmony_create_native_vsync();
        if let Some(live_hz) = harmony_query_vsync_refresh_hz(vsync_handle) {
            profile.set_refresh_rate_hz(live_hz);
        }
        let safe_area: SafeAreaInsets = resolve_harmony_avoid_area(
            device_type,
            HarmonyAvoidArea::default(),
            profile.get_density(),
            profile.get_logical_width(),
            profile.get_logical_height(),
            false,
        );
        let initial_window_mode: HarmonyWindowMode = match device_type {
            HarmonyDeviceType::Pc2In1 => HarmonyWindowMode::Floating,
            HarmonyDeviceType::Tablet | HarmonyDeviceType::Foldable => {
                HarmonyWindowMode::Fullscreen
            }
            HarmonyDeviceType::Phone
            | HarmonyDeviceType::Watch
            | HarmonyDeviceType::Tv
            | HarmonyDeviceType::Automotive => HarmonyWindowMode::Fullscreen,
        };
        Self {
            profile,
            fold_state: HarmonyFoldState::Expanded,
            window_mode: initial_window_mode,
            active_modifiers: Modifiers::default(),
            last_cursor: CursorIcon::Default,
            outbound_commands: Vec::new(),
            attached_native_window: 0,
            attached_xcomponent: 0,
            safe_area,
            lifecycle: MobileSessionLifecycle::default(),
            next_id: 1,
            primary_window: None,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard: None,
            storage: HashMap::new(),
            route_stack: vec![HARMONY_DEFAULT_ROUTE.to_string()],
            theme: ThemeMode::Light,
            pump_paused: false,
            capture_last_frame: false,
            vsync_handle,
            last_vsync_timestamp_ns: 0,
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
    /// - `Self` - Updated HarmonyOS platform backend.
    #[must_use]
    pub fn with_capture_last_frame(mut self, enabled: bool) -> Self {
        self.set_capture_last_frame(enabled);
        self
    }

    /// Returns the last presented framebuffer snapshot for `id` when `capture_last_frame` is enabled.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - XComponent window identifier.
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
            .map(HarmonyWindowRecord::get_last_frame)
    }

    /// Handles a hardware `OH_NativeVSync` frame callback timestamp, updating live display Hz and scheduling a redraw when active.
    ///
    /// # Arguments
    ///
    /// - `i64` - Hardware VSync timestamp in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `f32` - Active display refresh rate in Hertz after processing this VSync tick.
    pub fn on_vsync_frame(&mut self, timestamp_ns: i64) -> f32 {
        let prev_ns: i64 = self.get_last_vsync_timestamp_ns();
        self.set_last_vsync_timestamp_ns(timestamp_ns);
        if prev_ns > 0 && timestamp_ns > prev_ns {
            let delta_ns: i64 = timestamp_ns.saturating_sub(prev_ns);
            if (HARMONY_VSYNC_MIN_PERIOD_NS..=HARMONY_VSYNC_MAX_PERIOD_NS).contains(&delta_ns) {
                let measured_hz: f32 =
                    ((1_000_000_000.0_f64 / (delta_ns as f64)) as f32).max(MIN_REFRESH_RATE_HZ);
                self.get_mut_profile().set_refresh_rate_hz(measured_hz);
                let rounded_hz: u32 = measured_hz.round() as u32;
                for rec in self.get_mut_windows().values_mut() {
                    rec.get_mut_state()
                        .get_mut_display()
                        .set_refresh_rate_hz(rounded_hz);
                }
            }
        }
        if !self.get_pump_paused()
            && let Some(wid) = self.primary_window_id()
        {
            self.get_mut_pending_events()
                .push(WindowEvent::RedrawRequested(wid));
        }
        self.get_profile().get_refresh_rate_hz()
    }

    /// Updates the HarmonyOS hardware display refresh rate without imposing any artificial upper ceiling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform backend.
    /// - `f32` - Reported hardware display refresh rate in Hertz.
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

    /// Schedules the next native `OH_NativeVSync` frame callback using `callback` and opaque `user_data`.
    ///
    /// # Arguments
    ///
    /// - `unsafe extern "C" fn(i64, usize)` - Native C callback receiving `(timestamp_ns, user_data)`.
    /// - `usize` - Opaque context pointer forwarded to `callback`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `OH_NativeVSync_RequestFrame` accepted the request.
    pub fn request_native_vsync_frame(
        &self,
        callback: unsafe extern "C" fn(i64, usize),
        user_data: usize,
    ) -> bool {
        if self.get_pump_paused() {
            return false;
        }
        harmony_request_vsync_frame(self.get_vsync_handle(), callback, user_data)
    }

    /// Releases the native `OH_NativeVSync*` handle if active.
    pub fn destroy_native_vsync(&mut self) {
        let handle: usize = self.get_vsync_handle();
        if handle != 0 {
            harmony_destroy_native_vsync(handle);
            self.set_vsync_handle(0);
        }
    }

    /// Returns the primary XComponent `WindowId`, if created.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<WindowId>` - Primary window handle.
    #[must_use]
    pub fn primary_window_id(&self) -> Option<WindowId> {
        let Self { primary_window, .. } = self;
        *primary_window
    }

    /// Attaches live ArkUI `OHNativeWindow*` and `OH_NativeXComponent*` handles received from `OnSurfaceCreatedCB`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `usize` - Raw `OHNativeWindow*` pointer.
    /// - `usize` - Raw `OH_NativeXComponent*` pointer.
    /// - `u32` - Physical surface width in pixels.
    /// - `u32` - Physical surface height in pixels.
    pub fn attach_xcomponent(
        &mut self,
        native_window: usize,
        xcomponent: usize,
        phys_width: u32,
        phys_height: u32,
    ) {
        self.set_attached_native_window(native_window);
        self.set_attached_xcomponent(xcomponent);
        self.get_mut_lifecycle().on_surface_created();
        let scale: f32 = clamp_viewport_scale(self.get_profile().get_density());
        let pw: u32 = phys_width.max(1);
        let ph: u32 = phys_height.max(1);
        let exact_lw: f32 = ((pw as f32) / scale).max(1.0);
        let exact_lh: f32 = ((ph as f32) / scale).max(1.0);
        let lw: u32 = exact_lw.round().max(1.0) as u32;
        let lh: u32 = exact_lh.round().max(1.0) as u32;
        let mut resized: Vec<WindowId> = Vec::with_capacity(self.get_windows().len());
        for (&wid, rec) in self.get_mut_windows().iter_mut() {
            rec.set_native_window(native_window);
            rec.set_xcomponent(xcomponent);
            rec.set_surface_width(pw);
            rec.set_surface_height(ph);
            rec.get_mut_state()
                .set_physical_width(pw)
                .set_physical_height(ph)
                .set_logical_width(exact_lw)
                .set_logical_height(exact_lh)
                .set_scale_factor(scale);
            resized.push(wid);
        }
        for wid in resized.into_iter() {
            self.get_mut_pending_events()
                .push(WindowEvent::Resized(wid, lw, lh, scale));
        }
    }

    /// Detaches ArkUI `OHNativeWindow*` safely on `OnSurfaceDestroyedCB` and cancels dangling touches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    pub fn detach_xcomponent(&mut self) {
        self.set_attached_native_window(0);
        self.set_attached_xcomponent(0);
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        for rec in self.get_mut_windows().values_mut() {
            rec.set_native_window(0);
            rec.set_xcomponent(0);
            rec.set_surface_width(0);
            rec.set_surface_height(0);
        }
        let cancels: Vec<WindowEvent> = self.get_mut_lifecycle().on_surface_destroyed(wid);
        self.get_mut_pending_events().extend(cancels);
    }

    /// Updates HarmonyOS `window.AvoidArea` insets and emits `SafeAreaChanged` plus `KeyboardVisibilityChanged`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `HarmonyAvoidArea` - Physical-pixel avoid area from `@ohos.window`.
    pub fn update_avoid_area(&mut self, avoid: HarmonyAvoidArea) {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let scale: f32 = self.get_profile().get_density().max(0.75);
        let (lw, lh, immersive): (u32, u32, bool) = self
            .get_windows()
            .get(&wid)
            .map(|rec: &HarmonyWindowRecord| {
                (
                    rec.get_state().get_logical_width().round().max(1.0) as u32,
                    rec.get_state().get_logical_height().round().max(1.0) as u32,
                    rec.get_state().get_fullscreen() != FullscreenMode::Windowed,
                )
            })
            .unwrap_or((
                self.get_profile().get_logical_width(),
                self.get_profile().get_logical_height(),
                false,
            ));
        let insets: SafeAreaInsets = resolve_harmony_avoid_area(
            self.get_profile().get_device_type(),
            avoid,
            scale,
            lw,
            lh,
            immersive,
        );
        self.set_safe_area(insets);
        for rec in self.get_mut_windows().values_mut() {
            rec.get_mut_state().set_safe_area(insets);
        }
        self.get_mut_pending_events()
            .push(WindowEvent::SafeAreaChanged(wid, insets));
        self.get_mut_pending_events()
            .push(WindowEvent::System(SystemEvent::SafeAreaChanged(insets)));
        let kb_h: f32 = (avoid.get_keyboard_px() as f32) / scale;
        self.get_mut_pending_events().push(WindowEvent::System(
            SystemEvent::KeyboardVisibilityChanged {
                visible: avoid.get_keyboard_px() > 0,
                height: kb_h,
            },
        ));
    }

    /// Translates a Stage-Model `HarmonyLifecycleHook` into canonical EUV `SystemEvent`s and Freeze/Resume/Destroy transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `HarmonyLifecycleHook` - Native ArkTS UIAbility / WindowStage callback payload.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized events also enqueued for `poll_events()`.
    pub fn handle_lifecycle_hook(&mut self, hook: HarmonyLifecycleHook) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let mut emitted: Vec<WindowEvent> = Vec::new();
        match hook {
            HarmonyLifecycleHook::OnCreate { want_uri } => {
                let _: u64 = self
                    .get_mut_lifecycle()
                    .begin_session(wid.get_value().max(1));
                if let Some(uri) = want_uri
                    && !uri.is_empty()
                {
                    emitted.push(WindowEvent::System(SystemEvent::DeepLink(uri)));
                }
            }
            HarmonyLifecycleHook::OnWindowStageCreate {
                native_window,
                xcomponent,
            } => {
                self.set_attached_native_window(native_window);
                self.set_attached_xcomponent(xcomponent);
                self.get_mut_lifecycle().on_surface_created();
                emitted.push(WindowEvent::System(SystemEvent::Appear));
            }
            HarmonyLifecycleHook::OnForeground => {
                let _: u64 = self.get_mut_lifecycle().on_resume();
                self.set_pump_paused(false);
                emitted.push(WindowEvent::System(SystemEvent::Appear));
                emitted.push(WindowEvent::System(SystemEvent::Foreground));
            }
            HarmonyLifecycleHook::OnWindowActive => {
                if let Some(rec) = self.get_mut_windows().get_mut(&wid) {
                    rec.get_mut_state().set_focused(true);
                }
                emitted.push(WindowEvent::Focused(wid, true));
                emitted.push(WindowEvent::System(SystemEvent::FocusChanged(true)));
            }
            HarmonyLifecycleHook::OnWindowInactive => {
                if let Some(rec) = self.get_mut_windows().get_mut(&wid) {
                    rec.get_mut_state().set_focused(false);
                }
                let cancels: Vec<WindowEvent> = self.get_mut_lifecycle().on_pause(wid);
                emitted.extend(cancels);
                emitted.push(WindowEvent::Focused(wid, false));
                emitted.push(WindowEvent::System(SystemEvent::FocusChanged(false)));
                emitted.push(WindowEvent::System(SystemEvent::Inactive));
            }
            HarmonyLifecycleHook::OnBackground => {
                let cancels: Vec<WindowEvent> = self.get_mut_lifecycle().on_pause(wid);
                self.get_mut_lifecycle().on_background();
                self.set_pump_paused(true);
                emitted.extend(cancels);
                emitted.push(WindowEvent::System(SystemEvent::Disappear));
                emitted.push(WindowEvent::System(SystemEvent::Background));
            }
            HarmonyLifecycleHook::OnWindowStageDestroy => {
                self.set_attached_native_window(0);
                self.set_attached_xcomponent(0);
                for rec in self.get_mut_windows().values_mut() {
                    rec.set_native_window(0);
                }
                let cancels: Vec<WindowEvent> = self.get_mut_lifecycle().on_surface_destroyed(wid);
                self.set_pump_paused(true);
                emitted.extend(cancels);
                emitted.push(WindowEvent::System(SystemEvent::Disappear));
            }
            HarmonyLifecycleHook::OnDestroy => {
                self.set_attached_native_window(0);
                self.set_attached_xcomponent(0);
                self.destroy_native_vsync();
                self.get_mut_lifecycle().on_terminate();
                self.set_pump_paused(true);
                emitted.push(WindowEvent::System(SystemEvent::Terminate));
            }
            HarmonyLifecycleHook::OnMemoryLevel(level) => {
                let pressure: MemoryPressure = harmony_memory_level_to_pressure(level);
                emitted.push(WindowEvent::System(SystemEvent::MemoryWarning(pressure)));
            }
            HarmonyLifecycleHook::OnConfigurationUpdate {
                theme,
                locale,
                density,
                fold_state,
            } => {
                self.set_theme(theme);
                let safe_density: f32 = if density.is_finite() && density > 0.0 {
                    clamp_viewport_scale(density)
                } else {
                    clamp_viewport_scale(self.get_profile().get_density())
                };
                self.get_mut_profile().set_density(safe_density);
                emitted.push(WindowEvent::ThemeChanged(wid, theme));
                emitted.push(WindowEvent::System(SystemEvent::ThemeChanged(theme)));
                if !locale.trim().is_empty() {
                    emitted.push(WindowEvent::System(SystemEvent::LocaleChanged(locale)));
                }
                if let Some(posture) = fold_state {
                    self.set_fold_state(posture);
                    let (lw, lh): (u32, u32) = match posture {
                        HarmonyFoldState::Folded => (390, 844),
                        HarmonyFoldState::HalfFolded => (712, 420),
                        HarmonyFoldState::Expanded => (712, 800),
                    };
                    if let Some(rec) = self.get_mut_windows().get_mut(&wid) {
                        rec.get_mut_state()
                            .set_logical_width(lw as f32)
                            .set_logical_height(lh as f32)
                            .set_physical_width(((lw as f32) * safe_density).round() as u32)
                            .set_physical_height(((lh as f32) * safe_density).round() as u32)
                            .set_scale_factor(safe_density);
                    }
                    emitted.push(WindowEvent::Resized(wid, lw, lh, safe_density));
                    emitted.push(WindowEvent::System(SystemEvent::Resize {
                        width: lw as f32,
                        height: lh as f32,
                        scale_factor: safe_density,
                    }));
                }
            }
            HarmonyLifecycleHook::OnBackPress => {
                emitted.push(WindowEvent::System(SystemEvent::BackPressed));
            }
            HarmonyLifecycleHook::OnNewWant(uri) => {
                if !uri.is_empty() {
                    emitted.push(WindowEvent::System(SystemEvent::DeepLink(uri)));
                }
            }
            HarmonyLifecycleHook::OnWindowModeChanged(mode) => {
                self.set_window_mode(mode);
                let fs: FullscreenMode = if mode == HarmonyWindowMode::Fullscreen {
                    FullscreenMode::Exclusive
                } else {
                    FullscreenMode::Windowed
                };
                for rec in self.get_mut_windows().values_mut() {
                    rec.get_mut_state().set_fullscreen(fs);
                }
                if mode == HarmonyWindowMode::Minimized {
                    self.set_pump_paused(true);
                    emitted.push(WindowEvent::System(SystemEvent::Inactive));
                } else {
                    self.set_pump_paused(false);
                }
            }
            HarmonyLifecycleHook::OnNetworkStatusChanged(status) => {
                emitted.push(WindowEvent::System(SystemEvent::NetworkStatusChanged(
                    status,
                )));
            }
        }
        self.get_mut_pending_events().extend(emitted.clone());
        emitted
    }

    /// Translates an OpenHarmony `OH_NativeXComponent` touch contact action into normalized EUV pointer events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `i32` - OpenHarmony touch action (`HARMONY_TOUCH_DOWN`..`HARMONY_TOUCH_CANCEL`).
    /// - `i32` - Raw contact identifier.
    /// - `f32` - Component-local physical X coordinate.
    /// - `f32` - Component-local physical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized pointer events.
    pub fn handle_touch_event(
        &mut self,
        touch_type: i32,
        raw_id: i32,
        phys_x: f32,
        phys_y: f32,
    ) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let scale: f32 = self.get_profile().get_density().max(0.75);
        let pos_x: f32 = phys_x / scale;
        let pos_y: f32 = phys_y / scale;
        let action_mapped: i32 = match touch_type {
            HARMONY_TOUCH_DOWN => ANDROID_ACTION_DOWN,
            HARMONY_TOUCH_MOVE => ANDROID_ACTION_MOVE,
            HARMONY_TOUCH_UP => ANDROID_ACTION_UP,
            HARMONY_TOUCH_CANCEL => ANDROID_ACTION_CANCEL,
            _ => return Vec::new(),
        };
        let events: Vec<WindowEvent> = self
            .get_mut_lifecycle()
            .touch_tracker_mut()
            .handle_android_motion(wid, action_mapped, 0, &[(raw_id, pos_x, pos_y)]);
        self.get_mut_pending_events().extend(events.clone());
        events
    }

    /// Translates an OpenHarmony NDK key code (`KEYCODE_*`) into a unified `WindowEvent::KeyDown` or `KeyUp`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `i32` - OpenHarmony key code.
    /// - `bool` - `true` for key down, `false` for key up.
    ///
    /// # Returns
    ///
    /// - `Option<WindowEvent>` - Translated keyboard event if recognized.
    pub fn handle_key_event(&mut self, ohos_code: i32, down: bool) -> Option<WindowEvent> {
        let mods: Modifiers = self.get_active_modifiers();
        self.handle_key_event_with_modifiers(ohos_code, down, mods, false)
    }

    /// Translates an OpenHarmony NDK key code with explicit modifier keys and repeat state (for HarmonyOS PC keyboards).
    ///
    /// Automatically maintains internal `active_modifiers` when Shift, Ctrl, Alt, or Meta keys are pressed or released.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `i32` - OpenHarmony NDK key code (`HARMONY_KEYCODE_*`).
    /// - `bool` - `true` for key down, `false` for key up.
    /// - `Modifiers` - Active keyboard modifier bitset.
    /// - `bool` - Whether this key press is an auto-repeat event.
    ///
    /// # Returns
    ///
    /// - `Option<WindowEvent>` - Translated keyboard event if `ohos_code` maps to a non-modifier `KeyCode`.
    pub fn handle_key_event_with_modifiers(
        &mut self,
        ohos_code: i32,
        down: bool,
        mut mods: Modifiers,
        repeat: bool,
    ) -> Option<WindowEvent> {
        let mut tracked: Modifiers = self.get_active_modifiers();
        match ohos_code {
            HARMONY_KEYCODE_SHIFT_LEFT | HARMONY_KEYCODE_SHIFT_RIGHT => {
                tracked.set_shift(down);
                self.set_active_modifiers(tracked);
                return None;
            }
            HARMONY_KEYCODE_CTRL_LEFT | HARMONY_KEYCODE_CTRL_RIGHT => {
                tracked.set_ctrl(down);
                self.set_active_modifiers(tracked);
                return None;
            }
            HARMONY_KEYCODE_ALT_LEFT | HARMONY_KEYCODE_ALT_RIGHT => {
                tracked.set_alt(down);
                self.set_active_modifiers(tracked);
                return None;
            }
            HARMONY_KEYCODE_META_LEFT | HARMONY_KEYCODE_META_RIGHT => {
                tracked.set_meta(down);
                self.set_active_modifiers(tracked);
                return None;
            }
            _ => {}
        }
        mods.set_shift(mods.get_shift() || tracked.get_shift());
        mods.set_ctrl(mods.get_ctrl() || tracked.get_ctrl());
        mods.set_alt(mods.get_alt() || tracked.get_alt());
        mods.set_meta(mods.get_meta() || tracked.get_meta());
        let code: KeyCode = harmony_keycode_to_euv(ohos_code);
        if code == KeyCode::Unknown {
            return None;
        }
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let kev: KeyEvent = KeyEvent::new(code, mods, repeat);
        let window_event: WindowEvent = if down {
            WindowEvent::KeyDown(wid, kev)
        } else {
            WindowEvent::KeyUp(wid, kev)
        };
        self.get_mut_pending_events().push(window_event.clone());
        Some(window_event)
    }

    /// Returns `true` when this `HarmonyPlatform` targets HarmonyOS PC / 2-in-1 desktop environments.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `HarmonyDeviceType::Pc2In1`.
    #[must_use]
    pub fn is_pc_desktop(&self) -> bool {
        self.get_profile().get_device_type() == HarmonyDeviceType::Pc2In1
    }

    /// Drains all queued outbound ArkTS / N-API host commands for HarmonyOS PC windowing, cursor, IME, and OS bridges.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    ///
    /// # Returns
    ///
    /// - `Vec<HarmonyHostCommand>` - Ordered host commands to execute in ArkTS / N-API.
    pub fn drain_host_commands(&mut self) -> Vec<HarmonyHostCommand> {
        take(self.get_mut_outbound_commands())
    }

    /// Translates an OpenHarmony PC/Tablet mouse event (`OH_NativeXComponent_MouseEvent`) into normalized EUV pointer events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `i32` - Mouse action (`HARMONY_MOUSE_PRESS`..`HARMONY_MOUSE_CANCEL`).
    /// - `i32` - Mouse button (`HARMONY_MOUSE_BUTTON_*`).
    /// - `f32` - Component-local physical X coordinate.
    /// - `f32` - Component-local physical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized desktop mouse pointer events.
    pub fn handle_mouse_event(
        &mut self,
        action: i32,
        button: i32,
        phys_x: f32,
        phys_y: f32,
    ) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let scale: f32 = self.get_profile().get_density().max(0.75);
        let lx: f32 = phys_x / scale;
        let ly: f32 = phys_y / scale;
        let point_coords: PointerButton = harmony_mouse_button_to_euv(button);
        let mods: Modifiers = self.get_active_modifiers();
        let ptr: PointerEvent = PointerEvent::new(
            0,
            PointerDevice::Mouse,
            Point::new(lx, ly),
            point_coords,
            1.0,
            mods,
        );
        let window_event: WindowEvent = match action {
            HARMONY_MOUSE_PRESS => WindowEvent::PointerDown(wid, ptr),
            HARMONY_MOUSE_RELEASE => WindowEvent::PointerUp(wid, ptr),
            HARMONY_MOUSE_MOVE => WindowEvent::PointerMove(wid, ptr),
            HARMONY_MOUSE_CANCEL => WindowEvent::PointerCancel(wid, 0),
            _ => return Vec::new(),
        };
        self.get_mut_pending_events().push(window_event.clone());
        vec![window_event]
    }

    /// Translates a HarmonyOS PC mouse-wheel or trackpad two-finger scroll delta into `WindowEvent::Scroll`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `f32` - Horizontal scroll delta in logical vp.
    /// - `f32` - Vertical scroll delta in logical vp.
    ///
    /// # Returns
    ///
    /// - `WindowEvent` - Normalized scroll event also enqueued for `poll_events()`.
    pub fn handle_scroll_event(&mut self, delta_x: f32, delta_y: f32) -> WindowEvent {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let dx: f32 = if delta_x.is_finite() { delta_x } else { 0.0 };
        let dy: f32 = if delta_y.is_finite() { delta_y } else { 0.0 };
        let window_event: WindowEvent = WindowEvent::Scroll(wid, Point::new(dx, dy));
        self.get_mut_pending_events().push(window_event.clone());
        window_event
    }

    /// Translates a HarmonyOS Watch digital crown rotation delta into vertical scroll events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `f32` - Rotary crown delta in detents.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized scroll event when `delta` is non-zero.
    pub fn handle_crown_event(&mut self, delta: f32) -> Vec<WindowEvent> {
        if !delta.is_finite() || delta.abs() < 1e-5 {
            return Vec::new();
        }
        let scroll_ev: WindowEvent =
            self.handle_scroll_event(0.0, delta * WEARABLE_CROWN_PIXELS_PER_DETENT);
        vec![scroll_ev]
    }

    /// Dispatches committed HarmonyOS IME UTF-8 text into `WindowEvent::TextInput`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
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
}

/// `WindowController` implementation for `HarmonyPlatform`.
impl WindowController for HarmonyPlatform {
    /// Applies a `WindowCommand` against the HarmonyOS XComponent window record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `WindowCommand` - Command to execute.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut HarmonyWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_title(title.clone());
                self.get_mut_outbound_commands()
                    .push(HarmonyHostCommand::SetWindowTitle(title.clone()));
                let _: bool = dispatch_native_action(HARMONY_ACTION_WINDOW_TITLE, &title, "");
                Ok(())
            }
            WindowCommand::SetFullscreen(id, mode) => {
                let rec: &mut HarmonyWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_fullscreen(mode);
                rec.get_mut_state().set_fullscreen(mode);
                let target_mode: HarmonyWindowMode = if mode == FullscreenMode::Windowed {
                    HarmonyWindowMode::Floating
                } else {
                    HarmonyWindowMode::Fullscreen
                };
                self.set_window_mode(target_mode);
                self.get_mut_outbound_commands()
                    .push(HarmonyHostCommand::SetWindowMode(target_mode));
                let arg: &str = if mode == FullscreenMode::Windowed {
                    FULLSCREEN_ACTION_OFF
                } else {
                    FULLSCREEN_ACTION_ON
                };
                let _: bool = dispatch_native_action(NATIVE_ACTION_FULLSCREEN, arg, "");
                let _: bool = dispatch_native_action(HARMONY_ACTION_WINDOW_MODE, arg, "");
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let profile_api: HarmonyGraphicsApi = self.get_profile().get_graphics_api();
                let rec: &mut HarmonyWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().get_mut_render().set_mode(mode);
                let next_api: HarmonyGraphicsApi = match mode {
                    RenderMode::Software => HarmonyGraphicsApi::SoftwareBuffer,
                    RenderMode::Hardware | RenderMode::Hybrid | RenderMode::Auto => profile_api,
                };
                rec.set_graphics_api(next_api);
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
                self.get_mut_outbound_commands()
                    .push(HarmonyHostCommand::CloseWindow(id));
                if self.get_windows().is_empty() {
                    self.destroy_native_vsync();
                    self.set_attached_native_window(0);
                    self.set_attached_xcomponent(0);
                }
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let clamped_w: u32 = width.max(1);
                let clamped_h: u32 = height.max(1);
                let scale: f32 = {
                    let rec: &mut HarmonyWindowRecord = self
                        .get_mut_windows()
                        .get_mut(&id)
                        .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                    let source_val: f32 = rec.get_state().get_scale_factor();
                    rec.get_mut_config().set_size(clamped_w, clamped_h);
                    rec.get_mut_state()
                        .set_logical_width(clamped_w as f32)
                        .set_logical_height(clamped_h as f32)
                        .set_physical_width(((clamped_w as f32) * source_val).round() as u32)
                        .set_physical_height(((clamped_h as f32) * source_val).round() as u32);
                    source_val
                };
                self.get_mut_outbound_commands()
                    .push(HarmonyHostCommand::SetWindowSize {
                        width: clamped_w,
                        height: clamped_h,
                    });
                self.get_mut_pending_events()
                    .push(WindowEvent::Resized(id, clamped_w, clamped_h, scale));
                Ok(())
            }
            WindowCommand::SetDecorations(id, enabled) => {
                let rec: &mut HarmonyWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_decorations(enabled);
                self.get_mut_outbound_commands()
                    .push(HarmonyHostCommand::SetDecorations(enabled));
                let arg: &str = if enabled {
                    HARMONY_ACTION_ARG_ON
                } else {
                    HARMONY_ACTION_ARG_OFF
                };
                let _: bool = dispatch_native_action(HARMONY_ACTION_DECORATIONS, arg, "");
                Ok(())
            }
            WindowCommand::SetAlwaysOnTop(id, enabled) => {
                let rec: &mut HarmonyWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_always_on_top(enabled);
                self.get_mut_outbound_commands()
                    .push(HarmonyHostCommand::SetAlwaysOnTop(enabled));
                let arg: &str = if enabled {
                    HARMONY_ACTION_ARG_ON
                } else {
                    HARMONY_ACTION_ARG_OFF
                };
                let _: bool = dispatch_native_action(HARMONY_ACTION_ALWAYS_ON_TOP, arg, "");
                Ok(())
            }
            WindowCommand::SetCursor(id, cursor) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                if self.get_last_cursor() != cursor {
                    self.set_last_cursor(cursor);
                    self.get_mut_outbound_commands()
                        .push(HarmonyHostCommand::SetCursor(cursor));
                    let style_id: String = harmony_cursor_to_pointer_style(cursor).to_string();
                    let _: bool = dispatch_native_action(HARMONY_ACTION_CURSOR, &style_id, "");
                }
                Ok(())
            }
            WindowCommand::SetIme(id, enabled, rect) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                self.get_mut_outbound_commands()
                    .push(HarmonyHostCommand::SetIme { enabled, rect });
                let arg: &str = if enabled {
                    HARMONY_ACTION_ARG_SHOW
                } else {
                    HARMONY_ACTION_ARG_HIDE
                };
                let _: bool = dispatch_native_action(HARMONY_ACTION_IME, arg, "");
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetStatusBarStyle(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for `HarmonyPlatform`.
impl PlatformBackend for HarmonyPlatform {
    /// Returns `PlatformKind::HarmonyOs`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::HarmonyOs`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::HarmonyOs
    }

    /// Returns HarmonyOS capabilities refined by the concrete `HarmonyDeviceType`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Device-specific HarmonyOS capabilities.
    fn capabilities(&self) -> PlatformCapabilities {
        let mut caps: PlatformCapabilities =
            PlatformCapabilities::for_platform(PlatformKind::HarmonyOs);
        match self.get_profile().get_device_type() {
            HarmonyDeviceType::Phone => {
                caps.multi_window = false;
                caps.hover_pointer = false;
                caps.hardware_keyboard = false;
                caps.rotary_input = false;
            }
            HarmonyDeviceType::Watch => {
                caps.multi_window = false;
                caps.hover_pointer = false;
                caps.stylus = false;
                caps.hardware_keyboard = false;
                caps.biometrics = false;
                caps.rotary_input = true;
            }
            HarmonyDeviceType::Tv => {
                caps.touch = false;
                caps.stylus = false;
                caps.haptics = false;
                caps.biometrics = false;
                caps.rotary_input = false;
            }
            HarmonyDeviceType::Automotive => {
                caps.stylus = false;
                caps.biometrics = false;
                caps.rotary_input = true;
            }
            HarmonyDeviceType::Pc2In1 => {
                caps.multi_window = true;
                caps.hover_pointer = true;
                caps.hardware_keyboard = true;
                caps.touch = true;
                caps.rotary_input = false;
            }
            HarmonyDeviceType::Tablet | HarmonyDeviceType::Foldable => {
                caps.multi_window = true;
                caps.hover_pointer = true;
                caps.hardware_keyboard = true;
                caps.rotary_input = false;
            }
        }
        caps
    }

    /// Creates an ArkUI XComponent window state configured for the active HarmonyOS device profile.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Created window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let profile: HarmonyDeviceProfile = self.get_profile();
        let mut oh_cfg: WindowConfig = config.clone();
        if self.primary_window_id().is_none() || !self.is_pc_desktop() {
            oh_cfg.set_size(profile.get_logical_width(), profile.get_logical_height());
        }
        let mut state: WindowState = WindowState::from_config(id, &oh_cfg, profile.get_density());
        state.set_safe_area(self.get_safe_area());
        state.set_system_theme(self.get_theme());
        state
            .get_mut_display()
            .set_refresh_rate_hz(profile.get_refresh_rate_hz().round() as u32);
        let record: HarmonyWindowRecord = HarmonyWindowRecord {
            config: oh_cfg,
            state,
            xcomponent_id: HARMONY_DEFAULT_XCOMPONENT_ID.to_string(),
            native_window: self.get_attached_native_window(),
            xcomponent: self.get_attached_xcomponent(),
            graphics_api: profile.get_graphics_api(),
            surface_width: state.get_physical_width(),
            surface_height: state.get_physical_height(),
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
    /// - `&Self` - HarmonyOS platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Window state if active.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows()
            .get(&id)
            .map(HarmonyWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::HarmonyXComponent` carrying `OHNativeWindow*` and `OH_NativeXComponent*`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - HarmonyOS XComponent handle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::HarmonyXComponent {
                native_window: rec.get_native_window(),
                xcomponent: rec.get_xcomponent(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Drains queued HarmonyOS XComponent, avoidArea, and UIAbility lifecycle events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        drain_events_preserving_capacity(self.get_mut_pending_events())
    }

    /// Pauses or resumes the HarmonyOS `OH_NativeVSync` frame pump flag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `bool` - `true` to pause for background freeze.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the HarmonyOS frame pump is currently paused.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Pause state.
    fn is_frame_pump_paused(&self) -> bool {
        self.get_pump_paused()
    }

    /// Presents `framebuffer` to the attached `OHNativeWindow*` buffer or offscreen fallback snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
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
        self.present_framebuffer_region(id, framebuffer, DamageRegion::full())
    }

    /// Presents `framebuffer` (or only `damage`) to the attached `OHNativeWindow*` buffer without cloning when capture is disabled.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Window identifier.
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
        let capture: bool = self.get_capture_last_frame();
        let dirty_rect: Option<Rect> = if damage.get_full_damage() {
            None
        } else {
            damage.bounds_rect()
        };
        let rec: &mut HarmonyWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let nw: usize = rec.get_native_window();
        let mut stroke_width: u32 = rec.get_surface_width();
        let mut sh: u32 = rec.get_surface_height();
        let res: Result<(), PlatformError> =
            harmony_present_native_window(nw, framebuffer, &mut stroke_width, &mut sh, dirty_rect);
        rec.set_surface_width(stroke_width);
        rec.set_surface_height(sh);
        if capture {
            rec.set_last_frame(framebuffer.clone());
        }
        rec.set_present_count(rec.get_present_count().wrapping_add(1));
        res
    }

    /// Reads cached HarmonyOS pasteboard text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Cached clipboard string.
    fn read_clipboard(&self) -> Option<String> {
        let Self { clipboard, .. } = self;
        clipboard.clone()
    }

    /// Writes `text` to the HarmonyOS pasteboard cache and native action bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `&str` - Clipboard text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Write status.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.set_clipboard(Some(text.to_string()));
        self.get_mut_outbound_commands()
            .push(HarmonyHostCommand::SetClipboard(text.to_string()));
        let _: bool = write_system_clipboard(text);
        Ok(())
    }

    /// Synchronizes the compiled accessibility tree JSON snapshot to the HarmonyOS ArkUI accessibility bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental accessibility diff.
    fn sync_accessibility(&mut self, _id: WindowId, tree: &A11yTree, _diff: &A11yTreeDiff) {
        let payload: String = tree.to_bridge_json(PlatformKind::HarmonyOs);
        let _: bool = dispatch_native_action(NATIVE_ACTION_A11Y_TREE, "", &payload);
    }

    /// Dispatches a live HarmonyOS screen-reader announcement.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, _id: WindowId, announcement: &A11yAnnouncement) {
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_A11Y_ANNOUNCE,
            announcement.get_politeness().as_str(),
            announcement.get_message(),
        );
    }

    /// Returns the active HarmonyOS appearance mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active appearance mode.
    fn system_theme(&self) -> ThemeMode {
        self.get_theme()
    }

    /// Returns a persistent HarmonyOS preference storage handle (`disk_json` when `EUV_PREFS_PATH` is configured, else shared in-memory mirror).
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable HarmonyOS storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        #[cfg(not(target_arch = "wasm32"))]
        if env::var(ENV_EUV_PREFS_PATH).is_ok() {
            return PlatformStorageHandle::disk_json();
        }
        PlatformStorageHandle::from_shared_map(Arc::new(RwLock::new(self.get_storage().clone())))
    }

    /// Reads a key from HarmonyOS preferences storage via `PlatformStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn read_persisted_value(&self, key: &str) -> Option<String> {
        self.storage_get(key)
    }

    /// Persists a key-value pair into HarmonyOS preferences storage via `PlatformStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn write_persisted_value(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.storage_set(key, value)
    }

    /// Removes a key from HarmonyOS preferences storage via `PlatformStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn remove_persisted_value(&mut self, key: &str) -> Result<(), PlatformError> {
        self.storage_remove(key)
    }

    /// Clears HarmonyOS preferences storage via `PlatformStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn clear_persisted_values(&mut self) -> Result<(), PlatformError> {
        self.storage_clear()
    }

    /// Returns the active HarmonyOS hardware display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active display refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        self.get_profile().get_refresh_rate_hz()
    }
}

/// `PlatformStorage` implementation for `HarmonyPlatform`.
impl PlatformStorage for HarmonyPlatform {
    /// Reads a key from HarmonyOS preferences storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value, if present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key).cloned()
    }

    /// Writes a key-value pair into HarmonyOS preferences storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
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

    /// Removes `key` from HarmonyOS preferences storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        let _: Option<String> = self.get_mut_storage().remove(key);
        Ok(())
    }

    /// Clears all keys from HarmonyOS preferences storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_mut_storage().clear();
        Ok(())
    }
}

/// `PlatformNavigation` implementation for `HarmonyPlatform`.
impl PlatformNavigation for HarmonyPlatform {
    /// Navigates to `route` on the HarmonyOS UIAbility route stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `&str` - Logical route path.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_to(&mut self, route: &str) -> Result<(), PlatformError> {
        let _: bool = host_navigate_to(self.get_mut_route_stack(), route);
        Ok(())
    }

    /// Pops `delta` entries from the HarmonyOS route stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    /// - `u32` - Pages to pop.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_back(&mut self, delta: u32) -> Result<(), PlatformError> {
        let _: u32 = host_navigate_back(self.get_mut_route_stack(), delta);
        Ok(())
    }

    /// Returns the active HarmonyOS logical route path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active route path.
    fn current_route(&self) -> &str {
        host_current_route(self.get_route_stack().as_slice(), HARMONY_DEFAULT_ROUTE)
    }
}

/// `PlatformLifecycleBridge` implementation for `HarmonyPlatform`.
impl PlatformLifecycleBridge for HarmonyPlatform {
    /// Maps HarmonyOS `onBackground` into unified freeze semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized freeze events.
    fn freeze_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(HarmonyLifecycleHook::OnBackground)
    }

    /// Maps HarmonyOS `onForeground` into unified resume semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized resume events.
    fn resume_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(HarmonyLifecycleHook::OnForeground)
    }

    /// Maps HarmonyOS `onDestroy` into unified destroy semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable HarmonyOS platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized teardown events.
    fn destroy_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(HarmonyLifecycleHook::OnDestroy)
    }
}

/// `PlatformHostAdapter` implementation for `HarmonyPlatform`.
impl PlatformHostAdapter for HarmonyPlatform {
    /// Returns the concrete `DeviceFormFactor` matching this HarmonyOS device category.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - Active HarmonyOS form factor.
    fn device_form_factor(&self) -> DeviceFormFactor {
        self.get_profile().get_device_type().form_factor()
    }

    /// Returns the canonical HarmonyOS device type string (`"phone"`, `"tablet"`, `"2in1"`, `"foldable"`, `"wearable"`, `"tv"`, `"car"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - HarmonyOS platform reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical HarmonyOS device identifier.
    fn host_vendor_name(&self) -> &'static str {
        self.get_profile().get_device_type().as_str()
    }
}

/// Default full visual-equivalence invariant checklist for `HostVisualEquivalenceGate`.
impl Default for HostVisualEquivalenceGate {
    /// Creates a visual-equivalence gate with all 8 quality invariants satisfied.
    ///
    /// # Returns
    ///
    /// - `Self` - All-equivalent gate.
    fn default() -> Self {
        Self {
            fonts_equivalent: true,
            layout_equivalent: true,
            color_equivalent: true,
            aa_equivalent: true,
            shadow_equivalent: true,
            blur_equivalent: true,
            visible_tiles_equivalent: true,
            media_quality_equivalent: true,
        }
    }
}

/// Visual-equivalence invariant evaluation for `HostVisualEquivalenceGate`.
impl HostVisualEquivalenceGate {
    /// Returns `true` iff every visual invariant (fonts, layout, color, AA, shadow, blur, tiles, media) holds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when visually equivalent.
    #[must_use]
    pub fn is_visually_equivalent(&self) -> bool {
        self.get_fonts_equivalent()
            && self.get_layout_equivalent()
            && self.get_color_equivalent()
            && self.get_aa_equivalent()
            && self.get_shadow_equivalent()
            && self.get_blur_equivalent()
            && self.get_visible_tiles_equivalent()
            && self.get_media_quality_equivalent()
    }
}

/// Host-declared channel capability, single-channel non-probing, visual-equivalence gate, and simulated-profile honesty helpers.
impl HostChannelCapabilities {
    /// Constructs a validated `HostChannelCapabilities` enforcing single-channel non-probing and simulated-profile honesty.
    ///
    /// Whenever `simulated_profile` is `true`, `direct_gpu_verified_on_device` is unconditionally forced to `false`.
    ///
    /// # Arguments
    ///
    /// - `&'static str` - Lowercase host or vendor runtime name.
    /// - `Vec<HostRenderChannel>` - Host-declared supported rendering channels.
    /// - `HostRenderChannel` - Preferred rendering channel.
    /// - `HostVisualEquivalenceGate` - Visual-equivalence invariant gate.
    /// - `bool` - Whether this profile is simulated/off-device.
    /// - `bool` - Whether direct GPU presentation was verified on a real physical device.
    ///
    /// # Returns
    ///
    /// - `Self` - Validated capability descriptor.
    #[must_use]
    pub fn from_host_declaration(
        host_name: &'static str,
        supported_channels: Vec<HostRenderChannel>,
        preferred_channel: HostRenderChannel,
        visual_equivalence: HostVisualEquivalenceGate,
        simulated_profile: bool,
        direct_gpu_verified_on_device: bool,
    ) -> Self {
        let mut deduped: Vec<HostRenderChannel> =
            Vec::with_capacity(supported_channels.len().max(1));
        for ch in supported_channels.into_iter() {
            if !deduped.contains(&ch) {
                deduped.push(ch);
            }
        }
        if deduped.is_empty() {
            deduped.push(preferred_channel);
        }
        let resolved_preferred: HostRenderChannel = if deduped.contains(&preferred_channel) {
            preferred_channel
        } else {
            deduped[0]
        };
        let verified_gpu: bool = !simulated_profile
            && direct_gpu_verified_on_device
            && deduped.contains(&HostRenderChannel::GpuDirect);
        Self {
            host_name,
            supported_channels: deduped,
            preferred_channel: resolved_preferred,
            visual_equivalence,
            simulated_profile,
            direct_gpu_verified_on_device: verified_gpu,
        }
    }

    /// Returns `true` when the host declares at most one rendering channel (strictly prohibiting alternate-mode probing).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when locked to a single channel.
    #[must_use]
    pub fn is_single_channel(&self) -> bool {
        self.get_supported_channels().len() <= 1
    }

    /// Returns `true` iff alternate rendering channels may be probed (`supported_channels.len() > 1` and visually equivalent).
    ///
    /// # Returns
    ///
    /// - `bool` - `false` for single-channel hosts or when visual equivalence fails.
    #[must_use]
    pub fn can_probe_alternate_channels(&self) -> bool {
        self.get_supported_channels().len() > 1
            && self.get_visual_equivalence().is_visually_equivalent()
    }

    /// Returns the ordered list of alternate channels eligible for probing (ALWAYS empty when `supported_channels.len() <= 1`).
    ///
    /// # Returns
    ///
    /// - `Vec<HostRenderChannel>` - Empty for single-channel hosts or visual-equivalence failures.
    #[must_use]
    pub fn probe_candidates(&self) -> Vec<HostRenderChannel> {
        if !self.can_probe_alternate_channels() {
            return Vec::new();
        }
        let preferred: HostRenderChannel = self.get_preferred_channel();
        self.get_supported_channels()
            .iter()
            .copied()
            .filter(|ch: &HostRenderChannel| *ch != preferred)
            .collect()
    }

    /// Resolves a channel selection honoring single-channel locks, visual-equivalence gating, and simulated-profile honesty.
    ///
    /// # Arguments
    ///
    /// - `Option<HostRenderChannel>` - Optional requested channel override.
    ///
    /// # Returns
    ///
    /// - `HostChannelSelection` - Resolved channel selection and honesty flags.
    #[must_use]
    pub fn select_channel(&self, requested: Option<HostRenderChannel>) -> HostChannelSelection {
        let single_locked: bool = self.is_single_channel();
        let visual_ok: bool = self.get_visual_equivalence().is_visually_equivalent();
        let simulated: bool = self.get_simulated_profile();
        let gpu_verified: bool = !simulated && self.get_direct_gpu_verified_on_device();
        if single_locked {
            let sole: HostRenderChannel = self
                .get_supported_channels()
                .first()
                .copied()
                .unwrap_or(self.get_preferred_channel());
            return HostChannelSelection {
                selected: sole,
                single_channel_locked: true,
                probing_disabled: true,
                visual_equivalence_passed: visual_ok,
                simulated_profile: simulated,
                direct_gpu_verified_on_device: gpu_verified && sole == HostRenderChannel::GpuDirect,
            };
        }
        if !visual_ok {
            let safe_fallback: HostRenderChannel = if self
                .get_supported_channels()
                .contains(&HostRenderChannel::SoftwareBuffer)
            {
                HostRenderChannel::SoftwareBuffer
            } else if self
                .get_supported_channels()
                .contains(&HostRenderChannel::Canvas2d)
            {
                HostRenderChannel::Canvas2d
            } else {
                self.get_preferred_channel()
            };
            return HostChannelSelection {
                selected: safe_fallback,
                single_channel_locked: false,
                probing_disabled: true,
                visual_equivalence_passed: false,
                simulated_profile: simulated,
                direct_gpu_verified_on_device: false,
            };
        }
        let chosen: HostRenderChannel = match requested {
            Some(ch) if self.get_supported_channels().contains(&ch) => ch,
            _ => self.get_preferred_channel(),
        };
        HostChannelSelection {
            selected: chosen,
            single_channel_locked: false,
            probing_disabled: false,
            visual_equivalence_passed: true,
            simulated_profile: simulated,
            direct_gpu_verified_on_device: gpu_verified && chosen == HostRenderChannel::GpuDirect,
        }
    }
}

/// Unified host-channel capability and visual-equivalence queries for `HarmonyPlatform`.
impl HarmonyPlatform {
    /// Returns the truthful `HostChannelCapabilities` for this HarmonyOS instance.
    ///
    /// Off-device / simulated profiles ALWAYS set `simulated_profile = true` and `direct_gpu_verified_on_device = false`.
    ///
    /// # Returns
    ///
    /// - `HostChannelCapabilities` - Declared HarmonyOS channels, visual gate, and real-device GPU verification flags.
    #[must_use]
    pub fn host_channel_capabilities(&self) -> HostChannelCapabilities {
        let on_live_ohos_device: bool =
            cfg!(target_env = "ohos") && self.get_attached_native_window() != 0;
        let simulated: bool = !on_live_ohos_device;
        let api: HarmonyGraphicsApi = self.get_profile().get_graphics_api();
        let (channels, preferred, gpu_verified): (Vec<HostRenderChannel>, HostRenderChannel, bool) =
            match api {
                HarmonyGraphicsApi::Vulkan | HarmonyGraphicsApi::OpenGlEs3 => (
                    vec![
                        HostRenderChannel::GpuDirect,
                        HostRenderChannel::SoftwareBuffer,
                    ],
                    if on_live_ohos_device {
                        HostRenderChannel::GpuDirect
                    } else {
                        HostRenderChannel::SoftwareBuffer
                    },
                    on_live_ohos_device,
                ),
                HarmonyGraphicsApi::SoftwareBuffer => (
                    vec![HostRenderChannel::SoftwareBuffer],
                    HostRenderChannel::SoftwareBuffer,
                    false,
                ),
            };
        HostChannelCapabilities::from_host_declaration(
            self.host_vendor_name(),
            channels,
            preferred,
            HostVisualEquivalenceGate::default(),
            simulated,
            gpu_verified,
        )
    }

    /// Resolves the HarmonyOS rendering channel under unified visual-equivalence and single-channel non-probing rules.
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

/// Extended static associated API wrappers on `HarmonyPlatform`.
impl HarmonyPlatform {
    /// Copies RGBA8 pixels from `framebuffer` into a strided destination buffer, optionally restricted to `dirty_rect`.
    ///
    /// # Arguments
    ///
    /// - `&Framebuffer` - Source RGBA8 framebuffer.
    /// - `&mut [u8]` - Destination mapped buffer memory.
    /// - `u32` - Destination surface width in pixels.
    /// - `u32` - Destination surface height in pixels.
    /// - `usize` - Destination row stride in bytes.
    /// - `Option<Rect>` - Optional dirty pixel rectangle to copy; `None` copies the full overlapping intersection.
    ///
    /// # Returns
    ///
    /// - `usize` - Total pixel bytes written into `dst`.
    pub fn copy_rgba_to_strided_buffer(
        framebuffer: &Framebuffer,
        dst: &mut [u8],
        dst_width: u32,
        dst_height: u32,
        dst_stride_bytes: usize,
        dirty_rect: Option<Rect>,
    ) -> usize {
        harmony_copy_rgba_to_strided_buffer(
            framebuffer,
            dst,
            dst_width,
            dst_height,
            dst_stride_bytes,
            dirty_rect,
        )
    }

    /// Maps an EUV `CursorIcon` to the HarmonyOS ArkUI pointer style integer code.
    ///
    /// # Arguments
    ///
    /// - `CursorIcon` - Semantic cursor icon.
    ///
    /// # Returns
    ///
    /// - `i32` - ArkUI pointer style identifier.
    #[must_use]
    pub const fn cursor_to_pointer_style(cursor: CursorIcon) -> i32 {
        harmony_cursor_to_pointer_style(cursor)
    }
}

/// Deterministic teardown releasing all remaining HarmonyOS window records and VSync handles when dropped.
impl Drop for HarmonyPlatform {
    /// Closes every remaining HarmonyOS window and destroys the native VSync handle.
    fn drop(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        self.destroy_native_vsync();
    }
}
