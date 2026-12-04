use super::*;

/// Atomic cancellation operations for `CancelToken`.
impl CancelToken {
    /// Creates an active (non-cancelled) `CancelToken`.
    ///
    /// # Returns
    ///
    /// - `Self` - Fresh active cancellation token.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Arc::new(AtomicU8::new(0)),
        }
    }

    /// Signals cancellation so queued or in-flight work can abort cooperatively.
    pub fn cancel(&self) {
        let Self { state, .. } = self;
        state.store(1, Ordering::Release);
    }

    /// Returns `true` when `cancel` has been signaled on this token.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this token has been cancelled.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        let Self { state, .. } = self;
        state.load(Ordering::Acquire) != 0
    }
}
