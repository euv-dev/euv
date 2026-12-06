use super::*;

/// Collected reactive scopes and lifecycle observers gathered during subtree disposal for post-borrow finalization.
pub type DisposedSubtreePayload = (Vec<Scope>, Vec<(NodeId, Rc<dyn Lifecycle>)>);

/// Collected lifecycle observers and reactive scope identifiers for a mounted subtree.
pub type SubtreeLifecycleTargets = (Vec<(NodeId, Rc<dyn Lifecycle>)>, Vec<ScopeId>);

/// Deferred re-entrant scene mutation closure queued while `SceneTree` is borrowed.
pub type DeferredSceneWrite = Box<dyn FnOnce(&mut SceneTree)>;

/// Callback invoked when a cached or asynchronously decoded network image resolves.
pub type NetworkImageCallback = Rc<dyn Fn(Option<ImageBuffer>)>;

/// One-shot callback executed when a scheduled `Context` timeout elapses.
pub type ContextTimeoutCallback = Box<dyn FnOnce()>;
