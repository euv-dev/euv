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

/// Computes crisp viewport-aspect-preserving HiDPI framebuffer dimensions `(width, height)` for `EuvFluidViewport`.
///
/// # Arguments
///
/// - `Rect` - Live logical canvas bounds.
/// - `f32` - Active display physical `scale_factor`.
/// - `bool` - Whether the viewport is currently presented in fullscreen mode.
///
/// # Returns
///
/// - `(u32, u32)` - Multiple-of-8 `(width, height)` pixel dimensions (`>= 512x288` native, `>= 480x270` wasm).
#[must_use]
pub fn compute_fluid_target_dims(bounds: Rect, scale_factor: f32, fullscreen: bool) -> (u32, u32) {
    let bw: f32 = bounds.get_width();
    let bh: f32 = bounds.get_height();
    let aspect: f32 = if bw.is_finite() && bh.is_finite() && bw >= 32.0 && bh >= 32.0 {
        (bw / bh).clamp(0.75, 2.5)
    } else {
        FLUID_VP_DEFAULT_ASPECT
    };
    let dpr: f32 = if scale_factor.is_finite() {
        scale_factor.clamp(0.5, 4.0)
    } else {
        1.0
    };
    let max_w: u32 = if fullscreen {
        FLUID_VP_MAX_FS_W
    } else {
        FLUID_VP_MAX_INLINE_W
    };
    let max_h: u32 = if fullscreen {
        FLUID_VP_MAX_FS_H
    } else {
        FLUID_VP_MAX_INLINE_H
    };
    let phys_w: f32 = if bw.is_finite() && bw >= 32.0 {
        bw * dpr * 0.72
    } else {
        FLUID_VP_DEFAULT_W as f32
    };
    let mut target_w: f32 = phys_w.clamp(FLUID_VP_MIN_W as f32, max_w as f32);
    let mut target_h: f32 = target_w / aspect;
    if target_h > (max_h as f32) {
        target_h = max_h as f32;
        target_w = (target_h * aspect).clamp(FLUID_VP_MIN_W as f32, max_w as f32);
    }
    if target_h < (FLUID_VP_MIN_H as f32) {
        target_h = FLUID_VP_MIN_H as f32;
        target_w = (target_h * aspect).clamp(FLUID_VP_MIN_W as f32, max_w as f32);
    }
    let snapped_w: u32 = (((target_w / 8.0).round() as u32) * 8).clamp(FLUID_VP_MIN_W, max_w);
    let snapped_h: u32 = (((target_h / 8.0).round() as u32) * 8).clamp(FLUID_VP_MIN_H, max_h);
    (snapped_w, snapped_h)
}

/// Evaluates a smooth C1 Hermite transition between `edge0` and `edge1`.
///
/// # Arguments
///
/// - `f32` - Lower transition edge.
/// - `f32` - Upper transition edge.
/// - `f32` - Input scalar value.
///
/// # Returns
///
/// - `f32` - Smoothly interpolated value in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn fluid_smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom: f32 = edge1 - edge0;
    if denom.abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t: f32 = ((x - edge0) / denom).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Extracts heading yaw (radians around `+Y`) and roll tilt from a `BuoyantHull3D` unit quaternion.
///
/// # Arguments
///
/// - `Quat` - Vessel unit orientation quaternion.
///
/// # Returns
///
/// - `(f32, f32)` - Tuple `(yaw_rad, roll_tilt)`.
#[must_use]
pub(crate) fn extract_hull_yaw_roll(q: Quat) -> (f32, f32) {
    let x: f32 = q.get_x();
    let y: f32 = q.get_y();
    let z: f32 = q.get_z();
    let w: f32 = q.get_w();
    let siny_cosp: f32 = 2.0 * (w * y + x * z);
    let cosy_cosp: f32 = 1.0 - 2.0 * (y * y + z * z);
    let yaw: f32 = siny_cosp.atan2(cosy_cosp);
    let roll: f32 = (2.0 * (w * x + y * z)).clamp(-0.6, 0.6);
    (if yaw.is_finite() { yaw } else { 0.0 }, roll)
}

