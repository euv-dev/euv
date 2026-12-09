/// Surgical layout damage succeeded without full-viewport fallback.
pub(crate) const LAYOUT_FALLBACK_NONE: u8 = 0;

/// Layout pass fell back to full redraw due to non-axis-aligned transforms or unsafe geometry.
pub(crate) const LAYOUT_FALLBACK_UNSAFE: u8 = 1;

/// Layout pass fell back to full redraw because a top-layer portal or fixed node moved or resized.
pub(crate) const LAYOUT_FALLBACK_PORTAL: u8 = 2;

/// Layout pass fell back to full redraw because touched nodes exceeded `DIRTY_PAINT_FULL_THRESHOLD`.
pub(crate) const LAYOUT_FALLBACK_OVERFLOW: u8 = 3;

/// Stack capacity for zero-allocation z-index child sorting in `hit_test`.
pub(crate) const HIT_TEST_STACK_Z_CAP: usize = 32;

/// Stack capacity for zero-allocation top-layer portal sorting in `hit_test`.
pub(crate) const HIT_TEST_STACK_PORTAL_CAP: usize = 32;

/// Stack depth capacity for zero-allocation ancestor path comparison in `tree_order_pair`.
pub(crate) const HIT_TEST_STACK_PATH_CAP: usize = 64;

/// Maximum finite logical layout dimension accepted at the `LayoutEngine` boundary to prevent infinity/overflow propagation.
pub(crate) const LAYOUT_MAX_DIMENSION: f32 = 1.0e7;

/// Minimum display scale factor accepted at the `LayoutEngine` damage scaling boundary.
pub(crate) const LAYOUT_MIN_SCALE: f32 = 0.25;

/// Maximum display scale factor accepted at the `LayoutEngine` damage scaling boundary.
pub(crate) const LAYOUT_MAX_SCALE: f32 = 16.0;
