use super::*;

/// Reactive signal, dynamic binding, and panic-isolating error boundary extensions on pure imperative `Context`.
pub trait ReactiveContextExt {
    /// Returns the reactive `Signal<Breakpoint>` for the active viewport breakpoint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Breakpoint>` - Reactive viewport breakpoint signal.
    #[must_use]
    fn get_breakpoint(&self) -> Signal<Breakpoint>;

    /// Returns the reactive `Signal<Size>` for the active logical viewport size.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Size>` - Reactive logical viewport size signal.
    #[must_use]
    fn get_viewport_size(&self) -> Signal<Size>;

    /// Returns the reactive `Signal<ThemeMode>` for the active light/dark theme mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<ThemeMode>` - Reactive theme mode signal.
    #[must_use]
    fn get_theme_mode(&self) -> Signal<ThemeMode>;

    /// Returns the reactive `Signal<bool>` indicating whether the host OS prefers Dark mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive OS dark-mode preference signal.
    #[must_use]
    fn get_system_prefers_dark(&self) -> Signal<bool>;

    /// Returns the reactive `Signal<SafeAreaInsets>` for display safe-area insets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive safe-area insets signal.
    #[must_use]
    fn get_safe_area(&self) -> Signal<SafeAreaInsets>;

    /// Returns the reactive `Signal<Option<GestureEvent>>` for the most recent recognized gesture.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<GestureEvent>>` - Reactive gesture event signal.
    #[must_use]
    fn get_gesture(&self) -> Signal<Option<GestureEvent>>;

    /// Returns the reactive `Signal<f32>` tracking live horizontal edge-swipe drag offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive swipe drag offset signal.
    #[must_use]
    fn get_swipe_drag_offset(&self) -> Signal<f32>;

    /// Returns the reactive `Signal<u64>` incremented on each system-back gesture or key press.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Reactive system-back counter signal.
    #[must_use]
    fn get_system_back(&self) -> Signal<u64>;

    /// Returns the reactive `Signal<Option<u32>>` for the configured optional FPS limit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<u32>>` - Reactive optional FPS cap signal.
    #[must_use]
    fn get_fps_limit(&self) -> Signal<Option<u32>>;

    /// Returns the reactive `Signal<f32>` for the live rendered FPS counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive live FPS signal.
    #[must_use]
    fn get_live_fps(&self) -> Signal<f32>;

    /// Returns the reactive `Signal<f32>` for the active presented FPS counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive presented FPS signal.
    #[must_use]
    fn get_present_fps(&self) -> Signal<f32>;

    /// Returns the reactive `Signal<bool>` indicating whether the app is settled in foreground idle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive idle-state signal.
    #[must_use]
    fn get_is_idle(&self) -> Signal<bool>;

    /// Returns the reactive `Signal<f32>` carrying the host display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive display refresh rate signal.
    #[must_use]
    fn get_display_refresh_rate(&self) -> Signal<f32>;

    /// Returns the reactive `Signal<Vec<(u64, Point)>>` of active multi-touch contacts.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<(u64, Point)>>` - Reactive active touches signal.
    #[must_use]
    fn get_active_touches(&self) -> Signal<Vec<(u64, Point)>>;

    /// Returns the reactive `Signal<bool>` indicating whether graceful application exit was requested.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive exit-requested signal.
    #[must_use]
    fn get_exit_requested(&self) -> Signal<bool>;

    /// Returns the reactive `Signal<AppState>` for the application lifecycle state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive application lifecycle signal.
    #[must_use]
    fn get_app_state(&self) -> Signal<AppState>;

    /// Returns the reactive `Signal<NetworkStatus>` for host network connectivity state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<NetworkStatus>` - Reactive network status signal.
    #[must_use]
    fn get_network_status(&self) -> Signal<NetworkStatus>;

    /// Returns the reactive `Signal<bool>` indicating whether the soft keyboard is visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive keyboard visibility signal.
    #[must_use]
    fn get_keyboard_visible(&self) -> Signal<bool>;

    /// Returns the reactive `Signal<f32>` carrying soft keyboard height in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive keyboard height signal.
    #[must_use]
    fn get_keyboard_height(&self) -> Signal<f32>;

    /// Returns the reactive `Signal<ScreenOrientation>` for current screen orientation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<ScreenOrientation>` - Reactive orientation signal.
    #[must_use]
    fn get_orientation(&self) -> Signal<ScreenOrientation>;

    /// Returns the reactive `Signal<bool>` indicating whether OS low-power mode is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive low-power mode signal.
    #[must_use]
    fn get_low_power_mode(&self) -> Signal<bool>;

    /// Returns the reactive `Signal<String>` carrying the active BCP-47 locale tag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Reactive locale signal.
    #[must_use]
    fn get_locale(&self) -> Signal<String>;

    /// Returns the reactive `Signal<bool>` indicating whether the primary window has OS focus.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive window focus signal.
    #[must_use]
    fn get_window_focused(&self) -> Signal<bool>;

    /// Returns the reactive `Signal<bool>` indicating whether immersive fullscreen is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive immersive fullscreen signal.
    #[must_use]
    fn get_is_immersive_fullscreen(&self) -> Signal<bool>;