/// Evaluates the sleek yacht half-beam profile in meters for normalized hull station `u_len in [0.0, 1.0]` (`0` = stern, `1` = pointed bow).
///
/// # Arguments
///
/// - `f32` - Normalized longitudinal hull station in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f32` - Half-beam width in meters.
#[must_use]
pub(crate) fn yacht_half_beam(u_len: f32) -> f32 {
    let max_half_beam: f32 = 1.18;
    let u: f32 = u_len.clamp(0.0, 1.0);
    if u <= 0.34 {
        let s: f32 = (0.34 - u) / 0.34;
        max_half_beam * (1.0 - 0.19 * s * s)
    } else {
        let s: f32 = (u - 0.34) / 0.66;
        max_half_beam * (1.0 - s.powf(1.78)).max(0.0).sqrt()
    }
}

/// Evaluates an approximate Euclidean signed distance (negative inside) to the sculpted sleek yacht silhouette in local `(lx, lz)` meters.
///
/// # Arguments
///
/// - `f32` - Longitudinal vessel coordinate (`-2.4` stern transom to `+3.0` pointed bow tip).
/// - `f32` - Lateral vessel coordinate (`0.0` centerline).
///
/// # Returns
///
/// - `f32` - Signed distance in meters (`< 0.0` inside hull, `> 0.0` in open water).
#[must_use]
pub(crate) fn yacht_planform_sdf(lx: f32, lz: f32) -> f32 {
    let stern_x: f32 = -2.40;
    let bow_x: f32 = 3.00;
    let length: f32 = bow_x - stern_x;
    let az: f32 = lz.abs();
    if lx < stern_x {
        let stern_hb: f32 = yacht_half_beam(0.0) - 0.12;
        let dx: f32 = stern_x - lx;
        let dz: f32 = (az - stern_hb).max(0.0);
        return (dx * dx + dz * dz).sqrt() - 0.12;
    }
    if lx > bow_x {
        let dx: f32 = lx - bow_x;
        return (dx * dx + az * az).sqrt();
    }
    let u: f32 = ((lx - stern_x) / length).clamp(0.0, 1.0);
    let hb: f32 = yacht_half_beam(u);
    let du: f32 = 0.015;
    let hb_slope: f32 = (yacht_half_beam((u + du).min(1.0)) - yacht_half_beam((u - du).max(0.0)))
        / (2.0 * du * length);
    let side_dist: f32 = (az - hb) / (1.0 + hb_slope * hb_slope).sqrt();
    let stern_dist: f32 = stern_x - lx;
    let bow_dist: f32 = lx - bow_x;
    side_dist.max(stern_dist).max(bow_dist)
}

