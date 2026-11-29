use super::*;

/// Shared string callback type used for Markdown, Mermaid, and documentation navigation actions.
pub type MarkdownStrCallback = Rc<dyn Fn(&str)>;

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
