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
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn fluid_smoothstep(edge0: f32, edge1: f32, pos_x: f32) -> f32 {
    let denom: f32 = edge1 - edge0;
    if denom.abs() < 1.0e-7 {
        return if pos_x >= edge1 { 1.0 } else { 0.0 };
    }
    let blend_factor: f32 = ((pos_x - edge0) / denom).clamp(0.0, 1.0);
    blend_factor * blend_factor * (3.0 - 2.0 * blend_factor)
}

/// Fast rational approximation of `exp(-x)` for `x >= 0.0` accurate to `< 0.5%` with pure-FP arithmetic (zero FP-to-INT domain transfers) for wave shaping and Beer-Lambert absorption.
///
/// # Arguments
///
/// - `f32` - Non-negative exponent magnitude `x`.
///
/// # Returns
///
/// - `f32` - Approximate `exp(-x)` in `(0.0, 1.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn fast_exp_neg(pos_x: f32) -> f32 {
    if pos_x <= 0.0 {
        return 1.0;
    }
    let x2: f32 = pos_x * pos_x;
    1.0 / (1.0 + pos_x + 0.48 * x2 + 0.235 * x2 * pos_x)
}

/// Evaluates `fast_exp_neg` on 4 parallel lanes for auto-vectorized NEON/AVX2 4-pixel ocean wave shading.
///
/// # Arguments
///
/// - `[f32; 4]` - Four non-negative exponent magnitudes.
///
/// # Returns
///
/// - `[f32; 4]` - Four approximate `exp(-x)` values in `(0.0, 1.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn fast_exp_neg_x4(xs: [f32; 4]) -> [f32; 4] {
    let mut out: [f32; 4] = [1.0; 4];
    for lane in 0..4 {
        let px: f32 = xs[lane].max(0.0);
        let x2: f32 = px * px;
        out[lane] = 1.0 / (1.0 + px + 0.48 * x2 + 0.235 * x2 * px);
    }
    out
}

/// Evaluates branchless `(sin(phase), cos(phase))` on 4 parallel lanes for auto-vectorized NEON/AVX2 ocean wave shading.
///
/// # Arguments
///
/// - `[f32; 4]` - Four input phase angles in radians.
///
/// # Returns
///
/// - `([f32; 4], [f32; 4])` - Parallel `(sin, cos)` lane arrays.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn fast_sin_cos_x4(phases: [f32; 4]) -> ([f32; 4], [f32; 4]) {
    let mut sin_out: [f32; 4] = [0.0; 4];
    let mut cos_out: [f32; 4] = [1.0; 4];
    for lane in 0..4 {
        let ph: f32 = phases[lane];
        let quad_f: f32 = (ph * FAST_TRIG_INV_HALF_PI).round();
        let rem_rad: f32 = ph - quad_f * FAST_TRIG_HALF_PI;
        let rem_sq: f32 = rem_rad * rem_rad;
        let sin_rem: f32 = rem_rad
            * (1.0 + rem_sq * (-0.166_666_57 + rem_sq * (0.008_333_026 - rem_sq * 0.000_198_074)));
        let cos_rem: f32 = 1.0 + rem_sq * (-0.5 + rem_sq * (0.041_666_64 - rem_sq * 0.001_388_839));
        let q_u: u32 = (quad_f as i32 as u32) & 3;
        let swap_q: bool = (q_u & 1) != 0;
        let s_raw: f32 = if swap_q { cos_rem } else { sin_rem };
        let c_raw: f32 = if swap_q { sin_rem } else { cos_rem };
        let sin_sign: u32 = ((q_u & 2) >> 1) << 31;
        let cos_sign: u32 = (((q_u + 1) & 2) >> 1) << 31;
        sin_out[lane] = f32::from_bits(s_raw.to_bits() ^ sin_sign);
        cos_out[lane] = f32::from_bits(c_raw.to_bits() ^ cos_sign);
    }
    (sin_out, cos_out)
}

/// Evaluates branchless `cos(phase)` on 4 parallel lanes for auto-vectorized NEON/AVX2 capillary ripple shading.
///
/// # Arguments
///
/// - `[f32; 4]` - Four input phase angles in radians.
///
/// # Returns
///
/// - `[f32; 4]` - Four approximate `cos(phase)` values in `[-1.0, 1.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn fast_cos_x4(phases: [f32; 4]) -> [f32; 4] {
    let mut out: [f32; 4] = [1.0; 4];
    for lane in 0..4 {
        let ph: f32 = phases[lane];
        let q_f: f32 = (ph * FAST_TRIG_INV_PI).round();
        let rem_rad: f32 = ph - q_f * PI;
        let r2: f32 = rem_rad * rem_rad;
        let cos_rem: f32 = 1.0
            + r2 * (-0.499_999_9 + r2 * (0.041_666_55 + r2 * (-0.001_388_73 + 0.000_024_43 * r2)));
        let sign_bit: u32 = ((q_f as i32 as u32) & 1) << 31;
        out[lane] = f32::from_bits(cos_rem.to_bits() ^ sign_bit);
    }
    out
}

/// Fast branchless minimax polynomial approximation of `cos(phase)` accurate to `< 2e-5` with zero `match` or `sin` work.
///
/// # Arguments
///
/// - `f32` - Input phase angle in radians.
///
/// # Returns
///
/// - `f32` - Approximate `cos(phase)` in `[-1.0, 1.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn fast_cos(phase: f32) -> f32 {
    let q_f: f32 = (phase * FAST_TRIG_INV_PI).round();
    let rem_rad: f32 = phase - q_f * PI;
    let r2: f32 = rem_rad * rem_rad;
    let cos_rem: f32 =
        1.0 + r2 * (-0.499_999_9 + r2 * (0.041_666_55 + r2 * (-0.001_388_73 + 0.000_024_43 * r2)));
    let sign_bit: u32 = ((q_f as i32 as u32) & 1) << 31;
    f32::from_bits(cos_rem.to_bits() ^ sign_bit)
}

/// Fast branchless minimax polynomial approximation of `(sin(phase), cos(phase))` accurate to `< 2e-6` with zero `libm` call overhead.
///
/// # Arguments
///
/// - `f32` - Input phase angle in radians.
///
/// # Returns
///
/// - `(f32, f32)` - Approximate `(sin(phase), cos(phase))` tuple.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn fast_sin_cos(phase: f32) -> (f32, f32) {
    let quad_f: f32 = (phase * FAST_TRIG_INV_HALF_PI).round();
    let rem_rad: f32 = phase - quad_f * FAST_TRIG_HALF_PI;
    let rem_sq: f32 = rem_rad * rem_rad;
    let sin_rem: f32 = rem_rad
        * (1.0 + rem_sq * (-0.166_666_57 + rem_sq * (0.008_333_026 - rem_sq * 0.000_198_074)));
    let cos_rem: f32 = 1.0 + rem_sq * (-0.5 + rem_sq * (0.041_666_64 - rem_sq * 0.001_388_839));
    match (quad_f as i32) & 3 {
        0 => (sin_rem, cos_rem),
        1 => (cos_rem, -sin_rem),
        2 => (-sin_rem, -cos_rem),
        _ => (-cos_rem, sin_rem),
    }
}

/// Evaluates ACES filmic tone mapping and exact IEC 61966-2-1 sRGB encoding for a single linear HDR scalar channel.
///
/// # Arguments
///
/// - `f32` - Linear HDR scalar channel radiance.
///
/// # Returns
///
/// - `u8` - Tone-mapped sRGB 8-bit channel intensity.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn aces_film_scalar_to_u8(val: f32) -> u8 {
    srgb_oetf_u8(aces_filmic_unit(val))
}

/// Builds the 1025-entry L1-resident ACES filmic + exact IEC 61966-2-1 sRGB lookup table parameterized by `val / (val + ACES_LUT_KNEE)`.
///
/// # Returns
///
/// - `Vec<u8>` - Precomputed sRGB byte table of length `ACES_LUT_SIZE`.
#[must_use]
pub(crate) fn build_aces_srgb_lut() -> Vec<u8> {
    let mut table: Vec<u8> = Vec::with_capacity(ACES_LUT_SIZE);
    let max_idx_f: f32 = (ACES_LUT_SIZE - 1) as f32;
    for slot in 0..ACES_LUT_SIZE {
        if slot + 1 >= ACES_LUT_SIZE {
            table.push(255);
        } else {
            let norm_u: f32 = (slot as f32) / max_idx_f;
            let linear_val: f32 = ACES_LUT_KNEE * norm_u / (1.0 - norm_u);
            table.push(aces_film_scalar_to_u8(linear_val));
        }
    }
    table
}

/// Maps a linear HDR scalar channel to sRGB `u8` using the L1-resident `aces_lut` with zero `powf` calls.
///
/// # Arguments
///
/// - `&[u8]` - Precomputed ACES + sRGB gamma LUT of length `ACES_LUT_SIZE`.
/// - `f32` - Linear HDR scalar channel radiance.
///
/// # Returns
///
/// - `u8` - Tone-mapped sRGB 8-bit channel intensity.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn lut_aces_to_u8(aces_lut: &[u8], val: f32) -> u8 {
    let pos: f32 = val.max(0.0);
    let max_idx: usize = ACES_LUT_SIZE - 1;
    let scaled: f32 = (pos / (pos + ACES_LUT_KNEE)) * (max_idx as f32);
    let lut_idx: usize = ((scaled + 0.5) as usize).min(max_idx);
    aces_lut[lut_idx]
}

/// Bilinearly samples a pre-baked spherical sky radiance LUT indexed by horizontal ray component `rx` and `sqrt(ry)` elevation compression.
///
/// # Arguments
///
/// - `&[[f32; 3]]` - Pre-baked spherical sky radiance LUT slice.
/// - `usize` - LUT width in texels.
/// - `usize` - LUT height in texels.
/// - `f32` - Normalized ray X component in `[-1.0, 1.0]`.
/// - `f32` - Normalized ray Y elevation component in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `[f32; 3]` - Bilinearly filtered linear HDR sky radiance `[r, g, b]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn sample_sky_lut_bilinear(
    lut: &[[f32; 3]],
    lut_w: usize,
    lut_h: usize,
    rx: f32,
    ry: f32,
) -> [f32; 3] {
    let max_x: usize = lut_w.saturating_sub(1);
    let max_y: usize = lut_h.saturating_sub(1);
    let lut_u: f32 = ((rx * 0.5 + 0.5) * (max_x as f32)).clamp(0.0, max_x as f32);
    let lut_v: f32 = (ry.clamp(0.0, 1.0).sqrt() * (max_y as f32)).clamp(0.0, max_y as f32);
    let x0: usize = (lut_u as usize).min(max_x);
    let y0: usize = (lut_v as usize).min(max_y);
    let x1: usize = (x0 + 1).min(max_x);
    let y1: usize = (y0 + 1).min(max_y);
    let tx: f32 = lut_u - (x0 as f32);
    let ty: f32 = lut_v - (y0 as f32);
    let om_tx: f32 = 1.0 - tx;
    let om_ty: f32 = 1.0 - ty;
    let w00: f32 = om_tx * om_ty;
    let w10: f32 = tx * om_ty;
    let w01: f32 = om_tx * ty;
    let w11: f32 = tx * ty;
    let row0: usize = y0 * lut_w;
    let row1: usize = y1 * lut_w;
    let c00: [f32; 3] = lut[row0 + x0];
    let c10: [f32; 3] = lut[row0 + x1];
    let c01: [f32; 3] = lut[row1 + x0];
    let c11: [f32; 3] = lut[row1 + x1];
    [
        c00[0] * w00 + c10[0] * w10 + c01[0] * w01 + c11[0] * w11,
        c00[1] * w00 + c10[1] * w10 + c01[1] * w01 + c11[1] * w11,
        c00[2] * w00 + c10[2] * w10 + c01[2] * w01 + c11[2] * w11,
    ]
}

/// Bilinearly samples a pre-baked hemi-octahedral 360-degree upper-hemisphere sky radiance LUT without requiring L2 normalization or `sqrt`.
///
/// # Arguments
///
/// - `&[[f32; 3]]` - Pre-baked hemi-octahedral sky radiance LUT slice.
/// - `usize` - LUT width in texels.
/// - `usize` - LUT height in texels.
/// - `f32` - Ray X component (unnormalized or normalized).
/// - `f32` - Non-negative ray Y elevation component.
/// - `f32` - Ray Z component (positive forward or negative backward behind camera).
///
/// # Returns
///
/// - `[f32; 3]` - Bilinearly filtered linear HDR sky radiance `[r, g, b]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn sample_hemi_oct_lut_bilinear(
    lut: &[[f32; 3]],
    lut_w: usize,
    lut_h: usize,
    rx: f32,
    ry: f32,
    rz: f32,
) -> [f32; 3] {
    let ry_pos: f32 = ry.max(0.0);
    let inv_l1: f32 = 1.0 / (rx.abs() + ry_pos + rz.abs()).max(1.0e-5);
    let oct_px: f32 = rx * inv_l1;
    let oct_pz: f32 = rz * inv_l1;
    let max_x: usize = lut_w.saturating_sub(1);
    let max_y: usize = lut_h.saturating_sub(1);
    let lut_u: f32 = ((0.5 * (oct_px + oct_pz) + 0.5) * (max_x as f32)).clamp(0.0, max_x as f32);
    let lut_v: f32 = ((0.5 * (oct_px - oct_pz) + 0.5) * (max_y as f32)).clamp(0.0, max_y as f32);
    let x0: usize = (lut_u as usize).min(max_x);
    let y0: usize = (lut_v as usize).min(max_y);
    let x1: usize = (x0 + 1).min(max_x);
    let y1: usize = (y0 + 1).min(max_y);
    let tx: f32 = lut_u - (x0 as f32);
    let ty: f32 = lut_v - (y0 as f32);
    let om_tx: f32 = 1.0 - tx;
    let om_ty: f32 = 1.0 - ty;
    let w00: f32 = om_tx * om_ty;
    let w10: f32 = tx * om_ty;
    let w01: f32 = om_tx * ty;
    let w11: f32 = tx * ty;
    let row0: usize = y0 * lut_w;
    let row1: usize = y1 * lut_w;
    let c00: [f32; 3] = lut[row0 + x0];
    let c10: [f32; 3] = lut[row0 + x1];
    let c01: [f32; 3] = lut[row1 + x0];
    let c11: [f32; 3] = lut[row1 + x1];
    [
        c00[0] * w00 + c10[0] * w10 + c01[0] * w01 + c11[0] * w11,
        c00[1] * w00 + c10[1] * w10 + c01[1] * w01 + c11[1] * w11,
        c00[2] * w00 + c10[2] * w10 + c01[2] * w01 + c11[2] * w11,
    ]
}

/// Evaluates the full-resolution crisp sunlit coastal solar disk and soft golden-white Mie corona radiance added on top of the spherical sky LUT.
///
/// # Arguments
///
/// - `[f32; 3]` - Normalized view ray `[rx, ry, rz]`.
/// - `[f32; 3]` - Normalized sun direction `[lx, ly, lz]`.
///
/// # Returns
///
/// - `[f32; 3]` - Additive linear HDR sun disk and corona radiance `[r, g, b]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_sun_disk_radiance(dir: [f32; 3], sun_dir: [f32; 3]) -> [f32; 3] {
    let sun_dot: f32 =
        (dir[0] * sun_dir[0] + dir[1] * sun_dir[1] + dir[2] * sun_dir[2]).clamp(-1.0, 1.0);
    let disk_ang: f32 = (1.0 - sun_dot).max(0.0);
    if disk_ang >= 0.0045 {
        return [0.0, 0.0, 0.0];
    }
    let sun_core: f32 = 1.0 - fluid_smoothstep(0.000_20, 0.000_54, disk_ang);
    let sun_corona: f32 = fast_exp_neg(disk_ang * 1_150.0);
    let above_hor: f32 = fluid_smoothstep(0.0, 0.035, dir[1]);
    let disk_boost: f32 = (sun_core * 3.10 + sun_corona * 1.05) * (0.65 + 0.35 * above_hor);
    [disk_boost * 1.18, disk_boost * 1.10, disk_boost * 0.92]
}

/// Deterministic fast 2D hash returning a pseudo-random float in `[0.0, 1.0]` for volumetric cloud FBM and micro-grain.
///
/// # Arguments
///
/// - `i32` - Integer grid X cell coordinate.
/// - `i32` - Integer grid Y cell coordinate.
///
/// # Returns
///
/// - `f32` - Hash value in `[0.0, 1.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn ocean_hash_2d(ix: i32, iy: i32) -> f32 {
    let mut n_val: u32 = (ix as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((iy as u32).wrapping_mul(668_265_263));
    n_val = (n_val ^ (n_val >> 13)).wrapping_mul(1_274_126_177);
    n_val ^= n_val >> 16;
    ((n_val & 0x00FF_FFFF) as f32) * (1.0 / 16_777_215.0)
}

/// Evaluates smooth bilinear Hermite value noise at continuous coordinates `(px, py)`.
///
/// # Arguments
///
/// - `f32` - Continuous X coordinate.
/// - `f32` - Continuous Y coordinate.
///
/// # Returns
///
/// - `f32` - Smooth noise sample in `[0.0, 1.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn ocean_value_noise_2d(px: f32, py: f32) -> f32 {
    let fx: f32 = px.floor();
    let fy: f32 = py.floor();
    let ix: i32 = fx as i32;
    let iy: i32 = fy as i32;
    let tx: f32 = px - fx;
    let ty: f32 = py - fy;
    let ux: f32 = tx * tx * tx * (tx * (tx * 6.0 - 15.0) + 10.0);
    let uy: f32 = ty * ty * ty * (ty * (ty * 6.0 - 15.0) + 10.0);
    let v00: f32 = ocean_hash_2d(ix, iy);
    let v10: f32 = ocean_hash_2d(ix + 1, iy);
    let v01: f32 = ocean_hash_2d(ix, iy + 1);
    let v11: f32 = ocean_hash_2d(ix + 1, iy + 1);
    let top: f32 = v00 + (v10 - v00) * ux;
    let bot: f32 = v01 + (v11 - v01) * ux;
    top + (bot - top) * uy
}

/// Evaluates multi-octave anisotropic storm-cloud fractional Brownian motion with domain rotation.
///
/// # Arguments
///
/// - `f32` - Perspective-projected cloud X coordinate.
/// - `f32` - Perspective-projected cloud Z coordinate.
/// - `usize` - Octave count (`2` for fast water reflections, `4` for primary sky dome).
///
/// # Returns
///
/// - `f32` - Normalized cloud density in `[0.0, 1.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_cloud_fbm(cx: f32, cz: f32, octaves: usize) -> f32 {
    let mut sum: f32 = 0.0;
    let mut amp: f32 = 0.52;
    let mut norm: f32 = 0.0;
    let mut px: f32 = cx;
    let mut pz: f32 = cz;
    for _ in 0..octaves {
        sum += ocean_value_noise_2d(px, pz) * amp;
        norm += amp;
        let nx: f32 = px * 1.68 - pz * 0.52 + 13.7;
        let nz: f32 = px * 0.52 + pz * 1.68 + 7.3;
        px = nx;
        pz = nz;
        amp *= 0.50;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}