/// Evaluates the anti-aliased sculpted yacht/speedboat layers, waterline drop shadow, and twin Kelvin V-wake trails at local `(lx, lz)`.
///
/// # Arguments
///
/// - `f32` - Longitudinal vessel-local X coordinate in meters (`+X` toward bow).
/// - `f32` - Lateral vessel-local Z coordinate in meters.
/// - `f32` - Approximate world meters per output pixel for analytical sub-pixel AA.
/// - `f32` - Vessel roll tilt factor for subtle 3D deck shading.
/// - `f32` - Simulation clock in seconds animating wake foam ripples.
///
/// # Returns
///
/// - `(f32, f32, Vec3, f32)` - Tuple `(hull_coverage, water_shadow_darkening, hull_linear_rgb, wake_foam_boost)`.
#[must_use]
pub(crate) fn evaluate_yacht_and_wake(
    lx: f32,
    lz: f32,
    pixel_world_m: f32,
    roll_tilt: f32,
    wake_time: f32,
) -> (f32, f32, Vec3, f32) {
    let aa: f32 = (pixel_world_m * 1.35).max(0.025);
    let sdf: f32 = yacht_planform_sdf(lx, lz);
    let hull_cov: f32 = fluid_smoothstep(aa, -aa, sdf);
    let shadow_sdf: f32 = yacht_planform_sdf(lx + 0.22, lz - 0.30);
    let water_shadow: f32 = fluid_smoothstep(0.45, -0.05, shadow_sdf) * 0.44 * (1.0 - hull_cov);
    let az: f32 = lz.abs();
    let mut wake_foam: f32 = 0.0;
    if sdf > -0.05 && sdf < 0.48 {
        let bow_weight: f32 = fluid_smoothstep(-1.6, 2.7, lx);
        let collar: f32 = fluid_smoothstep(0.44, 0.02, sdf) * (0.28 + 0.52 * bow_weight);
        let ripple: f32 = 0.72 + 0.28 * (lx * 3.8 - wake_time * 4.5 + az * 3.0).sin();
        wake_foam = wake_foam.max(collar * ripple);
    }
    if lx < -1.8 {
        let aft: f32 = (-2.15 - lx).max(0.0);
        let arm_center: f32 = 0.78 + aft * 0.36;
        let arm_width: f32 = 0.30 + aft * 0.095;
        let arm_dist: f32 = (az - arm_center).abs();
        let arm_env: f32 = (-((arm_dist / arm_width) * (arm_dist / arm_width))).exp();
        let decay: f32 = (-aft * 0.115).exp();
        let wave_mod: f32 = 0.62 + 0.38 * (aft * 4.2 - wake_time * 4.2 + arm_dist * 4.0).sin();
        let v_wake: f32 = arm_env * decay * wave_mod * 0.78 * fluid_smoothstep(0.0, 0.45, aft);
        let prop_wash: f32 =
            (-((az / (0.44 + aft * 0.055)).powi(2))).exp() * (-aft * 0.22).exp() * 0.56;
        wake_foam = (wake_foam + v_wake + prop_wash).clamp(0.0, 0.92);
    }
    if hull_cov <= 1e-4 {
        return (0.0, water_shadow, Vec3::zero(), wake_foam);
    }
    let deck_slope: f32 = (lz * 0.22 + roll_tilt * 0.45).clamp(-0.65, 0.65);
    let deck_light: f32 = (0.86 - deck_slope * 0.24 + (lx * 0.035)).clamp(0.58, 1.08);
    let navy_side: Vec3 = Vec3::new(0.055, 0.125, 0.255).scale(deck_light);
    let white_deck: Vec3 = Vec3::new(0.92, 0.95, 0.98).scale(deck_light);
    let inner_deck_mask: f32 = fluid_smoothstep(-0.08, -0.17, sdf);
    let mut col: Vec3 = navy_side.lerp(white_deck, inner_deck_mask);
    let trim_ring: f32 = fluid_smoothstep(0.06, 0.0, (sdf + 0.11).abs());
    col = col.lerp(
        Vec3::new(0.84, 0.34, 0.18).scale(deck_light),
        trim_ring * 0.85,
    );
    let teak_x: f32 = fluid_smoothstep(-2.34, -2.24, lx) * fluid_smoothstep(-0.98, -1.08, lx);
    let teak_mask: f32 = teak_x * fluid_smoothstep(-0.16, -0.24, sdf);
    if teak_mask > 1e-3 {
        let seam_phase: f32 = ((lz + 2.0) / 0.13).fract();
        let seam: f32 = fluid_smoothstep(0.08, 0.0, seam_phase.min(1.0 - seam_phase));
        let teak_col: Vec3 = Vec3::new(0.52, 0.31, 0.14)
            .lerp(Vec3::new(0.18, 0.11, 0.06), seam * 0.72)
            .scale(deck_light);
        col = col.lerp(teak_col, teak_mask);
    }
    let cockpit_x: f32 = fluid_smoothstep(-1.02, -0.92, lx) * fluid_smoothstep(0.56, 0.44, lx);
    let cockpit_z: f32 = fluid_smoothstep(0.76, 0.66, az);
    let cockpit_mask: f32 = cockpit_x * cockpit_z * inner_deck_mask;
    if cockpit_mask > 1e-3 {
        let interior: Vec3 = Vec3::new(0.09, 0.12, 0.17).scale(0.85 + 0.25 * deck_light);
        col = col.lerp(interior, cockpit_mask);
        let seat_x: f32 = fluid_smoothstep(-0.22, -0.14, lx) * fluid_smoothstep(0.32, 0.24, lx);
        let seat_z: f32 = fluid_smoothstep(0.22, 0.15, (az - 0.34).abs());
        let seat_mask: f32 = seat_x * seat_z * cockpit_mask;
        let cushion_col: Vec3 = Vec3::new(0.76, 0.68, 0.56).scale(deck_light);
        col = col.lerp(cushion_col, seat_mask);
        let sofa_x: f32 = fluid_smoothstep(-0.94, -0.84, lx) * fluid_smoothstep(-0.56, -0.66, lx);
        let sofa_z: f32 = fluid_smoothstep(0.60, 0.50, az);
        col = col.lerp(cushion_col, sofa_x * sofa_z * cockpit_mask);
    }
    let ws_curve_x: f32 = 0.74 - 0.62 * (lz / 0.84) * (lz / 0.84);
    let ws_dist_x: f32 = (lx - ws_curve_x).abs() - 0.14;
    let ws_dist_z: f32 = az - 0.82;
    let ws_mask: f32 = fluid_smoothstep(aa, -aa, ws_dist_x.max(ws_dist_z)) * inner_deck_mask;
    if ws_mask > 1e-3 {
        let glint_band: f32 = fluid_smoothstep(0.18, 0.0, (lx - lz * 0.45 - 0.52).abs());
        let glass_col: Vec3 =
            Vec3::new(0.04, 0.09, 0.16).lerp(Vec3::new(0.68, 0.86, 0.98), 0.22 + glint_band * 0.62);
        col = col.lerp(glass_col, ws_mask);
    }
    let hatch_x: f32 = fluid_smoothstep(1.06, 1.14, lx) * fluid_smoothstep(1.94, 1.84, lx);
    let hatch_z: f32 = fluid_smoothstep(0.34, 0.26, az);
    let hatch_mask: f32 = hatch_x * hatch_z * inner_deck_mask;
    if hatch_mask > 1e-3 {
        let hatch_col: Vec3 = Vec3::new(0.08, 0.14, 0.23).scale(deck_light);
        col = col.lerp(hatch_col, hatch_mask * 0.88);
    }
    (hull_cov, water_shadow, col, wake_foam)
}

