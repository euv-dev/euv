use super::*;

/// Truthful observability wrapper separating directly measured samples, proxy estimates, and explicitly unobservable metrics (never faking zero).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ObservableMetric<ValueType> {
    /// Directly measured from real hardware, compositor, or instrumented runtime counters.
    Measured(ValueType),
    /// Proxy estimate (such as callback or submission timing) rather than compositor proof.
    Proxy(ValueType),
    /// Metric is unavailable on this host/backend and MUST serialize as `null` with an explicit reason.
    Unobservable(&'static str),
}

/// Truthful classification of how frame presentation intervals were observed.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PresentTimingSource {
    /// Hardware compositor confirmed display scanout/presentation timestamps.
    CompositorMeasured,
    /// Framework frame-callback or submission timestamps used as a proxy only.
    SubmissionProxy,
    /// Neither compositor nor submission timing could be observed.
    #[default]
    Unobservable,
}

/// Truthful classification of how pixel/command data reached the presentation surface.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum UploadStrategy {
    /// Direct GPU primitive rendering with zero CPU framebuffer upload.
    DirectGpu,
    /// Tight multi-rectangle dirty-tile texture uploads.
    MultiRect,
    /// Multiple dirty rectangles merged into one bounding-box upload.
    MergedBbox,
    /// Full-frame CPU framebuffer upload or blit.
    FullFrame,
    /// No upload performed (unchanged/skipped frame or terminal output).
    #[default]
    None,
}

/// Truthful per-frame surface presentation outcome separating successful submissions, unchanged skips, and hard failures.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SurfacePresentOutcome {
    /// New frame was successfully submitted to the active surface/swapchain.
    Submitted,
    /// Frame was losslessly skipped because no visible scene or surface state changed.
    #[default]
    SkippedUnchanged,
    /// Submission or presentation failed (must be counted and never silently treated as success).
    Failed,
}
