use super::*;

/// Callback closure invoked when a user interacts with a dynamically updated control.
pub(crate) type DynamicActionCallback = Rc<RefCell<dyn FnMut(&DynamicActionEvent)>>;
