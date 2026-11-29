use super::*;

/// Computes the concentric inner corner radius for a child inset `inset` px inside a container of radius `outer`.
///
/// # Arguments
///
/// - `f32` - Outer container corner radius in logical pixels.
/// - `f32` - Uniform inset between the container edge and the child in logical pixels.
///
/// # Returns
///
/// - `f32` - Inner radius `(outer - inset).max(2.0)` (full pills stay full pills).
#[must_use]
pub fn concentric_radius(outer: f32, inset: f32) -> f32 {
    if outer >= RADIUS_PILL {
        RADIUS_PILL
    } else {
        (outer - inset).max(2.0)
    }
}
