/// Canonical name string for Web platform.
pub const PLATFORM_NAME_WEB: &str = "web";

/// Canonical name string for Android native platform.
pub const PLATFORM_NAME_ANDROID: &str = "android";

/// Canonical name string for iOS native platform.
pub const PLATFORM_NAME_IOS: &str = "ios";

/// Canonical name string for iPadOS native platform.
pub const PLATFORM_NAME_IPADOS: &str = "ipados";

/// Canonical name string for macOS native platform.
pub const PLATFORM_NAME_MACOS: &str = "macos";

/// Canonical name string for Windows native platform.
pub const PLATFORM_NAME_WINDOWS: &str = "windows";

/// Canonical name string for Linux native platform.
pub const PLATFORM_NAME_LINUX: &str = "linux";

/// Canonical name string for Headless offscreen platform.
pub const PLATFORM_NAME_HEADLESS: &str = "headless";

/// Canonical name string for interactive PTY Terminal TUI platform.
pub const PLATFORM_NAME_TERMINAL: &str = "terminal";

/// Canonical name string for non-interactive static/pipe CLI platform.
pub const PLATFORM_NAME_TERMINAL_CLI: &str = "terminal-cli";

/// Canonical name string for Smartwatch / Wearable platforms.
pub const PLATFORM_NAME_WEARABLE: &str = "wearable";

/// Canonical name string for HarmonyOS / OpenHarmony platforms.
pub const PLATFORM_NAME_HARMONY_OS: &str = "harmonyos";

/// Canonical name string for Mini-Program host platforms.
pub const PLATFORM_NAME_MINIAPP: &str = "miniapp";

/// Canonical name string for QuickApp host platforms.
pub const PLATFORM_NAME_QUICKAPP: &str = "quickapp";

/// Minimum supported display refresh rate in Hertz.
pub const MIN_REFRESH_RATE_HZ: f32 = 24.0;

/// Maximum supported display refresh rate in Hertz (supports 240Hz / 360Hz / 480Hz / 540Hz+ hardware displays).
pub const MAX_REFRESH_RATE_HZ: f32 = 1000.0;

/// Fallback display refresh rate in Hertz when the OS reports unknown.
pub const FALLBACK_REFRESH_RATE_HZ: f32 = 60.0;

/// Default high-refresh initialization rate in Hertz for GPU-capable platforms prior to live display query.
pub const HIGH_REFRESH_DEFAULT_HZ: f32 = 120.0;

/// Minimum preferred ProMotion active refresh floor in Hertz on 120Hz+ displays.
pub const PRO_MOTION_MIN_ACTIVE_HZ: f32 = 80.0;

/// Uniform full-fidelity per-frame physical GPU pixel budget (`3840x2160` 4K class) shared identically across all desktop, mobile, wearable, and web platforms.
pub const PLATFORM_UNIFORM_GPU_PIXEL_BUDGET: u64 = 8_294_400;

/// Android `MotionEvent.ACTION_DOWN` masked action constant.
pub const ANDROID_ACTION_DOWN: i32 = 0;

/// Android `MotionEvent.ACTION_UP` masked action constant.
pub const ANDROID_ACTION_UP: i32 = 1;

/// Android `MotionEvent.ACTION_MOVE` masked action constant.
pub const ANDROID_ACTION_MOVE: i32 = 2;

/// Android `MotionEvent.ACTION_CANCEL` masked action constant.
pub const ANDROID_ACTION_CANCEL: i32 = 3;

/// Android `MotionEvent.ACTION_POINTER_DOWN` masked action constant.
pub const ANDROID_ACTION_POINTER_DOWN: i32 = 5;

/// Android `MotionEvent.ACTION_POINTER_UP` masked action constant.
pub const ANDROID_ACTION_POINTER_UP: i32 = 6;

/// Native action argument enabling OS immersive fullscreen mode.
pub const FULLSCREEN_ACTION_ON: &str = "on";

/// Native action argument exiting OS immersive fullscreen mode.
pub const FULLSCREEN_ACTION_OFF: &str = "off";

/// Short alias accepted by `PlatformKind::from_str_id` for HarmonyOS / OpenHarmony.
pub(crate) const PLATFORM_ALIAS_OHOS: &str = "ohos";

/// Short alias accepted by `PlatformKind::from_str_id` for OpenHarmony.
pub(crate) const PLATFORM_ALIAS_OPENHARMONY: &str = "openharmony";

/// Short alias accepted by `PlatformKind::from_str_id` for Wearables / Smartwatches.
pub(crate) const PLATFORM_ALIAS_WATCH: &str = "watch";

/// Short alias accepted by `PlatformKind::from_str_id` for interactive Terminal TUI.
pub(crate) const PLATFORM_ALIAS_TUI: &str = "tui";

/// Short alias accepted by `PlatformKind::from_str_id` for static/pipe Terminal CLI.
pub(crate) const PLATFORM_ALIAS_CLI: &str = "cli";

/// CSS pixel unit suffix accepted by `parse_css_safe_area_px`.
pub(crate) const CSS_SAFE_AREA_PX_SUFFIX: &str = "px";

