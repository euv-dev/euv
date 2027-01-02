use super::*;

/// Collected disposal cleanups, lifecycle observers, and owner scope tags gathered during subtree disposal for post-borrow finalization.
pub type DisposedSubtreePayload = (
    Vec<Box<dyn FnOnce()>>,
    Vec<(NodeId, Rc<dyn Lifecycle>)>,
    Vec<u64>,
);

/// Collected lifecycle observers and opaque owner tags for a mounted subtree.
pub type SubtreeLifecycleTargets = (Vec<(NodeId, Rc<dyn Lifecycle>)>, Vec<u64>);

/// Deferred re-entrant scene mutation closure queued while `SceneTree` is borrowed.
pub type DeferredSceneWrite = Box<dyn FnOnce(&mut SceneTree)>;

/// Callback invoked when a cached or asynchronously decoded network image resolves.
pub type NetworkImageCallback = Rc<dyn Fn(Option<ImageBuffer>)>;

/// One-shot callback executed when a scheduled `Context` timeout elapses.
pub type ContextTimeoutCallback = Box<dyn FnOnce()>;

/// Callback invoked whenever an imperative `Context` state field changes.
pub type ContextStateChangeCallback = Rc<dyn Fn(ContextStateField)>;
