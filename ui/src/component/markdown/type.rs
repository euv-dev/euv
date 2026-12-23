use super::*;

/// Shared string callback type used for Markdown, Mermaid, and documentation navigation actions.
pub type MarkdownStrCallback = Rc<dyn Fn(&str)>;

/// Click callback type invoked by custom header action buttons in `EuvCodeBlock`.
pub type CodeBlockActionCallback = Rc<dyn Fn(&Event)>;

/// Shared task-checkbox toggle callback `(item_index, checked)` for GFM checklists.
pub(crate) type MarkdownTaskCallback = Rc<dyn Fn(usize, bool)>;

/// Lazily initialized reactive signal tuple `(open, zoom, pan)` stored per image lightbox trigger.
pub(crate) type LightboxSignalSlot = Rc<Cell<Option<(Signal<bool>, Signal<f32>, Signal<Point>)>>>;

/// Borrowed `(on_link, on_copy, on_toggle_task)` callback bundle forwarded across nested Markdown block containers.
pub(crate) type MarkdownBlockCallbacks<'a> = (
    Option<&'a MarkdownStrCallback>,
    Option<&'a MarkdownStrCallback>,
    Option<&'a MarkdownTaskCallback>,
);

/// Shared block-list rendering options `(text_select, code_text_select, code_block_size_mode, code_blocks_collapsed_by_default, allow_code_preview, asset_base)` forwarded across nested Markdown containers.
pub(crate) type MarkdownBlockOptions<'a> = (
    Option<TextSelectMode>,
    Option<TextSelectMode>,
    EuvCodeBlockSizeMode,
    bool,
    bool,
    &'a str,
);

/// Metadata tuple `(code_lang, show_nums, fs_open, (inline_copy_btn, inline_copy_icon), select_mode)` for `EuvCodeBlock` fullscreen modal cards.
pub(crate) type CodeBlockFullscreenMeta = (
    CodeLang,
    bool,
    Signal<bool>,
    (NodeId, NodeId),
    TextSelectMode,
);

/// Borrowed extra state `(highlight_lines, copied_cell, copy_timer_slot, modal_copy_slot, on_copy, virtual_index)` for `EuvCodeBlock` fullscreen modal cards.
pub(crate) type CodeBlockFullscreenExtra<'a> = (
    &'a [usize],
    &'a Rc<Cell<bool>>,
    &'a Rc<Cell<u64>>,
    &'a Rc<Cell<(NodeId, NodeId)>>,
    Option<&'a MarkdownStrCallback>,
    Option<&'a Rc<CodeBlockVirtualIndex>>,
);
