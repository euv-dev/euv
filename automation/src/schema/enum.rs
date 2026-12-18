use super::*;

/// Layout measurement status reported per node in AI Schema v2 so hidden or unmounted nodes never report fabricated geometry.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum AiLayoutState {
    /// Node participated in layout and holds valid computed geometry.
    #[default]
    Measured,
    /// Node is hidden (`Display::None`), unmounted virtual row, or unlaid-out portal without valid geometry.
    Unmeasured,
}

/// Authoritative pixel capture source recorded on `AiSameFrameCapture`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AiCaptureSource {
    /// Synchronized CPU software or hybrid RGBA8 framebuffer capture.
    SoftwareBuffer,
    /// Synchronized GPU readback pixel capture.
    GpuReadback,
    /// Synchronized OS window surface capture.
    OsWindow,
    /// Frame pixels could not be verified synchronized with `scene_revision` (ineligible for strict pixel checks).
    #[default]
    Unsynced,
}

/// Categories of layout or visual defects automatically detected for AI diagnostics.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum AiAnomalyKind {
    /// Visible node extends beyond the right edge of the active viewport.
    HorizontalOverflow,
    /// Visible node has negative horizontal bounds off the left viewport edge.
    NegativeBounds,
    /// Visible interactive/content node has zero width or zero height despite being displayed.
    ZeroSizeVisible,
    /// Two sibling text nodes overlap in screen space.
    TextOverlap,
}

/// High-level pointer or multi-touch gesture synthesized by AI agents.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum AiGestureKind {
    /// Single touch tap at `(x, y)`.
    Tap,
    /// Rapid double touch tap at `(x, y)`.
    DoubleTap,
    /// Directional touch swipe starting at `(x, y)` displaced by `(dx, dy)`.
    Swipe,
    /// Two-finger pinch gesture centered at `(x, y)` scaled by `scale`.
    Pinch,
    /// Touch press-and-hold gesture at `(x, y)`.
    LongPress,
}

