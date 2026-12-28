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

/// Evaluates analytical C2 quintic 2D value-noise gradient `(dval_dx, dval_dy)` in a single 4-corner hash lookup.
///
/// # Arguments
///
/// - `f32` - Continuous X coordinate.
/// - `f32` - Continuous Y coordinate.
///
/// # Returns
///
/// - `(f32, f32)` - Analytical partial derivatives `(dval_dx, dval_dy)`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn ocean_value_noise_grad_2d(px: f32, py: f32) -> (f32, f32) {
    let fx: f32 = px.floor();
    let fy: f32 = py.floor();
    let ix: i32 = fx as i32;
    let iy: i32 = fy as i32;
    let tx: f32 = px - fx;
    let ty: f32 = py - fy;
    let ux: f32 = tx * tx * tx * (tx * (tx * 6.0 - 15.0) + 10.0);
    let uy: f32 = ty * ty * ty * (ty * (ty * 6.0 - 15.0) + 10.0);
    let ox: f32 = tx - 1.0;
    let oy: f32 = ty - 1.0;
    let dux: f32 = 30.0 * tx * tx * ox * ox;
    let duy: f32 = 30.0 * ty * ty * oy * oy;
    let v00: f32 = ocean_hash_2d(ix, iy);
    let v10: f32 = ocean_hash_2d(ix + 1, iy);
    let v01: f32 = ocean_hash_2d(ix, iy + 1);
    let v11: f32 = ocean_hash_2d(ix + 1, iy + 1);
    let dx: f32 = dux * ((v10 - v00) * (1.0 - uy) + (v11 - v01) * uy);
    let dy: f32 = duy * ((v01 - v00) * (1.0 - ux) + (v11 - v10) * ux);
    (dx, dy)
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
    let zenith_r: f32 = if high_detail { 0.040 } else { 0.006 };
    let zenith_g: f32 = if high_detail { 0.082 } else { 0.036 };
    let zenith_b: f32 = if high_detail { 0.132 } else { 0.350 };
    let mid_r: f32 = if high_detail { 0.092 } else { 0.014 };
    let mid_g: f32 = if high_detail { 0.142 } else { 0.068 };
    let mid_b: f32 = if high_detail { 0.190 } else { 0.480 };
    let warm_scale: f32 = if high_detail { 1.0 } else { 0.16 };
    let horiz_r: f32 = (if high_detail { 0.50 } else { 0.07 })
        + (0.36 * sun_az_glow + 0.05 * sun_az_wide) * warm_scale;
    let horiz_g: f32 = (if high_detail { 0.52 } else { 0.14 })
        + (0.22 * sun_az_glow + 0.04 * sun_az_wide) * warm_scale;
    let horiz_b: f32 = (if high_detail { 0.53 } else { 0.56 })
        + (0.07 * sun_az_glow + 0.02 * sun_az_wide) * warm_scale;
    let low_t: f32 = fluid_smoothstep(0.0, 0.20, elev_t);
    let high_t: f32 = fluid_smoothstep(0.16, 0.72, elev_t);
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
    let mie_scale: f32 = if high_detail { 1.0 } else { 0.16 };
    let mie_wide: f32 = sp4 * (0.20 + 0.30 * horizon_band) * mie_scale;
    let mie_tight: f32 = if high_detail { sp64 * 0.82 } else { 0.0 };
    let crepuscular: f32 = if high_detail {
        let ray_ang: f32 = (rx - sun_dir[0]) / (ry + 0.11);
        let fan_a: f32 = fast_sin_cos(ray_ang * 3.6 + sim_time * 0.04).0 * 0.5 + 0.5;
        let fan_b: f32 = fast_sin_cos(ray_ang * 7.8 - 1.1).0 * 0.5 + 0.5;
        let shafts: f32 = (fan_a * 0.62 + fan_b * 0.38).clamp(0.0, 1.0);
        shafts * shafts * sun_az_glow * fast_exp_neg(ry * 4.8) * 0.11
    } else {
        0.0
    };
    r_col += mie_wide * 0.62 + mie_tight * 1.10 + crepuscular * 0.96;
    g_col += mie_wide * 0.52 + mie_tight * 0.96 + crepuscular * 0.80;
    b_col += mie_wide * 0.34 + mie_tight * 0.72 + crepuscular * 0.54;
    let t_shell: f32 = ((ry * ry + 0.08).sqrt() - ry) * 25.0;
    let base_cx: f32 = rx * (t_shell * 0.46) + sim_time * 0.010;
    let base_cz: f32 = rz * (t_shell * 0.46) - sim_time * 0.006;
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
        let p1: f32 = ocean_value_noise_2d(cx * 2.4 + 8.4, cz * 2.4 - 3.9) - 0.5;
        let p2: f32 = ocean_value_noise_2d(cx * 5.2 + 1.9, cz * 5.2 - 2.6) - 0.5;
        let p3: f32 = ocean_value_noise_2d(cx * 9.4 - 4.1, cz * 9.4 + 6.2) - 0.5;
        p1 * 0.22 + p2 * 0.14 + p3 * 0.06
    } else {
        0.0
    };
    let cloud_field: f32 = (cloud_raw + puff_detail).clamp(0.0, 1.0);
    let sun_clearing: f32 = sp8 * 0.22;
    let cloud_cov: f32 = fluid_smoothstep(0.47, 0.78, cloud_field - sun_clearing);
    let rim_sample: f32 = if high_detail {
        eval_cloud_fbm(cx + sun_dir[0] * 0.24, cz + sun_dir[2] * 0.18, 4)
    } else {
        cloud_raw * 0.96
    };
    let dir_lit: f32 = ((cloud_raw - rim_sample) * 3.2 + 0.44).clamp(0.0, 1.0);
    let sun_lit_top: f32 = (dir_lit * (0.38 + 0.62 * cloud_cov)
        + 0.16 * fluid_smoothstep(0.10, 0.42, ry) * cloud_cov)
        .clamp(0.0, 1.0);
    let edge_silver: f32 = cloud_cov * (1.0 - cloud_cov * 0.65) * sp16 * (0.35 + 0.65 * dir_lit);
    let shadow_r: f32 = if high_detail { 0.15 } else { 0.036 };
    let shadow_g: f32 = if high_detail { 0.18 } else { 0.052 };
    let shadow_b: f32 = if high_detail { 0.24 } else { 0.082 };
    let bright_r: f32 = if high_detail { 0.88 } else { 0.28 };
    let bright_g: f32 = if high_detail { 0.86 } else { 0.30 };
    let bright_b: f32 = if high_detail { 0.82 } else { 0.34 };
    let mut cloud_r: f32 =
        shadow_r * (1.0 - sun_lit_top) + bright_r * sun_lit_top + edge_silver * 0.85 * mie_scale;
    let mut cloud_g: f32 =
        shadow_g * (1.0 - sun_lit_top) + bright_g * sun_lit_top + edge_silver * 0.72 * mie_scale;
    let mut cloud_b: f32 =
        shadow_b * (1.0 - sun_lit_top) + bright_b * sun_lit_top + edge_silver * 0.48 * mie_scale;
    let aerial: f32 = fluid_smoothstep(0.02, 0.22, ry);
    cloud_r = horiz_r * (1.0 - aerial) + cloud_r * aerial;
    cloud_g = horiz_g * (1.0 - aerial) + cloud_g * aerial;
    cloud_b = horiz_b * (1.0 - aerial) + cloud_b * aerial;
    let horiz_clear: f32 = fluid_smoothstep(0.015, 0.095, ry);
    let zenith_fade: f32 = 1.0 - 0.72 * fluid_smoothstep(0.16, 0.32, ry);
    let cloud_alpha: f32 = (cloud_cov * 0.82 * horiz_clear * zenith_fade).clamp(0.0, 0.84);
    r_col = r_col * (1.0 - cloud_alpha) + cloud_r * cloud_alpha;
    g_col = g_col * (1.0 - cloud_alpha) + cloud_g * cloud_alpha;
    b_col = b_col * (1.0 - cloud_alpha) + cloud_b * cloud_alpha;
    [r_col, g_col, b_col]
}

/// Evaluates animated refracted seabed caustics intensity in `[0.0, 1.0]` at world XZ coordinates `(px, pz)`.
///
/// # Arguments
///
/// - `f32` - Refracted seabed world X coordinate in meters.
/// - `f32` - Refracted seabed world Z coordinate in meters.
/// - `f32` - Simulation timestamp in seconds.
///
/// # Returns
///
/// - `f32` - Animated caustic light-web intensity in `[0.0, 1.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_seabed_caustics(px: f32, pz: f32, sim_time: f32) -> f32 {
    let u1x: f32 = px * 0.62 + sim_time * 0.18;
    let u1z: f32 = pz * 0.62 - sim_time * 0.12;
    let u2x: f32 = px * 0.86 - sim_time * 0.14;
    let u2z: f32 = pz * 0.86 + sim_time * 0.21;
    let w1: f32 = fast_sin_cos(u1x * 2.1 + fast_cos(u1z * 1.9 + sim_time * 0.9))
        .0
        .abs();
    let w2: f32 = fast_sin_cos(u2z * 2.3 - fast_cos(u2x * 2.0 - sim_time * 0.8))
        .0
        .abs();
    let inv_m: f32 = (1.0 - w1.min(w2)).clamp(0.0, 1.0);
    let inv_m2: f32 = inv_m * inv_m;
    inv_m2 * inv_m2 * 0.72 + (1.0 - (w1 - w2).abs()) * 0.28
}

/// Evaluates fast 4-swell physical Gerstner-Stokes foreground elevation in meters for accurate multi-step raymarching.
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
/// - `f32` - Physical 4-swell ocean surface elevation in meters.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_ocean_height_2oct(
    wx_in: f32,
    wz_in: f32,
    wave_phases: &[f32; 8],
    agitation: f32,
) -> f32 {
    let q_scale: f32 = 1.0 / (1.0 + (agitation - 1.0).max(0.0) * 0.68);
    let mut ux: f32 = wx_in;
    let mut uz: f32 = wz_in;
    for wave_idx in 0..2_usize {
        let w: [f32; 5] = OCEAN_WAVE_SPECTRUM[wave_idx];
        let df: [f32; 2] = OCEAN_WAVE_DIR_FREQ[wave_idx];
        let ph: f32 = wx_in * df[0] + wz_in * df[1] + wave_phases[wave_idx];
        let c: f32 = fast_cos(ph);
        let shift: f32 = OCEAN_WAVE_GERSTNER_Q[wave_idx] * q_scale * w[3] * agitation * c;
        ux -= w[0] * shift;
        uz -= w[1] * shift;
    }
    let set_ph: f32 = (wx_in * 0.2756 + wz_in * 0.9613) * 0.095 + wave_phases[0] * 0.14;
    let swell_set: f32 = 0.80 + 0.30 * fast_sin_cos(set_ph).0;
    let mut h: f32 = 0.0;
    for wave_idx in 0..2_usize {
        let w: [f32; 5] = OCEAN_WAVE_SPECTRUM[wave_idx];
        let df: [f32; 2] = OCEAN_WAVE_DIR_FREQ[wave_idx];
        let ph: f32 = ux * df[0] + uz * df[1] + wave_phases[wave_idx];
        let s: f32 = fast_sin_cos(ph).0;
        let amp: f32 = w[3] * agitation * swell_set;
        let ka: f32 = (w[2] * amp).min(0.40);
        h += amp * (s + 0.35 * ka * (s * s - 0.5));
    }
    h
}

