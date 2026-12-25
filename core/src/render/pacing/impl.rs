use super::*;

/// Frequency, frame budget, and step-up/down transitions for `RefreshRateTier`.
impl RefreshRateTier {
    /// Returns the nominal refresh rate in Hertz (`0` for `Idle0Hz`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Refresh tier reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Frequency in Hz.
    #[must_use]
    pub const fn hz(&self) -> u32 {
        match *self {
            Self::Idle0Hz => 0,
            Self::PowerSaver30Hz => 30,
            Self::Standard60Hz => 60,
            Self::Smooth90Hz => 90,
            Self::ProMotion120Hz => 120,
            Self::Gaming144Hz => 144,
            Self::Ultra240Hz => 240,
        }
    }

    /// Returns the per-frame budget in microseconds (`0` for `Idle0Hz`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Refresh tier reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Microseconds per frame.
    #[must_use]
    pub const fn frame_budget_us(&self) -> u32 {
        match *self {
            Self::Idle0Hz => 0,
            Self::PowerSaver30Hz => 33_333,
            Self::Standard60Hz => 16_667,
            Self::Smooth90Hz => 11_111,
            Self::ProMotion120Hz => 8_333,
            Self::Gaming144Hz => 6_944,
            Self::Ultra240Hz => 4_167,
        }
    }

    /// Quantizes an arbitrary display refresh rate in Hz to the nearest supported active tier (`30..=240 Hz`).
    ///
    /// # Arguments
    ///
    /// - `u32` - Reported display refresh rate in Hz.
    ///
    /// # Returns
    ///
    /// - `Self` - Quantized `RefreshRateTier`.
    #[must_use]
    pub const fn from_hz_clamped(hz: u32) -> Self {
        if hz >= 200 {
            Self::Ultra240Hz
        } else if hz >= 135 {
            Self::Gaming144Hz
        } else if hz >= 105 {
            Self::ProMotion120Hz
        } else if hz >= 75 {
            Self::Smooth90Hz
        } else if hz >= 45 {
            Self::Standard60Hz
        } else {
            Self::PowerSaver30Hz
        }
    }

    /// Steps down one active refresh tier (never below `PowerSaver30Hz` while active).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Current refresh tier.
    ///
    /// # Returns
    ///
    /// - `Self` - Next lower active refresh tier.
    #[must_use]
    pub const fn step_down(&self) -> Self {
        match *self {
            Self::Ultra240Hz => Self::Gaming144Hz,
            Self::Gaming144Hz => Self::ProMotion120Hz,
            Self::ProMotion120Hz => Self::Smooth90Hz,
            Self::Smooth90Hz => Self::Standard60Hz,
            Self::Standard60Hz | Self::PowerSaver30Hz => Self::PowerSaver30Hz,
            Self::Idle0Hz => Self::Idle0Hz,
        }
    }

    /// Steps up one active refresh tier without exceeding `max_tier`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Current refresh tier.
    /// - `Self` - Maximum permitted ceiling tier.
    ///
    /// # Returns
    ///
    /// - `Self` - Next higher active tier clamped to `max_tier`.
    #[must_use]
    pub const fn step_up(&self, max_tier: Self) -> Self {
        let next: Self = match *self {
            Self::Idle0Hz => Self::Standard60Hz,
            Self::PowerSaver30Hz => Self::Standard60Hz,
            Self::Standard60Hz => Self::Smooth90Hz,
            Self::Smooth90Hz => Self::ProMotion120Hz,
            Self::ProMotion120Hz => Self::Gaming144Hz,
            Self::Gaming144Hz | Self::Ultra240Hz => Self::Ultra240Hz,
        };
        if (next as u8) > (max_tier as u8) {
            max_tier
        } else {
            next
        }
    }
}

