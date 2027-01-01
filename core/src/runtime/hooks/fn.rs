use super::*;

/// Returns the active `CoreRuntimeHooks`, preferring per-thread overrides over process-wide hooks.
///
/// # Returns
///
/// - `CoreRuntimeHooks` - Active hook table (all `None` in pure imperative mode).
#[must_use]
#[inline(always)]
pub(crate) fn core_active_runtime_hooks() -> CoreRuntimeHooks {
    if let Ok(Some(local_hooks)) = THREAD_CORE_RUNTIME_HOOKS.try_with(Cell::get) {
        return local_hooks;
    }
    let ptr: *mut CoreRuntimeHooks = GLOBAL_CORE_RUNTIME_HOOKS.load(Ordering::Acquire);
    if ptr.is_null() {
        CoreRuntimeHooks::default()
    } else {
        // SAFETY: `GLOBAL_CORE_RUNTIME_HOOKS` only stores `&'static CoreRuntimeHooks` pointers registered via `CoreRuntimeHooks::install_global`.
        unsafe { *ptr }
    }
}

/// Returns `true` when an attached runtime layer reports queued pending updates.
///
/// # Returns
///
/// - `bool` - `true` when updates are pending flush (`false` in pure imperative mode).
#[must_use]
#[inline(always)]
pub(crate) fn core_has_pending_updates() -> bool {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    hooks
        .get_has_pending_updates()
        .is_some_and(|hook: fn() -> bool| hook())
}

/// Flushes pending updates in the attached runtime layer (no-op in pure imperative mode).
#[inline(always)]
pub(crate) fn core_flush_updates() {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    if let Some(hook) = hooks.get_flush_updates() {
        hook();
    }
}

/// Runs `operation` inside a coalesced update batch if a runtime bridge is installed, or invokes it directly otherwise.
///
/// # Arguments
///
/// - `CallbackFn` - Closure to execute.
#[inline]
pub(crate) fn core_batch_updates<CallbackFn>(operation: CallbackFn)
where
    CallbackFn: FnOnce(),
{
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    let Some(batch_hook) = hooks.get_batch_updates() else {
        operation();
        return;
    };
    let mut op_slot: Option<CallbackFn> = Some(operation);
    batch_hook(&mut || {
        if let Some(func) = op_slot.take() {
            func();
        }
    });
    if let Some(func) = op_slot.take() {
        func();
    }
}

/// Notifies the attached runtime layer that the outermost `SceneTree` borrow has exited.
#[inline(always)]
pub(crate) fn core_after_scene_borrow_release() {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    if let Some(hook) = hooks.get_after_scene_borrow_release() {
        hook();
    }
}

/// Executes `operation` inside a mount ownership scope when a runtime bridge is installed, or runs directly in pure imperative mode.
///
/// # Arguments
///
/// - `CallbackFn` - Mount closure producing a mounted value.
///
/// # Returns
///
/// - `CoreScopedMountOutput<ReturnValue>` - Optional owner tag, optional cleanup closure, and closure return value.
pub(crate) fn core_run_in_mount_scope<CallbackFn, ReturnValue>(
    operation: CallbackFn,
) -> CoreScopedMountOutput<ReturnValue>
where
    CallbackFn: FnOnce() -> ReturnValue,
    ReturnValue: Default,
{
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    let Some(mount_hook) = hooks.get_run_in_mount_scope() else {
        return (None, None, operation());
    };
    let mut op_slot: Option<CallbackFn> = Some(operation);
    let mut out_slot: Option<ReturnValue> = None;
    let (owner_tag, cleanup): CoreMountScopeResult = mount_hook(&mut || {
        if let Some(func) = op_slot.take() {
            out_slot = Some(func());
        }
    });
    let value: ReturnValue = match out_slot {
        Some(resolved) => resolved,
        None => match op_slot.take() {
            Some(func) => func(),
            None => ReturnValue::default(),
        },
    };
    (owner_tag, cleanup, value)
}

/// Disposes an attached reactive owner scope identified by `tag` via the active runtime bridge.
///
/// # Arguments
///
/// - `u64` - Raw owner scope tag captured from a disposed scene node.
#[inline(always)]
pub(crate) fn core_dispose_owner_tag(tag: u64) {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    if let Some(hook) = hooks.get_dispose_owner_tag() {
        hook(tag);
    }
}

