use super::*;

/// Sanitizes a logical-to-physical DPI scale factor, rejecting `NaN`, `Inf`, and non-positive values.
///
/// # Arguments
///
/// - `f32` - Candidate DPI scale factor.
///
/// # Returns
///
/// - `f32` - Finite scale factor clamped to `[RENDER_MIN_SCALE_FACTOR, RENDER_MAX_SCALE_FACTOR]`.
#[must_use]
pub(crate) fn sanitize_render_scale(scale: f32) -> f32 {
    if !scale.is_finite() || scale <= 0.0 {
        return 1.0;
    }
    scale.clamp(RENDER_MIN_SCALE_FACTOR, RENDER_MAX_SCALE_FACTOR)
}

/// Clamps physical framebuffer dimensions to safe GPU/CPU limits (`1..=RENDER_MAX_SURFACE_DIM` and `<= RENDER_MAX_SURFACE_PIXELS`).
///
/// # Arguments
///
/// - `u32` - Requested physical width in pixels.
/// - `u32` - Requested physical height in pixels.
///
/// # Returns
///
/// - `(u32, u32)` - Safe non-zero `(width, height)` guaranteed not to overflow RGBA8 byte sizing.
#[must_use]
pub(crate) fn sanitize_framebuffer_dims(width: u32, height: u32) -> (u32, u32) {
    let mut w: u32 = width.clamp(1, RENDER_MAX_SURFACE_DIM);
    let mut h: u32 = height.clamp(1, RENDER_MAX_SURFACE_DIM);
    let pixels: usize = (w as usize).saturating_mul(h as usize);
    if pixels > RENDER_MAX_SURFACE_PIXELS {
        let ratio: f64 = ((RENDER_MAX_SURFACE_PIXELS as f64) / (pixels as f64)).sqrt();
        w = (((w as f64) * ratio).floor() as u32).clamp(1, RENDER_MAX_SURFACE_DIM);
        h = (((h as f64) * ratio).floor() as u32).clamp(1, RENDER_MAX_SURFACE_DIM);
        while (w as usize).saturating_mul(h as usize) > RENDER_MAX_SURFACE_PIXELS {
            if w >= h && w > 1 {
                w -= 1;
            } else if h > 1 {
                h -= 1;
            } else {
                break;
            }
        }
    }
    (w, h)
}

/// Resolves safe physical surface dimensions from optional physical hints, logical viewport size, and DPI scale.
///
/// # Arguments
///
/// - `Option<(u32, u32)>` - Optional explicit physical `(width, height)` hint.
/// - `Size` - Logical viewport size.
/// - `f32` - DPI scale factor (sanitized internally).
///
/// # Returns
///
/// - `(u32, u32)` - Safe physical `(width, height)` clamped within render surface limits.
#[must_use]
pub(crate) fn sanitize_physical_dims(
    physical: Option<(u32, u32)>,
    logical: Size,
    scale: f32,
) -> (u32, u32) {
    let safe_scale: f32 = sanitize_render_scale(scale);
    let (raw_w, raw_h): (u32, u32) = match physical {
        Some((width_px, height_px)) if width_px > 0 && height_px > 0 => (width_px, height_px),
        _ => {
            let lw: f32 = logical.get_width();
            let lh: f32 = logical.get_height();
            let safe_lw: f32 = if lw.is_finite() && lw > 0.0 {
                lw.min(RENDER_MAX_SURFACE_DIM as f32)
            } else {
                1.0
            };
            let safe_lh: f32 = if lh.is_finite() && lh > 0.0 {
                lh.min(RENDER_MAX_SURFACE_DIM as f32)
            } else {
                1.0
            };
            (
                (safe_lw * safe_scale)
                    .round()
                    .clamp(1.0, RENDER_MAX_SURFACE_DIM as f32) as u32,
                (safe_lh * safe_scale)
                    .round()
                    .clamp(1.0, RENDER_MAX_SURFACE_DIM as f32) as u32,
            )
        }
    };
    sanitize_framebuffer_dims(raw_w, raw_h)
}

/// Builds the 256-entry compile-time lookup table mapping sRGB-encoded bytes into the canonical normalized blend domain.
///
/// The canonical cross-backend contract blends straight-alpha sRGB-encoded values (matching CSS compositing and
/// fixed-function `UNORM` GPU blending), so the table is the exact normalization `byte / 255`.
///
/// # Returns
///
/// - `[f32; 256]` - Normalized sRGB-encoded channel value for each `u8` byte.
#[must_use]
pub(crate) const fn build_srgb_to_lin_lut() -> [f32; 256] {
    let mut table: [f32; 256] = [0.0; 256];
    let inv_255: f32 = 1.0 / 255.0;
    let mut idx: usize = 0;
    while idx < 256 {
        table[idx] = (idx as f32) * inv_255;
        idx += 1;
    }
    table
}

/// Builds the 4096-entry compile-time lookup table mapping the normalized canonical blend domain to Q12.4 fixed-point sRGB bytes (1/16 LSB precision for sub-LSB dithering).
///
/// # Returns
///
/// - `[u16; 4096]` - Fixed-point `sRGB * 16` values covering the normalized blend domain `[0.0, 1.0]`.
#[must_use]
pub(crate) const fn build_lin_to_srgb_q4_lut() -> [u16; 4096] {
    let mut table: [u16; 4096] = [0; 4096];
    let inv_4095: f32 = 1.0 / 4095.0;
    let mut idx: usize = 0;
    while idx < 4096 {
        let scaled: f32 = (idx as f32) * inv_4095 * 255.0 * 16.0 + 0.5;
        let clamped: f32 = if scaled < 0.0 {
            0.0
        } else if scaled > 4080.0 {
            4080.0
        } else {
            scaled
        };
        table[idx] = clamped as u16;
        idx += 1;
    }
    table
}

