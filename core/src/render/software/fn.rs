use super::*;

/// Computes a compile-time approximation of `exp(-x)` for non-negative `x` using range-reduced Taylor series.
///
/// # Arguments
///
/// - `f32` - Non-negative exponent magnitude `x`.
///
/// # Returns
///
/// - `f32` - Accurate `exp(-x)` value in `(0.0, 1.0]`.
#[must_use]
pub(crate) const fn const_exp_neg_f32(pos_x: f32) -> f32 {
    if pos_x <= 0.0 {
        return 1.0;
    }
    let reduced: f32 = -pos_x * 0.0625;
    let mut sum: f32 = 1.0;
    let mut term: f32 = 1.0;
    let mut entry_index: usize = 1;
    while entry_index <= 10 {
        term = term * reduced / (entry_index as f32);
        sum += term;
        entry_index += 1;
    }
    let p2: f32 = sum * sum;
    let p4: f32 = p2 * p2;
    let p8: f32 = p4 * p4;
    p8 * p8
}

/// Builds the 513-entry compile-time analytical Gaussian `0.5 * erfc(u / sqrt(2))` lookup table for `u` in `[-3.2, +3.2]`.
///
/// # Returns
///
/// - `[f32; 513]` - Precomputed Gaussian falloff samples.
#[must_use]
pub(crate) const fn build_gaussian_erfc_lut() -> [f32; 513] {
    let mut table: [f32; 513] = [0.0; 513];
    let step: f32 = (GAUSSIAN_LUT_RANGE * 2.0) / (GAUSSIAN_LUT_SEGMENTS as f32);
    let mut idx: usize = 0;
    while idx <= GAUSSIAN_LUT_SEGMENTS {
        let tex_u: f32 = -GAUSSIAN_LUT_RANGE + (idx as f32) * step;
        let pos_x: f32 = tex_u / SQRT_2;
        let abs_x: f32 = if pos_x < 0.0 { -pos_x } else { pos_x };
        let blend_factor: f32 = 1.0 / (1.0 + 0.327_591_1 * abs_x);
        let poly: f32 = blend_factor
            * (0.254_829_6
                + blend_factor
                    * (-0.284_496_72
                        + blend_factor
                            * (1.421_413_7
                                + blend_factor * (-1.453_152 + blend_factor * 1.061_405_4))));
        let erfc_abs: f32 = poly * const_exp_neg_f32(abs_x * abs_x);
        let val: f32 = if pos_x >= 0.0 {
            0.5 * erfc_abs
        } else {
            1.0 - 0.5 * erfc_abs
        };
        table[idx] = if val < 0.0 {
            0.0
        } else if val > 1.0 {
            1.0
        } else {
            val
        };
        idx += 1;
    }
    table
}

/// Evaluates the true 2D analytical Gaussian shadow falloff via a 513-entry L1-cached linear-interpolated `erfc` LUT (zero per-pixel `exp()`).
///
/// # Arguments
///
/// - `f32` - Signed distance from the shadow caster box in physical pixels.
/// - `f32` - Inverse Gaussian standard deviation `1.0 / sigma.max(0.5)`.
///
/// # Returns
///
/// - `f32` - Smooth $C^\infty$ shadow opacity multiplier in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn fast_gaussian_shadow_falloff(dist: f32, inv_sigma: f32) -> f32 {
    let tex_u: f32 = dist * inv_sigma;
    if tex_u >= GAUSSIAN_LUT_RANGE {
        return 0.0;
    }
    if tex_u <= -GAUSSIAN_LUT_RANGE {
        return 1.0;
    }
    let pos: f32 = (tex_u + GAUSSIAN_LUT_RANGE) * GAUSSIAN_LUT_STEP_INV;
    let idx: usize = (pos as usize).min(GAUSSIAN_LUT_SEGMENTS - 1);
    let frac: f32 = pos - (idx as f32);
    let alpha_val: f32 = GAUSSIAN_ERFC_LUT[idx];
    let blue_val: f32 = GAUSSIAN_ERFC_LUT[idx + 1];
    alpha_val + (blue_val - alpha_val) * frac
}

/// Computes a deterministic 64-bit FxHash key for caching `TextLayoutResult` entries across frames.
///
/// # Arguments
///
/// - `&str` - Source text content.
/// - `TextStyle` - Typography metrics affecting line wrapping.
///
/// # Returns
///
/// - `u64` - Deterministic layout cache key hash.
#[must_use]
pub(crate) fn hash_text_layout_key(text: &str, style: TextStyle) -> u64 {
    let bytes: &[u8] = text.as_bytes();
    let mut hash: u64 = (FNV1A_OFFSET_BASIS ^ (bytes.len() as u64)).wrapping_mul(FX_HASH_K64);
    let (chunks, tail): (&[[u8; 8]], &[u8]) = bytes.as_chunks::<8>();
    for chunk in chunks.iter() {
        let word: u64 = u64::from_le_bytes(*chunk);
        hash = (hash.rotate_left(5) ^ word).wrapping_mul(FX_HASH_K64);
    }
    let mut tail_word: u64 = 0;
    for (idx, byte) in tail.iter().copied().enumerate() {
        tail_word |= (byte as u64) << (idx * 8);
    }
    if !tail.is_empty() {
        hash = (hash.rotate_left(5) ^ tail_word).wrapping_mul(FX_HASH_K64);
    }
    let style_flags: u32 = (style.get_weight() as u32)
        | ((style.get_align() as u32) << 8)
        | ((style.get_family() as u32) << 16)
        | ((style.get_overflow() as u32) << 20)
        | (u32::from(style.get_italic()) << 24);
    let w0: u64 = (style.get_font_size().to_bits() as u64)
        | ((style.get_line_height().to_bits() as u64) << 32);
    let w1: u64 = (style.get_letter_spacing().to_bits() as u64) | ((style_flags as u64) << 32);
    hash = (hash.rotate_left(5) ^ w0).wrapping_mul(FX_HASH_K64);
    (hash.rotate_left(5) ^ w1).wrapping_mul(FX_HASH_K64)
}

/// Evaluates Interleaved Gradient Noise (IGN) in `[-0.5, 0.5]` to dither 8-bit shadows and gradients without visible banding.
///
/// # Arguments
///
/// - `u32` - Physical pixel X coordinate.
/// - `u32` - Physical pixel Y coordinate.
///
/// # Returns
///
/// - `f32` - Centered high-frequency dither value in `[-0.5, 0.5]`.
#[must_use]
pub(crate) fn interleaved_gradient_noise(pos_x: u32, pos_y: u32) -> f32 {
    let fx: f32 = pos_x as f32;
    let fy: f32 = pos_y as f32;
    let item_count: f32 = (52.982_918 * (fx * 0.067_110_56 + fy * 0.005_837_15).fract()).fract();
    item_count - 0.5
}

/// Evaluates the true 2D analytical Gaussian shadow falloff `0.5 * erfc(dist / (sigma * sqrt(2)))`.
///
/// # Arguments
///
/// - `f32` - Signed distance from the shadow caster box in physical pixels.
/// - `f32` - Gaussian standard deviation `sigma` in physical pixels.
///
/// # Returns
///
/// - `f32` - Smooth $C^\infty$ shadow opacity multiplier in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn gaussian_shadow_falloff(dist: f32, sigma: f32) -> f32 {
    let safe_sigma: f32 = sigma.max(0.5);
    let pos_x: f32 = dist / (safe_sigma * SQRT_2);
    let abs_x: f32 = pos_x.abs();
    let blend_factor: f32 = 1.0 / (1.0 + 0.327_591_1 * abs_x);
    let poly: f32 = blend_factor
        * (0.254_829_6
            + blend_factor
                * (-0.284_496_72
                    + blend_factor
                        * (1.421_413_7
                            + blend_factor * (-1.453_152 + blend_factor * 1.061_405_4))));
    let erfc_abs: f32 = poly * (-abs_x * abs_x).exp();
    let falloff: f32 = if pos_x >= 0.0 {
        0.5 * erfc_abs
    } else {
        1.0 - 0.5 * erfc_abs
    };
    falloff.clamp(0.0, 1.0)
}

/// Selects the per-quadrant corner radius for point `(px, py)` relative to box center.
///
/// # Arguments
///
/// - `CornerRadius` - Four-corner radii in physical pixels.
/// - `f32` - Relative X coordinate.
/// - `f32` - Relative Y coordinate.
///
/// # Returns
///
/// - `f32` - Quadrant corner radius.
#[must_use]
pub(crate) fn quadrant_corner_radius(radius: CornerRadius, px: f32, py: f32) -> f32 {
    if px < 0.0 {
        if py < 0.0 {
            radius.get_top_left()
        } else {
            radius.get_bottom_left()
        }
    } else if py < 0.0 {
        radius.get_top_right()
    } else {
        radius.get_bottom_right()
    }
}

/// Evaluates the signed distance from point `(px, py)` to a rounded rectangle box.
///
/// # Arguments
///
/// - `f32` - Sample X coordinate relative to box center.
/// - `f32` - Sample Y coordinate relative to box center.
/// - `f32` - Half box width.
/// - `f32` - Half box height.
/// - `f32` - Effective corner radius for this quadrant.
///
/// # Returns
///
/// - `f32` - Signed distance (`<= 0.0` inside, `> 0.0` outside).
#[must_use]
pub(crate) fn rounded_box_sdf(px: f32, py: f32, half_w: f32, half_h: f32, radius: f32) -> f32 {
    let red_val: f32 = radius.min(half_w).min(half_h).max(0.0);
    let qx: f32 = px.abs() - half_w + red_val;
    let qy: f32 = py.abs() - half_h + red_val;
    let outside: f32 = (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt();
    let inside: f32 = qx.max(qy).min(0.0);
    outside + inside - red_val
}

/// Converts a signed distance into exact pixel-width anti-aliased coverage in `[0.0, 1.0]` with zero straight-edge bleed.
///
/// # Arguments
///
/// - `f32` - Signed distance in physical pixels.
/// - `AntialiasingMode` - Active anti-aliasing policy.
///
/// # Returns
///
/// - `f32` - Pixel coverage in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn sdf_coverage(distance: f32, aa: AntialiasingMode) -> f32 {
    match aa {
        AntialiasingMode::None => {
            if distance <= 0.0 {
                1.0
            } else {
                0.0
            }
        }
        AntialiasingMode::AnalyticalSdf => (0.5 - distance).clamp(0.0, 1.0),
        AntialiasingMode::Msaa4x => {
            let offsets: [f32; 4] = [-0.375, -0.125, 0.125, 0.375];
            let mut sum: f32 = 0.0;
            for off in offsets.into_iter() {
                sum += (0.5 - (distance + off)).clamp(0.0, 1.0);
            }
            sum * 0.25
        }
        AntialiasingMode::Ssaa2x => (0.5 - distance / 0.82).clamp(0.0, 1.0),
    }
}

/// Evaluates 4x4 rotated-grid supersampled coverage for a rounded box and concentric inner border at pixel `(px, py)`.
///
/// # Arguments
///
/// - `f32` - Pixel center X relative to box center.
/// - `f32` - Pixel center Y relative to box center.
/// - `f32` - Outer half-width in physical pixels.
/// - `f32` - Outer half-height in physical pixels.
/// - `f32` - Quadrant outer corner radius in physical pixels.
/// - `f32` - Concentric border thickness in physical pixels (`0.0` for borderless fill).
///
/// # Returns
///
/// - `(f32, f32)` - Tuple `(outer_coverage, inner_fill_coverage)` in `[0.0, 1.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn rounded_box_supersampled_coverage(
    px: f32,
    py: f32,
    half_w: f32,
    half_h: f32,
    corner_r: f32,
    border_w: f32,
) -> (f32, f32) {
    let grid: [f32; 4] = [-0.375, -0.125, 0.125, 0.375];
    let outer_r: f32 = corner_r.min(half_w).min(half_h).max(0.0);
    let outer_cx: f32 = half_w - outer_r;
    let outer_cy: f32 = half_h - outer_r;
    let outer_r2: f32 = outer_r * outer_r;
    let has_border: bool = border_w > 0.0;
    if !has_border {
        let mut outer_hits: u32 = 0;
        for (row_idx, &oy) in grid.iter().enumerate() {
            let jx: f32 = if row_idx & 1 == 0 { -0.0625 } else { 0.0625 };
            let base_x: f32 = px + jx;
            let base_y: f32 = py + oy;
            for (col_idx, &ox) in grid.iter().enumerate() {
                let jy: f32 = if col_idx & 1 == 0 { 0.0625 } else { -0.0625 };
                let qx: f32 = ((base_x + ox).abs() - outer_cx).max(0.0);
                let qy: f32 = ((base_y + jy).abs() - outer_cy).max(0.0);
                outer_hits += u32::from(qx * qx + qy * qy <= outer_r2);
            }
        }
        let cov: f32 = (outer_hits as f32) * 0.0625;
        return (cov, cov);
    }
    let inner_hw: f32 = (half_w - border_w).max(0.0);
    let inner_hh: f32 = (half_h - border_w).max(0.0);
    let has_inner: bool = inner_hw > 0.0 && inner_hh > 0.0;
    let inner_r: f32 = (corner_r - border_w).min(inner_hw).min(inner_hh).max(0.0);
    let inner_cx: f32 = inner_hw - inner_r;
    let inner_cy: f32 = inner_hh - inner_r;
    let inner_r2: f32 = inner_r * inner_r;
    let mut outer_hits: u32 = 0;
    let mut inner_hits: u32 = 0;
    for (row_idx, &oy) in grid.iter().enumerate() {
        let jx: f32 = if row_idx & 1 == 0 { -0.0625 } else { 0.0625 };
        let base_x: f32 = px + jx;
        let base_y: f32 = py + oy;
        for (col_idx, &ox) in grid.iter().enumerate() {
            let jy: f32 = if col_idx & 1 == 0 { 0.0625 } else { -0.0625 };
            let abs_x: f32 = (base_x + ox).abs();
            let abs_y: f32 = (base_y + jy).abs();
            let qx: f32 = (abs_x - outer_cx).max(0.0);
            let qy: f32 = (abs_y - outer_cy).max(0.0);
            if qx * qx + qy * qy <= outer_r2 {
                outer_hits += 1;
                if has_inner {
                    let iqx: f32 = (abs_x - inner_cx).max(0.0);
                    let iqy: f32 = (abs_y - inner_cy).max(0.0);
                    inner_hits += u32::from(iqx * iqx + iqy * iqy <= inner_r2);
                }
            }
        }
    }
    ((outer_hits as f32) * 0.0625, (inner_hits as f32) * 0.0625)
}

/// Evaluates 4x4 rotated-grid supersampled coverage for a filled circle at pixel `(dx, dy)` relative to center.
///
/// # Arguments
///
/// - `f32` - Pixel center X relative to circle center.
/// - `f32` - Pixel center Y relative to circle center.
/// - `f32` - Circle radius in physical pixels.
///
/// # Returns
///
/// - `f32` - Subpixel coverage in `[0.0, 1.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn circle_supersampled_coverage(dx: f32, dy: f32, radius: f32) -> f32 {
    let d2: f32 = dx * dx + dy * dy;
    let out_lim: f32 = radius + 0.625;
    if d2 > out_lim * out_lim {
        return 0.0;
    }
    if radius > 0.625 {
        let in_lim: f32 = radius - 0.625;
        if d2 <= in_lim * in_lim {
            return 1.0;
        }
    }
    let grid: [f32; 4] = [-0.375, -0.125, 0.125, 0.375];
    let r2: f32 = radius * radius;
    let mut hits: u32 = 0;
    for (row_idx, &oy) in grid.iter().enumerate() {
        let jx: f32 = if row_idx & 1 == 0 { -0.0625 } else { 0.0625 };
        let base_x: f32 = dx + jx;
        let sy: f32 = dy + oy;
        for (col_idx, &ox) in grid.iter().enumerate() {
            let jy: f32 = if col_idx & 1 == 0 { 0.0625 } else { -0.0625 };
            let sx: f32 = base_x + ox;
            let sample_y: f32 = sy + jy;
            hits += u32::from(sx * sx + sample_y * sample_y <= r2);
        }
    }
    (hits as f32) * 0.0625
}

/// Evaluates 4x4 rotated-grid supersampled coverage for a triangle using precomputed signed edge deltas.
///
/// # Arguments
///
/// - `(f32, f32)` - Pixel center `(px, py)` in physical coordinates.
/// - `(Point, Point, Point)` - Triangle vertices `(p0, p1, p2)`.
/// - `[(f32, f32); 3]` - Precomputed edge deltas `[(dx0, dy0), (dx1, dy1), (dx2, dy2)]`.
/// - `f32` - Triangle winding sign (`1.0` or `-1.0`).
///
/// # Returns
///
/// - `f32` - Exact 4x4 RGSS subpixel coverage in `[0.0, 1.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn triangle_supersampled_coverage_precomputed(
    sample_point: (f32, f32),
    verts: (Point, Point, Point),
    edge_deltas: [(f32, f32); 3],
    sign: f32,
) -> f32 {
    let (px, py): (f32, f32) = sample_point;
    let (p0, p1, p2): (Point, Point, Point) = verts;
    let (dx0, dy0): (f32, f32) = edge_deltas[0];
    let (dx1, dy1): (f32, f32) = edge_deltas[1];
    let (dx2, dy2): (f32, f32) = edge_deltas[2];
    let p0x: f32 = p0.get_x();
    let p0y: f32 = p0.get_y();
    let p1x: f32 = p1.get_x();
    let p1y: f32 = p1.get_y();
    let p2x: f32 = p2.get_x();
    let p2y: f32 = p2.get_y();
    let grid: [f32; 4] = [-0.375, -0.125, 0.125, 0.375];
    let mut hits: u32 = 0;
    for (row_idx, &oy) in grid.iter().enumerate() {
        let jx: f32 = if row_idx & 1 == 0 { -0.0625 } else { 0.0625 };
        let base_x: f32 = px + jx;
        let sy: f32 = py + oy;
        for (col_idx, &ox) in grid.iter().enumerate() {
            let jy: f32 = if col_idx & 1 == 0 { 0.0625 } else { -0.0625 };
            let sx: f32 = base_x + ox;
            let sample_y: f32 = sy + jy;
            let e0: f32 = (dx0 * (sample_y - p0y) - dy0 * (sx - p0x)) * sign;
            let e1: f32 = (dx1 * (sample_y - p1y) - dy1 * (sx - p1x)) * sign;
            let e2: f32 = (dx2 * (sample_y - p2y) - dy2 * (sx - p2x)) * sign;
            hits += u32::from(e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0);
        }
    }
    (hits as f32) * 0.0625
}

