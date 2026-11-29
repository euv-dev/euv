use super::*;

/// Default unobservable state ensuring missing metrics never initialize as fake zero.
impl<T> Default for ObservableMetric<T> {
    /// Creates an explicitly unobservable metric placeholder.
    ///
    /// # Returns
    ///
    /// - `Self` - `ObservableMetric::Unobservable(UNOBSERVABLE_NOT_COLLECTED)`.
    fn default() -> Self {
        Self::Unobservable(UNOBSERVABLE_NOT_COLLECTED)
    }
}

/// Truthful JSON serialization emitting explicit `status`, `value` (`null` when unobservable), and `reason`.
impl<T> Serialize for ObservableMetric<T>
where
    T: Serialize,
{
    /// Serializes this metric without ever replacing unobservable data with fake zero.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    /// - `S` - Active serializer.
    ///
    /// # Returns
    ///
    /// - `Result<S::Ok, S::Error>` - Serialized object representation.
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state: S::SerializeStruct = serializer.serialize_struct(METRIC_STRUCT_NAME, 3)?;
        match self {
            Self::Measured(val) => {
                state.serialize_field(METRIC_FIELD_STATUS, METRIC_STATUS_MEASURED)?;
                state.serialize_field(METRIC_FIELD_VALUE, val)?;
                let none_reason: Option<&str> = None;
                state.serialize_field(METRIC_FIELD_REASON, &none_reason)?;
            }
            Self::Proxy(val) => {
                state.serialize_field(METRIC_FIELD_STATUS, METRIC_STATUS_PROXY)?;
                state.serialize_field(METRIC_FIELD_VALUE, val)?;
                let none_reason: Option<&str> = None;
                state.serialize_field(METRIC_FIELD_REASON, &none_reason)?;
            }
            Self::Unobservable(reason) => {
                state.serialize_field(METRIC_FIELD_STATUS, METRIC_STATUS_UNOBSERVABLE)?;
                let none_value: Option<&T> = None;
                state.serialize_field(METRIC_FIELD_VALUE, &none_value)?;
                state.serialize_field(METRIC_FIELD_REASON, reason)?;
            }
        }
        state.end()
    }
}

/// Inspection helpers for `ObservableMetric<T>`.
impl<T> ObservableMetric<T> {
    /// Returns `true` when this metric holds a directly measured sample.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for `Measured`.
    #[must_use]
    pub const fn is_measured(&self) -> bool {
        matches!(*self, Self::Measured(_))
    }

    /// Returns `true` when this metric holds a proxy estimate.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for `Proxy`.
    #[must_use]
    pub const fn is_proxy(&self) -> bool {
        matches!(*self, Self::Proxy(_))
    }

    /// Returns `true` when this metric is explicitly unobservable.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for `Unobservable`.
    #[must_use]
    pub const fn is_unobservable(&self) -> bool {
        matches!(*self, Self::Unobservable(_))
    }

    /// Returns the canonical wire status string (`"measured"`, `"proxy"`, or `"unobservable"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical metric status tag.
    #[must_use]
    pub const fn status_str(&self) -> &'static str {
        match *self {
            Self::Measured(_) => METRIC_STATUS_MEASURED,
            Self::Proxy(_) => METRIC_STATUS_PROXY,
            Self::Unobservable(_) => METRIC_STATUS_UNOBSERVABLE,
        }
    }

    /// Returns a reference to the underlying value when `Measured` or `Proxy`, or `None` when `Unobservable`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<&T>` - Inner value reference when available.
    #[must_use]
    pub const fn value_ref(&self) -> Option<&T> {
        match self {
            Self::Measured(val) | Self::Proxy(val) => Some(val),
            Self::Unobservable(_) => None,
        }
    }

    /// Returns a reference to the directly measured value only (`None` for `Proxy` or `Unobservable`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<&T>` - Directly measured value reference.
    #[must_use]
    pub const fn measured_ref(&self) -> Option<&T> {
        match self {
            Self::Measured(val) => Some(val),
            Self::Proxy(_) | Self::Unobservable(_) => None,
        }
    }

    /// Returns the diagnostic reason when this metric is `Unobservable`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<&'static str>` - Unobservability reason if unavailable.
    #[must_use]
    pub const fn unobservable_reason(&self) -> Option<&'static str> {
        match *self {
            Self::Unobservable(reason) => Some(reason),
            Self::Measured(_) | Self::Proxy(_) => None,
        }
    }
}

