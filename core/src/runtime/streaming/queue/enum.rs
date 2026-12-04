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

/// Semantic asset job category dispatched through the 4-lane priority streaming queue.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum StreamJobKind {
    /// Generic raw binary payload.
    #[default]
    RawBytes = 0,
    /// Baked `.euv3d` 3D mesh/scene package.
    MeshEuv3d = 1,
    /// High-resolution or intermediate texture mip payload.
    TextureMip = 2,
    /// Instant low-resolution `16x16`/`32x32` texture mip-tail payload.
    TextureMipTail = 3,
    /// Audio bank or compressed sound asset.
    Audio = 4,
    /// Font binary asset.
    Font = 5,
    /// Precompiled shader binary or PSO cache blob.
    ShaderCache = 6,
}
