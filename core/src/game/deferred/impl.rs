use super::*;

/// Standard zero-hitch defaults for `DeferredSceneConfig`.
impl Default for DeferredSceneConfig {
    /// Builds a 1-frame deferred configuration with native background loading enabled and neutral dark loading colors.
    ///
    /// # Returns
    ///
    /// - `Self` - Default deferred scene configuration.
    fn default() -> Self {
        Self {
            entry_defer_frames: DEFAULT_DEFERRED_ENTRY_FRAMES,
            background_loading: cfg!(not(target_arch = "wasm32")),
            loading_title: DEFAULT_DEFERRED_LOADING_TITLE.to_string(),
            loading_backdrop: Color::hex(0x090D16),
            loading_accent: Color::hex(0x38BDF8),
        }
    }
}

/// Fluent builder helpers for `DeferredSceneConfig`.
impl DeferredSceneConfig {
    /// Creates a `DeferredSceneConfig` with `loading_title` and default zero-hitch timings.
    ///
    /// # Arguments
    ///
    /// - `impl Into<String>` - Loading banner label shown while hydrating.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured deferred scene settings.
    #[must_use]
    pub fn new(loading_title: impl Into<String>) -> Self {
        let mut config: Self = Self::default();
        config.set_loading_title(loading_title.into());
        config
    }

    /// Sets how many presentation frames are deferred on initial entry before hydrating (`1` recommended).
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `u8` - Number of deferred presentation frames.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_entry_defer_frames(mut self, frames: u8) -> Self {
        self.set_entry_defer_frames(frames);
        self
    }

    /// Enables or disables background worker thread hydration for cold scene bundles.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `bool` - `true` to allow off-thread bundle creation on native platforms.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_background_loading(mut self, enabled: bool) -> Self {
        self.set_background_loading(enabled);
        self
    }

    /// Sets custom backdrop and accent text colors for the built-in loading placeholder.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `Color` - Viewport clear backdrop color.
    /// - `Color` - Loading title text accent color.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_loading_colors(mut self, backdrop: Color, accent: Color) -> Self {
        self.set_loading_backdrop(backdrop);
        self.set_loading_accent(accent);
        self
    }
}