/// Shades a contiguous row band `[rows.0..rows.1)` of the HiDPI optical Ocean + Wake + Sculpted Yacht scene.
///
/// # Arguments
///
/// - `&OceanSurface3D` - Active multi-cascade Gerstner/JONSWAP ocean surface.
/// - `&BuoyantHull3D` - Active floating buoyant hull.
/// - `&WaveHeightfield2D` - Active interactive wake heightfield.
/// - `(usize, usize)` - Output dimensions `(width, height)`.
/// - `(usize, usize)` - Contiguous `(y_start, y_end)` row band.
/// - `WritePixelFn` - Callback writing encoded `[r, g, b, 255]` at global pixel index.
pub(crate) fn shade_ocean_row_band<WritePixelFn>(
    ocean: &OceanSurface3D,
    hull: &BuoyantHull3D,
    wake: &WaveHeightfield2D,
    dims: (usize, usize),
    rows: (usize, usize),
    write_pixel: WritePixelFn,
) where
    WritePixelFn: Fn(usize, [u8; 4]),
{
    let (w, h): (usize, usize) = dims;
    let (y_start, y_end): (usize, usize) = rows;
    let sun_dir: Vec3 = Vec3::new(0.46, 0.68, 0.56).normalize();
    let view_dir: Vec3 = Vec3::new(0.0, 0.64, 0.77).normalize();
    let half_vec: Vec3 = (sun_dir + view_dir).normalize();
    let hull_pos: Vec3 = hull.get_position();
    let (yaw, roll_tilt): (f32, f32) = extract_hull_yaw_roll(hull.get_orientation());
    let cos_yaw: f32 = yaw.cos();
    let sin_yaw: f32 = yaw.sin();
    let wake_time: f32 = ocean.get_sim_time_secs();
    let span_z: f32 = 16.0;
    let aspect: f32 = (w as f32) / (h.max(1) as f32);
    let span_x: f32 = span_z * aspect;
    let pixel_world_m: f32 = span_z / (h.max(1) as f32);
    let wake_eps: f32 = 0.08;
    for py in y_start..y_end {
        let v: f32 = ((py as f32) + 0.5) / (h as f32);
        let world_z: f32 = (v - 0.5) * span_z;
        let sky_col: Vec3 = Vec3::new(0.28, 0.54, 0.88).lerp(Vec3::new(0.68, 0.84, 0.98), v);
        let depth: f32 = (2.2 + (1.0 - v) * 14.5).max(0.75);
        for px in 0..w {
            let u: f32 = ((px as f32) + 0.5) / (w as f32);
            let world_x: f32 = (u - 0.5) * span_x;
            let sample: OceanSurfaceSample = ocean.sample_parametric(world_x, world_z);
            let wx_wake: f32 = world_x * 0.25;
            let wz_wake: f32 = world_z * 0.25;
            let wake_disp: f32 = wake.sample_displacement(wx_wake, wz_wake);
            let wake_dx: f32 = wake.sample_displacement(wx_wake + wake_eps, wz_wake)
                - wake.sample_displacement(wx_wake - wake_eps, wz_wake);
            let wake_dz: f32 = wake.sample_displacement(wx_wake, wz_wake + wake_eps)
                - wake.sample_displacement(wx_wake, wz_wake - wake_eps);
            let wake_foam_field: f32 = wake.sample_foam(wx_wake, wz_wake);
            let mut surf_sample: OceanSurfaceSample = sample;
            let perturbed_n: Vec3 =
                (sample.get_normal() + Vec3::new(-wake_dx * 2.2, 0.0, -wake_dz * 2.2)).normalize();
            surf_sample.set_normal(perturbed_n);
            let optics: OceanOpticalSample =
                ocean.evaluate_optics(&surf_sample, view_dir, sun_dir, depth, sky_col);
            let spec_ndh: f32 = perturbed_n.dot(half_vec).max(0.0);
            let sun_sparkle: f32 = spec_ndh.powi(96) * 1.45 + spec_ndh.powi(18) * 0.16;
            let mut water_rgb: Vec3 =
                optics.get_water_color() + Vec3::new(1.0, 0.96, 0.86).scale(sun_sparkle);
            let rel_x: f32 = world_x - hull_pos.get_x();
            let rel_z: f32 = world_z - hull_pos.get_z();
            let local_x: f32 = rel_x * cos_yaw + rel_z * sin_yaw;
            let local_z: f32 = -rel_x * sin_yaw + rel_z * cos_yaw;
            let (hull_cov, water_shadow, hull_rgb, yacht_wake_foam): (f32, f32, Vec3, f32) =
                evaluate_yacht_and_wake(local_x, local_z, pixel_world_m, roll_tilt, wake_time);
            let total_foam: f32 = (sample.get_foam_mask() * 0.55
                + wake_foam_field * 0.82
                + wake_disp.abs() * 0.65
                + yacht_wake_foam)
                .clamp(0.0, 0.92);
            water_rgb = water_rgb.scale(1.0 - water_shadow);
            let foam_rgb: Vec3 = Vec3::new(0.92, 0.96, 0.99);
            water_rgb = water_rgb.lerp(foam_rgb, total_foam);
            let final_lin: Vec3 = water_rgb.lerp(hull_rgb, hull_cov);
            let r_tm: f32 = (final_lin.get_x() / (1.0 + final_lin.get_x() * 0.35)).clamp(0.0, 1.0);
            let g_tm: f32 = (final_lin.get_y() / (1.0 + final_lin.get_y() * 0.35)).clamp(0.0, 1.0);
            let b_tm: f32 = (final_lin.get_z() / (1.0 + final_lin.get_z() * 0.35)).clamp(0.0, 1.0);
            let rgba: [u8; 4] = [
                (r_tm.powf(0.4545) * 255.0).round() as u8,
                (g_tm.powf(0.4545) * 255.0).round() as u8,
                (b_tm.powf(0.4545) * 255.0).round() as u8,
                255,
            ];
            write_pixel(py * w + px, rgba);
        }
    }
}