/// Interactive UI action executable remotely through the AI Schema v1/v2 protocol.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum AiAction {
    /// Clicks the center of the first visible node matching `selector`.
    Click {
        /// Target node locator.
        selector: UiSelector,
    },
    /// Clicks exact logical coordinates `(x, y)`.
    ClickAt {
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
    },
    /// Performs two consecutive clicks on the first visible node matching `selector`.
    DoubleClick {
        /// Target node locator.
        selector: UiSelector,
    },
    /// Moves the pointer over the center of the first visible node matching `selector`.
    Hover {
        /// Target node locator.
        selector: UiSelector,
    },
    /// Focuses the first visible node matching `selector`.
    Focus {
        /// Target node locator.
        selector: UiSelector,
    },
    /// Clicks and types UTF-8 `text` into the matching input node.
    TypeText {
        /// Target input locator.
        selector: UiSelector,
        /// Text string to input.
        text: String,
    },
    /// Focuses and clears all existing characters from the matching input node.
    ClearInput {
        /// Target input locator.
        selector: UiSelector,
    },
    /// Drags from the center of `from` to the center of `to`.
    Drag {
        /// Drag start node locator.
        from: UiSelector,
        /// Drag end node locator.
        to: UiSelector,
    },
    /// Drags between explicit logical screen coordinates.
    DragPoints {
        /// Drag start X coordinate.
        from_x: f32,
        /// Drag start Y coordinate.
        from_y: f32,
        /// Drag end X coordinate.
        to_x: f32,
        /// Drag end Y coordinate.
        to_y: f32,
    },
    /// Synthesizes a multi-touch or touch gesture at `(x, y)`.
    Gesture {
        /// Gesture classification.
        gesture: AiGestureKind,
        /// Logical anchor X coordinate.
        x: f32,
        /// Logical anchor Y coordinate.
        y: f32,
        /// Displacement X delta (used by `Swipe`).
        #[serde(default)]
        dx: f32,
        /// Displacement Y delta (used by `Swipe`).
        #[serde(default)]
        dy: f32,
        /// Relative pinch scale factor (used by `Pinch`, default `1.25`).
        #[serde(default)]
        scale: f32,
    },
    /// Scrolls the container matching `selector` (or active scroll view) by `(dx, dy)`.
    Scroll {
        /// Target scroll container or child locator.
        selector: UiSelector,
        /// Horizontal scroll delta.
        dx: f32,
        /// Vertical scroll delta.
        dy: f32,
    },
    /// Dispatches a keyboard press by key name (`"Enter"`, `"Backspace"`, `"Escape"`, `"Space"`, `"ArrowRight"`, or single char).
    PressKey {
        /// Key name string.
        key: String,
    },
    /// Resizes the logical viewport and DPI scale immediately.
    Resize {
        /// New logical width.
        width: u32,
        /// New logical height.
        height: u32,
        /// New display scale factor.
        scale: f32,
    },
    /// Advances `count` UI render frames.
    StepFrames {
        /// Number of frames to render (`1..=120`).
        count: usize,
    },
    /// Advances the game physics/animation simulation for `frames` ticks of `dt_secs`.
    StepGame {
        /// Per-tick delta time in seconds.
        dt_secs: f32,
        /// Number of simulation steps to run (`1..=120`).
        frames: usize,
    },
    /// Sets or clears the active runtime FPS cap (`None` = unlimited).
    SetFpsLimit {
        /// Optional target FPS cap.
        fps: Option<u32>,
    },
    /// Navigates the host application to `route` via registered `AiAppHooks`.
    Navigate {
        /// Target route string (e.g. `"/game3d"`).
        route: String,
    },
    /// Switches design scheme and/or appearance mode (`"Light"` / `"Dark"`) via `AiAppHooks`.
    SetTheme {
        /// Optional design scheme name (e.g. `"Cupertino"`, `"Linear"`).
        scheme: Option<String>,
        /// Optional appearance mode (`"Light"` or `"Dark"`).
        mode: Option<String>,
    },
    /// Updates a single core or host-application runtime configuration key (`"fps_limit"`, `"viewport"`, `"route"`, `"theme.mode"`, etc.).
    SetConfig {
        /// Dot-separated configuration key.
        key: String,
        /// Target JSON configuration value.
        value: Value,
    },
    /// Atomically applies multiple configuration key-value entries before advancing a single UI frame.
    ApplyConfig {
        /// Deterministic map of configuration keys to JSON values.
        entries: BTreeMap<String, Value>,
    },
    /// Invokes a custom 3D/2D game engine command via `AiAppHooks`.
    GameControl {
        /// Command name (e.g. `"camera_mode"`, `"reset"`, `"preset"`, `"sun_azimuth"`).
        command: String,
        /// Optional JSON parameter payload.
        #[serde(default)]
        payload: Value,
    },
    /// Secondary (right-button) clicks the first visible node matching `selector`.
    RightClick {
        /// Target node locator.
        selector: UiSelector,
    },
    /// Secondary (right-button) clicks exact logical coordinates `(x, y)`.
    RightClickAt {
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
    },
    /// Performs two consecutive clicks at exact logical coordinates `(x, y)`.
    DoubleClickAt {
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
    },
    /// Moves the pointer to exact logical coordinates `(x, y)`.
    HoverAt {
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
    },
    /// Dispatches a pointer wheel/scroll delta `(dx, dy)` at exact logical coordinates `(x, y)`.
    WheelAt {
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
        /// Horizontal scroll delta.
        dx: f32,
        /// Vertical scroll delta.
        dy: f32,
    },
    /// Adjusts ancestor scroll containers so the first node matching `selector` becomes visible.
    ScrollToNode {
        /// Target node locator.
        selector: UiSelector,
    },
    /// Clears any existing content in the input matching `selector` and enters `text`.
    ReplaceText {
        /// Target input locator.
        selector: UiSelector,
        /// Replacement UTF-8 text.
        text: String,
    },
    /// Dispatches a keyboard key press with explicit modifier flags.
    PressKeyWithModifiers {
        /// Key name string.
        key: String,
        /// Shift modifier state.
        #[serde(default)]
        shift: bool,
        /// Control modifier state.
        #[serde(default)]
        ctrl: bool,
        /// Alt / Option modifier state.
        #[serde(default)]
        alt: bool,
        /// Command / Meta / Super modifier state.
        #[serde(default)]
        meta: bool,
    },
    /// Parses and dispatches a `+`-delimited keyboard shortcut chord (e.g. `"Ctrl+Shift+Z"`).
    PressKeyChord {
        /// Shortcut chord string.
        chord: String,
    },
    /// Dispatches an IME composition preedit string and optional cursor span.
    ImePreedit {
        /// Preedit UTF-8 composition text.
        text: String,
        /// Optional `(start, end)` selection span within `text`.
        #[serde(default)]
        cursor: Option<(usize, usize)>,
    },
    /// Commits UTF-8 IME composition text into the focused input.
    ImeCommit {
        /// Committed UTF-8 text.
        text: String,
    },
    /// Disables the active IME composition session.
    ImeDisable,
    /// Steps frames until a visible node matches `selector` or times out.
    WaitForSelector {
        /// Expected visible node locator.
        selector: UiSelector,
        /// Maximum frames to step (`0` defaults to `1`).
        #[serde(default)]
        max_frames: usize,
    },
    /// Steps frames until `expected` text appears on `selector` (or anywhere in the scene when omitted).
    WaitForText {
        /// Optional scoping selector.
        #[serde(default)]
        selector: Option<UiSelector>,
        /// Expected exact string or substring.
        expected: String,
        /// True to require exact match; false for substring match.
        #[serde(default)]
        exact: bool,
        /// Maximum frames to step (`0` defaults to `1`).
        #[serde(default)]
        max_frames: usize,
    },
    /// Steps frames until animations/motion settle and the runtime reaches idle or stable output.
    WaitForIdle {
        /// Maximum frames to step (`0` defaults to `1`).
        #[serde(default)]
        max_frames: usize,
    },
    /// Updates display scale factor (DPR) while preserving current logical viewport dimensions.
    SetDpr {
        /// Target display scale factor clamped to `[0.5, 8.0]`.
        scale: f32,
    },
    /// Asserts at least one visible node matches `selector`.
    AssertVisible {
        /// Expected visible node locator.
        selector: UiSelector,
    },
    /// Asserts no visible node matches `selector`.
    AssertNotVisible {
        /// Expected absent node locator.
        selector: UiSelector,
    },
    /// Asserts the first matching node's text or input value matches or contains `expected`.
    AssertText {
        /// Target node locator.
        selector: UiSelector,
        /// Expected exact string or substring.
        expected: String,
        /// True to require exact match; false for substring match.
        #[serde(default)]
        exact: bool,
    },
    /// Asserts the first matching node's screen bounds lie within `tolerance_px` of `expected`.
    AssertBounds {
        /// Target node locator.
        selector: UiSelector,
        /// Expected logical screen bounds.
        expected: AiRect,
        /// Allowed per-edge tolerance in logical pixels.
        #[serde(default)]
        tolerance_px: f32,
    },
    /// Asserts the unified `UiAnomalyAuditor` reports zero errors.
    AssertNoAnomalies {
        /// True to run `UiAnomalyAuditConfig::strict()`.
        #[serde(default)]
        strict: bool,
    },
    /// Asserts the live framebuffer has zero stale ghost pixels relative to a fresh full redraw.
    AssertNoGhostDiff {
        /// Maximum allowed per-channel RGBA8 difference.
        #[serde(default)]
        channel_tolerance: u8,
    },
    /// Captures a redacted diagnostic PPM screenshot only when `failed == true`.
    CaptureFailScreenshot {
        /// Whether a failure occurred triggering capture.
        #[serde(default)]
        failed: bool,
        /// Optional explicit output file path.
        #[serde(default)]
        path: Option<String>,
    },
}