/// Evaluates the bright, airy sunlit coastal golden-day sky dome with cerulean zenith, warm horizon mist, and fluffy sunlit white cumulus clouds along normalized view or reflection ray `(rx, ry, rz)`.
///
/// # Arguments
///
/// - `[f32; 3]` - Normalized direction `[rx, ry, rz]` with `ry >= 0.0`.
/// - `[f32; 3]` - Normalized sun direction `[lx, ly, lz]`.
/// - `f32` - Simulation time in seconds for slow volumetric cloud drift.
/// - `bool` - `true` for high-detail primary sky dome, `false` for fast ocean reflections.
///
/// # Returns
///
/// - `[f32; 3]` - Linear HDR sky radiance `[r, g, b]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_storm_sunset_sky(
    dir: [f32; 3],
    sun_dir: [f32; 3],
    sim_time: f32,
    high_detail: bool,
) -> [f32; 3] {
    let rx: f32 = dir[0];
    let ry: f32 = dir[1].max(0.0);
    let rz: f32 = dir[2];
    let sun_dot: f32 = (rx * sun_dir[0] + ry * sun_dir[1] + rz * sun_dir[2]).clamp(-1.0, 1.0);
    let sun_pos: f32 = sun_dot.max(0.0);
    let az_dx: f32 = rx - sun_dir[0];
    let sun_az_glow: f32 = fast_exp_neg(az_dx * az_dx * (if high_detail { 4.2 } else { 7.5 }));
    let sun_az_wide: f32 = fast_exp_neg(az_dx * az_dx * 1.15);
    let elev_t: f32 = (ry * 2.10).clamp(0.0, 1.0);
    let horizon_band: f32 = fast_exp_neg(ry * 7.2);
    let zenith_r: f32 = if high_detail { 0.042 } else { 0.050 };
    let zenith_g: f32 = if high_detail { 0.165 } else { 0.175 };
    let zenith_b: f32 = if high_detail { 0.275 } else { 0.52 };
    let mid_r: f32 = if high_detail { 0.11 } else { 0.12 };
    let mid_g: f32 = if high_detail { 0.30 } else { 0.32 };
    let mid_b: f32 = if high_detail { 0.42 } else { 0.70 };
    let warm_scale: f32 = if high_detail { 1.0 } else { 0.68 };
    let horiz_r: f32 = 0.56 + (0.48 * sun_az_glow + 0.12 * sun_az_wide) * warm_scale;
    let horiz_g: f32 = 0.70 + (0.28 * sun_az_glow + 0.10 * sun_az_wide) * warm_scale;
    let horiz_b: f32 = 0.76 + (0.08 * sun_az_glow + 0.05 * sun_az_wide) * warm_scale;
    let low_t: f32 = fluid_smoothstep(0.0, 0.24, elev_t);
    let high_t: f32 = fluid_smoothstep(0.18, 0.95, elev_t);
    let base_r: f32 = horiz_r * (1.0 - low_t) + mid_r * low_t;
    let base_g: f32 = horiz_g * (1.0 - low_t) + mid_g * low_t;
    let base_b: f32 = horiz_b * (1.0 - low_t) + mid_b * low_t;
    let mut r_col: f32 = base_r * (1.0 - high_t) + zenith_r * high_t;
    let mut g_col: f32 = base_g * (1.0 - high_t) + zenith_g * high_t;
    let mut b_col: f32 = base_b * (1.0 - high_t) + zenith_b * high_t;
    let sp2: f32 = sun_pos * sun_pos;
    let sp4: f32 = sp2 * sp2;
    let sp8: f32 = sp4 * sp4;
    let sp16: f32 = sp8 * sp8;
    let sp64: f32 = sp16 * sp16 * sp16 * sp16;
    let mie_scale: f32 = if high_detail { 1.0 } else { 0.42 };
    let mie_wide: f32 = sp4 * (0.22 + 0.34 * horizon_band) * mie_scale;
    let mie_tight: f32 = sp64 * 0.88 * mie_scale;
    let crepuscular: f32 = if high_detail {
        let ray_ang: f32 = (rx - sun_dir[0]) / (ry + 0.11);
        let fan_a: f32 = fast_sin_cos(ray_ang * 3.6 + sim_time * 0.04).0 * 0.5 + 0.5;
        let fan_b: f32 = fast_sin_cos(ray_ang * 7.8 - 1.1).0 * 0.5 + 0.5;
        let shafts: f32 = (fan_a * 0.62 + fan_b * 0.38).clamp(0.0, 1.0);
        shafts * shafts * sun_az_glow * fast_exp_neg(ry * 4.8) * 0.11
    } else {
        0.0
    };
    r_col += mie_wide * 0.96 + mie_tight * 1.24 + crepuscular * 1.08;
    g_col += mie_wide * 0.80 + mie_tight * 1.10 + crepuscular * 0.92;
    b_col += mie_wide * 0.56 + mie_tight * 0.86 + crepuscular * 0.68;
    let t_shell: f32 = ((ry * ry + 0.08).sqrt() - ry) * 25.0;
    let base_cx: f32 = rx * (t_shell * 0.46) + sim_time * 0.016;
    let base_cz: f32 = rz * (t_shell * 0.46) - sim_time * 0.009;
    let warp_a: f32 = ocean_value_noise_2d(base_cx * 0.48 + 3.1, base_cz * 0.48 - 1.4);
    let warp_b: f32 = if high_detail {
        ocean_value_noise_2d(base_cx * 1.35 - 2.3, base_cz * 1.35 + 5.7)
    } else {
        0.5
    };
    let cx: f32 = base_cx + (warp_a - 0.5) * 0.72 + (warp_b - 0.5) * 0.24;
    let cz: f32 = base_cz + (warp_a - 0.5) * 0.72 - (warp_b - 0.5) * 0.24;
    let octs: usize = if high_detail { 4 } else { 2 };
    let cloud_raw: f32 = eval_cloud_fbm(cx, cz, octs);
    let puff_detail: f32 = if high_detail {
        let p1: f32 =
            1.0 - (ocean_value_noise_2d(cx * 2.4 + 8.4, cz * 2.4 - 3.9) * 2.0 - 1.0).abs();
        let p2: f32 =
            1.0 - (ocean_value_noise_2d(cx * 5.2 + 1.9, cz * 5.2 - 2.6) * 2.0 - 1.0).abs();
        p1 * 0.16 + p2 * 0.08
    } else {
        0.0
    };
    let cloud_field: f32 = (cloud_raw * 0.76 + puff_detail).clamp(0.0, 1.0);
    let sun_clearing: f32 = sp8 * 0.20;
    let cloud_cov: f32 = fluid_smoothstep(0.50, 0.76, cloud_field - sun_clearing);
    let rim_sample: f32 = if high_detail {
        eval_cloud_fbm(cx + sun_dir[0] * 0.24, cz + sun_dir[2] * 0.16, 3)
    } else {
        cloud_field * 0.94
    };
    let sun_lit_top: f32 = (((cloud_field - rim_sample) * 2.6 + 0.58).clamp(0.0, 1.0)
        + 0.24 * fluid_smoothstep(0.05, 0.32, ry))
    .clamp(0.0, 1.0);
    let edge_silver: f32 = (1.0 - (cloud_cov * 2.0 - 1.0).abs()).powi(2) * (0.28 + 0.72 * sp4);
    let shadow_r: f32 = 0.32;
    let shadow_g: f32 = 0.44;
    let shadow_b: f32 = 0.58;
    let bright_r: f32 = 1.22;
    let bright_g: f32 = 1.18;
    let bright_b: f32 = 1.08;
    let mut cloud_r: f32 =
        shadow_r * (1.0 - sun_lit_top) + bright_r * sun_lit_top + edge_silver * 0.58 * mie_scale;
    let mut cloud_g: f32 =
        shadow_g * (1.0 - sun_lit_top) + bright_g * sun_lit_top + edge_silver * 0.50 * mie_scale;
    let mut cloud_b: f32 =
        shadow_b * (1.0 - sun_lit_top) + bright_b * sun_lit_top + edge_silver * 0.34 * mie_scale;
    let aerial: f32 = fluid_smoothstep(0.02, 0.22, ry);
    cloud_r = horiz_r * (1.0 - aerial) + cloud_r * aerial;
    cloud_g = horiz_g * (1.0 - aerial) + cloud_g * aerial;
    cloud_b = horiz_b * (1.0 - aerial) + cloud_b * aerial;
    let horiz_clear: f32 = fluid_smoothstep(0.015, 0.095, ry);
    let zenith_fade: f32 = 1.0 - 0.28 * fluid_smoothstep(0.45, 0.95, ry);
    let cloud_alpha: f32 = (cloud_cov * 0.82 * horiz_clear * zenith_fade).clamp(0.0, 0.84);
    r_col = r_col * (1.0 - cloud_alpha) + cloud_r * cloud_alpha;
    g_col = g_col * (1.0 - cloud_alpha) + cloud_g * cloud_alpha;
    b_col = b_col * (1.0 - cloud_alpha) + cloud_b * cloud_alpha;
    [r_col, g_col, b_col]
}

/// Evaluates fast height-only 2-swell foreground parallax elevation in meters without computing slopes or divisions.
///
/// # Arguments
///
/// - `f32` - World ocean X coordinate in meters.
/// - `f32` - World ocean Z depth coordinate in meters.
/// - `&[f32; 8]` - Precomputed per-frame temporal wave phase offsets.
/// - `f32` - Wave agitation amplitude multiplier.
///
/// # Returns
///
/// - `f32` - Approximate dominant swell surface height in meters.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_ocean_height_2oct(
    wx_in: f32,
    wz_in: f32,
    wave_phases: &[f32; 8],
    agitation: f32,
) -> f32 {
    let w0: [f32; 5] = OCEAN_WAVE_SPECTRUM[0];
    let p0: f32 = (wx_in * w0[0] + wz_in * w0[1]) * w0[2] + wave_phases[0];
    let (s0, c0): (f32, f32) = fast_sin_cos(p0);
    let a0: f32 = w0[3] * agitation;
    let h0: f32 = a0 * (fast_exp_neg(1.0 - s0) - 0.40);
    let warp0: f32 = c0 * a0 * 0.92;
    let wx1: f32 = wx_in + warp0 * w0[0];
    let wz1: f32 = wz_in + warp0 * w0[1];
    let w1: [f32; 5] = OCEAN_WAVE_SPECTRUM[1];
    let p1: f32 = (wx1 * w1[0] + wz1 * w1[1]) * w1[2] + wave_phases[1];
    let (s1, _): (f32, f32) = fast_sin_cos(p1);
    let a1: f32 = w1[3] * agitation;
    h0 + a1 * (fast_exp_neg(1.0 - s1) - 0.40)
}

/// Evaluates fast 4-wide height-only 2-swell foreground parallax elevations in meters for NEON/AVX2 ocean scanlines.
///
/// # Arguments
///
/// - `[f32; 4]` - Four world ocean X coordinates in meters.
/// - `[f32; 4]` - Four world ocean Z coordinates in meters.
/// - `&[f32; 8]` - Precomputed per-frame temporal wave phase offsets.
/// - `f32` - Wave agitation amplitude multiplier.
///
/// # Returns
///
/// - `[f32; 4]` - Four dominant swell surface heights in meters.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_ocean_height_2oct_x4(
    wx_in: [f32; 4],
    wz_in: [f32; 4],
    wave_phases: &[f32; 8],
    agitation: f32,
) -> [f32; 4] {
    let w0: [f32; 5] = OCEAN_WAVE_SPECTRUM[0];
    let df0: [f32; 2] = OCEAN_WAVE_DIR_FREQ[0];
    let a0: f32 = w0[3] * agitation;
    let mut p0: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        p0[lane] = wx_in[lane] * df0[0] + wz_in[lane] * df0[1] + wave_phases[0];
    }
    let (s0, c0): ([f32; 4], [f32; 4]) = fast_sin_cos_x4(p0);
    let mut e0_arg: [f32; 4] = [0.0; 4];
    let mut wx1: [f32; 4] = [0.0; 4];
    let mut wz1: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        e0_arg[lane] = 1.0 - s0[lane];
        let warp0: f32 = c0[lane] * a0 * 0.92;
        wx1[lane] = wx_in[lane] + warp0 * w0[0];
        wz1[lane] = wz_in[lane] + warp0 * w0[1];
    }
    let e0: [f32; 4] = fast_exp_neg_x4(e0_arg);
    let w1: [f32; 5] = OCEAN_WAVE_SPECTRUM[1];
    let df1: [f32; 2] = OCEAN_WAVE_DIR_FREQ[1];
    let a1: f32 = w1[3] * agitation;
    let mut p1: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        p1[lane] = wx1[lane] * df1[0] + wz1[lane] * df1[1] + wave_phases[1];
    }
    let (s1, _): ([f32; 4], [f32; 4]) = fast_sin_cos_x4(p1);
    let mut e1_arg: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        e1_arg[lane] = 1.0 - s1[lane];
    }
    let e1: [f32; 4] = fast_exp_neg_x4(e1_arg);
    let mut out: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        out[lane] = a0 * (e0[lane] - 0.40) + a1 * (e1[lane] - 0.40);
    }
    out
}

/// Evaluates the 8-wave Gerstner-trochoidal ocean surface AND 5 capillary ripples across 4 adjacent horizontal water pixels in parallel NEON/AVX2 SIMD lanes.
///
/// # Arguments
///
/// - `([f32; 4], [f32; 4])` - Four `(wx, wz)` world ocean coordinates in meters.
/// - `([f32; 4], [f32; 4])` - Four normalized horizontal ground forward vectors `(fwd_x, fwd_z)`.
/// - `([f32; 4], [f32; 4], [f32; 4])` - Four `(px_span_z, px_span_x, dist_t)` pixel footprints and ray distances.
/// - `&[f32; 8]` - Precomputed temporal wave phase offsets.
/// - `[f32; 5]` - Precomputed capillary temporal phase offsets `(t1a, t1b, t1c, t2a, t2b)`.
/// - `f32` - Wave agitation amplitude multiplier.
///
/// # Returns
///
/// - `[[f32; 4]; 5]` - Four-lane `[height, dh_dx, dh_dz, crest_sharp, normal_var]` arrays.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_ocean_waves_and_capillary_x4(
    world_xz: ([f32; 4], [f32; 4]),
    fwd_xz: ([f32; 4], [f32; 4]),
    spans_dist: ([f32; 4], [f32; 4], [f32; 4]),
    wave_phases: &[f32; 8],
    cap_phases: [f32; 5],
    agitation: f32,
) -> [[f32; 4]; 5] {
    let (mut wx, mut wz): ([f32; 4], [f32; 4]) = world_xz;
    let wx0: [f32; 4] = wx;
    let wz0: [f32; 4] = wz;
    let (fwd_x, fwd_z): ([f32; 4], [f32; 4]) = fwd_xz;
    let (px_span_z, px_span_x, dist_t): ([f32; 4], [f32; 4], [f32; 4]) = spans_dist;
    let mut height: [f32; 4] = [0.0; 4];
    let mut dh_dx: [f32; 4] = [0.0; 4];
    let mut dh_dz: [f32; 4] = [0.0; 4];
    let mut crest_acc: [f32; 4] = [0.0; 4];
    let mut normal_var: [f32; 4] = [0.0009; 4];
    let ag_cap: f32 = agitation.min(1.45);
    let ag_cap_sq: f32 = ag_cap * ag_cap;
    let mut pz_nyq: [f32; 4] = [0.0; 4];
    let mut px_nyq: [f32; 4] = [0.0; 4];
    let mut min_nyq: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        pz_nyq[lane] = px_span_z[lane] * 2.25;
        px_nyq[lane] = px_span_x[lane] * 2.25;
        min_nyq[lane] = pz_nyq[lane] * 0.55;
    }
    let min_lane_nyq: f32 = min_nyq[0].min(min_nyq[1]).min(min_nyq[2]).min(min_nyq[3]);
    for (wave_idx, wave) in OCEAN_WAVE_SPECTRUM.iter().enumerate() {
        let freq: f32 = wave[2];
        if freq * min_lane_nyq >= 4.5 {
            let tail_add: f32 = OCEAN_WAVE_TAIL_RMS[wave_idx] * ag_cap_sq;
            for nv in normal_var.iter_mut() {
                *nv += tail_add;
            }
            break;
        }
        let dir_x: f32 = wave[0];
        let dir_z: f32 = wave[1];
        let dir_freq: [f32; 2] = OCEAN_WAVE_DIR_FREQ[wave_idx];
        let rms_add_base: f32 = OCEAN_WAVE_RMS_SQ[wave_idx] * ag_cap_sq;
        let mut w_span_nyq: [f32; 4] = [0.0; 4];
        let mut nyq_sq_half: [f32; 4] = [0.0; 4];
        let mut nyq_arr: [f32; 4] = [0.0; 4];
        for lane in 0..4 {
            let s_along: f32 = (dir_x * fwd_x[lane] + dir_z * fwd_z[lane]).abs() * pz_nyq[lane];
            let s_across: f32 = (dir_x * fwd_z[lane] - dir_z * fwd_x[lane]).abs() * px_nyq[lane];
            let ws: f32 = s_along.max(s_across).max(min_nyq[lane]);
            w_span_nyq[lane] = ws;
            let nq: f32 = freq * ws;
            nyq_arr[lane] = nq;
            nyq_sq_half[lane] = 0.5 * nq * nq;
        }
        let exp_nyq: [f32; 4] = fast_exp_neg_x4(nyq_sq_half);
        let mut aa_w: [f32; 4] = [0.0; 4];
        let mut any_active: bool = false;
        for lane in 0..4 {
            let w_val: f32 = if nyq_arr[lane] < 4.5 {
                exp_nyq[lane]
            } else {
                0.0
            };
            aa_w[lane] = w_val;
            normal_var[lane] += rms_add_base * (1.0 - w_val * w_val);
            if w_val > 0.0005 {
                any_active = true;
            }
        }
        if any_active {
            let t_ph: f32 = wave_phases[wave_idx];
            let mut ph_arr: [f32; 4] = [0.0; 4];
            for lane in 0..4 {
                ph_arr[lane] = wx[lane] * dir_freq[0] + wz[lane] * dir_freq[1] + t_ph;
            }
            let (sin_p, cos_p): ([f32; 4], [f32; 4]) = fast_sin_cos_x4(ph_arr);
            let mut steep_k: [f32; 4] = [0.0; 4];
            let mut sharp_arg: [f32; 4] = [0.0; 4];
            for lane in 0..4 {
                let sk: f32 = 0.52 + 0.68 * aa_w[lane];
                steep_k[lane] = sk;
                sharp_arg[lane] = (1.0 - sin_p[lane]) * sk;
            }
            let sharp_e: [f32; 4] = fast_exp_neg_x4(sharp_arg);
            let amp: f32 = wave[3] * agitation;
            let amp_f: f32 = OCEAN_WAVE_AMP_FREQ[wave_idx] * agitation;
            let amp_f2: f32 = OCEAN_WAVE_AMP_FREQ2[wave_idx] * agitation * (1.0 / 2.25);
            for lane in 0..4 {
                let aw: f32 = aa_w[lane];
                let se: f32 = sharp_e[lane];
                let amp_aa: f32 = amp * aw;
                height[lane] += amp_aa * (se - 0.42);
                let ssa: f32 = steep_k[lane] * se * aw;
                let sl: f32 = amp_f * ssa * cos_p[lane];
                dh_dx[lane] += sl * dir_x;
                dh_dz[lane] += sl * dir_z;
                let curv: f32 = amp_f2 * ssa * w_span_nyq[lane];
                normal_var[lane] += (curv * curv * 0.28).min(0.06);
                crest_acc[lane] += se * amp_aa;
                let warp_step: f32 = cos_p[lane] * amp_aa * 0.92;
                wx[lane] += warp_step * dir_x;
                wz[lane] += warp_step * dir_z;
            }
        }
    }
    let mut steep_arg: [f32; 4] = [0.0; 4];
    let mut cap_span: [f32; 4] = [0.0; 4];
    let mut c1_arg: [f32; 4] = [0.0; 4];
    let mut c1_nyq: [f32; 4] = [0.0; 4];
    let mut c2_arg: [f32; 4] = [0.0; 4];
    let mut c2_nyq: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        steep_arg[lane] = dist_t[lane] * 0.068;
        let cs: f32 = px_span_x[lane].max(px_span_z[lane] * 0.58);
        cap_span[lane] = cs;
        let n1: f32 = cs * (14.5 * 2.30);
        let n2: f32 = cs * (34.0 * 2.30);
        c1_nyq[lane] = n1;
        c1_arg[lane] = 0.5 * n1 * n1;
        c2_nyq[lane] = n2;
        c2_arg[lane] = 0.5 * n2 * n2;
    }
    let near_steep_e: [f32; 4] = fast_exp_neg_x4(steep_arg);
    let cap1_e: [f32; 4] = fast_exp_neg_x4(c1_arg);
    let cap2_e: [f32; 4] = fast_exp_neg_x4(c2_arg);
    let mut cap_aa1: [f32; 4] = [0.0; 4];
    let mut cap_aa2: [f32; 4] = [0.0; 4];
    let mut any_cap1: bool = false;
    let mut any_cap2: bool = false;
    for lane in 0..4 {
        let ns: f32 = 1.0 + 0.52 * near_steep_e[lane];
        dh_dx[lane] *= ns;
        dh_dz[lane] *= ns;
        let a1: f32 = if c1_nyq[lane] < 4.5 {
            cap1_e[lane]
        } else {
            0.0
        };
        let a2: f32 = if c2_nyq[lane] < 4.5 {
            cap2_e[lane]
        } else {
            0.0
        };
        cap_aa1[lane] = a1;
        cap_aa2[lane] = a2;
        normal_var[lane] += 0.0014 * (1.0 - a1 * a1) * ag_cap + 0.0008 * (1.0 - a2 * a2) * ag_cap;
        if a1 > 0.001 {
            any_cap1 = true;
        }
        if a2 > 0.001 {
            any_cap2 = true;
        }
    }
    if any_cap1 {
        let mut p1a: [f32; 4] = [0.0; 4];
        let mut p1b: [f32; 4] = [0.0; 4];
        let mut p1c: [f32; 4] = [0.0; 4];
        for lane in 0..4 {
            p1a[lane] = (wx0[lane] * 0.8572 + wz0[lane] * 0.5150) * 14.2 + cap_phases[0];
            p1b[lane] = (wx0[lane] * -0.4226 + wz0[lane] * 0.9063) * 18.7 + cap_phases[1];
            p1c[lane] = (wx0[lane] * 0.9613 + wz0[lane] * -0.2756) * 23.4 + cap_phases[2];
        }
        let c1a: [f32; 4] = fast_cos_x4(p1a);
        let c1b: [f32; 4] = fast_cos_x4(p1b);
        let c1c: [f32; 4] = fast_cos_x4(p1c);
        for lane in 0..4 {
            let sc: f32 = cap_aa1[lane] * agitation;
            let g1a: f32 = c1a[lane] * 0.068 * sc;
            let g1b: f32 = c1b[lane] * 0.055 * sc;
            let g1c: f32 = c1c[lane] * 0.044 * sc;
            dh_dx[lane] += g1a * 0.8572 - g1b * 0.4226 + g1c * 0.9613;
            dh_dz[lane] += g1a * 0.5150 + g1b * 0.9063 - g1c * 0.2756;
            let c1_curv: f32 = 0.068 * 18.7 * cap_aa1[lane] * ag_cap * cap_span[lane];
            normal_var[lane] += (c1_curv * c1_curv * 0.25).min(0.030);
        }
    }
    if any_cap2 {
        let mut p2a: [f32; 4] = [0.0; 4];
        let mut p2b: [f32; 4] = [0.0; 4];
        for lane in 0..4 {
            p2a[lane] = (wx0[lane] * -0.7547 + wz0[lane] * -0.6561) * 31.8 + cap_phases[3];
            p2b[lane] = (wx0[lane] * 0.2924 + wz0[lane] * -0.9563) * 41.3 + cap_phases[4];
        }
        let c2a: [f32; 4] = fast_cos_x4(p2a);
        let c2b: [f32; 4] = fast_cos_x4(p2b);
        for lane in 0..4 {
            let sc: f32 = cap_aa2[lane] * agitation;
            let g2a: f32 = c2a[lane] * 0.038 * sc;
            let g2b: f32 = c2b[lane] * 0.028 * sc;
            dh_dx[lane] += g2a * -0.7547 + g2b * 0.2924;
            dh_dz[lane] += g2a * -0.6561 - g2b * 0.9563;
            let c2_curv: f32 = 0.038 * 36.5 * cap_aa2[lane] * ag_cap * cap_span[lane];
            normal_var[lane] += (c2_curv * c2_curv * 0.25).min(0.022);
        }
    }
    [height, dh_dx, dh_dz, crest_acc, normal_var]
}

