use super::*;

/// Canonical identifier, global JS namespace, template extension, and tag helpers for `MiniAppVendor`.
impl MiniAppVendor {
    /// Returns the canonical lowercase vendor string identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical vendor identifier.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::WeChat => MINIAPP_VENDOR_WECHAT,
            Self::Alipay => MINIAPP_VENDOR_ALIPAY,
            Self::Douyin => MINIAPP_VENDOR_DOUYIN,
            Self::Baidu => MINIAPP_VENDOR_BAIDU,
            Self::Qq => MINIAPP_VENDOR_QQ,
            Self::Kuaishou => MINIAPP_VENDOR_KUAISHOU,
            Self::Jd => MINIAPP_VENDOR_JD,
            Self::Xiaohongshu => MINIAPP_VENDOR_XHS,
            Self::DingTalk => MINIAPP_VENDOR_DINGTALK,
            Self::Feishu => MINIAPP_VENDOR_FEISHU,
            Self::Taobao => MINIAPP_VENDOR_TAOBAO,
            Self::Meituan => MINIAPP_VENDOR_MEITUAN,
            Self::HarmonyAtomic => MINIAPP_VENDOR_HARMONY_ATOMIC,
        }
    }

    /// Parses a canonical Mini-Program vendor identifier or alias into a `MiniAppVendor`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Vendor identifier or alias (case-insensitive).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching `MiniAppVendor`, if recognized.
    #[must_use]
    pub fn from_str_id(name: &str) -> Option<Self> {
        let lower: String = name.trim().to_ascii_lowercase();
        match lower.as_str() {
            MINIAPP_VENDOR_WECHAT | MINIAPP_GLOBAL_WECHAT => Some(Self::WeChat),
            MINIAPP_VENDOR_ALIPAY | MINIAPP_GLOBAL_ALIPAY => Some(Self::Alipay),
            MINIAPP_VENDOR_DOUYIN | MINIAPP_GLOBAL_DOUYIN | MINIAPP_ALIAS_BYTEDANCE => {
                Some(Self::Douyin)
            }
            MINIAPP_VENDOR_BAIDU | MINIAPP_GLOBAL_BAIDU => Some(Self::Baidu),
            MINIAPP_VENDOR_QQ => Some(Self::Qq),
            MINIAPP_VENDOR_KUAISHOU | MINIAPP_GLOBAL_KUAISHOU => Some(Self::Kuaishou),
            MINIAPP_VENDOR_JD | MINIAPP_ALIAS_JINGDONG => Some(Self::Jd),
            MINIAPP_VENDOR_XHS | MINIAPP_ALIAS_XIAOHONGSHU | MINIAPP_ALIAS_RED => {
                Some(Self::Xiaohongshu)
            }
            MINIAPP_VENDOR_DINGTALK | MINIAPP_GLOBAL_DINGTALK => Some(Self::DingTalk),
            MINIAPP_VENDOR_FEISHU | MINIAPP_ALIAS_LARK => Some(Self::Feishu),
            MINIAPP_VENDOR_TAOBAO | MINIAPP_ALIAS_TB => Some(Self::Taobao),
            MINIAPP_VENDOR_MEITUAN | MINIAPP_GLOBAL_MEITUAN => Some(Self::Meituan),
            MINIAPP_VENDOR_HARMONY_ATOMIC | MINIAPP_ALIAS_ATOMIC => Some(Self::HarmonyAtomic),
            _ => None,
        }
    }

    /// Returns the vendor's global runtime API object name (`wx`, `my`, `tt`, `swan`, `qq`, `ks`, `jd`, `xhs`, `dd`, `mt`, `atomic`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Global JS/ArkTS host namespace identifier.
    #[must_use]
    pub const fn global_namespace(&self) -> &'static str {
        match *self {
            Self::WeChat => MINIAPP_GLOBAL_WECHAT,
            Self::Alipay => MINIAPP_GLOBAL_ALIPAY,
            Self::Douyin => MINIAPP_GLOBAL_DOUYIN,
            Self::Baidu => MINIAPP_GLOBAL_BAIDU,
            Self::Qq => MINIAPP_GLOBAL_QQ,
            Self::Kuaishou => MINIAPP_GLOBAL_KUAISHOU,
            Self::Jd => MINIAPP_GLOBAL_JD,
            Self::Xiaohongshu => MINIAPP_GLOBAL_XHS,
            Self::DingTalk => MINIAPP_GLOBAL_DINGTALK,
            Self::Feishu => MINIAPP_GLOBAL_FEISHU,
            Self::Taobao => MINIAPP_GLOBAL_TAOBAO,
            Self::Meituan => MINIAPP_GLOBAL_MEITUAN,
            Self::HarmonyAtomic => MINIAPP_GLOBAL_HARMONY_ATOMIC,
        }
    }

    /// Returns the host page markup file extension used by the vendor shell generator.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Template extension without leading dot.
    #[must_use]
    pub const fn template_extension(&self) -> &'static str {
        match *self {
            Self::WeChat => MINIAPP_EXT_WXML,
            Self::Alipay | Self::DingTalk | Self::Taobao => MINIAPP_EXT_AXML,
            Self::Douyin | Self::Feishu => MINIAPP_EXT_TTML,
            Self::Baidu => MINIAPP_EXT_SWAN,
            Self::Qq => MINIAPP_EXT_QML,
            Self::Kuaishou => MINIAPP_EXT_KSML,
            Self::Jd => MINIAPP_EXT_JXML,
            Self::Xiaohongshu => MINIAPP_EXT_XHSML,
            Self::Meituan => MINIAPP_EXT_MXML,
            Self::HarmonyAtomic => MINIAPP_EXT_ETS,
        }
    }

    /// Returns the host stylesheet file extension used by the vendor shell generator.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Stylesheet extension without leading dot.
    #[must_use]
    pub const fn style_extension(&self) -> &'static str {
        match *self {
            Self::WeChat => MINIAPP_STYLE_WXSS,
            Self::Alipay | Self::DingTalk | Self::Taobao => MINIAPP_STYLE_ACSS,
            Self::Douyin | Self::Feishu => MINIAPP_STYLE_TTSS,
            Self::Baidu | Self::Kuaishou | Self::Xiaohongshu => MINIAPP_STYLE_CSS,
            Self::Qq => MINIAPP_STYLE_QSS,
            Self::Jd => MINIAPP_STYLE_JXSS,
            Self::Meituan => MINIAPP_STYLE_MXSS,
            Self::HarmonyAtomic => MINIAPP_STYLE_ETS,
        }
    }

    /// Returns the vendor IDE project configuration filename.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Project config filename.
    #[must_use]
    pub const fn config_file_name(&self) -> &'static str {
        match *self {
            Self::Alipay | Self::DingTalk | Self::Taobao => MINIAPP_CFG_MINI_PROJECT,
            Self::Baidu => MINIAPP_CFG_PROJECT_SWAN,
            Self::HarmonyAtomic => MINIAPP_CFG_MODULE_JSON5,
            _ => MINIAPP_CFG_PROJECT_CONFIG,
        }
    }

    /// Returns `true` when the vendor template language uses Alipay-style `onTouchStart` attributes rather than `bindtouchstart`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program vendor variant.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Alipay, DingTalk, and Taobao Mini-Programs.
    #[must_use]
    pub const fn uses_alipay_event_syntax(&self) -> bool {
        matches!(*self, Self::Alipay | Self::DingTalk | Self::Taobao)
    }

    /// Returns the host WebAssembly global namespace identifier used to instantiate `.wasm` modules.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program vendor variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Host WebAssembly global identifier.
    #[must_use]
    pub const fn wasm_global_name(&self) -> &'static str {
        match *self {
            Self::WeChat => MINIAPP_WASM_WX,
            Self::Alipay | Self::DingTalk | Self::Taobao => MINIAPP_WASM_MY,
            Self::Douyin | Self::Feishu => MINIAPP_WASM_TT,
            Self::Qq => MINIAPP_WASM_QQ,
            _ => MINIAPP_WASM_STD,
        }
    }

    /// Returns a compact ABI tag byte stored in `RawWindowHandle::MiniAppCanvas`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program vendor variant.
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric vendor discriminant (`1..=13`).
    #[must_use]
    pub const fn tag(&self) -> u8 {
        match *self {
            Self::WeChat => 1,
            Self::Alipay => 2,
            Self::Douyin => 3,
            Self::Baidu => 4,
            Self::Qq => 5,
            Self::Kuaishou => 6,
            Self::HarmonyAtomic => 7,
            Self::Jd => 8,
            Self::Xiaohongshu => 9,
            Self::DingTalk => 10,
            Self::Feishu => 11,
            Self::Taobao => 12,
            Self::Meituan => 13,
        }
    }

    /// Returns all 13 supported mainstream Mini-Program and Atomic Service vendors.
    ///
    /// # Returns
    ///
    /// - `[Self; 13]` - Complete array of Mini-Program vendors.
    #[must_use]
    pub const fn all_vendors() -> [Self; 13] {
        [
            Self::WeChat,
            Self::Alipay,
            Self::Douyin,
            Self::Baidu,
            Self::Qq,
            Self::Kuaishou,
            Self::Jd,
            Self::Xiaohongshu,
            Self::DingTalk,
            Self::Feishu,
            Self::Taobao,
            Self::Meituan,
            Self::HarmonyAtomic,
        ]
    }
}

