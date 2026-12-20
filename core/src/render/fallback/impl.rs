use super::*;

/// Default non-degrading visual semantics matching `RenderConfig::default()`.
impl Default for RenderSemanticsContract {
    /// Creates a default full-fidelity visual semantics contract.
    ///
    /// # Returns
    ///
    /// - `Self` - Full-fidelity render semantics baseline.
    fn default() -> Self {
        Self {
            color_space: ColorSpace::Srgb,
            antialiasing: AntialiasingMode::AnalyticalSdf,
            premultiplied_alpha: true,
            shadows_enabled: true,
            backdrop_blur_enabled: true,
            clipping_enabled: true,
            resolution_scale: 1.0,
        }
    }
}

/// Visual fidelity comparison helpers for `RenderSemanticsContract`.
impl RenderSemanticsContract {
    /// Builds a visual semantics contract from `config` and display `scale_factor`.
    ///
    /// # Arguments
    ///
    /// - `RenderConfig` - Active render configuration.
    /// - `f32` - Active display scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Captured visual fidelity contract.
    #[must_use]
    pub fn from_render_config(config: RenderConfig, scale_factor: f32) -> Self {
        let clamped_scale: f32 = if scale_factor.is_finite() {
            scale_factor.max(1.0)
        } else {
            1.0
        };
        Self {
            color_space: config.get_color_space(),
            antialiasing: config.get_antialiasing(),
            premultiplied_alpha: true,
            shadows_enabled: true,
            backdrop_blur_enabled: true,
            clipping_enabled: true,
            resolution_scale: clamped_scale,
        }
    }

    /// Returns `true` when `other` preserves identical shadows, blur, AA, clipping, color space, alpha mode, and render resolution.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Baseline contract.
    /// - `&Self` - Post-fallback candidate contract.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when zero visual quality degradation occurred.
    #[must_use]
    pub fn matches_visual_fidelity(&self, other: &Self) -> bool {
        self.get_color_space() == other.get_color_space()
            && self.get_antialiasing() == other.get_antialiasing()
            && self.get_premultiplied_alpha() == other.get_premultiplied_alpha()
            && self.get_shadows_enabled() == other.get_shadows_enabled()
            && self.get_backdrop_blur_enabled() == other.get_backdrop_blur_enabled()
            && self.get_clipping_enabled() == other.get_clipping_enabled()
            && (self.get_resolution_scale() - other.get_resolution_scale()).abs() <= 0.0001
    }
}

/// Default policy configuration with conservative hysteresis and dwell protection.
impl Default for FallbackPolicyConfig {
    /// Creates default fallback thresholds preventing cadence oscillation.
    ///
    /// # Returns
    ///
    /// - `Self` - Default fallback policy configuration.
    fn default() -> Self {
        Self {
            min_dwell_ms: FALLBACK_DEFAULT_MIN_DWELL_MS,
            overrun_streak_threshold: FALLBACK_DEFAULT_OVERRUN_STREAK,
            recovery_streak_threshold: FALLBACK_DEFAULT_RECOVERY_STREAK,
            recovery_budget_ratio: FALLBACK_DEFAULT_RECOVERY_RATIO,
            max_gpu_recovery_attempts: FALLBACK_MAX_RECOVERY_ATTEMPTS,
            allow_cadence_step_down: true,
        }
    }
}

/// Default fallback policy engine bound to `HIGH_REFRESH_DEFAULT_HZ` until synchronized with live OS display Hz.
impl Default for FallbackPolicyEngine {
    /// Creates a fallback policy engine initialized for high-refresh displays with full cache retention.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized fallback policy engine.
    fn default() -> Self {
        Self::with_display_hz(HIGH_REFRESH_DEFAULT_HZ, RenderSemanticsContract::default())
    }
}

