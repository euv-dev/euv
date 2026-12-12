use super::*;

/// Parsed inline segment inside streaming Markdown paragraphs, headings, and list items.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StreamingMdInline {
    /// Plain text span.
    Text(String),
    /// Bold emphasis (`**text**`).
    Bold(String),
    /// Italic emphasis (`*text*`).
    Italic(String),
    /// Combined bold and italic emphasis (`***text***`).
    BoldItalic(String),
    /// Strikethrough emphasis (`~~text~~`).
    Strike(String),
    /// Underline emphasis (`<u>text</u>`).
    Underline(String),
    /// Highlighted inline span (`==text==` or `<mark>text</mark>`).
    Highlight(String),
    /// Tactile keyboard shortcut badge (`<kbd>Cmd+K</kbd>`).
    Kbd(String),
    /// Superscript inline annotation (`<sup>2</sup>`).
    Sup(String),
    /// Subscript inline annotation (`<sub>i</sub>`).
    Sub(String),
    /// Inline monospace code span (`` `code` ``).
    Code(String),
    /// Inline LaTeX math expression (`$expr$`).
    InlineMath(String),
    /// Clickable hyperlink (`[label](url)`).
    Link {
        /// Visible anchor label.
        label: String,
        /// Target hyperlink URL.
        url: String,
    },
    /// Embedded inline image (`![alt](url)`).
    Image {
        /// Accessible alt caption.
        alt: String,
        /// Image URI.
        url: String,
    },
    /// Interactive numeric citation chip (`[1]`, `[2]`, ...).
    Citation(usize),
    /// Footnote superscript reference (`[^id]`).
    FootnoteRef(String),
    /// Explicit inline hard line break.
    HardBreak,
}

/// Block-level AST variants produced by `StreamingMarkdownParser`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StreamingMdBlockKind {
    /// ATX heading (`H1`–`H6`) with pre-parsed inline spans.
    Heading {
        /// Heading depth (`1..=6`).
        level: u8,
        /// Plain heading text.
        text: String,
        /// Parsed inline spans inside the heading.
        inlines: Vec<StreamingMdInline>,
    },
    /// Rich inline paragraph.
    Paragraph(Vec<StreamingMdInline>),
    /// Fenced code block (including live preview of still-open diagram fences).
    CodeFence {
        /// Language tag (e.g. `"rust"`, `"python"`, `"mermaid"`).
        language: String,
        /// Optional header title or filename parsed from fence metadata.
        title: Option<String>,
        /// Optional 1-based highlighted line indices.
        highlight_lines: Vec<usize>,
        /// Code body text.
        code: String,
        /// `true` while the closing fence has not yet arrived in the stream.
        is_streaming_open: bool,
    },
    /// Finalized Mermaid diagram upgraded automatically once its closing fence arrives.
    Mermaid {
        /// Raw Mermaid diagram definition.
        source: String,
    },
    /// Finalized ECharts diagram upgraded automatically once its closing fence arrives.
    EChart {
        /// Raw ECharts option definition.
        source: String,
    },
    /// Finalized native zero-WebView HTML preview upgraded once its closing fence arrives.
    Html {
        /// Raw HTML5 markup source.
        source: String,
    },
    /// Interactive collapsible `<details><summary>...</summary>...</details>` disclosure block.
    Details {
        /// Visible disclosure header label.
        summary: String,
        /// Body Markdown/text content inside the disclosure.
        body: String,
        /// Whether the disclosure starts expanded.
        is_open: bool,
    },
    /// GitHub-flavored alert callout (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`).
    Alert {
        /// Semantic alert classification.
        kind: EuvMarkdownAlertKind,
        /// Optional custom heading override.
        title: Option<String>,
        /// Body text lines inside the alert.
        lines: Vec<String>,
    },
    /// Collapsible `<think>...</think>` AI reasoning trace block.
    Thinking {
        /// Accumulated reasoning text.
        content: String,
        /// `true` while `</think>` has not yet arrived.
        is_open: bool,
        /// Recorded reasoning duration in milliseconds.
        elapsed_ms: u64,
    },
    /// GFM pipe table with parsed alignments and normalized cell rows.
    Table {
        /// Header cell labels.
        headers: Vec<String>,
        /// Per-column horizontal alignment.
        alignments: Vec<EuvMarkdownAlign>,
        /// Matrix of body cell strings.
        rows: Vec<Vec<String>>,
    },
    /// Ordered, unordered, nested, or GFM task checklist.
    List {
        /// `true` for numbered lists (`1.`, `2.`, ...).
        ordered: bool,
        /// Starting ordinal number (`1` by default).
        start: usize,
        /// Ordered list items.
        items: Vec<StreamingMdListItem>,
    },
    /// Standard Markdown blockquote (`> ...`).
    Blockquote {
        /// Body text lines inside the blockquote.
        lines: Vec<String>,
    },
    /// Structured display math block (`$$...$$` or ```` ```math ````).
    DisplayMath {
        /// Raw LaTeX mathematical expression.
        expression: String,
    },
    /// Thematic horizontal divider (`---`, `***`, `___`).
    HorizontalRule,
    /// Footnote definition (`[^id]: description`).
    FootnoteDef {
        /// Footnote identifier.
        id: String,
        /// Footnote description text.
        content: String,
    },
}