/// Precomputes bit-exact per-channel `[u8; 256]` canonical sRGB-encoded straight-alpha lookup tables for constant translucent `color`.
///
/// # Arguments
///
/// - `Color` - Foreground translucent color (`0 < a < 255`).
///
/// # Returns
///
/// - `[[u8; 256]; 4]` - Lookup tables `[lut_r, lut_g, lut_b, lut_a]` mapping destination channel bytes to blended output bytes.
#[must_use]
pub(crate) fn build_linear_blend_luts(color: Color) -> [[u8; 256]; 4] {
    let sa_u32: u32 = color.get_alpha() as u32;
    let inv_a_u32: u32 = 255 - sa_u32;
    let sr_a: u32 = (color.get_red() as u32) * sa_u32;
    let sg_a: u32 = (color.get_green() as u32) * sa_u32;
    let sb_a: u32 = (color.get_blue() as u32) * sa_u32;
    let same_rg: bool = color.get_red() == color.get_green();
    let same_rb: bool = color.get_red() == color.get_blue();
    let mut lut_r: [u8; 256] = [0; 256];
    let mut lut_g: [u8; 256] = [0; 256];
    let mut lut_b: [u8; 256] = [0; 256];
    let mut lut_a: [u8; 256] = [0; 256];
    for delta_val in 0..256 {
        let d_inv: u32 = (delta_val as u32) * inv_a_u32;
        let vr: u32 = sr_a + d_inv + 128;
        let out_r: u8 = ((vr + (vr >> 8)) >> 8) as u8;
        lut_r[delta_val] = out_r;
        lut_g[delta_val] = if same_rg {
            out_r
        } else {
            let vg: u32 = sg_a + d_inv + 128;
            ((vg + (vg >> 8)) >> 8) as u8
        };
        lut_b[delta_val] = if same_rb {
            out_r
        } else {
            let vb: u32 = sb_a + d_inv + 128;
            ((vb + (vb >> 8)) >> 8) as u8
        };
        let va: u32 = d_inv + 128;
        lut_a[delta_val] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
    }
    [lut_r, lut_g, lut_b, lut_a]
}

/// Precomputes a 256-entry Q12.4 canonical sRGB-encoded source-over table for one constant shadow channel and opacity.
///
/// # Arguments
///
/// - `u8` - Source shadow sRGB channel byte.
/// - `f32` - Clamped continuous shadow opacity in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `[u16; 256]` - Q12.4 (`sRGB * 16`, in `0..=4080`) output table indexed by destination sRGB byte.
#[must_use]
pub(crate) fn build_shadow_q4_lut_channel(src_ch: u8, alpha: f32) -> [u16; 256] {
    let inv_a: f32 = 1.0 - alpha;
    let src_a_q4: f32 = (src_ch as f32) * alpha * 16.0;
    let inv_a_q4: f32 = inv_a * 16.0;
    let mut table: [u16; 256] = [0; 256];
    for (delta_val, slot) in table.iter_mut().enumerate() {
        let q4: f32 = src_a_q4 + (delta_val as f32) * inv_a_q4 + 0.5;
        *slot = q4.clamp(0.0, 4080.0) as u16;
    }
    table
}

/// Composites one RGBA8 pixel over `px` in canonical sRGB-encoded straight-alpha space using exact integer `/ 255` arithmetic matching GPU `UNORM` blending bit-for-bit.
///
/// # Arguments
///
/// - `&mut [u8; 4]` - Mutable destination RGBA8 pixel.
/// - `[u32; 3]` - Hoisted sRGB foreground `[r, g, b]` channel values in `0..=255`.
/// - `u32` - Effective source alpha in `1..=254`.
#[inline(always)]
fn blend_glyph_pixel_encoded(px: &mut [u8; 4], src_rgb: [u32; 3], sa_u32: u32) {
    let inv_a_u32: u32 = 255 - sa_u32;
    let vr: u32 = src_rgb[0] * sa_u32 + (px[0] as u32) * inv_a_u32 + 128;
    let vg: u32 = src_rgb[1] * sa_u32 + (px[1] as u32) * inv_a_u32 + 128;
    let vb: u32 = src_rgb[2] * sa_u32 + (px[2] as u32) * inv_a_u32 + 128;
    px[0] = ((vr + (vr >> 8)) >> 8) as u8;
    px[1] = ((vg + (vg >> 8)) >> 8) as u8;
    px[2] = ((vb + (vb >> 8)) >> 8) as u8;
    if px[3] != 255 {
        let va: u32 = (px[3] as u32) * inv_a_u32 + 128;
        px[3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
    }
}

/// Vectorized 4-pixel canonical sRGB-encoded glyph coverage block blender on `aarch64` NEON (`0`-LSB error vs exact integer `/ 255`).
///
/// # Arguments
///
/// - `&mut [[u8; 4]; 4]` - Four mutable destination RGBA8 pixels.
/// - `[u16; 4]` - Effective per-pixel source alpha in `0..=255`.
/// - `[u16; 3]` - Foreground sRGB `[r, g, b]` channel bytes promoted to `u16`.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn blend_glyph_block4_simd(dst: &mut [[u8; 4]; 4], eff_a: [u16; 4], src_rgb: [u16; 3]) {
    let alpha_lo_arr: [u16; 8] = [
        eff_a[0], eff_a[0], eff_a[0], eff_a[0], eff_a[1], eff_a[1], eff_a[1], eff_a[1],
    ];
    let alpha_hi_arr: [u16; 8] = [
        eff_a[2], eff_a[2], eff_a[2], eff_a[2], eff_a[3], eff_a[3], eff_a[3], eff_a[3],
    ];
    let src_arr: [u16; 8] = [
        src_rgb[0], src_rgb[1], src_rgb[2], 255, src_rgb[0], src_rgb[1], src_rgb[2], 255,
    ];
    // SAFETY: NEON is mandatory on all `aarch64` targets and all array pointers cover exactly 16 bytes.
    unsafe {
        let d_raw: core::arch::aarch64::uint8x16_t =
            core::arch::aarch64::vld1q_u8(dst.as_ptr().cast::<u8>());
        let d_lo: core::arch::aarch64::uint16x8_t =
            core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_low_u8(d_raw));
        let d_hi: core::arch::aarch64::uint16x8_t =
            core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_high_u8(d_raw));
        let v_src: core::arch::aarch64::uint16x8_t =
            core::arch::aarch64::vld1q_u16(src_arr.as_ptr());
        let a_lo: core::arch::aarch64::uint16x8_t =
            core::arch::aarch64::vld1q_u16(alpha_lo_arr.as_ptr());
        let a_hi: core::arch::aarch64::uint16x8_t =
            core::arch::aarch64::vld1q_u16(alpha_hi_arr.as_ptr());
        let v255: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vdupq_n_u16(255);
        let v128: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vdupq_n_u16(128);
        let inv_lo: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vsubq_u16(v255, a_lo);
        let inv_hi: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vsubq_u16(v255, a_hi);
        let sum_lo: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vaddq_u16(
            core::arch::aarch64::vmlaq_u16(
                core::arch::aarch64::vmulq_u16(v_src, a_lo),
                d_lo,
                inv_lo,
            ),
            v128,
        );
        let sum_hi: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vaddq_u16(
            core::arch::aarch64::vmlaq_u16(
                core::arch::aarch64::vmulq_u16(v_src, a_hi),
                d_hi,
                inv_hi,
            ),
            v128,
        );
        let out_lo: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vshrn_n_u16::<8>(
            core::arch::aarch64::vaddq_u16(sum_lo, core::arch::aarch64::vshrq_n_u16::<8>(sum_lo)),
        );
        let out_hi: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vshrn_n_u16::<8>(
            core::arch::aarch64::vaddq_u16(sum_hi, core::arch::aarch64::vshrq_n_u16::<8>(sum_hi)),
        );
        core::arch::aarch64::vst1q_u8(
            dst.as_mut_ptr().cast::<u8>(),
            core::arch::aarch64::vcombine_u8(out_lo, out_hi),
        );
    }
}

