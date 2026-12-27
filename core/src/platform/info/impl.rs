use super::*;

/// Metadata queries for `PlatformKind`.
impl PlatformKind {
    /// Returns the canonical lowercase name of this platform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical platform name string.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::Web => PLATFORM_NAME_WEB,
            Self::Android => PLATFORM_NAME_ANDROID,
            Self::Ios => PLATFORM_NAME_IOS,
            Self::IpadOs => PLATFORM_NAME_IPADOS,
            Self::MacOs => PLATFORM_NAME_MACOS,
            Self::Windows => PLATFORM_NAME_WINDOWS,
            Self::Linux => PLATFORM_NAME_LINUX,
            Self::HarmonyOs => PLATFORM_NAME_HARMONY_OS,
            Self::Wearable => PLATFORM_NAME_WEARABLE,
            Self::MiniApp => PLATFORM_NAME_MINIAPP,
            Self::QuickApp => PLATFORM_NAME_QUICKAPP,
            Self::Terminal => PLATFORM_NAME_TERMINAL,
            Self::TerminalCli => PLATFORM_NAME_TERMINAL_CLI,
            Self::Headless => PLATFORM_NAME_HEADLESS,
        }
    }

    /// Parses a canonical platform identifier string into a `PlatformKind`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Platform identifier string (case-insensitive).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching `PlatformKind`, if recognized.
    #[must_use]
    pub fn from_str_id(name: &str) -> Option<Self> {
        let lower: String = name.trim().to_ascii_lowercase();
        match lower.as_str() {
            PLATFORM_NAME_WEB => Some(Self::Web),
            PLATFORM_NAME_ANDROID => Some(Self::Android),
            PLATFORM_NAME_IOS => Some(Self::Ios),
            PLATFORM_NAME_IPADOS => Some(Self::IpadOs),
            PLATFORM_NAME_MACOS => Some(Self::MacOs),
            PLATFORM_NAME_WINDOWS => Some(Self::Windows),
            PLATFORM_NAME_LINUX => Some(Self::Linux),
            PLATFORM_NAME_HARMONY_OS | PLATFORM_ALIAS_OHOS | PLATFORM_ALIAS_OPENHARMONY => {
                Some(Self::HarmonyOs)
            }
            PLATFORM_NAME_WEARABLE | PLATFORM_ALIAS_WATCH => Some(Self::Wearable),
            PLATFORM_NAME_MINIAPP => Some(Self::MiniApp),
            PLATFORM_NAME_QUICKAPP => Some(Self::QuickApp),
            PLATFORM_NAME_TERMINAL | PLATFORM_ALIAS_TUI => Some(Self::Terminal),
            PLATFORM_NAME_TERMINAL_CLI | PLATFORM_ALIAS_CLI => Some(Self::TerminalCli),
            PLATFORM_NAME_HEADLESS => Some(Self::Headless),
            _ => None,
        }
    }

    /// Returns the active `DeviceFormFactor` associated with this platform (`Web` dynamically classifies mobile phones, tablets, and desktop browsers).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - Device form factor.
    #[must_use]
    pub fn form_factor(&self) -> DeviceFormFactor {
        match *self {
            Self::MacOs | Self::Windows | Self::Linux => DeviceFormFactor::Desktop,
            Self::IpadOs => DeviceFormFactor::Tablet,
            Self::Ios | Self::Android | Self::HarmonyOs => DeviceFormFactor::Phone,
            Self::Wearable => DeviceFormFactor::Watch,
            Self::MiniApp | Self::QuickApp => DeviceFormFactor::MiniProgram,
            Self::Terminal | Self::TerminalCli => DeviceFormFactor::Terminal,
            Self::Web => detect_web_form_factor(),
            Self::Headless => DeviceFormFactor::Headless,
        }
    }

    /// Returns `true` when this platform targets handheld mobile, tablet, HarmonyOS, wearable, or mobile/tablet Web touch devices.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for native mobile/tablet/wearable targets and mobile/tablet Web browsers.
    #[must_use]
    pub fn is_mobile(&self) -> bool {
        match *self {
            Self::Ios | Self::IpadOs | Self::Android | Self::HarmonyOs | Self::Wearable => true,
            Self::Web => matches!(
                detect_web_form_factor(),
                DeviceFormFactor::Phone | DeviceFormFactor::Tablet | DeviceFormFactor::Watch
            ),
            _ => false,
        }
    }

    /// Classifies a Web browser host into `Phone`, `Tablet`, or desktop `Browser` from User-Agent, touch capabilities, coarse-pointer media query, and viewport short side.
    ///
    /// # Arguments
    ///
    /// - `&str` - Browser `navigator.userAgent` string.
    /// - `u32` - Browser `navigator.maxTouchPoints` count.
    /// - `bool` - Whether `matchMedia("(pointer: coarse)")` matches.
    /// - `f32` - Shorter CSS viewport dimension (`min(innerWidth, innerHeight)`).
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - Detected Web host form factor.
    #[must_use]
    pub fn classify_web_form_factor(
        user_agent: &str,
        max_touch_points: u32,
        coarse_pointer: bool,
        viewport_short_side_css: f32,
    ) -> DeviceFormFactor {
        classify_web_form_factor(
            user_agent,
            max_touch_points,
            coarse_pointer,
            viewport_short_side_css,
        )
    }

    /// Sets or clears an explicit Web host `DeviceFormFactor` override for deterministic multi-form-factor testing.
    ///
    /// # Arguments
    ///
    /// - `Option<DeviceFormFactor>` - Explicit override (`Some(Phone|Tablet|Browser)`) or `None` for automatic detection.
    pub fn set_web_form_factor_override(factor: Option<DeviceFormFactor>) {
        set_web_form_factor_override(factor);
    }

    /// Returns `true` when this platform targets native desktop workstations (`macOS`, `Windows`, or `Linux`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for macOS, Windows, and Linux desktop targets.
    #[must_use]
    pub const fn is_desktop(&self) -> bool {
        matches!(*self, Self::MacOs | Self::Windows | Self::Linux)
    }

    /// Returns `true` when this platform executes inside a browser or super-app web-like container (`Web`, `MiniApp`, or `QuickApp`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Web, MiniApp, and QuickApp targets.
    #[must_use]
    pub const fn is_web(&self) -> bool {
        matches!(*self, Self::Web | Self::MiniApp | Self::QuickApp)
    }

    /// Encodes a `PlatformKind` variant into a non-zero atomic tag (`1..=14`) for guest host platform propagation.
    ///
    /// # Arguments
    ///
    /// - `Self` - Platform kind to encode.
    ///
    /// # Returns
    ///
    /// - `u8` - Non-zero discriminant tag (`1..=14`).
    #[must_use]
    const fn to_guest_override_tag(self) -> u8 {
        match self {
            Self::Web => 1,
            Self::Android => 2,
            Self::Ios => 3,
            Self::IpadOs => 4,
            Self::MacOs => 5,
            Self::Windows => 6,
            Self::Linux => 7,
            Self::HarmonyOs => 8,
            Self::Wearable => 9,
            Self::MiniApp => 10,
            Self::QuickApp => 11,
            Self::Terminal => 12,
            Self::TerminalCli => 13,
            Self::Headless => 14,
        }
    }

    /// Decodes a non-zero atomic tag (`1..=14`) back into its `PlatformKind` variant.
    ///
    /// # Arguments
    ///
    /// - `u8` - Encoded override tag (`0` means unset).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Decoded `PlatformKind` when set.
    #[must_use]
    const fn from_guest_override_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(Self::Web),
            2 => Some(Self::Android),
            3 => Some(Self::Ios),
            4 => Some(Self::IpadOs),
            5 => Some(Self::MacOs),
            6 => Some(Self::Windows),
            7 => Some(Self::Linux),
            8 => Some(Self::HarmonyOs),
            9 => Some(Self::Wearable),
            10 => Some(Self::MiniApp),
            11 => Some(Self::QuickApp),
            12 => Some(Self::Terminal),
            13 => Some(Self::TerminalCli),
            14 => Some(Self::Headless),
            _ => None,
        }
    }

    /// Installs the active host `PlatformKind` supplied via `GuestHostInit` so `PlatformKind::current()` inside `guest-wasm` matches the real native host (`Android`, `Ios`, `MacOs`, etc.) instead of `Headless`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Real host platform kind reported by the native shell.
    pub fn set_guest_host_platform(platform: Self) {
        GUEST_HOST_PLATFORM_OVERRIDE.store(platform.to_guest_override_tag(), Ordering::Release);
    }

    /// Clears any runtime guest host platform override so `PlatformKind::current()` reverts to compile-time host detection.
    pub fn clear_guest_host_platform() {
        GUEST_HOST_PLATFORM_OVERRIDE.store(0, Ordering::Release);
    }

    /// Returns any runtime guest host platform override previously installed via `PlatformKind::set_guest_host_platform`.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Active runtime host platform override, or `None` when unset.
    #[must_use]
    pub(crate) fn guest_host_override() -> Option<Self> {
        Self::from_guest_override_tag(GUEST_HOST_PLATFORM_OVERRIDE.load(Ordering::Acquire))
    }

    /// Returns the active host `PlatformKind` (honoring any runtime `GuestHostInit` override set via `PlatformKind::set_guest_host_platform`) without requiring target `#[cfg]` code in downstream apps.
    ///
    /// # Returns
    ///
    /// - `Self` - Active host platform kind.
    #[must_use]
    pub fn current() -> Self {
        if let Some(overridden) = Self::guest_host_override() {
            return overridden;
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            Self::Web
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            Self::Headless
        }
        #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
        {
            Self::MacOs
        }
        #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
        {
            Self::Windows
        }
        #[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
        {
            Self::Linux
        }
        #[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
        {
            Self::Android
        }
        #[cfg(all(not(target_arch = "wasm32"), target_os = "ios"))]
        {
            Self::Ios
        }
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(any(
                target_os = "macos",
                target_os = "windows",
                target_os = "linux",
                target_os = "android",
                target_os = "ios"
            ))
        ))]
        {
            Self::Headless
        }
    }

    /// Returns the canonical persistent storage root descriptor label for this platform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical persistent storage root identifier.
    #[must_use]
    pub const fn storage_root_label(&self) -> &'static str {
        match *self {
            Self::MacOs => PLATFORM_STORAGE_ROOT_MACOS,
            Self::Windows => PLATFORM_STORAGE_ROOT_WINDOWS,
            Self::Linux => PLATFORM_STORAGE_ROOT_LINUX,
            Self::Ios => PLATFORM_STORAGE_ROOT_IOS,
            Self::IpadOs => PLATFORM_STORAGE_ROOT_IPADOS,
            Self::Android => PLATFORM_STORAGE_ROOT_ANDROID,
            Self::HarmonyOs => PLATFORM_STORAGE_ROOT_HARMONY,
            Self::Wearable => PLATFORM_STORAGE_ROOT_WEARABLE,
            Self::Web => PLATFORM_STORAGE_ROOT_WEB,
            Self::MiniApp => PLATFORM_STORAGE_ROOT_MINIAPP,
            Self::QuickApp => PLATFORM_STORAGE_ROOT_QUICKAPP,
            Self::Terminal => PLATFORM_STORAGE_ROOT_TERMINAL,
            Self::TerminalCli => PLATFORM_STORAGE_ROOT_TERMINAL_CLI,
            Self::Headless => PLATFORM_STORAGE_ROOT_HEADLESS,
        }
    }

    /// Returns the uniform full-fidelity per-frame physical GPU pixel budget shared identically across all platforms and viewport sizes (zero mobile or narrow-viewport downscaling).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    /// - `f32` - Active logical viewport width in device-independent pixels (retained for API compatibility; never used to downgrade quality).
    ///
    /// # Returns
    ///
    /// - `u64` - Uniform full-fidelity physical pixel budget (`PLATFORM_UNIFORM_GPU_PIXEL_BUDGET`).
    #[must_use]
    pub fn default_gpu_pixel_budget(&self, logical_width: f32) -> u64 {
        let _: &Self = self;
        let _: f32 = logical_width;
        PLATFORM_UNIFORM_GPU_PIXEL_BUDGET
    }

    /// Returns the default hardware or software `GraphicsBackend` associated with this platform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `GraphicsBackend` - Preferred graphics backend.
    #[must_use]
    pub const fn default_graphics_backend(&self) -> GraphicsBackend {
        match *self {
            Self::MacOs | Self::Ios | Self::IpadOs => GraphicsBackend::Metal,
            Self::Windows => GraphicsBackend::Direct3D12,
            Self::Linux | Self::Android | Self::HarmonyOs | Self::Wearable => {
                GraphicsBackend::Vulkan
            }
            Self::Web => GraphicsBackend::WebGpu,
            Self::MiniApp | Self::QuickApp => GraphicsBackend::WebGl2,
            Self::Terminal | Self::TerminalCli => GraphicsBackend::SoftwareCpu,
            Self::Headless => GraphicsBackend::Headless,
        }
    }

    /// Returns `true` when this platform and graphics backend execute hardware `DirectGpuScenePass` shaders (`World3d` / `OceanFluid`) natively on GPU.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    /// - `GraphicsBackend` - Active resolved graphics backend.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when hardware offscreen GPU scene passes are supported without CPU software fallback.
    #[must_use]
    pub const fn supports_direct_gpu_scene_pass(&self, backend: GraphicsBackend) -> bool {
        matches!(
            (*self, backend),
            (
                Self::MacOs | Self::Ios | Self::IpadOs,
                GraphicsBackend::Metal
            ) | (
                Self::Web | Self::MiniApp | Self::QuickApp,
                GraphicsBackend::WebGl2 | GraphicsBackend::WebGpu
            ) | (
                Self::Android | Self::Linux | Self::HarmonyOs | Self::Wearable,
                GraphicsBackend::OpenGlEs | GraphicsBackend::Vulkan
            ) | (
                Self::Windows,
                GraphicsBackend::Direct3D11 | GraphicsBackend::Direct3D12
            )
        )
    }

    /// Returns the initial display refresh rate heuristic in Hertz before live OS display polling completes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `f32` - Initial display refresh rate in Hertz clamped to `MIN_REFRESH_RATE_HZ..=MAX_REFRESH_RATE_HZ`.
    #[must_use]
    pub const fn default_refresh_rate_hz(&self) -> f32 {
        match *self {
            Self::MacOs
            | Self::Ios
            | Self::IpadOs
            | Self::Android
            | Self::Windows
            | Self::Linux
            | Self::HarmonyOs
            | Self::Web => HIGH_REFRESH_DEFAULT_HZ,
            Self::Wearable
            | Self::MiniApp
            | Self::QuickApp
            | Self::Terminal
            | Self::TerminalCli
            | Self::Headless => FALLBACK_REFRESH_RATE_HZ,
        }
    }

    /// Returns true for mobile or tablet touch-first platforms (`Android`, `Ios`, `IpadOs`, `HarmonyOs`, and mobile/tablet `Web` browsers).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - True for mobile/tablet targets.
    #[must_use]
    pub fn is_mobile_or_tablet(&self) -> bool {
        match *self {
            Self::Android | Self::Ios | Self::IpadOs | Self::HarmonyOs => true,
            Self::Web => matches!(
                detect_web_form_factor(),
                DeviceFormFactor::Phone | DeviceFormFactor::Tablet
            ),
            _ => false,
        }
    }

    /// Returns true when this platform renders to an interactive terminal or CLI stream.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - True for `Terminal` or `TerminalCli`.
    #[must_use]
    pub const fn is_terminal(&self) -> bool {
        matches!(*self, Self::Terminal | Self::TerminalCli)
    }

    /// Returns true when this platform targets smartwatches or wrist wearables.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - True for `Wearable`.
    #[must_use]
    pub const fn is_wearable(&self) -> bool {
        matches!(*self, Self::Wearable)
    }

    /// Returns true when this platform runs inside a Mini-Program or QuickApp container.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - True for `MiniApp` or `QuickApp`.
    #[must_use]
    pub const fn is_mini_container(&self) -> bool {
        matches!(*self, Self::MiniApp | Self::QuickApp)
    }

    /// Returns true when this platform targets HarmonyOS / OpenHarmony.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - True for `HarmonyOs`.
    #[must_use]
    pub const fn is_harmony(&self) -> bool {
        matches!(*self, Self::HarmonyOs)
    }

    /// Returns the list of all 7 classic desktop, mobile, and web targets supported by euv.
    ///
    /// # Returns
    ///
    /// - `[Self; 7]` - Array containing Web, Android, iOS, iPadOS, macOS, Windows, and Linux.
    #[must_use]
    pub const fn all_targets() -> [Self; 7] {
        [
            Self::Web,
            Self::Android,
            Self::Ios,
            Self::IpadOs,
            Self::MacOs,
            Self::Windows,
            Self::Linux,
        ]
    }

    /// Returns the complete list of all 13 production execution targets across Desktop, Mobile, HarmonyOS, Wearables, Mini-Programs, QuickApps, and Terminal.
    ///
    /// # Returns
    ///
    /// - `[Self; 13]` - Complete production platform target list.
    #[must_use]
    pub const fn all_supported_targets() -> [Self; 13] {
        [
            Self::Web,
            Self::Android,
            Self::Ios,
            Self::IpadOs,
            Self::MacOs,
            Self::Windows,
            Self::Linux,
            Self::HarmonyOs,
            Self::Wearable,
            Self::MiniApp,
            Self::QuickApp,
            Self::Terminal,
            Self::TerminalCli,
        ]
    }
}