/// Non-degrading fallback evaluation, hysteresis cadence control, and CPU reference escalation for `FallbackPolicyEngine`.
impl FallbackPolicyEngine {
    /// Creates a fallback policy engine targeting `display_refresh_hz` and locked to `semantics`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Active display refresh rate in Hertz.
    /// - `RenderSemanticsContract` - Immutable visual fidelity baseline.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized fallback policy engine.
    #[must_use]
    pub fn with_display_hz(display_refresh_hz: f32, semantics: RenderSemanticsContract) -> Self {
        let clamped_hz: f32 = if display_refresh_hz.is_finite() {
            display_refresh_hz.clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ)
        } else {
            HIGH_REFRESH_DEFAULT_HZ
        };
        Self {
            config: FallbackPolicyConfig::default(),
            display_refresh_hz: clamped_hz,
            active_cadence_hz: clamped_hz,
            last_cadence_change_ms: 0,
            has_cadence_changed: false,
            overrun_streak: 0,
            under_budget_streak: 0,
            prefetch_enabled: true,
            cache_retain_ratio: 1.0,
            gpu_recovery_attempts: 0,
            cpu_reference_forced: false,
            last_action: FallbackAction::None,
            active_ladder_step: FallbackLadderStep::Normal,
            total_cadence_steps: 0,
            total_cache_trims: 0,
            total_cpu_fallbacks: 0,
            semantics_baseline: semantics,
        }
    }

    /// Updates the native display refresh rate and clamps the active cadence to the new display maximum.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fallback engine.
    /// - `f32` - New display refresh rate in Hertz.
    pub fn update_display_refresh_hz(&mut self, display_refresh_hz: f32) {
        if !display_refresh_hz.is_finite() || display_refresh_hz < MIN_REFRESH_RATE_HZ {
            return;
        }
        let clamped: f32 = display_refresh_hz.clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ);
        let prev_max: f32 = self.get_display_refresh_hz();
        self.set_display_refresh_hz(clamped);
        if self.get_active_cadence_hz() >= prev_max - 0.5 || self.get_active_cadence_hz() > clamped
        {
            self.set_active_cadence_hz(clamped);
        }
    }

    /// Returns the ordered 9-tier display-compatible cadence ladder (`[480..30]` Hz).
    ///
    /// # Returns
    ///
    /// - `[f32; 9]` - Supported presentation cadence tiers from highest to lowest.
    #[must_use]
    pub const fn cadence_tiers_hz() -> [f32; 9] {
        FALLBACK_CADENCE_TIERS_HZ
    }

    /// Returns the next lower display-compatible cadence tier strictly below `current_hz`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Active presentation cadence in Hertz.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Next lower cadence tier, if any.
    #[must_use]
    fn next_lower_tier(current_hz: f32) -> Option<f32> {
        FALLBACK_CADENCE_TIERS_HZ
            .iter()
            .copied()
            .find(|&tier: &f32| tier + 1.0 < current_hz)
    }

    /// Returns the next higher display-compatible cadence tier above `current_hz` capped by `display_max_hz`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Active presentation cadence in Hertz.
    /// - `f32` - Maximum native display refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Next higher cadence tier, if any.
    #[must_use]
    fn next_higher_tier(current_hz: f32, display_max_hz: f32) -> Option<f32> {
        let mut candidate: Option<f32> = None;
        for tier in FALLBACK_CADENCE_TIERS_HZ.iter().rev().copied() {
            if tier > current_hz + 1.0 && tier <= display_max_hz + 0.5 {
                candidate = Some(tier);
                break;
            }
        }
        if candidate.is_none() && display_max_hz > current_hz + 1.0 {
            Some(display_max_hz)
        } else {
            candidate
        }
    }

    /// Evaluates one completed frame's work duration against the active cadence budget with hysteresis and minimum dwell protection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fallback engine.
    /// - `f32` - Completed frame CPU+GPU duration in milliseconds.
    /// - `u64` - Monotonic clock timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `FallbackAction` - Strictly non-degrading action (`None`, `TrimPrefetchAndColdCache`, or `AdjustPresentCadence`).
    pub fn record_frame_duration_ms(&mut self, frame_ms: f32, now_ms: u64) -> FallbackAction {
        let active_hz: f32 = self.get_active_cadence_hz().max(MIN_REFRESH_RATE_HZ);
        let budget_ms: f32 = 1000.0 / active_hz;
        let config_spec: FallbackPolicyConfig = self.get_config();
        let dwell_elapsed: bool = !self.get_has_cadence_changed()
            || now_ms.saturating_sub(self.get_last_cadence_change_ms())
                >= config_spec.get_min_dwell_ms();
        if frame_ms > budget_ms {
            let next_overruns: u32 = self.get_overrun_streak().saturating_add(1);
            self.set_overrun_streak(next_overruns);
            self.set_under_budget_streak(0);
            if next_overruns == 1 && self.get_prefetch_enabled() {
                self.set_prefetch_enabled(false);
                self.set_cache_retain_ratio(
                    self.get_cache_retain_ratio()
                        .min(FALLBACK_MODERATE_RETAIN_RATIO),
                );
                let trims: u64 = self.get_total_cache_trims().saturating_add(1);
                self.set_total_cache_trims(trims);
                if self.get_active_ladder_step() < FallbackLadderStep::Tier1CacheAndPrefetchTrim {
                    self.set_active_ladder_step(FallbackLadderStep::Tier1CacheAndPrefetchTrim);
                }
                let action: FallbackAction = FallbackAction::TrimPrefetchAndColdCache {
                    retain_ratio: self.get_cache_retain_ratio(),
                };
                self.set_last_action(action);
                return action;
            }
            if config_spec.get_allow_cadence_step_down()
                && next_overruns >= config_spec.get_overrun_streak_threshold()
                && dwell_elapsed
                && let Some(lower_hz) = Self::next_lower_tier(active_hz)
            {
                self.set_active_cadence_hz(lower_hz);
                self.set_last_cadence_change_ms(now_ms);
                self.set_has_cadence_changed(true);
                self.set_overrun_streak(0);
                self.set_under_budget_streak(0);
                let steps: u64 = self.get_total_cadence_steps().saturating_add(1);
                self.set_total_cadence_steps(steps);
                if self.get_active_ladder_step() < FallbackLadderStep::Tier2CadenceStepDown {
                    self.set_active_ladder_step(FallbackLadderStep::Tier2CadenceStepDown);
                }
                let action: FallbackAction = FallbackAction::AdjustPresentCadence {
                    target_hz: lower_hz,
                };
                self.set_last_action(action);
                return action;
            }
            self.set_last_action(FallbackAction::None);
            return FallbackAction::None;
        }
        self.set_overrun_streak(0);
        if let Some(higher_hz) = Self::next_higher_tier(active_hz, self.get_display_refresh_hz()) {
            let higher_budget_ms: f32 =
                (1000.0 / higher_hz) * config_spec.get_recovery_budget_ratio();
            if frame_ms <= higher_budget_ms {
                let next_under: u32 = self.get_under_budget_streak().saturating_add(1);
                self.set_under_budget_streak(next_under);
                if next_under >= config_spec.get_recovery_streak_threshold() && dwell_elapsed {
                    self.set_active_cadence_hz(higher_hz);
                    self.set_last_cadence_change_ms(now_ms);
                    self.set_has_cadence_changed(true);
                    self.set_under_budget_streak(0);
                    let steps: u64 = self.get_total_cadence_steps().saturating_add(1);
                    self.set_total_cadence_steps(steps);
                    if !self.get_cpu_reference_forced()
                        && higher_hz >= self.get_display_refresh_hz() - 0.5
                    {
                        let next_step: FallbackLadderStep = if self.get_prefetch_enabled() {
                            FallbackLadderStep::Normal
                        } else {
                            FallbackLadderStep::Tier1CacheAndPrefetchTrim
                        };
                        self.set_active_ladder_step(next_step);
                    }
                    let action: FallbackAction = FallbackAction::AdjustPresentCadence {
                        target_hz: higher_hz,
                    };
                    self.set_last_action(action);
                    return action;
                }
            } else {
                self.set_under_budget_streak(0);
            }
        } else {
            let next_under: u32 = self.get_under_budget_streak().saturating_add(1);
            self.set_under_budget_streak(next_under);
            if next_under >= config_spec.get_recovery_streak_threshold()
                && !self.get_prefetch_enabled()
            {
                self.set_prefetch_enabled(true);
                self.set_cache_retain_ratio(1.0);
                if !self.get_cpu_reference_forced() {
                    self.set_active_ladder_step(FallbackLadderStep::Normal);
                }
            }
        }
        self.set_last_action(FallbackAction::None);
        FallbackAction::None
    }

    /// Evaluates an explicit runtime fault or pressure trigger and produces a strictly non-degrading fallback action.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fallback engine.
    /// - `FallbackTrigger` - Detected runtime fault, missing effect path, or memory pressure event.
    /// - `u64` - Monotonic clock timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `FallbackAction` - Required mitigation that preserves full visual quality.
    pub fn evaluate_trigger(&mut self, trigger: FallbackTrigger, now_ms: u64) -> FallbackAction {
        let action: FallbackAction = match trigger {
            FallbackTrigger::MemoryPressure(MemoryPressure::Normal) => {
                self.set_prefetch_enabled(true);
                self.set_cache_retain_ratio(1.0);
                if !self.get_cpu_reference_forced()
                    && self.get_active_cadence_hz() >= self.get_display_refresh_hz() - 0.5
                {
                    self.set_active_ladder_step(FallbackLadderStep::Normal);
                }
                FallbackAction::None
            }
            FallbackTrigger::MemoryPressure(MemoryPressure::Warning)
            | FallbackTrigger::TransientFrameOverrun => {
                self.set_prefetch_enabled(false);
                let next_ratio: f32 = self
                    .get_cache_retain_ratio()
                    .min(FALLBACK_MODERATE_RETAIN_RATIO);
                self.set_cache_retain_ratio(next_ratio);
                self.set_total_cache_trims(self.get_total_cache_trims().saturating_add(1));
                if self.get_active_ladder_step() < FallbackLadderStep::Tier1CacheAndPrefetchTrim {
                    self.set_active_ladder_step(FallbackLadderStep::Tier1CacheAndPrefetchTrim);
                }
                FallbackAction::TrimPrefetchAndColdCache {
                    retain_ratio: next_ratio,
                }
            }
            FallbackTrigger::MemoryPressure(MemoryPressure::Critical) => {
                self.set_prefetch_enabled(false);
                self.set_cache_retain_ratio(FALLBACK_CRITICAL_RETAIN_RATIO);
                self.set_total_cache_trims(self.get_total_cache_trims().saturating_add(1));
                if self.get_active_ladder_step() < FallbackLadderStep::Tier1CacheAndPrefetchTrim {
                    self.set_active_ladder_step(FallbackLadderStep::Tier1CacheAndPrefetchTrim);
                }
                FallbackAction::TrimPrefetchAndColdCache {
                    retain_ratio: FALLBACK_CRITICAL_RETAIN_RATIO,
                }
            }
            FallbackTrigger::SustainedFrameOverrun => {
                let active_hz: f32 = self.get_active_cadence_hz().max(MIN_REFRESH_RATE_HZ);
                let config_spec: FallbackPolicyConfig = self.get_config();
                let dwell_elapsed: bool = !self.get_has_cadence_changed()
                    || now_ms.saturating_sub(self.get_last_cadence_change_ms())
                        >= config_spec.get_min_dwell_ms();
                if config_spec.get_allow_cadence_step_down()
                    && dwell_elapsed
                    && let Some(lower_hz) = Self::next_lower_tier(active_hz)
                {
                    self.set_active_cadence_hz(lower_hz);
                    self.set_last_cadence_change_ms(now_ms);
                    self.set_has_cadence_changed(true);
                    self.set_overrun_streak(0);
                    self.set_under_budget_streak(0);
                    self.set_total_cadence_steps(self.get_total_cadence_steps().saturating_add(1));
                    if self.get_active_ladder_step() < FallbackLadderStep::Tier2CadenceStepDown {
                        self.set_active_ladder_step(FallbackLadderStep::Tier2CadenceStepDown);
                    }
                    FallbackAction::AdjustPresentCadence {
                        target_hz: lower_hz,
                    }
                } else {
                    FallbackAction::None
                }
            }
            FallbackTrigger::MissingGpuEffectPath { isolatable: true } => {
                if self.get_active_ladder_step() < FallbackLadderStep::Tier3IsolatedCpuEffect {
                    self.set_active_ladder_step(FallbackLadderStep::Tier3IsolatedCpuEffect);
                }
                FallbackAction::RouteLayerToCpuReference
            }
            FallbackTrigger::MissingGpuEffectPath { isolatable: false } => {
                self.set_cpu_reference_forced(true);
                self.set_active_ladder_step(FallbackLadderStep::Tier4FullCpuReference);
                self.set_total_cpu_fallbacks(self.get_total_cpu_fallbacks().saturating_add(1));
                FallbackAction::SwitchToCpuReference {
                    reason: FallbackCpuReason::UnisolatableEffectPath,
                }
            }
            FallbackTrigger::GpuInitFailed => {
                self.set_cpu_reference_forced(true);
                self.set_active_ladder_step(FallbackLadderStep::Tier4FullCpuReference);
                self.set_total_cpu_fallbacks(self.get_total_cpu_fallbacks().saturating_add(1));
                FallbackAction::SwitchToCpuReference {
                    reason: FallbackCpuReason::GpuInitFailed,
                }
            }
            FallbackTrigger::DeviceLost => {
                let attempts: u32 = self.get_gpu_recovery_attempts().saturating_add(1);
                self.set_gpu_recovery_attempts(attempts);
                if attempts > self.get_config().get_max_gpu_recovery_attempts() {
                    self.set_cpu_reference_forced(true);
                    self.set_active_ladder_step(FallbackLadderStep::Tier4FullCpuReference);
                    self.set_total_cpu_fallbacks(self.get_total_cpu_fallbacks().saturating_add(1));
                    FallbackAction::SwitchToCpuReference {
                        reason: FallbackCpuReason::DeviceLost,
                    }
                } else {
                    self.set_prefetch_enabled(false);
                    self.set_cache_retain_ratio(FALLBACK_CRITICAL_RETAIN_RATIO);
                    self.set_total_cache_trims(self.get_total_cache_trims().saturating_add(1));
                    if self.get_active_ladder_step() < FallbackLadderStep::Tier1CacheAndPrefetchTrim
                    {
                        self.set_active_ladder_step(FallbackLadderStep::Tier1CacheAndPrefetchTrim);
                    }
                    FallbackAction::TrimPrefetchAndColdCache {
                        retain_ratio: FALLBACK_CRITICAL_RETAIN_RATIO,
                    }
                }
            }
            FallbackTrigger::AllocationFailed => {
                if self.get_cache_retain_ratio() > FALLBACK_CRITICAL_RETAIN_RATIO {
                    self.set_prefetch_enabled(false);
                    self.set_cache_retain_ratio(FALLBACK_CRITICAL_RETAIN_RATIO);
                    self.set_total_cache_trims(self.get_total_cache_trims().saturating_add(1));
                    if self.get_active_ladder_step() < FallbackLadderStep::Tier1CacheAndPrefetchTrim
                    {
                        self.set_active_ladder_step(FallbackLadderStep::Tier1CacheAndPrefetchTrim);
                    }
                    FallbackAction::TrimPrefetchAndColdCache {
                        retain_ratio: FALLBACK_CRITICAL_RETAIN_RATIO,
                    }
                } else {
                    self.set_cpu_reference_forced(true);
                    self.set_active_ladder_step(FallbackLadderStep::Tier4FullCpuReference);
                    self.set_total_cpu_fallbacks(self.get_total_cpu_fallbacks().saturating_add(1));
                    FallbackAction::SwitchToCpuReference {
                        reason: FallbackCpuReason::CriticalAllocationFailed,
                    }
                }
            }
        };
        self.set_last_action(action);
        action
    }

    /// Verifies that `candidate` preserves full visual fidelity relative to `semantics_baseline`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Fallback engine reference.
    /// - `&RenderSemanticsContract` - Active post-fallback visual semantics.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when zero visual degradation occurred.
    #[must_use]
    pub fn verify_no_visual_degradation(&self, candidate: &RenderSemanticsContract) -> bool {
        self.get_semantics_baseline()
            .matches_visual_fidelity(candidate)
    }
}

