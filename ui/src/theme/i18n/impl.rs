use super::*;

/// English canonical defaults for `UiI18nStrings`.
impl Default for UiI18nStrings {
    /// Creates the default English `UiI18nStrings` table matching built-in component labels with zero heap allocation.
    ///
    /// # Returns
    ///
    /// - `Self` - Default English UI string table.
    #[inline]
    fn default() -> Self {
        Self::default_english()
    }
}

/// Global thread-local reactive localization table helpers for `UiI18nStrings`.
impl UiI18nStrings {
    /// Constructs the canonical English `UiI18nStrings` table backed by static borrowed slices with zero heap allocation.
    ///
    /// # Returns
    ///
    /// - `Self` - Default English UI string table.
    #[must_use]
    pub const fn default_english() -> Self {
        Self {
            copy: Cow::Borrowed(UI_I18N_COPY),
            copied: Cow::Borrowed(UI_I18N_COPIED),
            regenerate: Cow::Borrowed(UI_I18N_REGENERATE),
            helpful: Cow::Borrowed(UI_I18N_HELPFUL),
            unhelpful: Cow::Borrowed(UI_I18N_UNHELPFUL),
            send: Cow::Borrowed(UI_I18N_SEND),
            stop: Cow::Borrowed(UI_I18N_STOP),
            attach: Cow::Borrowed(UI_I18N_ATTACH),
            jump_to_latest: Cow::Borrowed(UI_I18N_JUMP_LATEST),
            status_pending: Cow::Borrowed(UI_I18N_STATUS_PENDING),
            status_running: Cow::Borrowed(UI_I18N_STATUS_RUNNING),
            status_done: Cow::Borrowed(UI_I18N_STATUS_DONE),
            status_failed: Cow::Borrowed(UI_I18N_STATUS_FAILED),
            expand: Cow::Borrowed(UI_I18N_EXPAND),
            collapse: Cow::Borrowed(UI_I18N_COLLAPSE),
            preview: Cow::Borrowed(UI_I18N_PREVIEW),
            code: Cow::Borrowed(UI_I18N_CODE),
            fullscreen: Cow::Borrowed(UI_I18N_FULLSCREEN),
            exit_fullscreen: Cow::Borrowed(UI_I18N_EXIT_FULLSCREEN),
            close: Cow::Borrowed(UI_I18N_CLOSE),
            diff_unified: Cow::Borrowed(UI_I18N_DIFF_UNIFIED),
            diff_side_by_side: Cow::Borrowed(UI_I18N_DIFF_SIDE_BY_SIDE),
            diff_identical: Cow::Borrowed(UI_I18N_DIFF_IDENTICAL),
            log_title: Cow::Borrowed(UI_I18N_LOG_TITLE),
            log_filter: Cow::Borrowed(UI_I18N_LOG_FILTER),
            log_following: Cow::Borrowed(UI_I18N_LOG_FOLLOWING),
            log_paused: Cow::Borrowed(UI_I18N_LOG_PAUSED),
            log_clear: Cow::Borrowed(UI_I18N_LOG_CLEAR),
            kanban_empty: Cow::Borrowed(UI_I18N_KANBAN_EMPTY),
            kanban_prev: Cow::Borrowed(UI_I18N_KANBAN_PREV),
            kanban_next: Cow::Borrowed(UI_I18N_KANBAN_NEXT),
            kanban_low: Cow::Borrowed(UI_I18N_KANBAN_LOW),
            kanban_high: Cow::Borrowed(UI_I18N_KANBAN_HIGH),
            kanban_urgent: Cow::Borrowed(UI_I18N_KANBAN_URGENT),
            error_title: Cow::Borrowed(UI_I18N_ERR_TITLE),
            error_retry: Cow::Borrowed(UI_I18N_ERR_RETRY),
            error_reset: Cow::Borrowed(UI_I18N_ERR_RESET),
            error_details: Cow::Borrowed(UI_I18N_ERR_DETAILS),
            show_password: Cow::Borrowed(UI_I18N_SHOW_PASSWORD),
            hide_password: Cow::Borrowed(UI_I18N_HIDE_PASSWORD),
            text_actions: Cow::Borrowed(UI_I18N_TEXT_ACTIONS),
            a11y_chat_thread: Cow::Borrowed(UI_I18N_A11Y_CHAT_THREAD),
            a11y_chat_composer: Cow::Borrowed(UI_I18N_A11Y_CHAT_COMPOSER),
            find_placeholder: Cow::Borrowed(UI_I18N_FIND_PLACEHOLDER),
            find_no_results: Cow::Borrowed(UI_I18N_FIND_NO_RESULTS),
            find_match_case: Cow::Borrowed(UI_I18N_FIND_MATCH_CASE),
            find_whole_word: Cow::Borrowed(UI_I18N_FIND_WHOLE_WORD),
            find_regex: Cow::Borrowed(UI_I18N_FIND_REGEX),
            find_prev: Cow::Borrowed(UI_I18N_FIND_PREV),
            find_next: Cow::Borrowed(UI_I18N_FIND_NEXT),
            find_of_sep: Cow::Borrowed(UI_I18N_FIND_OF_SEP),
        }
    }

    /// Returns the shared reactive `Signal<UiI18nStrings>` for the active UI thread.
    ///
    /// # Returns
    ///
    /// - `Signal<UiI18nStrings>` - Reactive signal holding the active UI localization table.
    #[must_use]
    pub fn use_global() -> Signal<UiI18nStrings> {
        UI_I18N_SIG.with(|slot: &RefCell<Option<Signal<UiI18nStrings>>>| {
            if let Ok(guard) = slot.try_borrow()
                && let Some(sig) = *guard
                && ReactiveRuntime::untracked(|| sig.try_get().is_some())
            {
                return sig;
            }
            let fresh: Signal<UiI18nStrings> = Signal::new(Self::default_english());
            if let Ok(mut guard) = slot.try_borrow_mut() {
                *guard = Some(fresh);
            }
            fresh
        })
    }

    /// Returns a snapshot of the active UI localization table without registering a reactive dependency.
    ///
    /// # Returns
    ///
    /// - `Self` - Current UI localization string table (zero-allocation English defaults if unset).
    #[must_use]
    pub fn current() -> Self {
        UI_I18N_SIG.with(|slot: &RefCell<Option<Signal<UiI18nStrings>>>| {
            let current_sig: Option<Signal<UiI18nStrings>> = slot
                .try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<Signal<UiI18nStrings>>>| *guard);
            match current_sig {
                Some(sig) => ReactiveRuntime::untracked(|| sig.try_get())
                    .unwrap_or_else(Self::default_english),
                None => Self::default_english(),
            }
        })
    }

    /// Replaces the global reactive UI localization table on the active thread.
    ///
    /// # Arguments
    ///
    /// - `Self` - Localized UI string table to publish to all `euv-ui` widgets.
    pub fn set_global(strings: Self) {
        let _: bool = Self::use_global().set_if_changed(strings);
    }

    /// Resets the global UI localization table back to canonical English defaults.
    pub fn reset_default() {
        Self::set_global(Self::default_english());
    }
}