/// Standardized zero-hitch construction, hydration polling, and inner scene accessors for `DeferredGameScene`.
impl<SceneType, BundleType> DeferredGameScene<SceneType, BundleType>
where
    SceneType: GameScene,
    BundleType: Send + 'static,
{
    /// Creates a `DeferredGameScene` that builds `BundleType` off Frame 0 (optionally on a background thread) and installs `SceneType` on the UI thread.
    ///
    /// # Arguments
    ///
    /// - `DeferredSceneConfig` - Deferral and loading presentation settings.
    /// - `BuildFn` - One-shot `Send` factory producing the heavy asset bundle.
    /// - `InstallFn` - One-shot UI-thread installer converting the bundle into `SceneType`.
    ///
    /// # Returns
    ///
    /// - `Self` - Unhydrated lightweight deferred game scene wrapper.
    #[must_use]
    pub fn new<BuildFn, InstallFn>(
        config: DeferredSceneConfig,
        build_bundle: BuildFn,
        install_scene: InstallFn,
    ) -> Self
    where
        BuildFn: FnOnce() -> BundleType + Send + 'static,
        InstallFn: FnOnce(BundleType) -> SceneType + 'static,
    {
        let defer_frames: u8 = config.get_entry_defer_frames();
        let initial_state: DeferredSceneState = if defer_frames > 0 {
            DeferredSceneState::Deferred
        } else {
            DeferredSceneState::Loading
        };
        Self {
            config,
            remaining_defer_frames: defer_frames,
            bg_enabled_flag: None,
            bundle_builder: Some(Box::new(build_bundle)),
            scene_installer: Some(Box::new(install_scene)),
            fast_ready_check: None,
            on_state_change: None,
            loading_renderer: None,
            bg_task: None,
            scene: None,
            last_state: initial_state,
            notified_initial_state: false,
        }
    }

    /// Attaches a fast cache-readiness probe so warm global templates hydrate directly on Frame 1 without spawning a worker thread.
    ///
    /// # Arguments
    ///
    /// - `Self` - Deferred scene wrapper.
    /// - `CheckFn` - Closure returning `true` when the underlying template/cache is already warm.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated wrapper.
    #[must_use]
    pub fn with_fast_ready_check<CheckFn>(mut self, check: CheckFn) -> Self
    where
        CheckFn: Fn() -> bool + 'static,
    {
        let Self {
            fast_ready_check, ..
        } = &mut self;
        *fast_ready_check = Some(Box::new(check));
        self
    }

    /// Binds a shared runtime flag toggling background worker hydration dynamically.
    ///
    /// # Arguments
    ///
    /// - `Self` - Deferred scene wrapper.
    /// - `Rc<Cell<bool>>` - Shared runtime background-worker flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated wrapper.
    #[must_use]
    pub fn with_bg_enabled_flag(mut self, flag: Rc<Cell<bool>>) -> Self {
        let Self {
            bg_enabled_flag, ..
        } = &mut self;
        *bg_enabled_flag = Some(flag);
        self
    }

    /// Registers a callback invoked on every `DeferredSceneState` transition (`Deferred`, `Loading`, `Ready`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Deferred scene wrapper.
    /// - `CallbackFn` - State transition handler.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated wrapper.
    #[must_use]
    pub fn with_on_state_change<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(DeferredSceneState) + 'static,
    {
        let Self {
            on_state_change, ..
        } = &mut self;
        *on_state_change = Some(Box::new(callback));
        self
    }

    /// Overrides the default loading banner rendered while the scene is `Deferred` or `Loading`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Deferred scene wrapper.
    /// - `RenderFn` - Custom placeholder canvas renderer.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated wrapper.
    #[must_use]
    pub fn with_loading_renderer<RenderFn>(mut self, renderer: RenderFn) -> Self
    where
        RenderFn: FnMut(&mut GameRenderContext<'_>, DeferredSceneState) + 'static,
    {
        let Self {
            loading_renderer, ..
        } = &mut self;
        *loading_renderer = Some(Box::new(renderer));
        self
    }

    /// Returns the current hydration lifecycle phase.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Deferred scene wrapper reference.
    ///
    /// # Returns
    ///
    /// - `DeferredSceneState` - Current hydration state.
    #[must_use]
    pub fn state(&self) -> DeferredSceneState {
        let Self {
            scene,
            bg_task,
            remaining_defer_frames,
            ..
        } = self;
        if scene.is_some() {
            DeferredSceneState::Ready
        } else if bg_task.is_some() || *remaining_defer_frames == 0 {
            DeferredSceneState::Loading
        } else {
            DeferredSceneState::Deferred
        }
    }

    /// Returns `true` once the inner `GameScene` has been hydrated and installed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Deferred scene wrapper reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when ready.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        let Self { scene, .. } = self;
        scene.is_some()
    }

    /// Borrows the hydrated inner `GameScene`, if ready.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Deferred scene wrapper reference.
    ///
    /// # Returns
    ///
    /// - `Option<&SceneType>` - Borrowed inner scene once hydrated.
    #[must_use]
    pub fn inner(&self) -> Option<&SceneType> {
        let Self { scene, .. } = self;
        scene.as_ref()
    }

    /// Mutably borrows the hydrated inner `GameScene`, if ready.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred scene wrapper reference.
    ///
    /// # Returns
    ///
    /// - `Option<&mut SceneType>` - Mutable inner scene once hydrated.
    #[must_use]
    pub fn inner_mut(&mut self) -> Option<&mut SceneType> {
        let Self { scene, .. } = self;
        scene.as_mut()
    }

    /// Forces immediate synchronous hydration (useful in deterministic tests or explicit prewarm paths).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred scene wrapper.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the inner scene is ready after this call.
    pub fn hydrate_now(&mut self) -> bool {
        if self.is_ready() {
            return true;
        }
        let Self {
            remaining_defer_frames,
            bg_task,
            bundle_builder,
            scene_installer,
            scene,
            ..
        } = self;
        *remaining_defer_frames = 0;
        let bundle_opt: Option<BundleType> = if let Some(task) = bg_task.take() {
            task.take_blocking()
        } else {
            bundle_builder
                .take()
                .map(|builder: DeferredBundleBuilder<BundleType>| builder())
        };
        if let Some(bundle) = bundle_opt
            && let Some(installer) = scene_installer.take()
        {
            *scene = Some(installer(bundle));
            self.emit_state(DeferredSceneState::Ready);
            return true;
        }
        self.is_ready()
    }

    /// Emits `next_state` to `on_state_change` when the state changed or has not yet been published.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred scene wrapper.
    /// - `DeferredSceneState` - Target lifecycle state.
    fn emit_state(&mut self, next_state: DeferredSceneState) {
        let Self {
            last_state,
            notified_initial_state,
            on_state_change,
            ..
        } = self;
        if !*notified_initial_state || *last_state != next_state {
            *last_state = next_state;
            *notified_initial_state = true;
            if let Some(callback) = on_state_change.as_mut() {
                callback(next_state);
            }
        }
    }

    /// Advances the deferred hydration state machine without blocking Frame 0 route transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred scene wrapper.
    /// - `bool` - When `true` (invoked from `render`), consumes one route-entry deferral frame.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the inner scene is hydrated and ready for simulation/rendering.
    fn poll_hydration(&mut self, consume_defer_frame: bool) -> bool {
        if self.is_ready() {
            return true;
        }
        let ready_bundle: Option<BundleType> = {
            let Self { bg_task, .. } = self;
            if let Some(task) = bg_task.as_ref() {
                if let Some(bundle) = task.try_take() {
                    *bg_task = None;
                    Some(bundle)
                } else {
                    if task.is_ready() {
                        *bg_task = None;
                    }
                    None
                }
            } else {
                None
            }
        };
        if let Some(bundle) = ready_bundle {
            let Self {
                scene_installer,
                scene,
                ..
            } = self;
            if let Some(installer) = scene_installer.take() {
                *scene = Some(installer(bundle));
                self.emit_state(DeferredSceneState::Ready);
                return true;
            }
        }
        let has_running_task: bool = {
            let Self { bg_task, .. } = self;
            bg_task.is_some()
        };
        if has_running_task {
            self.emit_state(DeferredSceneState::Loading);
            return false;
        }
        let fast_ready: bool = {
            let Self {
                fast_ready_check, ..
            } = self;
            fast_ready_check
                .as_ref()
                .is_some_and(|probe: &DeferredFastReadyCheck| probe())
        };
        let bg_allowed: bool = {
            let Self {
                config,
                bg_enabled_flag,
                ..
            } = self;
            config.get_background_loading()
                && bg_enabled_flag
                    .as_ref()
                    .is_none_or(|flag: &Rc<Cell<bool>>| flag.get())
        };
        let defer_left: u8 = {
            let Self {
                remaining_defer_frames,
                ..
            } = self;
            *remaining_defer_frames
        };
        if defer_left > 0 {
            if consume_defer_frame {
                let Self {
                    remaining_defer_frames,
                    ..
                } = self;
                *remaining_defer_frames = defer_left.saturating_sub(1);
            }
            if !fast_ready && bg_allowed {
                let Self {
                    bundle_builder,
                    bg_task,
                    ..
                } = self;
                if let Some(builder) = bundle_builder.take() {
                    *bg_task = Some(BackgroundTask::spawn(builder));
                    self.emit_state(DeferredSceneState::Loading);
                    return false;
                }
            }
            self.emit_state(DeferredSceneState::Deferred);
            return false;
        }
        if fast_ready || !bg_allowed {
            let Self {
                bundle_builder,
                scene_installer,
                scene,
                ..
            } = self;
            if let Some(builder) = bundle_builder.take()
                && let Some(installer) = scene_installer.take()
            {
                let bundle: BundleType = builder();
                *scene = Some(installer(bundle));
                self.emit_state(DeferredSceneState::Ready);
                return true;
            }
            return false;
        }
        let Self {
            bundle_builder,
            bg_task,
            ..
        } = self;
        if let Some(builder) = bundle_builder.take() {
            *bg_task = Some(BackgroundTask::spawn(builder));
        }
        self.emit_state(DeferredSceneState::Loading);
        false
    }

    /// Renders the built-in dark loading banner placeholder into `ctx` during deferred/loading frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Deferred scene wrapper reference.
    /// - `&mut GameRenderContext<'_>` - Active viewport render context.
    fn render_default_loading_placeholder(&self, ctx: &mut GameRenderContext<'_>) {
        let Self { config, .. } = self;
        let size: Size = ctx.viewport_size();
        ctx.clear(config.get_loading_backdrop());
        let pill_w: f32 = (size.get_width() - 20.0).clamp(200.0, 560.0);
        ctx.fill_rounded_rect(
            Rect::new(10.0, 10.0, pill_w, 28.0),
            Color::rgba(15, 23, 42, 220),
            6.0,
        );
        ctx.draw_text_str(
            Point::new(18.0, 16.0),
            config.get_loading_title().as_str(),
            11.5,
            config.get_loading_accent(),
        );
    }
}