/// Vectorized 4-pixel canonical sRGB-encoded glyph coverage block blender on `x86_64` SSE2 (`0`-LSB error vs exact integer `/ 255`).
///
/// # Arguments
///
/// - `&mut [[u8; 4]; 4]` - Four mutable destination RGBA8 pixels.
/// - `[u16; 4]` - Effective per-pixel source alpha in `0..=255`.
/// - `[u16; 3]` - Foreground sRGB `[r, g, b]` channel bytes promoted to `u16`.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn blend_glyph_block4_simd(dst: &mut [[u8; 4]; 4], eff_a: [u16; 4], src_rgb: [u16; 3]) {
    let alpha_lo_arr: [u16; 8] = [
        eff_a[0], eff_a[0], eff_a[0], eff_a[0], eff_a[1], eff_a[1], eff_a[1], eff_a[1],
    ];
    let alpha_hi_arr: [u16; 8] = [
        eff_a[2], eff_a[2], eff_a[2], eff_a[2], eff_a[3], eff_a[3], eff_a[3], eff_a[3],
    ];
    let src_arr: [u16; 8] = [
        src_rgb[0], src_rgb[1], src_rgb[2], 255, src_rgb[0], src_rgb[1], src_rgb[2], 255,
    ];
    // SAFETY: SSE2 is baseline on all `x86_64` targets and all buffers span exactly 16 bytes with unaligned loads/stores.
    unsafe {
        let zero: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_setzero_si128();
        let d_raw: core::arch::x86_64::__m128i =
            core::arch::x86_64::_mm_loadu_si128(dst.as_ptr().cast::<core::arch::x86_64::__m128i>());
        let d_lo: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_unpacklo_epi8(d_raw, zero);
        let d_hi: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_unpackhi_epi8(d_raw, zero);
        let v_src: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_loadu_si128(
            src_arr.as_ptr().cast::<core::arch::x86_64::__m128i>(),
        );
        let a_lo: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_loadu_si128(
            alpha_lo_arr.as_ptr().cast::<core::arch::x86_64::__m128i>(),
        );
        let a_hi: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_loadu_si128(
            alpha_hi_arr.as_ptr().cast::<core::arch::x86_64::__m128i>(),
        );
        let v255: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_set1_epi16(255);
        let v128: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_set1_epi16(128);
        let inv_lo: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_sub_epi16(v255, a_lo);
        let inv_hi: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_sub_epi16(v255, a_hi);
        let sum_lo: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi16(
            core::arch::x86_64::_mm_add_epi16(
                core::arch::x86_64::_mm_mullo_epi16(v_src, a_lo),
                core::arch::x86_64::_mm_mullo_epi16(d_lo, inv_lo),
            ),
            v128,
        );
        let sum_hi: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi16(
            core::arch::x86_64::_mm_add_epi16(
                core::arch::x86_64::_mm_mullo_epi16(v_src, a_hi),
                core::arch::x86_64::_mm_mullo_epi16(d_hi, inv_hi),
            ),
            v128,
        );
        let out_lo: core::arch::x86_64::__m128i =
            core::arch::x86_64::_mm_srli_epi16::<8>(core::arch::x86_64::_mm_add_epi16(
                sum_lo,
                core::arch::x86_64::_mm_srli_epi16::<8>(sum_lo),
            ));
        let out_hi: core::arch::x86_64::__m128i =
            core::arch::x86_64::_mm_srli_epi16::<8>(core::arch::x86_64::_mm_add_epi16(
                sum_hi,
                core::arch::x86_64::_mm_srli_epi16::<8>(sum_hi),
            ));
        core::arch::x86_64::_mm_storeu_si128(
            dst.as_mut_ptr().cast::<core::arch::x86_64::__m128i>(),
            core::arch::x86_64::_mm_packus_epi16(out_lo, out_hi),
        );
    }
}

/// Vectorized 4-pixel canonical sRGB-encoded glyph coverage block blender on `wasm32` SIMD128 (`0`-LSB error vs exact integer `/ 255`).
///
/// # Arguments
///
/// - `&mut [[u8; 4]; 4]` - Four mutable destination RGBA8 pixels.
/// - `[u16; 4]` - Effective per-pixel source alpha in `0..=255`.
/// - `[u16; 3]` - Foreground sRGB `[r, g, b]` channel bytes promoted to `u16`.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline(always)]
fn blend_glyph_block4_simd(dst: &mut [[u8; 4]; 4], eff_a: [u16; 4], src_rgb: [u16; 3]) {
    let alpha_lo_arr: [u16; 8] = [
        eff_a[0], eff_a[0], eff_a[0], eff_a[0], eff_a[1], eff_a[1], eff_a[1], eff_a[1],
    ];
    let alpha_hi_arr: [u16; 8] = [
        eff_a[2], eff_a[2], eff_a[2], eff_a[2], eff_a[3], eff_a[3], eff_a[3], eff_a[3],
    ];
    let src_arr: [u16; 8] = [
        src_rgb[0], src_rgb[1], src_rgb[2], 255, src_rgb[0], src_rgb[1], src_rgb[2], 255,
    ];
    // SAFETY: SIMD128 is enabled under this cfg and every array spans exactly 16 bytes.
    unsafe {
        let d_raw: v128 = v128_load(dst.as_ptr().cast::<v128>());
        let d_lo: v128 = u16x8_extend_low_u8x16(d_raw);
        let d_hi: v128 = u16x8_extend_high_u8x16(d_raw);
        let v_src: v128 = v128_load(src_arr.as_ptr().cast::<v128>());
        let a_lo: v128 = v128_load(alpha_lo_arr.as_ptr().cast::<v128>());
        let a_hi: v128 = v128_load(alpha_hi_arr.as_ptr().cast::<v128>());
        let v255: v128 = u16x8_splat(255);
        let v128_r: v128 = u16x8_splat(128);
        let inv_lo: v128 = core::arch::wasm32::i16x8_sub(v255, a_lo);
        let inv_hi: v128 = core::arch::wasm32::i16x8_sub(v255, a_hi);
        let sum_lo: v128 = u16x8_add(
            u16x8_add(u16x8_mul(v_src, a_lo), u16x8_mul(d_lo, inv_lo)),
            v128_r,
        );
        let sum_hi: v128 = u16x8_add(
            u16x8_add(u16x8_mul(v_src, a_hi), u16x8_mul(d_hi, inv_hi)),
            v128_r,
        );
        let out_lo: v128 = u16x8_shr(u16x8_add(sum_lo, u16x8_shr(sum_lo, 8)), 8);
        let out_hi: v128 = u16x8_shr(u16x8_add(sum_hi, u16x8_shr(sum_hi, 8)), 8);
        v128_store(
            dst.as_mut_ptr().cast::<v128>(),
            u8x16_narrow_i16x8(out_lo, out_hi),
        );
    }
}

