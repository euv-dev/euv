use super::*;

/// Zero-size namespace entrypoint for the sandboxed `euv-ui` Dynamic Script VM supporting user-defined functions, 60fps compiled AST execution, 2D `DisplayList` drawing, 3D scene scripting, and audio cues.
#[derive(Clone, Copy, Debug, Default)]
pub struct AiDynamicScriptVm;

/// Capability bitflag and resource-quota policy governing sandboxed dynamic UI execution.
#[derive(Clone, Copy, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct AiDynamicSandboxPolicy {
    /// Permits `RunScript`, `Canvas2d::draw_script`, and `Viewport3d::draw_script` execution when `true`.
    #[get(type(copy))]
    pub(crate) allow_script: bool,
    /// Permits `PlaySound` and `PlayTone` audio synthesis when `true`.
    #[get(type(copy))]
    pub(crate) allow_audio: bool,
    /// Permits `OpenWebView` and `CloseWebView` preview actions when `true`.
    #[get(type(copy))]
    pub(crate) allow_webview: bool,
    /// Permits host bridge actions (`EmitAction`, `CopyText`, `SendPrompt`) when `true`.
    #[get(type(copy))]
    pub(crate) allow_host_actions: bool,
    /// Permits cross-component `EmitBus` / `bus_emit` publication when `true`.
    #[get(type(copy))]
    pub(crate) allow_event_bus: bool,
    /// Maximum interpreter fuel steps permitted per script invocation.
    #[get(type(copy))]
    pub(crate) max_script_steps: usize,
    /// Maximum estimated heap bytes allocated per script invocation.
    #[get(type(copy))]
    pub(crate) max_heap_bytes: usize,
    /// Maximum wall-clock execution duration in microseconds (`0` disables wall-clock check).
    #[get(type(copy))]
    pub(crate) max_frame_budget_us: u64,
}

/// Single recent execution or fault-isolation entry captured by the dynamic UI telemetry ring buffer.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiDynamicTelemetryEntry {
    /// Record category (`"script"` or `"policy"`).
    pub(crate) kind: String,
    /// Interpreter fuel steps consumed during execution.
    #[get(type(copy))]
    pub(crate) steps_used: usize,
    /// Estimated heap bytes accounted during execution.
    #[get(type(copy))]
    pub(crate) heap_bytes: usize,
    /// Measured execution time in microseconds.
    #[get(type(copy))]
    pub(crate) elapsed_us: u64,
    /// `true` when execution completed without error or policy denial.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Machine-readable diagnostic code when `ok` is `false`.
    pub(crate) diagnostic_code: String,
    /// Monotonic per-thread telemetry sequence number.
    #[get(type(copy))]
    pub(crate) seq: u64,
}

/// Aggregated observability snapshot exported for HUDs and `DevAutomationBridge`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiDynamicTelemetrySnapshot {
    /// Total dynamic script executions recorded on this thread.
    #[get(type(copy))]
    pub(crate) total_executions: u64,
    /// Total runtime, syntax, quota, or policy faults recorded.
    #[get(type(copy))]
    pub(crate) total_faults: u64,
    /// Total capability denials enforced by [`AiDynamicSandboxPolicy`].
    #[get(type(copy))]
    pub(crate) policy_denials: u64,
    /// High-water interpreter fuel steps observed in any single execution.
    #[get(type(copy))]
    pub(crate) peak_steps: usize,
    /// High-water estimated heap bytes accounted in any single execution.
    #[get(type(copy))]
    pub(crate) peak_heap_bytes: usize,
    /// High-water wall-clock script duration in microseconds.
    #[get(type(copy))]
    pub(crate) peak_elapsed_us: u64,
    /// Bounded recent execution history ordered oldest-to-newest.
    pub(crate) recent: Vec<AiDynamicTelemetryEntry>,
}

/// Bounded per-thread ring buffer storing recent dynamic UI execution telemetry.
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct AiDynamicTelemetryRing {
    /// Total executions observed.
    #[get(type(copy))]
    pub(crate) total_executions: u64,
    /// Total faults observed.
    #[get(type(copy))]
    pub(crate) total_faults: u64,
    /// Total policy denials observed.
    #[get(type(copy))]
    pub(crate) policy_denials: u64,
    /// Peak fuel steps observed.
    #[get(type(copy))]
    pub(crate) peak_steps: usize,
    /// Peak estimated heap bytes observed.
    #[get(type(copy))]
    pub(crate) peak_heap_bytes: usize,
    /// Peak wall-clock microseconds observed.
    #[get(type(copy))]
    pub(crate) peak_elapsed_us: u64,
    /// Monotonic entry sequence counter.
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Bounded recent telemetry entries.
    pub(crate) recent: VecDeque<AiDynamicTelemetryEntry>,
}

