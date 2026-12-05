/// Default aspect ratio for `EuvFluidViewport`.
pub(crate) const FLUID_VP_DEFAULT_ASPECT: f32 = 16.0 / 9.0;
/// Default minimum inline viewport height in logical pixels.
pub(crate) const FLUID_VP_DEFAULT_MIN_HEIGHT: f32 = 340.0;
/// Width in pixels for Ocean + Buoyancy optical raster preview.
pub(crate) const FLUID_VP_OCEAN_W: u32 = 128;
/// Height in pixels for Ocean + Buoyancy optical raster preview.
pub(crate) const FLUID_VP_OCEAN_H: u32 = 72;
/// Width in pixels for 2D SPH metaball liquid rasterization.
pub(crate) const FLUID_VP_SPH_W: u32 = 128;
/// Height in pixels for 2D SPH metaball liquid rasterization.
pub(crate) const FLUID_VP_SPH_H: u32 = 72;
/// Grid width in cells for the 2D MAC Navier-Stokes dye/smoke solver.
pub(crate) const FLUID_VP_MAC_NX: usize = 72;
/// Grid height in cells for the 2D MAC Navier-Stokes dye/smoke solver.
pub(crate) const FLUID_VP_MAC_NY: usize = 44;
/// Fixed simulation timestep in seconds per interactive step.
pub(crate) const FLUID_VP_STEP_DT: f32 = 1.0 / 60.0;
/// Default accessible stage title for `EuvFluidViewport`.
pub(crate) const FLUID_VP_DEFAULT_TITLE: &str = "Fluid & Ocean Viewport";
/// Accessible canvas label for the interactive fluid canvas.
pub(crate) const FLUID_VP_CANVAS_A11Y: &str = "Interactive Fluid Simulation Canvas";
/// Display name for the Ocean & Buoyancy solver mode.
pub(crate) const FLUID_VP_SOLVER_OCEAN: &str = "Ocean & Buoyancy";
/// Display name for the 2D/3D SPH Liquid solver mode.
pub(crate) const FLUID_VP_SOLVER_SPH: &str = "PBF/SPH Liquid";
/// Display name for the 2D MAC Navier-Stokes Dye solver mode.
pub(crate) const FLUID_VP_SOLVER_MAC: &str = "MAC Dye/Smoke";
/// On-canvas keyboard & pointer control hint string for `EuvFluidViewport`.
pub(crate) const FLUID_VP_KEYS_HINT: &str =
    "Drag: Splash/Stir · 1/2/3: Solver · Space: Pulse · R: Reset · F: Fullscreen";