/// Wire-label helpers for `PresentTimingSource`.
impl PresentTimingSource {
    /// Returns the canonical snake_case wire label for this timing source.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Timing source reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical wire label.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::CompositorMeasured => TIMING_SOURCE_COMPOSITOR,
            Self::SubmissionProxy => TIMING_SOURCE_PROXY,
            Self::Unobservable => TIMING_SOURCE_UNOBSERVABLE,
        }
    }
}

/// Wire-label helpers for `UploadStrategy`.
impl UploadStrategy {
    /// Returns the canonical snake_case wire label for this upload strategy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Upload strategy reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical wire label.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::DirectGpu => UPLOAD_STRATEGY_DIRECT_GPU,
            Self::MultiRect => UPLOAD_STRATEGY_MULTI_RECT,
            Self::MergedBbox => UPLOAD_STRATEGY_MERGED_BBOX,
            Self::FullFrame => UPLOAD_STRATEGY_FULL_FRAME,
            Self::None => UPLOAD_STRATEGY_NONE,
        }
    }
}

/// Conversion and query helpers for `SurfacePresentOutcome`.
impl SurfacePresentOutcome {
    /// Returns the canonical snake_case wire label for this surface presentation outcome.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Outcome reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical wire label.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::Submitted => SURFACE_OUTCOME_SUBMITTED,
            Self::SkippedUnchanged => SURFACE_OUTCOME_SKIPPED,
            Self::Failed => SURFACE_OUTCOME_FAILED,
        }
    }

    /// Converts a runtime `PresentOutcome` into a truthful `SurfacePresentOutcome`.
    ///
    /// # Arguments
    ///
    /// - `PresentOutcome` - Detailed runtime presentation outcome.
    ///
    /// # Returns
    ///
    /// - `Self` - Mapped `SurfacePresentOutcome`.
    #[must_use]
    pub const fn from_present_outcome(outcome: PresentOutcome) -> Self {
        match outcome {
            PresentOutcome::Presented => Self::Submitted,
            PresentOutcome::SkippedNoDamage | PresentOutcome::WaitInFlight => {
                Self::SkippedUnchanged
            }
            PresentOutcome::PresentFailedRetry => Self::Failed,
        }
    }

    /// Converts a legacy `FrameSubmitOutcome` into a truthful `SurfacePresentOutcome`.
    ///
    /// # Arguments
    ///
    /// - `FrameSubmitOutcome` - Frame submission outcome.
    ///
    /// # Returns
    ///
    /// - `Self` - Mapped `SurfacePresentOutcome`.
    #[must_use]
    pub const fn from_submit_outcome(outcome: FrameSubmitOutcome) -> Self {
        match outcome {
            FrameSubmitOutcome::Submitted => Self::Submitted,
            FrameSubmitOutcome::SkippedNoDamage => Self::SkippedUnchanged,
            FrameSubmitOutcome::SubmitFailed => Self::Failed,
        }
    }

    /// Maps this `SurfacePresentOutcome` back to `PresentOutcome`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Outcome reference.
    ///
    /// # Returns
    ///
    /// - `PresentOutcome` - Corresponding runtime presentation outcome.
    #[must_use]
    pub const fn to_present_outcome(&self) -> PresentOutcome {
        match *self {
            Self::Submitted => PresentOutcome::Presented,
            Self::SkippedUnchanged => PresentOutcome::SkippedNoDamage,
            Self::Failed => PresentOutcome::PresentFailedRetry,
        }
    }
}

/// Lossless conversion from `PresentOutcome` into `SurfacePresentOutcome`.
impl From<PresentOutcome> for SurfacePresentOutcome {
    /// Converts `outcome` into `SurfacePresentOutcome`.
    ///
    /// # Arguments
    ///
    /// - `PresentOutcome` - Runtime present outcome.
    ///
    /// # Returns
    ///
    /// - `Self` - Mapped surface outcome.
    fn from(outcome: PresentOutcome) -> Self {
        Self::from_present_outcome(outcome)
    }
}

/// Lossless conversion from `FrameSubmitOutcome` into `SurfacePresentOutcome`.
impl From<FrameSubmitOutcome> for SurfacePresentOutcome {
    /// Converts `outcome` into `SurfacePresentOutcome`.
    ///
    /// # Arguments
    ///
    /// - `FrameSubmitOutcome` - Frame submission outcome.
    ///
    /// # Returns
    ///
    /// - `Self` - Mapped surface outcome.
    fn from(outcome: FrameSubmitOutcome) -> Self {
        Self::from_submit_outcome(outcome)
    }
}

