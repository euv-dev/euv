use super::*;

/// Zero-size namespace entrypoint for the sandboxed `euv-ui` Dynamic Script VM supporting user-defined functions, 60fps compiled AST execution, 2D `DisplayList` drawing, 3D scene scripting, and audio cues.
#[derive(Clone, Copy, Debug, Default)]
pub struct AiDynamicScriptVm;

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

/// Deterministic output returned by executing a sandboxed dynamic script.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct AiScriptExecResult {
    /// Updated reactive application state map (`state.*`).
    pub(crate) next_state: BTreeMap<String, Value>,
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
    /// Number of fuel steps consumed during execution.
    #[get(type(copy))]
    pub(crate) steps_used: usize,
}

/// Recursive-descent token cursor parsing sandboxed dynamic scripts into AST nodes.
pub(crate) struct AiScriptParser<'a> {
    /// Token slice produced by the lexer.
    pub(crate) tokens: &'a [AiScriptToken],
    /// Current token offset.
    pub(crate) pos: usize,
    /// Current nesting depth enforcing `AI_SCRIPT_MAX_DEPTH`.
    pub(crate) depth: usize,
}

/// Mutable fuel-bounded execution environment for a single script invocation.
pub(crate) struct AiScriptExecEnv<'a> {
    /// Live reactive state map (`state.*`).
    pub(crate) state: BTreeMap<String, Value>,
    /// Read-only event map (`event.*`).
    pub(crate) event: BTreeMap<String, Value>,
    /// Hoisted user-defined functions table.
    pub(crate) functions: &'a BTreeMap<String, AiScriptFnDef>,
    /// Lexical local variable frames.
    pub(crate) scopes: Vec<BTreeMap<String, Value>>,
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
    /// Deterministic Xorshift64* PRNG state.
    pub(crate) rng_state: u64,
    /// Consumed fuel step count.
    pub(crate) steps: usize,
    /// Active call/block recursion depth.
    pub(crate) depth: usize,
}
