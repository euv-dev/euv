use super::*;

/// Compatibility alias preserving alignment checks for `BandWorkerPool` wake slots backed by `EngineWorkerPool`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type BandWorkerSlot = EngineWorkerSlot;

/// Compatibility alias preserving alignment checks for `BandWorkerPool` dispatch headers backed by `EngineWorkerPool`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type BandPoolShared = EnginePoolShared;
