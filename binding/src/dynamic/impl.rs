use super::*;

/// Epoch-safe reactive signal management for `DynamicHubReactiveExt`.
impl DynamicHubReactiveExt {
    /// Returns or initializes the `DynamicHubReactiveExt` attached to `hub`.
    ///
    /// # Arguments
    ///
    /// - `&DynamicUpdateHub` - Target imperative hub.
    ///
    /// # Returns
    ///
    /// - `Rc<Self>` - Shared reactive extension attached to `hub`.
    pub(crate) fn for_hub(hub: &DynamicUpdateHub) -> Rc<Self> {
        let ext: Rc<Self> = hub.get_or_init_extension(|| Self {
            state: RefCell::new(DynamicHubReactiveState {
                epoch: ReactiveRuntime::current_epoch(),
                owner_scope: None,
                component_revs: HashMap::new(),
                page_revs: HashMap::new(),
                routes_rev: None,
                telemetry: None,
                last_action: None,
                hot_update_status: None,
            }),
            listener_id: Cell::new(0),
        });
        let Self { listener_id, .. } = ext.as_ref();
        if listener_id.get() == 0 {
            let weak_ext: Weak<Self> = Rc::downgrade(&ext);
            let id: u64 = hub.on_change(move |change: &DynamicHubChange| {
                if let Some(strong) = weak_ext.upgrade() {
                    strong.apply_change(change);
                }
            });
            listener_id.set(id);
        }
        ext
    }

    /// Resets cached signals whenever `ReactiveRuntime::reset()` advances the runtime epoch.
    ///
    /// # Arguments
    ///
    /// - `&mut DynamicHubReactiveState` - Mutable extension state.
    /// - `u64` - Active reactive runtime epoch.
    ///
    /// # Returns
    ///
    /// - `Scope` - Live detached scope for allocating signals in `current_epoch`.
    fn ensure_epoch_scope(guard: &mut DynamicHubReactiveState, current_epoch: u64) -> Scope {
        if guard.epoch != current_epoch {
            guard.epoch = current_epoch;
            let _: Option<Scope> = guard.owner_scope.take();
            guard.component_revs.clear();
            guard.page_revs.clear();
            guard.routes_rev = None;
            guard.telemetry = None;
            guard.last_action = None;
            guard.hot_update_status = None;
        }
        if let Some(scope) = guard.owner_scope {
            return scope;
        }
        let created: Scope = Scope::new_detached();
        guard.owner_scope = Some(created);
        created
    }

