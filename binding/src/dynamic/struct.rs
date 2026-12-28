use super::*;

/// Mutable epoch-tracked reactive mirrors attached to a `DynamicUpdateHub`.
#[derive(Debug)]
pub(crate) struct DynamicHubReactiveState {
    /// Reactive runtime epoch matching all signals stored in this state.
    pub(crate) epoch: u64,
    /// Detached ownership scope holding all lazily created hub signals.
    pub(crate) owner_scope: Option<Scope>,
    /// Per-component slot revision signals keyed by trimmed slot identifier.
    pub(crate) component_revs: HashMap<String, Signal<u64>>,
    /// Per-page route revision signals keyed by normalized route path.
    pub(crate) page_revs: HashMap<String, Signal<u64>>,
    /// Route-table revision signal.
    pub(crate) routes_rev: Option<Signal<u64>>,
    /// Cumulative dynamic update telemetry signal.
    pub(crate) telemetry: Option<Signal<DynamicTelemetry>>,
    /// Most recent dispatched dynamic action event signal.
    pub(crate) last_action: Option<Signal<Option<DynamicActionEvent>>>,
    /// Live OTA hot-update connection and release status signal.
    pub(crate) hot_update_status: Option<Signal<HotUpdateLiveStatus>>,
}

/// Extension payload bridging an imperative `DynamicUpdateHub` to lazy reactive signals.
#[derive(Debug)]
pub(crate) struct DynamicHubReactiveExt {
    /// Epoch-tracked signal map and detached ownership scope.
    pub(crate) state: RefCell<DynamicHubReactiveState>,
    /// Registered `DynamicUpdateHub::on_change` listener identifier (`0` before registration).
    pub(crate) listener_id: Cell<u64>,
}

/// Mutable epoch-tracked reactive mirrors attached to a `WasmDynamicManager`.
#[derive(Debug)]
pub(crate) struct WasmManagerReactiveState {
    /// Reactive runtime epoch matching all signals stored in this state.
    pub(crate) epoch: u64,
    /// Detached ownership scope holding all lazily created manager signals.
    pub(crate) owner_scope: Option<Scope>,
    /// Per-scope lifecycle state signals keyed by `WasmDynamicScope::key()`.
    pub(crate) scope_states: HashMap<String, Signal<WasmLoadState>>,
    /// Global WASM bundle version signal.
    pub(crate) global_version: Option<Signal<u64>>,
    /// Cumulative WASM sandbox telemetry signal.
    pub(crate) telemetry: Option<Signal<WasmDynamicTelemetry>>,
    /// Most recent sandbox diagnostic log lines signal.
    pub(crate) last_logs: Option<Signal<Vec<String>>>,
}

/// Extension payload bridging an imperative `WasmDynamicManager` to lazy reactive signals.
#[derive(Debug)]
pub(crate) struct WasmManagerReactiveExt {
    /// Epoch-tracked signal map and detached ownership scope.
    pub(crate) state: RefCell<WasmManagerReactiveState>,
    /// Registered `WasmDynamicManager::on_change` listener identifier (`0` before registration).
    pub(crate) listener_id: Cell<u64>,
}
