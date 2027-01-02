use super::*;

/// Pluggable runtime bridge hooks allowing an external reactive layer (such as `euv-binding`) to integrate with pure imperative `euv-core`.
#[derive(Clone, Copy, CustomDebug, Data, Default)]
pub struct CoreRuntimeHooks {
    /// Returns `true` when the attached update engine has queued updates awaiting flush.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) has_pending_updates: Option<fn() -> bool>,
    /// Flushes all pending updates in the attached update engine.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) flush_updates: Option<fn()>,
    /// Runs a borrowed closure inside a coalesced update batch.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) batch_updates: Option<CoreBatchUpdatesHook>,
    /// Invoked whenever the outermost `SceneTree` borrow releases on the current thread.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) after_scene_borrow_release: Option<fn()>,
    /// Wraps `App::mount` execution inside an attached ownership scope returning `(owner_tag, mount_cleanup)`.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) run_in_mount_scope: Option<CoreRunInMountScopeHook>,
    /// Freezes all unfrozen owner tags in a slice and returns the newly frozen tags.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) freeze_owner_tags: Option<CoreFreezeOwnerTagsHook>,
    /// Resumes previously frozen owner tags and returns `true` when deferred updates need flushing.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) resume_owner_tags: Option<CoreResumeOwnerTagsHook>,
    /// Returns the currently active owner tag on this thread, if any.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) current_owner_tag: Option<fn() -> Option<u64>>,
    /// Registers a cleanup closure on the currently active owner scope, if any.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) register_current_owner_cleanup: Option<CoreRegisterOwnerCleanupHook>,
    /// Returns `true` when `tag` or an enclosing owner is currently frozen.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) is_owner_tag_frozen: Option<fn(u64) -> bool>,
    /// Returns `true` when `candidate` equals `root` or belongs to `root`'s owner subtree.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) is_owner_tag_in_subtree: Option<fn(u64, u64) -> bool>,
    /// Disposes a reactive owner scope identified by its raw `owner_tag` without allocating per-node cleanup closures.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) dispose_owner_tag: Option<fn(u64)>,
    /// Notified on imperative `Context` field reads so a reactive bridge can lazily track dependencies.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) on_context_state_read: Option<CoreContextStateReadHook>,
    /// Notified on imperative `Router::path` reads so a reactive bridge can lazily track dependencies.
    #[debug(skip)]
    #[get(type(copy))]
    pub(crate) on_router_read: Option<CoreRouterReadHook>,
}
