use super::*;

/// Resolved VS Code `.find-widget` color and corner-radius theme aligned with `Eva Light Bold` / `Eva Dark Bold` and live `ThemeTokens`.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct CodeFindTheme {
    /// Floating find bar surface (`editorWidget.background`).
    #[get(type(copy))]
    pub(crate) widget_bg: Color,
    /// Floating find bar crisp border (`editorWidget.border`).
    #[get(type(copy))]
    pub(crate) widget_border: Color,
    /// Secondary widget foreground for match counts (`editorWidget.foreground`).
    #[get(type(copy))]
    pub(crate) widget_fg: Color,
    /// Elevation shadow color (`widget.shadow`).
    #[get(type(copy))]
    pub(crate) widget_shadow: Color,
    /// Search input container background (`input.background`).
    #[get(type(copy))]
    pub(crate) input_bg: Color,
    /// Unfocused search input border (`input.border`).
    #[get(type(copy))]
    pub(crate) input_border: Color,
    /// Search input text ink (`input.foreground`).
    #[get(type(copy))]
    pub(crate) input_fg: Color,
    /// Search input placeholder ink (`input.placeholderForeground`).
    #[get(type(copy))]
    pub(crate) input_placeholder: Color,
    /// Active input focus ring border (`focusBorder`).
    #[get(type(copy))]
    pub(crate) focus_border: Color,
    /// Active option toggle background (`inputOption.activeBackground`).
    #[get(type(copy))]
    pub(crate) option_active_bg: Color,
    /// Active option toggle foreground (`inputOption.activeForeground`).
    #[get(type(copy))]
    pub(crate) option_active_fg: Color,
    /// Hover highlight background for toggles and nav buttons (`inputOption.hoverBackground`).
    #[get(type(copy))]
    pub(crate) option_hover_bg: Color,
    /// Default icon and inactive toggle ink (`icon.foreground`).
    #[get(type(copy))]
    pub(crate) icon_fg: Color,
    /// Disabled nav button icon ink (`disabledForeground`).
    #[get(type(copy))]
    pub(crate) disabled_fg: Color,
    /// Invalid-regex border and `"No results"` foreground (`errorForeground`).
    #[get(type(copy))]
    pub(crate) error_fg: Color,
    /// Active selected match highlight background (`editor.findMatchBackground`).
    #[get(type(copy))]
    pub(crate) match_current_bg: Color,
    /// Guaranteed high-contrast foreground ink over `match_current_bg`.
    #[get(type(copy))]
    pub(crate) match_current_fg: Color,
    /// Non-active match highlight background (`editor.findMatchHighlightBackground`).
    #[get(type(copy))]
    pub(crate) match_other_bg: Color,
    /// Widget container corner radius in logical pixels.
    #[get(type(copy))]
    pub(crate) widget_radius: f32,
    /// Option toggle and icon button corner radius in logical pixels.
    #[get(type(copy))]
    pub(crate) button_radius: f32,
}

/// Toggle options matching VS Code's find widget (`Aa` Match Case, `ab` Whole Word, `.*` Regex).
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct CodeFindOptions {
    /// Whether searches require exact letter casing (`Alt+C`).
    #[get(type(copy))]
    pub(crate) match_case: bool,
    /// Whether matches must start and end on word boundaries (`Alt+W`).
    #[get(type(copy))]
    pub(crate) whole_word: bool,
    /// Whether the query is parsed as a regular expression (`Alt+R`).
    #[get(type(copy))]
    pub(crate) use_regex: bool,
}

/// Single search match located within a code block or diff viewer line.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct CodeFindMatch {
    /// Zero-based logical line index within the searched document or diff line list.
    #[get(type(copy))]
    pub(crate) line_index: usize,
    /// Inclusive UTF-8 start byte offset within the raw line text.
    #[get(type(copy))]
    pub(crate) start_byte: usize,
    /// Exclusive UTF-8 end byte offset within the raw line text.
    #[get(type(copy))]
    pub(crate) end_byte: usize,
    /// Pane discriminator (`0` for single-pane code/unified diff or Side-by-Side left; `1` for Side-by-Side right).
    #[get(type(copy))]
    pub(crate) pane: u8,
}

