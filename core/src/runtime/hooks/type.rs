use super::*;

/// Optional boxed cleanup callback produced when a host runtime scope wraps a mount closure.
pub type CoreMountCleanup = Option<Box<dyn FnOnce()>>;

/// Tuple returned by `CoreRunInMountScopeHook` carrying the optional owner tag and optional mount cleanup.
pub type CoreMountScopeResult = (Option<u64>, CoreMountCleanup);

/// Tuple returned by `core_run_in_mount_scope` carrying optional owner tag, optional cleanup, and return value.
pub type CoreScopedMountOutput<ReturnValue> = (Option<u64>, CoreMountCleanup, ReturnValue);

/// Hook callback executing a borrowed closure inside a coalesced reactive batch.
pub type CoreBatchUpdatesHook = fn(&mut dyn FnMut());

/// Hook callback executing a borrowed mount closure inside a host ownership scope, returning `(owner_tag, mount_cleanup)`.
pub type CoreRunInMountScopeHook = fn(&mut dyn FnMut()) -> CoreMountScopeResult;

/// Hook callback freezing all currently unfrozen owner tags in the provided slice and returning the newly frozen subset.
pub type CoreFreezeOwnerTagsHook = fn(&[u64]) -> Vec<u64>;

/// Hook callback resuming previously frozen owner tags, returning `true` when deferred updates became dirty.
pub type CoreResumeOwnerTagsHook = fn(&[u64]) -> bool;

/// Hook callback registering a cleanup closure on the currently active ambient owner scope, if any.
pub type CoreRegisterOwnerCleanupHook = fn(Box<dyn FnOnce()>);

/// Hook callback notifying an attached reactive bridge whenever a `Context` imperative field is read.
pub type CoreContextStateReadHook = fn(&Context, ContextStateField);

/// Hook callback notifying an attached reactive bridge whenever a `Router` path is read.
pub type CoreRouterReadHook = fn(&Router);
