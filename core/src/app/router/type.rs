use super::*;

/// Callback invoked whenever a `Router`'s active route path changes.
pub type RouterChangeCallback = Rc<dyn Fn(&str)>;
