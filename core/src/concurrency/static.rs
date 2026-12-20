use super::*;

/// Process-wide unified asset streaming queue accessible on native, Web, and `guest-wasm` targets.
pub(crate) static GLOBAL_ASSET_STREAMING_QUEUE: OnceLock<AssetStreamingQueue> = OnceLock::new();

/// Process-wide single-lane `EngineWorkerPool` singleton for WebAssembly targets.
#[cfg(target_arch = "wasm32")]
pub(crate) static WASM_GLOBAL_ENGINE_WORKER_POOL: OnceLock<EngineWorkerPool> = OnceLock::new();
