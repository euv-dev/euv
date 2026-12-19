/// Maximum number of disjoint dirty rectangles tracked inline inside `DirtyRectSet`.
pub const DIRTY_RECT_SET_CAPACITY: usize = 16;

/// Default viewport coverage ratio above which `DirtyRectSet` promotes to `DirtyRectStrategy::FullFrame`.
pub const DIRTY_RECT_FULL_FRAME_THRESHOLD: f32 = 0.70;

/// Default union-area waste ratio below which multiple rects coalesce into `DirtyRectStrategy::MergedBbox`.
pub const DIRTY_RECT_MERGE_WASTE_RATIO: f32 = 0.35;

/// Default maximum pairwise waste factor allowed when compacting an overflowing `DirtyRectSet`.
pub const DIRTY_RECT_OVERLAP_PAD_PX: f32 = 1.0;

/// Multiplier applied to `blur_radius` when computing surgical backdrop/portal sampling halo (`ceil(2.0 * blur_radius)`).
pub const EFFECT_BLUR_HALO_MULTIPLIER: f32 = 2.0;

/// Maximum number of portal/backdrop regions tracked inline during effect-damage evaluation.
pub(crate) const EFFECT_DAMAGE_INLINE_REGION_CAPACITY: usize = 64;

/// Maximum child count where `replace_children` uses cache-local linear scans instead of generation-stamped keep lookups.
pub(crate) const REPLACE_CHILDREN_LINEAR_MAX: usize = 32;