    /// Returns the reactive `Signal<DeviceMotionSample>` carrying live 6-DOF device motion samples.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<DeviceMotionSample>` - Reactive device motion signal.
    #[must_use]
    fn get_device_motion(&self) -> Signal<DeviceMotionSample>;

    /// Returns the reactive `Signal<Option<DeepLinkEvent>>` carrying the latest deep-link event.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<DeepLinkEvent>>` - Reactive deep-link signal.
    #[must_use]
    fn get_deep_link(&self) -> Signal<Option<DeepLinkEvent>>;

    /// Alias returning `get_safe_area()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive safe-area insets signal.
    #[must_use]
    fn safe_area_signal(&self) -> Signal<SafeAreaInsets>;

    /// Alias returning `get_system_prefers_dark()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive OS dark-mode preference signal.
    #[must_use]
    fn system_prefers_dark_signal(&self) -> Signal<bool>;

    /// Alias returning `get_app_state()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive application lifecycle signal.
    #[must_use]
    fn app_state_signal(&self) -> Signal<AppState>;

    /// Alias returning `get_is_immersive_fullscreen()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive immersive fullscreen signal.
    #[must_use]
    fn immersive_fullscreen_signal(&self) -> Signal<bool>;

    /// Creates a `Text` node bound to a reactive producer closure and attaches its disposal `Scope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable build context.
    /// - `Style` - Text node style.
    /// - `CallbackFn` - Reactive text producer closure.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created reactive text node handle.
    fn reactive_text<CallbackFn>(&mut self, style: Style, producer: CallbackFn) -> NodeId
    where
        CallbackFn: FnMut() -> String + 'static;

    /// Binds a reactive `Style` closure to `node_id` and attaches its disposal `Scope` automatically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable build context.
    /// - `NodeId` - Target scene node handle.
    /// - `CallbackFn` - Reactive style producer closure.
    fn bind_style<CallbackFn>(&mut self, node_id: NodeId, producer: CallbackFn)
    where
        CallbackFn: FnMut() -> Style + 'static;

    /// Binds a reactive child-list builder closure to `host` with automatic disposal of prior subtrees.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable build context.
    /// - `NodeId` - Host container node handle.
    /// - `CallbackFn` - Reactive zero-argument builder returning child `NodeId` values.
    fn bind_children<CallbackFn>(&mut self, host: NodeId, builder: CallbackFn)
    where
        CallbackFn: FnMut() -> Vec<NodeId> + 'static;

    /// Mounts a keyed reactive child list reconciling items in O(N) by key `KeyType`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable build context.
    /// - `NodeId` - Host container node handle.
    /// - `Items` - Reactive producer returning ordered item values `Vec<ValueType>`.
    /// - `KeyFn` - Pure key extractor mapping `&ValueType` to `KeyType`.
    /// - `RenderFn` - Item builder mounting one child `NodeId` for a newly inserted item.
    fn bind_children_keyed<ValueType, KeyType, Items, KeyFn, RenderFn>(
        &mut self,
        host: NodeId,
        items_fn: Items,
        key_fn: KeyFn,
        render_fn: RenderFn,
    ) where
        ValueType: 'static,
        KeyType: Eq + Hash + 'static,
        Items: FnMut() -> Vec<ValueType> + 'static,
        KeyFn: FnMut(&ValueType) -> KeyType + 'static,
        RenderFn: FnMut(ValueType) -> NodeId + 'static;

    /// Mounts a zero-cost-happy-path panic-isolating error boundary protecting mount, reactive effects, events, and canvas paint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable build context.
    /// - `SceneErrorBoundaryConfig` - Boundary name, limits, optional style, reset key, and error hook.
    /// - `ContentFn` - Protected subtree builder executed inside the boundary isolation domain.
    /// - `FallbackFn` - Fallback builder invoked on panic with `(&FaultRecord, ErrorBoundaryTelemetry, ErrorBoundaryRetryHandle)`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Host container node isolating descendant panics.
    #[must_use]
    fn mount_error_boundary<ContentFn, FallbackFn>(
        &mut self,
        config: SceneErrorBoundaryConfig,
        content_builder: ContentFn,
        fallback_builder: FallbackFn,
    ) -> NodeId
    where
        ContentFn: FnMut() -> NodeId + 'static,
        FallbackFn: FnMut(&FaultRecord, ErrorBoundaryTelemetry, ErrorBoundaryRetryHandle) -> NodeId
            + 'static;
}

/// Reactive reset-key signal extension on `SceneErrorBoundaryConfig`.
pub trait ReactiveErrorBoundaryConfigExt {
    /// Sets or clears the optional reactive reset-key `Signal<u64>` stored on this configuration.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable configuration reference.
    /// - `Option<Signal<u64>>` - Optional reactive reset-key signal.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable configuration reference for chaining.
    fn set_reset_key(&mut self, value: Option<Signal<u64>>) -> &mut Self;

    /// Returns the optional reactive reset-key `Signal<u64>` configured on this boundary, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<Signal<u64>>` - Stored reactive reset-key signal.
    #[must_use]
    fn get_reset_key(&self) -> Option<Signal<u64>>;
}
