use super::*;

/// Default centered radial gradient spanning the inscribed circle (`radius = 0.5`).
impl Default for RadialGradient {
    /// Creates a centered transparent `RadialGradient`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `RadialGradient`.
    #[inline(always)]
    fn default() -> Self {
        Self::new(0.5, 0.5, 0.5, Color::default(), Color::default())
    }
}

/// Default centered conic gradient starting at 12 o'clock (`0.0` degrees).
impl Default for ConicGradient {
    /// Creates a centered transparent `ConicGradient`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `ConicGradient`.
    #[inline(always)]
    fn default() -> Self {
        Self::new(0.5, 0.5, 0.0, Color::default(), Color::default())
    }
}

/// Default dash pattern (`6.0` px dash, `4.0` px gap, `0.0` px phase).
impl Default for StrokeDash {
    /// Creates a standard `6px / 4px` dashed pattern.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `StrokeDash`.
    #[inline(always)]
    fn default() -> Self {
        Self::new(6.0, 4.0, 0.0)
    }
}

/// Zero-allocation dash subdivision helpers for `StrokeDash`.
impl StrokeDash {
    /// Returns `true` when this dash specification defines finite positive dash lengths and non-negative gaps.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dash pattern to validate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when dash rendering is well-formed.
    #[must_use]
    #[inline(always)]
    pub fn is_valid(&self) -> bool {
        let d: f32 = self.get_dash_len();
        let g: f32 = self.get_gap_len();
        let p: f32 = self.get_phase();
        d.is_finite() && g.is_finite() && p.is_finite() && d > 0.0 && g >= 0.0
    }

    /// Subdivides the segment `(from, to)` into visible dash intervals without heap allocation and invokes `emit` per dash.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dash pattern specification.
    /// - `Point` - Segment start point.
    /// - `Point` - Segment end point.
    /// - `EmitFn` - Callback receiving `(dash_start, dash_end)` for each painted sub-segment.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of emitted dash sub-segments.
    pub fn emit_segments<EmitFn>(&self, from: Point, to: Point, mut emit: EmitFn) -> usize
    where
        EmitFn: FnMut(Point, Point),
    {
        let dx: f32 = to.get_x() - from.get_x();
        let dy: f32 = to.get_y() - from.get_y();
        let total_len: f32 = (dx * dx + dy * dy).sqrt();
        if !total_len.is_finite() || total_len <= 1e-4 {
            return 0;
        }
        let dash: f32 = self.get_dash_len();
        let gap: f32 = self.get_gap_len();
        if !self.is_valid() || gap <= 1e-4 {
            emit(from, to);
            return 1;
        }
        let period: f32 = dash + gap;
        let inv_len: f32 = 1.0 / total_len;
        let ux: f32 = dx * inv_len;
        let uy: f32 = dy * inv_len;
        let phase_mod: f32 = self.get_phase().rem_euclid(period);
        let mut cursor: f32 = -phase_mod;
        let mut count: usize = 0;
        while cursor < total_len && count < MAX_STROKE_DASH_SEGMENTS {
            let seg_start: f32 = cursor.max(0.0);
            let seg_end: f32 = (cursor + dash).min(total_len);
            if seg_end > seg_start + 1e-4 {
                let p0: Point =
                    Point::new(from.get_x() + ux * seg_start, from.get_y() + uy * seg_start);
                let p1: Point =
                    Point::new(from.get_x() + ux * seg_end, from.get_y() + uy * seg_end);
                emit(p0, p1);
                count = count.saturating_add(1);
            }
            cursor += period;
        }
        count
    }
}