/// Maps normalized viewport coordinates into a crisp HiDPI parallelized optical Ocean + Wake + Sculpted Yacht RGBA8 buffer.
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
    if w == 0 || h == 0 || out_rgba.len() < w * h * 4 {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if h >= 32 && w * h >= 4096 {
        let view: FluidRgbaMutView = FluidRgbaMutView {
            ptr: out_rgba.as_mut_ptr(),
        };
        global_engine_worker_pool().parallel_for_chunks(h, 8, |y0: usize, y1: usize, _: usize| {
            shade_ocean_row_band(
                ocean,
                hull,
                wake,
                (w, h),
                (y0, y1),
                |pixel_idx: usize, rgba: [u8; 4]| {
                    // SAFETY: Each worker exclusively owns rows `[y0..y1)` within `w * h`.
                    unsafe { view.write_rgba(pixel_idx, rgba) };
                },
            );
        });
        return;
    }
    let out_cell: RefCell<&mut [u8]> = RefCell::new(out_rgba);
    shade_ocean_row_band(
        ocean,
        hull,
        wake,
        (w, h),
        (0, h),
        |pixel_idx: usize, rgba: [u8; 4]| {
            if let Ok(mut slice) = out_cell.try_borrow_mut() {
                let base: usize = pixel_idx * 4;
                slice[base] = rgba[0];
                slice[base + 1] = rgba[1];
                slice[base + 2] = rgba[2];
                slice[base + 3] = rgba[3];
            }
        },
    );
}

