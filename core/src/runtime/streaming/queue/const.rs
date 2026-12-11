/// Total number of priority lanes (`Critical`, `VisibleHigh`, `PrefetchMedium`, `BackgroundLow`).
pub(crate) const STREAM_PRIORITY_LANE_COUNT: usize = 4;
/// Maximum microsecond park interval for an idle native streaming worker before rechecking atomics.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_QUEUE_PARK_TIMEOUT_US: u64 = 100_000;
