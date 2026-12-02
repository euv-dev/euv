use super::*;

/// Callback invoked with `(url, launched_ok)` after dispatching an external link to the system browser.
pub type EuvExternalOpenCallback = Rc<dyn Fn(&str, bool)>;
