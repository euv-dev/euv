use super::*;

/// Standardized Markdown and Rich-Text formatting toolbar with active-format indicators, undo/redo availability, hairline separators, and hover-invariant buttons across all 34 themes.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvRichTextToolbar {
    /// Reactive list of currently active formatting actions highlighted in `Primary` style.
    #[get(type(copy))]
    pub(crate) active_formats: Signal<Vec<RichFormatAction>>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional reactive flag controlling whether the Undo button is enabled.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) can_undo: Option<Signal<bool>>,
    /// Optional reactive flag controlling whether the Redo button is enabled.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) can_redo: Option<Signal<bool>>,
    /// Optional style overrides merged onto the toolbar surface (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional callback invoked whenever a formatting or history action is triggered.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_action: Option<RichFormatCallback>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
