use super::*;

/// Installs both `CoreRuntimeHooks` (into `euv-core`) and `ReactiveHostHooks` (into `euv-reactive`) once per process.
#[cold]
pub(crate) fn install_bridge_slow() {
    let reactive_hooks: &'static ReactiveHostHooks = REACTIVE_HOOKS_SLOT.get_or_init(|| {
        let mut hooks: ReactiveHostHooks = ReactiveHostHooks::default();
        hooks
            .set_capture_isolation_context(Some(bridge_capture_isolation_context))
            .set_run_isolated_in_context(Some(bridge_run_isolated_in_context))
            .set_report_isolated_fault(Some(bridge_report_isolated_fault))
            .set_report_cleanup_fault(Some(bridge_report_cleanup_fault))
            .set_is_flush_deferred(Some(bridge_is_flush_deferred))
            .set_on_flush_deferred(Some(bridge_on_flush_deferred))
            .set_on_work_scheduled(Some(bridge_on_work_scheduled))
            .set_run_flush_batch(Some(bridge_run_flush_batch))
            .set_on_runtime_reset(Some(bridge_on_runtime_reset));
        hooks
    });
    let core_hooks: &'static CoreRuntimeHooks = CORE_HOOKS_SLOT.get_or_init(|| {
        let mut hooks: CoreRuntimeHooks = CoreRuntimeHooks::default();
        hooks
            .set_has_pending_updates(Some(bridge_has_pending_updates))
            .set_flush_updates(Some(bridge_flush_updates))
            .set_batch_updates(Some(bridge_batch_updates))
            .set_after_scene_borrow_release(Some(bridge_after_scene_borrow_release))
            .set_run_in_mount_scope(Some(bridge_run_in_mount_scope))
            .set_freeze_owner_tags(Some(bridge_freeze_owner_tags))
            .set_resume_owner_tags(Some(bridge_resume_owner_tags))
            .set_current_owner_tag(Some(bridge_current_owner_tag))
            .set_register_current_owner_cleanup(Some(bridge_register_current_owner_cleanup))
            .set_is_owner_tag_frozen(Some(bridge_is_owner_tag_frozen))
            .set_is_owner_tag_in_subtree(Some(bridge_is_owner_tag_in_subtree))
            .set_dispose_owner_tag(Some(bridge_dispose_owner_tag))
            .set_on_context_state_read(Some(bridge_on_context_state_read))
            .set_on_router_read(Some(bridge_on_router_read));
        hooks
    });
    ReactiveRuntime::install_global_host_hooks(reactive_hooks);
    CoreRuntimeHooks::install_global(core_hooks);
    BRIDGE_INSTALLED.store(true, Ordering::Release);
}

/// Disposes the reactive `Scope` identified by raw `owner_tag` without requiring a boxed per-node cleanup closure.
///
/// # Arguments
///
/// - `u64` - Raw `ScopeId` tag captured from a disposed scene node.
pub(crate) fn bridge_dispose_owner_tag(tag: u64) {
    Scope::dispose_id(ScopeId::from_raw_u64(tag));
}

/// Captures the innermost active `euv-core` error boundary isolation token for `euv-reactive`.
///
/// # Returns
///
/// - `Option<ReactiveIsolationContext>` - Active isolation token if enclosed by an error boundary.
pub(crate) fn bridge_capture_isolation_context() -> Option<ReactiveIsolationContext> {
    ErrorBoundary::current_isolation_token()
}

/// Runs `operation` inside the captured error boundary isolation token.
///
/// # Arguments
///
/// - `&ReactiveIsolationContext` - Opaque isolation token captured earlier.
/// - `&mut dyn FnMut()` - Borrowed computation to isolate.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on normal return or `Err(message)` on panic.
pub(crate) fn bridge_run_isolated_in_context(
    token: &ReactiveIsolationContext,
    operation: &mut dyn FnMut(),
) -> Result<(), String> {
    ErrorBoundary::run_isolated_with_token(token, operation)
}

