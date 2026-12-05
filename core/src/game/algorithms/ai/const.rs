/// Default maximum speed for Reynolds boids agents.
pub(crate) const DEFAULT_BOIDS_MAX_SPEED: f32 = 8.0;

/// Default maximum steering acceleration for Reynolds boids agents.
pub(crate) const DEFAULT_BOIDS_MAX_FORCE: f32 = 16.0;

/// Default inertia bonus preventing marginal Utility AI action oscillation.
pub(crate) const DEFAULT_UTILITY_INERTIA: f32 = 0.08;

/// Default perception radius for alignment and cohesion queries.
pub(crate) const DEFAULT_BOIDS_PERCEPTION: f32 = 6.0;

/// Default separation radius maintaining minimum boids spacing.
pub(crate) const DEFAULT_BOIDS_SEPARATION: f32 = 2.0;