/// Unexpanded CSS `env(...)` function prefix rejected by `parse_css_safe_area_px`.
pub(crate) const CSS_SAFE_AREA_FUNC_ENV: &str = "env(";

/// Unexpanded CSS `var(...)` function prefix rejected by `parse_css_safe_area_px`.
pub(crate) const CSS_SAFE_AREA_FUNC_VAR: &str = "var(";

/// Unexpanded CSS `calc(...)` function prefix rejected by `parse_css_safe_area_px`.
pub(crate) const CSS_SAFE_AREA_FUNC_CALC: &str = "calc(";

/// Maximum plausible logical CSS pixel inset accepted from a browser safe-area probe.
pub(crate) const CSS_SAFE_AREA_MAX_DP: f32 = 256.0;

/// Canonical persistent storage root label for macOS hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_MACOS: &str = "macos-app-support";

/// Canonical persistent storage root label for Windows hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_WINDOWS: &str = "windows-appdata";

/// Canonical persistent storage root label for Linux hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_LINUX: &str = "linux-xdg-data";

/// Canonical persistent storage root label for iOS hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_IOS: &str = "ios-sandbox";

/// Canonical persistent storage root label for iPadOS hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_IPADOS: &str = "ipados-sandbox";

/// Canonical persistent storage root label for Android hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_ANDROID: &str = "android-files";

/// Canonical persistent storage root label for HarmonyOS hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_HARMONY: &str = "harmonyos-files";

/// Canonical persistent storage root label for Wearable hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_WEARABLE: &str = "wearable-sandbox";

/// Canonical persistent storage root label for browser Web hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_WEB: &str = "web-storage";

/// Canonical persistent storage root label for Mini-Program hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_MINIAPP: &str = "miniapp-storage";

/// Canonical persistent storage root label for QuickApp hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_QUICKAPP: &str = "quickapp-storage";

/// Canonical persistent storage root label for interactive Terminal TUI hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_TERMINAL: &str = "terminal-config";

/// Canonical persistent storage root label for static CLI hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_TERMINAL_CLI: &str = "terminal-cli-config";

/// Canonical persistent storage root label for offscreen Headless hosts.
pub(crate) const PLATFORM_STORAGE_ROOT_HEADLESS: &str = "headless-memory";

/// Unprobed sentinel for the cached browser form-factor atomic tag.
pub(crate) const WEB_FORM_FACTOR_UNPROBED: u8 = 0;

/// Encoded atomic tag for desktop `DeviceFormFactor::Browser`.
pub(crate) const WEB_FORM_FACTOR_BROWSER: u8 = 1;

/// Encoded atomic tag for mobile `DeviceFormFactor::Phone`.
pub(crate) const WEB_FORM_FACTOR_PHONE: u8 = 2;

/// Encoded atomic tag for tablet `DeviceFormFactor::Tablet`.
pub(crate) const WEB_FORM_FACTOR_TABLET: u8 = 3;

/// Lowercase User-Agent token matching iPhone mobile browsers.
pub(crate) const WEB_UA_IPHONE: &str = "iphone";

/// Lowercase User-Agent token matching iPod touch mobile browsers.
pub(crate) const WEB_UA_IPOD: &str = "ipod";

/// Lowercase User-Agent token matching iPad tablet browsers.
pub(crate) const WEB_UA_IPAD: &str = "ipad";

/// Lowercase User-Agent token matching Android browsers.
pub(crate) const WEB_UA_ANDROID: &str = "android";

/// Lowercase User-Agent token distinguishing handheld mobile browsers from tablets.
pub(crate) const WEB_UA_MOBILE: &str = "mobile";

/// Lowercase User-Agent token matching HarmonyOS browsers.
pub(crate) const WEB_UA_HARMONY: &str = "harmonyos";

/// Lowercase User-Agent token matching OpenHarmony browsers.
pub(crate) const WEB_UA_OPENHARMONY: &str = "openharmony";

/// Lowercase User-Agent token matching desktop Safari and iPadOS desktop-class Safari.
pub(crate) const WEB_UA_MACINTOSH: &str = "macintosh";

/// Lowercase User-Agent token matching generic tablet browsers.
pub(crate) const WEB_UA_TABLET: &str = "tablet";

/// Lowercase User-Agent token matching Amazon Fire Silk tablet browsers.
pub(crate) const WEB_UA_SILK: &str = "silk/";

/// CSS media query detecting coarse touch primary pointers on Web hosts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_MEDIA_COARSE_POINTER: &str = "(pointer: coarse)";

/// DOM `Navigator.maxTouchPoints` property name probed on Web hosts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_MAX_TOUCH_POINTS: &str = "maxTouchPoints";

/// Maximum viewport short-side CSS pixel threshold classifying coarse-touch Web hosts as `Phone`.
pub(crate) const WEB_PHONE_SHORT_SIDE_MAX_CSS: f32 = 600.0;

/// Maximum viewport short-side CSS pixel threshold classifying coarse-touch Web hosts as `Tablet`.
pub(crate) const WEB_TABLET_SHORT_SIDE_MAX_CSS: f32 = 1100.0;
