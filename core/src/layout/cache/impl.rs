use super::*;

/// Construction helpers for `AvailableSpace`.
impl AvailableSpace {
    /// Creates root-level `AvailableSpace` matching the window viewport.
    ///
    /// # Arguments
    ///
    /// - `Size` - Logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `Self` - Root available space at `(0, 0)`.
    #[must_use]
    #[inline(always)]
    pub fn root(viewport: Size) -> Self {
        Self::new(
            viewport.get_width(),
            viewport.get_height(),
            viewport,
            0.0,
            0.0,
        )
    }

    /// Marks whether this node's auto width or height is stretched to fill the available slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source available space.
    /// - `bool` - Whether auto width stretches to `width`.
    /// - `bool` - Whether auto height stretches to `height`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated available space with stretch flags applied.
    #[must_use]
    #[inline(always)]
    pub fn with_stretch(mut self, stretch_width: bool, stretch_height: bool) -> Self {
        self.set_stretch_width(stretch_width);
        self.set_stretch_height(stretch_height);
        self
    }

    /// Checks whether this cached layout constraint matches `incoming` size, viewport, and stretch flags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previously cached layout constraint.
    /// - `Self` - Incoming layout constraint for the current pass.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when cached node dimensions can be reused without recomputing layout.
    #[must_use]
    #[inline(always)]
    pub(crate) fn can_reuse(&self, incoming: Self) -> bool {
        self.get_stretch_width() == incoming.get_stretch_width()
            && self.get_stretch_height() == incoming.get_stretch_height()
            && (self.get_width() - incoming.get_width()).abs() <= 0.01
            && (self.get_height() - incoming.get_height()).abs() <= 0.01
            && (self.get_viewport().get_width() - incoming.get_viewport().get_width()).abs() <= 0.01
            && (self.get_viewport().get_height() - incoming.get_viewport().get_height()).abs()
                <= 0.01
    }

    /// Checks whether this cached layout constraint shares the same logical origin as `incoming`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previously cached layout constraint.
    /// - `Self` - Incoming layout constraint for the current pass.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when subtree translation can be skipped completely.
    #[must_use]
    #[inline(always)]
    pub(crate) fn same_origin(&self, incoming: Self) -> bool {
        (self.get_origin_x() - incoming.get_origin_x()).abs() <= 0.001
            && (self.get_origin_y() - incoming.get_origin_y()).abs() <= 0.001
    }

    /// Encodes `stretch_width` and `stretch_height` into Taffy-style `(known_w, known_h)` values (`NaN` when unstretched).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source available space.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Pair of `(known_w, known_h)` with `f32::NAN` sentinel for unstretched axes.
    #[must_use]
    #[inline(always)]
    pub(crate) fn known_dimensions(&self) -> (f32, f32) {
        let known_w: f32 = if self.get_stretch_width() {
            self.get_width()
        } else {
            f32::NAN
        };
        let known_h: f32 = if self.get_stretch_height() {
            self.get_height()
        } else {
            f32::NAN
        };
        (known_w, known_h)
    }
}

/// Public read-only accessors for `SplitCacheStats`.
impl SplitCacheStats {
    /// Returns the number of O(1) measure cache hits in `SplitLayoutCache::measure_slots`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split cache diagnostics snapshot.
    ///
    /// # Returns
    ///
    /// - `u64` - Measure cache hit count.
    #[must_use]
    #[inline(always)]
    pub fn measure_hits(&self) -> u64 {
        let Self { measure_hits, .. } = self;
        *measure_hits
    }

    /// Returns the number of measure cache misses in `ComputeSize` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split cache diagnostics snapshot.
    ///
    /// # Returns
    ///
    /// - `u64` - Measure cache miss count.
    #[must_use]
    #[inline(always)]
    pub fn measure_misses(&self) -> u64 {
        let Self { measure_misses, .. } = self;
        *measure_misses
    }

    /// Returns the number of O(1) final layout cache hits in `SplitLayoutCache::final_slots`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split cache diagnostics snapshot.
    ///
    /// # Returns
    ///
    /// - `u64` - Final layout cache hit count.
    #[must_use]
    #[inline(always)]
    pub fn final_hits(&self) -> u64 {
        let Self { final_hits, .. } = self;
        *final_hits
    }

    /// Returns the number of final layout cache misses in `PerformLayout` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split cache diagnostics snapshot.
    ///
    /// # Returns
    ///
    /// - `u64` - Final layout cache miss count.
    #[must_use]
    #[inline(always)]
    pub fn final_misses(&self) -> u64 {
        let Self { final_misses, .. } = self;
        *final_misses
    }

    /// Returns the number of `Display::None` subtrees short-circuited in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split cache diagnostics snapshot.
    ///
    /// # Returns
    ///
    /// - `u64` - `Display::None` O(1) skip count.
    #[must_use]
    #[inline(always)]
    pub fn display_none_skips(&self) -> u64 {
        let Self {
            display_none_skips, ..
        } = self;
        *display_none_skips
    }

    /// Returns the number of text measurements served from `TextSizeCache` without invoking the measurer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split cache diagnostics snapshot.
    ///
    /// # Returns
    ///
    /// - `u64` - Interval or wrapped text cache hit count.
    #[must_use]
    #[inline(always)]
    pub fn text_interval_hits(&self) -> u64 {
        let Self {
            text_interval_hits, ..
        } = self;
        *text_interval_hits
    }

    /// Returns the number of text measurements that reused cached per-node text hashes without re-hashing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split cache diagnostics snapshot.
    ///
    /// # Returns
    ///
    /// - `u64` - Cached text hash reuse count.
    #[must_use]
    #[inline(always)]
    pub fn text_hash_reuses(&self) -> u64 {
        let Self {
            text_hash_reuses, ..
        } = self;
        *text_hash_reuses
    }
}

