use super::*;

/// Sanitizes a floating-point scalar by substituting `fallback` when NaN or infinite.
///
/// # Arguments
///
/// - `f32` - Input scalar value.
/// - `f32` - Safe finite fallback.
///
/// # Returns
///
/// - `f32` - Guaranteed finite floating-point value.
pub(crate) fn mac_sanitize_f32(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

/// Bilinearly samples a 2D array of shape `(sx, sy)` at continuous array coordinates `(fx, fy)` and also returns `(min, max)` of its 4 stencil corners.
///
/// # Arguments
///
/// - `&[f32]` - Flat row-major field slice.
/// - `usize` - Array stride along X.
/// - `usize` - Array size along Y.
/// - `f32` - Continuous array X coordinate.
/// - `f32` - Continuous array Y coordinate.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Tuple `(interpolated, stencil_min, stencil_max)`.
pub(crate) fn mac_sample_2d_with_bounds(
    field: &[f32],
    sx: usize,
    sy: usize,
    fx: f32,
    fy: f32,
) -> (f32, f32, f32) {
    if sx == 0 || sy == 0 || field.len() < sx.saturating_mul(sy) {
        return (0.0, 0.0, 0.0);
    }
    let max_x: usize = sx - 1;
    let max_y: usize = sy - 1;
    let cx: f32 = mac_sanitize_f32(fx, 0.0).clamp(0.0, max_x as f32);
    let cy: f32 = mac_sanitize_f32(fy, 0.0).clamp(0.0, max_y as f32);
    let x0: usize = (cx.floor() as usize).min(max_x);
    let y0: usize = (cy.floor() as usize).min(max_y);
    let x1: usize = (x0 + 1).min(max_x);
    let y1: usize = (y0 + 1).min(max_y);
    let tx: f32 = cx - x0 as f32;
    let ty: f32 = cy - y0 as f32;
    let v00: f32 = field[y0 * sx + x0];
    let v10: f32 = field[y0 * sx + x1];
    let v01: f32 = field[y1 * sx + x0];
    let v11: f32 = field[y1 * sx + x1];
    let top: f32 = v00 + (v10 - v00) * tx;
    let bot: f32 = v01 + (v11 - v01) * tx;
    let val: f32 = top + (bot - top) * ty;
    let lo: f32 = v00.min(v10).min(v01).min(v11);
    let hi: f32 = v00.max(v10).max(v01).max(v11);
    (val, lo, hi)
}

/// Samples the staggered 2D MAC velocity `(u, v)` at continuous grid coordinates `(gx, gy)` where cell `(i, j)` spans `[i, i+1] × [j, j+1]`.
///
/// # Arguments
///
/// - `MacDims2D` - Grid dimensions.
/// - `&[f32]` - Staggered `u` face array (`(nx + 1) * ny`).
/// - `&[f32]` - Staggered `v` face array (`nx * (ny + 1)`).
/// - `f32` - Continuous grid X coordinate in `[0, nx]`.
/// - `f32` - Continuous grid Y coordinate in `[0, ny]`.
///
/// # Returns
///
/// - `Vec2` - Bilinearly interpolated `(u, v)` velocity in meters per second.
pub(crate) fn mac_sample_vel_2d(dims: MacDims2D, u: &[f32], v: &[f32], gx: f32, gy: f32) -> Vec2 {
    let (ux, _, _): (f32, f32, f32) =
        mac_sample_2d_with_bounds(u, dims.get_nx() + 1, dims.get_ny(), gx, gy - 0.5);
    let (vy, _, _): (f32, f32, f32) =
        mac_sample_2d_with_bounds(v, dims.get_nx(), dims.get_ny() + 1, gx - 0.5, gy);
    Vec2::new(ux, vy)
}

/// Enforces exact zero-normal-velocity slip/no-penetration boundary conditions on all domain walls and solid obstacles in 2D.
///
/// # Arguments
///
/// - `MacDims2D` - Grid dimensions.
/// - `&[u8]` - Solid cell mask (`nx * ny`).
/// - `&mut [f32]` - Mutable `u` face velocities.
/// - `&mut [f32]` - Mutable `v` face velocities.
pub(crate) fn mac_enforce_solid_2d(dims: MacDims2D, solid: &[u8], u: &mut [f32], v: &mut [f32]) {
    let nx: usize = dims.get_nx();
    let ny: usize = dims.get_ny();
    let u_stride: usize = nx + 1;
    for j in 0..ny {
        let row_u: usize = j * u_stride;
        u[row_u] = 0.0;
        u[row_u + nx] = 0.0;
        let row_c: usize = j * nx;
        for i in 1..nx {
            if solid[row_c + i - 1] != 0 || solid[row_c + i] != 0 {
                u[row_u + i] = 0.0;
            }
        }
    }
    for i in 0..nx {
        v[i] = 0.0;
        v[ny * nx + i] = 0.0;
        for j in 1..ny {
            if solid[(j - 1) * nx + i] != 0 || solid[j * nx + i] != 0 {
                v[j * nx + i] = 0.0;
            }
        }
    }
}

/// Advects a 2D staggered or cell-centered scalar field using RK2 Semi-Lagrangian or clamped MacCormack.
///
/// # Arguments
///
/// - `MacDims2D` - Grid dimensions and cell size.
/// - `AdvectionScheme` - Advection scheme selector.
/// - `f32` - Time step `dt` in seconds.
/// - `(usize, usize, f32, f32)` - Target array `(sx, sy, offset_x, offset_y)` in grid-cell coordinates.
/// - `(&[f32], &[f32])` - Advecting velocity `(u, v)` slices.
/// - `&[f32]` - Source scalar field slice.
/// - `(&mut [f32], &mut [f32])` - Pre-allocated `(dst, aux)` scratch slices.
pub(crate) fn mac_advect_field_2d(
    dims: MacDims2D,
    scheme: AdvectionScheme,
    dt: f32,
    layout: (usize, usize, f32, f32),
    vel: (&[f32], &[f32]),
    src: &[f32],
    scratch_pair: (&mut [f32], &mut [f32]),
) {
    let (sx, sy, off_x, off_y): (usize, usize, f32, f32) = layout;
    let (u, v): (&[f32], &[f32]) = vel;
    let (dst, aux): (&mut [f32], &mut [f32]) = scratch_pair;
    let inv_dx: f32 = 1.0 / dims.get_dx();
    for j in 0..sy {
        let gy: f32 = j as f32 + off_y;
        let row: usize = j * sx;
        for i in 0..sx {
            let gx: f32 = i as f32 + off_x;
            let v0: Vec2 = mac_sample_vel_2d(dims, u, v, gx, gy);
            let mid_x: f32 = gx - 0.5 * dt * v0.get_x() * inv_dx;
            let mid_y: f32 = gy - 0.5 * dt * v0.get_y() * inv_dx;
            let v_mid: Vec2 = mac_sample_vel_2d(dims, u, v, mid_x, mid_y);
            let back_x: f32 = gx - dt * v_mid.get_x() * inv_dx;
            let back_y: f32 = gy - dt * v_mid.get_y() * inv_dx;
            let (val, _, _): (f32, f32, f32) =
                mac_sample_2d_with_bounds(src, sx, sy, back_x - off_x, back_y - off_y);
            dst[row + i] = mac_sanitize_f32(val, 0.0);
        }
    }
    if scheme == AdvectionScheme::MacCormack {
        for j in 0..sy {
            let gy: f32 = j as f32 + off_y;
            let row: usize = j * sx;
            for i in 0..sx {
                let gx: f32 = i as f32 + off_x;
                let v0: Vec2 = mac_sample_vel_2d(dims, u, v, gx, gy);
                let fwd_x: f32 = gx + dt * v0.get_x() * inv_dx;
                let fwd_y: f32 = gy + dt * v0.get_y() * inv_dx;
                let (back_hat, _, _): (f32, f32, f32) =
                    mac_sample_2d_with_bounds(dst, sx, sy, fwd_x - off_x, fwd_y - off_y);
                aux[row + i] = mac_sanitize_f32(back_hat, 0.0);
            }
        }
        for j in 0..sy {
            let gy: f32 = j as f32 + off_y;
            let row: usize = j * sx;
            for i in 0..sx {
                let gx: f32 = i as f32 + off_x;
                let v0: Vec2 = mac_sample_vel_2d(dims, u, v, gx, gy);
                let mid_x: f32 = gx - 0.5 * dt * v0.get_x() * inv_dx;
                let mid_y: f32 = gy - 0.5 * dt * v0.get_y() * inv_dx;
                let v_mid: Vec2 = mac_sample_vel_2d(dims, u, v, mid_x, mid_y);
                let back_x: f32 = gx - dt * v_mid.get_x() * inv_dx;
                let back_y: f32 = gy - dt * v_mid.get_y() * inv_dx;
                let (_, lo, hi): (f32, f32, f32) =
                    mac_sample_2d_with_bounds(src, sx, sy, back_x - off_x, back_y - off_y);
                let idx: usize = row + i;
                let corr: f32 = dst[idx] + 0.5 * (src[idx] - aux[idx]);
                dst[idx] = safe_clamp_f32(mac_sanitize_f32(corr, dst[idx]), lo, hi);
            }
        }
    }
}

/// Applies the 2D negative discrete Neumann Laplacian `out = A * x` over fluid cells.
///
/// # Arguments
///
/// - `usize` - Grid width `nx`.
/// - `usize` - Grid height `ny`.
/// - `&[u8]` - Solid mask (`nx * ny`).
/// - `&[f32]` - Input vector `x`.
/// - `&mut [f32]` - Output product `A * x`.
pub(crate) fn mac_apply_laplacian_2d(
    nx: usize,
    ny: usize,
    solid: &[u8],
    x: &[f32],
    out: &mut [f32],
) {
    for j in 0..ny {
        let row: usize = j * nx;
        for i in 0..nx {
            let idx: usize = row + i;
            if solid[idx] != 0 {
                out[idx] = 0.0;
                continue;
            }
            let xc: f32 = x[idx];
            let mut diag: f32 = 0.0;
            let mut sum_nb: f32 = 0.0;
            if i > 0 && solid[idx - 1] == 0 {
                diag += 1.0;
                sum_nb += x[idx - 1];
            }
            if i + 1 < nx && solid[idx + 1] == 0 {
                diag += 1.0;
                sum_nb += x[idx + 1];
            }
            if j > 0 && solid[idx - nx] == 0 {
                diag += 1.0;
                sum_nb += x[idx - nx];
            }
            if j + 1 < ny && solid[idx + nx] == 0 {
                diag += 1.0;
                sum_nb += x[idx + nx];
            }
            out[idx] = diag * xc - sum_nb;
        }
    }
}

/// Computes raw cell divergences and performs incompressible pressure projection in 2D (`div(u) -> 0`).
///
/// # Arguments
///
/// - `MacDims2D` - Grid dimensions and cell size.
/// - `MacFluidConfig` - Active solver configuration.
/// - `&[u8]` - Solid cell mask.
/// - `(&mut [f32], &mut [f32])` - Mutable staggered velocity `(u, v)` slices.
/// - `(&mut [f32], &mut [f32])` - Mutable `(pressure, divergence)` slices.
/// - `&mut MacScratch2D` - Pre-allocated CG scratch vectors.
pub(crate) fn mac_project_2d(
    dims: MacDims2D,
    config: MacFluidConfig,
    solid: &[u8],
    vel: (&mut [f32], &mut [f32]),
    fields: (&mut [f32], &mut [f32]),
    scratch: &mut MacScratch2D,
) {
    let nx: usize = dims.get_nx();
    let ny: usize = dims.get_ny();
    let inv_dx: f32 = 1.0 / dims.get_dx();
    let (u, v): (&mut [f32], &mut [f32]) = vel;
    let (pressure, divergence): (&mut [f32], &mut [f32]) = fields;
    mac_enforce_solid_2d(dims, solid, u, v);
    let total: usize = nx * ny;
    let u_stride: usize = nx + 1;
    let mut cg_r: Vec<f32> = take(scratch.get_mut_cg_r());
    let mut cg_p: Vec<f32> = take(scratch.get_mut_cg_p());
    let mut cg_ap: Vec<f32> = take(scratch.get_mut_cg_ap());
    for j in 0..ny {
        let row_c: usize = j * nx;
        let row_u: usize = j * u_stride;
        for i in 0..nx {
            let idx: usize = row_c + i;
            if solid[idx] != 0 {
                divergence[idx] = 0.0;
                pressure[idx] = 0.0;
                cg_r[idx] = 0.0;
                continue;
            }
            let raw_div: f32 =
                (u[row_u + i + 1] - u[row_u + i]) + (v[(j + 1) * nx + i] - v[row_c + i]);
            divergence[idx] = raw_div * inv_dx;
            cg_r[idx] = -raw_div;
            pressure[idx] = 0.0;
        }
    }
    let iters: u32 = config.get_pressure_iterations().max(1);
    match config.get_pressure_solver() {
        PressureSolverMode::RedBlackGaussSeidel => {
            for _iter in 0..iters {
                for color in 0..2usize {
                    for j in 0..ny {
                        let row: usize = j * nx;
                        for i in 0..nx {
                            if (i + j) % 2 != color {
                                continue;
                            }
                            let idx: usize = row + i;
                            if solid[idx] != 0 {
                                continue;
                            }
                            let mut diag: f32 = 0.0;
                            let mut sum_nb: f32 = 0.0;
                            if i > 0 && solid[idx - 1] == 0 {
                                diag += 1.0;
                                sum_nb += pressure[idx - 1];
                            }
                            if i + 1 < nx && solid[idx + 1] == 0 {
                                diag += 1.0;
                                sum_nb += pressure[idx + 1];
                            }
                            if j > 0 && solid[idx - nx] == 0 {
                                diag += 1.0;
                                sum_nb += pressure[idx - nx];
                            }
                            if j + 1 < ny && solid[idx + nx] == 0 {
                                diag += 1.0;
                                sum_nb += pressure[idx + nx];
                            }
                            if diag > 0.0 {
                                let gs: f32 = (cg_r[idx] + sum_nb) / diag;
                                pressure[idx] += MAC_SOR_OMEGA * (gs - pressure[idx]);
                            }
                        }
                    }
                }
            }
        }
        PressureSolverMode::ConjugateGradient => {
            cg_p.copy_from_slice(&cg_r);
            let mut r_dot_r: f32 = 0.0;
            for &rv in cg_r.iter().take(total) {
                r_dot_r += rv * rv;
            }
            if r_dot_r > MAC_CG_TOLERANCE_SQ {
                let stop_tol: f32 = (r_dot_r * MAC_CG_TOLERANCE_SQ).max(1e-14);
                for _iter in 0..iters {
                    mac_apply_laplacian_2d(nx, ny, solid, &cg_p, &mut cg_ap);
                    let mut p_ap: f32 = 0.0;
                    for idx in 0..total {
                        p_ap += cg_p[idx] * cg_ap[idx];
                    }
                    if !p_ap.is_finite() || p_ap <= 1e-14 {
                        break;
                    }
                    let alpha: f32 = r_dot_r / p_ap;
                    let mut next_rr: f32 = 0.0;
                    for idx in 0..total {
                        pressure[idx] += alpha * cg_p[idx];
                        cg_r[idx] -= alpha * cg_ap[idx];
                        next_rr += cg_r[idx] * cg_r[idx];
                    }
                    if !next_rr.is_finite() || next_rr <= stop_tol {
                        break;
                    }
                    let beta: f32 = next_rr / r_dot_r;
                    for idx in 0..total {
                        cg_p[idx] = cg_r[idx] + beta * cg_p[idx];
                    }
                    r_dot_r = next_rr;
                }
            }
        }
    }
    for j in 0..ny {
        let row_c: usize = j * nx;
        let row_u: usize = j * u_stride;
        for i in 1..nx {
            if solid[row_c + i - 1] == 0 && solid[row_c + i] == 0 {
                let updated: f32 = u[row_u + i] - (pressure[row_c + i] - pressure[row_c + i - 1]);
                u[row_u + i] = mac_sanitize_f32(updated, 0.0)
                    .clamp(-MAC_MAX_VELOCITY_MPS, MAC_MAX_VELOCITY_MPS);
            }
        }
    }
    for j in 1..ny {
        let row_c: usize = j * nx;
        let row_prev: usize = (j - 1) * nx;
        for i in 0..nx {
            if solid[row_prev + i] == 0 && solid[row_c + i] == 0 {
                let updated: f32 = v[row_c + i] - (pressure[row_c + i] - pressure[row_prev + i]);
                v[row_c + i] = mac_sanitize_f32(updated, 0.0)
                    .clamp(-MAC_MAX_VELOCITY_MPS, MAC_MAX_VELOCITY_MPS);
            }
        }
    }
    mac_enforce_solid_2d(dims, solid, u, v);
    for j in 0..ny {
        let row_c: usize = j * nx;
        let row_u: usize = j * u_stride;
        for i in 0..nx {
            let idx: usize = row_c + i;
            if solid[idx] != 0 {
                divergence[idx] = 0.0;
            } else {
                let raw_div: f32 =
                    (u[row_u + i + 1] - u[row_u + i]) + (v[(j + 1) * nx + i] - v[row_c + i]);
                divergence[idx] = raw_div * inv_dx;
            }
        }
    }
    scratch.set_cg_r(cg_r);
    scratch.set_cg_p(cg_p);
    scratch.set_cg_ap(cg_ap);
}

/// Trilinearly samples a 3D array of shape `(sx, sy, sz)` at continuous coordinates `(fx, fy, fz)` and returns `(val, min, max)`.
///
/// # Arguments
///
/// - `&[f32]` - Flat array slice.
/// - `(usize, usize, usize)` - Array dimensions `(sx, sy, sz)`.
/// - `Vec3` - Continuous array coordinates `(fx, fy, fz)`.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Tuple `(interpolated, stencil_min, stencil_max)`.
pub(crate) fn mac_sample_3d_with_bounds(
    field: &[f32],
    shape: (usize, usize, usize),
    coord: Vec3,
) -> (f32, f32, f32) {
    let (sx, sy, sz): (usize, usize, usize) = shape;
    let cx: f32 = mac_sanitize_f32(coord.get_x(), 0.0).clamp(0.0, (sx - 1) as f32);
    let cy: f32 = mac_sanitize_f32(coord.get_y(), 0.0).clamp(0.0, (sy - 1) as f32);
    let cz: f32 = mac_sanitize_f32(coord.get_z(), 0.0).clamp(0.0, (sz - 1) as f32);
    let x0: usize = (cx.floor() as usize).min(sx - 1);
    let y0: usize = (cy.floor() as usize).min(sy - 1);
    let z0: usize = (cz.floor() as usize).min(sz - 1);
    let x1: usize = (x0 + 1).min(sx - 1);
    let y1: usize = (y0 + 1).min(sy - 1);
    let z1: usize = (z0 + 1).min(sz - 1);
    let tx: f32 = cx - x0 as f32;
    let ty: f32 = cy - y0 as f32;
    let tz: f32 = cz - z0 as f32;
    let stride_z: usize = sx * sy;
    let c000: f32 = field[z0 * stride_z + y0 * sx + x0];
    let c100: f32 = field[z0 * stride_z + y0 * sx + x1];
    let c010: f32 = field[z0 * stride_z + y1 * sx + x0];
    let c110: f32 = field[z0 * stride_z + y1 * sx + x1];
    let c001: f32 = field[z1 * stride_z + y0 * sx + x0];
    let c101: f32 = field[z1 * stride_z + y0 * sx + x1];
    let c011: f32 = field[z1 * stride_z + y1 * sx + x0];
    let c111: f32 = field[z1 * stride_z + y1 * sx + x1];
    let c00: f32 = c000 + (c100 - c000) * tx;
    let c10: f32 = c010 + (c110 - c010) * tx;
    let c01: f32 = c001 + (c101 - c001) * tx;
    let c11: f32 = c011 + (c111 - c011) * tx;
    let c0: f32 = c00 + (c10 - c00) * ty;
    let c1: f32 = c01 + (c11 - c01) * ty;
    let val: f32 = c0 + (c1 - c0) * tz;
    let lo: f32 = c000
        .min(c100)
        .min(c010)
        .min(c110)
        .min(c001)
        .min(c101)
        .min(c011)
        .min(c111);
    let hi: f32 = c000
        .max(c100)
        .max(c010)
        .max(c110)
        .max(c001)
        .max(c101)
        .max(c011)
        .max(c111);
    (val, lo, hi)
}

/// Samples the staggered 3D MAC velocity `(u, v, w)` at continuous grid coordinates `(gx, gy, gz)`.
///
/// # Arguments
///
/// - `MacDims3D` - Grid dimensions.
/// - `(&[f32], &[f32], &[f32])` - Staggered `(u, v, w)` face slices.
/// - `Vec3` - Continuous grid coordinates in `[0, nx] × [0, ny] × [0, nz]`.
///
/// # Returns
///
/// - `Vec3` - Trilinearly interpolated `(u, v, w)` velocity in meters per second.
pub(crate) fn mac_sample_vel_3d(
    dims: MacDims3D,
    vel: (&[f32], &[f32], &[f32]),
    coord: Vec3,
) -> Vec3 {
    let nx: usize = dims.get_nx();
    let ny: usize = dims.get_ny();
    let nz: usize = dims.get_nz();
    let (u, v, w): (&[f32], &[f32], &[f32]) = vel;
    let (ux, _, _): (f32, f32, f32) = mac_sample_3d_with_bounds(
        u,
        (nx + 1, ny, nz),
        Vec3::new(coord.get_x(), coord.get_y() - 0.5, coord.get_z() - 0.5),
    );
    let (vy, _, _): (f32, f32, f32) = mac_sample_3d_with_bounds(
        v,
        (nx, ny + 1, nz),
        Vec3::new(coord.get_x() - 0.5, coord.get_y(), coord.get_z() - 0.5),
    );
    let (wz, _, _): (f32, f32, f32) = mac_sample_3d_with_bounds(
        w,
        (nx, ny, nz + 1),
        Vec3::new(coord.get_x() - 0.5, coord.get_y() - 0.5, coord.get_z()),
    );
    Vec3::new(ux, vy, wz)
}

/// Enforces exact zero-normal-velocity slip/no-penetration boundary conditions on all domain walls and solid obstacles in 3D.
///
/// # Arguments
///
/// - `MacDims3D` - Grid dimensions.
/// - `&[u8]` - Solid cell mask (`nx * ny * nz`).
/// - `(&mut [f32], &mut [f32], &mut [f32])` - Mutable staggered `(u, v, w)` slices.
pub(crate) fn mac_enforce_solid_3d(
    dims: MacDims3D,
    solid: &[u8],
    vel: (&mut [f32], &mut [f32], &mut [f32]),
) {
    let nx: usize = dims.get_nx();
    let ny: usize = dims.get_ny();
    let nz: usize = dims.get_nz();
    let (u, v, w): (&mut [f32], &mut [f32], &mut [f32]) = vel;
    let u_sx: usize = nx + 1;
    let u_plane: usize = u_sx * ny;
    let c_plane: usize = nx * ny;
    for k in 0..nz {
        let u_z: usize = k * u_plane;
        let c_z: usize = k * c_plane;
        for j in 0..ny {
            let u_row: usize = u_z + j * u_sx;
            let c_row: usize = c_z + j * nx;
            u[u_row] = 0.0;
            u[u_row + nx] = 0.0;
            for i in 1..nx {
                if solid[c_row + i - 1] != 0 || solid[c_row + i] != 0 {
                    u[u_row + i] = 0.0;
                }
            }
        }
    }
    let v_plane: usize = nx * (ny + 1);
    for k in 0..nz {
        let v_z: usize = k * v_plane;
        let c_z: usize = k * c_plane;
        for i in 0..nx {
            v[v_z + i] = 0.0;
            v[v_z + ny * nx + i] = 0.0;
            for j in 1..ny {
                if solid[c_z + (j - 1) * nx + i] != 0 || solid[c_z + j * nx + i] != 0 {
                    v[v_z + j * nx + i] = 0.0;
                }
            }
        }
    }
    for j in 0..ny {
        let row: usize = j * nx;
        for i in 0..nx {
            w[row + i] = 0.0;
            w[nz * c_plane + row + i] = 0.0;
            for k in 1..nz {
                if solid[(k - 1) * c_plane + row + i] != 0 || solid[k * c_plane + row + i] != 0 {
                    w[k * c_plane + row + i] = 0.0;
                }
            }
        }
    }
}

/// Advects a 3D staggered or cell-centered scalar field using RK2 Semi-Lagrangian or clamped MacCormack.
///
/// # Arguments
///
/// - `MacDims3D` - Grid dimensions and cell size.
/// - `AdvectionScheme` - Advection scheme selector.
/// - `f32` - Time step `dt` in seconds.
/// - `((usize, usize, usize), Vec3)` - Target array shape `(sx, sy, sz)` and grid-cell origin offset.
/// - `(&[f32], &[f32], &[f32])` - Advecting velocity `(u, v, w)` slices.
/// - `&[f32]` - Source scalar field slice.
/// - `(&mut [f32], &mut [f32])` - Pre-allocated `(dst, aux)` scratch slices.
pub(crate) fn mac_advect_field_3d(
    dims: MacDims3D,
    scheme: AdvectionScheme,
    dt: f32,
    layout: ((usize, usize, usize), Vec3),
    vel: (&[f32], &[f32], &[f32]),
    src: &[f32],
    scratch_pair: (&mut [f32], &mut [f32]),
) {
    let ((sx, sy, sz), off): ((usize, usize, usize), Vec3) = layout;
    let (dst, aux): (&mut [f32], &mut [f32]) = scratch_pair;
    let inv_dx: f32 = 1.0 / dims.get_dx();
    let plane: usize = sx * sy;
    for k in 0..sz {
        let gz: f32 = k as f32 + off.get_z();
        let z_off: usize = k * plane;
        for j in 0..sy {
            let gy: f32 = j as f32 + off.get_y();
            let row_off: usize = z_off + j * sx;
            for i in 0..sx {
                let gx: f32 = i as f32 + off.get_x();
                let pos: Vec3 = Vec3::new(gx, gy, gz);
                let v0: Vec3 = mac_sample_vel_3d(dims, vel, pos);
                let mid: Vec3 = pos.sub(v0.scale(0.5 * dt * inv_dx));
                let v_mid: Vec3 = mac_sample_vel_3d(dims, vel, mid);
                let back: Vec3 = pos.sub(v_mid.scale(dt * inv_dx)).sub(off);
                let (val, _, _): (f32, f32, f32) =
                    mac_sample_3d_with_bounds(src, (sx, sy, sz), back);
                dst[row_off + i] = mac_sanitize_f32(val, 0.0);
            }
        }
    }
    if scheme == AdvectionScheme::MacCormack {
        for k in 0..sz {
            let gz: f32 = k as f32 + off.get_z();
            let z_off: usize = k * plane;
            for j in 0..sy {
                let gy: f32 = j as f32 + off.get_y();
                let row_off: usize = z_off + j * sx;
                for i in 0..sx {
                    let gx: f32 = i as f32 + off.get_x();
                    let pos: Vec3 = Vec3::new(gx, gy, gz);
                    let v0: Vec3 = mac_sample_vel_3d(dims, vel, pos);
                    let fwd: Vec3 = pos.add(v0.scale(dt * inv_dx)).sub(off);
                    let (back_hat, _, _): (f32, f32, f32) =
                        mac_sample_3d_with_bounds(dst, (sx, sy, sz), fwd);
                    aux[row_off + i] = mac_sanitize_f32(back_hat, 0.0);
                }
            }
        }
        for k in 0..sz {
            let gz: f32 = k as f32 + off.get_z();
            let z_off: usize = k * plane;
            for j in 0..sy {
                let gy: f32 = j as f32 + off.get_y();
                let row_off: usize = z_off + j * sx;
                for i in 0..sx {
                    let gx: f32 = i as f32 + off.get_x();
                    let pos: Vec3 = Vec3::new(gx, gy, gz);
                    let v0: Vec3 = mac_sample_vel_3d(dims, vel, pos);
                    let mid: Vec3 = pos.sub(v0.scale(0.5 * dt * inv_dx));
                    let v_mid: Vec3 = mac_sample_vel_3d(dims, vel, mid);
                    let back: Vec3 = pos.sub(v_mid.scale(dt * inv_dx)).sub(off);
                    let (_, lo, hi): (f32, f32, f32) =
                        mac_sample_3d_with_bounds(src, (sx, sy, sz), back);
                    let idx: usize = row_off + i;
                    let corr: f32 = dst[idx] + 0.5 * (src[idx] - aux[idx]);
                    dst[idx] = safe_clamp_f32(mac_sanitize_f32(corr, dst[idx]), lo, hi);
                }
            }
        }
    }
}

/// Applies the 3D negative discrete Neumann Laplacian `out = A * x` over fluid cells.
///
/// # Arguments
///
/// - `(usize, usize, usize)` - Grid dimensions `(nx, ny, nz)`.
/// - `&[u8]` - Solid cell mask.
/// - `&[f32]` - Input vector `x`.
/// - `&mut [f32]` - Output product `A * x`.
pub(crate) fn mac_apply_laplacian_3d(
    shape: (usize, usize, usize),
    solid: &[u8],
    x: &[f32],
    out: &mut [f32],
) {
    let (nx, ny, nz): (usize, usize, usize) = shape;
    let plane: usize = nx * ny;
    for k in 0..nz {
        let z_off: usize = k * plane;
        for j in 0..ny {
            let row: usize = z_off + j * nx;
            for i in 0..nx {
                let idx: usize = row + i;
                if solid[idx] != 0 {
                    out[idx] = 0.0;
                    continue;
                }
                let xc: f32 = x[idx];
                let mut diag: f32 = 0.0;
                let mut sum_nb: f32 = 0.0;
                if i > 0 && solid[idx - 1] == 0 {
                    diag += 1.0;
                    sum_nb += x[idx - 1];
                }
                if i + 1 < nx && solid[idx + 1] == 0 {
                    diag += 1.0;
                    sum_nb += x[idx + 1];
                }
                if j > 0 && solid[idx - nx] == 0 {
                    diag += 1.0;
                    sum_nb += x[idx - nx];
                }
                if j + 1 < ny && solid[idx + nx] == 0 {
                    diag += 1.0;
                    sum_nb += x[idx + nx];
                }
                if k > 0 && solid[idx - plane] == 0 {
                    diag += 1.0;
                    sum_nb += x[idx - plane];
                }
                if k + 1 < nz && solid[idx + plane] == 0 {
                    diag += 1.0;
                    sum_nb += x[idx + plane];
                }
                out[idx] = diag * xc - sum_nb;
            }
        }
    }
}

/// Computes raw cell divergences and performs incompressible 3D pressure projection (`div(u) -> 0`).
///
/// # Arguments
///
/// - `MacDims3D` - Grid dimensions and cell size.
/// - `MacFluidConfig` - Active solver configuration.
/// - `&[u8]` - Solid cell mask.
/// - `(&mut [f32], &mut [f32], &mut [f32])` - Mutable staggered velocity `(u, v, w)` slices.
/// - `(&mut [f32], &mut [f32])` - Mutable `(pressure, divergence)` slices.
/// - `&mut MacScratch3D` - Pre-allocated CG scratch buffers.
pub(crate) fn mac_project_3d(
    dims: MacDims3D,
    config: MacFluidConfig,
    solid: &[u8],
    vel: (&mut [f32], &mut [f32], &mut [f32]),
    fields: (&mut [f32], &mut [f32]),
    scratch: &mut MacScratch3D,
) {
    let nx: usize = dims.get_nx();
    let ny: usize = dims.get_ny();
    let nz: usize = dims.get_nz();
    let inv_dx: f32 = 1.0 / dims.get_dx();
    let (u, v, w): (&mut [f32], &mut [f32], &mut [f32]) = vel;
    let (pressure, divergence): (&mut [f32], &mut [f32]) = fields;
    mac_enforce_solid_3d(dims, solid, (u, v, w));
    let plane: usize = nx * ny;
    let total: usize = plane * nz;
    let u_sx: usize = nx + 1;
    let u_plane: usize = u_sx * ny;
    let v_plane: usize = nx * (ny + 1);
    let mut cg_r: Vec<f32> = take(scratch.get_mut_cg_r());
    let mut cg_p: Vec<f32> = take(scratch.get_mut_cg_p());
    let mut cg_ap: Vec<f32> = take(scratch.get_mut_cg_ap());
    for k in 0..nz {
        let c_z: usize = k * plane;
        let u_z: usize = k * u_plane;
        let v_z: usize = k * v_plane;
        for j in 0..ny {
            let c_row: usize = c_z + j * nx;
            let u_row: usize = u_z + j * u_sx;
            let v_row: usize = v_z + j * nx;
            for i in 0..nx {
                let idx: usize = c_row + i;
                if solid[idx] != 0 {
                    divergence[idx] = 0.0;
                    pressure[idx] = 0.0;
                    cg_r[idx] = 0.0;
                    continue;
                }
                let raw_div: f32 = (u[u_row + i + 1] - u[u_row + i])
                    + (v[v_row + nx + i] - v[v_row + i])
                    + (w[idx + plane] - w[idx]);
                divergence[idx] = raw_div * inv_dx;
                cg_r[idx] = -raw_div;
                pressure[idx] = 0.0;
            }
        }
    }
    let iters: u32 = config.get_pressure_iterations().max(1);
    match config.get_pressure_solver() {
        PressureSolverMode::RedBlackGaussSeidel => {
            for _iter in 0..iters {
                for color in 0..2usize {
                    for k in 0..nz {
                        let c_z: usize = k * plane;
                        for j in 0..ny {
                            let c_row: usize = c_z + j * nx;
                            for i in 0..nx {
                                if (i + j + k) % 2 != color {
                                    continue;
                                }
                                let idx: usize = c_row + i;
                                if solid[idx] != 0 {
                                    continue;
                                }
                                let mut diag: f32 = 0.0;
                                let mut sum_nb: f32 = 0.0;
                                if i > 0 && solid[idx - 1] == 0 {
                                    diag += 1.0;
                                    sum_nb += pressure[idx - 1];
                                }
                                if i + 1 < nx && solid[idx + 1] == 0 {
                                    diag += 1.0;
                                    sum_nb += pressure[idx + 1];
                                }
                                if j > 0 && solid[idx - nx] == 0 {
                                    diag += 1.0;
                                    sum_nb += pressure[idx - nx];
                                }
                                if j + 1 < ny && solid[idx + nx] == 0 {
                                    diag += 1.0;
                                    sum_nb += pressure[idx + nx];
                                }
                                if k > 0 && solid[idx - plane] == 0 {
                                    diag += 1.0;
                                    sum_nb += pressure[idx - plane];
                                }
                                if k + 1 < nz && solid[idx + plane] == 0 {
                                    diag += 1.0;
                                    sum_nb += pressure[idx + plane];
                                }
                                if diag > 0.0 {
                                    let gs: f32 = (cg_r[idx] + sum_nb) / diag;
                                    pressure[idx] += MAC_SOR_OMEGA * (gs - pressure[idx]);
                                }
                            }
                        }
                    }
                }
            }
        }
        PressureSolverMode::ConjugateGradient => {
            cg_p.copy_from_slice(&cg_r);
            let mut r_dot_r: f32 = 0.0;
            for &rv in cg_r.iter().take(total) {
                r_dot_r += rv * rv;
            }
            if r_dot_r > MAC_CG_TOLERANCE_SQ {
                let stop_tol: f32 = (r_dot_r * MAC_CG_TOLERANCE_SQ).max(1e-14);
                for _iter in 0..iters {
                    mac_apply_laplacian_3d((nx, ny, nz), solid, &cg_p, &mut cg_ap);
                    let mut p_ap: f32 = 0.0;
                    for idx in 0..total {
                        p_ap += cg_p[idx] * cg_ap[idx];
                    }
                    if !p_ap.is_finite() || p_ap <= 1e-14 {
                        break;
                    }
                    let alpha: f32 = r_dot_r / p_ap;
                    let mut next_rr: f32 = 0.0;
                    for idx in 0..total {
                        pressure[idx] += alpha * cg_p[idx];
                        cg_r[idx] -= alpha * cg_ap[idx];
                        next_rr += cg_r[idx] * cg_r[idx];
                    }
                    if !next_rr.is_finite() || next_rr <= stop_tol {
                        break;
                    }
                    let beta: f32 = next_rr / r_dot_r;
                    for idx in 0..total {
                        cg_p[idx] = cg_r[idx] + beta * cg_p[idx];
                    }
                    r_dot_r = next_rr;
                }
            }
        }
    }
    for k in 0..nz {
        let c_z: usize = k * plane;
        let u_z: usize = k * u_plane;
        for j in 0..ny {
            let c_row: usize = c_z + j * nx;
            let u_row: usize = u_z + j * u_sx;
            for i in 1..nx {
                if solid[c_row + i - 1] == 0 && solid[c_row + i] == 0 {
                    let updated: f32 =
                        u[u_row + i] - (pressure[c_row + i] - pressure[c_row + i - 1]);
                    u[u_row + i] = mac_sanitize_f32(updated, 0.0)
                        .clamp(-MAC_MAX_VELOCITY_MPS, MAC_MAX_VELOCITY_MPS);
                }
            }
        }
    }
    for k in 0..nz {
        let c_z: usize = k * plane;
        let v_z: usize = k * v_plane;
        for j in 1..ny {
            let c_row: usize = c_z + j * nx;
            let c_prev: usize = c_z + (j - 1) * nx;
            let v_row: usize = v_z + j * nx;
            for i in 0..nx {
                if solid[c_prev + i] == 0 && solid[c_row + i] == 0 {
                    let updated: f32 = v[v_row + i] - (pressure[c_row + i] - pressure[c_prev + i]);
                    v[v_row + i] = mac_sanitize_f32(updated, 0.0)
                        .clamp(-MAC_MAX_VELOCITY_MPS, MAC_MAX_VELOCITY_MPS);
                }
            }
        }
    }
    for k in 1..nz {
        let c_z: usize = k * plane;
        let c_prev: usize = (k - 1) * plane;
        for j in 0..ny {
            let row: usize = j * nx;
            for i in 0..nx {
                if solid[c_prev + row + i] == 0 && solid[c_z + row + i] == 0 {
                    let updated: f32 =
                        w[c_z + row + i] - (pressure[c_z + row + i] - pressure[c_prev + row + i]);
                    w[c_z + row + i] = mac_sanitize_f32(updated, 0.0)
                        .clamp(-MAC_MAX_VELOCITY_MPS, MAC_MAX_VELOCITY_MPS);
                }
            }
        }
    }
    mac_enforce_solid_3d(dims, solid, (u, v, w));
    for k in 0..nz {
        let c_z: usize = k * plane;
        let u_z: usize = k * u_plane;
        let v_z: usize = k * v_plane;
        for j in 0..ny {
            let c_row: usize = c_z + j * nx;
            let u_row: usize = u_z + j * u_sx;
            let v_row: usize = v_z + j * nx;
            for i in 0..nx {
                let idx: usize = c_row + i;
                if solid[idx] != 0 {
                    divergence[idx] = 0.0;
                } else {
                    let raw_div: f32 = (u[u_row + i + 1] - u[u_row + i])
                        + (v[v_row + nx + i] - v[v_row + i])
                        + (w[idx + plane] - w[idx]);
                    divergence[idx] = raw_div * inv_dx;
                }
            }
        }
    }
    scratch.set_cg_r(cg_r);
    scratch.set_cg_p(cg_p);
    scratch.set_cg_ap(cg_ap);
}

/// Evaluates a 1D Catmull-Rom cubic spline through four uniformly spaced samples `(p0, p1, p2, p3)` at `t in [0, 1]`.
///
/// # Arguments
///
/// - `f32` - Sample at index `-1`.
/// - `f32` - Sample at index `0`.
/// - `f32` - Sample at index `+1`.
/// - `f32` - Sample at index `+2`.
/// - `f32` - Fractional interpolation offset in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f32` - Smooth C1 cubic interpolated scalar value.
#[must_use]
pub(crate) fn mac_catmull_rom_1d(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2: f32 = t * t;
    let t3: f32 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// Samples a 2D cell-centered scalar slice using monotone-clamped 4x4 Catmull-Rom bicubic interpolation.
///
/// # Arguments
///
/// - `&[f32]` - Flat row-major field of size `nx * ny`.
/// - `usize` - Grid width `nx`.
/// - `usize` - Grid height `ny`.
/// - `f32` - Continuous sample X coordinate in cell-center space `[0, nx - 1]`.
/// - `f32` - Continuous sample Y coordinate in cell-center space `[0, ny - 1]`.
///
/// # Returns
///
/// - `f32` - Smooth bicubic interpolated value clamped to the central 2x2 neighborhood bounds.
#[must_use]
pub(crate) fn mac_sample_bicubic_2d(field: &[f32], nx: usize, ny: usize, fx: f32, fy: f32) -> f32 {
    let max_x: isize = (nx as isize).saturating_sub(1);
    let max_y: isize = (ny as isize).saturating_sub(1);
    let cx: f32 = mac_sanitize_f32(fx, 0.0).clamp(0.0, max_x as f32);
    let cy: f32 = mac_sanitize_f32(fy, 0.0).clamp(0.0, max_y as f32);
    let ix: isize = cx.floor() as isize;
    let iy: isize = cy.floor() as isize;
    let tx: f32 = cx - (ix as f32);
    let ty: f32 = cy - (iy as f32);
    let x0: usize = (ix - 1).clamp(0, max_x) as usize;
    let x1: usize = ix.clamp(0, max_x) as usize;
    let x2: usize = (ix + 1).clamp(0, max_x) as usize;
    let x3: usize = (ix + 2).clamp(0, max_x) as usize;
    let mut rows: [f32; 4] = [0.0; 4];
    for (k, slot) in rows.iter_mut().enumerate() {
        let ry: usize = (iy + (k as isize) - 1).clamp(0, max_y) as usize;
        let base: usize = ry * nx;
        *slot = mac_catmull_rom_1d(
            field[base + x0],
            field[base + x1],
            field[base + x2],
            field[base + x3],
            tx,
        );
    }
    let cubic: f32 = mac_catmull_rom_1d(rows[0], rows[1], rows[2], rows[3], ty);
    let y1: usize = iy.clamp(0, max_y) as usize;
    let y2: usize = (iy + 1).clamp(0, max_y) as usize;
    let c00: f32 = field[y1 * nx + x1];
    let c10: f32 = field[y1 * nx + x2];
    let c01: f32 = field[y2 * nx + x1];
    let c11: f32 = field[y2 * nx + x2];
    let lo: f32 = c00.min(c10).min(c01).min(c11);
    let hi: f32 = c00.max(c10).max(c01).max(c11);
    safe_clamp_f32(cubic, lo, hi)
}

/// Samples a smooth bilinearly filtered solid-mask coverage and its local gradient `(cov, gx, gy)` for anti-aliased obstacle rims.
///
/// # Arguments
///
/// - `&[u8]` - Solid cell mask (`0` = fluid, `1` = solid).
/// - `usize` - Grid width `nx`.
/// - `usize` - Grid height `ny`.
/// - `f32` - Continuous sample X coordinate in cell-center space.
/// - `f32` - Continuous sample Y coordinate in cell-center space.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Tuple `(smooth_solid, grad_x, grad_y)`.
#[must_use]
pub(crate) fn mac_sample_solid_smooth_2d(
    solid: &[u8],
    nx: usize,
    ny: usize,
    fx: f32,
    fy: f32,
) -> (f32, f32, f32) {
    let max_x: f32 = (nx.saturating_sub(1)) as f32;
    let max_y: f32 = (ny.saturating_sub(1)) as f32;
    let cx: f32 = mac_sanitize_f32(fx, 0.0).clamp(0.0, max_x);
    let cy: f32 = mac_sanitize_f32(fy, 0.0).clamp(0.0, max_y);
    let x0: usize = (cx.floor() as usize).min(nx.saturating_sub(1));
    let y0: usize = (cy.floor() as usize).min(ny.saturating_sub(1));
    let x1: usize = (x0 + 1).min(nx.saturating_sub(1));
    let y1: usize = (y0 + 1).min(ny.saturating_sub(1));
    let tx: f32 = cx - (x0 as f32);
    let ty: f32 = cy - (y0 as f32);
    let s00: f32 = if solid[y0 * nx + x0] != 0 { 1.0 } else { 0.0 };
    let s10: f32 = if solid[y0 * nx + x1] != 0 { 1.0 } else { 0.0 };
    let s01: f32 = if solid[y1 * nx + x0] != 0 { 1.0 } else { 0.0 };
    let s11: f32 = if solid[y1 * nx + x1] != 0 { 1.0 } else { 0.0 };
    let top: f32 = s00 + (s10 - s00) * tx;
    let bot: f32 = s01 + (s11 - s01) * tx;
    let val: f32 = top + (bot - top) * ty;
    let gx: f32 = (s10 - s00) * (1.0 - ty) + (s11 - s01) * ty;
    let gy: f32 = (s01 - s00) * (1.0 - tx) + (s11 - s10) * tx;
    (val, gx, gy)
}

/// Returns the lazily initialized 4096-entry gamma `0.88` lookup table for MAC fluid RGBA8 encoding.
///
/// # Returns
///
/// - `&'static [u8; 4096]` - Gamma lookup table mapping `[0.0, 1.0]` to `0..=255`.
#[must_use]
pub(crate) fn mac_gamma_lut() -> &'static [u8; 4096] {
    MAC_GAMMA_LUT.get_or_init(|| {
        let mut table: [u8; 4096] = [0; 4096];
        for (idx, slot) in table.iter_mut().enumerate() {
            let norm_val: f32 = (idx as f32) / 4095.0;
            *slot = (norm_val.powf(0.88) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        }
        table
    })
}

/// Evaluates a fast monotonic approximation of `exp(-exponent)` for non-negative `exponent >= 0.0`.
///
/// # Arguments
///
/// - `f32` - Non-negative decay exponent.
///
/// # Returns
///
/// - `f32` - Decayed factor in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn mac_fast_exp_neg(exponent: f32) -> f32 {
    if exponent <= 0.0 {
        return 1.0;
    }
    if exponent >= 14.0 {
        return 0.0;
    }
    let step_base: f32 = 1.0 + exponent * 0.0625;
    let pow_two: f32 = step_base * step_base;
    let pow_four: f32 = pow_two * pow_two;
    let pow_eight: f32 = pow_four * pow_four;
    let pow_sixteen: f32 = pow_eight * pow_eight;
    1.0 / pow_sixteen
}

/// Precomputes cell-centered vorticity curl magnitude and flow speed arrays on the coarse `nx x ny` MAC grid.
///
/// # Arguments
///
/// - `&MacFluidGrid2D` - Source incompressible 2D MAC fluid grid.
///
/// # Returns
///
/// - `(Vec<f32>, Vec<f32>)` - Pair `(curl_grid, speed_grid)` each of length `nx * ny`.
#[must_use]
pub(crate) fn mac_precompute_curl_speed_2d(grid: &MacFluidGrid2D) -> (Vec<f32>, Vec<f32>) {
    let grid_cols: usize = grid.get_nx();
    let grid_rows: usize = grid.get_ny();
    let total: usize = grid_cols.saturating_mul(grid_rows);
    let mut curl_grid: Vec<f32> = vec![0.0; total];
    let mut speed_grid: Vec<f32> = vec![0.0; total];
    let vel_horiz: &[f32] = grid.get_u();
    let vel_vert: &[f32] = grid.get_v();
    let horiz_stride: usize = grid_cols + 1;
    for row_idx in 0..grid_rows {
        let row: usize = row_idx * grid_cols;
        let horiz_row: usize = row_idx * horiz_stride;
        let row_next: usize = (row_idx + 1).min(grid_rows.saturating_sub(1));
        let row_prev: usize = row_idx.saturating_sub(1);
        for col_idx in 0..grid_cols {
            let col_next: usize = (col_idx + 1).min(grid_cols.saturating_sub(1));
            let col_prev: usize = col_idx.saturating_sub(1);
            let vel_horiz_mid: f32 =
                0.5 * (vel_horiz[horiz_row + col_idx] + vel_horiz[horiz_row + col_idx + 1]);
            let vel_vert_mid: f32 =
                0.5 * (vel_vert[row + col_idx] + vel_vert[(row_idx + 1) * grid_cols + col_idx]);
            let vel_vert_right: f32 =
                0.5 * (vel_vert[row + col_next] + vel_vert[(row_idx + 1) * grid_cols + col_next]);
            let vel_vert_left: f32 =
                0.5 * (vel_vert[row + col_prev] + vel_vert[(row_idx + 1) * grid_cols + col_prev]);
            let vel_horiz_up: f32 = 0.5
                * (vel_horiz[row_next * horiz_stride + col_idx]
                    + vel_horiz[row_next * horiz_stride + col_idx + 1]);
            let vel_horiz_down: f32 = 0.5
                * (vel_horiz[row_prev * horiz_stride + col_idx]
                    + vel_horiz[row_prev * horiz_stride + col_idx + 1]);
            let idx: usize = row + col_idx;
            curl_grid[idx] =
                ((vel_vert_right - vel_vert_left) - (vel_horiz_up - vel_horiz_down)).abs();
            speed_grid[idx] = (vel_horiz_mid * vel_horiz_mid + vel_vert_mid * vel_vert_mid).sqrt();
        }
    }
    (curl_grid, speed_grid)
}

/// Shades a contiguous high-resolution RGBA8 row band `[rows.0..rows.1)` from `grid` via bicubic Catmull-Rom dye/heat and precomputed vorticity curl highlights.
///
/// # Arguments
///
/// - `&MacFluidGrid2D` - Source incompressible 2D MAC fluid grid.
/// - `(&[f32], &[f32])` - Precomputed `(curl_grid, speed_grid)` cell fields.
/// - `(usize, usize)` - Output framebuffer dimensions `(out_width, out_height)`.
/// - `(usize, usize)` - Contiguous `(row_start, row_end)` row band.
/// - `&mut [u8]` - Disjoint destination RGBA8 slice sized `(row_end - row_start) * out_width * 4`.
pub(crate) fn mac_shade_scaled_row_band(
    grid: &MacFluidGrid2D,
    flow_fields: (&[f32], &[f32]),
    out_dims: (usize, usize),
    rows: (usize, usize),
    out_rgba: &mut [u8],
) {
    let (curl_grid, speed_grid): (&[f32], &[f32]) = flow_fields;
    let (out_width, out_height): (usize, usize) = out_dims;
    let (row_start, row_end): (usize, usize) = rows;
    let grid_cols: usize = grid.get_nx();
    let grid_rows: usize = grid.get_ny();
    let dye: &[f32] = grid.get_dye();
    let temp: &[f32] = grid.get_temperature();
    let solid: &[u8] = grid.get_solid();
    let ambient: f32 = grid.get_config().get_ambient_temperature();
    let lut: &'static [u8; 4096] = mac_gamma_lut();
    let inv_width: f32 = 1.0 / (out_width.max(1) as f32);
    let inv_height: f32 = 1.0 / (out_height.max(1) as f32);
    let cols_flt: f32 = grid_cols as f32;
    let rows_flt: f32 = grid_rows as f32;
    let grid_step_px: f32 = ((out_width as f32) / 10.0).max(32.0);
    for pix_row in row_start..row_end {
        let local_row: usize = (pix_row - row_start) * out_width;
        let vert_norm: f32 = ((pix_row as f32) + 0.5) * inv_height;
        let grid_row_pos: f32 = vert_norm * rows_flt;
        let sample_row: f32 = grid_row_pos - 0.5;
        let gy_grid_dist: f32 =
            ((pix_row as f32) % grid_step_px).min(grid_step_px - ((pix_row as f32) % grid_step_px));
        let horiz_grid_line: f32 = (1.0 - gy_grid_dist).clamp(0.0, 1.0);
        let vert_offset: f32 = vert_norm - 0.5;
        let vert_offset_sq: f32 = vert_offset * vert_offset;
        for pix_col in 0..out_width {
            let horiz_norm: f32 = ((pix_col as f32) + 0.5) * inv_width;
            let grid_col_pos: f32 = horiz_norm * cols_flt;
            let sample_col: f32 = grid_col_pos - 0.5;
            let dye_raw: f32 =
                mac_sample_bicubic_2d(dye, grid_cols, grid_rows, sample_col, sample_row).max(0.0);
            let temp_raw: f32 =
                mac_sample_bicubic_2d(temp, grid_cols, grid_rows, sample_col, sample_row) - ambient;
            let (curl, _, _): (f32, f32, f32) =
                mac_sample_2d_with_bounds(curl_grid, grid_cols, grid_rows, sample_col, sample_row);
            let (speed, _, _): (f32, f32, f32) =
                mac_sample_2d_with_bounds(speed_grid, grid_cols, grid_rows, sample_col, sample_row);
            let dye_curve: f32 = (1.0 - mac_fast_exp_neg(dye_raw * 1.15)).clamp(0.0, 1.0);
            let heat_curve: f32 = (temp_raw * 0.14).clamp(0.0, 1.0);
            let curl_glow: f32 = (curl * 0.045).clamp(0.0, 1.0) * (0.25 + 0.75 * dye_curve);
            let speed_sheen: f32 = (speed * 0.025).clamp(0.0, 0.55) * (0.18 + 0.82 * dye_curve);
            let gx_grid_dist: f32 = ((pix_col as f32) % grid_step_px)
                .min(grid_step_px - ((pix_col as f32) % grid_step_px));
            let grid_line: f32 = horiz_grid_line.max((1.0 - gx_grid_dist).clamp(0.0, 1.0)) * 0.018;
            let rad_sq: f32 = (horiz_norm - 0.5) * (horiz_norm - 0.5) + vert_offset_sq;
            let radial_glow: f32 = mac_fast_exp_neg(rad_sq * 2.2);
            let bg_red: f32 = 0.022 + 0.036 * horiz_norm + 0.028 * radial_glow + grid_line * 0.55;
            let bg_green: f32 =
                0.038 + 0.044 * (1.0 - vert_norm) + 0.048 * radial_glow + grid_line * 0.78;
            let bg_blue: f32 =
                0.082 + 0.078 * (1.0 - horiz_norm * 0.5) + 0.095 * radial_glow + grid_line;
            let cool_red: f32 = 0.05 * dye_curve;
            let cool_green: f32 = 0.68 * dye_curve;
            let cool_blue: f32 = 0.96 * dye_curve;
            let warm_weight: f32 = heat_curve * (0.35 + 0.65 * dye_curve);
            let mut red_val: f32 = bg_red * (1.0 - dye_curve * 0.82)
                + cool_red * (1.0 - warm_weight * 0.65)
                + warm_weight * 0.98
                + curl_glow * 0.52
                + speed_sheen * 0.24;
            let mut green_val: f32 = bg_green * (1.0 - dye_curve * 0.82)
                + cool_green * (1.0 - warm_weight * 0.42)
                + warm_weight * 0.46
                + curl_glow * 0.20
                + speed_sheen * 0.36;
            let mut blue_val: f32 = bg_blue * (1.0 - dye_curve * 0.82)
                + cool_blue * (1.0 - warm_weight * 0.78)
                + warm_weight * 0.14
                + curl_glow * 0.82
                + speed_sheen * 0.48;
            let core_hot: f32 = (dye_curve * heat_curve) * (dye_curve * heat_curve);
            red_val += core_hot * 0.42;
            green_val += core_hot * 0.38;
            blue_val += core_hot * 0.24;
            let (solid_val, solid_gx, solid_gy): (f32, f32, f32) =
                mac_sample_solid_smooth_2d(solid, grid_cols, grid_rows, sample_col, sample_row);
            if solid_val > 0.02 {
                let halo: f32 = ((solid_val - 0.02) / 0.32).clamp(0.0, 1.0);
                let obs_ratio: f32 = ((solid_val - 0.32) / 0.28).clamp(0.0, 1.0);
                let obs_cov: f32 = obs_ratio * obs_ratio * (3.0 - 2.0 * obs_ratio);
                let shadow_mul: f32 = 1.0 - halo * 0.38 * (1.0 - obs_cov);
                red_val *= shadow_mul;
                green_val *= shadow_mul;
                blue_val *= shadow_mul;
                if obs_cov > 1e-4 {
                    let grad_len: f32 = (solid_gx * solid_gx + solid_gy * solid_gy).sqrt();
                    let (norm_horiz, norm_vert): (f32, f32) = if grad_len > 1e-4 {
                        (-solid_gx / grad_len, -solid_gy / grad_len)
                    } else {
                        (0.0, -1.0)
                    };
                    let bevel: f32 = (norm_horiz * -0.58 + norm_vert * -0.76).clamp(-1.0, 1.0);
                    let rim: f32 = (1.0 - (obs_cov - 0.5).abs() * 2.0).clamp(0.0, 1.0);
                    let shade: f32 = (0.24 + 0.14 * bevel + 0.22 * rim).clamp(0.08, 0.75);
                    let obs_red: f32 = shade * 0.88;
                    let obs_green: f32 = shade * 0.96;
                    let obs_blue: f32 = shade * 1.12;
                    red_val = red_val * (1.0 - obs_cov) + obs_red * obs_cov;
                    green_val = green_val * (1.0 - obs_cov) + obs_green * obs_cov;
                    blue_val = blue_val * (1.0 - obs_cov) + obs_blue * obs_cov;
                }
            }
            let red_idx: usize =
                ((red_val / (1.0 + red_val * 0.45)).clamp(0.0, 1.0) * 4095.0 + 0.5) as usize;
            let green_idx: usize =
                ((green_val / (1.0 + green_val * 0.45)).clamp(0.0, 1.0) * 4095.0 + 0.5) as usize;
            let blue_idx: usize =
                ((blue_val / (1.0 + blue_val * 0.45)).clamp(0.0, 1.0) * 4095.0 + 0.5) as usize;
            let base: usize = (local_row + pix_col) * 4;
            out_rgba[base] = lut[red_idx.min(4095)];
            out_rgba[base + 1] = lut[green_idx.min(4095)];
            out_rgba[base + 2] = lut[blue_idx.min(4095)];
            out_rgba[base + 3] = 255;
        }
    }
}
