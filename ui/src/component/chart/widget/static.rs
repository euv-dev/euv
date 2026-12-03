use super::*;

thread_local! {
    /// Monotonic counter incremented each time `EuvEChart` evaluates its DataView subtree builder.
    pub(crate) static ECHART_DATA_VIEW_BUILD_COUNT: Cell<u64> = const { Cell::new(0) };
    /// Monotonic counter incremented each time a lazy `EuvEChart` materializes its deferred `option_loader`.
    pub(crate) static ECHART_LAZY_MATERIALIZE_COUNT: Cell<u64> = const { Cell::new(0) };
    /// Monotonic counter incremented each time `EuvEChart` tessellates a fresh base `ChartPaintCache`.
    pub(crate) static ECHART_PAINT_BUILD_COUNT: Cell<u64> = const { Cell::new(0) };
}
