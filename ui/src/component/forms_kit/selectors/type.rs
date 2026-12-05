use super::*;

/// Callback invoked with a newly selected option value string.
pub type EuvFormsStrCallback = Rc<RefCell<dyn FnMut(&str) + 'static>>;