/// Surface generation and retry bookkeeping operations for `SurfacePresentState`.
impl SurfacePresentState {
    /// Records an idle tick skipped due to zero damage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable surface presentation tracker.
    pub fn record_skipped_no_damage(&mut self) {
        self.set_last_outcome(FrameSubmitOutcome::SkippedNoDamage);
        self.set_last_present_outcome(PresentOutcome::SkippedNoDamage);
        self.set_total_skipped(self.get_total_skipped().saturating_add(1));
    }

    /// Records a bounded pipelining tick skipped because the in-flight frame queue was full.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable surface presentation tracker.
    pub fn record_wait_in_flight(&mut self) {
        self.set_last_outcome(FrameSubmitOutcome::SkippedNoDamage);
        self.set_last_present_outcome(PresentOutcome::WaitInFlight);
        self.set_total_wait_in_flight(self.get_total_wait_in_flight().saturating_add(1));
        self.set_has_present_timestamp(false);
    }

    /// Records a successful frame submission with an optional monotonic presentation timestamp in nanoseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable surface presentation tracker.
    /// - `Option<u64>` - Optional monotonic presentation timestamp in nanoseconds.
    pub fn record_submitted(&mut self, present_timestamp_ns: Option<u64>) {
        self.set_last_outcome(FrameSubmitOutcome::Submitted);
        self.set_last_present_outcome(PresentOutcome::Presented);
        self.set_has_pending_retry(false);
        self.set_retry_attempts(0);
        self.set_total_submitted(self.get_total_submitted().saturating_add(1));
        match present_timestamp_ns {
            Some(timestamp_val) => {
                self.set_last_present_timestamp_ns(timestamp_val);
                self.set_has_present_timestamp(true);
            }
            None => {
                self.set_has_present_timestamp(false);
            }
        }
    }

