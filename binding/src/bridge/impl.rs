use super::*;

/// Bridge installation API for `ReactiveBridge`.
impl ReactiveBridge {
    /// Ensures both `CoreRuntimeHooks` and `ReactiveHostHooks` are installed for the current process.
    #[inline(always)]
    pub fn ensure_installed() {
        if BRIDGE_INSTALLED.load(Ordering::Relaxed) {
            return;
        }
        install_bridge_slow();
    }

    /// Returns whether the `euv-binding` hooks have been installed in this process.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` after `ensure_installed` has completed.
    #[must_use]
    #[inline(always)]
    pub fn is_installed() -> bool {
        BRIDGE_INSTALLED.load(Ordering::Acquire)
    }
}
