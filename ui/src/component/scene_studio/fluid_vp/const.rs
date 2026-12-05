/// Default aspect ratio for `EuvFluidViewport`.
pub(crate) const FLUID_VP_DEFAULT_ASPECT: f32 = 16.0 / 9.0;
/// Default minimum inline viewport height in logical pixels.
pub(crate) const FLUID_VP_DEFAULT_MIN_HEIGHT: f32 = 340.0;
/// Default crisp HiDPI framebuffer width in pixels on native targets across all fluid solvers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_VP_DEFAULT_W: u32 = 576;
/// Default crisp HiDPI framebuffer height in pixels on native targets across all fluid solvers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_VP_DEFAULT_H: u32 = 324;
/// Minimum dynamic auto-fitted framebuffer width in pixels on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_VP_MIN_W: u32 = 512;
/// Minimum dynamic auto-fitted framebuffer height in pixels on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_VP_MIN_H: u32 = 288;
/// Maximum dynamic auto-fitted inline framebuffer width in pixels on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_VP_MAX_INLINE_W: u32 = 640;
/// Maximum dynamic auto-fitted inline framebuffer height in pixels on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_VP_MAX_INLINE_H: u32 = 360;
/// Maximum dynamic auto-fitted fullscreen framebuffer width in pixels on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_VP_MAX_FS_W: u32 = 768;
/// Maximum dynamic auto-fitted fullscreen framebuffer height in pixels on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_VP_MAX_FS_H: u32 = 432;
/// Default crisp HiDPI framebuffer width in pixels on WASM targets across all fluid solvers.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_VP_DEFAULT_W: u32 = 512;
/// Default crisp HiDPI framebuffer height in pixels on WASM targets across all fluid solvers.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_VP_DEFAULT_H: u32 = 288;
/// Minimum dynamic auto-fitted framebuffer width in pixels on WASM targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_VP_MIN_W: u32 = 480;
/// Minimum dynamic auto-fitted framebuffer height in pixels on WASM targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_VP_MIN_H: u32 = 270;
/// Maximum dynamic auto-fitted inline framebuffer width in pixels on WASM targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_VP_MAX_INLINE_W: u32 = 544;
/// Maximum dynamic auto-fitted inline framebuffer height in pixels on WASM targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_VP_MAX_INLINE_H: u32 = 306;
/// Maximum dynamic auto-fitted fullscreen framebuffer width in pixels on WASM targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_VP_MAX_FS_W: u32 = 576;
/// Maximum dynamic auto-fitted fullscreen framebuffer height in pixels on WASM targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_VP_MAX_FS_H: u32 = 324;
/// Grid width in cells for the 2D MAC Navier-Stokes dye/smoke solver (`16:9` ratio).
pub(crate) const FLUID_VP_MAC_NX: usize = 96;
/// Grid height in cells for the 2D MAC Navier-Stokes dye/smoke solver (`16:9` ratio).
pub(crate) const FLUID_VP_MAC_NY: usize = 54;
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