/// Bounded 2-way set-associative interval-aware text measurement cache operations.
impl TextSizeCache {
    /// Measures `(text, style, max_width)` using a precomputed `(hash_a, hash_b, text_len)` key without re-hashing `text`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable text-size cache.
    /// - `&str` - UTF-8 text string to measure on miss.
    /// - `(u64, u64, u32)` - Precomputed `(hash_a, hash_b, text_len)` identity of `text`.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum wrap width in logical pixels.
    /// - `CallbackFn` - Closure invoked only on a cache miss to compute exact bounding `Size`.
    ///
    /// # Returns
    ///
    /// - `TextSizeMeasurement` - Measured bounding size, unwrapped interval flag, and cache-hit flag.
    pub(crate) fn get_or_measure_hashed<CallbackFn>(
        &mut self,
        text: &str,
        text_key: (u64, u64, u32),
        style: TextStyle,
        max_width: Option<f32>,
        mut measure_fn: CallbackFn,
    ) -> TextSizeMeasurement
    where
        CallbackFn: FnMut(&str, TextStyle, Option<f32>) -> Size,
    {
        if text.is_empty() {
            let line_h: f32 = (style.get_font_size() * style.get_line_height()).max(1.0);
            return TextSizeMeasurement {
                size: Size::new(0.0, line_h),
                unwrapped: true,
                max_content_w: 0.0,
                cache_hit: true,
            };
        }
        let (hash_a, hash_b, text_len): (u64, u64, u32) = text_key;
        let style_key: TextStyleKey = Self::build_style_key(style);
        let style_mix: u64 = ((style_key.font_size_bits as u64) << 32)
            ^ ((style_key.line_height_bits as u64).rotate_left(17))
            ^ ((style_key.letter_spacing_bits as u64).rotate_left(41))
            ^ ((style_key.style_flags as u64).wrapping_mul(TEXT_HASH_PRIME_B));
        let set_index: usize = (((hash_a ^ style_mix).wrapping_mul(TEXT_HASH_FINAL_A) >> 16)
            as usize)
            & TEXT_SIZE_CACHE_SET_MASK;
        let base: usize = set_index * TEXT_SIZE_CACHE_WAYS;
        let Self { entries } = self;
        if entries.is_empty() {
            entries.resize(TEXT_SIZE_CACHE_SLOTS, TextSizeEntry::default());
        }
        let way0: TextSizeEntry = entries[base];
        if !Self::entry_key_matches(way0, hash_a, hash_b, text_len, style_key) {
            let way1: TextSizeEntry = entries[base + 1];
            if Self::entry_key_matches(way1, hash_a, hash_b, text_len, style_key) {
                entries[base] = way1;
                entries[base + 1] = way0;
            } else {
                entries[base + 1] = way0;
                entries[base] = TextSizeEntry {
                    hash_a,
                    hash_b,
                    text_len,
                    style_key,
                    entry_flags: 0,
                    min_content_w: 0.0,
                    max_content_w: 0.0,
                    single_line_h: 0.0,
                    none_w: 0.0,
                    none_h: 0.0,
                    last_max_w_bits: TEXT_SIZE_MAX_WIDTH_NONE_BITS,
                    last_wrapped_w: 0.0,
                    last_wrapped_h: 0.0,
                };
            }
        }
        let entry: &mut TextSizeEntry = &mut entries[base];
        let effective_limit: Option<f32> = match max_width {
            Some(width_val) if width_val.is_nan() => Some(0.0),
            other => other,
        };
        let max_w_bits: u32 = match effective_limit {
            Some(span_width) => Self::normalize_f32_bits(span_width),
            None => TEXT_SIZE_MAX_WIDTH_NONE_BITS,
        };
        match style.get_overflow() {
            TextOverflow::Clip => {
                if (entry.entry_flags & TEXT_SIZE_ENTRY_HAS_UNWRAPPED) != 0 {
                    return TextSizeMeasurement {
                        size: Size::new(entry.max_content_w, entry.single_line_h),
                        unwrapped: true,
                        max_content_w: entry.max_content_w,
                        cache_hit: true,
                    };
                }
                let measured: Size = measure_fn(text, style, None);
                entry.min_content_w = measured.get_width();
                entry.max_content_w = measured.get_width();
                entry.single_line_h = measured.get_height();
                entry.entry_flags |=
                    TEXT_SIZE_ENTRY_HAS_UNWRAPPED | TEXT_SIZE_ENTRY_HAS_MIN_CONTENT;
                TextSizeMeasurement {
                    size: measured,
                    unwrapped: true,
                    max_content_w: entry.max_content_w,
                    cache_hit: false,
                }
            }
            TextOverflow::Ellipsis => {
                let mut had_unwrapped: bool =
                    (entry.entry_flags & TEXT_SIZE_ENTRY_HAS_UNWRAPPED) != 0;
                if !had_unwrapped {
                    let unwrapped_sz: Size = measure_fn(text, style, None);
                    entry.max_content_w = unwrapped_sz.get_width();
                    entry.single_line_h = unwrapped_sz.get_height();
                    entry.entry_flags |= TEXT_SIZE_ENTRY_HAS_UNWRAPPED;
                    had_unwrapped = false;
                }
                let fits_untruncated: bool = match effective_limit {
                    None => true,
                    Some(limit) => limit <= 0.0 || entry.max_content_w <= limit + 0.5,
                };
                if fits_untruncated {
                    return TextSizeMeasurement {
                        size: Size::new(entry.max_content_w, entry.single_line_h),
                        unwrapped: true,
                        max_content_w: entry.max_content_w,
                        cache_hit: had_unwrapped,
                    };
                }
                if (entry.entry_flags & TEXT_SIZE_ENTRY_HAS_WRAPPED) != 0
                    && entry.last_max_w_bits == max_w_bits
                {
                    return TextSizeMeasurement {
                        size: Size::new(entry.last_wrapped_w, entry.last_wrapped_h),
                        unwrapped: false,
                        max_content_w: entry.max_content_w,
                        cache_hit: true,
                    };
                }
                let measured: Size = measure_fn(text, style, effective_limit);
                entry.last_max_w_bits = max_w_bits;
                entry.last_wrapped_w = measured.get_width();
                entry.last_wrapped_h = measured.get_height();
                entry.entry_flags |= TEXT_SIZE_ENTRY_HAS_WRAPPED;
                TextSizeMeasurement {
                    size: measured,
                    unwrapped: false,
                    max_content_w: entry.max_content_w,
                    cache_hit: false,
                }
            }
            TextOverflow::Wrap => {
                let active_limit: Option<f32> =
                    effective_limit.filter(|weight_val: &f32| *weight_val > 0.0);
                let Some(limit) = active_limit else {
                    if (entry.entry_flags & TEXT_SIZE_ENTRY_HAS_NONE) != 0 {
                        return TextSizeMeasurement {
                            size: Size::new(entry.none_w, entry.none_h),
                            unwrapped: true,
                            max_content_w: entry.none_w,
                            cache_hit: true,
                        };
                    }
                    let measured: Size = measure_fn(text, style, None);
                    entry.none_w = measured.get_width();
                    entry.none_h = measured.get_height();
                    entry.entry_flags |= TEXT_SIZE_ENTRY_HAS_NONE;
                    if !Self::has_line_edge_spaces(text) {
                        entry.max_content_w = measured.get_width();
                        entry.single_line_h = measured.get_height();
                        entry.entry_flags |= TEXT_SIZE_ENTRY_HAS_UNWRAPPED;
                    }
                    return TextSizeMeasurement {
                        size: measured,
                        unwrapped: true,
                        max_content_w: measured.get_width(),
                        cache_hit: false,
                    };
                };
                if (entry.entry_flags & TEXT_SIZE_ENTRY_HAS_UNWRAPPED) != 0
                    && (limit >= entry.max_content_w
                        || ((entry.entry_flags & TEXT_SIZE_ENTRY_HAS_MIN_CONTENT) != 0
                            && (entry.min_content_w - entry.max_content_w).abs() <= 0.001))
                {
                    return TextSizeMeasurement {
                        size: Size::new(entry.max_content_w, entry.single_line_h),
                        unwrapped: true,
                        max_content_w: entry.max_content_w,
                        cache_hit: true,
                    };
                }
                if (entry.entry_flags & TEXT_SIZE_ENTRY_HAS_WRAPPED) != 0
                    && entry.last_max_w_bits == max_w_bits
                {
                    let known_max: f32 = if (entry.entry_flags & TEXT_SIZE_ENTRY_HAS_UNWRAPPED) != 0
                    {
                        entry.max_content_w
                    } else {
                        f32::INFINITY
                    };
                    return TextSizeMeasurement {
                        size: Size::new(entry.last_wrapped_w, entry.last_wrapped_h),
                        unwrapped: false,
                        max_content_w: known_max,
                        cache_hit: true,
                    };
                }
                let measured: Size = measure_fn(text, style, Some(limit));
                let line_h: f32 = (style.get_font_size() * style.get_line_height()).max(1.0);
                let expected_h: f32 = (Self::count_raw_lines(text) as f32) * line_h;
                if (measured.get_height() - expected_h).abs() <= 0.01 {
                    entry.max_content_w = measured.get_width();
                    entry.single_line_h = measured.get_height();
                    entry.entry_flags |= TEXT_SIZE_ENTRY_HAS_UNWRAPPED;
                    if measured.get_width() > limit.max(1.0) + WRAP_WIDTH_EPSILON + 0.05 {
                        entry.min_content_w = measured.get_width();
                        entry.entry_flags |= TEXT_SIZE_ENTRY_HAS_MIN_CONTENT;
                    }
                    TextSizeMeasurement {
                        size: measured,
                        unwrapped: true,
                        max_content_w: entry.max_content_w,
                        cache_hit: false,
                    }
                } else {
                    entry.last_max_w_bits = max_w_bits;
                    entry.last_wrapped_w = measured.get_width();
                    entry.last_wrapped_h = measured.get_height();
                    entry.entry_flags |= TEXT_SIZE_ENTRY_HAS_WRAPPED;
                    if limit <= 1.01 {
                        entry.min_content_w = measured.get_width();
                        entry.entry_flags |= TEXT_SIZE_ENTRY_HAS_MIN_CONTENT;
                    }
                    let known_max: f32 = if (entry.entry_flags & TEXT_SIZE_ENTRY_HAS_UNWRAPPED) != 0
                    {
                        entry.max_content_w
                    } else {
                        f32::INFINITY
                    };
                    TextSizeMeasurement {
                        size: measured,
                        unwrapped: false,
                        max_content_w: known_max,
                        cache_hit: false,
                    }
                }
            }
        }
    }