/// Evaluates the dark slate studio basin background with crisp world-meter grid lines at `(wx, wy)`.
///
/// # Arguments
///
/// - `f32` - World-space horizontal coordinate in meters.
/// - `f32` - World-space vertical coordinate in meters.
/// - `f32` - Normalized vertical screen coordinate in `[0.0, 1.0]`.
/// - `f32` - World meters per pixel for crisp 1px anti-aliased grid lines.
///
/// # Returns
///
/// - `Vec3` - Linear RGB slate basin backdrop color.
#[must_use]
pub(crate) fn sample_sph_basin_backdrop(wx: f32, wy: f32, v_norm: f32, px_world_m: f32) -> Vec3 {
    let base_top: Vec3 = Vec3::new(0.032, 0.052, 0.095);
    let base_bot: Vec3 = Vec3::new(0.058, 0.092, 0.158);
    let mut bg: Vec3 = base_top.lerp(base_bot, v_norm);
    let grid_spacing: f32 = 0.40;
    let fx: f32 = ((wx / grid_spacing).fract() + 1.0).fract();
    let fy: f32 = ((wy / grid_spacing).fract() + 1.0).fract();
    let dx_m: f32 = fx.min(1.0 - fx) * grid_spacing;
    let dy_m: f32 = fy.min(1.0 - fy) * grid_spacing;
    let line_w: f32 = (px_world_m * 1.15).max(0.004);
    let gx_line: f32 = fluid_smoothstep(line_w, 0.0, dx_m);
    let gy_line: f32 = fluid_smoothstep(line_w, 0.0, dy_m);
    let line_cov: f32 = gx_line.max(gy_line);
    bg = bg.lerp(Vec3::new(0.14, 0.22, 0.34), line_cov * 0.42);
    let floor_glow: f32 = fluid_smoothstep(0.10, 0.0, wy.abs());
    bg = bg + Vec3::new(0.04, 0.14, 0.22).scale(floor_glow);
    bg
}

