use super::*;

/// Reactive signal hook extensions on `SystemEventSubscription` backed by the ambient `Context`.
pub trait ReactiveSystemEventExt {
    /// Returns the reactive `Signal<AppState>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive application lifecycle state signal.
    #[must_use]
    fn use_app_state() -> Signal<AppState>;

    /// Returns the reactive `Signal<ThemeMode>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<ThemeMode>` - Reactive OS light/dark theme signal.
    #[must_use]
    fn use_system_theme() -> Signal<ThemeMode>;

    /// Returns the reactive `Signal<NetworkStatus>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<NetworkStatus>` - Reactive network connectivity status signal.
    #[must_use]
    fn use_network_status() -> Signal<NetworkStatus>;

    /// Returns the reactive `Signal<f32>` carrying current soft keyboard height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive keyboard height signal (`0.0` when hidden).
    #[must_use]
    fn use_keyboard_height() -> Signal<f32>;

    /// Returns the reactive `Signal<SafeAreaInsets>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive display safe-area insets signal.
    #[must_use]
    fn use_safe_area() -> Signal<SafeAreaInsets>;

    /// Returns the reactive `Signal<DeviceMotionSample>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<DeviceMotionSample>` - Reactive screen-aligned 6-DOF device motion signal.
    #[must_use]
    fn use_device_motion() -> Signal<DeviceMotionSample>;
}
