use super::*;

/// Injectable deterministic monotonic clock (in milliseconds) enabling exact timeout testing in headless E2E runs.
#[derive(Clone, Debug, Default)]
pub struct UiE2eVirtualClock {
    /// Shared monotonic millisecond counter.
    pub(crate) now_ms: Arc<AtomicU64>,
}

/// Fixture isolation, seed, reset, and cleanup metadata embedded in a `UiE2eFlowV1`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct UiE2eFixtureMeta {
    /// Fixture catalog identifier (e.g. `"fake-account-and-orders"`).
    pub(crate) name: String,
    /// Fixture schema revision.
    #[get(type(copy))]
    pub(crate) revision: u32,
    /// Deterministic PRNG/data seed.
    #[get(type(copy))]
    pub(crate) seed: u64,
    /// Reset policy (e.g. `"before_each"`).
    pub(crate) reset: String,
    /// Cleanup policy (e.g. `"after_each"`).
    pub(crate) cleanup: String,
}

/// Target execution environment metadata stored inside a `UiE2eFlowV1`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct UiE2eTargetV1 {
    /// Application entry name (e.g. `"showcase"`).
    pub(crate) entry: String,
    /// Target UI adapter identifier (e.g. `"headless"`, `"native-window"`, `"web"`).
    pub(crate) adapter: String,
    /// Logical viewport width in points.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Logical viewport height in points.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Display scale factor (`dpr`).
    #[get(type(copy))]
    pub(crate) dpr: f32,
}

/// Explicit approved retirement record required before a flow may be classified as `UiE2eVerdict::Retired`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct UiE2eRetirementRecord {
    /// Reviewer or change-approval authority that approved feature retirement.
    pub(crate) approved_by: String,
    /// Application build or release version in which the feature was retired.
    pub(crate) effective_build: String,
    /// Human-readable reason explaining the retirement.
    pub(crate) reason: String,
    /// Optional replacement E2E flow identifier covering successor functionality.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) replacement_flow_id: Option<String>,
}

/// Single versioned step inside a `UiE2eFlowV1` with explicit step ID and bounded timeout.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct UiE2eStepV1 {
    /// Stable unique step identifier within the flow.
    pub(crate) id: String,
    /// Declarative `do`, `wait`, or `assert` operation.
    pub(crate) operation: UiE2eStepOp,
    /// Bounded step timeout in milliseconds (`1..=UI_E2E_MAX_TIMEOUT_MS`).
    #[get(type(copy))]
    pub(crate) timeout_ms: u64,
}

/// Versioned `euv.ui-e2e.v1` executable UI E2E flow shared across manual recording, AI runs, CLI, and CI.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct UiE2eFlowV1 {
    /// Protocol schema version (`"euv.ui-e2e.v1"`).
    pub(crate) schema: String,
    /// Stable flow identifier (e.g. `"login-to-orders"`).
    pub(crate) id: String,
    /// Monotonic flow revision number.
    #[get(type(copy))]
    pub(crate) revision: u32,
    /// Target viewport and adapter specification.
    pub(crate) target: UiE2eTargetV1,
    /// Optional deterministic fixture seed and reset/cleanup contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) fixture: Option<UiE2eFixtureMeta>,
    /// Ordered sequence of `do`, `wait`, and `assert` steps.
    pub(crate) steps: Vec<UiE2eStepV1>,
    /// Optional explicit retirement approval record (must be complete for `Retired` classification).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) retirement: Option<UiE2eRetirementRecord>,
}

/// Same-frame artifact evidence references linked to a `UiE2eStepResultV1` and rendered in HTML reports.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct UiE2eStepEvidence {
    /// Relative path to same-frame redacted screenshot artifact (e.g. `"artifacts/frame-12.png"`).
    pub(crate) screenshot: String,
    /// Relative path to same-frame serialized layout tree artifact.
    pub(crate) layout: String,
    /// Relative path to JSONL step event log artifact.
    pub(crate) events: String,
    /// Optional deterministic FNV-1a digest of the redacted RGBA8 framebuffer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) rgba_fnv1a: Option<u64>,
    /// Capture source label (`"software_buffer"`, `"gpu_readback"`, `"os_window"`, or `"unsynced"`).
    pub(crate) capture_source: String,
    /// Whether screenshot and layout tree were verified synchronized on the same frame.
    #[get(type(copy))]
    pub(crate) synced: bool,
    /// Count of sensitive regions masked out in this step's evidence.
    #[get(type(copy))]
    pub(crate) redacted_regions: usize,
}

