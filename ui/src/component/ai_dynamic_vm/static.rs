use super::*;

thread_local! {
    /// Bounded thread-local compiled AST cache eliminating repeated lexing and parsing across hot `RunScript`, `Canvas2d`, and `Viewport3d` frames.
    pub(crate) static AI_SCRIPT_AST_CACHE: RefCell<AiScriptAstCache> =
        RefCell::new(AiScriptAstCache::default());
    /// Thread-local cross-component reactive event bus shared across mounted `EuvAiDynamicUi` trees.
    pub(crate) static AI_DYNAMIC_EVENT_BUS: RefCell<AiDynamicEventBusState> =
        RefCell::new(AiDynamicEventBusState::default());
    /// Bounded thread-local observability ring buffer recording dynamic script executions, heap usage, and policy denials.
    pub(crate) static AI_DYNAMIC_TELEMETRY: RefCell<AiDynamicTelemetryRing> =
        RefCell::new(AiDynamicTelemetryRing::default());
}
