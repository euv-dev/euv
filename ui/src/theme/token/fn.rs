use super::*;

/// Computes the concentric inner corner radius for a child inset `inset` px inside a container of radius `outer`.
///
/// # Arguments
///
/// - `f32` - Outer container corner radius in logical pixels.
/// - `f32` - Uniform inset between the container edge and the child in logical pixels.
///
/// # Returns
///
/// - `f32` - Inner radius `(outer - inset).max(2.0)` (full pills stay full pills).
#[must_use]
pub fn concentric_radius(outer: f32, inset: f32) -> f32 {
    if outer >= RADIUS_PILL {
        RADIUS_PILL
    } else {
        (outer - inset).max(2.0)
    }
}

/// Converts one 8-bit sRGB channel into linear-light intensity (WCAG 2.1).
///
/// # Arguments
///
/// - `u8` - sRGB channel value.
///
/// # Returns
///
/// - `f32` - Linear channel intensity in `[0.0, 1.0]`.
fn srgb_channel_to_linear(channel: u8) -> f32 {
    let c: f32 = channel as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Computes the WCAG 2.1 relative luminance of an opaque color (alpha ignored).
///
/// # Arguments
///
/// - `Color` - Source color.
///
/// # Returns
///
/// - `f32` - Relative luminance in `[0.0, 1.0]`.
#[must_use]
pub fn relative_luminance(color: Color) -> f32 {
    0.2126 * srgb_channel_to_linear(color.get_r())
        + 0.7152 * srgb_channel_to_linear(color.get_g())
        + 0.0722 * srgb_channel_to_linear(color.get_b())
}

/// Composites a (possibly translucent) foreground color over an opaque background (source-over).
///
/// # Arguments
///
/// - `Color` - Foreground color with alpha.
/// - `Color` - Background color (treated as opaque).
///
/// # Returns
///
/// - `Color` - Opaque composited color.
#[must_use]
pub fn blend_over(fg: Color, bg: Color) -> Color {
    let a: f32 = fg.get_a() as f32 / 255.0;
    let mix = |f: u8, b: u8| -> u8 {
        (f as f32 * a + b as f32 * (1.0 - a))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color::rgba(
        mix(fg.get_r(), bg.get_r()),
        mix(fg.get_g(), bg.get_g()),
        mix(fg.get_b(), bg.get_b()),
        255,
    )
}

/// Computes the WCAG 2.1 contrast ratio between two colors (`1.0` = identical, `21.0` = black on white).
///
/// `fg` is alpha-composited over `bg` first, so translucent text is measured as it is actually perceived.
///
/// # Arguments
///
/// - `Color` - Foreground color.
/// - `Color` - Background color.
///
/// # Returns
///
/// - `f32` - Contrast ratio in `[1.0, 21.0]`.
#[must_use]
pub fn contrast_ratio(fg: Color, bg: Color) -> f32 {
    let opaque_bg: Color = bg.with_alpha(255);
    let l1: f32 = relative_luminance(blend_over(fg, opaque_bg));
    let l2: f32 = relative_luminance(opaque_bg);
    let (hi, lo): (f32, f32) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}
