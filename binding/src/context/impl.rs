use super::*;

/// Fast 64-bit FxHash implementation for keyed child reconciliation maps.
impl Hasher for KeyedFxHasher {
    /// Finalizes and returns the accumulated 64-bit hash state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hasher reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Final 64-bit hash value.
    #[inline(always)]
    fn finish(&self) -> u64 {
        let Self { state } = *self;
        state
    }

    /// Mixes an arbitrary byte slice into the FxHash accumulator in 8-byte words.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hasher reference.
    /// - `&[u8]` - Input byte slice.
    #[inline]
    fn write(&mut self, mut bytes: &[u8]) {
        const FX_SEED_K: u64 = 0x517c_c1b7_2722_0a95;
        let Self { state } = self;
        while bytes.len() >= 8 {
            let word: u64 = u64::from_ne_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]);
            *state = (state.rotate_left(5) ^ word).wrapping_mul(FX_SEED_K);
            bytes = &bytes[8..];
        }
        if bytes.len() >= 4 {
            let word: u64 = u32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as u64;
            *state = (state.rotate_left(5) ^ word).wrapping_mul(FX_SEED_K);
            bytes = &bytes[4..];
        }
        for &byte in bytes {
            *state = (state.rotate_left(5) ^ (byte as u64)).wrapping_mul(FX_SEED_K);
        }
    }

    /// Mixes a 64-bit unsigned integer directly into the FxHash accumulator.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hasher reference.
    /// - `u64` - Input word.
    #[inline(always)]
    fn write_u64(&mut self, value: u64) {
        const FX_SEED_K: u64 = 0x517c_c1b7_2722_0a95;
        let Self { state } = self;
        *state = (state.rotate_left(5) ^ value).wrapping_mul(FX_SEED_K);
    }

    /// Mixes a pointer-sized unsigned integer directly into the FxHash accumulator.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hasher reference.
    /// - `usize` - Input index.
    #[inline(always)]
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
}

/// Empty lazy signal table constructor and epoch reset helpers for `ContextReactiveSignals`.
impl ContextReactiveSignals {
    /// Creates an empty `ContextReactiveSignals` bound to `epoch`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Active reactive runtime epoch.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty lazy signal cache.
    pub(crate) fn new_empty(epoch: u64) -> Self {
        Self {
            epoch,
            owner_scope: None,
            breakpoint: None,
            viewport_size: None,
            theme_mode: None,
            system_prefers_dark: None,
            safe_area: None,
            gesture: None,
            swipe_drag_offset: None,
            system_back: None,
            fps_limit: None,
            live_fps: None,
            present_fps: None,
            is_idle: None,
            display_refresh_rate: None,
            active_touches: None,
            exit_requested: None,
            app_state: None,
            network_status: None,
            keyboard_visible: None,
            keyboard_height: None,
            orientation: None,
            low_power_mode: None,
            locale: None,
            window_focused: None,
            is_immersive_fullscreen: None,
            device_motion: None,
            deep_link: None,
        }
    }

    /// Resets all cached signals when `ReactiveRuntime::reset()` advances the runtime epoch and returns the live detached `Scope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable signal table.
    /// - `u64` - Active reactive runtime epoch.
    ///
    /// # Returns
    ///
    /// - `Scope` - Detached scope belonging to `current_epoch`.
    pub(crate) fn ensure_epoch_scope(&mut self, current_epoch: u64) -> Scope {
        let Self { epoch, .. } = self;
        if *epoch != current_epoch {
            *self = Self::new_empty(current_epoch);
        }
        let Self { owner_scope, .. } = self;
        if let Some(scope) = *owner_scope {
            return scope;
        }
        let created: Scope = Scope::new_detached();
        *owner_scope = Some(created);
        created
    }
}

/// Extension lookup and bidirectional state synchronization for `ContextReactiveExt`.
impl ContextReactiveExt {
    /// Returns or initializes the `ContextReactiveExt` attached to `ctx`.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Target imperative context.
    ///
    /// # Returns
    ///
    /// - `Rc<Self>` - Shared reactive bridge extension attached to `ctx`.
    pub(crate) fn for_context(ctx: &Context) -> Rc<Self> {
        let ext: Rc<Self> = ctx.get_or_init_extension(|| Self {
            signals: RefCell::new(ContextReactiveSignals::new_empty(
                ReactiveRuntime::current_epoch(),
            )),
            weak_ctx: ctx.downgrade_state(),
            listener_id: Cell::new(0),
        });
        let Self { listener_id, .. } = ext.as_ref();
        if listener_id.get() == 0 {
            let weak_ext: Weak<Self> = Rc::downgrade(&ext);
            let id: u64 = ctx.on_state_change(move |field: ContextStateField| {
                if let Some(strong) = weak_ext.upgrade() {
                    strong.sync_field_from_core(field);
                }
            });
            listener_id.set(id);
        }
        ext
    }

