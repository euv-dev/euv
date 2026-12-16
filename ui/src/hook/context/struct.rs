use super::*;

/// Zero-sized namespace exposing fullscreen lifecycle and shell-chrome reveal controls.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EuvFullscreenContext;

/// Reactive UI state bundle shared across all `euv-ui` components.
#[derive(Clone, Data, Debug)]
pub struct UiThemeState {
    /// Reactive design scheme signal (supports live switching across all 17 schemes).
    #[get(type(copy))]
    pub(crate) scheme: Signal<DesignScheme>,
    /// Reactive resolved light/dark mode signal.
    #[get(type(copy))]
    pub(crate) mode: Signal<ThemeMode>,
    /// Reactive user appearance preference (`System`, `Light`, or `Dark`).
    #[get(type(copy))]
    #[set(skip)]
    pub(crate) mode_preference: Signal<ThemeModePreference>,
    /// Derived memoized `ThemeTokens` recomputed only when scheme or mode changes.
    #[get(type(copy))]
    pub(crate) tokens: Memo<ThemeTokens>,
}

/// Precomputed `(old, new)` semantic color lookup tables for one directed theme hop used by in-place remaps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ThemeRemapPairs {
    /// Background fill and gradient stop pairs in semantic priority order.
    pub(crate) surface: [(Color, Color); THEME_SURFACE_PAIR_COUNT],
    /// Border and focus ring stroke pairs in semantic priority order.
    pub(crate) border: [(Color, Color); THEME_BORDER_PAIR_COUNT],
    /// Text color pairs in semantic priority order.
    pub(crate) text: [(Color, Color); THEME_TEXT_PAIR_COUNT],
    /// Source theme geometry tokens.
    pub(crate) from_geometry: ThemeGeometry,
    /// Target theme geometry tokens.
    pub(crate) to_geometry: ThemeGeometry,
}

/// Lifetime guard deduplicating the root-attached external fullscreen exit observer per `Context` signal.
#[derive(Clone, Debug)]
pub(crate) struct FullscreenWatcherGuard {
    /// Watched `Context::immersive_fullscreen` signal identifier.
    pub(crate) signal_id: SignalId,
    /// Flag cleared by `on_cleanup` when the watched `SceneTree` root scope is disposed.
    pub(crate) alive: Rc<Cell<bool>>,
}

/// Registered synchronous shell chrome hooks auto-pruned when the owning shell disposes or its reactive runtime resets.
#[derive(Clone, CustomDebug)]
pub(crate) struct ShellChromePreRevealEntry {
    /// Monotonic registration identifier used to unregister on shell cleanup.
    pub(crate) id: u64,
    /// Shell liveness probe signal; when `try_get()` returns `None` the entry is stale and pruned automatically.
    pub(crate) liveness_sig: Signal<bool>,
    /// Synchronous callback immediately revealing top and bottom navigation chrome before a route switch begins.
    #[debug(skip)]
    pub(crate) pre_reveal: Rc<dyn Fn(bool)>,
    /// Lightweight callback attaching scroll auto-hide observers onto newly mounted outlet page scroll views.
    #[debug(skip)]
    pub(crate) sync_scroll_observers: Rc<dyn Fn()>,
}
