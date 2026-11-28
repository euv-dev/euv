use super::*;

/// Parsed `state!(...)` invocation supporting scoped local state, global lookup, or lazy global initialization.
pub(crate) enum StateInput {
    /// Scoped component/page `LocalState::new(init_expr)`.
    Local(Box<Expr>),
    /// Lookup an already-registered global state (`Option<Signal<T>>`).
    GlobalLookup(Box<Type>),
    /// Lookup or lazily initialize global state (`Signal<T>`).
    GlobalInit {
        /// Global state type.
        ty: Box<Type>,
        /// Initial value expression.
        init: Box<Expr>,
    },
}
