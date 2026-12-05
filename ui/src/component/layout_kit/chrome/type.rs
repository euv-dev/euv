use super::*;

/// Callback invoked when the user activates an anchor link inside `EuvAnchorNav`.
pub type EuvAnchorSelectCallback = Rc<dyn Fn(&str)>;
