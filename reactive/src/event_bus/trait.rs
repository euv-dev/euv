/// Marker trait implemented by strongly-typed cross-component custom events dispatched through `EventBus` and `#[event]`/`emit!`/`on!`.
pub trait CustomEvent: Clone + 'static {}
