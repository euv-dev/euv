use super::*;

/// Invokes a snapshot of system event callbacks outside any hub or scene borrow.
///
/// # Arguments
///
/// - `Vec<SystemEventCallback>` - Ordered listener callbacks to invoke.
/// - `&SystemEvent` - Normalized system event payload.
fn invoke_system_callbacks(callbacks: Vec<SystemEventCallback>, event: &SystemEvent) {
    for callback in callbacks.into_iter() {
        if let Ok(mut func) = callback.try_borrow_mut() {
            func(event);
        }
    }
}

/// Dispatches `event` synchronously to all active (non-frozen) scoped system event listeners.
///
/// # Arguments
///
/// - `&SystemEvent` - Normalized system event payload.
pub(crate) fn dispatch_system_event_listeners(event: &SystemEvent) {
    let callbacks: Vec<SystemEventCallback> = SYSTEM_EVENT_HUB
        .try_with(|cell: &RefCell<SystemEventHub>| {
            cell.try_borrow()
                .map(|hub: Ref<'_, SystemEventHub>| hub.snapshot_active())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    invoke_system_callbacks(callbacks, event);
}

/// Dispatches `event` synchronously to listeners owned by any reactive scope within `scopes`.
///
/// # Arguments
///
/// - `&[ScopeId]` - Root scope identifiers defining the target page or component subtree.
/// - `&SystemEvent` - System event payload (`Appear` or `Disappear`).
pub(crate) fn dispatch_system_event_to_scopes(scopes: &[ScopeId], event: &SystemEvent) {
    let callbacks: Vec<SystemEventCallback> = SYSTEM_EVENT_HUB
        .try_with(|cell: &RefCell<SystemEventHub>| {
            cell.try_borrow()
                .map(|hub: Ref<'_, SystemEventHub>| hub.snapshot_for_scopes(scopes))
                .unwrap_or_default()
        })
        .unwrap_or_default();
    invoke_system_callbacks(callbacks, event);
}

/// Sanitizes a single sensor floating-point scalar, replacing non-finite values with `fallback` and clamping to `[-limit, limit]`.
///
/// # Arguments
///
/// - `f32` - Raw sensor scalar.
/// - `f32` - Symmetric physical clamp magnitude.
/// - `f32` - Replacement value when `value` is NaN or infinite.
///
/// # Returns
///
/// - `f32` - Finite clamped scalar.
#[must_use]
pub(crate) fn sanitize_motion_scalar(value: f32, limit: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(-limit, limit)
    } else {
        fallback
    }
}

/// Rotates a natural-portrait 3D device vector `(+X_right, +Y_up, +Z_out)` into the active screen's `(+X_right, +Y_up, +Z_out)` frame for display rotation angles `0`, `90`, `180`, or `270` degrees.
///
/// # Arguments
///
/// - `[f32; 3]` - Vector in natural device coordinates.
/// - `i32` - Display rotation angle in degrees (`0`, `90`, `180`, `270`, or negative equivalent).
///
/// # Returns
///
/// - `[f32; 3]` - Screen-aligned vector in `(+X_right, +Y_up, +Z_out)`.
#[must_use]
pub(crate) fn rotate_device_vec_to_screen_up(vec: [f32; 3], screen_angle_deg: i32) -> [f32; 3] {
    let norm_deg: i32 = screen_angle_deg.rem_euclid(360);
    let snapped: i32 = ((norm_deg + 45) / 90) % 4;
    let dx: f32 = vec[0];
    let dy: f32 = vec[1];
    let dz: f32 = vec[2];
    match snapped {
        1 => [-dy, dx, dz],
        2 => [-dx, -dy, dz],
        3 => [dy, -dx, dz],
        _ => [dx, dy, dz],
    }
}

/// Records the latest sanitized `DeviceMotionSample` on the current UI thread without heap allocation.
///
/// # Arguments
///
/// - `DeviceMotionSample` - Sanitized motion sensor sample.
pub(crate) fn record_latest_device_motion(sample: DeviceMotionSample) {
    let _: Result<(), _> = LATEST_DEVICE_MOTION.try_with(|cell: &Cell<DeviceMotionSample>| {
        cell.set(sample);
    });
}

/// Returns the most recent sanitized `DeviceMotionSample` dispatched on the current UI thread.
///
/// # Returns
///
/// - `DeviceMotionSample` - Latest sensor sample, or upright default when inactive.
#[must_use]
pub(crate) fn latest_device_motion() -> DeviceMotionSample {
    LATEST_DEVICE_MOTION
        .try_with(|cell: &Cell<DeviceMotionSample>| cell.get())
        .unwrap_or_default()
}

/// Clears all registered thread-local system event listeners when resetting the reactive runtime.
pub(crate) fn reset_system_event_hub() {
    let _: Result<(), _> = SYSTEM_EVENT_HUB.try_with(|cell: &RefCell<SystemEventHub>| {
        if let Ok(mut hub) = cell.try_borrow_mut() {
            hub.clear();
        }
    });
    let _: Result<(), _> = LATEST_DEVICE_MOTION.try_with(|cell: &Cell<DeviceMotionSample>| {
        cell.set(DeviceMotionSample::default());
    });
}

/// Subscribes a scoped listener invoked for every normalized cross-platform `SystemEvent`.
///
/// Automatically unregisters when the enclosing reactive `Scope` disposes.
///
/// # Arguments
///
/// - `CallbackFn` - Handler closure receiving `&SystemEvent`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Copyable handle supporting optional early `.unsubscribe()`.
pub(crate) fn on_system_event<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(&SystemEvent) + 'static,
{
    let owner_scope: Option<ScopeId> = with_runtime(
        |runtime_ref: &mut ReactiveRuntime| runtime_ref.current_scope_id(),
        None,
    );
    let callback: SystemEventCallback = Rc::new(RefCell::new(handler));
    let id: u64 = SYSTEM_EVENT_HUB
        .try_with(|cell: &RefCell<SystemEventHub>| {
            cell.try_borrow_mut()
                .map(|mut hub: RefMut<'_, SystemEventHub>| hub.register(owner_scope, callback))
                .unwrap_or(0)
        })
        .unwrap_or(0);
    let sub: SystemEventSubscription = SystemEventSubscription::new(id);
    if owner_scope.is_some() && id != 0 {
        on_cleanup(move || {
            sub.unsubscribe();
        });
    }
    sub
}

/// Subscribes a scoped handler invoked when the application window or current routed page appears.
///
/// # Arguments
///
/// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Appear`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_appear<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut() + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if matches!(event, SystemEvent::Appear) {
            handler();
        }
    })
}

