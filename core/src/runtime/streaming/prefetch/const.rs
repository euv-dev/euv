/// Default camera velocity lookahead horizon in seconds (`1.2s`).
pub(crate) const PREFETCH_DEFAULT_LOOKAHEAD_SECS: f32 = 1.2;

/// Default uniform 3D spatial hash cell size in meters.
pub(crate) const PREFETCH_DEFAULT_CELL_SIZE: f32 = 16.0;

/// Minimum camera velocity magnitude in meters per second before rear-frustum cancellation engages.
pub(crate) const PREFETCH_MIN_SPEED_EPSILON: f32 = 0.1;

/// Rear-hemisphere projection margin factor for cancelling trailing behind-camera prefetches.
pub(crate) const PREFETCH_REAR_CANCEL_MARGIN_RATIO: f32 = 0.25;
