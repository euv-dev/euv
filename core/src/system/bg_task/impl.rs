use super::*;

/// Default one-shot normal-priority policy (`pause_on_low_power = true`, `max_retries = 2`).
impl Default for BackgroundTaskPolicy {
    /// Creates a standard one-shot background task policy.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `BackgroundTaskPolicy`.
    fn default() -> Self {
        Self::new(BackgroundTaskPriority::Normal, 0, false, false, true, 2)
    }
}

/// Safe optional accessor for `BackgroundTaskRecord`.
impl BackgroundTaskRecord {
    /// Returns the most recent error message, if the task encountered a failure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Task record reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Latest error string slice.
    #[must_use]
    pub fn last_error_message(&self) -> Option<&str> {
        let Self { last_error, .. } = self;
        last_error.as_deref()
    }
}

/// Default online, non-low-power `BackgroundTaskScheduler`.
impl Default for BackgroundTaskScheduler {
    /// Creates an empty `BackgroundTaskScheduler` with `network_available = true`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready scheduler.
    fn default() -> Self {
        Self {
            next_id: 1,
            low_power_mode: false,
            network_available: true,
            charging: false,
            tasks: BTreeMap::new(),
            os_backed: false,
        }
    }
}

/// Priority-ordered, constraint-aware background task scheduling for `BackgroundTaskScheduler`.
impl BackgroundTaskScheduler {
    /// Returns `true` when the most recent task schedule/cancel call was accepted by an active native OS scheduler bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scheduler reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when OS scheduler dispatch succeeded; `false` when running strictly in-process.
    #[must_use]
    pub fn is_os_backed(&self) -> bool {
        self.get_os_backed()
    }
    /// Schedules a one-shot background task eligible at `run_at_ms`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `String` - Logical task identifier name.
    /// - `BackgroundTaskPolicy` - Execution constraints and priority.
    /// - `u64` - Earliest execution timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Assigned task ID, or `None` when queue capacity `BG_TASK_MAX_QUEUE` is full.
    pub fn schedule_once(
        &mut self,
        name: String,
        mut policy: BackgroundTaskPolicy,
        run_at_ms: u64,
    ) -> Option<u64> {
        let _: &mut BackgroundTaskPolicy = policy.set_interval_ms(0);
        self.schedule_internal(name, policy, run_at_ms)
    }

    /// Schedules a repeating periodic background task running every `interval_ms`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `String` - Logical task identifier name.
    /// - `BackgroundTaskPolicy` - Execution constraints and priority.
    /// - `u64` - Initial execution timestamp in milliseconds.
    /// - `u64` - Repeat interval in milliseconds (clamped to `>= 100`).
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Assigned task ID, or `None` when queue capacity is full.
    pub fn schedule_periodic(
        &mut self,
        name: String,
        mut policy: BackgroundTaskPolicy,
        first_run_ms: u64,
        interval_ms: u64,
    ) -> Option<u64> {
        let _: &mut BackgroundTaskPolicy = policy.set_interval_ms(interval_ms.max(100));
        self.schedule_internal(name, policy, first_run_ms)
    }

    /// Inserts a validated background task record and notifies the OS host bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `String` - Task name.
    /// - `BackgroundTaskPolicy` - Policy specification.
    /// - `u64` - Earliest run timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Allocated task identifier.
    fn schedule_internal(
        &mut self,
        name: String,
        policy: BackgroundTaskPolicy,
        run_at_ms: u64,
    ) -> Option<u64> {
        let Self {
            next_id,
            low_power_mode,
            network_available,
            charging,
            tasks,
            os_backed,
        } = self;
        if tasks.len() >= BG_TASK_MAX_QUEUE {
            return None;
        }
        let task_id: u64 = *next_id;
        *next_id = next_id.saturating_add(1);
        let constrained: bool = (*low_power_mode
            && policy.get_pause_on_low_power()
            && policy.get_priority() != BackgroundTaskPriority::Critical)
            || (policy.get_requires_network() && !*network_available)
            || (policy.get_requires_charging() && !*charging);
        let initial_state: BackgroundTaskState = if constrained {
            BackgroundTaskState::Paused
        } else {
            BackgroundTaskState::Queued
        };
        let record: BackgroundTaskRecord =
            BackgroundTaskRecord::new(task_id, name.clone(), policy, initial_state, run_at_ms);
        let _: Option<BackgroundTaskRecord> = tasks.insert(task_id, record);
        *os_backed = dispatch_native_action(NATIVE_ACTION_BG_TASK, BG_TASK_ACTION_SCHEDULE, &name);
        Some(task_id)
    }

    /// Cancels `task_id` and forwards cancellation to the active OS host bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `u64` - Target task identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the task existed and transitioned to `Cancelled`.
    pub fn cancel(&mut self, task_id: u64) -> bool {
        let Self {
            tasks, os_backed, ..
        } = self;
        let Some(rec) = tasks.get_mut(&task_id) else {
            return false;
        };
        if matches!(
            rec.get_state(),
            BackgroundTaskState::Completed | BackgroundTaskState::Cancelled
        ) {
            return false;
        }
        let name: String = rec.get_name().clone();
        let _: &mut BackgroundTaskRecord = rec.set_state(BackgroundTaskState::Cancelled);
        *os_backed = dispatch_native_action(NATIVE_ACTION_BG_TASK, BG_TASK_ACTION_CANCEL, &name);
        true
    }

