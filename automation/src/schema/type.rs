use super::*;

/// Callback switching the active application route.
pub type AiNavigateHandler = Rc<RefCell<dyn FnMut(&str) -> Result<(), String>>>;

/// Callback switching the active design scheme and/or appearance mode (`Light` / `Dark`).
pub type AiThemeHandler = Rc<RefCell<dyn FnMut(Option<&str>, Option<&str>) -> Result<(), String>>>;

/// Callback dispatching a game engine command with structured JSON parameters.
pub type AiGameControlHandler = Rc<RefCell<dyn FnMut(&str, &Value) -> Result<Value, String>>>;
