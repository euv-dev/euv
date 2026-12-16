use super::*;

/// Evaluates a fast, monotonic approximation of `exp(-x)` for non-negative `x >= 0.0`.
///
/// # Arguments
///
/// - `f32` - Non-negative decay exponent `x`.
///
/// # Returns
///
/// - `f32` - Decayed weight in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn svgf_fast_exp_neg(exponent: f32) -> f32 {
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

/// Evaluates `normal_dot^phi` using exact repeated squaring for common power-of-two SVGF exponents.
///
/// # Arguments
///
/// - `f32` - Clamped normal dot product in `[0.0, 1.0]`.
/// - `f32` - Non-negative normal similarity exponent.
///
/// # Returns
///
/// - `f32` - Normal similarity weight in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn svgf_fast_normal_weight(normal_dot: f32, phi: f32) -> f32 {
    if normal_dot <= 0.0 {
        return 0.0;
    }
    if (phi - 64.0).abs() < 1e-3 {
        if normal_dot < 0.80 {
            return 0.0;
        }
        let pow_two: f32 = normal_dot * normal_dot;
        let pow_four: f32 = pow_two * pow_two;
        let pow_eight: f32 = pow_four * pow_four;
        let pow_sixteen: f32 = pow_eight * pow_eight;
        let pow_thirty_two: f32 = pow_sixteen * pow_sixteen;
        return pow_thirty_two * pow_thirty_two;
    }
    if (phi - 128.0).abs() < 1e-3 {
        if normal_dot < 0.89 {
            return 0.0;
        }
        let pow_two: f32 = normal_dot * normal_dot;
        let pow_four: f32 = pow_two * pow_two;
        let pow_eight: f32 = pow_four * pow_four;
        let pow_sixteen: f32 = pow_eight * pow_eight;
        let pow_thirty_two: f32 = pow_sixteen * pow_sixteen;
        let pow_sixty_four: f32 = pow_thirty_two * pow_thirty_two;
        return pow_sixty_four * pow_sixty_four;
    }
    if (phi - 32.0).abs() < 1e-3 {
        if normal_dot < 0.65 {
            return 0.0;
        }
        let pow_two: f32 = normal_dot * normal_dot;
        let pow_four: f32 = pow_two * pow_two;
        let pow_eight: f32 = pow_four * pow_four;
        let pow_sixteen: f32 = pow_eight * pow_eight;
        return pow_sixteen * pow_sixteen;
    }
    normal_dot.powf(phi.max(0.0))
}

/// Computes the combined SVGF edge-stopping weight across normal, linear depth, and luminance variance.
///
/// # Arguments
///
/// - `[Vec3; 2]` - Pair of unit world-space normals `[normal_p, normal_q]`.
/// - `[f32; 2]` - Pair of linear depths `[depth_p, depth_q]`.
/// - `[f32; 2]` - Pair of pixel luminances `[luma_p, luma_q]`.
/// - `f32` - Effective depth tolerance scale for the current à-trous step.
/// - `f32` - Filtered local standard deviation `sqrt(variance)` at pixel `p`.
/// - `SvgfConfig` - Edge-stopping tuning parameters.
///
/// # Returns
///
/// - `f32` - Non-negative edge-stopping weight in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn svgf_edge_stopping_weight(
    normals: [Vec3; 2],
    depths: [f32; 2],
    luminances: [f32; 2],
    depth_scale: f32,
    luma_sigma: f32,
    config: SvgfConfig,
) -> f32 {
    let normal_dot: f32 = normals[0].dot(normals[1]).clamp(0.0, 1.0);
    let weight_normal: f32 = svgf_fast_normal_weight(normal_dot, config.get_phi_normal());
    if weight_normal <= 1e-6 {
        return 0.0;
    }
    let depth_diff: f32 = (depths[0] - depths[1]).abs();
    let depth_den: f32 = config.get_phi_depth().max(1e-4) * depth_scale.max(0.01) + SVGF_EPSILON;
    let luma_diff: f32 = (luminances[0] - luminances[1]).abs();
    let luma_den: f32 = config.get_phi_luma().max(1e-4) * luma_sigma.max(1e-3) + SVGF_EPSILON;
    let combined_exp: f32 = (depth_diff / depth_den) + (luma_diff / luma_den);
    (weight_normal * svgf_fast_exp_neg(combined_exp)).clamp(0.0, 1.0)
}

