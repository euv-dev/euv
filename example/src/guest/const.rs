/// Binary magic prefix for serialized `ShowcaseHotSwapStateV1` payloads.
pub const SHOWCASE_HOT_SWAP_MAGIC: [u8; 4] = *b"ESHS";

/// Current schema version for `ShowcaseHotSwapStateV1`.
pub const SHOWCASE_HOT_SWAP_SCHEMA_V1: u32 = 1;

/// Default BCP-47 locale tag used by `ShowcaseState` and `ExampleGuestApp`.
pub const SHOWCASE_DEFAULT_LOCALE: &str = "en-US";

/// Maximum UTF-8 string length accepted inside a decoded `ShowcaseHotSwapStateV1` field.
pub(crate) const SHOWCASE_HOT_SWAP_MAX_STR_BYTES: usize = 65_536;

/// Default showcase route used when `ShowcaseHotSwapStateV1` is constructed cleanly.
pub(crate) const GUEST_DEFAULT_ROUTE: &str = "/";

/// Default demo username used when `ShowcaseHotSwapStateV1` is constructed cleanly.
pub(crate) const GUEST_DEFAULT_USERNAME: &str = "euv-developer";

/// Default demo bio text used when `ShowcaseHotSwapStateV1` is constructed cleanly.
pub(crate) const GUEST_DEFAULT_BIO: &str = "Zero-WebView native Rust UI";

/// Default reactive counter seed matching `ReactiveSignals::create`.
pub(crate) const GUEST_DEFAULT_REACTIVE_COUNTER: i32 = 1;

/// Default stepper seed matching `FormsSignals::create`.
pub(crate) const GUEST_DEFAULT_FORMS_STEPPER: i64 = 4;

/// Default virtual list scroll offset matching `DataSignals::create`.
pub(crate) const GUEST_DEFAULT_SCROLL_Y: f32 = 640.0;

/// Diagnostic field name for non-finite scroll offset validation.
pub(crate) const GUEST_FIELD_SCROLL_Y: &str = "list_scroll_y";

/// Diagnostic field name for oversized string fields during snapshot decode.
pub(crate) const GUEST_FIELD_SNAPSHOT_STR: &str = "showcase_snapshot_str";

/// Diagnostic field name for invalid theme mode preference tags.
pub(crate) const GUEST_FIELD_THEME_MODE_PREF: &str = "theme_mode_pref";

/// Custom event channel navigating `ExampleGuestApp` to a route path payload.
pub(crate) const GUEST_CHANNEL_NAVIGATE: &str = "navigate";

/// Custom event channel switching `ExampleGuestApp` locale to a UTF-8 tag payload.
pub(crate) const GUEST_CHANNEL_LOCALE: &str = "locale";

/// Custom event channel toggling light/dark theme mode inside `ExampleGuestApp`.
pub(crate) const GUEST_CHANNEL_TOGGLE_THEME: &str = "toggle_theme";

/// Custom event channel incrementing the reactive demo counter inside `ExampleGuestApp`.
pub(crate) const GUEST_CHANNEL_INC_COUNTER: &str = "increment_counter";

/// Header brand prefix rendered by `ExampleGuestApp`.
pub(crate) const GUEST_UI_BRAND: &str = "Euv Studio";

/// Status badge text rendered in the `ExampleGuestApp` topbar.
pub(crate) const GUEST_UI_BADGE_ACTIVE: &str = "Full-App Hot Update Active";

/// Topbar height in logical pixels for the guest display-list shell.
pub(crate) const GUEST_UI_TOPBAR_HEIGHT: f32 = 52.0;

/// Sidebar width in logical pixels on desktop viewports.
pub(crate) const GUEST_UI_SIDEBAR_WIDTH: f32 = 220.0;

/// Breakpoint width in logical pixels above which `ExampleGuestApp` renders its sidebar.
pub(crate) const GUEST_UI_DESKTOP_BREAKPOINT: f32 = 768.0;

/// Ordered route navigation tabs rendered by `ExampleGuestApp`.
pub(crate) const GUEST_NAV_ROUTES: [(&str, &str); 6] = [
    ("/", "Overview"),
    ("/reactive", "Reactivity"),
    ("/forms", "Forms"),
    ("/data", "Data List"),
    ("/dynamic", "Dynamic OTA"),
    ("/settings", "Settings"),
];
