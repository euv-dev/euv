use super::*;

/// Callback invoked with a selected suggestion, submitted search query, or inserted mention handle.
pub type EuvInputStrCallback = Rc<RefCell<dyn FnMut(&str) + 'static>>;
