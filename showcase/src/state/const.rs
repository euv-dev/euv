/// Route path for the overview dashboard page.
pub const ROUTE_OVERVIEW: &str = "/";
/// Route path for the Eva-themed CodeBlock and complete GitHub-Flavored Markdown showcase page.
pub const ROUTE_MARKDOWN: &str = "/markdown";
/// Route path for the fine-grained reactivity demo page.
pub const ROUTE_REACTIVE: &str = "/reactive";
/// Route path for the multi-mode rendering and vector canvas page.
pub const ROUTE_RENDER: &str = "/render";
/// Route path for the native window and platform inspector page.
pub const ROUTE_WINDOW: &str = "/window";
/// Route path for the interactive forms showcase page.
pub const ROUTE_FORMS: &str = "/forms";
/// Route path for the 17-scheme live theme gallery page.
pub const ROUTE_THEMES: &str = "/themes";
/// Route path for the virtualized list and table showcase page.
pub const ROUTE_DATA: &str = "/data";
/// Route path for the embedded game engine & HUD showcase page.
pub const ROUTE_GAME: &str = "/game";
/// Route path for the AAA 3D open-world PBR & ray-tracing engine showcase page.
pub const ROUTE_GAME_3D: &str = "/game3d";
/// Route path for the Blender 3D Studio & Massive-Asset Streaming Stress Lab page.
pub const ROUTE_BLENDER: &str = "/blender";
/// Route path for the real-time gyroscope liquid water physics studio page.
pub const ROUTE_WATER: &str = "/water";
/// Route path for the full cross-platform media studio (Image, SVG, GIF, LIVE, Video, Audio, PDF, HTML).
pub const ROUTE_MEDIA: &str = "/media";
/// Route path for the Architecture & Cases composition recipes page.
pub const ROUTE_LAB: &str = "/lab";
/// Route path for the dedicated Buttons & Navigation controls page.
pub const ROUTE_CONTROLS: &str = "/controls";
/// Route path for the dedicated Cards, Badges & Content Display page.
pub const ROUTE_DISPLAY: &str = "/display";
/// Route path for the dedicated 11-family Mermaid diagram studio page.
pub const ROUTE_MERMAID: &str = "/mermaid";
/// Route path for the dedicated System Events, Lifecycle & Input diagnostics page.
pub const ROUTE_SYSTEM: &str = "/system";
/// Route path for the dedicated AI Bridge & E2E automation inspection page.
pub const ROUTE_AUTOMATION: &str = "/automation";
/// Route path for the modal, toast, and alert overlay showcase page.
pub const ROUTE_OVERLAYS: &str = "/overlays";
/// Route path for the component-level and page-level dynamic OTA updates showcase page.
pub const ROUTE_DYNAMIC: &str = "/dynamic";
/// Route path for the embedded page-level dynamic update preview slot.
pub const ROUTE_DYNAMIC_PANEL: &str = "/dynamic/panel";
/// Runtime-injected dynamic route path created on demand without recompiling.
pub const ROUTE_PROMO_LIVE: &str = "/promo-live";
/// Official open-source GitHub repository URL for the project.
pub const PROJECT_GITHUB_URL: &str = "https://github.com/euv-dev/euv";
/// Route path for the unified application preferences and theme customization page.
pub const ROUTE_SETTINGS: &str = "/settings";
/// Route path for the live Streaming Markdown & AI/Dev Studio showcase page.
pub const ROUTE_AI_STUDIO: &str = "/ai-studio";
/// Route path for the Enterprise UI Component Gallery showcase page.
pub const ROUTE_KIT_GALLERY: &str = "/kit-gallery";
/// Route path for the zero-cost Error Boundary & fault-isolation lab page.
pub const ROUTE_ERROR_BOUNDARY: &str = "/error-boundary";
/// Route path for the dedicated Cross-Platform Accessibility (A11y) test and verification lab page.
pub const ROUTE_A11Y: &str = "/a11y";
/// Component slot identifier for the live-updatable promotional banner.
pub const SLOT_PROMO_BANNER: &str = "promo_banner";
/// Component slot identifier for the independent live-updatable metrics widget.
pub const SLOT_METRICS_WIDGET: &str = "metrics_widget";
/// Scoped partial slot identifier for the live downloaded `.wasm` native widget.
pub const SLOT_WASM_WIDGET: &str = "wasm_live_widget";
/// Display title for the downloaded partial WASM v1 widget fixture.
pub const TITLE_WASM_PARTIAL_V1: &str = "Downloaded Partial WASM Widget v1";
/// Shared verification key used to sign showcase dynamic `.wasm` bundles.
pub const WASM_SHOWCASE_SIGNING_KEY: &str = "euv-prod-signing-key-2026";
/// CDN URL for healthy partial `.wasm` module v1.
pub const URL_WASM_PARTIAL_V1: &str = "euv-cdn://bundles/partial-widget-v1.wasm";
/// CDN URL for healthy partial `.wasm` module v2.
pub const URL_WASM_PARTIAL_V2: &str = "euv-cdn://bundles/partial-widget-v2.wasm";
/// CDN URL for healthy global full-app `.wasm` bundle v1.
pub const URL_WASM_GLOBAL_V1: &str = "euv-cdn://bundles/global-app-v1.wasm";
/// CDN URL for healthy global full-app `.wasm` bundle v2.
pub const URL_WASM_GLOBAL_V2: &str = "euv-cdn://bundles/global-app-v2.wasm";
/// CDN URL simulating first-attempt timeout followed by automatic retry success.
pub const URL_WASM_TIMEOUT_RETRY: &str = "euv-cdn://faults/timeout-retry.wasm";
/// CDN URL simulating persistent HTTP 500 server error.
pub const URL_WASM_HTTP_500: &str = "euv-cdn://faults/http-500.wasm";
/// CDN URL serving corrupted non-WASM magic header bytes.
pub const URL_WASM_CORRUPTED: &str = "euv-cdn://faults/corrupted.wasm";
/// CDN URL serving checksum-tampered `.wasm` bytes.
pub const URL_WASM_TAMPERED: &str = "euv-cdn://faults/tampered.wasm";
/// CDN URL serving a `.wasm` with mismatched ABI version.
pub const URL_WASM_BAD_ABI: &str = "euv-cdn://faults/bad-abi.wasm";
/// CDN URL serving a `.wasm` missing `euv_render` export.
pub const URL_WASM_MISSING_EXPORT: &str = "euv-cdn://faults/missing-export.wasm";
/// CDN URL serving an infinite-loop `.wasm` terminated by fuel metering.
pub const URL_WASM_FUEL_BOMB: &str = "euv-cdn://faults/fuel-bomb.wasm";
/// CDN URL serving a trapping `unreachable` `.wasm`.
pub const URL_WASM_TRAP: &str = "euv-cdn://faults/trap.wasm";
/// CDN URL serving an oversized binary exceeding sandbox limit.
pub const URL_WASM_OVERSIZED: &str = "euv-cdn://faults/oversized.wasm";
/// Application brand title displayed in the shell chrome.
pub const SHOWCASE_BRAND: &str = "Euv Studio";
/// Persistent KV storage key for showcase `UiPersistedPrefs` (design scheme & mode preference).
pub const SHOWCASE_THEME_PREFS_KEY: &str = "euv.example.ui.prefs.v1";
/// Persistent KV storage key for showcase shell and runtime preferences.
pub const SHOWCASE_SETTINGS_PREFS_KEY: &str = "euv.example.settings.v1";

