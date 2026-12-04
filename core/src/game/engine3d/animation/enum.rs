/// Vertex deformation algorithm selected for evaluating a skeletal `Skin3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SkinningMode {
    /// Standard 8-bone linear-blend matrix skinning (LBS).
    #[default]
    LinearBlend,
    /// Volume-preserving hemisphere-aligned dual-quaternion skinning (DQS).
    DualQuaternion,
}

/// Composition operator combining an `NlaLayer3D` into the accumulated skeletal pose.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum NlaBlendMode {
    /// Interpolates directly toward the sampled layer pose by layer weight.
    #[default]
    Override,
    /// Layers delta offsets relative to the captured rest pose onto the base pose.
    Additive,
}

/// Playback wrap policy controlling how `NlaLayer3D` handles timestamps past clip duration.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum NlaRepeatMode {
    /// Seamlessly wraps playback time modulo clip duration.
    #[default]
    Loop,
    /// Clamps playback time to `[0.0, duration_secs]`.
    Clamp,
    /// Oscillates forward and backward across `[0.0, duration_secs]`.
    PingPong,
}