/// Computes the scalar population luminance variance across an HDR RGB image buffer.
///
/// # Arguments
///
/// - `&[Vec3]` - Linear HDR RGB pixel slice.
///
/// # Returns
///
/// - `f32` - Non-negative luminance variance across all pixels.
#[must_use]
pub(crate) fn compute_image_luminance_variance(pixels: &[Vec3]) -> f32 {
    if pixels.is_empty() {
        return 0.0;
    }
    let inv_n: f32 = 1.0 / (pixels.len() as f32);
    let mut sum_l: f32 = 0.0;
    let mut sum_l2: f32 = 0.0;
    for &px in pixels {
        let l: f32 = rgb_luminance(px);
        sum_l += l;
        sum_l2 += l * l;
    }
    let mean: f32 = sum_l * inv_n;
    (sum_l2 * inv_n - mean * mean).max(0.0)
}

/// Evaluates the 3x3 Gaussian-smoothed luminance variance around `(px, py)` respecting geometry hit masks.
///
/// # Arguments
///
/// - `&[f32]` - Current variance buffer.
/// - `&[u8]` - Geometry hit mask (`1` = hit, `0` = sky).
/// - `[usize; 2]` - Image dimensions `[width, height]`.
/// - `[usize; 2]` - Center pixel coordinates `[px, py]`.
///
/// # Returns
///
/// - `f32` - Smoothed non-negative luminance variance.
#[must_use]
pub(crate) fn filter_variance_3x3(
    variance: &[f32],
    hit_mask: &[u8],
    dims: [usize; 2],
    coord: [usize; 2],
) -> f32 {
    let w: isize = dims[0] as isize;
    let h: isize = dims[1] as isize;
    let cx: isize = coord[0] as isize;
    let cy: isize = coord[1] as isize;
    let center_idx: usize = coord[1] * dims[0] + coord[0];
    let center_hit: u8 = hit_mask[center_idx];
    let mut sum: f32 = 0.0;
    let mut w_sum: f32 = 0.0;
    for dy in -1_isize..=1_isize {
        let ny: isize = cy + dy;
        if ny < 0 || ny >= h {
            continue;
        }
        for dx in -1_isize..=1_isize {
            let nx: isize = cx + dx;
            if nx < 0 || nx >= w {
                continue;
            }
            let n_idx: usize = (ny as usize) * dims[0] + (nx as usize);
            if hit_mask[n_idx] != center_hit {
                continue;
            }
            let k_idx: usize = (dx.unsigned_abs() + dy.unsigned_abs()).min(2);
            let k_w: f32 = SVGF_VARIANCE_KERNEL_3X3[k_idx];
            sum += variance[n_idx].max(0.0) * k_w;
            w_sum += k_w;
        }
    }
    if w_sum > SVGF_EPSILON {
        (sum / w_sum).max(0.0)
    } else {
        variance[center_idx].max(0.0)
    }
}

/// Estimates the local linear depth gradient magnitude at `(px, py)` for slope-aware depth edge-stopping.
///
/// # Arguments
///
/// - `&[f32]` - Linear depth buffer.
/// - `&[u8]` - Geometry hit mask.
/// - `[usize; 2]` - Image dimensions `[width, height]`.
/// - `[usize; 2]` - Center pixel coordinates `[px, py]`.
///
/// # Returns
///
/// - `f32` - Estimated positive depth gradient per pixel.
#[must_use]
pub(crate) fn estimate_depth_gradient(
    depths: &[f32],
    hit_mask: &[u8],
    dims: [usize; 2],
    coord: [usize; 2],
) -> f32 {
    let w: usize = dims[0];
    let h: usize = dims[1];
    let px: usize = coord[0];
    let py: usize = coord[1];
    let idx: usize = py * w + px;
    let z: f32 = depths[idx];
    let mask: u8 = hit_mask[idx];
    let mut gx: f32 = 0.0;
    let mut has_gx: bool = false;
    if px > 0 && hit_mask[idx - 1] == mask {
        gx = (z - depths[idx - 1]).abs();
        has_gx = true;
    }
    if px + 1 < w && hit_mask[idx + 1] == mask {
        let right_diff: f32 = (depths[idx + 1] - z).abs();
        gx = if has_gx {
            gx.min(right_diff)
        } else {
            right_diff
        };
    }
    let mut gy: f32 = 0.0;
    let mut has_gy: bool = false;
    if py > 0 && hit_mask[idx - w] == mask {
        gy = (z - depths[idx - w]).abs();
        has_gy = true;
    }
    if py + 1 < h && hit_mask[idx + w] == mask {
        let down_diff: f32 = (depths[idx + w] - z).abs();
        gy = if has_gy { gy.min(down_diff) } else { down_diff };
    }
    (gx + gy).max(0.015)
}