    /// Pushes an imperative `DynamicHubChange` into any materialized signal on the active runtime epoch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Extension reference.
    /// - `&DynamicHubChange` - Change notification emitted by `DynamicUpdateHub`.
    pub(crate) fn apply_change(&self, change: &DynamicHubChange) {
        let Self { state, .. } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        match change {
            DynamicHubChange::Component { id, revision } => {
                let sig_opt: Option<Signal<u64>> =
                    state
                        .try_borrow()
                        .ok()
                        .and_then(|guard: Ref<'_, DynamicHubReactiveState>| {
                            if guard.epoch == current_epoch {
                                guard.component_revs.get(id).copied()
                            } else {
                                None
                            }
                        });
                if let Some(sig) = sig_opt {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(*revision);
                    });
                }
            }
            DynamicHubChange::Page { route, revision } => {
                let sig_opt: Option<Signal<u64>> =
                    state
                        .try_borrow()
                        .ok()
                        .and_then(|guard: Ref<'_, DynamicHubReactiveState>| {
                            if guard.epoch == current_epoch {
                                guard.page_revs.get(route).copied()
                            } else {
                                None
                            }
                        });
                if let Some(sig) = sig_opt {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(*revision);
                    });
                }
            }
            DynamicHubChange::Routes { revision } => {
                let sig_opt: Option<Signal<u64>> =
                    state
                        .try_borrow()
                        .ok()
                        .and_then(|guard: Ref<'_, DynamicHubReactiveState>| {
                            if guard.epoch == current_epoch {
                                guard.routes_rev
                            } else {
                                None
                            }
                        });
                if let Some(sig) = sig_opt {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(*revision);
                    });
                }
            }
            DynamicHubChange::Telemetry(next_tel) => {
                let sig_opt: Option<Signal<DynamicTelemetry>> =
                    state
                        .try_borrow()
                        .ok()
                        .and_then(|guard: Ref<'_, DynamicHubReactiveState>| {
                            if guard.epoch == current_epoch {
                                guard.telemetry
                            } else {
                                None
                            }
                        });
                if let Some(sig) = sig_opt {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(*next_tel);
                    });
                }
            }
            DynamicHubChange::LastAction(next_action) => {
                let sig_opt: Option<Signal<Option<DynamicActionEvent>>> = state
                    .try_borrow()
                    .ok()
                    .and_then(|guard: Ref<'_, DynamicHubReactiveState>| {
                        if guard.epoch == current_epoch {
                            guard.last_action
                        } else {
                            None
                        }
                    });
                if let Some(sig) = sig_opt {
                    let cloned: Option<DynamicActionEvent> = next_action.clone();
                    ReactiveRuntime::untracked(|| {
                        sig.set(cloned);
                    });
                }
            }
            DynamicHubChange::HotUpdateStatus(next_status) => {
                let sig_opt: Option<Signal<HotUpdateLiveStatus>> = state
                    .try_borrow()
                    .ok()
                    .and_then(|guard: Ref<'_, DynamicHubReactiveState>| {
                        if guard.epoch == current_epoch {
                            guard.hot_update_status
                        } else {
                            None
                        }
                    });
                if let Some(sig) = sig_opt {
                    let cloned: HotUpdateLiveStatus = next_status.clone();
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(cloned);
                    });
                }
            }
        }
    }
}

/// Releases detached signals owned by `DynamicHubReactiveExt` when the hub drops.
impl Drop for DynamicHubReactiveExt {
    /// Disposes `owner_scope` if still on the active reactive runtime epoch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable extension reference being dropped.
    fn drop(&mut self) {
        let Self { state, .. } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let to_dispose: Option<Scope> = state.try_borrow_mut().ok().and_then(
            |mut guard: RefMut<'_, DynamicHubReactiveState>| {
                let scope_opt: Option<Scope> = guard.owner_scope.take();
                guard.component_revs.clear();
                guard.page_revs.clear();
                guard.routes_rev = None;
                guard.telemetry = None;
                guard.last_action = None;
                guard.hot_update_status = None;
                if guard.epoch == current_epoch {
                    scope_opt
                } else {
                    None
                }
            },
        );
        if let Some(scope) = to_dispose {
            scope.dispose();
        }
    }
}

/// Implements lazy reactive signal mirrors on pure imperative `DynamicUpdateHub`.
impl ReactiveDynamicHubExt for DynamicUpdateHub {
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
    fn component_revision_signal(&self, id: &str) -> Signal<u64> {
        ReactiveBridge::ensure_installed();
        let key: String = id.trim().to_string();
        let ext: Rc<DynamicHubReactiveExt> = DynamicHubReactiveExt::for_hub(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: u64 = self.component_revision(&key);
        let DynamicHubReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let scope: Scope = DynamicHubReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(&sig) = guard.component_revs.get(&key) {
                return sig;
            }
            let created: Signal<u64> =
                scope.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            let _: Option<Signal<u64>> = guard.component_revs.insert(key, created);
            return created;
        }
        Signal::new(initial)
    }

    /// Returns the reactive revision `Signal<u64>` for page `route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Page route path.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Page route revision signal.
    fn page_revision_signal(&self, route: &str) -> Signal<u64> {
        ReactiveBridge::ensure_installed();
        let key: String = normalize_route_key(route);
        let ext: Rc<DynamicHubReactiveExt> = DynamicHubReactiveExt::for_hub(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: u64 = self.page_revision(&key);
        let DynamicHubReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let scope: Scope = DynamicHubReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(&sig) = guard.page_revs.get(&key) {
                return sig;
            }
            let created: Signal<u64> =
                scope.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            let _: Option<Signal<u64>> = guard.page_revs.insert(key, created);
            return created;
        }
        Signal::new(initial)
    }

