use super::*;

/// Callback invoked with an upload file item identifier (`id`) on retry or removal.
pub type EuvFileItemCallback = Rc<RefCell<dyn FnMut(&str) + 'static>>;
