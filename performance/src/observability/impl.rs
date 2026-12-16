use super::*;

/// Inherent implementation of [`ObservabilityCoverage`].
impl ObservabilityCoverage {
    /// Returns the optional diagnostic reason explaining missing/unsupported coverage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Coverage item reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Reason text when present.
    #[must_use]
    pub fn reason_value(&self) -> Option<&str> {
        let Self { reason, .. } = self;
        reason.as_deref()
    }
}

/// Inherent implementation of [`ObservabilityMetric`].
impl ObservabilityMetric {
    /// Creates a measured common scalar metric conforming to `schemas/report-v1.schema.json`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical catalog metric ID.
    /// - `&str` - Coverage scope name.
    /// - `ObservabilityUnit` - Canonical metric unit.
    /// - `&str` - Sampling window label.
    /// - `ObservabilityStatistic` - Summary statistic tag.
    /// - `f64` - Measured scalar value.
    ///
    /// # Returns
    ///
    /// - `Self` - Measured common metric entry.
    #[must_use]
    pub fn measured_common(
        id: &str,
        scope: &str,
        unit: ObservabilityUnit,
        window: &str,
        statistic: ObservabilityStatistic,
        value: f64,
    ) -> Self {
        Self {
            id: id.to_string(),
            scope: scope.to_string(),
            unit,
            status: ObservabilityMetricStatus::Measured,
            timing_source: None,
            upload_strategy: None,
            window: window.to_string(),
            statistic,
            value: Some(value),
            baseline: None,
            after_drain: None,
            slope_per_cycle: None,
            samples: None,
            source: Some(OBS_SOURCE_EUV_PERF.to_string()),
            clock: Some(OBS_CLOCK_MONOTONIC.to_string()),
            sample_rate_hz: None,
            reason: None,
            evidence_refs: Vec::new(),
            threshold: None,
        }
    }

    /// Creates a measured leak/lifecycle metric carrying explicit `baseline`, `after_drain`, and `slope_per_cycle`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical catalog leak metric ID.
    /// - `&str` - Coverage scope name.
    /// - `ObservabilityUnit` - Canonical metric unit.
    /// - `&str` - Sampling window label.
    /// - `f64` - Post-warmup baseline value.
    /// - `f64` - Post-drain value.
    /// - `f64` - Linear slope per lifecycle cycle.
    ///
    /// # Returns
    ///
    /// - `Self` - Measured leak metric entry.
    #[must_use]
    pub fn measured_leak(
        id: &str,
        scope: &str,
        unit: ObservabilityUnit,
        window: &str,
        baseline: f64,
        after_drain: f64,
        slope_per_cycle: f64,
    ) -> Self {
        Self {
            id: id.to_string(),
            scope: scope.to_string(),
            unit,
            status: ObservabilityMetricStatus::Measured,
            timing_source: None,
            upload_strategy: None,
            window: window.to_string(),
            statistic: ObservabilityStatistic::LiveCount,
            value: None,
            baseline: Some(baseline),
            after_drain: Some(after_drain),
            slope_per_cycle: Some(slope_per_cycle),
            samples: None,
            source: Some(OBS_SOURCE_REACTIVE_ARENA.to_string()),
            clock: Some(OBS_CLOCK_MONOTONIC.to_string()),
            sample_rate_hz: None,
            reason: None,
            evidence_refs: Vec::new(),
            threshold: None,
        }
    }

    /// Creates a proxy common scalar metric explicitly marked `status = "proxy"` and `timing_source = "submission_proxy"`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical catalog metric ID.
    /// - `&str` - Coverage scope name.
    /// - `ObservabilityUnit` - Canonical metric unit.
    /// - `&str` - Sampling window label.
    /// - `ObservabilityStatistic` - Summary statistic tag.
    /// - `f64` - Proxy scalar value.
    ///
    /// # Returns
    ///
    /// - `Self` - Proxy common metric entry.
    #[must_use]
    pub fn proxy_common(
        id: &str,
        scope: &str,
        unit: ObservabilityUnit,
        window: &str,
        statistic: ObservabilityStatistic,
        value: f64,
    ) -> Self {
        Self {
            id: id.to_string(),
            scope: scope.to_string(),
            unit,
            status: ObservabilityMetricStatus::Proxy,
            timing_source: Some(OBS_TIMING_SOURCE_SUBMISSION_PROXY.to_string()),
            upload_strategy: None,
            window: window.to_string(),
            statistic,
            value: Some(value),
            baseline: None,
            after_drain: None,
            slope_per_cycle: None,
            samples: None,
            source: Some(OBS_SOURCE_EUV_PERF.to_string()),
            clock: Some(OBS_CLOCK_MONOTONIC.to_string()),
            sample_rate_hz: None,
            reason: None,
            evidence_refs: Vec::new(),
            threshold: None,
        }
    }

