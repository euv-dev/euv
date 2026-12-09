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

/// Computes a compile-time IEEE-754 `f32` square root via Newton-Raphson iteration for LUT generation.
///
/// # Arguments
///
/// - `f32` - Non-negative input value.
///
/// # Returns
///
/// - `f32` - Square root of `value`.
#[must_use]
pub(crate) const fn const_sqrt_f32(value: f32) -> f32 {
    if value <= 0.0 {
        return 0.0;
    }
    let mut guess: f32 = if value > 1.0 { value * 0.5 } else { 0.5 };
    let mut iter: usize = 0;
    while iter < 14 {
        guess = 0.5 * (guess + value / guess);
        iter += 1;
    }
    guess
}

/// Builds the 256-entry compile-time sRGB byte to gamma-2.0 linear-light lookup table.
///
/// # Returns
///
/// - `[f32; 256]` - Normalized linear-light luminance for each `u8` channel value.
#[must_use]
pub(crate) const fn build_srgb_to_lin_lut() -> [f32; 256] {
    let mut table: [f32; 256] = [0.0; 256];
    let inv_255: f32 = 1.0 / 255.0;
    let mut idx: usize = 0;
    while idx < 256 {
        let norm: f32 = (idx as f32) * inv_255;
        table[idx] = norm * norm;
        idx += 1;
    }
    table
}