/// Default truthful initialization where all uncollected timing metrics start explicitly `Unobservable`.
impl Default for AdaptiveFrameMetrics {
    /// Creates an honest default `AdaptiveFrameMetrics` with zero fake zeros on uncollected metrics.
    ///
    /// # Returns
    ///
    /// - `Self` - Default truthful metrics snapshot.
    fn default() -> Self {
        Self {
            display_mode_hz: ObservableMetric::Unobservable(UNOBSERVABLE_NOT_COLLECTED),
            frame_callback_count: 0,
            frame_callback_interval_ms: ObservableMetric::Unobservable(UNOBSERVABLE_NOT_COLLECTED),
            actual_presented_new_frames: ObservableMetric::Unobservable(
                UNOBSERVABLE_NO_COMPOSITOR_TIMING,
            ),
            actual_present_interval_p50_ms: ObservableMetric::Unobservable(
                UNOBSERVABLE_NO_COMPOSITOR_TIMING,
            ),
            actual_present_interval_p95_ms: ObservableMetric::Unobservable(
                UNOBSERVABLE_NO_COMPOSITOR_TIMING,
            ),
            actual_present_interval_p99_ms: ObservableMetric::Unobservable(
                UNOBSERVABLE_NO_COMPOSITOR_TIMING,
            ),
            present_timing_source: PresentTimingSource::Unobservable,
            present_outcome: SurfacePresentOutcome::SkippedUnchanged,
            present_submit_failures: 0,
            present_failures: 0,
            cpu_raster_ms: ObservableMetric::Unobservable(UNOBSERVABLE_NO_CPU_RASTER_TIMING),
            cpu_mirror_active: false,
            texture_upload_bytes: 0,
            upload_strategy: UploadStrategy::None,
            gpu_exec_ms: ObservableMetric::Unobservable(UNOBSERVABLE_NO_GPU_TIMING),
            gpu_wait_ms: ObservableMetric::Unobservable(UNOBSERVABLE_NO_GPU_TIMING),
            input_to_present_latency_ms: ObservableMetric::Unobservable(
                UNOBSERVABLE_NO_INPUT_CORRELATION,
            ),
            target_frame_interval_ms: TARGET_FRAME_INTERVAL_60HZ_MS,
            os_refresh_throttled: ObservableMetric::Unobservable(
                UNOBSERVABLE_NO_OS_THROTTLE_SIGNAL,
            ),
            adaptive_router: AdaptiveRouterSnapshot::default(),
        }
    }
}

/// Constructors, target-interval calculation, and JSON serialization helpers for `AdaptiveFrameMetrics`.
impl AdaptiveFrameMetrics {
    /// Computes the exact target frame interval in milliseconds for `display_hz` (falling back to 60 Hz when non-positive).
    ///
    /// # Arguments
    ///
    /// - `f64` - Display refresh rate in Hertz (e.g., `144.0` yields `~6.94 ms`).
    ///
    /// # Returns
    ///
    /// - `f64` - Target frame interval in milliseconds.
    #[must_use]
    pub fn target_frame_interval_ms_for_hz(display_hz: f64) -> f64 {
        if !display_hz.is_finite() || display_hz <= 0.0 {
            return TARGET_FRAME_INTERVAL_60HZ_MS;
        }
        1_000.0 / display_hz
    }

    /// Creates a truthful metrics snapshot seeded with `display_hz`, `timing_source`, and `router_snapshot`.
    ///
    /// # Arguments
    ///
    /// - `ObservableMetric<f64>` - Observed display refresh rate in Hertz.
    /// - `PresentTimingSource` - Provenance of presentation timing.
    /// - `AdaptiveRouterSnapshot` - Current adaptive router state snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized truthful metrics snapshot.
    #[must_use]
    pub fn with_context(
        display_mode_hz: ObservableMetric<f64>,
        present_timing_source: PresentTimingSource,
        adaptive_router: AdaptiveRouterSnapshot,
    ) -> Self {
        let target_ms: f64 = display_mode_hz.value_ref().copied().map_or(
            TARGET_FRAME_INTERVAL_60HZ_MS,
            Self::target_frame_interval_ms_for_hz,
        );
        let mut metrics: Self = Self::default();
        metrics.set_display_mode_hz(display_mode_hz);
        metrics.set_present_timing_source(present_timing_source);
        metrics.set_target_frame_interval_ms(target_ms);
        metrics.set_adaptive_router(adaptive_router);
        metrics
    }

    /// Serializes this snapshot into pretty-printed JSON preserving `null` + `"unobservable"` on unavailable metrics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metrics snapshot reference.
    ///
    /// # Returns
    ///
    /// - `String` - Pretty-printed JSON string.
    #[must_use]
    pub fn to_json_pretty(&self) -> String {
        to_string_pretty(self).unwrap_or_default()
    }
}