/// Structured execution event appended to `UiE2eResultV1::event_log`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct UiE2eEventLogEntry {
    /// Step identifier.
    pub(crate) step_id: String,
    /// Captured frame identifier.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Captured scene revision.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Elapsed millisecond timestamp since run start.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Summary of the step operation.
    pub(crate) action: String,
    /// Outcome (`"passed"` or error code).
    pub(crate) outcome: String,
}

/// Environment and honesty metadata embedded in `UiE2eResultV1`.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct UiE2eEnvironmentMeta {
    /// Target platform classification.
    #[get(type(copy))]
    pub(crate) platform: UiE2ePlatform,
    /// Active adapter name.
    pub(crate) adapter: String,
    /// Honest execution fidelity (`HeadlessSimulated` vs `RealWindowInput`, etc.).
    #[get(type(copy))]
    pub(crate) execution_mode: UiE2eExecutionMode,
    /// Logical viewport width.
    #[get(type(copy))]
    pub(crate) viewport_width: u32,
    /// Logical viewport height.
    #[get(type(copy))]
    pub(crate) viewport_height: u32,
    /// Display scale factor (`dpr`).
    #[get(type(copy))]
    pub(crate) dpr: f32,
    /// True only when executed on a real physical device / real OS window host.
    #[get(type(copy))]
    pub(crate) is_real_device: bool,
}

/// Per-step execution result recorded into `UiE2eResultV1`, including `NotRun` for skipped trailing steps.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct UiE2eStepResultV1 {
    /// Step identifier matching `UiE2eStepV1::id`.
    pub(crate) id: String,
    /// Step execution outcome (`Passed`, `Failed`, `NotRun`, `Blocked`, `Unsupported`).
    #[get(type(copy))]
    pub(crate) status: UiE2eStepStatus,
    /// Optional stable machine-readable error code when `status == Failed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) code: Option<String>,
    /// Optional normalized failure taxonomy category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) failure_category: Option<UiE2eFailureCategory>,
    /// Optional expected condition description on failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) expected: Option<String>,
    /// Optional observed runtime state description on failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) actual: Option<String>,
    /// Elapsed monotonic or virtual duration of the step in milliseconds.
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
    /// Same-frame identifier captured when the step finished or failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) frame_id: Option<u64>,
    /// Same-frame scene revision captured when the step finished or failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) scene_revision: Option<u64>,
    /// Optional same-frame layout/screenshot/event evidence links.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) evidence: Option<UiE2eStepEvidence>,
}

/// Single execution attempt record preserved inside `UiE2eResultV1::attempts` so retries never overwrite initial failures.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct UiE2eAttemptRecord {
    /// One-based attempt number (`1` = initial run, `2+` = bounded clean retries).
    #[get(type(copy))]
    pub(crate) attempt: u32,
    /// Verdict produced by this individual attempt.
    #[get(type(copy))]
    pub(crate) verdict: UiE2eVerdict,
    /// Per-step results recorded during this attempt.
    pub(crate) steps: Vec<UiE2eStepResultV1>,
    /// Optional failing step ID for this attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) first_failure_step_id: Option<String>,
    /// Optional failing error code for this attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) first_failure_code: Option<String>,
}

/// Single locator update entry inside a `UiE2eMigrationProposal`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct UiE2eLocatorChange {
    /// Target step identifier whose locator changed.
    pub(crate) step_id: String,
    /// Previous locator that failed to resolve.
    pub(crate) old_locator: UiE2eLocator,
    /// Proposed replacement locator verified against the updated UI.
    pub(crate) new_locator: UiE2eLocator,
    /// Human-readable evidence justifying the locator mapping.
    pub(crate) evidence: String,
}