/// Structured AI Schema v1/v2 request envelope accepted by `AiSchemaProtocol::handle`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "op")]
pub enum AiSchemaRequest {
    /// Returns the formal JSON Schema specification for `euv.ai.schema.v1` / `euv.ai.schema.v2`.
    #[serde(alias = "describe_schema")]
    DescribeSchema,
    /// Captures a complete v1 runtime, layout, performance, reactive, A11y, game, and anomaly snapshot.
    #[serde(alias = "snapshot")]
    Snapshot {
        /// When `true`, includes the full recursive `layout_tree`.
        #[serde(default)]
        include_layout_tree: bool,
    },
    /// Captures a same-frame AI Schema v2 diagnostic bundle pairing `frame_id`, `scene_revision`, asset version, snapshot, logical/paint trees, redacted regions, and optional RGBA hash.
    #[serde(alias = "snapshot_v2")]
    SnapshotV2 {
        /// When `true`, includes the full recursive `layout_tree`.
        include_layout_tree: bool,
        /// When `true`, computes deterministic FNV-1a RGBA digest from the matching frame's redacted CPU framebuffer.
        #[serde(default)]
        include_rgba_hash: bool,
    },
    /// Returns the compiled semantic accessibility tree (`Vec<AiA11yNode>`).
    AccessibilityTree,
    /// Reads active core and host-application configuration values without traversing or building the layout tree.
    GetConfig {
        /// Optional list of configuration keys to read (empty returns all exposed configuration keys).
        #[serde(default)]
        keys: Vec<String>,
    },
    /// Queries all visible nodes matching `selector` directly over `SceneTree` and returns their screen bounds and metadata.
    QueryNodes {
        /// Declarative UI locator.
        selector: UiSelector,
    },
    /// Queries matching visible nodes directly over `SceneTree` with field projection and pagination.
    QueryNodesProjected {
        /// Declarative UI locator.
        selector: UiSelector,
        /// Optional field whitelist projected onto each matched node JSON object (empty returns full node).
        #[serde(default)]
        fields: Vec<String>,
        /// Zero-based pagination offset.
        #[serde(default)]
        offset: usize,
        /// Maximum matched nodes returned (`0` means unbounded).
        #[serde(default)]
        limit: usize,
    },
    /// Queries only a bounded subtree rooted at the first node matching `root_selector` without building the full tree.
    QuerySubtree {
        /// Root locator selecting the subtree entry node.
        root_selector: UiSelector,
        /// Optional maximum traversal depth relative to the subtree root (`None` = full subtree).
        #[serde(default)]
        max_depth: Option<usize>,
        /// Optional field whitelist projected onto every node in the returned subtree.
        #[serde(default)]
        fields: Vec<String>,
    },
    /// Computes an incremental revision delta since `since_revision` (or signals `requires_full_snapshot` when baseline is missing).
    QueryDelta {
        /// Baseline scene revision previously held by the caller.
        since_revision: u64,
        /// Optional field whitelist projected onto added/updated node records.
        #[serde(default)]
        fields: Vec<String>,
    },
    /// Captures a compact single-line summary with stable short refs (`e1..`) or an incremental `~/+/-` diff since `diff_since_seq`.
    #[serde(alias = "compact_snapshot")]
    CompactSnapshot {
        /// Optional prior sequence or revision number to diff against (`None` emits a full compact snapshot).
        #[serde(default)]
        diff_since_seq: Option<u64>,
        /// Maximum emitted lines (`0` returns all lines; `truncated` and `remaining_count` report omitted lines).
        #[serde(default)]
        max_nodes: usize,
        /// When `true`, also populates structured `nodes` mapping each `ref_id` to `(node_index, generation)`.
        #[serde(default)]
        include_refs: bool,
    },
    /// Checks strict actionability (unique match, visible, enabled, and real hit-test occlusion check) for `selector`.
    CheckActionable {
        /// Target UI locator to verify.
        selector: UiSelector,
    },
    /// Performs a live top-layer-aware hit test at logical coordinates `(x, y)`.
    HitTest {
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
    },
    /// Executes an interactive UI or application action and returns updated snapshot telemetry.
    ExecuteAction {
        /// Action command to execute.
        action: AiAction,
    },
    /// Executes an ordered batch of configuration changes, route switches, and UI interactions in one round-trip.
    ExecuteBatch {
        /// Ordered actions to execute (stops on first failure).
        actions: Vec<AiAction>,
        /// When `true`, forces a render frame step after each non-UI action; when `false`, coalesces consecutive config/route/theme updates into one frame step.
        #[serde(default)]
        step_after_each: bool,
        /// When `true`, attaches a lightweight post-batch `AiRuntimeSnapshot` (without full layout tree).
        #[serde(default)]
        include_snapshot: bool,
    },
    /// Executes a declarative multi-step `UiTestScript` and returns a structured `UiTestReport`.
    RunTestScript {
        /// Automation script payload.
        script: UiTestScript,
    },
    /// Executes a versioned `euv.ui-e2e.v1` flow and returns an `euv.ui-e2e.result.v1` verdict report.
    RunE2eFlow {
        /// Versioned UI E2E flow specification.
        flow: Box<UiE2eFlowV1>,
        /// Optional execution run identifier.
        #[serde(default)]
        run_id: String,
        /// Optional build tag recorded into the verdict report.
        #[serde(default)]
        app_build: String,
    },
    /// Executes the live `EuvVerifyProtocol v1` verification suite directly inside the running host.
    #[serde(alias = "verify_protocol")]
    VerifyProtocol {
        /// Optional suite selector (`all`, `ui`, `interaction`, `perf`, `visual`, `3d`).
        #[serde(default)]
        suite: VerifySuiteFilter,
        /// Stop running remaining suites after the first failed suite.
        #[serde(default)]
        fail_fast: bool,
        /// Sweep all canonical responsive viewports.
        #[serde(default, rename = "viewports")]
        multi_viewport: bool,
    },
    /// Captures a mathematical `VerifyDisplaySnapshotV1` (`SceneTree` + `DisplayList` digest).
    #[serde(alias = "display_snapshot")]
    DisplaySnapshot,
    /// Captures the bounded chronological `VerifyEventTraceV1` ring buffer.
    #[serde(alias = "event_trace")]
    EventTrace,
    /// Captures live frame phase timings, FPS, allocations, and error counts (`VerifyRuntimeTelemetryV1`).
    #[serde(alias = "runtime_telemetry")]
    RuntimeTelemetry,
    /// Captures retained forced-backtrace panic forensics records (`VerifyPanicForensicsReportV1`).
    #[serde(alias = "panic_forensics")]
    PanicForensics,
    /// Explains why a live hit test at `(x, y)` hit its winning node or missed an optional `selector`.
    #[serde(alias = "explain_hit_test")]
    ExplainHitTest {
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
        /// Optional target selector to evaluate and include even when hidden or outside bounds.
        #[serde(default)]
        selector: Option<UiSelector>,
    },
    /// Captures a rich AI debug diagnostics bundle covering timings, damage, reactive metrics, error boundaries, and anomalies.
    #[serde(alias = "diagnostics")]
    InspectDiagnostics {
        /// When `true`, includes the full recursive `layout_tree`.
        #[serde(default)]
        include_layout_tree: bool,
        /// Optional logical X coordinate for an inline hit-test explanation.
        #[serde(default)]
        hit_test_x: Option<f32>,
        /// Optional logical Y coordinate for an inline hit-test explanation.
        #[serde(default)]
        hit_test_y: Option<f32>,
        /// Maximum recent event breadcrumbs to retain (`0` returns all buffered entries).
        #[serde(default)]
        max_events: usize,
    },
    /// Runs `UiAnomalyAuditor::audit_app` with optional strict and ghost-pixel diff rules.
    #[serde(alias = "audit_anomalies")]
    AuditAnomalies {
        /// True to enable `UiAnomalyAuditConfig::strict()`.
        #[serde(default)]
        strict: bool,
        /// True to enable `StaleGhostPixels` framebuffer comparison against a fresh redraw.
        #[serde(default)]
        include_ghost_diff: bool,
        /// Maximum allowed per-channel RGBA8 difference for ghost-pixel comparison.
        #[serde(default)]
        channel_tolerance: u8,
    },
    /// Captures a redacted diagnostic PPM screenshot unconditionally or gated on failure.
    #[serde(alias = "capture_screenshot")]
    CaptureScreenshot {
        /// True to skip writing when no failure occurred.
        #[serde(default)]
        only_on_failure: bool,
        /// Caller-reported failure flag.
        #[serde(default)]
        failed: bool,
        /// Optional explicit output file path.
        #[serde(default)]
        path: Option<String>,
        /// True to treat any strict UI anomaly audit error as a failure trigger.
        #[serde(default)]
        strict_anomalies: bool,
    },
}
