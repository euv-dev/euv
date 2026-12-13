use super::*;

/// Shares startup capacity across callers without blocking the game loop.
pub(crate) static PCM_STARTUP_SLOTS: OnceLock<Semaphore> = OnceLock::new();

/// Retains ownership if the startup monitor disappears before accepting a late worker.
pub(crate) static PCM_STARTUP_FALLBACK: [OnceLock<LatePcmWorker>; PCM_STARTUP_LIMIT] =
    [const { OnceLock::new() }; PCM_STARTUP_LIMIT];

/// Reports late-join completion to deterministic startup tests.
#[cfg(test)]
pub(crate) static PCM_STARTUP_PROGRESS: OnceLock<SyncSender<bool>> = OnceLock::new();
