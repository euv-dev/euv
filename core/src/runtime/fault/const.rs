/// Default maximum number of recent fault records retained per `ErrorBoundary`.
pub const DEFAULT_FAULT_HISTORY_LIMIT: usize = 32;

/// Default consecutive panic threshold before an `ErrorBoundary` transitions into `Tripped` state.
pub const DEFAULT_MAX_CONSECUTIVE_FAULTS: u32 = 5;

/// Fallback diagnostic string when a caught panic payload is neither `&str` nor `String`.
pub(crate) const FAULT_UNKNOWN_PAYLOAD: &str = "unknown non-string panic payload";

/// Default boundary scope label used when no explicit name is provided.
pub(crate) const FAULT_DEFAULT_SCOPE: &str = "runtime";