/// Evaluates 4x4 rotated-grid supersampled coverage for a triangle at physical pixel `(px, py)`.
///
/// # Arguments
///
/// - `f32` - Pixel center X coordinate.
/// - `f32` - Pixel center Y coordinate.
/// - `Point` - First triangle vertex.
/// - `Point` - Second triangle vertex.
/// - `Point` - Third triangle vertex.
///
/// # Returns
///
/// - `f32` - Subpixel coverage in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn triangle_supersampled_coverage(
    px: f32,
    py: f32,
    p0: Point,
    p1: Point,
    p2: Point,
) -> f32 {
    let area: f32 = (p1.get_x() - p0.get_x()) * (p2.get_y() - p0.get_y())
        - (p1.get_y() - p0.get_y()) * (p2.get_x() - p0.get_x());
    if area.abs() < 1e-5 {
        return 0.0;
    }
    let sign: f32 = if area > 0.0 { 1.0 } else { -1.0 };
    let grid: [f32; 4] = [-0.375, -0.125, 0.125, 0.375];
    let mut hits: f32 = 0.0;
    for (row_idx, &oy) in grid.iter().enumerate() {
        let jx: f32 = if row_idx % 2 == 0 { -0.0625 } else { 0.0625 };
        let sy: f32 = py + oy;
        for (col_idx, &ox) in grid.iter().enumerate() {
            let jy: f32 = if col_idx % 2 == 0 { 0.0625 } else { -0.0625 };
            let sx: f32 = px + ox + jx;
            let sample_y: f32 = sy + jy;
            let e0: f32 = ((p1.get_x() - p0.get_x()) * (sample_y - p0.get_y())
                - (p1.get_y() - p0.get_y()) * (sx - p0.get_x()))
                * sign;
            let e1: f32 = ((p2.get_x() - p1.get_x()) * (sample_y - p1.get_y())
                - (p2.get_y() - p1.get_y()) * (sx - p1.get_x()))
                * sign;
            let e2: f32 = ((p0.get_x() - p2.get_x()) * (sample_y - p2.get_y())
                - (p0.get_y() - p2.get_y()) * (sx - p2.get_x()))
                * sign;
            if e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0 {
                hits += 1.0;
            }
        }
    }
    hits * 0.0625
}

/// Snaps logical rectangle bounds to crisp physical pixel edges across fractional DPI scales (`1.25x`, `1.5x`, `2.625x`, `3x`).
///
/// # Arguments
///
/// - `Rect` - Logical rectangle.
/// - `f32` - Active physical scale factor.
///
/// # Returns
///
/// - `Rect` - Edge-aligned physical rectangle.
#[must_use]
pub(crate) fn snap_physical_rect(rect: Rect, scale: f32) -> Rect {
    let x0: f32 = (rect.get_x() * scale).round();
    let y0: f32 = (rect.get_y() * scale).round();
    let x1: f32 = (rect.right() * scale).round();
    let y1: f32 = (rect.bottom() * scale).round();
    Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
}