/// Reviewable locator-only migration proposal carrying a mandatory `assertions_changed: false` invariant.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct UiE2eMigrationProposal {
    /// Migration artifact schema version (`"euv.ui-e2e.migration.v1"`).
    pub(crate) schema: String,
    /// Target flow identifier.
    pub(crate) flow_id: String,
    /// Original flow revision being migrated.
    #[get(type(copy))]
    pub(crate) from_revision: u32,
    /// Application build tag where the flow previously passed.
    pub(crate) old_build: String,
    /// Application build tag where the UI locator changed.
    pub(crate) new_build: String,
    /// Review status (`Proposed`, `Approved`, `Rejected`).
    #[get(type(copy))]
    pub(crate) status: UiE2eMigrationStatus,
    /// Must remain `false` for locator-only migration proposals; mutating assertions is forbidden.
    #[get(type(copy))]
    pub(crate) assertions_changed: bool,
    /// Ordered list of proposed locator replacements.
    pub(crate) changes: Vec<UiE2eLocatorChange>,
    /// Optional candidate verification run identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) candidate_rerun_id: Option<String>,
    /// Verdict observed when replaying the candidate migrated flow from a clean environment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) candidate_rerun_verdict: Option<UiE2eVerdict>,
    /// Optional human reviewer identifier for auditability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) reviewer: Option<String>,
}

/// Executor-produced `euv.ui-e2e.result.v1` verdict artifact preserving initial failure records and bounded retry history.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct UiE2eResultV1 {
    /// Result schema version (`"euv.ui-e2e.result.v1"`).
    pub(crate) schema: String,
    /// Unique execution run identifier.
    pub(crate) run_id: String,
    /// Executed flow identifier.
    pub(crate) flow_id: String,
    /// Executed flow revision.
    #[get(type(copy))]
    pub(crate) flow_revision: u32,
    /// Application build tag tested during this run.
    pub(crate) app_build: String,
    /// Final verdict (`Passed`, `Failed`, `Flaky`, `Blocked`, `Unsupported`, `Retired`).
    #[get(type(copy))]
    pub(crate) verdict: UiE2eVerdict,
    /// Environment and honest execution-mode metadata.
    #[serde(default)]
    pub(crate) environment: UiE2eEnvironmentMeta,
    /// Per-step results from the primary attempt (preserving `NotRun` on skipped trailing steps).
    pub(crate) steps: Vec<UiE2eStepResultV1>,
    /// Bounded attempt history preserving attempt #1's failure without overwriting on retry.
    pub(crate) attempts: Vec<UiE2eAttemptRecord>,
    /// Preserved initial failure step record whenever attempt #1 failed (even if retry produced `Flaky`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) first_failure: Option<UiE2eStepResultV1>,
    /// Optional locator-only migration proposal attached separately from the original failed verdict.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) migration: Option<UiE2eMigrationProposal>,
    /// Chronological per-step event log entries linked from the HTML report.
    #[serde(default)]
    pub(crate) event_log: Vec<UiE2eEventLogEntry>,
}

/// Semantic UI E2E action recorder merging consecutive scroll/drag moves, redacting secrets, and never emitting idle sleeps.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct UiE2eRecorder {
    /// Flow identifier assigned to the recorded flow.
    pub(crate) flow_id: String,
    /// Monotonic flow revision number.
    #[get(type(copy))]
    pub(crate) revision: u32,
    /// Target viewport and adapter specification.
    pub(crate) target: UiE2eTargetV1,
    /// Accumulated semantic E2E steps.
    pub(crate) steps: Vec<UiE2eStepV1>,
    /// Monotonic step sequence counter for deterministic step IDs.
    #[get(type(copy))]
    pub(crate) next_seq: u32,
    /// Number of sensitive/password inputs redacted into `secret_ref` placeholders during recording.
    #[get(type(copy))]
    pub(crate) redacted_count: usize,
    /// Flag raised if any input event gap occurred, preventing incomplete recordings from masquerading as complete flows.
    #[get(type(copy))]
    pub(crate) incomplete: bool,
}