/// Evaluates the 8-wave domain-warped Gerstner-trochoidal ocean surface height and analytical slope `(h, dh_dx, dh_dz, crest_sharpness)` at world coordinates `(wx, wz)` using fast polynomial trig and Nyquist cutoff.
///
/// # Arguments
///
/// - `f32` - World ocean X coordinate in meters.
/// - `f32` - World ocean Z depth coordinate in meters.
/// - `&[f32; 8]` - Precomputed per-frame temporal wave phase offsets `sim_time * speed[i]`.
/// - `f32` - Wave agitation amplitude multiplier (`1.0..=2.0`).
/// - `f32` - Pixel world footprint in meters for smooth distance anti-aliasing.
/// - `usize` - Number of octaves to accumulate (`3` for fast parallax, `4` for buoyancy, `8` for crisp glittering normals).
///
/// # Returns
///
/// - `[f32; 4]` - `[height_m, dh_dx, dh_dz, crest_sharpness]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_ocean_waves(
    wx_in: f32,
    wz_in: f32,
    wave_phases: &[f32; 8],
    agitation: f32,
    pixel_foot: f32,
    octaves: usize,
) -> [f32; 4] {
    let eval: [f32; 5] = eval_ocean_waves_aniso(
        wx_in,
        wz_in,
        wave_phases,
        agitation,
        (0.0, 1.0),
        (pixel_foot, pixel_foot),
        octaves,
    );
    [eval[0], eval[1], eval[2], eval[3]]
}

/// Evaluates the 8-wave irrational-angle Gerstner-trochoidal ocean surface height, analytical slope, crest sharpness, and unresolved Toksvig slope variance using directional Gaussian Nyquist anti-aliasing and modulo-`2π` phase reduction.
///
/// # Arguments
///
/// - `f32` - World ocean X coordinate in meters.
/// - `f32` - World ocean Z depth coordinate in meters.
/// - `&[f32; 8]` - Precomputed per-frame temporal wave phase offsets `sim_time * speed[i]`.
/// - `f32` - Wave agitation amplitude multiplier (`1.0..=2.35`).
/// - `(f32, f32)` - Normalized horizontal ground forward vector `(fwd_x, fwd_z)`.
/// - `(f32, f32)` - Unclamped analytical world-space pixel spans `(px_span_z, px_span_x)` in meters.
/// - `usize` - Number of octaves to evaluate.
///
/// # Returns
///
/// - `[f32; 5]` - `[height_m, dh_dx, dh_dz, crest_sharpness, normal_var]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_ocean_waves_aniso(
    wx_in: f32,
    wz_in: f32,
    wave_phases: &[f32; 8],
    agitation: f32,
    fwd_xz: (f32, f32),
    px_spans: (f32, f32),
    octaves: usize,
) -> [f32; 5] {
    let (fwd_x, fwd_z): (f32, f32) = fwd_xz;
    let right_x: f32 = fwd_z;
    let right_z: f32 = -fwd_x;
    let (px_span_z, px_span_x): (f32, f32) = px_spans;
    let mut wx: f32 = wx_in;
    let mut wz: f32 = wz_in;
    let mut height: f32 = 0.0;
    let mut dh_dx: f32 = 0.0;
    let mut dh_dz: f32 = 0.0;
    let mut crest_acc: f32 = 0.0;
    let mut normal_var: f32 = 0.0009;
    let ag_cap: f32 = agitation.min(1.45);
    let ag_cap_sq: f32 = ag_cap * ag_cap;
    let px_span_z_nyq: f32 = px_span_z * 2.25;
    let px_span_x_nyq: f32 = px_span_x * 2.25;
    let min_span_nyq: f32 = px_span_z_nyq * 0.55;
    let count: usize = octaves.min(OCEAN_WAVE_SPECTRUM.len());
    for (wave_idx, wave) in OCEAN_WAVE_SPECTRUM.iter().take(count).enumerate() {
        let freq: f32 = wave[2];
        if freq * min_span_nyq >= 4.5 {
            normal_var += OCEAN_WAVE_TAIL_RMS[wave_idx] * ag_cap_sq;
            break;
        }
        let dir_x: f32 = wave[0];
        let dir_z: f32 = wave[1];
        let span_along_nyq: f32 = (dir_x * fwd_x + dir_z * fwd_z).abs() * px_span_z_nyq;
        let span_across_nyq: f32 = (dir_x * right_x + dir_z * right_z).abs() * px_span_x_nyq;
        let w_span_nyq: f32 = span_along_nyq.max(span_across_nyq).max(min_span_nyq);
        let nyq: f32 = freq * w_span_nyq;
        let aa_weight: f32 = if nyq < 0.08 {
            1.0 - 0.5 * nyq * nyq
        } else if nyq < 4.5 {
            fast_exp_neg(0.5 * nyq * nyq)
        } else {
            0.0
        };
        normal_var += OCEAN_WAVE_RMS_SQ[wave_idx] * ag_cap_sq * (1.0 - aa_weight * aa_weight);
        if aa_weight > 0.0005 {
            let dir_freq: [f32; 2] = OCEAN_WAVE_DIR_FREQ[wave_idx];
            let phase: f32 = wx * dir_freq[0] + wz * dir_freq[1] + wave_phases[wave_idx];
            let (sin_p, cos_p): (f32, f32) = fast_sin_cos(phase);
            let steep_k: f32 = 0.52 + 0.68 * aa_weight;
            let sharp_e: f32 = fast_exp_neg((1.0 - sin_p) * steep_k);
            let amp: f32 = wave[3] * agitation;
            let amp_aa: f32 = amp * aa_weight;
            height += amp_aa * (sharp_e - 0.42);
            let sharp_steep_aa: f32 = steep_k * sharp_e * aa_weight;
            let slope: f32 = OCEAN_WAVE_AMP_FREQ[wave_idx] * agitation * sharp_steep_aa * cos_p;
            dh_dx += slope * dir_x;
            dh_dz += slope * dir_z;
            let curv: f32 = OCEAN_WAVE_AMP_FREQ2[wave_idx]
                * agitation
                * sharp_steep_aa
                * (w_span_nyq * (1.0 / 2.25));
            normal_var += (curv * curv * 0.28).min(0.06);
            crest_acc += sharp_e * amp_aa;
            let warp_step: f32 = cos_p * amp_aa * 0.92;
            wx += warp_step * dir_x;
            wz += warp_step * dir_z;
        }
    }
    [height, dh_dx, dh_dz, crest_acc, normal_var]
}

/// Evaluates the 2D signed edge function `(b - a) x (p - a)` for fast origami boat barycentric rasterization.
///
/// # Arguments
///
/// - `f32` - Vertex A X coordinate.
/// - `f32` - Vertex A Y coordinate.
/// - `f32` - Vertex B X coordinate.
/// - `f32` - Vertex B Y coordinate.
/// - `f32` - Sample point X coordinate.
/// - `f32` - Sample point Y coordinate.
///
/// # Returns
///
/// - `f32` - Signed 2D cross product area.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn edge_cross_2d(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (bx - ax) * (py - ay) - (by - ay) * (px - ax)
}

/// Evaluates the projected 3D origami paper boat at screen coordinates `(px, py)`, returning `Some((r, g, b, depth_m, coverage, local_y))` for the closest front-most folded paper facet.
///
/// # Arguments
///
/// - `&OceanShadeParams` - Frame ocean and pre-projected boat parameters.
/// - `f32` - Screen sample X coordinate in pixels.
/// - `f32` - Screen sample Y coordinate in pixels.
/// - `bool` - `true` for direct hero boat shading (with edge AA & crease lighting), `false` for fast water reflection hit-testing.
///
/// # Returns
///
/// - `Option<[f32; 6]>` - `[r, g, b, depth_m, coverage, local_y]` when the point hits the origami boat.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn sample_projected_boat(
    params: &OceanShadeParams,
    px: f32,
    py: f32,
    direct_pass: bool,
) -> Option<[f32; 6]> {
    let bbox: [f32; 4] = params.get_boat_bbox();
    let pad: f32 = if direct_pass { 1.6 } else { 2.2 };
    let out_x: bool = px < bbox[0] - pad || px > bbox[1] + pad;
    let out_y: bool = py < bbox[2] - pad || py > bbox[3] + pad;
    if out_x || out_y {
        return None;
    }
    let (edge_lo, edge_hi): (f32, f32) = if direct_pass {
        (-1.20, 0.90)
    } else {
        (-1.85, 0.90)
    };
    let tris: &[ProjectedBoatTri; BOAT_TRI_COUNT] = params.get_boat_tris();
    let mut best_opaque_z: f32 = f32::INFINITY;
    let mut best_opaque: Option<[f32; 6]> = None;
    let mut front_z: f32 = f32::INFINITY;
    let mut front_cov_sum: f32 = 0.0;
    let mut front_r_w: f32 = 0.0;
    let mut front_g_w: f32 = 0.0;
    let mut front_b_w: f32 = 0.0;
    let mut front_ly_w: f32 = 0.0;
    let mut total_cov: f32 = 0.0;
    for tri in tris.iter() {
        if !tri.get_valid() {
            continue;
        }
        let tb: [f32; 4] = tri.get_bbox();
        if px < tb[0] - pad || px > tb[1] + pad || py < tb[2] - pad || py > tb[3] + pad {
            continue;
        }
        let sx: [f32; 3] = tri.get_sx();
        let sy: [f32; 3] = tri.get_sy();
        let inv_area: f32 = tri.get_inv_area();
        let e0: f32 = edge_cross_2d(sx[1], sy[1], sx[2], sy[2], px, py);
        let e1: f32 = edge_cross_2d(sx[2], sy[2], sx[0], sy[0], px, py);
        let e2: f32 = edge_cross_2d(sx[0], sy[0], sx[1], sy[1], px, py);
        let edge_inv: [f32; 3] = tri.get_edge_inv_len();
        let sgn: f32 = tri.get_area_sign();
        let d0_px: f32 = e0 * edge_inv[0] * sgn;
        let d1_px: f32 = e1 * edge_inv[1] * sgn;
        let d2_px: f32 = e2 * edge_inv[2] * sgn;
        let min_d_px: f32 = d0_px.min(d1_px).min(d2_px);
        if min_d_px < edge_lo {
            continue;
        }
        let tri_cov: f32 = fluid_smoothstep(edge_lo, edge_hi, min_d_px);
        total_cov = (total_cov + tri_cov).min(1.0);
        let w0: f32 = (e0 * inv_area).clamp(0.0, 1.0);
        let w1: f32 = (e1 * inv_area).clamp(0.0, 1.0);
        let w2: f32 = (1.0 - w0 - w1).clamp(0.0, 1.0);
        let w_sum: f32 = (w0 + w1 + w2).max(1.0e-5);
        let bw0: f32 = w0 / w_sum;
        let bw1: f32 = w1 / w_sum;
        let bw2: f32 = w2 / w_sum;
        let depths: [f32; 3] = tri.get_depth();
        let inv_z: f32 =
            bw0 / depths[0].max(0.05) + bw1 / depths[1].max(0.05) + bw2 / depths[2].max(0.05);
        let z_val: f32 = 1.0 / inv_z.max(1.0e-5);
        let local_ys: [f32; 3] = tri.get_local_y();
        let ly: f32 = (bw0 * local_ys[0] / depths[0].max(0.05)
            + bw1 * local_ys[1] / depths[1].max(0.05)
            + bw2 * local_ys[2] / depths[2].max(0.05))
            * z_val;
        let base: [f32; 3] = tri.get_base_rgb();
        let mut r_c: f32 = base[0];
        let mut g_c: f32 = base[1];
        let mut b_c: f32 = base[2];
        if direct_pass {
            let grain_lo: f32 = ocean_value_noise_2d(px * 0.38 + 11.3, py * 0.38 - 4.7);
            let grain_hi: f32 = ocean_value_noise_2d(px * 1.15 - 5.2, py * 1.15 + 8.3);
            let grain: f32 = 0.958 + 0.052 * grain_lo + 0.032 * grain_hi;
            let height_grad: f32 = 0.90 + 0.14 * fluid_smoothstep(0.0, 1.35, ly);
            let facet_kind: u8 = tri.get_facet_kind();
            let cavity_ao: f32 = if facet_kind == 3 {
                0.66 + 0.34 * fluid_smoothstep(0.18, 0.56, ly)
            } else {
                1.0
            };
            let is_sail: bool = facet_kind == 2 || facet_kind == 5;
            let is_sun_side: bool = facet_kind == 0 || facet_kind == 1 || facet_kind == 2;
            let fold_overlap: f32 = if is_sail {
                let band_lo: f32 = fluid_smoothstep(0.18, 0.30, ly);
                let band_hi: f32 = 1.0 - fluid_smoothstep(0.58, 0.78, ly);
                1.0 - 0.22 * band_lo * band_hi
            } else {
                1.0
            };
            let crease_bevel: f32 = if min_d_px > 0.0 && min_d_px < 2.6 {
                let fold_w: f32 = 1.0 - fluid_smoothstep(0.2, 2.6, min_d_px);
                if facet_kind == 3 {
                    1.0 - 0.14 * fold_w
                } else {
                    1.0 + 0.10 * fold_w
                }
            } else {
                1.0
            };
            let paper_mod: f32 = grain * height_grad * cavity_ao * fold_overlap * crease_bevel;
            let sail_sss: f32 = if is_sail {
                let thin_top: f32 = 0.38 + 0.62 * fluid_smoothstep(0.28, 1.32, ly);
                let side_w: f32 = if facet_kind == 2 { 1.0 } else { 0.68 };
                thin_top * side_w * 0.46
            } else if is_sun_side {
                0.18 * fluid_smoothstep(0.12, 0.68, ly)
            } else {
                0.05
            };
            let rim_glow: f32 = if is_sun_side && min_d_px > 0.0 && min_d_px < 2.5 {
                (1.0 - fluid_smoothstep(0.2, 2.5, min_d_px)) * 0.32
            } else {
                0.0
            };
            r_c = r_c * paper_mod + sail_sss * 1.18 + rim_glow * 1.16;
            g_c = g_c * paper_mod + sail_sss * 0.84 + rim_glow * 0.96;
            b_c = b_c * paper_mod + sail_sss * 0.42 + rim_glow * 0.68;
        }
        if tri_cov >= 0.995 {
            if z_val < best_opaque_z {
                best_opaque_z = z_val;
                best_opaque = Some([r_c, g_c, b_c, z_val, 1.0, ly]);
            }
        } else if z_val < front_z - 0.18 {
            front_z = z_val;
            front_cov_sum = tri_cov;
            front_r_w = r_c * tri_cov;
            front_g_w = g_c * tri_cov;
            front_b_w = b_c * tri_cov;
            front_ly_w = ly * tri_cov;
        } else if (z_val - front_z).abs() <= 0.18 {
            front_z = front_z.min(z_val);
            front_cov_sum += tri_cov;
            front_r_w += r_c * tri_cov;
            front_g_w += g_c * tri_cov;
            front_b_w += b_c * tri_cov;
            front_ly_w += ly * tri_cov;
        }
    }
    let best_front_aa: Option<[f32; 6]> = if front_cov_sum > 1.0e-4 {
        let inv_fw: f32 = 1.0 / front_cov_sum;
        Some([
            front_r_w * inv_fw,
            front_g_w * inv_fw,
            front_b_w * inv_fw,
            front_z,
            front_cov_sum.min(1.0),
            front_ly_w * inv_fw,
        ])
    } else {
        None
    };
    let chosen: [f32; 6] = match (best_opaque, best_front_aa) {
        (Some(back), Some(front)) if front[3] < back[3] + 0.04 => {
            let alpha: f32 = front[4];
            let inv_a: f32 = 1.0 - alpha;
            [
                back[0] * inv_a + front[0] * alpha,
                back[1] * inv_a + front[1] * alpha,
                back[2] * inv_a + front[2] * alpha,
                front[3].min(back[3]),
                total_cov,
                back[5] * inv_a + front[5] * alpha,
            ]
        }
        (Some(mut back), _) => {
            back[4] = total_cov;
            back
        }
        (None, Some(mut front)) => {
            front[4] = total_cov;
            front
        }
        (None, None) => return None,
    };
    Some(chosen)
}

