use super::*;

thread_local! {
    /// Bounded thread-local expression token cache avoiding repeated lexing on reactive reads.
    pub(crate) static AI_DYNAMIC_EXPR_CACHE: RefCell<AiDynamicExprTokenCache> =
        RefCell::new(AiDynamicExprTokenCache::default());
    /// Cumulative count of full `AiDynamicStateMap` clones performed during reactive op dispatches.
    pub(crate) static AI_DYNAMIC_STATE_CLONE_COUNT: Cell<u64> = const { Cell::new(0) };
    /// Cumulative count of zero-clone read-only op dispatches executed via `Signal::with_untracked`.
    pub(crate) static AI_DYNAMIC_READONLY_DISPATCH_COUNT: Cell<u64> = const { Cell::new(0) };
}
