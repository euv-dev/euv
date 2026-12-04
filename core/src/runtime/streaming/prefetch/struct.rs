use super::*;

/// Velocity-predicted spherical lookahead volume queried by the spatial asset prefetcher.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct SpatialPrefetchVolume {
    /// Current camera world position `[x, y, z]`.
    #[get(type(copy))]
    pub(crate) center: [f32; 3],
    /// Current camera world velocity `[vx, vy, vz]` in meters per second.
    #[get(type(copy))]
    pub(crate) velocity: [f32; 3],
    /// Lookahead horizon in seconds (typically `1.2`).
    #[get(type(copy))]
    pub(crate) lookahead_secs: f32,
    /// Spherical prefetch radius around the predicted camera focus point in meters.
    #[get(type(copy))]
    pub(crate) radius: f32,
}