/// Output of evaluating a find query against a slice of code or diff lines.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct CodeFindResult {
    /// Ordered match spans in document order.
    pub(crate) matches: Vec<CodeFindMatch>,
    /// Optional syntax error message when `use_regex` fails to compile.
    #[get(skip)]
    pub(crate) regex_error: Option<String>,
}

/// Reactive UI state backing one `EuvCodeBlock`, fullscreen code modal, or `EuvDiffViewer` find widget.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct CodeFindState {
    /// Whether the VS Code find widget bar is currently visible.
    #[get(type(copy))]
    pub(crate) open: bool,
    /// Current query string inside the find input.
    pub(crate) query: String,
    /// Active Match Case / Whole Word / Regex toggle flags.
    #[get(type(copy))]
    pub(crate) options: CodeFindOptions,
    /// Zero-based index of the active match inside `matches`.
    #[get(type(copy))]
    pub(crate) active_index: usize,
    /// All matches found for the current `(query, options)`.
    pub(crate) matches: Vec<CodeFindMatch>,
    /// Optional regex syntax error for the current query.
    #[get(skip)]
    pub(crate) regex_error: Option<String>,
}

/// Mounted scene-node handles for one in-place-updatable VS Code-style code find widget bar.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub(crate) struct CodeFindWidgetHandles {
    /// Outer full-width strip row (`Display::None` when closed).
    #[get(type(copy))]
    pub(crate) strip_node: NodeId,
    /// Floating VS Code `.find-widget` container box.
    #[get(type(copy))]
    pub(crate) box_node: NodeId,
    /// Bordered input box wrapping the `NodeKind::Input` and inline `Aa` / `ab` / `.*` toggles.
    #[get(type(copy))]
    pub(crate) input_wrap_node: NodeId,
    /// Native `NodeKind::Input` search box handle.
    #[get(type(copy))]
    pub(crate) input_node: NodeId,
    /// Match Case (`Aa`) toggle button handle.
    #[get(type(copy))]
    pub(crate) case_btn: NodeId,
    /// Match Case (`Aa`) toggle text handle.
    #[get(type(copy))]
    pub(crate) case_txt: NodeId,
    /// Match Whole Word (`ab`) toggle button handle.
    #[get(type(copy))]
    pub(crate) word_btn: NodeId,
    /// Match Whole Word (`ab`) toggle text handle.
    #[get(type(copy))]
    pub(crate) word_txt: NodeId,
    /// Use Regular Expression (`.*`) toggle button handle.
    #[get(type(copy))]
    pub(crate) regex_btn: NodeId,
    /// Use Regular Expression (`.*`) toggle text handle.
    #[get(type(copy))]
    pub(crate) regex_txt: NodeId,
    /// Match count / `"No results"` text handle.
    #[get(type(copy))]
    pub(crate) count_txt: NodeId,
    /// Previous match (`↑`) button handle.
    #[get(type(copy))]
    pub(crate) prev_btn: NodeId,
    /// Previous match (`↑`) icon canvas handle.
    #[get(type(copy))]
    pub(crate) prev_icon: NodeId,
    /// Next match (`↓`) button handle.
    #[get(type(copy))]
    pub(crate) next_btn: NodeId,
    /// Next match (`↓`) icon canvas handle.
    #[get(type(copy))]
    pub(crate) next_icon: NodeId,
    /// Close (`×`) button handle.
    #[get(type(copy))]
    pub(crate) close_btn: NodeId,
    /// Close (`×`) icon canvas handle.
    #[get(type(copy))]
    pub(crate) close_icon: NodeId,
}