    /// Returns the reactive revision `Signal<u64>` bumped whenever dynamic routes change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Dynamic route-table revision signal.
    fn routes_signal(&self) -> Signal<u64> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<DynamicHubReactiveExt> = DynamicHubReactiveExt::for_hub(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: u64 = self.routes_revision();
        let DynamicHubReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let scope: Scope = DynamicHubReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(sig) = guard.routes_rev {
                return sig;
            }
            let created: Signal<u64> =
                scope.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            guard.routes_rev = Some(created);
            return created;
        }
        Signal::new(initial)
    }

    /// Returns the reactive `Signal<DynamicTelemetry>` tracking cumulative dynamic update metrics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<DynamicTelemetry>` - Reactive telemetry signal.
    fn telemetry(&self) -> Signal<DynamicTelemetry> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<DynamicHubReactiveExt> = DynamicHubReactiveExt::for_hub(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: DynamicTelemetry = self.telemetry_snapshot();
        let DynamicHubReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let scope: Scope = DynamicHubReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(sig) = guard.telemetry {
                return sig;
            }
            let created: Signal<DynamicTelemetry> =
                scope.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            guard.telemetry = Some(created);
            return created;
        }
        Signal::new(initial)
    }

    /// Returns the reactive `Signal<Option<DynamicActionEvent>>` carrying the latest dispatched action.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<DynamicActionEvent>>` - Reactive latest action signal.
    fn last_action(&self) -> Signal<Option<DynamicActionEvent>> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<DynamicHubReactiveExt> = DynamicHubReactiveExt::for_hub(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: Option<DynamicActionEvent> = self.last_action_event();
        let DynamicHubReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let scope: Scope = DynamicHubReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(sig) = guard.last_action {
                return sig;
            }
            let created: Signal<Option<DynamicActionEvent>> =
                scope.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            guard.last_action = Some(created);
            return created;
        }
        Signal::new(initial)
    }

    /// Returns the reactive `Signal<HotUpdateLiveStatus>` tracking live OTA streaming state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<HotUpdateLiveStatus>` - Reactive live hot-update status signal.
    fn hot_update_status_signal(&self) -> Signal<HotUpdateLiveStatus> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<DynamicHubReactiveExt> = DynamicHubReactiveExt::for_hub(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: HotUpdateLiveStatus = self.hot_update_status();
        let DynamicHubReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let scope: Scope = DynamicHubReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(sig) = guard.hot_update_status {
                return sig;
            }
            let created: Signal<HotUpdateLiveStatus> =
                scope.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            guard.hot_update_status = Some(created);
            return created;
        }
        Signal::new(initial)
    }
}

/// Epoch-safe reactive signal management for `WasmManagerReactiveExt`.
impl WasmManagerReactiveExt {
    /// Returns or initializes the `WasmManagerReactiveExt` attached to `manager`.
    ///
    /// # Arguments
    ///
    /// - `&WasmDynamicManager` - Target imperative manager.
    ///
    /// # Returns
    ///
    /// - `Rc<Self>` - Shared reactive extension attached to `manager`.
    pub(crate) fn for_manager(manager: &WasmDynamicManager) -> Rc<Self> {
        let ext: Rc<Self> = manager.get_or_init_extension(|| Self {
            state: RefCell::new(WasmManagerReactiveState {
                epoch: ReactiveRuntime::current_epoch(),
                owner_scope: None,
                scope_states: HashMap::new(),
                global_version: None,
                telemetry: None,
                last_logs: None,
            }),
            listener_id: Cell::new(0),
        });
        let Self { listener_id, .. } = ext.as_ref();
        if listener_id.get() == 0 {
            let weak_ext: Weak<Self> = Rc::downgrade(&ext);
            let id: u64 = manager.on_change(move |change: &WasmManagerChange| {
                if let Some(strong) = weak_ext.upgrade() {
                    strong.apply_change(change);
                }
            });
            listener_id.set(id);
        }
        ext
    }

