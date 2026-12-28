use super::*;

/// O(Δ) incremental streaming Markdown component with frozen committed blocks, live syntax healing, structured LaTeX math, `<think>` cards, clickable `[1]` citation popovers, auto-upgraded diagrams, blinking stream caret, and sticky auto-scroll.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvStreamingMarkdown {
    /// Reactive Markdown source string updated incrementally as chunks stream in.
    #[get(type(copy))]
    pub(crate) content: Signal<String>,
    /// Reactive streaming active flag controlling the blinking tail caret and open diagram code previews.
    #[get(type(copy))]
    pub(crate) is_streaming: Signal<bool>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the outer container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional reactive citation metadata list resolved for inline `[1]` chips and preview popovers.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) citations: Option<Signal<Vec<CitationSource>>>,
    /// Optional maximum scroll viewport height in logical pixels (`<= 0.0` expands naturally).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) max_height: f32,
    /// Optional reactive elapsed thinking duration in milliseconds shown on `<think>` cards.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) thinking_elapsed_ms: Option<Signal<u64>>,
    /// When `true`, mounts fenced `EuvCodeBlock` children collapsed by default (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_blocks_collapsed_by_default: bool,
    /// Optional interactive text selection mode forwarded to prose and embedded `EuvCodeBlock`s (`None` inherits from ancestors).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional hyperlink click callback receiving the target URL.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link_click: Option<MarkdownStrCallback>,
    /// Optional citation chip click callback receiving `(index, Option<&CitationSource>)`.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_citation_click: Option<StreamingCitationCallback>,
    /// Optional copy callback invoked when copying fenced code blocks or diagrams.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