/// Subscribes a scoped handler invoked when the application window or current routed page disappears.
///
/// # Arguments
///
/// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Disappear`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_disappear<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut() + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if matches!(event, SystemEvent::Disappear) {
            handler();
        }
    })
}

/// Subscribes a scoped handler invoked when the application enters active foreground execution.
///
/// # Arguments
///
/// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Foreground`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_foreground<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut() + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if matches!(event, SystemEvent::Foreground) {
            handler();
        }
    })
}

/// Subscribes a scoped handler invoked when the application enters background execution.
///
/// # Arguments
///
/// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Background`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_background<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut() + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if matches!(event, SystemEvent::Background) {
            handler();
        }
    })
}

/// Subscribes a scoped handler invoked when the application transitions to inactive status.
///
/// # Arguments
///
/// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Inactive`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_inactive<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut() + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if matches!(event, SystemEvent::Inactive) {
            handler();
        }
    })
}

/// Subscribes a scoped handler invoked when the application is terminating gracefully.
///
/// # Arguments
///
/// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Terminate`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_terminate<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut() + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if matches!(event, SystemEvent::Terminate) {
            handler();
        }
    })
}

/// Subscribes a scoped handler invoked whenever window focus changes.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving `true` on focus gain and `false` on focus loss.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_focus_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(bool) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::FocusChanged(focused) = event {
            handler(*focused);
        }
    })
}

/// Subscribes a scoped handler invoked whenever logical viewport size or DPI scale changes.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving `(width, height, scale_factor)`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_resize<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(f32, f32, f32) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::Resize {
            width,
            height,
            scale_factor,
        } = event
        {
            handler(*width, *height, *scale_factor);
        }
    })
}

/// Subscribes a scoped handler invoked whenever safe-area insets change.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving updated `SafeAreaInsets`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_safe_area_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(SafeAreaInsets) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::SafeAreaChanged(insets) = event {
            handler(*insets);
        }
    })
}

/// Subscribes a scoped handler invoked whenever screen orientation changes.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving updated `ScreenOrientation`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_orientation_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(ScreenOrientation) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::OrientationChanged(orient) = event {
            handler(*orient);
        }
    })
}

/// Subscribes a scoped handler invoked whenever host OS/browser light or dark theme changes.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving updated `ThemeMode`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_theme_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(ThemeMode) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::ThemeChanged(theme) = event {
            handler(*theme);
        }
    })
}

/// Subscribes a scoped handler invoked whenever host OS/browser preferred locale changes.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving the updated BCP-47 locale tag slice.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_locale_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(&str) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::LocaleChanged(locale) = event {
            handler(locale.as_str());
        }
    })
}

/// Subscribes a scoped handler invoked whenever soft keyboard visibility or height changes.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving `(visible, height_dp)`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_keyboard_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(bool, f32) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::KeyboardVisibilityChanged { visible, height } = event {
            handler(*visible, *height);
        }
    })
}

