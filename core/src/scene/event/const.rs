/// Required vertical clearance in logical pixels between a focused text input's bottom edge and the soft keyboard top edge (`16dp` 4px-grid `SPACE_LG`).
pub const KEYBOARD_INPUT_BOTTOM_CLEARANCE_DP: f32 = 16.0;

/// Minimum vertical clearance in logical pixels between a focused text input's top edge and the top safe-area or scroll viewport edge (`12dp` 4px-grid `SPACE_MD`).
pub const KEYBOARD_INPUT_TOP_CLEARANCE_DP: f32 = 12.0;

/// Minimum non-zero logical scroll delta magnitude processed during scroll chaining.
pub(crate) const SCROLL_DELTA_EPS: f32 = 0.01;

/// Minimum scrollable overflow in logical pixels required for a container to accept scroll along an axis.
pub(crate) const SCROLL_OVERFLOW_EPS: f32 = 0.5;

/// Boundary tolerance in logical pixels for determining whether a scroll container is already at an edge.
pub(crate) const SCROLL_BOUNDARY_EPS: f32 = 0.5;

/// Minimum existing scroll offset in logical pixels required before layout scroll anchoring activates.
pub(crate) const SCROLL_ANCHOR_MIN_OFFSET_DP: f32 = 0.5;

/// Minimum vertical anchor shift or content-height change in logical pixels required to compensate scroll offset.
pub(crate) const SCROLL_ANCHOR_DELTA_EPS: f32 = 0.5;

/// Maximum single-child column wrapper depth traversed when locating a scroll container's visual anchor item.
pub(crate) const SCROLL_ANCHOR_MAX_WRAPPER_DEPTH: usize = 3;
