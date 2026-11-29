use super::*;

/// Query and conversion helpers for `PresentOutcome`.
impl PresentOutcome {
    /// Returns `true` when this outcome represents a verified frame presentation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Present outcome reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for `PresentOutcome::Presented`.
    #[must_use]
    pub const fn is_presented(&self) -> bool {
        matches!(*self, Self::Presented)
    }

    /// Returns `true` when the pending frame must be retried on the active surface generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Present outcome reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for `PresentOutcome::PresentFailedRetry`.
    #[must_use]
    pub const fn should_retry(&self) -> bool {
        matches!(*self, Self::PresentFailedRetry)
    }

    /// Returns `true` when no frame was presented because of zero damage or bounded in-flight backpressure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Present outcome reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `SkippedNoDamage` or `WaitInFlight`.
    #[must_use]
    pub const fn is_idle_or_waiting(&self) -> bool {
        matches!(*self, Self::SkippedNoDamage | Self::WaitInFlight)
    }

    /// Maps this `PresentOutcome` to the legacy `FrameSubmitOutcome` classification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Present outcome reference.
    ///
    /// # Returns
    ///
    /// - `FrameSubmitOutcome` - Equivalent submission outcome.
    #[must_use]
    pub const fn to_submit_outcome(&self) -> FrameSubmitOutcome {
        match *self {
            Self::Presented => FrameSubmitOutcome::Submitted,
            Self::SkippedNoDamage | Self::WaitInFlight => FrameSubmitOutcome::SkippedNoDamage,
            Self::PresentFailedRetry => FrameSubmitOutcome::SubmitFailed,
        }
    }

    /// Constructs a `PresentOutcome` from a legacy `FrameSubmitOutcome`.
    ///
    /// # Arguments
    ///
    /// - `FrameSubmitOutcome` - Submission outcome to convert.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding `PresentOutcome`.
    #[must_use]
    pub const fn from_submit_outcome(outcome: FrameSubmitOutcome) -> Self {
        match outcome {
            FrameSubmitOutcome::Submitted => Self::Presented,
            FrameSubmitOutcome::SkippedNoDamage => Self::SkippedNoDamage,
            FrameSubmitOutcome::SubmitFailed => Self::PresentFailedRetry,
        }
    }
}

/// Lossless conversion from `FrameSubmitOutcome` into `PresentOutcome`.
impl From<FrameSubmitOutcome> for PresentOutcome {
    /// Converts `outcome` into its corresponding `PresentOutcome` variant.
    ///
    /// # Arguments
    ///
    /// - `FrameSubmitOutcome` - Legacy frame submission outcome.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent `PresentOutcome`.
    fn from(outcome: FrameSubmitOutcome) -> Self {
        Self::from_submit_outcome(outcome)
    }
}

/// Lossy conversion from `PresentOutcome` into `FrameSubmitOutcome`.
impl From<PresentOutcome> for FrameSubmitOutcome {
    /// Converts `outcome` into its corresponding `FrameSubmitOutcome` variant.
    ///
    /// # Arguments
    ///
    /// - `PresentOutcome` - Detailed present outcome.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent `FrameSubmitOutcome`.
    fn from(outcome: PresentOutcome) -> Self {
        outcome.to_submit_outcome()
    }
}

/// Stage stamping and elapsed-millisecond breakdown helpers for `StartupTelemetry`.
impl StartupTelemetry {
    /// Creates a new `StartupTelemetry` anchored at process boot timestamp `t0_process_boot_ns`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Monotonic process boot timestamp in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized telemetry record with `t0_process_boot_ns` stamped.
    #[must_use]
    pub const fn with_boot_ns(t0_process_boot_ns: u64) -> Self {
        Self {
            t0_process_boot_ns,
            t1_runtime_ready_ns: STARTUP_TIMESTAMP_UNSET,
            t2_font_ready_ns: STARTUP_TIMESTAMP_UNSET,
            t3_mount_done_ns: STARTUP_TIMESTAMP_UNSET,
            t4_layout_done_ns: STARTUP_TIMESTAMP_UNSET,
            t5_paint_done_ns: STARTUP_TIMESTAMP_UNSET,
            t6_gpu_submit_ns: STARTUP_TIMESTAMP_UNSET,
            t7_first_present_ns: STARTUP_TIMESTAMP_UNSET,
        }
    }

