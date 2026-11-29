use super::*;

/// Cached scaled fullscreen display-list entry keyed by `(bounds, tokens, zoom_bits)`.
pub(crate) type MermaidModalPaintCache =
    RefCell<Option<(Rect, ThemeTokens, u32, Vec<DrawCommand>)>>;
