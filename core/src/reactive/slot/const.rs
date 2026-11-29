/// Maximum payload size in bytes stored inline inside `SignalSlot` without heap allocation.
pub(crate) const SBO_INLINE_SIZE: usize = 24;

/// Maximum payload alignment in bytes supported inline inside `SignalSlot`.
pub(crate) const SBO_INLINE_ALIGN: usize = 8;
