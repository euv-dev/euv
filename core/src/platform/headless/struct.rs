use super::*;

/// Simulated window record held by `HeadlessPlatform`.
#[derive(Clone, Data, Debug)]
pub struct HeadlessWindowRecord {
    /// Current window configuration.
    pub(crate) config: WindowConfig,
    /// Current live window metrics and state.
    #[get(type(copy))]
    pub(crate) state: WindowState,
    /// Active cursor icon hint.
    #[get(type(copy))]
    pub(crate) cursor: CursorIcon,
    /// Last presented RGBA8 framebuffer snapshot.
    pub(crate) last_frame: Framebuffer,
    /// Count of frames presented to this window.
    #[get(type(copy))]
    pub(crate) present_count: u64,
    /// Whether the system soft keyboard / IME is currently active for this window.
    #[get(type(copy))]
    pub(crate) ime_active: bool,
    /// Logical screen rectangle of the active IME input anchor.
    #[get(type(copy))]
    pub(crate) ime_rect: Rect,
    /// Whether pointer lock is currently enabled on this simulated window.
    #[get(type(copy))]
    pub(crate) pointer_locked: bool,
}

/// Deterministic offscreen platform backend available on all targets for CI and pixel-parity testing.
#[derive(Clone, Data, Debug)]
pub struct HeadlessPlatform {
    /// Emulated platform identity (defaults to `PlatformKind::Headless`, can emulate any of the 7 targets).
    #[get(type(copy))]
    pub(crate) emulated_kind: PlatformKind,
    /// Simulated DPI scale factor applied to newly created windows.
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Simulated safe-area insets applied to newly created windows.
    #[get(type(copy))]
    pub(crate) safe_area: SafeAreaInsets,
    /// Simulated OS theme mode.
    #[get(type(copy))]
    pub(crate) theme: ThemeMode,
    /// Simulated display refresh rate in Hertz (`60.0` default; supports `90.0`/`120.0`/`144.0`/`240.0` testing).
    #[get(type(copy))]
    pub(crate) refresh_rate_hz: f32,
    /// Monotonic window ID allocator.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_id: u64,
    /// Active simulated windows indexed by `WindowId`.
    pub(crate) windows: HashMap<WindowId, HeadlessWindowRecord>,
    /// Injected event queue drained on `poll_events()`.
    pub(crate) pending_events: Vec<WindowEvent>,
    /// In-memory clipboard storage.
    #[get(skip)]
    pub(crate) clipboard: Option<String>,
    /// Whether the frame pump is currently paused for background freeze.
    #[get(type(copy))]
    pub(crate) pump_paused: bool,
    /// Count of blocking `wait_for_events()` invocations recorded during background sleep.
    #[get(type(copy))]
    pub(crate) wait_calls: u64,
    /// When `true`, snapshots each presented framebuffer for offscreen pixel inspection (`false` avoids multi-MB per-frame clones).
    #[get(type(copy))]
    pub(crate) capture_last_frame: bool,
    /// Active swapchain presentation synchronization mode (`PresentMode::VSync` device-max-refresh default).
    #[get(type(copy))]
    pub(crate) active_present_mode: PresentMode,
    /// Isolated in-memory (or explicitly injected) persistent key-value storage handle.
    pub(crate) storage: PlatformStorageHandle,
    /// Last accessibility tree snapshot synchronized to this headless platform backend.
    #[get(skip)]
    pub(crate) last_a11y_tree: Option<Arc<A11yTree>>,
    /// Whether automatic per-frame accessibility tree synchronization is enabled for headless inspection.
    #[get(type(copy))]
    pub(crate) a11y_sync_enabled: bool,
    /// Recorded live accessibility announcements emitted during headless testing.
    pub(crate) a11y_announcements: Vec<A11yAnnouncement>,
    /// Simulated host OS/browser accessibility preferences.
    #[get(type(copy))]
    pub(crate) a11y_preferences: A11yPreferences,
    /// Queued synthetic assistive-technology actions awaiting `poll_accessibility_actions()`.
    pub(crate) pending_a11y_actions: Vec<A11yActionRequest>,
}
