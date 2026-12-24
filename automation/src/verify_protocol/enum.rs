use super::*;

/// Strictly typed measurement envelope making fabricated zeros for unobservable metrics architecturally impossible.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum MeasuredValue<ValueType> {
    /// Metric was genuinely measured by a live probe or instrument.
    Measured {
        /// Real observed metric value.
        value: ValueType,
    },
    /// Metric could not be observed in the current execution environment; carries an explicit reason and zero fake numbers.
    Unobservable {
        /// Human- and machine-readable reason why this metric is unobservable.
        reason: String,
    },
}

/// Overall pass/fail verdict emitted by `EuvVerifyProtocol v1`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifyVerdict {
    /// Every required suite executed cleanly and passed all baseline and invariant thresholds.
    Pass,
    /// One or more suites or baseline invariants failed.
    #[default]
    Fail,
}

/// Execution outcome for an individual verification suite.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifySuiteStatus {
    /// Suite executed and passed every invariant.
    Pass,
    /// Suite executed and recorded one or more violations or regressions.
    Fail,
    /// Suite was intentionally skipped by a targeted `suite_filter`.
    #[default]
    Skipped,
}

/// Suite selector accepted by `euv verify --suite` and `/euv/verify-protocol`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifySuiteFilter {
    /// Run all four verification suites (UI, interaction, performance, visual + 3D).
    #[default]
    All,
    /// Run UI consistency and 34-theme contrast checks only.
    Ui,
    /// Run interaction logic, scroll, WebView, portal, and 3D simulation checks only.
    Interaction,
    /// Run latency, TTFF, steady-state allocation, and idle settle checks only.
    Perf,
    /// Run HiDPI sharpness, contrast floor, 3D temporal anti-flicker, and SSIM/PSNR checks only.
    Visual,
    /// Run 3D-specific boost, NPC traffic, and 3D temporal anti-flicker checks only.
    #[serde(rename = "3d")]
    ThreeD,
    /// Run dynamic UI sandbox policy, observability telemetry HUD, and UI consistency checks.
    DynamicUi,
}

/// Execution environment classifying whether probes ran in-process headless CPU or against a live bridge host.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifyExecutionMode {
    /// Deterministic in-process CPU/software verification run.
    #[default]
    HeadlessCpu,
    /// Live native/simulator/browser host queried through `DevAutomationBridge`.
    LiveBridge,
}

/// Severity classification attached to each `VerifyFailure` record.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifySeverity {
    /// Blocking verification error forcing `verdict = "fail"`.
    #[default]
    Error,
    /// Non-blocking diagnostic warning.
    Warning,
}
