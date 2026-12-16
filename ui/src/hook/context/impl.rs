use super::*;

/// Construction and switching methods for `UiThemeState`.
impl UiThemeState {
    /// Creates a reactive `UiThemeState` initialized to `(scheme, mode)`.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Initial design scheme.
    /// - `ThemeMode` - Initial appearance mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Reactive theme controller.
    #[must_use]
    pub fn new(initial_scheme: DesignScheme, initial_mode: ThemeMode) -> Self {
        let initial_pref: ThemeModePreference = match initial_mode {
            ThemeMode::Light => ThemeModePreference::Light,
            ThemeMode::Dark => ThemeModePreference::Dark,
        };
        let scheme: Signal<DesignScheme> = Signal::new(initial_scheme);
        let mode: Signal<ThemeMode> = Signal::new(initial_mode);
        let mode_preference: Signal<ThemeModePreference> = Signal::new(initial_pref);
        let tokens: Memo<ThemeTokens> =
            Memo::new(move || ThemeTokens::resolve(scheme.get(), mode.get()));
        Self {
            scheme,
            mode,
            mode_preference,
            tokens,
        }
    }

    /// Creates a reactive `UiThemeState` initialized with an explicit or `System`-following `ThemeModePreference`.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Initial design scheme.
    /// - `ThemeModePreference` - Initial preference (`System`, `Light`, or `Dark`).
    /// - `bool` - Initial host OS dark-mode flag used when `initial_pref == ThemeModePreference::System`.
    ///
    /// # Returns
    ///
    /// - `Self` - Reactive theme controller with resolved `mode` and `mode_preference`.
    #[must_use]
    pub fn new_with_preference(
        initial_scheme: DesignScheme,
        initial_pref: ThemeModePreference,
        system_prefers_dark: bool,
    ) -> Self {
        let resolved_mode: ThemeMode = initial_pref.resolve(system_prefers_dark);
        let scheme: Signal<DesignScheme> = Signal::new(initial_scheme);
        let mode: Signal<ThemeMode> = Signal::new(resolved_mode);
        let mode_preference: Signal<ThemeModePreference> = Signal::new(initial_pref);
        let tokens: Memo<ThemeTokens> =
            Memo::new(move || ThemeTokens::resolve(scheme.get(), mode.get()));
        Self {
            scheme,
            mode,
            mode_preference,
            tokens,
        }
    }

    /// Toggles between explicit `ThemeMode::Light` and `ThemeMode::Dark`, overriding `System` follow mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Theme state reference.
    pub fn toggle_mode(&self) {
        let (next_mode, next_pref): (ThemeMode, ThemeModePreference) =
            match self.get_mode().get_untracked() {
                ThemeMode::Light => (ThemeMode::Dark, ThemeModePreference::Dark),
                ThemeMode::Dark => (ThemeMode::Light, ThemeModePreference::Light),
            };
        let _: bool = self.get_mode_preference().set_if_changed(next_pref);
        let _: bool = self.get_mode().set_if_changed(next_mode);
        if Context::has() && active_theme_state().is_none() {
            let ctx: Context = Context::current();
            ReactiveRuntime::untracked(|| self.get_tokens().get())
                .sync_touch_selection_theme(ctx.get_scene());
        }
    }

    /// Sets `mode_preference` (`System`, `Light`, or `Dark`) and immediately resolves effective `mode`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Theme state reference.
    /// - `ThemeModePreference` - Desired appearance preference.
    /// - `bool` - Current host OS dark-mode flag.
    pub fn set_mode_preference(&self, pref: ThemeModePreference, system_prefers_dark: bool) {
        let _: bool = self.get_mode_preference().set_if_changed(pref);
        let _: bool = self
            .get_mode()
            .set_if_changed(pref.resolve(system_prefers_dark));
        if Context::has() && active_theme_state().is_none() {
            let ctx: Context = Context::current();
            ReactiveRuntime::untracked(|| self.get_tokens().get())
                .sync_touch_selection_theme(ctx.get_scene());
        }
    }

    /// Cycles `mode_preference` across `System -> Light -> Dark -> System` and updates effective `mode`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Theme state reference.
    /// - `bool` - Current host OS dark-mode flag.
    pub fn cycle_mode_preference(&self, system_prefers_dark: bool) {
        let next_pref: ThemeModePreference = self.get_mode_preference().get_untracked().cycle();
        self.set_mode_preference(next_pref, system_prefers_dark);
    }

