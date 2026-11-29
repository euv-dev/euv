use super::*;

/// Global monotonic counter assigning non-zero `u64` image identifiers to constructed `ImageBuffer` instances.
pub(crate) static NEXT_IMAGE_ID: AtomicU64 = AtomicU64::new(1);