/// Default `MiniAppSystemInfo` modeling a modern 390x844@3x smartphone Mini-Program container with floating capsule.
impl Default for MiniAppSystemInfo {
    /// Creates default WeChat Mini-Program system info metrics.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `MiniAppSystemInfo`.
    fn default() -> Self {
        Self::for_vendor(MiniAppVendor::WeChat)
    }
}

/// Preset builders for `MiniAppSystemInfo`.
impl MiniAppSystemInfo {
    /// Creates realistic default system metrics including floating capsule button geometry for `vendor`.
    ///
    /// # Arguments
    ///
    /// - `MiniAppVendor` - Target Mini-Program vendor.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized `MiniAppSystemInfo` preset.
    #[must_use]
    pub fn for_vendor(vendor: MiniAppVendor) -> Self {
        let top: f32 = MINIAPP_DEFAULT_STATUS_BAR_DP + 4.0;
        let right: f32 = (MINIAPP_DEFAULT_WIDTH as f32) - MINIAPP_DEFAULT_CAPSULE_RIGHT_MARGIN;
        let left: f32 = right - MINIAPP_DEFAULT_CAPSULE_W;
        let bottom: f32 = top + MINIAPP_DEFAULT_CAPSULE_H;
        let capsule: MiniAppCapsuleRect = MiniAppCapsuleRect::new(
            top,
            right,
            bottom,
            left,
            MINIAPP_DEFAULT_CAPSULE_W,
            MINIAPP_DEFAULT_CAPSULE_H,
        );
        let canvas_mode: MiniAppCanvasMode = match vendor {
            MiniAppVendor::HarmonyAtomic => MiniAppCanvasMode::WebGl2,
            _ => MiniAppCanvasMode::Canvas2d,
        };
        Self {
            vendor,
            window_width: MINIAPP_DEFAULT_WIDTH,
            window_height: MINIAPP_DEFAULT_HEIGHT,
            pixel_ratio: MINIAPP_DEFAULT_DPR,
            status_bar_height: MINIAPP_DEFAULT_STATUS_BAR_DP,
            safe_area: SafeAreaInsets::new(
                MINIAPP_DEFAULT_STATUS_BAR_DP,
                0.0,
                MINIAPP_DEFAULT_SAFE_BOTTOM_DP,
                0.0,
            ),
            capsule,
            theme: ThemeMode::Light,
            language: MINIAPP_DEFAULT_LANGUAGE.to_string(),
            canvas_mode,
        }
    }
}

