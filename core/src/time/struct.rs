#[cfg(not(target_arch = "wasm32"))]
use super::*;

/// Cross-platform monotonic timestamp safe on native OSes, browser WebAssembly, and sandboxed `guest-wasm`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct MonotonicInstant {
    /// Native monotonic clock sample.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) inner: Instant,
    /// WebAssembly monotonic clock sample in nanoseconds.
    #[cfg(target_arch = "wasm32")]
    pub(crate) nanos: u64,
}
