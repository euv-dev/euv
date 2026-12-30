use super::*;

/// Declarative JSON-serializable end-to-end UI automation test script.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct UiTestScript {
    /// Human-readable test suite or scenario name.
    pub(crate) name: String,
    /// Ordered sequence of actions and assertions to execute.
    pub(crate) steps: Vec<UiTestStep>,
}

/// Execution telemetry and pass/fail result for a single `UiTestStep`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct UiStepResult {
    /// Zero-based step index inside the script.
    #[get(type(copy))]
    pub(crate) step_index: usize,
    /// Step label summary.
    pub(crate) label: String,
    /// Whether the step succeeded.
    #[get(type(copy))]
    pub(crate) passed: bool,
    /// Elapsed wall time in microseconds.
    #[get(type(copy))]
    pub(crate) elapsed_us: u64,
    /// Optional diagnostic failure message.
    #[get(skip)]
    pub(crate) error: Option<String>,
}

/// Aggregated UI automation test run report.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct UiTestReport {
    /// Script name.
    pub(crate) name: String,
    /// Overall pass flag (`true` iff all steps passed).
    #[get(type(copy))]
    pub(crate) passed: bool,
    /// Number of steps that passed.
    #[get(type(copy))]
    pub(crate) passed_steps: usize,
    /// Number of steps that failed.
    #[get(type(copy))]
    pub(crate) failed_steps: usize,
    /// Per-step detailed execution results.
    pub(crate) results: Vec<UiStepResult>,
    /// Final detected layout anomalies after completing the script.
    pub(crate) final_anomalies: Vec<AiLayoutAnomaly>,
}

/// Structured outcome of a realistic multi-frame pointer click capturing actionability, press-hold stability, and post-release hit telemetry.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ClickAuditResult {
    /// Logical X coordinate clicked.
    #[get(type(copy))]
    pub(crate) x: f32,
    /// Logical Y coordinate clicked.
    #[get(type(copy))]
    pub(crate) y: f32,
    /// Number of frames held between `PointerDown` and `PointerUp`.
    #[get(type(copy))]
    pub(crate) hold_frames: usize,
    /// Topmost hit-tested node index immediately after `PointerMove` + `step_frame`.
    #[get(skip)]
    pub(crate) hover_hit_node: Option<u32>,
    /// Topmost hit-tested node index after `PointerDown` + `hold_frames` frames.
    #[get(skip)]
    pub(crate) hold_hit_node: Option<u32>,
    /// Topmost hit-tested node index after `PointerUp` + 2 settle frames.
    #[get(skip)]
    pub(crate) post_release_hit_node: Option<u32>,
    /// Whether the target passed pre-press actionability verification.
    #[get(type(copy))]
    pub(crate) actionable_before_down: bool,
    /// Whether the hit target remained stable without occlusion drift throughout the press-hold frames.
    #[get(type(copy))]
    pub(crate) stable_during_hold: bool,
    /// True when an unrelated node occluded the target before press or during hold.
    #[get(type(copy))]
    pub(crate) occluded: bool,
    /// Stable pre-click actionability status code (`"OK"`, `"OCCLUDED"`, `"DISABLED"`, `"LOCATOR_NOT_FOUND"`, etc.).
    pub(crate) actionability_code: String,
    /// Human- and AI-readable diagnostic summary of the click lifecycle.
    pub(crate) detail: String,
}

/// High-level UI automation driver operating directly over a live `euv::App` instance.
#[derive(CustomDebug)]
pub struct UiAutomator<'a> {
    /// Mutable reference to the application runtime under test.
    #[debug(skip)]
    pub(crate) app: &'a mut App,
}