/// Composites a rounded rectangle's fill and concentric border cleanly into a single RGBA sample with zero seam bleed.
///
/// # Arguments
///
/// - `Color` - Interior fill color.
/// - `Color` - Concentric border stroke color.
/// - `f32` - Outer shape smoothstep coverage in `[0.0, 1.0]`.
/// - `f32` - Inner fill smoothstep coverage in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `Color` - Premultiplication-free blended RGBA pixel sample ready for framebuffer alpha blending.
#[must_use]
pub(crate) fn composite_fill_and_border(
    fill: Color,
    border: Color,
    outer_cov: f32,
    inner_cov: f32,
) -> Color {
    let border_cov: f32 = (outer_cov - inner_cov).clamp(0.0, 1.0);
    let fill_a: f32 = ((fill.get_alpha() as f32) / 255.0) * inner_cov;
    let border_a: f32 = ((border.get_alpha() as f32) / 255.0) * border_cov;
    let total_a: f32 = (fill_a + border_a).clamp(0.0, 1.0);
    if total_a <= 0.0001 {
        return COLOR_TRANSPARENT;
    }
    let inv_a: f32 = 1.0 / total_a;
    let red_val: u8 = (((fill.get_red() as f32) * fill_a + (border.get_red() as f32) * border_a)
        * inv_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    let green_val: u8 =
        (((fill.get_green() as f32) * fill_a + (border.get_green() as f32) * border_a) * inv_a)
            .round()
            .clamp(0.0, 255.0) as u8;
    let blue_val: u8 = (((fill.get_blue() as f32) * fill_a + (border.get_blue() as f32) * border_a)
        * inv_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    let alpha_val: u8 = (total_a * 255.0).round().clamp(0.0, 255.0) as u8;
    Color::new(red_val, green_val, blue_val, alpha_val)
}

/// Composites rounded-rectangle fill and border using precomputed linear-light RGB and normalized alphas.
///
/// # Arguments
///
/// - `[f32; 4]` - Precomputed fill `(lin_r, lin_g, lin_b, alpha_norm)`.
/// - `[f32; 4]` - Precomputed border `(lin_r, lin_g, lin_b, alpha_norm)`.
/// - `f32` - Outer shape coverage in `[0.0, 1.0]`.
/// - `f32` - Inner fill coverage in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `Color` - Bit-exact blended RGBA sample matching `composite_fill_and_border`.
#[inline(always)]
#[must_use]
pub(crate) fn composite_fill_and_border_precomputed(
    fill_lin: [f32; 4],
    border_lin: [f32; 4],
    outer_cov: f32,
    inner_cov: f32,
) -> Color {
    let border_cov: f32 = (outer_cov - inner_cov).clamp(0.0, 1.0);
    let fill_a: f32 = fill_lin[3] * inner_cov;
    let border_a: f32 = border_lin[3] * border_cov;
    let total_a: f32 = (fill_a + border_a).clamp(0.0, 1.0);
    if total_a <= 0.0001 {
        return COLOR_TRANSPARENT;
    }
    let inv_a: f32 = 1.0 / total_a;
    let ir: usize = (((fill_lin[0] * fill_a + border_lin[0] * border_a) * inv_a) * 4095.0)
        .clamp(0.0, 4095.0) as usize;
    let ig: usize = (((fill_lin[1] * fill_a + border_lin[1] * border_a) * inv_a) * 4095.0)
        .clamp(0.0, 4095.0) as usize;
    let ib: usize = (((fill_lin[2] * fill_a + border_lin[2] * border_a) * inv_a) * 4095.0)
        .clamp(0.0, 4095.0) as usize;
    let red_val: u8 = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
    let green_val: u8 = ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8;
    let blue_val: u8 = ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8;
    let alpha_val: u8 = (total_a * 255.0).round().clamp(0.0, 255.0) as u8;
    Color::new(red_val, green_val, blue_val, alpha_val)
}

/// Blends an undithered RGBA `Color` directly into a mutable 4-byte pixel slot using linear-light compositing.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination framebuffer row slice.
/// - `u32` - Pixel X coordinate within `row`.
/// - `Color` - Foreground color.
/// - `[f32; 3]` - Precomputed linear RGB `(lin_r, lin_g, lin_b)` for `color`.
#[inline(always)]
pub(crate) fn blend_row_pixel_linear_precomputed(
    row: &mut [u8],
    pos_x: u32,
    color: Color,
    lin_rgb: [f32; 3],
) {
    let sa: u8 = color.get_alpha();
    let off: usize = (pos_x as usize) * 4;
    if sa == 0 || off + 4 > row.len() {
        return;
    }
    if sa == 255 {
        row[off] = color.get_red();
        row[off + 1] = color.get_green();
        row[off + 2] = color.get_blue();
        row[off + 3] = 255;
        return;
    }
    let alpha_val: f32 = (sa as f32) * (1.0 / 255.0);
    let inv_a: f32 = 1.0 - alpha_val;
    let dr: f32 = SRGB_TO_LIN_LUT[row[off] as usize];
    let dg: f32 = SRGB_TO_LIN_LUT[row[off + 1] as usize];
    let db: f32 = SRGB_TO_LIN_LUT[row[off + 2] as usize];
    let ir: usize = ((lin_rgb[0] * alpha_val + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let ig: usize = ((lin_rgb[1] * alpha_val + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let ib: usize = ((lin_rgb[2] * alpha_val + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    row[off] = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
    row[off + 1] = ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8;
    row[off + 2] = ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8;
    let sa_u32: u32 = sa as u32;
    let va: u32 = (row[off + 3] as u32) * (255 - sa_u32) + 128;
    row[off + 3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
}

/// Blends an undithered RGB color with continuous opacity `alpha_f` directly into a mutable row slice.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination framebuffer row slice.
/// - `u32` - Pixel X coordinate within `row`.
/// - `Color` - Foreground RGB tint.
/// - `[f32; 3]` - Precomputed linear RGB `(lin_r, lin_g, lin_b)` for `color`.
/// - `f32` - Continuous opacity in `[0.0, 1.0]`.
#[inline(always)]
pub(crate) fn blend_row_pixel_f32_precomputed(
    row: &mut [u8],
    pos_x: u32,
    color: Color,
    lin_rgb: [f32; 3],
    alpha_f: f32,
) {
    let off: usize = (pos_x as usize) * 4;
    if alpha_f <= 0.0002 || off + 4 > row.len() {
        return;
    }
    let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
    if alpha_val >= 0.9995 {
        row[off] = color.get_red();
        row[off + 1] = color.get_green();
        row[off + 2] = color.get_blue();
        row[off + 3] = 255;
        return;
    }
    let inv_a: f32 = 1.0 - alpha_val;
    let dr: f32 = SRGB_TO_LIN_LUT[row[off] as usize];
    let dg: f32 = SRGB_TO_LIN_LUT[row[off + 1] as usize];
    let db: f32 = SRGB_TO_LIN_LUT[row[off + 2] as usize];
    let ir: usize = ((lin_rgb[0] * alpha_val + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let ig: usize = ((lin_rgb[1] * alpha_val + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let ib: usize = ((lin_rgb[2] * alpha_val + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    row[off] = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
    row[off + 1] = ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8;
    row[off + 2] = ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8;
    let sa_u32: u32 = (alpha_val * 255.0) as u32;
    let va: u32 = (row[off + 3] as u32) * (255 - sa_u32) + 128;
    row[off + 3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
}

/// Applies a slice of precomputed 1D edge samples directly onto mutable scanline `row`.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination framebuffer row slice.
/// - `&[EdgeBlendSample]` - Precomputed horizontal edge strip samples.
#[inline(always)]
pub(crate) fn apply_edge_strip_row(row: &mut [u8], samples: &[EdgeBlendSample]) {
    let row_len: usize = row.len();
    for sample in samples.iter() {
        let off: usize = (sample.x as usize) * 4;
        if off + 4 > row_len {
            continue;
        }
        if sample.is_opaque {
            row[off] = sample.rgba[0];
            row[off + 1] = sample.rgba[1];
            row[off + 2] = sample.rgba[2];
            row[off + 3] = 255;
        } else {
            let dr: f32 = SRGB_TO_LIN_LUT[row[off] as usize];
            let dg: f32 = SRGB_TO_LIN_LUT[row[off + 1] as usize];
            let db: f32 = SRGB_TO_LIN_LUT[row[off + 2] as usize];
            let ir: usize =
                ((sample.sr_a + dr * sample.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            let ig: usize =
                ((sample.sg_a + dg * sample.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            let ib: usize =
                ((sample.sb_a + db * sample.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            row[off] = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
            row[off + 1] = ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8;
            row[off + 2] = ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8;
            let va: u32 = (row[off + 3] as u32) * (255 - sample.sa_u32) + 128;
            row[off + 3] = (sample.sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
        }
    }
}

/// Tests whether a physical visible rectangle overlaps any rounded-corner cutout square of `(clip_rect, radius)`.
///
/// # Arguments
///
/// - `Rect` - Candidate command visible bounds in physical pixels.
/// - `Rect` - Physical rounded clip rectangle.
/// - `CornerRadius` - Physical clip corner radii.
///
/// # Returns
///
/// - `bool` - True if at least one rounded corner box overlaps `vis`.
#[must_use]
pub(crate) fn rect_intersects_rounded_corners(
    vis: Rect,
    clip_rect: Rect,
    radius: CornerRadius,
) -> bool {
    let half_w: f32 = clip_rect.get_width() * 0.5;
    let half_h: f32 = clip_rect.get_height() * 0.5;
    let max_r: f32 = half_w.min(half_h).max(0.0);
    if max_r <= 0.25 {
        return false;
    }
    let x0: f32 = clip_rect.get_x();
    let y0: f32 = clip_rect.get_y();
    let x1: f32 = clip_rect.right();
    let y1: f32 = clip_rect.bottom();
    let r_tl: f32 = radius.get_top_left().min(max_r);
    if r_tl > 0.25
        && Rect::new(x0, y0, r_tl + 1.0, r_tl + 1.0)
            .intersect(vis)
            .is_some()
    {
        return true;
    }
    let r_tr: f32 = radius.get_top_right().min(max_r);
    if r_tr > 0.25
        && Rect::new(x1 - r_tr - 1.0, y0, r_tr + 1.0, r_tr + 1.0)
            .intersect(vis)
            .is_some()
    {
        return true;
    }
    let r_br: f32 = radius.get_bottom_right().min(max_r);
    if r_br > 0.25
        && Rect::new(x1 - r_br - 1.0, y1 - r_br - 1.0, r_br + 1.0, r_br + 1.0)
            .intersect(vis)
            .is_some()
    {
        return true;
    }
    let r_bl: f32 = radius.get_bottom_left().min(max_r);
    r_bl > 0.25
        && Rect::new(x0, y1 - r_bl - 1.0, r_bl + 1.0, r_bl + 1.0)
            .intersect(vis)
            .is_some()
}

/// Appends up to four pairwise-disjoint rounded-corner pixel boxes clipped to `(clip, fb_w, band_y0..band_y1)`.
///
/// # Arguments
///
/// - `RoundedClipMask` - Physical rounded clip descriptor.
/// - `Rect` - Active band-intersected clip bounds.
/// - `(u32, u32, u32)` - Tuple `(fb_w, band_y0, band_y1)`.
/// - `&mut Vec<(u32, u32, u32, u32)>` - Output list of `(x0, y0, x1, y1)` corner pixel boxes.
pub(crate) fn collect_rounded_clip_boxes(
    mask: RoundedClipMask,
    clip: Rect,
    band_bounds: (u32, u32, u32),
    out: &mut Vec<(u32, u32, u32, u32)>,
) {
    let (fb_w, band_y0, band_y1): (u32, u32, u32) = band_bounds;
    let clip_x0: u32 = (clip.get_x().floor().max(0.0) as u32).min(fb_w);
    let clip_y0: u32 = (clip.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
    let clip_x1: u32 = (clip.right().ceil().max(0.0) as u32).min(fb_w);
    let clip_y1: u32 = (clip.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
    if clip_x0 >= clip_x1 || clip_y0 >= clip_y1 {
        return;
    }
    let rect: Rect = mask.get_rect();
    let radius: CornerRadius = mask.get_radius();
    let half_w: f32 = rect.get_width() * 0.5;
    let half_h: f32 = rect.get_height() * 0.5;
    let max_r: f32 = half_w.min(half_h).max(0.0);
    if max_r <= 0.25 {
        return;
    }
    let mid_x: u32 = ((rect.get_x() + half_w).round().max(0.0) as u32).min(fb_w);
    let mid_y: u32 = (rect.get_y() + half_h).round().max(0.0) as u32;
    let rx0_base: u32 = (rect.get_x().floor().max(0.0) as u32).min(fb_w);
    let ry0_base: u32 = rect.get_y().floor().max(0.0) as u32;
    let rx1_base: u32 = (rect.right().ceil().max(0.0) as u32).min(fb_w);
    let ry1_base: u32 = rect.bottom().ceil().max(0.0) as u32;
    let r_tl: f32 = radius.get_top_left().min(max_r);
    if r_tl > 0.25 {
        let bx0: u32 = rx0_base.max(clip_x0);
        let bx1: u32 =
            (((rect.get_x() + r_tl + 1.0).ceil().max(0.0) as u32).min(mid_x)).min(clip_x1);
        let by0: u32 = ry0_base.max(clip_y0);
        let by1: u32 =
            (((rect.get_y() + r_tl + 1.0).ceil().max(0.0) as u32).min(mid_y)).min(clip_y1);
        if bx0 < bx1 && by0 < by1 {
            out.push((bx0, by0, bx1, by1));
        }
    }
    let r_tr: f32 = radius.get_top_right().min(max_r);
    if r_tr > 0.25 {
        let bx0: u32 =
            (((rect.right() - r_tr - 1.0).floor().max(0.0) as u32).max(mid_x)).max(clip_x0);
        let bx1: u32 = rx1_base.min(clip_x1);
        let by0: u32 = ry0_base.max(clip_y0);
        let by1: u32 =
            (((rect.get_y() + r_tr + 1.0).ceil().max(0.0) as u32).min(mid_y)).min(clip_y1);
        if bx0 < bx1 && by0 < by1 {
            out.push((bx0, by0, bx1, by1));
        }
    }
    let r_br: f32 = radius.get_bottom_right().min(max_r);
    if r_br > 0.25 {
        let bx0: u32 =
            (((rect.right() - r_br - 1.0).floor().max(0.0) as u32).max(mid_x)).max(clip_x0);
        let bx1: u32 = rx1_base.min(clip_x1);
        let by0: u32 =
            (((rect.bottom() - r_br - 1.0).floor().max(0.0) as u32).max(mid_y)).max(clip_y0);
        let by1: u32 = ry1_base.min(clip_y1);
        if bx0 < bx1 && by0 < by1 {
            out.push((bx0, by0, bx1, by1));
        }
    }
    let r_bl: f32 = radius.get_bottom_left().min(max_r);
    if r_bl > 0.25 {
        let bx0: u32 = rx0_base.max(clip_x0);
        let bx1: u32 =
            (((rect.get_x() + r_bl + 1.0).ceil().max(0.0) as u32).min(mid_x)).min(clip_x1);
        let by0: u32 =
            (((rect.bottom() - r_bl - 1.0).floor().max(0.0) as u32).max(mid_y)).max(clip_y0);
        let by1: u32 = ry1_base.min(clip_y1);
        if bx0 < bx1 && by0 < by1 {
            out.push((bx0, by0, bx1, by1));
        }
    }
}

/// Evaluates anti-aliased rounded-clip mask coverage in `[0.0, 1.0]` for physical pixel `(x, y)`.
///
/// # Arguments
///
/// - `u32` - Physical pixel X coordinate.
/// - `u32` - Physical pixel Y coordinate.
/// - `RoundedClipMask` - Physical rounded clip descriptor.
/// - `AntialiasingMode` - Active anti-aliasing policy.
///
/// # Returns
///
/// - `f32` - Mask coverage in `[0.0, 1.0]` (`1.0` inside, `0.0` outside).
#[must_use]
pub(crate) fn rounded_clip_coverage(
    pos_x: u32,
    pos_y: u32,
    mask: RoundedClipMask,
    aa: AntialiasingMode,
) -> f32 {
    let rect: Rect = mask.get_rect();
    let half_w: f32 = rect.get_width() * 0.5;
    let half_h: f32 = rect.get_height() * 0.5;
    let px: f32 = (pos_x as f32) + 0.5 - (rect.get_x() + half_w);
    let py: f32 = (pos_y as f32) + 0.5 - (rect.get_y() + half_h);
    let corner_r: f32 = quadrant_corner_radius(mask.get_radius(), px, py)
        .min(half_w)
        .min(half_h)
        .max(0.0);
    if corner_r <= 0.0 {
        return 1.0;
    }
    let qx: f32 = px.abs() - (half_w - corner_r);
    let qy: f32 = py.abs() - (half_h - corner_r);
    if qx <= 0.0 || qy <= 0.0 {
        let dist: f32 = qx.max(qy) - corner_r;
        if dist <= -1.0 {
            return 1.0;
        }
        if dist >= 1.0 {
            return 0.0;
        }
        if aa == AntialiasingMode::None {
            return if dist <= 0.0 { 1.0 } else { 0.0 };
        }
    } else {
        let d_sq: f32 = qx * qx + qy * qy;
        let r_in: f32 = corner_r - 1.0;
        if r_in >= 0.0 && d_sq <= r_in * r_in {
            return 1.0;
        }
        let r_out: f32 = corner_r + 1.0;
        if d_sq >= r_out * r_out {
            return 0.0;
        }
        if aa == AntialiasingMode::None {
            return if d_sq <= corner_r * corner_r {
                1.0
            } else {
                0.0
            };
        }
    }
    let (cov, _): (f32, f32) =
        rounded_box_supersampled_coverage(px, py, half_w, half_h, corner_r, 0.0);
    cov
}

/// Blends a single RGBA8 pixel inside `row` back toward `saved_rgba` using linear-light clip coverage `cov`.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination 4-byte pixel slice inside a framebuffer scanline.
/// - `[u8; 4]` - Pre-command saved RGBA8 pixel bytes.
/// - `f32` - Clip mask coverage in `[0.0, 1.0]` (`1.0` keeps current pixel, `0.0` restores `saved_rgba`).
#[inline(always)]
pub(crate) fn lerp_pixel_slice_from_saved_linear(dst: &mut [u8], saved_rgba: [u8; 4], cov: f32) {
    let cur: [u8; 4] = [dst[0], dst[1], dst[2], dst[3]];
    if cur == saved_rgba {
        return;
    }
    let char_item: f32 = cov.clamp(0.0, 1.0);
    let inv_c: f32 = 1.0 - char_item;
    let nr: f32 = (cur[0] as f32) * char_item + (saved_rgba[0] as f32) * inv_c;
    let ng: f32 = (cur[1] as f32) * char_item + (saved_rgba[1] as f32) * inv_c;
    let nb: f32 = (cur[2] as f32) * char_item + (saved_rgba[2] as f32) * inv_c;
    let na: f32 = (cur[3] as f32) * char_item + (saved_rgba[3] as f32) * inv_c;
    dst[0] = nr.round().clamp(0.0, 255.0) as u8;
    dst[1] = ng.round().clamp(0.0, 255.0) as u8;
    dst[2] = nb.round().clamp(0.0, 255.0) as u8;
    dst[3] = na.round().clamp(0.0, 255.0) as u8;
}

/// Evaluates rounded-clip coverage at `(x, y)` using `corner_masks` when cached, falling back to `rounded_clip_coverage`.
///
/// # Arguments
///
/// - `u32` - Physical pixel X coordinate.
/// - `u32` - Physical pixel Y coordinate.
/// - `RoundedClipMask` - Physical rounded clip descriptor.
/// - `&[CachedCornerMask]` - Read-only cached quadrant corner masks.
/// - `AntialiasingMode` - Active anti-aliasing policy.
///
/// # Returns
///
/// - `f32` - Exact coverage in `[0.0, 1.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn rounded_clip_coverage_cached(
    pos_x: u32,
    pos_y: u32,
    mask: RoundedClipMask,
    corner_masks: &[CachedCornerMask],
    aa: AntialiasingMode,
) -> f32 {
    let rect: Rect = mask.get_rect();
    let half_w: f32 = rect.get_width() * 0.5;
    let half_h: f32 = rect.get_height() * 0.5;
    let px: f32 = (pos_x as f32) + 0.5 - (rect.get_x() + half_w);
    let py: f32 = (pos_y as f32) + 0.5 - (rect.get_y() + half_h);
    let quad: usize = if px < 0.0 {
        if py < 0.0 { 0 } else { 3 }
    } else if py < 0.0 {
        1
    } else {
        2
    };
    let mask_id: u32 = mask.get_corner_mask_ids()[quad];
    if mask_id != u32::MAX
        && let Some(cm) = corner_masks.get(mask_id as usize)
    {
        let dim_i: i32 = cm.dim as i32;
        let origin_x: i32 = if quad == 0 || quad == 3 {
            rect.get_x().round() as i32
        } else {
            (rect.right().round() as i32) - dim_i
        };
        let origin_y: i32 = if quad == 0 || quad == 1 {
            rect.get_y().round() as i32
        } else {
            (rect.bottom().round() as i32) - dim_i
        };
        let mx: i32 = (pos_x as i32) - origin_x;
        let my: i32 = (pos_y as i32) - origin_y;
        if mx >= 0 && mx < dim_i && my >= 0 && my < dim_i {
            let cov_u8: u8 = cm.cov[(my as usize) * (cm.dim as usize) + (mx as usize)];
            return (cov_u8 as f32) * 0.0625;
        }
        return 1.0;
    }
    rounded_clip_coverage(pos_x, pos_y, mask, aa)
}

/// Returns `true` when every RGBA8 pixel in `rgba_slice` has alpha `255` using branchless 4-pixel chunk reduction.
///
/// # Arguments
///
/// - `&[u8]` - Contiguous RGBA8 pixel slice (4 bytes per pixel).
///
/// # Returns
///
/// - `bool` - `true` when all pixels in `rgba_slice` are fully opaque (`a == 255`).
#[inline(always)]
#[must_use]
pub(crate) fn is_rgba_slice_opaque(rgba_slice: &[u8]) -> bool {
    let mut alpha_and: u8 = 0xFF;
    let (chunks, rem): (&[[u8; 16]], &[u8]) = rgba_slice.as_chunks::<16>();
    for char_item in chunks.iter() {
        alpha_and &= char_item[3] & char_item[7] & char_item[11] & char_item[15];
        if alpha_and != 0xFF {
            return false;
        }
    }
    let rem_px: &[[u8; 4]] = rem.as_chunks::<4>().0;
    for px in rem_px.iter() {
        alpha_and &= px[3];
    }
    alpha_and == 0xFF
}

/// Blits a contiguous 1:1 RGBA8 source scanline onto `dst_span`, using `copy_from_slice` when all pixels are opaque.
///
/// # Arguments
///
/// - `&[u8]` - Contiguous RGBA8 source pixel slice.
/// - `&mut [u8]` - Contiguous RGBA8 destination pixel slice of equal length.
#[inline(always)]
pub(crate) fn blit_1to1_rgba_span(src_span: &[u8], dst_span: &mut [u8]) {
    let len: usize = src_span.len().min(dst_span.len());
    let src_s: &[u8] = &src_span[..len];
    let dst_s: &mut [u8] = &mut dst_span[..len];
    if is_rgba_slice_opaque(src_s) {
        dst_s.copy_from_slice(src_s);
        return;
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    if is_rgba_slice_opaque(dst_s) {
        let alpha_shuffle: v128 = i8x16(3, 3, 3, 3, 7, 7, 7, 7, 11, 11, 11, 11, 15, 15, 15, 15);
        let max_u8: v128 = u8x16_splat(255);
        let half_round: v128 = u16x8_splat(128);
        let opaque_alpha_mask: v128 = u32x4_splat(u32::from_ne_bytes([0, 0, 0, 255]));
        let (src_blocks, src_tail): (&[[u8; 16]], &[u8]) = src_s.as_chunks::<16>();
        let (dst_blocks, dst_tail): (&mut [[u8; 16]], &mut [u8]) = dst_s.as_chunks_mut::<16>();
        for (src_blk, dst_blk) in src_blocks.iter().zip(dst_blocks.iter_mut()) {
            // SAFETY: SIMD128 is enabled under this cfg and `[u8; 16]` holds 4 RGBA8 pixels.
            unsafe {
                let sv: v128 = v128_load(src_blk.as_ptr().cast::<v128>());
                let dv: v128 = v128_load(dst_blk.as_ptr().cast::<v128>());
                let sa: v128 = u8x16_swizzle(sv, alpha_shuffle);
                let inv_sa: v128 = u8x16_sub(max_u8, sa);
                let s_lo: v128 = u16x8_extend_low_u8x16(sv);
                let d_lo: v128 = u16x8_extend_low_u8x16(dv);
                let sa_lo: v128 = u16x8_extend_low_u8x16(sa);
                let inv_lo: v128 = u16x8_extend_low_u8x16(inv_sa);
                let p_lo: v128 = u16x8_add(
                    u16x8_add(u16x8_mul(s_lo, sa_lo), u16x8_mul(d_lo, inv_lo)),
                    half_round,
                );
                let out_lo: v128 = u16x8_shr(u16x8_add(p_lo, u16x8_shr(p_lo, 8)), 8);
                let s_hi: v128 = u16x8_extend_high_u8x16(sv);
                let d_hi: v128 = u16x8_extend_high_u8x16(dv);
                let sa_hi: v128 = u16x8_extend_high_u8x16(sa);
                let inv_hi: v128 = u16x8_extend_high_u8x16(inv_sa);
                let p_hi: v128 = u16x8_add(
                    u16x8_add(u16x8_mul(s_hi, sa_hi), u16x8_mul(d_hi, inv_hi)),
                    half_round,
                );
                let out_hi: v128 = u16x8_shr(u16x8_add(p_hi, u16x8_shr(p_hi, 8)), 8);
                let packed: v128 = v128_or(u8x16_narrow_i16x8(out_lo, out_hi), opaque_alpha_mask);
                v128_store(dst_blk.as_mut_ptr().cast::<v128>(), packed);
            }
        }
        for (sp, dp) in src_tail
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dst_tail.as_chunks_mut::<4>().0.iter_mut())
        {
            let sa: u32 = sp[3] as u32;
            if sa == 0 {
                continue;
            }
            if sa == 255 {
                *dp = *sp;
                continue;
            }
            let inv_sa: u32 = 255 - sa;
            dp[0] = (((sp[0] as u32) * sa + (dp[0] as u32) * inv_sa + 128) / 255).min(255) as u8;
            dp[1] = (((sp[1] as u32) * sa + (dp[1] as u32) * inv_sa + 128) / 255).min(255) as u8;
            dp[2] = (((sp[2] as u32) * sa + (dp[2] as u32) * inv_sa + 128) / 255).min(255) as u8;
            dp[3] = 255;
        }
        return;
    }
    let src_chunks: &[[u8; 4]] = src_s.as_chunks::<4>().0;
    let dst_chunks: &mut [[u8; 4]] = dst_s.as_chunks_mut::<4>().0;
    for (sp, dp) in src_chunks.iter().zip(dst_chunks.iter_mut()) {
        let sa: u32 = sp[3] as u32;
        if sa == 0 {
            continue;
        }
        if sa == 255 {
            *dp = *sp;
            continue;
        }
        let inv_sa: u32 = 255 - sa;
        let da: u32 = dp[3] as u32;
        if da == 255 {
            dp[0] = (((sp[0] as u32) * sa + (dp[0] as u32) * inv_sa) / 255).min(255) as u8;
            dp[1] = (((sp[1] as u32) * sa + (dp[1] as u32) * inv_sa) / 255).min(255) as u8;
            dp[2] = (((sp[2] as u32) * sa + (dp[2] as u32) * inv_sa) / 255).min(255) as u8;
            dp[3] = 255;
        } else {
            let out_a: u32 = sa + ((da * inv_sa + 127) / 255);
            dp[0] = ((((sp[0] as u32) * sa) + (((dp[0] as u32) * da * inv_sa + 127) / 255)) / out_a)
                .min(255) as u8;
            dp[1] = ((((sp[1] as u32) * sa) + (((dp[1] as u32) * da * inv_sa + 127) / 255)) / out_a)
                .min(255) as u8;
            dp[2] = ((((sp[2] as u32) * sa) + (((dp[2] as u32) * da * inv_sa + 127) / 255)) / out_a)
                .min(255) as u8;
            dp[3] = out_a.min(255) as u8;
        }
    }
}

/// Blends a single RGBA8 source pixel with anti-aliased coverage `cov` directly into destination 4-byte slice `dp`.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination 4-byte pixel slice.
/// - `[u8; 4]` - Source RGBA8 pixel bytes.
/// - `f32` - Shape coverage multiplier in `(0.0, 1.0]`.
#[inline(always)]
pub(crate) fn blend_rgba_pixel_with_cov(dp: &mut [u8], src_rgba: [u8; 4], cov: f32) {
    let sa: u32 = if cov >= 0.9995 {
        src_rgba[3] as u32
    } else {
        (((src_rgba[3] as f32) * cov).round().clamp(0.0, 255.0)) as u32
    };
    if sa == 0 {
        return;
    }
    if sa == 255 {
        dp[0] = src_rgba[0];
        dp[1] = src_rgba[1];
        dp[2] = src_rgba[2];
        dp[3] = 255;
        return;
    }
    let inv_sa: u32 = 255 - sa;
    let da: u32 = dp[3] as u32;
    if da == 255 {
        dp[0] = (((src_rgba[0] as u32) * sa + (dp[0] as u32) * inv_sa) / 255).min(255) as u8;
        dp[1] = (((src_rgba[1] as u32) * sa + (dp[1] as u32) * inv_sa) / 255).min(255) as u8;
        dp[2] = (((src_rgba[2] as u32) * sa + (dp[2] as u32) * inv_sa) / 255).min(255) as u8;
        dp[3] = 255;
    } else {
        let out_a: u32 = sa + ((da * inv_sa + 127) / 255);
        dp[0] = ((((src_rgba[0] as u32) * sa) + (((dp[0] as u32) * da * inv_sa + 127) / 255))
            / out_a)
            .min(255) as u8;
        dp[1] = ((((src_rgba[1] as u32) * sa) + (((dp[1] as u32) * da * inv_sa + 127) / 255))
            / out_a)
            .min(255) as u8;
        dp[2] = ((((src_rgba[2] as u32) * sa) + (((dp[2] as u32) * da * inv_sa + 127) / 255))
            / out_a)
            .min(255) as u8;
        dp[3] = out_a.min(255) as u8;
    }
}

/// Samples a single RGBA8 pixel using precomputed 8.8 fixed-point bilinear row offsets and horizontal LUT entry.
///
/// # Arguments
///
/// - `&[u8]` - Source RGBA8 pixel buffer.
/// - `(usize, usize, u32, u32)` - Vertical row parameters `(row0_px, row1_px, wy_256, iwy_256)`.
/// - `(usize, usize, u32)` - Horizontal LUT sample `(sx0, sx1, wx_256)`.
///
/// # Returns
///
/// - `[u8; 4]` - Bilinearly filtered RGBA8 pixel.
#[inline(always)]
#[must_use]
pub(crate) fn sample_bilinear_fixed(
    src_bytes: &[u8],
    y_params: (usize, usize, u32, u32),
    x_entry: (usize, usize, u32),
) -> [u8; 4] {
    let (row0, row1, wy, iwy): (usize, usize, u32, u32) = y_params;
    let (sx0, sx1, wx): (usize, usize, u32) = x_entry;
    let iwx: u32 = 256 - wx;
    if wy == 0 {
        let i0: usize = (row0 + sx0) * 4;
        let i1: usize = (row0 + sx1) * 4;
        if i1 + 4 > src_bytes.len() {
            return [0, 0, 0, 0];
        }
        let a0: u32 = src_bytes[i0 + 3] as u32;
        let a1: u32 = src_bytes[i1 + 3] as u32;
        if (a0 & a1) == 255 {
            return [
                (((src_bytes[i0] as u32) * iwx + (src_bytes[i1] as u32) * wx + 128) >> 8) as u8,
                (((src_bytes[i0 + 1] as u32) * iwx + (src_bytes[i1 + 1] as u32) * wx + 128) >> 8)
                    as u8,
                (((src_bytes[i0 + 2] as u32) * iwx + (src_bytes[i1 + 2] as u32) * wx + 128) >> 8)
                    as u8,
                255,
            ];
        }
        let aw0: u32 = a0 * iwx;
        let aw1: u32 = a1 * wx;
        let a_sum: u32 = aw0 + aw1;
        let a_val: u32 = (a_sum + 128) >> 8;
        if a_val == 0 || a_sum == 0 {
            return [0, 0, 0, 0];
        }
        let half_a: u32 = a_sum >> 1;
        let red_val: u32 = (((src_bytes[i0] as u32) * aw0 + (src_bytes[i1] as u32) * aw1 + half_a)
            / a_sum)
            .min(255);
        let green_val: u32 =
            (((src_bytes[i0 + 1] as u32) * aw0 + (src_bytes[i1 + 1] as u32) * aw1 + half_a)
                / a_sum)
                .min(255);
        let blue_val: u32 =
            (((src_bytes[i0 + 2] as u32) * aw0 + (src_bytes[i1 + 2] as u32) * aw1 + half_a)
                / a_sum)
                .min(255);
        return [red_val as u8, green_val as u8, blue_val as u8, a_val as u8];
    }
    let i00: usize = (row0 + sx0) * 4;
    let i10: usize = (row0 + sx1) * 4;
    let i01: usize = (row1 + sx0) * 4;
    let i11: usize = (row1 + sx1) * 4;
    if i11 + 4 > src_bytes.len() {
        return [0, 0, 0, 0];
    }
    let w00: u32 = iwx * iwy;
    let w10: u32 = wx * iwy;
    let w01: u32 = iwx * wy;
    let w11: u32 = wx * wy;
    let a00: u32 = src_bytes[i00 + 3] as u32;
    let a10: u32 = src_bytes[i10 + 3] as u32;
    let a01: u32 = src_bytes[i01 + 3] as u32;
    let a11: u32 = src_bytes[i11 + 3] as u32;
    if (a00 & a10 & a01 & a11) == 255 {
        return [
            (((src_bytes[i00] as u32) * w00
                + (src_bytes[i10] as u32) * w10
                + (src_bytes[i01] as u32) * w01
                + (src_bytes[i11] as u32) * w11
                + 32768)
                >> 16) as u8,
            (((src_bytes[i00 + 1] as u32) * w00
                + (src_bytes[i10 + 1] as u32) * w10
                + (src_bytes[i01 + 1] as u32) * w01
                + (src_bytes[i11 + 1] as u32) * w11
                + 32768)
                >> 16) as u8,
            (((src_bytes[i00 + 2] as u32) * w00
                + (src_bytes[i10 + 2] as u32) * w10
                + (src_bytes[i01 + 2] as u32) * w01
                + (src_bytes[i11 + 2] as u32) * w11
                + 32768)
                >> 16) as u8,
            255,
        ];
    }
    let aw00: u64 = (a00 as u64) * (w00 as u64);
    let aw10: u64 = (a10 as u64) * (w10 as u64);
    let aw01: u64 = (a01 as u64) * (w01 as u64);
    let aw11: u64 = (a11 as u64) * (w11 as u64);
    let a_sum: u64 = aw00 + aw10 + aw01 + aw11;
    let a_val: u32 = ((a_sum + 32768) >> 16) as u32;
    if a_val == 0 || a_sum == 0 {
        return [0, 0, 0, 0];
    }
    let half_a: u64 = a_sum >> 1;
    let radius_val: u64 = (((src_bytes[i00] as u64) * aw00
        + (src_bytes[i10] as u64) * aw10
        + (src_bytes[i01] as u64) * aw01
        + (src_bytes[i11] as u64) * aw11
        + half_a)
        / a_sum)
        .min(255);
    let geometry_val: u64 = (((src_bytes[i00 + 1] as u64) * aw00
        + (src_bytes[i10 + 1] as u64) * aw10
        + (src_bytes[i01 + 1] as u64) * aw01
        + (src_bytes[i11 + 1] as u64) * aw11
        + half_a)
        / a_sum)
        .min(255);
    let byte_val: u64 = (((src_bytes[i00 + 2] as u64) * aw00
        + (src_bytes[i10 + 2] as u64) * aw10
        + (src_bytes[i01 + 2] as u64) * aw01
        + (src_bytes[i11 + 2] as u64) * aw11
        + half_a)
        / a_sum)
        .min(255);
    [
        radius_val as u8,
        geometry_val as u8,
        byte_val as u8,
        a_val as u8,
    ]
}

/// Blends a single gradient pixel sample with coverage `cov` and bit-exact IGN dithering into scanline `row`.
///
/// # Arguments
///
/// - `&mut [u8]` - Mutable destination framebuffer scanline slice.
/// - `u32` - Physical pixel X coordinate within `row`.
/// - `f32` - Precomputed vertical IGN phase `(y as f32) * 0.005_837_15`.
/// - `Color` - Interpolated gradient stop color at `(x, y)`.
/// - `f32` - Coverage multiplier in `(0.0, 1.0]`.
#[inline(always)]
pub(crate) fn blend_gradient_row_pixel(
    row: &mut [u8],
    pos_x: u32,
    y_term: f32,
    sample: Color,
    cov: f32,
) {
    let off: usize = (pos_x as usize) * 4;
    let alpha_f: f32 = ((sample.get_alpha() as f32) * (1.0 / 255.0)) * cov;
    if alpha_f <= 0.0002 || off + 4 > row.len() {
        return;
    }
    let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
    let ign: f32 = (52.982_918 * (((pos_x as f32) + 0.5) * 0.067_110_56 + y_term).fract()).fract();
    if alpha_val >= 0.9995 {
        row[off] = sample.get_red();
        row[off + 1] = sample.get_green();
        row[off + 2] = sample.get_blue();
        row[off + 3] = 255;
        return;
    }
    let inv_a: f32 = 1.0 - alpha_val;
    let sr: f32 = sample.get_red() as f32;
    let sg: f32 = sample.get_green() as f32;
    let sb: f32 = sample.get_blue() as f32;
    let dr: f32 = row[off] as f32;
    let dg: f32 = row[off + 1] as f32;
    let db: f32 = row[off + 2] as f32;
    row[off] = (sr * alpha_val + dr * inv_a + ign).clamp(0.0, 255.0) as u8;
    row[off + 1] = (sg * alpha_val + dg * inv_a + ign).clamp(0.0, 255.0) as u8;
    row[off + 2] = (sb * alpha_val + db * inv_a + ign).clamp(0.0, 255.0) as u8;
    let sa_u32: u32 = (alpha_val * 255.0 + 0.5) as u32;
    let va: u32 = (row[off + 3] as u32) * (255 - sa_u32) + 128;
    row[off + 3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
}

/// Evaluates anti-aliased coverage for a rounded-rectangle gradient corner/edge pixel without redundant SDF work.
///
/// # Arguments
///
/// - `(f32, f32, f32, f32)` - Tuple `(px, py, half_w, half_h)` relative to box center.
/// - `CornerRadius` - Physical per-quadrant corner radii.
/// - `AntialiasingMode` - Active anti-aliasing policy.
///
/// # Returns
///
/// - `f32` - Pixel coverage in `[0.0, 1.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn gradient_rounded_pixel_coverage(
    geom: (f32, f32, f32, f32),
    radius: CornerRadius,
    aa: AntialiasingMode,
) -> f32 {
    let (px, py, half_w, half_h): (f32, f32, f32, f32) = geom;
    let corner_r: f32 = quadrant_corner_radius(radius, px, py)
        .min(half_w)
        .min(half_h)
        .max(0.0);
    let dist: f32 = rounded_box_sdf(px, py, half_w, half_h, corner_r);
    if dist > 0.85 {
        return 0.0;
    }
    if dist < -0.85 {
        return 1.0;
    }
    let in_corner: bool = aa != AntialiasingMode::None
        && corner_r > 0.5
        && px.abs() > (half_w - corner_r - 1.5)
        && py.abs() > (half_h - corner_r - 1.5);
    if in_corner {
        rounded_box_supersampled_coverage(px, py, half_w, half_h, corner_r, 0.0).0
    } else {
        sdf_coverage(dist, aa)
    }
}

/// Computes tight non-cutout bounding span `[out0, out1)` inside `[start, end)` excluding `[cut0, cut1)`.
///
/// # Arguments
///
/// - `u32` - Inclusive span start X.
/// - `u32` - Exclusive span end X.
/// - `u32` - Inclusive cutout start X.
/// - `u32` - Exclusive cutout end X.
///
/// # Returns
///
/// - `(u32, u32)` - Tight bounding active interval `(out0, out1)` (`out0 >= out1` when empty).
#[inline(always)]
#[must_use]
pub(crate) fn active_span_bounds(start: u32, end: u32, cut0: u32, cut1: u32) -> (u32, u32) {
    if start >= end {
        return (end, end);
    }
    if cut0 >= cut1 || cut1 <= start || cut0 >= end {
        return (start, end);
    }
    if cut0 <= start && cut1 >= end {
        return (end, end);
    }
    if cut0 <= start {
        return (cut1, end);
    }
    if cut1 >= end {
        return (start, cut0);
    }
    (start, end)
}

/// Evaluates bit-exact rounded-box signed distance for a shadow corner pixel with sqrt-free non-arc branches and early cutoff reject.
///
/// # Arguments
///
/// - `f32` - Absolute horizontal offset `|px|` from caster center.
/// - `f32` - Precomputed row vertical corner coordinate `|py| - half_h + r`.
/// - `f32` - Precomputed squared positive vertical offset `qy.max(0.0)^2`.
/// - `(f32, f32, f32, f32)` - Tuple `(half_w, r, cutoff, cutoff_r_safe_sq)`.
///
/// # Returns
///
/// - `f32` - Exact signed distance (or `cutoff` when conservatively outside cutoff).
#[inline(always)]
#[must_use]
pub(crate) fn shadow_corner_dist_fast(
    px_abs: f32,
    qy: f32,
    qy_pos_sq: f32,
    geom: (f32, f32, f32, f32),
) -> f32 {
    let (half_w, red_val, cutoff, cutoff_r_safe_sq): (f32, f32, f32, f32) = geom;
    let qx: f32 = px_abs - half_w + red_val;
    if qx > 0.0 {
        if qy > 0.0 {
            let d_sq: f32 = qx * qx + qy_pos_sq;
            if d_sq >= cutoff_r_safe_sq {
                return cutoff;
            }
            d_sq.sqrt() - red_val
        } else {
            qx - red_val
        }
    } else if qy > 0.0 {
        qy - red_val
    } else {
        qx.max(qy) - red_val
    }
}

/// Blends a single shadow pixel into `row` at `x` using hoisted linear tint RGB and bit-exact IGN dithering.
///
/// # Arguments
///
/// - `&mut [u8]` - Mutable target framebuffer scanline slice.
/// - `u32` - Physical pixel X coordinate within `row`.
/// - `f32` - Precomputed vertical IGN term `(y as f32) * 0.005_837_15`.
/// - `[u8; 3]` - Shadow tint sRGB bytes `[r, g, b]`.
/// - `[f32; 3]` - Hoisted linear shadow tint `[sr, sg, sb]`.
/// - `f32` - Continuous shadow opacity in `(0.0005, 1.0]`.
#[inline(always)]
pub(crate) fn blend_shadow_row_pixel(
    row: &mut [u8],
    pos_x: u32,
    y_term: f32,
    color_rgb: [u8; 3],
    lin_rgb: [f32; 3],
    alpha_f: f32,
) {
    let off: usize = (pos_x as usize) * 4;
    if off + 4 > row.len() {
        return;
    }
    let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
    if alpha_val >= 0.9995 {
        row[off] = color_rgb[0];
        row[off + 1] = color_rgb[1];
        row[off + 2] = color_rgb[2];
        row[off + 3] = 255;
        return;
    }
    let inv_a: f32 = 1.0 - alpha_val;
    let dr: f32 = SRGB_TO_LIN_LUT[row[off] as usize];
    let dg: f32 = SRGB_TO_LIN_LUT[row[off + 1] as usize];
    let db: f32 = SRGB_TO_LIN_LUT[row[off + 2] as usize];
    let ir: usize = ((lin_rgb[0] * alpha_val + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let ig: usize = ((lin_rgb[1] * alpha_val + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let ib: usize = ((lin_rgb[2] * alpha_val + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
    let item_count: f32 = (52.982_918 * ((pos_x as f32) * 0.067_110_56 + y_term).fract()).fract();
    let dq: i32 = ((item_count - 0.5) * 16.0) as i32 + 8;
    row[off] = (((LIN_TO_SRGB_Q4_LUT[ir] as i32) + dq) >> 4).clamp(0, 255) as u8;
    row[off + 1] = (((LIN_TO_SRGB_Q4_LUT[ig] as i32) + dq) >> 4).clamp(0, 255) as u8;
    row[off + 2] = (((LIN_TO_SRGB_Q4_LUT[ib] as i32) + dq) >> 4).clamp(0, 255) as u8;
    let sa_u32: u32 = (alpha_val * 255.0) as u32;
    let va: u32 = (row[off + 3] as u32) * (255 - sa_u32) + 128;
    row[off + 3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
}

/// Blends one symmetrically mirrored corner shadow pixel using shared precomputed parameters and a 1-pixel destination cache.
///
/// # Arguments
///
/// - `&mut [u8]` - Mutable target framebuffer scanline slice.
/// - `u32` - Physical pixel X coordinate within `row`.
/// - `f32` - Precomputed vertical IGN term `(y as f32) * 0.005_837_15`.
/// - `ShadowStripParams` - Precomputed linear blend factors for this corner sample.
/// - `&mut ShadowPixelCache` - Single-pixel destination Q4 cache shared across mirrored quadrants.
#[inline(always)]
pub(crate) fn blend_shadow_mirrored_pixel(
    row: &mut [u8],
    pos_x: u32,
    y_term: f32,
    params: ShadowStripParams,
    cache: &mut ShadowPixelCache,
) {
    let off: usize = (pos_x as usize) * 4;
    if off + 4 > row.len() {
        return;
    }
    let dst_u32: u32 = u32::from_ne_bytes([row[off], row[off + 1], row[off + 2], row[off + 3]]);
    if !cache.valid || dst_u32 != cache.dst_u32 {
        let dr: f32 = SRGB_TO_LIN_LUT[row[off] as usize];
        let dg: f32 = SRGB_TO_LIN_LUT[row[off + 1] as usize];
        let db: f32 = SRGB_TO_LIN_LUT[row[off + 2] as usize];
        let ir: usize = ((params.sr_a + dr * params.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ig: usize = ((params.sg_a + dg * params.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ib: usize = ((params.sb_a + db * params.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        cache.dst_u32 = dst_u32;
        cache.q4_r = LIN_TO_SRGB_Q4_LUT[ir] as i32;
        cache.q4_g = LIN_TO_SRGB_Q4_LUT[ig] as i32;
        cache.q4_b = LIN_TO_SRGB_Q4_LUT[ib] as i32;
        cache.out_a = if row[off + 3] == 255 {
            255
        } else {
            let va: u32 = (row[off + 3] as u32) * params.inv_a_u32 + 128;
            (params.sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8
        };
        cache.valid = true;
    }
    let item_count: f32 = (52.982_918 * ((pos_x as f32) * 0.067_110_56 + y_term).fract()).fract();
    let dq: i32 = ((item_count - 0.5) * 16.0) as i32 + 8;
    row[off] = ((cache.q4_r + dq) >> 4) as u8;
    row[off + 1] = ((cache.q4_g + dq) >> 4) as u8;
    row[off + 2] = ((cache.q4_b + dq) >> 4) as u8;
    row[off + 3] = cache.out_a;
}

/// Precomputes 1D horizontal Gaussian shadow falloff samples for vertical side strip `[x_start, x_end)`.
///
/// # Arguments
///
/// - `(u32, u32)` - Inclusive/exclusive horizontal pixel span `(x_start, x_end)`.
/// - `&ShadowRenderContext` - Shared shadow geometry and hoisted linear tint constants.
/// - `&mut Vec<ShadowStripHot>` - Output hot per-column cache vector (cleared and populated).
/// - `&mut Vec<ShadowStripParams>` - Output cold blend parameter vector (cleared and populated).
///
/// # Returns
///
/// - `(u32, u32)` - Trimmed active horizontal span `(act0, act1)` matching the populated vectors (`act0 >= act1` when empty).
#[must_use]
pub(crate) fn build_shadow_vertical_strip(
    x_span: (u32, u32),
    ctx: &ShadowRenderContext,
    hot_out: &mut Vec<ShadowStripHot>,
    params_out: &mut Vec<ShadowStripParams>,
) -> (u32, u32) {
    hot_out.clear();
    params_out.clear();
    let (x_start, x_end): (u32, u32) = x_span;
    if x_start >= x_end {
        return (x_end, x_end);
    }
    let mut first_active: Option<u32> = None;
    let mut last_active_end: u32 = x_start;
    for pos_x in x_start..x_end {
        let dist: f32 = ((pos_x as f32) + 0.5 - ctx.cx).abs() - ctx.half_w;
        let alpha_f: f32 = if dist < ctx.cutoff {
            ctx.base_alpha * fast_gaussian_shadow_falloff(dist, ctx.inv_sigma)
        } else {
            0.0
        };
        if alpha_f <= 0.0005 {
            if first_active.is_some() {
                hot_out.push(ShadowStripHot::default());
                params_out.push(ShadowStripParams::default());
            }
            continue;
        }
        if first_active.is_none() {
            first_active = Some(pos_x);
        }
        last_active_end = pos_x + 1;
        let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
        let ign_x: f32 = (pos_x as f32) * 0.067_110_56;
        if alpha_val >= 0.9995 {
            hot_out.push(ShadowStripHot {
                ign_x,
                cached_dst: 0,
                q4_r: 0,
                q4_g: 0,
                q4_b: 0,
                out_a: 255,
                state: 3,
            });
            params_out.push(ShadowStripParams::default());
        } else {
            let inv_a: f32 = 1.0 - alpha_val;
            let sa_u32: u32 = (alpha_val * 255.0) as u32;
            hot_out.push(ShadowStripHot {
                ign_x,
                cached_dst: 0,
                q4_r: 0,
                q4_g: 0,
                q4_b: 0,
                out_a: 0,
                state: 1,
            });
            params_out.push(ShadowStripParams {
                sr_a: ctx.lin_rgb[0] * alpha_val,
                sg_a: ctx.lin_rgb[1] * alpha_val,
                sb_a: ctx.lin_rgb[2] * alpha_val,
                inv_a,
                sa_u32,
                inv_a_u32: 255 - sa_u32,
            });
        }
    }
    let Some(act0) = first_active else {
        return (x_end, x_end);
    };
    let active_len: usize = (last_active_end - act0) as usize;
    hot_out.truncate(active_len);
    params_out.truncate(active_len);
    (act0, last_active_end)
}

/// Applies precomputed 1D horizontal shadow strip samples across `[span_x0, span_x1)` onto scanline `row`.
///
/// # Arguments
///
/// - `&mut [u8]` - Mutable destination framebuffer scanline slice.
/// - `(u32, u32, u32)` - Tuple `(span_x0, span_x1, strip_origin_x)`.
/// - `f32` - Precomputed vertical IGN term `(y as f32) * 0.005_837_15`.
/// - `[u8; 3]` - Shadow tint sRGB bytes `[r, g, b]`.
/// - `&mut [ShadowStripHot]` - Mutable hot per-column destination cache slice.
/// - `&[ShadowStripParams]` - Cold per-column linear blend parameter slice.
///
/// # Returns
///
/// - `usize` - Number of shaded pixels written within `[span_x0, span_x1)`.
#[inline(always)]
#[must_use]
pub(crate) fn apply_shadow_strip_span(
    row: &mut [u8],
    span_coords: (u32, u32, u32),
    y_term: f32,
    color_rgb: [u8; 3],
    hot: &mut [ShadowStripHot],
    params: &[ShadowStripParams],
) -> usize {
    let (span_x0, span_x1, strip_origin_x): (u32, u32, u32) = span_coords;
    if span_x0 >= span_x1 {
        return 0;
    }
    let start_idx: usize = (span_x0 - strip_origin_x) as usize;
    let count: usize = (span_x1 - span_x0) as usize;
    let byte_start: usize = (span_x0 as usize) * 4;
    let byte_end: usize = (span_x1 as usize) * 4;
    if byte_end > row.len() || start_idx + count > hot.len() || start_idx + count > params.len() {
        return 0;
    }
    let dst_chunks: &mut [[u8; 4]] = row[byte_start..byte_end].as_chunks_mut::<4>().0;
    let hot_slice: &mut [ShadowStripHot] = &mut hot[start_idx..start_idx + count];
    let params_slice: &[ShadowStripParams] = &params[start_idx..start_idx + count];
    let mut shaded: usize = 0;
    for (idx, (px, height_val)) in dst_chunks.iter_mut().zip(hot_slice.iter_mut()).enumerate() {
        let state: u8 = height_val.state;
        if state == 0 {
            continue;
        }
        if state == 3 {
            px[0] = color_rgb[0];
            px[1] = color_rgb[1];
            px[2] = color_rgb[2];
            px[3] = 255;
            shaded += 1;
            continue;
        }
        let dst_u32: u32 = u32::from_ne_bytes(*px);
        if state != 2 || dst_u32 != height_val.cached_dst {
            let point_val: ShadowStripParams = params_slice[idx];
            let dr: f32 = SRGB_TO_LIN_LUT[px[0] as usize];
            let dg: f32 = SRGB_TO_LIN_LUT[px[1] as usize];
            let db: f32 = SRGB_TO_LIN_LUT[px[2] as usize];
            let ir: usize =
                ((point_val.sr_a + dr * point_val.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            let ig: usize =
                ((point_val.sg_a + dg * point_val.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            let ib: usize =
                ((point_val.sb_a + db * point_val.inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            height_val.cached_dst = dst_u32;
            height_val.q4_r = LIN_TO_SRGB_Q4_LUT[ir] as i16;
            height_val.q4_g = LIN_TO_SRGB_Q4_LUT[ig] as i16;
            height_val.q4_b = LIN_TO_SRGB_Q4_LUT[ib] as i16;
            height_val.out_a = if px[3] == 255 {
                255
            } else {
                let va: u32 = (px[3] as u32) * point_val.inv_a_u32 + 128;
                (point_val.sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8
            };
            height_val.state = 2;
        }
        let item_count: f32 = (52.982_918 * (height_val.ign_x + y_term).fract()).fract();
        let dq: i32 = ((item_count - 0.5) * 16.0) as i32 + 8;
        px[0] = (((height_val.q4_r as i32) + dq) >> 4) as u8;
        px[1] = (((height_val.q4_g as i32) + dq) >> 4) as u8;
        px[2] = (((height_val.q4_b as i32) + dq) >> 4) as u8;
        px[3] = height_val.out_a;
        shaded += 1;
    }
    shaded
}

/// Copies RGBA8 pixels from `src` into `dst` while applying bit-exact 256-entry linear-light LUTs with 4-pixel run-skipping.
///
/// # Arguments
///
/// - `&[u8]` - Source RGBA8 pixel byte slice.
/// - `&mut [u8]` - Destination RGBA8 pixel byte slice of matching length.
/// - `&[[u8; 256]; 4]` - Precomputed per-channel lookup tables `[lut_r, lut_g, lut_b, lut_a]`.
#[inline(always)]
pub(crate) fn apply_rgba_luts_copy(src: &[u8], dst: &mut [u8], luts: &[[u8; 256]; 4]) {
    let [lut_r, lut_g, lut_b, lut_a]: &[[u8; 256]; 4] = luts;
    let src_px: &[[u8; 4]] = src.as_chunks::<4>().0;
    let dst_px: &mut [[u8; 4]] = dst.as_chunks_mut::<4>().0;
    let Some(&first_px) = src_px.first() else {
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
    let (src_blocks, src_rem): (&[[[u8; 4]; 4]], &[[u8; 4]]) = src_px.as_chunks::<4>();
    let (dst_blocks, dst_rem): (&mut [[[u8; 4]; 4]], &mut [[u8; 4]]) = dst_px.as_chunks_mut::<4>();
    for (sb, db) in src_blocks.iter().zip(dst_blocks.iter_mut()) {
        let p0: [u8; 4] = sb[0];
        let p1: [u8; 4] = sb[1];
        let p2: [u8; 4] = sb[2];
        let p3: [u8; 4] = sb[3];
        let w0: u32 = u32::from_ne_bytes(p0);
        let w1: u32 = u32::from_ne_bytes(p1);
        let w2: u32 = u32::from_ne_bytes(p2);
        let w3: u32 = u32::from_ne_bytes(p3);
        let diff: u32 = (w0 ^ prev_src) | (w1 ^ prev_src) | (w2 ^ prev_src) | (w3 ^ prev_src);
        if diff == 0 {
            *db = prev_dst4;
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
        *db = [d0, d1, d2, d3];
        prev_src = w3;
        prev_dst = d3;
        prev_dst4 = [prev_dst; 4];
    }
    for (sp, dp) in src_rem.iter().zip(dst_rem.iter_mut()) {
        dp[0] = lut_r[sp[0] as usize];
        dp[1] = lut_g[sp[1] as usize];
        dp[2] = lut_b[sp[2] as usize];
        dp[3] = lut_a[sp[3] as usize];
    }
}

/// Expands optional bounding rectangle `acc` to include non-empty physical rectangle `rect`.
///
/// # Arguments
///
/// - `&mut Option<Rect>` - Accumulator union rectangle.
/// - `Rect` - Candidate rectangle to union into `acc`.
#[inline(always)]
pub(crate) fn expand_opt_rect(acc: &mut Option<Rect>, rect: Rect) {
    if rect.get_width() <= 0.0 || rect.get_height() <= 0.0 {
        return;
    }
    if let Some(cur) = *acc {
        let x0: f32 = cur.get_x().min(rect.get_x());
        let y0: f32 = cur.get_y().min(rect.get_y());
        let x1: f32 = cur.right().max(rect.right());
        let y1: f32 = cur.bottom().max(rect.bottom());
        *acc = Some(Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)));
    } else {
        *acc = Some(rect);
    }
}

/// Restores a horizontal band strip from `src` into `dst` over `[x0_bytes, x0_bytes + row_bytes)` with optional fused scrim LUT.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination horizontal band pixel buffer.
/// - `&[u8]` - Matching source horizontal band pixel buffer from `base_cache_pixels`.
/// - `(usize, usize, usize, usize)` - Row layout `(row_stride, height, x0_bytes, row_bytes)`.
/// - `Option<&[[u8; 256]; 4]>` - Optional 256-entry linear-light scrim LUT fused into the restore pass.
#[inline(always)]
pub(crate) fn restore_band_strip(
    dst: &mut [u8],
    src: &[u8],
    row_spec: (usize, usize, usize, usize),
    scrim_luts: Option<&[[u8; 256]; 4]>,
) {
    let (row_stride, height, x0_bytes, row_bytes): (usize, usize, usize, usize) = row_spec;
    if row_bytes == 0 || height == 0 || dst.len() != src.len() {
        return;
    }
    let full_width: bool = x0_bytes == 0 && row_bytes == row_stride;
    if let Some(luts) = scrim_luts {
        if full_width {
            apply_rgba_luts_copy(src, dst, luts);
        } else {
            let end_bytes: usize = x0_bytes.saturating_add(row_bytes);
            if end_bytes > row_stride {
                return;
            }
            for row_idx in 0..height {
                let row_off: usize = row_idx * row_stride;
                apply_rgba_luts_copy(
                    &src[row_off + x0_bytes..row_off + end_bytes],
                    &mut dst[row_off + x0_bytes..row_off + end_bytes],
                    luts,
                );
            }
        }
    } else if full_width {
        dst.copy_from_slice(src);
    } else {
        let end_bytes: usize = x0_bytes.saturating_add(row_bytes);
        if end_bytes > row_stride {
            return;
        }
        for row_idx in 0..height {
            let row_off: usize = row_idx * row_stride;
            dst[row_off + x0_bytes..row_off + end_bytes]
                .copy_from_slice(&src[row_off + x0_bytes..row_off + end_bytes]);
        }
    }
}

/// Computes the vertical offset from the line top for a glyph bitmap using its typographic baseline when available.
///
/// # Arguments
///
/// - `f32` - Physical line height in pixels.
/// - `f32` - Physical font size in pixels.
/// - `f32` - Glyph bitmap height in pixels.
/// - `u16` - Glyph baseline distance from the bitmap top in pixels (`0` selects legacy centering).
///
/// # Returns
///
/// - `f32` - Vertical pixel offset from the line top.
#[must_use]
pub(crate) fn glyph_baseline_v_offset(
    line_h_phys: f32,
    font_size_phys: f32,
    glyph_h: f32,
    baseline_y: u16,
) -> f32 {
    if baseline_y > 0 {
        canonical_line_baseline_offset(line_h_phys, font_size_phys) - (baseline_y as f32)
    } else {
        ((line_h_phys - glyph_h) * 0.5).round()
    }
}

/// Computes the separable box-filter half-radius whose variance matches the GPU Dual-Kawase `BackdropBlur` kernel for `phys_blur`.
///
/// # Arguments
///
/// - `f32` - Physical blur radius in pixels.
///
/// # Returns
///
/// - `u32` - Variance-matched box-filter half-radius in `1..=BLUR_MAX_BOX_RADIUS`.
#[must_use]
pub(crate) fn kawase_matched_box_radius(phys_blur: f32) -> u32 {
    let offset: f32 = (phys_blur.clamp(BLUR_KAWASE_OFFSET_MIN, BLUR_MAX_PHYS_RADIUS)
        * BLUR_KAWASE_OFFSET_SCALE)
        .clamp(BLUR_KAWASE_OFFSET_MIN, BLUR_KAWASE_OFFSET_MAX);
    let sigma: f32 = offset * BLUR_KAWASE_SIGMA_SLOPE + BLUR_KAWASE_SIGMA_BIAS;
    let radius: f32 = ((1.0 + 12.0 * sigma * sigma).sqrt() - 1.0) * 0.5;
    (radius.round() as u32).clamp(1, BLUR_MAX_BOX_RADIUS)
}

/// Computes exact Q24 fixed-point reciprocal `ceil(2^24 / (2*rad + 1))` matching integer division `sum / (2*rad + 1)` bit-for-bit for all `rad <= BLUR_MAX_BOX_RADIUS`.
///
/// # Arguments
///
/// - `u32` - Clamped integer box-filter half-radius (`1..=BLUR_MAX_BOX_RADIUS`).
///
/// # Returns
///
/// - `u64` - Fixed-point Q24 reciprocal multiplier.
#[inline(always)]
#[must_use]
pub(crate) const fn blur_inv_window_q24(rad: u32) -> u64 {
    let win: u64 = (rad as u64) * 2 + 1;
    (1_u64 << 24).div_ceil(win)
}

/// Executes Pass 1 of separable sliding-window `O(W*H)` `BackdropBlur` into disjoint `horiz_strip` for halo rows `[row_range.0, row_range.1)`.
///
/// # Arguments
///
/// - `&[u8]` - Immutable framebuffer RGBA8 bytes.
/// - `&mut [[u8; 4]]` - Mutable horizontal scratch slice covering strictly `(row_range.1 - row_range.0) * sw` pixels.
/// - `&BlurPassDesc` - Shared blur pass descriptor.
/// - `(usize, usize)` - Local halo row range `(ly_start, ly_end)`.
pub(crate) fn blur_horiz_strip_slices(
    fb_pixels: &[u8],
    horiz_strip: &mut [[u8; 4]],
    desc: &BlurPassDesc,
    row_range: (usize, usize),
) {
    let (ly_start, ly_end): (usize, usize) = row_range;
    let stroke_width: usize = desc.sw as usize;
    let sh: usize = desc.sh as usize;
    let clamped_end: usize = ly_end.min(sh);
    if stroke_width == 0 || ly_start >= clamped_end {
        return;
    }
    let fb_stride: usize = (desc.fb_w as usize) * 4;
    let sx0_bytes: usize = (desc.sx0 as usize) * 4;
    let r_i: isize = desc.rad as isize;
    let sw_i: isize = stroke_width as isize;
    let inv_q24: u64 = desc.inv_win_q24;
    for ly in ly_start..clamped_end {
        let fb_y: usize = (desc.sy0 as usize) + ly;
        let row_start: usize = fb_y * fb_stride + sx0_bytes;
        let row_end: usize = row_start + stroke_width * 4;
        let Some(src_bytes) = fb_pixels.get(row_start..row_end) else {
            continue;
        };
        let src_px: &[[u8; 4]] = src_bytes.as_chunks::<4>().0;
        let local_off: usize = (ly - ly_start) * stroke_width;
        let Some(dst_row) = horiz_strip.get_mut(local_off..local_off + stroke_width) else {
            continue;
        };
        let mut ar: u32 = 0;
        let mut ag: u32 = 0;
        let mut ab: u32 = 0;
        let mut aa: u32 = 0;
        for dx in -r_i..=r_i {
            let nx: usize = dx.clamp(0, sw_i - 1) as usize;
            let px: [u8; 4] = src_px[nx];
            ar += px[0] as u32;
            ag += px[1] as u32;
            ab += px[2] as u32;
            aa += px[3] as u32;
        }
        dst_row[0] = [
            (((ar as u64) * inv_q24) >> 24) as u8,
            (((ag as u64) * inv_q24) >> 24) as u8,
            (((ab as u64) * inv_q24) >> 24) as u8,
            (((aa as u64) * inv_q24) >> 24) as u8,
        ];
        for (lx, dst_px) in dst_row.iter_mut().enumerate().take(stroke_width).skip(1) {
            let out_x: usize = ((lx as isize) - 1 - r_i).clamp(0, sw_i - 1) as usize;
            let in_x: usize = ((lx as isize) + r_i).clamp(0, sw_i - 1) as usize;
            let out_px: [u8; 4] = src_px[out_x];
            let in_px: [u8; 4] = src_px[in_x];
            ar = ar + (in_px[0] as u32) - (out_px[0] as u32);
            ag = ag + (in_px[1] as u32) - (out_px[1] as u32);
            ab = ab + (in_px[2] as u32) - (out_px[2] as u32);
            aa = aa + (in_px[3] as u32) - (out_px[3] as u32);
            *dst_px = [
                (((ar as u64) * inv_q24) >> 24) as u8,
                (((ag as u64) * inv_q24) >> 24) as u8,
                (((ab as u64) * inv_q24) >> 24) as u8,
                (((aa as u64) * inv_q24) >> 24) as u8,
            ];
        }
    }
}

/// Executes Pass 1 of separable sliding-window `O(W*H)` `BackdropBlur` over halo rows `[ly_start, ly_end)` inside a native parallel worker strip.
///
/// # Arguments
///
/// - `&BlurPassDesc` - Shared blur pass descriptor referencing read-only framebuffer pixels and mutable horizontal scratch.
/// - `usize` - Inclusive starting local halo row index (`0..sh`).
/// - `usize` - Exclusive ending local halo row index (`ly_start..=sh`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn blur_horiz_strip(desc: &BlurPassDesc, ly_start: usize, ly_end: usize) {
    let stroke_width: usize = desc.sw as usize;
    let sh: usize = desc.sh as usize;
    let clamped_end: usize = ly_end.min(sh);
    if stroke_width == 0 || ly_start >= clamped_end || desc.fb_ptr == 0 || desc.horiz_ptr == 0 {
        return;
    }
    let strip_start: usize = ly_start.saturating_mul(stroke_width);
    let strip_elems: usize = (clamped_end - ly_start).saturating_mul(stroke_width);
    if strip_start.saturating_add(strip_elems) > desc.horiz_len {
        return;
    }
    let fb_pixels: &[u8] =
        unsafe { from_raw_parts(RawAddr::new(desc.fb_ptr).as_const_ptr::<u8>(), desc.fb_len) };
    let horiz_strip: &mut [[u8; 4]] = unsafe {
        from_raw_parts_mut(
            RawAddr::new(desc.horiz_ptr)
                .as_mut_ptr::<[u8; 4]>()
                .add(strip_start),
            strip_elems,
        )
    };
    blur_horiz_strip_slices(fb_pixels, horiz_strip, desc, (ly_start, clamped_end));
}

/// Evaluates whether physical pixel center `(x + 0.5, y + 0.5)` lies inside the rounded backdrop-blur destination mask.
///
/// # Arguments
///
/// - `u32` - Physical X coordinate.
/// - `u32` - Physical Y coordinate.
/// - `(f32, f32, f32, f32)` - Tuple `(cx, cy, hx, hy)` center and half-extents.
/// - `CornerRadius` - Physical corner radii.
///
/// # Returns
///
/// - `bool` - `true` when the pixel lies inside the rounded backdrop-blur shape (`dist <= 0.5`).
#[inline(always)]
#[must_use]
fn blur_pixel_inside_rounded(
    pos_x: u32,
    pos_y: u32,
    box_geom: (f32, f32, f32, f32),
    radius: CornerRadius,
) -> bool {
    let (cx, cy, hx, hy): (f32, f32, f32, f32) = box_geom;
    let px_f: f32 = (pos_x as f32) + 0.5 - cx;
    let py_f: f32 = (pos_y as f32) + 0.5 - cy;
    let corner_r: f32 = if px_f < 0.0 {
        if py_f < 0.0 {
            radius.get_top_left()
        } else {
            radius.get_bottom_left()
        }
    } else if py_f < 0.0 {
        radius.get_top_right()
    } else {
        radius.get_bottom_right()
    }
    .min(hx)
    .min(hy)
    .max(0.0);
    let qx: f32 = px_f.abs() - (hx - corner_r);
    let qy: f32 = py_f.abs() - (hy - corner_r);
    let dist: f32 = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - corner_r;
    dist <= 0.5
}

/// Vectorized 4-pixel vertical blur row accumulation (`col_sums[x] += h_row[x]`) across NEON, SSE2, WASM-SIMD128, and scalar.
///
/// # Arguments
///
/// - `&mut [[u32; 4]]` - Mutable RGBA column sum accumulators.
/// - `&[[u8; 4]]` - Source Pass-1 horizontal blur row slice matching `col_sums.len()`.
#[inline(always)]
fn blur_vert_accum_row_simd(col_sums: &mut [[u32; 4]], h_row: &[[u8; 4]]) {
    let len: usize = col_sums.len().min(h_row.len());
    let (acc_blk, acc_tail): (&mut [[[u32; 4]; 4]], &mut [[u32; 4]]) =
        col_sums[..len].as_chunks_mut::<4>();
    let (src_blk, src_tail): (&[[[u8; 4]; 4]], &[[u8; 4]]) = h_row[..len].as_chunks::<4>();
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is baseline on `aarch64`, `src_blk` items span 16 bytes, and `acc_blk` items span 64 bytes.
        unsafe {
            for (acc4, src4) in acc_blk.iter_mut().zip(src_blk.iter()) {
                let raw: core::arch::aarch64::uint8x16_t =
                    core::arch::aarch64::vld1q_u8(src4.as_ptr().cast::<u8>());
                let lo16: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_low_u8(raw));
                let hi16: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_high_u8(raw));
                let p0: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_low_u16(lo16));
                let p1: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_high_u16(lo16));
                let p2: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_low_u16(hi16));
                let p3: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_high_u16(hi16));
                let a0: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vaddq_u32(vld1q_u32(acc4[0].as_ptr()), p0);
                let a1: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vaddq_u32(vld1q_u32(acc4[1].as_ptr()), p1);
                let a2: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vaddq_u32(vld1q_u32(acc4[2].as_ptr()), p2);
                let a3: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vaddq_u32(vld1q_u32(acc4[3].as_ptr()), p3);
                core::arch::aarch64::vst1q_u32(acc4[0].as_mut_ptr(), a0);
                core::arch::aarch64::vst1q_u32(acc4[1].as_mut_ptr(), a1);
                core::arch::aarch64::vst1q_u32(acc4[2].as_mut_ptr(), a2);
                core::arch::aarch64::vst1q_u32(acc4[3].as_mut_ptr(), a3);
            }
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: SSE2 is baseline on `x86_64`, `src_blk` items span 16 bytes, and `acc_blk` items span 64 bytes.
        unsafe {
            let zero: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_setzero_si128();
            for (acc4, src4) in acc_blk.iter_mut().zip(src_blk.iter()) {
                let raw: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_loadu_si128(src4.as_ptr().cast());
                let lo16: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpacklo_epi8(raw, zero);
                let hi16: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpackhi_epi8(raw, zero);
                let p0: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpacklo_epi16(lo16, zero);
                let p1: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpackhi_epi16(lo16, zero);
                let p2: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpacklo_epi16(hi16, zero);
                let p3: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpackhi_epi16(hi16, zero);
                let a0: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi32(
                    core::arch::x86_64::_mm_loadu_si128(acc4[0].as_ptr().cast()),
                    p0,
                );
                let a1: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi32(
                    core::arch::x86_64::_mm_loadu_si128(acc4[1].as_ptr().cast()),
                    p1,
                );
                let a2: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi32(
                    core::arch::x86_64::_mm_loadu_si128(acc4[2].as_ptr().cast()),
                    p2,
                );
                let a3: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi32(
                    core::arch::x86_64::_mm_loadu_si128(acc4[3].as_ptr().cast()),
                    p3,
                );
                core::arch::x86_64::_mm_storeu_si128(acc4[0].as_mut_ptr().cast(), a0);
                core::arch::x86_64::_mm_storeu_si128(acc4[1].as_mut_ptr().cast(), a1);
                core::arch::x86_64::_mm_storeu_si128(acc4[2].as_mut_ptr().cast(), a2);
                core::arch::x86_64::_mm_storeu_si128(acc4[3].as_mut_ptr().cast(), a3);
            }
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        // SAFETY: SIMD128 is enabled under this cfg and all chunk slices span exact 16-byte SIMD vectors.
        unsafe {
            for (acc4, src4) in acc_blk.iter_mut().zip(src_blk.iter()) {
                let raw: v128 = v128_load(src4.as_ptr().cast::<v128>());
                let lo16: v128 = u16x8_extend_low_u8x16(raw);
                let hi16: v128 = u16x8_extend_high_u8x16(raw);
                let p0: v128 = core::arch::wasm32::u32x4_extend_low_u16x8(lo16);
                let p1: v128 = core::arch::wasm32::u32x4_extend_high_u16x8(lo16);
                let p2: v128 = core::arch::wasm32::u32x4_extend_low_u16x8(hi16);
                let p3: v128 = core::arch::wasm32::u32x4_extend_high_u16x8(hi16);
                let a0: v128 =
                    core::arch::wasm32::i32x4_add(v128_load(acc4[0].as_ptr().cast::<v128>()), p0);
                let a1: v128 =
                    core::arch::wasm32::i32x4_add(v128_load(acc4[1].as_ptr().cast::<v128>()), p1);
                let a2: v128 =
                    core::arch::wasm32::i32x4_add(v128_load(acc4[2].as_ptr().cast::<v128>()), p2);
                let a3: v128 =
                    core::arch::wasm32::i32x4_add(v128_load(acc4[3].as_ptr().cast::<v128>()), p3);
                v128_store(acc4[0].as_mut_ptr().cast::<v128>(), a0);
                v128_store(acc4[1].as_mut_ptr().cast::<v128>(), a1);
                v128_store(acc4[2].as_mut_ptr().cast::<v128>(), a2);
                v128_store(acc4[3].as_mut_ptr().cast::<v128>(), a3);
            }
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg(not(target_arch = "x86_64"))]
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        for (acc4, src4) in acc_blk.iter_mut().zip(src_blk.iter()) {
            for (acc, px) in acc4.iter_mut().zip(src4.iter()) {
                acc[0] += px[0] as u32;
                acc[1] += px[1] as u32;
                acc[2] += px[2] as u32;
                acc[3] += px[3] as u32;
            }
        }
    }
    for (acc, px) in acc_tail.iter_mut().zip(src_tail.iter()) {
        acc[0] += px[0] as u32;
        acc[1] += px[1] as u32;
        acc[2] += px[2] as u32;
        acc[3] += px[3] as u32;
    }
}

/// Vectorized 4-pixel vertical blur sliding-window update (`col_sums[x] += in_row[x] - out_row[x]`) across NEON, SSE2, WASM-SIMD128, and scalar.
///
/// # Arguments
///
/// - `&mut [[u32; 4]]` - Mutable RGBA column sum accumulators.
/// - `&[[u8; 4]]` - Exiting horizontal-blur row slice.
/// - `&[[u8; 4]]` - Entering horizontal-blur row slice.
#[inline(always)]
fn blur_vert_slide_row_simd(col_sums: &mut [[u32; 4]], out_row: &[[u8; 4]], in_row: &[[u8; 4]]) {
    let len: usize = col_sums.len().min(out_row.len()).min(in_row.len());
    let (acc_blk, acc_tail): (&mut [[[u32; 4]; 4]], &mut [[u32; 4]]) =
        col_sums[..len].as_chunks_mut::<4>();
    let (out_blk, out_tail): (&[[[u8; 4]; 4]], &[[u8; 4]]) = out_row[..len].as_chunks::<4>();
    let (in_blk, in_tail): (&[[[u8; 4]; 4]], &[[u8; 4]]) = in_row[..len].as_chunks::<4>();
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is baseline on `aarch64` and every block spans exact 16-byte / 64-byte SIMD boundaries.
        unsafe {
            for ((acc4, out4), in4) in acc_blk.iter_mut().zip(out_blk.iter()).zip(in_blk.iter()) {
                let o_raw: core::arch::aarch64::uint8x16_t =
                    core::arch::aarch64::vld1q_u8(out4.as_ptr().cast::<u8>());
                let i_raw: core::arch::aarch64::uint8x16_t =
                    core::arch::aarch64::vld1q_u8(in4.as_ptr().cast::<u8>());
                let o_lo: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_low_u8(o_raw));
                let o_hi: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_high_u8(o_raw));
                let i_lo: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_low_u8(i_raw));
                let i_hi: core::arch::aarch64::uint16x8_t =
                    core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_high_u8(i_raw));
                let a0: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vsubq_u32(
                    core::arch::aarch64::vaddq_u32(
                        vld1q_u32(acc4[0].as_ptr()),
                        core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_low_u16(i_lo)),
                    ),
                    core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_low_u16(o_lo)),
                );
                let a1: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vsubq_u32(
                    core::arch::aarch64::vaddq_u32(
                        vld1q_u32(acc4[1].as_ptr()),
                        core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_high_u16(i_lo)),
                    ),
                    core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_high_u16(o_lo)),
                );
                let a2: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vsubq_u32(
                    core::arch::aarch64::vaddq_u32(
                        vld1q_u32(acc4[2].as_ptr()),
                        core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_low_u16(i_hi)),
                    ),
                    core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_low_u16(o_hi)),
                );
                let a3: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vsubq_u32(
                    core::arch::aarch64::vaddq_u32(
                        vld1q_u32(acc4[3].as_ptr()),
                        core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_high_u16(i_hi)),
                    ),
                    core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_high_u16(o_hi)),
                );
                core::arch::aarch64::vst1q_u32(acc4[0].as_mut_ptr(), a0);
                core::arch::aarch64::vst1q_u32(acc4[1].as_mut_ptr(), a1);
                core::arch::aarch64::vst1q_u32(acc4[2].as_mut_ptr(), a2);
                core::arch::aarch64::vst1q_u32(acc4[3].as_mut_ptr(), a3);
            }
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: SSE2 is baseline on `x86_64` and every block spans exact 16-byte / 64-byte SIMD boundaries.
        unsafe {
            let zero: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_setzero_si128();
            for ((acc4, out4), in4) in acc_blk.iter_mut().zip(out_blk.iter()).zip(in_blk.iter()) {
                let o_raw: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_loadu_si128(out4.as_ptr().cast());
                let i_raw: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_loadu_si128(in4.as_ptr().cast());
                let o_lo: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpacklo_epi8(o_raw, zero);
                let o_hi: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpackhi_epi8(o_raw, zero);
                let i_lo: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpacklo_epi8(i_raw, zero);
                let i_hi: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_unpackhi_epi8(i_raw, zero);
                let a0: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_sub_epi32(
                    core::arch::x86_64::_mm_add_epi32(
                        core::arch::x86_64::_mm_loadu_si128(acc4[0].as_ptr().cast()),
                        core::arch::x86_64::_mm_unpacklo_epi16(i_lo, zero),
                    ),
                    core::arch::x86_64::_mm_unpacklo_epi16(o_lo, zero),
                );
                let a1: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_sub_epi32(
                    core::arch::x86_64::_mm_add_epi32(
                        core::arch::x86_64::_mm_loadu_si128(acc4[1].as_ptr().cast()),
                        core::arch::x86_64::_mm_unpackhi_epi16(i_lo, zero),
                    ),
                    core::arch::x86_64::_mm_unpackhi_epi16(o_lo, zero),
                );
                let a2: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_sub_epi32(
                    core::arch::x86_64::_mm_add_epi32(
                        core::arch::x86_64::_mm_loadu_si128(acc4[2].as_ptr().cast()),
                        core::arch::x86_64::_mm_unpacklo_epi16(i_hi, zero),
                    ),
                    core::arch::x86_64::_mm_unpacklo_epi16(o_hi, zero),
                );
                let a3: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_sub_epi32(
                    core::arch::x86_64::_mm_add_epi32(
                        core::arch::x86_64::_mm_loadu_si128(acc4[3].as_ptr().cast()),
                        core::arch::x86_64::_mm_unpackhi_epi16(i_hi, zero),
                    ),
                    core::arch::x86_64::_mm_unpackhi_epi16(o_hi, zero),
                );
                core::arch::x86_64::_mm_storeu_si128(acc4[0].as_mut_ptr().cast(), a0);
                core::arch::x86_64::_mm_storeu_si128(acc4[1].as_mut_ptr().cast(), a1);
                core::arch::x86_64::_mm_storeu_si128(acc4[2].as_mut_ptr().cast(), a2);
                core::arch::x86_64::_mm_storeu_si128(acc4[3].as_mut_ptr().cast(), a3);
            }
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        // SAFETY: SIMD128 is enabled under this cfg and every block spans exact 16-byte / 64-byte SIMD boundaries.
        unsafe {
            for ((acc4, out4), in4) in acc_blk.iter_mut().zip(out_blk.iter()).zip(in_blk.iter()) {
                let o_raw: v128 = v128_load(out4.as_ptr().cast::<v128>());
                let i_raw: v128 = v128_load(in4.as_ptr().cast::<v128>());
                let o_lo: v128 = u16x8_extend_low_u8x16(o_raw);
                let o_hi: v128 = u16x8_extend_high_u8x16(o_raw);
                let i_lo: v128 = u16x8_extend_low_u8x16(i_raw);
                let i_hi: v128 = u16x8_extend_high_u8x16(i_raw);
                let a0: v128 = core::arch::wasm32::i32x4_sub(
                    core::arch::wasm32::i32x4_add(
                        v128_load(acc4[0].as_ptr().cast::<v128>()),
                        core::arch::wasm32::u32x4_extend_low_u16x8(i_lo),
                    ),
                    core::arch::wasm32::u32x4_extend_low_u16x8(o_lo),
                );
                let a1: v128 = core::arch::wasm32::i32x4_sub(
                    core::arch::wasm32::i32x4_add(
                        v128_load(acc4[1].as_ptr().cast::<v128>()),
                        core::arch::wasm32::u32x4_extend_high_u16x8(i_lo),
                    ),
                    core::arch::wasm32::u32x4_extend_high_u16x8(o_lo),
                );
                let a2: v128 = core::arch::wasm32::i32x4_sub(
                    core::arch::wasm32::i32x4_add(
                        v128_load(acc4[2].as_ptr().cast::<v128>()),
                        core::arch::wasm32::u32x4_extend_low_u16x8(i_hi),
                    ),
                    core::arch::wasm32::u32x4_extend_low_u16x8(o_hi),
                );
                let a3: v128 = core::arch::wasm32::i32x4_sub(
                    core::arch::wasm32::i32x4_add(
                        v128_load(acc4[3].as_ptr().cast::<v128>()),
                        core::arch::wasm32::u32x4_extend_high_u16x8(i_hi),
                    ),
                    core::arch::wasm32::u32x4_extend_high_u16x8(o_hi),
                );
                v128_store(acc4[0].as_mut_ptr().cast::<v128>(), a0);
                v128_store(acc4[1].as_mut_ptr().cast::<v128>(), a1);
                v128_store(acc4[2].as_mut_ptr().cast::<v128>(), a2);
                v128_store(acc4[3].as_mut_ptr().cast::<v128>(), a3);
            }
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg(not(target_arch = "x86_64"))]
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        for ((acc4, out4), in4) in acc_blk.iter_mut().zip(out_blk.iter()).zip(in_blk.iter()) {
            for ((acc, out_px), in_px) in acc4.iter_mut().zip(out4.iter()).zip(in4.iter()) {
                acc[0] = acc[0] + (in_px[0] as u32) - (out_px[0] as u32);
                acc[1] = acc[1] + (in_px[1] as u32) - (out_px[1] as u32);
                acc[2] = acc[2] + (in_px[2] as u32) - (out_px[2] as u32);
                acc[3] = acc[3] + (in_px[3] as u32) - (out_px[3] as u32);
            }
        }
    }
    for ((acc, out_px), in_px) in acc_tail.iter_mut().zip(out_tail.iter()).zip(in_tail.iter()) {
        acc[0] = acc[0] + (in_px[0] as u32) - (out_px[0] as u32);
        acc[1] = acc[1] + (in_px[1] as u32) - (out_px[1] as u32);
        acc[2] = acc[2] + (in_px[2] as u32) - (out_px[2] as u32);
        acc[3] = acc[3] + (in_px[3] as u32) - (out_px[3] as u32);
    }
}

/// Vectorized 4-pixel vertical blur row writeout matching integer division `sum / (2*rad + 1)` bit-for-bit across NEON, SSE2, WASM-SIMD128, and scalar.
///
/// # Arguments
///
/// - `&mut [[u8; 4]]` - Destination RGBA8 scanline pixels.
/// - `&[[u32; 4]]` - Current RGBA column sum accumulators.
/// - `u32` - Box-filter half-radius (`1..=BLUR_MAX_BOX_RADIUS`).
/// - `u64` - Exact Q24 fixed-point reciprocal `blur_inv_window_q24(rad)`.
#[inline(always)]
fn blur_write_unrounded_row_simd(
    dst_px: &mut [[u8; 4]],
    col_sums: &[[u32; 4]],
    rad: u32,
    inv_q24: u64,
) {
    let len: usize = dst_px.len().min(col_sums.len());
    let (dst_blk, dst_tail): (&mut [[[u8; 4]; 4]], &mut [[u8; 4]]) =
        dst_px[..len].as_chunks_mut::<4>();
    let (acc_blk, acc_tail): (&[[[u32; 4]; 4]], &[[u32; 4]]) = col_sums[..len].as_chunks::<4>();
    let win: u32 = rad.saturating_mul(2).saturating_add(1).max(1);
    let inv_f32: f32 = f32::from_bits((1.0_f32 / (win as f32)).to_bits().saturating_add(1));
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is baseline on `aarch64` and every block spans exact 16-byte / 64-byte SIMD boundaries.
        unsafe {
            let v_inv: float32x4_t = vdupq_n_f32(inv_f32);
            for (dp4, acc4) in dst_blk.iter_mut().zip(acc_blk.iter()) {
                let q0: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcvtq_u32_f32(core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vcvtq_f32_u32(vld1q_u32(acc4[0].as_ptr())),
                        v_inv,
                    ));
                let q1: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcvtq_u32_f32(core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vcvtq_f32_u32(vld1q_u32(acc4[1].as_ptr())),
                        v_inv,
                    ));
                let q2: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcvtq_u32_f32(core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vcvtq_f32_u32(vld1q_u32(acc4[2].as_ptr())),
                        v_inv,
                    ));
                let q3: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcvtq_u32_f32(core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vcvtq_f32_u32(vld1q_u32(acc4[3].as_ptr())),
                        v_inv,
                    ));
                let lo16: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vcombine_u16(
                    core::arch::aarch64::vmovn_u32(q0),
                    core::arch::aarch64::vmovn_u32(q1),
                );
                let hi16: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vcombine_u16(
                    core::arch::aarch64::vmovn_u32(q2),
                    core::arch::aarch64::vmovn_u32(q3),
                );
                let out8: core::arch::aarch64::uint8x16_t = core::arch::aarch64::vcombine_u8(
                    core::arch::aarch64::vmovn_u16(lo16),
                    core::arch::aarch64::vmovn_u16(hi16),
                );
                core::arch::aarch64::vst1q_u8(dp4.as_mut_ptr().cast::<u8>(), out8);
            }
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: SSE2 is baseline on `x86_64` and every block spans exact 16-byte / 64-byte SIMD boundaries.
        unsafe {
            let v_inv: __m128 = _mm_set1_ps(inv_f32);
            for (dp4, acc4) in dst_blk.iter_mut().zip(acc_blk.iter()) {
                let q0: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_cvttps_epi32(_mm_mul_ps(
                        core::arch::x86_64::_mm_cvtepi32_ps(core::arch::x86_64::_mm_loadu_si128(
                            acc4[0].as_ptr().cast(),
                        )),
                        v_inv,
                    ));
                let q1: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_cvttps_epi32(_mm_mul_ps(
                        core::arch::x86_64::_mm_cvtepi32_ps(core::arch::x86_64::_mm_loadu_si128(
                            acc4[1].as_ptr().cast(),
                        )),
                        v_inv,
                    ));
                let q2: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_cvttps_epi32(_mm_mul_ps(
                        core::arch::x86_64::_mm_cvtepi32_ps(core::arch::x86_64::_mm_loadu_si128(
                            acc4[2].as_ptr().cast(),
                        )),
                        v_inv,
                    ));
                let q3: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_cvttps_epi32(_mm_mul_ps(
                        core::arch::x86_64::_mm_cvtepi32_ps(core::arch::x86_64::_mm_loadu_si128(
                            acc4[3].as_ptr().cast(),
                        )),
                        v_inv,
                    ));
                let lo16: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_packs_epi32(q0, q1);
                let hi16: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_packs_epi32(q2, q3);
                core::arch::x86_64::_mm_storeu_si128(
                    dp4.as_mut_ptr().cast(),
                    core::arch::x86_64::_mm_packus_epi16(lo16, hi16),
                );
            }
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        // SAFETY: SIMD128 is enabled under this cfg and every block spans exact 16-byte / 64-byte SIMD boundaries.
        unsafe {
            let v_inv: v128 = f32x4_splat(inv_f32);
            for (dp4, acc4) in dst_blk.iter_mut().zip(acc_blk.iter()) {
                let q0: v128 = core::arch::wasm32::u32x4_trunc_sat_f32x4(f32x4_mul(
                    core::arch::wasm32::f32x4_convert_u32x4(v128_load(
                        acc4[0].as_ptr().cast::<v128>(),
                    )),
                    v_inv,
                ));
                let q1: v128 = core::arch::wasm32::u32x4_trunc_sat_f32x4(f32x4_mul(
                    core::arch::wasm32::f32x4_convert_u32x4(v128_load(
                        acc4[1].as_ptr().cast::<v128>(),
                    )),
                    v_inv,
                ));
                let q2: v128 = core::arch::wasm32::u32x4_trunc_sat_f32x4(f32x4_mul(
                    core::arch::wasm32::f32x4_convert_u32x4(v128_load(
                        acc4[2].as_ptr().cast::<v128>(),
                    )),
                    v_inv,
                ));
                let q3: v128 = core::arch::wasm32::u32x4_trunc_sat_f32x4(f32x4_mul(
                    core::arch::wasm32::f32x4_convert_u32x4(v128_load(
                        acc4[3].as_ptr().cast::<v128>(),
                    )),
                    v_inv,
                ));
                let lo16: v128 = core::arch::wasm32::u16x8_narrow_i32x4(q0, q1);
                let hi16: v128 = core::arch::wasm32::u16x8_narrow_i32x4(q2, q3);
                v128_store(
                    dp4.as_mut_ptr().cast::<v128>(),
                    u8x16_narrow_i16x8(lo16, hi16),
                );
            }
        }
    }
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg(not(target_arch = "x86_64"))]
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        let _: f32 = inv_f32;
        for (dp4, acc4) in dst_blk.iter_mut().zip(acc_blk.iter()) {
            for (dp, acc) in dp4.iter_mut().zip(acc4.iter()) {
                *dp = [
                    (((acc[0] as u64) * inv_q24) >> 24) as u8,
                    (((acc[1] as u64) * inv_q24) >> 24) as u8,
                    (((acc[2] as u64) * inv_q24) >> 24) as u8,
                    (((acc[3] as u64) * inv_q24) >> 24) as u8,
                ];
            }
        }
    }
    for (dp, acc) in dst_tail.iter_mut().zip(acc_tail.iter()) {
        *dp = [
            (((acc[0] as u64) * inv_q24) >> 24) as u8,
            (((acc[1] as u64) * inv_q24) >> 24) as u8,
            (((acc[2] as u64) * inv_q24) >> 24) as u8,
            (((acc[3] as u64) * inv_q24) >> 24) as u8,
        ];
    }
}

/// Executes Pass 2 of separable sliding-window `O(W*H)` `BackdropBlur` into disjoint `fb_strip` over destination rows `[y_range.0, y_range.1)`.
///
/// # Arguments
///
/// - `&mut [u8]` - Mutable framebuffer RGBA8 bytes covering strictly rows `[y_range.0, y_range.1)`.
/// - `&[[u8; 4]]` - Immutable Pass-1 horizontal blur output buffer.
/// - `&BlurPassDesc` - Shared blur pass descriptor.
/// - `(u32, u32)` - Destination row range `(clamped_y0, clamped_y1)`.
///
/// # Returns
///
/// - `usize` - Number of destination pixels updated in `[clamped_y0, clamped_y1)`.
pub(crate) fn blur_vert_strip_slices(
    fb_strip: &mut [u8],
    horiz: &[[u8; 4]],
    desc: &BlurPassDesc,
    y_range: (u32, u32),
) -> usize {
    let (y_start, y_end): (u32, u32) = y_range;
    let clamped_y0: u32 = y_start.max(desc.y0);
    let clamped_y1: u32 = y_end.min(desc.y1);
    let out_w: usize = desc.x1.saturating_sub(desc.x0) as usize;
    if clamped_y0 >= clamped_y1 || out_w == 0 || desc.sw == 0 || desc.sh == 0 {
        return 0;
    }
    let stroke_width: usize = desc.sw as usize;
    let sh_i: isize = desc.sh as isize;
    let r_i: isize = desc.rad as isize;
    let lx_off: usize = (desc.x0 - desc.sx0) as usize;
    let inv_q24: u64 = desc.inv_win_q24;
    let fb_stride: usize = (desc.fb_w as usize) * 4;
    let x0_bytes: usize = (desc.x0 as usize) * 4;
    let row_out_bytes: usize = out_w * 4;
    let cx: f32 = desc.rect.get_x() + desc.rect.get_width() * 0.5;
    let cy: f32 = desc.rect.get_y() + desc.rect.get_height() * 0.5;
    let hx: f32 = desc.rect.get_width() * 0.5;
    let hy: f32 = desc.rect.get_height() * 0.5;
    let max_r_ceil: f32 = desc.radius.max_radius().min(hx).min(hy).ceil() + 1.0;
    let safe_y0: u32 = (desc.rect.get_y() + max_r_ceil).ceil().max(0.0) as u32;
    let safe_y1: u32 = (desc.rect.bottom() - max_r_ceil).floor().max(0.0) as u32;
    let mut col_sums: Vec<[u32; 4]> = BAND_BLUR_COL_SCRATCH
        .try_with(|cell: &RefCell<Vec<[u32; 4]>>| {
            cell.try_borrow_mut()
                .ok()
                .map(|mut guard: RefMut<'_, Vec<[u32; 4]>>| take(&mut *guard))
        })
        .ok()
        .flatten()
        .unwrap_or_default();
    col_sums.clear();
    col_sums.resize(out_w, [0, 0, 0, 0]);
    let first_ly: isize = (clamped_y0 - desc.sy0) as isize;
    for dy in -r_i..=r_i {
        let ny: usize = (first_ly + dy).clamp(0, sh_i - 1) as usize;
        let row_off: usize = ny * stroke_width + lx_off;
        if row_off + out_w > horiz.len() {
            continue;
        }
        let h_row: &[[u8; 4]] = &horiz[row_off..row_off + out_w];
        blur_vert_accum_row_simd(&mut col_sums, h_row);
    }
    let mut shaded: usize = 0;
    for pos_y in clamped_y0..clamped_y1 {
        let dst_byte_off: usize = ((pos_y - clamped_y0) as usize) * fb_stride + x0_bytes;
        if let Some(dst_slice) = fb_strip.get_mut(dst_byte_off..dst_byte_off + row_out_bytes) {
            let dst_px: &mut [[u8; 4]] = dst_slice.as_chunks_mut::<4>().0;
            let row_unrounded: bool = !desc.has_radius || (pos_y >= safe_y0 && pos_y < safe_y1);
            if row_unrounded {
                blur_write_unrounded_row_simd(dst_px, &col_sums, desc.rad, inv_q24);
                shaded += out_w;
            } else {
                for (char_item, (dp, acc)) in dst_px.iter_mut().zip(col_sums.iter()).enumerate() {
                    let pos_x: u32 = desc.x0 + (char_item as u32);
                    if blur_pixel_inside_rounded(pos_x, pos_y, (cx, cy, hx, hy), desc.radius) {
                        *dp = [
                            (((acc[0] as u64) * inv_q24) >> 24) as u8,
                            (((acc[1] as u64) * inv_q24) >> 24) as u8,
                            (((acc[2] as u64) * inv_q24) >> 24) as u8,
                            (((acc[3] as u64) * inv_q24) >> 24) as u8,
                        ];
                        shaded += 1;
                    }
                }
            }
        }
        if pos_y + 1 < clamped_y1 {
            let cur_ly: isize = (pos_y - desc.sy0) as isize;
            let out_ny: usize = (cur_ly - r_i).clamp(0, sh_i - 1) as usize;
            let in_ny: usize = (cur_ly + 1 + r_i).clamp(0, sh_i - 1) as usize;
            let out_off: usize = out_ny * stroke_width + lx_off;
            let in_off: usize = in_ny * stroke_width + lx_off;
            if out_off + out_w <= horiz.len() && in_off + out_w <= horiz.len() {
                let out_row: &[[u8; 4]] = &horiz[out_off..out_off + out_w];
                let in_row: &[[u8; 4]] = &horiz[in_off..in_off + out_w];
                blur_vert_slide_row_simd(&mut col_sums, out_row, in_row);
            }
        }
    }
    let _: bool = BAND_BLUR_COL_SCRATCH
        .try_with(|cell: &RefCell<Vec<[u32; 4]>>| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                *guard = col_sums;
            }
        })
        .is_ok();
    shaded
}

/// Executes Pass 2 of separable sliding-window `O(W*H)` `BackdropBlur` over destination rows `[y_start, y_end)` inside a native parallel worker strip.
///
/// # Arguments
///
/// - `&BlurPassDesc` - Shared blur pass descriptor referencing read-only horizontal scratch and mutable framebuffer rows.
/// - `u32` - Inclusive starting physical destination row (`y0..y1`).
/// - `u32` - Exclusive ending physical destination row (`y_start..=y1`).
///
/// # Returns
///
/// - `usize` - Number of destination pixels updated in `[y_start, y_end)`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn blur_vert_strip(desc: &BlurPassDesc, y_start: u32, y_end: u32) -> usize {
    let clamped_y0: u32 = y_start.max(desc.y0);
    let clamped_y1: u32 = y_end.min(desc.y1);
    if clamped_y0 >= clamped_y1
        || desc.x0 >= desc.x1
        || desc.sw == 0
        || desc.sh == 0
        || desc.fb_ptr == 0
        || desc.horiz_ptr == 0
    {
        return 0;
    }
    let fb_stride: usize = (desc.fb_w as usize) * 4;
    let strip_start: usize = (clamped_y0 as usize).saturating_mul(fb_stride);
    let strip_bytes: usize = ((clamped_y1 - clamped_y0) as usize).saturating_mul(fb_stride);
    if strip_start.saturating_add(strip_bytes) > desc.fb_len {
        return 0;
    }
    let horiz: &[[u8; 4]] = unsafe {
        from_raw_parts(
            RawAddr::new(desc.horiz_ptr).as_const_ptr::<[u8; 4]>(),
            desc.horiz_len,
        )
    };
    let fb_strip: &mut [u8] = unsafe {
        from_raw_parts_mut(
            RawAddr::new(desc.fb_ptr)
                .as_mut_ptr::<u8>()
                .add(strip_start),
            strip_bytes,
        )
    };
    blur_vert_strip_slices(fb_strip, horiz, desc, (clamped_y0, clamped_y1))
}

/// Computes the 64-bit coarse 8x8 tile mask of viewport tiles strictly contained inside opaque rectangle `rect`.
///
/// # Arguments
///
/// - `Rect` - Strictly opaque physical rectangle.
/// - `u32` - Surface physical width in pixels.
/// - `u32` - Surface physical height in pixels.
///
/// # Returns
///
/// - `u64` - Bitmask where bit `ty * 8 + tx` is `1` only when tile `(tx, ty)` is 100% covered by `rect`.
#[inline(always)]
#[must_use]
pub(crate) fn occlusion_tile_mask_contained(rect: Rect, phys_w: u32, phys_h: u32) -> u64 {
    if phys_w == 0 || phys_h == 0 || rect.get_width() <= 0.0 || rect.get_height() <= 0.0 {
        return 0;
    }
    let tile_w: f32 = (phys_w as f32) / (OCCLUSION_TILE_GRID_DIM as f32);
    let tile_h: f32 = (phys_h as f32) / (OCCLUSION_TILE_GRID_DIM as f32);
    let rx0: f32 = rect.get_x();
    let ry0: f32 = rect.get_y();
    let rx1: f32 = rect.right();
    let ry1: f32 = rect.bottom();
    let mut tx0: u32 = ((rx0 / tile_w).ceil().max(0.0) as u32).min(OCCLUSION_TILE_GRID_DIM);
    let mut ty0: u32 = ((ry0 / tile_h).ceil().max(0.0) as u32).min(OCCLUSION_TILE_GRID_DIM);
    let mut tx1: u32 = ((rx1 / tile_w).floor().max(0.0) as u32).min(OCCLUSION_TILE_GRID_DIM);
    let mut ty1: u32 = ((ry1 / tile_h).floor().max(0.0) as u32).min(OCCLUSION_TILE_GRID_DIM);
    while tx0 < OCCLUSION_TILE_GRID_DIM && rx0 > (tx0 as f32) * tile_w {
        tx0 += 1;
    }
    while ty0 < OCCLUSION_TILE_GRID_DIM && ry0 > (ty0 as f32) * tile_h {
        ty0 += 1;
    }
    while tx1 > 0 && rx1 < (tx1 as f32) * tile_w {
        tx1 -= 1;
    }
    while ty1 > 0 && ry1 < (ty1 as f32) * tile_h {
        ty1 -= 1;
    }
    if tx0 >= tx1 || ty0 >= ty1 {
        return 0;
    }
    let mut row_bits: u64 = 0;
    for tx in tx0..tx1 {
        row_bits |= 1_u64 << tx;
    }
    let mut mask: u64 = 0;
    for ty in ty0..ty1 {
        mask |= row_bits << (ty * OCCLUSION_TILE_GRID_DIM);
    }
    mask
}

/// Computes the 64-bit coarse 8x8 tile mask of all viewport tiles overlapped by candidate rectangle `rect`.
///
/// # Arguments
///
/// - `Rect` - Candidate draw command physical bounds.
/// - `u32` - Surface physical width in pixels.
/// - `u32` - Surface physical height in pixels.
///
/// # Returns
///
/// - `u64` - Bitmask where bit `ty * 8 + tx` is `1` for every tile intersecting `rect`.
#[inline(always)]
#[must_use]
pub(crate) fn occlusion_tile_mask_overlapped(rect: Rect, phys_w: u32, phys_h: u32) -> u64 {
    if phys_w == 0 || phys_h == 0 || rect.get_width() <= 0.0 || rect.get_height() <= 0.0 {
        return 0;
    }
    let tile_w: f32 = (phys_w as f32) / (OCCLUSION_TILE_GRID_DIM as f32);
    let tile_h: f32 = (phys_h as f32) / (OCCLUSION_TILE_GRID_DIM as f32);
    let rx0: f32 = rect.get_x();
    let ry0: f32 = rect.get_y();
    let rx1: f32 = rect.right();
    let ry1: f32 = rect.bottom();
    let mut tx0: u32 = ((rx0 / tile_w).floor().max(0.0) as u32).min(OCCLUSION_TILE_GRID_DIM);
    let mut ty0: u32 = ((ry0 / tile_h).floor().max(0.0) as u32).min(OCCLUSION_TILE_GRID_DIM);
    let mut tx1: u32 = ((rx1 / tile_w).ceil().max(0.0) as u32).min(OCCLUSION_TILE_GRID_DIM);
    let mut ty1: u32 = ((ry1 / tile_h).ceil().max(0.0) as u32).min(OCCLUSION_TILE_GRID_DIM);
    while tx0 > 0 && rx0 < (tx0 as f32) * tile_w {
        tx0 -= 1;
    }
    while ty0 > 0 && ry0 < (ty0 as f32) * tile_h {
        ty0 -= 1;
    }
    while tx1 < OCCLUSION_TILE_GRID_DIM && rx1 > (tx1 as f32) * tile_w {
        tx1 += 1;
    }
    while ty1 < OCCLUSION_TILE_GRID_DIM && ry1 > (ty1 as f32) * tile_h {
        ty1 += 1;
    }
    if tx0 >= tx1 || ty0 >= ty1 {
        return 0;
    }
    let mut row_bits: u64 = 0;
    for tx in tx0..tx1 {
        row_bits |= 1_u64 << tx;
    }
    let mut mask: u64 = 0;
    for ty in ty0..ty1 {
        mask |= row_bits << (ty * OCCLUSION_TILE_GRID_DIM);
    }
    mask
}

/// Returns the process-wide `BandWorkerPool` adapter only when the underlying `EngineWorkerPool` is warm and ready.
///
/// # Returns
///
/// - `Option<&'static BandWorkerPool>` - Warm band dispatcher backed by `EngineWorkerPool`.
#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn try_get_ready_band_worker_pool() -> Option<&'static BandWorkerPool> {
    if try_get_ready_engine_worker_pool().is_some() {
        Some(BAND_WORKER_POOL.get_or_init(BandWorkerPool::new))
    } else {
        None
    }
}

/// Returns `true` when the unified background `EngineWorkerPool` has completed asynchronous post-Frame-1 warm-up.
///
/// # Returns
///
/// - `bool` - `true` when worker threads are ready for lock-free dispatch.
#[must_use]
pub(crate) fn is_band_worker_pool_ready() -> bool {
    is_engine_worker_pool_ready()
}

/// Returns the current adaptive worker spin iteration limit (`~3072` during active motion, `0` when idle).
///
/// # Returns
///
/// - `u32` - Active adaptive spin iteration count.
#[must_use]
pub(crate) fn band_worker_active_spin_limit() -> u32 {
    engine_worker_active_spin_limit()
}

/// Updates the adaptive worker hybrid spin limit (`~3072` active during animation/scroll, `0` immediately on idle).
///
/// # Arguments
///
/// - `bool` - `true` for active high-frequency animation/scroll; `false` to drop spin to `0` immediately.
pub(crate) fn set_band_worker_spin_active(active: bool) {
    set_engine_worker_spin_active(active);
}

/// Triggers non-blocking asynchronous background initialization of the unified `EngineWorkerPool` after Frame 1 completes.
pub(crate) fn warm_band_worker_pool_async() {
    warm_engine_worker_pool_async();
}

/// Trampoline invoked by `EngineWorkerPool::dispatch_raw` to execute one `BandJob` work-stealing loop.
///
/// # Arguments
///
/// - `usize` - Raw pointer address of the stack-pinned `BandJob`.
/// - `usize` - Executing worker lane index (unused by `BandJob`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) unsafe fn band_job_trampoline(payload_ptr: usize, _worker_lane: usize) {
    let job: &BandJob = unsafe { RawAddr::ref_from_addr::<BandJob>(payload_ptr) };
    run_band_job_loop(job);
}

/// Executes dynamic work-stealing horizontal band rasterization or separable blur strips for `job` until all strips are claimed.
///
/// # Arguments
///
/// - `&BandJob` - Active frame dispatch descriptor pointing to caller-pinned slices.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_band_job_loop(job: &BandJob) {
    match job.kind {
        BandJobKind::BlurHoriz => {
            let desc: &BlurPassDesc = &job.blur_desc;
            let strip_rows: usize = (desc.strip_rows as usize).max(1);
            let total_strips: usize = desc.strip_count;
            let sh: usize = desc.sh as usize;
            loop {
                let idx: usize = job.next_idx.value.fetch_add(1, Ordering::AcqRel);
                if idx >= total_strips {
                    break;
                }
                let ly_start: usize = idx.saturating_mul(strip_rows).min(sh);
                let ly_end: usize = ly_start.saturating_add(strip_rows).min(sh);
                if ly_start < ly_end {
                    blur_horiz_strip(desc, ly_start, ly_end);
                }
            }
            return;
        }
        BandJobKind::BlurVert => {
            let desc: &BlurPassDesc = &job.blur_desc;
            let strip_rows: u32 = desc.strip_rows.max(1);
            let total_strips: usize = desc.strip_count;
            let mut local_shaded: usize = 0;
            loop {
                let idx: usize = job.next_idx.value.fetch_add(1, Ordering::AcqRel);
                if idx >= total_strips {
                    break;
                }
                let y_start: u32 = desc
                    .y0
                    .saturating_add((idx as u32).saturating_mul(strip_rows))
                    .min(desc.y1);
                let y_end: u32 = y_start.saturating_add(strip_rows).min(desc.y1);
                if y_start < y_end {
                    local_shaded += blur_vert_strip(desc, y_start, y_end);
                }
            }
            if local_shaded > 0 {
                let _: usize = job
                    .total_shaded
                    .value
                    .fetch_add(local_shaded, Ordering::AcqRel);
            }
            return;
        }
        BandJobKind::HashTiles => {
            let framebuffer: &Framebuffer =
                unsafe { RawAddr::ref_from_addr::<Framebuffer>(job.tasks_ptr) };
            let total_chunks: usize = job.tasks_len;
            let hash_tiles_ptr: *mut u64 = RawAddr::new(job.commands_ptr).as_mut_ptr::<u64>();
            let total_tiles: usize = job.commands_len;
            let dirty_bits_ptr: *const u64 = RawAddr::new(job.prepped_ptr).as_const_ptr::<u64>();
            let tiles_x: usize = job.prepped_len.max(1);
            loop {
                let chunk_idx: usize = job.next_idx.value.fetch_add(1, Ordering::AcqRel);
                if chunk_idx >= total_chunks {
                    break;
                }
                let start_tile: usize = chunk_idx.saturating_mul(16);
                let end_tile: usize = start_tile.saturating_add(16).min(total_tiles);
                if dirty_bits_ptr.is_null() {
                    for tile_idx in start_tile..end_tile {
                        let ty: u32 = (tile_idx / tiles_x) as u32;
                        let tx: u32 = (tile_idx % tiles_x) as u32;
                        let height_val: u64 = framebuffer.hash_tile_fnv1a(tx, ty);
                        unsafe {
                            *hash_tiles_ptr.add(tile_idx) = height_val;
                        }
                    }
                } else {
                    for tile_idx in start_tile..end_tile {
                        let word: u64 = unsafe { *dirty_bits_ptr.add(tile_idx >> 6) };
                        if ((word >> (tile_idx & 63)) & 1) == 0 {
                            continue;
                        }
                        let ty: u32 = (tile_idx / tiles_x) as u32;
                        let tx: u32 = (tile_idx % tiles_x) as u32;
                        let span_height: u64 = framebuffer.hash_tile_fnv1a(tx, ty);
                        unsafe {
                            *hash_tiles_ptr.add(tile_idx) = span_height;
                        }
                    }
                }
            }
            return;
        }
        BandJobKind::RasterBands => {}
    }
    let tasks: &[BandTaskSlice] = unsafe {
        from_raw_parts(
            RawAddr::new(job.tasks_ptr).as_const_ptr::<BandTaskSlice>(),
            job.tasks_len,
        )
    };
    let commands: &[DrawCommand] = unsafe {
        from_raw_parts(
            RawAddr::new(job.commands_ptr).as_const_ptr::<DrawCommand>(),
            job.commands_len,
        )
    };
    let prepped: &[PreppedCommand] = unsafe {
        from_raw_parts(
            RawAddr::new(job.prepped_ptr).as_const_ptr::<PreppedCommand>(),
            job.prepped_len,
        )
    };
    let bin_cmds_all: Option<&[u32]> = if job.bin_cmds_ptr != 0 {
        Some(unsafe {
            from_raw_parts(
                RawAddr::new(job.bin_cmds_ptr).as_const_ptr::<u32>(),
                job.bin_cmds_len,
            )
        })
    } else {
        None
    };
    let positioned_glyphs: &[PositionedGlyph] = unsafe {
        from_raw_parts(
            RawAddr::new(job.glyphs_ptr).as_const_ptr::<PositionedGlyph>(),
            job.glyphs_len,
        )
    };
    let caret_rects: &[Rect] = unsafe {
        from_raw_parts(
            RawAddr::new(job.caret_rects_ptr).as_const_ptr::<Rect>(),
            job.caret_rects_len,
        )
    };
    let rounded_clips: &[RoundedClipMask] = unsafe {
        from_raw_parts(
            RawAddr::new(job.rounded_clips_ptr).as_const_ptr::<RoundedClipMask>(),
            job.rounded_clips_len,
        )
    };
    let corner_masks: &[CachedCornerMask] = unsafe {
        from_raw_parts(
            RawAddr::new(job.corner_masks_ptr).as_const_ptr::<CachedCornerMask>(),
            job.corner_masks_len,
        )
    };
    let atlas: &GlyphAtlas = unsafe { RawAddr::ref_from_addr::<GlyphAtlas>(job.atlas_ptr) };
    let scrim_luts: Option<&[[u8; 256]; 4]> = if job.scrim_luts_ptr != 0 {
        Some(unsafe { RawAddr::ref_from_addr::<[[u8; 256]; 4]>(job.scrim_luts_ptr) })
    } else {
        None
    };
    let mut local_shaded: usize = 0;
    loop {
        let idx: usize = job.next_idx.value.fetch_add(1, Ordering::AcqRel);
        if idx >= tasks.len() {
            break;
        }
        let task: BandTaskSlice = tasks[idx];
        let pixels: &mut [u8] = unsafe {
            from_raw_parts_mut(
                RawAddr::new(task.get_pixels_ptr()).as_mut_ptr::<u8>(),
                task.get_pixels_len(),
            )
        };
        if task.get_base_src_ptr() != 0 {
            let src_slice: &[u8] = unsafe {
                from_raw_parts(
                    RawAddr::new(task.get_base_src_ptr()).as_const_ptr::<u8>(),
                    task.get_pixels_len(),
                )
            };
            restore_band_strip(
                pixels,
                src_slice,
                (
                    (task.get_width() as usize) * 4,
                    task.get_height() as usize,
                    task.get_restore_x0_bytes(),
                    task.get_restore_row_bytes(),
                ),
                scrim_luts,
            );
        }
        let mut band: PixelBand<'_> = PixelBand {
            pixels,
            width: task.get_width(),
            y_offset: task.get_y_start(),
            height: task.get_height(),
        };
        let band_indices: Option<&[u32]> = if let Some(all_bins) = bin_cmds_all
            && task.get_bin_start() != usize::MAX
        {
            let b_start: usize = task.get_bin_start();
            let b_end: usize = b_start
                .saturating_add(task.get_bin_len())
                .min(all_bins.len());
            Some(&all_bins[b_start..b_end])
        } else {
            None
        };
        let clip_x0: u32 = (task.get_restore_x0_bytes() / 4) as u32;
        let clip_x1: u32 = clip_x0.saturating_add((task.get_restore_row_bytes() / 4) as u32);
        local_shaded += SoftwareRenderer::render_band(
            &mut band,
            commands,
            prepped,
            BandAuxSlices {
                positioned_glyphs,
                caret_rects,
                rounded_clips,
                corner_masks,
                band_indices,
            },
            atlas,
            (job.scale, job.aa, clip_x0, clip_x1),
        );
    }
    if local_shaded > 0 {
        let _: usize = job
            .total_shaded
            .value
            .fetch_add(local_shaded, Ordering::AcqRel);
    }
}

/// Samples a clamped RGBA8 buffer at normalized UV `(u, v)` using bilinear filtering matching GPU linear texture sampling.
///
/// # Arguments
///
/// - `&[u8]` - Tightly packed RGBA8 pixel buffer (`width * height * 4` bytes).
/// - `u32` - Source image width in pixels.
/// - `u32` - Source image height in pixels.
/// - `f32` - Normalized horizontal UV coordinate in `[0.0, 1.0]`.
/// - `f32` - Normalized vertical UV coordinate in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `[f32; 3]` - Normalized sRGB `[r, g, b]` triple in `[0.0, 1.0]`.
#[inline(always)]
fn fxaa_sample_rgb_bilinear(src: &[u8], width: u32, height: u32, u: f32, v: f32) -> [f32; 3] {
    let wf: f32 = width as f32;
    let hf: f32 = height as f32;
    let fx: f32 = (u * wf - 0.5).clamp(0.0, (wf - 1.0).max(0.0));
    let fy: f32 = (v * hf - 0.5).clamp(0.0, (hf - 1.0).max(0.0));
    let x0: u32 = fx.floor() as u32;
    let y0: u32 = fy.floor() as u32;
    let x1: u32 = (x0 + 1).min(width - 1);
    let y1: u32 = (y0 + 1).min(height - 1);
    let tx: f32 = fx - (x0 as f32);
    let ty: f32 = fy - (y0 as f32);
    let w_usize: usize = width as usize;
    let o00: usize = ((y0 as usize) * w_usize + (x0 as usize)) * 4;
    let o10: usize = ((y0 as usize) * w_usize + (x1 as usize)) * 4;
    let o01: usize = ((y1 as usize) * w_usize + (x0 as usize)) * 4;
    let o11: usize = ((y1 as usize) * w_usize + (x1 as usize)) * 4;
    let inv_255: f32 = 1.0 / 255.0;
    let w00: f32 = (1.0 - tx) * (1.0 - ty) * inv_255;
    let w10: f32 = tx * (1.0 - ty) * inv_255;
    let w01: f32 = (1.0 - tx) * ty * inv_255;
    let w11: f32 = tx * ty * inv_255;
    [
        (src[o00] as f32) * w00
            + (src[o10] as f32) * w10
            + (src[o01] as f32) * w01
            + (src[o11] as f32) * w11,
        (src[o00 + 1] as f32) * w00
            + (src[o10 + 1] as f32) * w10
            + (src[o01 + 1] as f32) * w01
            + (src[o11 + 1] as f32) * w11,
        (src[o00 + 2] as f32) * w00
            + (src[o10 + 2] as f32) * w10
            + (src[o01 + 2] as f32) * w01
            + (src[o11 + 2] as f32) * w11,
    ]
}

/// Computes perceptual Rec.601 luma from a normalized sRGB `[r, g, b]` triple matching the GPU FXAA shader weights.
///
/// # Arguments
///
/// - `[f32; 3]` - Normalized sRGB `[r, g, b]` triple in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f32` - Perceptual luma value in `[0.0, 1.0]`.
#[inline(always)]
fn fxaa_luma(rgb: [f32; 3]) -> f32 {
    rgb[0] * 0.299 + rgb[1] * 0.587 + rgb[2] * 0.114
}

/// Computes a fast integer Rec.601 luma approximation in `0..=255` for flat-region FXAA early-out checks.
///
/// # Arguments
///
/// - `&[u8]` - Source RGBA8 pixel slice.
/// - `usize` - Byte offset of the target pixel (`off + 2 < src.len()`).
///
/// # Returns
///
/// - `u32` - Approximate integer luma in `0..=255`.
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
#[must_use]
fn fxaa_luma_u8_at(src: &[u8], off: usize) -> u32 {
    let r: u32 = src[off] as u32;
    let g: u32 = src[off + 1] as u32;
    let b: u32 = src[off + 2] as u32;
    (r * 77 + g * 150 + b * 29 + 128) >> 8
}

/// Applies the canonical 5-tap FXAA edge anti-aliasing pass into a caller-owned reusable RGBA8 buffer `out`, using a lossless integer 3x3 contrast pre-filter to skip flat regions without float bilinear fetches.
///
/// # Arguments
///
/// - `&[u8]` - Tightly packed input RGBA8 surface bytes (`width * height * 4`).
/// - `u32` - Surface width in physical pixels.
/// - `u32` - Surface height in physical pixels.
/// - `&mut Vec<u8>` - Reusable destination buffer overwritten with filtered RGBA8 bytes.
pub(crate) fn apply_fxaa_5tap_srgb_into(src: &[u8], width: u32, height: u32, out: &mut Vec<u8>) {
    out.clear();
    out.extend_from_slice(src);
    let expected: usize = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if width < 64 || height < 64 {
        return;
    }
    if src.len() != expected {
        return;
    }
    let w_usize: usize = width as usize;
    let row_stride: usize = w_usize * 4;
    let max_px: u32 = width - 1;
    let max_py: u32 = height - 1;
    let wf: f32 = width as f32;
    let hf: f32 = height as f32;
    let inv_w: f32 = 1.0 / wf;
    let inv_h: f32 = 1.0 / hf;
    let half_u: f32 = 0.5 * inv_w;
    let half_v: f32 = 0.5 * inv_h;
    let max_u: f32 = 1.0 - half_u;
    let max_v: f32 = 1.0 - half_v;
    let inv_255: f32 = 1.0 / 255.0;
    for py in 0..height {
        let v: f32 = (((py as f32) + 0.5) * inv_h).clamp(half_v, max_v);
        let py_prev: usize = (py.saturating_sub(1) as usize) * row_stride;
        let row_off: usize = (py as usize) * row_stride;
        let py_next: usize = ((py + 1).min(max_py) as usize) * row_stride;
        for px in 0..width {
            let px_prev: usize = (px.saturating_sub(1) as usize) * 4;
            let px_cur: usize = (px as usize) * 4;
            let px_next: usize = ((px + 1).min(max_px) as usize) * 4;
            let off: usize = row_off + px_cur;
            let l0: u32 = fxaa_luma_u8_at(src, py_prev + px_prev);
            let l1: u32 = fxaa_luma_u8_at(src, py_prev + px_cur);
            let l2: u32 = fxaa_luma_u8_at(src, py_prev + px_next);
            let l3: u32 = fxaa_luma_u8_at(src, row_off + px_prev);
            let l4: u32 = fxaa_luma_u8_at(src, off);
            let l5: u32 = fxaa_luma_u8_at(src, row_off + px_next);
            let l6: u32 = fxaa_luma_u8_at(src, py_next + px_prev);
            let l7: u32 = fxaa_luma_u8_at(src, py_next + px_cur);
            let l8: u32 = fxaa_luma_u8_at(src, py_next + px_next);
            let min_u: u32 = l0
                .min(l1)
                .min(l2)
                .min(l3)
                .min(l4)
                .min(l5)
                .min(l6)
                .min(l7)
                .min(l8);
            let max_u_luma: u32 = l0
                .max(l1)
                .max(l2)
                .max(l3)
                .max(l4)
                .max(l5)
                .max(l6)
                .max(l7)
                .max(l8);
            let fast_thresh: u32 = (max_u_luma >> 3).max(7).saturating_sub(2);
            if max_u_luma - min_u < fast_thresh {
                continue;
            }
            let u: f32 = (((px as f32) + 0.5) * inv_w).clamp(half_u, max_u);
            let m_rgb: [f32; 3] = [
                (src[off] as f32) * inv_255,
                (src[off + 1] as f32) * inv_255,
                (src[off + 2] as f32) * inv_255,
            ];
            let l_m: f32 = fxaa_luma(m_rgb);
            let l_nw: f32 = fxaa_luma(fxaa_sample_rgb_bilinear(
                src,
                width,
                height,
                (u - half_u).clamp(half_u, max_u),
                (v - half_v).clamp(half_v, max_v),
            ));
            let l_ne: f32 = fxaa_luma(fxaa_sample_rgb_bilinear(
                src,
                width,
                height,
                (u + half_u).clamp(half_u, max_u),
                (v - half_v).clamp(half_v, max_v),
            ));
            let l_sw: f32 = fxaa_luma(fxaa_sample_rgb_bilinear(
                src,
                width,
                height,
                (u - half_u).clamp(half_u, max_u),
                (v + half_v).clamp(half_v, max_v),
            ));
            let l_se: f32 = fxaa_luma(fxaa_sample_rgb_bilinear(
                src,
                width,
                height,
                (u + half_u).clamp(half_u, max_u),
                (v + half_v).clamp(half_v, max_v),
            ));
            let l_min: f32 = l_m.min(l_nw.min(l_ne).min(l_sw.min(l_se)));
            let l_max: f32 = l_m.max(l_nw.max(l_ne).max(l_sw.max(l_se)));
            let l_range: f32 = l_max - l_min;
            if l_range < (l_max * 0.125).max(0.0312) {
                continue;
            }
            let dir_x_raw: f32 = -((l_nw + l_ne) - (l_sw + l_se));
            let dir_y_raw: f32 = (l_nw + l_sw) - (l_ne + l_se);
            let dir_reduce: f32 = ((l_nw + l_ne + l_sw + l_se) * 0.03125).max(0.0078125);
            let rcp_dir_min: f32 = 1.0 / (dir_x_raw.abs().min(dir_y_raw.abs()) + dir_reduce);
            let dir_u: f32 = (dir_x_raw * rcp_dir_min).clamp(-8.0, 8.0) * inv_w;
            let dir_v: f32 = (dir_y_raw * rcp_dir_min).clamp(-8.0, 8.0) * inv_h;
            let t_a1: [f32; 3] = fxaa_sample_rgb_bilinear(
                src,
                width,
                height,
                (u + dir_u * (1.0 / 3.0 - 0.5)).clamp(half_u, max_u),
                (v + dir_v * (1.0 / 3.0 - 0.5)).clamp(half_v, max_v),
            );
            let t_a2: [f32; 3] = fxaa_sample_rgb_bilinear(
                src,
                width,
                height,
                (u + dir_u * (2.0 / 3.0 - 0.5)).clamp(half_u, max_u),
                (v + dir_v * (2.0 / 3.0 - 0.5)).clamp(half_v, max_v),
            );
            let rgb_a: [f32; 3] = [
                0.5 * (t_a1[0] + t_a2[0]),
                0.5 * (t_a1[1] + t_a2[1]),
                0.5 * (t_a1[2] + t_a2[2]),
            ];
            let t_b1: [f32; 3] = fxaa_sample_rgb_bilinear(
                src,
                width,
                height,
                (u - dir_u * 0.5).clamp(half_u, max_u),
                (v - dir_v * 0.5).clamp(half_v, max_v),
            );
            let t_b2: [f32; 3] = fxaa_sample_rgb_bilinear(
                src,
                width,
                height,
                (u + dir_u * 0.5).clamp(half_u, max_u),
                (v + dir_v * 0.5).clamp(half_v, max_v),
            );
            let rgb_b: [f32; 3] = [
                rgb_a[0] * 0.5 + 0.25 * (t_b1[0] + t_b2[0]),
                rgb_a[1] * 0.5 + 0.25 * (t_b1[1] + t_b2[1]),
                rgb_a[2] * 0.5 + 0.25 * (t_b1[2] + t_b2[2]),
            ];
            let l_b: f32 = fxaa_luma(rgb_b);
            let aa_rgb: [f32; 3] = if l_b < l_min || l_b > l_max {
                rgb_a
            } else {
                rgb_b
            };
            out[off] = (aa_rgb[0] * 255.0).round().clamp(0.0, 255.0) as u8;
            out[off + 1] = (aa_rgb[1] * 255.0).round().clamp(0.0, 255.0) as u8;
            out[off + 2] = (aa_rgb[2] * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Applies the canonical 5-tap FXAA edge anti-aliasing pass matching the 4 GPU UI uber-shaders (`WGSL`/`MSL`/`GLSL`/`HLSL` `kind == 7u` for surfaces `>= 64x64`).
///
/// # Arguments
///
/// - `&[u8]` - Tightly packed input RGBA8 surface bytes (`width * height * 4`).
/// - `u32` - Surface width in physical pixels.
/// - `u32` - Surface height in physical pixels.
///
/// # Returns
///
/// - `Vec<u8>` - Anti-aliased RGBA8 output buffer (cloned unchanged when dimensions are `< 64x64` or byte length mismatches).
#[must_use]
pub(crate) fn apply_fxaa_5tap_srgb_buffer(src: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    apply_fxaa_5tap_srgb_into(src, width, height, &mut out);
    out
}
