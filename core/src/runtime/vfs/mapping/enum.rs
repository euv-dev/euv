use super::*;

/// Shared immutable backing storage for a read-only `EuvPakMapping`.
#[derive(Clone, Debug)]
pub(crate) enum EuvPakBacking {
    /// Heap-backed immutable byte buffer (used by `from_bytes`, empty files, and `wasm32`).
    Owned(Arc<Vec<u8>>),
    /// Active OS virtual memory mapping (`mmap` on Unix, `MapViewOfFile` on Windows) unmapped on drop.
    #[cfg(any(unix, windows))]
    OsMapped(Arc<EuvPakOsMap>),
}