    /// Resets cached signals whenever `ReactiveRuntime::reset()` advances the runtime epoch.
    ///
    /// # Arguments
    ///
    /// - `&mut WasmManagerReactiveState` - Mutable extension state.
    /// - `u64` - Active reactive runtime epoch.
    ///
    /// # Returns
    ///
    /// - `Scope` - Detached scope for allocating signals in `current_epoch`.
    fn ensure_epoch_scope(guard: &mut WasmManagerReactiveState, current_epoch: u64) -> Scope {
        if guard.epoch != current_epoch {
            guard.epoch = current_epoch;
            let _: Option<Scope> = guard.owner_scope.take();
            guard.scope_states.clear();
            guard.global_version = None;
            guard.telemetry = None;
            guard.last_logs = None;
        }
        if let Some(scope) = guard.owner_scope {
            return scope;
        }
        let created: Scope = Scope::new_detached();
        guard.owner_scope = Some(created);
        created
    }

    /// Pushes an imperative `WasmManagerChange` into any materialized signal on the active runtime epoch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Extension reference.
    /// - `&WasmManagerChange` - Change notification emitted by `WasmDynamicManager`.
    pub(crate) fn apply_change(&self, change: &WasmManagerChange) {
        let Self { state, .. } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        match change {
            WasmManagerChange::ScopeState {
                scope_key,
                state: next_state,
            } => {
                let sig_opt: Option<Signal<WasmLoadState>> =
                    state
                        .try_borrow()
                        .ok()
                        .and_then(|guard: Ref<'_, WasmManagerReactiveState>| {
                            if guard.epoch == current_epoch {
                                guard.scope_states.get(scope_key).copied()
                            } else {
                                None
                            }
                        });
                if let Some(sig) = sig_opt {
                    let cloned: WasmLoadState = next_state.clone();
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(cloned);
                    });
                }
            }
            WasmManagerChange::GlobalVersion(version) => {
                let sig_opt: Option<Signal<u64>> =
                    state
                        .try_borrow()
                        .ok()
                        .and_then(|guard: Ref<'_, WasmManagerReactiveState>| {
                            if guard.epoch == current_epoch {
                                guard.global_version
                            } else {
                                None
                            }
                        });
                if let Some(sig) = sig_opt {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(*version);
                    });
                }
            }
            WasmManagerChange::Telemetry(next_tel) => {
                let sig_opt: Option<Signal<WasmDynamicTelemetry>> = state
                    .try_borrow()
                    .ok()
                    .and_then(|guard: Ref<'_, WasmManagerReactiveState>| {
                        if guard.epoch == current_epoch {
                            guard.telemetry
                        } else {
                            None
                        }
                    });
                if let Some(sig) = sig_opt {
                    ReactiveRuntime::untracked(|| {
                        let _: bool = sig.set_if_changed(*next_tel);
                    });
                }
            }
            WasmManagerChange::LastLogs(next_logs) => {
                let sig_opt: Option<Signal<Vec<String>>> =
                    state
                        .try_borrow()
                        .ok()
                        .and_then(|guard: Ref<'_, WasmManagerReactiveState>| {
                            if guard.epoch == current_epoch {
                                guard.last_logs
                            } else {
                                None
                            }
                        });
                if let Some(sig) = sig_opt {
                    let cloned: Vec<String> = next_logs.clone();
                    ReactiveRuntime::untracked(|| {
                        sig.set(cloned);
                    });
                }
            }
        }
    }
}

/// Releases detached signals owned by `WasmManagerReactiveExt` when the manager drops.
impl Drop for WasmManagerReactiveExt {
    /// Disposes `owner_scope` if still on the active reactive runtime epoch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable extension reference being dropped.
    fn drop(&mut self) {
        let Self { state, .. } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let to_dispose: Option<Scope> = state.try_borrow_mut().ok().and_then(
            |mut guard: RefMut<'_, WasmManagerReactiveState>| {
                let scope_opt: Option<Scope> = guard.owner_scope.take();
                guard.scope_states.clear();
                guard.global_version = None;
                guard.telemetry = None;
                guard.last_logs = None;
                if guard.epoch == current_epoch {
                    scope_opt
                } else {
                    None
                }
            },
        );
        if let Some(scope) = to_dispose {
            scope.dispose();
        }
    }
}

