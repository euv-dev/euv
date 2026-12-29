use super::*;

/// Shared active browser `EventSource` handle and its retained message listener closure.
pub(crate) type WebDynamicSseSlot =
    Rc<RefCell<Option<(EventSource, Closure<dyn FnMut(MessageEvent)>)>>>;
