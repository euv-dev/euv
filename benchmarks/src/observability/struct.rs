use super::*;

/// Target host and rendering backend description inside `ObservabilityReportV1`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct ObservabilityTarget {
    /// Canonical target platform enum.
    #[get(type(copy))]
    pub(crate) platform: ObservabilityPlatform,
    /// Host operating system name and version.
    pub(crate) os: String,
    /// Physical device, emulator, or headless host descriptor.
    pub(crate) device: String,
    /// Active graphics/rendering backend identifier.
    pub(crate) backend: String,
    /// Active runtime execution mode label.
    pub(crate) mode: String,
    /// Optional execution fidelity kind (`real_device`, `headless`, `pty`, etc.).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) execution_kind: Option<ObservabilityExecutionKind>,
}

/// Build identity metadata inside `ObservabilityReportV1`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct ObservabilityBuild {
    /// Git commit SHA or worktree label.
    pub(crate) commit: String,
    /// Cargo or platform build profile (`release`, `debug`, `profile`).
    pub(crate) profile: String,
    /// Optional crate or application semantic version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) version: Option<String>,
}

/// Profiler or harness tool entry recorded inside `ObservabilityReportV1::tools`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct ObservabilityTool {
    /// Tool or crate name.
    pub(crate) name: String,
    /// Tool version string.
    pub(crate) version: String,
    /// Measurement scopes provided by this tool.
    pub(crate) scope: String,
}

/// Executed workload fixture metadata inside `ObservabilityReportV1`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct ObservabilityWorkload {
    /// Canonical workload fixture identifier.
    pub(crate) fixture: String,
    /// Number of measured cycles or iterations executed.
    #[get(type(copy))]
    pub(crate) cycles: u64,
    /// Checkpoint phase label (e.g. `"post_drain"`).
    pub(crate) checkpoint: String,
    /// Optional warmup cycles discarded before sampling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) warmup_cycles: Option<u64>,
    /// Optional drain grace period in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) grace_period_ms: Option<u64>,
}

/// Explicit scope coverage record inside `ObservabilityReportV1::coverage`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct ObservabilityCoverage {
    /// Scope name (e.g. `"frame_interaction"`, `"layout_render_cache"`, `"gpu_resources"`).
    pub(crate) scope: String,
    /// Whether this scope is required for a `pass` verdict.
    #[get(type(copy))]
    pub(crate) required: bool,
    /// Coverage state (`measured`, `missing`, `unsupported`, `not_applicable`).
    #[get(type(copy))]
    pub(crate) status: ObservabilityCoverageStatus,
    /// Optional diagnostic reason (serialized as `null` when absent).
    #[get(skip)]
    pub(crate) reason: Option<String>,
}

/// Budget threshold definition attached to an `ObservabilityMetric`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct ObservabilityThreshold {
    /// Evaluation rule (`max`, `min`, `max_slope_per_cycle`, etc.).
    #[get(type(copy))]
    pub(crate) rule: ObservabilityThresholdRule,
    /// Threshold numeric limit (or `None` when informational).
    #[get(skip)]
    pub(crate) value: Option<f64>,
    /// Unit string matching the parent metric's unit.
    pub(crate) unit: String,
    /// Version tag identifying the active performance budget contract.
    pub(crate) budget_version: String,
}

