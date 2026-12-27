use super::*;

/// Process-wide cached local STT model loaded from in-memory GGUF bytes across all targets (native and WebAssembly).
pub(crate) static STT_BYTES_MODEL_CACHE: OnceLock<RwLock<Option<CachedBytesSttEntry>>> =
    OnceLock::new();

/// Process-wide cached local STT model keyed by filesystem path, byte length, and mtime on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static STT_PATH_MODEL_CACHE: OnceLock<RwLock<Option<CachedPathSttEntry>>> =
    OnceLock::new();
