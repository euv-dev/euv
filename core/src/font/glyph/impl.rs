use super::*;

/// Construction and compact 64-bit packing helpers for `GlyphKey`.
impl GlyphKey {
    /// Losslessly packs all `GlyphKey` fields into the low 41 bits of a `u64`, preserving lexicographical `(codepoint, size_tenths, bold, family, italic)` order.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Quantized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `u64` - Bijective 41-bit packed key representation (`0..2^41`).
    #[inline(always)]
    #[must_use]
    pub const fn pack_u64(&self) -> u64 {
        let Self {
            codepoint,
            size_tenths,
            bold,
            family,
            italic,
        } = *self;
        let family_bits: u64 = match family {
            FontFamily::Sans => 0,
            FontFamily::Serif => 1,
            FontFamily::Monospace => 2,
        };
        ((codepoint as u64) << 20)
            | ((size_tenths as u64) << 4)
            | ((bold as u64) << 3)
            | (family_bits << 1)
            | (italic as u64)
    }

    /// Builds a quantized `GlyphKey` from a character, pixel size, and font weight.
    ///
    /// # Arguments
    ///
    /// - `char` - Character to rasterize.
    /// - `f32` - Effective physical font size in pixels.
    /// - `FontWeight` - Font weight determining bold synthesis.
    ///
    /// # Returns
    ///
    /// - `Self` - Quantized cache key.
    #[must_use]
    pub fn from_style(codepoint: char, physical_size: f32, weight: FontWeight) -> Self {
        let safe_px: f32 = if physical_size.is_finite() {
            physical_size
        } else {
            GLYPH_MIN_PHYSICAL_PX
        };
        let clamped: f32 = safe_px.clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_ANALYTIC_MAX_PHYSICAL_PX);
        let size_tenths: u16 = (clamped * 10.0 + 0.5) as u16;
        Self::new(codepoint, size_tenths, weight.is_bold())
    }

    /// Builds a quantized `GlyphKey` capturing size, weight, monospace family, and italic slant from `style`.
    ///
    /// # Arguments
    ///
    /// - `char` - Character to rasterize.
    /// - `f32` - Effective physical font size in pixels.
    /// - `TextStyle` - Active typography style.
    ///
    /// # Returns
    ///
    /// - `Self` - Quantized cache key distinguishing sans, monospace, bold, and italic faces.
    #[must_use]
    pub fn from_text_style(codepoint: char, physical_size: f32, style: TextStyle) -> Self {
        let safe_px: f32 = if physical_size.is_finite() {
            physical_size
        } else {
            GLYPH_MIN_PHYSICAL_PX
        };
        let clamped: f32 = safe_px.clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_ANALYTIC_MAX_PHYSICAL_PX);
        let size_tenths: u16 = (clamped * 10.0 + 0.5) as u16;
        Self {
            codepoint,
            size_tenths,
            bold: style.get_weight().is_bold(),
            family: style.get_family(),
            italic: style.get_italic(),
        }
    }

    /// Returns the decoded physical font size in pixels represented by `size_tenths`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Quantized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `f32` - Physical glyph size in pixels.
    #[must_use]
    pub fn physical_size_px(&self) -> f32 {
        (self.get_size_tenths() as f32) * 0.1
    }

    /// Returns `true` when the requested physical size exceeds `GLYPH_DIRECT_RASTER_MAX_PX` (`512px`) and routes through analytic SDF reconstruction.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Quantized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when gigantic-scale analytic SDF reconstruction applies.
    #[must_use]
    pub fn uses_analytic_sdf_fallback(&self) -> bool {
        self.physical_size_px() > GLYPH_DIRECT_RASTER_MAX_PX
    }

    /// Returns a cloned key re-sized to `target_physical_px` while preserving codepoint, weight, monospace, and italic flags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source glyph lookup key.
    /// - `f32` - Replacement physical pixel size.
    ///
    /// # Returns
    ///
    /// - `Self` - Resized glyph key.
    #[must_use]
    pub fn with_physical_size(&self, target_physical_px: f32) -> Self {
        let safe_px: f32 = if target_physical_px.is_finite() {
            target_physical_px
        } else {
            GLYPH_MIN_PHYSICAL_PX
        };
        let clamped: f32 = safe_px.clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_ANALYTIC_MAX_PHYSICAL_PX);
        let size_tenths: u16 = (clamped * 10.0 + 0.5) as u16;
        Self {
            codepoint: self.get_codepoint(),
            size_tenths,
            bold: self.get_bold(),
            family: self.get_family(),
            italic: self.get_italic(),
        }
    }
}

