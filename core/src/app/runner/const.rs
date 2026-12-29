use super::*;

/// Minimum directional displacement in logical pixels required to recognize an intentional swipe gesture.
pub(crate) const SWIPE_MIN_DISTANCE_DP: f32 = 84.0;

/// Minimum primary-to-cross-axis displacement ratio required to classify a drag as an intentional directional swipe.
pub(crate) const SWIPE_DIRECTION_RATIO: f32 = 2.0;

/// Maximum perpendicular drift in logical pixels allowed during a directional swipe gesture.
pub(crate) const SWIPE_MAX_CROSS_AXIS_DP: f32 = 52.0;

/// Minimum post-slop touch drag travel in logical pixels required before releasing inertial fling momentum.
pub(crate) const TOUCH_MIN_FLING_DRAG_DP: f32 = 8.0;

/// Minimum release velocity in logical pixels per second required to launch touch scroll inertia.
pub(crate) const TOUCH_MIN_FLING_SPEED_DP_S: f32 = 42.0;

/// Inactive scrollbar thumb drag axis sentinel.
pub(crate) const SCROLLBAR_AXIS_NONE: u8 = 0;

/// Active vertical right-edge scrollbar thumb drag axis.
pub(crate) const SCROLLBAR_AXIS_VERTICAL: u8 = 1;

/// Active horizontal bottom-edge scrollbar thumb drag axis.
pub(crate) const SCROLLBAR_AXIS_HORIZONTAL: u8 = 2;

/// Maximum elapsed seconds between consecutive clicks on the same text node for double/triple-click selection.
pub(crate) const TEXT_MULTI_CLICK_MAX_SECS: f32 = 0.45;

/// Maximum pointer drift in logical pixels allowed between consecutive clicks for double/triple-click selection.
pub(crate) const TEXT_MULTI_CLICK_MAX_DIST_DP: f32 = 16.0;

/// Minimum finite frame delta in seconds (`1 us`), allowing uncapped GPU frame rates well beyond `1000Hz` without inflating `dt`.
pub(crate) const RUNNER_MIN_FRAME_DT_SECS: f32 = 1.0e-6;

/// Relative VSync-alignment tolerance window (`±6%`) smoothing minor OS timer jitter for animation/scroll progression without altering raw FPS telemetry.
pub(crate) const RUNNER_VSYNC_DT_SNAP_RATIO: f32 = 0.06;

/// Maximum inter-event gap in nanoseconds for classifying consecutive scroll deltas as a precision trackpad/touch stream (28 ms).
pub(crate) const PRECISION_SCROLL_STREAM_MAX_GAP_NS: u64 = 28_000_000;

/// Minimum single-event delta in logical pixels treated as a discrete mouse-wheel detent when no precision stream is active.
pub(crate) const DISCRETE_WHEEL_DETENT_MIN_DP: f32 = 24.0;

/// Critically-damped smooth-scroll natural angular frequency in radians per second for C1-continuous silky gliding without overshoot.
pub(crate) const SMOOTH_SCROLL_SPRING_OMEGA: f32 = 24.0;

/// Hard upper bound in seconds for a single smooth-scroll integration step, preventing wake-from-idle teleport jumps.
pub(crate) const SMOOTH_SCROLL_MAX_DT_SECS: f32 = 0.020;

/// Remaining smooth-scroll magnitude in logical pixels at or below which interpolation folds into the final step and settles to idle.
pub(crate) const SMOOTH_SCROLL_SETTLE_EPS: f32 = 0.15;

/// Maximum accumulated discrete mouse-wheel smooth-scroll backlog per axis in logical pixels.
pub(crate) const SMOOTH_SCROLL_MAX_PENDING_DP: f32 = 2400.0;

/// Default dark-mode cold-start clear color (`#09090B`) eliminating blinding white flashes before Frame 1 paints.
pub(crate) const APP_DARK_CLEAR_COLOR: Color = Color::rgba(9, 9, 11, 255);

/// Fraction of viewport extent smoothly scrolled when clicking a desktop scrollbar track outside the thumb.
pub(crate) const SCROLLBAR_TRACK_PAGE_RATIO: f32 = 0.85;

/// Exponential velocity decay constant (`1/s`) for frame-rate-invariant smooth scroll inertia.
pub(crate) const SCROLL_INERTIA_DECAY_RATE: f32 = 2.15;

/// Continuous static duration in seconds before transitioning the live FPS badge to `Idle`.
pub(crate) const IDLE_SETTLE_SECS: f32 = 0.35;

/// Continuous static duration in milliseconds before firing a one-shot host settle timer to paint `Idle`.
pub(crate) const IDLE_SETTLE_MS: u64 = 350;