    /// Re-evaluates `Paused` vs `Queued` transitions after environmental state (`low_power_mode`, `network_available`, `charging`) changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    pub fn sync_environment_constraints(&mut self) {
        let Self {
            low_power_mode,
            network_available,
            charging,
            tasks,
            ..
        } = self;
        let lp: bool = *low_power_mode;
        let net: bool = *network_available;
        let chg: bool = *charging;
        for rec in tasks.values_mut() {
            let st: BackgroundTaskState = rec.get_state();
            if st != BackgroundTaskState::Queued && st != BackgroundTaskState::Paused {
                continue;
            }
            let pol: BackgroundTaskPolicy = rec.get_policy();
            let blocked: bool = (lp
                && pol.get_pause_on_low_power()
                && pol.get_priority() != BackgroundTaskPriority::Critical)
                || (pol.get_requires_network() && !net)
                || (pol.get_requires_charging() && !chg);
            let next: BackgroundTaskState = if blocked {
                BackgroundTaskState::Paused
            } else {
                BackgroundTaskState::Queued
            };
            let _: &mut BackgroundTaskRecord = rec.set_state(next);
        }
    }

    /// Advances the scheduler at `now_ms`, selecting up to `budget_tasks` due tasks ordered by `(priority DESC, next_run_ms ASC)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `u64` - Current logical timestamp in milliseconds.
    /// - `usize` - Maximum number of tasks to transition to `Running` during this tick.
    ///
    /// # Returns
    ///
    /// - `Vec<u64>` - Ordered task IDs transitioned to `Running` for off-main-thread execution.
    pub fn tick(&mut self, now_ms: u64, budget_tasks: usize) -> Vec<u64> {
        self.sync_environment_constraints();
        let limit: usize = budget_tasks.max(1);
        let Self { tasks, .. } = self;
        let mut due: Vec<(BackgroundTaskPriority, u64, u64)> = Vec::new();
        for rec in tasks.values() {
            if rec.get_state() == BackgroundTaskState::Queued && rec.get_next_run_ms() <= now_ms {
                due.push((
                    rec.get_policy().get_priority(),
                    rec.get_next_run_ms(),
                    rec.get_task_id(),
                ));
            }
        }
        due.sort_by(
            |a: &(BackgroundTaskPriority, u64, u64), b: &(BackgroundTaskPriority, u64, u64)| {
                b.0.cmp(&a.0)
                    .then_with(|| a.1.cmp(&b.1))
                    .then_with(|| a.2.cmp(&b.2))
            },
        );
        let mut dispatched: Vec<u64> = Vec::with_capacity(due.len().min(limit));
        for (_, _, id) in due.into_iter().take(limit) {
            if let Some(rec) = tasks.get_mut(&id) {
                let _: &mut BackgroundTaskRecord = rec.set_state(BackgroundTaskState::Running);
                dispatched.push(id);
            }
        }
        dispatched
    }

    /// Records the completion or failure of a `Running` task, rescheduling periodic or retriable tasks with exponential backoff.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scheduler.
    /// - `u64` - Completed task identifier.
    /// - `u64` - Completion timestamp in milliseconds.
    /// - `Option<String>` - `None` for success, or `Some(error_message)` on failure.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `task_id` existed and its state was updated.
    pub fn record_outcome(&mut self, task_id: u64, now_ms: u64, error: Option<String>) -> bool {
        let Self { tasks, .. } = self;
        let Some(rec) = tasks.get_mut(&task_id) else {
            return false;
        };
        if rec.get_state() != BackgroundTaskState::Running {
            return false;
        }
        let pol: BackgroundTaskPolicy = rec.get_policy();
        match error {
            None => {
                let next_runs: u64 = rec.get_run_count().saturating_add(1);
                let _: &mut BackgroundTaskRecord = rec
                    .set_run_count(next_runs)
                    .set_failure_count(0)
                    .set_last_error(None);
                if pol.get_interval_ms() > 0 {
                    let _: &mut BackgroundTaskRecord = rec
                        .set_next_run_ms(now_ms.saturating_add(pol.get_interval_ms()))
                        .set_state(BackgroundTaskState::Queued);
                } else {
                    let _: &mut BackgroundTaskRecord =
                        rec.set_state(BackgroundTaskState::Completed);
                }
            }
            Some(err_msg) => {
                let fails: u32 = rec.get_failure_count().saturating_add(1);
                let _: &mut BackgroundTaskRecord =
                    rec.set_failure_count(fails).set_last_error(Some(err_msg));
                if fails <= pol.get_max_retries() {
                    let backoff_ms: u64 = 1_000u64.saturating_mul(1u64 << fails.min(6));
                    let _: &mut BackgroundTaskRecord = rec
                        .set_next_run_ms(now_ms.saturating_add(backoff_ms))
                        .set_state(BackgroundTaskState::Queued);
                } else {
                    let _: &mut BackgroundTaskRecord = rec.set_state(BackgroundTaskState::Failed);
                }
            }
        }
        true
    }

    /// Returns a reference to the tracked `BackgroundTaskRecord` for `task_id`, if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scheduler reference.
    /// - `u64` - Target task identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&BackgroundTaskRecord>` - Matching task record.
    #[must_use]
    pub fn task(&self, task_id: u64) -> Option<&BackgroundTaskRecord> {
        let Self { tasks, .. } = self;
        tasks.get(&task_id)
    }

    /// Returns the number of currently `Queued`, `Running`, or `Paused` background tasks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scheduler reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of live non-terminal tasks.
    #[must_use]
    pub fn active_count(&self) -> usize {
        let Self { tasks, .. } = self;
        tasks
            .values()
            .filter(|rec: &&BackgroundTaskRecord| {
                matches!(
                    rec.get_state(),
                    BackgroundTaskState::Queued
                        | BackgroundTaskState::Running
                        | BackgroundTaskState::Paused
                )
            })
            .count()
    }
}
