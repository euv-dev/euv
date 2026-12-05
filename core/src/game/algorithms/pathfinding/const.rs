/// Geometric epsilon for ORCA half-plane determinant and projection guards.
pub(crate) const ORCA_EPSILON: f32 = 1e-5;

/// Impassable cell cost sentinel in `FlowFieldGrid`.
pub(crate) const FLOW_IMPASSABLE: u8 = 255;

/// Shared edge vertex matching tolerance for `NavMesh2D` portal construction.
pub(crate) const NAV_EDGE_EPSILON: f32 = 1e-3;

/// Deterministic right-hand passing bias breaking exact collinear head-on ORCA deadlocks.
pub(crate) const ORCA_PASSING_BIAS: f32 = 1e-3;

/// Default ORCA lookahead time horizon in seconds.
pub(crate) const DEFAULT_ORCA_TIME_HORIZON: f32 = 2.0;

/// Default ORCA neighbor search radius in world units.
pub(crate) const DEFAULT_ORCA_NEIGHBOR_DIST: f32 = 10.0;
