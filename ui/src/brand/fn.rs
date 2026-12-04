use super::*;

/// Returns a cached zero-allocation `&'static ImageBuffer` for the canonical `256x256` transparent RGBA8 Euv brand logo.
///
/// # Returns
///
/// - `&'static ImageBuffer` - Process-wide cached RGBA8 brand logo reference.
#[must_use]
pub fn euv_brand_logo_image_ref() -> &'static ImageBuffer {
    EUV_BRAND_LOGO_CACHE.get_or_init(decode_euv_brand_logo)
}

/// Decodes and caches the canonical `256x256` transparent RGBA8 Euv brand logo image derived from `https://devhub.vip/pages/docs/img/euv.png`.
///
/// # Returns
///
/// - `ImageBuffer` - Zero-copy shared handle to the cached RGBA8 brand logo image buffer.
#[must_use]
pub fn euv_brand_logo_image() -> ImageBuffer {
    euv_brand_logo_image_ref().clone()
}

/// Evaluates the Lanczos-3 reconstruction kernel at normalized offset `offset`.
///
/// # Arguments
///
/// - `f64` - Normalized sample offset relative to the kernel center.
///
/// # Returns
///
/// - `f64` - Lanczos-3 reconstruction weight.
fn brand_lanczos3_weight(offset: f64) -> f64 {
    let abs_x: f64 = offset.abs();
    if abs_x < BRAND_LANCZOS_EPSILON {
        return 1.0;
    }
    if abs_x >= BRAND_LANCZOS_RADIUS {
        return 0.0;
    }
    let pi_x: f64 = BRAND_LANCZOS_PI * abs_x;
    let pi_x_over_a: f64 = pi_x / BRAND_LANCZOS_RADIUS;
    (pi_x.sin() / pi_x) * (pi_x_over_a.sin() / pi_x_over_a)
}

/// Precomputes normalized 1D Lanczos-3 resampling taps mapping `src_dim` pixels to `dst_dim` pixels.
///
/// # Arguments
///
/// - `usize` - Source square axis dimension (`>= 1`).
/// - `usize` - Target square axis dimension (`>= 1`).
///
/// # Returns
///
/// - `Vec<(usize, Vec<f64>)>` - Per-output-coordinate `(start_index, normalized_weights)` table.
fn build_brand_lanczos3_taps(src_dim: usize, dst_dim: usize) -> Vec<(usize, Vec<f64>)> {
    let ratio: f64 = (src_dim as f64) / (dst_dim as f64);
    let filter_scale: f64 = ratio.max(1.0);
    let support: f64 = BRAND_LANCZOS_RADIUS * filter_scale;
    let max_idx: isize = (src_dim.saturating_sub(1)) as isize;
    let mut taps: Vec<(usize, Vec<f64>)> = Vec::with_capacity(dst_dim);
    let mut dst_idx: usize = 0;
    while dst_idx < dst_dim {
        let center: f64 = ((dst_idx as f64) + 0.5) * ratio - 0.5;
        let start_i: isize = ((center - support).floor() as isize).clamp(0, max_idx);
        let end_i: isize = ((center + support).ceil() as isize).clamp(0, max_idx);
        let start_u: usize = start_i as usize;
        let end_u: usize = end_i as usize;
        let mut weights: Vec<f64> = Vec::with_capacity(end_u - start_u + 1);
        let mut weight_sum: f64 = 0.0;
        let mut src_idx: usize = start_u;
        while src_idx <= end_u {
            let wt: f64 = brand_lanczos3_weight(((src_idx as f64) - center) / filter_scale);
            weights.push(wt);
            weight_sum += wt;
            src_idx += 1;
        }
        if weight_sum.abs() > BRAND_LANCZOS_EPSILON {
            let inv_sum: f64 = 1.0 / weight_sum;
            for wt in weights.iter_mut() {
                *wt *= inv_sum;
            }
        }
        taps.push((start_u, weights));
        dst_idx += 1;
    }
    taps
}

/// Builds a 256-entry IEC 61966-2-1 sRGB-to-linear lookup table for premultiplied Lanczos-3 scaling.
///
/// # Returns
///
/// - `[f64; 256]` - Linear-light intensity lookup table for all 8-bit sRGB channel values.
fn build_brand_srgb_lut() -> [f64; 256] {
    let mut lut: [f64; 256] = [0.0; 256];
    let mut idx: usize = 0;
    while idx < 256 {
        let s: f64 = (idx as f64) / 255.0;
        lut[idx] = if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        };
        idx += 1;
    }
    lut
}

