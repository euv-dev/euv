use super::*;

/// Mutable epoch-tracked reactive state backing `Router::get_current()`.
#[derive(Debug)]
pub(crate) struct RouterReactiveInner {
    /// Reactive runtime epoch matching `owner_scope` and `current`.
    pub(crate) epoch: u64,
    /// Detached ownership scope holding the route signal and bidirectional watcher effect.
    pub(crate) owner_scope: Option<Scope>,
    /// Lazily allocated current-route signal synchronized bidirectionally with `Router`.
    pub(crate) current: Option<Signal<String>>,
}

/// Extension bag payload bridging an imperative `Router` to a bidirectional `Signal<String>`.
#[derive(Debug)]
pub(crate) struct RouterReactiveExt {
    /// Epoch-validated signal and detached scope state.
    pub(crate) inner: RefCell<RouterReactiveInner>,
    /// Non-owning handle back to the backing `Router` avoiding `Rc` cycles.
    pub(crate) weak_router: WeakRouter,
    /// Registered `Router::on_change` listener identifier (`0` before registration).
    pub(crate) listener_id: Cell<u64>,
}
