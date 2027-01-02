use super::*;

/// Tracks whether `VerifyCountingAllocator` has handled at least one allocation as the process `#[global_allocator]`.
pub(crate) static VERIFY_ALLOCATOR_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Re-entrant nesting depth of active `VerifyAllocGuard` scopes (`0` means hot-path counting is inactive).
pub(crate) static VERIFY_ALLOC_ACTIVE_DEPTH: AtomicUsize = AtomicUsize::new(0);

/// Monotonic count of heap allocations observed while `VERIFY_ALLOC_ACTIVE_DEPTH > 0`.
pub(crate) static VERIFY_ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Last live frame identifier and cumulative allocation counter used for delta telemetry.
    pub(crate) static VERIFY_PREVIOUS_ALLOC_SAMPLE: Cell<Option<(u64, u64)>> = const { Cell::new(None) };
    /// Prevents headless probes from resetting a live caller's reactive runtime on single-threaded targets.
    pub(crate) static VERIFY_PRESERVE_REACTIVE_RUNTIME: Cell<bool> = const { Cell::new(false) };
}

/// Process-wide blocking mutex serializing headless verify protocol runs across parallel test threads without busy-spinning.
pub(crate) static VERIFY_PROTOCOL_RUN_MUTEX: OnceLock<Mutex<()>> = OnceLock::new();
