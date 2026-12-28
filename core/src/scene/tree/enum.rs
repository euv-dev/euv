use super::*;

/// Discriminant identifying an imperative state field owned by `Context`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ContextStateField {
    /// Responsive viewport breakpoint.
    Breakpoint,
    /// Logical viewport dimensions.
    ViewportSize,
    /// Active application theme mode.
    ThemeMode,
    /// Host OS dark-mode preference flag.
    SystemPrefersDark,
    /// Active display safe-area insets.
    SafeArea,
    /// Most recent recognized gesture event.
    Gesture,
    /// Live interactive horizontal swipe drag displacement.
    SwipeDragOffset,
    /// Monotonic OS/edge system-back counter.
    SystemBack,
    /// Optional FPS cap (`None` = unlimited).
    FpsLimit,
    /// Smoothed rendered FPS telemetry.
    LiveFps,
    /// Idle-aware presented FPS telemetry.
    PresentFps,
    /// Whether the frame loop is currently idle.
    IsIdle,
    /// Hardware display refresh rate in Hertz.
    DisplayRefreshRate,
    /// Live active touch/pointer contact snapshot.
    ActiveTouches,
    /// Graceful exit requested flag.
    ExitRequested,
    /// Canonical cross-platform application lifecycle state.
    AppState,
    /// Network reachability status.
    NetworkStatus,
    /// Soft virtual keyboard visibility flag.
    KeyboardVisible,
    /// Soft virtual keyboard height in logical pixels.
    KeyboardHeight,
    /// Current screen or window orientation.
    Orientation,
    /// Host OS low-power / battery saver flag.
    LowPowerMode,
    /// Active BCP-47 preferred locale string.
    Locale,
    /// Primary window input focus flag.
    WindowFocused,
    /// Immersive fullscreen active flag.
    ImmersiveFullscreen,
    /// Live 6-DOF device motion sensor sample.
    DeviceMotion,
    /// Most recent deep link event received by the application.
    DeepLink,
}