/// Reports a reactive effect or memo fault into the captured error boundary token.
///
/// # Arguments
///
/// - `&ReactiveIsolationContext` - Opaque isolation token captured earlier.
/// - `String` - Extracted panic payload message.
pub(crate) fn bridge_report_isolated_fault(token: &ReactiveIsolationContext, message: String) {
    ErrorBoundary::report_fault_with_token(token, FaultOrigin::ReactiveEffect, message);
}

/// Reports a scope cleanup panic into the currently active error boundary, if any.
///
/// # Arguments
///
/// - `String` - Extracted cleanup panic message.
pub(crate) fn bridge_report_cleanup_fault(message: String) {
    ErrorBoundary::report_cleanup_fault(message);
}

/// Returns `true` while a `SceneTree` write borrow is active on this thread so reactive flushes defer safely.
///
/// # Returns
///
/// - `bool` - Whether the scene tree is currently borrowed on this thread.
pub(crate) fn bridge_is_flush_deferred() -> bool {
    SceneHandle::is_thread_borrowed()
}

/// Marks a deferred reactive flush to execute immediately upon outermost `SceneTree` borrow release.
pub(crate) fn bridge_on_flush_deferred() {
    SceneHandle::defer_flush_while_borrowed();
}

/// Notifies `euv-core` that reactive work was scheduled and a new frame presentation is needed.
pub(crate) fn bridge_on_work_scheduled() {
    Context::notify_frame_needed();
}

/// Coalesces multi-effect scene mutations in `operation` under a single outer `SceneTree` write borrow.
///
/// # Arguments
///
/// - `&mut dyn FnMut()` - Multi-effect flush loop callback.
pub(crate) fn bridge_run_flush_batch(operation: &mut dyn FnMut()) {
    SceneHandle::with_ambient_batch(operation);
}

/// Resets host thread-local scene borrow, system event hub, and error boundary stacks when `ReactiveRuntime::reset()` runs.
pub(crate) fn bridge_on_runtime_reset() {
    SceneHandle::reset_thread_borrow_state();
    SystemEventSubscription::reset_thread_hub();
    ErrorBoundary::reset_thread_tls();
}

/// Returns `true` when `euv-reactive` has pending effects awaiting flush.
///
/// # Returns
///
/// - `bool` - Whether reactive effects are pending.
pub(crate) fn bridge_has_pending_updates() -> bool {
    ReactiveRuntime::has_pending_effects()
}

/// Flushes all pending reactive effects on the current thread.
pub(crate) fn bridge_flush_updates() {
    ReactiveRuntime::flush_effects();
}

/// Executes `operation` inside a coalesced reactive `batch(...)`.
///
/// # Arguments
///
/// - `&mut dyn FnMut()` - Borrowed closure performing batched state updates.
pub(crate) fn bridge_batch_updates(operation: &mut dyn FnMut()) {
    ReactiveRuntime::batch(operation);
}

/// Flushes any reactive effects deferred while `SceneTree` was borrowed on the current thread.
pub(crate) fn bridge_after_scene_borrow_release() {
    if SceneHandle::take_deferred_flush() {
        ReactiveRuntime::flush_effects();
    }
}

/// Wraps a mount closure inside a reactive `Scope`, returning its raw owner tag and disposal cleanup.
///
/// # Arguments
///
/// - `&mut dyn FnMut()` - Borrowed mount closure.
///
/// # Returns
///
/// - `CoreMountScopeResult` - Packed `ScopeId` tag and scope disposal closure.
pub(crate) fn bridge_run_in_mount_scope(operation: &mut dyn FnMut()) -> CoreMountScopeResult {
    let (scope, _): (Scope, ()) = Scope::run(|_: Scope| {
        operation();
    });
    let tag: u64 = scope.id().to_raw_u64();
    let cleanup: Box<dyn FnOnce()> = Box::new(move || {
        scope.dispose();
    });
    (Some(tag), Some(cleanup))
}

