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
        if has_context() && active_theme_state().is_none() {
            let ctx: Context = current_context();
            untracked(|| self.get_tokens().get()).sync_touch_selection_theme(ctx.get_scene());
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
        if has_context() && active_theme_state().is_none() {
            let ctx: Context = current_context();
            untracked(|| self.get_tokens().get()).sync_touch_selection_theme(ctx.get_scene());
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
                notify_frame_needed();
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
                notify_frame_needed();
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
