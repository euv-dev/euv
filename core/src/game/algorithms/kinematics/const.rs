/// Convergence distance tolerance for EPA polytope expansion.
pub(crate) const EPA_EPSILON: f32 = 1e-4;

/// Maximum simplex refinement iterations for GJK intersection queries.
pub(crate) const GJK_MAX_ITERS: usize = 64;

/// Maximum polytope expansion iterations for EPA penetration solves.
pub(crate) const EPA_MAX_ITERS: usize = 64;

/// Default Verlet velocity damping factor per step.
pub(crate) const VERLET_DAMPING: f32 = 0.99;

/// Minimum obstacle clearance margin when pulling a spring-arm camera inward.
pub(crate) const CAMERA_ARM_MARGIN: f32 = 0.15;