/// Whether the current compile target uses persistent platform storage on emulated platform entrypoints.
pub(crate) const SHOWCASE_EMULATED_PERSISTENT_STORAGE: bool = cfg!(target_os = "android")
    || cfg!(target_os = "ios")
    || cfg!(target_os = "watchos")
    || cfg!(target_env = "ohos")
    || cfg!(target_arch = "wasm32");
/// Whether the current compile target is the dynamic guest WASM runtime.
pub(crate) const SHOWCASE_IS_GUEST_WASM_TARGET: bool =
    cfg!(all(target_arch = "wasm32", feature = "guest-wasm"));
/// Deep-link URI opened when the user taps an OTA update download progress notification.
pub(crate) const SHOWCASE_UPDATE_NOTIF_TARGET: &str = "euv://settings";
/// Deep-link URI opened when the user taps a `/window` alert or Dynamic Island notification.
pub(crate) const SHOWCASE_WINDOW_NOTIF_TARGET: &str = "euv://window";
/// Deep-link URI opened when the user taps a `/dynamic` host-bridge notification.
pub(crate) const SHOWCASE_DYNAMIC_NOTIF_TARGET: &str = "euv://dynamic";
/// Notification identifier emitted by `/dynamic` AI host-bridge notification events.
pub(crate) const SHOWCASE_DYNAMIC_NOTIF_ID: &str = "euv-dynamic-host";
pub(crate) const SHOWCASE_BUNDLE_ID: &str = "dev.euv.showcase";
/// AI Schema hook theme mode label for dark appearance.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const THEME_MODE_DARK: &str = "Dark";
/// AI Schema hook theme mode label for light appearance.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const THEME_MODE_LIGHT: &str = "Light";
pub(crate) const STATUS_RESTORED_NATIVE_SHELL: &str = "Restored built-in native dashboard shell";
pub(crate) const NAV_SEC_START: &str = "START";
pub(crate) const NAV_SEC_COMPONENTS: &str = "UI COMPONENTS";
pub(crate) const NAV_SEC_CONTENT: &str = "RICH CONTENT";
pub(crate) const NAV_SEC_PLATFORM: &str = "CORE & PLATFORM";
pub(crate) const NAV_SEC_ENGINES: &str = "ENGINES & STRESS";
pub(crate) const NAV_SEC_RUNTIME: &str = "LIVE ROUTES";
pub(crate) const NAV_LABEL_OVERVIEW: &str = "Overview";
pub(crate) const NAV_LABEL_THEMES: &str = "Themes (17)";
pub(crate) const NAV_LABEL_SETTINGS: &str = "Settings";
pub(crate) const NAV_LABEL_FORMS: &str = "Forms & Inputs";
pub(crate) const NAV_LABEL_CONTROLS: &str = "Buttons & Navigation";
pub(crate) const NAV_LABEL_DATA: &str = "Tables & Data";
pub(crate) const NAV_LABEL_DISPLAY: &str = "Cards & Display";
pub(crate) const NAV_LABEL_OVERLAYS: &str = "Overlays & Modals";
pub(crate) const NAV_LABEL_LAB: &str = "Architecture & Cases";
pub(crate) const NAV_LABEL_MARKDOWN: &str = "Markdown & Code";
pub(crate) const NAV_LABEL_MERMAID: &str = "Mermaid Diagrams";
pub(crate) const NAV_LABEL_CHARTS: &str = "ECharts Studio";
pub(crate) const NAV_LABEL_MEDIA: &str = "Media Studio";
pub(crate) const NAV_LABEL_REACTIVE: &str = "Reactivity & Macros";
pub(crate) const NAV_LABEL_RENDER: &str = "Rendering & GPU";
pub(crate) const NAV_LABEL_WINDOW: &str = "Window & Hardware";
pub(crate) const NAV_LABEL_SYSTEM: &str = "System Events";
pub(crate) const NAV_LABEL_DYNAMIC: &str = "Dynamic OTA";
pub(crate) const NAV_LABEL_AUTOMATION: &str = "AI & Automation";
pub(crate) const NAV_LABEL_GAME: &str = "2D Game Engine";
pub(crate) const NAV_LABEL_GAME_3D: &str = "3D Engine (RT)";
pub(crate) const NAV_LABEL_BLENDER: &str = "Blender 3D Studio";
pub(crate) const NAV_LABEL_WATER: &str = "Gyro Liquid Water";
pub(crate) const NAV_LABEL_AI_STUDIO: &str = "AI & Stream Studio";
pub(crate) const NAV_LABEL_KIT_GALLERY: &str = "UI Kit Gallery";
pub(crate) const NAV_LABEL_ERROR_BOUNDARY: &str = "Error Boundary";
pub(crate) const NAV_LABEL_A11Y: &str = "Accessibility (A11y)";
pub(crate) const NAV_TITLE_HOME: &str = "Home";
pub(crate) const NAV_TITLE_THEMES: &str = "Themes";
pub(crate) const NAV_TITLE_SETTINGS: &str = "Settings";
pub(crate) const NAV_TITLE_FORMS: &str = "Forms";
pub(crate) const NAV_TITLE_CONTROLS: &str = "Controls";
pub(crate) const NAV_TITLE_DATA: &str = "Data";
pub(crate) const NAV_TITLE_DISPLAY: &str = "Display";
pub(crate) const NAV_TITLE_OVERLAYS: &str = "Overlays";
pub(crate) const NAV_TITLE_LAB: &str = "Cases";
pub(crate) const NAV_TITLE_MARKDOWN: &str = "Markdown";
pub(crate) const NAV_TITLE_MERMAID: &str = "Mermaid";
pub(crate) const NAV_TITLE_CHARTS: &str = "Charts";
pub(crate) const NAV_TITLE_MEDIA: &str = "Media";
pub(crate) const NAV_TITLE_REACTIVE: &str = "Reactive";
pub(crate) const NAV_TITLE_RENDER: &str = "Render";
pub(crate) const NAV_TITLE_WINDOW: &str = "Window";
pub(crate) const NAV_TITLE_SYSTEM: &str = "System";
pub(crate) const NAV_TITLE_DYNAMIC: &str = "Dynamic";
pub(crate) const NAV_TITLE_AUTOMATION: &str = "Automation";
pub(crate) const NAV_TITLE_GAME: &str = "Game";
pub(crate) const NAV_TITLE_GAME_3D: &str = "3D RT";
pub(crate) const NAV_TITLE_BLENDER: &str = "Blender";
pub(crate) const NAV_TITLE_WATER: &str = "Water";
pub(crate) const NAV_TITLE_STRESS: &str = "Stress";
pub(crate) const NAV_TITLE_AI_STUDIO: &str = "AI Studio";
pub(crate) const NAV_TITLE_KIT_GALLERY: &str = "Kit Gallery";
pub(crate) const NAV_TITLE_ERROR_BOUNDARY: &str = "Error Boundary";
pub(crate) const NAV_TITLE_A11Y: &str = "Accessibility";
pub(crate) const WATER_PERM_DESKTOP_STATUS: &str =
    "Desktop / Native: Hardware IMU auto-bridged · Virtual Tilt ready";