/// Default `MiniAppPlatform` targeting WeChat (`MiniAppVendor::WeChat`).
impl Default for MiniAppPlatform {
    /// Creates a default WeChat Mini-Program host adapter.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `MiniAppPlatform`.
    fn default() -> Self {
        Self::for_vendor(MiniAppVendor::WeChat)
    }
}

/// Vendor constructors, touch/IME/lifecycle translation, and outbound bridge queue helpers for `MiniAppPlatform`.
impl MiniAppPlatform {
    /// Creates a `MiniAppPlatform` configured for `vendor` with capsule-cleared safe-area insets.
    ///
    /// # Arguments
    ///
    /// - `MiniAppVendor` - Target Mini-Program host vendor.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured Mini-Program backend.
    #[must_use]
    pub fn for_vendor(vendor: MiniAppVendor) -> Self {
        Self::from_system_info(MiniAppSystemInfo::for_vendor(vendor))
    }

    /// Creates a `MiniAppPlatform` from concrete host `MiniAppSystemInfo`.
    ///
    /// # Arguments
    ///
    /// - `MiniAppSystemInfo` - Runtime system info reported by the host shell.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured Mini-Program backend.
    #[must_use]
    pub fn from_system_info(system_info: MiniAppSystemInfo) -> Self {
        let safe_area: SafeAreaInsets = resolve_miniapp_safe_area(&system_info, true);
        Self {
            system_info,
            resolved_safe_area: safe_area,
            next_id: 1,
            primary_window: None,
            windows: HashMap::new(),
            touch_tracker: TouchPointerTracker::default(),
            pending_events: Vec::new(),
            outbound_commands: Vec::new(),
            storage: HashMap::new(),
            route_stack: vec![MINIAPP_DEFAULT_ROUTE.to_string()],
            clipboard: None,
            pump_paused: false,
            capture_last_frame: false,
            refresh_rate_hz: HIGH_REFRESH_DEFAULT_HZ,
        }
    }

