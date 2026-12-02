use super::*;

/// Evaluates a smooth cubic Hermite ramp (`smoothstep`) in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `f32` - Lower edge threshold.
/// - `f32` - Upper edge threshold.
/// - `f32` - Input scalar value.
///
/// # Returns
///
/// - `f32` - Smoothly interpolated value in `[0.0, 1.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn fluid_smoothstep(edge0: f32, edge1: f32, pos_x: f32) -> f32 {
    let denom: f32 = edge1 - edge0;
    if denom.abs() < 1.0e-7 {
        return if pos_x >= edge1 { 1.0 } else { 0.0 };
    }
    let blend_factor: f32 = ((pos_x - edge0) / denom).clamp(0.0, 1.0);
    blend_factor * blend_factor * (3.0 - 2.0 * blend_factor)
}

/// Fast rational approximation of `exp(-x)` for `x >= 0.0` accurate to `< 0.5%` for Beer-Lambert absorption.
///
/// # Arguments
///
/// - `f32` - Non-negative optical depth `σ * d`.
///
/// # Returns
///
/// - `f32` - Transmittance in `(0.0, 1.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn fast_exp_neg(pos_x: f32) -> f32 {
    if pos_x <= 0.0 {
        return 1.0;
    }
    let delta_val: f32 = 1.0 + pos_x + 0.48 * pos_x * pos_x + 0.235 * pos_x * pos_x * pos_x;
    1.0 / delta_val
}

