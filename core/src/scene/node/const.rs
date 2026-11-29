use super::*;

/// Shared read-only empty `EventHandlers` reference returned when a `SceneNode` has no lazily allocated `NodeExtras`.
pub(crate) const EMPTY_EVENT_HANDLERS_REF: &EventHandlers = &EventHandlers::empty();

/// Sentinel slot index denoting the absence of a parent, child, or sibling link in `NodeTopology`.
pub(crate) const NODE_INDEX_NONE: u32 = u32::MAX;