/// Freezes all currently unfrozen scopes identified by raw owner tags and returns the newly frozen tags.
///
/// # Arguments
///
/// - `&[u64]` - Candidate packed `ScopeId` owner tags.
///
/// # Returns
///
/// - `Vec<u64>` - Subset of packed `ScopeId` tags newly transitioned to frozen.
pub(crate) fn bridge_freeze_owner_tags(tags: &[u64]) -> Vec<u64> {
    let scope_ids: Vec<ScopeId> = tags.iter().copied().map(ScopeId::from_raw_u64).collect();
    ReactiveRuntime::freeze_unfrozen_scopes(&scope_ids)
        .into_iter()
        .map(|sid: ScopeId| sid.to_raw_u64())
        .collect()
}

/// Resumes previously frozen scopes identified by raw owner tags.
///
/// # Arguments
///
/// - `&[u64]` - Packed `ScopeId` tags to resume.
///
/// # Returns
///
/// - `bool` - `true` when deferred effects became dirty and need flushing.
pub(crate) fn bridge_resume_owner_tags(tags: &[u64]) -> bool {
    let scope_ids: Vec<ScopeId> = tags.iter().copied().map(ScopeId::from_raw_u64).collect();
    ReactiveRuntime::resume_scopes(&scope_ids)
}

/// Returns the packed raw owner tag of the currently active reactive `Scope`, if any.
///
/// # Returns
///
/// - `Option<u64>` - Packed `ScopeId` tag when inside a live scope.
pub(crate) fn bridge_current_owner_tag() -> Option<u64> {
    ReactiveRuntime::current_scope_id().map(|sid: ScopeId| sid.to_raw_u64())
}

/// Registers a boxed cleanup closure on the currently active reactive `Scope`, if any.
///
/// # Arguments
///
/// - `Box<dyn FnOnce()>` - Cleanup closure invoked when the active scope disposes.
pub(crate) fn bridge_register_current_owner_cleanup(cleanup: Box<dyn FnOnce()>) {
    ReactiveRuntime::on_cleanup(cleanup);
}

/// Returns `true` when the scope identified by `tag` or any ancestor scope is frozen.
///
/// # Arguments
///
/// - `u64` - Packed `ScopeId` owner tag.
///
/// # Returns
///
/// - `bool` - Whether the scope is effectively frozen.
pub(crate) fn bridge_is_owner_tag_frozen(tag: u64) -> bool {
    ReactiveRuntime::is_scope_effectively_frozen(ScopeId::from_raw_u64(tag))
}

/// Returns `true` when `candidate` equals `root` or belongs to `root`'s reactive scope subtree.
///
/// # Arguments
///
/// - `u64` - Candidate packed `ScopeId` tag.
/// - `u64` - Root packed `ScopeId` tag.
///
/// # Returns
///
/// - `bool` - Whether `candidate` is within `root`'s scope hierarchy.
pub(crate) fn bridge_is_owner_tag_in_subtree(candidate: u64, root: u64) -> bool {
    ReactiveRuntime::is_scope_in_subtree(
        ScopeId::from_raw_u64(candidate),
        ScopeId::from_raw_u64(root),
    )
}

/// Tracks a reactive dependency when an imperative `Context` getter is read inside an active reactive observer.
///
/// # Arguments
///
/// - `&Context` - Imperative context being read.
/// - `ContextStateField` - Field identifier that was read.
pub(crate) fn bridge_on_context_state_read(ctx: &Context, field: ContextStateField) {
    if !ReactiveRuntime::is_tracking_active() {
        return;
    }
    touch_context_signal_for_field(ctx, field);
}

/// Tracks a reactive dependency when `Router::path` is read inside an active reactive observer.
///
/// # Arguments
///
/// - `&Router` - Imperative router being read.
pub(crate) fn bridge_on_router_read(router: &Router) {
    if !ReactiveRuntime::is_tracking_active() {
        return;
    }
    let sig: Signal<String> = router.get_current();
    sig.with_ref(|_: &String| {});
}
