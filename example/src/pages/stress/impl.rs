use super::*;

/// Releases the active stress runner counter when the guarded isolated benchmark exits.
impl Drop for StressRunnerGuard {
    /// Decrements `STRESS_ACTIVE_RUNNERS` when the isolated benchmark execution finishes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active runner drop guard.
    fn drop(&mut self) {
        let _: usize = STRESS_ACTIVE_RUNNERS.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Accessor helpers for [`StressQueueSnapshot`].
impl StressQueueSnapshot {
    /// Returns the currently executing scenario identifier, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Queue snapshot reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active scenario identifier when running; `None` when idle.
    #[must_use]
    pub fn active_id(&self) -> Option<&str> {
        let Self { active_id, .. } = self;
        active_id.as_deref()
    }
}

/// Queue state helpers for [`StressSerialQueueState`].
impl StressSerialQueueState {
    /// Returns the currently executing scenario identifier without panicking when idle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Serial queue state reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active scenario identifier when executing; `None` when idle.
    #[must_use]
    pub(crate) fn active_id_ref(&self) -> Option<&str> {
        let Self { active_id, .. } = self;
        active_id.as_deref()
    }

    /// Returns a reference to the active background worker task without panicking when idle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Serial queue state reference.
    ///
    /// # Returns
    ///
    /// - `Option<&BackgroundTask<StressWorkerOutput>>` - Active background task handle, if any.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub(crate) fn active_worker_ref(&self) -> Option<&BackgroundTask<StressWorkerOutput>> {
        let Self { active_worker, .. } = self;
        active_worker.as_ref()
    }

    /// Returns `true` when either a benchmark is actively executing or additional scenarios are queued.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Serial queue state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when serial benchmark work is active or pending.
    #[must_use]
    pub(crate) fn is_busy(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        let has_worker: bool = self.active_worker_ref().is_some();
        #[cfg(target_arch = "wasm32")]
        let has_worker: bool = false;
        self.active_id_ref().is_some() || !self.get_pending().is_empty() || has_worker
    }

    /// Captures a cloneable [`StressQueueSnapshot`] for UI diagnostics and unit tests.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Serial queue state reference.
    ///
    /// # Returns
    ///
    /// - `StressQueueSnapshot` - Immutable snapshot of active, pending, and peak concurrency state.
    #[must_use]
    pub(crate) fn snapshot(&self) -> StressQueueSnapshot {
        StressQueueSnapshot {
            active_id: self.active_id_ref().map(str::to_string),
            pending_len: self.get_pending().len(),
            current_running: self.get_current_running(),
            max_concurrent_running: self.get_max_concurrent_running(),
            execution_order: self.get_execution_order().clone(),
        }
    }

    /// Appends `scenario_id` to the FIFO queue unless it is already active or queued.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable serial queue state.
    /// - `&str` - Stable scenario identifier (`STRESS_ID_*`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the scenario was newly enqueued; `false` when deduplicated.
    pub(crate) fn enqueue_unique(&mut self, scenario_id: &str) -> bool {
        let already_active: bool = self
            .active_id_ref()
            .is_some_and(|active: &str| active == scenario_id);
        if already_active {
            return false;
        }
        let already_queued: bool = self
            .get_pending()
            .iter()
            .any(|queued: &String| queued.as_str() == scenario_id);
        if already_queued {
            return false;
        }
        let was_idle: bool = !self.is_busy();
        if was_idle {
            let _: &mut Self = self
                .set_batch_total(0)
                .set_batch_completed(0)
                .set_batch_elapsed_ms(0.0);
        }
        self.get_mut_pending().push_back(scenario_id.to_string());
        let next_total: usize = self.get_batch_total().saturating_add(1);
        let _: &mut Self = self.set_batch_total(next_total);
        true
    }

    /// Marks `scenario_id` as the sole active benchmark and updates concurrency high-water marks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable serial queue state.
    /// - `String` - Scenario identifier entering execution.
    pub(crate) fn mark_running(&mut self, scenario_id: String) {
        let next_running: usize = self.get_current_running().saturating_add(1);
        let peak: usize = self.get_max_concurrent_running().max(next_running);
        self.get_mut_execution_order().push(scenario_id.clone());
        let _: &mut Self = self
            .set_active_id(Some(scenario_id))
            .set_current_running(next_running)
            .set_max_concurrent_running(peak);
    }

    /// Marks the active benchmark complete and accumulates batch telemetry counters.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable serial queue state.
    /// - `f64` - Wall-clock elapsed milliseconds for the completed scenario.
    pub(crate) fn mark_finished(&mut self, elapsed_ms: f64) {
        let next_running: usize = self.get_current_running().saturating_sub(1);
        let next_done: usize = self.get_batch_completed().saturating_add(1);
        let next_elapsed: f64 = self.get_batch_elapsed_ms() + elapsed_ms.max(0.0);
        #[cfg(not(target_arch = "wasm32"))]
        let _: &mut Self = self.set_active_worker(None);
        let _: &mut Self = self
            .set_active_id(None)
            .set_current_running(next_running)
            .set_batch_completed(next_done)
            .set_batch_elapsed_ms(next_elapsed);
    }

    /// Cancels all queued work and advances the queue generation so any stale in-flight worker output is ignored.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable serial queue state.
    pub(crate) fn reset(&mut self) {
        let next_gen: u64 = self.get_generation().wrapping_add(1);
        self.get_mut_pending().clear();
        #[cfg(not(target_arch = "wasm32"))]
        let _: &mut Self = self.set_active_worker(None);
        let _: &mut Self = self
            .set_generation(next_gen)
            .set_active_id(None)
            .set_current_running(0)
            .set_batch_total(0)
            .set_batch_completed(0)
            .set_batch_elapsed_ms(0.0);
    }
}
