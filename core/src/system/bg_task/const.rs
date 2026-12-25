/// Default maximum number of background tasks dispatched per scheduler tick.
pub const BG_TASK_DEFAULT_TICK_BUDGET: usize = 8;

/// Hard upper bound on queued/tracked tasks inside a single `BackgroundTaskScheduler`.
pub const BG_TASK_MAX_QUEUE: usize = 256;

/// Native host action verb for scheduling a background task (`BGTaskScheduler` / `WorkManager` / `BackgroundSync`).
pub(crate) const BG_TASK_ACTION_SCHEDULE: &str = "schedule";

/// Native host action verb for cancelling a scheduled background task.
pub(crate) const BG_TASK_ACTION_CANCEL: &str = "cancel";
