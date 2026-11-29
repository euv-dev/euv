/// Minimum non-zero logical scroll delta magnitude processed during scroll chaining.
pub(crate) const SCROLL_DELTA_EPS: f32 = 0.01;

/// Minimum scrollable overflow in logical pixels required for a container to accept scroll along an axis.
pub(crate) const SCROLL_OVERFLOW_EPS: f32 = 0.5;

/// Boundary tolerance in logical pixels for determining whether a scroll container is already at an edge.
pub(crate) const SCROLL_BOUNDARY_EPS: f32 = 0.5;
