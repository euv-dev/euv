use super::*;

/// Fully transparent RGBA color.
pub const COLOR_TRANSPARENT: Color = Color {
    red: 0,
    green: 0,
    blue: 0,
    alpha: 0,
};

/// Opaque pure black RGBA color.
pub const COLOR_BLACK: Color = Color {
    red: 0,
    green: 0,
    blue: 0,
    alpha: 255,
};

/// Opaque pure white RGBA color.
pub const COLOR_WHITE: Color = Color {
    red: 255,
    green: 255,
    blue: 255,
    alpha: 255,
};

/// Maximum 8-bit channel value as `f32`.
pub(crate) const CHANNEL_MAX_F32: f32 = 255.0;
