/// Advection integration scheme for velocity, dye, and thermal fields in MAC fluid grids.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AdvectionScheme {
    /// First-order unconditionally stable RK2 semi-Lagrangian backtrace advection.
    SemiLagrangian,
    /// Second-order MacCormack predictor-corrector advection with local min/max overshoot clamping.
    #[default]
    MacCormack,
}

/// Linear Poisson solver backend for enforcing incompressible `div(u) = 0` velocity projection.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PressureSolverMode {
    /// Checkerboard Red-Black Gauss-Seidel successive over-relaxation solver.
    RedBlackGaussSeidel,
    /// Matrix-Free Conjugate Gradient solver converging rapidly to tight divergence residuals.
    #[default]
    ConjugateGradient,
}
