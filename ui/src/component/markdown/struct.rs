use super::*;

/// Custom maximum width and height constraints for `EuvCodeBlockSizeMode::Custom`.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct CustomCodeBlockSize {
    /// Optional maximum block width in logical pixels (`None` uses container width).
    #[get(type(copy))]
    pub(crate) max_width: Option<f32>,
    /// Optional maximum block height in logical pixels (`None` auto-expands vertically).
    #[get(type(copy))]
    pub(crate) max_height: Option<f32>,
}

/// Resolved VS Code `Eva Light Bold` / `Eva Dark Bold` color palette for `EuvCodeBlock`, `EuvDiffViewer`, and Markdown syntax chrome.
#[derive(Clone, Copy, Data, Debug, Eq, PartialEq)]
pub struct CodeThemePalette {
    /// Theme name (`"Eva Light Bold"` or `"Eva Dark Bold"`).
    pub(crate) theme_name: &'static str,
    /// Editor surface background (`editor.background`).
    #[get(type(copy))]
    pub(crate) background: Color,
    /// Header / tab bar background (`editorGroupHeader.tabsBackground`).
    #[get(type(copy))]
    pub(crate) header_bg: Color,
    /// Crisp container border color (`editorGroup.border`).
    #[get(type(copy))]
    pub(crate) border: Color,
    /// Default code foreground (`editor.foreground` / `variable.other`).
    #[get(type(copy))]
    pub(crate) foreground: Color,
    /// Line number gutter foreground (`editorLineNumber.foreground`).
    #[get(type(copy))]
    pub(crate) line_number: Color,
    /// Active line number gutter foreground (`editorLineNumber.activeForeground`).
    #[get(type(copy))]
    pub(crate) line_number_active: Color,
    /// Highlighted line background (`editor.lineHighlightBackground`).
    #[get(type(copy))]
    pub(crate) line_highlight: Color,
    /// Comment token color (`comment`, italic).
    #[get(type(copy))]
    pub(crate) comment: Color,
    /// Storage / modifier / import keyword token color (bold).
    #[get(type(copy))]
    pub(crate) keyword: Color,
    /// Control-flow / logical / comparison keyword token color (bold).
    #[get(type(copy))]
    pub(crate) control: Color,
    /// Language `self` / `this` / `super` token color (bold).
    #[get(type(copy))]
    pub(crate) self_keyword: Color,
    /// Arithmetic / bitwise / Rust assignment operator token color.
    #[get(type(copy))]
    pub(crate) operator: Color,
    /// String literal token color.
    #[get(type(copy))]
    pub(crate) string: Color,
    /// String escape sequence token color.
    #[get(type(copy))]
    pub(crate) escape: Color,
    /// Numeric literal / ALL-CAPS constant variable token color.
    #[get(type(copy))]
    pub(crate) number: Color,
    /// Language constant / boolean token color (bold).
    #[get(type(copy))]
    pub(crate) constant: Color,
    /// Function / macro / attribute / lifetime token color (bold).
    #[get(type(copy))]
    pub(crate) function: Color,
    /// User type / trait / struct token color.
    #[get(type(copy))]
    pub(crate) ty: Color,
    /// Built-in primitive / numeric type token color.
    #[get(type(copy))]
    pub(crate) primitive: Color,
    /// Function parameter token color (`variable.parameter`).
    #[get(type(copy))]
    pub(crate) parameter: Color,
    /// Property / namespace / heading token color.
    #[get(type(copy))]
    pub(crate) property: Color,
    /// Comma / delimiter punctuation token color.
    #[get(type(copy))]
    pub(crate) punctuation: Color,
    /// Colon separator punctuation token color.
    #[get(type(copy))]
    pub(crate) punct_colon: Color,
    /// Statement terminator (`;`) punctuation token color.
    #[get(type(copy))]
    pub(crate) punct_semi: Color,
    /// Member access dot (bold) / non-Rust assignment (normal) punctuation color.
    #[get(type(copy))]
    pub(crate) punct_dot: Color,
    /// Inline code chip background.
    #[get(type(copy))]
    pub(crate) inline_code_bg: Color,
    /// Inline code chip foreground.
    #[get(type(copy))]
    pub(crate) inline_code_fg: Color,
    /// Blockquote surface background.
    #[get(type(copy))]
    pub(crate) quote_bg: Color,
    /// Blockquote left accent border.
    #[get(type(copy))]
    pub(crate) quote_border: Color,
    /// Hyperlink foreground color.
    #[get(type(copy))]
    pub(crate) link: Color,
    /// Diff insertion foreground color (`markup.inserted.diff`).
    #[get(type(copy))]
    pub(crate) diff_add: Color,
    /// Diff added gutter bar accent (`editorGutter.addedBackground`).
    #[get(type(copy))]
    pub(crate) diff_gutter_add: Color,
    /// Diff deletion foreground / gutter bar color (`markup.deleted.diff` / `editorGutter.deletedBackground`).
    #[get(type(copy))]
    pub(crate) diff_del: Color,
    /// Diff hunk header / range foreground (`meta.diff.range.unified`).
    #[get(type(copy))]
    pub(crate) diff_header: Color,
    /// Translucent inserted line background overlay (`diffEditor.insertedLineBackground`).
    #[get(type(copy))]
    pub(crate) diff_add_line: Color,
    /// Translucent inserted inline text background overlay (`diffEditor.insertedTextBackground`).
    #[get(type(copy))]
    pub(crate) diff_add_text: Color,
    /// Translucent removed line background overlay (`diffEditor.removedLineBackground`).
    #[get(type(copy))]
    pub(crate) diff_del_line: Color,
    /// Translucent removed inline text background overlay (`diffEditor.removedTextBackground`).
    #[get(type(copy))]
    pub(crate) diff_del_text: Color,
    /// Diagonal hatch fill stroke color for unmatched Side-by-Side diff rows (`diffEditor.diagonalFill`).
    #[get(type(copy))]
    pub(crate) diff_diagonal: Color,
    /// Collapsed unchanged region bar background (`diffEditor.unchangedRegionBackground`).
    #[get(type(copy))]
    pub(crate) diff_unchanged_bg: Color,
    /// Collapsed unchanged region bar foreground (`diffEditor.unchangedRegionForeground`).
    #[get(type(copy))]
    pub(crate) diff_unchanged_fg: Color,
    /// Six-level bracket pair colorization pool (`editorBracketHighlight.foreground1..6`).
    pub(crate) brackets: [Color; 6],
}