/// Fixed-timestep 60-240Hz game loop accumulator clamping raw frame deltas to prevent spiral-of-death stalls.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct AiGameLoopAccumulator {
    /// Fixed simulation step duration in seconds (`1.0 / 60.0` to `1.0 / 240.0`).
    #[get(type(copy))]
    pub(crate) fixed_dt: f64,
    /// Unconsumed accumulated simulation time in seconds.
    #[get(type(copy))]
    pub(crate) accumulator: f64,
    /// Maximum clamped raw delta accepted per frame in seconds.
    #[get(type(copy))]
    pub(crate) max_frame_dt: f64,
    /// Maximum fixed substeps permitted in a single advance call.
    #[get(type(copy))]
    pub(crate) max_substeps: u32,
    /// Total elapsed simulated seconds across all executed fixed steps.
    #[get(type(copy))]
    pub(crate) elapsed_secs: f64,
    /// Total executed fixed simulation steps.
    #[get(type(copy))]
    pub(crate) total_steps: u64,
    /// Smoothed instantaneous frames-per-second telemetry estimate.
    #[get(type(copy))]
    pub(crate) smoothed_fps: f64,
}

/// Pre-compiled dynamic script AST cached once per mounted component for zero-reparse 60fps execution.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompiledDynamicScript {
    /// Top-level executable statements.
    pub(crate) stmts: Vec<AiScriptStmt>,
    /// Hoisted user-defined functions callable recursively within the script.
    pub(crate) functions: BTreeMap<String, AiScriptFnDef>,
}

/// User-defined script function definition hoisted from top-level `fn name(params) { body }` declarations.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AiScriptFnDef {
    /// Ordered parameter identifiers.
    pub(crate) params: Vec<String>,
    /// Function body statement list.
    pub(crate) body: Vec<AiScriptStmt>,
}

/// Structured compile-time or runtime diagnostic emitted by [`AiDynamicScriptVm`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiScriptDiagnostic {
    /// Stable machine-readable error code (for example `E_SCRIPT_SYNTAX`, `E_SCRIPT_THROW`, `E_SCRIPT_FUEL`).
    pub(crate) code: String,
    /// Human-readable error message.
    pub(crate) message: String,
    /// 1-based source line number (`0` when unavailable).
    #[get(type(copy))]
    pub(crate) line: u32,
    /// 1-based source column number (`0` when unavailable).
    #[get(type(copy))]
    pub(crate) column: u32,
    /// Optional offending source line snippet with caret indicator.
    pub(crate) snippet: String,
}

/// Cross-component reactive event emitted onto the shared [`AiDynamicScriptVm`] event bus.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiScriptBusEvent {
    /// Destination topic identifier.
    pub(crate) topic: String,
    /// Arbitrary JSON event payload.
    pub(crate) payload: Value,
    /// Monotonic bus sequence number assigned on publication.
    #[get(type(copy))]
    pub(crate) seq: u64,
}

/// Lexical token paired with its 1-based `(line, column)` source coordinates.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AiScriptSpannedToken {
    /// Lexed token payload.
    pub(crate) token: AiScriptToken,
    /// 1-based source line number.
    pub(crate) line: u32,
    /// 1-based source column number.
    pub(crate) column: u32,
}

/// Single `pattern => body` arm inside [`AiScriptStmt::Match`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AiScriptMatchArm {
    /// Wildcard or OR-separated value expressions matched against the scrutinee.
    pub(crate) pattern: AiScriptMatchPattern,
    /// Statements executed when this arm matches.
    pub(crate) body: Vec<AiScriptStmt>,
}

/// Runtime closure record backing first-class arrow lambdas inside [`AiScriptExecEnv`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AiScriptLambdaDef {
    /// Ordered parameter identifiers.
    pub(crate) params: Vec<String>,
    /// Expression evaluated when the lambda is called.
    pub(crate) body: AiScriptExpr,
    /// Snapshot of lexical variables captured at closure creation time.
    pub(crate) captured: BTreeMap<String, Value>,
}

/// Bounded per-thread FIFO cache of pre-compiled dynamic script ASTs.
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct AiScriptAstCache {
    /// Cached compiled scripts indexed by exact source string.
    pub(crate) entries: HashMap<String, Rc<CompiledDynamicScript>>,
    /// FIFO insertion queue for bounded eviction.
    pub(crate) order: VecDeque<String>,
    /// Cumulative AST cache hits avoiding lexing and parsing.
    #[get(type(copy))]
    pub(crate) hits: u64,
    /// Cumulative AST cache misses requiring fresh compilation.
    #[get(type(copy))]
    pub(crate) misses: u64,
}

/// Bounded per-thread state backing the cross-component dynamic UI event bus.
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct AiDynamicEventBusState {
    /// Latest JSON payload published per topic.
    pub(crate) entries: HashMap<String, Value>,
    /// FIFO insertion order queue capping retained topics.
    pub(crate) order: VecDeque<String>,
    /// Monotonic publication sequence counter.
    #[get(type(copy))]
    pub(crate) seq: u64,
}