/// Optional wakeup accessor for `AdaptiveRefreshDecision`.
impl AdaptiveRefreshDecision {
    /// Returns the recommended timer wakeup delay in milliseconds (`None` when settled at `0 Hz`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decision reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Wakeup delay in milliseconds, or `None` for event-driven 0 Hz sleep.
    #[must_use]
    pub const fn next_wakeup_ms(&self) -> Option<u64> {
        let Self { next_wakeup_ms, .. } = *self;
        next_wakeup_ms
    }
}

/// Default 60Hz `AdaptiveRefreshController` constructor.
impl Default for AdaptiveRefreshController {
    /// Creates a `AdaptiveRefreshController` targeting a standard `60 Hz` display.
    ///
    /// # Returns
    ///
    /// - `Self` - Default frame pacing controller.
    fn default() -> Self {
        Self::with_hardware_max_hz(60)
    }
}

/// Adaptive refresh-rate regulation, thermal step-down, and idle-to-0Hz backoff for `AdaptiveRefreshController`.
impl AdaptiveRefreshController {
    /// Creates a `AdaptiveRefreshController` calibrated for a display supporting up to `max_hz`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Display hardware maximum refresh rate in Hz (for example `60`, `120`, `144`, `240`).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured frame pacing controller.
    #[must_use]
    pub fn with_hardware_max_hz(max_hz: u32) -> Self {
        let max_tier: RefreshRateTier = RefreshRateTier::from_hz_clamped(max_hz);
        Self {
            hardware_max_tier: max_tier,
            current_tier: max_tier,
            low_power_mode: false,
            static_idle_frames: 0,
            idle_threshold_frames: PACING_DEFAULT_IDLE_THRESHOLD_FRAMES,
            boost_until_ms: 0,
            boost_window_ms: PACING_DEFAULT_BOOST_WINDOW_MS,
            ewma_frame_us: 0,
            consecutive_overruns: 0,
            consecutive_headroom: 0,
        }
    }

    /// Computes the active ceiling tier considering OS low-power mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Controller reference.
    ///
    /// # Returns
    ///
    /// - `RefreshRateTier` - Effective maximum active tier.
    #[must_use]
    fn effective_max_tier(&self) -> RefreshRateTier {
        let hw: RefreshRateTier = self.get_hardware_max_tier();
        if self.get_low_power_mode() {
            let cap: RefreshRateTier = RefreshRateTier::from_hz_clamped(PACING_LOW_POWER_MAX_HZ);
            if (hw as u8) > (cap as u8) { cap } else { hw }
        } else {
            hw
        }
    }

