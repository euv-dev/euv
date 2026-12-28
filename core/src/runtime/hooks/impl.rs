use super::*;

/// Registration and query API for pluggable `CoreRuntimeHooks`.
impl CoreRuntimeHooks {
    /// Installs process-wide `CoreRuntimeHooks` shared by all threads without a per-thread override.
    ///
    /// # Arguments
    ///
    /// - `&'static CoreRuntimeHooks` - Static hook table reference.
    pub fn install_global(hooks: &'static CoreRuntimeHooks) {
        let raw: *mut CoreRuntimeHooks = from_ref(hooks).cast_mut();
        GLOBAL_CORE_RUNTIME_HOOKS.store(raw, Ordering::Release);
    }

    /// Sets or clears a per-thread `CoreRuntimeHooks` override taking precedence over global hooks.
    ///
    /// # Arguments
    ///
    /// - `Option<CoreRuntimeHooks>` - Thread-local hook table, or `None` to fall back to global hooks.
    pub fn set_thread_override(hooks: Option<CoreRuntimeHooks>) {
        let _: Result<(), _> =
            THREAD_CORE_RUNTIME_HOOKS.try_with(|slot: &Cell<Option<CoreRuntimeHooks>>| {
                slot.set(hooks);
            });
    }

    /// Returns the currently active `CoreRuntimeHooks` table on this thread.
    ///
    /// # Returns
    ///
    /// - `CoreRuntimeHooks` - Active hook table.
    #[must_use]
    pub fn active() -> CoreRuntimeHooks {
        core_active_runtime_hooks()
    }
}
