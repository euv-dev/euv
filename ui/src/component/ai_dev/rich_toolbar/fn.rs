use super::*;

/// Returns `(button_label, a11y_label)` for a `RichFormatAction`.
///
/// # Arguments
///
/// - `RichFormatAction` - Toolbar action variant.
///
/// # Returns
///
/// - `(&'static str, &'static str)` - Visible compact label and descriptive accessibility label.
#[must_use]
pub(crate) fn rich_format_action_labels(action: RichFormatAction) -> (&'static str, &'static str) {
    match action {
        RichFormatAction::Bold => (RTB_LBL_BOLD, RTB_A11Y_BOLD),
        RichFormatAction::Italic => (RTB_LBL_ITALIC, RTB_A11Y_ITALIC),
        RichFormatAction::Strike => (RTB_LBL_STRIKE, RTB_A11Y_STRIKE),
        RichFormatAction::Code => (RTB_LBL_CODE, RTB_A11Y_CODE),
        RichFormatAction::Heading => (RTB_LBL_HEADING, RTB_A11Y_HEADING),
        RichFormatAction::Quote => (RTB_LBL_QUOTE, RTB_A11Y_QUOTE),
        RichFormatAction::List => (RTB_LBL_LIST, RTB_A11Y_LIST),
        RichFormatAction::Link => (RTB_LBL_LINK, RTB_A11Y_LINK),
        RichFormatAction::Table => (RTB_LBL_TABLE, RTB_A11Y_TABLE),
        RichFormatAction::Undo => (RTB_LBL_UNDO, RTB_A11Y_UNDO),
        RichFormatAction::Redo => (RTB_LBL_REDO, RTB_A11Y_REDO),
    }
}

/// Applies a Markdown formatting action to `selection` (or inserts a clean template when empty).
///
/// # Arguments
///
/// - `&str` - Selected text snippet (may be empty).
/// - `RichFormatAction` - Formatting transformation to apply.
///
/// # Returns
///
/// - `String` - Formatted Markdown string.
#[must_use]
pub(crate) fn apply_markdown_format(selection: &str, action: RichFormatAction) -> String {
    let body: &str = if selection.is_empty() {
        RTB_DEFAULT_PLACEHOLDER
    } else {
        selection
    };
    match action {
        RichFormatAction::Bold => format!("**{body}**"),
        RichFormatAction::Italic => format!("*{body}*"),
        RichFormatAction::Strike => format!("~~{body}~~"),
        RichFormatAction::Code => format!("`{body}`"),
        RichFormatAction::Heading => format!("## {body}"),
        RichFormatAction::Quote => format!("> {body}"),
        RichFormatAction::List => format!("- {body}"),
        RichFormatAction::Link => format!("[{body}]({RTB_LINK_URL_PLACEHOLDER})"),
        RichFormatAction::Table => {
            if selection.is_empty() {
                RTB_TABLE_TEMPLATE.to_string()
            } else {
                format!("{selection}\n\n{RTB_TABLE_TEMPLATE}")
            }
        }
        RichFormatAction::Undo | RichFormatAction::Redo => selection.to_string(),
    }
}