/// Computes luminance variance for a contiguous row band `[y_start..y_end)` into `out_slice`.
///
/// # Arguments
///
/// - `&TemporalAccumulator` - Source temporal luminance moments and sample counts.
/// - `&RtGBuffer` - Primary geometry hit mask for 1-spp spatial variance fallback.
/// - `usize` - Inclusive start row index.
/// - `usize` - Exclusive end row index.
/// - `&mut [f32]` - Destination variance slice sized `(y_end - y_start) * width`.
pub(crate) fn eval_variance_row_band(
    accum: &TemporalAccumulator,
    gbuffer: &RtGBuffer,
    y_start: usize,
    y_end: usize,
    out_slice: &mut [f32],
) {
    let w: usize = accum.get_width() as usize;
    let h: usize = accum.get_height() as usize;
    let m1: &[f32] = accum.get_moment_1().as_slice();
    let m2: &[f32] = accum.get_moment_2().as_slice();
    let counts: &[u32] = accum.get_sample_counts().as_slice();
    let rad: &[Vec3] = accum.get_radiance().as_slice();
    let hit_mask: &[u8] = gbuffer.get_hit_mask().as_slice();
    let wi: isize = w as isize;
    let hi: isize = h as isize;
    for py in y_start..y_end {
        let row_local: usize = (py - y_start) * w;
        for px in 0..w {
            let idx: usize = py * w + px;
            if counts[idx] >= 2 {
                out_slice[row_local + px] = (m2[idx] - m1[idx] * m1[idx]).max(0.0);
            } else {
                let center_hit: u8 = hit_mask.get(idx).copied().unwrap_or(0);
                let mut sum_l: f32 = 0.0;
                let mut sum_l2: f32 = 0.0;
                let mut n_valid: f32 = 0.0;
                for dy in -1_isize..=1_isize {
                    let ny: isize = (py as isize) + dy;
                    if ny < 0 || ny >= hi {
                        continue;
                    }
                    for dx in -1_isize..=1_isize {
                        let nx: isize = (px as isize) + dx;
                        if nx < 0 || nx >= wi {
                            continue;
                        }
                        let n_idx: usize = (ny as usize) * w + (nx as usize);
                        if hit_mask.get(n_idx).copied().unwrap_or(0) != center_hit {
                            continue;
                        }
                        let l: f32 = rgb_luminance(rad[n_idx]);
                        sum_l += l;
                        sum_l2 += l * l;
                        n_valid += 1.0;
                    }
                }
                if n_valid > 1.0 {
                    let mean: f32 = sum_l / n_valid;
                    out_slice[row_local + px] = (sum_l2 / n_valid - mean * mean).max(0.0);
                } else {
                    out_slice[row_local + px] = 0.0;
                }
            }
        }
    }
}

