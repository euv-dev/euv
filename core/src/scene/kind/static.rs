use super::*;

/// Global monotonic counter assigning non-zero `ImageId` values to constructed `ImageBuffer` instances.
pub(crate) static NEXT_IMAGE_ID: AtomicU64 = AtomicU64::new(1);