    /// Notifies the controller of user input, scroll momentum, or active animation, waking immediately out of `Idle0Hz` to peak cadence.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pacing controller.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    pub fn notify_activity(&mut self, now_ms: u64) {
        let peak: RefreshRateTier = self.effective_max_tier();
        let boost_end: u64 = now_ms.saturating_add(self.get_boost_window_ms());
        let _: &mut Self = self
            .set_static_idle_frames(0)
            .set_boost_until_ms(boost_end)
            .set_current_tier(peak);
    }

    /// Records the observed render/present time of the latest frame and adapts cadence up or down smoothly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pacing controller.
    /// - `u32` - Observed frame duration in microseconds.
    pub fn record_frame_time_us(&mut self, frame_us: u32) {
        let prev_ewma: u64 = self.get_ewma_frame_us() as u64;
        let next_ewma: u32 = if prev_ewma == 0 {
            frame_us
        } else {
            let blended: u64 = (prev_ewma
                .saturating_mul(PACING_EWMA_ALPHA_DEN - PACING_EWMA_ALPHA_NUM)
                .saturating_add((frame_us as u64).saturating_mul(PACING_EWMA_ALPHA_NUM)))
                / PACING_EWMA_ALPHA_DEN;
            blended as u32
        };
        let _: &mut Self = self.set_ewma_frame_us(next_ewma);
        let cur: RefreshRateTier = self.get_current_tier();
        let budget: u32 = cur.frame_budget_us();
        if budget == 0 {
            return;
        }
        if frame_us > budget {
            let over: u32 = self.get_consecutive_overruns().saturating_add(1);
            let _: &mut Self = self
                .set_consecutive_overruns(over)
                .set_consecutive_headroom(0);
            if over >= PACING_OVERRUN_STEP_DOWN_COUNT {
                let lower: RefreshRateTier = cur.step_down();
                let _: &mut Self = self.set_current_tier(lower).set_consecutive_overruns(0);
            }
        } else {
            let max_tier: RefreshRateTier = self.effective_max_tier();
            let candidate_up: RefreshRateTier = cur.step_up(max_tier);
            let up_budget: u32 = candidate_up.frame_budget_us();
            let has_headroom: bool = candidate_up != cur
                && next_ewma.saturating_mul(100) <= up_budget.saturating_mul(65);
            let next_hr: u32 = if has_headroom {
                self.get_consecutive_headroom().saturating_add(1)
            } else {
                0
            };
            let _: &mut Self = self
                .set_consecutive_overruns(0)
                .set_consecutive_headroom(next_hr);
            if next_hr >= PACING_HEADROOM_STEP_UP_COUNT {
                let _: &mut Self = self
                    .set_current_tier(candidate_up)
                    .set_consecutive_headroom(0);
            }
        }
    }

    /// Evaluates the next frame scheduling directive given current timestamp `now_ms`, scene dirtiness, and active animations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pacing controller.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    /// - `bool` - `true` when scene layout, paint, or reactive signals changed since last present.
    /// - `bool` - `true` when continuous animations, scroll physics, or game loops are active.
    ///
    /// # Returns
    ///
    /// - `AdaptiveRefreshDecision` - Next cadence tier, render flag, and optional wakeup timer (`None` at `Idle0Hz`).
    #[must_use]
    pub fn evaluate(
        &mut self,
        now_ms: u64,
        has_dirty_scene: bool,
        has_active_animation: bool,
    ) -> AdaptiveRefreshDecision {
        let max_tier: RefreshRateTier = self.effective_max_tier();
        if has_dirty_scene || has_active_animation {
            let mut active: RefreshRateTier = self.get_current_tier();
            let reset_to_max: bool = active == RefreshRateTier::Idle0Hz
                || now_ms < self.get_boost_until_ms()
                || (active as u8) > (max_tier as u8);
            if reset_to_max {
                active = max_tier;
            }
            let _: &mut Self = self.set_static_idle_frames(0).set_current_tier(active);
            let budget: u32 = active.frame_budget_us();
            let wakeup_ms: u64 = ((budget as u64) / 1_000).max(4);
            return AdaptiveRefreshDecision::new(active, Some(wakeup_ms), true, budget);
        }
        if now_ms < self.get_boost_until_ms() {
            let active: RefreshRateTier = max_tier;
            let _: &mut Self = self.set_current_tier(active);
            let budget: u32 = active.frame_budget_us();
            let wakeup_ms: u64 = ((budget as u64) / 1_000).max(4);
            return AdaptiveRefreshDecision::new(active, Some(wakeup_ms), false, budget);
        }
        let idle_cnt: u32 = self.get_static_idle_frames().saturating_add(1);
        let threshold: u32 = self.get_idle_threshold_frames().max(1);
        let _: &mut Self = self.set_static_idle_frames(idle_cnt);
        if idle_cnt >= threshold {
            let _: &mut Self = self.set_current_tier(RefreshRateTier::Idle0Hz);
            return AdaptiveRefreshDecision::new(RefreshRateTier::Idle0Hz, None, false, 0);
        }
        let settle_tier: RefreshRateTier = RefreshRateTier::Standard60Hz;
        let _: &mut Self = self.set_current_tier(settle_tier);
        let budget: u32 = settle_tier.frame_budget_us();
        AdaptiveRefreshDecision::new(settle_tier, Some(16), false, budget)
    }
}
