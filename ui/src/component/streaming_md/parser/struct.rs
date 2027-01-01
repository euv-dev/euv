use super::*;

/// Single item inside a streaming Markdown list supporting nesting and GFM task checkboxes.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct StreamingMdListItem {
    /// Raw item body text.
    pub(crate) raw_text: String,
    /// Parsed inline spans for rich rendering.
    pub(crate) inlines: Vec<StreamingMdInline>,
    /// Nesting indentation depth (`0` = top level).
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Optional GFM task checkbox state (`Some(true)` checked, `Some(false)` unchecked, `None` normal item).
    #[get(type(copy))]
    pub(crate) checked: Option<bool>,
}

/// Stable-ID block node emitted by `StreamingMarkdownParser`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct StreamingMdBlock {
    /// Monotonic stable block identifier (`1, 2, 3, ...`) immutable once committed.
    #[get(type(copy))]
    pub(crate) block_id: u64,
    /// Parsed block AST payload.
    pub(crate) kind: StreamingMdBlockKind,
}

/// Reference source metadata associated with an inline numeric citation chip (`[1]`, `[2]`, ...).
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct CitationSource {
    /// 1-based citation index matching `[index]` in Markdown text.
    #[get(type(copy))]
    pub(crate) index: usize,
    /// Human-readable source document title.
    pub(crate) title: String,
    /// Target source URL or path.
    pub(crate) url: String,
    /// Brief excerpt shown inside the citation preview popover.
    pub(crate) snippet: String,
}

/// Collected footnote entry extracted from `[^id]: content` blocks.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct StreamingFootnote {
    /// Footnote identifier (e.g. `"1"`, `"note"`).
    pub(crate) id: String,
    /// Footnote explanation text.
    pub(crate) content: String,
}

/// Delta summary returned by each `StreamingMarkdownParser::push_chunk` call.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct StreamingParseDelta {
    /// Number of newly finalized prefix blocks appended to `committed_blocks` during this chunk.
    #[get(type(copy))]
    pub(crate) newly_committed_count: usize,
    /// Total count of frozen committed blocks after this chunk.
    #[get(type(copy))]
    pub(crate) committed_total: usize,
    /// `true` when `healed_tail_blocks` changed and the single live tail node should patch.
    #[get(type(copy))]
    pub(crate) tail_changed: bool,
    /// `true` while an unclosed `<think>` reasoning block is streaming.
    #[get(type(copy))]
    pub(crate) thinking_open: bool,
    /// `true` after `finish()` has finalized the document.
    #[get(type(copy))]
    pub(crate) finished: bool,
}

/// Single scanned line span inside the active tail buffer.
#[derive(Clone, Copy, Data, Debug, Eq, New, PartialEq)]
pub(crate) struct TailLineSpan {
    /// Inclusive starting byte offset in the source tail.
    #[get(type(copy))]
    pub(crate) start: usize,
    /// Exclusive ending byte offset before `\n` (and `\r` if CRLF).
    #[get(type(copy))]
    pub(crate) content_end: usize,
    /// Exclusive ending byte offset immediately after `\n` (or EOF).
    #[get(type(copy))]
    pub(crate) next_start: usize,
    /// `true` when this line was terminated by an explicit `\n`.
    #[get(type(copy))]
    pub(crate) has_newline: bool,
}

/// True O(Δ) incremental streaming Markdown state machine maintaining an immutable committed prefix and healed active tail.
#[derive(Clone, Data, Debug, Default, New)]
pub struct StreamingMarkdownParser {
    /// Immutable frozen prefix blocks with stable monotonic `block_id`s (never re-parsed).
    #[new(skip)]
    pub(crate) committed_blocks: Vec<StreamingMdBlock>,
    /// Unfinalized active tail bytes waiting for a deterministic block boundary.
    #[new(skip)]
    pub(crate) active_tail: String,
    /// Monotonic read cursor inside `active_tail` avoiding `O(N^2)` front-drains on large streams.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) tail_offset: usize,
    /// Live blocks parsed solely from `heal_streaming_markdown(&active_tail)`.
    #[new(skip)]
    pub(crate) healed_tail_blocks: Vec<StreamingMdBlock>,
    /// Reusable scratch vector avoiding per-chunk tail AST vector reallocations.
    #[new(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tail_blocks_scratch: Vec<StreamingMdBlock>,
    /// Monotonic revision incremented strictly when `healed_tail_blocks` changes.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) tail_revision: u64,
    /// Registered external citation sources for `[1]` chip lookup.
    #[new(skip)]
    pub(crate) citations: Vec<CitationSource>,
    /// Collected footnote definitions encountered in committed blocks.
    #[new(skip)]
    pub(crate) footnotes: Vec<StreamingFootnote>,
    /// Count of monotonic committed block identifiers allocated so far (next block gets `allocated_block_count + 1`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) allocated_block_count: u64,
    /// `true` once `finish()` has flushed all remaining tail bytes.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) is_finished: bool,
    /// `true` while an unclosed `<think>` reasoning block is currently streaming.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) is_thinking_open: bool,
    /// Accumulated elapsed reasoning duration in milliseconds for the active `<think>` block.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) thinking_elapsed_ms: u64,
    /// Total UTF-8 bytes ingested since creation or last `reset()`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) raw_byte_len: usize,
}