/// Implements lazy reactive signal mirrors on pure imperative `WasmDynamicManager`.
impl ReactiveWasmDynamicExt for WasmDynamicManager {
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
    fn state_signal(&self, scope: &WasmDynamicScope) -> Signal<WasmLoadState> {
        ReactiveBridge::ensure_installed();
        let key: String = scope.key();
        let ext: Rc<WasmManagerReactiveExt> = WasmManagerReactiveExt::for_manager(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: WasmLoadState = self.load_state(scope);
        let WasmManagerReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let owner: Scope =
                WasmManagerReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(&sig) = guard.scope_states.get(&key) {
                return sig;
            }
            let created: Signal<WasmLoadState> =
                owner.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            let _: Option<Signal<WasmLoadState>> = guard.scope_states.insert(key, created);
            return created;
        }
        Signal::new(initial)
    }

    /// Returns the reactive `Signal<u64>` tracking the active global WASM bundle version.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Reactive global WASM version signal.
    fn global_version_signal(&self) -> Signal<u64> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<WasmManagerReactiveExt> = WasmManagerReactiveExt::for_manager(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: u64 = self.global_version();
        let WasmManagerReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let owner: Scope =
                WasmManagerReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(sig) = guard.global_version {
                return sig;
            }
            let created: Signal<u64> =
                owner.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            guard.global_version = Some(created);
            return created;
        }
        Signal::new(initial)
    }

    /// Returns the reactive `Signal<WasmDynamicTelemetry>` tracking cumulative sandbox telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Signal<WasmDynamicTelemetry>` - Reactive WASM telemetry signal.
    fn telemetry(&self) -> Signal<WasmDynamicTelemetry> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<WasmManagerReactiveExt> = WasmManagerReactiveExt::for_manager(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: WasmDynamicTelemetry = self.telemetry_snapshot();
        let WasmManagerReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let owner: Scope =
                WasmManagerReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(sig) = guard.telemetry {
                return sig;
            }
            let created: Signal<WasmDynamicTelemetry> =
                owner.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            guard.telemetry = Some(created);
            return created;
        }
        Signal::new(initial)
    }

    /// Returns the reactive `Signal<Vec<String>>` holding diagnostic log lines from the latest execution.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<String>>` - Reactive diagnostic logs signal.
    fn last_logs(&self) -> Signal<Vec<String>> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<WasmManagerReactiveExt> = WasmManagerReactiveExt::for_manager(self);
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let initial: Vec<String> = self.last_logs_snapshot();
        let WasmManagerReactiveExt { state, .. } = ext.as_ref();
        if let Ok(mut guard) = state.try_borrow_mut() {
            let owner: Scope =
                WasmManagerReactiveExt::ensure_epoch_scope(&mut guard, current_epoch);
            if let Some(sig) = guard.last_logs {
                return sig;
            }
            let created: Signal<Vec<String>> =
                owner.enter(|| ReactiveRuntime::untracked(|| Signal::new(initial)));
            guard.last_logs = Some(created);
            return created;
        }
        Signal::new(initial)
    }
}

/// Implements the reactive `Signal<String>` route constructor on `DynamicPageOutlet`.
impl ReactiveDynamicPageOutletExt for DynamicPageOutlet {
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
    fn new(route: Signal<String>, fallback: Rc<dyn Fn(&str) -> NodeId>) -> Self {
        ReactiveBridge::ensure_installed();
        let route_source: DynamicRouteReadFn = Rc::new(move || route.get_untracked());
        let route_subscribe: DynamicRouteSubscribeFn = Rc::new(move |trigger: Rc<dyn Fn()>| {
            let mut initialized: bool = false;
            let (scope, _): (Scope, Effect) = Scope::run_detached(|_: Scope| {
                Effect::new(move || {
                    let _: String = route.get();
                    if !initialized {
                        initialized = true;
                        return;
                    }
                    trigger();
                })
            });
            Box::new(move || {
                scope.dispose();
            })
        });
        Self::from_source(route_source, route_subscribe, fallback)
    }
}