    /// Computes two independent 64-bit hashes over `bytes` in a single 8-byte-chunked pass.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - UTF-8 input bytes.
    ///
    /// # Returns
    ///
    /// - `(u64, u64)` - Pair of independent 64-bit hashes with avalanche mixing.
    #[inline(always)]
    pub(crate) fn hash_text_128(bytes: &[u8]) -> (u64, u64) {
        let len: usize = bytes.len();
        let len_u64: u64 = len as u64;
        let mut h1: u64 = TEXT_HASH_SEED_A ^ len_u64;
        let mut h2: u64 = TEXT_HASH_SEED_B ^ len_u64.wrapping_mul(TEXT_HASH_PRIME_B);
        let mut offset: usize = 0;
        while offset + 8 <= len {
            let word: u64 = u64::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
                bytes[offset + 4],
                bytes[offset + 5],
                bytes[offset + 6],
                bytes[offset + 7],
            ]);
            h1 = (h1 ^ word).wrapping_mul(TEXT_HASH_PRIME_A);
            h2 = (h2.rotate_left(27) ^ word).wrapping_mul(TEXT_HASH_PRIME_B);
            offset += 8;
        }
        let mut tail: u64 = 0;
        let mut shift: u32 = 0;
        while offset < len {
            tail |= (bytes[offset] as u64) << shift;
            shift += 8;
            offset += 1;
        }
        h1 = (h1 ^ tail).wrapping_mul(TEXT_HASH_PRIME_A);
        h2 = (h2.rotate_left(27) ^ tail).wrapping_mul(TEXT_HASH_PRIME_B);
        h1 ^= h1 >> 33;
        h1 = h1.wrapping_mul(TEXT_HASH_FINAL_A);
        h1 ^= h1 >> 33;
        h2 ^= h2 >> 31;
        h2 = h2.wrapping_mul(TEXT_HASH_FINAL_B);
        h2 ^= h2 >> 31;
        (h1, h2)
    }

    /// Checks whether a cached `TextSizeEntry` matches the `(hash_a, hash_b, text_len, style_key)` key.
    ///
    /// # Arguments
    ///
    /// - `TextSizeEntry` - Candidate cache entry.
    /// - `u64` - Primary text hash.
    /// - `u64` - Secondary text hash.
    /// - `u32` - Text byte length.
    /// - `TextStyleKey` - Packed typography key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the entry is occupied and matches all key components.
    #[inline(always)]
    fn entry_key_matches(
        entry: TextSizeEntry,
        hash_a: u64,
        hash_b: u64,
        text_len: u32,
        style_key: TextStyleKey,
    ) -> bool {
        entry.style_key == style_key
            && entry.text_len == text_len
            && entry.hash_a == hash_a
            && entry.hash_b == hash_b
    }

    /// Packs a `TextStyle` into a compact `TextStyleKey` with `TEXT_SIZE_ENTRY_OCCUPIED` set.
    ///
    /// # Arguments
    ///
    /// - `TextStyle` - Source typography style.
    ///
    /// # Returns
    ///
    /// - `TextStyleKey` - Normalized typography key.
    #[inline(always)]
    fn build_style_key(style: TextStyle) -> TextStyleKey {
        TextStyleKey {
            font_size_bits: Self::normalize_f32_bits(style.get_font_size()),
            line_height_bits: Self::normalize_f32_bits(style.get_line_height()),
            letter_spacing_bits: Self::normalize_f32_bits(style.get_letter_spacing()),
            style_flags: Self::pack_style_flags(style),
        }
    }

    /// Counts explicit `\n`-delimited raw lines in `text`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Input UTF-8 string.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of raw lines (`>= 1`).
    #[inline(always)]
    fn count_raw_lines(text: &str) -> usize {
        let bytes: &[u8] = text.as_bytes();
        if !bytes.contains(&b'\n') {
            return 1;
        }
        let mut count: usize = 1;
        for &blue_val in bytes.iter() {
            if blue_val == b'\n' {
                count += 1;
            }
        }
        count
    }

    /// Checks whether any `\n`-delimited line in `text` begins or ends with an ASCII space.
    ///
    /// # Arguments
    ///
    /// - `&str` - Input UTF-8 string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when leading or trailing spaces could differentiate `None` vs wrapped widths.
    #[inline(always)]
    fn has_line_edge_spaces(text: &str) -> bool {
        let bytes: &[u8] = text.as_bytes();
        if bytes.is_empty() {
            return false;
        }
        if !bytes.contains(&b'\n') {
            return bytes[0] == b' ' || bytes[bytes.len() - 1] == b' ';
        }
        for line in text.split('\n') {
            let lb: &[u8] = line.as_bytes();
            if !lb.is_empty() && (lb[0] == b' ' || lb[lb.len() - 1] == b' ') {
                return true;
            }
        }
        false
    }

    /// Normalizes floating-point bits so `-0.0` and `+0.0` map identically.
    ///
    /// # Arguments
    ///
    /// - `f32` - Input scalar value.
    ///
    /// # Returns
    ///
    /// - `u32` - Normalized IEEE-754 bit pattern.
    #[inline(always)]
    fn normalize_f32_bits(value: f32) -> u32 {
        if value == 0.0 { 0 } else { value.to_bits() }
    }

    /// Packs layout-relevant discrete typography flags plus the occupied marker bit into `u16`.
    ///
    /// # Arguments
    ///
    /// - `TextStyle` - Source typography style.
    ///
    /// # Returns
    ///
    /// - `u16` - Packed flag bitfield with `TEXT_SIZE_ENTRY_OCCUPIED` set.
    #[inline(always)]
    fn pack_style_flags(style: TextStyle) -> u16 {
        let family_bits: u16 = match style.get_family() {
            FontFamily::Sans => 0,
            FontFamily::Monospace => 1,
            FontFamily::Serif => 2,
        };
        let weight_bits: u16 = match style.get_weight() {
            FontWeight::Light => 0,
            FontWeight::Normal => 1,
            FontWeight::Medium => 2,
            FontWeight::SemiBold => 3,
            FontWeight::Bold => 4,
        };
        let overflow_bits: u16 = match style.get_overflow() {
            TextOverflow::Wrap => 0,
            TextOverflow::Clip => 1,
            TextOverflow::Ellipsis => 2,
        };
        let italic_bit: u16 = if style.get_italic() { 1 } else { 0 };
        let native_bit: u16 = if native_text_metrics_enabled() { 1 } else { 0 };
        let scale_tenths: u16 = if native_bit != 0 {
            ((native_text_metrics_scale() * 10.0).round() as u16).min(0x3F)
        } else {
            0
        };
        TEXT_SIZE_ENTRY_OCCUPIED
            | family_bits
            | (weight_bits << 2)
            | (overflow_bits << 5)
            | (italic_bit << 7)
            | (native_bit << 8)
            | (scale_tenths << 9)
    }
}