/// Fast 256-entry pre-interpolated lookup and Bayer-dithered sampling for `GradientColorLut`.
impl GradientColorLut {
    /// Precomputes a stack-resident 256-entry RGBA8 lookup table linearly interpolating `start` to `end`.
    ///
    /// # Arguments
    ///
    /// - `Color` - Color stop at `t = 0.0`.
    /// - `Color` - Color stop at `t = 1.0`.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated 256-entry lookup table.
    #[must_use]
    pub fn from_two_stops(start: Color, end: Color) -> Self {
        let mut entries: [[u8; 4]; GRADIENT_LUT_LEN] = [[0; 4]; GRADIENT_LUT_LEN];
        let sr: f32 = start.get_red() as f32;
        let sg: f32 = start.get_green() as f32;
        let sb: f32 = start.get_blue() as f32;
        let sa: f32 = start.get_alpha() as f32;
        let dr: f32 = (end.get_red() as f32) - sr;
        let dg: f32 = (end.get_green() as f32) - sg;
        let db: f32 = (end.get_blue() as f32) - sb;
        let da: f32 = (end.get_alpha() as f32) - sa;
        let inv_max: f32 = 1.0 / ((GRADIENT_LUT_LEN - 1) as f32);
        for (idx, slot) in entries.iter_mut().enumerate() {
            let t: f32 = (idx as f32) * inv_max;
            *slot = [
                (sr + dr * t + 0.5).clamp(0.0, 255.0) as u8,
                (sg + dg * t + 0.5).clamp(0.0, 255.0) as u8,
                (sb + db * t + 0.5).clamp(0.0, 255.0) as u8,
                (sa + da * t + 0.5).clamp(0.0, 255.0) as u8,
            ];
        }
        Self {
            entries,
            fully_opaque: start.get_alpha() == 255 && end.get_alpha() == 255,
        }
    }

    /// Returns `true` when every entry in this lookup table has alpha `255`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lookup table to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when fully opaque.
    #[must_use]
    #[inline(always)]
    pub const fn is_fully_opaque(&self) -> bool {
        let Self { fully_opaque, .. } = *self;
        fully_opaque
    }

    /// Samples the nearest RGBA8 entry for normalized coordinate `t` clamped to `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Precomputed gradient LUT.
    /// - `f32` - Normalized gradient parameter in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Color` - Interpolated RGBA8 color.
    #[must_use]
    #[inline(always)]
    pub fn sample(&self, t: f32) -> Color {
        let Self { entries, .. } = self;
        let scaled: f32 = t.clamp(0.0, 1.0) * ((GRADIENT_LUT_LEN - 1) as f32);
        let idx: usize = ((scaled + 0.5) as usize).min(GRADIENT_LUT_LEN - 1);
        let rgba: [u8; 4] = entries[idx];
        Color::new(rgba[0], rgba[1], rgba[2], rgba[3])
    }

    /// Samples the lookup table with 4x4 Bayer ordered micro-dithering at physical pixel `(x, y)` to eliminate 8-bit color banding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Precomputed gradient LUT.
    /// - `f32` - Normalized gradient parameter in `[0.0, 1.0]`.
    /// - `u32` - Physical pixel X coordinate.
    /// - `u32` - Physical pixel Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Color` - Dithered RGBA8 color sample.
    #[must_use]
    #[inline(always)]
    pub fn sample_dithered(&self, t: f32, x: u32, y: u32) -> Color {
        let Self { entries, .. } = self;
        let bayer_idx: usize = (((y & 3) << 2) | (x & 3)) as usize;
        let max_idx: f32 = (GRADIENT_LUT_LEN - 1) as f32;
        let dithered: f32 =
            (t.clamp(0.0, 1.0) * max_idx + BAYER_4X4_OFFSET[bayer_idx] + 0.5).clamp(0.0, max_idx);
        let idx: usize = (dithered as usize).min(GRADIENT_LUT_LEN - 1);
        let rgba: [u8; 4] = entries[idx];
        Color::new(rgba[0], rgba[1], rgba[2], rgba[3])
    }
}

/// Identity default for `Transform2D`.
impl Default for Transform2D {
    /// Creates an identity 2D transform (`scale = 1.0`, `translate = 0.0`, `rotation = 0.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Identity `Transform2D`.
    #[inline(always)]
    fn default() -> Self {
        Self::new(0.0, 0.0, 1.0, 1.0, 0.0)
    }
}

/// Default paint properties (`opacity = 1.0`, transparent background).
impl Default for PaintStyle {
    /// Creates default transparent paint properties.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `PaintStyle`.
    #[inline(always)]
    fn default() -> Self {
        Self {
            background: None,
            gradient: None,
            border: Border::default(),
            radius: CornerRadius::default(),
            shadow: None,
            focus_ring: None,
            opacity: 1.0,
            transform: Transform2D::default(),
            cursor: CursorIcon::Default,
            pointer_events: PointerEvents::Auto,
            stop_scroll_propagation: false,
            stop_event_propagation: false,
            disable_auto_interactive_tint: false,
        }
    }
}

