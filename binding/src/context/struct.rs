use super::*;

/// Lazily materialized per-field reactive signal mirrors attached to a `Context`.
#[derive(Debug)]
pub(crate) struct ContextReactiveSignals {
    /// Reactive runtime epoch matching `owner_scope` and all populated signal slots.
    pub(crate) epoch: u64,
    /// Detached ownership scope holding all lazily created context signals and bidirectional watcher effects.
    pub(crate) owner_scope: Option<Scope>,
    /// Responsive breakpoint signal.
    pub(crate) breakpoint: Option<Signal<Breakpoint>>,
    /// Logical viewport size signal.
    pub(crate) viewport_size: Option<Signal<Size>>,
    /// Active theme mode signal.
    pub(crate) theme_mode: Option<Signal<ThemeMode>>,
    /// OS dark preference signal.
    pub(crate) system_prefers_dark: Option<Signal<bool>>,
    /// Display safe-area insets signal.
    pub(crate) safe_area: Option<Signal<SafeAreaInsets>>,
    /// Latest gesture event signal.
    pub(crate) gesture: Option<Signal<Option<GestureEvent>>>,
    /// Live horizontal route-swipe drag offset signal.
    pub(crate) swipe_drag_offset: Option<Signal<f32>>,
    /// Monotonic system-back navigation trigger signal.
    pub(crate) system_back: Option<Signal<u64>>,
    /// Optional FPS cap signal.
    pub(crate) fps_limit: Option<Signal<Option<u32>>>,
    /// Smoothed live FPS signal.
    pub(crate) live_fps: Option<Signal<f32>>,
    /// Active presented FPS signal.
    pub(crate) present_fps: Option<Signal<f32>>,
    /// Idle-frame state signal.
    pub(crate) is_idle: Option<Signal<bool>>,
    /// Display refresh rate signal in Hertz.
    pub(crate) display_refresh_rate: Option<Signal<f32>>,
    /// Active multi-touch contacts signal.
    pub(crate) active_touches: Option<Signal<Vec<(u64, Point)>>>,
    /// Graceful exit-request flag signal.
    pub(crate) exit_requested: Option<Signal<bool>>,
    /// Canonical application lifecycle state signal.
    pub(crate) app_state: Option<Signal<AppState>>,
    /// Network reachability status signal.
    pub(crate) network_status: Option<Signal<NetworkStatus>>,
    /// Soft keyboard visibility flag signal.
    pub(crate) keyboard_visible: Option<Signal<bool>>,
    /// Soft keyboard logical height signal.
    pub(crate) keyboard_height: Option<Signal<f32>>,
    /// Screen orientation signal.
    pub(crate) orientation: Option<Signal<ScreenOrientation>>,
    /// OS low-power mode flag signal.
    pub(crate) low_power_mode: Option<Signal<bool>>,
    /// Active BCP-47 locale tag signal.
    pub(crate) locale: Option<Signal<String>>,
    /// Primary window focus state signal.
    pub(crate) window_focused: Option<Signal<bool>>,
    /// Immersive fullscreen mode flag signal.
    pub(crate) is_immersive_fullscreen: Option<Signal<bool>>,
    /// Screen-aligned 6-DOF device motion sample signal.
    pub(crate) device_motion: Option<Signal<DeviceMotionSample>>,
    /// Latest deep-link launch/runtime URI event signal.
    pub(crate) deep_link: Option<Signal<Option<DeepLinkEvent>>>,
}

/// Fast non-cryptographic 64-bit FxHash accumulator used for keyed child reconciliation tables.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct KeyedFxHasher {
    /// Rolling 64-bit hash state.
    pub(crate) state: u64,
}

/// Extension bag payload bridging an imperative `Context` to lazy bidirectional reactive signals.
#[derive(Debug)]
pub(crate) struct ContextReactiveExt {
    /// Epoch-tracked lazy signal table and detached ownership scope.
    pub(crate) signals: RefCell<ContextReactiveSignals>,
    /// Non-owning handle back to `ContextShared` preventing `Rc` cycles.
    pub(crate) weak_ctx: WeakContextState,
    /// Registered `Context::on_state_change` listener identifier (`0` before registration).
    pub(crate) listener_id: Cell<u64>,
}