/// Matching helpers for `MeasureCacheSlot`.
impl MeasureCacheSlot {
    /// Checks whether this LRU measure slot matches an incoming constraint and content generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate measure cache slot.
    /// - `AvailableSpace` - Incoming sizing constraint.
    /// - `u32` - Expected node `content_gen`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the cached measurement is guaranteed exact for `space`.
    #[must_use]
    #[inline(always)]
    pub(crate) fn matches(&self, space: AvailableSpace, expected_gen: u32) -> bool {
        let Self {
            occupied,
            known_w,
            known_h,
            avail_w,
            avail_h,
            viewport_w,
            viewport_h,
            min_avail_w,
            run_mode,
            content_gen,
            dep_flags,
            ..
        } = self;
        if !*occupied || *content_gen != expected_gen {
            return false;
        }
        let mode_compatible: bool = matches!(
            *run_mode,
            LayoutRunMode::ComputeSize | LayoutRunMode::PerformLayout
        );
        if !mode_compatible {
            return false;
        }
        let (in_kw, in_kh): (f32, f32) = space.known_dimensions();
        let kw_ok: bool = (known_w.is_nan() && in_kw.is_nan())
            || (!known_w.is_nan() && !in_kw.is_nan() && (*known_w - in_kw).abs() <= 0.01);
        if !kw_ok {
            return false;
        }
        let kh_ok: bool = (known_h.is_nan() && in_kh.is_nan())
            || (!known_h.is_nan() && !in_kh.is_nan() && (*known_h - in_kh).abs() <= 0.01);
        if !kh_ok {
            return false;
        }
        let in_aw: f32 = space.get_width();
        let aw_ok: bool = if (*dep_flags & LAYOUT_DEP_AVAIL_W) != 0 {
            (*avail_w - in_aw).abs() <= 0.01
        } else {
            in_aw >= *min_avail_w
        };
        if !aw_ok {
            return false;
        }
        if (*dep_flags & LAYOUT_DEP_AVAIL_H) != 0 && (*avail_h - space.get_height()).abs() > 0.01 {
            return false;
        }
        if (*dep_flags & LAYOUT_DEP_VIEWPORT) != 0 {
            let box_size: Size = space.get_viewport();
            if (*viewport_w - box_size.get_width()).abs() > 0.01
                || (*viewport_h - box_size.get_height()).abs() > 0.01
            {
                return false;
            }
        }
        true
    }
}

/// SoA layout cache, subtree-bounds, text-hash, and generation-stamped dedup operations.
impl SplitLayoutCache {
    /// Advances the layout pass epoch in O(1), clearing `invalidated_epochs` only on `u32` wrap-around.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    #[inline(always)]
    pub(crate) fn begin_pass(&mut self) {
        let Self {
            invalidated_epochs,
            pass_epoch,
            ..
        } = self;
        let next: u32 = pass_epoch.wrapping_add(1);
        if next == 0 {
            invalidated_epochs.fill(0);
            *pass_epoch = 1;
        } else {
            *pass_epoch = next;
        }
    }

    /// Advances the snapshot deduplication generation in O(1), clearing `snapshot_seen_gen` only on wrap-around.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    #[inline(always)]
    pub(crate) fn begin_snapshot_pass(&mut self) {
        let Self {
            snapshot_seen_gen,
            snapshot_gen,
            ..
        } = self;
        let next: u32 = snapshot_gen.wrapping_add(1);
        if next == 0 {
            snapshot_seen_gen.fill(0);
            *snapshot_gen = 1;
        } else {
            *snapshot_gen = next;
        }
    }

