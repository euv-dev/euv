use super::*;

thread_local! {
    /// Bounded thread-local expression token cache avoiding repeated lexing on reactive reads.
    pub(crate) static AI_DYNAMIC_EXPR_CACHE: RefCell<AiDynamicExprTokenCache> =
        RefCell::new(AiDynamicExprTokenCache::default());
}
