use super::*;

/// Serializable v1 application state snapshot preserved losslessly across full-app WASM hot-swaps and rollbacks.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct ShowcaseHotSwapStateV1 {
    /// State schema version (`SHOWCASE_HOT_SWAP_SCHEMA_V1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Active showcase route path (e.g. `"/"`, `"/settings"`, `"/reactive"`).
    pub(crate) route: String,
    /// Active `DesignScheme::all()` palette index.
    #[get(type(copy))]
    pub(crate) theme_scheme_idx: usize,
    /// Active `ThemeModePreference` discriminant (`0 = Light`, `1 = Dark`, `2 = System`).
    #[get(type(copy))]
    pub(crate) theme_mode_pref: u8,
    /// Active BCP-47 locale tag (e.g. `"en-US"`).
    pub(crate) locale: String,
    /// Interactive `/reactive` counter value.
    #[get(type(copy))]
    pub(crate) reactive_counter: i32,
    /// Independent `/dynamic` sibling counter value.
    #[get(type(copy))]
    pub(crate) sibling_counter: i32,
    /// Controlled `/forms` username input value.
    pub(crate) forms_username: String,
    /// Controlled `/forms` bio textarea value.
    pub(crate) forms_bio: String,
    /// Controlled `/forms` numeric stepper value.
    #[get(type(copy))]
    pub(crate) forms_stepper: i64,
    /// Active `/data` virtualized list vertical scroll offset in logical pixels.
    #[get(type(copy))]
    pub(crate) list_scroll_y: f32,
    /// Whether shell chrome auto-hides on scroll.
    #[get(type(copy))]
    pub(crate) auto_hide_chrome: bool,
    /// Whether the live FPS HUD badge is visible.
    #[get(type(copy))]
    pub(crate) show_fps_hud: bool,
    /// Whether horizontal swipe route navigation is enabled.
    #[get(type(copy))]
    pub(crate) swipe_routing: bool,
    /// Whether reduced-motion accessibility mode is active.
    #[get(type(copy))]
    pub(crate) reduced_motion: bool,
    /// Whether adaptive render auto-switching is enabled.
    #[get(type(copy))]
    pub(crate) adaptive_auto_switch: bool,
}

/// Full-App Dynamic WASM ABI v2 guest implementation running the real mounted `euv-showcase` `App` and all 27 interactive showcase routes.
#[derive(Data)]
pub struct ExampleGuestApp {
    /// Mounted real `euv::App` executing `SceneTree`, `Taffy`, and `PaintPass` inside the guest sandbox.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) app: Option<Box<App>>,
    /// Live reactive `ShowcaseState` backing all 27 interactive showcase pages inside the guest sandbox.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) showcase_state: Option<ShowcaseState>,
    /// Synchronized showcase state snapshot transferred across hot-swaps.
    pub(crate) state: ShowcaseHotSwapStateV1,
    /// Initial host environment metadata delivered via `euv_app_init`.
    pub(crate) host_init: GuestHostInit,
    /// Logical guest application version string.
    pub(crate) app_version: String,
    /// Most recent logical viewport width rendered.
    #[get(type(copy))]
    pub(crate) viewport_width: f32,
    /// Most recent logical viewport height rendered.
    #[get(type(copy))]
    pub(crate) viewport_height: f32,
    /// Most recent display DPI scale factor rendered.
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Whether host OS dark mode is currently reported active.
    #[get(type(copy))]
    pub(crate) host_dark_mode: bool,
    /// Dirty flag requesting a fresh `DisplayList` on the next `render` call.
    #[get(type(copy))]
    pub(crate) dirty: bool,
    /// Cumulative elapsed simulation time in seconds.
    #[get(type(copy))]
    pub(crate) elapsed_secs: f32,
    /// Most recent host wall-clock timestamp in milliseconds.
    #[get(type(copy))]
    pub(crate) now_ms: f64,
    /// Total host events processed by this guest instance.
    #[get(type(copy))]
    pub(crate) event_count: u64,
    /// Total non-skipped display-list frames rendered by this guest instance.
    #[get(type(copy))]
    pub(crate) frame_count: u64,
    /// Accumulated host frame delta in seconds forwarded from `tick` into the next `render` pass.
    #[get(type(copy))]
    pub(crate) pending_dt_secs: f32,
}
