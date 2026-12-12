use super::*;

/// Cached software water paint replayed only while route resume defers simulation.
#[derive(Clone, Data, Debug)]
pub(crate) struct WaterResumePaintCache {
    /// Logical viewport bounds associated with the cached paint.
    #[get(type(copy))]
    pub(crate) bounds: Rect,
    /// Display-list scale factor associated with the cached paint.
    #[get(type(copy))]
    pub(crate) render_scale: f32,
    /// Stabilized offscreen workload scale associated with the cached paint.
    #[get(type(copy))]
    pub(crate) workload_scale: f32,
    /// Explicit optical resolution scale associated with the cached paint.
    #[get(type(copy))]
    pub(crate) resolution_scale: f32,
    /// Liquid telemetry snapshot associated with the cached paint.
    #[get(type(copy))]
    pub(crate) stats: GyroLiquidStats,
    /// Shared-image commands replayed without copying their pixel buffers.
    pub(crate) commands: Vec<DrawCommand>,
}