/// Scalar fallback 4-pixel canonical sRGB-encoded glyph coverage block blender on targets without SIMD.
///
/// # Arguments
///
/// - `&mut [[u8; 4]; 4]` - Four mutable destination RGBA8 pixels.
/// - `[u16; 4]` - Effective per-pixel source alpha in `0..=255`.
/// - `[u16; 3]` - Foreground sRGB `[r, g, b]` channel bytes promoted to `u16`.
#[cfg(not(target_arch = "aarch64"))]
#[cfg(not(target_arch = "x86_64"))]
#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline(always)]
fn blend_glyph_block4_simd(dst: &mut [[u8; 4]; 4], eff_a: [u16; 4], src_rgb: [u16; 3]) {
    let rgb_u32: [u32; 3] = [src_rgb[0] as u32, src_rgb[1] as u32, src_rgb[2] as u32];
    for (px, alpha_val) in dst.iter_mut().zip(eff_a.iter().copied()) {
        if alpha_val == 0 {
            continue;
        }
        if alpha_val == 255 {
            *px = [src_rgb[0] as u8, src_rgb[1] as u8, src_rgb[2] as u8, 255];
        } else {
            blend_glyph_pixel_encoded(px, rgb_u32, alpha_val as u32);
        }
    }
}

/// Composites a clipped glyph coverage row onto a destination RGBA8 span in canonical sRGB-encoded straight-alpha space using 4-wide SIMD, opaque specialization, and 8/4-byte zero-alpha fast-skip.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination RGBA8 byte slice covering `coverage.len()` pixels.
/// - `&[u8]` - Clipped glyph alpha coverage bytes.
/// - `Color` - Foreground text RGBA color (`color.get_alpha() > 0`).
///
/// # Returns
///
/// - `usize` - Number of non-zero coverage pixels shaded.
#[inline(always)]
pub(crate) fn blend_glyph_row_span(dst_span: &mut [u8], coverage: &[u8], color: Color) -> usize {
    let color_a: u32 = color.get_alpha() as u32;
    let sr_u8: u8 = color.get_red();
    let sg_u8: u8 = color.get_green();
    let sb_u8: u8 = color.get_blue();
    let src_rgb_u32: [u32; 3] = [sr_u8 as u32, sg_u8 as u32, sb_u8 as u32];
    let src_rgb_u16: [u16; 3] = [sr_u8 as u16, sg_u8 as u16, sb_u8 as u16];
    let dst_px: &mut [[u8; 4]] = dst_span.as_chunks_mut::<4>().0;
    let len: usize = dst_px.len().min(coverage.len());
    let (dst_blocks, dst_tail): (&mut [[[u8; 4]; 8]], &mut [[u8; 4]]) =
        dst_px[..len].as_chunks_mut::<8>();
    let (cov_blocks, cov_tail): (&[[u8; 8]], &[u8]) = coverage[..len].as_chunks::<8>();
    let mut shaded: usize = 0;
    if color_a == 255 {
        let opaque_px: [u8; 4] = [sr_u8, sg_u8, sb_u8, 255];
        let opaque_block8: [[u8; 4]; 8] = [opaque_px; 8];
        let opaque_block4: [[u8; 4]; 4] = [opaque_px; 4];
        for (d_blk, c_blk) in dst_blocks.iter_mut().zip(cov_blocks.iter()) {
            let word: u64 = u64::from_ne_bytes(*c_blk);
            if word == 0 {
                continue;
            }
            if word == u64::MAX {
                *d_blk = opaque_block8;
                shaded += 8;
                continue;
            }
            let (d_lo, d_hi): (&mut [[u8; 4]], &mut [[u8; 4]]) = d_blk.split_at_mut(4);
            let lo_w: u32 = u32::from_ne_bytes([c_blk[0], c_blk[1], c_blk[2], c_blk[3]]);
            if lo_w == u32::MAX {
                d_lo.copy_from_slice(&opaque_block4);
                shaded += 4;
            } else if lo_w != 0 {
                if let Some(lo_arr) = d_lo.as_chunks_mut::<4>().0.first_mut() {
                    blend_glyph_block4_simd(
                        lo_arr,
                        [
                            c_blk[0] as u16,
                            c_blk[1] as u16,
                            c_blk[2] as u16,
                            c_blk[3] as u16,
                        ],
                        src_rgb_u16,
                    );
                }
                shaded += (c_blk[0] != 0) as usize
                    + (c_blk[1] != 0) as usize
                    + (c_blk[2] != 0) as usize
                    + (c_blk[3] != 0) as usize;
            }
            let hi_w: u32 = u32::from_ne_bytes([c_blk[4], c_blk[5], c_blk[6], c_blk[7]]);
            if hi_w == u32::MAX {
                d_hi.copy_from_slice(&opaque_block4);
                shaded += 4;
            } else if hi_w != 0 {
                if let Some(hi_arr) = d_hi.as_chunks_mut::<4>().0.first_mut() {
                    blend_glyph_block4_simd(
                        hi_arr,
                        [
                            c_blk[4] as u16,
                            c_blk[5] as u16,
                            c_blk[6] as u16,
                            c_blk[7] as u16,
                        ],
                        src_rgb_u16,
                    );
                }
                shaded += (c_blk[4] != 0) as usize
                    + (c_blk[5] != 0) as usize
                    + (c_blk[6] != 0) as usize
                    + (c_blk[7] != 0) as usize;
            }
        }
        let (dst_t4, dst_rem): (&mut [[[u8; 4]; 4]], &mut [[u8; 4]]) =
            dst_tail.as_chunks_mut::<4>();
        let (cov_t4, cov_rem): (&[[u8; 4]], &[u8]) = cov_tail.as_chunks::<4>();
        for (d_blk, c_blk) in dst_t4.iter_mut().zip(cov_t4.iter()) {
            let word: u32 = u32::from_ne_bytes(*c_blk);
            if word == 0 {
                continue;
            }
            if word == u32::MAX {
                *d_blk = opaque_block4;
                shaded += 4;
                continue;
            }
            blend_glyph_block4_simd(
                d_blk,
                [
                    c_blk[0] as u16,
                    c_blk[1] as u16,
                    c_blk[2] as u16,
                    c_blk[3] as u16,
                ],
                src_rgb_u16,
            );
            shaded += (c_blk[0] != 0) as usize
                + (c_blk[1] != 0) as usize
                + (c_blk[2] != 0) as usize
                + (c_blk[3] != 0) as usize;
        }
        for (px, alpha_byte) in dst_rem.iter_mut().zip(cov_rem.iter().copied()) {
            if alpha_byte == 0 {
                continue;
            }
            if alpha_byte == 255 {
                *px = opaque_px;
            } else {
                blend_glyph_pixel_encoded(px, src_rgb_u32, alpha_byte as u32);
            }
            shaded += 1;
        }
        return shaded;
    }
    for (d_blk, c_blk) in dst_blocks.iter_mut().zip(cov_blocks.iter()) {
        if u64::from_ne_bytes(*c_blk) == 0 {
            continue;
        }
        let (d_lo, d_hi): (&mut [[u8; 4]], &mut [[u8; 4]]) = d_blk.split_at_mut(4);
        if u32::from_ne_bytes([c_blk[0], c_blk[1], c_blk[2], c_blk[3]]) != 0 {
            let p0: u32 = color_a * (c_blk[0] as u32) + 128;
            let p1: u32 = color_a * (c_blk[1] as u32) + 128;
            let p2: u32 = color_a * (c_blk[2] as u32) + 128;
            let p3: u32 = color_a * (c_blk[3] as u32) + 128;
            let e0: u16 = ((p0 + (p0 >> 8)) >> 8) as u16;
            let e1: u16 = ((p1 + (p1 >> 8)) >> 8) as u16;
            let e2: u16 = ((p2 + (p2 >> 8)) >> 8) as u16;
            let e3: u16 = ((p3 + (p3 >> 8)) >> 8) as u16;
            if let Some(lo_arr) = d_lo.as_chunks_mut::<4>().0.first_mut() {
                blend_glyph_block4_simd(lo_arr, [e0, e1, e2, e3], src_rgb_u16);
            }
            shaded += (c_blk[0] != 0) as usize
                + (c_blk[1] != 0) as usize
                + (c_blk[2] != 0) as usize
                + (c_blk[3] != 0) as usize;
        }
        if u32::from_ne_bytes([c_blk[4], c_blk[5], c_blk[6], c_blk[7]]) != 0 {
            let p4: u32 = color_a * (c_blk[4] as u32) + 128;
            let p5: u32 = color_a * (c_blk[5] as u32) + 128;
            let p6: u32 = color_a * (c_blk[6] as u32) + 128;
            let p7: u32 = color_a * (c_blk[7] as u32) + 128;
            let e4: u16 = ((p4 + (p4 >> 8)) >> 8) as u16;
            let e5: u16 = ((p5 + (p5 >> 8)) >> 8) as u16;
            let e6: u16 = ((p6 + (p6 >> 8)) >> 8) as u16;
            let e7: u16 = ((p7 + (p7 >> 8)) >> 8) as u16;
            if let Some(hi_arr) = d_hi.as_chunks_mut::<4>().0.first_mut() {
                blend_glyph_block4_simd(hi_arr, [e4, e5, e6, e7], src_rgb_u16);
            }
            shaded += (c_blk[4] != 0) as usize
                + (c_blk[5] != 0) as usize
                + (c_blk[6] != 0) as usize
                + (c_blk[7] != 0) as usize;
        }
    }
    for (px, alpha_byte) in dst_tail.iter_mut().zip(cov_tail.iter().copied()) {
        if alpha_byte == 0 {
            continue;
        }
        let prod: u32 = color_a * (alpha_byte as u32) + 128;
        let sa_u32: u32 = (prod + (prod >> 8)) >> 8;
        if sa_u32 > 0 {
            blend_glyph_pixel_encoded(px, src_rgb_u32, sa_u32);
        }
        shaded += 1;
    }
    shaded
}

