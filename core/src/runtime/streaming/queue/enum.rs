/// Four-lane priority tier scheduling asynchronous asset I/O, decode, and GPU upload work.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StreamPriority {
    /// Frame-critical visible geometry, mip-tails, and active camera assets.
    Critical = 0,
    /// Visible in-frustum high-resolution textures and hero meshes.
    #[default]
    VisibleHigh = 1,
    /// Velocity-predicted lookahead prefetch assets.
    PrefetchMedium = 2,
    /// Low-priority background warmup and speculative preload assets.
    BackgroundLow = 3,
}
