use super::*;

/// Callback closure invoked when a user interacts with a dynamically updated control.
pub(crate) type DynamicActionCallback = Rc<RefCell<dyn FnMut(&DynamicActionEvent)>>;

/// Imperative listener callback invoked whenever `DynamicUpdateHub` publishes a state change.
pub type DynamicHubChangeCallback = Rc<dyn Fn(&DynamicHubChange)>;

/// Pull callback returning the currently active route path for `DynamicPageOutlet`.
pub type DynamicRouteReadFn = Rc<dyn Fn() -> String>;

/// Subscription installer for `DynamicPageOutlet` registering a change trigger and returning a cleanup closure.
pub type DynamicRouteSubscribeFn = Rc<dyn Fn(Rc<dyn Fn()>) -> Box<dyn FnOnce()>>;

/// Fallback route builder closure invoked when no dynamic page overrides a route.
pub type DynamicRouteFallbackFn = Rc<dyn Fn(&str) -> NodeId>;