/// Builds the 4096-entry compile-time linear-light to Q12.4 fixed-point sRGB lookup table (1/16 LSB precision for sub-LSB dithering).
///
/// # Returns
///
/// - `[u16; 4096]` - Fixed-point `sRGB * 16` values covering linear `[0.0, 1.0]`.
#[must_use]
pub(crate) const fn build_lin_to_srgb_q4_lut() -> [u16; 4096] {
    let mut table: [u16; 4096] = [0; 4096];
    let inv_4095: f32 = 1.0 / 4095.0;
    let mut idx: usize = 0;
    while idx < 4096 {
        let lin: f32 = (idx as f32) * inv_4095;
        let scaled: f32 = const_sqrt_f32(lin) * 255.0 * 16.0 + 0.5;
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

/// Precomputes bit-exact per-channel `[u8; 256]` sRGB linear-light source-over lookup tables for constant translucent `color`.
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
    let sa: u8 = color.get_alpha();
    let alpha_val: f32 = (sa as f32) * (1.0 / 255.0);
    let inv_a: f32 = 1.0 - alpha_val;
    let sr_a: f32 = SRGB_TO_LIN_LUT[color.get_red() as usize] * alpha_val;
    let sg_a: f32 = SRGB_TO_LIN_LUT[color.get_green() as usize] * alpha_val;
    let sb_a: f32 = SRGB_TO_LIN_LUT[color.get_blue() as usize] * alpha_val;
    let sa_u32: u32 = sa as u32;
    let inv_a_u32: u32 = 255 - sa_u32;
    let same_rg: bool = color.get_red() == color.get_green();
    let same_rb: bool = color.get_red() == color.get_blue();
    let mut lut_r: [u8; 256] = [0; 256];
    let mut lut_g: [u8; 256] = [0; 256];
    let mut lut_b: [u8; 256] = [0; 256];
    let mut lut_a: [u8; 256] = [0; 256];
    for delta_val in 0..256 {
        let lin_inv: f32 = SRGB_TO_LIN_LUT[delta_val] * inv_a;
        let ir: usize = ((sr_a + lin_inv) * 4095.0).clamp(0.0, 4095.0) as usize;
        let out_r: u8 = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
        lut_r[delta_val] = out_r;
        lut_g[delta_val] = if same_rg {
            out_r
        } else {
            let ig: usize = ((sg_a + lin_inv) * 4095.0).clamp(0.0, 4095.0) as usize;
            ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8
        };
        lut_b[delta_val] = if same_rb {
            out_r
        } else {
            let ib: usize = ((sb_a + lin_inv) * 4095.0).clamp(0.0, 4095.0) as usize;
            ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8
        };
        let va: u32 = (delta_val as u32) * inv_a_u32 + 128;
        lut_a[delta_val] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
    }
    [lut_r, lut_g, lut_b, lut_a]
}

/// Precomputes a 256-entry Q12.4 sRGB linear-light source-over table for one constant shadow channel and opacity.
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
    let src_lin_a: f32 = SRGB_TO_LIN_LUT[src_ch as usize] * alpha;
    let mut table: [u16; 256] = [0; 256];
    for (delta_val, slot) in table.iter_mut().enumerate() {
        let lin_idx: usize =
            ((src_lin_a + SRGB_TO_LIN_LUT[delta_val] * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        *slot = LIN_TO_SRGB_Q4_LUT[lin_idx];
    }
    table
}

/// Composites one RGBA8 pixel over `px` in gamma-correct linear light (`SRGB_TO_LIN_LUT` / `LIN_TO_SRGB_Q4_LUT`) eliminating sRGB haloing on light-on-dark and dark-on-light text.
///
/// # Arguments
///
/// - `&mut [u8; 4]` - Mutable destination RGBA8 pixel.
/// - `[f32; 3]` - Hoisted linear-light foreground `[sr_lin, sg_lin, sb_lin]` channels in `[0.0, 1.0]`.
/// - `u32` - Effective source alpha in `1..=254`.
#[inline(always)]
fn blend_glyph_pixel_linear(px: &mut [u8; 4], src_lin: [f32; 3], sa_u32: u32) {
    let alpha: f32 = (sa_u32 as f32) * (1.0 / 255.0);
    let inv_a: f32 = 1.0 - alpha;
    let dr: f32 = SRGB_TO_LIN_LUT[px[0] as usize];
    let dg: f32 = SRGB_TO_LIN_LUT[px[1] as usize];
    let db: f32 = SRGB_TO_LIN_LUT[px[2] as usize];
    let ir: usize = ((src_lin[0] * alpha + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let ig: usize = ((src_lin[1] * alpha + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let ib: usize = ((src_lin[2] * alpha + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let out_a: u8 = if px[3] == 255 {
        255
    } else {
        let inv_a_u32: u32 = 255 - sa_u32;
        let va: u32 = (px[3] as u32) * inv_a_u32 + 128;
        (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8
    };
    px[0] = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
    px[1] = ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8;
    px[2] = ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8;
    px[3] = out_a;
}

/// Composites a clipped glyph coverage row onto a destination RGBA8 span with gamma-correct linear-light blending, opaque specialization, and 8/4-byte zero-alpha fast-skip.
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
    let src_lin: [f32; 3] = [
        SRGB_TO_LIN_LUT[sr_u8 as usize],
        SRGB_TO_LIN_LUT[sg_u8 as usize],
        SRGB_TO_LIN_LUT[sb_u8 as usize],
    ];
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
            for (px, alpha_byte) in d_blk.iter_mut().zip(c_blk.iter().copied()) {
                if alpha_byte == 0 {
                    continue;
                }
                if alpha_byte == 255 {
                    *px = opaque_px;
                } else {
                    blend_glyph_pixel_linear(px, src_lin, alpha_byte as u32);
                }
                shaded += 1;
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
            for (px, alpha_byte) in d_blk.iter_mut().zip(c_blk.iter().copied()) {
                if alpha_byte == 0 {
                    continue;
                }
                if alpha_byte == 255 {
                    *px = opaque_px;
                } else {
                    blend_glyph_pixel_linear(px, src_lin, alpha_byte as u32);
                }
                shaded += 1;
            }
        }
        for (px, alpha_byte) in dst_rem.iter_mut().zip(cov_rem.iter().copied()) {
            if alpha_byte == 0 {
                continue;
            }
            if alpha_byte == 255 {
                *px = opaque_px;
            } else {
                blend_glyph_pixel_linear(px, src_lin, alpha_byte as u32);
            }
            shaded += 1;
        }
        return shaded;
    }
    for (d_blk, c_blk) in dst_blocks.iter_mut().zip(cov_blocks.iter()) {
        if u64::from_ne_bytes(*c_blk) == 0 {
            continue;
        }
        for (px, alpha_byte) in d_blk.iter_mut().zip(c_blk.iter().copied()) {
            if alpha_byte == 0 {
                continue;
            }
            let prod: u32 = color_a * (alpha_byte as u32) + 128;
            let sa_u32: u32 = (prod + (prod >> 8)) >> 8;
            if sa_u32 > 0 {
                blend_glyph_pixel_linear(px, src_lin, sa_u32);
            }
            shaded += 1;
        }
    }
    for (px, alpha_byte) in dst_tail.iter_mut().zip(cov_tail.iter().copied()) {
        if alpha_byte == 0 {
            continue;
        }
        let prod: u32 = color_a * (alpha_byte as u32) + 128;
        let sa_u32: u32 = (prod + (prod >> 8)) >> 8;
        if sa_u32 > 0 {
            blend_glyph_pixel_linear(px, src_lin, sa_u32);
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
            let src_lin: [f32; 3] = [
                SRGB_TO_LIN_LUT[src[0] as usize],
                SRGB_TO_LIN_LUT[src[1] as usize],
                SRGB_TO_LIN_LUT[src[2] as usize],
            ];
            blend_glyph_pixel_linear(dst, src_lin, eff_a);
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

/// Fills or composites a pre-clipped RGBA8 byte span with `color` in gamma-correct linear light.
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
    if span.len() >= 128 * 4 {
        let luts: [[u8; 256]; 4] = build_linear_blend_luts(color);
        fill_span_linear_luts_slice(span, &luts);
        return;
    }
    let alpha_val: f32 = (sa as f32) * (1.0 / 255.0);
    let inv_a: f32 = 1.0 - alpha_val;
    let sr_a: f32 = SRGB_TO_LIN_LUT[color.get_red() as usize] * alpha_val;
    let sg_a: f32 = SRGB_TO_LIN_LUT[color.get_green() as usize] * alpha_val;
    let sb_a: f32 = SRGB_TO_LIN_LUT[color.get_blue() as usize] * alpha_val;
    let sa_u32: u32 = sa as u32;
    let inv_a_u32: u32 = 255 - sa_u32;
    for px in span.as_chunks_mut::<4>().0.iter_mut() {
        let dr: f32 = SRGB_TO_LIN_LUT[px[0] as usize];
        let dg: f32 = SRGB_TO_LIN_LUT[px[1] as usize];
        let db: f32 = SRGB_TO_LIN_LUT[px[2] as usize];
        let ir: usize = ((sr_a + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ig: usize = ((sg_a + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ib: usize = ((sb_a + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let va: u32 = (px[3] as u32) * inv_a_u32 + 128;
        px[0] = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
        px[1] = ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8;
        px[2] = ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8;
        px[3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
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
