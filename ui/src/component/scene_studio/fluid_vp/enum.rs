/// Selectable physical fluid solver modes hosted by `EuvFluidViewport`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvFluidSolverKind {
    /// Multi-cascade Gerstner/JONSWAP `OceanSurface3D` with `BuoyantHull3D` and `WaveHeightfield2D` wakes.
    #[default]
    OceanBuoyancy,
    /// Position-Based Fluids `SphLiquidSolver3D` rasterized via `LiquidSurfaceMesher` 2D metaballs.
    SphLiquid,
    /// Staggered incompressible `MacFluidGrid2D` Eulerian dye/smoke/vorticity solver.
    MacDye,
}
