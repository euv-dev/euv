/// Current version identifier embedded inside every `PageSnapshot` for schema-checked restoration.
pub const PAGE_SNAPSHOT_SCHEMA_VERSION: u32 = 1;

/// Default maximum count of cold `Frozen` pages retained simultaneously in memory before LRU eviction.
pub const PAGE_DEFAULT_MAX_FROZEN: usize = 4;

/// Default aggregate retained byte budget across all cold `Frozen` pages (32 MiB).
pub const PAGE_DEFAULT_MAX_RETAINED_BYTES: usize = 32 * 1024 * 1024;

/// Default byte ceiling per retained `PageSnapshot` payload (256 KiB).
pub const PAGE_DEFAULT_MAX_SNAPSHOT_BYTES: usize = 256 * 1024;