    /// Propagates an imperative `Context` state change for `field` into its materialized signal if present on the current epoch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Extension reference.
    /// - `ContextStateField` - Field updated in `ContextState`.
    pub(crate) fn sync_field_from_core(&self, field: ContextStateField) {
        let Self {
            signals, weak_ctx, ..
        } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        match field {
            ContextStateField::Breakpoint => {
                let sig_opt: Option<Signal<Breakpoint>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch).then_some(g.breakpoint).flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.breakpoint()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::ViewportSize => {
                let sig_opt: Option<Signal<Size>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.viewport_size)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.viewport_size()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::ThemeMode => {
                let sig_opt: Option<Signal<ThemeMode>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch).then_some(g.theme_mode).flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.theme_mode()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::SystemPrefersDark => {
                let sig_opt: Option<Signal<bool>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.system_prefers_dark)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.system_prefers_dark()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::SafeArea => {
                let sig_opt: Option<Signal<SafeAreaInsets>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch).then_some(g.safe_area).flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.safe_area()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::Gesture => {
                let sig_opt: Option<Signal<Option<GestureEvent>>> = signals
                    .try_borrow()
                    .ok()
                    .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                        (g.epoch == current_epoch).then_some(g.gesture).flatten()
                    });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.gesture()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::SwipeDragOffset => {
                let sig_opt: Option<Signal<f32>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.swipe_drag_offset)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.swipe_drag_offset()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::SystemBack => {
                let sig_opt: Option<Signal<u64>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.system_back)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.system_back()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::FpsLimit => {
                let sig_opt: Option<Signal<Option<u32>>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch).then_some(g.fps_limit).flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.fps_limit()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::LiveFps => {
                let sig_opt: Option<Signal<f32>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch).then_some(g.live_fps).flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.live_fps()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::PresentFps => {
                let sig_opt: Option<Signal<f32>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.present_fps)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.present_fps()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::IsIdle => {
                let sig_opt: Option<Signal<bool>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch).then_some(g.is_idle).flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.is_idle()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::DisplayRefreshRate => {
                let sig_opt: Option<Signal<f32>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.display_refresh_rate)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.display_refresh_rate()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::ActiveTouches => {
                let sig_opt: Option<Signal<Vec<(u64, Point)>>> = signals
                    .try_borrow()
                    .ok()
                    .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                        (g.epoch == current_epoch)
                            .then_some(g.active_touches)
                            .flatten()
                    });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.active_touches()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::ExitRequested => {
                let sig_opt: Option<Signal<bool>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.exit_requested)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.exit_requested()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::AppState => {
                let sig_opt: Option<Signal<AppState>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch).then_some(g.app_state).flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.app_state()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::NetworkStatus => {
                let sig_opt: Option<Signal<NetworkStatus>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.network_status)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.network_status()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::KeyboardVisible => {
                let sig_opt: Option<Signal<bool>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.keyboard_visible)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.keyboard_visible()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::KeyboardHeight => {
                let sig_opt: Option<Signal<f32>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.keyboard_height)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.keyboard_height()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::Orientation => {
                let sig_opt: Option<Signal<ScreenOrientation>> = signals
                    .try_borrow()
                    .ok()
                    .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                        (g.epoch == current_epoch)
                            .then_some(g.orientation)
                            .flatten()
                    });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.orientation()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::LowPowerMode => {
                let sig_opt: Option<Signal<bool>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.low_power_mode)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.low_power_mode()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::Locale => {
                let sig_opt: Option<Signal<String>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch).then_some(g.locale).flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.locale()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::WindowFocused => {
                let sig_opt: Option<Signal<bool>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.window_focused)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.window_focused()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::ImmersiveFullscreen => {
                let sig_opt: Option<Signal<bool>> =
                    signals
                        .try_borrow()
                        .ok()
                        .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                            (g.epoch == current_epoch)
                                .then_some(g.is_immersive_fullscreen)
                                .flatten()
                        });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.is_immersive_fullscreen()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::DeviceMotion => {
                let sig_opt: Option<Signal<DeviceMotionSample>> = signals
                    .try_borrow()
                    .ok()
                    .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                        (g.epoch == current_epoch)
                            .then_some(g.device_motion)
                            .flatten()
                    });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.device_motion()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
            ContextStateField::DeepLink => {
                let sig_opt: Option<Signal<Option<DeepLinkEvent>>> = signals
                    .try_borrow()
                    .ok()
                    .and_then(|g: Ref<'_, ContextReactiveSignals>| {
                        (g.epoch == current_epoch).then_some(g.deep_link).flatten()
                    });
                if let (Some(sig), Some(val)) = (sig_opt, weak_ctx.deep_link()) {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(val);
                    });
                }
            }
        }
    }

    /// Lazily resolves or creates a bidirectional signal slot inside `ContextReactiveExt`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Extension reference.
    /// - `SlotFn` - Field slot accessor on `&mut ContextReactiveSignals`.
    /// - `InitFn` - Initial value loader from `&WeakContextState`.
    /// - `SetterFn` - Weak reverse synchronization closure writing signal changes back to `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<ValueType>` - Epoch-valid live reactive signal.
    pub(crate) fn get_or_create_signal<ValueType, SlotFn, InitFn, SetterFn>(
        &self,
        slot_fn: SlotFn,
        init_fn: InitFn,
        set_core: SetterFn,
    ) -> Signal<ValueType>
    where
        ValueType: Clone + Default + 'static,
        SlotFn: Fn(&mut ContextReactiveSignals) -> &mut Option<Signal<ValueType>>,
        InitFn: FnOnce(&WeakContextState) -> Option<ValueType>,
        SetterFn: Fn(&WeakContextState, ValueType) -> bool + 'static,
    {
        let Self {
            signals, weak_ctx, ..
        } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        if let Ok(mut guard) = signals.try_borrow_mut() {
            let scope: Scope = guard.ensure_epoch_scope(current_epoch);
            if let Some(existing) = *slot_fn(&mut guard) {
                return existing;
            }
            let initial: ValueType = init_fn(weak_ctx).unwrap_or_default();
            let weak_clone: WeakContextState = weak_ctx.clone();
            let created: Signal<ValueType> =
                create_bidir_signal(scope, initial, move |next_val: ValueType| {
                    set_core(&weak_clone, next_val)
                });
            *slot_fn(&mut guard) = Some(created);
            return created;
        }
        Signal::new(init_fn(weak_ctx).unwrap_or_default())
    }
}

