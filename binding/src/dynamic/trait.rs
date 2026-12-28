use super::*;

/// Reactive signal accessors on pure imperative `DynamicUpdateHub`.
pub trait ReactiveDynamicHubExt {
    /// Returns the reactive revision `Signal<u64>` for component slot `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Component slot identifier.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Component slot revision signal.
    #[must_use]
    fn component_revision_signal(&self, id: &str) -> Signal<u64>;

    /// Returns the reactive revision `Signal<u64>` for page `route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Target page route path.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Page route revision signal.
    #[must_use]
    fn page_revision_signal(&self, route: &str) -> Signal<u64>;

    /// Returns the reactive revision `Signal<u64>` bumped whenever dynamic routes change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Dynamic route table revision signal.
    #[must_use]
    fn routes_signal(&self) -> Signal<u64>;

    /// Returns the reactive `Signal<DynamicTelemetry>` tracking applied updates, rollbacks, and rejections.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<DynamicTelemetry>` - Reactive dynamic update telemetry signal.
    #[must_use]
    fn telemetry(&self) -> Signal<DynamicTelemetry>;

    /// Returns the reactive `Signal<Option<DynamicActionEvent>>` carrying the latest dispatched action.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<DynamicActionEvent>>` - Reactive latest action signal.
    #[must_use]
    fn last_action(&self) -> Signal<Option<DynamicActionEvent>>;

    /// Returns the reactive `Signal<HotUpdateLiveStatus>` tracking live OTA streaming state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<HotUpdateLiveStatus>` - Reactive hot-update live status signal.
    #[must_use]
    fn hot_update_status_signal(&self) -> Signal<HotUpdateLiveStatus>;
}

/// Reactive signal accessors on pure imperative `WasmDynamicManager`.
pub trait ReactiveWasmDynamicExt {
    /// Returns the reactive `Signal<WasmLoadState>` tracking load lifecycle for `scope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&WasmDynamicScope` - Target dynamic WASM scope.
    ///
    /// # Returns
    ///
    /// - `Signal<WasmLoadState>` - Reactive load-state signal.
    #[must_use]
    fn state_signal(&self, scope: &WasmDynamicScope) -> Signal<WasmLoadState>;

    /// Returns the reactive `Signal<u64>` tracking the active global WASM bundle version.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Reactive global WASM version signal.
    #[must_use]
    fn global_version_signal(&self) -> Signal<u64>;

    /// Returns the reactive `Signal<WasmDynamicTelemetry>` tracking cumulative sandbox telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Signal<WasmDynamicTelemetry>` - Reactive WASM telemetry signal.
    #[must_use]
    fn telemetry(&self) -> Signal<WasmDynamicTelemetry>;

    /// Returns the reactive `Signal<Vec<String>>` holding diagnostic log lines from the latest execution.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<String>>` - Reactive diagnostic logs signal.
    #[must_use]
    fn last_logs(&self) -> Signal<Vec<String>>;
}

/// Reactive route-signal constructor extension on `DynamicPageOutlet`.
pub trait ReactiveDynamicPageOutletExt {
    /// Creates a `DynamicPageOutlet` driven reactively by `route: Signal<String>`.
    ///
    /// # Arguments
    ///
    /// - `Signal<String>` - Reactive active route path signal.
    /// - `Rc<dyn Fn(&str) -> NodeId>` - Compiled fallback route builder closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed dynamic page outlet.
    #[must_use]
    fn new(route: Signal<String>, fallback: Rc<dyn Fn(&str) -> NodeId>) -> Self;
}
