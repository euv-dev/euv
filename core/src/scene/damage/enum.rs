/// Adaptive dirty-region submission strategy selected from disjoint rect count, coverage, and merge waste ratio.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum DirtyRectStrategy {
    /// No damaged pixels exist in the viewport.
    #[default]
    Empty,
    /// Upload or rasterize each disjoint rectangle independently to avoid merging distant regions.
    MultiRect,
    /// Coalesce dirty rectangles into a single tight bounding box because union waste is low.
    MergedBbox,
    /// Redraw or upload the full viewport because coverage exceeded the threshold or full damage was requested.
    FullFrame,
}
