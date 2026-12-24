use super::*;

/// Global application-level reduced-motion override (`REDUCED_MOTION_*`).
pub(crate) static GLOBAL_REDUCED_MOTION: AtomicU8 = AtomicU8::new(REDUCED_MOTION_SYSTEM);

/// Cached OS-reported reduced-motion accessibility preference.
pub(crate) static SYSTEM_REDUCED_MOTION: AtomicBool = AtomicBool::new(false);