/// Single-register 64-bit equality comparison for `GlyphKey`.
impl PartialEq for GlyphKey {
    /// Compares two glyph keys via their bijective 64-bit packed integer representation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left glyph key.
    /// - `&Self` - Right glyph key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all glyph key fields match.
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.pack_u64() == other.pack_u64()
    }
}

/// Single-register 64-bit partial ordering for `GlyphKey`.
impl PartialOrd for GlyphKey {
    /// Compares two glyph keys via their order-preserving packed 64-bit integers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left glyph key.
    /// - `&Self` - Right glyph key.
    ///
    /// # Returns
    ///
    /// - `Option<core::cmp::Ordering>` - Total lexicographical ordering of the two keys.
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Single-register 64-bit total ordering for `GlyphKey`.
impl Ord for GlyphKey {
    /// Compares two glyph keys via their order-preserving packed 64-bit integers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left glyph key.
    /// - `&Self` - Right glyph key.
    ///
    /// # Returns
    ///
    /// - `core::cmp::Ordering` - Lexicographical ordering across `(codepoint, size_tenths, bold, monospace, italic)`.
    #[inline(always)]
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.pack_u64().cmp(&other.pack_u64())
    }
}

/// Single-word 64-bit hashing for `GlyphKey`.
impl Hash for GlyphKey {
    /// Feeds the single bijective 64-bit packed glyph key directly to `state`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Quantized glyph lookup key.
    /// - `&mut HasherType` - Target hasher state.
    #[inline(always)]
    fn hash<HasherType>(&self, state: &mut HasherType)
    where
        HasherType: Hasher,
    {
        state.write_u64(self.pack_u64());
    }
}

