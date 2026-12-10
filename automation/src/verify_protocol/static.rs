use super::*;

/// Tracks whether `VerifyCountingAllocator` has handled at least one allocation as the process `#[global_allocator]`.
pub(crate) static VERIFY_ALLOCATOR_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Re-entrant nesting depth of active `VerifyAllocGuard` scopes (`0` means hot-path counting is inactive).
pub(crate) static VERIFY_ALLOC_ACTIVE_DEPTH: AtomicUsize = AtomicUsize::new(0);

/// Monotonic count of heap allocations observed while `VERIFY_ALLOC_ACTIVE_DEPTH > 0`.
pub(crate) static VERIFY_ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);

/// Lock-free atomic flag serializing headless verify protocol runs across parallel test threads without `std::sync::Mutex`.
pub(crate) static VERIFY_PROTOCOL_RUN_ACTIVE: AtomicBool = AtomicBool::new(false);
