use super::*;

/// Localized user-facing and accessibility string table consumed by built-in `euv-ui` chrome widgets.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct UiI18nStrings {
    /// Label for copy buttons across code blocks, logs, and chat messages.
    pub(crate) copy: String,
    /// Feedback label displayed immediately after copying text.
    pub(crate) copied: String,
    /// Label for chat assistant regenerate actions.
    pub(crate) regenerate: String,
    /// Label for positive assistant feedback.
    pub(crate) helpful: String,
    /// Label for negative assistant feedback.
    pub(crate) unhelpful: String,
    /// Label for primary chat send button.
    pub(crate) send: String,
    /// Label for chat stop-streaming button.
    pub(crate) stop: String,
    /// Label for chat attachment button.
    pub(crate) attach: String,
    /// Label for chat jump-to-latest pill.
    pub(crate) jump_to_latest: String,
    /// Tool execution pending status label.
    pub(crate) status_pending: String,
    /// Tool execution running status label.
    pub(crate) status_running: String,
    /// Tool execution succeeded status label.
    pub(crate) status_done: String,
    /// Tool execution failed status label.
    pub(crate) status_failed: String,
    /// Label for expanding collapsible code blocks and sections.
    pub(crate) expand: String,
    /// Label for collapsing expanded code blocks and sections.
    pub(crate) collapse: String,
    /// Label for code block rendered preview mode.
    pub(crate) preview: String,
    /// Label for code block source mode.
    pub(crate) code: String,
    /// Label for entering fullscreen overlay mode.
    pub(crate) fullscreen: String,
    /// Label for exiting fullscreen overlay mode.
    pub(crate) exit_fullscreen: String,
    /// Label for modal, drawer, and fullscreen close buttons.
    pub(crate) close: String,
    /// Label for unified diff view mode.
    pub(crate) diff_unified: String,
    /// Label for side-by-side diff view mode.
    pub(crate) diff_side_by_side: String,
    /// Label shown when diff inputs are identical.
    pub(crate) diff_identical: String,
    /// Default log viewer title.
    pub(crate) log_title: String,
    /// Default log viewer filter input placeholder.
    pub(crate) log_filter: String,
    /// Log viewer active auto-follow button label.
    pub(crate) log_following: String,
    /// Log viewer paused auto-follow button label.
    pub(crate) log_paused: String,
    /// Log viewer clear button label.
    pub(crate) log_clear: String,
    /// Kanban board empty column notice.
    pub(crate) kanban_empty: String,
    /// Kanban board move-previous button label.
    pub(crate) kanban_prev: String,
    /// Kanban board move-next button label.
    pub(crate) kanban_next: String,
    /// Kanban priority low badge label.
    pub(crate) kanban_low: String,
    /// Kanban priority high badge label.
    pub(crate) kanban_high: String,
    /// Kanban priority urgent badge label.
    pub(crate) kanban_urgent: String,
    /// Error boundary fallback headline.
    pub(crate) error_title: String,
    /// Error boundary retry action button label.
    pub(crate) error_retry: String,
    /// Error boundary force reset button label.
    pub(crate) error_reset: String,
    /// Error boundary expand details button label.
    pub(crate) error_details: String,
    /// Password visibility toggle accessible label when hidden.
    pub(crate) show_password: String,
    /// Password visibility toggle accessible label when revealed.
    pub(crate) hide_password: String,
    /// Text editing context menu accessible label.
    pub(crate) text_actions: String,
    /// Chat thread accessible label.
    pub(crate) a11y_chat_thread: String,
    /// Chat composer accessible label.
    pub(crate) a11y_chat_composer: String,
    /// Placeholder text for the VS Code-style code-block find input.
    pub(crate) find_placeholder: String,
    /// Counter label displayed when a code-block search yields zero matches.
    pub(crate) find_no_results: String,
    /// Accessible tooltip label for the Match Case (`Aa`) find option toggle.
    pub(crate) find_match_case: String,
    /// Accessible tooltip label for the Match Whole Word (`ab`) find option toggle.
    pub(crate) find_whole_word: String,
    /// Accessible tooltip label for the Use Regular Expression (`.*`) find option toggle.
    pub(crate) find_regex: String,
    /// Accessible tooltip label for the Previous Match (`Shift+Enter`) find button.
    pub(crate) find_prev: String,
    /// Accessible tooltip label for the Next Match (`Enter`) find button.
    pub(crate) find_next: String,
    /// Separator rendered between active match index and total match count (e.g. `" of "`).
    pub(crate) find_of_sep: String,
}