/// Freezes all currently unfrozen owner tags in `tags` via the attached runtime bridge.
///
/// # Arguments
///
/// - `&[u64]` - Candidate owner tags collected from the scene graph and mount root.
///
/// # Returns
///
/// - `Vec<u64>` - Subset of owner tags newly transitioned to frozen (empty in pure imperative mode).
#[must_use]
pub(crate) fn core_freeze_owner_tags(tags: &[u64]) -> Vec<u64> {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    match hooks.get_freeze_owner_tags() {
        Some(hook) => hook(tags),
        None => Vec::new(),
    }
}

/// Resumes previously frozen owner tags via the attached runtime bridge.
///
/// # Arguments
///
/// - `&[u64]` - Owner tags to resume.
///
/// # Returns
///
/// - `bool` - `true` when resuming scheduled deferred updates (`false` in pure imperative mode).
#[must_use]
pub(crate) fn core_resume_owner_tags(tags: &[u64]) -> bool {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    hooks
        .get_resume_owner_tags()
        .is_some_and(|hook: CoreResumeOwnerTagsHook| hook(tags))
}

/// Returns the currently active owner tag on this thread, if a runtime bridge is installed and a scope is active.
///
/// # Returns
///
/// - `Option<u64>` - Active owner tag or `None`.
#[must_use]
#[inline(always)]
pub(crate) fn core_current_owner_tag() -> Option<u64> {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    hooks
        .get_current_owner_tag()
        .and_then(|hook: fn() -> Option<u64>| hook())
}

/// Registers a cleanup callback on the currently active owner scope if a runtime bridge is installed.
///
/// # Arguments
///
/// - `CallbackFn` - Cleanup callback to register.
pub(crate) fn core_register_current_owner_cleanup<CallbackFn>(cleanup: CallbackFn)
where
    CallbackFn: FnOnce() + 'static,
{
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    if let Some(hook) = hooks.get_register_current_owner_cleanup() {
        hook(Box::new(cleanup));
    }
}

/// Returns `true` when `tag` or any ancestor owner is currently frozen.
///
/// # Arguments
///
/// - `u64` - Opaque owner tag to query.
///
/// # Returns
///
/// - `bool` - `true` when frozen (`false` in pure imperative mode).
#[must_use]
#[inline(always)]
pub(crate) fn core_is_owner_tag_frozen(tag: u64) -> bool {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    hooks
        .get_is_owner_tag_frozen()
        .is_some_and(|hook: fn(u64) -> bool| hook(tag))
}

/// Returns `true` when `candidate` equals `root` or belongs to `root`'s owner subtree.
///
/// # Arguments
///
/// - `u64` - Candidate owner tag.
/// - `u64` - Root owner tag.
///
/// # Returns
///
/// - `bool` - `true` when `candidate` is inside `root`'s subtree.
#[must_use]
#[inline(always)]
pub(crate) fn core_is_owner_tag_in_subtree(candidate: u64, root: u64) -> bool {
    if candidate == root {
        return true;
    }
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    hooks
        .get_is_owner_tag_in_subtree()
        .is_some_and(|hook: fn(u64, u64) -> bool| hook(candidate, root))
}

/// Notifies an attached runtime bridge that `field` was read from `ctx` so reactive observers can subscribe lazily.
///
/// # Arguments
///
/// - `&Context` - Context whose imperative field was read.
/// - `ContextStateField` - Field discriminant read.
#[inline(always)]
pub(crate) fn core_on_context_state_read(ctx: &Context, field: ContextStateField) {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    if let Some(hook) = hooks.get_on_context_state_read() {
        hook(ctx, field);
    }
}

/// Notifies an attached runtime bridge that `router`'s active path was read so reactive observers can subscribe lazily.
///
/// # Arguments
///
/// - `&Router` - Router whose active path was read.
#[inline(always)]
pub(crate) fn core_on_router_read(router: &Router) {
    let hooks: CoreRuntimeHooks = core_active_runtime_hooks();
    if let Some(hook) = hooks.get_on_router_read() {
        hook(router);
    }
}
