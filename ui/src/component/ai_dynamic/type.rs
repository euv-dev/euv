use super::*;

/// Reactive key-value state map owned by an `EuvAiDynamicUi` instance.
pub type AiDynamicStateMap = BTreeMap<String, Value>;

/// Host callback receiving bridge events emitted by `EuvAiDynamicUi` (`EmitAction`, `OpenWebView`, `CloseWebView`, `CopyText`).
pub type AiDynamicHostCallback = Rc<RefCell<dyn FnMut(AiDynamicHostEvent) + 'static>>;