/// Deterministic `euv.ui-e2e.v1` flow replayer and `euv.ui-e2e.result.v1` verdict engine.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct UiE2eReplayer {
    /// Application build identifier embedded in result artifacts.
    pub(crate) app_build: String,
    /// Maximum bounded clean retry attempts for transient timeout failures (`0..=UI_E2E_MAX_RETRIES`).
    #[get(type(copy))]
    pub(crate) max_retries: u32,
    /// Safety cap on frames stepped per wait loop in deterministic headless mode.
    #[get(type(copy))]
    pub(crate) max_wait_frames: usize,
    /// Optional injectable virtual clock driving deterministic per-step `timeout_ms` consumption in headless tests.
    #[get(skip)]
    pub(crate) virtual_clock: Option<UiE2eVirtualClock>,
    /// Virtual milliseconds advanced per rendered frame when `virtual_clock` is configured.
    #[get(type(copy))]
    pub(crate) virtual_frame_step_ms: u64,
    /// Runtime secret values mapped by `secret_ref` name (never written back to flow files or logs).
    pub(crate) secrets: HashMap<String, String>,
    /// Runtime fixture values mapped by `fixture_ref` name.
    pub(crate) fixtures: HashMap<String, String>,
    /// Whitelist of supported adapter names (empty means accept all adapters).
    pub(crate) supported_adapters: Vec<String>,
    /// Optional environment blocker message causing runs to classify as `UiE2eVerdict::Blocked`.
    #[get(skip)]
    pub(crate) blocked_reason: Option<String>,
    /// Target platform metadata recorded into `UiE2eResultV1::environment`.
    #[get(type(copy))]
    pub(crate) platform: UiE2ePlatform,
    /// Execution fidelity metadata recorded into `UiE2eResultV1::environment`.
    #[get(type(copy))]
    pub(crate) execution_mode: UiE2eExecutionMode,
    /// Whether to attach same-frame screenshot/layout/event evidence metadata to step results.
    #[get(type(copy))]
    pub(crate) capture_evidence: bool,
}

/// Declared input/output capabilities and host availability for a cross-platform E2E adapter.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct UiE2eAdapterCapabilities {
    /// Target platform served by this adapter.
    #[get(type(copy))]
    pub(crate) platform: UiE2ePlatform,
    /// Canonical adapter identifier (e.g. `"web-browser"`, `"android-device"`, `"terminal-pty"`).
    pub(crate) adapter_name: String,
    /// Honest execution mode distinguishing headless, emulator, real device, PTY, and CLI pipe.
    #[get(type(copy))]
    pub(crate) execution_mode: UiE2eExecutionMode,
    /// Whether pointer/mouse events are natively supported.
    #[get(type(copy))]
    pub(crate) supports_pointer: bool,
    /// Whether touch/gesture input is natively supported.
    #[get(type(copy))]
    pub(crate) supports_touch: bool,
    /// Whether keyboard/IME input is natively supported.
    #[get(type(copy))]
    pub(crate) supports_keyboard: bool,
    /// Whether graphical frame screenshots are captured.
    #[get(type(copy))]
    pub(crate) supports_screenshot: bool,
    /// Whether TUI character-grid cells and cursor are captured.
    #[get(type(copy))]
    pub(crate) supports_terminal_grid: bool,
    /// Whether piped stdin/stdout/stderr/exit-code verification is used.
    #[get(type(copy))]
    pub(crate) supports_cli_pipe: bool,
    /// True only when running on real target hardware/window host.
    #[get(type(copy))]
    pub(crate) is_real_device: bool,
    /// True when the external/host adapter runtime is currently connected and executable.
    #[get(type(copy))]
    pub(crate) available: bool,
    /// Explicit diagnostic reason when `available == false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) unavailable_reason: Option<String>,
}

/// Per-platform E2E execution outcome preserving honest 4-state adapter status (`pass`/`fail`/`inconclusive`/`unsupported`).
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct UiE2ePlatformRunReport {
    /// Target platform.
    #[get(type(copy))]
    pub(crate) platform: UiE2ePlatform,
    /// Adapter identifier.
    pub(crate) adapter_name: String,
    /// Execution fidelity mode.
    #[get(type(copy))]
    pub(crate) execution_mode: UiE2eExecutionMode,
    /// True only for real hardware/OS window execution.
    #[get(type(copy))]
    pub(crate) is_real_device: bool,
    /// Four-state adapter verdict (`Pass`, `Fail`, `Inconclusive`, `Unsupported`).
    #[get(type(copy))]
    pub(crate) status: UiE2eAdapterStatus,
    /// Human-readable explanation for `Inconclusive`, `Unsupported`, or headless limitation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) reason: Option<String>,
    /// Underlying `UiE2eResultV1` when steps were executed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) result: Option<UiE2eResultV1>,
}

