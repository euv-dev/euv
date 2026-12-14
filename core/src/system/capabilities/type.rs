use super::*;

/// Asynchronous callback receiving UTF-8 clipboard text resolved from the host OS or browser clipboard.
pub type ClipboardReadCallback = Rc<dyn Fn(Option<String>)>;