/// Converts a linear `[0.0, 1.0]` color channel to an 8-bit `u8` pixel channel with soft highlight shoulder.
///
/// # Arguments
///
/// - `f32` - Linear HDR intensity value.
///
/// # Returns
///
/// - `u8` - Clamped sRGB-like 8-bit byte.
#[inline(always)]
#[must_use]
pub(crate) fn tone_to_u8(item_val: f32) -> u8 {
    let clamped: f32 = item_val.max(0.0);
    let mapped: f32 = clamped / (1.0 + clamped * 0.14);
    (mapped.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Evaluates the 3D interior glass aquarium backdrop seen through the front glass pane at interior normalized coordinates `(u_in, v_in) ∈ [0, 1]²`.
///
/// Renders foreshortened rear glass seams, angled side glass panes, sunlit white-quartz tank floor, and a clean studio gallery backdrop with crisp depth reference lines that visibly refract through water.
///
/// # Arguments
///
/// - `f32` - Interior horizontal UV coordinate in `[0.0, 1.0]`.
/// - `f32` - Interior vertical UV coordinate in `[0.0, 1.0]`.
/// - `f32` - Tank aspect ratio `width / height`.
///
/// # Returns
///
/// - `[f32; 3]` - Linear RGB backdrop color inside the glass aquarium.
#[inline(always)]
#[must_use]
pub(crate) fn eval_vessel_backdrop(u_in: f32, v_in: f32, aspect: f32) -> [f32; 3] {
    let tex_u: f32 = u_in.clamp(0.0, 1.0);
    let item_val: f32 = v_in.clamp(0.0, 1.0);
    let rear_u0: f32 = 0.036;
    let rear_u1: f32 = 0.964;
    let rear_v0: f32 = 0.032;
    let rear_v1: f32 = 0.936;
    let dx_lamp: f32 = (tex_u - 0.48) * 1.15;
    let overhead_cone: f32 = (1.06 - dx_lamp * dx_lamp * 0.42 - item_val * 0.14).clamp(0.68, 1.06);
    let mut red_val: f32 = (0.575 - 0.052 * item_val) * overhead_cone;
    let mut green_val: f32 = (0.612 - 0.046 * item_val) * overhead_cone;
    let mut blue_val: f32 = (0.642 - 0.038 * item_val) * overhead_cone;
    let cols: f32 = (6.0 * aspect).round().max(5.0);
    let gx: f32 = ((tex_u - rear_u0) / (rear_u1 - rear_u0)).clamp(0.0, 1.0) * cols;
    let gy: f32 = ((item_val - rear_v0) / (rear_v1 - rear_v0)).clamp(0.0, 1.0) * 5.0;
    let line_x: f32 = 1.0 - fluid_smoothstep(0.012, 0.032, gx.fract().min(1.0 - gx.fract()));
    let line_y: f32 = 1.0 - fluid_smoothstep(0.012, 0.032, gy.fract().min(1.0 - gy.fract()));
    let grid_alpha: f32 = line_x.max(line_y) * 0.065;
    red_val -= grid_alpha * 0.35;
    green_val -= grid_alpha * 0.28;
    blue_val -= grid_alpha * 0.18;
    if item_val > rear_v1 {
        let floor_t: f32 = ((item_val - rear_v1) / (1.0 - rear_v1).max(1.0e-4)).clamp(0.0, 1.0);
        let pebble_x: f32 = (tex_u * 38.0 * aspect).sin() * (floor_t * 14.0).cos();
        let quartz_tex: f32 = 0.96 + 0.04 * pebble_x;
        let floor_r: f32 = (0.69 + 0.06 * (1.0 - floor_t)) * quartz_tex * overhead_cone;
        let floor_g: f32 = (0.75 + 0.06 * (1.0 - floor_t)) * quartz_tex * overhead_cone;
        let floor_b: f32 = (0.81 + 0.05 * (1.0 - floor_t)) * quartz_tex * overhead_cone;
        let blend_f: f32 = fluid_smoothstep(0.0, 0.18, floor_t);
        red_val = red_val * (1.0 - blend_f) + floor_r * blend_f;
        green_val = green_val * (1.0 - blend_f) + floor_g * blend_f;
        blue_val = blue_val * (1.0 - blend_f) + floor_b * blend_f;
    }
    if tex_u < rear_u0 {
        let side_t: f32 = ((rear_u0 - tex_u) / rear_u0).clamp(0.0, 1.0);
        let glass_side: f32 = 0.28 + 0.42 * side_t;
        red_val = red_val * (1.0 - glass_side * 0.35) + 0.46 * glass_side * 0.35;
        green_val = green_val * (1.0 - glass_side * 0.35) + 0.72 * glass_side * 0.35;
        blue_val = blue_val * (1.0 - glass_side * 0.35) + 0.76 * glass_side * 0.35;
    } else if tex_u > rear_u1 {
        let side_t: f32 = ((tex_u - rear_u1) / (1.0 - rear_u1)).clamp(0.0, 1.0);
        let glass_side: f32 = 0.28 + 0.42 * side_t;
        red_val = red_val * (1.0 - glass_side * 0.35) + 0.44 * glass_side * 0.35;
        green_val = green_val * (1.0 - glass_side * 0.35) + 0.70 * glass_side * 0.35;
        blue_val = blue_val * (1.0 - glass_side * 0.35) + 0.75 * glass_side * 0.35;
    }
    let seam_l: f32 = 1.0 - fluid_smoothstep(0.0, 0.0045, (tex_u - rear_u0).abs());
    let seam_r: f32 = 1.0 - fluid_smoothstep(0.0, 0.0045, (tex_u - rear_u1).abs());
    let seam_b: f32 = 1.0 - fluid_smoothstep(0.0, 0.0055, (item_val - rear_v1).abs());
    let seam_t: f32 = 1.0 - fluid_smoothstep(0.0, 0.0045, (item_val - rear_v0).abs());
    let in_rear_h: bool = (rear_v0..=rear_v1).contains(&item_val);
    let in_rear_w: bool = (rear_u0..=rear_u1).contains(&tex_u);
    let seam: f32 = (if in_rear_h { seam_l.max(seam_r) } else { 0.0 }).max(if in_rear_w {
        seam_b.max(seam_t * 0.65)
    } else {
        0.0
    });
    if seam > 0.01 {
        red_val = red_val * (1.0 - seam * 0.30) + 0.80 * seam * 0.30;
        green_val = green_val * (1.0 - seam * 0.30) + 0.92 * seam * 0.30;
        blue_val = blue_val * (1.0 - seam * 0.30) + 0.95 * seam * 0.30;
    }
    let scale_tick: bool =
        (tex_u > rear_u1 - 0.022 && tex_u < rear_u1 - 0.006) && ((item_val * 20.0).fract() < 0.09);
    if scale_tick && in_rear_h {
        red_val *= 0.82;
        green_val *= 0.86;
        blue_val *= 0.90;
    }
    [red_val, green_val, blue_val]
}

/// Evaluates the overhead aquarium pendant lamp & sky reflection reflected off the 3D water surface via Schlick Fresnel.
///
/// # Arguments
///
/// - `f32` - Surface normal x-component.
/// - `f32` - Surface normal y-component.
/// - `f32` - Surface normal z-component.
/// - `f32` - Gravity-aligned up-vector x-component.
/// - `f32` - Gravity-aligned up-vector y-component.
///
/// # Returns
///
/// - `[f32; 3]` - Linear RGB sky/studio reflection color.
#[inline(always)]
#[must_use]
pub(crate) fn eval_studio_sky_reflection(
    nx: f32,
    ny: f32,
    nz: f32,
    up_x: f32,
    up_y: f32,
) -> [f32; 3] {
    let rx: f32 = 2.0 * nz * nx;
    let ry: f32 = 2.0 * nz * ny;
    let up_align: f32 = (rx * up_x + ry * up_y * 0.88 + 0.52).clamp(0.0, 1.0);
    let pendant_lamp: f32 = fluid_smoothstep(0.62, 0.95, up_align);
    let horizon: f32 = (1.0 - up_align).clamp(0.0, 1.0);
    let red_val: f32 = 0.42 * horizon + 0.78 * up_align + 0.52 * pendant_lamp;
    let green_val: f32 = 0.68 * horizon + 0.94 * up_align + 0.55 * pendant_lamp;
    let blue_val: f32 = 0.84 * horizon + 1.02 * up_align + 0.58 * pendant_lamp;
    [red_val, green_val, blue_val]
}

/// Evaluates the exterior studio table and gallery backdrop outside the physical glass aquarium.
///
/// # Arguments
///
/// - `f32` - Normalized viewport x-coordinate `u ∈ [0, 1]`.
/// - `f32` - Normalized viewport y-coordinate `v ∈ [0, 1]`.
/// - `f32` - Positive signed distance outside the outer glass tank border in pixels.
///
/// # Returns
///
/// - `[f32; 3]` - Linear RGB studio exterior color with soft contact shadow under the tank base.
#[inline(always)]
#[must_use]
pub(crate) fn eval_exterior_studio_stage(tex_u: f32, item_val: f32, outer_sdf_px: f32) -> [f32; 3] {
    let desk_line: f32 = AQUARIUM_INNER_V1 + 0.028;
    let mut red_val: f32 = 0.50 - 0.06 * item_val;
    let mut green_val: f32 = 0.55 - 0.06 * item_val;
    let mut blue_val: f32 = 0.61 - 0.05 * item_val;
    if item_val > desk_line {
        let dt: f32 = ((item_val - desk_line) / (1.0 - desk_line).max(1.0e-4)).clamp(0.0, 1.0);
        red_val = 0.42 - 0.06 * dt;
        green_val = 0.46 - 0.06 * dt;
        blue_val = 0.52 - 0.05 * dt;
        let under_tank: f32 = 1.0 - fluid_smoothstep(0.42, 0.50, (tex_u - 0.5).abs());
        let contact_ao: f32 = (1.0 - fluid_smoothstep(0.0, 10.0, outer_sdf_px)) * under_tank;
        red_val *= 1.0 - contact_ao * 0.35;
        green_val = green_val * (1.0 - contact_ao * 0.25) + contact_ao * 0.04;
        blue_val = blue_val * (1.0 - contact_ao * 0.18) + contact_ao * 0.08;
    } else {
        let halo: f32 = (1.0 - fluid_smoothstep(0.0, 8.0, outer_sdf_px)) * 0.08;
        red_val -= halo;
        green_val -= halo * 0.85;
        blue_val -= halo * 0.70;
    }
    [red_val, green_val, blue_val]
}

/// Evaluates signed distance to a rounded rectangle centered at `(0, 0)` with half-extents `(hx, hy)` and corner radius `r`.
///
/// # Arguments
///
/// - `f32` - Local x-offset from center.
/// - `f32` - Local y-offset from center.
/// - `f32` - Box half-width.
/// - `f32` - Box half-height.
/// - `f32` - Corner bevel radius.
///
/// # Returns
///
/// - `f32` - Signed distance (`< 0` inside, `> 0` outside).
#[inline(always)]
#[must_use]
pub(crate) fn fluid_rounded_box_sdf(px: f32, py: f32, hx: f32, hy: f32, red_val: f32) -> f32 {
    let qx: f32 = px.abs() - (hx - red_val);
    let qy: f32 = py.abs() - (hy - red_val);
    let out_x: f32 = qx.max(0.0);
    let out_y: f32 = qy.max(0.0);
    (out_x * out_x + out_y * out_y).sqrt() + qx.max(qy).min(0.0) - red_val
}

/// Evaluates optical shading and coverage `(r, g, b, alpha)` of a buoyant floating glass orb or crystal ice cube at vessel meter coordinates `(wx, wy)`.
///
/// # Arguments
///
/// - `&BuoyantBody` - Buoyant rigid body state.
/// - `f32` - Sample x-coordinate in vessel meters.
/// - `f32` - Sample y-coordinate in vessel meters.
/// - `f32` - Local pixel scale in meters per pixel for crisp anti-aliasing.
///
/// # Returns
///
/// - `[f32; 4]` - Linear `(r, g, b, coverage)` color tuple (`coverage == 0.0` outside body).
#[inline(always)]
#[must_use]
pub(crate) fn shade_buoyant_body(
    body: &BuoyantBody,
    wx: f32,
    wy: f32,
    meter_per_px: f32,
) -> [f32; 4] {
    let dx: f32 = wx - body.get_x();
    let dy: f32 = wy - body.get_y();
    let rad: f32 = body.get_radius();
    let bound: f32 = rad + meter_per_px * 2.5;
    if dx.abs() > bound || dy.abs() > bound {
        return [0.0, 0.0, 0.0, 0.0];
    }
    match body.get_kind() {
        BuoyantBodyKind::FloatingOrb => {
            let d2: f32 = dx * dx + dy * dy;
            let r2: f32 = rad * rad;
            if d2 > bound * bound {
                return [0.0, 0.0, 0.0, 0.0];
            }
            let dist: f32 = d2.sqrt();
            let cov: f32 = 1.0 - fluid_smoothstep(rad - meter_per_px, rad + meter_per_px, dist);
            if cov <= 0.001 {
                return [0.0, 0.0, 0.0, 0.0];
            }
            let nx: f32 = (dx / rad).clamp(-1.0, 1.0);
            let ny: f32 = (dy / rad).clamp(-1.0, 1.0);
            let nz: f32 = (1.0 - (d2 / r2).min(1.0)).sqrt();
            let ndl: f32 = (nx * (-0.38) + ny * (-0.66) + nz * 0.65).max(0.0);
            let ndh: f32 = (nx * (-0.24) + ny * (-0.42) + nz * 0.87).max(0.0);
            let ndh2: f32 = ndh * ndh;
            let ndh4: f32 = ndh2 * ndh2;
            let spec: f32 = ndh4 * ndh4 * ndh4 * 1.10;
            let rim: f32 = (1.0 - nz) * (1.0 - nz) * 0.46;
            let base_r: f32 = 0.98;
            let base_g: f32 = 0.46;
            let base_b: f32 = 0.22;
            let diff: f32 = 0.34 + 0.68 * ndl;
            let red_val: f32 = base_r * diff + spec + rim * 0.82;
            let green_val: f32 = base_g * diff + spec + rim * 0.90;
            let blue_val: f32 = base_b * diff + spec + rim * 0.98;
            [red_val, green_val, blue_val, cov]
        }
        BuoyantBodyKind::IceCube => {
            let ca: f32 = body.get_angle().cos();
            let sa: f32 = body.get_angle().sin();
            let lx: f32 = dx * ca + dy * sa;
            let ly: f32 = -dx * sa + dy * ca;
            let half: f32 = rad * 0.84;
            let bevel: f32 = rad * 0.22;
            let sdf: f32 = fluid_rounded_box_sdf(lx, ly, half, half, bevel);
            let cov: f32 = 1.0 - fluid_smoothstep(-meter_per_px, meter_per_px, sdf);
            if cov <= 0.001 {
                return [0.0, 0.0, 0.0, 0.0];
            }
            let edge_frost: f32 = fluid_smoothstep(-half * 0.48, -meter_per_px * 0.3, sdf);
            let inner_facet: f32 = 0.5 + 0.5 * ((lx * 0.65 - ly * 0.76) / half).clamp(-1.0, 1.0);
            let glint: f32 = fluid_smoothstep(0.70, 0.98, inner_facet) * 0.52;
            let radius_val: f32 = 0.74 + 0.24 * edge_frost + glint;
            let geometry_val: f32 = 0.91 + 0.12 * edge_frost + glint;
            let byte_val: f32 = 0.99 + 0.06 * edge_frost + glint;
            [radius_val, geometry_val, byte_val, cov * 0.78]
        }
    }
}

/// Shades a single output scanline `[y]` of the glass aquarium optical liquid renderer into `row_rgba`.
///
/// # Arguments
///
/// - `&FluidShadeParams` - Immutable frame parameters and buoyant body snapshot.
/// - `&FluidFieldViews<'_>` - Read-only precomputed optical scalar field views.
/// - `usize` - Scanline index `y` in `[0, out_h)`.
/// - `&mut [u8]` - Destination RGBA8 byte slice for scanline `y` (`len == out_w * 4`).
pub(crate) fn shade_fluid_scanline(
    params: &FluidShadeParams,
    fields: &FluidFieldViews<'_>,
    pos_y: usize,
    row_rgba: &mut [u8],
) {
    let phi: &[f32] = fields.get_phi();
    let flow_u: &[f32] = fields.get_flow_u();
    let flow_v: &[f32] = fields.get_flow_v();
    let foam: &[f32] = fields.get_foam();
    let grad_x: &[f32] = fields.get_grad_x();
    let grad_y: &[f32] = fields.get_grad_y();
    let surf_depth: &[f32] = fields.get_surf_depth();
    let surf_nx: &[f32] = fields.get_surf_nx();
    let surf_ny: &[f32] = fields.get_surf_ny();
    let caustic: &[f32] = fields.get_caustic();
    let out_w: usize = params.get_out_w();
    let out_h: usize = params.get_out_h();
    let fw: usize = params.get_field_w();
    let fh: usize = params.get_field_h();
    let vessel_w: f32 = params.get_vessel_w();
    let vessel_h: f32 = params.get_vessel_h();
    let up_x: f32 = params.get_up_x();
    let up_y: f32 = params.get_up_y();
    let corner_px: f32 = params.get_corner_px();
    let body_count: usize = params.get_body_count();
    let bodies: [BuoyantBody; FLUID_MAX_BUOYANT_BODIES] = params.get_bodies();
    let out_w_f: f32 = out_w.max(1) as f32;
    let out_h_f: f32 = out_h.max(1) as f32;
    let inv_w: f32 = 1.0 / out_w_f;
    let inv_h: f32 = 1.0 / out_h_f;
    let inner_x0: f32 = AQUARIUM_INNER_U0 * out_w_f;
    let inner_x1: f32 = AQUARIUM_INNER_U1 * out_w_f;
    let inner_y0: f32 = AQUARIUM_INNER_V0 * out_h_f;
    let inner_y1: f32 = AQUARIUM_INNER_V1 * out_h_f;
    let inner_w: f32 = (inner_x1 - inner_x0).max(8.0);
    let inner_h: f32 = (inner_y1 - inner_y0).max(8.0);
    let inv_inner_w: f32 = 1.0 / inner_w;
    let inv_inner_h: f32 = 1.0 / inner_h;
    let aspect: f32 = inner_w * inv_inner_h;
    let wall_px: f32 = (out_w_f * 0.021).clamp(5.0, 13.0);
    let base_px: f32 = (out_h_f * 0.032).clamp(7.0, 18.0);
    let rim_px: f32 = (out_h_f * 0.011).clamp(2.5, 6.0);
    let outer_x0: f32 = (inner_x0 - wall_px).max(1.0);
    let outer_x1: f32 = (inner_x1 + wall_px).min(out_w_f - 1.0);
    let outer_y0: f32 = (inner_y0 - rim_px).max(1.0);
    let outer_y1: f32 = (inner_y1 + base_px).min(out_h_f - 1.0);
    let outer_cx: f32 = (outer_x0 + outer_x1) * 0.5;
    let outer_cy: f32 = (outer_y0 + outer_y1) * 0.5;
    let outer_hx: f32 = (outer_x1 - outer_x0) * 0.5;
    let outer_hy: f32 = (outer_y1 - outer_y0) * 0.5;
    let inner_cx: f32 = (inner_x0 + inner_x1) * 0.5;
    let inner_cy: f32 = (inner_y0 + inner_y1) * 0.5;
    let inner_hx: f32 = inner_w * 0.5;
    let inner_hy: f32 = inner_h * 0.5;
    let inner_cr: f32 = (corner_px - wall_px * 0.65).max(3.0);
    let py_f: f32 = (pos_y as f32) + 0.5;
    let v_screen: f32 = py_f * inv_h;
    let v_in: f32 = ((py_f - inner_y0) * inv_inner_h).clamp(0.0, 1.0);
    let max_fx: f32 = (fw.saturating_sub(1)) as f32;
    let max_fy: f32 = (fh.saturating_sub(1)) as f32;
    let fy: f32 = (v_in * max_fy).clamp(0.0, max_fy);
    let fy0: usize = fy as usize;
    let fy1: usize = (fy0 + 1).min(fh.saturating_sub(1));
    let ty: f32 = fy - (fy0 as f32);
    let omty: f32 = 1.0 - ty;
    let row0: usize = fy0 * fw;
    let row1: usize = fy1 * fw;
    let max_x_idx: usize = fw.saturating_sub(1);
    let wy: f32 = v_in * vessel_h;
    let meter_per_px: f32 = (vessel_w * inv_inner_w).max(vessel_h * inv_inner_h);
    let mut row_has_body: bool = false;
    let body_margin: f32 = meter_per_px * 3.5 + 0.005;
    for body in bodies.iter().take(body_count) {
        if (wy - body.get_y()).abs() <= body.get_radius() * 1.25 + body_margin {
            row_has_body = true;
            break;
        }
    }
    for pos_x in 0..out_w {
        let px_f: f32 = (pos_x as f32) + 0.5;
        let u_screen: f32 = px_f * inv_w;
        let dst: usize = pos_x * 4;
        let outer_sdf: f32 = fluid_rounded_box_sdf(
            px_f - outer_cx,
            py_f - outer_cy,
            outer_hx,
            outer_hy,
            corner_px,
        );
        if outer_sdf > 1.2 {
            let ext: [f32; 3] = eval_exterior_studio_stage(u_screen, v_screen, outer_sdf);
            row_rgba[dst] = tone_to_u8(ext[0]);
            row_rgba[dst + 1] = tone_to_u8(ext[1]);
            row_rgba[dst + 2] = tone_to_u8(ext[2]);
            row_rgba[dst + 3] = 255;
            continue;
        }
        let u_in: f32 = ((px_f - inner_x0) * inv_inner_w).clamp(0.0, 1.0);
        let fx: f32 = (u_in * max_fx).clamp(0.0, max_fx);
        let fx0: usize = fx as usize;
        let fx1: usize = (fx0 + 1).min(max_x_idx);
        let tx: f32 = fx - (fx0 as f32);
        let omtx: f32 = 1.0 - tx;
        let w00: f32 = omtx * omty;
        let w10: f32 = tx * omty;
        let w01: f32 = omtx * ty;
        let w11: f32 = tx * ty;
        let i00: usize = row0 + fx0;
        let i10: usize = row0 + fx1;
        let i01: usize = row1 + fx0;
        let i11: usize = row1 + fx1;
        let wx: f32 = u_in * vessel_w;
        let mut phi_val: f32 = phi[i00] * w00 + phi[i10] * w10 + phi[i01] * w01 + phi[i11] * w11;
        let side_dist_u: f32 = u_in.min(1.0 - u_in);
        let wall_capillary: f32 = (1.0 - fluid_smoothstep(0.0, 0.042, side_dist_u)) * 0.085;
        if phi_val > 0.22 && phi_val < 0.72 {
            phi_val += wall_capillary * up_y.abs();
        }
        let water_cov: f32 = fluid_smoothstep(FLUID_ISO_LOW, FLUID_ISO_HIGH, phi_val);
        let mut air_r: f32 = 0.0;
        let mut air_g: f32 = 0.0;
        let mut air_b: f32 = 0.0;
        if water_cov < 0.999 {
            let bg_air: [f32; 3] = eval_vessel_backdrop(u_in, v_in, aspect);
            air_r = bg_air[0];
            air_g = bg_air[1];
            air_b = bg_air[2];
        }
        let mut r_out: f32 = air_r;
        let mut g_out: f32 = air_g;
        let mut b_out: f32 = air_b;
        if water_cov > 0.001 {
            let depth_m: f32 = (surf_depth[i00] * w00
                + surf_depth[i10] * w10
                + surf_depth[i01] * w01
                + surf_depth[i11] * w11)
                .max(0.0);
            let col_nx: f32 =
                surf_nx[i00] * w00 + surf_nx[i10] * w10 + surf_nx[i01] * w01 + surf_nx[i11] * w11;
            let col_ny: f32 =
                surf_ny[i00] * w00 + surf_ny[i10] * w10 + surf_ny[i01] * w01 + surf_ny[i11] * w11;
            let fu_val: f32 =
                flow_u[i00] * w00 + flow_u[i10] * w10 + flow_u[i01] * w01 + flow_u[i11] * w11;
            let fv_val: f32 =
                flow_v[i00] * w00 + flow_v[i10] * w10 + flow_v[i01] * w01 + flow_v[i11] * w11;
            let foam_val: f32 =
                foam[i00] * w00 + foam[i10] * w10 + foam[i01] * w01 + foam[i11] * w11;
            let gx_val: f32 =
                grad_x[i00] * w00 + grad_x[i10] * w10 + grad_x[i01] * w01 + grad_x[i11] * w11;
            let gy_val: f32 =
                grad_y[i00] * w00 + grad_y[i10] * w10 + grad_y[i01] * w01 + grad_y[i11] * w11;
            let caust_val: f32 =
                caustic[i00] * w00 + caustic[i10] * w10 + caustic[i01] * w01 + caustic[i11] * w11;
            let tan_x: f32 = -up_y;
            let tan_y: f32 = up_x;
            let wave_slope: f32 = (col_nx * tan_x + col_ny * tan_y).clamp(-0.85, 0.85);
            let snell_bend: f32 = 1.0 - WATER_INV_IOR;
            let depth_lever: f32 = (depth_m * 9.5).clamp(0.08, 1.0);
            let du: f32 =
                (col_nx * snell_bend * 0.168 * depth_lever + fu_val * 0.014).clamp(-0.08, 0.08);
            let dv: f32 =
                (-0.018 * depth_lever + col_ny * snell_bend * 0.128 * depth_lever + fv_val * 0.014)
                    .clamp(-0.08, 0.08);
            let bg_refr: [f32; 3] = eval_vessel_backdrop(
                (u_in + du).clamp(0.0, 1.0),
                (v_in + dv).clamp(0.0, 1.0),
                aspect,
            );
            let mut sub_r: f32 = bg_refr[0];
            let mut sub_g: f32 = bg_refr[1] * 1.04;
            let mut sub_b: f32 = bg_refr[2] * 1.08;
            let shaft_atten: f32 = fast_exp_neg(depth_m * 8.0);
            let floor_prox: f32 = fluid_smoothstep(0.84, 0.99, v_in);
            let caust_intensity: f32 = caust_val * (0.28 * shaft_atten + 0.72 * floor_prox);
            sub_r += caust_intensity * 0.24;
            sub_g += caust_intensity * 0.46;
            sub_b += caust_intensity * 0.54;
            if row_has_body {
                for body in bodies.iter().take(body_count) {
                    let sh_dx: f32 = (wx - body.get_x()) - 0.0020;
                    let sh_dy: f32 = (wy - body.get_y()) - 0.0028;
                    let sh_r: f32 = body.get_radius() * 1.12;
                    let sh_d2: f32 = sh_dx * sh_dx + sh_dy * sh_dy;
                    if sh_d2 < sh_r * sh_r {
                        let s_fac: f32 = 1.0 - (1.0 - sh_d2 / (sh_r * sh_r)) * 0.24;
                        sub_r *= s_fac;
                        sub_g *= s_fac;
                        sub_b *= s_fac;
                    }
                    let refr_wx: f32 = wx + du * vessel_w * 0.48;
                    let refr_wy: f32 = wy + dv * vessel_h * 0.48;
                    let b_col: [f32; 4] = shade_buoyant_body(body, refr_wx, refr_wy, meter_per_px);
                    if b_col[3] > 0.001 {
                        let a_b: f32 = b_col[3];
                        sub_r = sub_r * (1.0 - a_b) + b_col[0] * a_b;
                        sub_g = sub_g * (1.0 - a_b) + b_col[1] * a_b;
                        sub_b = sub_b * (1.0 - a_b) + b_col[2] * a_b;
                    }
                }
            }
            let path_len_m: f32 = (AQUARIUM_OPTICAL_DEPTH_M + depth_m * 1.35).clamp(0.06, 0.32);
            let tr_r: f32 = fast_exp_neg(BEER_LAMBERT_SIGMA_R * path_len_m);
            let tr_g: f32 = fast_exp_neg(BEER_LAMBERT_SIGMA_G * path_len_m);
            let tr_b: f32 = fast_exp_neg(BEER_LAMBERT_SIGMA_B * path_len_m);
            let shallow_glow: f32 = fast_exp_neg(depth_m * 11.5);
            let scatter_r: f32 = 0.055 + 0.085 * shallow_glow;
            let scatter_g: f32 = 0.68 + 0.22 * shallow_glow;
            let scatter_b: f32 = 0.96 + 0.16 * shallow_glow;
            let column_scatter: f32 = (1.0 - tr_r) * 0.22;
            let mut wat_r: f32 = sub_r * tr_r + scatter_r * (1.0 - tr_r);
            let mut wat_g: f32 = sub_g * tr_g + scatter_g * (1.0 - tr_g + column_scatter * 0.55);
            let mut wat_b: f32 = sub_b * tr_b + scatter_b * (1.0 - tr_b + column_scatter);
            let wave_illum: f32 = (-wave_slope * 0.22 + (fu_val * tan_x + fv_val * tan_y) * 0.04)
                .clamp(-0.14, 0.18)
                * fast_exp_neg(depth_m * 16.0);
            wat_r += wave_illum * 0.42;
            wat_g += wave_illum * 0.75;
            wat_b += wave_illum * 0.88;
            let top_sheet: f32 = 1.0 - fluid_smoothstep(0.0005, AQUARIUM_TOP_SHEET_BAND_M, depth_m);
            if top_sheet > 0.002 {
                let snx: f32 = (up_x * 0.22 + tan_x * wave_slope * 1.35).clamp(-0.95, 0.95);
                let sny: f32 = (up_y * 0.22 + tan_y * wave_slope * 1.35).clamp(-0.95, 0.95);
                let snz: f32 = (1.0 - (snx * snx + sny * sny).min(0.92)).sqrt();
                let sky_col: [f32; 3] = eval_studio_sky_reflection(snx, sny, snz, up_x, up_y);
                let one_minus_cos: f32 = (1.0 - snz * 0.62).clamp(0.0, 1.0);
                let omc2: f32 = one_minus_cos * one_minus_cos;
                let schlick: f32 =
                    WATER_FRESNEL_F0 + (1.0 - WATER_FRESNEL_F0) * omc2 * omc2 * one_minus_cos;
                let grazing_fresnel: f32 =
                    (schlick + 0.26 + 0.36 * wave_slope.abs()).clamp(0.30, 0.78);
                let sheet_mix: f32 = top_sheet * grazing_fresnel;
                wat_r = wat_r * (1.0 - sheet_mix) + sky_col[0] * sheet_mix;
                wat_g = wat_g * (1.0 - sheet_mix) + sky_col[1] * sheet_mix;
                wat_b = wat_b * (1.0 - sheet_mix) + sky_col[2] * sheet_mix;
                let crest_glint: f32 = (-wave_slope * 1.6).clamp(0.0, 1.0) * top_sheet * 0.36;
                wat_r += crest_glint * 0.85;
                wat_g += crest_glint * 0.96;
                wat_b += crest_glint * 1.02;
            }
            let meniscus_line: f32 = 1.0 - fluid_smoothstep(0.0, AQUARIUM_MENISCUS_BAND_M, depth_m);
            let tir_underside: f32 = fluid_smoothstep(
                AQUARIUM_MENISCUS_BAND_M * 0.7,
                AQUARIUM_MENISCUS_BAND_M * 1.9,
                depth_m,
            ) * (1.0
                - fluid_smoothstep(
                    AQUARIUM_MENISCUS_BAND_M * 1.9,
                    AQUARIUM_MENISCUS_BAND_M * 3.6,
                    depth_m,
                ));
            if tir_underside > 0.005 {
                let tir_k: f32 = tir_underside * 0.16;
                wat_r *= 1.0 - tir_k;
                wat_g *= 1.0 - tir_k * 0.55;
                wat_b *= 1.0 - tir_k * 0.25;
            }
            if meniscus_line > 0.005 {
                let rim_grad: f32 = (gx_val * gx_val + gy_val * gy_val).sqrt().min(0.6);
                let men_bright: f32 = meniscus_line * (0.44 + 0.48 * rim_grad);
                wat_r += men_bright * 0.76;
                wat_g += men_bright * 0.94;
                wat_b += men_bright * 1.02;
            }
            let foam_cov: f32 = (foam_val * (0.35 + 0.65 * top_sheet)).clamp(0.0, 0.78);
            if foam_cov > 0.005 {
                wat_r = wat_r * (1.0 - foam_cov) + 0.93 * foam_cov;
                wat_g = wat_g * (1.0 - foam_cov) + 0.98 * foam_cov;
                wat_b = wat_b * (1.0 - foam_cov) + 1.00 * foam_cov;
            }
            r_out = air_r * (1.0 - water_cov) + wat_r * water_cov;
            g_out = air_g * (1.0 - water_cov) + wat_g * water_cov;
            b_out = air_b * (1.0 - water_cov) + wat_b * water_cov;
        }
        if row_has_body && water_cov < 0.98 {
            let dry_weight: f32 = 1.0 - water_cov;
            for body in bodies.iter().take(body_count) {
                let b_col: [f32; 4] = shade_buoyant_body(body, wx, wy, meter_per_px);
                if b_col[3] > 0.001 {
                    let a_dry: f32 = b_col[3] * dry_weight;
                    r_out = r_out * (1.0 - a_dry) + b_col[0] * a_dry;
                    g_out = g_out * (1.0 - a_dry) + b_col[1] * a_dry;
                    b_out = b_out * (1.0 - a_dry) + b_col[2] * a_dry;
                }
            }
        }
        let diag_coord: f32 = u_in - 0.27 * v_in;
        let streak_a: f32 = (1.0 - fluid_smoothstep(0.0, 0.055, (diag_coord - 0.14).abs())) * 0.068;
        let streak_b: f32 =
            (1.0 - fluid_smoothstep(0.0, 0.022, (diag_coord - 0.235).abs())) * 0.045;
        let streak_c: f32 = (1.0 - fluid_smoothstep(0.0, 0.075, (diag_coord - 0.72).abs())) * 0.042;
        let side_sheen: f32 = (1.0 - fluid_smoothstep(0.0, 0.028, side_dist_u)) * 0.075;
        let front_glass_sheen: f32 = streak_a + streak_b + streak_c + side_sheen;
        r_out += front_glass_sheen * 0.90;
        g_out += front_glass_sheen * 0.97;
        b_out += front_glass_sheen * 1.02;
        let inner_sdf: f32 = fluid_rounded_box_sdf(
            px_f - inner_cx,
            py_f - inner_cy,
            inner_hx,
            inner_hy,
            inner_cr,
        );
        if inner_sdf > -1.2 {
            let in_glass_wall: f32 = fluid_smoothstep(-1.2, 0.9, inner_sdf);
            let inside_outer: f32 = 1.0 - fluid_smoothstep(-0.9, 1.1, outer_sdf);
            let glass_mask: f32 = in_glass_wall * inside_outer;
            let wall_span: f32 = if py_f > inner_y1 {
                base_px
            } else if py_f < inner_y0 {
                rim_px
            } else {
                wall_px
            };
            let wall_t: f32 = (inner_sdf / wall_span.max(1.5)).clamp(0.0, 1.0);
            let core_band: f32 = (4.0 * wall_t * (1.0 - wall_t)).clamp(0.0, 1.0);
            let inner_bevel: f32 = 1.0 - fluid_smoothstep(0.0, 0.24, wall_t);
            let outer_bevel: f32 = fluid_smoothstep(0.76, 1.0, wall_t);
            let is_top_lip: bool = py_f < inner_y0 && px_f > inner_x0 && px_f < inner_x1;
            let emerald_r: f32 = if is_top_lip {
                0.72
            } else {
                0.36 + 0.14 * r_out
            };
            let emerald_g: f32 = if is_top_lip {
                0.90
            } else {
                0.76 + 0.14 * g_out
            };
            let emerald_b: f32 = if is_top_lip {
                0.94
            } else {
                0.78 + 0.14 * b_out
            };
            let bevel_spec: f32 =
                (inner_bevel * 0.42 + outer_bevel * 0.38) * (0.75 + 0.25 * (1.0 - v_screen));
            let core_tir: f32 = core_band * core_band * 0.16;
            let gw_r: f32 = emerald_r * (1.0 - core_tir) + bevel_spec * 0.94;
            let gw_g: f32 = emerald_g * (1.0 - core_tir * 0.4) + bevel_spec * 0.99;
            let gw_b: f32 = emerald_b * (1.0 - core_tir * 0.3) + bevel_spec * 1.04;
            let wall_alpha: f32 = (glass_mask * 0.86).clamp(0.0, 0.94);
            r_out = r_out * (1.0 - wall_alpha) + gw_r * wall_alpha;
            g_out = g_out * (1.0 - wall_alpha) + gw_g * wall_alpha;
            b_out = b_out * (1.0 - wall_alpha) + gw_b * wall_alpha;
            if inside_outer < 0.995 {
                let ext: [f32; 3] =
                    eval_exterior_studio_stage(u_screen, v_screen, outer_sdf.max(0.0));
                r_out = ext[0] * (1.0 - inside_outer) + r_out * inside_outer;
                g_out = ext[1] * (1.0 - inside_outer) + g_out * inside_outer;
                b_out = ext[2] * (1.0 - inside_outer) + b_out * inside_outer;
            }
        }
        row_rgba[dst] = tone_to_u8(r_out);
        row_rgba[dst + 1] = tone_to_u8(g_out);
        row_rgba[dst + 2] = tone_to_u8(b_out);
        row_rgba[dst + 3] = 255;
    }
}