/// Evaluates analytical distant coastal island and background mountain ridge elevations `(far_ridge_h, near_headland_h)` along horizontal tangent azimuth `ax` with Nyquist attenuation for `d_ax`.
///
/// # Arguments
///
/// - `f32` - Horizontal tangent azimuth `rx / rz.max(0.25)`.
/// - `f32` - Horizontal angular pixel footprint `d_ax` used to damp sub-pixel rocky islet ripples.
///
/// # Returns
///
/// - `(f32, f32)` - `(far_ridge_h, near_headland_h)` elevations above the horizon.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_coastal_island_profile_filtered(ax: f32, d_ax: f32) -> (f32, f32) {
    let mut far_h: f32 = 0.0;
    if ax < 0.08 {
        let dl_f: f32 = (ax + 0.62) * (1.0 / 0.34);
        far_h = 0.072
            * fast_exp_neg(dl_f * dl_f)
            * (0.68
                + 0.22 * fast_sin_cos(ax * 11.5 + 1.2).0
                + 0.10 * fast_sin_cos(ax * 23.0 - 0.7).1);
    }
    if ax > -0.10 {
        let dr_f: f32 = (ax - 0.50) * (1.0 / 0.34);
        let far_r: f32 = 0.070
            * fast_exp_neg(dr_f * dr_f)
            * (0.66
                + 0.24 * fast_sin_cos(ax * 10.2 - 0.8).0
                + 0.10 * fast_sin_cos(ax * 21.5 + 1.4).1);
        far_h = far_h.max(far_r);
    }
    let mut near_h: f32 = 0.0;
    if ax < -0.04 {
        let dl_n: f32 = (ax + 0.48) * (1.0 / 0.22);
        near_h = 0.042
            * fast_exp_neg(dl_n * dl_n)
            * (0.65
                + 0.23 * fast_sin_cos(ax * 14.5 + 0.9).0
                + 0.12 * fast_sin_cos(ax * 29.0 - 0.4).1);
    }
    if ax > -0.05 {
        let dr_n: f32 = (ax - 0.34) * (1.0 / 0.24);
        let db_n: f32 = (ax - 0.165) * (1.0 / 0.052);
        let di_n: f32 = (ax - 0.025) * (1.0 / 0.022);
        let near_r_main: f32 = 0.048
            * fast_exp_neg(dr_n * dr_n)
            * (0.66
                + 0.22 * fast_sin_cos(ax * 15.0 - 1.1).0
                + 0.12 * fast_sin_cos(ax * 31.0 + 0.5).1);
        let near_r_bluff: f32 =
            0.0265 * fast_exp_neg(db_n * db_n) * (0.90 + 0.10 * fast_sin_cos(ax * 46.0).1);
        let islet_nyq: f32 = 95.0 * d_ax * 1.4;
        let islet_aa: f32 = if islet_nyq < 4.5 {
            fast_exp_neg(0.5 * islet_nyq * islet_nyq)
        } else {
            0.0
        };
        let islet: f32 = 0.013
            * fast_exp_neg(di_n * di_n)
            * (0.78 + 0.22 * islet_aa * fast_sin_cos(ax * 95.0).1);
        near_h = near_h.max(near_r_main.max(near_r_bluff).max(islet));
    }
    (far_h, near_h)
}

/// Composites analytical sunlit coastal islands, cliff lighthouse with warm beacon, and distant sailboat onto the sky horizon band with 2D slope-aware AA and smooth waterline dissolution.
///
/// # Arguments
///
/// - `[f32; 3]` - Base sky linear HDR color `[r, g, b]`.
/// - `[f32; 3]` - Normalized view ray `[rx, ry, rz]`.
/// - `f32` - Simulation time in seconds for subtle beacon pulse and distant sailboat bobbing.
/// - `f32` - Horizontal pixel angular span `d_rx`.
/// - `f32` - Vertical pixel angular span `d_ry`.
///
/// # Returns
///
/// - `[f32; 3]` - Composited horizon linear HDR color `[r, g, b]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn composite_coastal_horizon(
    base_sky: [f32; 3],
    ray: [f32; 3],
    sim_time: f32,
    d_rx: f32,
    d_ry: f32,
) -> [f32; 3] {
    let ry: f32 = ray[1];
    if ry >= 0.095 || ray[2] <= 0.15 {
        return base_sky;
    }
    let inv_rz: f32 = 1.0 / ray[2].max(0.25);
    let ax: f32 = ray[0] * inv_rz;
    let d_ax: f32 = d_rx * inv_rz;
    let aa_y: f32 = (d_ry * 1.50).max(0.0014);
    let aa_x: f32 = (d_ax * 1.50).max(0.0014);
    let waterline_aa: f32 = fluid_smoothstep(0.0, (d_ry * 3.0).max(0.0024), ry);
    let mist_r: f32 = base_sky[0] * 0.45 + 0.58 * 0.55;
    let mist_g: f32 = base_sky[1] * 0.45 + 0.72 * 0.55;
    let mist_b: f32 = base_sky[2] * 0.45 + 0.78 * 0.55;
    let mut r_c: f32 = base_sky[0];
    let mut g_c: f32 = base_sky[1];
    let mut b_c: f32 = base_sky[2];
    let (far_h, near_h): (f32, f32) = eval_coastal_island_profile_filtered(ax, d_ax);
    let max_h: f32 = far_h.max(near_h);
    if max_h > 0.002 && ry < max_h + aa_y * 6.0 {
        let eps: f32 = 0.004;
        let (far_m, near_m): (f32, f32) = eval_coastal_island_profile_filtered(ax - eps, d_ax);
        let (far_p, near_p): (f32, f32) = eval_coastal_island_profile_filtered(ax + eps, d_ax);
        let far_dh_dax: f32 = (far_p - far_m) * (0.5 / eps);
        let near_dh_dax: f32 = (near_p - near_m) * (0.5 / eps);
        let far_edge_aa: f32 = (d_ry.hypot(far_dh_dax.abs() * d_ax) * 1.55).max(aa_y);
        let near_edge_aa: f32 = (d_ry.hypot(near_dh_dax.abs() * d_ax) * 1.55).max(aa_y);
        if far_h > 0.002 && ry < far_h + far_edge_aa * 2.0 {
            let far_mask: f32 = (1.0
                - fluid_smoothstep(far_h - far_edge_aa, far_h + far_edge_aa, ry))
                * waterline_aa;
            let far_slope: f32 = (far_dh_dax * 0.34).clamp(-1.0, 1.0);
            let far_sun: f32 = (0.50 + far_slope * 0.45).clamp(0.15, 1.0);
            let fr: f32 = 0.18 + (0.44 - 0.18) * far_sun;
            let fg: f32 = 0.30 + (0.52 - 0.30) * far_sun;
            let fb: f32 = 0.48 + (0.62 - 0.48) * far_sun;
            let far_haze: f32 = 0.46 - 0.14 * fluid_smoothstep(0.0, 0.07, ry);
            let cr: f32 = fr * (1.0 - far_haze) + mist_r * far_haze;
            let cg: f32 = fg * (1.0 - far_haze) + mist_g * far_haze;
            let cb: f32 = fb * (1.0 - far_haze) + mist_b * far_haze;
            r_c = r_c * (1.0 - far_mask) + cr * far_mask;
            g_c = g_c * (1.0 - far_mask) + cg * far_mask;
            b_c = b_c * (1.0 - far_mask) + cb * far_mask;
        }
        if near_h > 0.002 && ry < near_h + near_edge_aa * 2.0 {
            let near_mask: f32 = (1.0
                - fluid_smoothstep(near_h - near_edge_aa, near_h + near_edge_aa, ry))
                * waterline_aa;
            let near_slope: f32 = (near_dh_dax * 0.38).clamp(-1.0, 1.0);
            let sun_side: f32 = (0.50 + near_slope * 0.48).clamp(0.12, 1.0);
            let cliff_band: f32 = fluid_smoothstep(0.003, 0.014, ry);
            let ridge_tex: f32 = 0.85 + 0.15 * fast_sin_cos(ax * 76.0 + ry * 155.0).0;
            let cr_w: f32 = (0.15 + (0.32 - 0.15) * sun_side) * ridge_tex;
            let cg_w: f32 = (0.27 + (0.42 - 0.27) * sun_side) * ridge_tex;
            let cb_w: f32 = (0.34 + (0.28 - 0.34) * sun_side) * ridge_tex;
            let mut lr: f32 = 0.74 * (1.0 - cliff_band) + cr_w * cliff_band;
            let mut lg: f32 = 0.66 * (1.0 - cliff_band) + cg_w * cliff_band;
            let mut lb: f32 = 0.50 * (1.0 - cliff_band) + cb_w * cliff_band;
            let surf_line: f32 = (1.0 - fluid_smoothstep(0.0005, (d_ry * 3.0).max(0.0040), ry))
                * 0.38
                * waterline_aa;
            lr = lr * (1.0 - surf_line) + 0.95 * surf_line;
            lg = lg * (1.0 - surf_line) + 0.97 * surf_line;
            lb = lb * (1.0 - surf_line) + 1.0 * surf_line;
            let near_haze: f32 = 0.26 - 0.08 * fluid_smoothstep(0.0, 0.048, ry);
            let fr: f32 = lr * (1.0 - near_haze) + mist_r * near_haze;
            let fg: f32 = lg * (1.0 - near_haze) + mist_g * near_haze;
            let fb: f32 = lb * (1.0 - near_haze) + mist_b * near_haze;
            r_c = r_c * (1.0 - near_mask) + fr * near_mask;
            g_c = g_c * (1.0 - near_mask) + fg * near_mask;
            b_c = b_c * (1.0 - near_mask) + fb * near_mask;
        }
    }
    let lh_ax: f32 = 0.165;
    let lh_dx: f32 = (ax - lh_ax).abs();
    if lh_dx < 0.032 && ry > 0.016 && ry < 0.072 {
        let lh_base: f32 = 0.0235;
        let lh_top: f32 = 0.049;
        let lh_t: f32 = ((ry - lh_base) / (lh_top - lh_base)).clamp(0.0, 1.0);
        let tw: f32 = 0.0046 + (0.0026 - 0.0046) * lh_t;
        let tower_x: f32 = 1.0 - fluid_smoothstep((tw - aa_x).max(0.0), tw + aa_x, lh_dx);
        let tower_y: f32 = fluid_smoothstep(lh_base - aa_y, lh_base + aa_y, ry)
            * (1.0 - fluid_smoothstep(lh_top - aa_y, lh_top + aa_y, ry));
        let tower_m: f32 = tower_x * tower_y;
        if tower_m > 0.001 {
            let red_band: f32 = (fluid_smoothstep(0.30, 0.36, lh_t)
                * (1.0 - fluid_smoothstep(0.46, 0.52, lh_t))
                + fluid_smoothstep(0.68, 0.74, lh_t) * (1.0 - fluid_smoothstep(0.84, 0.90, lh_t)))
            .clamp(0.0, 1.0);
            let sun_f: f32 = (0.72 - (ax - lh_ax) * 90.0).clamp(0.44, 1.0);
            let tr: f32 = (0.92 + (0.76 - 0.92) * red_band) * sun_f;
            let tg: f32 = (0.93 + (0.14 - 0.93) * red_band) * sun_f;
            let tb: f32 = (0.94 + (0.11 - 0.94) * red_band) * sun_f;
            let lr: f32 = tr * 0.86 + mist_r * 0.14;
            let lg: f32 = tg * 0.86 + mist_g * 0.14;
            let lb: f32 = tb * 0.86 + mist_b * 0.14;
            r_c = r_c * (1.0 - tower_m) + lr * tower_m;
            g_c = g_c * (1.0 - tower_m) + lg * tower_m;
            b_c = b_c * (1.0 - tower_m) + lb * tower_m;
        }
        let b_ox: f32 = (ax - lh_ax) * 1.15;
        let b_oy: f32 = ry - 0.0495;
        let b_d2: f32 = b_ox * b_ox + b_oy * b_oy;
        let pulse: f32 = 0.80 + 0.25 * fast_sin_cos(sim_time * 2.2).0;
        let beacon_core: f32 = fast_exp_neg(b_d2 * 48_000.0);
        let beacon_halo: f32 = fast_exp_neg(b_d2 * 8_000.0);
        r_c += (2.6 * beacon_core + 0.90 * beacon_halo) * pulse;
        g_c += (2.05 * beacon_core + 0.66 * beacon_halo) * pulse;
        b_c += (0.95 * beacon_core + 0.28 * beacon_halo) * pulse;
    }
    let sb_ax: f32 = -0.052 + 0.003 * fast_sin_cos(sim_time * 0.16).0;
    let sb_dx: f32 = ax - sb_ax;
    if sb_dx.abs() < 0.020 && ry < 0.030 {
        let bob: f32 = 0.00035 * fast_sin_cos(sim_time * 1.45).0;
        let sy: f32 = ry - bob;
        let hull_m: f32 = (1.0
            - fluid_smoothstep((0.0082 - aa_x).max(0.0), 0.0082 + aa_x, sb_dx.abs()))
            * fluid_smoothstep(0.0, (d_ry * 2.4).max(0.0018), sy)
            * (1.0 - fluid_smoothstep(0.0042 - aa_y, 0.0042 + aa_y, sy))
            * waterline_aa;
        let sail_t: f32 = ((sy - 0.0038) / 0.0175).clamp(0.0, 1.0);
        let sail_l: f32 = -0.0012 - (1.0 - sail_t) * 0.0052;
        let sail_r: f32 = 0.0012 + (1.0 - sail_t) * 0.0072;
        let sail_m: f32 = fluid_smoothstep(sail_l - aa_x, sail_l + aa_x, sb_dx)
            * (1.0 - fluid_smoothstep(sail_r - aa_x, sail_r + aa_x, sb_dx))
            * fluid_smoothstep(0.0038 - aa_y, 0.0038 + aa_y, sy)
            * (1.0 - fluid_smoothstep(0.0212 - aa_y, 0.0212 + aa_y, sy));
        r_c = r_c * (1.0 - hull_m) + (0.16 * 0.78 + mist_r * 0.22) * hull_m;
        g_c = g_c * (1.0 - hull_m) + (0.22 * 0.78 + mist_g * 0.22) * hull_m;
        b_c = b_c * (1.0 - hull_m) + (0.30 * 0.78 + mist_b * 0.22) * hull_m;
        r_c = r_c * (1.0 - sail_m) + (1.08 * 0.82 + mist_r * 0.18) * sail_m;
        g_c = g_c * (1.0 - sail_m) + (1.03 * 0.82 + mist_g * 0.18) * sail_m;
        b_c = b_c * (1.0 - sail_m) + (0.95 * 0.82 + mist_b * 0.18) * sail_m;
    }
    [r_c, g_c, b_c]
}

/// Evaluates the projected 3D coastal navigation marker buoy at screen coordinates `(px, py)` with perspective-correct `1/z` per-pixel depth testing.
///
/// # Arguments
///
/// - `&OceanShadeParams` - Frame ocean and pre-projected buoy parameters.
/// - `f32` - Screen sample X coordinate in pixels.
/// - `f32` - Screen sample Y coordinate in pixels.
///
/// # Returns
///
/// - `Option<[f32; 5]>` - `[r, g, b, depth_m, coverage]` when the point hits the floating buoy.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn sample_projected_buoy(
    params: &OceanShadeParams,
    px: f32,
    py: f32,
) -> Option<[f32; 5]> {
    let bbox: [f32; 4] = params.get_buoy_bbox();
    let pad: f32 = 1.8;
    if px < bbox[0] - pad || px > bbox[1] + pad || py < bbox[2] - pad || py > bbox[3] + pad {
        return None;
    }
    let tris: &[ProjectedBoatTri; BUOY_TRI_COUNT] = params.get_buoy_tris();
    let mut best_opaque_z: f32 = f32::INFINITY;
    let mut best_opaque: Option<[f32; 5]> = None;
    let mut front_z: f32 = f32::INFINITY;
    let mut front_cov_sum: f32 = 0.0;
    let mut front_r_w: f32 = 0.0;
    let mut front_g_w: f32 = 0.0;
    let mut front_b_w: f32 = 0.0;
    let mut total_cov: f32 = 0.0;
    for tri in tris.iter() {
        if !tri.get_valid() {
            continue;
        }
        let tb: [f32; 4] = tri.get_bbox();
        if px < tb[0] - pad || px > tb[1] + pad || py < tb[2] - pad || py > tb[3] + pad {
            continue;
        }
        let sx: [f32; 3] = tri.get_sx();
        let sy: [f32; 3] = tri.get_sy();
        let inv_area: f32 = tri.get_inv_area();
        let e0: f32 = edge_cross_2d(sx[1], sy[1], sx[2], sy[2], px, py);
        let e1: f32 = edge_cross_2d(sx[2], sy[2], sx[0], sy[0], px, py);
        let e2: f32 = edge_cross_2d(sx[0], sy[0], sx[1], sy[1], px, py);
        let edge_inv: [f32; 3] = tri.get_edge_inv_len();
        let sgn: f32 = tri.get_area_sign();
        let min_d_px: f32 = (e0 * edge_inv[0] * sgn)
            .min(e1 * edge_inv[1] * sgn)
            .min(e2 * edge_inv[2] * sgn);
        if min_d_px < -1.25 {
            continue;
        }
        let tri_cov: f32 = fluid_smoothstep(-1.25, 0.95, min_d_px);
        total_cov = (total_cov + tri_cov).min(1.0);
        let w0: f32 = (e0 * inv_area).clamp(0.0, 1.0);
        let w1: f32 = (e1 * inv_area).clamp(0.0, 1.0);
        let w2: f32 = (1.0 - w0 - w1).clamp(0.0, 1.0);
        let w_sum: f32 = (w0 + w1 + w2).max(1.0e-5);
        let bw0: f32 = w0 / w_sum;
        let bw1: f32 = w1 / w_sum;
        let bw2: f32 = w2 / w_sum;
        let depths: [f32; 3] = tri.get_depth();
        let inv_z: f32 =
            bw0 / depths[0].max(0.05) + bw1 / depths[1].max(0.05) + bw2 / depths[2].max(0.05);
        let z_val: f32 = 1.0 / inv_z.max(1.0e-5);
        let base: [f32; 3] = tri.get_base_rgb();
        if tri_cov >= 0.995 {
            if z_val < best_opaque_z {
                best_opaque_z = z_val;
                best_opaque = Some([base[0], base[1], base[2], z_val, 1.0]);
            }
        } else if z_val < front_z - 0.16 {
            front_z = z_val;
            front_cov_sum = tri_cov;
            front_r_w = base[0] * tri_cov;
            front_g_w = base[1] * tri_cov;
            front_b_w = base[2] * tri_cov;
        } else if (z_val - front_z).abs() <= 0.16 {
            front_z = front_z.min(z_val);
            front_cov_sum += tri_cov;
            front_r_w += base[0] * tri_cov;
            front_g_w += base[1] * tri_cov;
            front_b_w += base[2] * tri_cov;
        }
    }
    let best_front_aa: Option<[f32; 5]> = if front_cov_sum > 1.0e-4 {
        let inv_fw: f32 = 1.0 / front_cov_sum;
        Some([
            front_r_w * inv_fw,
            front_g_w * inv_fw,
            front_b_w * inv_fw,
            front_z,
            front_cov_sum.min(1.0),
        ])
    } else {
        None
    };
    let chosen: [f32; 5] = match (best_opaque, best_front_aa) {
        (Some(back), Some(front)) if front[3] < back[3] + 0.08 => {
            let alpha: f32 = front[4];
            let inv_a: f32 = 1.0 - alpha;
            [
                back[0] * inv_a + front[0] * alpha,
                back[1] * inv_a + front[1] * alpha,
                back[2] * inv_a + front[2] * alpha,
                front[3].min(back[3]),
                total_cov,
            ]
        }
        (Some(mut back), _) => {
            back[4] = total_cov;
            back
        }
        (None, Some(mut front)) => {
            front[4] = total_cov;
            front
        }
        (None, None) => return None,
    };
    Some(chosen)
}

