use super::*;

/// Reactive key-value state map owned by an `EuvAiDynamicUi` instance.
pub type AiDynamicStateMap = BTreeMap<String, Value>;

/// Host callback receiving bridge events emitted by `EuvAiDynamicUi` (`EmitAction`, `OpenWebView`, `CloseWebView`, `CopyText`).
pub type AiDynamicHostCallback = Rc<RefCell<dyn FnMut(AiDynamicHostEvent) + 'static>>;

/// Tracked dynamic operation execution result `(mutated, toast, host_events, script_diagnostic)`.
pub(crate) type AiDynamicTrackedExecOutcome = (
    bool,
    Option<AiDynamicToastState>,
    Vec<AiDynamicHostEvent>,
    Option<AiScriptDiagnostic>,
);

/// Shared immutable environment tuple `(initial_state, handlers, sandbox_policy)` for recursive dynamic op execution.
pub(crate) type AiDynamicOpsEnv<'a> = (
    &'a AiDynamicStateMap,
    &'a BTreeMap<String, Vec<AiDynamicOp>>,
    AiDynamicSandboxPolicy,
);
