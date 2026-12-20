use super::*;

/// Prioritized ticket representing a queued asset streaming job in `AssetStreamingQueue`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct AssetStreamTicket {
    /// Monotonically increasing unique ticket identifier.
    #[get(type(copy))]
    pub(crate) ticket_id: u64,
    /// Logical asset URI, path, or cache identifier.
    pub(crate) asset_id: String,
    /// Scheduling priority (higher values are popped earlier; FIFO on ties).
    #[get(type(copy))]
    pub(crate) priority: i32,
}

/// Unified cross-platform priority queue coordinating asynchronous asset preloading and streaming.
#[derive(Debug)]
pub struct AssetStreamingQueue {
    /// Monotonic ticket sequence counter.
    pub(crate) next_ticket_id: AtomicU64,
    /// Pending asset tickets guarded by Tokio `RwLock`.
    pub(crate) pending: RwLock<Vec<AssetStreamTicket>>,
}
