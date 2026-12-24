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
    /// Detected stream syntax mode (`Unknown`, `OpenUi`, or `Json`).
    #[get(type(copy))]
    pub(crate) syntax_mode: AiDynamicStreamSyntax,
    /// Byte offset inside `buffer` already committed into `committed_program`.
    #[get(type(copy))]
    pub(crate) committed_offset: usize,
    /// Count of balanced OpenUI-Lang top-level statements committed once without reparsing.
    #[get(type(copy))]
    pub(crate) committed_statement_count: usize,
    /// Incrementally accumulated hoisted OpenUI-Lang program across completed statements.
    #[get(skip)]
    pub(crate) committed_program: AiOpenUiProgram,
    /// Total source bytes actually scanned across all incremental chunks.
    #[get(type(copy))]
    pub(crate) reparse_bytes_total: u64,
    /// Total non-empty chunks or source updates processed by this compiler.
    #[get(type(copy))]
    pub(crate) total_chunks: u64,
    /// Current in-flight balanced-scan statement accumulator.
    pub(crate) pending_stmt: String,
    /// Open delimiter stack for `pending_stmt`.
    pub(crate) delim_stack: Vec<char>,
    /// Whether `pending_stmt` is currently inside a triple-quoted script literal.
    #[get(type(copy))]
    pub(crate) in_triple: bool,
    /// Active single or double quote delimiter inside `pending_stmt`.
    #[get(type(copy))]
    pub(crate) in_quote: Option<char>,
    /// Whether the previous byte inside `pending_stmt` was a backslash escape.
    #[get(type(copy))]
    pub(crate) escaped: bool,
    /// Cached byte offset where the unfenced OpenUI-Lang body starts inside `buffer`.
    #[get(type(copy))]
    pub(crate) fence_body_start: Option<usize>,
    /// Whether the stream began with a Markdown code fence.
    #[get(type(copy))]
    pub(crate) has_opening_fence: bool,
    /// Whether a closing Markdown code fence has been observed.
    #[get(type(copy))]
    pub(crate) fence_closed: bool,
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