/// Deterministic output returned by executing a sandboxed dynamic script.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct AiScriptExecResult {
    /// Lazily materialized reactive state map (`Some` only when `state.*` or PRNG seed changed, avoiding clones on read-only scripts).
    #[get(skip)]
    pub(crate) mutated_state: Option<BTreeMap<String, Value>>,
    /// Whether the script mutated reactive `state.*` or advanced the persisted PRNG seed.
    #[get(type(copy))]
    pub(crate) state_changed: bool,
    /// Optional explicit return value from `return expr;`.
    #[get(skip)]
    pub(crate) return_value: Option<Value>,
    /// Ordered 2D `DisplayList` draw commands emitted during execution.
    pub(crate) draw_commands: Vec<AiCanvasDrawCmd>,
    /// Ordered 3D scene commands emitted during execution.
    pub(crate) scene3d_commands: Vec<AiScene3dCmd>,
    /// Ordered audio cue / tone commands queued during execution.
    pub(crate) audio_commands: Vec<AiScriptAudioCmd>,
    /// Ordered host bridge actions (`toast`, `copy_text`, `emit_action`, `open_webview`, `send_prompt`) queued during execution.
    pub(crate) host_commands: Vec<AiScriptHostCmd>,
    /// Ordered cross-component event bus emissions committed on clean completion.
    pub(crate) bus_events: Vec<AiScriptBusEvent>,
    /// Number of fuel steps consumed during execution.
    #[get(type(copy))]
    pub(crate) steps_used: usize,
    /// Estimated heap bytes accounted during execution.
    #[get(type(copy))]
    pub(crate) heap_bytes: usize,
    /// Measured wall-clock execution duration in microseconds.
    #[get(type(copy))]
    pub(crate) elapsed_us: u64,
}

/// Recursive-descent token cursor parsing sandboxed dynamic scripts into AST nodes.
pub(crate) struct AiScriptParser<'a> {
    /// Spanned token slice produced by the lexer.
    pub(crate) tokens: &'a [AiScriptSpannedToken],
    /// Raw script source used to render structured syntax diagnostics.
    pub(crate) source: &'a str,
    /// Current token offset.
    pub(crate) pos: usize,
    /// Current nesting depth enforcing `AI_SCRIPT_MAX_DEPTH`.
    pub(crate) depth: usize,
}

/// Mutable fuel-bounded execution environment for a single script invocation.
pub(crate) struct AiScriptExecEnv<'a> {
    /// Borrowed initial reactive state map (`state.*`) prior to copy-on-write mutation.
    pub(crate) base_state: &'a BTreeMap<String, Value>,
    /// Lazily cloned reactive state map materialized only on first state write.
    pub(crate) mutated_state: Option<BTreeMap<String, Value>>,
    /// Borrowed read-only event map (`event.*`).
    pub(crate) event: &'a BTreeMap<String, Value>,
    /// Hoisted user-defined functions table.
    pub(crate) functions: &'a BTreeMap<String, AiScriptFnDef>,
    /// Lexical local variable frames.
    pub(crate) scopes: Vec<BTreeMap<String, Value>>,
    /// Recycled empty scope frames avoiding per-block and per-loop map allocations.
    pub(crate) frame_pool: Vec<BTreeMap<String, Value>>,
    /// First-class closures created during this script invocation.
    pub(crate) lambdas: Vec<AiScriptLambdaDef>,
    /// Logical viewport dimensions `(width, height)`.
    pub(crate) canvas_size: (f32, f32),
    /// Emitted 2D draw commands.
    pub(crate) draw_commands: Vec<AiCanvasDrawCmd>,
    /// Emitted 3D scene commands.
    pub(crate) scene3d_commands: Vec<AiScene3dCmd>,
    /// Queued audio commands.
    pub(crate) audio_commands: Vec<AiScriptAudioCmd>,
    /// Queued host bridge commands.
    pub(crate) host_commands: Vec<AiScriptHostCmd>,
    /// Transactionally staged bus topic payloads committed only when execution succeeds.
    pub(crate) staged_bus: BTreeMap<String, Value>,
    /// Ordered bus events queued during execution.
    pub(crate) bus_events: Vec<AiScriptBusEvent>,
    /// Deterministic Xorshift64* PRNG state.
    pub(crate) rng_state: u64,
    /// Consumed fuel step count.
    pub(crate) steps: usize,
    /// Accounted heap allocation bytes enforced against `policy.max_heap_bytes`.
    pub(crate) heap_bytes: usize,
    /// Active capability and resource quota policy for this invocation.
    pub(crate) policy: AiDynamicSandboxPolicy,
    /// Monotonic start instant used by the frame-budget watchdog.
    pub(crate) started_at: MonotonicInstant,
    /// Active call/block recursion depth.
    pub(crate) depth: usize,
    /// Structured thrown payload unwinding across function call boundaries into an enclosing `try`/`catch`.
    pub(crate) pending_throw: Option<Value>,
}