/// Blends one straight RGBA8 color emoji glyph scanline span over `dst_span` modulated by text `opacity_alpha`.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination RGBA8 framebuffer row slice covering `src_rgba.len() / 4` pixels.
/// - `&[u8]` - Source straight RGBA8 color glyph scanline slice.
/// - `u8` - Text opacity alpha multiplier (`0..=255`).
///
/// # Returns
///
/// - `usize` - Number of non-transparent pixels shaded.
#[inline(always)]
pub(crate) fn blend_color_glyph_row_span(
    dst_span: &mut [u8],
    src_rgba: &[u8],
    opacity_alpha: u8,
) -> usize {
    if opacity_alpha == 0 {
        return 0;
    }
    let dst_px: &mut [[u8; 4]] = dst_span.as_chunks_mut::<4>().0;
    let src_px: &[[u8; 4]] = src_rgba.as_chunks::<4>().0;
    let len: usize = dst_px.len().min(src_px.len());
    let op_u32: u32 = opacity_alpha as u32;
    let mut shaded: usize = 0;
    for (dst, src) in dst_px[..len].iter_mut().zip(src_px[..len].iter()) {
        let raw_a: u32 = src[3] as u32;
        if raw_a == 0 {
            continue;
        }
        let eff_a: u32 = if op_u32 == 255 {
            raw_a
        } else {
            let prod: u32 = raw_a * op_u32 + 128;
            (prod + (prod >> 8)) >> 8
        };
        if eff_a == 0 {
            continue;
        }
        if eff_a == 255 {
            *dst = [src[0], src[1], src[2], 255];
        } else {
            blend_glyph_pixel_encoded(dst, [src[0] as u32, src[1] as u32, src[2] as u32], eff_a);
        }
        shaded += 1;
    }
    shaded
}