    /// Checks whether `node_id` has already been recorded in the active damage-tracking pass in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `node_id` was already recorded during the active pass.
    #[must_use]
    #[inline(always)]
    pub(crate) fn is_snapshot_seen(&self, node_id: NodeId) -> bool {
        let Self {
            snapshot_seen_gen,
            snapshot_gen,
            ..
        } = self;
        let idx: usize = node_id.as_usize();
        idx < snapshot_seen_gen.len() && snapshot_seen_gen[idx] == *snapshot_gen
    }

    /// Stamps `node_id` as recorded in the active damage-tracking pass in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `NodeId` - Target node handle.
    #[inline(always)]
    pub(crate) fn mark_snapshot_seen(&mut self, node_id: NodeId) {
        let Self {
            snapshot_seen_gen,
            snapshot_gen,
            ..
        } = self;
        let idx: usize = node_id.as_usize();
        if idx >= snapshot_seen_gen.len() {
            snapshot_seen_gen.resize(idx + 1, 0);
        }
        snapshot_seen_gen[idx] = *snapshot_gen;
    }

    /// Ensures all parallel SoA vectors cover `idx` and resets stale slot metadata when `node_gen` changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `NodeId` - Live scene node handle.
    /// - `bool` - Whether the node currently carries any `DIRTY_LAYOUT_PASS_MASK` bit.
    ///
    /// # Returns
    ///
    /// - `(usize, u32)` - Arena index and active `content_gen` for `node_id`.
    #[inline(always)]
    pub(crate) fn prepare_node(&mut self, node_id: NodeId, is_dirty: bool) -> (usize, u32) {
        let idx: usize = node_id.as_usize();
        let node_gen: u32 = node_id.get_generation();
        let Self {
            node_gens,
            content_gens,
            invalidated_epochs,
            measure_slots,
            final_slots,
            text_hashes,
            subtree_bounds,
            subtree_flags,
            snapshot_seen_gen,
            pass_epoch,
            ..
        } = self;
        if idx >= node_gens.len() {
            let new_len: usize = idx + 1;
            node_gens.resize(new_len, 0);
            content_gens.resize(new_len, 0);
            invalidated_epochs.resize(new_len, 0);
            measure_slots.resize(new_len, [MeasureCacheSlot::default(); MEASURE_CACHE_SLOTS]);
            final_slots.resize(new_len, None);
            text_hashes.resize(new_len, NodeTextHashSlot::default());
            subtree_bounds.resize(new_len, Rect::default());
            subtree_flags.resize(new_len, 0);
            snapshot_seen_gen.resize(new_len, 0);
        }
        if node_gens[idx] != node_gen {
            node_gens[idx] = node_gen;
            content_gens[idx] = 1;
            invalidated_epochs[idx] = *pass_epoch;
            measure_slots[idx] = [MeasureCacheSlot::default(); MEASURE_CACHE_SLOTS];
            final_slots[idx] = None;
            text_hashes[idx] = NodeTextHashSlot::default();
            subtree_bounds[idx] = Rect::default();
            subtree_flags[idx] = 0;
            return (idx, 1);
        }
        if is_dirty && invalidated_epochs[idx] != *pass_epoch {
            let wrapped: bool = content_gens[idx] == u32::MAX;
            let next_gen: u32 = content_gens[idx].wrapping_add(1).max(1);
            content_gens[idx] = next_gen;
            invalidated_epochs[idx] = *pass_epoch;
            if wrapped {
                measure_slots[idx] = [MeasureCacheSlot::default(); MEASURE_CACHE_SLOTS];
            }
            final_slots[idx] = None;
            return (idx, next_gen);
        }
        (idx, content_gens[idx])
    }

    /// Probes the 4-slot LRU `measure_slots[idx]` for a hit matching `(space, content_gen)` and promotes MRU.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `usize` - Node arena index.
    /// - `AvailableSpace` - Incoming sizing constraint.
    /// - `u32` - Active node `content_gen`.
    ///
    /// # Returns
    ///
    /// - `Option<(Size, u8, f32)>` - Cached `(size, dep_flags, min_avail_w)` on hit.
    #[inline(always)]
    pub(crate) fn lookup_measure(
        &mut self,
        idx: usize,
        space: AvailableSpace,
        content_gen: u32,
    ) -> Option<(Size, u8, f32)> {
        let Self { measure_slots, .. } = self;
        let slots: &mut [MeasureCacheSlot; MEASURE_CACHE_SLOTS] = &mut measure_slots[idx];
        for pos in 0..MEASURE_CACHE_SLOTS {
            if slots[pos].matches(space, content_gen) {
                let hit: MeasureCacheSlot = slots[pos];
                if pos > 0 {
                    let mut shift: usize = pos;
                    while shift > 0 {
                        slots[shift] = slots[shift - 1];
                        shift -= 1;
                    }
                    slots[0] = hit;
                }
                return Some((hit.size, hit.dep_flags, hit.min_avail_w));
            }
        }
        None
    }

    /// Inserts a newly measured `(space, size, dep_flags, min_avail_w)` into the front of `measure_slots[idx]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `usize` - Node arena index.
    /// - `AvailableSpace` - Constraint under which `size` was computed.
    /// - `LayoutRunMode` - Execution mode that produced this entry.
    /// - `u32` - Active node `content_gen`.
    /// - `(Size, u8, f32)` - Measured `(size, dep_flags, min_avail_w)` tuple.
    #[inline(always)]
    pub(crate) fn store_measure(
        &mut self,
        idx: usize,
        space: AvailableSpace,
        run_mode: LayoutRunMode,
        content_gen: u32,
        result: (Size, u8, f32),
    ) {
        let (size, dep_flags, min_avail_w): (Size, u8, f32) = result;
        let (known_w, known_h): (f32, f32) = space.known_dimensions();
        let box_size: Size = space.get_viewport();
        let new_slot: MeasureCacheSlot = MeasureCacheSlot {
            occupied: true,
            known_w,
            known_h,
            avail_w: space.get_width(),
            avail_h: space.get_height(),
            viewport_w: box_size.get_width(),
            viewport_h: box_size.get_height(),
            min_avail_w,
            run_mode,
            content_gen,
            dep_flags,
            size,
        };
        let Self { measure_slots, .. } = self;
        let slots: &mut [MeasureCacheSlot; MEASURE_CACHE_SLOTS] = &mut measure_slots[idx];
        slots[3] = slots[2];
        slots[2] = slots[1];
        slots[1] = slots[0];
        slots[0] = new_slot;
    }