/// Exact fixed-point alpha scaling and visibility helpers for `Shadow`.
impl Shadow {
    /// Returns a copy of this shadow with its tint alpha scaled by `opacity` in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source drop shadow.
    /// - `f32` - Opacity multiplier clamped to `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Shadow with exact fixed-point scaled tint alpha.
    #[must_use]
    #[inline(always)]
    pub fn with_opacity(&self, opacity: f32) -> Self {
        if opacity >= 1.0 {
            return *self;
        }
        let Self {
            offset_x,
            offset_y,
            blur_radius,
            spread_radius,
            color,
        } = *self;
        Self {
            offset_x,
            offset_y,
            blur_radius,
            spread_radius,
            color: color.multiply_alpha(opacity),
        }
    }

    /// Returns a copy of this shadow with its tint alpha scaled by an 8-bit integer factor `0..=255`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source drop shadow.
    /// - `u8` - 8-bit integer alpha multiplier (`0` = transparent, `255` = unchanged).
    ///
    /// # Returns
    ///
    /// - `Self` - Shadow with exact fixed-point scaled tint alpha.
    #[must_use]
    #[inline(always)]
    pub const fn with_alpha_u8(&self, alpha_scale: u8) -> Self {
        let Self {
            offset_x,
            offset_y,
            blur_radius,
            spread_radius,
            color,
        } = *self;
        Self {
            offset_x,
            offset_y,
            blur_radius,
            spread_radius,
            color: color.multiply_alpha_u8(alpha_scale),
        }
    }

    /// Returns `true` when this shadow has non-zero alpha and non-zero visual extent.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Drop shadow to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the shadow contributes visible pixels.
    #[must_use]
    #[inline(always)]
    pub const fn is_visible(&self) -> bool {
        let Self {
            offset_x,
            offset_y,
            blur_radius,
            spread_radius,
            color,
        } = *self;
        let Color {
            alpha: alpha_val, ..
        } = color;
        if alpha_val == 0 {
            return false;
        }
        if blur_radius > 0.0 {
            return true;
        }
        if spread_radius > 0.0 {
            return true;
        }
        offset_x != 0.0 || offset_y != 0.0
    }
}

/// Inspection helpers for `Transform2D`.
impl Transform2D {
    /// Returns true when the transform is the exact identity transform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - True when translation and rotation are zero and scale is one.
    #[must_use]
    #[inline(always)]
    pub fn is_identity(&self) -> bool {
        self.get_translate_x() == 0.0
            && self.get_translate_y() == 0.0
            && self.get_scale_x() == 1.0
            && self.get_scale_y() == 1.0
            && self.get_rotation_rad() == 0.0
    }
}

/// Non-panicking optional field readers for `PaintStyle`.
impl PaintStyle {
    /// Returns the optional background color.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Paint style.
    ///
    /// # Returns
    ///
    /// - `Option<Color>` - Background color if set.
    #[must_use]
    #[inline(always)]
    pub fn background_color(&self) -> Option<Color> {
        let Self { background, .. } = *self;
        background
    }

    /// Returns the optional linear gradient fill.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Paint style.
    ///
    /// # Returns
    ///
    /// - `Option<LinearGradient>` - Linear gradient if set.
    #[must_use]
    #[inline(always)]
    pub fn background_gradient(&self) -> Option<LinearGradient> {
        let Self { gradient, .. } = *self;
        gradient
    }

    /// Returns the optional drop shadow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Paint style.
    ///
    /// # Returns
    ///
    /// - `Option<Shadow>` - Drop shadow if set.
    #[must_use]
    #[inline(always)]
    pub fn box_shadow(&self) -> Option<Shadow> {
        let Self { shadow, .. } = *self;
        shadow
    }

    /// Returns the optional focus ring stroke.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Paint style.
    ///
    /// # Returns
    ///
    /// - `Option<Border>` - Focus ring stroke if set.
    #[must_use]
    #[inline(always)]
    pub fn focus_ring_border(&self) -> Option<Border> {
        let Self { focus_ring, .. } = *self;
        focus_ring
    }
}