/// Multi-platform release gate report aggregating independent per-platform E2E runs without letting headless stand in for real devices.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct UiE2ePlatformMatrixReport {
    /// Executed flow identifier.
    pub(crate) flow_id: String,
    /// Application build identifier.
    pub(crate) app_build: String,
    /// Overall 4-state matrix gate verdict (`Pass` only when every required platform passed on a real host).
    #[get(type(copy))]
    pub(crate) overall_status: UiE2eAdapterStatus,
    /// Platforms declared mandatory for full release acceptance.
    pub(crate) required_platforms: Vec<UiE2ePlatform>,
    /// Independent per-platform run reports.
    pub(crate) runs: Vec<UiE2ePlatformRunReport>,
    /// Required platforms that were missing, inconclusive, unsupported, or headless-only.
    pub(crate) unverified_required_platforms: Vec<UiE2ePlatform>,
}

/// In-process headless E2E adapter wrapping an `euv::App` and explicitly tagging `HeadlessSimulated` fidelity.
#[derive(CustomDebug)]
pub struct HeadlessE2eAdapter {
    /// Headless `euv::App` instance under test.
    #[debug(skip)]
    pub(crate) app: App,
    /// Logical viewport width.
    pub(crate) width: u32,
    /// Logical viewport height.
    pub(crate) height: u32,
}

/// Declarative host adapter descriptor for Web, Android, iOS, iPadOS, Desktop, HarmonyOS, Wearable, MiniApp, QuickApp, and Terminal targets.
#[derive(Clone, Data, Debug, Eq, PartialEq)]
pub struct DeclaredPlatformAdapter {
    /// Declared platform capabilities and availability metadata.
    pub(crate) capabilities: UiE2eAdapterCapabilities,
}

/// Captured pure-text CLI execution snapshot verified by `TerminalCliPipeAdapter` without faking graphical screenshots.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct TerminalCliPipeAdapter {
    /// Captured standard output text.
    pub(crate) stdout: String,
    /// Captured standard error text.
    pub(crate) stderr: String,
    /// Process exit status code (`0` = success).
    #[get(type(copy))]
    pub(crate) exit_code: i32,
}

/// Captured PTY terminal TUI grid snapshot verified by `TerminalTuiGridAdapter` using character-cell output and cursor coordinates.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct TerminalTuiGridAdapter {
    /// Character grid columns.
    #[get(type(copy))]
    pub(crate) cols: u16,
    /// Character grid rows.
    #[get(type(copy))]
    pub(crate) rows: u16,
    /// Cursor column coordinate.
    #[get(type(copy))]
    pub(crate) cursor_col: u16,
    /// Cursor row coordinate.
    #[get(type(copy))]
    pub(crate) cursor_row: u16,
    /// Rendered terminal lines in row order.
    pub(crate) rendered_lines: Vec<String>,
    /// Optional active focused widget identifier in the TUI session.
    #[get(skip)]
    pub(crate) focused_id: Option<String>,
}

/// Self-contained HTML5 report renderer linking `UiE2eResultV1` steps with same-frame layout, screenshot, and event evidence.
#[derive(Clone, Copy, Debug, Default)]
pub struct UiE2eHtmlReport;

/// Single E2E attempt outcome containing the attempt record, optional first failure, and event log.
pub(crate) struct UiE2eAttemptOutcome {
    /// Structured per-attempt summary record.
    pub(crate) record: UiE2eAttemptRecord,
    /// First failing step record if the attempt failed.
    pub(crate) first_fail: Option<UiE2eStepResultV1>,
    /// Chronological execution event log for this attempt.
    pub(crate) events: Vec<UiE2eEventLogEntry>,
}

/// Canonical device posture, viewport, DPI, safe-area, and terminal grid profile for a target `UiE2ePlatform`.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct AiPlatformProfile {
    /// Target E2E platform classification.
    #[get(type(copy))]
    pub(crate) platform: UiE2ePlatform,
    /// Mapped `euv::PlatformKind` runtime host category.
    #[get(type(copy))]
    pub(crate) platform_kind: PlatformKind,
    /// Logical viewport width in points.
    #[get(type(copy))]
    pub(crate) viewport_width: u32,
    /// Logical viewport height in points.
    #[get(type(copy))]
    pub(crate) viewport_height: u32,
    /// Display scale factor (`dpr`).
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Device cutout, status-bar, and home-indicator safe-area insets.
    #[get(type(copy))]
    pub(crate) safe_area: SafeAreaInsets,
    /// Terminal character-grid columns (`0` for graphical platforms).
    #[get(type(copy))]
    pub(crate) terminal_cols: u16,
    /// Terminal character-grid rows (`0` for graphical platforms).
    #[get(type(copy))]
    pub(crate) terminal_rows: u16,
}