/// Evaluates one À-Trous SVGF wavelet pass over a contiguous row band `[rows.0..rows.1)` using precomputed luminance and depth-gradient caches.
///
/// # Arguments
///
/// - `SvgfConfig` - Edge-stopping and variance floor configuration.
/// - `&RtGBuffer` - Primary G-buffer supplying world normals, depths, and hit mask.
/// - `(&[Vec3], &[f32], &[f32], &[f32])` - Source `(ping_color, ping_variance, ping_luma, depth_grad)` full-frame slices.
/// - `isize` - Current À-Trous step stride (`1, 2, 4, 8, 16`).
/// - `(usize, usize)` - Contiguous `(row_start, row_end)` row band.
/// - `(&mut [Vec3], &mut [f32])` - Disjoint destination `(dst_color, dst_variance)` slices for the row band.
pub(crate) fn eval_atrous_row_band(
    cfg: SvgfConfig,
    gbuffer: &RtGBuffer,
    src: (&[Vec3], &[f32], &[f32], &[f32]),
    step: isize,
    rows: (usize, usize),
    dst: (&mut [Vec3], &mut [f32]),
) {
    let width_px: usize = gbuffer.get_width() as usize;
    let height_px: usize = gbuffer.get_height() as usize;
    let width_isize: isize = width_px as isize;
    let height_isize: isize = height_px as isize;
    let step_float: f32 = step as f32;
    let var_floor: f32 = cfg.get_variance_floor().max(1e-6);
    let phi_normal: f32 = cfg.get_phi_normal();
    let phi_depth: f32 = cfg.get_phi_depth().max(1e-4);
    let phi_luma: f32 = cfg.get_phi_luma().max(1e-4);
    let normals: &[Vec3] = gbuffer.get_normal().as_slice();
    let depths: &[f32] = gbuffer.get_depth().as_slice();
    let hit_mask: &[u8] = gbuffer.get_hit_mask().as_slice();
    let (src_color, src_var, src_luma, depth_grad): (&[Vec3], &[f32], &[f32], &[f32]) = src;
    let (row_start, row_end): (usize, usize) = rows;
    let (dst_color, dst_var): (&mut [Vec3], &mut [f32]) = dst;
    let center_kernel: f32 = SVGF_ATROUS_KERNEL_1D[0] * SVGF_ATROUS_KERNEL_1D[0];
    let center_kernel_sq: f32 = center_kernel * center_kernel;
    for row_idx in row_start..row_end {
        let row_local: usize = (row_idx - row_start) * width_px;
        let row_global: usize = row_idx * width_px;
        for col_idx in 0..width_px {
            let center_idx: usize = row_global + col_idx;
            let out_idx: usize = row_local + col_idx;
            let center_color: Vec3 = src_color[center_idx];
            let center_var: f32 = src_var[center_idx];
            let center_hit: u8 = hit_mask[center_idx];
            if center_hit == 0 {
                dst_color[out_idx] = center_color;
                dst_var[out_idx] = center_var;
                continue;
            }
            let center_normal: Vec3 = normals[center_idx];
            let center_depth: f32 = depths[center_idx];
            let center_luma: f32 = src_luma[center_idx];
            let filtered_var: f32 =
                filter_variance_3x3(src_var, hit_mask, [width_px, height_px], [col_idx, row_idx]);
            let luma_sigma: f32 = filtered_var.max(var_floor).sqrt();
            let inv_luma_den: f32 = 1.0 / (phi_luma * luma_sigma.max(1e-3) + SVGF_EPSILON);
            let grad_depth: f32 = depth_grad[center_idx];
            let mut sum_color: Vec3 = center_color.scale(center_kernel);
            let mut sum_var: f32 = center_var * center_kernel_sq;
            let mut sum_weight: f32 = center_kernel;
            for kernel_row in -2_isize..=2_isize {
                let sample_row: isize = (row_idx as isize) + kernel_row * step;
                if sample_row < 0 || sample_row >= height_isize {
                    continue;
                }
                let abs_krow: usize = kernel_row.unsigned_abs();
                let weight_row: f32 = SVGF_ATROUS_KERNEL_1D[abs_krow];
                let sample_row_base: usize = (sample_row as usize) * width_px;
                for kernel_col in -2_isize..=2_isize {
                    if kernel_col == 0 && kernel_row == 0 {
                        continue;
                    }
                    let sample_col: isize = (col_idx as isize) + kernel_col * step;
                    if sample_col < 0 || sample_col >= width_isize {
                        continue;
                    }
                    let sample_idx: usize = sample_row_base + (sample_col as usize);
                    if hit_mask[sample_idx] != center_hit {
                        continue;
                    }
                    let normal_dot: f32 = center_normal.dot(normals[sample_idx]).clamp(0.0, 1.0);
                    let weight_normal: f32 = svgf_fast_normal_weight(normal_dot, phi_normal);
                    if weight_normal <= 1e-6 {
                        continue;
                    }
                    let abs_kcol: usize = kernel_col.unsigned_abs();
                    let kernel_weight: f32 = weight_row * SVGF_ATROUS_KERNEL_1D[abs_kcol];
                    let dist_step: f32 = SVGF_ATROUS_STEP_DIST[abs_krow][abs_kcol] * step_float;
                    let depth_scale: f32 = (grad_depth * dist_step + 0.02).max(0.01);
                    let depth_diff: f32 = (center_depth - depths[sample_idx]).abs();
                    let depth_den: f32 = phi_depth * depth_scale + SVGF_EPSILON;
                    let luma_diff: f32 = (center_luma - src_luma[sample_idx]).abs();
                    let combined_exp: f32 = (depth_diff / depth_den) + luma_diff * inv_luma_den;
                    let edge_weight: f32 =
                        (weight_normal * svgf_fast_exp_neg(combined_exp)).clamp(0.0, 1.0);
                    let total_weight: f32 = kernel_weight * edge_weight;
                    if total_weight > 1e-6 {
                        sum_color = sum_color.add(src_color[sample_idx].scale(total_weight));
                        sum_var += src_var[sample_idx] * total_weight * total_weight;
                        sum_weight += total_weight;
                    }
                }
            }
            let inv_weight: f32 = 1.0 / sum_weight.max(SVGF_EPSILON);
            dst_color[out_idx] = sum_color.scale(inv_weight);
            dst_var[out_idx] = (sum_var * inv_weight * inv_weight).max(0.0);
        }
    }
}