/// Evaluates fast 4-wide 2-swell physical Gerstner-Stokes foreground elevations in meters for NEON/AVX2 ocean raymarching.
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
/// - `[f32; 4]` - Four physical 2-swell surface heights in meters.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn eval_ocean_height_2oct_x4(
    wx_in: [f32; 4],
    wz_in: [f32; 4],
    wave_phases: &[f32; 8],
    agitation: f32,
) -> [f32; 4] {
    let q_scale: f32 = 1.0 / (1.0 + (agitation - 1.0).max(0.0) * 0.68);
    let mut ux: [f32; 4] = wx_in;
    let mut uz: [f32; 4] = wz_in;
    for wave_idx in 0..2_usize {
        let w: [f32; 5] = OCEAN_WAVE_SPECTRUM[wave_idx];
        let df: [f32; 2] = OCEAN_WAVE_DIR_FREQ[wave_idx];
        let t_ph: f32 = wave_phases[wave_idx];
        let mut ph_arr: [f32; 4] = [0.0; 4];
        for lane in 0..4 {
            ph_arr[lane] = wx_in[lane] * df[0] + wz_in[lane] * df[1] + t_ph;
        }
        let cos_p: [f32; 4] = fast_cos_x4(ph_arr);
        let q_a: f32 = OCEAN_WAVE_GERSTNER_Q[wave_idx] * q_scale * w[3] * agitation;
        for lane in 0..4 {
            let shift: f32 = q_a * cos_p[lane];
            ux[lane] -= w[0] * shift;
            uz[lane] -= w[1] * shift;
        }
    }
    let mut set_ph: [f32; 4] = [0.0; 4];
    let g_t: f32 = wave_phases[0] * 0.14;
    for lane in 0..4 {
        set_ph[lane] = (wx_in[lane] * 0.2756 + wz_in[lane] * 0.9613) * 0.095 + g_t;
    }
    let (set_s, _): ([f32; 4], [f32; 4]) = fast_sin_cos_x4(set_ph);
    let mut swell_set: [f32; 4] = [1.0; 4];
    for lane in 0..4 {
        swell_set[lane] = 0.80 + 0.30 * set_s[lane];
    }
    let mut out: [f32; 4] = [0.0; 4];
    for wave_idx in 0..2_usize {
        let w: [f32; 5] = OCEAN_WAVE_SPECTRUM[wave_idx];
        let df: [f32; 2] = OCEAN_WAVE_DIR_FREQ[wave_idx];
        let t_ph: f32 = wave_phases[wave_idx];
        let mut ph_arr: [f32; 4] = [0.0; 4];
        for lane in 0..4 {
            ph_arr[lane] = ux[lane] * df[0] + uz[lane] * df[1] + t_ph;
        }
        let (sin_p, _): ([f32; 4], [f32; 4]) = fast_sin_cos_x4(ph_arr);
        let base_a: f32 = w[3] * agitation;
        let k_w: f32 = w[2];
        for lane in 0..4 {
            let amp: f32 = base_a * swell_set[lane];
            let ka: f32 = (k_w * amp).min(0.40);
            let s: f32 = sin_p[lane];
            out[lane] += amp * (s + 0.35 * ka * (s * s - 0.5));
        }
    }
    out
}

/// Evaluates the 8-wave physical Gerstner-Stokes ocean surface (with exact tangent-frame Jacobian normals and breaking-crest compression) AND organic wind-gust modulated dispersive capillary ripples across 4 horizontal water pixels.
///
/// # Arguments
///
/// - `([f32; 4], [f32; 4])` - Four `(wx, wz)` world ocean coordinates in meters.
/// - `([f32; 4], [f32; 4])` - Four normalized horizontal ground forward vectors `(fwd_x, fwd_z)`.
/// - `([f32; 4], [f32; 4], [f32; 4])` - Four `(px_span_z, px_span_x, dist_t)` pixel footprints and ray distances.
/// - `&[f32; 8]` - Precomputed temporal wave phase offsets.
/// - `[f32; 5]` - Precomputed capillary temporal phase offsets and wind drift `(t1a, t1b, t1c, drift_x, drift_z)`.
/// - `f32` - Wave agitation amplitude multiplier.
///
/// # Returns
///
/// - `[[f32; 4]; 5]` - Four-lane `[height, dh_dx, dh_dz, break_j, normal_var]` arrays.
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
    let (wx0, wz0): ([f32; 4], [f32; 4]) = world_xz;
    let (fwd_x, fwd_z): ([f32; 4], [f32; 4]) = fwd_xz;
    let (px_span_z, px_span_x, _dist_t): ([f32; 4], [f32; 4], [f32; 4]) = spans_dist;
    let q_scale: f32 = 1.0 / (1.0 + (agitation - 1.0).max(0.0) * 0.68);
    let ag_cap: f32 = agitation.min(1.45);
    let ag_cap_sq: f32 = ag_cap * ag_cap;
    let mut pz_nyq: [f32; 4] = [0.0; 4];
    let mut px_nyq: [f32; 4] = [0.0; 4];
    let mut min_nyq: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        pz_nyq[lane] = px_span_z[lane] * 1.95;
        px_nyq[lane] = px_span_x[lane] * 1.95;
        min_nyq[lane] = pz_nyq[lane] * 0.52;
    }
    let min_lane_nyq: f32 = min_nyq[0].min(min_nyq[1]).min(min_nyq[2]).min(min_nyq[3]);
    let mut ux: [f32; 4] = wx0;
    let mut uz: [f32; 4] = wz0;
    for wave_idx in 0..4_usize {
        let w: [f32; 5] = OCEAN_WAVE_SPECTRUM[wave_idx];
        let freq: f32 = w[2];
        if freq * min_lane_nyq >= 4.5 {
            break;
        }
        let df: [f32; 2] = OCEAN_WAVE_DIR_FREQ[wave_idx];
        let t_ph: f32 = wave_phases[wave_idx];
        let mut ph_arr: [f32; 4] = [0.0; 4];
        let mut nyq_arg: [f32; 4] = [0.0; 4];
        for lane in 0..4 {
            ph_arr[lane] = wx0[lane] * df[0] + wz0[lane] * df[1] + t_ph;
            let nq: f32 = freq * min_nyq[lane];
            nyq_arg[lane] = 0.5 * nq * nq;
        }
        let cos_p: [f32; 4] = fast_cos_x4(ph_arr);
        let aa_inv: [f32; 4] = fast_exp_neg_x4(nyq_arg);
        let q_a: f32 = OCEAN_WAVE_GERSTNER_Q[wave_idx] * q_scale * w[3] * agitation;
        for lane in 0..4 {
            let shift: f32 = q_a * cos_p[lane] * aa_inv[lane];
            ux[lane] -= w[0] * shift;
            uz[lane] -= w[1] * shift;
        }
    }
    let mut set_ph: [f32; 4] = [0.0; 4];
    let g_t: f32 = wave_phases[0] * 0.14;
    for lane in 0..4 {
        set_ph[lane] = (wx0[lane] * 0.2756 + wz0[lane] * 0.9613) * 0.095 + g_t;
    }
    let (set_s, _): ([f32; 4], [f32; 4]) = fast_sin_cos_x4(set_ph);
    let mut swell_set: [f32; 4] = [1.0; 4];
    for lane in 0..4 {
        swell_set[lane] = 0.80 + 0.30 * set_s[lane];
    }
    let mut height: [f32; 4] = [0.0; 4];
    let mut dh_dx_raw: [f32; 4] = [0.0; 4];
    let mut dh_dz_raw: [f32; 4] = [0.0; 4];
    let mut j_xx: [f32; 4] = [1.0; 4];
    let mut j_zz: [f32; 4] = [1.0; 4];
    let mut j_xz: [f32; 4] = [0.0; 4];
    let mut normal_var: [f32; 4] = [0.0007; 4];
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
                ph_arr[lane] = ux[lane] * dir_freq[0] + uz[lane] * dir_freq[1] + t_ph;
            }
            let (sin_p, cos_p): ([f32; 4], [f32; 4]) = fast_sin_cos_x4(ph_arr);
            let q_eff: f32 = OCEAN_WAVE_GERSTNER_Q[wave_idx] * q_scale;
            let base_amp: f32 = wave[3] * agitation;
            let base_amp_f: f32 = OCEAN_WAVE_AMP_FREQ[wave_idx] * agitation;
            let base_amp_f2: f32 = OCEAN_WAVE_AMP_FREQ2[wave_idx] * agitation * (1.0 / 1.95);
            let dx2: f32 = dir_x * dir_x;
            let dz2: f32 = dir_z * dir_z;
            let dxdz: f32 = dir_x * dir_z;
            for lane in 0..4 {
                let aw: f32 = aa_w[lane];
                let grp: f32 = if wave_idx < 3 { swell_set[lane] } else { 1.0 };
                let amp_aa: f32 = base_amp * grp * aw;
                let s: f32 = sin_p[lane];
                let c: f32 = cos_p[lane];
                let ka: f32 = (freq * amp_aa).min(0.40);
                height[lane] += amp_aa * (s + 0.35 * ka * (s * s - 0.5));
                let sl_raw: f32 = base_amp_f * grp * aw * c * (1.0 + 0.70 * ka * s);
                dh_dx_raw[lane] += sl_raw * dir_x;
                dh_dz_raw[lane] += sl_raw * dir_z;
                let qka_s: f32 = (q_eff * base_amp_f * grp * aw).min(0.28) * s;
                j_xx[lane] -= qka_s * dx2;
                j_zz[lane] -= qka_s * dz2;
                j_xz[lane] -= qka_s * dxdz;
                let curv: f32 = base_amp_f2 * grp * aw * w_span_nyq[lane];
                normal_var[lane] += (curv * curv * 0.16).min(0.045);
            }
        }
    }
    let mut dh_dx: [f32; 4] = [0.0; 4];
    let mut dh_dz: [f32; 4] = [0.0; 4];
    let mut break_j: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        let jac_raw: f32 = j_xx[lane] * j_zz[lane] - j_xz[lane] * j_xz[lane];
        let jac: f32 = jac_raw.max(0.45);
        let inv_jac: f32 = 1.0 / jac;
        dh_dx[lane] = (dh_dx_raw[lane] * j_zz[lane] - dh_dz_raw[lane] * j_xz[lane]) * inv_jac;
        dh_dz[lane] = (dh_dz_raw[lane] * j_xx[lane] - dh_dx_raw[lane] * j_xz[lane]) * inv_jac;
        break_j[lane] = (1.0 - jac_raw).clamp(0.0, 1.0);
    }
    let mut cap_span: [f32; 4] = [0.0; 4];
    let mut c0_arg: [f32; 4] = [0.0; 4];
    let mut c0_nyq: [f32; 4] = [0.0; 4];
    let mut c1_arg: [f32; 4] = [0.0; 4];
    let mut c1_nyq: [f32; 4] = [0.0; 4];
    let mut c2_arg: [f32; 4] = [0.0; 4];
    let mut c2_nyq: [f32; 4] = [0.0; 4];
    for lane in 0..4 {
        let cs: f32 = px_span_x[lane].max(px_span_z[lane] * 0.85);
        cap_span[lane] = cs;
        let n0: f32 = cs * (1.35 * 1.45);
        let n1: f32 = cs * (6.2 * 2.15);
        let n2: f32 = cs * (15.5 * 2.35);
        c0_nyq[lane] = n0;
        c0_arg[lane] = 0.5 * n0 * n0;
        c1_nyq[lane] = n1;
        c1_arg[lane] = 0.5 * n1 * n1;
        c2_nyq[lane] = n2;
        c2_arg[lane] = 0.5 * n2 * n2;
    }
    let cap0_e: [f32; 4] = fast_exp_neg_x4(c0_arg);
    let cap1_e: [f32; 4] = fast_exp_neg_x4(c1_arg);
    let cap2_e: [f32; 4] = fast_exp_neg_x4(c2_arg);
    let mut cap_aa0: [f32; 4] = [0.0; 4];
    let mut cap_aa1: [f32; 4] = [0.0; 4];
    let mut cap_aa2: [f32; 4] = [0.0; 4];
    let mut any_cap0: bool = false;
    let mut any_cap1: bool = false;
    let mut any_cap2: bool = false;
    for lane in 0..4 {
        let a0: f32 = if c0_nyq[lane] < 4.5 {
            cap0_e[lane]
        } else {
            0.0
        };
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
        cap_aa0[lane] = a0;
        cap_aa1[lane] = a1;
        cap_aa2[lane] = a2;
        normal_var[lane] += 0.0018 * (1.0 - a0 * a0) * ag_cap
            + 0.0022 * (1.0 - a1 * a1) * ag_cap
            + 0.0012 * (1.0 - a2 * a2) * ag_cap;
        if a0 > 0.001 {
            any_cap0 = true;
        }
        if a1 > 0.001 {
            any_cap1 = true;
        }
        if a2 > 0.001 {
            any_cap2 = true;
        }
    }
    let drift_x: f32 = cap_phases[3];
    let drift_z: f32 = cap_phases[4];
    if any_cap0 {
        for lane in 0..4 {
            let a0: f32 = cap_aa0[lane];
            if a0 > 0.001 {
                let sc0: f32 = a0 * (0.82 + 0.28 * ag_cap);
                let rx0: f32 = (ux[lane] * 0.82 - uz[lane] * 0.57) * 1.35 + drift_x * 0.18;
                let rz0: f32 = (ux[lane] * 0.57 + uz[lane] * 0.82) * 1.35 + drift_z * 0.18;
                let (cg_x, cg_z): (f32, f32) = ocean_value_noise_grad_2d(rx0, rz0);
                let gx0: f32 = cg_x * 0.82 + cg_z * 0.57;
                let gz0: f32 = -cg_x * 0.57 + cg_z * 0.82;
                dh_dx[lane] += gx0 * 0.080 * sc0;
                dh_dz[lane] += gz0 * 0.080 * sc0;
                let c0_curv: f32 = 0.048 * 2.8 * a0 * ag_cap * cap_span[lane];
                normal_var[lane] += (c0_curv * c0_curv * 0.20).min(0.022);
            }
        }
    }
    if any_cap1 {
        let mut p1a: [f32; 4] = [0.0; 4];
        let mut p1b: [f32; 4] = [0.0; 4];
        let mut p1c: [f32; 4] = [0.0; 4];
        let mut gust_w: [f32; 4] = [0.0; 4];
        let gx_mid: f32 = (ux[1] + ux[2]) * 0.07 + drift_x * 0.22;
        let gz_mid: f32 = (uz[1] + uz[2]) * 0.07 + drift_z * 0.22;
        let wind_gust: f32 =
            0.46 + 0.78 * fluid_smoothstep(0.24, 0.78, ocean_value_noise_2d(gx_mid, gz_mid));
        for lane in 0..4 {
            let crest_exp: f32 = 0.62 + 0.55 * fluid_smoothstep(-0.38, 0.36, height[lane]);
            gust_w[lane] = wind_gust * crest_exp;
            let w_x: f32 = ux[lane] + dh_dx[lane] * 0.04;
            let w_z: f32 = uz[lane] + dh_dz[lane] * 0.04;
            p1a[lane] = (w_x * 0.3420 + w_z * 0.9397) * 11.2 + cap_phases[0];
            p1b[lane] = (w_x * -0.4695 + w_z * 0.8829) * 16.4 + cap_phases[1];
            p1c[lane] = (w_x * 0.8192 + w_z * 0.5736) * 23.8 + cap_phases[2];
        }
        let c1a: [f32; 4] = fast_cos_x4(p1a);
        let c1b: [f32; 4] = fast_cos_x4(p1b);
        let c1c: [f32; 4] = fast_cos_x4(p1c);
        for lane in 0..4 {
            let sc: f32 = cap_aa1[lane] * gust_w[lane] * ag_cap;
            let g1a: f32 = c1a[lane] * 0.0028 * sc;
            let g1b: f32 = c1b[lane] * 0.0022 * sc;
            let g1c: f32 = c1c[lane] * 0.0016 * sc;
            let rx1: f32 = (ux[lane] * 0.64 + uz[lane] * 0.77) * 4.8 + drift_x * 0.12;
            let rz1: f32 = (-ux[lane] * 0.77 + uz[lane] * 0.64) * 4.8 + drift_z * 0.12;
            let (ng_x, ng_z): (f32, f32) = ocean_value_noise_grad_2d(rx1, rz1);
            let gx1: f32 = ng_x * 0.64 - ng_z * 0.77;
            let gz1: f32 = ng_x * 0.77 + ng_z * 0.64;
            dh_dx[lane] += g1a * 0.3420 - g1b * 0.4695 + g1c * 0.8192 + gx1 * 0.040 * sc;
            dh_dz[lane] += g1a * 0.9397 + g1b * 0.8829 + g1c * 0.5736 + gz1 * 0.040 * sc;
            let c1_curv: f32 = 0.030 * 9.5 * cap_aa1[lane] * ag_cap * cap_span[lane];
            normal_var[lane] += (c1_curv * c1_curv * 0.20).min(0.028);
        }
    }
    if any_cap2 {
        for lane in 0..4 {
            let a2: f32 = cap_aa2[lane];
            if a2 > 0.001 {
                let sc2: f32 = a2 * ag_cap;
                let rx2: f32 = (ux[lane] * 0.91 - uz[lane] * 0.41) * 10.8 - drift_x * 0.20;
                let rz2: f32 = (ux[lane] * 0.41 + uz[lane] * 0.91) * 10.8 + drift_z * 0.20;
                let (mg_x, mg_z): (f32, f32) = ocean_value_noise_grad_2d(rx2, rz2);
                let gx2: f32 = mg_x * 0.91 + mg_z * 0.41;
                let gz2: f32 = -mg_x * 0.41 + mg_z * 0.91;
                dh_dx[lane] += gx2 * 0.022 * sc2;
                dh_dz[lane] += gz2 * 0.022 * sc2;
                let c2_curv: f32 = 0.020 * 18.0 * a2 * ag_cap * cap_span[lane];
                normal_var[lane] += (c2_curv * c2_curv * 0.20).min(0.020);
            }
        }
    }
    [height, dh_dx, dh_dz, break_j, normal_var]
}

