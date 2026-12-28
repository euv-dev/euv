use super::*;

/// Reactive signal accessors on pure imperative `App`.
pub trait ReactiveAppExt {
    /// Returns the reactive `Signal<Option<DeepLinkEvent>>` carrying the latest deep-link event.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<DeepLinkEvent>>` - Reactive deep-link signal.
    #[must_use]
    fn get_deep_link(&self) -> Signal<Option<DeepLinkEvent>>;

    /// Returns the reactive `Signal<AppState>` tracking application foreground/background lifecycle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive lifecycle state signal.
    #[must_use]
    fn app_state_signal(&self) -> Signal<AppState>;

    /// Returns the reactive `Signal<SafeAreaInsets>` tracking display safe-area insets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive safe-area signal.
    #[must_use]
    fn safe_area_signal(&self) -> Signal<SafeAreaInsets>;

    /// Returns the reactive `Signal<bool>` tracking immersive fullscreen mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive immersive fullscreen signal.
    #[must_use]
    fn immersive_fullscreen_signal(&self) -> Signal<bool>;
}

/// Reactive route signal extension on pure imperative `Router`.
pub trait ReactiveRouterExt {
    /// Returns the bidirectional reactive `Signal<String>` synchronized with this router's active path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Bidirectional current-route signal.
    #[must_use]
    fn get_current(&self) -> Signal<String>;
}
