use super::*;

/// Collected reactive scopes and lifecycle observers gathered during subtree disposal for post-borrow finalization.
pub type DisposedSubtreePayload = (Vec<Scope>, Vec<(NodeId, Rc<dyn Lifecycle>)>);

/// Collected lifecycle observers and reactive scope identifiers for a mounted subtree.
pub type SubtreeLifecycleTargets = (Vec<(NodeId, Rc<dyn Lifecycle>)>, Vec<ScopeId>);