    /// Computes a non-negative elapsed duration in milliseconds between two monotonic nanosecond timestamps.
    ///
    /// # Arguments
    ///
    /// - `u64` - Earlier monotonic timestamp in nanoseconds.
    /// - `u64` - Later monotonic timestamp in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Elapsed milliseconds when both timestamps are recorded (`!= 0`) and `end_ns >= start_ns`.
    #[must_use]
    pub fn elapsed_ms_between(start_ns: u64, end_ns: u64) -> Option<f64> {
        if start_ns == STARTUP_TIMESTAMP_UNSET
            || end_ns == STARTUP_TIMESTAMP_UNSET
            || end_ns < start_ns
        {
            return None;
        }
        Some(((end_ns - start_ns) as f64) / TELEMETRY_NS_PER_MS)
    }

    /// Records the first-observed monotonic nanosecond timestamp for `stage` without overwriting an existing stamp.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable startup telemetry record.
    /// - `StartupStage` - Milestone stage being stamped.
    /// - `u64` - Monotonic timestamp in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the timestamp was recorded; `false` if `timestamp_ns == 0` or the stage was already stamped.
    pub fn record_stage_once(&mut self, stage: StartupStage, timestamp_ns: u64) -> bool {
        if timestamp_ns == STARTUP_TIMESTAMP_UNSET {
            return false;
        }
        match stage {
            StartupStage::ProcessBoot => {
                if self.get_t0_process_boot_ns() != STARTUP_TIMESTAMP_UNSET {
                    return false;
                }
                self.set_t0_process_boot_ns(timestamp_ns);
            }
            StartupStage::RuntimeReady => {
                if self.get_t1_runtime_ready_ns() != STARTUP_TIMESTAMP_UNSET {
                    return false;
                }
                self.set_t1_runtime_ready_ns(timestamp_ns);
            }
            StartupStage::FontReady => {
                if self.get_t2_font_ready_ns() != STARTUP_TIMESTAMP_UNSET {
                    return false;
                }
                self.set_t2_font_ready_ns(timestamp_ns);
            }
            StartupStage::MountDone => {
                if self.get_t3_mount_done_ns() != STARTUP_TIMESTAMP_UNSET {
                    return false;
                }
                self.set_t3_mount_done_ns(timestamp_ns);
            }
            StartupStage::LayoutDone => {
                if self.get_t4_layout_done_ns() != STARTUP_TIMESTAMP_UNSET {
                    return false;
                }
                self.set_t4_layout_done_ns(timestamp_ns);
            }
            StartupStage::PaintDone => {
                if self.get_t5_paint_done_ns() != STARTUP_TIMESTAMP_UNSET {
                    return false;
                }
                self.set_t5_paint_done_ns(timestamp_ns);
            }
            StartupStage::GpuSubmit => {
                if self.get_t6_gpu_submit_ns() != STARTUP_TIMESTAMP_UNSET {
                    return false;
                }
                self.set_t6_gpu_submit_ns(timestamp_ns);
            }
            StartupStage::FirstPresent => {
                if self.get_t7_first_present_ns() != STARTUP_TIMESTAMP_UNSET {
                    return false;
                }
                self.set_t7_first_present_ns(timestamp_ns);
            }
        }
        true
    }

    /// Returns the recorded nanosecond timestamp for `stage`, if set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    /// - `StartupStage` - Milestone stage to read.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Recorded timestamp in nanoseconds, or `None` when unset.
    #[must_use]
    pub fn stage_timestamp_ns(&self, stage: StartupStage) -> Option<u64> {
        let raw: u64 = match stage {
            StartupStage::ProcessBoot => self.get_t0_process_boot_ns(),
            StartupStage::RuntimeReady => self.get_t1_runtime_ready_ns(),
            StartupStage::FontReady => self.get_t2_font_ready_ns(),
            StartupStage::MountDone => self.get_t3_mount_done_ns(),
            StartupStage::LayoutDone => self.get_t4_layout_done_ns(),
            StartupStage::PaintDone => self.get_t5_paint_done_ns(),
            StartupStage::GpuSubmit => self.get_t6_gpu_submit_ns(),
            StartupStage::FirstPresent => self.get_t7_first_present_ns(),
        };
        if raw == STARTUP_TIMESTAMP_UNSET {
            None
        } else {
            Some(raw)
        }
    }

