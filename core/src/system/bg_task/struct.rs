use super::*;

/// Execution constraints and retry policy governing a background task.
#[derive(Clone, Copy, Data, Debug, Eq, New, PartialEq)]
pub struct BackgroundTaskPolicy {
    /// Priority tier controlling dispatch ordering and low-power exemption.
    #[get(type(copy))]
    pub(crate) priority: BackgroundTaskPriority,
    /// Optional repeat interval in milliseconds (`0` = one-shot task).
    #[get(type(copy))]
    pub(crate) interval_ms: u64,
    /// Whether the task requires active network connectivity.
    #[get(type(copy))]
    pub(crate) requires_network: bool,
    /// Whether the task should wait for external power / charging.
    #[get(type(copy))]
    pub(crate) requires_charging: bool,
    /// Whether the task automatically pauses while OS low-power mode is active.
    #[get(type(copy))]
    pub(crate) pause_on_low_power: bool,
    /// Maximum automatic retry count on failure before entering `BackgroundTaskState::Failed`.
    #[get(type(copy))]
    pub(crate) max_retries: u32,
}

/// Tracked metadata and execution status for one scheduled background task.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct BackgroundTaskRecord {
    /// Unique monotonic task identifier.
    #[get(type(copy))]
    pub(crate) task_id: u64,
    /// Logical task name forwarded to OS `BGTaskScheduler` / `WorkManager` / `BackgroundSync`.
    pub(crate) name: String,
    /// Scheduling constraints and retry policy.
    #[get(type(copy))]
    pub(crate) policy: BackgroundTaskPolicy,
    /// Current lifecycle state.
    #[get(type(copy))]
    pub(crate) state: BackgroundTaskState,
    /// Earliest logical timestamp in milliseconds when this task is eligible to run.
    #[get(type(copy))]
    pub(crate) next_run_ms: u64,
    /// Total completed runs.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) run_count: u64,
    /// Consecutive failure count since the last success.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) failure_count: u32,
    /// Most recent error message, if any.
    #[new(skip)]
    #[get(skip)]
    pub(crate) last_error: Option<String>,
}

/// Cross-platform priority-ordered background task scheduler honoring power, network, and frame-budget bounds.
#[derive(Clone, Data, Debug)]
pub struct BackgroundTaskScheduler {
    /// Next monotonic task identifier to allocate.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) next_id: u64,
    /// Whether the host device is currently in OS low-power / battery-saver mode.
    #[get(type(copy))]
    pub(crate) low_power_mode: bool,
    /// Whether network connectivity is currently available.
    #[get(type(copy))]
    pub(crate) network_available: bool,
    /// Whether the device is currently connected to external power.
    #[get(type(copy))]
    pub(crate) charging: bool,
    /// Ordered task records keyed by `task_id`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tasks: BTreeMap<u64, BackgroundTaskRecord>,
    /// Whether the most recent OS background scheduler dispatch was accepted by an active native OS bridge.
    #[get(type(copy))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) os_backed: bool,
}