    /// Updates the Mini-Program host display refresh rate without imposing any artificial upper ceiling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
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
    /// - `Self` - Mini-program platform value.
    /// - `bool` - `true` to capture snapshots on each present; `false` for zero-clone production mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Mini-Program platform backend.
    #[must_use]
    pub fn with_capture_last_frame(mut self, enabled: bool) -> Self {
        self.set_capture_last_frame(enabled);
        self
    }

    /// Returns the last presented framebuffer snapshot for `id` when `capture_last_frame` is enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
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
            .map(MiniAppWindowRecord::get_last_frame)
    }

    /// Returns the primary Mini-Program canvas window identifier, if created.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<WindowId>` - Primary canvas window handle.
    #[must_use]
    pub fn primary_window_id(&self) -> Option<WindowId> {
        let Self { primary_window, .. } = self;
        *primary_window
    }

    /// Drains all queued outbound host bridge commands for execution by the thin JS/ArkTS shell.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    ///
    /// # Returns
    ///
    /// - `Vec<MiniAppHostCommand>` - Ordered host commands.
    pub fn drain_host_commands(&mut self) -> Vec<MiniAppHostCommand> {
        take(self.get_mut_outbound_commands())
    }

    /// Updates host `MiniAppSystemInfo` (e.g. after orientation change or capsule query) and emits `SafeAreaChanged`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `MiniAppSystemInfo` - Updated host system info.
    pub fn update_system_info(&mut self, info: MiniAppSystemInfo) {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let safe: SafeAreaInsets = resolve_miniapp_safe_area(&info, true);
        let width_val: u32 = info.get_window_width().max(1);
        let height_val: u32 = info.get_window_height().max(1);
        let dpr: f32 = clamp_viewport_scale(info.get_pixel_ratio());
        self.set_system_info(info);
        self.set_resolved_safe_area(safe);
        for rec in self.get_mut_windows().values_mut() {
            rec.get_mut_state()
                .set_logical_width(width_val as f32)
                .set_logical_height(height_val as f32)
                .set_physical_width(((width_val as f32) * dpr).round() as u32)
                .set_physical_height(((height_val as f32) * dpr).round() as u32)
                .set_scale_factor(dpr)
                .set_safe_area(safe);
        }
        self.get_mut_pending_events()
            .push(WindowEvent::SafeAreaChanged(wid, safe));
        self.get_mut_pending_events()
            .push(WindowEvent::System(SystemEvent::SafeAreaChanged(safe)));
    }

    /// Translates Mini-Program `<canvas>` touch callbacks (`touchstart`/`touchmove`/`touchend`/`touchcancel`) into EUV pointer events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `i32` - Normalized action (`ANDROID_ACTION_DOWN` / `MOVE` / `UP` / `CANCEL`).
    /// - `&[(i32, f32, f32)]` - Active touch contact tuples `(identifier, logical_x, logical_y)`.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized pointer events also enqueued for `poll_events()`.
    pub fn handle_touch(&mut self, action: i32, touches: &[(i32, f32, f32)]) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let events: Vec<WindowEvent> = self
            .get_mut_touch_tracker()
            .handle_android_motion(wid, action, 0, touches);
        self.get_mut_pending_events().extend(events.clone());
        events
    }

    /// Dispatches UTF-8 text input received from a hidden Mini-Program `<input>` or `onKeyboardInput` bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `String` - Committed UTF-8 text.
    /// - `bool` - When `true`, also emits `KeyCode::Enter` confirmation.
    pub fn handle_ime_input(&mut self, text: String, confirmed: bool) {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        if !text.is_empty() {
            self.get_mut_pending_events()
                .push(WindowEvent::Ime(wid, ImeEvent::Commit(text.clone())));
            self.get_mut_pending_events()
                .push(WindowEvent::TextInput(wid, text));
        }
        if confirmed {
            self.get_mut_pending_events().push(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
            ));
        }
    }

    /// Enqueues a host accelerometer/gyroscope `DeviceMotionSample` received from a Mini-Program sensor listener.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `DeviceMotionSample` - 6-DOF device motion sample.
    pub fn handle_device_motion(&mut self, sample: DeviceMotionSample) {
        self.get_mut_pending_events()
            .push(WindowEvent::System(SystemEvent::DeviceMotion(sample)));
    }

    /// Queues a host toast notification command (`showToast`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `&str` - Short message text.
    pub fn show_toast(&mut self, message: &str) {
        self.get_mut_outbound_commands()
            .push(MiniAppHostCommand::ShowToast(message.to_string()));
    }

    /// Queues an external URL open request for the host Mini-Program bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `&str` - Target URL string.
    pub fn open_url(&mut self, url: &str) {
        self.get_mut_outbound_commands()
            .push(MiniAppHostCommand::OpenUrl(url.to_string()));
    }

    /// Translates Mini-Program `onLaunch` / `onShow` / `onHide` / `onUnload` and system hooks into canonical EUV `SystemEvent`s.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `MiniAppLifecycleHook` - Vendor-neutral lifecycle hook payload.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized events also enqueued for `poll_events()`.
    pub fn handle_lifecycle_hook(&mut self, hook: MiniAppLifecycleHook) -> Vec<WindowEvent> {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let mut emitted: Vec<WindowEvent> = Vec::new();
        match hook {
            MiniAppLifecycleHook::OnLaunch { query_uri } => {
                self.set_pump_paused(false);
                if let Some(uri) = query_uri
                    && !uri.is_empty()
                {
                    emitted.push(WindowEvent::System(SystemEvent::DeepLink(uri)));
                }
            }
            MiniAppLifecycleHook::OnShow { query_uri } => {
                self.set_pump_paused(false);
                emitted.push(WindowEvent::System(SystemEvent::Appear));
                emitted.push(WindowEvent::System(SystemEvent::Foreground));
                if let Some(uri) = query_uri
                    && !uri.is_empty()
                {
                    emitted.push(WindowEvent::System(SystemEvent::DeepLink(uri)));
                }
            }
            MiniAppLifecycleHook::OnHide => {
                self.set_pump_paused(true);
                let cancels: Vec<WindowEvent> =
                    self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid);
                emitted.extend(cancels);
                emitted.push(WindowEvent::System(SystemEvent::Disappear));
                emitted.push(WindowEvent::System(SystemEvent::Background));
            }
            MiniAppLifecycleHook::OnUnload => {
                self.set_pump_paused(true);
                let cancels: Vec<WindowEvent> =
                    self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid);
                emitted.extend(cancels);
                emitted.push(WindowEvent::System(SystemEvent::Terminate));
            }
            MiniAppLifecycleHook::OnResize {
                width,
                height,
                pixel_ratio,
            } => {
                let width_val: u32 = width.max(1);
                let height_val: u32 = height.max(1);
                let dpr: f32 = clamp_viewport_scale(pixel_ratio);
                self.get_mut_system_info()
                    .set_window_width(width_val)
                    .set_window_height(height_val)
                    .set_pixel_ratio(dpr);
                for rec in self.get_mut_windows().values_mut() {
                    rec.get_mut_state()
                        .set_logical_width(width_val as f32)
                        .set_logical_height(height_val as f32)
                        .set_physical_width(((width_val as f32) * dpr).round() as u32)
                        .set_physical_height(((height_val as f32) * dpr).round() as u32)
                        .set_scale_factor(dpr);
                }
                emitted.push(WindowEvent::Resized(wid, width_val, height_val, dpr));
                emitted.push(WindowEvent::System(SystemEvent::Resize {
                    width: width_val as f32,
                    height: height_val as f32,
                    scale_factor: dpr,
                }));
            }
            MiniAppLifecycleHook::OnThemeChange(theme) => {
                self.get_mut_system_info().set_theme(theme);
                emitted.push(WindowEvent::ThemeChanged(wid, theme));
                emitted.push(WindowEvent::System(SystemEvent::ThemeChanged(theme)));
            }
            MiniAppLifecycleHook::OnMemoryWarning(level) => {
                let pressure: MemoryPressure = miniapp_memory_level_to_pressure(level);
                emitted.push(WindowEvent::System(SystemEvent::MemoryWarning(pressure)));
            }
            MiniAppLifecycleHook::OnKeyboardHeightChange(height) => {
                let span_height: f32 = if height.is_finite() {
                    height.max(0.0)
                } else {
                    0.0
                };
                emitted.push(WindowEvent::System(
                    SystemEvent::KeyboardVisibilityChanged {
                        visible: span_height > 0.0,
                        height: span_height,
                    },
                ));
            }
            MiniAppLifecycleHook::OnNetworkStatusChange(status) => {
                emitted.push(WindowEvent::System(SystemEvent::NetworkStatusChanged(
                    status,
                )));
            }
        }
        self.get_mut_pending_events().extend(emitted.clone());
        emitted
    }
}

