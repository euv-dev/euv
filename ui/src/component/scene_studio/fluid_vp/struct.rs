use super::*;

/// Persistent multi-model fluid simulation state owned by `EuvFluidViewport`.
#[derive(Clone, Data, Debug)]
pub(crate) struct FluidViewportRuntime {
    /// Active fluid solver mode.
    #[get(type(copy))]
    pub(crate) solver: EuvFluidSolverKind,
    /// Active ocean sea-state preset.
    #[get(type(copy))]
    pub(crate) ocean_preset: OceanPreset,
    /// Multi-cascade Gerstner + JONSWAP ocean surface model.
    pub(crate) ocean: OceanSurface3D,
    /// Pontoon rigid-body hull floating on `ocean`.
    pub(crate) hull: BuoyantHull3D,
    /// Interactive damped Verlet 2D wake/splash heightfield.
    pub(crate) wake: WaveHeightfield2D,
    /// 2D Position-Based Fluids SPH liquid particle solver.
    pub(crate) sph: SphLiquidSolver3D,
    /// 2D staggered MAC grid Eulerian dye and thermal smoke solver.
    pub(crate) mac: MacFluidGrid2D,
    /// Active HiDPI output framebuffer width in pixels shared across all 3 solvers.
    #[get(type(copy))]
    pub(crate) render_width: u32,
    /// Active HiDPI output framebuffer height in pixels shared across all 3 solvers.
    #[get(type(copy))]
    pub(crate) render_height: u32,
    /// Pre-allocated 2D SPH metaball scalar density staging buffer for zero-churn HiDPI rasterization.
    pub(crate) sph_scalar_scratch: Vec<f32>,
    /// Pre-allocated RGBA8 pixel staging buffer for zero-churn blitting.
    pub(crate) rgba_scratch: Vec<u8>,
    /// Most recent rendered RGBA8 frame for `DrawCommand::Image`.
    #[get(skip)]
    pub(crate) cached_image: Option<ImageBuffer>,
    /// Latest formatted HUD telemetry line.
    pub(crate) telemetry_line: String,
    /// Whether the user is actively dragging to stir or splash the fluid.
    #[get(type(copy))]
    pub(crate) dragging: bool,
    /// Last recorded logical pointer position during stir drags.
    #[get(type(copy))]
    pub(crate) last_pointer: Point,
    /// Most recent known canvas bounding rectangle for pointer-to-world mapping.
    #[get(type(copy))]
    pub(crate) last_bounds: Rect,
}

/// Interactive multi-solver fluid & ocean simulation viewport powered by `euv-core`'s `fluid_kit` (`OceanSurface3D` + `BuoyantHull3D` + `WaveHeightfield2D`, `SphLiquidSolver3D`, and `MacFluidGrid2D`) with pointer splash/stir, keyboard controls (`1/2/3`, `Space`, `R`, `F`/`Esc`), and single-button fullscreen framing via `EuvGameViewportFrame`.
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvFluidViewport {
    /// Initial fluid solver mode (`OceanBuoyancy`, `SphLiquid`, or `MacDye`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = EuvFluidSolverKind::OceanBuoyancy)]
    pub(crate) solver: EuvFluidSolverKind,
    /// Optional controlled reactive fluid solver signal synchronized with keyboard `1/2/3`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) solver_sig: Option<Signal<EuvFluidSolverKind>>,
    /// Optional controlled ocean sea-state preset signal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) ocean_preset_sig: Option<Signal<OceanPreset>>,
    /// Optional controlled fullscreen signal synchronized with `EuvGameViewportFrame` and keyboard `F`/`Esc`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) fullscreen_sig: Option<Signal<bool>>,
    /// Optional output telemetry string signal updated after each simulation step.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) status_sig: Option<Signal<String>>,
    /// Preferred viewport aspect ratio (`16:9` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = FLUID_VP_DEFAULT_ASPECT)]
    pub(crate) aspect_ratio: f32,
    /// Minimum inline stage height in logical pixels.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = FLUID_VP_DEFAULT_MIN_HEIGHT)]
    pub(crate) min_height: f32,
    /// Optional accessible viewport title (`"Fluid & Ocean Viewport"` when empty).
    #[new(skip)]
    pub(crate) title: String,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the outer viewport frame (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
}

/// Disjoint row-range mutable pointer wrapper for parallel fluid RGBA8 rasterization on native targets.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy)]
pub(crate) struct FluidRgbaMutView {
    /// Base raw pointer to destination RGBA8 bytes.
    pub(crate) ptr: *mut u8,
}