    /// Subscribes this `UiThemeState` to `ctx.get_system_prefers_dark()` so `ThemeModePreference::System` tracks live OS appearance changes automatically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Theme state reference.
    /// - `&Context` - Active framework mounting context.
    ///
    /// # Returns
    ///
    /// - `Effect` - Reactive effect synchronizing `mode` whenever `mode_preference` or OS appearance changes.
    #[must_use]
    pub fn bind_system_color_scheme(&self, ctx: &Context) -> Effect {
        let mode_sig: Signal<ThemeMode> = self.get_mode();
        let pref_sig: Signal<ThemeModePreference> = self.get_mode_preference();
        let tokens_memo: Memo<ThemeTokens> = self.get_tokens();
        let sys_dark_sig: Signal<bool> = ctx.get_system_prefers_dark();
        let scene: SceneHandle = ctx.get_scene().clone();
        let fx_body = move || {
            let pref: ThemeModePreference = pref_sig.get();
            let sys_dark: bool = sys_dark_sig.get();
            if mode_sig.set_if_changed(pref.resolve(sys_dark)) {
                Context::notify_frame_needed();
            }
            if active_theme_state().is_none() {
                tokens_memo.get().sync_touch_selection_theme(&scene);
            }
        };
        Effect::new(fx_body)
    }

    /// Loads persisted `UiPersistedPrefs` from `ctx` under `storage_key`, binds live OS appearance tracking, and auto-persists every subsequent scheme or mode preference change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Theme state reference.
    /// - `&Context` - Active framework mounting context.
    /// - `&str` - Persistent KV storage key (for example `UI_PREFS_DEFAULT_STORAGE_KEY`).
    ///
    /// # Returns
    ///
    /// - `(UiPersistedPrefs, Effect)` - Effective initial preference snapshot (loaded or current) paired with the live sync & persistence `Effect`.
    #[must_use]
    pub fn enable_persistence(
        &self,
        ctx: &Context,
        storage_key: &str,
    ) -> (UiPersistedPrefs, Effect) {
        let sys_dark_sig: Signal<bool> = ctx.get_system_prefers_dark();
        let init_sys_dark: bool = sys_dark_sig.get_untracked();
        let loaded_opt: Option<UiPersistedPrefs> =
            UiPersistedPrefs::load_from_context(ctx, storage_key);
        let initial_prefs: UiPersistedPrefs = match loaded_opt {
            Some(saved) => {
                let _: bool = self.get_scheme().set_if_changed(saved.get_scheme());
                self.set_mode_preference(saved.get_mode_preference(), init_sys_dark);
                saved
            }
            None => {
                let mut current: UiPersistedPrefs = UiPersistedPrefs::default();
                let _: &mut UiPersistedPrefs = current
                    .set_scheme(self.get_scheme().get_untracked())
                    .set_mode_preference(self.get_mode_preference().get_untracked());
                let _: bool = self.get_mode().set_if_changed(
                    self.get_mode_preference()
                        .get_untracked()
                        .resolve(init_sys_dark),
                );
                current
            }
        };
        let scheme_sig: Signal<DesignScheme> = self.get_scheme();
        let mode_sig: Signal<ThemeMode> = self.get_mode();
        let pref_sig: Signal<ThemeModePreference> = self.get_mode_preference();
        let persist_ctx: Context = ctx.clone();
        let persist_key: String = storage_key.to_string();
        let last_saved: Cell<(DesignScheme, ThemeModePreference)> =
            Cell::new((scheme_sig.get_untracked(), pref_sig.get_untracked()));
        let tokens_memo: Memo<ThemeTokens> = self.get_tokens();
        let scene_sync: SceneHandle = ctx.get_scene().clone();
        let fx_body = move || {
            let cur_scheme: DesignScheme = scheme_sig.get();
            let cur_pref: ThemeModePreference = pref_sig.get();
            let cur_sys_dark: bool = sys_dark_sig.get();
            if mode_sig.set_if_changed(cur_pref.resolve(cur_sys_dark)) {
                Context::notify_frame_needed();
            }
            if active_theme_state().is_none() {
                tokens_memo.get().sync_touch_selection_theme(&scene_sync);
            }
            if last_saved.replace((cur_scheme, cur_pref)) != (cur_scheme, cur_pref) {
                let mut next_prefs: UiPersistedPrefs =
                    UiPersistedPrefs::load_from_context(&persist_ctx, &persist_key)
                        .unwrap_or_default();
                let _: &mut UiPersistedPrefs = next_prefs
                    .set_scheme(cur_scheme)
                    .set_mode_preference(cur_pref);
                let _: bool = next_prefs.save_to_context(&persist_ctx, &persist_key);
            }
        };
        let fx: Effect = Effect::new(fx_body);
        (initial_prefs, fx)
    }

