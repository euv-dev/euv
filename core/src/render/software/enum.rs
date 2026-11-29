/// Execution kind dispatched to `BandWorkerPool` worker threads for the active epoch.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum BandJobKind {
    /// Standard horizontal pixel-band command rasterization.
    #[default]
    RasterBands,
    /// Pass 1 of separable sliding-window `BackdropBlur` (horizontal rows -> `blur_horiz_scratch`).
    BlurHoriz,
    /// Pass 2 of separable sliding-window `BackdropBlur` (vertical sliding sums -> `framebuffer`).
    BlurVert,
    /// Parallel dirty-tile FNV-1a framebuffer hashing across `BandWorkerPool`.
    HashTiles,
}