/// Disposes the detached reactive scope owned by `ContextReactiveExt` when `Context` drops.
impl Drop for ContextReactiveExt {
    /// Disposes `owner_scope` if still on the active reactive runtime epoch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable extension reference being dropped.
    fn drop(&mut self) {
        let Self { signals, .. } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let to_dispose: Option<Scope> = signals.try_borrow_mut().ok().and_then(
            |mut guard: RefMut<'_, ContextReactiveSignals>| {
                let scope_opt: Option<Scope> = guard.owner_scope.take();
                let matches_epoch: bool = guard.epoch == current_epoch;
                *guard = ContextReactiveSignals::new_empty(current_epoch);
                if matches_epoch { scope_opt } else { None }
            },
        );
        if let Some(scope) = to_dispose {
            scope.dispose();
        }
    }
}

/// Implements all 26 reactive context signals, scene bindings, and error boundaries on pure imperative `Context`.
impl ReactiveContextExt for Context {
    /// Returns the reactive `Signal<Breakpoint>` for the active viewport breakpoint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Breakpoint>` - Reactive viewport breakpoint signal.
    fn get_breakpoint(&self) -> Signal<Breakpoint> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.breakpoint,
            |w: &WeakContextState| w.breakpoint(),
            |w: &WeakContextState, v: Breakpoint| w.set_breakpoint(v),
        )
    }

    /// Returns the reactive `Signal<Size>` for the active logical viewport size.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Size>` - Reactive logical viewport size signal.
    fn get_viewport_size(&self) -> Signal<Size> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.viewport_size,
            |w: &WeakContextState| w.viewport_size(),
            |w: &WeakContextState, v: Size| w.set_viewport_size(v),
        )
    }

    /// Returns the reactive `Signal<ThemeMode>` for the active light/dark theme mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<ThemeMode>` - Reactive theme mode signal.
    fn get_theme_mode(&self) -> Signal<ThemeMode> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.theme_mode,
            |w: &WeakContextState| w.theme_mode(),
            |w: &WeakContextState, v: ThemeMode| w.set_theme_mode(v),
        )
    }

    /// Returns the reactive `Signal<bool>` indicating whether the host OS prefers Dark mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive OS dark preference signal.
    fn get_system_prefers_dark(&self) -> Signal<bool> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.system_prefers_dark,
            |w: &WeakContextState| w.system_prefers_dark(),
            |w: &WeakContextState, v: bool| w.set_system_prefers_dark(v),
        )
    }

    /// Returns the reactive `Signal<SafeAreaInsets>` for display safe-area insets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive safe-area insets signal.
    fn get_safe_area(&self) -> Signal<SafeAreaInsets> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.safe_area,
            |w: &WeakContextState| w.safe_area(),
            |w: &WeakContextState, v: SafeAreaInsets| w.set_safe_area(v),
        )
    }

    /// Returns the reactive `Signal<Option<GestureEvent>>` for the latest recognized gesture.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<GestureEvent>>` - Reactive gesture event signal.
    fn get_gesture(&self) -> Signal<Option<GestureEvent>> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.gesture,
            |w: &WeakContextState| w.gesture(),
            |w: &WeakContextState, v: Option<GestureEvent>| w.set_gesture(v),
        )
    }

    /// Returns the reactive `Signal<f32>` for the live horizontal edge-swipe drag offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive swipe drag offset signal.
    fn get_swipe_drag_offset(&self) -> Signal<f32> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.swipe_drag_offset,
            |w: &WeakContextState| w.swipe_drag_offset(),
            |w: &WeakContextState, v: f32| w.set_swipe_drag_offset(v),
        )
    }

    /// Returns the reactive `Signal<u64>` incremented on each system-back gesture or key press.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Reactive system-back counter signal.
    fn get_system_back(&self) -> Signal<u64> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.system_back,
            |w: &WeakContextState| w.system_back(),
            |w: &WeakContextState, v: u64| w.set_system_back(v),
        )
    }

    /// Returns the reactive `Signal<Option<u32>>` for the configured optional FPS limit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<u32>>` - Reactive optional FPS cap signal.
    fn get_fps_limit(&self) -> Signal<Option<u32>> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.fps_limit,
            |w: &WeakContextState| w.fps_limit(),
            |w: &WeakContextState, v: Option<u32>| w.set_fps_limit(v),
        )
    }

    /// Returns the reactive `Signal<f32>` for the live rendered FPS counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive live FPS signal.
    fn get_live_fps(&self) -> Signal<f32> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.live_fps,
            |w: &WeakContextState| w.live_fps(),
            |w: &WeakContextState, v: f32| w.set_live_fps(v),
        )
    }

    /// Returns the reactive `Signal<f32>` for the active presented FPS counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive presented FPS signal.
    fn get_present_fps(&self) -> Signal<f32> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.present_fps,
            |w: &WeakContextState| w.present_fps(),
            |w: &WeakContextState, v: f32| w.set_present_fps(v),
        )
    }

    /// Returns the reactive `Signal<bool>` indicating whether the app is settled in foreground idle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive idle-state signal.
    fn get_is_idle(&self) -> Signal<bool> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.is_idle,
            |w: &WeakContextState| w.is_idle(),
            |w: &WeakContextState, v: bool| w.set_is_idle(v),
        )
    }

    /// Returns the reactive `Signal<f32>` carrying the host display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive display refresh rate signal.
    fn get_display_refresh_rate(&self) -> Signal<f32> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.display_refresh_rate,
            |w: &WeakContextState| w.display_refresh_rate(),
            |w: &WeakContextState, v: f32| w.set_display_refresh_rate(v),
        )
    }

    /// Returns the reactive `Signal<Vec<(u64, Point)>>` of active multi-touch contacts.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<(u64, Point)>>` - Reactive active touches signal.
    fn get_active_touches(&self) -> Signal<Vec<(u64, Point)>> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.active_touches,
            |w: &WeakContextState| w.active_touches(),
            |w: &WeakContextState, v: Vec<(u64, Point)>| w.set_active_touches(v),
        )
    }

    /// Returns the reactive `Signal<bool>` indicating whether graceful application exit was requested.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive exit-requested signal.
    fn get_exit_requested(&self) -> Signal<bool> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.exit_requested,
            |w: &WeakContextState| w.exit_requested(),
            |w: &WeakContextState, v: bool| w.set_exit_requested(v),
        )
    }

    /// Returns the reactive `Signal<AppState>` for the application lifecycle state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive application lifecycle signal.
    fn get_app_state(&self) -> Signal<AppState> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.app_state,
            |w: &WeakContextState| w.app_state(),
            |w: &WeakContextState, v: AppState| w.set_app_state(v),
        )
    }

    /// Returns the reactive `Signal<NetworkStatus>` for host network connectivity state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<NetworkStatus>` - Reactive network status signal.
    fn get_network_status(&self) -> Signal<NetworkStatus> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.network_status,
            |w: &WeakContextState| w.network_status(),
            |w: &WeakContextState, v: NetworkStatus| w.set_network_status(v),
        )
    }

    /// Returns the reactive `Signal<bool>` indicating whether the soft keyboard is visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive keyboard visibility signal.
    fn get_keyboard_visible(&self) -> Signal<bool> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.keyboard_visible,
            |w: &WeakContextState| w.keyboard_visible(),
            |w: &WeakContextState, v: bool| w.set_keyboard_visible(v),
        )
    }

    /// Returns the reactive `Signal<f32>` carrying soft keyboard height in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive keyboard height signal.
    fn get_keyboard_height(&self) -> Signal<f32> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.keyboard_height,
            |w: &WeakContextState| w.keyboard_height(),
            |w: &WeakContextState, v: f32| w.set_keyboard_height(v),
        )
    }

    /// Returns the reactive `Signal<ScreenOrientation>` for current screen orientation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<ScreenOrientation>` - Reactive orientation signal.
    fn get_orientation(&self) -> Signal<ScreenOrientation> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.orientation,
            |w: &WeakContextState| w.orientation(),
            |w: &WeakContextState, v: ScreenOrientation| w.set_orientation(v),
        )
    }

    /// Returns the reactive `Signal<bool>` indicating whether OS low-power mode is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive low-power mode signal.
    fn get_low_power_mode(&self) -> Signal<bool> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.low_power_mode,
            |w: &WeakContextState| w.low_power_mode(),
            |w: &WeakContextState, v: bool| w.set_low_power_mode(v),
        )
    }

    /// Returns the reactive `Signal<String>` carrying the active BCP-47 locale tag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Reactive locale signal.
    fn get_locale(&self) -> Signal<String> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.locale,
            |w: &WeakContextState| w.locale(),
            |w: &WeakContextState, v: String| w.set_locale(v),
        )
    }

    /// Returns the reactive `Signal<bool>` indicating whether the primary window has OS focus.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive window focus signal.
    fn get_window_focused(&self) -> Signal<bool> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.window_focused,
            |w: &WeakContextState| w.window_focused(),
            |w: &WeakContextState, v: bool| w.set_window_focused(v),
        )
    }

    /// Returns the reactive `Signal<bool>` indicating whether immersive fullscreen is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive immersive fullscreen signal.
    fn get_is_immersive_fullscreen(&self) -> Signal<bool> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.is_immersive_fullscreen,
            |w: &WeakContextState| w.is_immersive_fullscreen(),
            |w: &WeakContextState, v: bool| w.set_immersive_fullscreen(v),
        )
    }

    /// Returns the reactive `Signal<DeviceMotionSample>` carrying live 6-DOF device motion samples.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<DeviceMotionSample>` - Reactive device motion signal.
    fn get_device_motion(&self) -> Signal<DeviceMotionSample> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.device_motion,
            |w: &WeakContextState| w.device_motion(),
            |w: &WeakContextState, v: DeviceMotionSample| w.set_device_motion(v),
        )
    }

    /// Returns the reactive `Signal<Option<DeepLinkEvent>>` carrying the latest deep-link event.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<DeepLinkEvent>>` - Reactive deep-link signal.
    fn get_deep_link(&self) -> Signal<Option<DeepLinkEvent>> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<ContextReactiveExt> = ContextReactiveExt::for_context(self);
        ext.get_or_create_signal(
            |s: &mut ContextReactiveSignals| &mut s.deep_link,
            |w: &WeakContextState| w.deep_link(),
            |w: &WeakContextState, v: Option<DeepLinkEvent>| w.set_deep_link(v),
        )
    }

    /// Alias returning `get_safe_area()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive safe-area insets signal.
    fn safe_area_signal(&self) -> Signal<SafeAreaInsets> {
        self.get_safe_area()
    }

    /// Alias returning `get_system_prefers_dark()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive OS dark-mode preference signal.
    fn system_prefers_dark_signal(&self) -> Signal<bool> {
        self.get_system_prefers_dark()
    }

    /// Alias returning `get_app_state()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive application lifecycle signal.
    fn app_state_signal(&self) -> Signal<AppState> {
        self.get_app_state()
    }

    /// Alias returning `get_is_immersive_fullscreen()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive immersive fullscreen signal.
    fn immersive_fullscreen_signal(&self) -> Signal<bool> {
        self.get_is_immersive_fullscreen()
    }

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
        CallbackFn: FnMut() -> String + 'static,
    {
        ReactiveBridge::ensure_installed();
        let handle: SceneHandle = self.get_scene().clone();
        handle.with_mount_batch(|| {
            let node_id: NodeId = self.text(String::new(), style);
            let (scope, _): (Scope, Effect) =
                Scope::run(|_: Scope| handle.bind_text(node_id, producer));
            handle.with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(node_id, scope);
                },
                (),
            );
            node_id
        })
    }

    /// Binds a reactive `Style` closure to `node_id` and attaches its disposal `Scope` automatically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable build context.
    /// - `NodeId` - Target scene node handle.
    /// - `CallbackFn` - Reactive style producer closure.
    fn bind_style<CallbackFn>(&mut self, node_id: NodeId, producer: CallbackFn)
    where
        CallbackFn: FnMut() -> Style + 'static,
    {
        ReactiveBridge::ensure_installed();
        let handle: SceneHandle = self.get_scene().clone();
        handle.with_mount_batch(|| {
            let (scope, _): (Scope, Effect) =
                Scope::run(|_: Scope| handle.bind_style(node_id, producer));
            handle.with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(node_id, scope);
                },
                (),
            );
        });
    }

    /// Binds a reactive child-list builder closure to `host` with automatic disposal of prior subtrees.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable build context.
    /// - `NodeId` - Host container node handle.
    /// - `CallbackFn` - Reactive zero-argument builder returning child `NodeId` values.
    fn bind_children<CallbackFn>(&mut self, host: NodeId, mut builder: CallbackFn)
    where
        CallbackFn: FnMut() -> Vec<NodeId> + 'static,
    {
        ReactiveBridge::ensure_installed();
        let ctx_clone: Self = self.clone();
        let handle: SceneHandle = self.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let (child_scope, children): (Scope, Vec<NodeId>) =
                    Scope::run(|_: Scope| Context::with(ctx_clone.clone(), &mut builder));
                let first_opt: Option<NodeId> = children.first().copied();
                handle.replace_children_safe(host, &children);
                if let Some(first) = first_opt {
                    handle.mutate(move |tree: &mut SceneTree| {
                        tree.attach_scope(first, child_scope);
                    });
                } else {
                    child_scope.dispose();
                }
            })
        });
        self.get_scene().mutate(move |tree: &mut SceneTree| {
            tree.attach_scope(host, scope);
        });
    }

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
        mut items_fn: Items,
        mut key_fn: KeyFn,
        mut render_fn: RenderFn,
    ) where
        ValueType: 'static,
        KeyType: Eq + Hash + 'static,
        Items: FnMut() -> Vec<ValueType> + 'static,
        KeyFn: FnMut(&ValueType) -> KeyType + 'static,
        RenderFn: FnMut(ValueType) -> NodeId + 'static,
    {
        ReactiveBridge::ensure_installed();
        let ctx_clone: Self = self.clone();
        let handle: SceneHandle = self.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let mut live_nodes: HashMap<KeyType, (NodeId, u64), BuildHasherDefault<KeyedFxHasher>> =
                HashMap::default();
            let mut prev_children: Vec<NodeId> = Vec::new();
            let mut next_children: Vec<NodeId> = Vec::new();
            let mut new_scopes: Vec<(NodeId, Scope)> = Vec::new();
            let mut epoch: u64 = 0;
            Effect::new(move || {
                let next_items: Vec<ValueType> = items_fn();
                epoch = epoch.wrapping_add(1).max(1);
                next_children.clear();
                next_children.reserve(next_items.len().saturating_sub(next_children.capacity()));
                new_scopes.clear();
                for item in next_items.into_iter() {
                    let key: KeyType = key_fn(&item);
                    if let Some((existing_id, seen_epoch)) = live_nodes.get_mut(&key) {
                        let reused_id: NodeId = *existing_id;
                        *seen_epoch = epoch;
                        next_children.push(reused_id);
                    } else {
                        let (item_scope, mounted_id): (Scope, NodeId) = Scope::run(|_: Scope| {
                            Context::with(ctx_clone.clone(), || render_fn(item))
                        });
                        new_scopes.push((mounted_id, item_scope));
                        next_children.push(mounted_id);
                        let _: Option<(NodeId, u64)> = live_nodes.insert(key, (mounted_id, epoch));
                    }
                }
                if live_nodes.len() > next_children.len() {
                    live_nodes
                        .retain(|_: &KeyType, (_id, seen): &mut (NodeId, u64)| *seen == epoch);
                }
                let order_changed: bool = next_children != prev_children;
                if order_changed {
                    swap(&mut prev_children, &mut next_children);
                    handle.replace_children_safe(host, &prev_children);
                }
                if !new_scopes.is_empty() {
                    let attached_scopes: Vec<(NodeId, Scope)> = take(&mut new_scopes);
                    handle.mutate(move |tree: &mut SceneTree| {
                        for (nid, item_scope) in attached_scopes.into_iter() {
                            tree.attach_scope(nid, item_scope);
                        }
                    });
                }
            })
        });
        self.get_scene().mutate(move |tree: &mut SceneTree| {
            tree.attach_scope(host, scope);
        });
    }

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
    fn mount_error_boundary<ContentFn, FallbackFn>(
        &mut self,
        config: SceneErrorBoundaryConfig,
        mut content_builder: ContentFn,
        mut fallback_builder: FallbackFn,
    ) -> NodeId
    where
        ContentFn: FnMut() -> NodeId + 'static,
        FallbackFn: FnMut(&FaultRecord, ErrorBoundaryTelemetry, ErrorBoundaryRetryHandle) -> NodeId
            + 'static,
    {
        ReactiveBridge::ensure_installed();
        let mut host_style: Style = Style::default();
        let _: &mut LayoutStyle = host_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0));
        if let Some(override_style) = config.get_style() {
            host_style = host_style.apply(override_style);
        }
        let host: NodeId = self.view(host_style);
        let boundary_name: String = config.get_name().clone();
        let max_faults: u32 = config.get_max_consecutive_faults();
        let history_limit: usize = config.get_history_limit();
        let reset_key: Option<Signal<u64>> = config.get_reset_key();
        let on_error: Option<ErrorBoundaryNoticeFn> = config.on_error_callback();
        let ctx_clone: Self = self.clone();
        let handle: SceneHandle = self.get_scene().clone();
        let disposed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let boundary_state: Rc<RefCell<ErrorBoundary>> = Rc::new(RefCell::new(
            ErrorBoundary::with_limits(boundary_name.clone(), max_faults, history_limit),
        ));
        let (outer_scope, _): (Scope, ()) = Scope::run(|_: Scope| {
            let fault_signal: Signal<Option<FaultRecord>> = Signal::new(None);
            let attempt_signal: Signal<u64> = Signal::new(0);
            let recover_fault: Signal<Option<FaultRecord>> = fault_signal;
            let recover_attempt: Signal<u64> = attempt_signal;
            let on_recover: ErrorBoundaryRecoverFn = Rc::new(move |_: bool| {
                ReactiveRuntime::untracked(|| {
                    ReactiveRuntime::batch(|| {
                        recover_fault.set(None);
                        let _: bool = recover_attempt.update(|value: &mut u64| {
                            *value = value.wrapping_add(1);
                            true
                        });
                    });
                });
            });
            let retry_handle: ErrorBoundaryRetryHandle = ErrorBoundaryRetryHandle::new(
                Rc::clone(&boundary_state),
                on_recover,
                Rc::clone(&disposed),
            );
            let trip_boundary: Rc<RefCell<ErrorBoundary>> = Rc::clone(&boundary_state);
            let trip_name: String = boundary_name.clone();
            let trip_on_error: Option<ErrorBoundaryNoticeFn> = on_error.clone();
            let trip_disposed: Rc<Cell<bool>> = Rc::clone(&disposed);
            let trip_fn: ErrorBoundaryTripFn =
                Rc::new(move |origin: FaultOrigin, message: String| {
                    if trip_disposed.get() {
                        return;
                    }
                    let ts_ms: u64 = Context::monotonic_wall_ms();
                    let recorded: Option<(FaultRecord, ErrorBoundaryTelemetry)> = trip_boundary
                        .try_borrow_mut()
                        .ok()
                        .map(|mut guard: RefMut<'_, ErrorBoundary>| {
                            let rec: FaultRecord =
                                guard.record_fault(origin, &trip_name, message, ts_ms);
                            let tel: ErrorBoundaryTelemetry = guard.telemetry();
                            (rec, tel)
                        });
                    let Some((record, telemetry)) = recorded else {
                        return;
                    };
                    if let Some(cb) = trip_on_error.as_ref() {
                        let _: Result<(), String> = ErrorBoundary::run_isolated(|| {
                            cb(&record, telemetry);
                        });
                    }
                    ReactiveRuntime::untracked(|| {
                        fault_signal.set(Some(record));
                    });
                });
            let tripper: Rc<ErrorBoundaryTripper> = Rc::new(ErrorBoundaryTripper::new(
                Rc::clone(&disposed),
                Rc::clone(&boundary_state),
                trip_fn,
            ));
            handle.register_error_boundary(host, Rc::clone(&tripper));
            let cleanup_handle: SceneHandle = handle.clone();
            let cleanup_disposed: Rc<Cell<bool>> = Rc::clone(&disposed);
            ReactiveRuntime::on_cleanup(move || {
                cleanup_disposed.set(true);
                cleanup_handle.unregister_error_boundary(host);
            });
            if let Some(key_sig) = reset_key {
                let mut initialized: bool = false;
                let mut last_key: u64 = 0;
                let watcher_retry: ErrorBoundaryRetryHandle = retry_handle.clone();
                let _: Effect = Effect::new(move || {
                    let next_key: u64 = key_sig.get();
                    if !initialized {
                        initialized = true;
                        last_key = next_key;
                        return;
                    }
                    if next_key != last_key {
                        last_key = next_key;
                        let _: bool = watcher_retry.reset_all();
                    }
                });
            }
            let eff_boundary: Rc<RefCell<ErrorBoundary>> = Rc::clone(&boundary_state);
            let eff_name: String = boundary_name.clone();
            let eff_on_error: Option<ErrorBoundaryNoticeFn> = on_error.clone();
            let eff_handle: SceneHandle = handle.clone();
            let eff_ctx: Self = ctx_clone.clone();
            let eff_tripper: Rc<ErrorBoundaryTripper> = Rc::clone(&tripper);
            let eff_retry: ErrorBoundaryRetryHandle = retry_handle.clone();
            let _: Effect = Effect::new(move || {
                let current_fault: Option<FaultRecord> = fault_signal.get();
                let _attempt: u64 = attempt_signal.get();
                let render_fault: Option<FaultRecord> = if let Some(record) = current_fault {
                    Some(record)
                } else {
                    let mount_ctx: Self = eff_ctx.clone();
                    let mount_tripper: Rc<ErrorBoundaryTripper> = Rc::clone(&eff_tripper);
                    let (child_scope, mount_res): (Scope, Result<NodeId, String>) =
                        Scope::run(|_: Scope| {
                            Context::with(mount_ctx, || {
                                ErrorBoundary::with_active_tripper(mount_tripper, || {
                                    ErrorBoundary::run_isolated(&mut content_builder)
                                })
                            })
                        });
                    match mount_res {
                        Ok(child_id) => {
                            if let Some(sync_fault) = fault_signal.get_untracked() {
                                child_scope.dispose();
                                eff_handle.mutate(move |tree: &mut SceneTree| {
                                    tree.dispose_subtree(child_id);
                                });
                                Some(sync_fault)
                            } else {
                                eff_handle.replace_children_safe(host, &[child_id]);
                                eff_handle.mutate(move |tree: &mut SceneTree| {
                                    tree.attach_scope(child_id, child_scope);
                                });
                                if let Ok(mut guard) = eff_boundary.try_borrow_mut() {
                                    guard.record_success();
                                }
                                None
                            }
                        }
                        Err(mount_err) => {
                            child_scope.dispose();
                            let ts_ms: u64 = Context::monotonic_wall_ms();
                            let recorded: Option<(FaultRecord, ErrorBoundaryTelemetry)> =
                                eff_boundary.try_borrow_mut().ok().map(
                                    |mut guard: RefMut<'_, ErrorBoundary>| {
                                        let rec: FaultRecord = guard.record_fault(
                                            FaultOrigin::ComponentMount,
                                            &eff_name,
                                            mount_err,
                                            ts_ms,
                                        );
                                        let tel: ErrorBoundaryTelemetry = guard.telemetry();
                                        (rec, tel)
                                    },
                                );
                            if let Some((record, telemetry)) = recorded {
                                if let Some(cb) = eff_on_error.as_ref() {
                                    let _: Result<(), String> = ErrorBoundary::run_isolated(|| {
                                        cb(&record, telemetry);
                                    });
                                }
                                Some(record)
                            } else {
                                None
                            }
                        }
                    }
                };
                if let Some(fault_record) = render_fault {
                    let telemetry: ErrorBoundaryTelemetry = eff_boundary
                        .try_borrow()
                        .map(|guard: Ref<'_, ErrorBoundary>| guard.telemetry())
                        .unwrap_or_default();
                    let fb_ctx: Self = eff_ctx.clone();
                    let fb_retry: ErrorBoundaryRetryHandle = eff_retry.clone();
                    let (fb_scope, fb_res): (Scope, Result<NodeId, String>) =
                        Scope::run(|_: Scope| {
                            Context::with(fb_ctx, || {
                                ErrorBoundary::run_isolated(|| {
                                    fallback_builder(&fault_record, telemetry, fb_retry)
                                })
                            })
                        });
                    match fb_res {
                        Ok(fb_id) => {
                            eff_handle.replace_children_safe(host, &[fb_id]);
                            eff_handle.mutate(move |tree: &mut SceneTree| {
                                tree.attach_scope(fb_id, fb_scope);
                            });
                        }
                        Err(fb_err) => {
                            fb_scope.dispose();
                            let prefix: &str = ErrorBoundary::emergency_prefix();
                            let emergency_text: String = format!("{prefix}{fb_err}");
                            let emergency_id: NodeId = eff_handle.with_write(
                                |tree: &mut SceneTree| {
                                    tree.create_node(
                                        NodeKind::Text(emergency_text),
                                        Style::default(),
                                    )
                                },
                                NodeId::default(),
                            );
                            if emergency_id != NodeId::default() {
                                eff_handle.replace_children_safe(host, &[emergency_id]);
                            }
                        }
                    }
                }
            });
        });
        self.get_scene().mutate(move |tree: &mut SceneTree| {
            tree.attach_scope(host, outer_scope);
        });
        host
    }
}