/// Error message emitted when direct GPU presentation reports unpresented and no software fallback framebuffer is ready.
pub(crate) const ERR_GPU_PRESENT_NO_FRAME: &str =
    "direct GPU present returned unpresented without software fallback";

/// Maximum consecutive transient `PlatformError::SurfaceError` frames tolerated by `App::run_frames` before aborting.
pub(crate) const RUNNER_MAX_CONSECUTIVE_SURFACE_ERRORS: u32 = 16;

/// Short event-wait backoff in milliseconds used by `App::run_frames` between transient `SurfaceError` retries.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RUNNER_SURFACE_RETRY_BACKOFF_MS: u32 = 16;

/// Default host locale tag provided to Guest ABI v2 modules during `euv_app_init`.
pub(crate) const GUEST_HOST_DEFAULT_LOCALE: &str = "en-US";

/// Environment variable providing explicit app-level host BCP-47 locale tag on mobile/desktop hosts.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_GUEST_LOCALE_OVERRIDE: &str = "EUV_AGENT_LOCALE";

/// POSIX `LC_ALL` environment variable queried when resolving the live host OS locale.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_GUEST_LOCALE_LC_ALL: &str = "LC_ALL";

/// POSIX `LC_MESSAGES` environment variable queried when resolving the live host OS locale.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_GUEST_LOCALE_LC_MESSAGES: &str = "LC_MESSAGES";

/// POSIX `LANG` environment variable queried when resolving the live host OS locale.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_GUEST_LOCALE_LANG: &str = "LANG";

/// POSIX generic `"C"` locale token ignored when resolving a user-facing BCP-47 host locale.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GUEST_LOCALE_POSIX_C: &str = "C";

/// POSIX generic `"POSIX"` locale token ignored when resolving a user-facing BCP-47 host locale.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GUEST_LOCALE_POSIX_NAME: &str = "POSIX";

/// Host runtime semantic version reported to Guest ABI v2 modules during `euv_app_init`.
pub(crate) const GUEST_HOST_RUNTIME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Normalized platform identifier `"macos"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_MACOS: &str = "macos";

/// Normalized platform identifier `"windows"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_WINDOWS: &str = "windows";

/// Normalized platform identifier `"linux"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_LINUX: &str = "linux";

/// Normalized platform identifier `"android"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_ANDROID: &str = "android";

/// Normalized platform identifier `"ios"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_IOS: &str = "ios";

/// Normalized platform identifier `"ipados"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_IPADOS: &str = "ipados";

/// Normalized platform identifier `"web"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_WEB: &str = "web";

/// Normalized platform identifier `"harmonyos"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_HARMONYOS: &str = "harmonyos";

/// Normalized platform identifier `"wearable"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_WEARABLE: &str = "wearable";

/// Normalized platform identifier `"headless"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_HEADLESS: &str = "headless";

/// Normalized platform identifier `"other"` passed inside `GuestHostInit`.
pub(crate) const GUEST_PLAT_OTHER: &str = "other";

/// Default PRNG seed for `AppGuestHostBridge::random_fill`.
pub(crate) const APP_GUEST_BRIDGE_PRNG_SEED: u64 = 0x517c_c1b7_2722_0a95u64;

/// Default rollback diagnostic when a guest frame traps with no LKG snapshot available.
pub(crate) const GUEST_FALLBACK_REASON_TRAP: &str = "guest runtime trap triggered native fallback";

/// Binary opcode for guest host persistent storage `GET` operations.
pub(crate) const APP_GUEST_STORAGE_OP_GET: u8 = 1;

/// Binary opcode for guest host persistent storage `SET` operations.
pub(crate) const APP_GUEST_STORAGE_OP_SET: u8 = 2;

/// Binary opcode for guest host persistent storage `REMOVE` operations.
pub(crate) const APP_GUEST_STORAGE_OP_REMOVE: u8 = 3;

/// Binary opcode for guest host persistent storage `CLEAR` operations.
pub(crate) const APP_GUEST_STORAGE_OP_CLEAR: u8 = 4;

/// Text-protocol prefix for guest host persistent storage `GET` operations.
pub(crate) const APP_GUEST_STORAGE_CMD_GET: &str = "GET";

/// Text-protocol prefix for guest host persistent storage `SET` operations.
pub(crate) const APP_GUEST_STORAGE_CMD_SET: &str = "SET";

/// Text-protocol prefix for guest host persistent storage `DEL` operations.
pub(crate) const APP_GUEST_STORAGE_CMD_DEL: &str = "DEL";

/// Text-protocol prefix for guest host persistent storage `CLEAR` operations.
pub(crate) const APP_GUEST_STORAGE_CMD_CLEAR: &str = "CLEAR";

/// Permitted plaintext HTTP URL prefix for guest host HTTP forwarding.
pub(crate) const APP_GUEST_HTTP_PREFIX_HTTP: &str = "http://";

