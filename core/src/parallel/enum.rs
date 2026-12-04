/// Initialization lifecycle state of the process-wide `EngineWorkerPool`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EnginePoolState {
    /// Background workers have not been initialized yet.
    #[default]
    Uninitialized,
    /// Background workers are currently starting on an asynchronous initializer thread.
    Spawning,
    /// Background workers are warm and ready for lock-free work-stealing dispatch.
    Ready,
}
