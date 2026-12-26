/// Environment variable naming an optional JSON output file for captured panic forensics records.
pub const ENV_EUV_PANIC_REPORT_PATH: &str = "EUV_PANIC_REPORT_PATH";
/// Maximum number of recent panic forensics records retained in the global ring.
pub const PANIC_FORENSICS_RING_CAPACITY: usize = 32;
/// Structured stderr marker prefix emitted on every captured panic for deterministic AI parsing.
pub const PANIC_FORENSICS_STDERR_PREFIX: &str = "[EUV_PANIC_FORENSICS_JSON]";
/// Fixed capacity of the zero-allocation runtime event breadcrumb ring buffer.
pub const PANIC_BREADCRUMB_RING_CAPACITY: usize = 64;

pub(crate) const PANIC_UNKNOWN_FILE: &str = "<unknown>";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PANIC_UNNAMED_THREAD: &str = "unnamed";
#[cfg(target_arch = "wasm32")]
pub(crate) const PANIC_WASM_THREAD_NAME: &str = "wasm-main";
#[cfg(target_arch = "wasm32")]
pub(crate) const PANIC_WASM_TIMESTAMP: &str = "wasm32-runtime";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const PANIC_JS_STACK_KEY: &str = "stack";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const PANIC_WASM_WINDOW_PROP: &str = "__euvLastPanicForensics";
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const PANIC_GUEST_LOG_LEVEL_ERROR: u32 = 3;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PANIC_TERMINAL_RESTORE_SEQ: &str =
    "\x1b[?25h\x1b[?1000l\x1b[?1006l\x1b[?2004l\x1b[?1049l\x1b[0m\r\n";
pub(crate) const PANIC_FALLBACK_PAYLOAD: &str = "non-string panic payload";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_MAX_KIND_BYTES: usize = 32;
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_MAX_ROUTE_BYTES: usize = 96;
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_MAX_THEME_BYTES: usize = 48;
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_MAX_DETAIL_BYTES: usize = 96;
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_MAX_OVERLAYS_BYTES: usize = 128;
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_DEFAULT_ROUTE: &str = "/";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_DEFAULT_THEME: &str = "default";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_OVERLAY_SEPARATOR: &str = ",";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_BREADCRUMB_KIND_IDLE: &str = "idle";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_BREADCRUMB_KIND_EVENT: &str = "ui_event";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_BREADCRUMB_KIND_ROUTE: &str = "route";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_BREADCRUMB_KIND_OVERLAY: &str = "overlay";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_KEY_UP: &str = "key_up";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_RESIZE: &str = "resized";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_SCROLL: &str = "scroll";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_FOCUSED: &str = "focused";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_KEY_DOWN: &str = "key_down";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_IME_EVENT: &str = "ime";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_DEEP_LINK: &str = "deep_link";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_FILE_DROP: &str = "file_drop";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_GAMEPAD: &str = "gamepad";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_LIFECYCLE: &str = "lifecycle";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_SAFE_AREA: &str = "safe_area";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_POINTER_UP: &str = "pointer_up";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_TEXT_INPUT: &str = "text_input";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_SYSTEM_EVT: &str = "system_event";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_POINTER_DOWN: &str = "pointer_down";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_POINTER_MOVE: &str = "pointer_move";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_POINTER_LEAVE: &str = "pointer_leave";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_THEME_CHANGE: &str = "theme_changed";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_CLOSE_REQUEST: &str = "close_requested";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_POINTER_CANCEL: &str = "pointer_cancel";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_POINTER_LOCK: &str = "pointer_lock";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_EVENT_REDRAW_REQUEST: &str = "redraw_requested";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_IDLE_ENTERED_DETAIL: &str = "entered_idle";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const PANIC_IDLE_RESUMED_DETAIL: &str = "resumed_active";
