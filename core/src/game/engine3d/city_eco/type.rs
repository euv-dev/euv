use super::*;

/// Active vehicle oriented bounding box, world velocity, and player ownership tuple.
pub(crate) type InteractiveVehicleCollider = (OrientedBox3D, Vec3, bool);
/// Horizontal playable terrain bounds `(min_x, max_x, min_z, max_z)` in meters.
pub(crate) type GroundBoundsXZ = (f32, f32, f32, f32);
/// Bundled simulation step context passed into `step_interactive_props`.
pub(crate) type InteractivePropStepCtx<'a> = (
    &'a [InteractiveVehicleCollider],
    u64,
    f32,
    bool,
    GroundBoundsXZ,
);
