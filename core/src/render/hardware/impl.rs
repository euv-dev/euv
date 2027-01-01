use super::*;

/// Shared geometric lowering constructors for `GpuQuadInstance` reused across Hardware, Direct-GPU, and Hybrid pipelines.
impl GpuQuadInstance {
    /// Lowers a `DrawCommand::FillRoundedRect` into a physical-pixel `GpuQuadInstance`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical destination rectangle.
    /// - `Color` - Fill color.
    /// - `CornerRadius` - Logical corner radii.
    /// - `Border` - Logical border descriptor.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    /// - `bool` - When `true`, rounds non-zero physical border widths to crisp integer pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated physical-pixel rounded-rect quad instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_rounded_rect(
        rect: Rect,
        color: Color,
        radius: CornerRadius,
        border: Border,
        clip: [f32; 4],
        scale: f32,
        round_border: bool,
    ) -> Self {
        let snapped: Rect = snap_physical_rect(rect, scale);
        let border_width: f32 = if border.get_width() > 0.0 {
            let scaled: f32 = border.get_width() * scale;
            if round_border {
                scaled.round().max(1.0)
            } else {
                scaled.max(1.0)
            }
        } else {
            0.0
        };
        Self {
            rect: [
                snapped.get_x(),
                snapped.get_y(),
                snapped.get_width(),
                snapped.get_height(),
            ],
            clip,
            color: color.to_f32_array(),
            secondary_color: border.get_color().to_f32_array(),
            radii: [
                radius.get_top_left() * scale,
                radius.get_top_right() * scale,
                radius.get_bottom_right() * scale,
                radius.get_bottom_left() * scale,
            ],
            stroke_or_blur: border_width,
            angle_rad: 0.0,
            kind: GpuPrimitiveKind::RoundedRect as u32,
            reserved: 0,
        }
    }

    /// Lowers a `DrawCommand::LinearGradientRect` into a physical-pixel `GpuQuadInstance`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical destination rectangle.
    /// - `LinearGradient` - Linear gradient endpoints and angle.
    /// - `CornerRadius` - Logical corner radii.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated physical-pixel linear-gradient quad instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_linear_gradient(
        rect: Rect,
        gradient: LinearGradient,
        radius: CornerRadius,
        clip: [f32; 4],
        scale: f32,
    ) -> Self {
        let snapped: Rect = snap_physical_rect(rect, scale);
        Self {
            rect: [
                snapped.get_x(),
                snapped.get_y(),
                snapped.get_width(),
                snapped.get_height(),
            ],
            clip,
            color: gradient.get_start_color().to_f32_array(),
            secondary_color: gradient.get_end_color().to_f32_array(),
            radii: [
                radius.get_top_left() * scale,
                radius.get_top_right() * scale,
                radius.get_bottom_right() * scale,
                radius.get_bottom_left() * scale,
            ],
            stroke_or_blur: 0.0,
            angle_rad: gradient.get_angle_deg().to_radians(),
            kind: GpuPrimitiveKind::Gradient as u32,
            reserved: 0,
        }
    }

    /// Lowers a `DrawCommand::BoxShadow` into a physical-pixel `GpuQuadInstance` matching the software Gaussian falloff envelope.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical caster rectangle.
    /// - `CornerRadius` - Logical caster corner radii.
    /// - `Shadow` - Shadow offset, blur, spread, and tint color.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    /// - `f32` - Maximum clamped physical blur radius.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated physical-pixel shadow quad instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_box_shadow(
        rect: Rect,
        radius: CornerRadius,
        shadow: Shadow,
        clip: [f32; 4],
        scale: f32,
        max_blur_px: f32,
    ) -> Self {
        let spread: f32 = shadow.get_spread_radius() * scale;
        let blur: f32 = (shadow.get_blur_radius().max(0.5) * scale).min(max_blur_px);
        let sigma: f32 = (blur * 0.5).max(0.75);
        let pad: f32 = (sigma * 3.0).ceil();
        let base_rect: Rect = snap_physical_rect(rect, scale);
        let caster_x: f32 = base_rect.get_x() + (shadow.get_offset_x() * scale).round() - spread;
        let caster_y: f32 = base_rect.get_y() + (shadow.get_offset_y() * scale).round() - spread;
        let caster_w: f32 = (base_rect.get_width() + spread * 2.0).max(1.0);
        let caster_h: f32 = (base_rect.get_height() + spread * 2.0).max(1.0);
        Self {
            rect: [
                caster_x - pad,
                caster_y - pad,
                caster_w + pad * 2.0,
                caster_h + pad * 2.0,
            ],
            clip,
            color: shadow.get_color().to_f32_array(),
            secondary_color: [0.0; 4],
            radii: [
                (radius.get_top_left() * scale + spread).max(0.0),
                (radius.get_top_right() * scale + spread).max(0.0),
                (radius.get_bottom_right() * scale + spread).max(0.0),
                (radius.get_bottom_left() * scale + spread).max(0.0),
            ],
            stroke_or_blur: sigma,
            angle_rad: pad,
            kind: GpuPrimitiveKind::Shadow as u32,
            reserved: 0,
        }
    }

    /// Lowers a `DrawCommand::Circle` into a physical-pixel `GpuQuadInstance`.
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical circle center.
    /// - `f32` - Logical circle radius.
    /// - `Color` - Fill color.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated physical-pixel circle quad instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_circle(
        center: Point,
        radius: f32,
        color: Color,
        clip: [f32; 4],
        scale: f32,
    ) -> Self {
        let rad_px: f32 = radius * scale;
        let extent: f32 = rad_px + 1.5;
        Self {
            rect: [
                center.get_x() * scale - extent,
                center.get_y() * scale - extent,
                extent * 2.0,
                extent * 2.0,
            ],
            clip,
            color: color.to_f32_array(),
            secondary_color: [0.0; 4],
            radii: [rad_px; 4],
            stroke_or_blur: rad_px,
            angle_rad: 0.0,
            kind: GpuPrimitiveKind::Circle as u32,
            reserved: 0,
        }
    }

    /// Lowers a `DrawCommand::Line` into a physical-pixel `GpuQuadInstance`.
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical start endpoint.
    /// - `Point` - Logical end endpoint.
    /// - `Color` - Stroke color.
    /// - `f32` - Logical stroke width.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated physical-pixel line quad instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_line(
        from: Point,
        to: Point,
        color: Color,
        width: f32,
        clip: [f32; 4],
        scale: f32,
    ) -> Self {
        let fx0: f32 = from.get_x() * scale;
        let fy0: f32 = from.get_y() * scale;
        let fx1: f32 = to.get_x() * scale;
        let fy1: f32 = to.get_y() * scale;
        let stroke_px: f32 = (width * scale).max(1.0);
        let pad: f32 = stroke_px * 0.5 + 1.5;
        let min_x: f32 = fx0.min(fx1) - pad;
        let min_y: f32 = fy0.min(fy1) - pad;
        let max_x: f32 = fx0.max(fx1) + pad;
        let max_y: f32 = fy0.max(fy1) + pad;
        Self {
            rect: [
                min_x,
                min_y,
                (max_x - min_x).max(2.0),
                (max_y - min_y).max(2.0),
            ],
            clip,
            color: color.to_f32_array(),
            secondary_color: [0.0; 4],
            radii: [fx0, fy0, fx1, fy1],
            stroke_or_blur: stroke_px,
            angle_rad: (fy1 - fy0).atan2(fx1 - fx0),
            kind: GpuPrimitiveKind::Line as u32,
            reserved: 0,
        }
    }

    /// Lowers a `DrawCommand::Triangle` into a physical-pixel `GpuQuadInstance`.
    ///
    /// # Arguments
    ///
    /// - `Point` - First logical vertex.
    /// - `Point` - Second logical vertex.
    /// - `Point` - Third logical vertex.
    /// - `Color` - Fill color.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated physical-pixel triangle quad instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_triangle(
        p0: Point,
        p1: Point,
        p2: Point,
        color: Color,
        clip: [f32; 4],
        scale: f32,
    ) -> Self {
        let min_x: f32 = p0.get_x().min(p1.get_x()).min(p2.get_x()) * scale - 1.5;
        let min_y: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y()) * scale - 1.5;
        let max_x: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x()) * scale + 1.5;
        let max_y: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y()) * scale + 1.5;
        Self {
            rect: [
                min_x,
                min_y,
                (max_x - min_x).max(2.0),
                (max_y - min_y).max(2.0),
            ],
            clip,
            color: color.to_f32_array(),
            secondary_color: [p0.get_x() * scale, p0.get_y() * scale, 0.0, 0.0],
            radii: [
                p1.get_x() * scale,
                p1.get_y() * scale,
                p2.get_x() * scale,
                p2.get_y() * scale,
            ],
            stroke_or_blur: 0.0,
            angle_rad: 0.0,
            kind: GpuPrimitiveKind::Triangle as u32,
            reserved: 3,
        }
    }
}

