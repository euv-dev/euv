/// Ring buffer capacity tracking recent decode durations for lock-free p99 estimation.
pub(crate) const STREAMING_DECODE_SAMPLE_WINDOW: usize = 64;