/// Single unified metric entry conforming to `schemas/report-v1.schema.json` and `metrics/catalog-v1.json`.
#[derive(Clone, Debug, Deserialize, Getter, PartialEq, Serialize)]
pub struct ObservabilityMetric {
    /// Canonical catalog metric identifier (e.g. `"frame.interval_ms"`).
    pub(crate) id: String,
    /// Owning coverage scope name.
    pub(crate) scope: String,
    /// Canonical unit enum.
    #[get(type(copy))]
    pub(crate) unit: ObservabilityUnit,
    /// Measurement availability state (`measured`, `proxy`, `unobservable`, `unmeasured`, etc.).
    #[get(type(copy))]
    pub(crate) status: ObservabilityMetricStatus,
    /// Optional presentation timing source (`compositor_measured`, `submission_proxy`, `unobservable`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) timing_source: Option<String>,
    /// Optional upload strategy classification (`direct_gpu`, `multi_rect`, `merged_bbox`, `full_frame`, `none`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) upload_strategy: Option<String>,
    /// Sampling window description.
    pub(crate) window: String,
    /// Summary statistic tag (`p95`, `total`, `live_count`, etc.).
    #[get(type(copy))]
    pub(crate) statistic: ObservabilityStatistic,
    /// Scalar measurement value for common metrics (`None` serializes explicitly as `null` when unobservable).
    #[serde(default)]
    #[get(skip)]
    pub(crate) value: Option<f64>,
    /// Post-warmup baseline value for leak/lifecycle metrics.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) baseline: Option<f64>,
    /// Post-drain value for leak/lifecycle metrics.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) after_drain: Option<f64>,
    /// Linear slope per cycle for leak/lifecycle metrics.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) slope_per_cycle: Option<f64>,
    /// Optional sample count collected during the window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) samples: Option<u64>,
    /// Optional metric producer source identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) source: Option<String>,
    /// Optional clock source label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) clock: Option<String>,
    /// Optional sampling frequency in Hertz.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) sample_rate_hz: Option<f64>,
    /// Optional unavailability diagnostic reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) reason: Option<String>,
    /// Evidence identifiers linking into `ObservabilityReportV1::evidence`.
    pub(crate) evidence_refs: Vec<String>,
    /// Optional budget threshold (always serialized, `null` when informational).
    #[get(skip)]
    pub(crate) threshold: Option<ObservabilityThreshold>,
}

/// Attributed leak or budget violation finding inside `ObservabilityReportV1::findings`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct ObservabilityFinding {
    /// Classification (`expected_retained`, `unexpected_leak`, `budget_violation`, `unattributed_growth`).
    #[get(type(copy))]
    pub(crate) classification: ObservabilityFindingClass,
    /// Responsible subsystem or owner path (serialized as `null` when unattributed).
    #[get(skip)]
    pub(crate) owner: Option<String>,
    /// Optional human-readable finding summary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) summary: Option<String>,
    /// Evidence identifiers backing this finding.
    pub(crate) evidence_refs: Vec<String>,
}

/// Artifact evidence entry referenced by metrics and findings.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct ObservabilityEvidence {
    /// Stable evidence identifier referenced by `evidence_refs`.
    pub(crate) id: String,
    /// Relative path or URI of the evidence artifact.
    pub(crate) artifact: String,
    /// Optional SHA-256 hex digest of the artifact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) sha256: Option<String>,
    /// Whether sensitive tokens/credentials were redacted from the artifact.
    #[get(type(copy))]
    pub(crate) redacted: bool,
    /// Optional human-readable artifact description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) description: Option<String>,
}

/// Complete schema-v1 cross-platform performance and leak observability report.
#[derive(Clone, Debug, Deserialize, Getter, PartialEq, Serialize)]
pub struct ObservabilityReportV1 {
    /// Fixed schema version (`"1.0"`).
    pub(crate) schema_version: String,
    /// Target platform, OS, device, backend, and execution mode.
    pub(crate) target: ObservabilityTarget,
    /// Build commit, profile, and version metadata.
    pub(crate) build: ObservabilityBuild,
    /// Active measurement tools and scopes.
    pub(crate) tools: Vec<ObservabilityTool>,
    /// Executed workload fixture metadata.
    pub(crate) workload: ObservabilityWorkload,
    /// Overall four-state verdict (`pass`, `fail`, `inconclusive`, `unsupported`).
    #[get(type(copy))]
    pub(crate) status: ObservabilityStatus,
    /// Per-scope coverage matrix.
    pub(crate) coverage: Vec<ObservabilityCoverage>,
    /// Collected common and leak metrics.
    pub(crate) metrics: Vec<ObservabilityMetric>,
    /// Attributed findings (retained caches, confirmed leaks, or budget breaches).
    pub(crate) findings: Vec<ObservabilityFinding>,
    /// Referenced artifact evidence descriptors.
    pub(crate) evidence: Vec<ObservabilityEvidence>,
    /// Optional adaptive render router telemetry snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) adaptive_router: Option<AdaptiveRouterSnapshot>,
}
