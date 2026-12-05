use super::*;

/// Zero-argument action callback used by `EuvLogViewer` for clear actions.
pub type LogActionCallback = Rc<dyn Fn()>;