pub(crate) const WATER_PERM_WEB_GRANTED: &str = "Motion sensors enabled — tilt or rotate device";
pub(crate) const WATER_PERM_WEB_UNAVAILABLE: &str =
    "Motion sensors unavailable — using Virtual Tilt";
pub(crate) const DEFAULT_USERNAME: &str = "euv-developer";
pub(crate) const DEFAULT_TAG_RUST: &str = "Rust";
pub(crate) const DEFAULT_TAG_NATIVE: &str = "Native";
pub(crate) const DEFAULT_TAG_WASM: &str = "WASM";
pub(crate) const GAME_HUD_CONTROLS_HINT: &str = "WASD / Arrows / Drag: Move · Space / Click: Fire · E / Shift: Dash · P: Pause · R: Reset · F: Fullscreen";
pub(crate) const GAME3D_CONTROLS_HINT: &str = "WASD Drive · Shift Boost · Space Drift · C Car Cam · K City Cam · T Time · Y Weather · V Car · P Pause · R Reset · F Fullscreen";
pub(crate) const GAME3D_DRIVE_STATE_CRUISE: &str = "CRUISE";
pub(crate) const GAME3D_DRIVE_STATE_BOOST: &str = "BOOST";
pub(crate) const GAME3D_DRIVE_STATE_DRIFT: &str = "DRIFT";
pub(crate) const GAME3D_DRIVE_STATE_BOOST_DRIFT: &str = "BOOST + DRIFT";
pub(crate) const GAME3D_DRIVE_STATE_REVERSE: &str = "REVERSE";
pub(crate) const GAME3D_DRIVE_STATE_PAUSED: &str = "PAUSED";
pub(crate) const MEDIA_GIF_TITLE: &str = "Neon Pulse Loop";
pub(crate) const MEDIA_VIDEO_TITLE: &str = "euv Engine HDR Showcase Reel";
pub(crate) const MEDIA_VIDEO_CAPTIONS: [&str; 4] = [
    "Cross-platform native raster + GPU hybrid pipeline.",
    "Zero JavaScript WebAssembly bundle running at 60Hz.",
    "Real-time BVH ray-traced shadows and reflections.",
    "Immersive iOS, Android, HarmonyOS, macOS, Windows, and Linux.",
];
pub(crate) const SAMPLE_OBJ_MONUMENT: &str = "o CyberObelisk\nv -1.4 0.0 -1.4\nv 1.4 0.0 -1.4\nv 1.4 0.0 1.4\nv -1.4 0.0 1.4\nv 0.0 7.5 0.0\nf 1 2 5\nf 2 3 5\nf 3 4 5\nf 4 1 5\nf 1 4 3 2\n";
pub(crate) const SAMPLE_GLTF_TOWER: &str = r#"{"asset":{"version":"2.0","generator":"euv-gltf-tower"},"materials":[{"pbrMetallicRoughness":{"baseColorFactor":[0.12,0.86,0.98,1.0],"metallicFactor":0.85,"roughnessFactor":0.12}}],"meshes":[{"name":"PrismBeacon","primitives":[{"extras":{"positions":[-1.2,0.0,-1.2,1.2,0.0,-1.2,1.2,0.0,1.2,-1.2,0.0,1.2,-0.8,5.8,-0.8,0.8,5.8,-0.8,0.8,5.8,0.8,-0.8,5.8,0.8],"indices":[0,1,5,0,5,4,1,2,6,1,6,5,2,3,7,2,7,6,3,0,4,3,4,7,4,5,6,4,6,7]}}]}]}"#;
pub(crate) const DEFAULT_BIO_TEXT: &str = "Zero-WebView native Rust UI";
pub(crate) const DEFAULT_CAMERA_PERM: &str = "NotDetermined";
pub(crate) const DEFAULT_PROTOCOL_STATUS: &str = "Unregistered";
pub(crate) const DEFAULT_ENGINE3D_STATUS: &str =
    "Cinematic · RT Full GI · 3 Bounces · TSR Native 100% · Lumen GI · 480Hz Target";
