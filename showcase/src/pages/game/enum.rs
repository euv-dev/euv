/// Inline quick-action controls shared by game-like showcase routes.
#[derive(Clone, Copy)]
pub(crate) enum GameQuickAction {
    /// Fire the arena weapon.
    Fire,
    /// Trigger the arena dash impulse.
    Dash,
    /// Toggle arena pause.
    Pause,
    /// Reset the arena.
    Reset,
    /// Hold the 3D nitro boost.
    Boost,
    /// Cycle the 3D camera mode.
    Camera,
    /// Cycle the 3D hero vehicle.
    Vehicle,
    /// Tilt the liquid vessel left.
    TiltLeft,
    /// Tilt the liquid vessel right.
    TiltRight,
    /// Apply a liquid splash impulse.
    Splash,
}
