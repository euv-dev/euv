use super::*;

/// Color constructors, packing, and blending operations.
impl Color {
    /// Constructs an opaque color from RGB channels.
    ///
    /// # Arguments
    ///
    /// - `u8` - Red channel.
    /// - `u8` - Green channel.
    /// - `u8` - Blue channel.
    ///
    /// # Returns
    ///
    /// - `Self` - Opaque RGBA color.
    #[must_use]
    #[inline(always)]
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha: 255,
        }
    }

    /// Constructs a color from RGBA channels.
    ///
    /// # Arguments
    ///
    /// - `u8` - Red channel.
    /// - `u8` - Green channel.
    /// - `u8` - Blue channel.
    /// - `u8` - Alpha channel.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed RGBA color.
    #[must_use]
    #[inline(always)]
    pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }

    /// Constructs an opaque color from a packed `0xRRGGBB` integer literal.
    ///
    /// # Arguments
    ///
    /// - `u32` - Packed 24-bit RGB hexadecimal value.
    ///
    /// # Returns
    ///
    /// - `Self` - Opaque RGBA color.
    #[must_use]
    #[inline(always)]
    pub const fn hex(rgb: u32) -> Self {
        Self {
            red: ((rgb >> 16) & 0xFF) as u8,
            green: ((rgb >> 8) & 0xFF) as u8,
            blue: (rgb & 0xFF) as u8,
            alpha: 255,
        }
    }

    /// Computes exact rounded integer multiplication `(a * b + 127) / 255` for 8-bit channels without division.
    ///
    /// # Arguments
    ///
    /// - `u8` - First 8-bit channel operand.
    /// - `u8` - Second 8-bit channel operand.
    ///
    /// # Returns
    ///
    /// - `u8` - Exact rounded 8-bit product.
    #[must_use]
    #[inline(always)]
    pub(crate) const fn mul_channel_u8(alpha_val: u8, blue_val: u8) -> u8 {
        ((((alpha_val as u32) * (blue_val as u32) + 128) * 257) >> 16) as u8
    }

    /// Computes exact WCAG 2.1 relative luminance (`0.0..=1.0`) using IEC 61966-2-1 sRGB linearization (`0.04045` knee).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source sRGB color.
    ///
    /// # Returns
    ///
    /// - `f32` - WCAG 2.1 relative luminance in `[0.0, 1.0]`.
    #[must_use]
    pub fn relative_luminance(&self) -> f32 {
        /// Linearizes one 8-bit sRGB color channel per IEC 61966-2-1 / WCAG 2.1.
        ///
        /// # Arguments
        ///
        /// - `u8` - sRGB channel value in `0..=255`.
        ///
        /// # Returns
        ///
        /// - `f32` - Linearized channel luminance in `[0.0, 1.0]`.
        fn channel_to_linear(channel: u8) -> f32 {
            let s: f32 = f32::from(channel) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel_to_linear(self.get_red())
            + 0.7152 * channel_to_linear(self.get_green())
            + 0.0722 * channel_to_linear(self.get_blue())
    }

    /// Computes the exact WCAG 2.1 contrast ratio (`1.0..=21.0`) between `self` and `other`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - First color.
    /// - `Self` - Second color.
    ///
    /// # Returns
    ///
    /// - `f32` - Contrast ratio `(L_max + 0.05) / (L_min + 0.05)`.
    #[must_use]
    pub fn wcag_contrast_ratio(&self, other: Self) -> f32 {
        let la: f32 = self.relative_luminance();
        let lb: f32 = other.relative_luminance();
        let hi: f32 = la.max(lb);
        let lo: f32 = la.min(lb);
        (hi + 0.05) / (lo + 0.05)
    }

    /// Returns a copy of this color with its alpha replaced by `alpha`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source color.
    /// - `u8` - Replacement alpha channel.
    ///
    /// # Returns
    ///
    /// - `Self` - Color with updated alpha channel.
    #[must_use]
    #[inline(always)]
    pub fn with_alpha(&self, alpha: u8) -> Self {
        Self::new(self.get_red(), self.get_green(), self.get_blue(), alpha)
    }

    /// Returns a copy of this color with alpha scaled by an 8-bit factor `alpha_scale` in `0..=255`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source color.
    /// - `u8` - 8-bit alpha scale factor (`0` = transparent, `255` = unchanged).
    ///
    /// # Returns
    ///
    /// - `Self` - Color with exact fixed-point scaled alpha channel.
    #[must_use]
    #[inline(always)]
    pub const fn multiply_alpha_u8(&self, alpha_scale: u8) -> Self {
        let Self {
            red,
            green,
            blue,
            alpha,
        } = *self;
        if alpha_scale == 255 || alpha == 0 {
            return Self {
                red,
                green,
                blue,
                alpha,
            };
        }
        if alpha_scale == 0 {
            return Self {
                red,
                green,
                blue,
                alpha: 0,
            };
        }
        Self {
            red,
            green,
            blue,
            alpha: Self::mul_channel_u8(alpha, alpha_scale),
        }
    }

    /// Returns a copy of this color with alpha multiplied by `opacity` in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source color.
    /// - `f32` - Opacity factor clamped to `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Color with scaled alpha channel.
    #[must_use]
    #[inline(always)]
    pub fn multiply_alpha(&self, opacity: f32) -> Self {
        if opacity >= 1.0 {
            return *self;
        }
        if opacity <= 0.0 || opacity.is_nan() {
            return self.with_alpha(0);
        }
        let alpha_val: u32 = self.get_alpha() as u32;
        if alpha_val == 0 {
            return *self;
        }
        let scale_u32: u32 = (opacity * CHANNEL_MAX_F32 + 0.5) as u32;
        let scaled: u8 = (((alpha_val * scale_u32 + 128) * 257) >> 16) as u8;
        self.with_alpha(scaled)
    }

    /// Converts the color to normalized `[r, g, b, a]` floating-point components in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source color.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Normalized RGBA components for GPU uniforms and vertex attributes.
    #[must_use]
    #[inline(always)]
    pub fn to_f32_array(&self) -> [f32; 4] {
        const INV_CHANNEL_MAX_F32: f32 = 1.0 / CHANNEL_MAX_F32;
        [
            (self.get_red() as f32) * INV_CHANNEL_MAX_F32,
            (self.get_green() as f32) * INV_CHANNEL_MAX_F32,
            (self.get_blue() as f32) * INV_CHANNEL_MAX_F32,
            (self.get_alpha() as f32) * INV_CHANNEL_MAX_F32,
        ]
    }

    /// Packs the color into little-endian RGBA8 bytes `[r, g, b, a]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source color.
    ///
    /// # Returns
    ///
    /// - `[u8; 4]` - RGBA byte array.
    #[must_use]
    #[inline(always)]
    pub const fn to_rgba_bytes(&self) -> [u8; 4] {
        let Self {
            red,
            green,
            blue,
            alpha,
        } = *self;
        [red, green, blue, alpha]
    }

    /// Packs the color into BGRA8 bytes `[b, g, r, a]` used by Win32 GDI and Cocoa/Metal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source color.
    ///
    /// # Returns
    ///
    /// - `[u8; 4]` - BGRA byte array.
    #[must_use]
    #[inline(always)]
    pub fn to_bgra_bytes(&self) -> [u8; 4] {
        [
            self.get_blue(),
            self.get_green(),
            self.get_red(),
            self.get_alpha(),
        ]
    }

    /// Linearly interpolates between `self` and `other` by factor `t` in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Start color at `t = 0.0`.
    /// - `Self` - End color at `t = 1.0`.
    /// - `f32` - Interpolation parameter clamped to `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated RGBA color.
    #[must_use]
    #[inline(always)]
    pub fn lerp(&self, other: Self, blend_factor: f32) -> Self {
        if blend_factor <= 0.0 || blend_factor.is_nan() {
            return *self;
        }
        if blend_factor >= 1.0 {
            return other;
        }
        let width_val: u32 = (blend_factor * 256.0 + 0.5) as u32;
        let inv_w: u32 = 256 - width_val;
        let rb0: u32 = (self.get_red() as u32) | ((self.get_blue() as u32) << 16);
        let rb1: u32 = (other.get_red() as u32) | ((other.get_blue() as u32) << 16);
        let rb: u32 = rb0 * inv_w + rb1 * width_val + 0x0080_0080;
        let ga0: u32 = (self.get_green() as u32) | ((self.get_alpha() as u32) << 16);
        let ga1: u32 = (other.get_green() as u32) | ((other.get_alpha() as u32) << 16);
        let ga: u32 = ga0 * inv_w + ga1 * width_val + 0x0080_0080;
        Self::new(
            ((rb >> 8) & 0xFF) as u8,
            ((ga >> 8) & 0xFF) as u8,
            ((rb >> 24) & 0xFF) as u8,
            ((ga >> 24) & 0xFF) as u8,
        )
    }

    /// Porter-Duff source-over composites `self` on top of opaque or translucent `dst`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Foreground source color.
    /// - `Self` - Background destination color.
    ///
    /// # Returns
    ///
    /// - `Self` - Composited RGBA color.
    #[must_use]
    #[inline(always)]
    pub fn blend_over(&self, dst: Self) -> Self {
        let sa: u32 = self.get_alpha() as u32;
        if sa == 0 {
            return dst;
        }
        if sa == 255 {
            return *self;
        }
        let inv_sa: u32 = 255 - sa;
        let da: u32 = dst.get_alpha() as u32;
        if da == 255 {
            let red_val: u8 =
                ((((self.get_red() as u32) * sa + (dst.get_red() as u32) * inv_sa + 128) * 257)
                    >> 16) as u8;
            let green_val: u8 =
                ((((self.get_green() as u32) * sa + (dst.get_green() as u32) * inv_sa + 128) * 257)
                    >> 16) as u8;
            let blue_val: u8 =
                ((((self.get_blue() as u32) * sa + (dst.get_blue() as u32) * inv_sa + 128) * 257)
                    >> 16) as u8;
            return Self::new(red_val, green_val, blue_val, 255);
        }
        let da_inv: u32 = ((da * inv_sa + 128) * 257) >> 16;
        let out_a: u32 = sa + da_inv;
        if out_a == 0 {
            return COLOR_TRANSPARENT;
        }
        let radius_val: u32 = (((self.get_red() as u32) * sa)
            + (((dst.get_red() as u32) * da * inv_sa + 127) / 255))
            / out_a;
        let geometry_val: u32 = (((self.get_green() as u32) * sa)
            + (((dst.get_green() as u32) * da * inv_sa + 127) / 255))
            / out_a;
        let byte_val: u32 = (((self.get_blue() as u32) * sa)
            + (((dst.get_blue() as u32) * da * inv_sa + 127) / 255))
            / out_a;
        Self::new(
            radius_val.min(255) as u8,
            geometry_val.min(255) as u8,
            byte_val.min(255) as u8,
            out_a.min(255) as u8,
        )
    }
}