/// Convenience constructor when the `GameScene` itself is `Send + 'static` and needs no separate bundle installer.
impl<SceneType> DeferredGameScene<SceneType, SceneType>
where
    SceneType: GameScene + Send + 'static,
{
    /// Creates a `DeferredGameScene` directly from a `Send` scene factory closure.
    ///
    /// # Arguments
    ///
    /// - `DeferredSceneConfig` - Deferral and loading presentation settings.
    /// - `BuildFn` - One-shot `Send` closure constructing `SceneType`.
    ///
    /// # Returns
    ///
    /// - `Self` - Unhydrated deferred scene wrapper.
    #[must_use]
    pub fn from_scene_builder<BuildFn>(config: DeferredSceneConfig, build_scene: BuildFn) -> Self
    where
        BuildFn: FnOnce() -> SceneType + Send + 'static,
    {
        Self::new(config, build_scene, |built: SceneType| -> SceneType {
            built
        })
    }
}

/// Transparent `GameScene` delegation advancing hydration off Frame 0 and forwarding steady-state calls to the inner scene.
impl<SceneType, BundleType> GameScene for DeferredGameScene<SceneType, BundleType>
where
    SceneType: GameScene,
    BundleType: Send + 'static,
{
    /// Polls non-blocking hydration and forwards fixed simulation ticks once the inner scene is ready.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred scene wrapper.
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Active polled input state.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        if !self.poll_hydration(false) {
            return;
        }
        let Self { scene, .. } = self;
        if let Some(inner) = scene.as_mut() {
            inner.fixed_update(dt, input);
        }
    }

    /// Forwards variable-rate update calls once the inner scene is ready.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred scene wrapper.
    /// - `f32` - Frame delta time in seconds.
    /// - `&InputState` - Active polled input state.
    fn update(&mut self, dt: f32, input: &InputState) {
        let Self { scene, .. } = self;
        if let Some(inner) = scene.as_mut() {
            inner.update(dt, input);
        }
    }

    /// Renders the deferred loading placeholder on Frame 0 / while loading, then delegates directly to the inner scene once hydrated.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable deferred scene wrapper.
    /// - `f32` - Interpolation alpha in `[0.0, 1.0]`.
    /// - `&mut GameRenderContext<'_>` - Viewport-local draw surface.
    fn render(&mut self, alpha: f32, ctx: &mut GameRenderContext<'_>) {
        if !self.poll_hydration(true) {
            let cur_state: DeferredSceneState = self.state();
            let used_custom: bool = {
                let Self {
                    loading_renderer, ..
                } = self;
                if let Some(custom_fn) = loading_renderer.as_mut() {
                    custom_fn(ctx, cur_state);
                    true
                } else {
                    false
                }
            };
            if !used_custom {
                self.render_default_loading_placeholder(ctx);
            }
            let has_pending_work: bool = {
                let Self {
                    bg_task,
                    bundle_builder,
                    ..
                } = self;
                bg_task.is_some() || bundle_builder.is_some()
            };
            if has_pending_work {
                notify_frame_needed();
            }
            return;
        }
        let Self { scene, .. } = self;
        if let Some(inner) = scene.as_mut() {
            inner.render(alpha, ctx);
        }
    }
}
