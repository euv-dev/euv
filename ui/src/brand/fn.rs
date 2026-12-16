use super::*;

/// Returns a cached zero-allocation `&'static ImageBuffer` for the canonical `256x256` transparent RGBA8 Euv brand logo.
///
/// # Returns
///
/// - `&'static ImageBuffer` - Process-wide cached RGBA8 brand logo reference.
#[must_use]
pub(crate) fn euv_brand_logo_image_ref() -> &'static ImageBuffer {
    EUV_BRAND_LOGO_CACHE.get_or_init(decode_euv_brand_logo)
}

/// Decodes and caches the canonical `256x256` transparent RGBA8 Euv brand logo image derived from `https://devhub.vip/pages/docs/img/euv.png`.
///
/// # Returns
///
/// - `ImageBuffer` - Zero-copy shared handle to the cached RGBA8 brand logo image buffer.
#[must_use]
pub(crate) fn euv_brand_logo_image() -> ImageBuffer {
    euv_brand_logo_image_ref().clone()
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
pub(crate) fn euv_brand_logo_image_for_scale(logical_size: f32, scale_factor: f32) -> ImageBuffer {
    let safe_logical: f64 = if logical_size.is_finite() && logical_size > 0.0 {
        f64::from(logical_size).max(1.0)
    } else {
        f64::from(EUV_BRAND_LOGO_SIZE)
    };
    let target_dim: u32 =
        ViewportMetrics::compute_lossless_physical_dim(safe_logical, scale_factor)
            .clamp(16, EUV_BRAND_LOGO_MAX_RASTER_DIM);
    if target_dim == EUV_BRAND_LOGO_SIZE {
        return euv_brand_logo_image();
    }
    let cached_hit: Option<ImageBuffer> = EUV_BRAND_LOGO_SCALED_CACHE
        .try_with(
            |slot: &RefCell<Vec<(u32, ImageBuffer)>>| -> Option<ImageBuffer> {
                let guard: Ref<'_, Vec<(u32, ImageBuffer)>> = slot.try_borrow().ok()?;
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
    let dst_pixels: Vec<u8> = DecodedRgbaImage::resize_rgba_lanczos3(
        src.get_pixels(),
        src.get_width(),
        src.get_height(),
        target_dim,
        target_dim,
    );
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
pub(crate) fn draw_euv_brand_logo(bounds: Rect, display_list: &mut DisplayList) {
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
    if let Ok(decoded) = DecodedRgbaImage::decode_png_rgba(EUV_BRAND_LOGO_PNG_256) {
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