    /// Returns `true` when both process boot (`t0`) and verified first present (`t7`) timestamps are recorded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when full TTFF is available.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.get_t0_process_boot_ns() != STARTUP_TIMESTAMP_UNSET
            && self.get_t7_first_present_ns() != STARTUP_TIMESTAMP_UNSET
            && self.get_t7_first_present_ns() >= self.get_t0_process_boot_ns()
    }

    /// Returns total cold-start time-to-first-frame (`t7 - t0`) in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Total TTFF in milliseconds.
    #[must_use]
    pub fn total_ttff_ms(&self) -> Option<f64> {
        Self::elapsed_ms_between(
            self.get_t0_process_boot_ns(),
            self.get_t7_first_present_ns(),
        )
    }

    /// Returns runtime and renderer initialization duration (`t1 - t0`) in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Runtime ready duration in milliseconds.
    #[must_use]
    pub fn runtime_ready_ms(&self) -> Option<f64> {
        Self::elapsed_ms_between(
            self.get_t0_process_boot_ns(),
            self.get_t1_runtime_ready_ns(),
        )
    }

    /// Returns default font initialization duration (`t2 - t1`) in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Font ready stage duration in milliseconds.
    #[must_use]
    pub fn font_ready_ms(&self) -> Option<f64> {
        Self::elapsed_ms_between(self.get_t1_runtime_ready_ns(), self.get_t2_font_ready_ns())
    }

    /// Returns initial route scene mount duration (`t3 - t2`) in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Initial mount duration in milliseconds.
    #[must_use]
    pub fn mount_ms(&self) -> Option<f64> {
        Self::elapsed_ms_between(self.get_t2_font_ready_ns(), self.get_t3_mount_done_ns())
    }

    /// Returns initial layout pass duration (`t4 - t3`) in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - First layout pass duration in milliseconds.
    #[must_use]
    pub fn layout_ms(&self) -> Option<f64> {
        Self::elapsed_ms_between(self.get_t3_mount_done_ns(), self.get_t4_layout_done_ns())
    }

    /// Returns initial display list paint and visible glyph upload duration (`t5 - t4`) in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - First paint stage duration in milliseconds.
    #[must_use]
    pub fn paint_ms(&self) -> Option<f64> {
        Self::elapsed_ms_between(self.get_t4_layout_done_ns(), self.get_t5_paint_done_ns())
    }

    /// Returns first GPU/surface draw submission duration (`t6 - t5`) in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - First submit stage duration in milliseconds.
    #[must_use]
    pub fn gpu_submit_ms(&self) -> Option<f64> {
        Self::elapsed_ms_between(self.get_t5_paint_done_ns(), self.get_t6_gpu_submit_ns())
    }

    /// Returns verified first presentation latency (`t7 - t6`) in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - First present stage duration in milliseconds.
    #[must_use]
    pub fn first_present_ms(&self) -> Option<f64> {
        Self::elapsed_ms_between(self.get_t6_gpu_submit_ns(), self.get_t7_first_present_ns())
    }

    /// Returns cumulative elapsed milliseconds from `t0` to `stage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Startup telemetry reference.
    /// - `StartupStage` - Target milestone stage.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Elapsed milliseconds since `t0_process_boot_ns`.
    #[must_use]
    pub fn elapsed_since_boot_ms(&self, stage: StartupStage) -> Option<f64> {
        let stage_ns: u64 = self.stage_timestamp_ns(stage)?;
        Self::elapsed_ms_between(self.get_t0_process_boot_ns(), stage_ns)
    }
}