/// Fills an RGBA8 byte span with solid `rgba` using `slice::fill` for uniform-byte colors and 32-byte wide stores otherwise.
///
/// # Arguments
///
/// - `&mut [u8]` - Target RGBA8 byte slice whose length is a multiple of 4.
/// - `[u8; 4]` - Solid RGBA8 pixel bytes to broadcast across `span`.
#[inline(always)]
pub(crate) fn fill_rgba_span_32(span: &mut [u8], rgba: [u8; 4]) {
    if rgba[0] == rgba[1] && rgba[0] == rgba[2] && rgba[0] == rgba[3] {
        span.fill(rgba[0]);
        return;
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        let packed_px: u32 = u32::from_ne_bytes(rgba);
        let vec4: v128 = u32x4_splat(packed_px);
        let (blocks, tail): (&mut [[u8; 16]], &mut [u8]) = span.as_chunks_mut::<16>();
        for blk in blocks.iter_mut() {
            // SAFETY: SIMD128 is enabled under this cfg and `[u8; 16]` is 16 bytes wide.
            unsafe {
                v128_store(blk.as_mut_ptr().cast::<v128>(), vec4);
            }
        }
        for px in tail.as_chunks_mut::<4>().0.iter_mut() {
            *px = rgba;
        }
        return;
    }
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        let wide32: [u8; 32] = [
            rgba[0], rgba[1], rgba[2], rgba[3], rgba[0], rgba[1], rgba[2], rgba[3], rgba[0],
            rgba[1], rgba[2], rgba[3], rgba[0], rgba[1], rgba[2], rgba[3], rgba[0], rgba[1],
            rgba[2], rgba[3], rgba[0], rgba[1], rgba[2], rgba[3], rgba[0], rgba[1], rgba[2],
            rgba[3], rgba[0], rgba[1], rgba[2], rgba[3],
        ];
        let (blocks, tail): (&mut [[u8; 32]], &mut [u8]) = span.as_chunks_mut::<32>();
        for chunk in blocks.iter_mut() {
            *chunk = wide32;
        }
        for px in tail.as_chunks_mut::<4>().0.iter_mut() {
            *px = rgba;
        }
    }
}

/// Composites a pre-clipped RGBA8 byte span using precomputed bit-exact 256-entry linear-light channel lookup tables with 4-pixel run-skipping.
///
/// # Arguments
///
/// - `&mut [u8]` - Pre-clipped destination RGBA8 byte slice.
/// - `&[[u8; 256]; 4]` - Precomputed per-channel lookup tables `[lut_r, lut_g, lut_b, lut_a]`.
#[inline(always)]
pub(crate) fn fill_span_linear_luts_slice(span: &mut [u8], luts: &[[u8; 256]; 4]) {
    let [lut_r, lut_g, lut_b, lut_a]: &[[u8; 256]; 4] = luts;
    let dst_px: &mut [[u8; 4]] = span.as_chunks_mut::<4>().0;
    let Some(&first_px) = dst_px.first() else {
        return;
    };
    let mut prev_src: u32 = u32::from_ne_bytes(first_px);
    let mut prev_dst: [u8; 4] = [
        lut_r[first_px[0] as usize],
        lut_g[first_px[1] as usize],
        lut_b[first_px[2] as usize],
        lut_a[first_px[3] as usize],
    ];
    let mut prev_dst4: [[u8; 4]; 4] = [prev_dst; 4];
    let (blocks, tail): (&mut [[[u8; 4]; 4]], &mut [[u8; 4]]) = dst_px.as_chunks_mut::<4>();
    for blk in blocks.iter_mut() {
        let p0: [u8; 4] = blk[0];
        let p1: [u8; 4] = blk[1];
        let p2: [u8; 4] = blk[2];
        let p3: [u8; 4] = blk[3];
        let w0: u32 = u32::from_ne_bytes(p0);
        let w1: u32 = u32::from_ne_bytes(p1);
        let w2: u32 = u32::from_ne_bytes(p2);
        let w3: u32 = u32::from_ne_bytes(p3);
        let diff: u32 = (w0 ^ prev_src) | (w1 ^ prev_src) | (w2 ^ prev_src) | (w3 ^ prev_src);
        if diff == 0 {
            *blk = prev_dst4;
            continue;
        }
        let d0: [u8; 4] = [
            lut_r[p0[0] as usize],
            lut_g[p0[1] as usize],
            lut_b[p0[2] as usize],
            lut_a[p0[3] as usize],
        ];
        let d1: [u8; 4] = [
            lut_r[p1[0] as usize],
            lut_g[p1[1] as usize],
            lut_b[p1[2] as usize],
            lut_a[p1[3] as usize],
        ];
        let d2: [u8; 4] = [
            lut_r[p2[0] as usize],
            lut_g[p2[1] as usize],
            lut_b[p2[2] as usize],
            lut_a[p2[3] as usize],
        ];
        let d3: [u8; 4] = [
            lut_r[p3[0] as usize],
            lut_g[p3[1] as usize],
            lut_b[p3[2] as usize],
            lut_a[p3[3] as usize],
        ];
        *blk = [d0, d1, d2, d3];
        prev_src = w3;
        prev_dst = d3;
        prev_dst4 = [prev_dst; 4];
    }
    for px in tail.iter_mut() {
        px[0] = lut_r[px[0] as usize];
        px[1] = lut_g[px[1] as usize];
        px[2] = lut_b[px[2] as usize];
        px[3] = lut_a[px[3] as usize];
    }
}

