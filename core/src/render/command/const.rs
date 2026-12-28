/// Logical pixel leading clearance reserving the left caret slot inside `NodeKind::Input` content bounds so placeholder and typed text stay stationary across focus changes without overlapping the start-of-input caret.
pub const INPUT_LEADING_CARET_CLEARANCE_PX: f32 = 3.5;

/// Power-of-two direct-mapped slot count for cross-frame retained `DrawCommand` subtree fragments.
pub(crate) const PAINT_FRAGMENT_CACHE_SLOTS: usize = 512;

/// Fixed flat command slab capacity retained by `PaintFragmentCache` for zero-allocation steady-state captures.
pub(crate) const PAINT_FRAGMENT_CMD_SLAB_CAP: usize = 4_096;

/// Fixed flat UTF-8 text byte slab capacity retained by `PaintFragmentCache` for zero-allocation text caching.
pub(crate) const PAINT_FRAGMENT_TEXT_SLAB_CAP: usize = 65_536;

/// Maximum direct child count eligible for O(k) subtree fragment caching in `PaintPass`.
pub(crate) const PAINT_FRAGMENT_MAX_CHILDREN: usize = 192;

/// Maximum recursive subtree depth eligible for retained fragment caching in `PaintPass`.
pub(crate) const PAINT_FRAGMENT_MAX_DEPTH: usize = 4;

/// Maximum total descendant node count eligible for one retained subtree fragment in `PaintPass`.
pub(crate) const PAINT_FRAGMENT_MAX_NODES: usize = 256;

/// Maximum pooled `String` buffers retained inside `DisplayListFrameArena` for zero-alloc text emission.
pub(crate) const DISPLAY_LIST_STRING_POOL_CAP: usize = 512;

/// Power-of-two direct-mapped slot count tracking static vs dynamic `NodeKind::Canvas` output stability.
pub(crate) const CANVAS_STABILITY_SLOTS: usize = 256;

/// 64-bit FxHash mixing multiplier for fast deterministic subtree fragment fingerprinting.
pub(crate) const PAINT_FRAGMENT_FX_MULT: u64 = 0x517C_C1B7_2722_0A95;

/// Minimum logical viewport width required to paint or hit-test desktop overlay scrollbars (matches `DESKTOP_LAYOUT_BREAKPOINT`).
pub(crate) const DESKTOP_SCROLLBAR_MIN_WIDTH_DP: f32 = 900.0;

/// Minimum logical viewport height required to paint or hit-test desktop overlay scrollbars (excludes landscape phones).
pub(crate) const DESKTOP_SCROLLBAR_MIN_HEIGHT_DP: f32 = 540.0;

/// Minimum direct child count before `PaintFragmentCache` builds an O(log N) monotonic scroll-child range index.
pub(crate) const PAINT_SCROLL_INDEX_MIN_CHILDREN: usize = 32;

/// Power-of-two direct-mapped slot count retaining per-container monotonic scroll-child indices across frames.
pub(crate) const PAINT_SCROLL_INDEX_SLOTS: usize = 16;
