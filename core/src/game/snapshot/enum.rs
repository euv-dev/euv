use super::*;

/// Discrete gameplay event emitted on a fixed simulation step that must never be interpolated across render frames.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum DiscreteGameEventKind {
    /// Instant spatial teleport resetting continuous motion interpolation.
    #[default]
    Teleport,
    /// Newly spawned entity that must appear directly at its spawn pose.
    Spawn,
    /// Despawned entity removed from active interpolation.
    Despawn,
    /// Instant camera cut that must not pan smoothly from the previous viewpoint.
    CameraCut,
    /// Gameplay impact, hit confirmation, or trigger pulse consumed once.
    Hit,
}
