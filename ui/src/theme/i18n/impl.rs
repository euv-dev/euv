use super::*;

/// English canonical defaults for `UiI18nStrings`.
impl Default for UiI18nStrings {
    /// Creates the default English `UiI18nStrings` table matching built-in component labels.
    ///
    /// # Returns
    ///
    /// - `Self` - Default English UI string table.
    fn default() -> Self {
        Self {
            copy: UI_I18N_COPY.to_string(),
            copied: UI_I18N_COPIED.to_string(),
            regenerate: UI_I18N_REGENERATE.to_string(),
            helpful: UI_I18N_HELPFUL.to_string(),
            unhelpful: UI_I18N_UNHELPFUL.to_string(),
            send: UI_I18N_SEND.to_string(),
            stop: UI_I18N_STOP.to_string(),
            attach: UI_I18N_ATTACH.to_string(),
            jump_to_latest: UI_I18N_JUMP_LATEST.to_string(),
            status_pending: UI_I18N_STATUS_PENDING.to_string(),
            status_running: UI_I18N_STATUS_RUNNING.to_string(),
            status_done: UI_I18N_STATUS_DONE.to_string(),
            status_failed: UI_I18N_STATUS_FAILED.to_string(),
            expand: UI_I18N_EXPAND.to_string(),
            collapse: UI_I18N_COLLAPSE.to_string(),
            preview: UI_I18N_PREVIEW.to_string(),
            code: UI_I18N_CODE.to_string(),
            fullscreen: UI_I18N_FULLSCREEN.to_string(),
            exit_fullscreen: UI_I18N_EXIT_FULLSCREEN.to_string(),
            close: UI_I18N_CLOSE.to_string(),
            diff_unified: UI_I18N_DIFF_UNIFIED.to_string(),
            diff_side_by_side: UI_I18N_DIFF_SIDE_BY_SIDE.to_string(),
            diff_identical: UI_I18N_DIFF_IDENTICAL.to_string(),
            log_title: UI_I18N_LOG_TITLE.to_string(),
            log_filter: UI_I18N_LOG_FILTER.to_string(),
            log_following: UI_I18N_LOG_FOLLOWING.to_string(),
            log_paused: UI_I18N_LOG_PAUSED.to_string(),
            log_clear: UI_I18N_LOG_CLEAR.to_string(),
            kanban_empty: UI_I18N_KANBAN_EMPTY.to_string(),
            kanban_prev: UI_I18N_KANBAN_PREV.to_string(),
            kanban_next: UI_I18N_KANBAN_NEXT.to_string(),
            kanban_low: UI_I18N_KANBAN_LOW.to_string(),
            kanban_high: UI_I18N_KANBAN_HIGH.to_string(),
            kanban_urgent: UI_I18N_KANBAN_URGENT.to_string(),
            error_title: UI_I18N_ERR_TITLE.to_string(),
            error_retry: UI_I18N_ERR_RETRY.to_string(),
            error_reset: UI_I18N_ERR_RESET.to_string(),
            error_details: UI_I18N_ERR_DETAILS.to_string(),
            show_password: UI_I18N_SHOW_PASSWORD.to_string(),
            hide_password: UI_I18N_HIDE_PASSWORD.to_string(),
            text_actions: UI_I18N_TEXT_ACTIONS.to_string(),
            a11y_chat_thread: UI_I18N_A11Y_CHAT_THREAD.to_string(),
            a11y_chat_composer: UI_I18N_A11Y_CHAT_COMPOSER.to_string(),
            find_placeholder: UI_I18N_FIND_PLACEHOLDER.to_string(),
            find_no_results: UI_I18N_FIND_NO_RESULTS.to_string(),
            find_match_case: UI_I18N_FIND_MATCH_CASE.to_string(),
            find_whole_word: UI_I18N_FIND_WHOLE_WORD.to_string(),
            find_regex: UI_I18N_FIND_REGEX.to_string(),
            find_prev: UI_I18N_FIND_PREV.to_string(),
            find_next: UI_I18N_FIND_NEXT.to_string(),
            find_of_sep: UI_I18N_FIND_OF_SEP.to_string(),
        }
    }
}

/// Global thread-local reactive localization table helpers for `UiI18nStrings`.
impl UiI18nStrings {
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
            let fresh: Signal<UiI18nStrings> = Signal::new(Self::default());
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
    /// - `Self` - Current UI localization string table (English defaults if unset).
    #[must_use]
    pub fn current() -> Self {
        UI_I18N_SIG.with(|slot: &RefCell<Option<Signal<UiI18nStrings>>>| {
            let current_sig: Option<Signal<UiI18nStrings>> = slot
                .try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<Signal<UiI18nStrings>>>| *guard);
            current_sig
                .and_then(|sig: Signal<UiI18nStrings>| ReactiveRuntime::untracked(|| sig.try_get()))
                .unwrap_or_default()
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
        Self::set_global(Self::default());
    }
}
