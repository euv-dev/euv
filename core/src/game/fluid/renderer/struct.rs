use super::*;

/// Persistent zero-allocation photorealistic glass aquarium liquid renderer producing RGBA8 frames with continuous SDF surface reconstruction, 3D foreshortened top water sheet, capillary glass meniscus, Snell refraction, Beer-Lambert depth absorption, and low-iron borosilicate tank framing.
#[derive(Clone, Data, Debug)]
pub struct LiquidOpticalRenderer {
    /// Active scalar field grid width in cells.
    #[get(type(copy))]
    pub(crate) field_w: usize,
    /// Active scalar field grid height in cells.
    #[get(type(copy))]
    pub(crate) field_h: usize,
    /// Smoothed continuous liquid density isosurface field `φ(x, y)`.
    pub(crate) phi: Vec<f32>,
    /// Separable horizontal smoothing scratch buffer.
    pub(crate) phi_tmp: Vec<f32>,
    /// Smoothed horizontal fluid velocity field `u(x, y)` in `m/s`.
    pub(crate) flow_u: Vec<f32>,
    /// Smoothed vertical fluid velocity field `v(x, y)` in `m/s`.
    pub(crate) flow_v: Vec<f32>,
    /// Aerated wave-crest foam intensity field.
    pub(crate) foam: Vec<f32>,
    /// Precomputed surface gradient x-component `∂φ/∂x`.
    pub(crate) grad_x: Vec<f32>,
    /// Precomputed surface gradient y-component `∂φ/∂y`.
    pub(crate) grad_y: Vec<f32>,
    /// Sub-cell hydrostatic water depth in meters measured along gravity from the free surface.
    pub(crate) surf_depth: Vec<f32>,
    /// Propagated overhead free-surface wave normal x-component along each water column.
    pub(crate) surf_nx: Vec<f32>,
    /// Propagated overhead free-surface wave normal y-component along each water column.
    pub(crate) surf_ny: Vec<f32>,
    /// Focused optical caustic intensity field derived from actual wave slope convergence.
    pub(crate) caustic: Vec<f32>,
    /// Last rendered output width in pixels.
    #[get(type(copy))]
    pub(crate) last_width: u32,
    /// Last rendered output height in pixels.
    #[get(type(copy))]
    pub(crate) last_height: u32,
}

/// Immutable per-frame glass aquarium optical shading context shared safely across parallel horizontal scanline bands.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct FluidShadeParams {
    /// Output framebuffer width in pixels.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) out_w: usize,
    /// Output framebuffer height in pixels.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) out_h: usize,
    /// Scalar field width in cells.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) field_w: usize,
    /// Scalar field height in cells.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) field_h: usize,
    /// Physical vessel width in meters.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) vessel_w: f32,
    /// Physical vessel height in meters.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) vessel_h: f32,
    /// Normalized gravity up-vector x-component for 3D meniscus and sky reflection alignment.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) up_x: f32,
    /// Normalized gravity up-vector y-component for 3D meniscus and sky reflection alignment.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) up_y: f32,
    /// Outer glass tank corner radius in pixels.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) corner_px: f32,
    /// Active buoyant floating body count.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) body_count: usize,
    /// Snapshot of active buoyant bodies copied onto stack for lock-free parallel shading.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) bodies: [BuoyantBody; FLUID_MAX_BUOYANT_BODIES],
}

/// Read-only borrowed slice bundle of precomputed scalar optical fields for parallel scanline shading.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct FluidFieldViews<'a> {
    /// Smoothed continuous liquid density isosurface field `φ`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) phi: &'a [f32],
    /// Smoothed horizontal fluid flow velocity field `u`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) flow_u: &'a [f32],
    /// Smoothed vertical fluid flow velocity field `v`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) flow_v: &'a [f32],
    /// Aerated wave-crest foam intensity field.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) foam: &'a [f32],
    /// Precomputed surface gradient x-component.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) grad_x: &'a [f32],
    /// Precomputed surface gradient y-component.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) grad_y: &'a [f32],
    /// Sub-cell hydrostatic depth below free surface in meters.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) surf_depth: &'a [f32],
    /// Overhead free-surface wave normal x-component.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) surf_nx: &'a [f32],
    /// Overhead free-surface wave normal y-component.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) surf_ny: &'a [f32],
    /// Wave-slope-converged optical caustic intensity field.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) caustic: &'a [f32],
}
