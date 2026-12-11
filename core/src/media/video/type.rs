use super::*;

/// Native worker coordination state, fast-hold hint, and lost-wakeup-safe epoch counters.
pub(crate) type VideoWorkerSharedHandle =
    Arc<(RwLock<VideoWorkerShared>, AtomicU64, VideoWorkerWake)>;
