use super::*;

/// Per-frame scheduling directive emitted by `AdaptiveRefreshController::evaluate`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct AdaptiveRefreshDecision {
    /// Selected refresh-rate tier for the upcoming present cycle.
    #[get(type(copy))]
    pub(crate) target_tier: RefreshRateTier,
    /// Monotonic delay in milliseconds until next timer wakeup (`None` when settled at `Idle0Hz`).
    #[get(skip)]
    pub(crate) next_wakeup_ms: Option<u64>,
    /// Whether the runtime should render and present a frame on this tick.
    #[get(type(copy))]
    pub(crate) should_render: bool,
    /// Target frame budget in microseconds corresponding to `target_tier`.
    #[get(type(copy))]
    pub(crate) frame_budget_us: u32,
}

/// Adaptive 60–240Hz frame pacing and idle-to-0Hz backoff controller minimizing jitter and battery wakeups.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct AdaptiveRefreshController {
    /// Display hardware peak refresh-rate tier (`60..=240 Hz`).
    #[get(type(copy))]
    pub(crate) hardware_max_tier: RefreshRateTier,
    /// Currently active cadence tier (`Idle0Hz`..=`hardware_max_tier`).
    #[get(type(copy))]
    pub(crate) current_tier: RefreshRateTier,
    /// Whether OS low-power mode caps cadence at `Standard60Hz`.
    #[get(type(copy))]
    pub(crate) low_power_mode: bool,
    /// Number of consecutive clean static frames observed since last activity.
    #[get(type(copy))]
    pub(crate) static_idle_frames: u32,
    /// Consecutive static frames required to transition cleanly to `Idle0Hz`.
    #[get(type(copy))]
    pub(crate) idle_threshold_frames: u32,
    /// Monotonic timestamp (ms) until which peak interactive cadence remains boosted.
    #[get(type(copy))]
    pub(crate) boost_until_ms: u64,
    /// Boost window duration in milliseconds applied by `notify_activity`.
    #[get(type(copy))]
    pub(crate) boost_window_ms: u64,
    /// Exponential moving average of recent frame render times in microseconds.
    #[get(type(copy))]
    pub(crate) ewma_frame_us: u32,
    /// Consecutive frames exceeding the current tier budget.
    #[get(type(copy))]
    pub(crate) consecutive_overruns: u32,
    /// Consecutive frames comfortably below the next higher tier budget.
    #[get(type(copy))]
    pub(crate) consecutive_headroom: u32,
}

/// Structured telemetry returned by `App::trim_memory` after responding to OS memory pressure.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct MemoryTrimReport {
    /// Memory pressure severity processed.
    #[get(type(copy))]
    pub(crate) pressure: MemoryPressure,
    /// Number of queued route pre-warm tasks cancelled.
    #[get(type(copy))]
    pub(crate) prewarm_cancelled: usize,
    /// Number of frozen background pages evicted to meet memory limits.
    #[get(type(copy))]
    pub(crate) pages_evicted: usize,
    /// Reconstructible page cache bytes freed.
    #[get(type(copy))]
    pub(crate) page_bytes_freed: usize,
    /// Number of glyph atlas entries evicted or cleared.
    #[get(type(copy))]
    pub(crate) glyph_evictions: u64,
    /// Number of text shaping cache entries evicted or invalidated.
    #[get(type(copy))]
    pub(crate) shaping_entries_cleared: usize,
    /// Whether the retained paint fragment cache was flushed.
    #[get(type(copy))]
    pub(crate) fragment_cache_cleared: bool,
}
