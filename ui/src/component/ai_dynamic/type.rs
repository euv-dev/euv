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
