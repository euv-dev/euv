use super::*;

/// Invalid BFS-to-arena mapping rejected before any parallel commit writes occur.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub(crate) enum ParallelCommitMapError {
    /// The inverse topology has no entry for a mapped arena slot.
    MissingInverse = GPU_LAYOUT_INDEX_NONE,
    /// A BFS entry references a slot outside the validated commit capacity.
    OutOfBounds = 0,
    /// A later BFS entry reuses an arena slot already claimed by another node.
    DuplicateSlot = 1,
    /// The inverse topology maps a slot to a different BFS entry.
    InverseMismatch = 2,
}