/// Live platform-backed AI Schema v2 protocol and E2E session supporting all 14 `UiE2ePlatform` targets.
#[derive(CustomDebug, Data)]
pub struct LivePlatformAiSession {
    /// Active target platform.
    #[get(type(copy))]
    pub(crate) platform: UiE2ePlatform,
    /// Active viewport, DPI, safe-area, and terminal grid profile.
    #[get(type(copy))]
    pub(crate) profile: AiPlatformProfile,
    /// Live `euv::App` instance running the platform's backend.
    #[debug(skip)]
    #[get(skip)]
    #[set(skip)]
    pub(crate) app: App,
    /// Optional host navigation, theme, and config hooks wired to `AiSchemaProtocol`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) hooks: Option<AiAppHooks>,
    /// Incremental `SnapshotDelta` state tracker across frames.
    pub(crate) delta_tracker: AiDeltaTracker,
    /// Whether a real OS host stream or window is attached.
    #[get(type(copy))]
    pub(crate) real_host_attached: bool,
}

/// Per-platform AI protocol introspection, actionability, and UI consistency verification record.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct AiPlatformParityEntry {
    /// Audited target platform.
    #[get(type(copy))]
    pub(crate) platform: UiE2ePlatform,
    /// True when zero layout anomalies, locator failures, or state mismatches occurred on this platform.
    #[get(type(copy))]
    pub(crate) passed: bool,
    /// Number of `AiLayoutAnomaly` findings detected on this platform.
    #[get(type(copy))]
    pub(crate) anomaly_count: usize,
    /// Count of required locators resolved visibly and uniquely.
    #[get(type(copy))]
    pub(crate) matched_locators: usize,
    /// Count of interactive locators passing `CheckActionable` hit-testing.
    #[get(type(copy))]
    pub(crate) actionable_locators: usize,
    /// Whether same-frame layout and framebuffer capture remained synchronized.
    #[get(type(copy))]
    pub(crate) synced_capture: bool,
    /// Whether a clean second mount produced an identical `rgba_fnv1a` framebuffer hash or terminal projection.
    #[get(type(copy))]
    pub(crate) deterministic_repeat: bool,
    /// Optional initial redacted framebuffer FNV-1a digest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) initial_rgba_fnv1a: Option<u64>,
    /// Ordered post-action text or input values observed for `required_locators`.
    pub(crate) post_action_states: Vec<String>,
    /// Rendered terminal UTF-8 lines when `platform` is `TerminalTui` or `TerminalCli`.
    pub(crate) terminal_lines: Vec<String>,
    /// Diagnostic messages explaining any failure on this platform.
    pub(crate) diagnostics: Vec<String>,
}

/// Aggregate cross-platform UI acceptance and AI Schema v2 parity verification report.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiParityAuditReport {
    /// Parity report schema version (`"euv.ai.parity.v1"`).
    pub(crate) schema: String,
    /// True only when all audited platforms passed with zero reading-order or post-action state mismatches.
    #[get(type(copy))]
    pub(crate) passed: bool,
    /// Total number of platforms evaluated.
    #[get(type(copy))]
    pub(crate) platforms_tested: usize,
    /// Count of platforms whose individual entry passed.
    #[get(type(copy))]
    pub(crate) platforms_passed: usize,
    /// Detailed per-platform audit records.
    pub(crate) entries: Vec<AiPlatformParityEntry>,
    /// Cross-platform reading-order or state-parity mismatch diagnostics.
    pub(crate) mismatches: Vec<String>,
}

/// Multi-platform UI acceptance engine verifying layout anomalies, locator reading order, hit-test actionability, and post-action state parity across platforms.
#[derive(Clone, Data, Debug, Default)]
pub struct AiCrossPlatformParityVerifier {
    /// Ordered list of target platforms to mount and verify.
    pub(crate) platforms: Vec<UiE2ePlatform>,
    /// Semantic locators required to resolve visibly in consistent reading order on every platform.
    pub(crate) required_locators: Vec<UiSelector>,
    /// Interactive locators required to pass `CheckActionable` hit-testing.
    pub(crate) interactive_locators: Vec<UiSelector>,
    /// Protocol actions executed sequentially on each interactive platform before state-parity comparison.
    pub(crate) actions: Vec<AiAction>,
}