    /// Reads the cached `FinalLayoutSlot` at `idx` when matching `content_gen`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split layout cache reference.
    /// - `usize` - Node arena index.
    /// - `u32` - Active node `content_gen`.
    ///
    /// # Returns
    ///
    /// - `Option<FinalLayoutSlot>` - Matching committed final layout slot, if valid.
    #[must_use]
    #[inline(always)]
    pub(crate) fn lookup_final(&self, idx: usize, content_gen: u32) -> Option<FinalLayoutSlot> {
        let Self { final_slots, .. } = self;
        let slot: FinalLayoutSlot = final_slots[idx]?;
        if slot.subtree_gen == content_gen {
            Some(slot)
        } else {
            None
        }
    }

    /// Reads the previous committed `FinalLayoutSlot` for `node_id` guarded only by live `NodeId::generation`, used for O(dirty + depth) boundary relayout before invalidation.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `Option<FinalLayoutSlot>` - Most recent committed `FinalLayoutSlot` for `node_id`, if valid.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn lookup_previous_final(&self, node_id: NodeId) -> Option<FinalLayoutSlot> {
        let idx: usize = node_id.as_usize();
        let Self {
            node_gens,
            final_slots,
            ..
        } = self;
        if idx < node_gens.len() && node_gens[idx] == node_id.get_generation() {
            final_slots[idx]
        } else {
            None
        }
    }

    /// Ensures all dense SoA cache vectors cover at least `len` arena slots in one upfront pass.
    ///
    /// # Arguments
    ///
    /// - `usize` - Required minimum arena slot length.
    pub(crate) fn ensure_len(&mut self, len: usize) {
        let Self {
            node_gens,
            content_gens,
            invalidated_epochs,
            measure_slots,
            final_slots,
            text_hashes,
            subtree_bounds,
            subtree_flags,
            snapshot_seen_gen,
            ..
        } = self;
        if len > node_gens.len() {
            node_gens.resize(len, 0);
            content_gens.resize(len, 0);
            invalidated_epochs.resize(len, 0);
            measure_slots.resize(len, [MeasureCacheSlot::default(); MEASURE_CACHE_SLOTS]);
            final_slots.resize(len, None);
            text_hashes.resize(len, NodeTextHashSlot::default());
            subtree_bounds.resize(len, Rect::default());
            subtree_flags.resize(len, 0);
            snapshot_seen_gen.resize(len, 0);
        }
    }

    /// Commits a single parallel-solved node directly into `SplitLayoutCache` without zeroing 4-slot measure arrays.
    ///
    /// # Arguments
    ///
    /// - `usize` - Arena slot index (`< node_gens.len()`).
    /// - `u32` - Live `NodeId::generation`.
    /// - `Option<FinalLayoutSlot>` - Optional committed final slot (its `subtree_gen` is stamped in place).
    /// - `Rect` - Computed subtree visual/hit bounds.
    /// - `bool` - Whether any direct child has non-zero `z_index`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn commit_parallel_slot(
        &mut self,
        idx: usize,
        node_gen: u32,
        slot_opt: Option<FinalLayoutSlot>,
        sub_bounds: Rect,
        has_nonzero_z: bool,
    ) {
        let Self {
            node_gens,
            content_gens,
            invalidated_epochs,
            measure_slots,
            final_slots,
            text_hashes,
            subtree_bounds,
            subtree_flags,
            pass_epoch,
            ..
        } = self;
        let next_gen: u32 = if node_gens[idx] != node_gen {
            node_gens[idx] = node_gen;
            content_gens[idx] = 1;
            invalidated_epochs[idx] = *pass_epoch;
            measure_slots[idx] = [MeasureCacheSlot::default(); MEASURE_CACHE_SLOTS];
            text_hashes[idx] = NodeTextHashSlot::default();
            1
        } else {
            let wrapped: bool = content_gens[idx] == u32::MAX;
            let bumped: u32 = content_gens[idx].wrapping_add(1).max(1);
            content_gens[idx] = bumped;
            invalidated_epochs[idx] = *pass_epoch;
            if wrapped {
                measure_slots[idx] = [MeasureCacheSlot::default(); MEASURE_CACHE_SLOTS];
            }
            bumped
        };
        if let Some(mut slot) = slot_opt {
            slot.subtree_gen = next_gen;
            let hidden: bool = slot.hidden;
            let space: AvailableSpace = slot.space;
            let size: Size = slot.size;
            let dep_flags: u8 = slot.dep_flags;
            let min_avail_w: f32 = slot.min_avail_w;
            final_slots[idx] = Some(slot);
            if !hidden {
                let (known_w, known_h): (f32, f32) = space.known_dimensions();
                let vp: Size = space.get_viewport();
                measure_slots[idx][0] = MeasureCacheSlot {
                    occupied: true,
                    known_w,
                    known_h,
                    avail_w: space.get_width(),
                    avail_h: space.get_height(),
                    viewport_w: vp.get_width(),
                    viewport_h: vp.get_height(),
                    min_avail_w,
                    run_mode: LayoutRunMode::PerformLayout,
                    content_gen: next_gen,
                    dep_flags,
                    size,
                };
            }
        } else {
            final_slots[idx] = None;
        }
        subtree_bounds[idx] = sub_bounds;
        subtree_flags[idx] = if has_nonzero_z {
            SUBTREE_FLAG_VALID | SUBTREE_FLAG_NONZERO_Z_CHILD
        } else {
            SUBTREE_FLAG_VALID
        };
    }

    /// Returns whether this cache was last synced against `root_id`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Active root node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `synced_root` matches `root_id` and is valid.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn has_synced_root(&self, root_id: NodeId) -> bool {
        let Self { synced_root, .. } = self;
        *synced_root == root_id && synced_root.is_valid()
    }

    /// Writes `slot` into `final_slots[idx]` without touching `measure_slots[idx]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `usize` - Node arena index.
    /// - `FinalLayoutSlot` - Committed final layout snapshot.
    #[inline(always)]
    pub(crate) fn store_final(&mut self, idx: usize, slot: FinalLayoutSlot) {
        let Self { final_slots, .. } = self;
        final_slots[idx] = Some(slot);
    }

    /// Marks `final_slots[idx]` as post-stretched by its parent and updates `subtree_bounds[idx]` to include `bounds`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `NodeId` - Target child node handle.
    /// - `Rect` - Post-stretched border-box bounds.
    /// - `Transform2D` - Node paint transform.
    /// - `bool` - Whether the node clips descendants (`Overflow::Hidden | Scroll`).
    #[inline(always)]
    pub(crate) fn mark_post_stretched(
        &mut self,
        node_id: NodeId,
        bounds: Rect,
        transform: Transform2D,
        is_clipped: bool,
    ) {
        let idx: usize = node_id.as_usize();
        let Self {
            node_gens,
            final_slots,
            subtree_bounds,
            subtree_flags,
            ..
        } = self;
        if idx >= node_gens.len() || node_gens[idx] != node_id.get_generation() {
            return;
        }
        if let Some(slot) = final_slots[idx].as_mut() {
            slot.post_stretched = true;
        }
        let own_vis: Rect = shifted_node_bounds(bounds, Point::default(), transform);
        if is_clipped || (subtree_flags[idx] & SUBTREE_FLAG_VALID) == 0 {
            subtree_bounds[idx] = own_vis;
            subtree_flags[idx] |= SUBTREE_FLAG_VALID;
        } else {
            subtree_bounds[idx] = subtree_bounds[idx].union(own_vis);
        }
    }

    /// Returns or computes the cached 128-bit text hash for `node_id` without re-hashing unchanged text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `NodeId` - Target text or input node handle.
    /// - `&str` - Active UTF-8 text slice.
    /// - `bool` - Whether `DIRTY_TEXT` is set on the node.
    ///
    /// # Returns
    ///
    /// - `Option<(u64, u64, u32, bool)>` - `(hash_a, hash_b, text_len, reused)` tuple where `reused` is `true` on hash cache hit.
    #[inline(always)]
    pub(crate) fn text_hash_for_node(
        &mut self,
        node_id: NodeId,
        text: &str,
        dirty_text: bool,
    ) -> Option<(u64, u64, u32, bool)> {
        let text_len: u32 = u32::try_from(text.len()).ok()?;
        let text_ptr: usize = RawAddr::from_ptr(text.as_ptr()).as_usize();
        let idx: usize = node_id.as_usize();
        let node_gen: u32 = node_id.get_generation();
        let Self { text_hashes, .. } = self;
        if idx >= text_hashes.len() {
            text_hashes.resize(idx + 1, NodeTextHashSlot::default());
        }
        let slot: &mut NodeTextHashSlot = &mut text_hashes[idx];
        if !dirty_text
            && slot.node_gen == node_gen
            && slot.text_len == text_len
            && slot.text_ptr == text_ptr
        {
            return Some((slot.hash_a, slot.hash_b, text_len, true));
        }
        let (hash_a, hash_b): (u64, u64) = TextSizeCache::hash_text_128(text.as_bytes());
        slot.node_gen = node_gen;
        slot.hash_a = hash_a;
        slot.hash_b = hash_b;
        slot.text_len = text_len;
        slot.text_ptr = text_ptr;
        Some((hash_a, hash_b, text_len, false))
    }

    /// Shifts cached `final_slot` and `subtree_bounds` for `node_id` by `(dx, dy)` during subtree translation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `NodeId` - Translated node handle.
    /// - `f32` - Horizontal delta in logical pixels.
    /// - `f32` - Vertical delta in logical pixels.
    #[inline(always)]
    pub(crate) fn translate_node_cache(&mut self, node_id: NodeId, dx: f32, dy: f32) {
        let idx: usize = node_id.as_usize();
        let Self {
            node_gens,
            final_slots,
            subtree_bounds,
            subtree_flags,
            ..
        } = self;
        if idx >= node_gens.len() || node_gens[idx] != node_id.get_generation() {
            return;
        }
        if let Some(slot) = final_slots[idx].as_mut() {
            slot.space.set_origin_x(slot.space.get_origin_x() + dx);
            slot.space.set_origin_y(slot.space.get_origin_y() + dy);
            slot.bounds.set_x(slot.bounds.get_x() + dx);
            slot.bounds.set_y(slot.bounds.get_y() + dy);
            slot.content_bounds.set_x(slot.content_bounds.get_x() + dx);
            slot.content_bounds.set_y(slot.content_bounds.get_y() + dy);
        }
        if (subtree_flags[idx] & SUBTREE_FLAG_VALID) != 0 {
            let next_x: f32 = subtree_bounds[idx].get_x() + dx;
            let next_y: f32 = subtree_bounds[idx].get_y() + dy;
            subtree_bounds[idx].set_x(next_x);
            subtree_bounds[idx].set_y(next_y);
        }
    }

    /// Stores the computed spatial `subtree_bounds` and `has_nonzero_z_child` flag for `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `usize` - Node arena index.
    /// - `Rect` - Computed subtree visual/interactive bounds in root logical coordinates.
    /// - `bool` - Whether any immediate child has `z_index != 0`.
    #[inline(always)]
    pub(crate) fn store_subtree_meta(
        &mut self,
        idx: usize,
        bounds: Rect,
        has_nonzero_z_child: bool,
    ) {
        let Self {
            subtree_bounds,
            subtree_flags,
            ..
        } = self;
        subtree_bounds[idx] = bounds;
        let mut flags: u8 = SUBTREE_FLAG_VALID;
        if has_nonzero_z_child {
            flags |= SUBTREE_FLAG_NONZERO_Z_CHILD;
        }
        subtree_flags[idx] = flags;
    }

    /// Reads the cached `subtree_bounds` for `node_id` if valid for its generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split layout cache reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Cached subtree bounds in root logical coordinates, if populated and valid.
    #[must_use]
    #[inline(always)]
    pub(crate) fn subtree_bounds_for(&self, node_id: NodeId) -> Option<Rect> {
        let idx: usize = node_id.as_usize();
        let Self {
            node_gens,
            subtree_bounds,
            subtree_flags,
            ..
        } = self;
        if idx < node_gens.len()
            && node_gens[idx] == node_id.get_generation()
            && (subtree_flags[idx] & SUBTREE_FLAG_VALID) != 0
        {
            Some(subtree_bounds[idx])
        } else {
            None
        }
    }

    /// Returns whether `node_id` has a cached `has_nonzero_z_child == false` guarantee for fast-path hit testing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split layout cache reference.
    /// - `NodeId` - Container node handle.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - `Some(has_nonzero_z_child)` when valid metadata is cached for `node_id`.
    #[must_use]
    #[inline(always)]
    pub(crate) fn has_nonzero_z_child(&self, node_id: NodeId) -> Option<bool> {
        let idx: usize = node_id.as_usize();
        let Self {
            node_gens,
            subtree_flags,
            ..
        } = self;
        if idx < node_gens.len()
            && node_gens[idx] == node_id.get_generation()
            && (subtree_flags[idx] & SUBTREE_FLAG_VALID) != 0
        {
            Some((subtree_flags[idx] & SUBTREE_FLAG_NONZERO_Z_CHILD) != 0)
        } else {
            None
        }
    }

    /// Stamps the synced `SceneTree` root and revision after a completed layout pass.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `NodeId` - Laid-out scene root handle.
    /// - `u64` - `SceneTree::revision` snapshot.
    #[inline(always)]
    pub(crate) fn mark_synced(&mut self, root: NodeId, revision: u64) {
        let Self {
            synced_root,
            synced_tree_revision,
            ..
        } = self;
        *synced_root = root;
        *synced_tree_revision = revision;
    }

    /// Checks whether cached `subtree_bounds` and `has_nonzero_z_child` are strictly synchronized with `tree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split layout cache reference.
    /// - `&SceneTree` - Live scene tree being hit-tested.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `tree` has not been mutated since the last layout pass on the same root.
    #[must_use]
    #[inline(always)]
    pub(crate) fn is_synced_with(&self, tree: &SceneTree) -> bool {
        let Self {
            synced_root,
            synced_tree_revision,
            ..
        } = self;
        *synced_root == tree.get_root()
            && *synced_tree_revision == tree.get_revision()
            && synced_root.is_valid()
    }

    /// Pre-sizes all SoA cache arrays to `arena_len` and returns a raw disjoint per-slot writer view.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable split layout cache.
    /// - `usize` - Minimum arena slot capacity to guarantee.
    ///
    /// # Returns
    ///
    /// - `DisjointSplitCacheView` - Disjoint raw pointer view valid for the active commit wave.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn as_disjoint_commit_view(&mut self, arena_len: usize) -> DisjointSplitCacheView {
        self.ensure_len(arena_len);
        let Self {
            node_gens,
            content_gens,
            invalidated_epochs,
            measure_slots,
            final_slots,
            text_hashes,
            subtree_bounds,
            subtree_flags,
            pass_epoch,
            ..
        } = self;
        DisjointSplitCacheView {
            node_gens_ptr: node_gens.as_mut_ptr(),
            content_gens_ptr: content_gens.as_mut_ptr(),
            invalidated_epochs_ptr: invalidated_epochs.as_mut_ptr(),
            measure_slots_ptr: measure_slots.as_mut_ptr(),
            final_slots_ptr: final_slots.as_mut_ptr(),
            text_hashes_ptr: text_hashes.as_mut_ptr(),
            subtree_bounds_ptr: subtree_bounds.as_mut_ptr(),
            subtree_flags_ptr: subtree_flags.as_mut_ptr(),
            arena_len: node_gens.len(),
            pass_epoch: *pass_epoch,
        }
    }
}