/// Implements typed `Signal<u64>` reset-key accessors on `SceneErrorBoundaryConfig`.
impl ReactiveErrorBoundaryConfigExt for SceneErrorBoundaryConfig {
    /// Stores an optional reactive reset-key `Signal<u64>` in `SceneErrorBoundaryConfig::reset_key_ext`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable configuration reference.
    /// - `Option<Signal<u64>>` - Optional reactive reset-key signal.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable configuration reference for chaining.
    fn set_reset_key(&mut self, value: Option<Signal<u64>>) -> &mut Self {
        ReactiveBridge::ensure_installed();
        let boxed: Option<Rc<dyn Any>> =
            value.map(|sig: Signal<u64>| -> Rc<dyn Any> { Rc::new(sig) });
        self.set_reset_key_ext(boxed)
    }

    /// Reads back the optional reactive reset-key `Signal<u64>` from `SceneErrorBoundaryConfig::reset_key_ext`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<Signal<u64>>` - Stored reactive reset-key signal.
    fn get_reset_key(&self) -> Option<Signal<u64>> {
        self.reset_key_ext()
            .and_then(|raw: Rc<dyn Any>| raw.downcast::<Signal<u64>>().ok())
            .map(|sig_rc: Rc<Signal<u64>>| *sig_rc)
    }
}