    /// Creates an explicitly unobservable metric with `value = None` (`null` in JSON) and a required diagnostic reason (never faking zero).
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical catalog metric ID.
    /// - `&str` - Coverage scope name.
    /// - `ObservabilityUnit` - Canonical metric unit.
    /// - `&str` - Sampling window label.
    /// - `ObservabilityStatistic` - Summary statistic tag.
    /// - `&str` - Non-empty reason explaining why the metric is unobservable.
    ///
    /// # Returns
    ///
    /// - `Self` - Truthful unobservable metric entry.
    #[must_use]
    pub fn unobservable(
        id: &str,
        scope: &str,
        unit: ObservabilityUnit,
        window: &str,
        statistic: ObservabilityStatistic,
        reason: &str,
    ) -> Self {
        Self {
            id: id.to_string(),
            scope: scope.to_string(),
            unit,
            status: ObservabilityMetricStatus::Unobservable,
            timing_source: Some(OBS_TIMING_SOURCE_UNOBSERVABLE.to_string()),
            upload_strategy: None,
            window: window.to_string(),
            statistic,
            value: None,
            baseline: None,
            after_drain: None,
            slope_per_cycle: None,
            samples: None,
            source: Some(OBS_SOURCE_EUV_PERF.to_string()),
            clock: None,
            sample_rate_hz: None,
            reason: Some(reason.to_string()),
            evidence_refs: Vec::new(),
            threshold: None,
        }
    }

    /// Attaches an explicit presentation timing source tag to this metric entry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Metric builder.
    /// - `&str` - Timing source label (`compositor_measured`, `submission_proxy`, or `unobservable`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metric entry.
    #[must_use]
    pub fn with_timing_source(mut self, source: &str) -> Self {
        let Self {
            timing_source: slot,
            ..
        } = &mut self;
        *slot = Some(source.to_string());
        self
    }

    /// Attaches an explicit upload strategy tag to this metric entry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Metric builder.
    /// - `&str` - Upload strategy label (`direct_gpu`, `multi_rect`, `merged_bbox`, `full_frame`, or `none`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metric entry.
    #[must_use]
    pub fn with_upload_strategy(mut self, strategy: &str) -> Self {
        let Self {
            upload_strategy: slot,
            ..
        } = &mut self;
        *slot = Some(strategy.to_string());
        self
    }

    /// Returns the optional timing source provenance label.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Timing source label when set.
    #[must_use]
    pub fn timing_source_value(&self) -> Option<&str> {
        let Self { timing_source, .. } = self;
        timing_source.as_deref()
    }

    /// Returns the optional diagnostic reason explaining why this metric is unobservable or unmeasured.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Reason text when present.
    #[must_use]
    pub fn reason_value(&self) -> Option<&str> {
        let Self { reason, .. } = self;
        reason.as_deref()
    }

    /// Attaches a sample count to this metric entry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Metric builder.
    /// - `u64` - Sample count collected during the window.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metric entry.
    #[must_use]
    pub fn with_samples(mut self, samples: u64) -> Self {
        let Self { samples: slot, .. } = &mut self;
        *slot = Some(samples);
        self
    }

    /// Attaches a budget threshold to this metric entry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Metric builder.
    /// - `ObservabilityThreshold` - Budget threshold contract.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metric entry.
    #[must_use]
    pub fn with_threshold(mut self, threshold: ObservabilityThreshold) -> Self {
        let Self {
            threshold: slot, ..
        } = &mut self;
        *slot = Some(threshold);
        self
    }