/// Capability matrix factory for `PlatformCapabilities`.
impl PlatformCapabilities {
    /// Returns the canonical capability matrix for `platform`.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target platform.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized platform capabilities.
    #[must_use]
    pub fn for_platform(platform: PlatformKind) -> Self {
        match platform {
            PlatformKind::MacOs => Self {
                multi_window: true,
                hover_pointer: true,
                touch: false,
                stylus: false,
                hardware_keyboard: true,
                safe_area_insets: false,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: false,
                system_tray: true,
                biometrics: true,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::Windows => Self {
                multi_window: true,
                hover_pointer: true,
                touch: false,
                stylus: false,
                hardware_keyboard: true,
                safe_area_insets: false,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: false,
                system_tray: true,
                biometrics: true,
                haptics: false,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::Linux => Self {
                multi_window: true,
                hover_pointer: true,
                touch: false,
                stylus: false,
                hardware_keyboard: true,
                safe_area_insets: false,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: false,
                system_tray: true,
                biometrics: false,
                haptics: false,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::IpadOs => Self {
                multi_window: true,
                hover_pointer: true,
                touch: true,
                stylus: true,
                hardware_keyboard: true,
                safe_area_insets: true,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: true,
                system_tray: false,
                biometrics: true,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::Ios => Self {
                multi_window: false,
                hover_pointer: false,
                touch: true,
                stylus: true,
                hardware_keyboard: false,
                safe_area_insets: true,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: true,
                live_activities: true,
                system_tray: false,
                biometrics: true,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: true,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::Android => Self {
                multi_window: false,
                hover_pointer: false,
                touch: true,
                stylus: true,
                hardware_keyboard: false,
                safe_area_insets: true,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: true,
                system_tray: false,
                biometrics: true,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: true,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::HarmonyOs => Self {
                multi_window: true,
                hover_pointer: true,
                touch: true,
                stylus: true,
                hardware_keyboard: true,
                safe_area_insets: true,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: true,
                system_tray: false,
                biometrics: true,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: true,
                always_on_display: true,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: true,
                local_storage: true,
            },
            PlatformKind::Wearable => Self {
                multi_window: false,
                hover_pointer: false,
                touch: true,
                stylus: false,
                hardware_keyboard: false,
                safe_area_insets: true,
                hardware_gpu: true,
                software_blit: true,
                clipboard: false,
                ime: true,
                dynamic_island: false,
                live_activities: true,
                system_tray: false,
                biometrics: false,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: true,
                always_on_display: true,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::MiniApp => Self {
                multi_window: false,
                hover_pointer: false,
                touch: true,
                stylus: false,
                hardware_keyboard: false,
                safe_area_insets: true,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: false,
                system_tray: false,
                biometrics: false,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: true,
                terminal_cells: false,
                distributed_continuation: true,
                local_storage: true,
            },
            PlatformKind::QuickApp => Self {
                multi_window: false,
                hover_pointer: false,
                touch: true,
                stylus: false,
                hardware_keyboard: false,
                safe_area_insets: true,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: false,
                system_tray: false,
                biometrics: false,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: true,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::Web => Self {
                multi_window: false,
                hover_pointer: true,
                touch: true,
                stylus: true,
                hardware_keyboard: true,
                safe_area_insets: true,
                hardware_gpu: true,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: false,
                system_tray: false,
                biometrics: true,
                haptics: true,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
            PlatformKind::Terminal => Self {
                multi_window: false,
                hover_pointer: true,
                touch: false,
                stylus: false,
                hardware_keyboard: true,
                safe_area_insets: false,
                hardware_gpu: false,
                software_blit: false,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: false,
                system_tray: false,
                biometrics: false,
                haptics: false,
                protocol_handler: false,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: false,
                terminal_cells: true,
                distributed_continuation: false,
                local_storage: false,
            },
            PlatformKind::TerminalCli => Self {
                multi_window: false,
                hover_pointer: false,
                touch: false,
                stylus: false,
                hardware_keyboard: false,
                safe_area_insets: false,
                hardware_gpu: false,
                software_blit: false,
                clipboard: false,
                ime: false,
                dynamic_island: false,
                live_activities: false,
                system_tray: false,
                biometrics: false,
                haptics: false,
                protocol_handler: false,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: false,
                terminal_cells: true,
                distributed_continuation: false,
                local_storage: false,
            },
            PlatformKind::Headless => Self {
                multi_window: true,
                hover_pointer: true,
                touch: true,
                stylus: false,
                hardware_keyboard: true,
                safe_area_insets: true,
                hardware_gpu: false,
                software_blit: true,
                clipboard: true,
                ime: true,
                dynamic_island: false,
                live_activities: false,
                system_tray: true,
                biometrics: false,
                haptics: false,
                protocol_handler: true,
                accessibility_bridge: true,
                rotary_input: false,
                always_on_display: false,
                capsule_chrome: false,
                terminal_cells: false,
                distributed_continuation: false,
                local_storage: true,
            },
        }
    }
}

/// Public accessors for `DisplayModeInfo`.
impl DisplayModeInfo {
    /// Returns the OS mode identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display mode info.
    ///
    /// # Returns
    ///
    /// - `i32` - Mode identifier.
    #[must_use]
    pub fn mode_id(&self) -> i32 {
        self.get_mode_id()
    }

    /// Returns the physical resolution `(width, height)` in pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display mode info.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Physical width and height.
    #[must_use]
    pub fn physical_size(&self) -> (u32, u32) {
        (self.get_physical_width(), self.get_physical_height())
    }

    /// Returns the hardware refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display mode info.
    ///
    /// # Returns
    ///
    /// - `f32` - Refresh rate in Hertz.
    #[must_use]
    pub fn refresh_rate_hz(&self) -> f32 {
        self.get_refresh_rate_hz()
    }
}

/// Public accessors for `FramePacingConfig`.
impl FramePacingConfig {
    /// Returns the minimum adaptive refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame pacing config.
    ///
    /// # Returns
    ///
    /// - `f32` - Minimum refresh rate in Hertz.
    #[must_use]
    pub fn min_hz(&self) -> f32 {
        self.get_min_hz()
    }

    /// Returns the maximum adaptive refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame pacing config.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum refresh rate in Hertz.
    #[must_use]
    pub fn max_hz(&self) -> f32 {
        self.get_max_hz()
    }

    /// Returns the preferred target refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame pacing config.
    ///
    /// # Returns
    ///
    /// - `f32` - Preferred refresh rate in Hertz.
    #[must_use]
    pub fn preferred_hz(&self) -> f32 {
        self.get_preferred_hz()
    }

    /// Returns the target frame interval in seconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame pacing config.
    ///
    /// # Returns
    ///
    /// - `f32` - Frame duration in seconds.
    #[must_use]
    pub fn frame_interval_secs(&self) -> f32 {
        self.get_frame_interval_secs()
    }

    /// Returns the target frame interval in nanoseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame pacing config.
    ///
    /// # Returns
    ///
    /// - `u64` - Frame duration in nanoseconds.
    #[must_use]
    pub fn frame_interval_nanos(&self) -> u64 {
        self.get_frame_interval_nanos()
    }
}

/// Multi-touch pointer lifecycle tracking and cancellation helpers for `TouchPointerTracker`.
impl TouchPointerTracker {
    /// Returns the currently active mapped pointer identifiers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tracker reference.
    ///
    /// # Returns
    ///
    /// - `&[u64]` - Slice of active pointer IDs.
    #[must_use]
    pub fn active_ids(&self) -> &[u64] {
        self.get_active_pointers().as_slice()
    }

    /// Returns the count of currently active touch pointers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tracker reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Active pointer count.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.get_active_pointers().len()
    }

    /// Maps an Android `MotionEvent` raw pointer ID (`>= 0`) to a non-zero `euv` pointer identifier (`>= 1`).
    ///
    /// # Arguments
    ///
    /// - `i32` - Android pointer identifier.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero mapped pointer identifier.
    #[must_use]
    pub fn map_android_pointer_id(raw_id: i32) -> u64 {
        (raw_id.max(0) as u64).saturating_add(1)
    }

    /// Inserts `pointer_id` into the active contact set if not already present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker.
    /// - `u64` - Mapped pointer identifier.
    fn track_pointer(&mut self, pointer_id: u64) {
        if pointer_id != 0 && !self.get_active_pointers().contains(&pointer_id) {
            self.get_mut_active_pointers().push(pointer_id);
        }
    }

    /// Removes `pointer_id` from the active contact set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker.
    /// - `u64` - Mapped pointer identifier.
    fn untrack_pointer(&mut self, pointer_id: u64) {
        self.get_mut_active_pointers()
            .retain(|id: &u64| *id != pointer_id);
    }

    /// Translates an Android `MotionEvent` (`action_masked`, `action_index`, `pointers`) into normalized `WindowEvent`s.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker.
    /// - `WindowId` - Target window handle.
    /// - `i32` - Masked Android motion action (`ACTION_DOWN`, `ACTION_POINTER_DOWN`, `ACTION_MOVE`, `ACTION_POINTER_UP`, `ACTION_UP`, `ACTION_CANCEL`).
    /// - `usize` - Pointer index reported by `MotionEvent.getActionIndex()`.
    /// - `&[(i32, f32, f32)]` - Active pointer tuples `(raw_pointer_id, logical_x, logical_y)` in index order.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered events to dispatch to `App`.
    pub fn handle_android_motion(
        &mut self,
        wid: WindowId,
        action_masked: i32,
        action_index: usize,
        pointers: &[(i32, f32, f32)],
    ) -> Vec<WindowEvent> {
        let mut events: Vec<WindowEvent> = Vec::new();
        match action_masked {
            ANDROID_ACTION_DOWN => {
                if !self.get_active_pointers().is_empty() {
                    let stale: Vec<u64> = take(self.get_mut_active_pointers());
                    for id in stale.into_iter() {
                        events.push(WindowEvent::PointerCancel(wid, id));
                    }
                    events.push(WindowEvent::PointerCancel(wid, 0));
                }
                if let Some(&(raw_id, pos_x, pos_y)) = pointers.get(action_index) {
                    let pid: u64 = Self::map_android_pointer_id(raw_id);
                    self.track_pointer(pid);
                    events.push(WindowEvent::PointerDown(
                        wid,
                        PointerEvent::touch(pid, pos_x, pos_y),
                    ));
                }
            }
            ANDROID_ACTION_POINTER_DOWN => {
                if let Some(&(raw_id, coord_x, coord_y)) = pointers.get(action_index) {
                    let pid: u64 = Self::map_android_pointer_id(raw_id);
                    self.track_pointer(pid);
                    events.push(WindowEvent::PointerDown(
                        wid,
                        PointerEvent::touch(pid, coord_x, coord_y),
                    ));
                }
            }
            ANDROID_ACTION_MOVE => {
                for &(raw_id, sample_x, sample_y) in pointers.iter() {
                    let pid: u64 = Self::map_android_pointer_id(raw_id);
                    self.track_pointer(pid);
                    events.push(WindowEvent::PointerMove(
                        wid,
                        PointerEvent::touch(pid, sample_x, sample_y),
                    ));
                }
            }
            ANDROID_ACTION_POINTER_UP => {
                if let Some(&(raw_id, value_x, value_y)) = pointers.get(action_index) {
                    let pid: u64 = Self::map_android_pointer_id(raw_id);
                    self.untrack_pointer(pid);
                    events.push(WindowEvent::PointerUp(
                        wid,
                        PointerEvent::touch(pid, value_x, value_y),
                    ));
                }
            }
            ANDROID_ACTION_UP => {
                if let Some(&(raw_id, pos_x_primary, pos_y_primary)) = pointers.get(action_index) {
                    let pid: u64 = Self::map_android_pointer_id(raw_id);
                    self.untrack_pointer(pid);
                    events.push(WindowEvent::PointerUp(
                        wid,
                        PointerEvent::touch(pid, pos_x_primary, pos_y_primary),
                    ));
                }
                self.get_mut_active_pointers().clear();
            }
            ANDROID_ACTION_CANCEL => {
                let stale: Vec<u64> = take(self.get_mut_active_pointers());
                for id in stale.into_iter() {
                    events.push(WindowEvent::PointerCancel(wid, id));
                }
                events.push(WindowEvent::PointerCancel(wid, 0));
            }
            _ => {}
        }
        events
    }

    /// Records iOS `touchesBegan` contacts and produces corresponding `PointerDown` events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker.
    /// - `WindowId` - Target window handle.
    /// - `&[(u64, f32, f32)]` - Touch tuples `(pointer_id, logical_x, logical_y)`.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - `PointerDown` events.
    pub fn handle_ios_touches_began(
        &mut self,
        wid: WindowId,
        touches: &[(u64, f32, f32)],
    ) -> Vec<WindowEvent> {
        let mut events: Vec<WindowEvent> = Vec::with_capacity(touches.len());
        for &(raw_id, pos_x, pos_y) in touches.iter() {
            let pid: u64 = raw_id.max(1);
            self.track_pointer(pid);
            events.push(WindowEvent::PointerDown(
                wid,
                PointerEvent::touch(pid, pos_x, pos_y),
            ));
        }
        events
    }

    /// Handles iOS `touchesCancelled`, emitting `PointerCancel` for every cancelled and stale contact.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker.
    /// - `WindowId` - Target window handle.
    /// - `&[u64]` - Cancelled touch pointer identifiers.
    /// - `&[u64]` - Remaining active touch pointer identifiers from `UIEvent.allTouches`.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered `PointerCancel` events.
    pub fn handle_ios_touches_cancelled(
        &mut self,
        wid: WindowId,
        cancelled_ids: &[u64],
        remaining_live_ids: &[u64],
    ) -> Vec<WindowEvent> {
        let mut events: Vec<WindowEvent> = Vec::new();
        for &raw_id in cancelled_ids.iter() {
            let pid: u64 = raw_id.max(1);
            self.untrack_pointer(pid);
            events.push(WindowEvent::PointerCancel(wid, pid));
        }
        let stale: Vec<u64> = self
            .get_active_pointers()
            .iter()
            .copied()
            .filter(|id: &u64| !remaining_live_ids.contains(id))
            .collect();
        for id in stale.into_iter() {
            self.untrack_pointer(id);
            events.push(WindowEvent::PointerCancel(wid, id));
        }
        if self.get_active_pointers().is_empty() {
            events.push(WindowEvent::PointerCancel(wid, 0));
        }
        events
    }

    /// Cancels all active touches on focus loss, pause, or window detachment so input never wedges.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker.
    /// - `WindowId` - Target window handle.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Per-pointer and global `PointerCancel` events (empty if no contacts were active).
    pub fn cancel_all_on_focus_loss(&mut self, wid: WindowId) -> Vec<WindowEvent> {
        let active: Vec<u64> = take(self.get_mut_active_pointers());
        if active.is_empty() {
            return Vec::new();
        }
        let mut events: Vec<WindowEvent> = Vec::with_capacity(active.len().saturating_add(1));
        for id in active.into_iter() {
            events.push(WindowEvent::PointerCancel(wid, id));
        }
        events.push(WindowEvent::PointerCancel(wid, 0));
        events
    }
}

/// Generation-stamped same-process session lifecycle helpers for `MobileSessionLifecycle`.
impl MobileSessionLifecycle {
    /// Registers a new host activity or scene session, resetting transient flags and returning its monotonic generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    /// - `u64` - Unique identifier of the newly created host activity or scene.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic session generation assigned to `owner_id`.
    pub fn begin_session(&mut self, owner_id: u64) -> u64 {
        let next_gen: u64 = self.get_session_generation().wrapping_add(1).max(1);
        self.set_session_generation(next_gen);
        self.set_active_owner_id(owner_id);
        self.set_surface_attached(false);
        self.set_loop_running(false);
        self.set_app_running(true);
        self.set_background_frozen(false);
        self.set_terminated(false);
        self.get_mut_touch_tracker()
            .get_mut_active_pointers()
            .clear();
        next_gen
    }

    /// Re-claims bridge ownership when `owner_id` resumes and is either the latest session or the previous owner cleared.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    /// - `u64` - Resuming host activity or scene identifier.
    /// - `u64` - Generation originally assigned to `owner_id`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `owner_id` holds active bridge ownership after the call.
    pub fn activate_session(&mut self, owner_id: u64, session_gen: u64) -> bool {
        let cur_gen: u64 = self.get_session_generation();
        if session_gen >= cur_gen || self.get_active_owner_id() == 0 {
            if session_gen > cur_gen {
                self.set_session_generation(session_gen);
            }
            self.set_active_owner_id(owner_id);
            return true;
        }
        self.get_active_owner_id() == owner_id && cur_gen == session_gen
    }

    /// Ends `owner_id`'s session only when `(owner_id, session_gen)` still owns the bridge, preventing delayed teardown races.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    /// - `u64` - Destroying host activity or scene identifier.
    /// - `u64` - Generation originally assigned to `owner_id`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when ownership belonged to `owner_id` and was cleared; `false` when a newer session already replaced it.
    pub fn end_session(&mut self, owner_id: u64, session_gen: u64) -> bool {
        if self.get_active_owner_id() != owner_id || self.get_session_generation() != session_gen {
            return false;
        }
        self.set_active_owner_id(0);
        self.set_surface_attached(false);
        self.set_loop_running(false);
        self.set_app_running(false);
        self.set_terminated(true);
        self.get_mut_touch_tracker()
            .get_mut_active_pointers()
            .clear();
        true
    }

    /// Returns `true` when `(owner_id, session_gen)` is currently the authoritative foreground bridge owner.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle coordinator reference.
    /// - `u64` - Host activity or scene identifier.
    /// - `u64` - Generation assigned to `owner_id`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `owner_id` matches the active generation and owner.
    #[must_use]
    pub fn is_active_owner(&self, owner_id: u64, session_gen: u64) -> bool {
        owner_id != 0
            && self.get_active_owner_id() == owner_id
            && self.get_session_generation() == session_gen
    }

    /// Returns the current monotonic session generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle coordinator reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Current session generation.
    #[must_use]
    pub fn active_session_generation(&self) -> u64 {
        self.get_session_generation()
    }

    /// Returns the currently active bridge owner identifier (`0` when no activity or scene is active).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle coordinator reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Active host owner identifier.
    #[must_use]
    pub fn active_owner_id(&self) -> u64 {
        self.get_active_owner_id()
    }

    /// Returns the current VSync loop generation counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle coordinator reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Active VSync callback generation.
    #[must_use]
    pub fn loop_generation(&self) -> u64 {
        self.get_loop_generation()
    }

    /// Returns whether the VSync render loop is currently active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle coordinator reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the VSync frame pump is running.
    #[must_use]
    pub fn is_loop_running(&self) -> bool {
        self.get_loop_running()
    }

    /// Returns whether a native rendering surface is currently attached.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle coordinator reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the native surface is valid and bound.
    #[must_use]
    pub fn is_surface_attached(&self) -> bool {
        self.get_surface_attached()
    }

    /// Returns `true` when an existing activity resumed after `Terminate` or exit request and must recreate its native `App` handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle coordinator reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the native handle is no longer running or was terminated.
    #[must_use]
    pub fn should_recreate_handle(&self) -> bool {
        self.get_terminated() || !self.get_app_running()
    }

    /// Marks the active session's surface attached and recreates the live running state if needed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    pub fn on_surface_created(&mut self) {
        self.set_surface_attached(true);
        if self.should_recreate_handle() {
            self.set_app_running(true);
            self.set_terminated(false);
            self.set_background_frozen(false);
        }
    }

    /// Marks the active surface detached and emits `PointerCancel` events for any active contacts.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    /// - `WindowId` - Window whose surface detached.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Cancellation events for any dangling touch contacts.
    pub fn on_surface_destroyed(&mut self, wid: WindowId) -> Vec<WindowEvent> {
        self.set_surface_attached(false);
        self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid)
    }

    /// Transitions the active session to resumed foreground state and returns the unique VSync loop generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique VSync loop generation preventing duplicate frame callbacks.
    pub fn on_resume(&mut self) -> u64 {
        self.set_background_frozen(false);
        if self.should_recreate_handle() {
            self.set_app_running(true);
            self.set_terminated(false);
        }
        let next_loop: u64 = self.get_loop_generation().wrapping_add(1).max(1);
        self.set_loop_generation(next_loop);
        self.set_loop_running(true);
        next_loop
    }

    /// Pauses the active VSync loop, advances the loop generation to invalidate in-flight callbacks, and cancels active touches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    /// - `WindowId` - Target window handle.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Cancellation events for any active touch contacts.
    pub fn on_pause(&mut self, wid: WindowId) -> Vec<WindowEvent> {
        self.set_loop_running(false);
        let next_loop: u64 = self.get_loop_generation().wrapping_add(1).max(1);
        self.set_loop_generation(next_loop);
        self.get_mut_touch_tracker().cancel_all_on_focus_loss(wid)
    }

    /// Marks the active session background-frozen with the VSync loop halted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    pub fn on_background(&mut self) {
        self.set_background_frozen(true);
        self.set_loop_running(false);
    }

    /// Records a double-back exit request or OS termination so subsequent re-entry recreates a fresh native handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    pub fn on_terminate(&mut self) {
        self.set_app_running(false);
        self.set_terminated(true);
        self.set_loop_running(false);
    }

    /// Returns an immutable reference to the session's `TouchPointerTracker`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle coordinator reference.
    ///
    /// # Returns
    ///
    /// - `&TouchPointerTracker` - Active touch tracker.
    #[must_use]
    pub fn touch_tracker(&self) -> &TouchPointerTracker {
        self.get_touch_tracker()
    }

    /// Returns a mutable reference to the session's `TouchPointerTracker`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle coordinator.
    ///
    /// # Returns
    ///
    /// - `&mut TouchPointerTracker` - Mutable touch tracker.
    pub fn touch_tracker_mut(&mut self) -> &mut TouchPointerTracker {
        self.get_mut_touch_tracker()
    }
}

/// Static associated API wrappers on `PlatformCapabilities`.
impl PlatformCapabilities {
    /// Sanitizes browser-reported `env(safe-area-inset-*)` values against live display mode and viewport geometry so normal mobile browser tabs whose toolbar/status bar already sits above the `<canvas>` never create a blank top gap while preserving real notch, Dynamic Island, side-cutout, and home-indicator protection.
    ///
    /// # Arguments
    ///
    /// - `SafeAreaInsets` - Raw CSS safe-area insets reported by the browser.
    /// - `bool` - `true` when running in PWA `standalone`/`fullscreen`/`minimal-ui` or DOM Fullscreen mode.
    /// - `f32` - Effective large/layout CSS viewport height in logical pixels (`max(100lvh, clientHeight, innerHeight)`).
    /// - `f32` - Orientation-aligned physical `window.screen` CSS axis height (`0.0` when unavailable).
    /// - `f32` - Active `<canvas>` top offset in CSS pixels (`getBoundingClientRect().top.max(0.0)`).
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Effective safe-area insets reflecting actual obstructions over the `<canvas>`.
    #[must_use]
    pub fn sanitize_web_safe_area_insets(
        raw: SafeAreaInsets,
        is_standalone_or_fullscreen: bool,
        viewport_height: f32,
        screen_axis_height: f32,
        canvas_top_offset: f32,
    ) -> SafeAreaInsets {
        sanitize_web_safe_area_insets(
            raw,
            is_standalone_or_fullscreen,
            viewport_height,
            screen_axis_height,
            canvas_top_offset,
        )
    }
}

/// Extended static associated API wrappers on `PlatformCapabilities`.
impl PlatformCapabilities {
    /// Selects the highest-refresh `DisplayModeInfo` matching `current`'s physical resolution without imposing a 60Hz cap.
    ///
    /// # Arguments
    ///
    /// - `DisplayModeInfo` - Currently active hardware display mode.
    /// - `&[DisplayModeInfo]` - All display modes reported by the OS (`Display.getSupportedModes()`).
    ///
    /// # Returns
    ///
    /// - `DisplayModeInfo` - Preferred mode carrying the highest refresh rate at the native resolution.
    #[must_use]
    pub fn select_highest_refresh_mode(
        current: DisplayModeInfo,
        supported: &[DisplayModeInfo],
    ) -> DisplayModeInfo {
        select_highest_refresh_mode(current, supported)
    }

    /// Resolves safe-area insets in logical dp, guaranteeing cold-start and Atomic Island / Dynamic Island clearance when not fullscreen.
    ///
    /// # Arguments
    ///
    /// - `SafeAreaInsets` - Live visible window insets reported by the OS.
    /// - `SafeAreaInsets` - Visibility-ignoring system bar and cutout insets (`getInsetsIgnoringVisibility`).
    /// - `f32` - Maximum top cutout / island bounding-rect bottom edge in logical dp.
    /// - `f32` - Cold-start fallback status-bar height in logical dp (`status_bar_height` dimen or `statusBarFrame`).
    /// - `bool` - Whether true edge-to-edge immersive fullscreen mode is currently active.
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Sanitized safe-area insets (`0` on all edges in fullscreen; cleared top/cutout otherwise).
    #[must_use]
    pub fn resolve_mobile_safe_area(
        visible: SafeAreaInsets,
        ignoring_visibility: SafeAreaInsets,
        cutout_bounding_top_dp: f32,
        fallback_status_bar_dp: f32,
        immersive_fullscreen: bool,
    ) -> SafeAreaInsets {
        resolve_mobile_safe_area(
            visible,
            ignoring_visibility,
            cutout_bounding_top_dp,
            fallback_status_bar_dp,
            immersive_fullscreen,
        )
    }

    /// Converts raw Android physical-pixel window insets, cutout rects, and status-bar fallback into logical `SafeAreaInsets`.
    ///
    /// # Arguments
    ///
    /// - `[i32; 4]` - Visible insets `[top, right, bottom, left]` in physical pixels.
    /// - `[i32; 4]` - Ignoring-visibility insets `[top, right, bottom, left]` in physical pixels.
    /// - `i32` - Maximum top display-cutout / Atomic Island bounding-rect bottom edge in physical pixels.
    /// - `i32` - Fallback Android `status_bar_height` system dimen in physical pixels.
    /// - `f32` - Active display density scale (`displayMetrics.density`).
    /// - `bool` - Whether immersive fullscreen mode is active.
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Resolved logical-dp safe-area insets.
    #[must_use]
    pub fn resolve_safe_area_from_px(
        visible_px: [i32; 4],
        ignoring_visibility_px: [i32; 4],
        cutout_max_bottom_px: i32,
        fallback_status_bar_px: i32,
        density: f32,
        immersive_fullscreen: bool,
    ) -> SafeAreaInsets {
        resolve_safe_area_from_px(
            visible_px,
            ignoring_visibility_px,
            cutout_max_bottom_px,
            fallback_status_bar_px,
            density,
            immersive_fullscreen,
        )
    }

    /// Parses a single browser CSS safe-area pixel length (e.g. `"0px"`, `"47px"`, `"59.5px"`) into logical pixels without ever fabricating a non-zero fallback.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw CSS computed property value string from `getComputedStyle`.
    ///
    /// # Returns
    ///
    /// - `f32` - Exact finite inset in logical CSS pixels (`0.0` when unset, `"0px"`, unexpanded `env(...)`, negative, or non-finite).
    #[must_use]
    pub fn parse_css_safe_area_px(raw: &str) -> f32 {
        parse_css_safe_area_px(raw)
    }

    /// Parses four browser CSS `env(safe-area-inset-*)` computed strings into `SafeAreaInsets`, returning strictly `0.0` for any edge without a real inset.
    ///
    /// # Arguments
    ///
    /// - `&str` - Computed top safe-area inset CSS string.
    /// - `&str` - Computed right safe-area inset CSS string.
    /// - `&str` - Computed bottom safe-area inset CSS string.
    /// - `&str` - Computed left safe-area inset CSS string.
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Sanitized browser safe-area insets.
    #[must_use]
    pub fn parse_web_safe_area_css(
        top: &str,
        right: &str,
        bottom: &str,
        left: &str,
    ) -> SafeAreaInsets {
        parse_web_safe_area_css(top, right, bottom, left)
    }
}