/// `WindowController` implementation for `MiniAppPlatform`.
impl WindowController for MiniAppPlatform {
    /// Applies a `WindowCommand` and emits corresponding `MiniAppHostCommand`s when relevant.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut MiniAppWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_title(title.clone());
                self.get_mut_outbound_commands()
                    .push(MiniAppHostCommand::SetNavigationBarTitle(title));
                Ok(())
            }
            WindowCommand::SetIme(id, enabled, rect) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                self.get_mut_outbound_commands()
                    .push(MiniAppHostCommand::ShowKeyboard { enabled, rect });
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let rec: &mut MiniAppWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().get_mut_render().set_mode(mode);
                let next_canvas: MiniAppCanvasMode = match mode {
                    RenderMode::Software => MiniAppCanvasMode::Canvas2d,
                    RenderMode::Hardware | RenderMode::Hybrid | RenderMode::Auto => {
                        MiniAppCanvasMode::WebGl2
                    }
                };
                rec.set_canvas_mode(next_canvas);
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
            WindowCommand::SetSize(id, _, _)
            | WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetFullscreen(id, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetCursor(id, _)
            | WindowCommand::SetStatusBarStyle(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for `MiniAppPlatform`.
impl PlatformBackend for MiniAppPlatform {
    /// Returns `PlatformKind::MiniApp`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::MiniApp`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::MiniApp
    }

    /// Returns Mini-Program container capability flags (`capsule_chrome = true`, `local_storage = true`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Mini-Program capabilities.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(PlatformKind::MiniApp)
    }

    /// Creates a canvas window sized to the host Mini-Program viewport with capsule-cleared safe-area insets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Created canvas window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let mut mini_cfg: WindowConfig = config.clone();
        mini_cfg.set_size(
            self.get_system_info().get_window_width(),
            self.get_system_info().get_window_height(),
        );
        let dpr: f32 = self.get_system_info().get_pixel_ratio();
        let mut state: WindowState = WindowState::from_config(id, &mini_cfg, dpr);
        state.set_safe_area(self.get_resolved_safe_area());
        state.set_system_theme(self.get_system_info().get_theme());
        state
            .get_mut_display()
            .set_refresh_rate_hz(self.get_refresh_rate_hz().round() as u32);
        let record: MiniAppWindowRecord = MiniAppWindowRecord {
            config: mini_cfg,
            state,
            canvas_id: id.get_value() as u32,
            canvas_mode: self.get_system_info().get_canvas_mode(),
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
    /// - `&Self` - Mini-program platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Live window state if open.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows()
            .get(&id)
            .map(MiniAppWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::MiniAppCanvas` tagged with the active `MiniAppVendor`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Mini-Program canvas handle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => RawWindowHandle::MiniAppCanvas {
                canvas_id: rec.get_canvas_id(),
                vendor_tag: self.get_system_info().get_vendor().tag(),
            },
            None => RawWindowHandle::Headless,
        }
    }

    /// Drains queued Mini-Program touch, IME, resize, and lifecycle events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        drain_events_preserving_capacity(self.get_mut_pending_events())
    }

    /// Pauses or resumes the Mini-Program canvas frame pump flag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `bool` - `true` when hidden.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the Mini-Program frame pump is paused.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Pause state.
    fn is_frame_pump_paused(&self) -> bool {
        self.get_pump_paused()
    }

    /// Stores `framebuffer` and queues a `MiniAppHostCommand::PresentCanvas` command for the host canvas context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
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
        let mode: MiniAppCanvasMode = {
            let rec: &mut MiniAppWindowRecord = self
                .get_mut_windows()
                .get_mut(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            if capture {
                rec.set_last_frame(framebuffer.clone());
            }
            rec.set_present_count(rec.get_present_count().wrapping_add(1));
            rec.get_canvas_mode()
        };
        self.get_mut_outbound_commands()
            .push(MiniAppHostCommand::PresentCanvas {
                mode,
                width: framebuffer.get_width(),
                height: framebuffer.get_height(),
            });
        Ok(())
    }

    /// Reads cached clipboard text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Cached clipboard string.
    fn read_clipboard(&self) -> Option<String> {
        let Self { clipboard, .. } = self;
        clipboard.clone()
    }

    /// Writes `text` to the clipboard cache and queues `MiniAppHostCommand::SetClipboardData`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `&str` - Clipboard text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Write status.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.set_clipboard(Some(text.to_string()));
        self.get_mut_outbound_commands()
            .push(MiniAppHostCommand::SetClipboardData(text.to_string()));
        Ok(())
    }

    /// Returns the active Mini-Program host theme mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active theme mode.
    fn system_theme(&self) -> ThemeMode {
        self.get_system_info().get_theme()
    }

    /// Returns a persistent Mini-Program preference storage handle backed by mirrored sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        PlatformStorageHandle::from_shared_map(Arc::new(RwLock::new(self.get_storage().clone())))
    }

    /// Reads a key from mirrored Mini-Program sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn read_persisted_value(&self, key: &str) -> Option<String> {
        self.storage_get(key)
    }

    /// Persists a key-value pair and emits `MiniAppHostCommand::SetStorageSync`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn write_persisted_value(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.storage_set(key, value)
    }

    /// Removes a key and emits `MiniAppHostCommand::RemoveStorageSync`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn remove_persisted_value(&mut self, key: &str) -> Result<(), PlatformError> {
        self.storage_remove(key)
    }

    /// Clears mirrored storage and emits `MiniAppHostCommand::ClearStorageSync`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn clear_persisted_values(&mut self) -> Result<(), PlatformError> {
        self.storage_clear()
    }

    /// Returns the uncapped Mini-Program host display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active host display refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        self.get_refresh_rate_hz()
    }
}

/// `PlatformStorage` implementation for `MiniAppPlatform`.
impl PlatformStorage for MiniAppPlatform {
    /// Reads `key` from mirrored Mini-Program sandbox storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value, if present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key).cloned()
    }

    /// Writes `(key, value)` to mirrored storage and emits `MiniAppHostCommand::SetStorageSync`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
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
            .push(MiniAppHostCommand::SetStorageSync {
                key: key.to_string(),
                value: value.to_string(),
            });
        Ok(())
    }

    /// Removes `key` from mirrored storage and emits `MiniAppHostCommand::RemoveStorageSync`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        let _: Option<String> = self.get_mut_storage().remove(key);
        self.get_mut_outbound_commands()
            .push(MiniAppHostCommand::RemoveStorageSync(key.to_string()));
        Ok(())
    }

    /// Clears mirrored storage and emits `MiniAppHostCommand::ClearStorageSync`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_mut_storage().clear();
        self.get_mut_outbound_commands()
            .push(MiniAppHostCommand::ClearStorageSync);
        Ok(())
    }
}

/// `PlatformNavigation` implementation for `MiniAppPlatform`.
impl PlatformNavigation for MiniAppPlatform {
    /// Pushes `route` onto the Mini-Program navigation stack and emits `MiniAppHostCommand::NavigateTo`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `&str` - Target page route.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_to(&mut self, route: &str) -> Result<(), PlatformError> {
        if host_navigate_to(self.get_mut_route_stack(), route) {
            self.get_mut_outbound_commands()
                .push(MiniAppHostCommand::NavigateTo(route.to_string()));
        }
        Ok(())
    }

    /// Pops `delta` entries from the navigation stack and emits `MiniAppHostCommand::NavigateBack`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    /// - `u32` - Pages to pop.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_back(&mut self, delta: u32) -> Result<(), PlatformError> {
        let steps: u32 = host_navigate_back(self.get_mut_route_stack(), delta);
        self.get_mut_outbound_commands()
            .push(MiniAppHostCommand::NavigateBack(steps));
        Ok(())
    }

    /// Returns the currently active Mini-Program route path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active route path.
    fn current_route(&self) -> &str {
        host_current_route(self.get_route_stack().as_slice(), MINIAPP_DEFAULT_ROUTE)
    }
}

/// `PlatformLifecycleBridge` implementation for `MiniAppPlatform`.
impl PlatformLifecycleBridge for MiniAppPlatform {
    /// Maps Mini-Program `onHide` into unified freeze semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized freeze events.
    fn freeze_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(MiniAppLifecycleHook::OnHide)
    }

    /// Maps Mini-Program `onShow` into unified resume semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized resume events.
    fn resume_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(MiniAppLifecycleHook::OnShow { query_uri: None })
    }

    /// Maps Mini-Program `onUnload` into unified destroy semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Mini-program platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized destroy events.
    fn destroy_surface(&mut self) -> Vec<WindowEvent> {
        self.handle_lifecycle_hook(MiniAppLifecycleHook::OnUnload)
    }
}

/// `PlatformHostAdapter` implementation for `MiniAppPlatform`.
impl PlatformHostAdapter for MiniAppPlatform {
    /// Returns `DeviceFormFactor::MiniProgram`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - `DeviceFormFactor::MiniProgram`.
    fn device_form_factor(&self) -> DeviceFormFactor {
        DeviceFormFactor::MiniProgram
    }

    /// Returns the active Mini-Program vendor identifier (`"wechat"`, `"alipay"`, `"douyin"`, etc.).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mini-program platform reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical vendor identifier.
    fn host_vendor_name(&self) -> &'static str {
        self.get_system_info().get_vendor().as_str()
    }
}

/// Unified host-channel capability and visual-equivalence queries for `MiniAppPlatform`.
impl MiniAppPlatform {
    /// Returns the truthful `HostChannelCapabilities` declared by this Mini-Program host.
    ///
    /// A `Canvas2d`-only host locks single-channel mode (`supported_channels.len() == 1`) and NEVER probes WebGL;
    /// off-device/simulated profiles ALWAYS set `simulated_profile = true` and `direct_gpu_verified_on_device = false`.
    ///
    /// # Returns
    ///
    /// - `HostChannelCapabilities` - Declared MiniApp channels, visual gate, and honesty flags.
    #[must_use]
    pub fn host_channel_capabilities(&self) -> HostChannelCapabilities {
        let simulated: bool = !cfg!(target_arch = "wasm32");
        let (channels, preferred): (Vec<HostRenderChannel>, HostRenderChannel) =
            match self.get_system_info().get_canvas_mode() {
                MiniAppCanvasMode::Canvas2d => (
                    vec![HostRenderChannel::Canvas2d],
                    HostRenderChannel::Canvas2d,
                ),
                MiniAppCanvasMode::WebGl => (
                    vec![HostRenderChannel::WebGl, HostRenderChannel::Canvas2d],
                    HostRenderChannel::WebGl,
                ),
                MiniAppCanvasMode::WebGl2 => (
                    vec![HostRenderChannel::WebGl2, HostRenderChannel::Canvas2d],
                    HostRenderChannel::WebGl2,
                ),
            };
        HostChannelCapabilities::from_host_declaration(
            self.host_vendor_name(),
            channels,
            preferred,
            HostVisualEquivalenceGate::default(),
            simulated,
            false,
        )
    }

    /// Resolves the MiniApp rendering channel under unified visual-equivalence and single-channel non-probing rules.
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

/// Static associated API wrappers on `MiniAppPlatform`.
impl MiniAppPlatform {
    /// Maps a Mini-Program `onMemoryWarning` level integer into canonical `MemoryPressure`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Vendor memory warning level (`>= 10` critical, `> 0` warning, `0` normal).
    ///
    /// # Returns
    ///
    /// - `MemoryPressure` - Normalized memory pressure severity.
    #[must_use]
    pub const fn memory_level_to_pressure(level: i32) -> MemoryPressure {
        miniapp_memory_level_to_pressure(level)
    }
}
