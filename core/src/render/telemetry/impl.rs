use super::*;

/// Default unobservable state ensuring missing metrics never initialize as fake zero.
impl<ValueType> Default for ObservableMetric<ValueType> {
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
impl<ValueType> Serialize for ObservableMetric<ValueType>
where
    ValueType: Serialize,
{
    /// Serializes this metric without ever replacing unobservable data with fake zero.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    /// - `TextValue` - Active serializer.
    ///
    /// # Returns
    ///
    /// - `Result<TextValue::Ok, TextValue::Error>` - Serialized object representation.
    fn serialize<TextValue>(&self, serializer: TextValue) -> Result<TextValue::Ok, TextValue::Error>
    where
        TextValue: Serializer,
    {
        let mut state: TextValue::SerializeStruct =
            serializer.serialize_struct(METRIC_STRUCT_NAME, 3)?;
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
                let none_value: Option<&ValueType> = None;
                state.serialize_field(METRIC_FIELD_VALUE, &none_value)?;
                state.serialize_field(METRIC_FIELD_REASON, reason)?;
            }
        }
        state.end()
    }
}

/// Inspection helpers for `ObservableMetric<T>`.
impl<ValueType> ObservableMetric<ValueType> {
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
    /// - `Option<&ValueType>` - Inner value reference when available.
    #[must_use]
    pub const fn value_ref(&self) -> Option<&ValueType> {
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
    /// - `Option<&ValueType>` - Directly measured value reference.
    #[must_use]
    pub const fn measured_ref(&self) -> Option<&ValueType> {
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

    /// Converts a mobile presentation timing source into the unified `PresentTimingSource`.
    ///
    /// # Arguments
    ///
    /// - `MobilePresentTimingSource` - Mobile timing provenance.
    ///
    /// # Returns
    ///
    /// - `Self` - Mapped unified `PresentTimingSource`.
    #[must_use]
    pub const fn from_mobile_timing_source(source: MobilePresentTimingSource) -> Self {
        match source {
            MobilePresentTimingSource::CompositorMeasured => Self::CompositorMeasured,
            MobilePresentTimingSource::SubmissionProxy => Self::SubmissionProxy,
            MobilePresentTimingSource::Unobservable => Self::Unobservable,
        }
    }
}

/// Wire-label and cross-module strategy conversion helpers for `UploadStrategy`.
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

    /// Bridges a scene `DirtyRectStrategy` into the unified telemetry `UploadStrategy`.
    ///
    /// # Arguments
    ///
    /// - `DirtyRectStrategy` - Dirty-rectangle strategy computed by `DirtyRectSet`.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding telemetry upload strategy.
    #[must_use]
    pub const fn from_dirty_rect_strategy(strategy: DirtyRectStrategy) -> Self {
        match strategy {
            DirtyRectStrategy::Empty => Self::None,
            DirtyRectStrategy::MultiRect => Self::MultiRect,
            DirtyRectStrategy::MergedBbox => Self::MergedBbox,
            DirtyRectStrategy::FullFrame => Self::FullFrame,
        }
    }

    /// Bridges a `MobileUploadStrategy` into the unified telemetry `UploadStrategy`.
    ///
    /// # Arguments
    ///
    /// - `MobileUploadStrategy` - Mobile upload strategy selected for Android/iOS.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding unified upload strategy.
    #[must_use]
    pub const fn from_mobile_upload_strategy(strategy: MobileUploadStrategy) -> Self {
        match strategy {
            MobileUploadStrategy::DirectGpu => Self::DirectGpu,
            MobileUploadStrategy::MultiRect => Self::MultiRect,
            MobileUploadStrategy::MergedBbox => Self::MergedBbox,
            MobileUploadStrategy::FullFrame => Self::FullFrame,
            MobileUploadStrategy::None => Self::None,
        }
    }

    /// Converts this unified `UploadStrategy` into the matching `MobileUploadStrategy`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Upload strategy reference.
    ///
    /// # Returns
    ///
    /// - `MobileUploadStrategy` - Corresponding mobile upload strategy.
    #[must_use]
    pub const fn to_mobile_upload_strategy(&self) -> MobileUploadStrategy {
        match *self {
            Self::DirectGpu => MobileUploadStrategy::DirectGpu,
            Self::MultiRect => MobileUploadStrategy::MultiRect,
            Self::MergedBbox => MobileUploadStrategy::MergedBbox,
            Self::FullFrame => MobileUploadStrategy::FullFrame,
            Self::None => MobileUploadStrategy::None,
        }
    }
}

/// Lossless conversion from `DirtyRectStrategy` into `UploadStrategy`.
impl From<DirtyRectStrategy> for UploadStrategy {
    /// Converts `strategy` into `UploadStrategy`.
    ///
    /// # Arguments
    ///
    /// - `DirtyRectStrategy` - Scene dirty-rect strategy.
    ///
    /// # Returns
    ///
    /// - `Self` - Unified `UploadStrategy`.
    fn from(strategy: DirtyRectStrategy) -> Self {
        Self::from_dirty_rect_strategy(strategy)
    }
}

/// Lossless conversion from `MobileUploadStrategy` into `UploadStrategy`.
impl From<MobileUploadStrategy> for UploadStrategy {
    /// Converts `strategy` into `UploadStrategy`.
    ///
    /// # Arguments
    ///
    /// - `MobileUploadStrategy` - Mobile upload strategy.
    ///
    /// # Returns
    ///
    /// - `Self` - Unified `UploadStrategy`.
    fn from(strategy: MobileUploadStrategy) -> Self {
        Self::from_mobile_upload_strategy(strategy)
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

    /// Ingests shared mobile presentation telemetry (`AndroidPresentTelemetry::get_base` / `IosPresentTelemetry::get_base`) truthfully into this unified snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable unified metrics snapshot.
    /// - `&MobilePresentTelemetry` - Mobile presentation telemetry record.
    pub fn apply_mobile_telemetry(&mut self, telemetry: &MobilePresentTelemetry) {
        let hz: f64 = f64::from(telemetry.get_display_mode_hz());
        if hz.is_finite() && hz > 0.0 {
            self.set_display_mode_hz(ObservableMetric::Measured(hz));
            self.set_target_frame_interval_ms(Self::target_frame_interval_ms_for_hz(hz));
        }
        self.set_frame_callback_count(telemetry.get_frame_callback_count());
        if let Some(cb_ms) = telemetry.get_last_callback_interval_ms() {
            self.set_frame_callback_interval_ms(ObservableMetric::Measured(cb_ms));
        }
        let timing_src: PresentTimingSource =
            PresentTimingSource::from_mobile_timing_source(telemetry.get_timing_source());
        self.set_present_timing_source(timing_src);
        let presented: u64 = telemetry.get_actual_presented_frames();
        if telemetry.get_is_simulator() {
            let reason: &'static str = telemetry
                .get_unobservable_reason()
                .unwrap_or(UNOBSERVABLE_SIMULATOR_NO_COMPOSITOR);
            self.set_actual_presented_new_frames(ObservableMetric::Proxy(presented));
            self.set_actual_present_interval_p50_ms(ObservableMetric::Unobservable(reason));
            self.set_actual_present_interval_p95_ms(ObservableMetric::Unobservable(reason));
            self.set_actual_present_interval_p99_ms(ObservableMetric::Unobservable(reason));
        } else if timing_src == PresentTimingSource::CompositorMeasured {
            self.set_actual_presented_new_frames(ObservableMetric::Measured(presented));
        } else if timing_src == PresentTimingSource::SubmissionProxy {
            self.set_actual_presented_new_frames(ObservableMetric::Proxy(presented));
        } else {
            let reason: &'static str = telemetry
                .get_unobservable_reason()
                .unwrap_or(UNOBSERVABLE_NO_COMPOSITOR_TIMING);
            self.set_actual_presented_new_frames(ObservableMetric::Unobservable(reason));
        }
        self.set_present_submit_failures(telemetry.get_submit_failures());
        self.set_present_failures(telemetry.get_present_failures());
        self.set_cpu_mirror_active(telemetry.get_cpu_mirror_active());
        self.set_texture_upload_bytes(telemetry.get_upload_bytes_last_frame());
        self.set_upload_strategy(UploadStrategy::from_mobile_upload_strategy(
            telemetry.get_upload_strategy(),
        ));
        let outcome: SurfacePresentOutcome =
            if telemetry.get_submit_failures() > 0 || telemetry.get_present_failures() > 0 {
                SurfacePresentOutcome::Failed
            } else if presented > 0 {
                SurfacePresentOutcome::Submitted
            } else {
                SurfacePresentOutcome::SkippedUnchanged
            };
        self.set_present_outcome(outcome);
    }

    /// Ingests Android Choreographer & EGL presentation telemetry truthfully into this unified snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable unified metrics snapshot.
    /// - `&AndroidPresentTelemetry` - Android presentation telemetry record.
    #[cfg(target_os = "android")]
    pub fn apply_android_telemetry(&mut self, telemetry: &AndroidPresentTelemetry) {
        let base: MobilePresentTelemetry = telemetry.get_base();
        self.apply_mobile_telemetry(&base);
        let swap_us: u64 = telemetry.get_egl_swap_duration_us();
        if swap_us > 0 {
            self.set_gpu_exec_ms(ObservableMetric::Proxy((swap_us as f64) / 1_000.0));
        }
    }

    /// Ingests iOS/iPadOS `CADisplayLink` & `MTLDrawable.presentedTime` telemetry truthfully into this unified snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable unified metrics snapshot.
    /// - `&IosPresentTelemetry` - iOS presentation telemetry record.
    #[cfg(target_os = "ios")]
    pub fn apply_ios_telemetry(&mut self, telemetry: &IosPresentTelemetry) {
        let base: MobilePresentTelemetry = telemetry.get_base();
        self.apply_mobile_telemetry(&base);
        let gpu_us: u64 = telemetry.get_metal_gpu_exec_us();
        if !telemetry.get_is_simulator() && gpu_us > 0 {
            self.set_gpu_exec_ms(ObservableMetric::Measured((gpu_us as f64) / 1_000.0));
        } else if telemetry.get_is_simulator() {
            self.set_gpu_exec_ms(ObservableMetric::Unobservable(
                UNOBSERVABLE_SIMULATOR_NO_COMPOSITOR,
            ));
        }
    }

    /// Ingests Linux Wayland `wl_shm`, X11 multi-rect, or Vulkan direct-GPU telemetry truthfully into this unified snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable unified metrics snapshot.
    /// - `&LinuxPresentTelemetry` - Linux presentation telemetry record.
    #[cfg(target_os = "linux")]
    pub fn apply_linux_telemetry(&mut self, telemetry: &LinuxPresentTelemetry) {
        let outcome: SurfacePresentOutcome = match telemetry.get_outcome() {
            LinuxPresentOutcome::Submitted => SurfacePresentOutcome::Submitted,
            LinuxPresentOutcome::SkippedUnchanged => SurfacePresentOutcome::SkippedUnchanged,
            LinuxPresentOutcome::Failed => SurfacePresentOutcome::Failed,
        };
        let strategy: UploadStrategy = match telemetry.get_mode() {
            LinuxPresentationMode::GpuDirect => UploadStrategy::DirectGpu,
            LinuxPresentationMode::WaylandShmSoftware | LinuxPresentationMode::X11Software => {
                if telemetry.get_dirty_rect_count() > 1 {
                    UploadStrategy::MultiRect
                } else if telemetry.get_upload_bytes() > 0 {
                    UploadStrategy::FullFrame
                } else {
                    UploadStrategy::None
                }
            }
        };
        self.set_present_outcome(outcome);
        self.set_cpu_mirror_active(telemetry.get_cpu_mirror_active());
        self.set_texture_upload_bytes(telemetry.get_upload_bytes());
        self.set_upload_strategy(strategy);
        self.set_present_failures(telemetry.get_failed_frames());
        self.set_present_timing_source(PresentTimingSource::SubmissionProxy);
        self.set_actual_presented_new_frames(ObservableMetric::Proxy(
            telemetry.get_submitted_frames(),
        ));
    }

    /// Ingests macOS direct Metal drawable or `CGImage` software fallback telemetry truthfully into this unified snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable unified metrics snapshot.
    /// - `&MacOsPresentTelemetry` - macOS presentation telemetry record.
    #[cfg(target_os = "macos")]
    pub fn apply_macos_telemetry(&mut self, telemetry: &MacOsPresentTelemetry) {
        let timing_src: PresentTimingSource = match telemetry.get_timing_source() {
            MacOsPresentTimingSource::CompositorMeasured => PresentTimingSource::CompositorMeasured,
            MacOsPresentTimingSource::SubmissionProxy => PresentTimingSource::SubmissionProxy,
            MacOsPresentTimingSource::Unobservable => PresentTimingSource::Unobservable,
        };
        let strategy: UploadStrategy = match telemetry.get_path() {
            MacOsPresentationPath::GpuDirect => UploadStrategy::DirectGpu,
            MacOsPresentationPath::SoftwareCgImage => {
                if telemetry.get_upload_bytes() > 0 {
                    UploadStrategy::FullFrame
                } else {
                    UploadStrategy::None
                }
            }
        };
        let total_frames: u64 = telemetry
            .get_direct_gpu_frames()
            .saturating_add(telemetry.get_software_fallback_frames());
        self.set_cpu_mirror_active(telemetry.get_cpu_mirror_active());
        self.set_upload_strategy(strategy);
        self.set_texture_upload_bytes(telemetry.get_upload_bytes());
        self.set_present_timing_source(timing_src);
        self.set_present_failures(telemetry.get_failed_frames());
        if timing_src == PresentTimingSource::CompositorMeasured {
            self.set_actual_presented_new_frames(ObservableMetric::Measured(total_frames));
        } else if timing_src == PresentTimingSource::SubmissionProxy {
            self.set_actual_presented_new_frames(ObservableMetric::Proxy(total_frames));
        }
        let gpu_ns: u64 = telemetry.get_gpu_exec_ns();
        if gpu_ns > 0 {
            self.set_gpu_exec_ms(ObservableMetric::Measured((gpu_ns as f64) / 1_000_000.0));
        }
        if telemetry.get_failed_frames() > 0 {
            self.set_present_outcome(SurfacePresentOutcome::Failed);
        } else if total_frames > 0 {
            self.set_present_outcome(SurfacePresentOutcome::Submitted);
        }
    }

    /// Ingests Windows DXGI direct swapchain or GDI software fallback telemetry truthfully into this unified snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable unified metrics snapshot.
    /// - `&WindowsPresentTelemetry` - Windows presentation telemetry record.
    #[cfg(target_os = "windows")]
    pub fn apply_windows_telemetry(&mut self, telemetry: &WindowsPresentTelemetry) {
        let timing_src: PresentTimingSource = match telemetry.get_timing_source() {
            WindowsPresentTimingSource::DxgiFrameStatistics => {
                PresentTimingSource::CompositorMeasured
            }
            WindowsPresentTimingSource::SubmissionProxy => PresentTimingSource::SubmissionProxy,
            WindowsPresentTimingSource::Unobservable => PresentTimingSource::Unobservable,
        };
        let strategy: UploadStrategy = match telemetry.get_path() {
            WindowsPresentationPath::GpuDirect => UploadStrategy::DirectGpu,
            WindowsPresentationPath::SoftwareGdi => {
                if telemetry.get_dirty_rect_count() > 1 {
                    UploadStrategy::MultiRect
                } else if telemetry.get_upload_bytes() > 0 {
                    UploadStrategy::FullFrame
                } else {
                    UploadStrategy::None
                }
            }
        };
        let total_frames: u64 = telemetry
            .get_direct_gpu_frames()
            .saturating_add(telemetry.get_software_fallback_frames());
        self.set_cpu_mirror_active(telemetry.get_cpu_mirror_active());
        self.set_upload_strategy(strategy);
        self.set_texture_upload_bytes(telemetry.get_upload_bytes());
        self.set_present_timing_source(timing_src);
        self.set_present_failures(telemetry.get_failed_frames());
        if timing_src == PresentTimingSource::CompositorMeasured {
            self.set_actual_presented_new_frames(ObservableMetric::Measured(total_frames));
        } else if timing_src == PresentTimingSource::SubmissionProxy {
            self.set_actual_presented_new_frames(ObservableMetric::Proxy(total_frames));
        }
        if telemetry.get_failed_frames() > 0 {
            self.set_present_outcome(SurfacePresentOutcome::Failed);
        } else if total_frames > 0 {
            self.set_present_outcome(SurfacePresentOutcome::Submitted);
        }
    }

    /// Ingests browser WebGL2/WebGPU/Canvas2D telemetry truthfully into this unified snapshot (rAF always remains `SubmissionProxy`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable unified metrics snapshot.
    /// - `&WebPresentTelemetry` - Browser presentation telemetry record.
    #[cfg(target_arch = "wasm32")]
    pub fn apply_web_telemetry(&mut self, telemetry: &WebPresentTelemetry) {
        let timing_src: PresentTimingSource = match telemetry.get_present_timing_source() {
            WebPresentTimingSource::SubmissionProxy => PresentTimingSource::SubmissionProxy,
            WebPresentTimingSource::Unobservable => PresentTimingSource::Unobservable,
        };
        let strategy: UploadStrategy = match telemetry.get_mode() {
            WebPresentationMode::GpuDirect => UploadStrategy::DirectGpu,
            WebPresentationMode::GpuUpload => UploadStrategy::MultiRect,
            WebPresentationMode::Software => UploadStrategy::FullFrame,
        };
        self.set_cpu_mirror_active(telemetry.get_cpu_mirror_active());
        self.set_upload_strategy(strategy);
        self.set_texture_upload_bytes(telemetry.get_upload_bytes());
        self.set_present_timing_source(timing_src);
        self.set_frame_callback_count(telemetry.get_raf_callback_count());
        self.set_actual_presented_new_frames(ObservableMetric::Proxy(
            telemetry.get_raf_callback_count(),
        ));
        self.set_present_outcome(SurfacePresentOutcome::Submitted);
    }

    /// Ingests non-GPU, non-Hz TUI/CLI telemetry truthfully into this unified snapshot without applying screen refresh Hz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable unified metrics snapshot.
    /// - `&TerminalNonGpuTelemetry` - Terminal cell-diff and batched-write telemetry record.
    pub fn apply_terminal_telemetry(&mut self, telemetry: &TerminalNonGpuTelemetry) {
        self.set_display_mode_hz(ObservableMetric::Unobservable(UNOBSERVABLE_TERMINAL_NON_HZ));
        self.set_present_timing_source(PresentTimingSource::Unobservable);
        self.set_cpu_mirror_active(false);
        self.set_upload_strategy(UploadStrategy::None);
        self.set_texture_upload_bytes(0);
        self.set_gpu_exec_ms(ObservableMetric::Unobservable(UNOBSERVABLE_TERMINAL_NON_HZ));
        self.set_gpu_wait_ms(ObservableMetric::Unobservable(UNOBSERVABLE_TERMINAL_NON_HZ));
        if let Some(i2o_ms) = telemetry.input_to_output_ms() {
            self.set_input_to_present_latency_ms(ObservableMetric::Measured(i2o_ms));
        }
        let outcome: SurfacePresentOutcome = if telemetry.get_unchanged_frame_skipped() {
            SurfacePresentOutcome::SkippedUnchanged
        } else {
            SurfacePresentOutcome::Submitted
        };
        self.set_present_outcome(outcome);
    }
}
