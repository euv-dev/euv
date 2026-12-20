/// Default scheduling priority assigned by `AssetStreamingQueue::enqueue`.
pub const ASSET_STREAM_DEFAULT_PRIORITY: i32 = 0;

/// Maximum queued entries retained by a single `AssetStreamingQueue` before evicting lowest-priority items.
pub const ASSET_STREAM_QUEUE_MAX_CAPACITY: usize = 8_192;