    /// Switches to `scheme` reactively.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Theme state reference.
    /// - `DesignScheme` - Target design language.
    pub fn select_scheme(&self, scheme: DesignScheme) {
        let _: bool = self.get_scheme().set_if_changed(scheme);
    }

    /// Reads the current `ThemeTokens` reactively.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Theme state reference.
    ///
    /// # Returns
    ///
    /// - `ThemeTokens` - Active design tokens.
    #[must_use]
    pub fn current_tokens(&self) -> ThemeTokens {
        self.get_tokens().get()
    }
}

/// Static associated API wrappers on `EuvFullscreenContext`.
impl EuvFullscreenContext {
    /// Returns the shared reactive fullscreen signal observed by `EuvAppShell` and fullscreen-aware components.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive fullscreen active flag (`true` while one or more fullscreen portals are open).
    #[must_use]
    pub fn use_active() -> Signal<bool> {
        use_fullscreen_active()
    }

    /// Returns the shared reactive reveal epoch observed by `EuvAppShell` so any route transition immediately restores hidden top and bottom navigation chrome.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Monotonic shell chrome reveal epoch signal.
    #[must_use]
    pub fn use_shell_chrome_reveal_epoch() -> Signal<u64> {
        use_shell_chrome_reveal_epoch()
    }

    /// Signals every active `EuvAppShell` to immediately reveal both top and bottom navigation bars, cancel residual scroll inertia, and re-anchor scroll auto-hide tracking.
    pub fn request_shell_chrome_reveal() {
        request_shell_chrome_reveal()
    }

    /// Returns whether any fullscreen portal is currently active without creating a reactive dependency.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while fullscreen depth is greater than zero.
    #[must_use]
    pub fn is_active() -> bool {
        is_fullscreen_active()
    }

    /// Registers the live application `Context` so UI fullscreen transitions stay synchronized with `Context::immersive_fullscreen`.
    ///
    /// Installs a single deduplicated root-attached observer so external fullscreen exits (e.g. browser `Esc`/`fullscreenchange` or OS exit) automatically dismiss all open fullscreen portals and restore pre-fullscreen inline layouts.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Live application context handle.
    pub fn bind(ctx: &Context) {
        bind_fullscreen_context(ctx)
    }

    /// Verifies that `portal` is a live, visible, non-empty fullscreen portal in `tree` with no hidden ancestor.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Fullscreen portal node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when `portal` is mounted as `NodeKind::Portal`, visible (`Display != None`, `opacity > 0.0`), has children, and has no hidden or zero-opacity ancestor.
    #[must_use]
    pub fn is_portal_visible(tree: &SceneTree, portal: NodeId) -> bool {
        is_fullscreen_portal_visible(tree, portal)
    }

    /// Enters OS immersive fullscreen strictly when `portal` is verified live and visible in `ctx`'s scene tree.
    ///
    /// Guarantees strong 1:1 consistency between fullscreen component visibility and system fullscreen state: if the portal failed to mount, was hidden, or has no children, system fullscreen is not invoked.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Live application context handle.
    /// - `NodeId` - Fullscreen portal node handle expected to be visible.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `portal` is verified visible and fullscreen entry succeeded; `false` otherwise.
    #[must_use]
    pub fn enter_for_portal(ctx: &Context, portal: NodeId) -> bool {
        enter_fullscreen_for_portal(ctx, portal)
    }

    /// Increments the global fullscreen depth counter, hiding shell navigation chrome and requesting OS immersive fullscreen on `0 -> 1`.
    pub fn enter() {
        enter_fullscreen()
    }

    /// Decrements the global fullscreen depth counter, restoring shell navigation chrome, dismissing any remaining fullscreen portals, and exiting OS immersive fullscreen on `1 -> 0`.
    pub fn exit() {
        exit_fullscreen()
    }

    /// Synchronizes an external browser or OS fullscreen exit (`Esc`, `fullscreenchange`, window exit) by dismissing all open fullscreen portals (`Z_INDEX_FULLSCREEN`) and resetting global immersive fullscreen state.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of open fullscreen component portals dismissed back to inline layout.
    pub fn sync_external_exit() -> usize {
        sync_external_fullscreen_exit()
    }

    /// Resets the global fullscreen depth counter to zero and restores chrome visibility (useful for test cleanup).
    pub fn reset() {
        reset_fullscreen_state()
    }
}

