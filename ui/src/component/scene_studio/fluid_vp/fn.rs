use super::*;

/// Returns the human-readable display name for an `EuvFluidSolverKind`.
///
/// # Arguments
///
/// - `EuvFluidSolverKind` - Fluid solver mode.
///
/// # Returns
///
/// - `&'static str` - Concise solver display label.
#[must_use]
pub fn fluid_solver_label(solver: EuvFluidSolverKind) -> &'static str {
    match solver {
        EuvFluidSolverKind::OceanBuoyancy => FLUID_VP_SOLVER_OCEAN,
        EuvFluidSolverKind::SphLiquid => FLUID_VP_SOLVER_SPH,
        EuvFluidSolverKind::MacDye => FLUID_VP_SOLVER_MAC,
    }
}

/// Maps normalized `(u, v)` viewport coordinates in `[0.0, 1.0]` into an optical Ocean + Wake + Buoyancy RGBA8 buffer.
///
/// # Arguments
///
/// - `&OceanSurface3D` - Active multi-cascade Gerstner/JONSWAP ocean surface.
/// - `&BuoyantHull3D` - Active floating buoyant hull.
/// - `&WaveHeightfield2D` - Active interactive wake heightfield.
/// - `u32` - Output width in pixels.
/// - `u32` - Output height in pixels.
/// - `&mut [u8]` - Destination RGBA8 buffer (`>= width * height * 4` bytes).
pub(crate) fn rasterize_ocean_and_wake(
    ocean: &OceanSurface3D,
    hull: &BuoyantHull3D,
    wake: &WaveHeightfield2D,
    width: u32,
    height: u32,
    out_rgba: &mut [u8],
) {
    let w: usize = width as usize;
    let h: usize = height as usize;
    if out_rgba.len() < w * h * 4 {
        return;
    }
    let sun_dir: Vec3 = Vec3::new(0.45, 0.72, 0.52).normalize();
    let view_dir: Vec3 = Vec3::new(0.0, 0.62, 0.78).normalize();
    let sky_col: Vec3 = Vec3::new(0.55, 0.76, 0.96);
    let hull_pos: Vec3 = hull.get_position();
    for py in 0..h {
        let v: f32 = (py as f32 + 0.5) / (h as f32);
        let world_z: f32 = (v - 0.5) * 18.0;
        for px in 0..w {
            let u: f32 = (px as f32 + 0.5) / (w as f32);
            let world_x: f32 = (u - 0.5) * 32.0;
            let base_idx: usize = (py * w + px) * 4;
            let sample: OceanSurfaceSample = ocean.sample_world_xz(world_x, world_z);
            let wake_disp: f32 = wake.sample_displacement(world_x * 0.25, world_z * 0.25);
            let wake_foam: f32 = wake.sample_foam(world_x * 0.25, world_z * 0.25);
            let depth: f32 = (3.5 + (1.0 - v) * 14.0).max(0.6);
            let optics: OceanOpticalSample =
                ocean.evaluate_optics(&sample, view_dir, sun_dir, depth, sky_col);
            let col: Vec3 = optics.get_water_color();
            let foam_boost: f32 = (wake_foam * 0.85 + wake_disp.abs() * 0.9).clamp(0.0, 0.85);
            let dx_hull: f32 = world_x - hull_pos.get_x();
            let dz_hull: f32 = world_z - hull_pos.get_z();
            let on_hull: bool = dx_hull.abs() < 2.2 && dz_hull.abs() < 1.1;
            let (r, g, b): (f32, f32, f32) = if on_hull {
                (0.92, 0.52, 0.20)
            } else {
                (
                    (col.get_x() * (1.0 - foam_boost) + foam_boost).clamp(0.0, 1.0),
                    (col.get_y() * (1.0 - foam_boost) + foam_boost).clamp(0.0, 1.0),
                    (col.get_z() * (1.0 - foam_boost) + foam_boost).clamp(0.0, 1.0),
                )
            };
            out_rgba[base_idx] = (r.powf(0.4545) * 255.0).round() as u8;
            out_rgba[base_idx + 1] = (g.powf(0.4545) * 255.0).round() as u8;
            out_rgba[base_idx + 2] = (b.powf(0.4545) * 255.0).round() as u8;
            out_rgba[base_idx + 3] = 255;
        }
    }
}

/// Converts a logical pointer coordinate inside `bounds` into clamped normalized `(u, v)` coordinates in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `Point` - Logical pointer position.
/// - `Rect` - Active canvas bounds.
///
/// # Returns
///
/// - `(f32, f32)` - Clamped normalized `(u, v)` pair.
#[must_use]
pub(crate) fn normalize_fluid_pointer(pos: Point, bounds: Rect) -> (f32, f32) {
    let w: f32 = bounds.get_width().max(1.0);
    let h: f32 = bounds.get_height().max(1.0);
    let u: f32 = ((pos.get_x() - bounds.get_x()) / w).clamp(0.0, 1.0);
    let v: f32 = ((pos.get_y() - bounds.get_y()) / h).clamp(0.0, 1.0);
    (u, v)
}