/// Vectorized 8-pixel AVX2 constant-color canonical sRGB-encoded straight-alpha span blender (`0`-LSB error vs exact integer `/ 255`).
///
/// # Arguments
///
/// - `&mut [[[u8; 4]; 8]]` - Slice of 8-pixel (32-byte) RGBA8 destination blocks.
/// - `[u16; 4]` - Premultiplied foreground `[sr*sa + 128, sg*sa + 128, sb*sa + 128, 255*sa + 128]`.
/// - `u16` - Inverse source alpha `255 - sa`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn fill_span_encoded_avx2(blocks: &mut [[[u8; 4]; 8]], premul_128: [u16; 4], inv_a: u16) {
    let premul_arr: [u16; 16] = [
        premul_128[0],
        premul_128[1],
        premul_128[2],
        premul_128[3],
        premul_128[0],
        premul_128[1],
        premul_128[2],
        premul_128[3],
        premul_128[0],
        premul_128[1],
        premul_128[2],
        premul_128[3],
        premul_128[0],
        premul_128[1],
        premul_128[2],
        premul_128[3],
    ];
    let zero: core::arch::x86_64::__m256i = core::arch::x86_64::_mm256_setzero_si256();
    let v_premul: core::arch::x86_64::__m256i =
        unsafe { core::arch::x86_64::_mm256_loadu_si256(premul_arr.as_ptr().cast()) };
    let v_inv: core::arch::x86_64::__m256i = core::arch::x86_64::_mm256_set1_epi16(inv_a as i16);
    for blk in blocks.iter_mut() {
        // SAFETY: Caller verified AVX2 support and each block is exactly 32 bytes wide.
        unsafe {
            let d_raw: core::arch::x86_64::__m256i =
                core::arch::x86_64::_mm256_loadu_si256(blk.as_ptr().cast());
            let d_lo: core::arch::x86_64::__m256i =
                core::arch::x86_64::_mm256_unpacklo_epi8(d_raw, zero);
            let d_hi: core::arch::x86_64::__m256i =
                core::arch::x86_64::_mm256_unpackhi_epi8(d_raw, zero);
            let sum_lo: core::arch::x86_64::__m256i = core::arch::x86_64::_mm256_add_epi16(
                v_premul,
                core::arch::x86_64::_mm256_mullo_epi16(d_lo, v_inv),
            );
            let sum_hi: core::arch::x86_64::__m256i = core::arch::x86_64::_mm256_add_epi16(
                v_premul,
                core::arch::x86_64::_mm256_mullo_epi16(d_hi, v_inv),
            );
            let out_lo: core::arch::x86_64::__m256i =
                core::arch::x86_64::_mm256_srli_epi16::<8>(core::arch::x86_64::_mm256_add_epi16(
                    sum_lo,
                    core::arch::x86_64::_mm256_srli_epi16::<8>(sum_lo),
                ));
            let out_hi: core::arch::x86_64::__m256i =
                core::arch::x86_64::_mm256_srli_epi16::<8>(core::arch::x86_64::_mm256_add_epi16(
                    sum_hi,
                    core::arch::x86_64::_mm256_srli_epi16::<8>(sum_hi),
                ));
            core::arch::x86_64::_mm256_storeu_si256(
                blk.as_mut_ptr().cast(),
                core::arch::x86_64::_mm256_packus_epi16(out_lo, out_hi),
            );
        }
    }
}

/// Fills or composites a pre-clipped RGBA8 byte span with `color` in canonical sRGB-encoded straight-alpha space using NEON / SSE2 / AVX2 / WASM-SIMD128 vectorization.
///
/// # Arguments
///
/// - `&mut [u8]` - Pre-clipped destination RGBA8 byte slice.
/// - `Color` - Foreground RGBA color.
#[inline(always)]
pub(crate) fn fill_span_linear_slice(span: &mut [u8], color: Color) {
    let sa: u8 = color.get_alpha();
    if sa == 0 {
        return;
    }
    if sa == 255 {
        fill_rgba_span_32(
            span,
            [color.get_red(), color.get_green(), color.get_blue(), 255],
        );
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        let sa_u16: u16 = sa as u16;
        let inv_a_u16: u16 = 255 - sa_u16;
        let premul_128: [u16; 4] = [
            (color.get_red() as u16) * sa_u16 + 128,
            (color.get_green() as u16) * sa_u16 + 128,
            (color.get_blue() as u16) * sa_u16 + 128,
            255 * sa_u16 + 128,
        ];
        let dst_px: &mut [[u8; 4]] = span.as_chunks_mut::<4>().0;
        let premul_arr: [u16; 8] = [
            premul_128[0],
            premul_128[1],
            premul_128[2],
            premul_128[3],
            premul_128[0],
            premul_128[1],
            premul_128[2],
            premul_128[3],
        ];
        let (blocks, tail): (&mut [[[u8; 4]; 4]], &mut [[u8; 4]]) = dst_px.as_chunks_mut::<4>();
        // SAFETY: NEON is baseline on `aarch64` and every block is exactly 16 bytes wide.
        unsafe {
            let v_premul: core::arch::aarch64::uint16x8_t =
                core::arch::aarch64::vld1q_u16(premul_arr.as_ptr());
            let v_inv: core::arch::aarch64::uint16x8_t =
                core::arch::aarch64::vdupq_n_u16(inv_a_u16);
            for blk in blocks.iter_mut() {
                let d_raw: core::arch::aarch64::uint8x16_t =
                    core::arch::aarch64::vld1q_u8(blk.as_ptr().cast::<u8>());
                let d_lo: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_low_u8(d_raw));
                let d_hi: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_high_u8(d_raw));
                let sum_lo: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmlaq_u16(v_premul, d_lo, v_inv);
                let sum_hi: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmlaq_u16(v_premul, d_hi, v_inv);
                let out_lo: core::arch::aarch64::uint8x8_t =
                    core::arch::aarch64::vshrn_n_u16::<8>(core::arch::aarch64::vaddq_u16(
                        sum_lo,
                        core::arch::aarch64::vshrq_n_u16::<8>(sum_lo),
                    ));
                let out_hi: core::arch::aarch64::uint8x8_t =
                    core::arch::aarch64::vshrn_n_u16::<8>(core::arch::aarch64::vaddq_u16(
                        sum_hi,
                        core::arch::aarch64::vshrq_n_u16::<8>(sum_hi),
                    ));
                core::arch::aarch64::vst1q_u8(
                    blk.as_mut_ptr().cast::<u8>(),
                    core::arch::aarch64::vcombine_u8(out_lo, out_hi),
                );
            }
        }
        let sr_u32: [u32; 3] = [
            color.get_red() as u32,
            color.get_green() as u32,
            color.get_blue() as u32,
        ];
        for px in tail.iter_mut() {
            blend_glyph_pixel_encoded(px, sr_u32, sa as u32);
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        let sa_u16: u16 = sa as u16;
        let inv_a_u16: u16 = 255 - sa_u16;
        let premul_128: [u16; 4] = [
            (color.get_red() as u16) * sa_u16 + 128,
            (color.get_green() as u16) * sa_u16 + 128,
            (color.get_blue() as u16) * sa_u16 + 128,
            255 * sa_u16 + 128,
        ];
        let dst_px: &mut [[u8; 4]] = span.as_chunks_mut::<4>().0;
        let tail_after_avx2: &mut [[u8; 4]] =
            if dst_px.len() >= 8 && is_x86_feature_detected!("avx2") {
                let (blocks8, rem8): (&mut [[[u8; 4]; 8]], &mut [[u8; 4]]) =
                    dst_px.as_chunks_mut::<8>();
                // SAFETY: Runtime feature check confirmed AVX2 support on this CPU.
                unsafe {
                    fill_span_encoded_avx2(blocks8, premul_128, inv_a_u16);
                }
                rem8
            } else {
                dst_px
            };
        let premul_arr: [u16; 8] = [
            premul_128[0],
            premul_128[1],
            premul_128[2],
            premul_128[3],
            premul_128[0],
            premul_128[1],
            premul_128[2],
            premul_128[3],
        ];
        let (blocks4, tail): (&mut [[[u8; 4]; 4]], &mut [[u8; 4]]) =
            tail_after_avx2.as_chunks_mut::<4>();
        // SAFETY: SSE2 is baseline on all `x86_64` targets and every block is exactly 16 bytes wide.
        unsafe {
            let zero: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_setzero_si128();
            let v_premul: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_loadu_si128(premul_arr.as_ptr().cast());
            let v_inv: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_set1_epi16(inv_a_u16 as i16);
            for blk in blocks4.iter_mut() {
                let d_raw: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_loadu_si128(blk.as_ptr().cast());
                let d_lo: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpacklo_epi8(d_raw, zero);
                let d_hi: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpackhi_epi8(d_raw, zero);
                let sum_lo: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi16(
                    v_premul,
                    core::arch::x86_64::_mm_mullo_epi16(d_lo, v_inv),
                );
                let sum_hi: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi16(
                    v_premul,
                    core::arch::x86_64::_mm_mullo_epi16(d_hi, v_inv),
                );
                let out_lo: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_srli_epi16::<8>(core::arch::x86_64::_mm_add_epi16(
                        sum_lo,
                        core::arch::x86_64::_mm_srli_epi16::<8>(sum_lo),
                    ));
                let out_hi: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_srli_epi16::<8>(core::arch::x86_64::_mm_add_epi16(
                        sum_hi,
                        core::arch::x86_64::_mm_srli_epi16::<8>(sum_hi),
                    ));
                core::arch::x86_64::_mm_storeu_si128(
                    blk.as_mut_ptr().cast(),
                    core::arch::x86_64::_mm_packus_epi16(out_lo, out_hi),
                );
            }
        }
        let sr_u32: [u32; 3] = [
            color.get_red() as u32,
            color.get_green() as u32,
            color.get_blue() as u32,
        ];
        for px in tail.iter_mut() {
            blend_glyph_pixel_encoded(px, sr_u32, sa as u32);
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        let sa_u16: u16 = sa as u16;
        let inv_a_u16: u16 = 255 - sa_u16;
        let premul_128: [u16; 4] = [
            (color.get_red() as u16) * sa_u16 + 128,
            (color.get_green() as u16) * sa_u16 + 128,
            (color.get_blue() as u16) * sa_u16 + 128,
            255 * sa_u16 + 128,
        ];
        let dst_px: &mut [[u8; 4]] = span.as_chunks_mut::<4>().0;
        let premul_arr: [u16; 8] = [
            premul_128[0],
            premul_128[1],
            premul_128[2],
            premul_128[3],
            premul_128[0],
            premul_128[1],
            premul_128[2],
            premul_128[3],
        ];
        let (blocks4, tail): (&mut [[[u8; 4]; 4]], &mut [[u8; 4]]) = dst_px.as_chunks_mut::<4>();
        // SAFETY: SIMD128 is enabled under this cfg and every block is exactly 16 bytes wide.
        unsafe {
            let v_premul: v128 = v128_load(premul_arr.as_ptr().cast::<v128>());
            let v_inv: v128 = u16x8_splat(inv_a_u16);
            for blk in blocks4.iter_mut() {
                let d_raw: v128 = v128_load(blk.as_ptr().cast::<v128>());
                let d_lo: v128 = u16x8_extend_low_u8x16(d_raw);
                let d_hi: v128 = u16x8_extend_high_u8x16(d_raw);
                let sum_lo: v128 = u16x8_add(v_premul, u16x8_mul(d_lo, v_inv));
                let sum_hi: v128 = u16x8_add(v_premul, u16x8_mul(d_hi, v_inv));
                let out_lo: v128 = u16x8_shr(u16x8_add(sum_lo, u16x8_shr(sum_lo, 8)), 8);
                let out_hi: v128 = u16x8_shr(u16x8_add(sum_hi, u16x8_shr(sum_hi, 8)), 8);
                v128_store(
                    blk.as_mut_ptr().cast::<v128>(),
                    u8x16_narrow_i16x8(out_lo, out_hi),
                );
            }
        }
        let sr_u32: [u32; 3] = [
            color.get_red() as u32,
            color.get_green() as u32,
            color.get_blue() as u32,
        ];
        for px in tail.iter_mut() {
            blend_glyph_pixel_encoded(px, sr_u32, sa as u32);
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg(not(target_arch = "x86_64"))]
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        if span.len() >= 128 * 4 {
            let luts: [[u8; 256]; 4] = build_linear_blend_luts(color);
            fill_span_linear_luts_slice(span, &luts);
            return;
        }
        let dst_px: &mut [[u8; 4]] = span.as_chunks_mut::<4>().0;
        let sr_u32: [u32; 3] = [
            color.get_red() as u32,
            color.get_green() as u32,
            color.get_blue() as u32,
        ];
        for px in dst_px.iter_mut() {
            blend_glyph_pixel_encoded(px, sr_u32, sa as u32);
        }
    }
}