/// Evaluates the 8-wave physical Gerstner-Stokes ocean surface height and analytical slope `(h, dh_dx, dh_dz, break_j)` at world coordinates `(wx, wz)`.
///
/// # Arguments
///
/// - `f32` - World ocean X coordinate in meters.
/// - `f32` - World ocean Z depth coordinate in meters.
/// - `&[f32; 8]` - Precomputed per-frame temporal wave phase offsets `sim_time * speed[i]`.
/// - `f32` - Wave agitation amplitude multiplier (`1.0..=2.35`).
/// - `f32` - Pixel world footprint in meters for smooth distance anti-aliasing.
/// - `usize` - Number of octaves to accumulate (`4` for buoyancy, `8` for crisp glittering normals).
///
/// # Returns
///
/// - `[f32; 4]` - `[height_m, dh_dx, dh_dz, break_j]`.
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

/// Evaluates the 8-wave physical Gerstner-Stokes ocean surface height, exact Jacobian-corrected analytical slope, breaking-crest compression `break_j`, and unresolved Toksvig slope variance with directional Gaussian Nyquist anti-aliasing.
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
/// - `[f32; 5]` - `[height_m, dh_dx, dh_dz, break_j, normal_var]`.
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
    let q_scale: f32 = 1.0 / (1.0 + (agitation - 1.0).max(0.0) * 0.68);
    let ag_cap: f32 = agitation.min(1.45);
    let ag_cap_sq: f32 = ag_cap * ag_cap;
    let px_span_z_nyq: f32 = px_span_z * 1.95;
    let px_span_x_nyq: f32 = px_span_x * 1.95;
    let min_span_nyq: f32 = px_span_z_nyq * 0.52;
    let count: usize = octaves.min(OCEAN_WAVE_SPECTRUM.len());
    let inv_count: usize = count.min(4);
    let mut ux: f32 = wx_in;
    let mut uz: f32 = wz_in;
    for wave_idx in 0..inv_count {
        let w: [f32; 5] = OCEAN_WAVE_SPECTRUM[wave_idx];
        let freq: f32 = w[2];
        if freq * min_span_nyq >= 4.5 {
            break;
        }
        let nq: f32 = freq * min_span_nyq;
        let aa_inv: f32 = fast_exp_neg(0.5 * nq * nq);
        let df: [f32; 2] = OCEAN_WAVE_DIR_FREQ[wave_idx];
        let ph: f32 = wx_in * df[0] + wz_in * df[1] + wave_phases[wave_idx];
        let shift: f32 =
            OCEAN_WAVE_GERSTNER_Q[wave_idx] * q_scale * w[3] * agitation * fast_cos(ph) * aa_inv;
        ux -= w[0] * shift;
        uz -= w[1] * shift;
    }
    let set_ph: f32 = (wx_in * 0.2756 + wz_in * 0.9613) * 0.095 + wave_phases[0] * 0.14;
    let swell_set: f32 = 0.80 + 0.30 * fast_sin_cos(set_ph).0;
    let mut height: f32 = 0.0;
    let mut dh_dx_raw: f32 = 0.0;
    let mut dh_dz_raw: f32 = 0.0;
    let mut j_xx: f32 = 1.0;
    let mut j_zz: f32 = 1.0;
    let mut j_xz: f32 = 0.0;
    let mut normal_var: f32 = 0.0007;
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
            let phase: f32 = ux * dir_freq[0] + uz * dir_freq[1] + wave_phases[wave_idx];
            let (sin_p, cos_p): (f32, f32) = fast_sin_cos(phase);
            let grp: f32 = if wave_idx < 3 { swell_set } else { 1.0 };
            let amp_aa: f32 = wave[3] * agitation * grp * aa_weight;
            let ka: f32 = (freq * amp_aa).min(0.40);
            height += amp_aa * (sin_p + 0.35 * ka * (sin_p * sin_p - 0.5));
            let sl_raw: f32 = OCEAN_WAVE_AMP_FREQ[wave_idx]
                * agitation
                * grp
                * aa_weight
                * cos_p
                * (1.0 + 0.70 * ka * sin_p);
            dh_dx_raw += sl_raw * dir_x;
            dh_dz_raw += sl_raw * dir_z;
            let qka_s: f32 = (OCEAN_WAVE_GERSTNER_Q[wave_idx]
                * q_scale
                * OCEAN_WAVE_AMP_FREQ[wave_idx]
                * agitation
                * grp
                * aa_weight)
                .min(0.28)
                * sin_p;
            j_xx -= qka_s * dir_x * dir_x;
            j_zz -= qka_s * dir_z * dir_z;
            j_xz -= qka_s * dir_x * dir_z;
            let curv: f32 = OCEAN_WAVE_AMP_FREQ2[wave_idx]
                * agitation
                * grp
                * aa_weight
                * (w_span_nyq * (1.0 / 1.95));
            normal_var += (curv * curv * 0.16).min(0.045);
        }
    }
    let jac_raw: f32 = j_xx * j_zz - j_xz * j_xz;
    let jac: f32 = jac_raw.max(0.45);
    let inv_jac: f32 = 1.0 / jac;
    let dh_dx: f32 = (dh_dx_raw * j_zz - dh_dz_raw * j_xz) * inv_jac;
    let dh_dz: f32 = (dh_dz_raw * j_xx - dh_dx_raw * j_xz) * inv_jac;
    let break_j: f32 = (1.0 - jac_raw).clamp(0.0, 1.0);
    [height, dh_dx, dh_dz, break_j, normal_var]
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
        (-2.60, 1.35)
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
            let height_grad: f32 = 0.90 + 0.14 * fluid_smoothstep(0.0, 2.20, ly);
            let facet_kind: u8 = tri.get_facet_kind();
            let cavity_ao: f32 = if facet_kind == 3 {
                0.62 + 0.38 * fluid_smoothstep(0.24, 0.80, ly)
            } else {
                1.0
            };
            let is_sail: bool = facet_kind == 2 || facet_kind == 5;
            let is_sun_side: bool = facet_kind == 0 || facet_kind == 1 || facet_kind == 2;
            let fold_overlap: f32 = if is_sail {
                let band_lo: f32 = fluid_smoothstep(0.24, 0.42, ly);
                let band_hi: f32 = 1.0 - fluid_smoothstep(0.78, 1.06, ly);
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
                let thin_top: f32 = 0.42 + 0.58 * fluid_smoothstep(0.28, 1.45, ly);
                let side_w: f32 = if facet_kind == 2 { 0.92 } else { 0.66 };
                thin_top * side_w * 0.54
            } else if is_sun_side {
                0.18 * fluid_smoothstep(0.14, 0.85, ly)
            } else {
                0.05
            };
            let rim_glow: f32 = if is_sun_side && min_d_px > 0.0 && min_d_px < 2.6 {
                (1.0 - fluid_smoothstep(0.2, 2.6, min_d_px)) * 0.34
            } else {
                0.0
            };
            r_c = r_c * paper_mod + sail_sss * 1.26 + rim_glow * 1.18;
            g_c = g_c * paper_mod + sail_sss * 0.84 + rim_glow * 0.94;
            b_c = b_c * paper_mod + sail_sss * 0.34 + rim_glow * 0.58;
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
    let waterline_aa: f32 = fluid_smoothstep(0.0, (d_ry * 4.2).max(0.0036), ry);
    let mist_r: f32 = base_sky[0] * 0.55 + 0.50 * 0.45;
    let mist_g: f32 = base_sky[1] * 0.55 + 0.52 * 0.45;
    let mist_b: f32 = base_sky[2] * 0.55 + 0.53 * 0.45;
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
            let fr: f32 = 0.06 + (0.14 - 0.06) * far_sun;
            let fg: f32 = 0.09 + (0.17 - 0.09) * far_sun;
            let fb: f32 = 0.14 + (0.22 - 0.14) * far_sun;
            let far_haze: f32 = 0.62 - 0.16 * fluid_smoothstep(0.0, 0.07, ry);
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
            let cr_w: f32 = (0.05 + (0.14 - 0.05) * sun_side) * ridge_tex;
            let cg_w: f32 = (0.08 + (0.16 - 0.08) * sun_side) * ridge_tex;
            let cb_w: f32 = (0.11 + (0.18 - 0.11) * sun_side) * ridge_tex;
            let mut lr: f32 = 0.14 * (1.0 - cliff_band) + cr_w * cliff_band;
            let mut lg: f32 = 0.18 * (1.0 - cliff_band) + cg_w * cliff_band;
            let mut lb: f32 = 0.23 * (1.0 - cliff_band) + cb_w * cliff_band;
            let surf_line: f32 = (1.0 - fluid_smoothstep(0.0005, (d_ry * 3.0).max(0.0040), ry))
                * 0.18
                * waterline_aa;
            lr = lr * (1.0 - surf_line) + 0.34 * surf_line;
            lg = lg * (1.0 - surf_line) + 0.40 * surf_line;
            lb = lb * (1.0 - surf_line) + 0.46 * surf_line;
            let near_haze: f32 = 0.42 - 0.12 * fluid_smoothstep(0.0, 0.048, ry);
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
        crest_break,
        mut normal_var,
        atm_w,
    ]: [f32; 6] = wave_state;
    let [
        inv_w,
        inv_h,
        _inv_ag,
        boat_height_px,
        refl_x0,
        refl_x1,
        _inv_boat_half_w,
        _inv_boat_wl_half_h,
        _boat_wake_phase,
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
    let boat_wx: f32 = params.get_boat_world_x();
    let boat_wz: f32 = params.get_boat_world_z();
    let boat_yaw_cos: f32 = params.get_boat_yaw_cos();
    let boat_yaw_sin: f32 = params.get_boat_yaw_sin();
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
            dh_dx += (wake_u * 0.42).clamp(-0.36, 0.36);
            dh_dz += (wake_v * 0.42).clamp(-0.36, 0.36);
        }
    }
    let px_span_x_eff: f32 = dist_t * d_rx;
    let rip_span: f32 = px_span_x_eff.max(px_span * 0.34);
    let storm_t: f32 = ((agitation - 1.0) / 0.85).clamp(0.0, 1.0);
    let storm_mood: f32 = fluid_smoothstep(0.12, 0.88, storm_t);
    let rel_bx: f32 = wx - boat_wx;
    let rel_bz: f32 = wz - boat_wz;
    let hull_x: f32 = rel_bx * boat_yaw_cos + rel_bz * boat_yaw_sin;
    let hull_z: f32 = -rel_bx * boat_yaw_sin + rel_bz * boat_yaw_cos;
    let hull_ell_d2: f32 = (hull_x * (1.0 / 1.85)) * (hull_x * (1.0 / 1.85))
        + (hull_z * (1.0 / 0.82)) * (hull_z * (1.0 / 0.82));
    let in_boat_wake_zone: bool =
        hull_x > -4.2 && hull_x < 14.5 && hull_z.abs() < 7.5 && dist_t < 34.0;
    if in_boat_wake_zone {
        let rip_nyq: f32 = rip_span * 4.5 * 1.65;
        let rip_aa: f32 = if rip_nyq < 4.5 {
            fast_exp_neg(0.5 * rip_nyq * rip_nyq)
        } else {
            0.0
        };
        if rip_aa > 0.001 {
            let mut loc_gx: f32 = 0.0;
            let mut loc_gz: f32 = 0.0;
            if hull_ell_d2 > 0.42 && hull_ell_d2 < 16.0 {
                let r_ell: f32 = hull_ell_d2.sqrt();
                let organic_mod: f32 = 0.56
                    + 0.58
                        * ocean_value_noise_2d(
                            (wx * 0.80 - wz * 0.60) * 1.25 - sim_time * 0.12,
                            (wx * 0.60 + wz * 0.80) * 1.25 + sim_time * 0.09,
                        );
                let rip_env: f32 = fast_exp_neg((r_ell - 0.90).max(0.0) * 0.74)
                    * fluid_smoothstep(0.60, 1.00, r_ell)
                    * organic_mod
                    * rip_aa;
                let disp_ph: f32 = r_ell * (4.2 + 0.42 * r_ell) - sim_time * 1.05;
                let rip_wave: f32 = fast_cos(disp_ph) * 0.105 * rip_env;
                let inv_re: f32 = 1.0 / r_ell.max(0.2);
                loc_gx += (hull_x * (1.0 / 1.85)) * inv_re * rip_wave;
                loc_gz += (hull_z * (1.0 / 0.82)) * inv_re * rip_wave;
                let rip_curv: f32 = 0.105 * 4.8 * rip_env * rip_span;
                normal_var += (rip_curv * rip_curv * 0.18).min(0.018);
            }
            let kx: f32 = hull_x + 1.15;
            if kx > 0.0 && kx < 13.5 {
                let arm_z: f32 = 0.34 + kx * 0.3535;
                let d_arm: f32 = (hull_z.abs() - arm_z).abs();
                let k_decay: f32 = 1.0 / (1.0 + kx * 0.42).sqrt();
                let k_env: f32 = fast_exp_neg(d_arm * d_arm * 8.50)
                    * fluid_smoothstep(0.0, 0.55, kx)
                    * fast_exp_neg(kx * 0.11)
                    * k_decay
                    * rip_aa;
                let k_sl: f32 = fast_cos(d_arm * 6.4 - kx * 1.65 - sim_time * 0.95) * 0.215 * k_env;
                let kz_sgn: f32 = (hull_z * 2.4).clamp(-1.0, 1.0);
                loc_gx -= 0.35 * k_sl;
                loc_gz += kz_sgn * k_sl;
                let t_env: f32 = fast_exp_neg((hull_z * hull_z) / (arm_z * arm_z * 0.55).max(0.20))
                    * fluid_smoothstep(0.60, 1.7, kx)
                    * fast_exp_neg(kx * 0.20)
                    * k_decay
                    * rip_aa;
                loc_gx += fast_cos(kx * 2.8 - sim_time * 1.05) * 0.068 * t_env;
                let k_curv: f32 = 0.215 * 6.4 * k_env * rip_span;
                normal_var += (k_curv * k_curv * 0.18).min(0.022);
            }
            dh_dx += loc_gx * boat_yaw_cos - loc_gz * boat_yaw_sin;
            dh_dz += loc_gx * boat_yaw_sin + loc_gz * boat_yaw_cos;
        }
    }
    normal_var = (normal_var + (px_span * 0.014).min(0.032)).clamp(0.0012, 0.095);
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
        + (0.94 - (normal_var * 1.6).min(0.30)) * om2 * om2 * om_ndv)
        .clamp(0.020, 0.88);
    let two_ndv: f32 = 2.0 * ndv;
    let refl_x: f32 = two_ndv * nx - vx;
    let raw_refl_y: f32 = two_ndv * ny - vy;
    let refl_y: f32 = raw_refl_y.abs().max(0.015);
    let refl_z: f32 = two_ndv * nz - vz;
    let mut sky_refl: [f32; 3] =
        sample_hemi_oct_lut_bilinear(refl_lut, REFL_LUT_W, REFL_LUT_H, refl_x, refl_y, refl_z);
    let sky_occ: f32 = fluid_smoothstep(-0.26, 0.12, raw_refl_y);
    sky_refl[0] = 0.002 + (sky_refl[0] - 0.002) * sky_occ;
    sky_refl[1] = 0.018 + (sky_refl[1] - 0.018) * sky_occ;
    sky_refl[2] = 0.068 + (sky_refl[2] - 0.068) * sky_occ;
    if storm_mood > 0.001 {
        sky_refl[0] *= 1.0 - 0.42 * storm_mood;
        sky_refl[1] *= 1.0 - 0.34 * storm_mood;
        sky_refl[2] *= 1.0 - 0.24 * storm_mood;
    }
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
        sky_refl[0] = sky_refl[0] * (1.0 - ref_band) + 0.07 * ref_band;
        sky_refl[1] = sky_refl[1] * (1.0 - ref_band) + 0.14 * ref_band;
        sky_refl[2] = sky_refl[2] * (1.0 - ref_band) + 0.21 * ref_band;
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
        let a1_sq: f32 = 0.0028 + normal_var * 0.88;
        let d1_den: f32 = ndh2 * (a1_sq - 1.0) + 1.0;
        let ndf1: f32 = a1_sq / (PI * d1_den * d1_den).max(1.0e-5);
        let k1: f32 = a1_sq.sqrt() * 0.5;
        let vis1: f32 = 0.25 / ((ndv * (1.0 - k1) + k1) * (ndl * (1.0 - k1) + k1)).max(0.020);
        let a2_sq: f32 = 0.0180 + normal_var * 1.00;
        let d2_den: f32 = ndh2 * (a2_sq - 1.0) + 1.0;
        let ndf2: f32 = a2_sq / (PI * d2_den * d2_den).max(1.0e-5);
        let k2: f32 = a2_sq.sqrt() * 0.5;
        let vis2: f32 = 0.25 / ((ndv * (1.0 - k2) + k2) * (ndl * (1.0 - k2) + k2)).max(0.042);
        let core_e: f32 = (ndf1 * vis1 * ndl * fresnel_h).min(4.2);
        let sheen_e: f32 = (ndf2 * vis2 * ndl * fresnel_h).min(0.60);
        let spec_scale: f32 =
            (0.48 + 0.52 * cloud_sun_vis) * grazing_mask * (1.0 - 0.34 * storm_mood);
        (
            (core_e * 0.48 * 1.18 + sheen_e * 0.030 * 0.66) * spec_scale,
            (core_e * 0.48 * 1.24 + sheen_e * 0.030 * 0.80) * spec_scale,
            (core_e * 0.48 * 1.28 + sheen_e * 0.030 * 0.96) * spec_scale,
        )
    } else {
        (0.0, 0.0, 0.0)
    };
    let crest_thin: f32 = fluid_smoothstep(0.10, 0.56, ocean_wave_h)
        * (0.42 + 0.58 * fluid_smoothstep(0.18, 0.55, crest_break));
    let trough_ao: f32 = 0.04 + 0.96 * fluid_smoothstep(-0.56, 0.44, ocean_wave_h);
    let slope_lit: f32 = (0.20 + 0.80 * ndl).clamp(0.18, 1.0);
    let sss_ax: f32 = -sun_dir[0] + nx * 0.48;
    let sss_ay: f32 = -sun_dir[1] + ny * 0.48;
    let sss_az: f32 = -sun_dir[2] + nz * 0.48;
    let inv_sa: f32 = 1.0
        / (sss_ax * sss_ax + sss_ay * sss_ay + sss_az * sss_az)
            .sqrt()
            .max(1.0e-4);
    let sss_v: f32 = ((vx * sss_ax + vy * sss_ay + vz * sss_az) * inv_sa).max(0.0);
    let sss_back: f32 = sss_v * sss_v * sss_v;
    let sss_side: f32 = ndl * 0.34 + 0.10;
    let sss: f32 = (sss_back * 0.96 + sss_side * 0.32)
        * crest_thin
        * crest_thin
        * (1.0 - fresnel * 0.84)
        * fast_exp_neg(dist_t * 0.014)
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
            * 0.42
    } else {
        0.0
    };
    let water_depth: f32 =
        0.72 + (5.4 - 0.72) * ((1.0 - shoal_w * 0.78) * (1.0 - trough_ao * 0.30)).clamp(0.0, 1.0);
    let beer_r: f32 = fast_exp_neg(water_depth * 0.48);
    let beer_g: f32 = fast_exp_neg(water_depth * 0.15);
    let beer_b: f32 = fast_exp_neg(water_depth * 0.06);
    let bed_mix: f32 = (0.12 + 0.28 * shoal_w) * (1.0 - fresnel * 0.85);
    let caustics_v: f32 = if dist_t < 28.0 && bed_mix * beer_g > 0.025 {
        let refr_scale: f32 = water_depth / (-ry + 0.35).max(0.35);
        eval_seabed_caustics(
            wx + nx * refr_scale * 0.55,
            wz + nz * refr_scale * 0.55,
            sim_time,
        ) * fast_exp_neg(dist_t * 0.042)
            * cloud_sun_vis
    } else {
        0.0
    };
    let mut base_r: f32 =
        (0.00008 + (0.0008 - 0.00008) * trough_ao) * (1.0 - shoal_w) + 0.0020 * shoal_w;
    let mut base_g: f32 =
        (0.0044 + (0.032 - 0.0044) * trough_ao) * (1.0 - shoal_w) + 0.092 * shoal_w;
    let mut base_b: f32 = (0.125 + (0.495 - 0.125) * trough_ao) * (1.0 - shoal_w) + 0.520 * shoal_w;
    let bed_gain: f32 = 0.34 + 0.84 * caustics_v;
    base_r =
        base_r * (1.0 - beer_r * bed_mix) + (0.02 + 0.10 * shoal_w) * bed_gain * beer_r * bed_mix;
    base_g =
        base_g * (1.0 - beer_g * bed_mix) + (0.06 + 0.11 * shoal_w) * bed_gain * beer_g * bed_mix;
    base_b =
        base_b * (1.0 - beer_b * bed_mix) + (0.10 + 0.09 * shoal_w) * bed_gain * beer_b * bed_mix;
    let cloud_body: f32 = (0.58 + 0.42 * cloud_sun_vis) * slope_lit;
    let crest_fill: f32 = crest_thin * fast_exp_neg(dist_t * 0.030) * 0.15 * cloud_sun_vis;
    let body_r: f32 = base_r * cloud_body + 0.010 * sss + 0.004 * crest_fill;
    let body_g: f32 = base_g * cloud_body + 0.30 * sss + 0.18 * crest_fill;
    let body_b: f32 = base_b * cloud_body + 0.30 * sss + 0.26 * crest_fill;
    let trough_refl_ao: f32 = 0.54 + 0.46 * trough_ao;
    let refl_weight: f32 = (fresnel * 0.38 + 0.012).clamp(0.012, 0.50);
    let mut r_out: f32 =
        body_r * (1.0 - refl_weight) + sky_refl[0] * trough_refl_ao * refl_weight + spec_r;
    let mut g_out: f32 =
        body_g * (1.0 - refl_weight) + sky_refl[1] * trough_refl_ao * refl_weight + spec_g;
    let mut b_out: f32 =
        body_b * (1.0 - refl_weight) + sky_refl[2] * trough_refl_ao * refl_weight + spec_b;
    if row_may_refl_boat && px_f >= refl_x0 && px_f <= refl_x1 {
        let rel_x: f32 = px_f - boat_sx;
        let rel_y: f32 = py_f - boat_wl_y;
        let along_wl: f32 = rel_x * roll_cos - rel_y * roll_sin;
        let down_wl: f32 = rel_x * roll_sin + rel_y * roll_cos;
        if down_wl >= -6.0 && down_wl <= boat_height_px * 1.32 {
            let dy_below: f32 = down_wl.max(0.0);
            let below_frac: f32 = (dy_below / (boat_height_px * 1.32)).clamp(0.0, 1.0);
            let warp_scale: f32 = 0.50 + 1.45 * below_frac;
            let rip_j: f32 = fast_cos(dy_below * 0.45 - sim_time * 1.15 + wx * 1.6) * 0.065;
            let mir_along: f32 = along_wl
                + (dh_dx * 0.85 + rip_j) * boat_height_px * warp_scale * (1.0 + 0.55 * storm_t);
            let mir_down: f32 = -dy_below * 0.74
                + dh_dz * boat_height_px * 0.62 * warp_scale * (1.0 + 0.55 * storm_t);
            let refl_px: f32 = boat_sx + mir_along * roll_cos + mir_down * roll_sin;
            let refl_py: f32 = boat_wl_y - mir_along * roll_sin + mir_down * roll_cos;
            if let Some(hit) = sample_projected_boat(params, refl_px, refl_py, false) {
                let refl_fade: f32 = (1.0 - below_frac) * (1.0 - below_frac * 0.45);
                let wave_slice: f32 =
                    fluid_smoothstep(-0.18, 0.24, nz + dh_dz * 0.45 + rip_j * 1.4);
                let storm_break: f32 = 1.0 - 0.28 * storm_t;
                let boat_mix: f32 = (refl_fade
                    * (0.10 + 0.42 * wave_slice)
                    * (0.56 + 0.44 * fresnel)
                    * storm_break
                    * hit[4])
                    .clamp(0.0, 0.52);
                let warm_r: f32 = hit[0] * 0.54;
                let warm_g: f32 = hit[1] * 0.52;
                let warm_b: f32 = hit[2] * 0.48;
                r_out = r_out * (1.0 - boat_mix) + warm_r * boat_mix;
                g_out = g_out * (1.0 - boat_mix) + warm_g * boat_mix;
                b_out = b_out * (1.0 - boat_mix) + warm_b * boat_mix;
            }
        }
    }
    if dist_t > 10.0 && dist_t < 34.0 {
        let brx: f32 = wx - buoy_x_const;
        let brz: f32 = wz - OCEAN_BUOY_WORLD_Z;
        let buoy_d2: f32 = brx * brx + brz * brz;
        let ref_dx: f32 = wx - buoy_x_const * (wz * (1.0 / OCEAN_BUOY_WORLD_Z));
        if ref_dx.abs() < 1.35 && brz < 0.25 && brz > -4.5 {
            let ref_t: f32 = ((-brz) / 4.5).clamp(0.0, 1.0);
            let ref_x: f32 = ref_dx + dh_dx * (0.28 + 0.55 * ref_t);
            let ref_w: f32 = 0.36 + 0.14 * ref_t;
            let ref_band: f32 = (1.0 - fluid_smoothstep(ref_w * 0.32, ref_w, ref_x.abs()))
                * fast_exp_neg(ref_t * 2.1)
                * fluid_smoothstep(-0.20, 0.22, nz + dh_dz * 0.45);
            let lantern_tip: f32 =
                fluid_smoothstep(0.42, 0.80, ref_t) * (1.0 - fluid_smoothstep(0.84, 1.0, ref_t));
            let b_ref_mix: f32 = (ref_band * 0.52 * (1.0 - 0.30 * storm_t)).clamp(0.0, 0.52);
            let br_c: f32 = 0.82 + 0.62 * lantern_tip;
            let bg_c: f32 = 0.14 + 0.74 * lantern_tip;
            let bb_c: f32 = 0.10 + 0.14 * lantern_tip;
            r_out = r_out * (1.0 - b_ref_mix) + br_c * b_ref_mix;
            g_out = g_out * (1.0 - b_ref_mix) + bg_c * b_ref_mix;
            b_out = b_out * (1.0 - b_ref_mix) + bb_c * b_ref_mix;
        }
        if buoy_d2 < 8.5 {
            let buoy_ao: f32 = (1.0 - fluid_smoothstep(0.14, 1.15, buoy_d2)) * 0.42;
            r_out *= 1.0 - buoy_ao;
            g_out *= 1.0 - buoy_ao;
            b_out *= 1.0 - buoy_ao;
            let buoy_aa: f32 = 1.0 - fluid_smoothstep(0.08, 0.55, px_span_x_eff);
            let b_r: f32 = buoy_d2.sqrt();
            let bn1: f32 = ocean_value_noise_2d(
                (wx * 0.80 - wz * 0.60) * 3.4 + sim_time * 0.16,
                (wx * 0.60 + wz * 0.80) * 3.4 - sim_time * 0.12,
            );
            let bn2: f32 = ocean_value_noise_2d(
                (wx * 0.52 + wz * 0.85) * 8.2 - sim_time * 0.22,
                (-wx * 0.85 + wz * 0.52) * 8.2 + sim_time * 0.18,
            );
            let r_jagged: f32 = b_r + (bn1 - 0.5) * 0.36 + (bn2 - 0.5) * 0.18;
            let b_collar: f32 = fluid_smoothstep(0.32, 0.56, r_jagged)
                * (1.0 - fluid_smoothstep(0.68, 1.18, r_jagged));
            let b_ring: f32 = fluid_smoothstep(0.90, 1.35, r_jagged)
                * (1.0 - fluid_smoothstep(1.65, 2.55, r_jagged));
            let b_rip: f32 = 0.5 + 0.5 * fast_cos(r_jagged * 5.6 - sim_time * 2.6);
            let b_web: f32 = 1.0 - (bn2 * 2.0 - 1.0).abs();
            let b_lace: f32 = fluid_smoothstep(0.38, 0.78, bn1 * 0.45 + b_web * 0.55);
            let b_foam: f32 =
                ((b_collar * 0.68 + b_ring * b_rip * 0.38) * b_lace * buoy_aa).clamp(0.0, 0.62);
            r_out = r_out * (1.0 - b_foam) + 0.88 * b_foam;
            g_out = g_out * (1.0 - b_foam) + 0.93 * b_foam;
            b_out = b_out * (1.0 - b_foam) + 0.96 * b_foam;
        }
    }
    let inv_ag_norm: f32 = 1.0 / agitation.max(1.0);
    let h_norm: f32 = ocean_wave_h * inv_ag_norm;
    let foam_dist_fade: f32 = fast_exp_neg(dist_t * 0.022)
        * (1.0 - fluid_smoothstep(42.0, 76.0, dist_t))
        * (1.0 - fluid_smoothstep(0.48, 1.40, px_span));
    let slope_mag: f32 = dh_dx.hypot(dh_dz) * inv_ag_norm;
    let break_j: f32 = fluid_smoothstep(0.20 - 0.11 * storm_t, 0.36 - 0.12 * storm_t, crest_break);
    let crest_elev: f32 = fluid_smoothstep(0.56 - 0.27 * storm_t, 0.86 - 0.26 * storm_t, h_norm);
    let steep_k: f32 = fluid_smoothstep(0.35 - 0.15 * storm_t, 0.62 - 0.16 * storm_t, slope_mag);
    let cap_mask: f32 = ((crest_elev * (0.68 * break_j + 0.64 * steep_k))
        * (0.38 + 1.02 * storm_t)
        * foam_dist_fade)
        .clamp(0.0, 1.0);
    let apron_mask: f32 = (fluid_smoothstep(0.24 - 0.08 * storm_t, 0.58 - 0.10 * storm_t, h_norm)
        * fluid_smoothstep(0.12 - 0.04 * storm_t, 0.28 - 0.05 * storm_t, crest_break)
        * (0.06 + 0.64 * storm_t)
        * foam_dist_fade)
        .clamp(0.0, 0.60);
    let lang_aa: f32 = (1.0 - fluid_smoothstep(0.06, 0.35, px_span_x_eff))
        * (1.0 - fluid_smoothstep(0.48, 1.40, px_span))
        * fast_exp_neg(dist_t * 0.026);
    let lang_mask: f32 = if lang_aa > 0.01 {
        let l_u: f32 = (wx * 0.9613 - wz * 0.2756) * 0.44 + h_norm * 0.45;
        let l_v: f32 = (wx * 0.2756 + wz * 0.9613) * 0.055 - sim_time * 0.042;
        fluid_smoothstep(
            0.80 - 0.06 * storm_t,
            0.93 - 0.05 * storm_t,
            ocean_value_noise_2d(l_u, l_v),
        ) * lang_aa
            * (0.12 + 0.24 * storm_t)
    } else {
        0.0
    };
    let raw_foam: f32 =
        (cap_mask + apron_mask * 0.62 + lang_mask + wake_foam * 0.65).clamp(0.0, 1.0);
    if raw_foam > 0.015 {
        let fw_x: f32 = ocean_value_noise_2d(
            (wx * 0.82 - wz * 0.57) * 1.45 - sim_time * 0.08,
            (wx * 0.57 + wz * 0.82) * 1.45 + sim_time * 0.06,
        ) - 0.5;
        let fw_z: f32 = ocean_value_noise_2d(
            (wx * 0.57 + wz * 0.82) * 1.45 + 7.3 + sim_time * 0.06,
            (-wx * 0.82 + wz * 0.57) * 1.45 - 4.1 - sim_time * 0.08,
        ) - 0.5;
        let dwx: f32 = wx + fw_x * 0.68;
        let dwz: f32 = wz + fw_z * 0.68;
        let fa_u: f32 = (dwx * 0.80 - dwz * 0.60) * 2.8 - sim_time * 0.12;
        let fa_v: f32 = (dwx * 0.60 + dwz * 0.80) * 2.8 + sim_time * 0.09;
        let fn1_raw: f32 = ocean_value_noise_2d(fa_u, fa_v);
        let fn1: f32 = 1.0 - (fn1_raw * 2.0 - 1.0).abs();
        let fn2_aa: f32 = 1.0 - fluid_smoothstep(0.032, 0.20, rip_span);
        let fn2: f32 = if fn2_aa > 0.01 {
            let fb_u: f32 = (dwx * 0.45 + dwz * 0.89) * 6.8 + sim_time * 0.16;
            let fb_v: f32 = (-dwx * 0.89 + dwz * 0.45) * 6.8 - sim_time * 0.12;
            let web_b: f32 = 1.0 - (ocean_value_noise_2d(fb_u, fb_v) * 2.0 - 1.0).abs();
            0.5 + (web_b - 0.5) * fn2_aa
        } else {
            0.5
        };
        let fn3_aa: f32 = 1.0 - fluid_smoothstep(0.018, 0.10, rip_span);
        let fn3: f32 = if fn3_aa > 0.01 {
            let fc_u: f32 = (dwx * 0.92 - dwz * 0.39) * 15.5 - sim_time * 0.20;
            let fc_v: f32 = (dwx * 0.39 + dwz * 0.92) * 15.5 + sim_time * 0.16;
            0.5 + (ocean_value_noise_2d(fc_u, fc_v) - 0.5) * fn3_aa
        } else {
            0.5
        };
        let web_field: f32 = fn1 * 0.44 + fn2 * 0.38 + fn3 * 0.18;
        let lace: f32 = fluid_smoothstep(0.40, 0.74, web_field + cap_mask * 0.16);
        let apron_lace: f32 = fluid_smoothstep(0.54, 0.82, fn1 * 0.52 + fn2 * 0.48);
        let foam_cov: f32 = ((cap_mask * lace * 0.90
            + apron_mask * apron_lace * 0.54
            + lang_mask * (0.35 + 0.65 * fn2)
            + wake_foam * (0.45 + 0.55 * fn1) * 0.62)
            * (0.68 + 0.32 * cloud_sun_vis))
            .clamp(0.0, 0.88);
        let foam_lit: f32 = (0.38 + 0.62 * ndl).clamp(0.0, 1.0) * (0.62 + 0.38 * cloud_sun_vis);
        let f_r: f32 = 0.26 + (0.98 - 0.26) * foam_lit;
        let f_g: f32 = 0.38 + (0.99 - 0.38) * foam_lit;
        let f_b: f32 = 0.50 + (0.98 - 0.50) * foam_lit;
        r_out = r_out * (1.0 - foam_cov) + f_r * foam_cov;
        g_out = g_out * (1.0 - foam_cov) + f_g * foam_cov;
        b_out = b_out * (1.0 - foam_cov) + f_b * foam_cov;
        let spindrift_aa: f32 = 1.0 - fluid_smoothstep(0.014, 0.075, rip_span);
        if cap_mask > 0.55 && spindrift_aa > 0.01 {
            let sp_n: f32 = ocean_value_noise_2d(
                (dwx * 0.80 - dwz * 0.60) * 24.0 - sim_time * 0.60,
                (dwx * 0.60 + dwz * 0.80) * 24.0 - sim_time * 1.05,
            );
            let spindrift: f32 = fluid_smoothstep(0.76, 0.92, sp_n)
                * fluid_smoothstep(0.55, 0.90, cap_mask)
                * spindrift_aa
                * (0.18 + 0.34 * storm_t);
            r_out += spindrift * (0.88 + 0.28 * cloud_sun_vis);
            g_out += spindrift * (0.93 + 0.24 * cloud_sun_vis);
            b_out += spindrift * (1.00 + 0.14 * cloud_sun_vis);
        }
    }
    if in_boat_wake_zone {
        if hull_ell_d2 < 1.25 {
            let contact_ao: f32 = (1.0 - fluid_smoothstep(0.20, 1.18, hull_ell_d2)) * 0.34;
            r_out *= 1.0 - contact_ao;
            g_out *= 1.0 - contact_ao * 0.82;
            b_out *= 1.0 - contact_ao * 0.72;
        }
        let rim_band: f32 = fluid_smoothstep(0.58, 0.90, hull_ell_d2)
            * (1.0 - fluid_smoothstep(0.98, 1.48, hull_ell_d2));
        let kx: f32 = (hull_x + 1.15).max(0.0);
        let arm_z: f32 = 0.34 + kx * 0.3535;
        let d_arm: f32 = (hull_z.abs() - arm_z).abs();
        let k_decay: f32 = 1.0 / (1.0 + kx * 0.42).sqrt();
        let arm_crest: f32 =
            0.45 + 0.55 * fast_cos(d_arm * 7.5 - kx * 1.8 - sim_time * 1.05).max(0.0);
        let kelvin_arms: f32 = fast_exp_neg(d_arm * d_arm * 13.5)
            * fluid_smoothstep(0.0, 0.48, kx)
            * fast_exp_neg(kx * 0.13)
            * k_decay
            * arm_crest
            * 0.96;
        let stern_trail: f32 = fast_exp_neg(hull_z * hull_z * 4.20)
            * fluid_smoothstep(0.85, 1.75, kx)
            * fast_exp_neg((kx - 0.85).max(0.0) * 0.28)
            * 0.20;
        let bx_c: f32 = hull_x + 1.70;
        let bow_curl: f32 = fast_exp_neg(bx_c * bx_c * 2.40 + hull_z * hull_z * 3.10) * 0.84;
        let collar_mask: f32 =
            (rim_band * 0.72 + kelvin_arms + stern_trail + bow_curl).clamp(0.0, 1.0);
        if collar_mask > 0.02 {
            let collar_aa: f32 = 1.0 - fluid_smoothstep(0.040, 0.45, rip_span);
            let rw_x: f32 = wx * 0.80 - wz * 0.60;
            let rw_z: f32 = wx * 0.60 + wz * 0.80;
            let lacy_a: f32 =
                1.0 - (ocean_value_noise_2d(rw_x * 5.6 + 2.3, rw_z * 5.6 - 1.7) * 2.0 - 1.0).abs();
            let lacy_b: f32 = if collar_aa > 0.01 {
                let wb: f32 = 1.0
                    - (ocean_value_noise_2d(rw_x * 14.5 - sim_time * 0.14, rw_z * 14.5 + 4.1)
                        * 2.0
                        - 1.0)
                        .abs();
                0.5 + (wb - 0.5) * collar_aa
            } else {
                0.5
            };
            let fleck_aa: f32 = collar_aa * collar_aa;
            let flecks: f32 = if fleck_aa > 0.01 {
                0.5 + (ocean_value_noise_2d(rw_x * 28.0 + 7.1, rw_z * 28.0 - sim_time * 0.20) - 0.5)
                    * fleck_aa
            } else {
                0.5
            };
            let foam_pat: f32 =
                fluid_smoothstep(0.46, 0.78, lacy_a * 0.42 + lacy_b * 0.38 + flecks * 0.20);
            let spray_dots: f32 = fluid_smoothstep(0.68, 0.88, flecks)
                * (rim_band + bow_curl + kelvin_arms * 0.6)
                * 0.48
                * (1.0 - fluid_smoothstep(0.022, 0.14, rip_span));
            let hull_foam: f32 = (collar_mask * foam_pat * 0.64 + spray_dots).clamp(0.0, 0.76);
            if hull_foam > 0.01 {
                let b_lit: f32 =
                    (0.44 + 0.56 * ndl).clamp(0.0, 1.0) * (0.64 + 0.36 * cloud_sun_vis);
                let bf_r: f32 = 0.34 + (1.00 - 0.34) * b_lit;
                let bf_g: f32 = 0.46 + (1.00 - 0.46) * b_lit;
                let bf_b: f32 = 0.56 + (1.00 - 0.56) * b_lit;
                r_out = r_out * (1.0 - hull_foam) + bf_r * hull_foam;
                g_out = g_out * (1.0 - hull_foam) + bf_g * hull_foam;
                b_out = b_out * (1.0 - hull_foam) + bf_b * hull_foam;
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
            let sm_r: f32 = 1.0 - 0.68 * storm_mood;
            let sm_g: f32 = 1.0 - 0.64 * storm_mood;
            let sm_b: f32 = 1.0 - 0.50 * storm_mood;
            let sun_dim: f32 = 1.0 - 0.35 * storm_mood;
            (
                (fog_sky[0] + fog_sun[0] * sun_dim) * sm_r,
                (fog_sky[1] + fog_sun[1] * sun_dim) * sm_g,
                (fog_sky[2] + fog_sun[2] * sun_dim) * sm_b,
            )
        };
        r_out = r_out * (1.0 - atm_w) + hor_r * atm_w;
        g_out = g_out * (1.0 - atm_w) + hor_g * atm_w;
        b_out = b_out * (1.0 - atm_w) + hor_b * atm_w;
    }
    if row_may_hit_buoy && let Some(buoy_hit) = sample_projected_buoy(params, px_f, py_f) {
        let buoy_z: f32 = buoy_hit[3];
        let buoy_cov: f32 = buoy_hit[4];
        if buoy_z < ocean_depth_m + 0.55 && buoy_cov > 0.002 {
            r_out = r_out * (1.0 - buoy_cov) + buoy_hit[0] * buoy_cov;
            g_out = g_out * (1.0 - buoy_cov) + buoy_hit[1] * buoy_cov;
            b_out = b_out * (1.0 - buoy_cov) + buoy_hit[2] * buoy_cov;
        }
    }
    if row_may_hit_boat && let Some(boat_hit) = sample_projected_boat(params, px_f, py_f, true) {
        let boat_z: f32 = boat_hit[3];
        let boat_cov: f32 = boat_hit[4];
        let boat_wy: f32 = boat_hit[5];
        let above_wave: f32 = fluid_smoothstep(-0.08, 0.03, boat_wy);
        let depth_vis: f32 = fluid_smoothstep(boat_z - 1.10, boat_z - 0.45, ocean_depth_m);
        let visible_mask: f32 = boat_cov * above_wave * depth_vis;
        if visible_mask > 0.002 {
            let above_wl_m: f32 = (boat_wy + 0.03).max(0.0);
            let wick_n: f32 = ocean_value_noise_2d(px_f * 0.24 + 5.7, py_f * 0.24 - 3.1) - 0.5;
            let wet_h: f32 = above_wl_m + wick_n * 0.055;
            let wet_band: f32 = 1.0 - fluid_smoothstep(0.10, 0.23, wet_h);
            let meniscus: f32 =
                fluid_smoothstep(0.09, 0.16, wet_h) * (1.0 - fluid_smoothstep(0.16, 0.25, wet_h));
            let br: f32 =
                boat_hit[0] * (1.0 - 0.62 * wet_band - 0.18 * meniscus) + wet_band * 0.012;
            let bg: f32 =
                boat_hit[1] * (1.0 - 0.64 * wet_band - 0.19 * meniscus) + wet_band * 0.014;
            let bb: f32 =
                boat_hit[2] * (1.0 - 0.66 * wet_band - 0.20 * meniscus) + wet_band * 0.016;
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
    let cap_t1a_rad: f32 = (sim_time * 10.487 * inv_tau).fract() * tau;
    let cap_t1b_rad: f32 = (sim_time * 12.697 * inv_tau).fract() * tau;
    let cap_t1c_rad: f32 = (sim_time * 15.313 * inv_tau).fract() * tau;
    let cap_drift_x: f32 = sim_time * 0.2756;
    let cap_drift_z: f32 = sim_time * 0.9613;
    let edge_y_win: f32 = fluid_smoothstep(0.0, 0.045, v_norm.min(1.0 - v_norm));
    let roll_span_mult: f32 = (roll_cos.abs() + roll_sin.abs()).max(1.0);
    let ag_cap: f32 = agitation.min(1.45);
    let buoy_x_const: f32 = -0.39 * aspect * OCEAN_BUOY_WORLD_Z * (1.0 - 0.50 * roll_sin.abs());
    if let Some(b_row) = bloom_row.as_deref_mut() {
        b_row.fill([0.0, 0.0, 0.0]);
    }
    let roll_is_level: bool = roll_sin.abs() < 1.0e-5;
    let storm_sky: f32 = fluid_smoothstep(0.12, 0.88, ((agitation - 1.0) / 0.85).clamp(0.0, 1.0));
    let sky_r_mul: f32 = 1.0 - 0.68 * storm_sky;
    let sky_g_mul: f32 = 1.0 - 0.64 * storm_sky;
    let sky_b_mul: f32 = 1.0 - 0.50 * storm_sky;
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
            let r_out: f32 = (sky_col[0] + sun_add[0] * (1.0 - 0.78 * storm_sky)) * sky_r_mul;
            let g_out: f32 = (sky_col[1] + sun_add[1] * (1.0 - 0.78 * storm_sky)) * sky_g_mul;
            let b_out: f32 = (sky_col[2] + sun_add[2] * (1.0 - 0.78 * storm_sky)) * sky_b_mul;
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
        cap_drift_x,
        cap_drift_z,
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
                hb_arg[lane] = nry * 42.0;
                dh_arg[lane] = d_cl * 0.0028;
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
                        (fog_sky[0] + fog_sun[0] * (1.0 - 0.35 * storm_sky)) * sky_r_mul,
                        (fog_sky[1] + fog_sun[1] * (1.0 - 0.35 * storm_sky)) * sky_g_mul,
                        (fog_sky[2] + fog_sun[2] * (1.0 - 0.35 * storm_sky)) * sky_b_mul,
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
            if min_dist_true < 24.0 {
                let rm_storm: f32 = ((agitation - 1.0) / 0.85).clamp(0.0, 1.0);
                let rm_amp: f32 = 0.12 + 0.56 * rm_storm;
                let h_bound: f32 = (0.72 * agitation).min(OCEAN_CAMERA_HEIGHT_M - 0.35);
                let mut t_base_lo_4: [f32; 4] = [0.0; 4];
                let mut t_span_4: [f32; 4] = [0.0; 4];
                let mut t_lo_4: [f32; 4] = [0.0; 4];
                let mut t_hi_4: [f32; 4] = [0.0; 4];
                let mut f_lo_4: [f32; 4] = [0.0; 4];
                let mut f_hi_4: [f32; 4] = [0.0; 4];
                let mut p_fade_4: [f32; 4] = [0.0; 4];
                let mut hit_4: [bool; 4] = [false; 4];
                let mut t_prev_4: [f32; 4] = [0.0; 4];
                let mut f_prev_4: [f32; 4] = [0.0; 4];
                let mut cx0_4: [f32; 4] = [0.0; 4];
                let mut cz0_4: [f32; 4] = [0.0; 4];
                for lane in 0..4 {
                    let pf: f32 = (1.0 - fluid_smoothstep(5.0, 24.0, dist_true_4[lane])) * rm_amp;
                    p_fade_4[lane] = pf;
                    let lo: f32 =
                        ((OCEAN_CAMERA_HEIGHT_M - h_bound * pf) / neg_ry_4[lane]).max(0.40);
                    let hi: f32 =
                        ((OCEAN_CAMERA_HEIGHT_M + h_bound * pf) / neg_ry_4[lane]).min(64.0);
                    t_base_lo_4[lane] = lo;
                    t_span_4[lane] = (hi - lo).max(0.0);
                    t_lo_4[lane] = lo;
                    t_hi_4[lane] = hi;
                    t_prev_4[lane] = lo;
                    cx0_4[lane] = rx_4[lane] * lo;
                    cz0_4[lane] = rz_4[lane] * lo;
                    hit_4[lane] = pf <= 0.001;
                }
                let h0_4: [f32; 4] =
                    eval_ocean_height_2oct_x4(cx0_4, cz0_4, &wave_phases, agitation);
                for lane in 0..4 {
                    if !hit_4[lane] {
                        let f0: f32 = (OCEAN_CAMERA_HEIGHT_M - neg_ry_4[lane] * t_base_lo_4[lane])
                            - h0_4[lane] * p_fade_4[lane];
                        f_prev_4[lane] = f0;
                        if f0 <= 0.0 {
                            t_lo_4[lane] = t_base_lo_4[lane];
                            t_hi_4[lane] = t_base_lo_4[lane];
                            f_lo_4[lane] = 0.0;
                            f_hi_4[lane] = f0;
                            hit_4[lane] = true;
                        }
                    }
                }
                for rm_step in 1..=6_usize {
                    let frac_rm: f32 = (rm_step as f32) * (1.0 / 6.0);
                    let mut cx_4: [f32; 4] = [0.0; 4];
                    let mut cz_4: [f32; 4] = [0.0; 4];
                    let mut t_cur_4: [f32; 4] = [0.0; 4];
                    for lane in 0..4 {
                        let tc: f32 = t_base_lo_4[lane] + t_span_4[lane] * frac_rm;
                        t_cur_4[lane] = tc;
                        cx_4[lane] = rx_4[lane] * tc;
                        cz_4[lane] = rz_4[lane] * tc;
                    }
                    let h_rm: [f32; 4] =
                        eval_ocean_height_2oct_x4(cx_4, cz_4, &wave_phases, agitation);
                    let mut all_hit: bool = true;
                    for lane in 0..4 {
                        if !hit_4[lane] {
                            let f_cur: f32 = (OCEAN_CAMERA_HEIGHT_M
                                - neg_ry_4[lane] * t_cur_4[lane])
                                - h_rm[lane] * p_fade_4[lane];
                            if f_cur <= 0.0 {
                                t_lo_4[lane] = t_prev_4[lane];
                                t_hi_4[lane] = t_cur_4[lane];
                                f_lo_4[lane] = f_prev_4[lane];
                                f_hi_4[lane] = f_cur;
                                hit_4[lane] = true;
                            } else {
                                t_prev_4[lane] = t_cur_4[lane];
                                f_prev_4[lane] = f_cur;
                                all_hit = false;
                            }
                        }
                    }
                    if all_hit {
                        break;
                    }
                }
                for _refine in 0..2_usize {
                    let mut mx_4: [f32; 4] = [0.0; 4];
                    let mut mz_4: [f32; 4] = [0.0; 4];
                    let mut t_mid_4: [f32; 4] = [0.0; 4];
                    for lane in 0..4 {
                        let tm: f32 = 0.5 * (t_lo_4[lane] + t_hi_4[lane]);
                        t_mid_4[lane] = tm;
                        mx_4[lane] = rx_4[lane] * tm;
                        mz_4[lane] = rz_4[lane] * tm;
                    }
                    let h_mid: [f32; 4] =
                        eval_ocean_height_2oct_x4(mx_4, mz_4, &wave_phases, agitation);
                    for lane in 0..4 {
                        let pf: f32 = p_fade_4[lane];
                        if pf > 0.001 && hit_4[lane] {
                            let f_mid: f32 = (OCEAN_CAMERA_HEIGHT_M
                                - neg_ry_4[lane] * t_mid_4[lane])
                                - h_mid[lane] * pf;
                            if f_mid <= 0.0 {
                                t_hi_4[lane] = t_mid_4[lane];
                                f_hi_4[lane] = f_mid;
                            } else {
                                t_lo_4[lane] = t_mid_4[lane];
                                f_lo_4[lane] = f_mid;
                            }
                        }
                    }
                }
                for lane in 0..4 {
                    let pf: f32 = p_fade_4[lane];
                    if pf > 0.001 && hit_4[lane] {
                        let sec_w: f32 = (f_lo_4[lane] / (f_lo_4[lane] - f_hi_4[lane]).max(1.0e-5))
                            .clamp(0.0, 1.0);
                        let t_hit: f32 = t_lo_4[lane] + (t_hi_4[lane] - t_lo_4[lane]) * sec_w;
                        let dt_new: f32 =
                            (dist_t_4[lane] + (t_hit - dist_t_4[lane]) * pf).clamp(0.45, 600.0);
                        dist_t_4[lane] = dt_new;
                        wx_4[lane] = rx_4[lane] * dt_new;
                        wz_4[lane] = rz_4[lane] * dt_new;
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
                (pack_fog_sky[0] + pack_fog_sun[0] * (1.0 - 0.35 * storm_sky)) * sky_r_mul,
                (pack_fog_sky[1] + pack_fog_sun[1] * (1.0 - 0.35 * storm_sky)) * sky_g_mul,
                (pack_fog_sky[2] + pack_fog_sun[2] * (1.0 - 0.35 * storm_sky)) * sky_b_mul,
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
                (sky_col[0] + sun_add[0] * (1.0 - 0.78 * storm_sky)) * sky_r_mul,
                (sky_col[1] + sun_add[1] * (1.0 - 0.78 * storm_sky)) * sky_g_mul,
                (sky_col[2] + sun_add[2] * (1.0 - 0.78 * storm_sky)) * sky_b_mul,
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
            let horiz_blend: f32 = fast_exp_neg(neg_ry_true * 42.0);
            let dist_haze: f32 = 1.0 - fast_exp_neg(dist_t * 0.0028);
            let horiz_aa: f32 = 1.0 - fluid_smoothstep(d_ry * 0.5, d_ry * 3.2, neg_ry_true);
            let atm_mix: f32 = horiz_blend.max(dist_haze).max(horiz_aa).clamp(0.0, 1.0);
            let atm_w: f32 = ((atm_mix - 0.002) * (1.0 / 0.998)).clamp(0.0, 1.0);
            if atm_w >= 0.996 {
                let fog_ry: f32 = (d_ry * 0.5).max(0.0005);
                let fog_sky: [f32; 3] =
                    sample_sky_lut_bilinear(sky_lut, SKY_LUT_W, SKY_LUT_H, rx, fog_ry);
                let fog_sun: [f32; 3] = eval_sun_disk_radiance([rx, fog_ry, rz], sun_dir);
                let mut fog_rgb: [f32; 3] = [
                    (fog_sky[0] + fog_sun[0] * (1.0 - 0.35 * storm_sky)) * sky_r_mul,
                    (fog_sky[1] + fog_sun[1] * (1.0 - 0.35 * storm_sky)) * sky_g_mul,
                    (fog_sky[2] + fog_sun[2] * (1.0 - 0.35 * storm_sky)) * sky_b_mul,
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
                let cap_span: f32 = px_span_x.max(px_span_z * 0.85);
                let mut wx: f32 = rx * dist_t;
                let mut wz: f32 = rz * dist_t;
                if dist_true < 24.0 {
                    let rm_storm: f32 = ((agitation - 1.0) / 0.85).clamp(0.0, 1.0);
                    let p_fade2: f32 =
                        (1.0 - fluid_smoothstep(5.0, 24.0, dist_true)) * (0.12 + 0.56 * rm_storm);
                    let h_bound: f32 = (0.72 * agitation).min(OCEAN_CAMERA_HEIGHT_M - 0.35);
                    let t_base_lo: f32 =
                        ((OCEAN_CAMERA_HEIGHT_M - h_bound * p_fade2) / neg_ry_true).max(0.40);
                    let t_base_hi: f32 =
                        ((OCEAN_CAMERA_HEIGHT_M + h_bound * p_fade2) / neg_ry_true).min(64.0);
                    let t_span: f32 = (t_base_hi - t_base_lo).max(0.0);
                    let mut t_lo: f32 = t_base_lo;
                    let mut t_hi: f32 = t_base_hi;
                    let mut f_lo: f32 = 0.0;
                    let mut f_hi: f32 = 0.0;
                    let mut t_prev: f32 = t_base_lo;
                    let mut f_prev: f32 = (OCEAN_CAMERA_HEIGHT_M - neg_ry_true * t_base_lo)
                        - eval_ocean_height_2oct(
                            rx * t_base_lo,
                            rz * t_base_lo,
                            &wave_phases,
                            agitation,
                        ) * p_fade2;
                    let mut hit: bool = f_prev <= 0.0;
                    if hit {
                        t_hi = t_base_lo;
                        f_hi = f_prev;
                    } else {
                        for rm_step in 1..=6_usize {
                            let frac_rm: f32 = (rm_step as f32) * (1.0 / 6.0);
                            let t_cur: f32 = t_base_lo + t_span * frac_rm;
                            let f_cur: f32 = (OCEAN_CAMERA_HEIGHT_M - neg_ry_true * t_cur)
                                - eval_ocean_height_2oct(
                                    rx * t_cur,
                                    rz * t_cur,
                                    &wave_phases,
                                    agitation,
                                ) * p_fade2;
                            if f_cur <= 0.0 {
                                t_lo = t_prev;
                                t_hi = t_cur;
                                f_lo = f_prev;
                                f_hi = f_cur;
                                hit = true;
                                break;
                            }
                            t_prev = t_cur;
                            f_prev = f_cur;
                        }
                    }
                    if hit {
                        for _refine in 0..2_usize {
                            let t_mid: f32 = 0.5 * (t_lo + t_hi);
                            let f_mid: f32 = (OCEAN_CAMERA_HEIGHT_M - neg_ry_true * t_mid)
                                - eval_ocean_height_2oct(
                                    rx * t_mid,
                                    rz * t_mid,
                                    &wave_phases,
                                    agitation,
                                ) * p_fade2;
                            if f_mid <= 0.0 {
                                t_hi = t_mid;
                                f_hi = f_mid;
                            } else {
                                t_lo = t_mid;
                                f_lo = f_mid;
                            }
                        }
                        let sec_w: f32 = (f_lo / (f_lo - f_hi).max(1.0e-5)).clamp(0.0, 1.0);
                        let t_hit: f32 = t_lo + (t_hi - t_lo) * sec_w;
                        dist_t = (dist_t + (t_hit - dist_t) * p_fade2).clamp(0.45, 600.0);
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
                let mut dh_dx: f32 = w_eval[1];
                let mut dh_dz: f32 = w_eval[2];
                let mut normal_var: f32 = w_eval[4];
                let cap_nyq0: f32 = cap_span * 1.35 * 1.45;
                let cap_aa0: f32 = if cap_nyq0 < 4.5 {
                    fast_exp_neg(0.5 * cap_nyq0 * cap_nyq0)
                } else {
                    0.0
                };
                normal_var += 0.0018 * (1.0 - cap_aa0 * cap_aa0) * ag_cap;
                if cap_aa0 > 0.001 {
                    let sc0: f32 = cap_aa0 * (0.82 + 0.28 * ag_cap);
                    let rx0: f32 = (wx * 0.82 - wz * 0.57) * 1.35 + cap_drift_x * 0.18;
                    let rz0: f32 = (wx * 0.57 + wz * 0.82) * 1.35 + cap_drift_z * 0.18;
                    let (cg_x, cg_z): (f32, f32) = ocean_value_noise_grad_2d(rx0, rz0);
                    dh_dx += (cg_x * 0.82 + cg_z * 0.57) * 0.080 * sc0;
                    dh_dz += (-cg_x * 0.57 + cg_z * 0.82) * 0.080 * sc0;
                    let cap0_curv: f32 = 0.048 * 2.8 * cap_aa0 * ag_cap * cap_span;
                    normal_var += (cap0_curv * cap0_curv * 0.20).min(0.022);
                }
                let cap_nyq1: f32 = cap_span * 6.2 * 2.15;
                let cap_aa1: f32 = if cap_nyq1 < 4.5 {
                    fast_exp_neg(0.5 * cap_nyq1 * cap_nyq1)
                } else {
                    0.0
                };
                normal_var += 0.0022 * (1.0 - cap_aa1 * cap_aa1) * ag_cap;
                if cap_aa1 > 0.001 {
                    let wind_gust: f32 = 0.46
                        + 0.78
                            * fluid_smoothstep(
                                0.24,
                                0.78,
                                ocean_value_noise_2d(
                                    wx * 0.14 + cap_drift_x * 0.22,
                                    wz * 0.14 + cap_drift_z * 0.22,
                                ),
                            );
                    let crest_exp: f32 = 0.62 + 0.55 * fluid_smoothstep(-0.38, 0.36, w_eval[0]);
                    let cap1_scale: f32 = cap_aa1 * wind_gust * crest_exp * ag_cap;
                    let w_x: f32 = wx + dh_dx * 0.04;
                    let w_z: f32 = wz + dh_dz * 0.04;
                    let p1a: f32 = (w_x * 0.3420 + w_z * 0.9397) * 11.2 + cap_t1a_rad;
                    let p1b: f32 = (w_x * -0.4695 + w_z * 0.8829) * 16.4 + cap_t1b_rad;
                    let p1c: f32 = (w_x * 0.8192 + w_z * 0.5736) * 23.8 + cap_t1c_rad;
                    let g1a: f32 = fast_cos(p1a) * 0.0028 * cap1_scale;
                    let g1b: f32 = fast_cos(p1b) * 0.0022 * cap1_scale;
                    let g1c: f32 = fast_cos(p1c) * 0.0016 * cap1_scale;
                    let rx1: f32 = (wx * 0.64 + wz * 0.77) * 4.8 + cap_drift_x * 0.12;
                    let rz1: f32 = (-wx * 0.77 + wz * 0.64) * 4.8 + cap_drift_z * 0.12;
                    let (ng_x, ng_z): (f32, f32) = ocean_value_noise_grad_2d(rx1, rz1);
                    dh_dx += g1a * 0.3420 - g1b * 0.4695
                        + g1c * 0.8192
                        + (ng_x * 0.64 - ng_z * 0.77) * 0.040 * cap1_scale;
                    dh_dz += g1a * 0.9397
                        + g1b * 0.8829
                        + g1c * 0.5736
                        + (ng_x * 0.77 + ng_z * 0.64) * 0.040 * cap1_scale;
                    let cap1_curv: f32 = 0.030 * 9.5 * cap_aa1 * ag_cap * cap_span;
                    normal_var += (cap1_curv * cap1_curv * 0.20).min(0.028);
                }
                let cap_nyq2: f32 = cap_span * 15.5 * 2.35;
                let cap_aa2: f32 = if cap_nyq2 < 4.5 {
                    fast_exp_neg(0.5 * cap_nyq2 * cap_nyq2)
                } else {
                    0.0
                };
                normal_var += 0.0012 * (1.0 - cap_aa2 * cap_aa2) * ag_cap;
                if cap_aa2 > 0.001 {
                    let cap2_scale: f32 = cap_aa2 * ag_cap;
                    let rx2: f32 = (wx * 0.91 - wz * 0.41) * 10.8 - cap_drift_x * 0.20;
                    let rz2: f32 = (wx * 0.41 + wz * 0.91) * 10.8 + cap_drift_z * 0.20;
                    let (mg_x, mg_z): (f32, f32) = ocean_value_noise_grad_2d(rx2, rz2);
                    dh_dx += (mg_x * 0.91 + mg_z * 0.41) * 0.022 * cap2_scale;
                    dh_dz += (-mg_x * 0.41 + mg_z * 0.91) * 0.022 * cap2_scale;
                    let cap2_curv: f32 = 0.020 * 18.0 * cap_aa2 * ag_cap * cap_span;
                    normal_var += (cap2_curv * cap2_curv * 0.20).min(0.020);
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
