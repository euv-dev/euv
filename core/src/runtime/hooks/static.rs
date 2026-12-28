use super::*;

/// Process-wide installed `CoreRuntimeHooks` pointer (null when running pure imperative `euv-core`).
pub(crate) static GLOBAL_CORE_RUNTIME_HOOKS: AtomicPtr<CoreRuntimeHooks> =
    AtomicPtr::new(null_mut());

thread_local! {
    /// Optional per-thread `CoreRuntimeHooks` override taking precedence over `GLOBAL_CORE_RUNTIME_HOOKS`.
    pub(crate) static THREAD_CORE_RUNTIME_HOOKS: Cell<Option<CoreRuntimeHooks>> =
        const { Cell::new(None) };
}