/// Cross-line lexical state for Eva Bold multi-line comments and independent per-bracket-type colorization.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub struct CodeTokenizerState {
    /// Whether scanning is currently inside a `/* ... */` multi-line block comment.
    #[get(type(copy))]
    pub(crate) in_block_comment: bool,
    /// Active nesting depth for `(...)` parentheses (independent color pool).
    #[get(type(copy))]
    pub(crate) paren_depth: u8,
    /// Active nesting depth for `[...]` square brackets (independent color pool).
    #[get(type(copy))]
    pub(crate) bracket_depth: u8,
    /// Active nesting depth for `{...}` curly braces (independent color pool).
    #[get(type(copy))]
    pub(crate) brace_depth: u8,
}

/// Single syntax-highlighted span within a source code line.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct CodeSpan {
    /// Raw text slice of the token.
    pub(crate) text: String,
    /// Semantic token classification.
    #[get(type(copy))]
    pub(crate) kind: CodeTokenKind,
}

/// Single item inside an `EuvMarkdownList` supporting nesting, child Markdown blocks, and interactive GFM checkboxes.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvMarkdownListItem {
    /// Item text (may include inline Markdown syntax).
    pub(crate) text: String,
    /// Nesting indentation level (`0` = top level).
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Optional GFM task checklist state (`Some(true)` checked, `Some(false)` unchecked, `None` normal item).
    #[get(skip)]
    pub(crate) checked: Option<bool>,
    /// Optional recursively parsed child Markdown blocks (for example indented fenced code blocks or nested callouts).
    #[new(skip)]
    pub(crate) children: Vec<EuvMarkdownBlock>,
}

/// Single term and definition entry inside an `EuvMarkdownDefList`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvMarkdownDefItem {
    /// Defined term header.
    pub(crate) term: String,
    /// One or more definition descriptions for the term.
    pub(crate) definitions: Vec<String>,
}