/// Static associated API wrappers on `UiThemeState`.
impl UiThemeState {
    /// Registers the active application `UiThemeState` for reactive in-place theme updates across components.
    ///
    /// # Arguments
    ///
    /// - `UiThemeState` - Reactive theme controller to install as the ambient theme.
    pub fn provide(theme: UiThemeState) {
        provide_theme(theme)
    }

    /// Clears any ambient `UiThemeState` registered on the current thread.
    pub fn clear_provided() {
        clear_provided_theme()
    }

    /// Returns the ambient `UiThemeState` if one is active and its reactive signals are still alive.
    ///
    /// # Returns
    ///
    /// - `Option<UiThemeState>` - Active reactive theme controller, or `None` when none is provided.
    #[must_use]
    pub fn active() -> Option<UiThemeState> {
        active_theme_state()
    }

    /// Resolves live `ThemeTokens` reactively from the ambient `UiThemeState`, falling back to `fallback`.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Static fallback tokens used when no ambient theme is provided.
    ///
    /// # Returns
    ///
    /// - `ThemeTokens` - Current theme tokens (subscribing the active reactive observer when ambient theme exists).
    #[must_use]
    pub fn use_live_tokens(fallback: ThemeTokens) -> ThemeTokens {
        use_live_tokens(fallback)
    }

    /// Resolves live `ThemeTokens` without subscribing reactive observers (suitable for canvas painters and handlers).
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Static fallback tokens used when no ambient theme is provided.
    ///
    /// # Returns
    ///
    /// - `ThemeTokens` - Current theme tokens read without reactive tracking.
    #[must_use]
    pub fn live_tokens_untracked(fallback: ThemeTokens) -> ThemeTokens {
        live_tokens_untracked(fallback)
    }

    /// Remaps a single foreground / icon color from `from` theme tokens onto `to` theme tokens.
    ///
    /// Useful for canvas painters (such as `EuvIcon`) that receive a resolved color at mount time and need to stay
    /// synchronized when the ambient `UiThemeState` switches themes in-place.
    ///
    /// # Arguments
    ///
    /// - `Color` - Color captured under `from`.
    /// - `ThemeTokens` - Origin theme tokens at mount time.
    /// - `ThemeTokens` - Live target theme tokens.
    ///
    /// # Returns
    ///
    /// - `Color` - Remapped foreground / icon color (unchanged when `from == to` or no token matches).
    #[must_use]
    pub fn remap_color(color: Color, from: ThemeTokens, to: ThemeTokens) -> Color {
        remap_theme_color(color, from, to)
    }

    /// Marks every node in `nodes` as reactively theme-owned so generic in-place theme remaps skip their paint.
    ///
    /// Components whose themed paint depends on interactive state (switch tracks, checkbox boxes, active tabs, slider
    /// fills, ...) MUST mark those nodes and repaint them from `use_live_tokens()` inside their own reactive `Effect`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Active retained scene tree.
    /// - `&[NodeId]` - Component-owned node handles.
    pub fn mark_owned(tree: &mut SceneTree, nodes: &[NodeId]) {
        mark_theme_owned(tree, nodes)
    }

    /// Remaps colors, borders, radii, and shadows in-place across the scene subtree rooted at `root` without tearing down nodes or resetting scroll positions.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Active retained scene tree.
    /// - `NodeId` - Root node handle of the subtree to restyle in-place.
    /// - `ThemeTokens` - Previously applied theme tokens.
    /// - `ThemeTokens` - Newly active theme tokens.
    pub fn remap_subtree_in_place(
        tree: &mut SceneTree,
        root: NodeId,
        old_tokens: ThemeTokens,
        new_tokens: ThemeTokens,
    ) {
        remap_subtree_theme_in_place(tree, root, old_tokens, new_tokens)
    }

    /// Remaps colors, borders, radii, and shadows in-place across the scene subtree rooted at `root`, optionally skipping an independently managed child subtree `exclude`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Active retained scene tree.
    /// - `NodeId` - Root node handle of the subtree to restyle in-place.
    /// - `Option<NodeId>` - Optional descendant root handle excluded from traversal.
    /// - `ThemeTokens` - Previously applied theme tokens.
    /// - `ThemeTokens` - Newly active theme tokens.
    pub fn remap_subtree_excluding(
        tree: &mut SceneTree,
        root: NodeId,
        exclude: Option<NodeId>,
        old_tokens: ThemeTokens,
        new_tokens: ThemeTokens,
    ) {
        remap_subtree_theme_excluding(tree, root, exclude, old_tokens, new_tokens)
    }
}
