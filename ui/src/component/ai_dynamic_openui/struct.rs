use super::*;

/// Zero-size namespace entrypoint compiling compact zero-JSON OpenUI-Lang programs into native [`AiDynamicSpec`] trees.
#[derive(Clone, Copy, Debug, Default)]
pub struct EuvOpenUiParser;

/// Hoisted OpenUI-Lang AST program produced before lowering into [`AiDynamicSpec`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AiOpenUiProgram {
    /// Resolved entry binding name (`"root"` when declared, otherwise first UI binding).
    pub(crate) entry_ident: String,
    /// Hoisted identifier bindings preserving last-write wins semantics.
    pub(crate) bindings: BTreeMap<String, AiOpenUiExpr>,
    /// Named `Script("""...""")` handler bindings extracted from top-level statements.
    pub(crate) scripts: BTreeMap<String, String>,
    /// Non-fatal parse diagnostics encountered while parsing.
    pub(crate) problems: Vec<String>,
}

/// Incremental dual-syntax (OpenUI-Lang + JSON) progressive stream compiler tracking streaming phase and structural stability.
#[derive(Clone, Data, Debug, Default)]
pub struct AiDynamicStreamCompiler {
    /// Accumulated raw source buffer received from the LLM token stream.
    pub(crate) buffer: String,
    /// Current progressive stream phase (`Awaiting`, `Streaming`, or `Complete`).
    #[get(type(copy))]
    pub(crate) phase: AiDynamicStreamPhase,
    /// Latest successfully compiled renderable specification, if any.
    #[get(skip)]
    pub(crate) latest_spec: Option<AiDynamicSpec>,
    /// Monotonic revision counter incremented only when `latest_spec` structurally changes.
    #[get(type(copy))]
    pub(crate) revision: u64,
}

/// Token lookahead cursor parsing one OpenUI-Lang expression.
pub(crate) struct AiOpenUiCursor<'a> {
    /// Borrowed token slice.
    pub(crate) tokens: &'a [AiOpenUiToken],
    /// Current token offset.
    pub(crate) pos: usize,
}

/// Lowering context converting a hoisted [`AiOpenUiProgram`] into an [`AiDynamicSpec`].
pub(crate) struct AiOpenUiCompileCtx {
    /// Hoisted AST bindings.
    pub(crate) bindings: BTreeMap<String, AiOpenUiExpr>,
    /// Named script bodies (`Script("""...""")`).
    pub(crate) scripts: BTreeMap<String, String>,
    /// Accumulated named handlers for the resulting `AiDynamicSpec`.
    pub(crate) handlers: BTreeMap<String, Vec<AiDynamicOp>>,
    /// Monotonic counter generating unique inline `@Action` handler keys.
    pub(crate) next_handler_id: usize,
}