/// Disjoint per-slot cache writer is `Send` across parallel commit chunks.
#[cfg(not(target_arch = "wasm32"))]
unsafe impl Send for DisjointSplitCacheView {}

/// Disjoint per-slot cache writer is `Sync` across parallel commit chunks touching bijective BFS arena indices.
#[cfg(not(target_arch = "wasm32"))]
unsafe impl Sync for DisjointSplitCacheView {}

/// Lock-free disjoint per-slot writeback helper for `DisjointSplitCacheView`.
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`DisjointSplitCacheView`].
impl DisjointSplitCacheView {
    /// Commits a computed parallel layout slot exclusively into `idx`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Disjoint cache view.
    /// - `usize` - Unique arena slot index owned by this worker.
    /// - `u32` - Live node generation.
    /// - `Option<FinalLayoutSlot>` - Computed final layout slot.
    /// - `Rect` - Conservative subtree bounding box.
    /// - `bool` - Whether subtree contains non-zero z-index children.
    #[cfg(not(target_arch = "wasm32"))]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn commit_slot(
        &self,
        idx: usize,
        node_gen: u32,
        slot_opt: Option<FinalLayoutSlot>,
        sub_bounds: Rect,
        has_nonzero_z: bool,
    ) {
        let Self {
            node_gens_ptr,
            content_gens_ptr,
            invalidated_epochs_ptr,
            measure_slots_ptr,
            final_slots_ptr,
            text_hashes_ptr,
            subtree_bounds_ptr,
            subtree_flags_ptr,
            arena_len,
            pass_epoch,
        } = *self;
        if idx >= arena_len {
            return;
        }
        // SAFETY: Caller guarantees `idx` is bijectively owned by a single BFS slot across all workers.
        unsafe {
            let cur_node_gen: u32 = *node_gens_ptr.add(idx);
            let next_gen: u32 = if cur_node_gen != node_gen {
                *node_gens_ptr.add(idx) = node_gen;
                *content_gens_ptr.add(idx) = 1;
                *invalidated_epochs_ptr.add(idx) = pass_epoch;
                *measure_slots_ptr.add(idx) = [MeasureCacheSlot::default(); MEASURE_CACHE_SLOTS];
                *text_hashes_ptr.add(idx) = NodeTextHashSlot::default();
                1
            } else {
                let cur_cgen: u32 = *content_gens_ptr.add(idx);
                let wrapped: bool = cur_cgen == u32::MAX;
                let bumped: u32 = cur_cgen.wrapping_add(1).max(1);
                *content_gens_ptr.add(idx) = bumped;
                *invalidated_epochs_ptr.add(idx) = pass_epoch;
                if wrapped {
                    *measure_slots_ptr.add(idx) =
                        [MeasureCacheSlot::default(); MEASURE_CACHE_SLOTS];
                }
                bumped
            };
            if let Some(mut slot) = slot_opt {
                slot.subtree_gen = next_gen;
                let hidden: bool = slot.hidden;
                let space: AvailableSpace = slot.space;
                let size: Size = slot.size;
                let dep_flags: u8 = slot.dep_flags;
                let min_avail_w: f32 = slot.min_avail_w;
                *final_slots_ptr.add(idx) = Some(slot);
                if !hidden {
                    let (known_w, known_h): (f32, f32) = space.known_dimensions();
                    let vp: Size = space.get_viewport();
                    (*measure_slots_ptr.add(idx))[0] = MeasureCacheSlot {
                        occupied: true,
                        known_w,
                        known_h,
                        avail_w: space.get_width(),
                        avail_h: space.get_height(),
                        viewport_w: vp.get_width(),
                        viewport_h: vp.get_height(),
                        min_avail_w,
                        run_mode: LayoutRunMode::PerformLayout,
                        content_gen: next_gen,
                        dep_flags,
                        size,
                    };
                }
            } else {
                *final_slots_ptr.add(idx) = None;
            }
            *subtree_bounds_ptr.add(idx) = sub_bounds;
            *subtree_flags_ptr.add(idx) = if has_nonzero_z {
                SUBTREE_FLAG_VALID | SUBTREE_FLAG_NONZERO_Z_CHILD
            } else {
                SUBTREE_FLAG_VALID
            };
        }
    }
}