/// Shades a contiguous HiDPI row band `[rows.0..rows.1)` of the 2D SPH metaball liquid inside a dark slate studio basin.
///
/// # Arguments
///
/// - `&[f32]` - Full-frame Wyvill metaball scalar density buffer (`width * height`).
/// - `(usize, usize)` - Output dimensions `(width, height)`.
/// - `(Vec2, Vec2)` - World domain `(world_min, world_max)`.
/// - `(f32, f32)` - Metaball `(iso_level, influence_radius)`.
/// - `(usize, usize)` - Contiguous `(y_start, y_end)` row band.
/// - `WritePixelFn` - Callback writing encoded `[r, g, b, 255]` at global pixel index.
pub(crate) fn shade_sph_basin_row_band<WritePixelFn>(
    field: &[f32],
    dims: (usize, usize),
    world_bounds: (Vec2, Vec2),
    metaball_params: (f32, f32),
    rows: (usize, usize),
    write_pixel: WritePixelFn,
) where
    WritePixelFn: Fn(usize, [u8; 4]),
{
    let (w, h): (usize, usize) = dims;
    let (wmin, wmax): (Vec2, Vec2) = world_bounds;
    let (iso, radius): (f32, f32) = metaball_params;
    let (y_start, y_end): (usize, usize) = rows;
    let span_x: f32 = (wmax.get_x() - wmin.get_x()).abs().max(1e-4);
    let span_y: f32 = (wmax.get_y() - wmin.get_y()).abs().max(1e-4);
    let px_per_m_x: f32 = (w as f32) / span_x;
    let px_per_m_y: f32 = (h as f32) / span_y;
    let px_world_m: f32 = span_y / (h.max(1) as f32);
    let grad_scale_x: f32 = (px_per_m_x * radius * 0.18).max(1.8);
    let grad_scale_y: f32 = (px_per_m_y * radius * 0.18).max(1.8);
    let light_dir: Vec3 = Vec3::new(-0.44, 0.72, 0.54).normalize();
    let half_vec: Vec3 = (light_dir + Vec3::new(0.0, 0.0, 1.0)).normalize();
    let fill_dir: Vec3 = Vec3::new(0.62, 0.36, 0.69).normalize();
    let deep_col: Vec3 = Vec3::new(0.028, 0.24, 0.58);
    let shallow_col: Vec3 = Vec3::new(0.14, 0.76, 0.94);
    let spec_col: Vec3 = Vec3::new(0.92, 0.98, 1.0);
    let base_aa: f32 = (iso * 0.15).max(0.025);
    for py in y_start..y_end {
        let v_norm: f32 = ((py as f32) + 0.5) / (h as f32);
        let wy: f32 = wmax.get_y() - ((py as f32) + 0.5) / px_per_m_y;
        let row: usize = py * w;
        let row_up: usize = py.saturating_sub(1) * w;
        let row_dn: usize = (py + 1).min(h - 1) * w;
        for px in 0..w {
            let wx: f32 = wmin.get_x() + ((px as f32) + 0.5) / px_per_m_x;
            let idx: usize = row + px;
            let val: f32 = field[idx];
            let bg: Vec3 = sample_sph_basin_backdrop(wx, wy, v_norm, px_world_m);
            let xl: usize = px.saturating_sub(1);
            let xr: usize = (px + 1).min(w - 1);
            let gx: f32 = field[row + xl] - field[row + xr];
            let gy: f32 = field[row_dn + px] - field[row_up + px];
            let grad_mag: f32 = (gx * gx + gy * gy).sqrt();
            let aa_band: f32 = (grad_mag * 0.85).max(base_aa);
            let cov: f32 = fluid_smoothstep(iso - aa_band, iso + aa_band, val);
            let final_col: Vec3 = if cov <= 1e-4 {
                bg
            } else {
                let normal: Vec3 =
                    Vec3::new(gx * grad_scale_x, gy * grad_scale_y, 0.48).normalize();
                let depth_t: f32 = ((val - iso) / (iso * 2.4)).clamp(0.0, 1.0);
                let refracted_bg: Vec3 = sample_sph_basin_backdrop(
                    wx - normal.get_x() * 0.10,
                    wy - normal.get_y() * 0.10,
                    v_norm,
                    px_world_m,
                );
                let transmittance: f32 = (-depth_t * 2.2).exp().clamp(0.10, 0.85);
                let water_body: Vec3 = shallow_col.lerp(deep_col, depth_t);
                let fresnel: f32 =
                    (0.04 + 0.96 * (1.0 - normal.get_z().clamp(0.0, 1.0)).powi(4)).clamp(0.0, 1.0);
                let diff: f32 = (0.48 + 0.52 * normal.dot(light_dir).max(0.0)).clamp(0.0, 1.0);
                let fill: f32 = normal.dot(fill_dir).max(0.0) * 0.20;
                let spec_sharp: f32 = normal.dot(half_vec).max(0.0).powi(48);
                let spec_soft: f32 = normal.dot(half_vec).max(0.0).powi(10) * 0.16;
                let meniscus: f32 = (1.0 - (val - iso).abs() / (iso * 0.55)).clamp(0.0, 1.0);
                let shaded_water: Vec3 = refracted_bg.scale(transmittance * 0.65)
                    + water_body.scale(diff * (1.0 - transmittance * 0.35) + fill)
                    + spec_col
                        .scale(0.38 * fresnel + 0.86 * spec_sharp + spec_soft + 0.18 * meniscus);
                bg.lerp(shaded_water, cov)
            };
            let r_s: f32 = final_col.get_x().clamp(0.0, 1.0).powf(0.86);
            let g_s: f32 = final_col.get_y().clamp(0.0, 1.0).powf(0.86);
            let b_s: f32 = final_col.get_z().clamp(0.0, 1.0).powf(0.86);
            let rgba: [u8; 4] = [
                (r_s * 255.0).round() as u8,
                (g_s * 255.0).round() as u8,
                (b_s * 255.0).round() as u8,
                255,
            ];
            write_pixel(idx, rgba);
        }
    }
}

