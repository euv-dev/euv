use super::*;

/// Monotonic process-local epoch used to compute lightweight microsecond timestamps on native targets.
pub(crate) static STREAM_CLOCK_EPOCH: OnceLock<Instant> = OnceLock::new();
