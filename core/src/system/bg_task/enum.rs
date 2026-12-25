/// Relative execution urgency of a scheduled cross-platform background task.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BackgroundTaskPriority {
    /// Deferrable maintenance work (cache cleanup, telemetry upload).
    Low = 0,
    /// Standard periodic synchronization or prefetching.
    #[default]
    Normal = 1,
    /// User-initiated export, backup, or media transcode.
    High = 2,
    /// Urgent foreground-adjacent persistence exempt from low-power deferral.
    Critical = 3,
}

/// Lifecycle state of a tracked `BackgroundTaskRecord`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BackgroundTaskState {
    /// Waiting for its `next_run_ms` deadline and constraints.
    #[default]
    Queued,
    /// Currently dispatched to an isolated worker.
    Running,
    /// Finished cleanly (for one-shot tasks).
    Completed,
    /// Explicitly cancelled before completion.
    Cancelled,
    /// Temporarily deferred due to low-power mode or unmet network/charging constraint.
    Paused,
    /// Exhausted configured retry attempts after failure.
    Failed,
}