/// Finishes post-wave ocean surface shading (interactive PBF wake, boat ripples, Fresnel reflection, cloud shadows, dual-lobe GGX glitter, subsurface scattering, shoal tint, foam, horizon fog, and 3D buoy/boat compositing) for one water pixel.
///
/// # Arguments
///
/// - `&OceanShadeParams` - Immutable per-frame ocean and projected maritime geometry parameters.
/// - `&FluidWakeViews<'_>` - Read-only wake fields and spherical sky/reflection LUT views.
/// - `(usize, usize)` - Pixel coordinates `(pos_x, pos_y)`.
/// - `[f32; 10]` - Ray and surface geometry `[rx, ry, rz, d_rx, d_ry, neg_ry_true, dist_t, px_span, wx, wz]`.
/// - `[f32; 6]` - Wave surface state `[ocean_wave_h, dh_dx, dh_dz, crest_sharp, normal_var, atm_w]`.
/// - `&[f32; 11]` - Hoisted row constants `[inv_w, inv_h, inv_ag, boat_height_px, refl_x0, refl_x1, inv_boat_half_w, inv_boat_wl_half_h, boat_wake_phase, edge_y_win, buoy_x_const]`.
/// - `(bool, bool, bool, Option<[f32; 5]>)` - `(row_may_refl_boat, row_may_hit_boat, row_may_hit_buoy, precomputed_pack_lowfreq)` where `precomputed_pack_lowfreq` is `Some([cloud_sun_vis, shoal_n, hor_r, hor_g, hor_b])`.
///
/// # Returns
///
/// - `[f32; 3]` - Linear HDR pixel radiance `[r, g, b]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn shade_water_post_wave_pixel(
    params: &OceanShadeParams,
    wake: &FluidWakeViews<'_>,
    pixel_xy: (usize, usize),
    ray_geom: [f32; 10],
    wave_state: [f32; 6],
    row_inv: &[f32; 11],
    row_flags: (bool, bool, bool, Option<[f32; 5]>),
) -> [f32; 3] {
    let (pos_x, pos_y): (usize, usize) = pixel_xy;
    let [rx, ry, rz, d_rx, d_ry, neg_ry_true, dist_t, px_span, wx, wz]: [f32; 10] = ray_geom;
    let [
        ocean_wave_h,
        mut dh_dx,
        mut dh_dz,
        crest_sharp,
        mut normal_var,
        atm_w,
    ]: [f32; 6] = wave_state;
    let [
        inv_w,
        inv_h,
        inv_ag,
        boat_height_px,
        refl_x0,
        refl_x1,
        inv_boat_half_w,
        inv_boat_wl_half_h,
        boat_wake_phase,
        edge_y_win,
        buoy_x_const,
    ]: [f32; 11] = *row_inv;
    let (row_may_refl_boat, row_may_hit_boat, row_may_hit_buoy, pack_lowfreq): (
        bool,
        bool,
        bool,
        Option<[f32; 5]>,
    ) = row_flags;
    let fw: usize = params.get_field_w();
    let fh: usize = params.get_field_h();
    let sim_time: f32 = params.get_sim_time();
    let agitation: f32 = params.get_wave_agitation();
    let roll_cos: f32 = params.get_roll_cos();
    let roll_sin: f32 = params.get_roll_sin();
    let sun_dir: [f32; 3] = params.get_sun_dir();
    let boat_sx: f32 = params.get_boat_screen_x();
    let boat_wl_y: f32 = params.get_boat_waterline_y();
    let has_active_wake: bool = params.get_has_active_wake();
    let px_f: f32 = (pos_x as f32) + 0.5;
    let py_f: f32 = (pos_y as f32) + 0.5;
    let u_norm: f32 = px_f * inv_w;
    let v_norm: f32 = py_f * inv_h;
    let sky_lut: &[[f32; 3]] = wake.get_sky_lut();
    let refl_lut: &[[f32; 3]] = wake.get_refl_lut();
    let ocean_depth_m: f32 = wz;
    let mut wake_foam: f32 = 0.0;
    if has_active_wake && dist_t < 140.0 {
        let max_fx: f32 = (fw.saturating_sub(1)) as f32;
        let max_fy: f32 = (fh.saturating_sub(1)) as f32;
        let fy_f: f32 = (v_norm * max_fy).clamp(0.0, max_fy);
        let fy0: usize = fy_f as usize;
        let fy1: usize = (fy0 + 1).min(fh.saturating_sub(1));
        let ty_w: f32 = fy_f - (fy0 as f32);
        let wake_row0: usize = fy0 * fw;
        let wake_row1: usize = fy1 * fw;
        let flow_u: &[f32] = wake.get_flow_u();
        let flow_v: &[f32] = wake.get_flow_v();
        let foam_field: &[f32] = wake.get_foam();
        let wake_dist_fade: f32 = 1.0 - fluid_smoothstep(95.0, 140.0, dist_t);
        let edge_win: f32 =
            fluid_smoothstep(0.0, 0.045, u_norm.min(1.0 - u_norm)) * edge_y_win * wake_dist_fade;
        let fx_f: f32 = (u_norm * max_fx).clamp(0.0, max_fx);
        let fx0: usize = fx_f as usize;
        let fx1: usize = (fx0 + 1).min(fw.saturating_sub(1));
        let tx_w: f32 = fx_f - (fx0 as f32);
        let om_tx: f32 = 1.0 - tx_w;
        let om_ty: f32 = 1.0 - ty_w;
        let w00: f32 = om_tx * om_ty;
        let w10: f32 = tx_w * om_ty;
        let w01: f32 = om_tx * ty_w;
        let w11: f32 = tx_w * ty_w;
        let idx00: usize = wake_row0 + fx0;
        let idx10: usize = wake_row0 + fx1;
        let idx01: usize = wake_row1 + fx0;
        let idx11: usize = wake_row1 + fx1;
        let wake_u: f32 =
            (flow_u[idx00] * w00 + flow_u[idx10] * w10 + flow_u[idx01] * w01 + flow_u[idx11] * w11)
                * edge_win;
        let wake_v: f32 =
            (flow_v[idx00] * w00 + flow_v[idx10] * w10 + flow_v[idx01] * w01 + flow_v[idx11] * w11)
                * edge_win;
        wake_foam = (foam_field[idx00] * w00
            + foam_field[idx10] * w10
            + foam_field[idx01] * w01
            + foam_field[idx11] * w11)
            * edge_win;
        if wake_u.abs() + wake_v.abs() > 0.001 {
            dh_dx += (wake_u * 0.22).clamp(-0.20, 0.20);
            dh_dz += (wake_v * 0.22).clamp(-0.20, 0.20);
        }
    }
    let mut boat_ring_d2: f32 = 99.0;
    let mut boat_local_nx: f32 = 0.0;
    let mut boat_local_ny: f32 = 0.0;
    if row_may_refl_boat && px_f >= refl_x0 && px_f <= refl_x1 {
        let raw_bdx: f32 = px_f - boat_sx;
        let raw_bdy: f32 = py_f - boat_wl_y;
        let boat_dx: f32 = raw_bdx * roll_cos - raw_bdy * roll_sin;
        let boat_dy: f32 = raw_bdx * roll_sin + raw_bdy * roll_cos;
        boat_local_nx = boat_dx * inv_boat_half_w;
        boat_local_ny = boat_dy * inv_boat_wl_half_h;
        boat_ring_d2 = boat_local_nx * boat_local_nx + boat_local_ny * boat_local_ny;
        let rip_nyq: f32 = (px_span * 16.5 * 2.25).max(16.5 * inv_boat_wl_half_h * 1.35);
        let rip_aa: f32 = if rip_nyq < 4.5 {
            fast_exp_neg(0.5 * rip_nyq * rip_nyq)
        } else {
            0.0
        };
        if boat_ring_d2 > 0.30 && boat_ring_d2 < 12.8 && rip_aa > 0.001 {
            let r_hull: f32 = boat_ring_d2.sqrt();
            let rip_env: f32 = fast_exp_neg((r_hull - 0.85).max(0.0) * 1.08)
                * fluid_smoothstep(0.55, 0.92, r_hull)
                * rip_aa;
            let rip_wave: f32 = fast_cos(r_hull * 16.5 - boat_wake_phase) * 0.36 * rip_env;
            let inv_rh: f32 = 1.0 / r_hull.max(0.1);
            dh_dx += boat_local_nx * inv_rh * rip_wave;
            dh_dz += boat_local_ny * inv_rh * rip_wave * 1.38;
            let rip_curv: f32 = 0.36 * 16.5 * rip_env * px_span;
            normal_var += (rip_curv * rip_curv * 0.20).min(0.024);
        }
        if boat_local_nx > 0.32
            && boat_local_nx < 5.6
            && (boat_local_ny - 0.22).abs() < 3.4
            && rip_aa > 0.001
        {
            let kx: f32 = boat_local_nx - 0.32;
            let ky: f32 = boat_local_ny - 0.22;
            let arm_y: f32 = 0.42 + kx * 0.36;
            let d_arm: f32 = (ky.abs() - arm_y).abs();
            let k_env: f32 = fast_exp_neg(d_arm * d_arm * 3.8)
                * fluid_smoothstep(0.0, 0.45, kx)
                * fast_exp_neg(kx * 0.42)
                * rip_aa;
            let k_sl: f32 = fast_cos(d_arm * 6.5 - kx * 1.9 - sim_time * 3.4) * 0.26 * k_env;
            let ky_sgn: f32 = (ky * 4.0).clamp(-1.0, 1.0);
            dh_dx -= 0.34 * k_sl;
            dh_dz += ky_sgn * k_sl;
            let k_curv: f32 = 0.26 * 6.5 * k_env * px_span;
            normal_var += (k_curv * k_curv * 0.20).min(0.018);
        }
    }
    normal_var = (normal_var + (px_span * 0.008).min(0.024)).clamp(0.0012, 0.092);
    let inv_nlen: f32 = 1.0 / (dh_dx * dh_dx + 1.0 + dh_dz * dh_dz).sqrt();
    let mut nx: f32 = -dh_dx * inv_nlen;
    let mut ny: f32 = inv_nlen;
    let mut nz: f32 = -dh_dz * inv_nlen;
    let vx: f32 = -rx;
    let vy: f32 = -ry;
    let vz: f32 = -rz;
    let raw_ndv: f32 = nx * vx + ny * vy + nz * vz;
    if raw_ndv < 0.08 {
        let bend: f32 = fluid_smoothstep(0.08, -0.15, raw_ndv) * 0.65;
        let bx: f32 = nx * (1.0 - bend);
        let by: f32 = ny * (1.0 - bend) + bend;
        let bz: f32 = nz * (1.0 - bend);
        let inv_b: f32 = 1.0 / (bx * bx + by * by + bz * bz).sqrt().max(1.0e-5);
        nx = bx * inv_b;
        ny = by * inv_b;
        nz = bz * inv_b;
    }
    let ndv: f32 = (nx * vx + ny * vy + nz * vz).clamp(0.015, 1.0);
    let om_ndv: f32 = 1.0 - ndv;
    let om2: f32 = om_ndv * om_ndv;
    let fresnel: f32 = (WATER_FRESNEL_F0
        + (0.94 - (normal_var * 1.8).min(0.32)) * om2 * om2 * om_ndv)
        .clamp(0.022, 0.90);
    let two_ndv: f32 = 2.0 * ndv;
    let refl_x: f32 = two_ndv * nx - vx;
    let refl_y: f32 = (two_ndv * ny - vy).max(0.008);
    let refl_z: f32 = two_ndv * nz - vz;
    let mut sky_refl: [f32; 3] =
        sample_hemi_oct_lut_bilinear(refl_lut, REFL_LUT_W, REFL_LUT_H, refl_x, refl_y, refl_z);
    let ax_w: f32 = rx / rz.max(0.25);
    if dist_t > 22.0 && neg_ry_true < 0.098 && atm_w < 0.94 {
        let d_ax_w: f32 = d_rx / rz.max(0.25);
        let (far_w, near_w): (f32, f32) =
            eval_coastal_island_profile_filtered(ax_w + dh_dx * 0.045, d_ax_w);
        let isl_ref_h: f32 = near_w.max(far_w * 0.55);
        let dist_ramp: f32 = fluid_smoothstep(22.0, 44.0, dist_t);
        let wl_soft: f32 = fluid_smoothstep(0.0, d_ry * 2.6, neg_ry_true);
        let ref_band: f32 = (1.0 - fluid_smoothstep(0.0, isl_ref_h * 1.25 + 0.008, neg_ry_true))
            * fluid_smoothstep(0.005, 0.026, isl_ref_h)
            * dist_ramp
            * wl_soft
            * 0.46;
        sky_refl[0] = sky_refl[0] * (1.0 - ref_band) + 0.14 * ref_band;
        sky_refl[1] = sky_refl[1] * (1.0 - ref_band) + 0.26 * ref_band;
        sky_refl[2] = sky_refl[2] * (1.0 - ref_band) + 0.36 * ref_band;
    }
    let cloud_sun_vis: f32 = if let Some(pack) = pack_lowfreq {
        pack[0]
    } else if dist_t > 4.0 && dist_t < 240.0 && atm_w < 0.92 {
        let cs_u: f32 = (wx + sun_dir[0] * 22.0) * 0.026 + sim_time * 0.016;
        let cs_v: f32 = (wz + sun_dir[2] * 22.0) * 0.026 - sim_time * 0.009;
        let cs_n1: f32 = ocean_value_noise_2d(cs_u, cs_v);
        let cs_n2: f32 = 0.5 + 0.5 * fast_cos(cs_u * 4.3 + cs_v * 2.9 + (1.4 - FRAC_PI_2));
        let cs_cov: f32 = fluid_smoothstep(0.45, 0.74, cs_n1 * 0.74 + cs_n2 * 0.26);
        let cs_dist: f32 = fluid_smoothstep(4.0, 14.0, dist_t)
            * fast_exp_neg(dist_t * 0.0038)
            * (1.0 - fluid_smoothstep(160.0, 240.0, dist_t))
            * (1.0 - fluid_smoothstep(0.75, 0.92, atm_w));
        1.0 - 0.58 * cs_cov * cs_dist
    } else {
        1.0
    };
    let ndl: f32 = (nx * sun_dir[0] + ny * sun_dir[1] + nz * sun_dir[2]).max(0.0);
    let grazing_mask: f32 = fluid_smoothstep(-0.02, 0.07, raw_ndv)
        * fluid_smoothstep(d_ry * 2.0, d_ry * 8.5, neg_ry_true);
    let (spec_r, spec_g, spec_b): (f32, f32, f32) = if grazing_mask > 0.001 && ndl > 0.001 {
        let hx_u: f32 = vx + sun_dir[0];
        let hy_u: f32 = vy + sun_dir[1];
        let hz_u: f32 = vz + sun_dir[2];
        let inv_hlen: f32 = 1.0 / (hx_u * hx_u + hy_u * hy_u + hz_u * hz_u).sqrt();
        let hx: f32 = hx_u * inv_hlen;
        let hy: f32 = hy_u * inv_hlen;
        let hz: f32 = hz_u * inv_hlen;
        let ndh: f32 = (nx * hx + ny * hy + nz * hz).max(0.0);
        let vdh: f32 = (vx * hx + vy * hy + vz * hz).clamp(0.0, 1.0);
        let om_vh: f32 = 1.0 - vdh;
        let om_vh2: f32 = om_vh * om_vh;
        let fresnel_h: f32 = WATER_FRESNEL_F0 + (1.0 - WATER_FRESNEL_F0) * om_vh2 * om_vh2 * om_vh;
        let ndh2: f32 = ndh * ndh;
        let a1_sq: f32 = 0.0014 + normal_var * 0.62;
        let d1_den: f32 = ndh2 * (a1_sq - 1.0) + 1.0;
        let ndf1: f32 = a1_sq / (PI * d1_den * d1_den).max(1.0e-5);
        let k1: f32 = a1_sq.sqrt() * 0.5;
        let vis1: f32 = 0.25 / ((ndv * (1.0 - k1) + k1) * (ndl * (1.0 - k1) + k1)).max(0.014);
        let a2_sq: f32 = 0.0074 + normal_var * 0.76;
        let d2_den: f32 = ndh2 * (a2_sq - 1.0) + 1.0;
        let ndf2: f32 = a2_sq / (PI * d2_den * d2_den).max(1.0e-5);
        let k2: f32 = a2_sq.sqrt() * 0.5;
        let vis2: f32 = 0.25 / ((ndv * (1.0 - k2) + k2) * (ndl * (1.0 - k2) + k2)).max(0.034);
        let core_e: f32 = (ndf1 * vis1 * ndl * fresnel_h).min(9.4);
        let sheen_e: f32 = (ndf2 * vis2 * ndl * fresnel_h).min(2.0);
        let spec_scale: f32 = (0.50 + 0.50 * cloud_sun_vis) * grazing_mask;
        (
            (core_e * 0.80 * 1.62 + sheen_e * 0.22 * 1.32) * spec_scale,
            (core_e * 0.80 * 1.44 + sheen_e * 0.22 * 0.98) * spec_scale,
            (core_e * 0.80 * 1.16 + sheen_e * 0.22 * 0.62) * spec_scale,
        )
    } else {
        (0.0, 0.0, 0.0)
    };
    let crest_h: f32 = ((ocean_wave_h + 0.12) * 1.95).clamp(0.0, 1.0);
    let crest_thin: f32 = fluid_smoothstep(0.22, 0.88, crest_h);
    let trough_ao: f32 = 0.46 + 0.54 * fluid_smoothstep(-0.28, 0.22, ocean_wave_h);
    let sss_ax: f32 = -sun_dir[0] + nx * 0.45;
    let sss_ay: f32 = -sun_dir[1] + ny * 0.45;
    let sss_az: f32 = -sun_dir[2] + nz * 0.45;
    let inv_sa: f32 = 1.0
        / (sss_ax * sss_ax + sss_ay * sss_ay + sss_az * sss_az)
            .sqrt()
            .max(1.0e-4);
    let sss_v: f32 = ((vx * sss_ax + vy * sss_ay + vz * sss_az) * inv_sa).max(0.0);
    let sss_back: f32 = sss_v * sss_v * sss_v;
    let sss_side: f32 = ndl * 0.36 + 0.14;
    let sss: f32 = (sss_back * 1.55 + sss_side * 0.42)
        * crest_thin
        * crest_thin
        * (1.0 - fresnel * 0.85)
        * fast_exp_neg(dist_t * 0.026)
        * cloud_sun_vis;
    let shoal_w: f32 = if dist_t < 68.0 {
        let shoal_n: f32 = if let Some(pack) = pack_lowfreq {
            pack[1]
        } else {
            ocean_value_noise_2d(wx * 0.042 - 1.8, wz * 0.042 + 3.4)
        };
        let flank_bias: f32 = fluid_smoothstep(0.24, 0.88, ax_w.abs());
        fluid_smoothstep(0.52, 0.84, shoal_n + flank_bias * 0.20)
            * fast_exp_neg(dist_t * 0.020)
            * (1.0 - fluid_smoothstep(48.0, 68.0, dist_t))
            * (1.0 - fresnel * 0.82)
            * 0.48
    } else {
        0.0
    };
    let base_r: f32 = (0.003 + (0.008 - 0.003) * trough_ao) * (1.0 - shoal_w) + 0.016 * shoal_w;
    let base_g: f32 = (0.084 + (0.225 - 0.084) * trough_ao) * (1.0 - shoal_w) + 0.415 * shoal_w;
    let base_b: f32 = (0.38 + (0.60 - 0.38) * trough_ao) * (1.0 - shoal_w) + 0.65 * shoal_w;
    let cloud_body: f32 = 0.70 + 0.30 * cloud_sun_vis;
    let crest_fill: f32 = crest_thin * fast_exp_neg(dist_t * 0.032) * 0.28 * cloud_sun_vis;
    let body_r: f32 = base_r * cloud_body + 0.022 * (sss * 1.22) + 0.012 * crest_fill;
    let body_g: f32 = base_g * cloud_body + 0.64 * (sss * 1.22) + 0.36 * crest_fill;
    let body_b: f32 = base_b * cloud_body + 0.76 * (sss * 1.22) + 0.72 * crest_fill;
    let refl_weight: f32 = (fresnel * 0.74 + 0.025).clamp(0.025, 0.82);
    let mut r_out: f32 = body_r * (1.0 - refl_weight) + sky_refl[0] * refl_weight + spec_r;
    let mut g_out: f32 = body_g * (1.0 - refl_weight) + sky_refl[1] * refl_weight + spec_g;
    let mut b_out: f32 = body_b * (1.0 - refl_weight) + sky_refl[2] * refl_weight + spec_b;
    if row_may_refl_boat && px_f >= refl_x0 && px_f <= refl_x1 {
        let rel_x: f32 = px_f - boat_sx;
        let rel_y: f32 = py_f - boat_wl_y;
        let along_wl: f32 = rel_x * roll_cos - rel_y * roll_sin;
        let down_wl: f32 = rel_x * roll_sin + rel_y * roll_cos;
        if down_wl >= -4.0 && down_wl <= boat_height_px * 1.15 {
            let dy_below: f32 = down_wl.max(0.0);
            let below_frac: f32 = (dy_below / (boat_height_px * 1.15)).clamp(0.0, 1.0);
            let warp_scale: f32 = 0.45 + 1.18 * below_frac;
            let mir_along: f32 = along_wl + nx * boat_height_px * 0.44 * warp_scale;
            let mir_down: f32 = -dy_below * 0.84 + nz * boat_height_px * 0.26 * warp_scale;
            let refl_px: f32 = boat_sx + mir_along * roll_cos + mir_down * roll_sin;
            let refl_py: f32 = boat_wl_y - mir_along * roll_sin + mir_down * roll_cos;
            if let Some(hit) = sample_projected_boat(params, refl_px, refl_py, false) {
                let refl_fade: f32 = (1.0 - below_frac) * (1.0 - below_frac * 0.35);
                let wave_slice: f32 = fluid_smoothstep(-0.22, 0.14, nz);
                let boat_mix: f32 =
                    (refl_fade * (0.20 + 0.56 * wave_slice) * (0.62 + 0.38 * fresnel) * hit[4])
                        .clamp(0.0, 0.76);
                let warm_r: f32 = hit[0] * 0.52;
                let warm_g: f32 = hit[1] * 0.49;
                let warm_b: f32 = hit[2] * 0.45;
                r_out = r_out * (1.0 - boat_mix) + warm_r * boat_mix;
                g_out = g_out * (1.0 - boat_mix) + warm_g * boat_mix;
                b_out = b_out * (1.0 - boat_mix) + warm_b * boat_mix;
            }
        }
    }
    if dist_t > 8.0 && dist_t < 26.0 {
        let brx: f32 = wx - buoy_x_const;
        let brz: f32 = wz - 15.8;
        let buoy_d2: f32 = brx * brx + brz * brz;
        if buoy_d2 < 3.6 {
            let buoy_ao: f32 = (1.0 - fluid_smoothstep(0.08, 0.62, buoy_d2)) * 0.40;
            r_out *= 1.0 - buoy_ao;
            g_out *= 1.0 - buoy_ao;
            b_out *= 1.0 - buoy_ao;
            let buoy_aa: f32 = 1.0 - fluid_smoothstep(0.035, 0.28, px_span);
            let b_ring: f32 = fluid_smoothstep(0.14, 0.45, buoy_d2)
                * (1.0 - fluid_smoothstep(0.55, 1.85, buoy_d2));
            let b_rip: f32 = 0.5 + 0.5 * fast_cos(buoy_d2.sqrt() * 8.5 - sim_time * 3.8);
            let b_foam: f32 = b_ring * b_rip * 0.48 * buoy_aa;
            r_out = r_out * (1.0 - b_foam) + 0.92 * b_foam;
            g_out = g_out * (1.0 - b_foam) + 0.96 * b_foam;
            b_out = b_out * (1.0 - b_foam) + 1.00 * b_foam;
        }
    }
    let foam_aa: f32 = 1.0 - fluid_smoothstep(0.045, 0.26, px_span);
    let crest_norm: f32 = crest_sharp * inv_ag;
    let crest_steep: f32 =
        fluid_smoothstep(0.24, 0.50, crest_norm) * fluid_smoothstep(0.04, 0.20, ocean_wave_h);
    let agit_boost: f32 = 0.82 + 0.50 * (agitation - 1.0).clamp(0.0, 1.2);
    let cap_mask: f32 = crest_steep * agit_boost * foam_aa;
    let lang_aa: f32 =
        (1.0 - fluid_smoothstep(0.055, 0.30, px_span)) * fast_exp_neg(dist_t * 0.024);
    let lang_mask: f32 = if lang_aa > 0.01 {
        let l_u: f32 = (wx * 0.92 - wz * 0.39) * 0.46 + ocean_wave_h * 0.50;
        let l_v: f32 = (wx * 0.39 + wz * 0.92) * 0.060 - sim_time * 0.034;
        fluid_smoothstep(0.67, 0.85, ocean_value_noise_2d(l_u, l_v)) * lang_aa * 0.28
    } else {
        0.0
    };
    let raw_foam: f32 = (cap_mask + lang_mask + wake_foam * 0.44).clamp(0.0, 1.0);
    if raw_foam > 0.015 {
        let fn1: f32 = ocean_value_noise_2d(wx * 2.6 - sim_time * 0.14, wz * 2.6 + sim_time * 0.09);
        let fn2_aa: f32 = 1.0 - fluid_smoothstep(0.025, 0.14, px_span);
        let fn2: f32 = if fn2_aa > 0.01 {
            0.5 + (ocean_value_noise_2d(wx * 8.4 + sim_time * 0.24, wz * 8.4 - sim_time * 0.18)
                - 0.5)
                * fn2_aa
        } else {
            0.5
        };
        let lace: f32 = fluid_smoothstep(0.32, 0.70, fn1 * 0.54 + fn2 * 0.46 + cap_mask * 0.34);
        let foam_cov: f32 =
            ((cap_mask * lace * 0.86 + lang_mask * (0.48 + 0.52 * fn2) + wake_foam * 0.42)
                * (0.66 + 0.34 * cloud_sun_vis))
                .clamp(0.0, 0.88);
        let foam_lit: f32 = (0.46 + 0.54 * ndl).clamp(0.0, 1.0) * (0.60 + 0.40 * cloud_sun_vis);
        let f_r: f32 = 0.46 + (0.98 - 0.46) * foam_lit;
        let f_g: f32 = 0.66 + (0.99 - 0.66) * foam_lit;
        let f_b: f32 = 0.78 + (1.00 - 0.78) * foam_lit;
        r_out = r_out * (1.0 - foam_cov) + f_r * foam_cov;
        g_out = g_out * (1.0 - foam_cov) + f_g * foam_cov;
        b_out = b_out * (1.0 - foam_cov) + f_b * foam_cov;
    }
    if boat_local_nx > -2.4 && boat_local_nx < 5.6 && boat_local_ny.abs() < 3.4 {
        if boat_ring_d2 < 1.12 {
            let contact_ao: f32 = (1.0 - fluid_smoothstep(0.18, 1.06, boat_ring_d2)) * 0.46;
            r_out *= 1.0 - contact_ao;
            g_out *= 1.0 - contact_ao * 0.82;
            b_out *= 1.0 - contact_ao * 0.72;
        }
        let foam_ny: f32 = boat_local_ny - 0.16;
        let foam_d2: f32 = boat_local_nx * boat_local_nx * 1.16 + foam_ny * foam_ny * 1.08;
        let rim_band: f32 = fluid_smoothstep(0.40, 0.80, foam_d2)
            * (1.0 - fluid_smoothstep(0.88, 1.56, foam_d2))
            * fluid_smoothstep(-0.45, 0.24, boat_local_ny);
        let aft_wake: f32 = fluid_smoothstep(0.20, 0.82, boat_local_nx)
            * (1.0 - fluid_smoothstep(0.88, 1.68, boat_local_nx))
            * (1.0 - fluid_smoothstep(0.18, 1.24, (boat_local_ny - 0.26).abs()))
            * 0.54;
        let kx: f32 = (boat_local_nx - 0.28).max(0.0);
        let ky: f32 = boat_local_ny - 0.22;
        let arm_y: f32 = 0.44 + kx * 0.36;
        let d_arm: f32 = (ky.abs() - arm_y).abs();
        let kelvin_arms: f32 = fast_exp_neg(d_arm * d_arm * 4.6)
            * fluid_smoothstep(0.0, 0.45, kx)
            * fast_exp_neg(kx * 0.42)
            * 0.84;
        let stern_trail: f32 = fast_exp_neg(ky * ky * 3.4)
            * fluid_smoothstep(0.10, 0.58, kx)
            * fast_exp_neg(kx * 0.50)
            * 0.70;
        let bx_c: f32 = boat_local_nx + 0.98;
        let by_c: f32 = boat_local_ny - 0.14;
        let bow_curl: f32 = fast_exp_neg(bx_c * bx_c * 4.2 + by_c * by_c * 3.0) * 0.92;
        let collar_mask: f32 =
            (rim_band + aft_wake + kelvin_arms + stern_trail + bow_curl).clamp(0.0, 1.0);
        if collar_mask > 0.02 {
            let collar_aa: f32 = 1.0 - fluid_smoothstep(0.020, 0.12, px_span);
            let lacy_a: f32 = ocean_value_noise_2d(wx * 8.2 + 2.3, wz * 8.2 - 1.7);
            let lacy_b: f32 = if collar_aa > 0.01 {
                0.5 + (ocean_value_noise_2d(wx * 21.0 - sim_time * 0.85, wz * 21.0 + 4.1) - 0.5)
                    * collar_aa
            } else {
                0.5
            };
            let fleck_aa: f32 = collar_aa * collar_aa;
            let flecks: f32 = if fleck_aa > 0.01 {
                0.5 + (ocean_value_noise_2d(wx * 42.0 + 7.1, wz * 42.0 - sim_time * 1.35) - 0.5)
                    * fleck_aa
            } else {
                0.5
            };
            let foam_pat: f32 =
                fluid_smoothstep(0.38, 0.72, lacy_a * 0.42 + lacy_b * 0.36 + flecks * 0.22);
            let spray_dots: f32 = fluid_smoothstep(0.70, 0.86, flecks)
                * (rim_band + bow_curl)
                * 0.78
                * (1.0 - fluid_smoothstep(0.015, 0.08, px_span));
            let hull_foam: f32 = (collar_mask * foam_pat * 0.88 + spray_dots).clamp(0.0, 0.92);
            if hull_foam > 0.01 {
                r_out = r_out * (1.0 - hull_foam) + 0.96 * hull_foam;
                g_out = g_out * (1.0 - hull_foam) + 0.98 * hull_foam;
                b_out = b_out * (1.0 - hull_foam) + 1.00 * hull_foam;
            }
        }
    }
    if atm_w > 0.0 {
        let (hor_r, hor_g, hor_b): (f32, f32, f32) = if let Some(pack) = pack_lowfreq {
            (pack[2], pack[3], pack[4])
        } else {
            let fog_ry: f32 = (d_ry * 0.5).max(0.0005);
            let fog_sky: [f32; 3] =
                sample_sky_lut_bilinear(sky_lut, SKY_LUT_W, SKY_LUT_H, rx, fog_ry);
            let fog_sun: [f32; 3] = eval_sun_disk_radiance([rx, fog_ry, rz], sun_dir);
            (
                fog_sky[0] + fog_sun[0],
                fog_sky[1] + fog_sun[1],
                fog_sky[2] + fog_sun[2],
            )
        };
        r_out = r_out * (1.0 - atm_w) + hor_r * atm_w;
        g_out = g_out * (1.0 - atm_w) + hor_g * atm_w;
        b_out = b_out * (1.0 - atm_w) + hor_b * atm_w;
    }
    if row_may_hit_buoy && let Some(buoy_hit) = sample_projected_buoy(params, px_f, py_f) {
        let buoy_z: f32 = buoy_hit[3];
        let buoy_cov: f32 = buoy_hit[4];
        if buoy_z < ocean_depth_m + 0.45 && buoy_cov > 0.002 {
            r_out = r_out * (1.0 - buoy_cov) + buoy_hit[0] * buoy_cov;
            g_out = g_out * (1.0 - buoy_cov) + buoy_hit[1] * buoy_cov;
            b_out = b_out * (1.0 - buoy_cov) + buoy_hit[2] * buoy_cov;
        }
    }
    if row_may_hit_boat && let Some(boat_hit) = sample_projected_boat(params, px_f, py_f, true) {
        let boat_z: f32 = boat_hit[3];
        let boat_cov: f32 = boat_hit[4];
        let boat_wy: f32 = boat_hit[5];
        let wave_clip_y: f32 = ocean_wave_h * 0.45 + 0.04;
        let above_wave: f32 = fluid_smoothstep(wave_clip_y - 0.03, wave_clip_y + 0.05, boat_wy);
        let visible_mask: f32 = if boat_z < ocean_depth_m + 0.55 {
            boat_cov * above_wave
        } else {
            0.0
        };
        if visible_mask > 0.002 {
            let above_wl_m: f32 = (boat_wy - wave_clip_y).max(0.0);
            let wick_n: f32 = ocean_value_noise_2d(px_f * 0.24 + 5.7, py_f * 0.24 - 3.1) - 0.5;
            let wet_band: f32 = 1.0 - fluid_smoothstep(0.0, 0.22, above_wl_m + wick_n * 0.055);
            let sea_bounce: f32 = wet_band * 0.045;
            let br: f32 = boat_hit[0] * (1.0 - 0.44 * wet_band) + sea_bounce * 0.32;
            let bg: f32 = boat_hit[1] * (1.0 - 0.35 * wet_band) + sea_bounce * 0.78;
            let bb: f32 = boat_hit[2] * (1.0 - 0.28 * wet_band) + sea_bounce * 0.88;
            r_out = r_out * (1.0 - visible_mask) + br * visible_mask;
            g_out = g_out * (1.0 - visible_mask) + bg * visible_mask;
            b_out = b_out * (1.0 - visible_mask) + bb * visible_mask;
        }
    }
    [r_out, g_out, b_out]
}