/// Subscribes a scoped handler invoked whenever the OS signals memory pressure.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving `MemoryPressure`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_memory_warning<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(MemoryPressure) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::MemoryWarning(pressure) = event {
            handler(*pressure);
        }
    })
}

/// Subscribes a scoped handler invoked whenever OS battery saver / low-power mode toggles.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving `true` when low-power mode is enabled.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_low_power_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(bool) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::LowPowerModeChanged(enabled) = event {
            handler(*enabled);
        }
    })
}

/// Subscribes a scoped handler invoked whenever host network connectivity status changes.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving updated `NetworkStatus`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_network_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(NetworkStatus) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::NetworkStatusChanged(status) = event {
            handler(*status);
        }
    })
}

/// Subscribes a scoped handler invoked whenever a system back gesture or key press occurs.
///
/// # Arguments
///
/// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::BackPressed`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_system_back<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut() + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if matches!(event, SystemEvent::BackPressed) {
            handler();
        }
    })
}

/// Subscribes a scoped handler invoked whenever the host OS delivers a deep link URI.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving the deep link URI slice.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_deep_link<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(&str) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::DeepLink(uri) = event {
            handler(uri.as_str());
        }
    })
}

/// Subscribes a scoped handler invoked whenever the system clipboard changes.
///
/// # Arguments
///
/// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::ClipboardChanged`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_clipboard_change<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut() + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if matches!(event, SystemEvent::ClipboardChanged) {
            handler();
        }
    })
}

/// Returns the reactive `Signal<AppState>` from the active ambient `Context`.
///
/// # Returns
///
/// - `Signal<AppState>` - Reactive application lifecycle state signal.
#[must_use]
pub(crate) fn use_app_state() -> Signal<AppState> {
    current_context().app_state_signal()
}

/// Returns the reactive `Signal<ThemeMode>` from the active ambient `Context`.
///
/// # Returns
///
/// - `Signal<ThemeMode>` - Reactive OS light/dark theme signal.
#[must_use]
pub(crate) fn use_system_theme() -> Signal<ThemeMode> {
    current_context().get_theme_mode()
}

/// Returns the reactive `Signal<NetworkStatus>` from the active ambient `Context`.
///
/// # Returns
///
/// - `Signal<NetworkStatus>` - Reactive network connectivity status signal.
#[must_use]
pub(crate) fn use_network_status() -> Signal<NetworkStatus> {
    current_context().get_network_status()
}

/// Returns the reactive `Signal<f32>` carrying current soft keyboard height in logical pixels.
///
/// # Returns
///
/// - `Signal<f32>` - Reactive keyboard height signal (`0.0` when hidden).
#[must_use]
pub(crate) fn use_keyboard_height() -> Signal<f32> {
    current_context().get_keyboard_height()
}

/// Subscribes a scoped handler invoked whenever a 6-DOF gyroscope/accelerometer sample arrives.
///
/// # Arguments
///
/// - `CallbackFn` - Callback receiving the sanitized screen-aligned `DeviceMotionSample`.
///
/// # Returns
///
/// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
pub(crate) fn on_device_motion<CallbackFn>(mut handler: CallbackFn) -> SystemEventSubscription
where
    CallbackFn: FnMut(DeviceMotionSample) + 'static,
{
    on_system_event(move |event: &SystemEvent| {
        if let SystemEvent::DeviceMotion(sample) = event {
            handler(*sample);
        }
    })
}

/// Returns the reactive `Signal<SafeAreaInsets>` from the active ambient `Context`.
///
/// # Returns
///
/// - `Signal<SafeAreaInsets>` - Reactive display safe-area insets signal.
#[must_use]
pub(crate) fn use_safe_area() -> Signal<SafeAreaInsets> {
    current_context().get_safe_area()
}

/// Returns the reactive `Signal<DeviceMotionSample>` from the active ambient `Context`.
///
/// # Returns
///
/// - `Signal<DeviceMotionSample>` - Reactive screen-aligned 6-DOF device motion signal.
#[must_use]
pub(crate) fn use_device_motion() -> Signal<DeviceMotionSample> {
    current_context().get_device_motion()
}

/// Requests Web browser gyroscope/accelerometer permission (required by iOS Safari inside a user gesture) and attaches sensor listeners.
///
/// On native targets this is a safe no-op returning `true` since hardware sensors are bridged directly via OS APIs.
///
/// # Returns
///
/// - `bool` - `true` when browser permission was requested/granted or sensors are natively managed.
#[must_use]
pub(crate) fn request_web_motion_permission() -> bool {
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_request_motion_permission_impl()
    }
    #[cfg(any(not(target_arch = "wasm32"), feature = "guest-wasm"))]
    {
        true
    }
}