pub(crate) const STATUS_ENGINE3D_LOADING: &str =
    "Initializing Vice Boulevard 3D City & BVH (background worker)...";
pub(crate) const DEFAULT_DYNAMIC_ACTION_LOG: &str = "None yet";
pub(crate) const DEFAULT_OTP_CODE: &str = "202642";
pub(crate) const DEFAULT_MEDIA_LINK_LOG: &str = "Click any native HTML link below";
pub(crate) const DEFAULT_SYS_NOTIF_TITLE: &str = "Euv System Ready";
pub(crate) const DEFAULT_SYS_NOTIF_BODY: &str =
    "Native notification bus active across all 7 targets";
pub(crate) const DEFAULT_INPUT_GROUP_VAL: &str = "showcase";
/// GitHub repository slug queried by the showcase release updater.
pub(crate) const SHOWCASE_RELEASE_REPO: &str = "euv-dev/euv";
/// Currently compiled showcase package semantic version, honoring `EUV_BUILD_VERSION` when non-empty.
pub(crate) const SHOWCASE_RELEASE_VERSION: &str = match option_env!("EUV_BUILD_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

pub(crate) const DEFAULT_WASM_STATUS: &str =
    "Ready: test partial/global .wasm download, cache, retry, traps & rollback";
pub(crate) const STATUS_WASM_LOADING: &str = "Preparing dynamic .wasm OTA bundles on worker...";
pub(crate) const DEFAULT_LIFECYCLE_BOOT: &str = "Booting lazy Freeze router...";
pub(crate) const DEFAULT_MD_COPY_LOG: &str = "Tap Copy on any Eva code block";
pub(crate) const DEFAULT_MD_LINK_LOG: &str = "Tap any Markdown hyperlink below";
pub(crate) const DEFAULT_SYS_EVENT_LOG: &str =
    "Listening for normalized SystemEvent hooks (Appear / Disappear / Foreground / Background)";
pub(crate) const HUD_3D_LOADING_TITLE: &str =
    "Loading Vice Boulevard 3D City & BVH on background worker...";
pub(crate) const HUD_AA_TSR: &str = "TSR";
pub(crate) const HUD_AA_TAA: &str = "TAA";
pub(crate) const HUD_AA_FXAA: &str = "FXAA";
pub(crate) const HUD_AA_OFF: &str = "AA0";
pub(crate) const WASM_TITLE_PARTIAL_V2: &str = "Hot-Swapped Partial WASM Widget v2";
pub(crate) const WASM_TITLE_GLOBAL_V1: &str = "Global Dynamic WASM App Shell v1";
pub(crate) const WASM_TITLE_GLOBAL_V2: &str = "Global Dynamic WASM App Shell v2";
pub(crate) const WASM_ETAG_P1: &str = "etag-p-v1";
pub(crate) const WASM_ETAG_P2: &str = "etag-p-v2";
pub(crate) const WASM_ETAG_G1: &str = "etag-g-v1";
pub(crate) const WASM_ETAG_G2: &str = "etag-g-v2";
pub(crate) const WASM_ETAG_RETRY: &str = "etag-retry";
pub(crate) const WASM_ETAG_500: &str = "etag-500";
pub(crate) const WASM_ETAG_CORRUPT: &str = "etag-corrupt";
pub(crate) const WASM_ETAG_TAMPER: &str = "etag-tamper";
pub(crate) const WASM_ETAG_ABI: &str = "etag-abi";
pub(crate) const WASM_ETAG_NOEXP: &str = "etag-noexp";
pub(crate) const WASM_ETAG_FUEL: &str = "etag-fuel";
pub(crate) const WASM_ETAG_TRAP: &str = "etag-trap";
pub(crate) const WASM_ETAG_BIG: &str = "etag-big";
pub(crate) const ADAPTIVE_BACKEND_METAL_DIRECT: &str = "Metal (GPU Direct)";
pub(crate) const ADAPTIVE_BACKEND_METAL_UPLOAD: &str = "Metal (Upload)";
pub(crate) const ADAPTIVE_BACKEND_WEBGL2_DIRECT: &str = "WebGL2 (GPU Direct)";
pub(crate) const ADAPTIVE_BACKEND_WEBGL2_UPLOAD: &str = "WebGL2 (Upload)";
pub(crate) const ADAPTIVE_BACKEND_CANVAS2D: &str = "Canvas 2D (Software)";
pub(crate) const ADAPTIVE_BACKEND_GLES3_DIRECT: &str = "GLES 3.0 (GPU Direct)";
pub(crate) const ADAPTIVE_BACKEND_VULKAN_DIRECT: &str = "Vulkan (GPU Direct)";
pub(crate) const ADAPTIVE_BACKEND_D3D11_DIRECT: &str = "Direct3D 11 (GPU Direct)";
pub(crate) const ADAPTIVE_BACKEND_HYBRID_SPARSE: &str = "Hybrid (Sparse CPU+GPU)";
pub(crate) const ADAPTIVE_BACKEND_SOFTWARE_CPU: &str = "Software (CPU Raster)";
pub(crate) const ADAPTIVE_BACKEND_TERMINAL: &str = "Terminal (Cell Diff)";
pub(crate) const ADAPTIVE_TIMING_COMPOSITOR: &str = "Compositor Measured";
pub(crate) const ADAPTIVE_TIMING_PROXY: &str = "Submission Proxy";
pub(crate) const ADAPTIVE_TIMING_UNOBSERVABLE: &str = "Unobservable";
pub(crate) const ADAPTIVE_UPLOAD_DIRECT_GPU: &str = "Direct GPU";
pub(crate) const ADAPTIVE_UPLOAD_MULTI_RECT: &str = "Multi-Rect Dirty";
pub(crate) const ADAPTIVE_UPLOAD_MERGED_BBOX: &str = "Merged BBox";
pub(crate) const ADAPTIVE_UPLOAD_FULL_FRAME: &str = "Full Frame";
pub(crate) const ADAPTIVE_UPLOAD_NONE: &str = "None (Cell Diff)";
/// Minimum non-zero frame delta in seconds for honest uncapped HUD FPS measurement.
pub(crate) const HUD_MIN_FRAME_DT_SECS: f32 = 1.0e-6;
/// Sampling window duration in seconds for honest wake-spike-free HUD FPS averaging (`>= 0.20s`).
pub(crate) const HUD_FPS_WINDOW_SECS: f32 = 0.25;
/// Minimum elapsed window duration in seconds before publishing an initial provisional HUD FPS reading.
pub(crate) const HUD_FPS_PROVISIONAL_MIN_SECS: f32 = 0.025;
/// Minimum accumulated frames before publishing an initial provisional HUD FPS reading.
pub(crate) const HUD_FPS_PROVISIONAL_MIN_FRAMES: u32 = 3;
/// Loading banner title shown on Frame 0 while deferring `/game` 2D arcade arena hydration.
pub(crate) const HUD_2D_LOADING_TITLE: &str = "Loading 2D Arcade Arena...";
/// Loading banner title shown on Frame 0 while deferring `/water` liquid studio hydration.
pub(crate) const HUD_WATER_LOADING_TITLE: &str = "Loading SI PBF Liquid Studio...";
/// Loading banner title shown on Frame 0 while deferring `/blender` PBR studio hydration.
pub(crate) const HUD_BLENDER_LOADING_TITLE: &str = "Loading Blender PBR Studio...";
/// Encoded field key for `auto_hide_chrome` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_AUTO_HIDE: &str = "auto_hide_chrome";
/// Encoded field key for `show_fps_hud` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_SHOW_FPS: &str = "show_fps_hud";
/// Encoded field key for `swipe_routing` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_SWIPE: &str = "swipe_routing";
/// Encoded field key for `reduced_motion` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_REDUCED_MOTION: &str = "reduced_motion";
/// Encoded field key for `adaptive_auto_switch` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_ADAPTIVE_AUTO: &str = "adaptive_auto_switch";
/// Encoded field key for `game_audio_muted` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_AUDIO_MUTED: &str = "game_audio_muted";
/// Encoded field key for `engine3d_preset_idx` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_E3D_PRESET: &str = "engine3d_preset_idx";
/// Encoded field key for `engine3d_rt_idx` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_E3D_RT: &str = "engine3d_rt_idx";
/// Encoded field key for `engine3d_tsr_idx` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_E3D_TSR: &str = "engine3d_tsr_idx";
/// Encoded field key for `engine3d_res_scale_pct` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_E3D_SCALE: &str = "engine3d_res_scale_pct";
/// Encoded field key for `engine3d_vehicle_idx` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_E3D_VEHICLE: &str = "engine3d_vehicle_idx";
/// Encoded field key for `engine3d_time_preset_idx` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_E3D_TIME: &str = "engine3d_time_preset_idx";
/// Encoded field key for `engine3d_weather_idx` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_E3D_WEATHER: &str = "engine3d_weather_idx";
/// Encoded field key for `engine3d_camera_mode` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_E3D_CAM: &str = "engine3d_camera_mode";
/// Encoded field key for `water_fill_pct` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_WATER_FILL: &str = "water_fill_pct";
/// Encoded field key for `water_viscosity_idx` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_WATER_VISC: &str = "water_viscosity_idx";
/// Encoded field key for `water_buoyant_enabled` in persisted showcase settings.
pub(crate) const SETTINGS_KEY_WATER_BUOY: &str = "water_buoyant_enabled";
/// Canonical text boolean token representing `true` in persisted showcase settings.
pub(crate) const SETTINGS_VAL_TRUE: &str = "true";
/// Canonical text boolean token representing `false` in persisted showcase settings.
pub(crate) const SETTINGS_VAL_FALSE: &str = "false";

/// Optional environment variable configuring the HMAC-SHA256 verification key for Full-App guest hot-swap bundles.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_SHOWCASE_UPDATE_SIGNING_KEY: &str = "EUV_UPDATE_SIGNING_KEY";
