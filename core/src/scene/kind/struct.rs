use super::*;

/// Decoded RGBA8 image buffer rendered uniformly by software and hardware backends.
#[derive(Clone, Debug, Default, Getter)]
pub struct ImageBuffer {
    /// Monotonic unique identifier assigned on construction for O(1) texture caching.
    #[get(type(copy))]
    pub(crate) id: u64,
    /// Image width in pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Image height in pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Shared zero-copy packed RGBA8 pixel bytes (`width * height * 4`).
    #[get(skip)]
    pub(crate) pixels: Arc<[u8]>,
}

/// Interactive text input state stored on `NodeKind::Input`.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct InputNodeState {
    /// Current UTF-8 value entered by the user.
    #[set(skip)]
    pub(crate) value: String,
    /// Placeholder text displayed when `value` is empty.
    pub(crate) placeholder: String,
    /// Byte offset of the caret inside `value`.
    #[get(type(copy))]
    pub(crate) caret: usize,
    /// Optional byte offset of the selection anchor inside `value` (`None` when collapsed).
    #[get(type(copy))]
    pub(crate) selection_anchor: Option<usize>,
    /// Active IME pre-edit (composition) UTF-8 text displayed inline at the caret before commit.
    pub(crate) preedit: String,
    /// Optional UTF-8 byte selection range `(start, end)` inside `preedit` (`None` places the caret at the end).
    #[get(type(copy))]
    pub(crate) preedit_cursor: Option<(usize, usize)>,
    /// Bounded undo history snapshots storing `(value, caret)` prior to user edits.
    #[get(skip)]
    #[set(skip)]
    pub(crate) undo_stack: Vec<(String, usize)>,
    /// Bounded redo history snapshots populated when undoing user edits.
    #[get(skip)]
    #[set(skip)]
    pub(crate) redo_stack: Vec<(String, usize)>,
    /// Whether characters should be masked as a password field.
    #[get(type(copy))]
    pub(crate) password: bool,
    /// Whether multi-line input is enabled.
    #[get(type(copy))]
    pub(crate) multiline: bool,
    /// Whether input is disabled.
    #[get(type(copy))]
    pub(crate) disabled: bool,
}