/// Folds one 64-byte block (`8 x u64` little-endian words) into 8 independent SIMD-friendly hash lanes with cross-lane mixing.
///
/// # Arguments
///
/// - `&mut [u64; 8]` - Mutable 8-lane hash accumulators.
/// - `&[u8; 64]` - 64-byte input pixel block.
#[inline(always)]
pub(crate) fn fold_fnv1a_64(lanes: &mut [u64; 8], blk: &[u8; 64]) {
    let (words, _): (&[[u8; 8]], &[u8]) = blk.as_chunks::<8>();
    let w0: u64 = u64::from_le_bytes(words[0]);
    let w1: u64 = u64::from_le_bytes(words[1]);
    let w2: u64 = u64::from_le_bytes(words[2]);
    let w3: u64 = u64::from_le_bytes(words[3]);
    let w4: u64 = u64::from_le_bytes(words[4]);
    let w5: u64 = u64::from_le_bytes(words[5]);
    let w6: u64 = u64::from_le_bytes(words[6]);
    let w7: u64 = u64::from_le_bytes(words[7]);
    lanes[0] = lanes[0].wrapping_add(w0).rotate_left(13) ^ w4;
    lanes[1] = lanes[1].wrapping_add(w1).rotate_left(13) ^ w5;
    lanes[2] = lanes[2].wrapping_add(w2).rotate_left(13) ^ w6;
    lanes[3] = lanes[3].wrapping_add(w3).rotate_left(13) ^ w7;
    lanes[4] = lanes[4].wrapping_add(w4).rotate_left(19) ^ w0;
    lanes[5] = lanes[5].wrapping_add(w5).rotate_left(19) ^ w1;
    lanes[6] = lanes[6].wrapping_add(w6).rotate_left(19) ^ w2;
    lanes[7] = lanes[7].wrapping_add(w7).rotate_left(19) ^ w3;
}