/// Rasterizes 2D SPH liquid particles at crisp HiDPI resolution into a dark slate basin with parallel analytic gradient lighting.
///
/// # Arguments
///
/// - `&SphLiquidSolver3D` - Active 2D PBF/SPH liquid solver.
/// - `u32` - Output framebuffer width in pixels.
/// - `u32` - Output framebuffer height in pixels.
/// - `&mut Vec<f32>` - Reusable scalar density scratch buffer.
/// - `&mut [u8]` - Destination RGBA8 buffer (`>= width * height * 4` bytes).
pub(crate) fn rasterize_sph_basin_hd(
    sph: &SphLiquidSolver3D,
    width: u32,
    height: u32,
    scalar_scratch: &mut Vec<f32>,
    out_rgba: &mut [u8],
) {
    let w: usize = width as usize;
    let h: usize = height as usize;
    let total: usize = w.saturating_mul(h);
    if total == 0 || out_rgba.len() < total * 4 {
        return;
    }
    let wmin: Vec2 = Vec2::new(-1.6, 0.0);
    let wmax: Vec2 = Vec2::new(1.6, 2.0);
    let span_x: f32 = (wmax.get_x() - wmin.get_x()).abs().max(1e-4);
    let span_y: f32 = (wmax.get_y() - wmin.get_y()).abs().max(1e-4);
    let radius: f32 = 0.145;
    let inv_r: f32 = 1.0 / radius;
    let iso: f32 = 0.34;
    let px_per_m_x: f32 = (w as f32) / span_x;
    let px_per_m_y: f32 = (h as f32) / span_y;
    let rad_px_x: f32 = radius * px_per_m_x;
    let rad_px_y: f32 = radius * px_per_m_y;
    scalar_scratch.clear();
    scalar_scratch.resize(total, 0.0);
    for particle in sph.get_particles().iter() {
        let pos: Vec3 = particle.get_position();
        let px_w: f32 = pos.get_x();
        let py_w: f32 = pos.get_y();
        if !px_w.is_finite() || !py_w.is_finite() {
            continue;
        }
        let cx: f32 = (px_w - wmin.get_x()) * px_per_m_x;
        let cy: f32 = (wmax.get_y() - py_w) * px_per_m_y;
        let x0: usize = (cx - rad_px_x).floor().max(0.0) as usize;
        let x1: usize = (cx + rad_px_x).ceil().min((w - 1) as f32) as usize;
        let y0: usize = (cy - rad_px_y).floor().max(0.0) as usize;
        let y1: usize = (cy + rad_px_y).ceil().min((h - 1) as f32) as usize;
        for py in y0..=y1 {
            let wy: f32 = wmax.get_y() - ((py as f32) + 0.5) / px_per_m_y;
            let qy: f32 = (wy - py_w) * inv_r;
            let qy2: f32 = qy * qy;
            if qy2 >= 1.0 {
                continue;
            }
            let row: usize = py * w;
            for px in x0..=x1 {
                let wx: f32 = wmin.get_x() + ((px as f32) + 0.5) / px_per_m_x;
                let qx: f32 = (wx - px_w) * inv_r;
                let q_sq: f32 = qx * qx + qy2;
                if q_sq < 1.0 {
                    let t: f32 = 1.0 - q_sq;
                    scalar_scratch[row + px] += t * t * t;
                }
            }
        }
    }
    let field_ref: &[f32] = scalar_scratch.as_slice();
    #[cfg(not(target_arch = "wasm32"))]
    if h >= 32 && total >= 4096 {
        let view: FluidRgbaMutView = FluidRgbaMutView {
            ptr: out_rgba.as_mut_ptr(),
        };
        global_engine_worker_pool().parallel_for_chunks(h, 8, |y0: usize, y1: usize, _: usize| {
            shade_sph_basin_row_band(
                field_ref,
                (w, h),
                (wmin, wmax),
                (iso, radius),
                (y0, y1),
                |pixel_idx: usize, rgba: [u8; 4]| {
                    // SAFETY: Each worker exclusively owns rows `[y0..y1)` within `total`.
                    unsafe { view.write_rgba(pixel_idx, rgba) };
                },
            );
        });
        return;
    }
    let out_cell: RefCell<&mut [u8]> = RefCell::new(out_rgba);
    shade_sph_basin_row_band(
        field_ref,
        (w, h),
        (wmin, wmax),
        (iso, radius),
        (0, h),
        |pixel_idx: usize, rgba: [u8; 4]| {
            if let Ok(mut slice) = out_cell.try_borrow_mut() {
                let base: usize = pixel_idx * 4;
                slice[base] = rgba[0];
                slice[base + 1] = rgba[1];
                slice[base + 2] = rgba[2];
                slice[base + 3] = rgba[3];
            }
        },
    );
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
