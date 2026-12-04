/// Default maximum number of Undo snapshots retained by `TextEditHistory`.
pub const DEFAULT_TEXT_HISTORY_LIMIT: usize = 256;

/// Default coalescing time window in milliseconds for consecutive single-character inserts or deletes.
pub const DEFAULT_TEXT_COALESCE_WINDOW_MS: u64 = 750;