    /// Attaches linked evidence identifiers to this metric entry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Metric builder.
    /// - `Vec<String>` - Evidence reference IDs.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metric entry.
    #[must_use]
    pub fn with_evidence_refs(mut self, refs: Vec<String>) -> Self {
        let Self { evidence_refs, .. } = &mut self;
        *evidence_refs = refs;
        self
    }

    /// Returns the measured scalar value when present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Scalar value.
    #[must_use]
    pub fn scalar_value(&self) -> Option<f64> {
        let Self { value, .. } = *self;
        value
    }

    /// Returns the baseline leak measurement when present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Baseline value.
    #[must_use]
    pub fn baseline_value(&self) -> Option<f64> {
        let Self { baseline, .. } = *self;
        baseline
    }

    /// Returns the post-drain leak measurement when present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Post-drain value.
    #[must_use]
    pub fn after_drain_value(&self) -> Option<f64> {
        let Self { after_drain, .. } = *self;
        after_drain
    }

    /// Returns the per-cycle leak slope when present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Slope per cycle.
    #[must_use]
    pub fn slope_per_cycle_value(&self) -> Option<f64> {
        let Self {
            slope_per_cycle, ..
        } = *self;
        slope_per_cycle
    }

    /// Returns `true` if any numeric sample field (`value`, `baseline`, `after_drain`, `slope_per_cycle`) is populated.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether numeric measurements are present.
    #[must_use]
    pub fn has_any_numeric_value(&self) -> bool {
        let Self {
            value,
            baseline,
            after_drain,
            slope_per_cycle,
            ..
        } = *self;
        value.is_some() || baseline.is_some() || after_drain.is_some() || slope_per_cycle.is_some()
    }
}

/// Inherent implementation of [`ObservabilityReportV1`].
impl ObservabilityReportV1 {
    /// Returns the optional adaptive render router snapshot attached to this report.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    ///
    /// # Returns
    ///
    /// - `Option<AdaptiveRouterSnapshot>` - Attached adaptive router snapshot if present.
    #[must_use]
    pub fn adaptive_router_snapshot(&self) -> Option<AdaptiveRouterSnapshot> {
        let Self {
            adaptive_router, ..
        } = *self;
        adaptive_router
    }

    /// Emits a v1 observability report from a completed `StressMatrixReport`.
    ///
    /// # Arguments
    ///
    /// - `&StressMatrixReport` - Completed stress-matrix report.
    /// - `&str` - Git commit SHA label.
    /// - `&str` - Build profile label.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated v1 observability report.
    #[must_use]
    pub fn from_stress_matrix(report: &StressMatrixReport, commit: &str, profile: &str) -> Self {
        emit_stress_observability_report(report, commit, profile)
    }

    /// Emits a v1 observability report from an adaptive frame metrics snapshot.
    ///
    /// # Arguments
    ///
    /// - `&AdaptiveFrameMetrics` - Measured adaptive render metrics.
    /// - `ObservabilityPlatform` - Target platform enum.
    /// - `(&str, &str, &str, &str)` - Target label tuple.
    /// - `(&str, &str)` - Build label tuple `(commit, profile)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated v1 observability report.
    #[must_use]
    pub fn from_adaptive_metrics(
        metrics: &AdaptiveFrameMetrics,
        platform: ObservabilityPlatform,
        target_labels: (&str, &str, &str, &str),
        build_labels: (&str, &str),
    ) -> Self {
        emit_adaptive_observability_report(metrics, platform, target_labels, build_labels)
    }

    /// Validates this observability report against all v1 schema and semantic invariants.
    ///
    /// # Returns
    ///
    /// - `Result<(), Vec<String>>` - `Ok(())` when valid or a list of violation messages.
    pub fn validate(&self) -> Result<(), Vec<String>> {
        validate_observability_report(self)
    }

    /// Serializes this observability report into JSON.
    ///
    /// # Returns
    ///
    /// - `String` - JSON representation of this report.
    #[must_use]
    pub fn to_json(&self) -> String {
        observability_report_to_json(self)
    }
}
