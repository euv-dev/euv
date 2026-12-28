use super::*;

/// Interior-mutable imperative navigation state stored inside `RouterShared`.
#[derive(Clone, Debug)]
pub(crate) struct RouterState {
    /// Active normalized route path.
    pub(crate) current: String,
    /// Ordered navigation history stack.
    pub(crate) history: Vec<String>,
    /// Current cursor index inside `history`.
    pub(crate) cursor: usize,
}

/// Shared interior-mutable backing storage for `Router` including imperative listeners and typed extensions.
#[derive(CustomDebug)]
pub(crate) struct RouterShared {
    /// Active path, history stack, and cursor index.
    pub(crate) state: RefCell<RouterState>,
    /// Monotonic listener identifier allocator for `Router::on_change`.
    pub(crate) next_listener_id: Cell<u64>,
    /// Registered imperative change callbacks invoked whenever the active route changes.
    #[debug(skip)]
    pub(crate) listeners: RefCell<Vec<(u64, RouterChangeCallback)>>,
    /// Typed per-router extension storage enabling lazy bridge attachment (such as `euv-binding`).
    #[debug(skip)]
    pub(crate) extensions: RefCell<HashMap<TypeId, Rc<dyn Any>>>,
}

/// Cross-platform pure imperative navigation router with history stack, listeners, and typed extensions.
#[derive(Clone, CustomDebug)]
pub struct Router {
    /// Shared interior-mutable router backing state.
    pub(crate) shared: Rc<RouterShared>,
}

/// Non-owning weak handle to a `Router` avoiding reference cycles in external bridge layers.
#[derive(Clone, CustomDebug, Default)]
pub struct WeakRouter {
    /// Weak reference to shared router state.
    #[debug(skip)]
    pub(crate) shared: Weak<RouterShared>,
}
