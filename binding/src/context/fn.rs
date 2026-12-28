use super::*;

/// Creates a signal inside detached `scope` whose mutations automatically synchronize back into `euv-core`.
///
/// # Arguments
///
/// - `Scope` - Detached ownership scope holding the signal and watcher effect.
/// - `ValueType` - Initial signal value.
/// - `SetterFn` - Cycle-free weak setter updating the owning imperative `Context`.
///
/// # Returns
///
/// - `Signal<ValueType>` - Created bidirectional reactive signal.
pub(crate) fn create_bidir_signal<ValueType, SetterFn>(
    scope: Scope,
    initial: ValueType,
    set_core: SetterFn,
) -> Signal<ValueType>
where
    ValueType: Clone + Default + 'static,
    SetterFn: Fn(ValueType) -> bool + 'static,
{
    scope.enter(|| {
        ReactiveRuntime::untracked(|| {
            let sig: Signal<ValueType> = Signal::new(initial);
            let mut initialized: bool = false;
            let _: Effect = Effect::new(move || {
                let next_val: ValueType = sig.get();
                if !initialized {
                    initialized = true;
                    return;
                }
                let _: bool = set_core(next_val);
            });
            sig
        })
    })
}

/// Registers a reactive tracking edge on the lazy signal corresponding to `field` without cloning its value.
///
/// # Arguments
///
/// - `&Context` - Active imperative context being read.
/// - `ContextStateField` - Field identifier read by the caller.
pub(crate) fn touch_context_signal_for_field(ctx: &Context, field: ContextStateField) {
    match field {
        ContextStateField::Breakpoint => {
            ctx.get_breakpoint().with_ref(|_: &Breakpoint| {});
        }
        ContextStateField::ViewportSize => {
            ctx.get_viewport_size().with_ref(|_: &Size| {});
        }
        ContextStateField::ThemeMode => {
            ctx.get_theme_mode().with_ref(|_: &ThemeMode| {});
        }
        ContextStateField::SystemPrefersDark => {
            ctx.get_system_prefers_dark().with_ref(|_: &bool| {});
        }
        ContextStateField::SafeArea => {
            ctx.get_safe_area().with_ref(|_: &SafeAreaInsets| {});
        }
        ContextStateField::Gesture => {
            ctx.get_gesture().with_ref(|_: &Option<GestureEvent>| {});
        }
        ContextStateField::SwipeDragOffset => {
            ctx.get_swipe_drag_offset().with_ref(|_: &f32| {});
        }
        ContextStateField::SystemBack => {
            ctx.get_system_back().with_ref(|_: &u64| {});
        }
        ContextStateField::FpsLimit => {
            ctx.get_fps_limit().with_ref(|_: &Option<u32>| {});
        }
        ContextStateField::LiveFps => {
            ctx.get_live_fps().with_ref(|_: &f32| {});
        }
        ContextStateField::PresentFps => {
            ctx.get_present_fps().with_ref(|_: &f32| {});
        }
        ContextStateField::IsIdle => {
            ctx.get_is_idle().with_ref(|_: &bool| {});
        }
        ContextStateField::DisplayRefreshRate => {
            ctx.get_display_refresh_rate().with_ref(|_: &f32| {});
        }
        ContextStateField::ActiveTouches => {
            ctx.get_active_touches()
                .with_ref(|_: &Vec<(u64, Point)>| {});
        }
        ContextStateField::ExitRequested => {
            ctx.get_exit_requested().with_ref(|_: &bool| {});
        }
        ContextStateField::AppState => {
            ctx.get_app_state().with_ref(|_: &AppState| {});
        }
        ContextStateField::NetworkStatus => {
            ctx.get_network_status().with_ref(|_: &NetworkStatus| {});
        }
        ContextStateField::KeyboardVisible => {
            ctx.get_keyboard_visible().with_ref(|_: &bool| {});
        }
        ContextStateField::KeyboardHeight => {
            ctx.get_keyboard_height().with_ref(|_: &f32| {});
        }
        ContextStateField::Orientation => {
            ctx.get_orientation().with_ref(|_: &ScreenOrientation| {});
        }
        ContextStateField::LowPowerMode => {
            ctx.get_low_power_mode().with_ref(|_: &bool| {});
        }
        ContextStateField::Locale => {
            ctx.get_locale().with_ref(|_: &String| {});
        }
        ContextStateField::WindowFocused => {
            ctx.get_window_focused().with_ref(|_: &bool| {});
        }
        ContextStateField::ImmersiveFullscreen => {
            ctx.get_is_immersive_fullscreen().with_ref(|_: &bool| {});
        }
        ContextStateField::DeviceMotion => {
            ctx.get_device_motion()
                .with_ref(|_: &DeviceMotionSample| {});
        }
        ContextStateField::DeepLink => {
            ctx.get_deep_link().with_ref(|_: &Option<DeepLinkEvent>| {});
        }
    }
}
