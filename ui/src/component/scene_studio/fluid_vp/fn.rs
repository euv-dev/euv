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
pub(crate) fn fluid_solver_label(solver: EuvFluidSolverKind) -> &'static str {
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
pub(crate) fn compute_fluid_target_dims(
    bounds: Rect,
    scale_factor: f32,
    fullscreen: bool,
) -> (u32, u32) {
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
        bw * dpr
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

/// Returns the lazily initialized 4096-entry gamma `0.4545` lookup table for lossless ocean RGBA8 encoding.
///
/// # Returns
///
/// - `&'static [u8; 4096]` - Lookup table mapping `[0.0, 1.0]` linear tonemapped channels to `0..=255`.
#[must_use]
pub(crate) fn fluid_ocean_gamma_lut() -> &'static [u8; 4096] {
    FLUID_OCEAN_GAMMA_LUT.get_or_init(|| {
        let mut table: [u8; 4096] = [0; 4096];
        for (idx, slot) in table.iter_mut().enumerate() {
            let norm_val: f32 = (idx as f32) / 4095.0;
            *slot = (norm_val.powf(0.4545) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        }
        table
    })
}

/// Returns the lazily initialized 4096-entry gamma `0.86` lookup table for lossless SPH basin RGBA8 encoding.
///
/// # Returns
///
/// - `&'static [u8; 4096]` - Lookup table mapping `[0.0, 1.0]` channels to `0..=255`.
#[must_use]
pub(crate) fn fluid_sph_gamma_lut() -> &'static [u8; 4096] {
    FLUID_SPH_GAMMA_LUT.get_or_init(|| {
        let mut table: [u8; 4096] = [0; 4096];
        for (idx, slot) in table.iter_mut().enumerate() {
            let norm_val: f32 = (idx as f32) / 4095.0;
            *slot = (norm_val.powf(0.86) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        }
        table
    })
}

/// Precomputes directional Gerstner wave constants and horizontal scanline step rotations once per frame.
///
/// # Arguments
///
/// - `&OceanSurface3D` - Active multi-cascade Gerstner/JONSWAP ocean surface.
/// - `f32` - World-space horizontal step `step_east` per output pixel column in meters.
///
/// # Returns
///
/// - `([PreparedOceanWave; 32], usize, f32)` - Tuple `(prepared_waves, wave_count, inv_caustic_weight_sum)`.
#[must_use]
pub(crate) fn prepare_ocean_waves(
    ocean: &OceanSurface3D,
    step_east: f32,
) -> ([PreparedOceanWave; 32], usize, f32) {
    let mut prepared: [PreparedOceanWave; 32] = [PreparedOceanWave::default(); 32];
    let waves: &[GerstnerWaveComponent] = ocean.get_waves();
    let count: usize = waves.len().min(32);
    let gravity: f32 = ocean.get_config().get_gravity_mps2();
    let sim_time: f32 = ocean.get_sim_time_secs();
    let mut caustic_weight_sum: f32 = 0.0;
    for idx in 0..count {
        let wave: GerstnerWaveComponent = waves[idx];
        let wavelength: f32 = wave.get_wavelength_m().max(0.05);
        let wave_num: f32 = TAU / wavelength;
        let omega: f32 = (gravity * wave_num).sqrt() * wave.get_speed_multiplier();
        let dir: Vec2 = wave.get_direction();
        let dir_east: f32 = dir.get_x();
        let dir_north: f32 = dir.get_y();
        let amp: f32 = wave.get_amplitude_m();
        let steep: f32 = wave.get_steepness();
        let wave_east: f32 = wave_num * dir_east;
        let wave_north: f32 = wave_num * dir_north;
        let wave_amp: f32 = wave_num * amp;
        let caustic_weight: f32 = wave_amp.clamp(0.01, 1.0);
        caustic_weight_sum += caustic_weight;
        let (sin_step, cos_step): (f32, f32) = (wave_east * step_east).sin_cos();
        prepared[idx] = PreparedOceanWave {
            wave_east,
            wave_north,
            phase_time: wave.get_phase_offset() - omega * sim_time,
            amp,
            slope_east: wave_amp * dir_east,
            slope_north: wave_amp * dir_north,
            steep_dxdx: steep * dir_east * dir_east,
            steep_dxdz: steep * dir_east * dir_north,
            steep_dzdz: steep * dir_north * dir_north,
            caustic_weight,
            sin_step,
            cos_step,
        };
    }
    let inv_caustic_sum: f32 = if caustic_weight_sum > 1e-6 {
        1.0 / caustic_weight_sum
    } else {
        0.0
    };
    (prepared, count, inv_caustic_sum)
}

/// Shades a contiguous row band `[rows.0..rows.1)` of the HiDPI optical Ocean + Wake + Sculpted Yacht scene using exact scanline wave recurrence and gamma LUTs.
///
/// # Arguments
///
/// - `&OceanSurface3D` - Active multi-cascade Gerstner/JONSWAP ocean surface.
/// - `(&[PreparedOceanWave], f32)` - Precomputed directional wave slice and reciprocal caustics weight sum.
/// - `&BuoyantHull3D` - Active floating buoyant hull.
/// - `&WaveHeightfield2D` - Active interactive wake heightfield.
/// - `(usize, usize)` - Output dimensions `(width, height)`.
/// - `(usize, usize)` - Contiguous `(row_start, row_end)` row band.
/// - `WritePixelFn` - Callback writing encoded `[r, g, b, 255]` at global pixel index.
pub(crate) fn shade_ocean_row_band<WritePixelFn>(
    ocean: &OceanSurface3D,
    wave_pack: (&[PreparedOceanWave], f32),
    hull: &BuoyantHull3D,
    wake: &WaveHeightfield2D,
    dims: (usize, usize),
    rows: (usize, usize),
    write_pixel: WritePixelFn,
) where
    WritePixelFn: Fn(usize, [u8; 4]),
{
    let (prepared_waves, inv_caustic_weight): (&[PreparedOceanWave], f32) = wave_pack;
    let (width_px, height_px): (usize, usize) = dims;
    let (row_start, row_end): (usize, usize) = rows;
    let wave_count: usize = prepared_waves.len().min(32);
    let optics: OceanOpticalConfig = ocean.get_config().get_optics();
    let absorb: Vec3 = optics.get_absorption_coeff();
    let deep: Vec3 = optics.get_deep_scatter_color();
    let shallow: Vec3 = optics.get_shallow_tint_color();
    let sss_color: Vec3 = optics.get_sss_color();
    let foam_color_opt: Vec3 = optics.get_foam_color();
    let fresnel_base: f32 = optics.get_fresnel_f0();
    let sss_strength: f32 = optics.get_sss_strength();
    let caustics_strength: f32 = optics.get_caustics_strength();
    let foam_thresh: f32 = optics.get_foam_jacobian_threshold();
    let inv_foam_thresh: f32 = 1.0 / foam_thresh.max(0.1);
    let sun_dir: Vec3 = Vec3::new(0.46, 0.68, 0.56).normalize();
    let view_dir: Vec3 = Vec3::new(0.0, 0.64, 0.77).normalize();
    let half_vec: Vec3 = (sun_dir + view_dir).normalize();
    let sun_elev: f32 = sun_dir.get_y().max(0.12);
    let sun_proj_east_per_depth: f32 = sun_dir.get_x() / sun_elev;
    let sun_proj_north_per_depth: f32 = sun_dir.get_z() / sun_elev;
    let hull_pos: Vec3 = hull.get_position();
    let (yaw, roll_tilt): (f32, f32) = extract_hull_yaw_roll(hull.get_orientation());
    let cos_yaw: f32 = yaw.cos();
    let sin_yaw: f32 = yaw.sin();
    let wake_time: f32 = ocean.get_sim_time_secs();
    let span_north: f32 = 16.0;
    let aspect: f32 = (width_px as f32) / (height_px.max(1) as f32);
    let span_east: f32 = span_north * aspect;
    let step_east: f32 = span_east / (width_px.max(1) as f32);
    let east_origin: f32 = -0.5 * span_east + 0.5 * step_east;
    let pixel_world_meters: f32 = span_north / (height_px.max(1) as f32);
    let wake_eps: f32 = 0.08;
    let wake_cfg: WaveHeightfieldConfig = wake.get_config();
    let wake_origin: Vec2 = wake_cfg.get_origin_xz();
    let wake_cell: f32 = wake_cfg.get_cell_size_m().max(1e-4);
    let wake_min_east: f32 = wake_origin.get_x() - wake_eps;
    let wake_max_east: f32 =
        wake_origin.get_x() + (wake_cfg.get_width() as f32) * wake_cell + wake_eps;
    let wake_min_north: f32 = wake_origin.get_y() - wake_eps;
    let wake_max_north: f32 =
        wake_origin.get_y() + (wake_cfg.get_height() as f32) * wake_cell + wake_eps;
    let wake_has_energy: bool = wake.total_wave_energy() > 1e-6;
    let lut: &'static [u8; 4096] = fluid_ocean_gamma_lut();
    let mut sin_wave: [f32; 32] = [0.0; 32];
    let mut cos_wave: [f32; 32] = [0.0; 32];
    let mut sin_caustic: [f32; 32] = [0.0; 32];
    let mut cos_caustic: [f32; 32] = [0.0; 32];
    for row_idx in row_start..row_end {
        let vert_ratio: f32 = ((row_idx as f32) + 0.5) / (height_px as f32);
        let world_north: f32 = (vert_ratio - 0.5) * span_north;
        let sky_col: Vec3 =
            Vec3::new(0.28, 0.54, 0.88).lerp(Vec3::new(0.68, 0.84, 0.98), vert_ratio);
        let depth: f32 = (2.2 + (1.0 - vert_ratio) * 14.5).max(0.75);
        let trans_red: f32 = (-absorb.get_x().max(0.0) * depth).exp().clamp(0.0, 1.0);
        let trans_green: f32 = (-absorb.get_y().max(0.0) * depth).exp().clamp(0.0, 1.0);
        let trans_blue: f32 = (-absorb.get_z().max(0.0) * depth).exp().clamp(0.0, 1.0);
        let base_refracted: Vec3 = Vec3::new(
            deep.get_x() + (shallow.get_x() - deep.get_x()) * trans_red,
            deep.get_y() + (shallow.get_y() - deep.get_y()) * trans_green,
            deep.get_z() + (shallow.get_z() - deep.get_z()) * trans_blue,
        );
        let depth_fade: f32 = (-0.12 * depth).exp() * (1.0 - (-1.5 * depth).exp());
        let caustic_scale: f32 = caustics_strength * depth_fade * 2.2 * 0.12 * trans_green;
        let proj_east_off: f32 = sun_proj_east_per_depth * depth;
        let proj_north_row: f32 = world_north + sun_proj_north_per_depth * depth;
        let wake_north: f32 = world_north * 0.25;
        let rel_north: f32 = world_north - hull_pos.get_z();
        for col_idx in 0..width_px {
            let world_east: f32 = east_origin + (col_idx as f32) * step_east;
            if (col_idx & 127) == 0 {
                let proj_east: f32 = world_east + proj_east_off;
                for wave_idx in 0..wave_count {
                    let wave_item: PreparedOceanWave = prepared_waves[wave_idx];
                    let theta: f32 = wave_item.wave_east * world_east
                        + wave_item.wave_north * world_north
                        + wave_item.phase_time;
                    let (sin_phase, cos_phase): (f32, f32) = theta.sin_cos();
                    sin_wave[wave_idx] = sin_phase;
                    cos_wave[wave_idx] = cos_phase;
                    let caustic_theta: f32 = wave_item.wave_east * proj_east
                        + wave_item.wave_north * proj_north_row
                        + wave_item.phase_time;
                    let (sin_cphase, cos_cphase): (f32, f32) = caustic_theta.sin_cos();
                    sin_caustic[wave_idx] = sin_cphase;
                    cos_caustic[wave_idx] = cos_cphase;
                }
            }
            let mut disp_elev: f32 = 0.0;
            let mut dpx_dx: f32 = 1.0;
            let mut dpy_dx: f32 = 0.0;
            let mut dpz_dx: f32 = 0.0;
            let mut dpx_dz: f32 = 0.0;
            let mut dpy_dz: f32 = 0.0;
            let mut dpz_dz: f32 = 1.0;
            let mut caustic_sum: f32 = 0.0;
            for wave_idx in 0..wave_count {
                let wave_item: PreparedOceanWave = prepared_waves[wave_idx];
                let sin_phase: f32 = sin_wave[wave_idx];
                let cos_phase: f32 = cos_wave[wave_idx];
                disp_elev += wave_item.amp * cos_phase;
                dpx_dx -= wave_item.steep_dxdx * cos_phase;
                dpy_dx -= wave_item.slope_east * sin_phase;
                dpz_dx -= wave_item.steep_dxdz * cos_phase;
                dpx_dz -= wave_item.steep_dxdz * cos_phase;
                dpy_dz -= wave_item.slope_north * sin_phase;
                dpz_dz -= wave_item.steep_dzdz * cos_phase;
                let half_caustic: f32 = 0.5 + 0.5 * cos_caustic[wave_idx];
                caustic_sum +=
                    (half_caustic * half_caustic * half_caustic) * wave_item.caustic_weight;
                sin_wave[wave_idx] =
                    sin_phase * wave_item.cos_step + cos_phase * wave_item.sin_step;
                cos_wave[wave_idx] =
                    cos_phase * wave_item.cos_step - sin_phase * wave_item.sin_step;
                let sin_cphase: f32 = sin_caustic[wave_idx];
                let cos_cphase: f32 = cos_caustic[wave_idx];
                sin_caustic[wave_idx] =
                    sin_cphase * wave_item.cos_step + cos_cphase * wave_item.sin_step;
                cos_caustic[wave_idx] =
                    cos_cphase * wave_item.cos_step - sin_cphase * wave_item.sin_step;
            }
            let nx_raw: f32 = dpy_dz * dpz_dx - dpz_dz * dpy_dx;
            let ny_raw: f32 = dpz_dz * dpx_dx - dpx_dz * dpz_dx;
            let nz_raw: f32 = dpx_dz * dpy_dx - dpy_dz * dpx_dx;
            let norm_inv: f32 = 1.0
                / (nx_raw * nx_raw + ny_raw * ny_raw + nz_raw * nz_raw)
                    .sqrt()
                    .max(1e-6);
            let mut norm_east: f32 = nx_raw * norm_inv;
            let mut norm_elev: f32 = ny_raw * norm_inv;
            let mut norm_north: f32 = nz_raw * norm_inv;
            let jacobian: f32 = dpx_dx * dpz_dz - dpx_dz * dpz_dx;
            let fold_foam: f32 = if jacobian < foam_thresh {
                ((foam_thresh - jacobian) * inv_foam_thresh).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let crest_boost: f32 =
                (disp_elev.max(0.0) * 0.25 * (1.0 - jacobian).max(0.0)).clamp(0.0, 0.45);
            let sample_foam: f32 = (fold_foam + crest_boost).clamp(0.0, 1.0);
            let wake_east: f32 = world_east * 0.25;
            let mut wake_disp: f32 = 0.0;
            let mut wake_foam_field: f32 = 0.0;
            if wake_has_energy
                && wake_east >= wake_min_east
                && wake_east <= wake_max_east
                && wake_north >= wake_min_north
                && wake_north <= wake_max_north
            {
                wake_disp = wake.sample_displacement(wake_east, wake_north);
                let wake_dx: f32 = wake.sample_displacement(wake_east + wake_eps, wake_north)
                    - wake.sample_displacement(wake_east - wake_eps, wake_north);
                let wake_dz: f32 = wake.sample_displacement(wake_east, wake_north + wake_eps)
                    - wake.sample_displacement(wake_east, wake_north - wake_eps);
                wake_foam_field = wake.sample_foam(wake_east, wake_north);
                if wake_dx.abs() + wake_dz.abs() > 1e-5 {
                    let perturbed_east: f32 = norm_east - wake_dx * 2.2;
                    let perturbed_north: f32 = norm_north - wake_dz * 2.2;
                    let pn_inv: f32 = 1.0
                        / (perturbed_east * perturbed_east
                            + norm_elev * norm_elev
                            + perturbed_north * perturbed_north)
                            .sqrt()
                            .max(1e-6);
                    norm_east = perturbed_east * pn_inv;
                    norm_elev *= pn_inv;
                    norm_north = perturbed_north * pn_inv;
                }
            }
            let normal_dot_view: f32 = (norm_east * view_dir.get_x()
                + norm_elev * view_dir.get_y()
                + norm_north * view_dir.get_z())
            .clamp(0.0, 1.0);
            let om_nv: f32 = 1.0 - normal_dot_view;
            let om_nv_sq: f32 = om_nv * om_nv;
            let fresnel: f32 = (fresnel_base + (1.0 - fresnel_base) * om_nv_sq * om_nv_sq * om_nv)
                .clamp(fresnel_base, 1.0);
            let back_east: f32 = sun_dir.get_x() + norm_east * 0.35;
            let back_elev: f32 = sun_dir.get_y() + norm_elev * 0.35;
            let back_north: f32 = sun_dir.get_z() + norm_north * 0.35;
            let back_inv: f32 = 1.0
                / (back_east * back_east + back_elev * back_elev + back_north * back_north)
                    .sqrt()
                    .max(1e-6);
            let backlit: f32 = (-(view_dir.get_x() * back_east
                + view_dir.get_y() * back_elev
                + view_dir.get_z() * back_north)
                * back_inv)
                .clamp(0.0, 1.0);
            let crest_thin: f32 = (0.25 + disp_elev.max(0.0) * 0.65).clamp(0.1, 1.6);
            let sss_fac: f32 =
                sss_strength * backlit * backlit * backlit * crest_thin * sun_dir.get_y().max(0.05);
            let norm_focus: f32 = (caustic_sum * inv_caustic_weight).clamp(0.0, 1.0);
            let caustic_add: f32 = (norm_focus * norm_focus * caustic_scale).clamp(0.0, 0.36);
            let refracted: Vec3 = Vec3::new(
                base_refracted.get_x() + sss_color.get_x() * sss_fac + caustic_add,
                base_refracted.get_y() + sss_color.get_y() * sss_fac + caustic_add,
                base_refracted.get_z() + sss_color.get_z() * sss_fac + caustic_add,
            );
            let base_water: Vec3 = (refracted.scale(1.0 - fresnel) + sky_col.scale(fresnel))
                .lerp(foam_color_opt, sample_foam);
            let spec_ndh: f32 = (norm_east * half_vec.get_x()
                + norm_elev * half_vec.get_y()
                + norm_north * half_vec.get_z())
            .clamp(0.0, 1.0);
            let spec_pow_two: f32 = spec_ndh * spec_ndh;
            let spec_pow_four: f32 = spec_pow_two * spec_pow_two;
            let spec_pow_eight: f32 = spec_pow_four * spec_pow_four;
            let spec_pow_sixteen: f32 = spec_pow_eight * spec_pow_eight;
            let spec_pow_thirty_two: f32 = spec_pow_sixteen * spec_pow_sixteen;
            let spec_pow_ninety_six: f32 =
                spec_pow_thirty_two * spec_pow_thirty_two * spec_pow_thirty_two;
            let sun_sparkle: f32 =
                spec_pow_ninety_six * 1.45 + (spec_pow_sixteen * spec_pow_two) * 0.16;
            let mut water_rgb: Vec3 = base_water + Vec3::new(1.0, 0.96, 0.86).scale(sun_sparkle);
            let rel_east: f32 = world_east - hull_pos.get_x();
            let local_east: f32 = rel_east * cos_yaw + rel_north * sin_yaw;
            let local_north: f32 = -rel_east * sin_yaw + rel_north * cos_yaw;
            let (hull_cov, water_shadow, hull_rgb, yacht_wake_foam): (f32, f32, Vec3, f32) =
                if local_east > 3.6 || local_north.abs() > 7.2 {
                    (0.0, 0.0, Vec3::zero(), 0.0)
                } else {
                    evaluate_yacht_and_wake(
                        local_east,
                        local_north,
                        pixel_world_meters,
                        roll_tilt,
                        wake_time,
                    )
                };
            let total_foam: f32 = (sample_foam * 0.55
                + wake_foam_field * 0.82
                + wake_disp.abs() * 0.65
                + yacht_wake_foam)
                .clamp(0.0, 0.92);
            water_rgb = water_rgb.scale(1.0 - water_shadow);
            let foam_rgb: Vec3 = Vec3::new(0.92, 0.96, 0.99);
            water_rgb = water_rgb.lerp(foam_rgb, total_foam);
            let final_lin: Vec3 = water_rgb.lerp(hull_rgb, hull_cov);
            let red_mapped: f32 =
                (final_lin.get_x() / (1.0 + final_lin.get_x() * 0.35)).clamp(0.0, 1.0);
            let green_mapped: f32 =
                (final_lin.get_y() / (1.0 + final_lin.get_y() * 0.35)).clamp(0.0, 1.0);
            let blue_mapped: f32 =
                (final_lin.get_z() / (1.0 + final_lin.get_z() * 0.35)).clamp(0.0, 1.0);
            let rgba: [u8; 4] = [
                lut[((red_mapped * 4095.0 + 0.5) as usize).min(4095)],
                lut[((green_mapped * 4095.0 + 0.5) as usize).min(4095)],
                lut[((blue_mapped * 4095.0 + 0.5) as usize).min(4095)],
                255,
            ];
            write_pixel(row_idx * width_px + col_idx, rgba);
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
    let width_px: usize = width as usize;
    let height_px: usize = height as usize;
    if width_px == 0 || height_px == 0 || out_rgba.len() < width_px * height_px * 4 {
        return;
    }
    let span_north: f32 = 16.0;
    let span_east: f32 = span_north * ((width_px as f32) / (height_px.max(1) as f32));
    let step_east: f32 = span_east / (width_px.max(1) as f32);
    let (prepared_buf, wave_count, inv_caustic_weight): ([PreparedOceanWave; 32], usize, f32) =
        prepare_ocean_waves(ocean, step_east);
    let prepared_slice: &[PreparedOceanWave] = &prepared_buf[..wave_count];
    #[cfg(not(target_arch = "wasm32"))]
    if height_px >= 32 && width_px * height_px >= 4096 {
        let view: FluidRgbaMutView = FluidRgbaMutView {
            ptr: out_rgba.as_mut_ptr(),
        };
        EngineWorkerPool::global().parallel_for_chunks(
            height_px,
            8,
            |band_start: usize, band_end: usize, _: usize| {
                shade_ocean_row_band(
                    ocean,
                    (prepared_slice, inv_caustic_weight),
                    hull,
                    wake,
                    (width_px, height_px),
                    (band_start, band_end),
                    |pixel_idx: usize, rgba: [u8; 4]| {
                        // SAFETY: Each worker exclusively owns rows `[band_start..band_end)` within `width_px * height_px`.
                        unsafe { view.write_rgba(pixel_idx, rgba) };
                    },
                );
            },
        );
        return;
    }
    let out_cell: RefCell<&mut [u8]> = RefCell::new(out_rgba);
    shade_ocean_row_band(
        ocean,
        (prepared_slice, inv_caustic_weight),
        hull,
        wake,
        (width_px, height_px),
        (0, height_px),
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

/// Evaluates the dark slate studio basin background with crisp world-meter grid lines.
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
pub(crate) fn sample_sph_basin_backdrop(
    world_east: f32,
    world_elev: f32,
    vert_norm: f32,
    pixel_world_meters: f32,
) -> Vec3 {
    let base_top: Vec3 = Vec3::new(0.032, 0.052, 0.095);
    let base_bot: Vec3 = Vec3::new(0.058, 0.092, 0.158);
    let mut backdrop_col: Vec3 = base_top.lerp(base_bot, vert_norm);
    let grid_spacing: f32 = 0.40;
    let frac_east: f32 = ((world_east / grid_spacing).fract() + 1.0).fract();
    let frac_elev: f32 = ((world_elev / grid_spacing).fract() + 1.0).fract();
    let dist_east: f32 = frac_east.min(1.0 - frac_east) * grid_spacing;
    let dist_elev: f32 = frac_elev.min(1.0 - frac_elev) * grid_spacing;
    let line_width: f32 = (pixel_world_meters * 1.15).max(0.004);
    let gx_line: f32 = fluid_smoothstep(line_width, 0.0, dist_east);
    let gy_line: f32 = fluid_smoothstep(line_width, 0.0, dist_elev);
    let line_cov: f32 = gx_line.max(gy_line);
    backdrop_col = backdrop_col.lerp(Vec3::new(0.14, 0.22, 0.34), line_cov * 0.42);
    let floor_glow: f32 = fluid_smoothstep(0.10, 0.0, world_elev.abs());
    backdrop_col = backdrop_col + Vec3::new(0.04, 0.14, 0.22).scale(floor_glow);
    backdrop_col
}

/// Splats overlapping SPH particles into a local row-band scalar density slice and shades `[rows.0..rows.1)` into RGBA8 pixels in one cache-hot pass.
///
/// # Arguments
///
/// - `&[SphScreenParticle]` - Precomputed screen-space bounded SPH particle slice.
/// - `(usize, usize)` - Output dimensions `(width, height)`.
/// - `(Vec2, Vec2)` - World domain `(world_min, world_max)`.
/// - `(f32, f32)` - Metaball `(iso_level, influence_radius)`.
/// - `(usize, usize)` - Contiguous `(row_start, row_end)` row band.
/// - `WritePixelFn` - Callback writing encoded `[r, g, b, 255]` at global pixel index.
pub(crate) fn splat_and_shade_sph_row_band<WritePixelFn>(
    particles: &[SphScreenParticle],
    dims: (usize, usize),
    world_bounds: (Vec2, Vec2),
    metaball_params: (f32, f32),
    rows: (usize, usize),
    write_pixel: WritePixelFn,
) where
    WritePixelFn: Fn(usize, [u8; 4]),
{
    let (width_px, height_px): (usize, usize) = dims;
    let (wmin, wmax): (Vec2, Vec2) = world_bounds;
    let (iso, radius): (f32, f32) = metaball_params;
    let (row_start, row_end): (usize, usize) = rows;
    let span_east: f32 = (wmax.get_x() - wmin.get_x()).abs().max(1e-4);
    let span_elev: f32 = (wmax.get_y() - wmin.get_y()).abs().max(1e-4);
    let px_per_meter_east: f32 = (width_px as f32) / span_east;
    let px_per_meter_elev: f32 = (height_px as f32) / span_elev;
    let inv_px_east: f32 = 1.0 / px_per_meter_east;
    let inv_px_elev: f32 = 1.0 / px_per_meter_elev;
    let inv_radius: f32 = 1.0 / radius;
    let pixel_world_meters: f32 = span_elev / (height_px.max(1) as f32);
    let halo_start: usize = row_start.saturating_sub(1);
    let halo_end: usize = row_end.min(height_px).saturating_add(1).min(height_px);
    let halo_height: usize = halo_end.saturating_sub(halo_start);
    let mut band_field: Vec<f32> = vec![0.0; halo_height.saturating_mul(width_px)];
    let halo_last: usize = halo_end.saturating_sub(1);
    for particle in particles.iter() {
        if particle.get_row_max() < halo_start || particle.get_row_min() > halo_last {
            continue;
        }
        let row_lo: usize = particle.get_row_min().max(halo_start);
        let row_hi: usize = particle.get_row_max().min(halo_last);
        let col_lo: usize = particle.get_col_min();
        let col_hi: usize = particle.get_col_max();
        let part_east: f32 = particle.get_world_east();
        let part_elev: f32 = particle.get_world_elev();
        for row_idx in row_lo..=row_hi {
            let world_elev: f32 = wmax.get_y() - ((row_idx as f32) + 0.5) * inv_px_elev;
            let rel_elev: f32 = (world_elev - part_elev) * inv_radius;
            let rel_elev_sq: f32 = rel_elev * rel_elev;
            if rel_elev_sq >= 1.0 {
                continue;
            }
            let local_row: usize = (row_idx - halo_start) * width_px;
            for col_idx in col_lo..=col_hi {
                let world_east: f32 = wmin.get_x() + ((col_idx as f32) + 0.5) * inv_px_east;
                let rel_east: f32 = (world_east - part_east) * inv_radius;
                let dist_sq: f32 = rel_east * rel_east + rel_elev_sq;
                if dist_sq < 1.0 {
                    let kernel_falloff: f32 = 1.0 - dist_sq;
                    band_field[local_row + col_idx] +=
                        kernel_falloff * kernel_falloff * kernel_falloff;
                }
            }
        }
    }
    let grad_scale_east: f32 = (px_per_meter_east * radius * 0.18).max(1.8);
    let grad_scale_elev: f32 = (px_per_meter_elev * radius * 0.18).max(1.8);
    let light_dir: Vec3 = Vec3::new(-0.44, 0.72, 0.54).normalize();
    let half_vec: Vec3 = (light_dir + Vec3::new(0.0, 0.0, 1.0)).normalize();
    let fill_dir: Vec3 = Vec3::new(0.62, 0.36, 0.69).normalize();
    let deep_col: Vec3 = Vec3::new(0.028, 0.24, 0.58);
    let shallow_col: Vec3 = Vec3::new(0.14, 0.76, 0.94);
    let spec_col: Vec3 = Vec3::new(0.92, 0.98, 1.0);
    let base_aa: f32 = (iso * 0.15).max(0.025);
    let lut: &'static [u8; 4096] = fluid_sph_gamma_lut();
    for row_idx in row_start..row_end {
        let vert_norm: f32 = ((row_idx as f32) + 0.5) / (height_px as f32);
        let world_elev: f32 = wmax.get_y() - ((row_idx as f32) + 0.5) * inv_px_elev;
        let local_row_idx: usize = row_idx - halo_start;
        let row: usize = local_row_idx * width_px;
        let row_up: usize = local_row_idx.saturating_sub(1) * width_px;
        let row_dn: usize = (local_row_idx + 1).min(halo_height.saturating_sub(1)) * width_px;
        let global_row: usize = row_idx * width_px;
        for col_idx in 0..width_px {
            let world_east: f32 = wmin.get_x() + ((col_idx as f32) + 0.5) * inv_px_east;
            let local_idx: usize = row + col_idx;
            let val: f32 = band_field[local_idx];
            let backdrop_col: Vec3 =
                sample_sph_basin_backdrop(world_east, world_elev, vert_norm, pixel_world_meters);
            let final_col: Vec3 = if val <= 1e-4 {
                backdrop_col
            } else {
                let col_left: usize = col_idx.saturating_sub(1);
                let col_right: usize = (col_idx + 1).min(width_px - 1);
                let grad_east: f32 = band_field[row + col_left] - band_field[row + col_right];
                let grad_elev: f32 = band_field[row_dn + col_idx] - band_field[row_up + col_idx];
                let grad_mag: f32 = (grad_east * grad_east + grad_elev * grad_elev).sqrt();
                let aa_band: f32 = (grad_mag * 0.85).max(base_aa);
                let cov: f32 = fluid_smoothstep(iso - aa_band, iso + aa_band, val);
                if cov <= 1e-4 {
                    backdrop_col
                } else {
                    let normal: Vec3 = Vec3::new(
                        grad_east * grad_scale_east,
                        grad_elev * grad_scale_elev,
                        0.48,
                    )
                    .normalize();
                    let depth_ratio: f32 = ((val - iso) / (iso * 2.4)).clamp(0.0, 1.0);
                    let refracted_bg: Vec3 = sample_sph_basin_backdrop(
                        world_east - normal.get_x() * 0.10,
                        world_elev - normal.get_y() * 0.10,
                        vert_norm,
                        pixel_world_meters,
                    );
                    let transmittance: f32 = (-depth_ratio * 2.2).exp().clamp(0.10, 0.85);
                    let water_body: Vec3 = shallow_col.lerp(deep_col, depth_ratio);
                    let om_nz: f32 = 1.0 - normal.get_z().clamp(0.0, 1.0);
                    let om_nz_sq: f32 = om_nz * om_nz;
                    let fresnel: f32 = (0.04 + 0.96 * om_nz_sq * om_nz_sq).clamp(0.0, 1.0);
                    let diff: f32 = (0.48 + 0.52 * normal.dot(light_dir).max(0.0)).clamp(0.0, 1.0);
                    let fill: f32 = normal.dot(fill_dir).max(0.0) * 0.20;
                    let norm_half: f32 = normal.dot(half_vec).max(0.0);
                    let norm_half_two: f32 = norm_half * norm_half;
                    let norm_half_four: f32 = norm_half_two * norm_half_two;
                    let norm_half_eight: f32 = norm_half_four * norm_half_four;
                    let norm_half_sixteen: f32 = norm_half_eight * norm_half_eight;
                    let spec_sharp: f32 = norm_half_sixteen * norm_half_sixteen * norm_half_sixteen;
                    let spec_soft: f32 = (norm_half_eight * norm_half_two) * 0.16;
                    let meniscus: f32 = (1.0 - (val - iso).abs() / (iso * 0.55)).clamp(0.0, 1.0);
                    let shaded_water: Vec3 = refracted_bg.scale(transmittance * 0.65)
                        + water_body.scale(diff * (1.0 - transmittance * 0.35) + fill)
                        + spec_col.scale(
                            0.38 * fresnel + 0.86 * spec_sharp + spec_soft + 0.18 * meniscus,
                        );
                    backdrop_col.lerp(shaded_water, cov)
                }
            };
            let rgba: [u8; 4] = [
                lut[((final_col.get_x().clamp(0.0, 1.0) * 4095.0 + 0.5) as usize).min(4095)],
                lut[((final_col.get_y().clamp(0.0, 1.0) * 4095.0 + 0.5) as usize).min(4095)],
                lut[((final_col.get_z().clamp(0.0, 1.0) * 4095.0 + 0.5) as usize).min(4095)],
                255,
            ];
            write_pixel(global_row + col_idx, rgba);
        }
    }
}

/// Rasterizes 2D SPH liquid particles at crisp HiDPI resolution into a dark slate basin using parallel per-band splatting and LUT gamma encoding.
///
/// # Arguments
///
/// - `&SphLiquidSolver3D` - Active 2D PBF/SPH liquid solver.
/// - `u32` - Output framebuffer width in pixels.
/// - `u32` - Output framebuffer height in pixels.
/// - `&mut Vec<f32>` - Reusable scalar density scratch buffer (retained for compatibility).
/// - `&mut [u8]` - Destination RGBA8 buffer (`>= width * height * 4` bytes).
pub(crate) fn rasterize_sph_basin_hd(
    sph: &SphLiquidSolver3D,
    width: u32,
    height: u32,
    _scalar_scratch: &mut Vec<f32>,
    out_rgba: &mut [u8],
) {
    let width_px: usize = width as usize;
    let height_px: usize = height as usize;
    let total: usize = width_px.saturating_mul(height_px);
    if total == 0 || out_rgba.len() < total * 4 {
        return;
    }
    let wmin: Vec2 = Vec2::new(-1.6, 0.0);
    let wmax: Vec2 = Vec2::new(1.6, 2.0);
    let span_east: f32 = (wmax.get_x() - wmin.get_x()).abs().max(1e-4);
    let span_elev: f32 = (wmax.get_y() - wmin.get_y()).abs().max(1e-4);
    let radius: f32 = 0.145;
    let iso: f32 = 0.34;
    let px_per_meter_east: f32 = (width_px as f32) / span_east;
    let px_per_meter_elev: f32 = (height_px as f32) / span_elev;
    let rad_px_east: f32 = radius * px_per_meter_east;
    let rad_px_elev: f32 = radius * px_per_meter_elev;
    let raw_particles: &[SphParticle] = sph.get_particles();
    let mut screen_particles: Vec<SphScreenParticle> = Vec::with_capacity(raw_particles.len());
    for particle in raw_particles.iter() {
        let pos: Vec3 = particle.get_position();
        let part_east: f32 = pos.get_x();
        let part_elev: f32 = pos.get_y();
        if !part_east.is_finite() || !part_elev.is_finite() {
            continue;
        }
        let center_col: f32 = (part_east - wmin.get_x()) * px_per_meter_east;
        let center_row: f32 = (wmax.get_y() - part_elev) * px_per_meter_elev;
        let col_min: usize = (center_col - rad_px_east).floor().max(0.0) as usize;
        let col_max: usize = (center_col + rad_px_east).ceil().min((width_px - 1) as f32) as usize;
        let row_min: usize = (center_row - rad_px_elev).floor().max(0.0) as usize;
        let row_max: usize = (center_row + rad_px_elev)
            .ceil()
            .min((height_px - 1) as f32) as usize;
        screen_particles.push(SphScreenParticle {
            world_east: part_east,
            world_elev: part_elev,
            col_min,
            col_max,
            row_min,
            row_max,
        });
    }
    let part_slice: &[SphScreenParticle] = screen_particles.as_slice();
    #[cfg(not(target_arch = "wasm32"))]
    if height_px >= 32 && total >= 4096 {
        let view: FluidRgbaMutView = FluidRgbaMutView {
            ptr: out_rgba.as_mut_ptr(),
        };
        EngineWorkerPool::global().parallel_for_chunks(
            height_px,
            16,
            |band_start: usize, band_end: usize, _: usize| {
                splat_and_shade_sph_row_band(
                    part_slice,
                    (width_px, height_px),
                    (wmin, wmax),
                    (iso, radius),
                    (band_start, band_end),
                    |pixel_idx: usize, rgba: [u8; 4]| {
                        // SAFETY: Each worker exclusively owns rows `[band_start..band_end)` within `total`.
                        unsafe { view.write_rgba(pixel_idx, rgba) };
                    },
                );
            },
        );
        return;
    }
    let out_cell: RefCell<&mut [u8]> = RefCell::new(out_rgba);
    splat_and_shade_sph_row_band(
        part_slice,
        (width_px, height_px),
        (wmin, wmax),
        (iso, radius),
        (0, height_px),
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