/// Pixel format inspection and subpixel advance helpers for `RasterizedGlyph`.
impl RasterizedGlyph {
    /// Returns `true` when `coverage` stores packed straight RGBA8 color pixels (`width * height * 4` bytes) rather than monochrome alpha8 coverage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Rasterized glyph bitmap reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when this glyph carries full-color RGBA8 pixel data.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub fn is_color_rgba(&self) -> bool {
        let px_count: usize =
            (self.get_width() as usize).saturating_mul(self.get_height() as usize);
        px_count > 0 && self.get_coverage().len() == px_count.saturating_mul(4)
    }

    /// Returns the exact fractional horizontal advance width in physical pixels (`advance_q4 / 16.0` when populated, else `advance as f32`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Rasterized glyph bitmap reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Fractional horizontal advance in physical pixels matching text layout.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub fn advance_px(&self) -> f32 {
        let q4: u32 = self.get_advance_q4();
        if q4 > 0 {
            (q4 as f32) * GLYPH_ADVANCE_Q4_INV
        } else {
            self.get_advance() as f32
        }
    }

    /// Attaches exact Q28.4 subpixel horizontal advance and horizontal `bearing_x` offset to this glyph.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source rasterized glyph.
    /// - `f32` - Exact horizontal advance in physical pixels.
    /// - `i16` - Signed horizontal left-side bearing shift in physical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated glyph carrying subpixel advance and bearing metadata.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub fn with_subpixel_metrics(mut self, advance_px: f32, bearing_x: i16) -> Self {
        let clamped_adv: f32 = if advance_px.is_finite() && advance_px > 0.0 {
            advance_px
        } else {
            0.0
        };
        let q4: u32 = (clamped_adv * GLYPH_ADVANCE_Q4_SCALE).round().max(0.0) as u32;
        let Self {
            advance_q4: adv_slot,
            bearing_x: bearing_slot,
            ..
        } = &mut self;
        *adv_slot = q4;
        *bearing_slot = bearing_x;
        self
    }

    /// Attaches pre-encoded Q28.4 subpixel advance and horizontal `bearing_x` offset to this glyph.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source rasterized glyph.
    /// - `u32` - Horizontal advance encoded in `1/16 px` units.
    /// - `i16` - Signed horizontal left-side bearing shift in physical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated glyph carrying pre-encoded subpixel advance and bearing metadata.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub fn with_advance_q4_and_bearing(mut self, advance_q4: u32, bearing_x: i16) -> Self {
        let Self {
            advance_q4: adv_slot,
            bearing_x: bearing_slot,
            ..
        } = &mut self;
        *adv_slot = advance_q4;
        *bearing_slot = bearing_x;
        self
    }

    /// Attaches the physical-pixel distance from the top of this glyph bitmap to its typographic baseline.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source rasterized glyph.
    /// - `u16` - Distance in physical pixels from bitmap top to typographic baseline.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated glyph carrying baseline alignment metadata.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub fn with_baseline_y(mut self, baseline_y: u16) -> Self {
        let Self {
            baseline_y: base_slot,
            ..
        } = &mut self;
        *base_slot = baseline_y;
        self
    }

    /// Attaches pre-encoded Q28.4 subpixel advance, horizontal `bearing_x`, and `baseline_y` in one call.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source rasterized glyph.
    /// - `u32` - Horizontal advance encoded in `1/16 px` units.
    /// - `i16` - Signed horizontal left-side bearing shift in physical pixels.
    /// - `u16` - Distance in physical pixels from bitmap top to typographic baseline.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated glyph carrying full horizontal and vertical typographic placement metrics.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub fn with_metrics(mut self, advance_q4: u32, bearing_x: i16, baseline_y: u16) -> Self {
        let Self {
            advance_q4: adv_slot,
            bearing_x: bearing_slot,
            baseline_y: base_slot,
            ..
        } = &mut self;
        *adv_slot = advance_q4;
        *bearing_slot = bearing_x;
        *base_slot = baseline_y;
        self
    }

    /// Computes the canonical physical-pixel distance from a line box's top edge to its shared typographic baseline.
    ///
    /// # Arguments
    ///
    /// - `f32` - Physical line box height in pixels.
    /// - `f32` - Physical font size in pixels.
    ///
    /// # Returns
    ///
    /// - `f32` - Rounded physical-pixel offset from line top to the canonical typographic baseline.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub fn canonical_line_baseline_offset(line_h_phys: f32, font_size_phys: f32) -> f32 {
        canonical_line_baseline_offset(line_h_phys, font_size_phys)
    }

    /// Computes the physical-pixel vertical offset from a line box's top edge to the top of this glyph bitmap, aligning its baseline with `canonical_line_baseline_offset` when `baseline_y > 0`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Rasterized glyph bitmap reference.
    /// - `f32` - Physical line box height in pixels.
    /// - `f32` - Physical font size in pixels.
    ///
    /// # Returns
    ///
    /// - `f32` - Vertical pixel offset from the line top to place this glyph bitmap.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub fn line_y_offset(&self, line_h_phys: f32, font_size_phys: f32) -> f32 {
        let baseline: u16 = self.get_baseline_y();
        if baseline > 0 {
            canonical_line_baseline_offset(line_h_phys, font_size_phys) - (baseline as f32)
        } else {
            ((line_h_phys - (self.get_height() as f32)) * 0.5).round()
        }
    }

    /// Decodes a binary glyph packet emitted by the Android JNI `EuvNativeBridge` (v3 20-byte header with `baseline_y`, v2 16-byte header, or legacy v1 12-byte header).
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw little-endian header and alpha8 or straight RGBA8 pixel payload bytes.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Decoded rasterized glyph with subpixel advance, horizontal bearing, and baseline metrics when valid.
    #[must_use]
    pub fn decode_android_bridge_bytes(raw: &[u8]) -> Option<Self> {
        if raw.len() < 12 {
            return None;
        }
        let out_w: u32 = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        let out_h: u32 = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
        let metric: u32 = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]);
        let needed: usize = (out_w as usize).saturating_mul(out_h as usize);
        let rgba_needed: usize = needed.saturating_mul(4);
        if out_w == 0 || out_h == 0 || needed == 0 {
            return None;
        }
        if raw.len() >= 16 {
            let bearing_x: i16 = i16::from_le_bytes([raw[12], raw[13]]);
            let flags: u16 = u16::from_le_bytes([raw[14], raw[15]]);
            let is_color: bool = (flags & 1) != 0;
            let has_baseline_v3: bool = (flags & 2) != 0;
            if has_baseline_v3 && raw.len() >= 20 {
                let baseline_y: u16 = u16::from_le_bytes([raw[16], raw[17]]);
                let expected_v3: usize = if is_color {
                    20 + rgba_needed
                } else {
                    20 + needed
                };
                if raw.len() == expected_v3 {
                    let adv_q4: u32 = metric.max(1);
                    let advance: u32 = (adv_q4.saturating_add(8) >> 4).max(1);
                    let payload: Vec<u8> = raw[20..expected_v3].to_vec();
                    return Some(
                        Self::new(out_w, out_h, advance, payload)
                            .with_metrics(adv_q4, bearing_x, baseline_y),
                    );
                }
            }
            let expected_v2: usize = if is_color {
                16 + rgba_needed
            } else {
                16 + needed
            };
            if raw.len() == expected_v2 {
                let adv_q4: u32 = metric.max(1);
                let advance: u32 = (adv_q4.saturating_add(8) >> 4).max(1);
                let payload: Vec<u8> = raw[16..expected_v2].to_vec();
                return Some(
                    Self::new(out_w, out_h, advance, payload)
                        .with_advance_q4_and_bearing(adv_q4, bearing_x),
                );
            }
        }
        if raw.len() == 12 + rgba_needed {
            let rgba: Vec<u8> = raw[12..12 + rgba_needed].to_vec();
            return Some(Self::new(out_w, out_h, metric.max(1), rgba));
        }
        if raw.len() < 12 + needed {
            return None;
        }
        let coverage: Vec<u8> = raw[12..12 + needed].to_vec();
        Some(Self::new(out_w, out_h, metric.max(1), coverage))
    }
}

