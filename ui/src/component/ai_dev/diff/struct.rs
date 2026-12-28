use super::*;

/// Single inline token span inside a diff line indicating whether that word changed.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct DiffWordSpan {
    /// Token text slice.
    pub(crate) text: String,
    /// `true` when this inline token was inserted or deleted relative to its paired line.
    #[get(type(copy))]
    pub(crate) changed: bool,
}

/// Single line entry in a computed diff with dual 1-based line numbers and inline word spans.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct DiffLine {
    /// Whether this line is context, added, or removed.
    #[get(type(copy))]
    pub(crate) kind: DiffLineKind,
    /// 1-based line number in the original text (`None` for pure additions).
    #[get(type(copy))]
    pub(crate) old_line: Option<usize>,
    /// 1-based line number in the modified text (`None` for pure deletions).
    #[get(type(copy))]
    pub(crate) new_line: Option<usize>,
    /// Raw line text without trailing newline.
    pub(crate) text: String,
    /// Inline word-level diff spans populated for paired modified lines.
    pub(crate) word_spans: Vec<DiffWordSpan>,
}

/// Contiguous visible hunk or collapsed unchanged gap inside a grouped diff.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct DiffHunk {
    /// 1-based starting line in the original file.
    #[get(type(copy))]
    pub(crate) old_start: usize,
    /// Number of original lines covered by this hunk.
    #[get(type(copy))]
    pub(crate) old_count: usize,
    /// 1-based starting line in the modified file.
    #[get(type(copy))]
    pub(crate) new_start: usize,
    /// Number of modified lines covered by this hunk.
    #[get(type(copy))]
    pub(crate) new_count: usize,
    /// Ordered diff lines in this hunk.
    pub(crate) lines: Vec<DiffLine>,
    /// Number of unchanged lines collapsed inside this block (`0` for normal visible hunks).
    #[get(type(copy))]
    pub(crate) collapsed_unchanged: usize,
}

/// Aggregate insertion, deletion, and unchanged line counts for a diff.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct DiffSummary {
    /// Number of inserted lines (`+`).
    #[get(type(copy))]
    pub(crate) added: usize,
    /// Number of deleted lines (`-`).
    #[get(type(copy))]
    pub(crate) removed: usize,
    /// Number of unchanged context lines.
    #[get(type(copy))]
    pub(crate) unchanged: usize,
}

/// Interactive theme-safe code diff viewer supporting Unified & Side-by-Side modes, inline word-level highlights, dual line numbers, summary badges, and collapsible unchanged context blocks.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvDiffViewer {
    /// Original source text.
    pub(crate) old_text: String,
    /// Modified source text.
    pub(crate) new_text: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional header title for the original revision.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) old_title: String,
    /// Optional header title for the modified revision.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) new_title: String,
    /// Optional explicit language override (`EuvCodeLanguage::Auto` infers from revision filenames or code content).
    #[new(skip)]
    #[prop(custom)]
    pub(crate) language: EuvCodeLanguage,
    /// Initial presentation mode (`Unified` or `SideBySide`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) mode: DiffViewMode,
    /// Number of context lines kept visible around changed hunks (`0` uses default `3`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) context_lines: usize,
    /// Whether unchanged runs beyond `context_lines` start collapsed (`true` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom, default = true)]
    pub(crate) collapse_unchanged: bool,
    /// Optional style overrides merged onto the outer diff viewer card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional explicit text selection mode for diff code lines (`None` defaults to `TextSelectMode::None`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional maximum logical body height in pixels enabling internal vertical scrolling without clipping or tall empty slabs.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) max_height: Option<f32>,
    /// Whether the diff viewer stretches to fill its parent container height with an internal vertical scroll viewport.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) fill_height: bool,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
