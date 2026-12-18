use super::*;

/// Callback switching the active application route.
pub type AiNavigateHandler = Rc<RefCell<dyn FnMut(&str) -> Result<(), String>>>;

/// Callback switching the active design scheme and/or appearance mode (`Light` / `Dark`).
pub type AiThemeHandler = Rc<RefCell<dyn FnMut(Option<&str>, Option<&str>) -> Result<(), String>>>;

/// Callback dispatching a game engine command with structured JSON parameters.
pub type AiGameControlHandler = Rc<RefCell<dyn FnMut(&str, &Value) -> Result<Value, String>>>;

/// Callback mutating any host-application runtime configuration key with a JSON value.
pub type AiConfigHandler = Rc<RefCell<dyn FnMut(&str, &Value) -> Result<Value, String>>>;

/// Callback reading host-application runtime configuration entries for requested keys (empty = all).
pub type AiConfigReader = Rc<RefCell<dyn FnMut(&[String]) -> Value>>;

/// Mutable borrow guard over an `AiConfigReader` closure.
pub(crate) type AiConfigReaderGuard<'a> = RefMut<'a, dyn FnMut(&[String]) -> Value>;

/// Callback returning the host process idle CPU percentage when an OS sampler is available.
pub type AiIdleCpuGetter = Rc<dyn Fn() -> Option<f64>>;

/// Callback returning the host process idle resident set size in bytes when an OS sampler is available.
pub type AiIdleRssGetter = Rc<dyn Fn() -> Option<u64>>;
