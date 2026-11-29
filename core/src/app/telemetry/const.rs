/// Sentinel value indicating a startup telemetry stage timestamp has not yet been recorded.
pub const STARTUP_TIMESTAMP_UNSET: u64 = 0;

/// Nanoseconds per millisecond divisor used for elapsed stage duration conversions.
pub(crate) const TELEMETRY_NS_PER_MS: f64 = 1_000_000.0;