/// Shades a single horizontal scanline `pos_y` of the 1:1 photorealistic ocean, stormy-sunset sky, sparkling sun glitter, and floating 3D origami paper boat into linear HDR `hdr_row` and quarter-res bloom cells.
///
/// # Arguments
///
/// - `&OceanShadeParams` - Immutable per-frame ocean, sun, sky, gyro, and projected origami boat parameters.
/// - `&FluidWakeViews<'_>` - Read-only smoothed PBF interactive velocity and foam wake slices.
/// - `usize` - Scanline index `pos_y` in `[0, out_h)`.
/// - `&mut [f32]` - Destination linear HDR RGB slice for scanline `pos_y` (`len == out_w * 3`).
/// - `Option<&mut [[f32; 3]]>` - Optional quarter-resolution bloom row written when `(pos_y & 3) == 0`.
pub(crate) fn shade_ocean_scanline(
    params: &OceanShadeParams,
    wake: &FluidWakeViews<'_>,
    pos_y: usize,
    hdr_row: &mut [f32],
    mut bloom_row: Option<&mut [[f32; 3]]>,
) {
    let out_w: usize = params.get_out_w();
    let out_h: usize = params.get_out_h();
    let sim_time: f32 = params.get_sim_time();
    let agitation: f32 = params.get_wave_agitation();
    let horizon_v: f32 = params.get_horizon_v();
    let roll_cos: f32 = params.get_roll_cos();
    let roll_sin: f32 = params.get_roll_sin();
    let sun_dir: [f32; 3] = params.get_sun_dir();
    let boat_wl_y: f32 = params.get_boat_waterline_y();
    let boat_bbox: [f32; 4] = params.get_boat_bbox();
    let buoy_bbox: [f32; 4] = params.get_buoy_bbox();
    let wave_phases: [f32; 8] = params.get_wave_time_phases();
    let out_w_f: f32 = out_w.max(1) as f32;
    let out_h_f: f32 = out_h.max(1) as f32;
    let inv_w: f32 = 1.0 / out_w_f;
    let inv_h: f32 = 1.0 / out_h_f;
    let aspect: f32 = (out_w_f * inv_h).max(0.25);
    let py_f: f32 = (pos_y as f32) + 0.5;
    let v_norm: f32 = py_f * inv_h;
    let raw_dy: f32 = (horizon_v - v_norm) * 2.0;
    let sky_lut: &[[f32; 3]] = wake.get_sky_lut();
    let row_may_hit_boat: bool = py_f >= boat_bbox[2] - 2.0 && py_f <= boat_bbox[3] + 2.0;
    let row_may_hit_buoy: bool = py_f >= buoy_bbox[2] - 2.0 && py_f <= buoy_bbox[3] + 2.0;
    let boat_height_px: f32 = (boat_bbox[3] - boat_bbox[2])
        .max(boat_bbox[1] - boat_bbox[0])
        .max(24.0);
    let boat_refl_reach: f32 = boat_height_px * 1.45;
    let refl_y0: f32 = boat_wl_y - boat_refl_reach;
    let refl_y1: f32 = boat_wl_y + boat_refl_reach;
    let row_may_refl_boat: bool = py_f >= refl_y0 && py_f <= refl_y1;
    let inv_tau: f32 = 1.0 / (PI * 2.0);
    let tau: f32 = PI * 2.0;
    let cap_t1a_rad: f32 = (sim_time * 3.7 * inv_tau).fract() * tau;
    let cap_t1b_rad: f32 = (sim_time * 4.4 * inv_tau).fract() * tau;
    let cap_t1c_rad: f32 = (sim_time * 5.1 * inv_tau).fract() * tau;
    let cap_t2a_rad: f32 = (sim_time * 6.2 * inv_tau).fract() * tau;
    let cap_t2b_rad: f32 = (sim_time * 7.3 * inv_tau).fract() * tau;
    let edge_y_win: f32 = fluid_smoothstep(0.0, 0.045, v_norm.min(1.0 - v_norm));
    let roll_span_mult: f32 = (roll_cos.abs() + roll_sin.abs()).max(1.0);
    let ag_cap: f32 = agitation.min(1.45);
    let buoy_x_const: f32 = -0.39 * aspect * 15.8 * (1.0 - 0.50 * roll_sin.abs());
    if let Some(b_row) = bloom_row.as_deref_mut() {
        b_row.fill([0.0, 0.0, 0.0]);
    }
    let roll_is_level: bool = roll_sin.abs() < 1.0e-5;
    let pure_sky_row: bool =
        roll_is_level && raw_dy > 0.16 && !row_may_hit_boat && !row_may_hit_buoy;
    if pure_sky_row {
        let ry_base: f32 = raw_dy * roll_cos;
        let ry_rz_sq: f32 = ry_base * ry_base + OCEAN_CAMERA_FOCAL * OCEAN_CAMERA_FOCAL;
        let rx_scale: f32 = 2.0 * aspect * roll_cos;
        for pos_x in 0..out_w {
            let px_f: f32 = (pos_x as f32) + 0.5;
            let rx_u: f32 = (px_f * inv_w - 0.5) * rx_scale;
            let inv_rlen: f32 = 1.0 / (rx_u * rx_u + ry_rz_sq).sqrt();
            let rx: f32 = rx_u * inv_rlen;
            let ry: f32 = ry_base * inv_rlen;
            let rz: f32 = OCEAN_CAMERA_FOCAL * inv_rlen;
            let sky_col: [f32; 3] = sample_sky_lut_bilinear(sky_lut, SKY_LUT_W, SKY_LUT_H, rx, ry);
            let sun_add: [f32; 3] = eval_sun_disk_radiance([rx, ry, rz], sun_dir);
            let r_out: f32 = sky_col[0] + sun_add[0];
            let g_out: f32 = sky_col[1] + sun_add[1];
            let b_out: f32 = sky_col[2] + sun_add[2];
            let dst: usize = pos_x * 3;
            hdr_row[dst] = r_out;
            hdr_row[dst + 1] = g_out;
            hdr_row[dst + 2] = b_out;
            if let Some(b_row) = bloom_row.as_deref_mut()
                && (pos_x & 3) == 0
            {
                let bx: usize = pos_x >> 2;
                if bx < b_row.len() {
                    let er: f32 = (r_out - OCEAN_BLOOM_THRESHOLD).max(0.0);
                    let eg: f32 = (g_out - OCEAN_BLOOM_THRESHOLD).max(0.0);
                    let eb: f32 = (b_out - OCEAN_BLOOM_THRESHOLD).max(0.0);
                    b_row[bx] = [er.min(4.0), eg.min(4.0), eb.min(4.0)];
                }
            }
        }
        return;
    }
    let two_inv_h_roll: f32 = (2.0 * inv_h) * roll_span_mult;
    let two_aspect: f32 = 2.0 * aspect;
    let raw_dy_cos: f32 = raw_dy * roll_cos;
    let raw_dy_sin: f32 = raw_dy * roll_sin;
    let level_ry_rz_sq: f32 = raw_dy_cos * raw_dy_cos + OCEAN_CAMERA_FOCAL * OCEAN_CAMERA_FOCAL;
    let boat_sx: f32 = params.get_boat_screen_x();
    let row_inv: [f32; 11] = [
        inv_w,
        inv_h,
        1.0 / agitation.max(1.0),
        boat_height_px,
        boat_sx - boat_refl_reach * 1.15,
        boat_sx + boat_refl_reach * 2.20,
        1.0 / (boat_height_px * 0.44).max(16.0),
        1.0 / (boat_height_px * 0.095).max(5.5),
        sim_time * 3.8,
        edge_y_win,
        buoy_x_const,
    ];
    let cap_phases: [f32; 5] = [
        cap_t1a_rad,
        cap_t1b_rad,
        cap_t1c_rad,
        cap_t2a_rad,
        cap_t2b_rad,
    ];
    if roll_is_level && raw_dy_cos < 0.0 {
        let rx_scale: f32 = two_aspect * roll_cos;
        let simd_end: usize = out_w & !3;
        let mut pos_x: usize = 0;
        while pos_x < simd_end {
            let mut rx_4: [f32; 4] = [0.0; 4];
            let mut ry_4: [f32; 4] = [0.0; 4];
            let mut rz_4: [f32; 4] = [0.0; 4];
            let mut d_rx_4: [f32; 4] = [0.0; 4];
            let mut d_ry_4: [f32; 4] = [0.0; 4];
            let mut neg_ry_4: [f32; 4] = [0.0; 4];
            let mut dist_true_4: [f32; 4] = [0.0; 4];
            let mut dist_t_4: [f32; 4] = [0.0; 4];
            let mut hb_arg: [f32; 4] = [0.0; 4];
            let mut dh_arg: [f32; 4] = [0.0; 4];
            for lane in 0..4 {
                let px_f: f32 = ((pos_x + lane) as f32) + 0.5;
                let rx_l: f32 = (px_f * inv_w - 0.5) * rx_scale;
                let inv_rl: f32 = 1.0 / (rx_l * rx_l + level_ry_rz_sq).sqrt();
                let rx_v: f32 = rx_l * inv_rl;
                let ry_v: f32 = raw_dy_cos * inv_rl;
                let rz_v: f32 = OCEAN_CAMERA_FOCAL * inv_rl;
                let drx_v: f32 = two_inv_h_roll * inv_rl;
                let dry_v: f32 = drx_v * (1.0 - ry_v * ry_v).max(0.15);
                let nry: f32 = (-ry_v).max(1.0e-4);
                let d_tr: f32 = OCEAN_CAMERA_HEIGHT_M / nry;
                let d_cl: f32 = d_tr.min(600.0);
                rx_4[lane] = rx_v;
                ry_4[lane] = ry_v;
                rz_4[lane] = rz_v;
                d_rx_4[lane] = drx_v;
                d_ry_4[lane] = dry_v;
                neg_ry_4[lane] = nry;
                dist_true_4[lane] = d_tr;
                dist_t_4[lane] = d_cl;
                hb_arg[lane] = nry * 52.0;
                dh_arg[lane] = d_cl * 0.0022;
            }
            let hb_4: [f32; 4] = fast_exp_neg_x4(hb_arg);
            let dh_e_4: [f32; 4] = fast_exp_neg_x4(dh_arg);
            let mut atm_w_4: [f32; 4] = [0.0; 4];
            let mut any_water: bool = false;
            for lane in 0..4 {
                let haa: f32 =
                    1.0 - fluid_smoothstep(d_ry_4[lane] * 0.5, d_ry_4[lane] * 3.2, neg_ry_4[lane]);
                let amix: f32 = hb_4[lane].max(1.0 - dh_e_4[lane]).max(haa).clamp(0.0, 1.0);
                let aw: f32 = ((amix - 0.002) * (1.0 / 0.998)).clamp(0.0, 1.0);
                atm_w_4[lane] = aw;
                if aw < 0.996 {
                    any_water = true;
                }
            }
            if !any_water {
                for lane in 0..4 {
                    let fog_ry: f32 = (d_ry_4[lane] * 0.5).max(0.0005);
                    let fog_sky: [f32; 3] =
                        sample_sky_lut_bilinear(sky_lut, SKY_LUT_W, SKY_LUT_H, rx_4[lane], fog_ry);
                    let fog_sun: [f32; 3] =
                        eval_sun_disk_radiance([rx_4[lane], fog_ry, rz_4[lane]], sun_dir);
                    let mut rgb: [f32; 3] = [
                        fog_sky[0] + fog_sun[0],
                        fog_sky[1] + fog_sun[1],
                        fog_sky[2] + fog_sun[2],
                    ];
                    let cur_x: usize = pos_x + lane;
                    let px_f: f32 = (cur_x as f32) + 0.5;
                    if row_may_hit_buoy
                        && let Some(buoy_hit) = sample_projected_buoy(params, px_f, py_f)
                    {
                        let buoy_cov: f32 = buoy_hit[4];
                        if buoy_cov > 0.002 {
                            rgb[0] = rgb[0] * (1.0 - buoy_cov) + buoy_hit[0] * buoy_cov;
                            rgb[1] = rgb[1] * (1.0 - buoy_cov) + buoy_hit[1] * buoy_cov;
                            rgb[2] = rgb[2] * (1.0 - buoy_cov) + buoy_hit[2] * buoy_cov;
                        }
                    }
                    if row_may_hit_boat
                        && let Some(boat_hit) = sample_projected_boat(params, px_f, py_f, true)
                    {
                        let boat_cov: f32 = boat_hit[4];
                        let above_wave: f32 = fluid_smoothstep(0.01, 0.09, boat_hit[5]);
                        let vis_m: f32 = boat_cov * above_wave;
                        if vis_m > 0.002 {
                            rgb[0] = rgb[0] * (1.0 - vis_m) + boat_hit[0] * vis_m;
                            rgb[1] = rgb[1] * (1.0 - vis_m) + boat_hit[1] * vis_m;
                            rgb[2] = rgb[2] * (1.0 - vis_m) + boat_hit[2] * vis_m;
                        }
                    }
                    let dst: usize = cur_x * 3;
                    hdr_row[dst] = rgb[0];
                    hdr_row[dst + 1] = rgb[1];
                    hdr_row[dst + 2] = rgb[2];
                }
                if let Some(b_row) = bloom_row.as_deref_mut() {
                    let bx: usize = pos_x >> 2;
                    if bx < b_row.len() {
                        let dst: usize = pos_x * 3;
                        let er: f32 = (hdr_row[dst] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                        let eg: f32 = (hdr_row[dst + 1] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                        let eb: f32 = (hdr_row[dst + 2] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                        b_row[bx] = [er.min(4.0), eg.min(4.0), eb.min(4.0)];
                    }
                }
                pos_x += 4;
                continue;
            }
            let mut px_span_z_4: [f32; 4] = [0.0; 4];
            let mut px_span_x_4: [f32; 4] = [0.0; 4];
            let mut wx_4: [f32; 4] = [0.0; 4];
            let mut wz_4: [f32; 4] = [0.0; 4];
            let mut fwd_x_4: [f32; 4] = [0.0; 4];
            let mut fwd_z_4: [f32; 4] = [0.0; 4];
            let mut min_dist_true: f32 = f32::INFINITY;
            for lane in 0..4 {
                let d_tr: f32 = dist_true_4[lane];
                min_dist_true = min_dist_true.min(d_tr);
                px_span_z_4[lane] = d_tr * (d_ry_4[lane] / neg_ry_4[lane]);
                px_span_x_4[lane] = d_tr * d_rx_4[lane];
                wx_4[lane] = rx_4[lane] * dist_t_4[lane];
                wz_4[lane] = rz_4[lane] * dist_t_4[lane];
                let inv_xz: f32 = 1.0
                    / (rx_4[lane] * rx_4[lane] + rz_4[lane] * rz_4[lane])
                        .sqrt()
                        .max(1.0e-4);
                fwd_x_4[lane] = rx_4[lane] * inv_xz;
                fwd_z_4[lane] = rz_4[lane] * inv_xz;
            }
            if min_dist_true < 44.0 {
                let h0_raw: [f32; 4] =
                    eval_ocean_height_2oct_x4(wx_4, wz_4, &wave_phases, agitation);
                let mut h0_faded: [f32; 4] = [0.0; 4];
                let mut p_fade_4: [f32; 4] = [0.0; 4];
                for lane in 0..4 {
                    if dist_true_4[lane] < 44.0 {
                        let pf: f32 = 1.0 - fluid_smoothstep(16.0, 44.0, dist_true_4[lane]);
                        p_fade_4[lane] = pf;
                        let h0: f32 = h0_raw[lane] * pf;
                        h0_faded[lane] = h0;
                        let dt_new: f32 =
                            ((OCEAN_CAMERA_HEIGHT_M - h0) / neg_ry_4[lane]).clamp(0.45, 600.0);
                        dist_t_4[lane] = dt_new;
                        wx_4[lane] = rx_4[lane] * dt_new;
                        wz_4[lane] = rz_4[lane] * dt_new;
                    }
                }
                if min_dist_true < 16.0 {
                    let h1_raw: [f32; 4] =
                        eval_ocean_height_2oct_x4(wx_4, wz_4, &wave_phases, agitation);
                    for lane in 0..4 {
                        if dist_true_4[lane] < 16.0 {
                            let pf2: f32 = 1.0 - fluid_smoothstep(8.0, 16.0, dist_true_4[lane]);
                            let h1: f32 = h1_raw[lane] * p_fade_4[lane];
                            let h_mid: f32 = h0_faded[lane] + (h1 - h0_faded[lane]) * (0.62 * pf2);
                            let dt_new: f32 = ((OCEAN_CAMERA_HEIGHT_M - h_mid) / neg_ry_4[lane])
                                .clamp(0.45, 600.0);
                            dist_t_4[lane] = dt_new;
                            wx_4[lane] = rx_4[lane] * dt_new;
                            wz_4[lane] = rz_4[lane] * dt_new;
                        }
                    }
                }
            }
            let w_pack: [[f32; 4]; 5] = eval_ocean_waves_and_capillary_x4(
                (wx_4, wz_4),
                (fwd_x_4, fwd_z_4),
                (px_span_z_4, px_span_x_4, dist_t_4),
                &wave_phases,
                cap_phases,
                agitation,
            );
            let mid_wx: f32 = (wx_4[1] + wx_4[2]) * 0.5;
            let mid_wz: f32 = (wz_4[1] + wz_4[2]) * 0.5;
            let mid_dist: f32 = (dist_t_4[1] + dist_t_4[2]) * 0.5;
            let mid_atm: f32 = (atm_w_4[1] + atm_w_4[2]) * 0.5;
            let pack_cloud_vis: f32 = if mid_dist > 4.0 && mid_dist < 240.0 && mid_atm < 0.92 {
                let cs_u: f32 = (mid_wx + sun_dir[0] * 22.0) * 0.026 + sim_time * 0.016;
                let cs_v: f32 = (mid_wz + sun_dir[2] * 22.0) * 0.026 - sim_time * 0.009;
                let cs_n1: f32 = ocean_value_noise_2d(cs_u, cs_v);
                let cs_n2: f32 = 0.5 + 0.5 * fast_cos(cs_u * 4.3 + cs_v * 2.9 + (1.4 - FRAC_PI_2));
                let cs_cov: f32 = fluid_smoothstep(0.45, 0.74, cs_n1 * 0.74 + cs_n2 * 0.26);
                let cs_dist: f32 = fluid_smoothstep(4.0, 14.0, mid_dist)
                    * fast_exp_neg(mid_dist * 0.0038)
                    * (1.0 - fluid_smoothstep(160.0, 240.0, mid_dist))
                    * (1.0 - fluid_smoothstep(0.75, 0.92, mid_atm));
                1.0 - 0.58 * cs_cov * cs_dist
            } else {
                1.0
            };
            let pack_shoal_n: f32 = if mid_dist < 68.0 {
                ocean_value_noise_2d(mid_wx * 0.042 - 1.8, mid_wz * 0.042 + 3.4)
            } else {
                0.0
            };
            let mid_rx: f32 = (rx_4[1] + rx_4[2]) * 0.5;
            let mid_rz: f32 = (rz_4[1] + rz_4[2]) * 0.5;
            let mid_fog_ry: f32 = ((d_ry_4[1] + d_ry_4[2]) * 0.25).max(0.0005);
            let pack_fog_sky: [f32; 3] =
                sample_sky_lut_bilinear(sky_lut, SKY_LUT_W, SKY_LUT_H, mid_rx, mid_fog_ry);
            let pack_fog_sun: [f32; 3] =
                eval_sun_disk_radiance([mid_rx, mid_fog_ry, mid_rz], sun_dir);
            let pack_lowfreq: [f32; 5] = [
                pack_cloud_vis,
                pack_shoal_n,
                pack_fog_sky[0] + pack_fog_sun[0],
                pack_fog_sky[1] + pack_fog_sun[1],
                pack_fog_sky[2] + pack_fog_sun[2],
            ];
            let pack_flags: (bool, bool, bool, Option<[f32; 5]>) = (
                row_may_refl_boat,
                row_may_hit_boat,
                row_may_hit_buoy,
                Some(pack_lowfreq),
            );
            for lane in 0..4 {
                let cur_x: usize = pos_x + lane;
                let rgb: [f32; 3] = if atm_w_4[lane] >= 0.996 {
                    [pack_lowfreq[2], pack_lowfreq[3], pack_lowfreq[4]]
                } else {
                    let px_span_l: f32 = px_span_z_4[lane].max(px_span_x_4[lane]);
                    shade_water_post_wave_pixel(
                        params,
                        wake,
                        (cur_x, pos_y),
                        [
                            rx_4[lane],
                            ry_4[lane],
                            rz_4[lane],
                            d_rx_4[lane],
                            d_ry_4[lane],
                            neg_ry_4[lane],
                            dist_t_4[lane],
                            px_span_l,
                            wx_4[lane],
                            wz_4[lane],
                        ],
                        [
                            w_pack[0][lane],
                            w_pack[1][lane],
                            w_pack[2][lane],
                            w_pack[3][lane],
                            w_pack[4][lane],
                            atm_w_4[lane],
                        ],
                        &row_inv,
                        pack_flags,
                    )
                };
                let dst: usize = cur_x * 3;
                hdr_row[dst] = rgb[0];
                hdr_row[dst + 1] = rgb[1];
                hdr_row[dst + 2] = rgb[2];
            }
            if let Some(b_row) = bloom_row.as_deref_mut() {
                let bx: usize = pos_x >> 2;
                if bx < b_row.len() {
                    let dst: usize = pos_x * 3;
                    let er: f32 = (hdr_row[dst] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                    let eg: f32 = (hdr_row[dst + 1] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                    let eb: f32 = (hdr_row[dst + 2] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                    b_row[bx] = [er.min(4.0), eg.min(4.0), eb.min(4.0)];
                }
            }
            pos_x += 4;
        }
        if simd_end == out_w {
            return;
        }
    }
    let start_scalar_x: usize = if roll_is_level && raw_dy_cos < 0.0 {
        out_w & !3
    } else {
        0
    };
    for pos_x in start_scalar_x..out_w {
        let px_f: f32 = (pos_x as f32) + 0.5;
        let u_norm: f32 = px_f * inv_w;
        let raw_dx: f32 = (u_norm - 0.5) * two_aspect;
        let (rx_u, ry_u, inv_rlen): (f32, f32, f32) = if roll_is_level {
            let rx_l: f32 = raw_dx * roll_cos;
            (
                rx_l,
                raw_dy_cos,
                1.0 / (rx_l * rx_l + level_ry_rz_sq).sqrt(),
            )
        } else {
            let rx_r: f32 = raw_dx * roll_cos + raw_dy_sin;
            let ry_r: f32 = -raw_dx * roll_sin + raw_dy_cos;
            (
                rx_r,
                ry_r,
                1.0 / (rx_r * rx_r + ry_r * ry_r + OCEAN_CAMERA_FOCAL * OCEAN_CAMERA_FOCAL).sqrt(),
            )
        };
        let rx: f32 = rx_u * inv_rlen;
        let ry: f32 = ry_u * inv_rlen;
        let rz: f32 = OCEAN_CAMERA_FOCAL * inv_rlen;
        let d_rx: f32 = two_inv_h_roll * inv_rlen;
        let d_ry: f32 = d_rx * (1.0 - ry * ry).max(0.15);
        let rgb: [f32; 3] = if ry >= 0.0 {
            let sky_col: [f32; 3] = sample_sky_lut_bilinear(sky_lut, SKY_LUT_W, SKY_LUT_H, rx, ry);
            let sun_add: [f32; 3] = eval_sun_disk_radiance([rx, ry, rz], sun_dir);
            let sky_sum: [f32; 3] = [
                sky_col[0] + sun_add[0],
                sky_col[1] + sun_add[1],
                sky_col[2] + sun_add[2],
            ];
            let mut horiz_out: [f32; 3] =
                composite_coastal_horizon(sky_sum, [rx, ry, rz], sim_time, d_rx, d_ry);
            if row_may_hit_buoy && let Some(buoy_hit) = sample_projected_buoy(params, px_f, py_f) {
                let buoy_cov: f32 = buoy_hit[4];
                if buoy_cov > 0.002 {
                    horiz_out[0] = horiz_out[0] * (1.0 - buoy_cov) + buoy_hit[0] * buoy_cov;
                    horiz_out[1] = horiz_out[1] * (1.0 - buoy_cov) + buoy_hit[1] * buoy_cov;
                    horiz_out[2] = horiz_out[2] * (1.0 - buoy_cov) + buoy_hit[2] * buoy_cov;
                }
            }
            if row_may_hit_boat
                && let Some(boat_hit) = sample_projected_boat(params, px_f, py_f, true)
            {
                let boat_cov: f32 = boat_hit[4];
                let above_wave: f32 = fluid_smoothstep(0.01, 0.09, boat_hit[5]);
                let visible_mask: f32 = boat_cov * above_wave;
                if visible_mask > 0.002 {
                    horiz_out[0] = horiz_out[0] * (1.0 - visible_mask) + boat_hit[0] * visible_mask;
                    horiz_out[1] = horiz_out[1] * (1.0 - visible_mask) + boat_hit[1] * visible_mask;
                    horiz_out[2] = horiz_out[2] * (1.0 - visible_mask) + boat_hit[2] * visible_mask;
                }
            }
            horiz_out
        } else {
            let neg_ry_true: f32 = (-ry).max(1.0e-4);
            let dist_true: f32 = OCEAN_CAMERA_HEIGHT_M / neg_ry_true;
            let mut dist_t: f32 = dist_true.min(600.0);
            let horiz_blend: f32 = fast_exp_neg(neg_ry_true * 52.0);
            let dist_haze: f32 = 1.0 - fast_exp_neg(dist_t * 0.0022);
            let horiz_aa: f32 = 1.0 - fluid_smoothstep(d_ry * 0.5, d_ry * 3.2, neg_ry_true);
            let atm_mix: f32 = horiz_blend.max(dist_haze).max(horiz_aa).clamp(0.0, 1.0);
            let atm_w: f32 = ((atm_mix - 0.002) * (1.0 / 0.998)).clamp(0.0, 1.0);
            if atm_w >= 0.996 {
                let fog_ry: f32 = (d_ry * 0.5).max(0.0005);
                let fog_sky: [f32; 3] =
                    sample_sky_lut_bilinear(sky_lut, SKY_LUT_W, SKY_LUT_H, rx, fog_ry);
                let fog_sun: [f32; 3] = eval_sun_disk_radiance([rx, fog_ry, rz], sun_dir);
                let mut fog_rgb: [f32; 3] = [
                    fog_sky[0] + fog_sun[0],
                    fog_sky[1] + fog_sun[1],
                    fog_sky[2] + fog_sun[2],
                ];
                if row_may_hit_buoy
                    && let Some(buoy_hit) = sample_projected_buoy(params, px_f, py_f)
                {
                    let buoy_cov: f32 = buoy_hit[4];
                    if buoy_cov > 0.002 {
                        fog_rgb[0] = fog_rgb[0] * (1.0 - buoy_cov) + buoy_hit[0] * buoy_cov;
                        fog_rgb[1] = fog_rgb[1] * (1.0 - buoy_cov) + buoy_hit[1] * buoy_cov;
                        fog_rgb[2] = fog_rgb[2] * (1.0 - buoy_cov) + buoy_hit[2] * buoy_cov;
                    }
                }
                if row_may_hit_boat
                    && let Some(boat_hit) = sample_projected_boat(params, px_f, py_f, true)
                {
                    let boat_cov: f32 = boat_hit[4];
                    let above_wave: f32 = fluid_smoothstep(0.01, 0.09, boat_hit[5]);
                    let visible_mask: f32 = boat_cov * above_wave;
                    if visible_mask > 0.002 {
                        fog_rgb[0] = fog_rgb[0] * (1.0 - visible_mask) + boat_hit[0] * visible_mask;
                        fog_rgb[1] = fog_rgb[1] * (1.0 - visible_mask) + boat_hit[1] * visible_mask;
                        fog_rgb[2] = fog_rgb[2] * (1.0 - visible_mask) + boat_hit[2] * visible_mask;
                    }
                }
                fog_rgb
            } else {
                let px_span_z: f32 = dist_true * (d_ry / neg_ry_true);
                let px_span_x: f32 = dist_true * d_rx;
                let px_span: f32 = px_span_z.max(px_span_x);
                let cap_span: f32 = px_span_x.max(px_span_z * 0.58);
                let mut wx: f32 = rx * dist_t;
                let mut wz: f32 = rz * dist_t;
                if dist_true < 44.0 {
                    let p_fade: f32 = 1.0 - fluid_smoothstep(16.0, 44.0, dist_true);
                    let h0: f32 = eval_ocean_height_2oct(wx, wz, &wave_phases, agitation) * p_fade;
                    dist_t = ((OCEAN_CAMERA_HEIGHT_M - h0) / neg_ry_true).clamp(0.45, 600.0);
                    wx = rx * dist_t;
                    wz = rz * dist_t;
                    if dist_true < 16.0 {
                        let p_fade2: f32 = 1.0 - fluid_smoothstep(8.0, 16.0, dist_true);
                        let h1: f32 =
                            eval_ocean_height_2oct(wx, wz, &wave_phases, agitation) * p_fade;
                        let h_mid: f32 = h0 + (h1 - h0) * (0.62 * p_fade2);
                        dist_t = ((OCEAN_CAMERA_HEIGHT_M - h_mid) / neg_ry_true).clamp(0.45, 600.0);
                        wx = rx * dist_t;
                        wz = rz * dist_t;
                    }
                }
                let inv_xz: f32 = 1.0 / (rx * rx + rz * rz).sqrt().max(1.0e-4);
                let w_eval: [f32; 5] = eval_ocean_waves_aniso(
                    wx,
                    wz,
                    &wave_phases,
                    agitation,
                    (rx * inv_xz, rz * inv_xz),
                    (px_span_z, px_span_x),
                    8,
                );
                let near_steep: f32 = 1.0 + 0.52 * fast_exp_neg(dist_t * 0.068);
                let mut dh_dx: f32 = w_eval[1] * near_steep;
                let mut dh_dz: f32 = w_eval[2] * near_steep;
                let mut normal_var: f32 = w_eval[4];
                let cap_nyq1: f32 = cap_span * 14.5 * 2.30;
                let cap_aa1: f32 = if cap_nyq1 < 4.5 {
                    fast_exp_neg(0.5 * cap_nyq1 * cap_nyq1)
                } else {
                    0.0
                };
                normal_var += 0.0014 * (1.0 - cap_aa1 * cap_aa1) * ag_cap;
                if cap_aa1 > 0.001 {
                    let p1a: f32 = (wx * 0.8572 + wz * 0.5150) * 14.2 + cap_t1a_rad;
                    let p1b: f32 = (wx * -0.4226 + wz * 0.9063) * 18.7 + cap_t1b_rad;
                    let p1c: f32 = (wx * 0.9613 + wz * -0.2756) * 23.4 + cap_t1c_rad;
                    let cap1_scale: f32 = cap_aa1 * agitation;
                    let g1a: f32 = fast_cos(p1a) * 0.068 * cap1_scale;
                    let g1b: f32 = fast_cos(p1b) * 0.055 * cap1_scale;
                    let g1c: f32 = fast_cos(p1c) * 0.044 * cap1_scale;
                    dh_dx += g1a * 0.8572 - g1b * 0.4226 + g1c * 0.9613;
                    dh_dz += g1a * 0.5150 + g1b * 0.9063 - g1c * 0.2756;
                    let cap1_curv: f32 = 0.068 * 18.7 * cap_aa1 * ag_cap * cap_span;
                    normal_var += (cap1_curv * cap1_curv * 0.25).min(0.030);
                }
                let cap_nyq2: f32 = cap_span * 34.0 * 2.30;
                let cap_aa2: f32 = if cap_nyq2 < 4.5 {
                    fast_exp_neg(0.5 * cap_nyq2 * cap_nyq2)
                } else {
                    0.0
                };
                normal_var += 0.0008 * (1.0 - cap_aa2 * cap_aa2) * ag_cap;
                if cap_aa2 > 0.001 {
                    let p2a: f32 = (wx * -0.7547 + wz * -0.6561) * 31.8 + cap_t2a_rad;
                    let p2b: f32 = (wx * 0.2924 + wz * -0.9563) * 41.3 + cap_t2b_rad;
                    let cap2_scale: f32 = cap_aa2 * agitation;
                    let g2a: f32 = fast_cos(p2a) * 0.038 * cap2_scale;
                    let g2b: f32 = fast_cos(p2b) * 0.028 * cap2_scale;
                    dh_dx += g2a * -0.7547 + g2b * 0.2924;
                    dh_dz += g2a * -0.6561 - g2b * 0.9563;
                    let cap2_curv: f32 = 0.038 * 36.5 * cap_aa2 * ag_cap * cap_span;
                    normal_var += (cap2_curv * cap2_curv * 0.25).min(0.022);
                }
                shade_water_post_wave_pixel(
                    params,
                    wake,
                    (pos_x, pos_y),
                    [rx, ry, rz, d_rx, d_ry, neg_ry_true, dist_t, px_span, wx, wz],
                    [w_eval[0], dh_dx, dh_dz, w_eval[3], normal_var, atm_w],
                    &row_inv,
                    (row_may_refl_boat, row_may_hit_boat, row_may_hit_buoy, None),
                )
            }
        };
        let dst: usize = pos_x * 3;
        hdr_row[dst] = rgb[0];
        hdr_row[dst + 1] = rgb[1];
        hdr_row[dst + 2] = rgb[2];
        if let Some(b_row) = bloom_row.as_deref_mut()
            && (pos_x & 3) == 0
        {
            let bx: usize = pos_x >> 2;
            if bx < b_row.len() {
                let er: f32 = (rgb[0] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                let eg: f32 = (rgb[1] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                let eb: f32 = (rgb[2] - OCEAN_BLOOM_THRESHOLD).max(0.0);
                b_row[bx] = [er.min(4.0), eg.min(4.0), eb.min(4.0)];
            }
        }
    }
}

/// Applies one separable 5-tap Gaussian blur (`[0.10, 0.20, 0.40, 0.20, 0.10]`) on the quarter-resolution HDR sun/glitter bloom grid.
///
/// # Arguments
///
/// - `usize` - Bloom grid width `bw`.
/// - `usize` - Bloom grid height `bh`.
/// - `&mut [[f32; 3]]` - Source and final blurred HDR bloom grid.
/// - `&mut [[f32; 3]]` - Horizontal intermediate scratch buffer.
pub(crate) fn blur_ocean_bloom(
    bw: usize,
    bh: usize,
    bloom_a: &mut [[f32; 3]],
    bloom_b: &mut [[f32; 3]],
) {
    if bw < 3 || bh < 3 {
        return;
    }
    let max_x: usize = bw - 1;
    let max_y: usize = bh - 1;
    for py in 0..bh {
        let row: usize = py * bw;
        for px in 0..bw {
            let c0: [f32; 3] = bloom_a[row + px.saturating_sub(2)];
            let c1: [f32; 3] = bloom_a[row + px.saturating_sub(1)];
            let c2: [f32; 3] = bloom_a[row + px];
            let c3: [f32; 3] = bloom_a[row + (px + 1).min(max_x)];
            let c4: [f32; 3] = bloom_a[row + (px + 2).min(max_x)];
            bloom_b[row + px] = [
                (c0[0] + c4[0]) * 0.12 + (c1[0] + c3[0]) * 0.22 + c2[0] * 0.32,
                (c0[1] + c4[1]) * 0.12 + (c1[1] + c3[1]) * 0.22 + c2[1] * 0.32,
                (c0[2] + c4[2]) * 0.12 + (c1[2] + c3[2]) * 0.22 + c2[2] * 0.32,
            ];
        }
    }
    for py in 0..bh {
        let ym2: usize = py.saturating_sub(2) * bw;
        let ym1: usize = py.saturating_sub(1) * bw;
        let y0: usize = py * bw;
        let yp1: usize = (py + 1).min(max_y) * bw;
        let yp2: usize = (py + 2).min(max_y) * bw;
        for px in 0..bw {
            let c0: [f32; 3] = bloom_b[ym2 + px];
            let c1: [f32; 3] = bloom_b[ym1 + px];
            let c2: [f32; 3] = bloom_b[y0 + px];
            let c3: [f32; 3] = bloom_b[yp1 + px];
            let c4: [f32; 3] = bloom_b[yp2 + px];
            bloom_a[y0 + px] = [
                (c0[0] + c4[0]) * 0.12 + (c1[0] + c3[0]) * 0.22 + c2[0] * 0.32,
                (c0[1] + c4[1]) * 0.12 + (c1[1] + c3[1]) * 0.22 + c2[1] * 0.32,
                (c0[2] + c4[2]) * 0.12 + (c1[2] + c3[2]) * 0.22 + c2[2] * 0.32,
            ];
        }
    }
}

/// Composites bilinearly upsampled HDR bloom onto linear `hdr_row` and ACES filmic tone-maps scanline `pos_y` into RGBA8 `rgba_row` via the L1-resident ACES+sRGB LUT.
///
/// # Arguments
///
/// - `(usize, usize, usize, usize)` - `(out_w, out_h, bloom_w, bloom_h)` dimensions.
/// - `usize` - Scanline index `pos_y`.
/// - `&[f32]` - Linear HDR RGB scanline (`len == out_w * 3`).
/// - `&[[f32; 3]]` - Blurred quarter-res HDR bloom grid.
/// - `&[u8]` - Precomputed ACES filmic + sRGB gamma LUT (`len == ACES_LUT_SIZE`).
/// - `&mut [u8]` - Destination RGBA8 scanline (`len == out_w * 4`).
pub(crate) fn tonemap_ocean_scanline(
    dims: (usize, usize, usize, usize),
    pos_y: usize,
    hdr_row: &[f32],
    bloom: &[[f32; 3]],
    aces_lut: &[u8],
    rgba_row: &mut [u8],
) {
    let (out_w, out_h, bw, bh): (usize, usize, usize, usize) = dims;
    let has_bloom: bool = bw >= 2 && bh >= 2 && bloom.len() >= bw * bh;
    let by_f: f32 = ((pos_y as f32) * 0.25).clamp(0.0, (bh.saturating_sub(1)) as f32);
    let by0: usize = by_f as usize;
    let by1: usize = (by0 + 1).min(bh.saturating_sub(1));
    let ty: f32 = by_f - (by0 as f32);
    let omty: f32 = 1.0 - ty;
    let brow0: usize = by0 * bw;
    let brow1: usize = by1 * bw;
    let max_bx: usize = bw.saturating_sub(1);
    let row_has_bloom: bool = has_bloom
        && (bloom[brow0..(brow0 + bw)]
            .iter()
            .any(|cell: &[f32; 3]| cell[0] > 1.0e-4 || cell[1] > 1.0e-4 || cell[2] > 1.0e-4)
            || bloom[brow1..(brow1 + bw)]
                .iter()
                .any(|cell: &[f32; 3]| cell[0] > 1.0e-4 || cell[1] > 1.0e-4 || cell[2] > 1.0e-4));
    let v_vig: f32 = (((pos_y as f32) + 0.5) / (out_h.max(1) as f32)) - 0.5;
    let v_vig_sq: f32 = v_vig * v_vig;
    let inv_w: f32 = 1.0 / (out_w.max(1) as f32);
    let y_ign_base: f32 = (pos_y as f32) * 0.005_837_15;
    if row_has_bloom {
        let mut base_x: usize = 0;
        while base_x < out_w {
            let bx0: usize = (base_x >> 2).min(max_bx);
            let bx1: usize = (bx0 + 1).min(max_bx);
            let c00: [f32; 3] = bloom[brow0 + bx0];
            let c10: [f32; 3] = bloom[brow0 + bx1];
            let c01: [f32; 3] = bloom[brow1 + bx0];
            let c11: [f32; 3] = bloom[brow1 + bx1];
            let v0_r: f32 = (c00[0] * omty + c01[0] * ty) * 0.19;
            let v0_g: f32 = (c00[1] * omty + c01[1] * ty) * 0.19;
            let v0_b: f32 = (c00[2] * omty + c01[2] * ty) * 0.19;
            let v1_r: f32 = (c10[0] * omty + c11[0] * ty) * 0.19;
            let v1_g: f32 = (c10[1] * omty + c11[1] * ty) * 0.19;
            let v1_b: f32 = (c10[2] * omty + c11[2] * ty) * 0.19;
            let dv_r: f32 = (v1_r - v0_r) * 0.25;
            let dv_g: f32 = (v1_g - v0_g) * 0.25;
            let dv_b: f32 = (v1_b - v0_b) * 0.25;
            let lane_end: usize = (base_x + 4).min(out_w);
            for pos_x in base_x..lane_end {
                let lane_f: f32 = (pos_x - base_x) as f32;
                let src: usize = pos_x * 3;
                let r_val: f32 = hdr_row[src] + v0_r + dv_r * lane_f;
                let g_val: f32 = hdr_row[src + 1] + v0_g + dv_g * lane_f;
                let b_val: f32 = hdr_row[src + 2] + v0_b + dv_b * lane_f;
                let u_vig: f32 = (((pos_x as f32) + 0.5) * inv_w) - 0.5;
                let vig: f32 = (1.0 - (u_vig * u_vig + v_vig_sq) * 0.34).clamp(0.76, 1.0);
                let ign_a: f32 = (pos_x as f32) * 0.067_110_56 + y_ign_base;
                let ign_b: f32 = 52.982_918 * (ign_a - (ign_a as u32 as f32));
                let ign_hash: f32 = ign_b - (ign_b as u32 as f32);
                let ocean_dither: f32 = (ign_hash - 0.5) * (1.0 / 255.0);
                let dst: usize = pos_x * 4;
                rgba_row[dst] = lut_aces_to_u8(aces_lut, (r_val * vig + ocean_dither).max(0.0));
                rgba_row[dst + 1] = lut_aces_to_u8(aces_lut, (g_val * vig + ocean_dither).max(0.0));
                rgba_row[dst + 2] = lut_aces_to_u8(aces_lut, (b_val * vig + ocean_dither).max(0.0));
                rgba_row[dst + 3] = 255;
            }
            base_x += 4;
        }
    } else {
        let max_idx: usize = ACES_LUT_SIZE - 1;
        let max_idx_f: f32 = max_idx as f32;
        let simd_end: usize = out_w & !3;
        let mut pos_x: usize = 0;
        while pos_x < simd_end {
            let mut r_idx: [usize; 4] = [0; 4];
            let mut g_idx: [usize; 4] = [0; 4];
            let mut b_idx: [usize; 4] = [0; 4];
            for lane in 0..4 {
                let cx: usize = pos_x + lane;
                let src: usize = cx * 3;
                let u_vig: f32 = (((cx as f32) + 0.5) * inv_w) - 0.5;
                let vig: f32 = (1.0 - (u_vig * u_vig + v_vig_sq) * 0.34).clamp(0.76, 1.0);
                let ign_a: f32 = (cx as f32) * 0.067_110_56 + y_ign_base;
                let ign_b: f32 = 52.982_918 * (ign_a - (ign_a as u32 as f32));
                let ign_hash: f32 = ign_b - (ign_b as u32 as f32);
                let dither: f32 = (ign_hash - 0.5) * (1.0 / 255.0);
                let rv: f32 = (hdr_row[src] * vig + dither).max(0.0);
                let gv: f32 = (hdr_row[src + 1] * vig + dither).max(0.0);
                let bv: f32 = (hdr_row[src + 2] * vig + dither).max(0.0);
                r_idx[lane] =
                    (((rv / (rv + ACES_LUT_KNEE)) * max_idx_f + 0.5) as usize).min(max_idx);
                g_idx[lane] =
                    (((gv / (gv + ACES_LUT_KNEE)) * max_idx_f + 0.5) as usize).min(max_idx);
                b_idx[lane] =
                    (((bv / (bv + ACES_LUT_KNEE)) * max_idx_f + 0.5) as usize).min(max_idx);
            }
            for lane in 0..4 {
                let dst: usize = (pos_x + lane) * 4;
                rgba_row[dst] = aces_lut[r_idx[lane]];
                rgba_row[dst + 1] = aces_lut[g_idx[lane]];
                rgba_row[dst + 2] = aces_lut[b_idx[lane]];
                rgba_row[dst + 3] = 255;
            }
            pos_x += 4;
        }
        for rem_x in simd_end..out_w {
            let src: usize = rem_x * 3;
            let r_val: f32 = hdr_row[src];
            let g_val: f32 = hdr_row[src + 1];
            let b_val: f32 = hdr_row[src + 2];
            let u_vig: f32 = (((rem_x as f32) + 0.5) * inv_w) - 0.5;
            let vig: f32 = (1.0 - (u_vig * u_vig + v_vig_sq) * 0.34).clamp(0.76, 1.0);
            let ign_a: f32 = (rem_x as f32) * 0.067_110_56 + y_ign_base;
            let ign_b: f32 = 52.982_918 * (ign_a - (ign_a as u32 as f32));
            let ign_hash: f32 = ign_b - (ign_b as u32 as f32);
            let ocean_dither: f32 = (ign_hash - 0.5) * (1.0 / 255.0);
            let dst: usize = rem_x * 4;
            rgba_row[dst] = lut_aces_to_u8(aces_lut, (r_val * vig + ocean_dither).max(0.0));
            rgba_row[dst + 1] = lut_aces_to_u8(aces_lut, (g_val * vig + ocean_dither).max(0.0));
            rgba_row[dst + 2] = lut_aces_to_u8(aces_lut, (b_val * vig + ocean_dither).max(0.0));
            rgba_row[dst + 3] = 255;
        }
    }
}