    /// Records a failed frame submission and arms automatic full-frame retry on the current surface generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable surface presentation tracker.
    pub fn record_submit_failed(&mut self) {
        let gen_id: u64 = self.get_surface_generation();
        self.set_last_outcome(FrameSubmitOutcome::SubmitFailed);
        self.set_last_present_outcome(PresentOutcome::PresentFailedRetry);
        self.set_pending_retry_generation(gen_id);
        self.set_has_pending_retry(true);
        self.set_retry_attempts(self.get_retry_attempts().saturating_add(1));
        self.set_total_failed(self.get_total_failed().saturating_add(1));
        self.set_has_present_timestamp(false);
    }

    /// Records a unified `PresentOutcome` directly, updating retry state, counters, and optional presentation timestamp.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable surface presentation tracker.
    /// - `PresentOutcome` - Observed presentation outcome for the current tick.
    /// - `Option<u64>` - Optional monotonic presentation timestamp in nanoseconds for `Presented`.
    pub fn record_present_outcome(
        &mut self,
        outcome: PresentOutcome,
        present_timestamp_ns: Option<u64>,
    ) {
        match outcome {
            PresentOutcome::Presented => self.record_submitted(present_timestamp_ns),
            PresentOutcome::SkippedNoDamage => self.record_skipped_no_damage(),
            PresentOutcome::WaitInFlight => self.record_wait_in_flight(),
            PresentOutcome::PresentFailedRetry => self.record_submit_failed(),
        }
    }

    /// Advances the OS surface generation on surface loss/recreation and clears stale retries from old generations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable surface presentation tracker.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly assigned monotonic surface generation.
    pub fn advance_surface_generation(&mut self) -> u64 {
        let next_gen: u64 = self.get_surface_generation().wrapping_add(1).max(1);
        self.set_surface_generation(next_gen);
        self.set_has_pending_retry(false);
        self.set_retry_attempts(0);
        self.set_has_present_timestamp(false);
        next_gen
    }

    /// Returns `true` when a failed frame from the current surface generation must be retried immediately without waiting for new input.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Surface presentation tracker reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a pending retry matches the active surface generation.
    #[must_use]
    pub fn should_retry_same_generation(&self) -> bool {
        self.get_has_pending_retry()
            && self.get_pending_retry_generation() == self.get_surface_generation()
    }

    /// Returns the most recent presentation timestamp in nanoseconds when available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Surface presentation tracker reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Monotonic present timestamp in nanoseconds, or `None` when idle or unavailable.
    #[must_use]
    pub fn present_timestamp_ns(&self) -> Option<u64> {
        if self.get_has_present_timestamp() {
            Some(self.get_last_present_timestamp_ns())
        } else {
            None
        }
    }
}
