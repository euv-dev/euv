/// Maximum number of retained page/scroll layer entries tracked concurrently by `RetainedLayerRegistry`.
pub const RETAINED_LAYER_MAX_ENTRIES: usize = 32;

/// Maximum number of nested scroll containers captured per retained page.
pub const RETAINED_NESTED_SCROLL_CAP: usize = 16;

/// Maximum number of active descendant `NodeTransition` timelines preserved per frozen page.
pub const RETAINED_TRANSITION_CAP: usize = 32;

/// Default estimated pre-warm byte cost for a target page layout/glyph warmup task.
pub const PREWARM_PAGE_ESTIMATED_BYTES: usize = 16 * 1024;

/// Default estimated pre-warm execution duration in microseconds for a target page warmup task.
pub const PREWARM_PAGE_ESTIMATED_US: u64 = 180;