/// Permitted TLS HTTPS URL prefix for guest host HTTP forwarding.
pub(crate) const APP_GUEST_HTTP_PREFIX_HTTPS: &str = "https://";

/// JSON field name scanned when decoding JSON-encoded guest HTTP request descriptors.
pub(crate) const APP_GUEST_HTTP_JSON_URL_KEY: &str = "\"url\"";

/// Diagnostic returned when a guest HTTP request descriptor contains an invalid or unsupported URL.
pub(crate) const APP_GUEST_HTTP_ERR_INVALID_URL: &str = "invalid guest HTTP request URL";

/// Diagnostic returned when a guest HTTP request was cancelled before completion.
pub(crate) const APP_GUEST_HTTP_ERR_CANCELLED: &str = "guest HTTP request cancelled";

/// Diagnostic returned when no native or custom HTTP transport handler is available for a guest HTTP request.
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub(crate) const APP_GUEST_HTTP_ERR_NO_HANDLER: &str = "no host HTTP transport available";

/// Desktop `curl` binary invoked by `AppGuestHostBridge::http_start` when no custom `ReleaseHttpHandler` is installed.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const APP_GUEST_HTTP_CURL_BIN: &str = "curl";

/// Silent fail-on-HTTP-error redirect-following flags passed to desktop `curl` for guest HTTP forwarding.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const APP_GUEST_HTTP_CURL_FLAG_SILENT_FAIL: &str = "-fsSL";

/// Timeout flag name passed to desktop `curl` for guest HTTP forwarding.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const APP_GUEST_HTTP_CURL_FLAG_MAX_TIME: &str = "--max-time";

/// Maximum request timeout in seconds passed to desktop `curl` for guest HTTP forwarding.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const APP_GUEST_HTTP_CURL_MAX_TIME_SECS: &str = "15";

/// Wire tag for guest window command `SetTitle`.
pub(crate) const APP_GUEST_WIN_CMD_SET_TITLE: u8 = 1;

/// Wire tag for guest window command `SetSize`.
pub(crate) const APP_GUEST_WIN_CMD_SET_SIZE: u8 = 2;

/// Wire tag for guest window command `SetFullscreen`.
pub(crate) const APP_GUEST_WIN_CMD_SET_FULLSCREEN: u8 = 3;

/// Wire tag for guest window command `ToggleMaximize`.
pub(crate) const APP_GUEST_WIN_CMD_TOGGLE_MAXIMIZE: u8 = 4;

/// Wire tag for guest window command `Close`.
pub(crate) const APP_GUEST_WIN_CMD_CLOSE: u8 = 5;

/// Wire tag for guest window command `RequestRedraw`.
pub(crate) const APP_GUEST_WIN_CMD_REQUEST_REDRAW: u8 = 6;
/// Guest-to-host binary window command tag encoding `WindowCommand::SetPointerLock(locked)`.
pub(crate) const APP_GUEST_WIN_CMD_SET_POINTER_LOCK: u8 = 7;

/// Wire tag for forwarding a guest `dispatch_native_action(kind, arg1, arg2)` call to the host bridge.
pub(crate) const APP_GUEST_WIN_CMD_NATIVE_ACTION: u8 = 0x11;

/// Wire tag for synchronizing guest UTF-16 IME text and selection context with the host platform.
pub(crate) const APP_GUEST_WIN_CMD_IME_CONTEXT: u8 = 0x12;

/// Native action bridge kind for guest structured log messages.
pub(crate) const APP_GUEST_LOG_NATIVE_ACTION: &str = "guest_log";

/// Log severity tag forwarded to the native action bridge when guest staging or commit fails.
pub(crate) const APP_GUEST_LOG_LEVEL_ERROR: &str = "error";

/// Default notification identifier assigned to guest host notification payloads lacking an explicit ID.
pub(crate) const APP_GUEST_NOTIFY_DEFAULT_ID: &str = "guest-notify";

/// Diagnostic returned when desktop `curl` exits with a non-zero status during guest HTTP forwarding.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const APP_GUEST_HTTP_ERR_CURL_STATUS: &str = "host HTTP fetch returned non-zero status";

/// Output file flag passed to desktop `curl` so guest HTTP fetches can be aborted cleanly on `http_cancel`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const APP_GUEST_HTTP_CURL_FLAG_OUTPUT: &str = "-o";

/// Temporary filename prefix for desktop `curl` guest HTTP responses.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const APP_GUEST_HTTP_TMP_PREFIX: &str = "euv-guest-http";

/// Temporary filename suffix for desktop `curl` guest HTTP responses.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const APP_GUEST_HTTP_TMP_EXT: &str = ".tmp";
