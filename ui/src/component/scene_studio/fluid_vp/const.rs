/// Default aspect ratio for `EuvFluidViewport`.
pub(crate) const FLUID_VP_DEFAULT_ASPECT: f32 = 16.0 / 9.0;
/// Default minimum inline viewport height in logical pixels.
pub(crate) const FLUID_VP_DEFAULT_MIN_HEIGHT: f32 = 340.0;
/// Default crisp HiDPI framebuffer width in pixels on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const FLUID_VP_DEFAULT_W: u32 = 1280;
/// Default crisp HiDPI framebuffer height in pixels on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const FLUID_VP_DEFAULT_H: u32 = 720;
/// Minimum dynamic auto-fitted framebuffer width in pixels on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const FLUID_VP_MIN_W: u32 = 640;
/// Minimum dynamic auto-fitted framebuffer height in pixels on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const FLUID_VP_MIN_H: u32 = 360;
/// Maximum dynamic auto-fitted inline framebuffer width in pixels on release targets (Full HD lossless).
#[cfg(not(debug_assertions))]
pub(crate) const FLUID_VP_MAX_INLINE_W: u32 = 1920;
/// Maximum dynamic auto-fitted inline framebuffer height in pixels on release targets (Full HD lossless).
#[cfg(not(debug_assertions))]
pub(crate) const FLUID_VP_MAX_INLINE_H: u32 = 1080;
/// Maximum dynamic auto-fitted fullscreen framebuffer width in pixels on release targets (HD interactive CPU budget).
#[cfg(not(debug_assertions))]
pub(crate) const FLUID_VP_MAX_FS_W: u32 = 1280;
/// Maximum dynamic auto-fitted fullscreen framebuffer height in pixels on release targets (HD interactive CPU budget).
#[cfg(not(debug_assertions))]
pub(crate) const FLUID_VP_MAX_FS_H: u32 = 720;
/// Default crisp HiDPI framebuffer width in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const FLUID_VP_DEFAULT_W: u32 = 960;
/// Default crisp HiDPI framebuffer height in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const FLUID_VP_DEFAULT_H: u32 = 540;
/// Minimum dynamic auto-fitted framebuffer width in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const FLUID_VP_MIN_W: u32 = 512;
/// Minimum dynamic auto-fitted framebuffer height in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const FLUID_VP_MIN_H: u32 = 288;
/// Maximum dynamic auto-fitted inline framebuffer width in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const FLUID_VP_MAX_INLINE_W: u32 = 1280;
/// Maximum dynamic auto-fitted inline framebuffer height in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const FLUID_VP_MAX_INLINE_H: u32 = 720;
/// Maximum dynamic auto-fitted fullscreen framebuffer width in pixels on debug targets (HD interactive CPU budget).
#[cfg(debug_assertions)]
pub(crate) const FLUID_VP_MAX_FS_W: u32 = 1280;
/// Maximum dynamic auto-fitted fullscreen framebuffer height in pixels on debug targets (HD interactive CPU budget).
#[cfg(debug_assertions)]
pub(crate) const FLUID_VP_MAX_FS_H: u32 = 720;
/// Grid width in cells for the 2D MAC Navier-Stokes dye/smoke solver (`16:9` ratio).
pub(crate) const FLUID_VP_MAC_NX: usize = 128;
/// Grid height in cells for the 2D MAC Navier-Stokes dye/smoke solver (`16:9` ratio).
pub(crate) const FLUID_VP_MAC_NY: usize = 72;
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
