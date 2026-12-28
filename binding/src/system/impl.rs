use super::*;

/// Implements ambient reactive signal hooks on `SystemEventSubscription`.
impl ReactiveSystemEventExt for SystemEventSubscription {
    /// Returns the reactive `Signal<AppState>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive application lifecycle state signal.
    fn use_app_state() -> Signal<AppState> {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| ctx.get_app_state())
    }

    /// Returns the reactive `Signal<ThemeMode>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<ThemeMode>` - Reactive OS light/dark theme signal.
    fn use_system_theme() -> Signal<ThemeMode> {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| ctx.get_theme_mode())
    }

    /// Returns the reactive `Signal<NetworkStatus>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<NetworkStatus>` - Reactive network connectivity status signal.
    fn use_network_status() -> Signal<NetworkStatus> {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| ctx.get_network_status())
    }

    /// Returns the reactive `Signal<f32>` carrying current soft keyboard height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive keyboard height signal (`0.0` when hidden).
    fn use_keyboard_height() -> Signal<f32> {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| ctx.get_keyboard_height())
    }

    /// Returns the reactive `Signal<SafeAreaInsets>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive display safe-area insets signal.
    fn use_safe_area() -> Signal<SafeAreaInsets> {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| ctx.get_safe_area())
    }

    /// Returns the reactive `Signal<DeviceMotionSample>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<DeviceMotionSample>` - Reactive screen-aligned 6-DOF device motion signal.
    fn use_device_motion() -> Signal<DeviceMotionSample> {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| ctx.get_device_motion())
    }
}
