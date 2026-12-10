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
}