/// Converts a linear-light radiance value in `[0.0, 1.0]` back to an 8-bit sRGB byte.
///
/// # Arguments
///
/// - `f64` - Linear-light channel value.
///
/// # Returns
///
/// - `u8` - Quantized sRGB channel byte (`0..=255`).
fn brand_linear_to_srgb_u8(linear: f64) -> u8 {
    let clamped: f64 = linear.clamp(0.0, 1.0);
    let srgb: f64 = if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Returns a crisp live-DPR RGBA8 `ImageBuffer` of the Euv brand logo sized to exact physical pixels `(ceil(logical_size * scale_factor))`, using separable linear-light premultiplied Lanczos-3 resampling from the `256x256` master.
///
/// # Arguments
///
/// - `f32` - Logical square edge length in CSS/point units.
/// - `f32` - Active display DPI scale multiplier.
///
/// # Returns
///
/// - `ImageBuffer` - Live-DPI square RGBA8 brand logo image buffer at exact target physical resolution.
#[must_use]
pub fn euv_brand_logo_image_for_scale(logical_size: f32, scale_factor: f32) -> ImageBuffer {
    let safe_logical: f64 = if logical_size.is_finite() && logical_size > 0.0 {
        f64::from(logical_size).max(1.0)
    } else {
        f64::from(EUV_BRAND_LOGO_SIZE)
    };
    let target_dim: u32 = compute_lossless_physical_dim(safe_logical, scale_factor)
        .clamp(16, EUV_BRAND_LOGO_MAX_RASTER_DIM);
    if target_dim == EUV_BRAND_LOGO_SIZE {
        return euv_brand_logo_image();
    }
    let cached_hit: Option<ImageBuffer> = EUV_BRAND_LOGO_SCALED_CACHE
        .try_with(
            |slot: &RefCell<Vec<(u32, ImageBuffer)>>| -> Option<ImageBuffer> {
                let guard: Ref<'_, Vec<(u32, ImageBuffer)>> = slot.borrow();
                guard
                    .iter()
                    .find(|(dim, _): &&(u32, ImageBuffer)| *dim == target_dim)
                    .map(|(_, buf): &(u32, ImageBuffer)| buf.clone())
            },
        )
        .ok()
        .flatten();
    if let Some(hit) = cached_hit {
        return hit;
    }
    let src: &'static ImageBuffer = euv_brand_logo_image_ref();
    let src_dim: usize = src.get_width() as usize;
    let src_pixels: &[u8] = src.get_pixels();
    let dst_dim: usize = target_dim as usize;
    let srgb_lut: [f64; 256] = build_brand_srgb_lut();
    let taps: Vec<(usize, Vec<f64>)> = build_brand_lanczos3_taps(src_dim, dst_dim);
    let mut inter: Vec<[f64; 4]> = vec![[0.0; 4]; dst_dim.saturating_mul(src_dim)];
    let mut row_linear: Vec<[f64; 4]> = vec![[0.0; 4]; src_dim];
    let mut sy: usize = 0;
    while sy < src_dim {
        let row_base: usize = sy * src_dim * 4;
        let mut sx: usize = 0;
        while sx < src_dim {
            let off: usize = row_base + sx * 4;
            let alpha: f64 = f64::from(src_pixels[off + 3]) / 255.0;
            if alpha > 0.0 {
                row_linear[sx] = [
                    srgb_lut[usize::from(src_pixels[off])] * alpha,
                    srgb_lut[usize::from(src_pixels[off + 1])] * alpha,
                    srgb_lut[usize::from(src_pixels[off + 2])] * alpha,
                    alpha,
                ];
            } else {
                row_linear[sx] = [0.0; 4];
            }
            sx += 1;
        }
        let dst_row_off: usize = sy * dst_dim;
        let mut dx: usize = 0;
        while dx < dst_dim {
            let (tap_start, weights): &(usize, Vec<f64>) = &taps[dx];
            let mut acc_r: f64 = 0.0;
            let mut acc_g: f64 = 0.0;
            let mut acc_b: f64 = 0.0;
            let mut acc_a: f64 = 0.0;
            let mut k: usize = 0;
            while k < weights.len() {
                let wt: f64 = weights[k];
                let px: [f64; 4] = row_linear[*tap_start + k];
                acc_r += px[0] * wt;
                acc_g += px[1] * wt;
                acc_b += px[2] * wt;
                acc_a += px[3] * wt;
                k += 1;
            }
            inter[dst_row_off + dx] = [acc_r, acc_g, acc_b, acc_a];
            dx += 1;
        }
        sy += 1;
    }
    let mut dst_pixels: Vec<u8> = vec![0; dst_dim.saturating_mul(dst_dim).saturating_mul(4)];
    let mut dy: usize = 0;
    while dy < dst_dim {
        let (tap_start, weights): &(usize, Vec<f64>) = &taps[dy];
        let out_row_base: usize = dy * dst_dim * 4;
        let mut dx: usize = 0;
        while dx < dst_dim {
            let mut acc_r: f64 = 0.0;
            let mut acc_g: f64 = 0.0;
            let mut acc_b: f64 = 0.0;
            let mut acc_a: f64 = 0.0;
            let mut k: usize = 0;
            while k < weights.len() {
                let wt: f64 = weights[k];
                let px: [f64; 4] = inter[(*tap_start + k) * dst_dim + dx];
                acc_r += px[0] * wt;
                acc_g += px[1] * wt;
                acc_b += px[2] * wt;
                acc_a += px[3] * wt;
                k += 1;
            }
            let alpha_out: f64 = acc_a.clamp(0.0, 1.0);
            if alpha_out > BRAND_LANCZOS_ALPHA_CUTOFF {
                let inv_a: f64 = 1.0 / alpha_out;
                let dst_off: usize = out_row_base + dx * 4;
                dst_pixels[dst_off] = brand_linear_to_srgb_u8((acc_r * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 1] = brand_linear_to_srgb_u8((acc_g * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 2] = brand_linear_to_srgb_u8((acc_b * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 3] = (alpha_out * 255.0).round().clamp(0.0, 255.0) as u8;
            }
            dx += 1;
        }
        dy += 1;
    }
    let rendered: ImageBuffer = ImageBuffer::new(target_dim, target_dim, dst_pixels);
    let _: bool = EUV_BRAND_LOGO_SCALED_CACHE
        .try_with(|slot: &RefCell<Vec<(u32, ImageBuffer)>>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                if guard.len() >= EUV_BRAND_LOGO_SCALED_CACHE_MAX {
                    let _: (u32, ImageBuffer) = guard.remove(0);
                }
                guard.push((target_dim, rendered.clone()));
            }
        })
        .is_ok();
    rendered
}

/// Paints the Euv brand emblem resolution-independently using pure analytic vector `DrawCommand`s crisp at any size and DPI.
///
/// # Arguments
///
/// - `Rect` - Target logical bounds for the brand emblem.
/// - `&mut DisplayList` - Destination display list receiving analytic vector draw commands.
pub fn draw_euv_brand_logo(bounds: Rect, display_list: &mut DisplayList) {
    let side: f32 = bounds.get_width().min(bounds.get_height()).max(1.0);
    let ox: f32 = bounds.get_x() + (bounds.get_width() - side) * 0.5;
    let oy: f32 = bounds.get_y() + (bounds.get_height() - side) * 0.5;
    let square: Rect = Rect::new(ox, oy, side, side);
    let corner_r: f32 = side * 0.24;
    let bg_grad: LinearGradient =
        LinearGradient::new(135.0, Color::hex(0x6366F1), Color::hex(0x22D3EE));
    display_list.push(DrawCommand::LinearGradientRect {
        rect: square,
        gradient: bg_grad,
        radius: CornerRadius::all(corner_r),
    });
    let ring_inset: f32 = side * 0.04;
    let ring_rect: Rect = Rect::new(
        ox + ring_inset,
        oy + ring_inset,
        (side - ring_inset * 2.0).max(1.0),
        (side - ring_inset * 2.0).max(1.0),
    );
    display_list.push(DrawCommand::FillRoundedRect {
        rect: ring_rect,
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all((corner_r - ring_inset * 0.5).max(1.0)),
        border: Border::new((side * 0.025).max(1.0), Color::rgba(255, 255, 255, 64)),
    });
    let stroke_w: f32 = (side * 0.095).max(1.5);
    let bar_h: f32 = stroke_w;
    let bar_r: CornerRadius = CornerRadius::all(bar_h * 0.5);
    let left_x: f32 = ox + side * 0.25;
    let full_w: f32 = side * 0.50;
    let mid_w: f32 = side * 0.38;
    let top_y: f32 = oy + side * 0.26;
    let mid_y: f32 = oy + (side - bar_h) * 0.5;
    let bot_y: f32 = oy + side * 0.74 - bar_h;
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(left_x, top_y, full_w, bar_h),
        color: COLOR_WHITE,
        radius: bar_r,
        border: Border::default(),
    });
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(left_x, mid_y, mid_w, bar_h),
        color: Color::rgba(255, 255, 255, 236),
        radius: bar_r,
        border: Border::default(),
    });
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(left_x, bot_y, full_w, bar_h),
        color: COLOR_WHITE,
        radius: bar_r,
        border: Border::default(),
    });
    display_list.push(DrawCommand::Circle {
        center: Point::new(ox + side * 0.72, oy + side * 0.50),
        radius: (side * 0.065).max(1.5),
        color: Color::hex(0xE0F2FE),
    });
}

/// Decodes the embedded lossless `256x256` PNG brand master into a flat RGBA8 `ImageBuffer`.
///
/// # Returns
///
/// - `ImageBuffer` - Decoded `256x256` RGBA8 pixel buffer.
fn decode_euv_brand_logo() -> ImageBuffer {
    if let Ok(decoded) = decode_png_rgba(EUV_BRAND_LOGO_PNG_256) {
        return ImageBuffer::new(
            decoded.get_width(),
            decoded.get_height(),
            decoded.get_pixels().clone(),
        );
    }
    let fallback_len: usize =
        (EUV_BRAND_LOGO_SIZE as usize).saturating_mul(EUV_BRAND_LOGO_SIZE as usize) * 4;
    ImageBuffer::new(
        EUV_BRAND_LOGO_SIZE,
        EUV_BRAND_LOGO_SIZE,
        vec![0u8; fallback_len],
    )
}
