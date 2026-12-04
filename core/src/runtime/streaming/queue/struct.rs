use super::*;

/// Lock-free atomic cancellation token shared between streaming requesters and background decoders.
#[derive(Clone, Debug, Default)]
pub struct CancelToken {
    /// Atomic cancellation flag (`0 = active`, `1 = cancelled`).
    pub(crate) state: Arc<AtomicU8>,
}

/// Handle referencing an active or coalesced asynchronous asset streaming request.
#[derive(Clone, Data, Debug, Default, New)]
pub struct StreamRequestHandle {
    /// Deterministic 64-bit asset key hash.
    #[get(type(copy))]
    pub(crate) key_hash: u64,
    /// Priority lane assigned to this request.
    #[get(type(copy))]
    pub(crate) priority: StreamPriority,
    /// Shared lock-free cancellation token for this request.
    pub(crate) cancel_token: CancelToken,
}