/// Packing, conversion, and compile-time ABI stride verification helpers for `GpuPrimitiveInstance`.
impl GpuPrimitiveInstance {
    /// Computes the exact physical-pixel caret rectangle `[x, y, w, h]` for a `DrawCommand::TextCaret`, preserving trailing ASCII spaces trimmed by wrapping.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full raw caret prefix text.
    /// - `Option<(&str, usize, f32)>` - Optional `(last_line_text, total_line_count, line_height_px)` from text layout.
    /// - `(Rect, Rect)` - Tuple `(text_rect, content_rect)` in logical pixels.
    /// - `TextStyle` - Typography style.
    /// - `(f32, f32, bool)` - Tuple `(caret_height, scale, multiline)`.
    /// - `Option<&mut GlyphAtlas>` - Optional glyph atlas for exact rasterized advance alignment.
    /// - `Option<&NativeSystemFont>` - Optional native system font provider.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Snapped physical caret quad `[x, y, w, h]`.
    #[must_use]
    pub(crate) fn compute_text_caret_quad(
        raw_text: &str,
        layout_tail: Option<(&str, usize, f32)>,
        rects: (Rect, Rect),
        style: TextStyle,
        caret_opts: (f32, f32, bool),
        atlas_opt: Option<&mut GlyphAtlas>,
        font_provider: Option<&NativeSystemFont>,
    ) -> [f32; 4] {
        let (text_rect, content_rect): (Rect, Rect) = rects;
        let (caret_height, scale, multiline): (f32, f32, bool) = caret_opts;
        let phys_font_px: f32 = (style.get_font_size() * scale).max(6.0);
        let letter_sp: f32 = style.get_letter_spacing() * scale;
        let (last_w_phys, line_idx, line_height_px): (f32, usize, f32) =
            if let Some((line_text, line_count, line_h)) = layout_tail {
                let use_native_metrics: bool =
                    font_provider.is_some_and(|fp: &NativeSystemFont| !fp.get_deterministic_only());
                let width_px: f32 = with_native_text_metrics(use_native_metrics, scale, || {
                    if let Some(atlas) = atlas_opt {
                        let mut acc: f32 = 0.0;
                        let mut byte_idx: usize = 0;
                        let total_len: usize = line_text.len();
                        let det_fallback: NativeSystemFont = NativeSystemFont::deterministic();
                        let active_provider: &dyn SystemFontProvider = match font_provider {
                            Some(fp) => fp,
                            None => &det_fallback,
                        };
                        while byte_idx < total_len {
                            let next_idx: usize = next_grapheme_boundary(line_text, byte_idx);
                            let cluster: &str = &line_text[byte_idx..next_idx];
                            byte_idx = next_idx;
                            if cluster == " " || cluster == "\t" {
                                let ws_ch: char = cluster.as_bytes()[0] as char;
                                acc += measure_effective_glyph_advance_phys(ws_ch, style, scale);
                                continue;
                            }
                            let Some(first_ch) = cluster.chars().next() else {
                                continue;
                            };
                            let is_single_scalar: bool = cluster.len() == first_ch.len_utf8();
                            if is_single_scalar
                                && is_zero_width_or_combining(first_ch)
                                && !is_emoji_modifier(first_ch)
                            {
                                continue;
                            }
                            let glyph: &RasterizedGlyph = if is_single_scalar {
                                let key: GlyphKey =
                                    GlyphKey::from_text_style(first_ch, phys_font_px, style);
                                match font_provider {
                                    Some(fp) => atlas.get_or_rasterize_with(key, fp),
                                    None => atlas.get_or_rasterize(key),
                                }
                            } else {
                                atlas.get_or_rasterize_cluster_with(
                                    cluster,
                                    phys_font_px,
                                    style,
                                    active_provider,
                                )
                            };
                            if glyph.advance_px() <= 0.0 && glyph.get_width() == 0 {
                                continue;
                            }
                            acc += glyph.advance_px().max(1.0) + letter_sp;
                        }
                        let raw_tail: &str = raw_text.rsplit('\n').next().unwrap_or(raw_text);
                        let raw_ws_count: usize = raw_tail
                            .chars()
                            .rev()
                            .take_while(|ch: &char| {
                                matches!(*ch, ' ' | '\t' | '\u{00A0}' | '\u{3000}')
                            })
                            .count();
                        let line_ws_count: usize = line_text
                            .chars()
                            .rev()
                            .take_while(|ch: &char| {
                                matches!(*ch, ' ' | '\t' | '\u{00A0}' | '\u{3000}')
                            })
                            .count();
                        let missing_ws: usize = raw_ws_count.saturating_sub(line_ws_count);
                        for ws_ch in raw_tail.chars().rev().take(missing_ws) {
                            acc += measure_effective_glyph_advance_phys(ws_ch, style, scale);
                        }
                        acc
                    } else {
                        DeterministicTextMeasurer
                            .measure_size(line_text, style, None)
                            .get_width()
                            * scale
                    }
                });
                (width_px, line_count.saturating_sub(1), line_h)
            } else {
                (
                    0.0,
                    0,
                    (style.get_font_size() * style.get_line_height()).max(1.0),
                )
            };
        let caret_w_phys: f32 = (1.5 * scale).round().max(1.0);
        let min_x_phys: f32 = (content_rect.get_x() * scale).round();
        let max_x_phys: f32 = (content_rect.right() * scale - caret_w_phys - 1.0).max(min_x_phys);
        let box_w_phys: f32 = text_rect.get_width().max(0.0) * scale;
        let align_x_phys: f32 = match style.get_align() {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((box_w_phys - last_w_phys) * 0.5).max(0.0),
            TextAlign::Right => (box_w_phys - last_w_phys).max(0.0),
        };
        let base_x_phys: f32 = (text_rect.get_x() * scale).round() + align_x_phys.round();
        let caret_x_phys: f32 = (base_x_phys + last_w_phys).min(max_x_phys).max(min_x_phys);
        let caret_y: f32 = if multiline {
            let min_y: f32 = content_rect.get_y();
            let max_y: f32 = (content_rect.bottom() - caret_height).max(min_y);
            (text_rect.get_y()
                + (line_idx as f32) * line_height_px
                + ((line_height_px - caret_height) * 0.5).max(0.0))
            .clamp(min_y, max_y)
        } else {
            content_rect.get_y() + ((content_rect.get_height() - caret_height) * 0.5).max(0.0)
        };
        [
            caret_x_phys.round(),
            (caret_y * scale).round(),
            caret_w_phys,
            (caret_height * scale).round().max(2.0),
        ]
    }
    /// Packs normalized `[r, g, b, a]` floating-point channels into little-endian RGBA8 `u32`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Normalized RGBA channels in `[0.0..=1.0]`.
    ///
    /// # Returns
    ///
    /// - `u32` - Packed RGBA8 color word (`R` in low byte, `A` in high byte).
    #[must_use]
    pub fn pack_rgba8_f32(rgba: [f32; 4]) -> u32 {
        let red_val: u32 = (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u32;
        let green_val: u32 = (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u32;
        let blue_val: u32 = (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u32;
        let alpha_val: u32 = (rgba[3].clamp(0.0, 1.0) * 255.0).round() as u32;
        red_val | (green_val << 8) | (blue_val << 16) | (alpha_val << 24)
    }

    /// Packs a `Color` into little-endian RGBA8 `u32`.
    ///
    /// # Arguments
    ///
    /// - `Color` - Source sRGB color with alpha.
    ///
    /// # Returns
    ///
    /// - `u32` - Packed RGBA8 color word.
    #[must_use]
    pub fn pack_color_rgba8(color: Color) -> u32 {
        (color.get_red() as u32)
            | ((color.get_green() as u32) << 8)
            | ((color.get_blue() as u32) << 16)
            | ((color.get_alpha() as u32) << 24)
    }

    /// Packs a non-negative physical pixel radius into Q12.4 unsigned fixed-point (`1/16` px).
    ///
    /// # Arguments
    ///
    /// - `f32` - Physical pixel measurement (`>= 0.0`).
    ///
    /// # Returns
    ///
    /// - `u16` - Q12.4 quantized fixed-point value.
    #[must_use]
    pub fn pack_u16_q4(value: f32) -> u16 {
        (value.clamp(0.0, 4095.9375) * 16.0).round() as u16
    }

    /// Returns the geometric corner-radius ceiling (half the shortest side) for a quad so oversized
    /// full-pill radii (e.g. `999.0` logical px at high DPR) encode losslessly within Q12.4 range.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Physical quad rectangle `[x, y, w, h]` (shadow quads include blur padding).
    /// - `u32` - Primitive kind discriminant (`2` = shadow).
    /// - `f32` - Shadow blur padding stored in the angle slot for shadow quads.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum meaningful corner radius in physical pixels.
    #[must_use]
    pub fn corner_radius_cap(rect: [f32; 4], kind: u32, shadow_pad: f32) -> f32 {
        let shortest: f32 = rect[2].min(rect[3]);
        let inner: f32 = if kind == GpuPrimitiveKind::Shadow as u32 {
            shortest - shadow_pad * 2.0
        } else {
            shortest
        };
        (inner * 0.5).max(0.0)
    }

    /// Converts a finite `f32` into IEEE-754 binary16 (`f16`) raw bit representation.
    ///
    /// # Arguments
    ///
    /// - `f32` - Single-precision floating-point value.
    ///
    /// # Returns
    ///
    /// - `u16` - IEEE-754 binary16 encoded bits.
    #[must_use]
    pub fn f32_to_f16_bits(value: f32) -> u16 {
        let bits: u32 = value.to_bits();
        let sign: u32 = (bits >> 16) & 0x8000;
        let exp: i32 = ((bits >> 23) & 0xFF) as i32 - 127 + 15;
        let frac: u32 = bits & 0x007F_FFFF;
        if exp <= 0 {
            if exp < -10 {
                return sign as u16;
            }
            let mant: u32 = (frac | 0x0080_0000) >> (1 - exp);
            return (sign | ((mant + 0x1000) >> 13)) as u16;
        }
        if exp >= 31 {
            return (sign | 0x7C00) as u16;
        }
        let rounded: u32 = frac + 0x1000;
        if (rounded & 0x0080_0000) != 0 {
            (sign | (((exp + 1) as u32) << 10)) as u16
        } else {
            (sign | ((exp as u32) << 10) | (rounded >> 13)) as u16
        }
    }

    /// Packs two `f32` values into an IEEE-754 `f16x2` `u32` matching GPU `unpack2x16float` / `half2`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Low-lane parameter (`stroke_or_blur`).
    /// - `f32` - High-lane parameter (`angle_or_pad`).
    ///
    /// # Returns
    ///
    /// - `u32` - Packed `f16x2` parameter word.
    #[must_use]
    pub fn pack_f16x2(lo: f32, hi: f32) -> u32 {
        (Self::f32_to_f16_bits(lo) as u32) | ((Self::f32_to_f16_bits(hi) as u32) << 16)
    }

    /// Converts IEEE-754 binary16 (`f16`) raw bits back into single-precision `f32`.
    ///
    /// # Arguments
    ///
    /// - `u16` - Raw binary16 bit pattern.
    ///
    /// # Returns
    ///
    /// - `f32` - Decoded finite single-precision value (`0.0` for NaN/Inf).
    #[must_use]
    pub fn f16_bits_to_f32(bits: u16) -> f32 {
        let sign: u32 = ((bits as u32) & 0x8000) << 16;
        let exp: u32 = ((bits as u32) >> 10) & 0x1F;
        let frac: u32 = (bits as u32) & 0x03FF;
        if exp == 0 {
            if frac == 0 {
                return f32::from_bits(sign);
            }
            let val: f32 = (frac as f32) * (1.0 / 16_777_216.0);
            return if sign != 0 { -val } else { val };
        }
        if exp == 31 {
            return 0.0;
        }
        let f32_exp: u32 = (exp + 112) << 23;
        let f32_frac: u32 = frac << 13;
        let sign_exp: u32 = sign | f32_exp;
        f32::from_bits(sign_exp | f32_frac)
    }

    /// Unpacks an IEEE-754 `f16x2` `u32` parameter word into `(lo, hi)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Packed `f16x2` parameter word.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Decoded `(low_lane, high_lane)` pair.
    #[must_use]
    pub fn unpack_f16x2(packed: u32) -> (f32, f32) {
        let lo_bits: u16 = (packed & 0xFFFF) as u16;
        let hi_bits: u16 = ((packed >> 16) & 0xFFFF) as u16;
        (
            Self::f16_bits_to_f32(lo_bits),
            Self::f16_bits_to_f32(hi_bits),
        )
    }

    /// Returns the decoded physical `BackdropBlur` radius in pixels stored in `extra_param`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - GPU primitive instance.
    ///
    /// # Returns
    ///
    /// - `f32` - Physical blur radius in pixels clamped to `[0.5..=96.0]`.
    #[must_use]
    pub fn backdrop_blur_radius_px(&self) -> f32 {
        let (raw_blur, _): (f32, f32) = Self::unpack_f16x2(self.get_extra_param());
        if raw_blur.is_finite() && raw_blur > 0.0 {
            raw_blur.clamp(0.5, 96.0)
        } else {
            10.0
        }
    }

    /// Computes the Dual-Kawase shader tap offset in texels derived from this primitive's physical blur radius.
    ///
    /// # Arguments
    ///
    /// - `&Self` - GPU primitive instance.
    ///
    /// # Returns
    ///
    /// - `f32` - Dual-Kawase blur tap offset clamped to `[0.5..=8.0]`.
    #[must_use]
    pub fn backdrop_blur_offset(&self) -> f32 {
        (self.backdrop_blur_radius_px() * 0.25).clamp(0.5, 8.0)
    }

    /// Computes normalized `[min_u, min_v, max_u, max_v]` clip UV bounds for Dual-Kawase blur sampling so kernel taps never bleed across `clip_rect`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - GPU primitive instance carrying top-down physical `clip_rect`.
    /// - `(f32, f32)` - Active render target dimensions `(width, height)` in physical pixels.
    /// - `[f32; 2]` - Optional tile origin offset `[tile_x, tile_y]` in physical pixels.
    /// - `bool` - `true` for OpenGL/WebGL bottom-up UV space; `false` for Metal/D3D11/WGSL top-down UV space.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Normalized `[min_u, min_v, max_u, max_v]` UV clamp bounds (`[0.0; 4]` when empty).
    #[must_use]
    pub fn backdrop_blur_clip_uv(
        &self,
        target_dims: (f32, f32),
        tile_origin: [f32; 2],
        flip_y_gl: bool,
    ) -> [f32; 4] {
        let vw: f32 = target_dims.0.max(1.0);
        let vh: f32 = target_dims.1.max(1.0);
        let clip: [f32; 4] = self.get_clip_rect();
        let lx0: f32 = (clip[0] - tile_origin[0]).clamp(0.0, vw);
        let lx1: f32 = (clip[2] - tile_origin[0]).clamp(lx0, vw);
        let ly0: f32 = (clip[1] - tile_origin[1]).clamp(0.0, vh);
        let ly1: f32 = (clip[3] - tile_origin[1]).clamp(ly0, vh);
        if lx1 <= lx0 || ly1 <= ly0 {
            return [0.0; 4];
        }
        let u0: f32 = lx0 / vw;
        let u1: f32 = lx1 / vw;
        if flip_y_gl {
            let v_bot: f32 = (1.0 - ly1 / vh).clamp(0.0, 1.0);
            let v_top: f32 = (1.0 - ly0 / vh).clamp(v_bot, 1.0);
            [u0, v_bot, u1, v_top]
        } else {
            let v0: f32 = (ly0 / vh).clamp(0.0, 1.0);
            let v1: f32 = (ly1 / vh).clamp(v0, 1.0);
            [u0, v0, u1, v1]
        }
    }

    /// Encodes `PrimKind`, `clip_mask_or_sub`, `tex_slot`, and `layer_id` into `kind_flags`.
    ///
    /// # Arguments
    ///
    /// - `PrimKind` - Unified 8-variant primitive discriminant (`bits[0..4]`).
    /// - `u16` - Clip-mask identifier or `VectorSubKind` (`bits[4..16]`).
    /// - `u8` - Bound texture slot index (`bits[16..24]`).
    /// - `u8` - Owning retained layer identifier (`bits[24..32]`).
    ///
    /// # Returns
    ///
    /// - `u32` - Packed `kind_flags` bitfield.
    #[must_use]
    pub const fn pack_kind_flags(
        kind: PrimKind,
        clip_mask_or_sub: u16,
        tex_slot: u8,
        layer_id: u8,
    ) -> u32 {
        ((kind as u32) & 0xF)
            | (((clip_mask_or_sub as u32) & 0xFFF) << 4)
            | ((tex_slot as u32) << 16)
            | ((layer_id as u32) << 24)
    }

    /// Decodes the `PrimKind` variant stored in `kind_flags` bits `[0..4]`.
    ///
    /// # Returns
    ///
    /// - `PrimKind` - Decoded primitive variant.
    #[must_use]
    pub fn prim_kind(&self) -> PrimKind {
        match self.get_kind_flags() & 0xF {
            1 => PrimKind::LinearGradientRect,
            2 => PrimKind::Shadow,
            3 => PrimKind::GlyphAlpha8,
            4 => PrimKind::GlyphColorRgba8,
            5 => PrimKind::ImageTexture,
            6 => PrimKind::VectorShape,
            7 => PrimKind::ExternalGpuSurface,
            8 => PrimKind::BackdropBlur,
            _ => PrimKind::RoundedRect,
        }
    }

    /// Returns the `clip_mask_id` / `VectorSubKind` stored in `kind_flags` bits `[4..16]`.
    ///
    /// # Returns
    ///
    /// - `u16` - Encoded clip-mask ID or vector sub-kind.
    #[must_use]
    pub fn clip_or_sub_kind(&self) -> u16 {
        ((self.get_kind_flags() >> 4) & 0xFFF) as u16
    }

    /// Encodes a physical rounded-clip corner radius (`0.0..=500.0 px`) into 6 bits matching all 4 uber-shaders.
    ///
    /// # Arguments
    ///
    /// - `f32` - Physical rounded-clip radius in pixels.
    ///
    /// # Returns
    ///
    /// - `u16` - Quantized 6-bit value in `0..=63`.
    #[must_use]
    pub fn encode_clip_radius_6bit(radius_px: f32) -> u16 {
        let clamped: f32 = radius_px.clamp(0.0, 500.0);
        if clamped <= 15.5 {
            (clamped * 2.0).round().clamp(0.0, 31.0) as u16
        } else if clamped <= 76.0 {
            32_u16 + (((clamped - 16.0) / 4.0).round().clamp(0.0, 15.0) as u16)
        } else {
            48_u16 + (((clamped - 80.0) / 28.0).round().clamp(0.0, 15.0) as u16)
        }
    }

    /// Decodes a 6-bit rounded-clip radius code back to physical pixels matching all 4 uber-shaders.
    ///
    /// # Arguments
    ///
    /// - `u16` - Quantized 6-bit radius code in `0..=63`.
    ///
    /// # Returns
    ///
    /// - `f32` - Decoded physical rounded-clip radius in pixels.
    #[must_use]
    pub fn decode_clip_radius_6bit(encoded: u16) -> f32 {
        let masked: u16 = encoded & 0x3F;
        if masked <= 31 {
            (masked as f32) * 0.5
        } else if masked <= 47 {
            16.0 + ((masked - 32) as f32) * 4.0
        } else {
            80.0 + ((masked - 48) as f32) * 28.0
        }
    }

    /// Encodes a 10-bit per-corner rounded-clip descriptor (`bits[0..4]` = active `TL/TR/BR/BL` corner mask, `bits[4..10]` = extended 6-bit physical radius up to `500px`) across nested rectangular and rounded clips.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Parent active physical scissor rectangle.
    /// - `u16` - Parent encoded 10-bit rounded-clip descriptor.
    /// - `Rect` - Intersected child physical scissor rectangle.
    /// - `Rect` - Newly pushed physical clip rectangle.
    /// - `Option<CornerRadius>` - Newly pushed physical corner radii (`None` for rectangular `PushClip`).
    ///
    /// # Returns
    ///
    /// - `u16` - Encoded 10-bit rounded-clip descriptor (`0` when no rounded corner touches `next_scissor`).
    #[must_use]
    pub fn encode_rounded_clip_bits(
        parent_scissor: Rect,
        parent_bits: u16,
        next_scissor: Rect,
        pushed_rect: Rect,
        pushed_radius_phys: Option<CornerRadius>,
    ) -> u16 {
        if next_scissor.get_width() <= 0.0 || next_scissor.get_height() <= 0.0 {
            return 0;
        }
        let parent_mask: u16 = parent_bits & 0xF;
        let parent_q_rad: u16 = (parent_bits >> 4) & 0x3F;
        let mut mask: u16 = 0;
        if parent_mask != 0 && parent_q_rad > 0 {
            let same_left: bool = (next_scissor.get_x() - parent_scissor.get_x()).abs() <= 0.5;
            let same_top: bool = (next_scissor.get_y() - parent_scissor.get_y()).abs() <= 0.5;
            let same_right: bool = (next_scissor.right() - parent_scissor.right()).abs() <= 0.5;
            let same_bottom: bool = (next_scissor.bottom() - parent_scissor.bottom()).abs() <= 0.5;
            if (parent_mask & 1) != 0 && same_left && same_top {
                mask |= 1;
            }
            if (parent_mask & 2) != 0 && same_right && same_top {
                mask |= 2;
            }
            if (parent_mask & 4) != 0 && same_right && same_bottom {
                mask |= 4;
            }
            if (parent_mask & 8) != 0 && same_left && same_bottom {
                mask |= 8;
            }
        }
        let mut q_rad: u16 = if mask != 0 { parent_q_rad } else { 0 };
        if let Some(rad) = pushed_radius_phys {
            let cap_r: f32 = (pushed_rect.get_width() * 0.5)
                .min(pushed_rect.get_height() * 0.5)
                .max(0.0);
            let r_tl: f32 = rad.get_top_left().min(cap_r);
            let r_tr: f32 = rad.get_top_right().min(cap_r);
            let r_br: f32 = rad.get_bottom_right().min(cap_r);
            let r_bl: f32 = rad.get_bottom_left().min(cap_r);
            let max_pushed_r: f32 = r_tl.max(r_tr).max(r_br).max(r_bl);
            let pushed_q_rad: u16 = Self::encode_clip_radius_6bit(max_pushed_r);
            if pushed_q_rad > 0 {
                let touch_left: bool = (next_scissor.get_x() - pushed_rect.get_x()).abs() <= 0.5;
                let touch_top: bool = (next_scissor.get_y() - pushed_rect.get_y()).abs() <= 0.5;
                let touch_right: bool = (next_scissor.right() - pushed_rect.right()).abs() <= 0.5;
                let touch_bottom: bool =
                    (next_scissor.bottom() - pushed_rect.bottom()).abs() <= 0.5;
                let mut pushed_mask: u16 = 0;
                if r_tl > 0.25 && touch_left && touch_top {
                    pushed_mask |= 1;
                }
                if r_tr > 0.25 && touch_right && touch_top {
                    pushed_mask |= 2;
                }
                if r_br > 0.25 && touch_right && touch_bottom {
                    pushed_mask |= 4;
                }
                if r_bl > 0.25 && touch_left && touch_bottom {
                    pushed_mask |= 8;
                }
                if pushed_mask != 0 {
                    mask |= pushed_mask;
                    q_rad = q_rad.max(pushed_q_rad);
                }
            }
        }
        if mask == 0 || q_rad == 0 {
            0
        } else {
            (mask & 0xF) | ((q_rad & 0x3F) << 4)
        }
    }

    /// Attaches a 10-bit rounded-clip descriptor into `kind_flags` bits `[6..16]`, preserving `PrimKind` (`bits[0..4]`) and `VectorSubKind` (`bits[4..6]`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source primitive instance.
    /// - `u16` - Encoded 10-bit rounded-clip descriptor.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated primitive instance.
    #[inline(always)]
    #[must_use]
    pub fn with_rounded_clip_bits(mut self, rounded_clip_bits: u16) -> Self {
        if rounded_clip_bits != 0 {
            let current_flags: u32 = self.get_kind_flags();
            let next_flags: u32 =
                (current_flags & !(0x3FF_u32 << 6)) | (((rounded_clip_bits as u32) & 0x3FF) << 6);
            let _: &mut Self = self.set_kind_flags(next_flags);
        }
        self
    }

    /// Returns the texture slot index stored in `kind_flags` bits `[16..24]`.
    ///
    /// # Returns
    ///
    /// - `u8` - Bound texture slot.
    #[must_use]
    pub fn texture_slot(&self) -> u8 {
        ((self.get_kind_flags() >> 16) & 0xFF) as u8
    }

    /// Returns the retained layer identifier stored in `kind_flags` bits `[24..32]`.
    ///
    /// # Returns
    ///
    /// - `u8` - Owning layer identifier.
    #[must_use]
    pub fn layer_id(&self) -> u8 {
        ((self.get_kind_flags() >> 24) & 0xFF) as u8
    }

    /// Compiles a 64-byte `GpuPrimitiveInstance` from a legacy 96-byte `GpuQuadInstance`.
    ///
    /// # Arguments
    ///
    /// - `&GpuQuadInstance` - Source quad descriptor.
    /// - `u8` - Active texture slot index.
    /// - `u8` - Active retained layer identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Tightly packed 64-byte GPU primitive instance.
    #[must_use]
    pub fn from_quad_instance(quad: &GpuQuadInstance, tex_slot: u8, layer_id: u8) -> Self {
        const {
            assert!(size_of::<GpuPrimitiveInstance>() == GPU_PRIMITIVE_INSTANCE_BYTES);
        }
        let rect: [f32; 4] = quad.get_rect();
        let clip_rect: [f32; 4] = quad.get_clip();
        let color_rgba: u32 = Self::pack_rgba8_f32(quad.get_color());
        let mut aux_color_rgba: u32 = Self::pack_rgba8_f32(quad.get_secondary_color());
        let mut uv_rect: [u16; 4] = [0, 0, u16::MAX, u16::MAX];
        let src_radii: [f32; 4] = quad.get_radii();
        let radius_cap: f32 = Self::corner_radius_cap(rect, quad.get_kind(), quad.get_angle_rad());
        let mut radii_border: [u16; 4] = [
            Self::pack_u16_q4(src_radii[0].min(radius_cap)),
            Self::pack_u16_q4(src_radii[1].min(radius_cap)),
            Self::pack_u16_q4(src_radii[2].min(radius_cap)),
            Self::pack_u16_q4(src_radii[3].min(radius_cap)),
        ];
        let (prim_kind, sub_kind): (PrimKind, u16) = match quad.get_kind() {
            1 => (PrimKind::LinearGradientRect, 0),
            2 => (PrimKind::Shadow, 0),
            3 => {
                let is_color_glyph: bool = (quad.get_reserved() & 0x8000_0000) != 0;
                if is_color_glyph {
                    (PrimKind::GlyphColorRgba8, 0)
                } else {
                    (PrimKind::GlyphAlpha8, 0)
                }
            }
            4 => (PrimKind::ImageTexture, 0),
            5 => (PrimKind::VectorShape, VectorSubKind::Circle as u16),
            6 => {
                let inv_w: f32 = 1.0 / rect[2].max(1.0);
                let inv_h: f32 = 1.0 / rect[3].max(1.0);
                let red_val: [f32; 4] = quad.get_radii();
                uv_rect = [
                    (((red_val[0] - rect[0]) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16,
                    (((red_val[1] - rect[1]) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16,
                    (((red_val[2] - rect[0]) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16,
                    (((red_val[3] - rect[1]) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16,
                ];
                radii_border = [0; 4];
                (PrimKind::VectorShape, VectorSubKind::Line as u16)
            }
            7 => {
                let inv_w: f32 = 1.0 / rect[2].max(1.0);
                let inv_h: f32 = 1.0 / rect[3].max(1.0);
                let p0: [f32; 4] = quad.get_secondary_color();
                let radius_val: [f32; 4] = quad.get_radii();
                let p0_nx: f32 = ((p0[0] - rect[0]) * inv_w).clamp(0.0, 1.0);
                let p0_ny: f32 = ((p0[1] - rect[1]) * inv_h).clamp(0.0, 1.0);
                aux_color_rgba = Self::pack_rgba8_f32([p0_nx, p0_ny, 0.0, 1.0]);
                uv_rect = [
                    (((radius_val[0] - rect[0]) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16,
                    (((radius_val[1] - rect[1]) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16,
                    (((radius_val[2] - rect[0]) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16,
                    (((radius_val[3] - rect[1]) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16,
                ];
                radii_border = [
                    (p0_nx * 65535.0).round() as u16,
                    (p0_ny * 65535.0).round() as u16,
                    0,
                    0,
                ];
                (PrimKind::VectorShape, VectorSubKind::Triangle as u16)
            }
            8 => (PrimKind::BackdropBlur, 0),
            9 => (PrimKind::ExternalGpuSurface, 0),
            _ => (PrimKind::RoundedRect, 0),
        };
        let kind_flags: u32 = Self::pack_kind_flags(prim_kind, sub_kind, tex_slot, layer_id);
        let extra_param: u32 = Self::pack_f16x2(quad.get_stroke_or_blur(), quad.get_angle_rad());
        Self {
            rect,
            clip_rect,
            color_rgba,
            aux_color_rgba,
            uv_rect,
            radii_border,
            kind_flags,
            extra_param,
        }
    }

    /// Directly compiles a 64-byte `PrimKind::RoundedRect` instance without intermediate `GpuQuadInstance` float color expansion.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical destination rectangle.
    /// - `Color` - Fill color.
    /// - `CornerRadius` - Logical corner radii.
    /// - `Border` - Logical border descriptor.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    /// - `u8` - Active retained layer identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Tightly packed 64-byte rounded rectangle primitive instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_rounded_rect_direct(
        rect: Rect,
        color: Color,
        radius: CornerRadius,
        border: Border,
        clip_rect: [f32; 4],
        scale: f32,
        layer_id: u8,
    ) -> Self {
        let snapped: Rect = snap_physical_rect(rect, scale);
        let rect_arr: [f32; 4] = [
            snapped.get_x(),
            snapped.get_y(),
            snapped.get_width(),
            snapped.get_height(),
        ];
        let border_width: f32 = if border.get_width() > 0.0 {
            (border.get_width() * scale).max(1.0)
        } else {
            0.0
        };
        let radius_cap: f32 = (rect_arr[2] * 0.5).min(rect_arr[3] * 0.5).max(0.0);
        Self {
            rect: rect_arr,
            clip_rect,
            color_rgba: Self::pack_color_rgba8(color),
            aux_color_rgba: Self::pack_color_rgba8(border.get_color()),
            uv_rect: [0, 0, u16::MAX, u16::MAX],
            radii_border: [
                Self::pack_u16_q4((radius.get_top_left() * scale).min(radius_cap)),
                Self::pack_u16_q4((radius.get_top_right() * scale).min(radius_cap)),
                Self::pack_u16_q4((radius.get_bottom_right() * scale).min(radius_cap)),
                Self::pack_u16_q4((radius.get_bottom_left() * scale).min(radius_cap)),
            ],
            kind_flags: Self::pack_kind_flags(PrimKind::RoundedRect, 0, 0, layer_id),
            extra_param: Self::pack_f16x2(border_width, 0.0),
        }
    }

    /// Directly compiles a 64-byte `PrimKind::LinearGradientRect` instance without intermediate `GpuQuadInstance` float conversion.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical destination rectangle.
    /// - `LinearGradient` - Gradient angle and endpoint colors.
    /// - `CornerRadius` - Logical corner radii.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    /// - `u8` - Active retained layer identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Tightly packed 64-byte linear gradient primitive instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_linear_gradient_direct(
        rect: Rect,
        gradient: LinearGradient,
        radius: CornerRadius,
        clip_rect: [f32; 4],
        scale: f32,
        layer_id: u8,
    ) -> Self {
        let snapped: Rect = snap_physical_rect(rect, scale);
        let rect_arr: [f32; 4] = [
            snapped.get_x(),
            snapped.get_y(),
            snapped.get_width(),
            snapped.get_height(),
        ];
        let radius_cap: f32 = (rect_arr[2] * 0.5).min(rect_arr[3] * 0.5).max(0.0);
        Self {
            rect: rect_arr,
            clip_rect,
            color_rgba: Self::pack_color_rgba8(gradient.get_start_color()),
            aux_color_rgba: Self::pack_color_rgba8(gradient.get_end_color()),
            uv_rect: [0, 0, u16::MAX, u16::MAX],
            radii_border: [
                Self::pack_u16_q4((radius.get_top_left() * scale).min(radius_cap)),
                Self::pack_u16_q4((radius.get_top_right() * scale).min(radius_cap)),
                Self::pack_u16_q4((radius.get_bottom_right() * scale).min(radius_cap)),
                Self::pack_u16_q4((radius.get_bottom_left() * scale).min(radius_cap)),
            ],
            kind_flags: Self::pack_kind_flags(PrimKind::LinearGradientRect, 0, 0, layer_id),
            extra_param: Self::pack_f16x2(0.0, gradient.get_angle_deg().to_radians()),
        }
    }

    /// Directly compiles a 64-byte `PrimKind::Shadow` instance matching the Gaussian falloff envelope without intermediate `GpuQuadInstance` packing.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical caster rectangle.
    /// - `CornerRadius` - Logical caster corner radii.
    /// - `Shadow` - Shadow offset, blur, spread, and tint color.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    /// - `f32` - Maximum clamped physical blur radius.
    /// - `u8` - Active retained layer identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Tightly packed 64-byte shadow primitive instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_box_shadow_direct(
        rect: Rect,
        radius: CornerRadius,
        shadow: Shadow,
        clip_rect: [f32; 4],
        scale: f32,
        max_blur_px: f32,
        layer_id: u8,
    ) -> Self {
        let spread: f32 = shadow.get_spread_radius() * scale;
        let blur: f32 = (shadow.get_blur_radius().max(0.5) * scale).min(max_blur_px);
        let sigma: f32 = (blur * 0.5).max(0.75);
        let pad: f32 = (sigma * 3.0).ceil();
        let base_rect: Rect = snap_physical_rect(rect, scale);
        let caster_x: f32 = base_rect.get_x() + (shadow.get_offset_x() * scale).round() - spread;
        let caster_y: f32 = base_rect.get_y() + (shadow.get_offset_y() * scale).round() - spread;
        let caster_w: f32 = (base_rect.get_width() + spread * 2.0).max(1.0);
        let caster_h: f32 = (base_rect.get_height() + spread * 2.0).max(1.0);
        let rect_arr: [f32; 4] = [
            caster_x - pad,
            caster_y - pad,
            caster_w + pad * 2.0,
            caster_h + pad * 2.0,
        ];
        let radius_cap: f32 = (caster_w * 0.5).min(caster_h * 0.5).max(0.0);
        Self {
            rect: rect_arr,
            clip_rect,
            color_rgba: Self::pack_color_rgba8(shadow.get_color()),
            aux_color_rgba: 0,
            uv_rect: [0, 0, u16::MAX, u16::MAX],
            radii_border: [
                Self::pack_u16_q4(
                    (radius.get_top_left() * scale + spread)
                        .max(0.0)
                        .min(radius_cap),
                ),
                Self::pack_u16_q4(
                    (radius.get_top_right() * scale + spread)
                        .max(0.0)
                        .min(radius_cap),
                ),
                Self::pack_u16_q4(
                    (radius.get_bottom_right() * scale + spread)
                        .max(0.0)
                        .min(radius_cap),
                ),
                Self::pack_u16_q4(
                    (radius.get_bottom_left() * scale + spread)
                        .max(0.0)
                        .min(radius_cap),
                ),
            ],
            kind_flags: Self::pack_kind_flags(PrimKind::Shadow, 0, 0, layer_id),
            extra_param: Self::pack_f16x2(sigma, pad),
        }
    }

    /// Directly compiles a 64-byte `VectorSubKind::Circle` instance without intermediate `GpuQuadInstance` packing.
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical circle center.
    /// - `f32` - Logical circle radius.
    /// - `Color` - Fill color.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    /// - `u8` - Active retained layer identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Tightly packed 64-byte circle primitive instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_circle_direct(
        center: Point,
        radius: f32,
        color: Color,
        clip_rect: [f32; 4],
        scale: f32,
        layer_id: u8,
    ) -> Self {
        let rad_px: f32 = radius * scale;
        let extent: f32 = rad_px + 1.5;
        let rect_arr: [f32; 4] = [
            center.get_x() * scale - extent,
            center.get_y() * scale - extent,
            extent * 2.0,
            extent * 2.0,
        ];
        let packed_r: u16 = Self::pack_u16_q4(rad_px.min(extent));
        Self {
            rect: rect_arr,
            clip_rect,
            color_rgba: Self::pack_color_rgba8(color),
            aux_color_rgba: 0,
            uv_rect: [0, 0, u16::MAX, u16::MAX],
            radii_border: [packed_r; 4],
            kind_flags: Self::pack_kind_flags(
                PrimKind::VectorShape,
                VectorSubKind::Circle as u16,
                0,
                layer_id,
            ),
            extra_param: Self::pack_f16x2(rad_px, 0.0),
        }
    }

    /// Directly compiles a 64-byte `VectorSubKind::Line` instance without intermediate `GpuQuadInstance` packing.
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical start endpoint.
    /// - `Point` - Logical end endpoint.
    /// - `Color` - Stroke color.
    /// - `f32` - Logical stroke width.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    /// - `u8` - Active retained layer identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Tightly packed 64-byte line primitive instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_line_direct(
        from: Point,
        to: Point,
        color: Color,
        width: f32,
        clip_rect: [f32; 4],
        scale: f32,
        layer_id: u8,
    ) -> Self {
        let fx0: f32 = from.get_x() * scale;
        let fy0: f32 = from.get_y() * scale;
        let fx1: f32 = to.get_x() * scale;
        let fy1: f32 = to.get_y() * scale;
        let stroke_px: f32 = (width * scale).max(1.0);
        let pad: f32 = stroke_px * 0.5 + 1.5;
        let min_x: f32 = fx0.min(fx1) - pad;
        let min_y: f32 = fy0.min(fy1) - pad;
        let max_x: f32 = fx0.max(fx1) + pad;
        let max_y: f32 = fy0.max(fy1) + pad;
        let w_px: f32 = (max_x - min_x).max(2.0);
        let h_px: f32 = (max_y - min_y).max(2.0);
        let inv_w: f32 = 1.0 / w_px;
        let inv_h: f32 = 1.0 / h_px;
        Self {
            rect: [min_x, min_y, w_px, h_px],
            clip_rect,
            color_rgba: Self::pack_color_rgba8(color),
            aux_color_rgba: 0,
            uv_rect: [
                (((fx0 - min_x) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16,
                (((fy0 - min_y) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16,
                (((fx1 - min_x) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16,
                (((fy1 - min_y) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16,
            ],
            radii_border: [0; 4],
            kind_flags: Self::pack_kind_flags(
                PrimKind::VectorShape,
                VectorSubKind::Line as u16,
                0,
                layer_id,
            ),
            extra_param: Self::pack_f16x2(stroke_px, (fy1 - fy0).atan2(fx1 - fx0)),
        }
    }

    /// Directly compiles a 64-byte `VectorSubKind::Triangle` instance without intermediate `GpuQuadInstance` packing.
    ///
    /// # Arguments
    ///
    /// - `Point` - First logical vertex.
    /// - `Point` - Second logical vertex.
    /// - `Point` - Third logical vertex.
    /// - `Color` - Fill color.
    /// - `[f32; 4]` - Active physical scissor rectangle `[x0, y0, x1, y1]`.
    /// - `f32` - Active DPI scale factor.
    /// - `u8` - Active retained layer identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Tightly packed 64-byte triangle primitive instance.
    #[inline]
    #[must_use]
    pub(crate) fn from_triangle_direct(
        p0: Point,
        p1: Point,
        p2: Point,
        color: Color,
        clip_rect: [f32; 4],
        scale: f32,
        layer_id: u8,
    ) -> Self {
        let p0x: f32 = p0.get_x() * scale;
        let p0y: f32 = p0.get_y() * scale;
        let p1x: f32 = p1.get_x() * scale;
        let p1y: f32 = p1.get_y() * scale;
        let p2x: f32 = p2.get_x() * scale;
        let p2y: f32 = p2.get_y() * scale;
        let min_x: f32 = p0x.min(p1x).min(p2x) - 1.5;
        let min_y: f32 = p0y.min(p1y).min(p2y) - 1.5;
        let max_x: f32 = p0x.max(p1x).max(p2x) + 1.5;
        let max_y: f32 = p0y.max(p1y).max(p2y) + 1.5;
        let w_px: f32 = (max_x - min_x).max(2.0);
        let h_px: f32 = (max_y - min_y).max(2.0);
        let inv_w: f32 = 1.0 / w_px;
        let inv_h: f32 = 1.0 / h_px;
        let p0_nx: f32 = ((p0x - min_x) * inv_w).clamp(0.0, 1.0);
        let p0_ny: f32 = ((p0y - min_y) * inv_h).clamp(0.0, 1.0);
        Self {
            rect: [min_x, min_y, w_px, h_px],
            clip_rect,
            color_rgba: Self::pack_color_rgba8(color),
            aux_color_rgba: Self::pack_rgba8_f32([p0_nx, p0_ny, 0.0, 1.0]),
            uv_rect: [
                (((p1x - min_x) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16,
                (((p1y - min_y) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16,
                (((p2x - min_x) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16,
                (((p2y - min_y) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16,
            ],
            radii_border: [
                (p0_nx * 65535.0).round() as u16,
                (p0_ny * 65535.0).round() as u16,
                0,
                0,
            ],
            kind_flags: Self::pack_kind_flags(
                PrimKind::VectorShape,
                VectorSubKind::Triangle as u16,
                0,
                layer_id,
            ),
            extra_param: 0,
        }
    }

    /// Constructs a 64-byte `PrimKind::ExternalGpuSurface` instance for shared-device 3D game or video textures.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Destination physical bounds.
    /// - `Rect` - Active physical scissor clip rectangle.
    /// - `[f32; 4]` - Per-corner physical clip radii `[tl, tr, br, bl]`.
    /// - `[u16; 4]` - Normalized texture UV rectangle `[u0, v0, u1, v1]`.
    /// - `u8` - External GPU texture slot.
    /// - `u8` - Retained layer identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Packed 64-byte external GPU surface primitive instance.
    #[must_use]
    pub fn external_surface(
        bounds: Rect,
        clip: Rect,
        radii: [f32; 4],
        uv_rect: [u16; 4],
        tex_slot: u8,
        layer_id: u8,
    ) -> Self {
        Self {
            rect: [
                bounds.get_x(),
                bounds.get_y(),
                bounds.get_width(),
                bounds.get_height(),
            ],
            clip_rect: [clip.get_x(), clip.get_y(), clip.right(), clip.bottom()],
            color_rgba: 0xFFFF_FFFF,
            aux_color_rgba: 0,
            uv_rect,
            radii_border: [
                Self::pack_u16_q4(radii[0]),
                Self::pack_u16_q4(radii[1]),
                Self::pack_u16_q4(radii[2]),
                Self::pack_u16_q4(radii[3]),
            ],
            kind_flags: Self::pack_kind_flags(PrimKind::ExternalGpuSurface, 0, tex_slot, layer_id),
            extra_param: 0,
        }
    }
}

/// Construction helper for `GpuLayerUniform`.
impl GpuLayerUniform {
    /// Creates a 16-byte layer uniform carrying physical viewport dimensions and scroll translation.
    ///
    /// # Arguments
    ///
    /// - `f32` - Physical viewport width in pixels.
    /// - `f32` - Physical viewport height in pixels.
    /// - `[f32; 2]` - Retained layer scroll offset `[scroll_x, scroll_y]` in physical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Packed 16-byte GPU layer uniform.
    #[must_use]
    pub fn new(viewport_w: f32, viewport_h: f32, scroll_offset: [f32; 2]) -> Self {
        const {
            assert!(size_of::<GpuLayerUniform>() == GPU_LAYER_UNIFORM_BYTES);
        }
        Self {
            viewport_size: [viewport_w.max(1.0), viewport_h.max(1.0)],
            scroll_offset,
        }
    }
}

/// `GpuDriver` implementation for `RecordingGpuDriver`.
impl GpuDriver for RecordingGpuDriver {
    /// Returns the configured backend tag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Driver reference.
    ///
    /// # Returns
    ///
    /// - `GraphicsBackend` - Active backend tag.
    fn backend(&self) -> GraphicsBackend {
        self.get_backend_kind()
    }

    /// Selects the canonical native shader source for this backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Driver reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Native shader source string.
    fn shader_source(&self) -> &'static str {
        match self.get_backend_kind() {
            GraphicsBackend::Metal => MSL_UI_SHADER,
            GraphicsBackend::Direct3D12 | GraphicsBackend::Direct3D11 => HLSL_UI_SHADER,
            GraphicsBackend::WebGl2 | GraphicsBackend::OpenGlEs => GLSL_ES3_UI_FRAGMENT_SHADER,
            GraphicsBackend::WebGpu
            | GraphicsBackend::Vulkan
            | GraphicsBackend::SoftwareCpu
            | GraphicsBackend::Canvas2d
            | GraphicsBackend::Headless => WGSL_UI_SHADER,
        }
    }

    /// Records submitted GPU batches and returns draw-call count.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable driver.
    /// - `u32` - Surface width.
    /// - `u32` - Surface height.
    /// - `Color` - Clear color.
    /// - `&[GpuBatch]` - Ordered batches.
    ///
    /// # Returns
    ///
    /// - `Result<usize, PlatformError>` - Submitted batch count.
    fn submit_batches(
        &mut self,
        _width: u32,
        _height: u32,
        clear_color: Color,
        batches: &[GpuBatch],
    ) -> Result<usize, PlatformError> {
        let count: usize = batches.len();
        let instances: usize = batches
            .iter()
            .fold(0_usize, |acc: usize, blue_val: &GpuBatch| {
                acc + blue_val
                    .get_primitives()
                    .len()
                    .max(blue_val.get_instances().len())
            });
        self.set_last_clear(clear_color);
        self.set_last_instance_count(instances);
        self.set_total_draw_calls(self.get_total_draw_calls().saturating_add(count));
        Ok(count)
    }
}

/// Instanced batch builder, order-preserving coalescer, and telemetry methods for `HardwareRenderer`.
impl HardwareRenderer {
    /// Creates a hardware renderer bound to `backend` with optional deterministic pixel readback.
    ///
    /// # Arguments
    ///
    /// - `GraphicsBackend` - Selected GPU backend.
    /// - `u32` - Initial physical width.
    /// - `u32` - Initial physical height.
    /// - `RenderConfig` - Rendering configuration.
    /// - `bool` - Whether software readback mirror is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured hardware renderer.
    #[must_use]
    pub fn with_backend(
        backend: GraphicsBackend,
        width: u32,
        height: u32,
        config: RenderConfig,
        enable_readback: bool,
    ) -> Self {
        Self::with_backend_and_font(
            backend,
            width,
            height,
            config,
            enable_readback,
            NativeSystemFont::deterministic(),
        )
    }

    /// Creates a hardware renderer bound to `backend` with an explicit font provider for readback.
    ///
    /// # Arguments
    ///
    /// - `GraphicsBackend` - Selected GPU backend.
    /// - `u32` - Initial physical width.
    /// - `u32` - Initial physical height.
    /// - `RenderConfig` - Rendering configuration.
    /// - `bool` - Whether software readback mirror is enabled.
    /// - `NativeSystemFont` - Font provider used by the software readback mirror.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured hardware renderer.
    #[must_use]
    pub fn with_backend_and_font(
        backend: GraphicsBackend,
        width: u32,
        height: u32,
        config: RenderConfig,
        enable_readback: bool,
        font_provider: NativeSystemFont,
    ) -> Self {
        let driver: NativeGpuDriver = NativeGpuDriver::probe(backend);
        let per_glyph_atlas: bool = config.get_direct_gpu_present();
        let batches: Vec<GpuBatch> = Vec::with_capacity(4);
        Self {
            driver,
            batches,
            active_batches: 0,
            clip_stack: Vec::with_capacity(16),
            last_submitted_batches: 0,
            last_coalesced_merges: 0,
            last_culled_instances: 0,
            last_uploaded_instances: 0,
            last_uploaded_bytes: 0,
            readback: SoftwareRenderer::with_font_provider(width, height, config, font_provider),
            enable_readback,
            resource_ring: GpuResourceRing::default(),
            direct_gpu_frames: 0,
            cpu_readback_frames: 0,
            last_cpu_rgba_upload_bytes: 0,
            has_unsupported_effect: false,
            last_fence_id: 0,
            blur_passes: Vec::with_capacity(8),
            active_scroll_offset: [0.0, 0.0],
            active_layer_id: 0,
            last_uploaded_primitive_bytes: 0,
            gpu_glyph_atlas: IncrementalGpuGlyphAtlas::default(),
            gpu_image_atlas: IncrementalGpuImageAtlas::default(),
            per_glyph_atlas,
            retained_batch_key: None,
            retained_clear_color: COLOR_WHITE,
            retained_batch_hits: 0,
            line_glyphs_scratch: Vec::with_capacity(64),
            visual_clusters_scratch: Vec::new(),
            rgba_scratch: Vec::new(),
            text_run_cache: GpuTextRunCache::default(),
        }
    }

    /// Updates the native system font provider forwarded to the internal glyph atlas and CPU readback backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware renderer.
    /// - `NativeSystemFont` - Host font rasterizer provider.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable hardware renderer for chaining.
    pub fn set_font_provider(&mut self, font_provider: NativeSystemFont) -> &mut Self {
        let _: &mut SoftwareRenderer = self.get_mut_readback().set_font_provider(font_provider);
        let Self {
            retained_batch_key,
            text_run_cache,
            ..
        } = self;
        *retained_batch_key = None;
        text_run_cache.clear();
        self
    }

    /// Captures an on-demand CPU reference framebuffer readback without enabling steady-state CPU mirroring.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware renderer.
    /// - `&DisplayList` - Display list to rasterize through the CPU reference backend.
    /// - `DamageRegion` - Damage region to rasterize.
    ///
    /// # Returns
    ///
    /// - `&Framebuffer` - Rendered reference RGBA8 framebuffer.
    pub fn capture_reference_readback(
        &mut self,
        display_list: &DisplayList,
        damage: DamageRegion,
    ) -> &Framebuffer {
        let (_, _): (usize, usize) = self.get_mut_readback().render(display_list, damage);
        self.get_readback().get_framebuffer()
    }

    /// Signals completion of GPU submission `fence_id` to release staging ring slots and reclaim deferred resources.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware renderer.
    /// - `u64` - Completed monotonic GPU fence identifier.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of deferred GPU resources reclaimed.
    pub fn complete_gpu_fence(&mut self, fence_id: u64) -> usize {
        self.get_mut_resource_ring().complete_fence(fence_id)
    }

    /// Releases only the staging slot acquired for a submission that failed before GPU execution.
    ///
    /// # Arguments
    ///
    /// - `&mut GpuResourceRing` - Bounded staging ring owning the failed acquisition.
    /// - `usize` - Acquired staging slot index.
    /// - `u64` - Fence identifier assigned to the failed acquisition.
    #[inline(always)]
    pub(crate) fn rollback_staging_acquisition(
        resource_ring: &mut GpuResourceRing,
        slot_index: usize,
        fence_id: u64,
    ) {
        if let Some(slot) = resource_ring.get_mut_slots().get_mut(slot_index)
            && slot.get_fence_id() == fence_id
        {
            slot.set_in_flight(false);
        }
    }

    /// Invalidates cached GPU batch reuse state and forces full glyph and image atlas re-uploads on the next frame after surface or context recreation.
    pub fn invalidate_gpu_surface_resources(&mut self) {
        let Self {
            retained_batch_key,
            gpu_glyph_atlas,
            gpu_image_atlas,
            text_run_cache,
            ..
        } = self;
        *retained_batch_key = None;
        text_run_cache.clear();
        gpu_glyph_atlas.mark_full_upload();
        gpu_image_atlas.mark_full_upload();
    }

    /// Trims invisible persistent GPU scroll tile caches under memory pressure according to `retain_ratio`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware renderer.
    /// - `f32` - Retained budget fraction in `(0.0..=1.0]`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of cold scroll tiles evicted to fence-deferred reclamation.
    pub fn trim_gpu_caches(&mut self, retain_ratio: f32) -> usize {
        let Self {
            retained_batch_key,
            text_run_cache,
            ..
        } = self;
        *retained_batch_key = None;
        text_run_cache.clear();
        self.get_mut_resource_ring()
            .apply_retention_ratio(retain_ratio)
    }

    /// Returns latest-frame GPU batching and upload telemetry `(batches, coalesced_merges, culled_instances, uploaded_instances, uploaded_bytes)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hardware renderer reference.
    ///
    /// # Returns
    ///
    /// - `(usize, usize, usize, usize, usize)` - Latest frame batching and upload telemetry tuple.
    #[must_use]
    pub fn last_frame_telemetry(&self) -> (usize, usize, usize, usize, usize) {
        (
            self.get_last_submitted_batches(),
            self.get_last_coalesced_merges(),
            self.get_last_culled_instances(),
            self.get_last_uploaded_instances(),
            self.get_last_uploaded_bytes(),
        )
    }

    /// Returns the slice of active `GpuBatch` submissions populated for the latest rendered frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hardware renderer reference.
    ///
    /// # Returns
    ///
    /// - `&[GpuBatch]` - Active order-preserving GPU draw batches.
    #[must_use]
    pub fn active_batches_slice(&self) -> &[GpuBatch] {
        let active: usize = self.get_active_batches().min(self.get_batches().len());
        &self.get_batches()[..active]
    }

    /// Computes a deterministic 64-bit FNV-1a hash over all compiled GPU batch instances.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hardware renderer reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic batch geometry hash.
    #[must_use]
    pub fn batch_hash(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let active: usize = self.get_active_batches().min(self.get_batches().len());
        for batch in self.get_batches()[..active].iter() {
            if !batch.get_primitives().is_empty() {
                for prim in batch.get_primitives().iter() {
                    for item_val in prim.get_rect().iter().chain(prim.get_clip_rect().iter()) {
                        hash ^= item_val.to_bits() as u64;
                        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                    }
                    for word in [
                        prim.get_color_rgba(),
                        prim.get_aux_color_rgba(),
                        prim.get_kind_flags(),
                        prim.get_extra_param(),
                    ] {
                        hash ^= word as u64;
                        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                    }
                    for lane in prim
                        .get_uv_rect()
                        .iter()
                        .chain(prim.get_radii_border().iter())
                    {
                        hash ^= *lane as u64;
                        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                    }
                }
            } else {
                for inst in batch.get_instances().iter() {
                    for item_val in inst
                        .get_rect()
                        .iter()
                        .chain(inst.get_color().iter())
                        .chain(inst.get_radii().iter())
                    {
                        hash ^= item_val.to_bits() as u64;
                        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                    }
                }
            }
        }
        hash
    }

    /// Returns `true` when physical quad `quad = [x, y, w, h]` lies completely inside `container`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Physical quad bounds `[x, y, width, height]`.
    /// - `Rect` - Enclosing physical clip rectangle.
    ///
    /// # Returns
    ///
    /// - `bool` - True when no fragment of `quad` extends outside `container`.
    #[inline(always)]
    #[must_use]
    fn quad_inside_rect(quad: [f32; 4], container: Rect) -> bool {
        let qx0: f32 = quad[0];
        let qy0: f32 = quad[1];
        let qx1: f32 = qx0 + quad[2];
        let qy1: f32 = qy0 + quad[3];
        let x_in: bool = qx0 >= container.get_x() && qx1 <= container.right();
        let y_in: bool = qy0 >= container.get_y() && qy1 <= container.bottom();
        container.get_width() > 0.0 && container.get_height() > 0.0 && x_in && y_in
    }

    /// Returns `true` when `quad` intersects `clip` with strictly positive area.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Physical quad bounds `[x, y, width, height]`.
    /// - `Rect` - Active physical scissor clip.
    ///
    /// # Returns
    ///
    /// - `bool` - True when at least part of `quad` falls inside `clip`.
    #[inline(always)]
    #[must_use]
    fn quad_intersects_clip(quad: [f32; 4], clip: Rect) -> bool {
        let qw: f32 = quad[2];
        let qh: f32 = quad[3];
        let quad_empty: bool = qw <= 0.0 || qh <= 0.0;
        let clip_empty: bool = clip.get_width() <= 0.0 || clip.get_height() <= 0.0;
        if quad_empty || clip_empty {
            return false;
        }
        let qx0: f32 = quad[0];
        let qy0: f32 = quad[1];
        let qx1: f32 = qx0 + qw;
        let qy1: f32 = qy0 + qh;
        let x_hit: bool = qx1 > clip.get_x() && qx0 < clip.right();
        let y_hit: bool = qy1 > clip.get_y() && qy0 < clip.bottom();
        x_hit && y_hit
    }

    /// Returns `true` when `inner` lies completely inside `outer`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Candidate inner rectangle.
    /// - `Rect` - Candidate outer enclosing rectangle.
    ///
    /// # Returns
    ///
    /// - `bool` - True when `inner` is contained inside `outer`.
    #[inline(always)]
    #[must_use]
    fn rect_inside_rect(inner: Rect, outer: Rect) -> bool {
        let x_in: bool = inner.get_x() >= outer.get_x() && inner.right() <= outer.right();
        let y_in: bool = inner.get_y() >= outer.get_y() && inner.bottom() <= outer.bottom();
        x_in && y_in
    }

    /// Returns the union bounding box of `existing` and physical quad `quad = [x, y, w, h]`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Existing bounding box.
    /// - `[f32; 4]` - Newly appended quad bounds `[x, y, width, height]`.
    ///
    /// # Returns
    ///
    /// - `Rect` - Enclosing union rectangle.
    #[inline(always)]
    #[must_use]
    fn union_rect_quad(existing: Rect, quad: [f32; 4]) -> Rect {
        let x0: f32 = existing.get_x().min(quad[0]);
        let y0: f32 = existing.get_y().min(quad[1]);
        let x1: f32 = existing.right().max(quad[0] + quad[2]);
        let y1: f32 = existing.bottom().max(quad[1] + quad[3]);
        Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
    }

    /// Compiles `display_list` into order-preserving coalesced GPU instanced batches and submits them to the GPU driver.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware renderer.
    /// - `&DisplayList` - Backend-agnostic draw command stream.
    /// - `DamageRegion` - Active damage region for readback mirroring.
    ///
    /// # Returns
    ///
    /// - `Result<(usize, usize), PlatformError>` - Tuple of `(draw_batches, pixels_shaded)`.
    pub fn render(
        &mut self,
        display_list: &DisplayList,
        damage: DamageRegion,
    ) -> Result<(usize, usize), PlatformError> {
        self.render_with_physical_size(display_list, damage, None)
    }

    /// Compiles `display_list` into 64-byte `GpuPrimitiveInstance` batches using authoritative physical backing dimensions when provided.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable hardware renderer.
    /// - `&DisplayList` - Backend-agnostic draw command stream.
    /// - `DamageRegion` - Active damage region for readback mirroring.
    /// - `Option<(u32, u32)>` - Authoritative `(physical_width, physical_height)` preventing `(logical * scale).round()` drift.
    ///
    /// # Returns
    ///
    /// - `Result<(usize, usize), PlatformError>` - Tuple of `(draw_batches, pixels_shaded)`.
    pub fn render_with_physical_size(
        &mut self,
        display_list: &DisplayList,
        damage: DamageRegion,
        physical_size: Option<(u32, u32)>,
    ) -> Result<(usize, usize), PlatformError> {
        let scale: f32 = sanitize_render_scale(display_list.get_scale_factor());
        let (phys_w, phys_h): (u32, u32) =
            sanitize_physical_dims(physical_size, display_list.get_viewport(), scale);
        let max_blur_px: f32 = (64.0 * scale).clamp(64.0, 512.0);
        let full_clip: Rect = Rect::new(0.0, 0.0, phys_w as f32, phys_h as f32);
        let full_entry: GpuClipEntry = GpuClipEntry {
            scissor: full_clip,
            safe_inner: full_clip,
            rounded_clip_bits: 0,
        };
        let Self {
            driver,
            batches,
            active_batches,
            clip_stack,
            last_submitted_batches,
            last_coalesced_merges,
            last_culled_instances,
            last_uploaded_instances,
            last_uploaded_bytes,
            readback,
            enable_readback,
            resource_ring,
            direct_gpu_frames,
            cpu_readback_frames,
            last_cpu_rgba_upload_bytes,
            has_unsupported_effect,
            last_fence_id,
            blur_passes,
            active_scroll_offset,
            active_layer_id,
            last_uploaded_primitive_bytes,
            gpu_glyph_atlas,
            gpu_image_atlas,
            per_glyph_atlas,
            retained_batch_key,
            retained_clear_color,
            retained_batch_hits,
            line_glyphs_scratch,
            visual_clusters_scratch,
            rgba_scratch,
            text_run_cache,
        } = self;
        let layer_scroll: [f32; 2] = *active_scroll_offset;
        let layer_id: u8 = *active_layer_id;
        let dl_cmds: &[DrawCommand] = display_list.get_commands().as_slice();
        let cache_key: RetainedHardwareBatchKey = RetainedHardwareBatchKey {
            dl_digest: display_list.fast_digest(),
            dl_len: dl_cmds.len(),
            phys_w,
            phys_h,
            scale_bits: scale.to_bits(),
            scroll_x_bits: layer_scroll[0].to_bits(),
            scroll_y_bits: layer_scroll[1].to_bits(),
            layer_id,
            per_glyph_atlas: *per_glyph_atlas,
            glyph_atlas_rev: readback.get_glyph_atlas().get_revision(),
            gpu_glyph_atlas_rev: gpu_glyph_atlas.get_synced_revision(),
            glyph_shelf_reset_epoch: gpu_glyph_atlas.get_shelf_reset_epoch(),
            image_atlas_rev: gpu_image_atlas.get_revision(),
            image_shelf_reset_epoch: gpu_image_atlas.get_shelf_reset_epoch(),
        };
        if *retained_batch_key == Some(cache_key)
            && *active_batches <= batches.len()
            && (*active_batches > 0 || dl_cmds.len() <= 1)
        {
            *retained_batch_hits = retained_batch_hits.wrapping_add(1);
            let prim_upload_bytes: usize = *last_uploaded_primitive_bytes;
            let acquired_slot: Option<(usize, u64)> = match resource_ring
                .acquire_staging(prim_upload_bytes, GpuUploadPriority::RequiredFrame)
            {
                GpuRingAcquireResult::Acquired {
                    slot_index,
                    fence_id,
                    ..
                } => Some((slot_index, fence_id)),
                GpuRingAcquireResult::DeferredFrameRingFull
                | GpuRingAcquireResult::DroppedPrefetchRingFull => {
                    let prev: u64 = GpuResourceRing::next_monotonic_fence(
                        resource_ring.get_completed_fence_id(),
                    );
                    let _: usize = resource_ring.complete_fence(prev);
                    match resource_ring
                        .acquire_staging(prim_upload_bytes, GpuUploadPriority::RequiredFrame)
                    {
                        GpuRingAcquireResult::Acquired {
                            slot_index,
                            fence_id,
                            ..
                        } => Some((slot_index, fence_id)),
                        GpuRingAcquireResult::DeferredFrameRingFull
                        | GpuRingAcquireResult::DroppedPrefetchRingFull => None,
                    }
                }
            };
            let active_slice: &[GpuBatch] = &batches[..(*active_batches).min(batches.len())];
            let submitted: usize =
                match driver.submit_batches(phys_w, phys_h, *retained_clear_color, active_slice) {
                    Ok(submitted) => submitted,
                    Err(error) => {
                        if let Some((slot_index, fence_id)) = acquired_slot {
                            Self::rollback_staging_acquisition(resource_ring, slot_index, fence_id);
                        }
                        return Err(error);
                    }
                };
            let acquired_fence: u64 = acquired_slot.map_or(
                resource_ring.get_next_fence_id(),
                |(_, fence_id): (usize, u64)| fence_id,
            );
            *last_fence_id = acquired_fence;
            let hw_done: u64 = completed_gpu_fence();
            if driver.get_device_handle() != 0 && hw_done > 0 {
                let _: usize = resource_ring.complete_fence(hw_done.min(acquired_fence));
            } else {
                let retire_window: u64 = acquired_fence.saturating_sub(2);
                if retire_window > 0 {
                    let _: usize = resource_ring.complete_fence(retire_window);
                }
            }
            *last_submitted_batches = submitted;
            let pixels: usize = if *enable_readback {
                let (_, px): (usize, usize) = readback.render_with_physical_size(
                    display_list,
                    damage,
                    Some((phys_w, phys_h)),
                );
                *cpu_readback_frames = cpu_readback_frames.saturating_add(1);
                *last_cpu_rgba_upload_bytes = (phys_w as usize)
                    .saturating_mul(phys_h as usize)
                    .saturating_mul(4);
                px
            } else {
                *direct_gpu_frames = direct_gpu_frames.saturating_add(1);
                *last_cpu_rgba_upload_bytes = 0;
                (phys_w as usize).saturating_mul(phys_h as usize)
            };
            return Ok((submitted, pixels));
        }
        gpu_image_atlas.begin_frame();
        let mut current_glyph_h: u32 = gpu_glyph_atlas.get_height();
        let mut current_img_w: u32 = gpu_image_atlas.get_width();
        let mut current_img_h: u32 = gpu_image_atlas.get_height();
        let gpu_supports_blur: bool = driver.supports_backdrop_blur_pass()
            || matches!(
                driver.backend(),
                GraphicsBackend::Metal
                    | GraphicsBackend::WebGl2
                    | GraphicsBackend::OpenGlEs
                    | GraphicsBackend::WebGpu
                    | GraphicsBackend::Vulkan
                    | GraphicsBackend::Direct3D12
                    | GraphicsBackend::Direct3D11
            );
        let mut coalesced_merges: usize = 0;
        let mut culled_instances: usize = 0;
        let mut uploaded_instances: usize = 0;
        let mut clear_color: Color = COLOR_WHITE;
        for repack_attempt in 0..4usize {
            let img_slot_cap: u32 = match repack_attempt {
                0 => GPU_IMAGE_ATLAS_DEFAULT_SLOT_MAX_DIM,
                1 => 1020,
                2 => 508,
                _ => 252,
            };
            let mut attempt_img_reset_epoch: u64 = gpu_image_atlas.get_shelf_reset_epoch();
            let mut emitted_image_in_attempt: bool = false;
            let mut needs_image_repack: bool = false;
            rgba_scratch.clear();
            clip_stack.clear();
            clip_stack.push(full_entry);
            blur_passes.clear();
            *active_batches = 0;
            *has_unsupported_effect = false;
            let mut tail_state: GpuBatchCoalesceState = GpuBatchCoalesceState {
                scroll_offset: layer_scroll,
                layer_id,
                ..GpuBatchCoalesceState::default()
            };
            coalesced_merges = 0;
            culled_instances = 0;
            uploaded_instances = 0;
            clear_color = COLOR_WHITE;
            let mut empty_clip_depth: usize = 0;
            for cmd in dl_cmds.iter() {
                if empty_clip_depth > 0 {
                    match cmd {
                        DrawCommand::PushClip(_) | DrawCommand::PushRoundedClip { .. } => {
                            empty_clip_depth += 1;
                        }
                        DrawCommand::PopClip => {
                            empty_clip_depth -= 1;
                        }
                        DrawCommand::Clear(color_item) => {
                            clear_color = *color_item;
                        }
                        _ => {
                            culled_instances += 1;
                        }
                    }
                    continue;
                }
                let clip_entry: GpuClipEntry = clip_stack.last().copied().unwrap_or(full_entry);
                let active_clip: Rect = clip_entry.scissor;
                let clip_arr: [f32; 4] = [
                    active_clip.get_x(),
                    active_clip.get_y(),
                    active_clip.right(),
                    active_clip.bottom(),
                ];
                match cmd {
                    DrawCommand::Clear(color_item) => {
                        clear_color = *color_item;
                    }
                    DrawCommand::PushClip(rect) => {
                        let phys: Rect = snap_physical_rect(*rect, scale);
                        let Some(next_scissor) = active_clip.intersect(phys) else {
                            empty_clip_depth = 1;
                            continue;
                        };
                        if next_scissor.get_width() <= 0.0 || next_scissor.get_height() <= 0.0 {
                            empty_clip_depth = 1;
                            continue;
                        }
                        let next_safe: Rect =
                            clip_entry.safe_inner.intersect(phys).unwrap_or_default();
                        let next_bits: u16 = GpuPrimitiveInstance::encode_rounded_clip_bits(
                            active_clip,
                            clip_entry.rounded_clip_bits,
                            next_scissor,
                            phys,
                            None,
                        );
                        clip_stack.push(GpuClipEntry {
                            scissor: next_scissor,
                            safe_inner: next_safe,
                            rounded_clip_bits: next_bits,
                        });
                    }
                    DrawCommand::PushRoundedClip { rect, radius } => {
                        let phys: Rect = snap_physical_rect(*rect, scale);
                        let Some(next_scissor) = active_clip.intersect(phys) else {
                            empty_clip_depth = 1;
                            continue;
                        };
                        if next_scissor.get_width() <= 0.0 || next_scissor.get_height() <= 0.0 {
                            empty_clip_depth = 1;
                            continue;
                        }
                        let phys_radius: CornerRadius = CornerRadius::new(
                            radius.get_top_left() * scale,
                            radius.get_top_right() * scale,
                            radius.get_bottom_right() * scale,
                            radius.get_bottom_left() * scale,
                        );
                        let max_r: f32 = phys_radius.max_radius().ceil();
                        let inset_w: f32 = (phys.get_width() - max_r * 2.0).max(0.0);
                        let inset_h: f32 = (phys.get_height() - max_r * 2.0).max(0.0);
                        let rounded_safe: Rect =
                            Rect::new(phys.get_x() + max_r, phys.get_y() + max_r, inset_w, inset_h);
                        let next_safe: Rect = clip_entry
                            .safe_inner
                            .intersect(rounded_safe)
                            .unwrap_or_default();
                        let next_bits: u16 = GpuPrimitiveInstance::encode_rounded_clip_bits(
                            active_clip,
                            clip_entry.rounded_clip_bits,
                            next_scissor,
                            phys,
                            Some(phys_radius),
                        );
                        clip_stack.push(GpuClipEntry {
                            scissor: next_scissor,
                            safe_inner: next_safe,
                            rounded_clip_bits: next_bits,
                        });
                    }
                    DrawCommand::PopClip => {
                        if clip_stack.len() > 1 {
                            let _: Option<GpuClipEntry> = clip_stack.pop();
                        }
                    }
                    DrawCommand::FillRoundedRect {
                        rect,
                        color,
                        radius,
                        border,
                    } => {
                        let prim: GpuPrimitiveInstance =
                            GpuPrimitiveInstance::from_rounded_rect_direct(
                                *rect,
                                *color,
                                *radius,
                                *border,
                                clip_arr,
                                scale,
                                tail_state.layer_id,
                            );
                        if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::LinearGradientRect {
                        rect,
                        gradient,
                        radius,
                    } => {
                        let prim: GpuPrimitiveInstance =
                            GpuPrimitiveInstance::from_linear_gradient_direct(
                                *rect,
                                *gradient,
                                *radius,
                                clip_arr,
                                scale,
                                tail_state.layer_id,
                            );
                        if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::RadialGradientRect {
                        rect,
                        gradient,
                        radius,
                    } => {
                        *has_unsupported_effect = true;
                        let fallback: LinearGradient = LinearGradient::new(
                            90.0,
                            gradient.get_inner_color(),
                            gradient.get_outer_color(),
                        );
                        let prim: GpuPrimitiveInstance =
                            GpuPrimitiveInstance::from_linear_gradient_direct(
                                *rect,
                                fallback,
                                *radius,
                                clip_arr,
                                scale,
                                tail_state.layer_id,
                            );
                        if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::ConicGradientRect {
                        rect,
                        gradient,
                        radius,
                    } => {
                        *has_unsupported_effect = true;
                        let fallback: LinearGradient = LinearGradient::new(
                            gradient.get_start_angle_deg(),
                            gradient.get_start_color(),
                            gradient.get_end_color(),
                        );
                        let prim: GpuPrimitiveInstance =
                            GpuPrimitiveInstance::from_linear_gradient_direct(
                                *rect,
                                fallback,
                                *radius,
                                clip_arr,
                                scale,
                                tail_state.layer_id,
                            );
                        if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::BoxShadow {
                        rect,
                        radius,
                        shadow,
                    } => {
                        let prim: GpuPrimitiveInstance =
                            GpuPrimitiveInstance::from_box_shadow_direct(
                                *rect,
                                *radius,
                                *shadow,
                                clip_arr,
                                scale,
                                max_blur_px,
                                tail_state.layer_id,
                            );
                        if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::BackdropBlur {
                        rect,
                        radius,
                        blur_radius,
                    } => {
                        if !gpu_supports_blur {
                            *has_unsupported_effect = true;
                        }
                        let snapped: Rect = snap_physical_rect(*rect, scale);
                        let quad: [f32; 4] = [
                            snapped.get_x(),
                            snapped.get_y(),
                            snapped.get_width(),
                            snapped.get_height(),
                        ];
                        let Some(vis_blur) = snapped.intersect(active_clip) else {
                            culled_instances += 1;
                            continue;
                        };
                        if vis_blur.get_width() <= 0.0 || vis_blur.get_height() <= 0.0 {
                            culled_instances += 1;
                            continue;
                        }
                        let phys_blur: f32 = (*blur_radius * scale).clamp(0.5, max_blur_px);
                        let radii_px: [f32; 4] = [
                            radius.get_top_left() * scale,
                            radius.get_top_right() * scale,
                            radius.get_bottom_right() * scale,
                            radius.get_bottom_left() * scale,
                        ];
                        let halo_x0: f32 = (vis_blur.get_x() - phys_blur)
                            .max(active_clip.get_x())
                            .max(0.0);
                        let halo_y0: f32 = (vis_blur.get_y() - phys_blur)
                            .max(active_clip.get_y())
                            .max(0.0);
                        let halo_x1: f32 = (vis_blur.right() + phys_blur)
                            .min(active_clip.right())
                            .min(phys_w as f32);
                        let halo_y1: f32 = (vis_blur.bottom() + phys_blur)
                            .min(active_clip.bottom())
                            .min(phys_h as f32);
                        let halo: Rect = Rect::new(
                            halo_x0,
                            halo_y0,
                            (halo_x1 - halo_x0).max(0.0),
                            (halo_y1 - halo_y0).max(0.0),
                        );
                        let pass_layer_id: u8 = tail_state.layer_id;
                        blur_passes.push(GpuBackdropBlurPass {
                            bounds: snapped,
                            input_bounds: halo,
                            clip_rect: active_clip,
                            radii: radii_px,
                            blur_radius: phys_blur,
                            layer_id: pass_layer_id,
                        });
                        let inv_vp_w: f32 = 1.0 / (phys_w.max(1) as f32);
                        let inv_vp_h: f32 = 1.0 / (phys_h.max(1) as f32);
                        let blur_uv: [u16; 4] = [
                            (snapped.get_x() * inv_vp_w * 65535.0)
                                .round()
                                .clamp(0.0, 65535.0) as u16,
                            (snapped.get_y() * inv_vp_h * 65535.0)
                                .round()
                                .clamp(0.0, 65535.0) as u16,
                            (snapped.right() * inv_vp_w * 65535.0)
                                .round()
                                .clamp(0.0, 65535.0) as u16,
                            (snapped.bottom() * inv_vp_h * 65535.0)
                                .round()
                                .clamp(0.0, 65535.0) as u16,
                        ];
                        let radius_cap: f32 = GpuPrimitiveInstance::corner_radius_cap(quad, 0, 0.0);
                        let blur_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                            rect: quad,
                            clip_rect: [
                                active_clip.get_x(),
                                active_clip.get_y(),
                                active_clip.right(),
                                active_clip.bottom(),
                            ],
                            color_rgba: GpuPrimitiveInstance::pack_color_rgba8(COLOR_WHITE),
                            aux_color_rgba: 0,
                            uv_rect: blur_uv,
                            radii_border: [
                                GpuPrimitiveInstance::pack_u16_q4(radii_px[0].min(radius_cap)),
                                GpuPrimitiveInstance::pack_u16_q4(radii_px[1].min(radius_cap)),
                                GpuPrimitiveInstance::pack_u16_q4(radii_px[2].min(radius_cap)),
                                GpuPrimitiveInstance::pack_u16_q4(radii_px[3].min(radius_cap)),
                            ],
                            kind_flags: GpuPrimitiveInstance::pack_kind_flags(
                                PrimKind::BackdropBlur,
                                0,
                                0,
                                pass_layer_id,
                            ),
                            extra_param: GpuPrimitiveInstance::pack_f16x2(phys_blur, 0.0),
                        };
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            blur_prim,
                            true,
                            &mut coalesced_merges,
                        );
                        tail_state.layer_id = tail_state.layer_id.saturating_add(1);
                        uploaded_instances += 1;
                    }
                    DrawCommand::TextRun { rect, text, style } => {
                        let glyph_pad: f32 = style.get_font_size() * scale * 0.5 + 2.0;
                        let run_quad: [f32; 4] = [
                            rect.get_x() * scale - glyph_pad,
                            rect.get_y() * scale - glyph_pad,
                            rect.get_width() * scale + glyph_pad * 2.0,
                            rect.get_height() * scale + glyph_pad * 2.0,
                        ];
                        if !Self::quad_intersects_clip(run_quad, active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        if *per_glyph_atlas {
                            let wrap_w: Option<f32> = if matches!(
                                style.get_overflow(),
                                TextOverflow::Wrap | TextOverflow::Ellipsis
                            ) {
                                Some(rect.get_width().max(1.0))
                            } else {
                                None
                            };
                            let phys_font_px: f32 = (style.get_font_size() * scale).max(6.0);
                            let letter_sp: f32 = style.get_letter_spacing() * scale;
                            let text_color_u32: u32 =
                                GpuPrimitiveInstance::pack_color_rgba8(style.get_color());
                            let color_emoji_tint_u32: u32 = GpuPrimitiveInstance::pack_color_rgba8(
                                Color::rgba(255, 255, 255, style.get_color().get_alpha()),
                            );
                            let box_w_phys: f32 = rect.get_width() * scale;
                            let base_x_phys: f32 = (rect.get_x() * scale).round();
                            let base_y_phys: f32 = rect.get_y() * scale;
                            let base_y_phys_round: f32 = base_y_phys.round();
                            let size_tenths: u16 =
                                (phys_font_px.clamp(6.0, 6553.0) * 10.0 + 0.5) as u16;
                            let SoftwareRenderer {
                                font_provider,
                                glyph_atlas: cpu_atlas,
                                text_layout_cache,
                                measurer,
                                ..
                            } = readback;
                            let use_native_metrics: bool = !font_provider.get_deterministic_only();
                            let cache_epoch: (u32, u32, u64, u32, u32, u64, bool) = (
                                scale.to_bits(),
                                current_glyph_h,
                                gpu_glyph_atlas.get_shelf_reset_epoch(),
                                current_img_w,
                                current_img_h,
                                gpu_image_atlas.get_shelf_reset_epoch(),
                                use_native_metrics,
                            );
                            text_run_cache.validate_epoch(cache_epoch);
                            let tr_cache_key: GpuTextRunCacheKey = GpuTextRunCache::make_key(
                                text,
                                *style,
                                u32::from(size_tenths),
                                rect.get_width(),
                            );
                            if let Some((cached_line_h, cached_glyphs)) =
                                text_run_cache.lookup(tr_cache_key)
                            {
                                let alpha_kind_flags: u32 = GpuPrimitiveInstance::pack_kind_flags(
                                    PrimKind::GlyphAlpha8,
                                    0,
                                    0,
                                    tail_state.layer_id,
                                );
                                let img_kind_flags: u32 = GpuPrimitiveInstance::pack_kind_flags(
                                    PrimKind::ImageTexture,
                                    1,
                                    0,
                                    tail_state.layer_id,
                                );
                                for cached in cached_glyphs.iter() {
                                    let line_y: f32 = if cached.line_idx == 0 {
                                        base_y_phys_round
                                    } else {
                                        (base_y_phys + (cached.line_idx as f32) * cached_line_h)
                                            .round()
                                    };
                                    let glyph_quad: [f32; 4] = [
                                        base_x_phys + cached.rel_x,
                                        line_y + cached.glyph_y_off,
                                        cached.w,
                                        cached.h,
                                    ];
                                    if cached.kind != 0 {
                                        emitted_image_in_attempt = true;
                                    }
                                    if Self::quad_intersects_clip(glyph_quad, active_clip) {
                                        let (prim_color, kind_flags): (u32, u32) = match cached.kind
                                        {
                                            0 => (text_color_u32, alpha_kind_flags),
                                            1 => (color_emoji_tint_u32, img_kind_flags),
                                            _ => (text_color_u32, img_kind_flags),
                                        };
                                        let prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                                            rect: glyph_quad,
                                            clip_rect: clip_arr,
                                            color_rgba: prim_color,
                                            aux_color_rgba: 0,
                                            uv_rect: cached.uv_rect,
                                            radii_border: [0; 4],
                                            kind_flags,
                                            extra_param: 0,
                                        };
                                        Self::push_primitive_coalesced(
                                            batches,
                                            active_batches,
                                            &mut tail_state,
                                            clip_entry,
                                            prim,
                                            false,
                                            &mut coalesced_merges,
                                        );
                                        uploaded_instances += 1;
                                    } else {
                                        culled_instances += 1;
                                    }
                                }
                                continue;
                            }
                            let (single_line_opt, cached_layout_idx, space_adv_phys, tab_adv_phys): (
                                Option<(&str, f32)>,
                                u32,
                                f32,
                                f32,
                            ) = with_native_text_metrics(use_native_metrics, scale, || {
                                let single_opt: Option<(&str, f32)> =
                                    measurer.try_single_line(text, *style, wrap_w);
                                let layout_idx: u32 = if single_opt.is_some() {
                                    u32::MAX
                                } else {
                                    let key_hash: u64 = hash_text_layout_key(text, *style);
                                    let width_key: u32 = match wrap_w {
                                        Some(max_w) => {
                                            ((max_w * 10.0).round() as u32).min(u32::MAX - 1)
                                        }
                                        None => u32::MAX,
                                    };
                                    text_layout_cache.get_or_insert_with(
                                        key_hash,
                                        width_key,
                                        || measurer.measure(text, *style, wrap_w),
                                    )
                                };
                                let sp_adv: f32 =
                                    measure_effective_glyph_advance_phys(' ', *style, scale);
                                let tb_adv: f32 =
                                    measure_effective_glyph_advance_phys('\t', *style, scale);
                                (single_opt, layout_idx, sp_adv, tb_adv)
                            });
                            let line_h_phys: f32 = if let Some((_, lh)) = single_line_opt {
                                lh * scale
                            } else if let Some(layout_ref) =
                                text_layout_cache.get(cached_layout_idx)
                            {
                                layout_ref.get_line_height_px() * scale
                            } else {
                                (style.get_font_size() * style.get_line_height()).max(1.0) * scale
                            };
                            let line_count: usize = if single_line_opt.is_some() {
                                1
                            } else {
                                text_layout_cache
                                    .get(cached_layout_idx)
                                    .map_or(0, |layout_ref: &TextLayoutResult| {
                                        layout_ref.get_lines().len()
                                    })
                            };
                            let bold: bool = style.get_weight().is_bold();
                            let family: FontFamily = style.get_family();
                            let italic: bool = style.get_italic();
                            let key_meta: (u16, bool, FontFamily, bool) =
                                (size_tenths, bold, family, italic);
                            let ascii_table_idx: usize =
                                cpu_atlas.ascii_table_index(size_tenths, bold, family, italic);
                            let run_start_glyph_h: u32 = current_glyph_h;
                            let run_start_glyph_epoch: u64 =
                                gpu_glyph_atlas.get_shelf_reset_epoch();
                            let run_start_img_dims: (u32, u32) = (current_img_w, current_img_h);
                            let run_cache_start: usize = text_run_cache.begin_record();
                            let mut run_cache_ok: bool = line_count <= (u16::MAX as usize);
                            visual_clusters_scratch.clear();
                            for line_idx in 0..line_count {
                                let line_str: &str = if let Some((s_line, _)) = single_line_opt {
                                    s_line
                                } else if let Some(layout_ref) =
                                    text_layout_cache.get(cached_layout_idx)
                                {
                                    layout_ref.get_lines()[line_idx].get_text().as_str()
                                } else {
                                    break;
                                };
                                let line_y: f32 =
                                    (base_y_phys + (line_idx as f32) * line_h_phys).round();
                                line_glyphs_scratch.clear();
                                let mut actual_line_w: f32 = 0.0;
                                let mut byte_idx: usize = 0;
                                let line_total_len: usize = line_str.len();
                                let use_visual: bool = text_has_bidi_or_complex(line_str);
                                if use_visual {
                                    with_native_text_metrics(use_native_metrics, scale, || {
                                        fill_visual_line_clusters(
                                            line_str,
                                            *style,
                                            visual_clusters_scratch,
                                        );
                                    });
                                }
                                let mut visual_idx: usize = 0;
                                let mut repack_line_aborted: bool = false;
                                while if use_visual {
                                    visual_idx < visual_clusters_scratch.len()
                                } else {
                                    byte_idx < line_total_len
                                } {
                                    let (cluster, is_rtl, shaped_adv_phys): (
                                        &str,
                                        bool,
                                        Option<f32>,
                                    ) = if use_visual {
                                        let (bs, be, _, _, rtl_flag, log_adv): (
                                            usize,
                                            usize,
                                            usize,
                                            usize,
                                            bool,
                                            f32,
                                        ) = visual_clusters_scratch[visual_idx];
                                        visual_idx += 1;
                                        (&line_str[bs..be], rtl_flag, Some(log_adv * scale))
                                    } else {
                                        let next_idx: usize =
                                            next_grapheme_boundary(line_str, byte_idx);
                                        let slice: &str = &line_str[byte_idx..next_idx];
                                        byte_idx = next_idx;
                                        (slice, false, None)
                                    };
                                    if cluster == " " || cluster == "\t" {
                                        let space_adv: f32 = shaped_adv_phys.unwrap_or_else(|| {
                                            if cluster == "\t" {
                                                tab_adv_phys
                                            } else {
                                                space_adv_phys
                                            }
                                        });
                                        actual_line_w += space_adv;
                                        line_glyphs_scratch.push((
                                            LineGlyphSlot::Space,
                                            space_adv,
                                            0,
                                            0,
                                        ));
                                        continue;
                                    }
                                    let Some(first_ch) = cluster.chars().next() else {
                                        continue;
                                    };
                                    let is_single_scalar: bool =
                                        cluster.len() == first_ch.len_utf8();
                                    if is_single_scalar
                                        && is_zero_width_or_combining(first_ch)
                                        && !is_emoji_modifier(first_ch)
                                    {
                                        continue;
                                    }
                                    let draw_ch: char = if is_single_scalar && is_rtl {
                                        bidi_mirror_char(first_ch)
                                    } else {
                                        first_ch
                                    };
                                    let (slot, single_key_opt): (u32, Option<GlyphKey>) =
                                        if is_single_scalar {
                                            let key: GlyphKey = GlyphKey {
                                                codepoint: draw_ch,
                                                size_tenths,
                                                bold,
                                                family,
                                                italic,
                                            };
                                            let scalar_slot: u32 = if draw_ch.is_ascii() {
                                                cpu_atlas.get_or_rasterize_ascii_slot_with(
                                                    ascii_table_idx,
                                                    draw_ch as u8,
                                                    key_meta,
                                                    font_provider,
                                                )
                                            } else {
                                                cpu_atlas
                                                    .get_or_rasterize_slot_with(key, font_provider)
                                            };
                                            (scalar_slot, Some(key))
                                        } else {
                                            let cluster_slot: u32 = cpu_atlas
                                                .get_or_rasterize_cluster_slot_with(
                                                    cluster,
                                                    phys_font_px,
                                                    *style,
                                                    font_provider,
                                                );
                                            (cluster_slot, None)
                                        };
                                    let raster: &RasterizedGlyph = cpu_atlas.glyph_by_slot(slot);
                                    if raster.advance_px() <= 0.0 && raster.get_width() == 0 {
                                        continue;
                                    }
                                    let adv_phys: f32 = shaped_adv_phys
                                        .filter(|&val: &f32| val > 0.0)
                                        .unwrap_or_else(|| {
                                            raster.advance_px().max(1.0) + letter_sp
                                        });
                                    let bearing_x: i16 = raster.get_bearing_x();
                                    if raster.is_color_rgba() || single_key_opt.is_none() {
                                        let is_color: bool = raster.is_color_rgba();
                                        let img_key: (u64, u64) = glyph_image_atlas_cache_key(
                                            slot,
                                            GlyphAtlas::pack_style_sig(
                                                size_tenths,
                                                bold,
                                                family,
                                                italic,
                                            ),
                                            is_color,
                                            (raster.get_width(), raster.get_height()),
                                            cluster,
                                        );
                                        let img_placement_opt: Option<GpuImagePlacement> =
                                            if is_color {
                                                gpu_image_atlas.insert_or_get_with_key(
                                                    img_key,
                                                    raster.get_width(),
                                                    raster.get_height(),
                                                    raster.get_coverage().as_slice(),
                                                    img_slot_cap,
                                                )
                                            } else {
                                                let cov: &[u8] = raster.get_coverage().as_slice();
                                                rgba_scratch.clear();
                                                let needed: usize = cov.len().saturating_mul(4);
                                                if rgba_scratch.capacity() < needed {
                                                    rgba_scratch
                                                        .reserve(needed - rgba_scratch.capacity());
                                                }
                                                for &alpha_b in cov.iter() {
                                                    rgba_scratch.extend_from_slice(&[
                                                        255, 255, 255, alpha_b,
                                                    ]);
                                                }
                                                gpu_image_atlas.insert_or_get_with_key(
                                                    img_key,
                                                    raster.get_width(),
                                                    raster.get_height(),
                                                    rgba_scratch.as_slice(),
                                                    img_slot_cap,
                                                )
                                            };
                                        if gpu_image_atlas.get_shelf_reset_epoch()
                                            != attempt_img_reset_epoch
                                        {
                                            if emitted_image_in_attempt && repack_attempt < 3 {
                                                needs_image_repack = true;
                                                repack_line_aborted = true;
                                                break;
                                            }
                                            attempt_img_reset_epoch =
                                                gpu_image_atlas.get_shelf_reset_epoch();
                                        }
                                        emitted_image_in_attempt = true;
                                        let next_img_w: u32 = gpu_image_atlas.get_width();
                                        let next_img_h: u32 = gpu_image_atlas.get_height();
                                        if (next_img_w != current_img_w
                                            || next_img_h != current_img_h)
                                            && next_img_w > 0
                                            && next_img_h > 0
                                        {
                                            Self::rescale_emitted_image_uvs(
                                                batches.as_mut_slice(),
                                                *active_batches,
                                                (current_img_w, current_img_h),
                                                (next_img_w, next_img_h),
                                            );
                                            Self::rescale_line_image_uvs(
                                                line_glyphs_scratch.as_mut_slice(),
                                                (current_img_w, current_img_h),
                                                (next_img_w, next_img_h),
                                            );
                                            current_img_w = next_img_w;
                                            current_img_h = next_img_h;
                                        }
                                        actual_line_w += adv_phys;
                                        if let Some(img_slot) = img_placement_opt {
                                            let entry_kind: LineGlyphSlot =
                                                if raster.is_color_rgba() {
                                                    LineGlyphSlot::ColorImage(img_slot)
                                                } else {
                                                    LineGlyphSlot::TintedImage(img_slot)
                                                };
                                            line_glyphs_scratch.push((
                                                entry_kind,
                                                adv_phys,
                                                bearing_x,
                                                raster.get_baseline_y(),
                                            ));
                                        } else {
                                            line_glyphs_scratch.push((
                                                LineGlyphSlot::Space,
                                                adv_phys,
                                                0,
                                                0,
                                            ));
                                        }
                                    } else if let Some(key) = single_key_opt {
                                        let placement: GpuGlyphPlacement =
                                            gpu_glyph_atlas.insert_or_get(key, raster);
                                        let next_glyph_h: u32 = gpu_glyph_atlas.get_height();
                                        if next_glyph_h != current_glyph_h && next_glyph_h > 0 {
                                            Self::rescale_emitted_glyph_uvs(
                                                batches.as_mut_slice(),
                                                *active_batches,
                                                line_glyphs_scratch.as_mut_slice(),
                                                current_glyph_h,
                                                next_glyph_h,
                                            );
                                            current_glyph_h = next_glyph_h;
                                        }
                                        actual_line_w += adv_phys;
                                        line_glyphs_scratch.push((
                                            LineGlyphSlot::Alpha(placement),
                                            adv_phys,
                                            bearing_x,
                                            raster.get_baseline_y(),
                                        ));
                                    }
                                }
                                if repack_line_aborted {
                                    break;
                                }
                                let align_x: f32 = match style.get_align() {
                                    TextAlign::Left => 0.0,
                                    TextAlign::Center => {
                                        ((box_w_phys - actual_line_w) * 0.5).max(0.0)
                                    }
                                    TextAlign::Right => (box_w_phys - actual_line_w).max(0.0),
                                };
                                let mut pen_x: f32 = base_x_phys + align_x.round();
                                for &(slot_kind, adv_phys, bearing_x, baseline_y) in
                                    line_glyphs_scratch.iter()
                                {
                                    let draw_x: f32 = (pen_x + (bearing_x as f32)).round();
                                    match slot_kind {
                                        LineGlyphSlot::Space => {}
                                        LineGlyphSlot::Alpha(placement)
                                            if placement.get_width() > 0
                                                && placement.get_height() > 0 =>
                                        {
                                            let gw: f32 = placement.get_width() as f32;
                                            let gh: f32 = placement.get_height() as f32;
                                            let glyph_y_off: f32 = glyph_baseline_v_offset(
                                                line_h_phys,
                                                style.get_font_size() * scale,
                                                gh,
                                                baseline_y,
                                            );
                                            let glyph_y: f32 = line_y + glyph_y_off;
                                            let glyph_quad: [f32; 4] = [draw_x, glyph_y, gw, gh];
                                            let uv_rect: [u16; 4] = placement.get_uv_rect();
                                            if run_cache_ok {
                                                run_cache_ok = text_run_cache.push_recorded(
                                                    run_cache_start,
                                                    CachedGpuGlyph {
                                                        rel_x: draw_x - base_x_phys,
                                                        glyph_y_off,
                                                        w: gw,
                                                        h: gh,
                                                        uv_rect,
                                                        line_idx: line_idx as u16,
                                                        kind: 0,
                                                    },
                                                );
                                            }
                                            if Self::quad_intersects_clip(glyph_quad, active_clip) {
                                                let kind_flags: u32 =
                                                    GpuPrimitiveInstance::pack_kind_flags(
                                                        PrimKind::GlyphAlpha8,
                                                        0,
                                                        0,
                                                        tail_state.layer_id,
                                                    );
                                                let glyph_prim: GpuPrimitiveInstance =
                                                    GpuPrimitiveInstance {
                                                        rect: glyph_quad,
                                                        clip_rect: clip_arr,
                                                        color_rgba: text_color_u32,
                                                        aux_color_rgba: 0,
                                                        uv_rect,
                                                        radii_border: [0; 4],
                                                        kind_flags,
                                                        extra_param: 0,
                                                    };
                                                Self::push_primitive_coalesced(
                                                    batches,
                                                    active_batches,
                                                    &mut tail_state,
                                                    clip_entry,
                                                    glyph_prim,
                                                    false,
                                                    &mut coalesced_merges,
                                                );
                                                uploaded_instances += 1;
                                            } else {
                                                culled_instances += 1;
                                            }
                                        }
                                        LineGlyphSlot::ColorImage(img_slot)
                                        | LineGlyphSlot::TintedImage(img_slot)
                                            if img_slot.get_width() > 0
                                                && img_slot.get_height() > 0 =>
                                        {
                                            let gw: f32 = img_slot.get_width() as f32;
                                            let gh: f32 = img_slot.get_height() as f32;
                                            let glyph_y_off: f32 = glyph_baseline_v_offset(
                                                line_h_phys,
                                                style.get_font_size() * scale,
                                                gh,
                                                baseline_y,
                                            );
                                            let glyph_y: f32 = line_y + glyph_y_off;
                                            let glyph_quad: [f32; 4] = [draw_x, glyph_y, gw, gh];
                                            let uv_rect: [u16; 4] = img_slot.get_uv_rect();
                                            let cached_kind: u8 = match slot_kind {
                                                LineGlyphSlot::ColorImage(_) => 1,
                                                _ => 2,
                                            };
                                            if run_cache_ok {
                                                run_cache_ok = text_run_cache.push_recorded(
                                                    run_cache_start,
                                                    CachedGpuGlyph {
                                                        rel_x: draw_x - base_x_phys,
                                                        glyph_y_off,
                                                        w: gw,
                                                        h: gh,
                                                        uv_rect,
                                                        line_idx: line_idx as u16,
                                                        kind: cached_kind,
                                                    },
                                                );
                                            }
                                            if Self::quad_intersects_clip(glyph_quad, active_clip) {
                                                let prim_color: u32 = match slot_kind {
                                                    LineGlyphSlot::ColorImage(_) => {
                                                        color_emoji_tint_u32
                                                    }
                                                    _ => text_color_u32,
                                                };
                                                let kind_flags: u32 =
                                                    GpuPrimitiveInstance::pack_kind_flags(
                                                        PrimKind::ImageTexture,
                                                        1,
                                                        0,
                                                        tail_state.layer_id,
                                                    );
                                                let img_prim: GpuPrimitiveInstance =
                                                    GpuPrimitiveInstance {
                                                        rect: glyph_quad,
                                                        clip_rect: clip_arr,
                                                        color_rgba: prim_color,
                                                        aux_color_rgba: 0,
                                                        uv_rect,
                                                        radii_border: [0; 4],
                                                        kind_flags,
                                                        extra_param: 0,
                                                    };
                                                Self::push_primitive_coalesced(
                                                    batches,
                                                    active_batches,
                                                    &mut tail_state,
                                                    clip_entry,
                                                    img_prim,
                                                    false,
                                                    &mut coalesced_merges,
                                                );
                                                uploaded_instances += 1;
                                            } else {
                                                culled_instances += 1;
                                            }
                                        }
                                        _ => {}
                                    }
                                    pen_x += adv_phys;
                                }
                            }
                            let atlases_stable: bool = current_glyph_h == run_start_glyph_h
                                && gpu_glyph_atlas.get_shelf_reset_epoch() == run_start_glyph_epoch
                                && (current_img_w, current_img_h) == run_start_img_dims
                                && !needs_image_repack;
                            if run_cache_ok && atlases_stable {
                                text_run_cache.commit_record(
                                    tr_cache_key,
                                    line_h_phys,
                                    run_cache_start,
                                );
                            } else {
                                text_run_cache.abort_record(run_cache_start);
                            }
                            if needs_image_repack {
                                break;
                            }
                        } else {
                            let glyph_count: usize = if text.is_ascii() {
                                text.as_bytes()
                                    .iter()
                                    .filter(|byte_item: &&u8| **byte_item != b' ')
                                    .count()
                                    .max(1)
                            } else {
                                text.chars()
                                    .filter(|char_item: &char| *char_item != ' ')
                                    .count()
                                    .max(1)
                            };
                            let text_instance: GpuQuadInstance = GpuQuadInstance {
                                rect: run_quad,
                                clip: [
                                    active_clip.get_x(),
                                    active_clip.get_y(),
                                    active_clip.right(),
                                    active_clip.bottom(),
                                ],
                                color: style.get_color().to_f32_array(),
                                secondary_color: [0.0; 4],
                                radii: [0.0; 4],
                                stroke_or_blur: style.get_font_size() * scale,
                                angle_rad: 0.0,
                                kind: GpuPrimitiveKind::Glyph as u32,
                                reserved: glyph_count as u32,
                            };
                            Self::push_instance_coalesced(
                                batches,
                                active_batches,
                                &mut tail_state,
                                clip_entry,
                                text_instance,
                                &mut coalesced_merges,
                            );
                            uploaded_instances += 1;
                        }
                    }
                    DrawCommand::TextCaret {
                        text_rect,
                        content_rect,
                        text,
                        style,
                        caret_height,
                        color,
                        multiline,
                    } => {
                        if active_clip.get_width() <= 0.0 || active_clip.get_height() <= 0.0 {
                            culled_instances += 1;
                            continue;
                        }
                        let SoftwareRenderer {
                            font_provider,
                            glyph_atlas: cpu_atlas,
                            text_layout_cache,
                            measurer,
                            ..
                        } = readback;
                        let (max_w, width_key): (Option<f32>, u32) = if *multiline {
                            let width_val: f32 = text_rect.get_width().max(1.0);
                            (
                                Some(width_val),
                                ((width_val * 10.0).round() as u32).min(u32::MAX - 1),
                            )
                        } else {
                            (None, u32::MAX)
                        };
                        let use_native_metrics: bool = !font_provider.get_deterministic_only();
                        let key_hash: u64 = hash_text_layout_key(text, *style);
                        let layout_idx: u32 =
                            with_native_text_metrics(use_native_metrics, scale, || {
                                text_layout_cache.get_or_insert_with(key_hash, width_key, || {
                                    measurer.measure(text, *style, max_w)
                                })
                            });
                        let layout_tail: Option<(&str, usize, f32)> = text_layout_cache
                            .get(layout_idx)
                            .and_then(|res: &TextLayoutResult| {
                                res.get_lines().last().map(|line: &TextLine| {
                                    (
                                        line.get_text().as_str(),
                                        res.get_lines().len(),
                                        res.get_line_height_px(),
                                    )
                                })
                            });
                        let quad: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
                            text,
                            layout_tail,
                            (*text_rect, *content_rect),
                            *style,
                            (*caret_height, scale, *multiline),
                            Some(cpu_atlas),
                            Some(font_provider),
                        );
                        if !Self::quad_intersects_clip(quad, active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        let inst: GpuQuadInstance = GpuQuadInstance {
                            rect: quad,
                            clip: clip_arr,
                            color: color.to_f32_array(),
                            secondary_color: [0.0; 4],
                            radii: [0.5 * scale; 4],
                            stroke_or_blur: 0.0,
                            angle_rad: 0.0,
                            kind: GpuPrimitiveKind::RoundedRect as u32,
                            reserved: 0,
                        };
                        Self::push_instance_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            inst,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::Image {
                        rect,
                        buffer,
                        radius,
                        opacity,
                    } => {
                        let eff_op: f32 = opacity.clamp(0.0, 1.0);
                        if eff_op <= 0.001 {
                            culled_instances += 1;
                            continue;
                        }
                        let snapped: Rect = snap_physical_rect(*rect, scale);
                        let quad: [f32; 4] = [
                            snapped.get_x(),
                            snapped.get_y(),
                            snapped.get_width(),
                            snapped.get_height(),
                        ];
                        if !Self::quad_intersects_clip(quad, active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        let uv_rect: [u16; 4] = gpu_image_atlas
                            .insert_or_get_with_max_dim(
                                buffer.get_width(),
                                buffer.get_height(),
                                buffer.get_pixels().as_ref(),
                                img_slot_cap,
                            )
                            .map_or([0, 0, u16::MAX, u16::MAX], |slot: GpuImagePlacement| {
                                slot.get_uv_rect()
                            });
                        if gpu_image_atlas.get_shelf_reset_epoch() != attempt_img_reset_epoch {
                            if emitted_image_in_attempt && repack_attempt < 3 {
                                needs_image_repack = true;
                                break;
                            }
                            attempt_img_reset_epoch = gpu_image_atlas.get_shelf_reset_epoch();
                        }
                        emitted_image_in_attempt = true;
                        let next_img_w: u32 = gpu_image_atlas.get_width();
                        let next_img_h: u32 = gpu_image_atlas.get_height();
                        if (next_img_w != current_img_w || next_img_h != current_img_h)
                            && next_img_w > 0
                            && next_img_h > 0
                        {
                            Self::rescale_emitted_image_uvs(
                                batches.as_mut_slice(),
                                *active_batches,
                                (current_img_w, current_img_h),
                                (next_img_w, next_img_h),
                            );
                            current_img_w = next_img_w;
                            current_img_h = next_img_h;
                        }
                        let radius_cap: f32 = GpuPrimitiveInstance::corner_radius_cap(quad, 0, 0.0);
                        let img_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                            rect: quad,
                            clip_rect: [
                                active_clip.get_x(),
                                active_clip.get_y(),
                                active_clip.right(),
                                active_clip.bottom(),
                            ],
                            color_rgba: GpuPrimitiveInstance::pack_color_rgba8(
                                COLOR_WHITE.multiply_alpha(eff_op),
                            ),
                            aux_color_rgba: 0,
                            uv_rect,
                            radii_border: [
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_top_left() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_top_right() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_bottom_right() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_bottom_left() * scale).min(radius_cap),
                                ),
                            ],
                            kind_flags: GpuPrimitiveInstance::pack_kind_flags(
                                PrimKind::ImageTexture,
                                0,
                                0,
                                tail_state.layer_id,
                            ),
                            extra_param: 0,
                        };
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            img_prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::SharedImage {
                        rect,
                        width,
                        height,
                        pixels,
                        radius,
                        opacity,
                    } => {
                        let eff_op: f32 = opacity.clamp(0.0, 1.0);
                        if eff_op <= 0.001 {
                            culled_instances += 1;
                            continue;
                        }
                        let snapped: Rect = snap_physical_rect(*rect, scale);
                        let quad: [f32; 4] = [
                            snapped.get_x(),
                            snapped.get_y(),
                            snapped.get_width(),
                            snapped.get_height(),
                        ];
                        if !Self::quad_intersects_clip(quad, active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        let uv_rect: [u16; 4] = gpu_image_atlas
                            .insert_or_get_with_max_dim(
                                *width,
                                *height,
                                pixels.as_slice(),
                                img_slot_cap,
                            )
                            .map_or([0, 0, u16::MAX, u16::MAX], |slot: GpuImagePlacement| {
                                slot.get_uv_rect()
                            });
                        if gpu_image_atlas.get_shelf_reset_epoch() != attempt_img_reset_epoch {
                            if emitted_image_in_attempt && repack_attempt < 3 {
                                needs_image_repack = true;
                                break;
                            }
                            attempt_img_reset_epoch = gpu_image_atlas.get_shelf_reset_epoch();
                        }
                        emitted_image_in_attempt = true;
                        let next_img_w: u32 = gpu_image_atlas.get_width();
                        let next_img_h: u32 = gpu_image_atlas.get_height();
                        if (next_img_w != current_img_w || next_img_h != current_img_h)
                            && next_img_w > 0
                            && next_img_h > 0
                        {
                            Self::rescale_emitted_image_uvs(
                                batches.as_mut_slice(),
                                *active_batches,
                                (current_img_w, current_img_h),
                                (next_img_w, next_img_h),
                            );
                            current_img_w = next_img_w;
                            current_img_h = next_img_h;
                        }
                        let radius_cap: f32 = GpuPrimitiveInstance::corner_radius_cap(quad, 0, 0.0);
                        let img_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                            rect: quad,
                            clip_rect: [
                                active_clip.get_x(),
                                active_clip.get_y(),
                                active_clip.right(),
                                active_clip.bottom(),
                            ],
                            color_rgba: GpuPrimitiveInstance::pack_color_rgba8(
                                COLOR_WHITE.multiply_alpha(eff_op),
                            ),
                            aux_color_rgba: 0,
                            uv_rect,
                            radii_border: [
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_top_left() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_top_right() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_bottom_right() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_bottom_left() * scale).min(radius_cap),
                                ),
                            ],
                            kind_flags: GpuPrimitiveInstance::pack_kind_flags(
                                PrimKind::ImageTexture,
                                0,
                                0,
                                tail_state.layer_id,
                            ),
                            extra_param: 0,
                        };
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            img_prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::Circle {
                        center,
                        radius,
                        color,
                    } => {
                        let prim: GpuPrimitiveInstance = GpuPrimitiveInstance::from_circle_direct(
                            *center,
                            *radius,
                            *color,
                            clip_arr,
                            scale,
                            tail_state.layer_id,
                        );
                        if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::Line {
                        from,
                        to,
                        color,
                        width,
                    } => {
                        let prim: GpuPrimitiveInstance = GpuPrimitiveInstance::from_line_direct(
                            *from,
                            *to,
                            *color,
                            *width,
                            clip_arr,
                            scale,
                            tail_state.layer_id,
                        );
                        if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::DashedLine {
                        from,
                        to,
                        color,
                        width,
                        dash,
                    } => {
                        let _: usize =
                            dash.emit_segments(*from, *to, |seg_from: Point, seg_to: Point| {
                                let prim: GpuPrimitiveInstance =
                                    GpuPrimitiveInstance::from_line_direct(
                                        seg_from,
                                        seg_to,
                                        *color,
                                        *width,
                                        clip_arr,
                                        scale,
                                        tail_state.layer_id,
                                    );
                                if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                                    culled_instances += 1;
                                    return;
                                }
                                Self::push_primitive_coalesced(
                                    batches,
                                    active_batches,
                                    &mut tail_state,
                                    clip_entry,
                                    prim,
                                    false,
                                    &mut coalesced_merges,
                                );
                                uploaded_instances += 1;
                            });
                    }
                    DrawCommand::Triangle { p0, p1, p2, color } => {
                        let prim: GpuPrimitiveInstance = GpuPrimitiveInstance::from_triangle_direct(
                            *p0,
                            *p1,
                            *p2,
                            *color,
                            clip_arr,
                            scale,
                            tail_state.layer_id,
                        );
                        if !Self::quad_intersects_clip(prim.get_rect(), active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::SpriteRegion {
                        rect,
                        buffer,
                        src_rect,
                        tint,
                    } => {
                        let snapped: Rect = snap_physical_rect(*rect, scale);
                        let quad: [f32; 4] = [
                            snapped.get_x(),
                            snapped.get_y(),
                            snapped.get_width(),
                            snapped.get_height(),
                        ];
                        if !Self::quad_intersects_clip(quad, active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        let uv_rect: [u16; 4] = gpu_image_atlas
                            .insert_or_get_with_max_dim(
                                buffer.get_width(),
                                buffer.get_height(),
                                buffer.get_pixels().as_ref(),
                                img_slot_cap,
                            )
                            .map_or([0, 0, u16::MAX, u16::MAX], |slot: GpuImagePlacement| {
                                gpu_image_atlas.sub_uv_rect(
                                    slot,
                                    buffer.get_width(),
                                    buffer.get_height(),
                                    *src_rect,
                                )
                            });
                        if gpu_image_atlas.get_shelf_reset_epoch() != attempt_img_reset_epoch {
                            if emitted_image_in_attempt && repack_attempt < 3 {
                                needs_image_repack = true;
                                break;
                            }
                            attempt_img_reset_epoch = gpu_image_atlas.get_shelf_reset_epoch();
                        }
                        emitted_image_in_attempt = true;
                        let next_img_w: u32 = gpu_image_atlas.get_width();
                        let next_img_h: u32 = gpu_image_atlas.get_height();
                        if (next_img_w != current_img_w || next_img_h != current_img_h)
                            && next_img_w > 0
                            && next_img_h > 0
                        {
                            Self::rescale_emitted_image_uvs(
                                batches.as_mut_slice(),
                                *active_batches,
                                (current_img_w, current_img_h),
                                (next_img_w, next_img_h),
                            );
                            current_img_w = next_img_w;
                            current_img_h = next_img_h;
                        }
                        let sprite_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                            rect: quad,
                            clip_rect: [
                                active_clip.get_x(),
                                active_clip.get_y(),
                                active_clip.right(),
                                active_clip.bottom(),
                            ],
                            color_rgba: GpuPrimitiveInstance::pack_color_rgba8(*tint),
                            aux_color_rgba: 0,
                            uv_rect,
                            radii_border: [0; 4],
                            kind_flags: GpuPrimitiveInstance::pack_kind_flags(
                                PrimKind::ImageTexture,
                                0,
                                0,
                                tail_state.layer_id,
                            ),
                            extra_param: 0,
                        };
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            sprite_prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                    DrawCommand::ExternalSurface { rect, radius } => {
                        let snapped: Rect = snap_physical_rect(*rect, scale);
                        let quad: [f32; 4] = [
                            snapped.get_x(),
                            snapped.get_y(),
                            snapped.get_width(),
                            snapped.get_height(),
                        ];
                        if !Self::quad_intersects_clip(quad, active_clip) {
                            culled_instances += 1;
                            continue;
                        }
                        let radius_cap: f32 = GpuPrimitiveInstance::corner_radius_cap(quad, 0, 0.0);
                        let ext_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                            rect: quad,
                            clip_rect: [
                                active_clip.get_x(),
                                active_clip.get_y(),
                                active_clip.right(),
                                active_clip.bottom(),
                            ],
                            color_rgba: GpuPrimitiveInstance::pack_color_rgba8(COLOR_WHITE),
                            aux_color_rgba: 0,
                            uv_rect: [0, 0, u16::MAX, u16::MAX],
                            radii_border: [
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_top_left() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_top_right() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_bottom_right() * scale).min(radius_cap),
                                ),
                                GpuPrimitiveInstance::pack_u16_q4(
                                    (radius.get_bottom_left() * scale).min(radius_cap),
                                ),
                            ],
                            kind_flags: GpuPrimitiveInstance::pack_kind_flags(
                                PrimKind::ExternalGpuSurface,
                                0,
                                0,
                                tail_state.layer_id,
                            ),
                            extra_param: 0,
                        };
                        Self::push_primitive_coalesced(
                            batches,
                            active_batches,
                            &mut tail_state,
                            clip_entry,
                            ext_prim,
                            false,
                            &mut coalesced_merges,
                        );
                        uploaded_instances += 1;
                    }
                }
            }
            if needs_image_repack && repack_attempt < 3 {
                gpu_image_atlas.reset_for_frame_repack();
                current_img_w = gpu_image_atlas.get_width();
                current_img_h = gpu_image_atlas.get_height();
                continue;
            }
            break;
        }
        let prim_upload_bytes: usize =
            uploaded_instances.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
        let upload_bytes: usize = prim_upload_bytes;
        let acquired_slot: Option<(usize, u64)> = match resource_ring
            .acquire_staging(prim_upload_bytes, GpuUploadPriority::RequiredFrame)
        {
            GpuRingAcquireResult::Acquired {
                slot_index,
                fence_id,
                ..
            } => Some((slot_index, fence_id)),
            GpuRingAcquireResult::DeferredFrameRingFull
            | GpuRingAcquireResult::DroppedPrefetchRingFull => {
                let prev: u64 =
                    GpuResourceRing::next_monotonic_fence(resource_ring.get_completed_fence_id());
                let _: usize = resource_ring.complete_fence(prev);
                match resource_ring
                    .acquire_staging(prim_upload_bytes, GpuUploadPriority::RequiredFrame)
                {
                    GpuRingAcquireResult::Acquired {
                        slot_index,
                        fence_id,
                        ..
                    } => Some((slot_index, fence_id)),
                    GpuRingAcquireResult::DeferredFrameRingFull
                    | GpuRingAcquireResult::DroppedPrefetchRingFull => None,
                }
            }
        };
        if driver.get_surface_layer_handle() != 0 {
            let _: usize = gpu_glyph_atlas.flush_to_driver(driver);
        } else {
            gpu_glyph_atlas.get_mut_pending_dirty_rects().clear();
            gpu_glyph_atlas.set_needs_full_upload(false);
        }
        let active_slice: &[GpuBatch] = &batches[..(*active_batches).min(batches.len())];
        let submitted: usize =
            match driver.submit_batches(phys_w, phys_h, clear_color, active_slice) {
                Ok(submitted) => submitted,
                Err(error) => {
                    if let Some((slot_index, fence_id)) = acquired_slot {
                        Self::rollback_staging_acquisition(resource_ring, slot_index, fence_id);
                    }
                    return Err(error);
                }
            };
        let acquired_fence: u64 = acquired_slot.map_or(
            resource_ring.get_next_fence_id(),
            |(_, fence_id): (usize, u64)| fence_id,
        );
        *last_fence_id = acquired_fence;
        let hw_done: u64 = completed_gpu_fence();
        if driver.get_device_handle() != 0 && hw_done > 0 {
            let _: usize = resource_ring.complete_fence(hw_done.min(acquired_fence));
        } else {
            let retire_window: u64 = acquired_fence.saturating_sub(2);
            if retire_window > 0 {
                let _: usize = resource_ring.complete_fence(retire_window);
            }
        }
        *last_submitted_batches = submitted;
        *last_coalesced_merges = coalesced_merges;
        *last_culled_instances = culled_instances;
        *last_uploaded_instances = uploaded_instances;
        *last_uploaded_bytes = upload_bytes;
        *last_uploaded_primitive_bytes = prim_upload_bytes;
        *retained_clear_color = clear_color;
        *retained_batch_key = Some(RetainedHardwareBatchKey {
            glyph_atlas_rev: readback.get_glyph_atlas().get_revision(),
            gpu_glyph_atlas_rev: gpu_glyph_atlas.get_synced_revision(),
            glyph_shelf_reset_epoch: gpu_glyph_atlas.get_shelf_reset_epoch(),
            image_atlas_rev: gpu_image_atlas.get_revision(),
            image_shelf_reset_epoch: gpu_image_atlas.get_shelf_reset_epoch(),
            ..cache_key
        });
        let pixels: usize = if *enable_readback {
            let (_, px): (usize, usize) =
                readback.render_with_physical_size(display_list, damage, Some((phys_w, phys_h)));
            *cpu_readback_frames = cpu_readback_frames.saturating_add(1);
            *last_cpu_rgba_upload_bytes = (phys_w as usize)
                .saturating_mul(phys_h as usize)
                .saturating_mul(4);
            px
        } else {
            *direct_gpu_frames = direct_gpu_frames.saturating_add(1);
            *last_cpu_rgba_upload_bytes = 0;
            (phys_w as usize).saturating_mul(phys_h as usize)
        };
        Ok((submitted, pixels))
    }

    /// Converts `instance` into a 64-byte `GpuPrimitiveInstance` and appends it without allocating legacy 96-byte quad storage.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuBatch>` - Persistent batch pool vector.
    /// - `&mut usize` - Active batch watermark for the current frame.
    /// - `&mut GpuBatchCoalesceState` - Unclipped containment and layer metadata for the active tail batch.
    /// - `GpuClipEntry` - Active physical scissor and corner-free interior safe clip rectangle.
    /// - `GpuQuadInstance` - Instance data compiled into 64-byte `GpuPrimitiveInstance`.
    /// - `&mut usize` - Running counter of cross-clip batch splits avoided by coalescing.
    fn push_instance_coalesced(
        batches: &mut Vec<GpuBatch>,
        active_batches: &mut usize,
        tail_state: &mut GpuBatchCoalesceState,
        clip_entry: GpuClipEntry,
        instance: GpuQuadInstance,
        coalesced_merges: &mut usize,
    ) {
        let is_blur: bool = instance.kind == GpuPrimitiveKind::BackdropBlur as u32;
        let base_prim: GpuPrimitiveInstance =
            GpuPrimitiveInstance::from_quad_instance(&instance, 0, tail_state.layer_id);
        Self::push_primitive_coalesced(
            batches,
            active_batches,
            tail_state,
            clip_entry,
            base_prim,
            is_blur,
            coalesced_merges,
        );
    }

    /// Appends a 64-byte `GpuPrimitiveInstance` directly into the tail `GpuBatch` with zero legacy 96-byte `instances` duplication.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuBatch>` - Persistent batch pool vector.
    /// - `&mut usize` - Active batch watermark for the current frame.
    /// - `&mut GpuBatchCoalesceState` - Unclipped containment and layer metadata for the active tail batch.
    /// - `GpuClipEntry` - Active physical scissor and corner-free interior safe clip rectangle.
    /// - `GpuPrimitiveInstance` - Tightly packed 64-byte GPU primitive record.
    /// - `bool` - True when the primitive is a backdrop blur boundary.
    /// - `&mut usize` - Running counter of cross-clip batch splits avoided by coalescing.
    fn push_primitive_coalesced(
        batches: &mut Vec<GpuBatch>,
        active_batches: &mut usize,
        tail_state: &mut GpuBatchCoalesceState,
        clip_entry: GpuClipEntry,
        base_prim: GpuPrimitiveInstance,
        is_blur: bool,
        coalesced_merges: &mut usize,
    ) {
        let scissor: Rect = clip_entry.scissor;
        let quad_rect: [f32; 4] = base_prim.get_rect();
        let inst_unclipped: bool =
            !is_blur && Self::quad_inside_rect(quad_rect, clip_entry.safe_inner);
        let prim: GpuPrimitiveInstance = if inst_unclipped {
            base_prim
        } else {
            base_prim.with_rounded_clip_bits(clip_entry.rounded_clip_bits)
        };
        let count: usize = *active_batches;
        if count > 0 {
            let last: &mut GpuBatch = &mut batches[count - 1];
            if last.get_primitives().len() < MAX_QUADS_PER_BATCH
                && last.get_layer_id() == tail_state.layer_id
                && last.get_scroll_offset() == tail_state.scroll_offset
            {
                let last_scissor: Rect = last.get_scissor();
                let blur_boundary: bool = tail_state.has_backdrop_blur || is_blur;
                if last_scissor == scissor && !blur_boundary {
                    last.get_mut_primitives().push(prim);
                    tail_state.all_unclipped = tail_state.all_unclipped && inst_unclipped;
                    tail_state.bounds = Self::union_rect_quad(tail_state.bounds, quad_rect);
                    return;
                }
                if !blur_boundary
                    && inst_unclipped
                    && Self::quad_inside_rect(quad_rect, last_scissor)
                {
                    last.get_mut_primitives().push(prim);
                    tail_state.bounds = Self::union_rect_quad(tail_state.bounds, quad_rect);
                    *coalesced_merges += 1;
                    return;
                }
                if !blur_boundary
                    && tail_state.all_unclipped
                    && Self::rect_inside_rect(tail_state.bounds, scissor)
                {
                    last.set_scissor(scissor);
                    last.get_mut_primitives().push(prim);
                    tail_state.all_unclipped = inst_unclipped;
                    tail_state.bounds = Self::union_rect_quad(tail_state.bounds, quad_rect);
                    *coalesced_merges += 1;
                    return;
                }
            }
        }
        if count < batches.len() {
            let slot: &mut GpuBatch = &mut batches[count];
            slot.set_scissor(scissor);
            slot.set_scroll_offset(tail_state.scroll_offset);
            slot.set_layer_id(tail_state.layer_id);
            slot.get_mut_instances().clear();
            slot.get_mut_primitives().clear();
            slot.get_mut_primitives().push(prim);
        } else {
            let mut batch: GpuBatch = GpuBatch::default();
            batch.set_scissor(scissor);
            batch.set_scroll_offset(tail_state.scroll_offset);
            batch.set_layer_id(tail_state.layer_id);
            batch.get_mut_primitives().reserve(64);
            batch.get_mut_primitives().push(prim);
            batches.push(batch);
        }
        *active_batches = count + 1;
        tail_state.all_unclipped = inst_unclipped;
        tail_state.has_backdrop_blur = is_blur;
        tail_state.bounds = Rect::new(quad_rect[0], quad_rect[1], quad_rect[2], quad_rect[3]);
    }

    /// Rescales normalized V coordinates of already-emitted `GlyphAlpha8` primitives and pending line glyphs after mid-frame glyph atlas height growth.
    ///
    /// # Arguments
    ///
    /// - `&mut [GpuBatch]` - Active batch slice containing primitives already emitted in this frame.
    /// - `usize` - Number of active batches populated so far.
    /// - `&mut [(LineGlyphSlot, f32, i16, u16)]` - Pending placements collected for the current text line before growth.
    /// - `u32` - Atlas height before growth in texels.
    /// - `u32` - Atlas height after growth in texels.
    pub(crate) fn rescale_emitted_glyph_uvs(
        batches: &mut [GpuBatch],
        active_batches: usize,
        line_glyphs: &mut [(LineGlyphSlot, f32, i16, u16)],
        old_height: u32,
        new_height: u32,
    ) {
        if old_height == 0 || new_height == 0 || old_height == new_height {
            return;
        }
        let v_scale: f32 = (old_height as f32) / (new_height as f32);
        for batch in batches.iter_mut().take(active_batches) {
            for prim in batch.get_mut_primitives().iter_mut() {
                if prim.prim_kind() == PrimKind::GlyphAlpha8 {
                    let mut uv: [u16; 4] = prim.get_uv_rect();
                    uv[1] = (f32::from(uv[1]) * v_scale).round().clamp(0.0, 65535.0) as u16;
                    uv[3] = (f32::from(uv[3]) * v_scale).round().clamp(0.0, 65535.0) as u16;
                    prim.set_uv_rect(uv);
                }
            }
        }
        for (slot_kind, _, _, _) in line_glyphs.iter_mut() {
            if let LineGlyphSlot::Alpha(placement) = slot_kind {
                let mut uv: [u16; 4] = placement.get_uv_rect();
                uv[1] = (f32::from(uv[1]) * v_scale).round().clamp(0.0, 65535.0) as u16;
                uv[3] = (f32::from(uv[3]) * v_scale).round().clamp(0.0, 65535.0) as u16;
                placement.set_uv_rect(uv);
            }
        }
    }

    /// Rescales normalized UV coordinates of pending per-line image-atlas glyph placements after mid-line image atlas growth.
    ///
    /// # Arguments
    ///
    /// - `&mut [(LineGlyphSlot, f32, i16, u16)]` - Pending line glyph placements before emission.
    /// - `(u32, u32)` - Image atlas `(width, height)` before growth in texels.
    /// - `(u32, u32)` - Image atlas `(width, height)` after growth in texels.
    pub(crate) fn rescale_line_image_uvs(
        line_glyphs: &mut [(LineGlyphSlot, f32, i16, u16)],
        old_dims: (u32, u32),
        new_dims: (u32, u32),
    ) {
        let (old_w, old_h): (u32, u32) = old_dims;
        let (new_w, new_h): (u32, u32) = new_dims;
        if old_w == 0
            || old_h == 0
            || new_w == 0
            || new_h == 0
            || (old_w == new_w && old_h == new_h)
        {
            return;
        }
        let u_scale: f32 = (old_w as f32) / (new_w as f32);
        let v_scale: f32 = (old_h as f32) / (new_h as f32);
        for (slot_kind, _, _, _) in line_glyphs.iter_mut() {
            match slot_kind {
                LineGlyphSlot::ColorImage(placement) | LineGlyphSlot::TintedImage(placement) => {
                    let mut uv: [u16; 4] = placement.get_uv_rect();
                    uv[0] = (f32::from(uv[0]) * u_scale).round().clamp(0.0, 65535.0) as u16;
                    uv[1] = (f32::from(uv[1]) * v_scale).round().clamp(0.0, 65535.0) as u16;
                    uv[2] = (f32::from(uv[2]) * u_scale).round().clamp(0.0, 65535.0) as u16;
                    uv[3] = (f32::from(uv[3]) * v_scale).round().clamp(0.0, 65535.0) as u16;
                    placement.set_uv_rect(uv);
                }
                LineGlyphSlot::Space | LineGlyphSlot::Alpha(_) => {}
            }
        }
    }

    /// Rescales normalized UV coordinates of already-emitted `ImageTexture` primitives after mid-frame image atlas growth.
    ///
    /// # Arguments
    ///
    /// - `&mut [GpuBatch]` - Active batch slice containing primitives already emitted in this frame.
    /// - `usize` - Number of active batches populated so far.
    /// - `(u32, u32)` - Atlas `(width, height)` before growth in texels.
    /// - `(u32, u32)` - Atlas `(width, height)` after growth in texels.
    pub(crate) fn rescale_emitted_image_uvs(
        batches: &mut [GpuBatch],
        active_batches: usize,
        old_dims: (u32, u32),
        new_dims: (u32, u32),
    ) {
        let (old_w, old_h): (u32, u32) = old_dims;
        let (new_w, new_h): (u32, u32) = new_dims;
        if old_w == 0
            || old_h == 0
            || new_w == 0
            || new_h == 0
            || (old_w == new_w && old_h == new_h)
        {
            return;
        }
        let u_scale: f32 = (old_w as f32) / (new_w as f32);
        let v_scale: f32 = (old_h as f32) / (new_h as f32);
        for batch in batches.iter_mut().take(active_batches) {
            for prim in batch.get_mut_primitives().iter_mut() {
                if prim.prim_kind() == PrimKind::ImageTexture && prim.texture_slot() == 0 {
                    let mut uv: [u16; 4] = prim.get_uv_rect();
                    uv[0] = (f32::from(uv[0]) * u_scale).round().clamp(0.0, 65535.0) as u16;
                    uv[1] = (f32::from(uv[1]) * v_scale).round().clamp(0.0, 65535.0) as u16;
                    uv[2] = (f32::from(uv[2]) * u_scale).round().clamp(0.0, 65535.0) as u16;
                    uv[3] = (f32::from(uv[3]) * v_scale).round().clamp(0.0, 65535.0) as u16;
                    prim.set_uv_rect(uv);
                }
            }
        }
    }
}

/// Default construction for [`GpuTextRunCache`].
impl Default for GpuTextRunCache {
    /// Creates an empty set-associative glyph cache.
    ///
    /// # Returns
    ///
    /// - `Self` - Cache with a preallocated glyph slab.
    fn default() -> Self {
        Self {
            epoch: (0, 0, 0, 0, 0, 0, false),
            slots: Vec::new(),
            set_cursor: Vec::new(),
            glyphs: Vec::new(),
        }
    }
}

/// Inherent implementation of [`GpuTextRunCache`].
impl GpuTextRunCache {
    const NUM_SETS: usize = 512;
    const WAYS: usize = 4;
    const MAX_SLAB_GLYPHS: usize = 16_384;
    const MAX_RUN_GLYPHS: usize = 1024;

    /// Lazily allocates fixed-capacity slab tables on first recorded text run so steady-state updates never reallocate.
    #[inline]
    fn ensure_initialized(&mut self) {
        if self.get_slots().is_empty() {
            let slot_count: usize = Self::NUM_SETS * Self::WAYS;
            self.get_mut_slots()
                .resize(slot_count, GpuTextRunCacheSlot::default());
            self.get_mut_set_cursor().resize(Self::NUM_SETS, 0u8);
            self.get_mut_glyphs().reserve_exact(Self::MAX_SLAB_GLYPHS);
        }
    }

    /// Invalidates run slots and resets the slab without releasing capacity.
    #[inline]
    pub(crate) fn clear(&mut self) {
        for slot in self.get_mut_slots().iter_mut() {
            slot.valid = false;
        }
        self.get_mut_set_cursor().fill(0);
        self.get_mut_glyphs().clear();
    }

    /// Invalidates runs when rendering parameters change.
    ///
    /// # Arguments
    ///
    /// - `(u32, u32, u64, u32, u32, u64, bool)` - Next rendering epoch.
    #[inline]
    pub(crate) fn validate_epoch(&mut self, next_epoch: (u32, u32, u64, u32, u32, u64, bool)) {
        if *self.get_epoch() != next_epoch {
            let _: &mut Self = self.set_epoch(next_epoch);
            self.clear();
        }
    }

    /// Builds the cache key for a shaped text run.
    ///
    /// # Arguments
    ///
    /// - `&str` - Run contents.
    /// - `TextStyle` - Font and wrapping style.
    /// - `u32` - Font size in tenths.
    /// - `f32` - Available line width.
    ///
    /// # Returns
    ///
    /// - `GpuTextRunCacheKey` - Key for lookup or recording.
    #[inline]
    #[must_use]
    pub(crate) fn make_key(
        text: &str,
        style: TextStyle,
        size_tenths: u32,
        box_w: f32,
    ) -> GpuTextRunCacheKey {
        let mut h1: u64 = 0xcbf29ce484222325;
        let mut h2: u64 = 0x9e3779b97f4a7c15;
        for &b in text.as_bytes() {
            h1 ^= u64::from(b);
            h1 = h1.wrapping_mul(0x100000001b3);
            h2 = h2.rotate_left(7) ^ u64::from(b).wrapping_mul(0x517cc1b727220a95);
        }
        let family_bits: u32 = match style.get_family() {
            FontFamily::Sans => 0,
            FontFamily::Serif => 1,
            FontFamily::Monospace => 2,
        };
        let align_bits: u32 = match style.get_align() {
            TextAlign::Left => 0,
            TextAlign::Center => 1,
            TextAlign::Right => 2,
        };
        let overflow_bits: u32 = match style.get_overflow() {
            TextOverflow::Clip => 0,
            TextOverflow::Wrap => 1,
            TextOverflow::Ellipsis => 2,
        };
        let weight_bits: u32 = style.get_weight().numeric() as u32;
        let style_flags: u32 = family_bits
            | (u32::from(style.get_italic()) << 2)
            | (align_bits << 3)
            | (overflow_bits << 5)
            | (weight_bits << 8)
            | (u32::from(style.get_underline()) << 18)
            | (u32::from(style.get_strikethrough()) << 19);
        let max_lines: u16 = 0;
        let needs_w: bool = overflow_bits != 0 || align_bits != 0;
        GpuTextRunCacheKey {
            text_hash: h1,
            text_hash_hi: h2,
            text_len: text.len() as u32,
            size_tenths,
            style_flags,
            max_lines,
            letter_spacing_bits: style.get_letter_spacing().to_bits(),
            line_height_bits: style.get_line_height().to_bits(),
            box_w_bits: if needs_w { box_w.to_bits() } else { 0 },
        }
    }

    /// Locates the first slot of a cache set.
    ///
    /// # Arguments
    ///
    /// - `GpuTextRunCacheKey` - Identity of the shaped text run.
    ///
    /// # Returns
    ///
    /// - `usize` - First slot index.
    #[inline]
    #[must_use]
    fn set_base(key: GpuTextRunCacheKey) -> usize {
        let mixed: u64 = key
            .text_hash
            .wrapping_add(key.text_hash_hi.rotate_left(13))
            .wrapping_add((key.size_tenths as u64) << 17)
            .wrapping_add((key.style_flags as u64) << 29)
            .wrapping_add(key.box_w_bits as u64);
        (((mixed ^ (mixed >> 11)) as usize) & (Self::NUM_SETS - 1)) * Self::WAYS
    }

    /// Looks up the physical line height and recorded glyph span.
    ///
    /// # Arguments
    ///
    /// - `GpuTextRunCacheKey` - Identity of the shaped text run.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, &[CachedGpuGlyph])>` - Borrowed run on a hit, or `None` on a miss.
    #[inline]
    #[must_use]
    pub(crate) fn lookup(&self, key: GpuTextRunCacheKey) -> Option<(f32, &[CachedGpuGlyph])> {
        if self.get_slots().is_empty() {
            return None;
        }
        let base: usize = Self::set_base(key);
        for offset in 0..Self::WAYS {
            let slot: GpuTextRunCacheSlot = self.get_slots()[base + offset];
            if slot.valid && slot.key == key {
                let start: usize = slot.start as usize;
                let end: usize = start.saturating_add(slot.len as usize);
                if end <= self.get_glyphs().len() {
                    return Some((slot.line_h_phys, &self.get_glyphs()[start..end]));
                }
                return None;
            }
        }
        None
    }

    /// Reserves space for a run, recycling a full slab.
    ///
    /// # Returns
    ///
    /// - `usize` - First glyph offset for this recording.
    #[inline]
    #[must_use]
    pub(crate) fn begin_record(&mut self) -> usize {
        self.ensure_initialized();
        if self.get_glyphs().len().saturating_add(Self::MAX_RUN_GLYPHS) > Self::MAX_SLAB_GLYPHS {
            self.clear();
        }
        self.get_glyphs().len()
    }

    /// Appends one glyph if the run and slab both have room.
    ///
    /// # Arguments
    ///
    /// - `usize` - Slab offset returned by `begin_record`.
    /// - `CachedGpuGlyph` - Glyph to append.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the append succeeded.
    #[inline]
    #[must_use]
    pub(crate) fn push_recorded(&mut self, start: usize, glyph: CachedGpuGlyph) -> bool {
        let cur_len: usize = self.get_glyphs().len().saturating_sub(start);
        if cur_len >= Self::MAX_RUN_GLYPHS || self.get_glyphs().len() >= Self::MAX_SLAB_GLYPHS {
            return false;
        }
        self.get_mut_glyphs().push(glyph);
        true
    }

    /// Publishes a recorded run in its cache set.
    ///
    /// # Arguments
    ///
    /// - `GpuTextRunCacheKey` - Identity of the shaped text run.
    /// - `f32` - Line height in physical pixels.
    /// - `usize` - Slab offset returned by `begin_record`.
    #[inline]
    pub(crate) fn commit_record(
        &mut self,
        key: GpuTextRunCacheKey,
        line_h_phys: f32,
        start: usize,
    ) {
        let len: usize = self.get_glyphs().len().saturating_sub(start);
        if self.get_slots().is_empty() || len > (u16::MAX as usize) {
            self.get_mut_glyphs().truncate(start);
            return;
        }
        let base: usize = Self::set_base(key);
        let mut target_idx: Option<usize> = None;
        for offset in 0..Self::WAYS {
            let slot: GpuTextRunCacheSlot = self.get_slots()[base + offset];
            if !slot.valid || slot.key == key {
                target_idx = Some(base + offset);
                break;
            }
        }
        let idx: usize = match target_idx {
            Some(i) => i,
            None => {
                let set_idx: usize = base / Self::WAYS;
                let way: usize = (self.get_set_cursor()[set_idx] as usize) & (Self::WAYS - 1);
                self.get_mut_set_cursor()[set_idx] = ((way + 1) & (Self::WAYS - 1)) as u8;
                base + way
            }
        };
        self.get_mut_slots()[idx] = GpuTextRunCacheSlot {
            key,
            line_h_phys,
            start: start as u32,
            len: len as u16,
            valid: true,
        };
    }

    /// Discards an unfinished run without invalidating prior runs.
    ///
    /// # Arguments
    ///
    /// - `usize` - Slab offset returned by `begin_record`.
    #[inline]
    pub(crate) fn abort_record(&mut self, start: usize) {
        self.get_mut_glyphs().truncate(start);
    }
}