/// Single parsed footnote definition rendered at the bottom of `EuvMarkdown`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvMarkdownFootnote {
    /// Footnote identifier (e.g. `"1"` or `"perf"`).
    pub(crate) id: String,
    /// Footnote Markdown description text.
    pub(crate) content: String,
}

/// Custom top-right header action descriptor rendered inside `EuvCodeBlock`.
#[derive(Clone, CustomDebug, Data)]
pub struct EuvCodeBlockAction {
    /// Accessible button label and optional visible text caption.
    pub(crate) label: String,
    /// Optional native vector icon rendered inside the action button.
    #[get(type(copy))]
    pub(crate) icon: Option<EuvIconName>,
    /// When `true`, displays `label` as visible text alongside any configured `icon`.
    #[get(type(copy))]
    pub(crate) show_label: bool,
    /// Optional click handler invoked when the user activates this action button.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_click: Option<CodeBlockActionCallback>,
}

/// Line-offset and 64-line tokenizer-checkpoint index enabling O(viewport) virtualized `EuvCodeBlock` mounting and scrolling.
#[derive(Clone, Debug)]
pub struct CodeBlockVirtualIndex {
    /// Shared immutable source code buffer.
    pub(crate) code: Rc<str>,
    /// Pre-resolved syntax highlighting language.
    pub(crate) lang: CodeLang,
    /// Byte `(start, end)` range of every logical line (excluding trailing `\r`/`\n`).
    pub(crate) line_ranges: Vec<(usize, usize)>,
    /// Maximum visual column width observed across all lines for horizontal scrollbar sizing.
    pub(crate) max_cols: usize,
    /// Lazily populated `CodeTokenizerState` snapshots taken at every `CODE_TOKENIZER_CHECKPOINT_STRIDE` line boundary.
    pub(crate) checkpoints: RefCell<Vec<CodeTokenizerState>>,
}

