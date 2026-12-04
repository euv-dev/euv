use super::*;

/// Predictive focus computation for `SpatialPrefetchVolume`.
impl SpatialPrefetchVolume {
    /// Computes the predicted lookahead center `center + velocity * lookahead_secs`.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Predicted future camera position in world coordinates.
    #[must_use]
    pub fn predicted_center(&self) -> [f32; 3] {
        let center: [f32; 3] = self.get_center();
        let velocity: [f32; 3] = self.get_velocity();
        let horizon: f32 = self.get_lookahead_secs().max(0.0);
        [
            center[0] + velocity[0] * horizon,
            center[1] + velocity[1] * horizon,
            center[2] + velocity[2] * horizon,
        ]
    }
}
