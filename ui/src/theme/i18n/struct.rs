use super::*;

/// Localized user-facing and accessibility string table consumed by built-in `euv-ui` chrome widgets.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct UiI18nStrings {
    /// Label for copy buttons across code blocks, logs, and chat messages.
    pub(crate) copy: Cow<'static, str>,
    /// Feedback label displayed immediately after copying text.
    pub(crate) copied: Cow<'static, str>,
    /// Label for chat assistant regenerate actions.
    pub(crate) regenerate: Cow<'static, str>,
    /// Label for positive assistant feedback.
    pub(crate) helpful: Cow<'static, str>,
    /// Label for negative assistant feedback.
    pub(crate) unhelpful: Cow<'static, str>,
    /// Label for primary chat send button.
    pub(crate) send: Cow<'static, str>,
    /// Label for chat stop-streaming button.
    pub(crate) stop: Cow<'static, str>,
    /// Label for chat attachment button.
    pub(crate) attach: Cow<'static, str>,
    /// Label for chat jump-to-latest pill.
    pub(crate) jump_to_latest: Cow<'static, str>,
    /// Tool execution pending status label.
    pub(crate) status_pending: Cow<'static, str>,
    /// Tool execution running status label.
    pub(crate) status_running: Cow<'static, str>,
    /// Tool execution succeeded status label.
    pub(crate) status_done: Cow<'static, str>,
    /// Tool execution failed status label.
    pub(crate) status_failed: Cow<'static, str>,
    /// Label for expanding collapsible code blocks and sections.
    pub(crate) expand: Cow<'static, str>,
    /// Label for collapsing expanded code blocks and sections.
    pub(crate) collapse: Cow<'static, str>,
    /// Label for code block rendered preview mode.
    pub(crate) preview: Cow<'static, str>,
    /// Label for code block source mode.
    pub(crate) code: Cow<'static, str>,
    /// Label for entering fullscreen overlay mode.
    pub(crate) fullscreen: Cow<'static, str>,
    /// Label for exiting fullscreen overlay mode.
    pub(crate) exit_fullscreen: Cow<'static, str>,
    /// Label for modal, drawer, and fullscreen close buttons.
    pub(crate) close: Cow<'static, str>,
    /// Label for unified diff view mode.
    pub(crate) diff_unified: Cow<'static, str>,
    /// Label for side-by-side diff view mode.
    pub(crate) diff_side_by_side: Cow<'static, str>,
    /// Label shown when diff inputs are identical.
    pub(crate) diff_identical: Cow<'static, str>,
    /// Default log viewer title.
    pub(crate) log_title: Cow<'static, str>,
    /// Default log viewer filter input placeholder.
    pub(crate) log_filter: Cow<'static, str>,
    /// Log viewer active auto-follow button label.
    pub(crate) log_following: Cow<'static, str>,
    /// Log viewer paused auto-follow button label.
    pub(crate) log_paused: Cow<'static, str>,
    /// Log viewer clear button label.
    pub(crate) log_clear: Cow<'static, str>,
    /// Kanban board empty column notice.
    pub(crate) kanban_empty: Cow<'static, str>,
    /// Kanban board move-previous button label.
    pub(crate) kanban_prev: Cow<'static, str>,
    /// Kanban board move-next button label.
    pub(crate) kanban_next: Cow<'static, str>,
    /// Kanban priority low badge label.
    pub(crate) kanban_low: Cow<'static, str>,
    /// Kanban priority high badge label.
    pub(crate) kanban_high: Cow<'static, str>,
    /// Kanban priority urgent badge label.
    pub(crate) kanban_urgent: Cow<'static, str>,
    /// Error boundary fallback headline.
    pub(crate) error_title: Cow<'static, str>,
    /// Error boundary retry action button label.
    pub(crate) error_retry: Cow<'static, str>,
    /// Error boundary force reset button label.
    pub(crate) error_reset: Cow<'static, str>,
    /// Error boundary expand details button label.
    pub(crate) error_details: Cow<'static, str>,
    /// Password visibility toggle accessible label when hidden.
    pub(crate) show_password: Cow<'static, str>,
    /// Password visibility toggle accessible label when revealed.
    pub(crate) hide_password: Cow<'static, str>,
    /// Text editing context menu accessible label.
    pub(crate) text_actions: Cow<'static, str>,
    /// Chat thread accessible label.
    pub(crate) a11y_chat_thread: Cow<'static, str>,
    /// Chat composer accessible label.
    pub(crate) a11y_chat_composer: Cow<'static, str>,
    /// Placeholder text for the VS Code-style code-block find input.
    pub(crate) find_placeholder: Cow<'static, str>,
    /// Counter label displayed when a code-block search yields zero matches.
    pub(crate) find_no_results: Cow<'static, str>,
    /// Accessible tooltip label for the Match Case (`Aa`) find option toggle.
    pub(crate) find_match_case: Cow<'static, str>,
    /// Accessible tooltip label for the Match Whole Word (`ab`) find option toggle.
    pub(crate) find_whole_word: Cow<'static, str>,
    /// Accessible tooltip label for the Use Regular Expression (`.*`) find option toggle.
    pub(crate) find_regex: Cow<'static, str>,
    /// Accessible tooltip label for the Previous Match (`Shift+Enter`) find button.
    pub(crate) find_prev: Cow<'static, str>,
    /// Accessible tooltip label for the Next Match (`Enter`) find button.
    pub(crate) find_next: Cow<'static, str>,
    /// Separator rendered between active match index and total match count (e.g. `" of "`).
    pub(crate) find_of_sep: Cow<'static, str>,
}
