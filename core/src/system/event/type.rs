use super::*;

/// Type-erased listener callback registered with the thread-local `SystemEventHub`.
pub(crate) type SystemEventCallback = Rc<RefCell<dyn FnMut(&SystemEvent) + 'static>>;