/// VS Code `Eva Light Bold` / `Eva Dark Bold` syntax-highlighted native code block with H+V scrolling, line numbers, fullscreen modal, selectable text, and animated copy action.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvCodeBlock {
    /// Source code text to display and highlight.
    pub(crate) code: String,
    /// Active theme tokens controlling Light (`Eva Light Bold`) vs Dark (`Eva Dark Bold`) palette selection.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Syntax language selection (`EuvCodeLanguage::Auto` auto-detects; `EuvCodeLanguage::Custom(...)` passes through any unmaintained tag losslessly).
    #[new(skip)]
    #[prop(custom)]
    pub(crate) language: EuvCodeLanguage,
    /// Optional filename for automatic preview detection, not a visible toolbar label.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) filename: Option<String>,
    /// Whether to display the left line-number gutter (`true` by default for multi-line blocks or via builder).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) show_line_numbers: bool,
    /// Optional 1-based line numbers rendered with Eva line-highlight tint.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) highlight_lines: Vec<usize>,
    /// Maximum inline viewport height in logical pixels used by `Fixed` and `AutoExpandWidth` modes (`0.0` defaults to `360.0`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) max_height: f32,
    /// Inline width and height sizing mode (`EuvCodeBlockSizeMode::AutoExpand` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) size_mode: EuvCodeBlockSizeMode,
    /// When `true`, expands the code block root and scrollable viewport to fill `100%` of its parent height even for short files.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) fill_height: bool,
    /// When `true`, mounts the code block collapsed to its single-line header bar until expanded by the user (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) collapsed_by_default: bool,
    /// When `true`, renders the icon-only expand/collapse toggle button in the top-right header (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) show_collapse_button: bool,
    /// Optional override controlling visibility of the built-in fullscreen action button (`None` defaults to `true`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) show_fullscreen_button: Option<bool>,
    /// Ordered custom top-right header action buttons rendered after built-in toolbar actions.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) header_actions: Vec<EuvCodeBlockAction>,
    /// When `true`, mounts previewable Markdown/HTML code blocks directly in live Preview mode instead of Code mode (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) default_preview: bool,
    /// When `true`, suppresses the header Preview/Code toggle even for Markdown or HTML blocks (used as a recursion guard inside Markdown previews).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) preview_disabled: bool,
    /// Optional text selection and copy mode for code lines (`None` defaults to `TextSelectMode::SelectAndCopy`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional callback invoked with the raw code when the user clicks Copy.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown heading component (`H1`–`H6`) with typographic scale and optional accent rule.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvMarkdownHeading {
    /// Heading level (`1..=6`).
    #[get(type(copy))]
    pub(crate) level: u8,
    /// Heading text content.
    pub(crate) text: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown inline code pill styled with exact VS Code Eva inline-code colors.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvMarkdownInlineCode {
    /// Inline code snippet.
    pub(crate) code: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown display math block (`$$...$$`) with rich Unicode mathematical formatting.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvMarkdownMath {
    /// Raw LaTeX/math expression body.
    pub(crate) expression: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown rich inline paragraph supporting bold, italic, bold-italic, strikethrough, highlight, sup/sub, inline code, math, footnotes, images, links, hard breaks, and `<kbd>` caps.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMarkdownParagraph {
    /// Parsed inline spans to flow cleanly inside the paragraph.
    pub(crate) inlines: Vec<EuvMarkdownInline>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional relative asset base prefix used when resolving local image URLs (e.g. `"./"` or `"../"`).
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Optional callback invoked when a user taps a Markdown hyperlink.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<MarkdownStrCallback>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown blockquote and GitHub-flavored Alert callout (`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`).
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMarkdownQuote {
    /// Semantic quote or alert variant.
    #[get(type(copy))]
    pub(crate) kind: EuvMarkdownAlertKind,
    /// Text lines rendered inside the quote body.
    pub(crate) lines: Vec<String>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional custom callout header title (for example from `::: warning Title`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) title: Option<String>,
    /// Pre-parsed nested child Markdown blocks rendered inside the callout body.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) children: Vec<EuvMarkdownBlock>,
    /// Inline sizing mode forwarded to nested `EuvCodeBlock` blocks inside the callout.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_block_size_mode: EuvCodeBlockSizeMode,
    /// When `true`, mounts nested `EuvCodeBlock` blocks inside the callout collapsed by default (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_blocks_collapsed_by_default: bool,
    /// When `true`, disables Preview toggles on nested `EuvCodeBlock` blocks inside the callout.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_preview_disabled: bool,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional relative asset base prefix forwarded to inline images inside the callout.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Optional link-click callback propagated to paragraphs inside the callout.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<MarkdownStrCallback>,
    /// Optional copy callback propagated to nested `EuvCodeBlock` blocks inside the callout.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional task-toggle callback propagated to nested checklists inside the callout.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_toggle_task: Option<Rc<dyn Fn(usize, bool)>>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown unordered, ordered, nested, and interactive GFM task-checklist component.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMarkdownList {
    /// Whether list items render with ordinal numbering (`1.`, `2.`, ...).
    #[get(type(copy))]
    pub(crate) ordered: bool,
    /// List items to render.
    pub(crate) items: Vec<EuvMarkdownListItem>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Starting ordinal index for ordered lists (`0` defaults to `1`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) start: usize,
    /// Inline sizing mode forwarded to nested `EuvCodeBlock` blocks inside list items.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_block_size_mode: EuvCodeBlockSizeMode,
    /// When `true`, mounts nested `EuvCodeBlock` blocks inside list items collapsed by default (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_blocks_collapsed_by_default: bool,
    /// When `true`, disables Preview toggles on nested `EuvCodeBlock` blocks inside list items.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_preview_disabled: bool,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional relative asset base prefix forwarded to inline images inside list items.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Optional link-click handler for hyperlinks inside list items.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<MarkdownStrCallback>,
    /// Optional copy callback propagated to nested `EuvCodeBlock` blocks inside list items.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional callback invoked with `(item_index, next_checked)` when toggling a task item.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_toggle_task: Option<Rc<dyn Fn(usize, bool)>>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native GFM Markdown table with column alignment (`Left`, `Center`, `Right`), horizontal scroll on narrow viewports, tinted header, and zebra striping.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMarkdownTable {
    /// Column header titles.
    pub(crate) headers: Vec<String>,
    /// Column horizontal alignments.
    pub(crate) alignments: Vec<EuvMarkdownAlign>,
    /// Data rows.
    pub(crate) rows: Vec<Vec<String>>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional relative asset base prefix forwarded to inline images inside table cells.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Optional link-click handler for links inside table cells.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<MarkdownStrCallback>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown definition list rendering bold terms and indented descriptions.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMarkdownDefList {
    /// Term and definition entries.
    pub(crate) items: Vec<EuvMarkdownDefItem>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional relative asset base prefix forwarded to inline images inside definitions.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Optional link-click handler for links inside definitions.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<MarkdownStrCallback>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown footnotes footer section rendering numbered `[^id]` entries.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMarkdownFootnotes {
    /// Ordered footnote entries.
    pub(crate) footnotes: Vec<EuvMarkdownFootnote>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional relative asset base prefix forwarded to inline images inside footnotes.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Optional link-click handler for links inside footnotes.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<MarkdownStrCallback>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown thematic horizontal divider (`---`).
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvMarkdownDivider {
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown image figure loading and rendering real decoded RGBA8 pixels with optional alt caption.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvMarkdownImage {
    /// Accessible alt / caption text.
    pub(crate) alt: String,
    /// Image URL or local asset path.
    pub(crate) url: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional relative asset base prefix used when resolving local image URLs (e.g. `"./"` or `"../"`).
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Native Markdown collapsible `<details><summary>` disclosure block supporting rich nested Markdown content.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMarkdownDetails {
    /// Always-visible disclosure header.
    pub(crate) summary: String,
    /// Collapsible content lines.
    pub(crate) body: Vec<String>,
    /// Reactive expanded state signal.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional explicit text selection and copy mode (`None` inherits from ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional relative asset base prefix forwarded to nested Markdown blocks.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Default inline sizing mode forwarded to fenced `EuvCodeBlock` blocks inside expanded details (`EuvCodeBlockSizeMode::AutoExpand` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_block_size_mode: EuvCodeBlockSizeMode,
    /// When `true`, mounts fenced `EuvCodeBlock` blocks inside expanded details collapsed by default (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_blocks_collapsed_by_default: bool,
    /// When `true`, disables Preview toggles on fenced `EuvCodeBlock` blocks inside expanded details.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_preview_disabled: bool,
    /// Optional link-click handler inside expanded details.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<MarkdownStrCallback>,
    /// Optional code copy handler inside expanded details.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional task toggle handler inside expanded details.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_toggle_task: Option<Rc<dyn Fn(usize, bool)>>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Complete GitHub-Flavored & Extended Markdown native document renderer composing every Markdown component, native vector `EuvMermaid`, and Eva-themed `EuvCodeBlock`.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMarkdown {
    /// Raw Markdown source text.
    pub(crate) source: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional unified container/text style override (supports `text_select` via `style! { text_select: ... }`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) style: Option<Style>,
    /// Optional explicit text selection and copy mode (`None` inherits from `style` or ancestors, defaulting to `TextSelectMode::None`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional explicit text selection mode forwarded exclusively to fenced `EuvCodeBlock` blocks (`None` defaults to `TextSelectMode::None`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_text_select: Option<TextSelectMode>,
    /// Optional relative asset base prefix used when resolving local Markdown image URLs (e.g. `"./"` or `"../"`).
    #[new(skip)]
    #[prop(custom)]
    pub(crate) asset_base: String,
    /// Default inline sizing mode forwarded to fenced `EuvCodeBlock` blocks (`EuvCodeBlockSizeMode::AutoExpand` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_block_size_mode: EuvCodeBlockSizeMode,
    /// When `true`, mounts fenced `EuvCodeBlock` blocks collapsed by default (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_blocks_collapsed_by_default: bool,
    /// When `true`, disables Preview toggles on fenced `EuvCodeBlock` blocks inside this document (recursion guard for Markdown previews).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_preview_disabled: bool,
    /// Optional link-click handler receiving the destination URL.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<MarkdownStrCallback>,
    /// Optional code-block copy handler receiving the copied code.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional interactive task-checkbox toggle handler receiving `(index, checked)`.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_toggle_task: Option<Rc<dyn Fn(usize, bool)>>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