/// Static associated API wrappers on `GlyphKey`.
impl GlyphKey {
    /// Returns `true` when `ch` is a zero-width formatting control, variation selector, tag character, skin-tone modifier, or Unicode combining mark that extends the preceding grapheme cluster without adding horizontal advance.
    ///
    /// # Arguments
    ///
    /// - `char` - Unicode scalar value to classify.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `ch` is zero-width or combining.
    #[inline(always)]
    #[must_use]
    pub fn is_zero_width_or_combining(ch: char) -> bool {
        is_zero_width_or_combining(ch)
    }

    /// Returns `true` when `cluster` should render with color emoji presentation rather than monochrome text presentation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single extended grapheme cluster slice.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `cluster` is an emoji pictograph, flag, keycap, skin-tone, ZWJ, or VS16 emoji sequence.
    #[must_use]
    pub fn is_emoji_presentation_cluster(cluster: &str) -> bool {
        is_emoji_presentation_cluster(cluster)
    }

    /// Advances `byte_pos` to the exact UTF-8 byte boundary immediately following the extended grapheme cluster starting at `byte_pos`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 text string.
    /// - `usize` - Starting byte offset inside `text`.
    ///
    /// # Returns
    ///
    /// - `usize` - Exclusive ending byte offset of the grapheme cluster (`<= text.len()`).
    #[must_use]
    pub fn next_grapheme_boundary(text: &str, byte_pos: usize) -> usize {
        next_grapheme_boundary(text, byte_pos)
    }

    /// Converts a UTF-16 code-unit offset inside `text` into a valid UTF-8 byte boundary (snapping back when landing inside a surrogate pair).
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 text string.
    /// - `usize` - Zero-based UTF-16 code-unit offset.
    ///
    /// # Returns
    ///
    /// - `usize` - Corresponding UTF-8 byte offset in `0..=text.len()`.
    #[must_use]
    pub fn utf16_offset_to_utf8_byte(text: &str, utf16_units: usize) -> usize {
        utf16_offset_to_utf8_byte(text, utf16_units)
    }

    /// Computes deterministic logical advance width for one extended grapheme cluster under `style`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Extended grapheme cluster slice.
    /// - `TextStyle` - Active typography style.
    ///
    /// # Returns
    ///
    /// - `f32` - Advance width in logical pixels (`0.0` for invisible zero-width formatters).
    #[must_use]
    pub fn measure_grapheme_advance(cluster: &str, style: TextStyle) -> f32 {
        measure_grapheme_advance(cluster, style)
    }

    /// Computes deterministic logical advance width for a character under `style`.
    ///
    /// # Arguments
    ///
    /// - `char` - Character to measure.
    /// - `TextStyle` - Active typography style.
    ///
    /// # Returns
    ///
    /// - `f32` - Advance width in logical pixels.
    #[inline(always)]
    #[must_use]
    pub fn measure_char_advance(ch: char, style: TextStyle) -> f32 {
        measure_char_advance(ch, style)
    }
}
