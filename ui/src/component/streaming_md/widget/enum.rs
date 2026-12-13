use super::*;

/// Inline text span category eligible for in-place streaming tail updates inside a formatted paragraph.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FormattedTailSpanKind {
    /// Unstyled body text span.
    Text,
    /// Bold emphasis span.
    Bold,
    /// Italic emphasis span.
    Italic,
    /// Combined bold-italic emphasis span.
    BoldItalic,
    /// Underlined text span.
    Underline,
    /// Strikethrough text span.
    Strike,
}

/// Active live tail DOM slot retained across streaming chunks for zero-teardown in-place text patching.
#[derive(Clone, Debug)]
pub(crate) enum LiveTailSlot {
    /// No patchable tail slot is currently mounted.
    None,
    /// Single plain-text paragraph `NodeKind::Text` leaf node.
    PlainParagraph {
        /// Mounted leaf text node inside `tail_host`.
        text_node: NodeId,
    },
    /// Single formatted flex-wrap paragraph whose trailing styled/plain text span can grow in place.
    FormattedParagraph {
        /// Flex-wrap row container holding the paragraph's inline nodes.
        row_node: NodeId,
        /// Last `NodeKind::Text` child of `row_node`.
        last_text_node: NodeId,
        /// Frozen prefix inline spans preceding the trailing text span.
        prefix_inlines: Vec<StreamingMdInline>,
        /// Styling kind of the trailing inline text span.
        last_kind: FormattedTailSpanKind,
        /// Word-wrapped piece strings currently mounted for the trailing span.
        prev_pieces: Vec<String>,
    },
    /// Open streaming fenced code block card whose single code `NodeKind::Text` leaf updates in place until closing fence commit.
    OpenCodeFence {
        /// Monospace code body `NodeKind::Text` node updated in place.
        code_text_node: NodeId,
        /// Shared live code buffer read by the card's Copy button.
        live_code_buf: Rc<RefCell<String>>,
        /// Normalized fence language label.
        language: String,
        /// Optional fence title or filename badge.
        title: Option<String>,
        /// Highlighted line numbers configured on the fence header.
        highlight_lines: Vec<usize>,
    },
    /// Open streaming `<think>` reasoning card whose body text updates in place while its header timer ticks independently.
    OpenThinking {
        /// Reasoning body `NodeKind::Text` node updated in place.
        body_text_node: NodeId,
    },
}

/// Action returned from the pure-Rust streaming parse phase before touching the scene tree.
#[derive(Clone, Debug)]
pub(crate) enum TailUpdatePlan {
    /// Active healed tail is unchanged; skip all tail DOM work.
    Unchanged,
    /// Mutate the single plain-text paragraph leaf node in place.
    PatchPlainParagraph {
        /// Target leaf text node.
        text_node: NodeId,
        /// Complete updated paragraph text.
        next_text: String,
    },
    /// Mutate or incrementally append word-piece text nodes on an existing formatted paragraph row.
    PatchFormattedParagraph {
        /// Flex-wrap row container node.
        row_node: NodeId,
        /// Existing last text node inside `row_node`.
        last_text_node: NodeId,
        /// Updated text for `last_text_node` when it changed.
        updated_last_piece: Option<String>,
        /// Newly appended word pieces beyond `prev_last_idx`.
        appended_pieces: Vec<String>,
        /// Full piece list cached back into `LiveTailSlot::FormattedParagraph`.
        next_pieces: Vec<String>,
    },
    /// Mutate the open streaming code card's text node and copy buffer in place.
    PatchOpenCodeFence {
        /// Target monospace text node.
        code_text_node: NodeId,
        /// Shared copy buffer updated alongside the text node.
        live_code_buf: Rc<RefCell<String>>,
        /// Complete updated code body.
        next_code: String,
    },
    /// Mutate the open `<think>` card's reasoning body text node in place.
    PatchOpenThinking {
        /// Target reasoning body text node.
        body_text_node: NodeId,
        /// Complete updated reasoning body.
        next_content: String,
    },
    /// Structural tail change requiring fresh tail node mounting.
    Remount {
        /// Healed tail blocks to mount (moved into `prev_tail_sig` after mount with zero extra clone).
        blocks: Vec<StreamingMdBlock>,
    },
}
