use super::*;

/// Deterministic healing output for an active unfinalized streaming Markdown tail.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct HealedMarkdownTail {
    /// Syntactically balanced Markdown tail ready for immediate parsing and rendering.
    pub(crate) healed: String,
    /// `true` when an unclosed fenced code block was auto-closed.
    #[get(type(copy))]
    pub(crate) is_open_code_fence: bool,
    /// Lowercase language identifier of the active open code fence, if any.
    pub(crate) open_fence_lang: String,
    /// `true` when the open fence is a `mermaid` or `echart`/`echarts` diagram kept in live code preview until closed.
    #[get(type(copy))]
    pub(crate) is_open_diagram_fence: bool,
    /// `true` when an unclosed display math `$$` block was auto-closed.
    #[get(type(copy))]
    pub(crate) is_open_display_math: bool,
    /// `true` when an unclosed inline math `$...` span was auto-closed.
    #[get(type(copy))]
    pub(crate) is_open_inline_math: bool,
    /// `true` when an unclosed `<think>` reasoning block is still streaming.
    #[get(type(copy))]
    pub(crate) is_thinking_open: bool,
    /// `true` when a partial GFM pipe table header, separator, or trailing row was balanced.
    #[get(type(copy))]
    pub(crate) healed_table: bool,
    /// `true` when a dangling markdown link or image fragment was healed into safe display text.
    #[get(type(copy))]
    pub(crate) healed_link_or_image: bool,
    /// `true` when unclosed inline code or emphasis markers were balanced.
    #[get(type(copy))]
    pub(crate) healed_inline_emphasis: bool,
}
