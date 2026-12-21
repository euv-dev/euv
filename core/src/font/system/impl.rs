use super::*;

/// Default `NativeSystemFont` uses deterministic cross-platform rasterization.
impl Default for NativeSystemFont {
    /// Creates a deterministic `NativeSystemFont`.
    ///
    /// # Returns
    ///
    /// - `Self` - Deterministic font provider.
    fn default() -> Self {
        Self::deterministic()
    }
}

/// Construction and lazy-binding telemetry helpers for `NativeSystemFont`.
impl NativeSystemFont {
    /// Creates a `NativeSystemFont` descriptor with zero synchronous OS font probes, binding native faces lazily on first glyph miss.
    ///
    /// # Returns
    ///
    /// - `Self` - Native OS font provider with automatic deterministic fallback.
    #[must_use]
    pub fn system() -> Self {
        Self {
            info: probe_system_font(),
            deterministic_only: false,
        }
    }

    /// Creates a deterministic cross-platform font provider guaranteeing identical pixels on every OS.
    ///
    /// # Returns
    ///
    /// - `Self` - Deterministic bitmap/stroke font provider.
    #[must_use]
    pub fn deterministic() -> Self {
        Self {
            info: SystemFontInfo::new(
                FontRenderBackend::DeterministicBitmap,
                FONT_FAMILY_DETERMINISTIC.to_string(),
                true,
                false,
            ),
            deterministic_only: true,
        }
    }

    /// Returns the number of lazy primary OS font face binds performed on the current thread.
    ///
    /// # Returns
    ///
    /// - `usize` - Cumulative lazy primary font bind count on this thread (`0` right after `NativeSystemFont::system()`).
    #[must_use]
    pub fn thread_primary_font_binds() -> usize {
        THREAD_PRIMARY_FONT_BINDS.with(Cell::get)
    }

    /// Returns the number of lazy native fallback font loads (such as CJK or symbol cascades) performed on the current thread.
    ///
    /// # Returns
    ///
    /// - `usize` - Cumulative lazy fallback font load count on this thread.
    #[must_use]
    pub fn thread_fallback_font_loads() -> usize {
        THREAD_FALLBACK_FONT_LOADS.with(Cell::get)
    }
}

/// `SystemFontProvider` implementation delegating to OS native APIs with batched and zero-alloc staging paths.
impl SystemFontProvider for NativeSystemFont {
    /// Returns the active `SystemFontInfo`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Font provider reference.
    ///
    /// # Returns
    ///
    /// - `SystemFontInfo` - Provider capability descriptor.
    fn font_info(&self) -> SystemFontInfo {
        self.get_info().clone()
    }

    /// Rasterizes `key` via the native OS font engine, routing gigantic sizes (`> 512px`) through exact Euclidean SDF reconstruction and falling back to deterministic rasterization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Font provider reference.
    /// - `GlyphKey` - Quantized glyph descriptor.
    ///
    /// # Returns
    ///
    /// - `Option<RasterizedGlyph>` - Rasterized alpha8 coverage bitmap.
    fn rasterize(&self, key: GlyphKey) -> Option<RasterizedGlyph> {
        if key.uses_analytic_sdf_fallback() {
            let canonical_key: GlyphKey = key.with_physical_size(GLYPH_SDF_CANONICAL_PX);
            let canonical_glyph: RasterizedGlyph = if !self.get_deterministic_only()
                && let Some(native_canonical) = rasterize_native_glyph(canonical_key)
            {
                native_canonical
            } else {
                rasterize_glyph(canonical_key)
            };
            let sdf_field: SdfGlyphField = build_glyph_sdf_field(
                &canonical_glyph,
                GLYPH_SDF_CANONICAL_PX,
                GLYPH_SDF_DEFAULT_SPREAD_PX,
            );
            return Some(evaluate_glyph_sdf(&sdf_field, key.physical_size_px()));
        }
        if !self.get_deterministic_only()
            && let Some(native_glyph) = rasterize_native_glyph(key)
        {
            return Some(native_glyph);
        }
        Some(rasterize_glyph(key))
    }

    /// Batch-rasterizes `keys` in a single OS/Web pass (`<= 1` readback on Web software fallback) with analytic SDF reconstruction for gigantic sizes and deterministic fallback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Font provider reference.
    /// - `&[GlyphKey]` - Slice of missing glyph keys to rasterize.
    ///
    /// # Returns
    ///
    /// - `Vec<Option<RasterizedGlyph>>` - Rasterized glyph results aligned 1:1 with `keys`.
    fn rasterize_batch(&self, keys: &[GlyphKey]) -> Vec<Option<RasterizedGlyph>> {
        if keys.is_empty() {
            return Vec::new();
        }
        if self.get_deterministic_only() {
            let mut results: Vec<Option<RasterizedGlyph>> = Vec::with_capacity(keys.len());
            for &key in keys.iter() {
                results.push(Some(rasterize_glyph(key)));
            }
            return results;
        }
        let has_oversized: bool = keys.iter().any(GlyphKey::uses_analytic_sdf_fallback);
        if has_oversized {
            let mut results: Vec<Option<RasterizedGlyph>> = Vec::with_capacity(keys.len());
            for &key in keys.iter() {
                results.push(self.rasterize(key));
            }
            return results;
        }
        let mut native_batch: Vec<Option<RasterizedGlyph>> = rasterize_native_glyph_batch(keys);
        for (idx, &key) in keys.iter().enumerate() {
            let needs_fallback: bool = native_batch.get(idx).is_none_or(Option::is_none);
            if needs_fallback {
                let fallback: RasterizedGlyph = rasterize_glyph(key);
                if idx < native_batch.len() {
                    native_batch[idx] = Some(fallback);
                } else {
                    native_batch.push(Some(fallback));
                }
            }
        }
        native_batch
    }

    /// Rasterizes `key` directly into caller-owned reusable `dst` alpha8 staging buffer without per-glyph `vec![0; ...]` allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Font provider reference.
    /// - `GlyphKey` - Quantized glyph descriptor.
    /// - `&mut Vec<u8>` - Reusable destination alpha8 staging buffer.
    ///
    /// # Returns
    ///
    /// - `Option<(u32, u32, u32)>` - Tuple `(width, height, advance)` when rasterization succeeded.
    fn rasterize_into(&self, key: GlyphKey, dst: &mut Vec<u8>) -> Option<(u32, u32, u32)> {
        if key.uses_analytic_sdf_fallback() {
            let glyph: RasterizedGlyph = self.rasterize(key)?;
            dst.clear();
            dst.extend_from_slice(glyph.get_coverage().as_slice());
            return Some((glyph.get_width(), glyph.get_height(), glyph.get_advance()));
        }
        if !self.get_deterministic_only()
            && let Some(metrics) = rasterize_native_glyph_into(key, dst)
        {
            return Some(metrics);
        }
        let glyph: RasterizedGlyph = rasterize_glyph(key);
        dst.clear();
        dst.extend_from_slice(glyph.get_coverage().as_slice());
        Some((glyph.get_width(), glyph.get_height(), glyph.get_advance()))
    }

    /// Rasterizes a multi-codepoint extended grapheme cluster via the active OS native shaping engine (`CoreText`, Web Canvas, or fallback) with deterministic color emoji fallback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Font provider reference.
    /// - `&str` - Extended grapheme cluster UTF-8 slice.
    /// - `f32` - Effective physical font size in pixels.
    /// - `TextStyle` - Active typography style.
    ///
    /// # Returns
    ///
    /// - `Option<RasterizedGlyph>` - Rasterized alpha8 or straight RGBA8 glyph bitmap.
    fn rasterize_cluster(
        &self,
        cluster: &str,
        physical_size: f32,
        style: TextStyle,
    ) -> Option<RasterizedGlyph> {
        if !self.get_deterministic_only()
            && let Some(native_cluster) = rasterize_native_cluster(cluster, physical_size, style)
        {
            return Some(native_cluster);
        }
        Some(rasterize_cluster_deterministic(
            cluster,
            physical_size,
            style,
        ))
    }
}

/// Bounded pre-cached CSS font string operations eliminating per-glyph `format!` allocations.
impl WebCssFontCache {
    /// Creates an empty zero-allocation CSS font string cache.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty CSS font cache.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            evict_cursor: 0,
            hits: 0,
            misses: 0,
        }
    }

    /// Resolves the packed style signature and cached CSS `font` string for `key`, formatting only on first sight.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable CSS font string cache.
    /// - `GlyphKey` - Quantized glyph style descriptor.
    ///
    /// # Returns
    ///
    /// - `(u32, &str)` - Packed style signature and cached CSS font string slice.
    pub fn resolve(&mut self, key: GlyphKey) -> (u32, &str) {
        let style_sig: u32 = GlyphAtlas::pack_style_sig(
            key.get_size_tenths(),
            key.get_bold(),
            key.get_monospace(),
            key.get_italic(),
        );
        let Self {
            entries,
            evict_cursor,
            hits,
            misses,
        } = self;
        let mut found_idx: Option<usize> = None;
        for (idx, (sig, _)) in entries.iter().enumerate() {
            if *sig == style_sig {
                found_idx = Some(idx);
                break;
            }
        }
        if let Some(idx) = found_idx {
            *hits = hits.saturating_add(1);
            return (style_sig, entries[idx].1.as_str());
        }
        *misses = misses.saturating_add(1);
        let formatted: String = format_web_css_font(key);
        if entries.len() < WEB_FONT_CSS_CACHE_MAX {
            let idx: usize = entries.len();
            entries.push((style_sig, formatted));
            return (style_sig, entries[idx].1.as_str());
        }
        let slot: usize = *evict_cursor % WEB_FONT_CSS_CACHE_MAX;
        *evict_cursor = slot.wrapping_add(1) % WEB_FONT_CSS_CACHE_MAX;
        entries[slot] = (style_sig, formatted);
        (style_sig, entries[slot].1.as_str())
    }

    /// Returns the number of cached CSS font strings currently resident.
    ///
    /// # Arguments
    ///
    /// - `&Self` - CSS font cache reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of cached style signatures.
    #[must_use]
    pub fn len(&self) -> usize {
        let Self { entries, .. } = self;
        entries.len()
    }

    /// Returns `true` when no CSS font strings are cached yet.
    ///
    /// # Arguments
    ///
    /// - `&Self` - CSS font cache reference.
    ///
    /// # Returns
    ///
    /// - `bool` - True when empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        let Self { entries, .. } = self;
        entries.is_empty()
    }

    /// Clears all cached CSS font strings while preserving hit/miss counters.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable CSS font cache.
    pub fn clear(&mut self) {
        let Self {
            entries,
            evict_cursor,
            ..
        } = self;
        entries.clear();
        *evict_cursor = 0;
    }
}

/// Construction helpers for fixed-slot CoreText cache entries.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
/// Inherent implementation of [`CoreTextFontCacheEntry`].
impl CoreTextFontCacheEntry {
    /// Creates an empty unpopulated CoreText cache slot.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty CoreText cache slot.
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            style_sig: 0,
            referenced: false,
            font: null_mut(),
            color_font: null_mut(),
            ascent: 0.0,
            descent: 0.0,
            fallback_fonts: [null_mut(); CORETEXT_FALLBACK_SLOTS],
        }
    }
}

/// Construction helpers for the thread-local Apple CoreText handle cache.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
/// Inherent implementation of [`CoreTextFontCache`].
impl CoreTextFontCache {
    /// Creates an empty, zero-allocation fixed-slot Clock-LRU CoreText font handle cache.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty thread-local CoreText handle cache.
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self {
            gray_space: null_mut(),
            rgb_space: null_mut(),
            scratch_ctx: null_mut(),
            scratch_buf: Vec::new(),
            scratch_w: 0,
            scratch_h: 0,
            rgba_scratch_ctx: null_mut(),
            rgba_scratch_buf: Vec::new(),
            rgba_scratch_w: 0,
            rgba_scratch_h: 0,
            count: 0,
            clock_hand: 0,
            index: [CORETEXT_INDEX_EMPTY; CORETEXT_FONT_INDEX_CAP],
            slots: [CoreTextFontCacheEntry::empty(); CORETEXT_FONT_CACHE_SLOTS],
        }
    }
}

/// Automatic CoreFoundation and CoreGraphics handle release on thread exit.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
/// Implements [`Drop`] for [`CoreTextFontCache`].
impl Drop for CoreTextFontCache {
    /// Releases the scratch `CGBitmapContextRef` handles, every cached `CTFontRef`, and the singleton `CGColorSpaceRef` handles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dropping CoreText cache.
    fn drop(&mut self) {
        let Self {
            gray_space,
            rgb_space,
            scratch_ctx,
            rgba_scratch_ctx,
            count,
            slots,
            ..
        } = self;
        release_coretext_cache(
            (*gray_space, *rgb_space),
            (*scratch_ctx, *rgba_scratch_ctx),
            &mut slots[..*count],
        );
        *scratch_ctx = null_mut();
        *rgba_scratch_ctx = null_mut();
        *gray_space = null_mut();
        *rgb_space = null_mut();
        *count = 0;
    }
}

/// Construction helpers for lazily resolved FreeType face slots.
#[cfg(any(target_os = "linux", target_os = "android"))]
/// Inherent implementation of [`FtLazyFace`].
impl FtLazyFace {
    /// Creates an unprobed lazy face slot incurring zero filesystem or FreeType overhead until first demand.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty unprobed FreeType face slot.
    #[must_use]
    pub(crate) const fn unprobed() -> Self {
        Self {
            probed: false,
            face: null_mut(),
            last_size_tenths: 0,
            #[cfg(target_os = "linux")]
            hb_font: null_mut(),
        }
    }
}

#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
/// Construction helpers for desktop Linux Fontconfig fallback face slots.
impl FtLinuxFallbackFace {
    /// Creates an empty Linux Fontconfig fallback cache slot.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty Linux fallback slot.
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            path_hash: 0,
            collection_index: 0,
            referenced: false,
            slot: FtLazyFace::unprobed(),
        }
    }
}

/// Construction helpers for Android NDK `AFontMatcher` fallback face slots.
#[cfg(target_os = "android")]
/// Inherent implementation of [`FtAndroidFallbackFace`].
impl FtAndroidFallbackFace {
    /// Creates an empty Android fallback face cache slot.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty Android fallback slot.
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            path_hash: 0,
            collection_index: 0,
            referenced: false,
            slot: FtLazyFace::unprobed(),
        }
    }
}

/// Automatic FreeType face, library, and Android `AFontMatcher` release on thread exit.
#[cfg(any(target_os = "linux", target_os = "android"))]
/// Implements [`Drop`] for [`FreeTypeRuntime`].
impl Drop for FreeTypeRuntime {
    /// Releases all lazily opened `FT_Face` handles, `FT_Library`, and Android `AFontMatcher`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dropping per-thread FreeType runtime.
    fn drop(&mut self) {
        release_freetype_runtime(self);
    }
}

/// Construction helpers for the thread-local Web offscreen glyph canvas scratchpad.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
/// Inherent implementation of [`WebFontScratch`].
impl WebFontScratch {
    /// Creates an empty, zero-DOM-allocation Web font scratchpad.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty lazy Web font scratchpad.
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self {
            readback_canvas: None,
            readback_ctx2d: None,
            readback_width: 0,
            readback_height: 0,
            readback_last_sig: u32::MAX,
            gpu_canvas: None,
            gpu_ctx2d: None,
            gpu_width: 0,
            gpu_height: 0,
            gpu_last_sig: u32::MAX,
            css_cache: WebCssFontCache::new(),
            total_readbacks: 0,
            total_gpu_strip_batches: 0,
        }
    }
}

/// Construction helpers for fixed-slot Win32 GDI cache entries.
#[cfg(target_os = "windows")]
/// Inherent implementation of [`Win32FontCacheEntry`].
impl Win32FontCacheEntry {
    /// Creates an empty unpopulated Win32 GDI font cache slot.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty Win32 cache slot.
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            style_sig: 0,
            referenced: false,
            hfont: null_mut(),
            ascent: 0,
            descent: 0,
        }
    }
}

#[cfg(target_os = "windows")]
/// Construction helpers for cached DirectWrite `IDWriteTextFormat` slots.
impl WinDWriteFormatSlot {
    /// Creates an empty unpopulated DirectWrite text format cache slot.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty DirectWrite format slot.
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            style_sig: 0,
            referenced: false,
            format: null_mut(),
        }
    }
}

/// Construction helpers for the thread-local Win32 GDI + lazy DirectWrite font handle cache.
#[cfg(target_os = "windows")]
/// Inherent implementation of [`Win32FontCache`].
impl Win32FontCache {
    /// Creates an empty, zero-allocation fixed-slot Clock-LRU Win32 font handle cache.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty thread-local Win32 handle cache.
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self {
            hdc: null_mut(),
            dwrite_attempted: false,
            dwrite_factory: null_mut(),
            dwrite_factory2: null_mut(),
            dwrite_factory4: null_mut(),
            dwrite_formats: [WinDWriteFormatSlot::empty(); WIN_DWRITE_FORMAT_CACHE_SLOTS],
            dwrite_format_hand: 0,
            count: 0,
            clock_hand: 0,
            index: [WIN32_INDEX_EMPTY; WIN32_FONT_INDEX_CAP],
            slots: [Win32FontCacheEntry::empty(); WIN32_FONT_CACHE_SLOTS],
            raw_buf: Vec::new(),
        }
    }
}

/// Automatic Win32 GDI `HFONT`, memory `HDC`, and lazy COM `IDWriteFactory` release on thread exit.
#[cfg(target_os = "windows")]
/// Implements [`Drop`] for [`Win32FontCache`].
impl Drop for Win32FontCache {
    /// Deletes every cached `HFONT`, the persistent memory `HDC`, and any lazily initialized DirectWrite COM objects.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dropping Win32 GDI cache.
    fn drop(&mut self) {
        let Self {
            hdc,
            dwrite_factory,
            dwrite_factory2,
            dwrite_factory4,
            dwrite_formats,
            count,
            slots,
            ..
        } = self;
        release_win32_cache(
            *hdc,
            (*dwrite_factory, *dwrite_factory2, *dwrite_factory4),
            dwrite_formats,
            &mut slots[..*count],
        );
        *hdc = null_mut();
        *dwrite_factory = null_mut();
        *dwrite_factory2 = null_mut();
        *dwrite_factory4 = null_mut();
        *count = 0;
    }
}

/// Initialization helpers for one cached native glyph advance face slot.
impl NativeAdvanceFaceSlot {
    /// Creates an empty native glyph advance face slot for `(style_sig, scale_bits)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Packed `(size_tenths | bold<<16 | monospace<<17 | italic<<18)` signature.
    /// - `u32` - Quantized DPI scale bits.
    ///
    /// # Returns
    ///
    /// - `Self` - Vacant face slot ready for lazy ASCII and non-ASCII advance population.
    #[must_use]
    pub(crate) fn empty(style_sig: u32, scale_bits: u32) -> Self {
        Self {
            style_sig,
            scale_bits,
            referenced: true,
            ascii_ready: false,
            ascii_adv: [-1.0; 128],
            non_ascii: [(0, 0.0); NATIVE_NON_ASCII_CACHE_CAP],
        }
    }
}

/// O(1) lookup and Clock-LRU eviction helpers for `NativeAdvanceCache`.
impl NativeAdvanceCache {
    /// Creates an empty, zero-allocation thread-local native glyph advance cache.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty native advance cache.
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self {
            count: 0,
            clock_hand: 0,
            last_slot: 0,
            slots: Vec::new(),
            clusters: Vec::new(),
        }
    }

    /// Resolves or allocates the face slot matching `(style_sig, scale_bits)` using O(1) repeat-slot fast path and Clock-LRU eviction.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable native advance cache.
    /// - `u32` - Packed physical style signature.
    /// - `u32` - Quantized DPI scale bits.
    ///
    /// # Returns
    ///
    /// - `usize` - Valid index into `self.slots`.
    pub(crate) fn get_or_alloc_slot(&mut self, style_sig: u32, scale_bits: u32) -> usize {
        if self.last_slot < self.slots.len() {
            let candidate: &mut NativeAdvanceFaceSlot = &mut self.slots[self.last_slot];
            if candidate.style_sig == style_sig && candidate.scale_bits == scale_bits {
                candidate.referenced = true;
                return self.last_slot;
            }
        }
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if slot.style_sig == style_sig && slot.scale_bits == scale_bits {
                slot.referenced = true;
                self.last_slot = idx;
                return idx;
            }
        }
        if self.slots.len() < NATIVE_ADVANCE_CACHE_SLOTS {
            let idx: usize = self.slots.len();
            self.slots
                .push(NativeAdvanceFaceSlot::empty(style_sig, scale_bits));
            self.count = self.slots.len();
            self.last_slot = idx;
            return idx;
        }
        let slot_count: usize = self.slots.len();
        let victim: usize = loop {
            let hand: usize = self.clock_hand % slot_count;
            self.clock_hand = (hand + 1) % slot_count;
            if !self.slots[hand].referenced {
                break hand;
            }
            self.slots[hand].referenced = false;
        };
        self.slots[victim] = NativeAdvanceFaceSlot::empty(style_sig, scale_bits);
        self.last_slot = victim;
        victim
    }
}

/// Restores the thread-local text metrics override when `NativeTextMetricsGuard` leaves scope or unwinds.
impl Drop for NativeTextMetricsGuard {
    /// Restores previous thread-local text metrics mode and DPI scale bits.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guard being dropped.
    fn drop(&mut self) {
        let Self {
            prev_mode,
            prev_scale_bits,
        } = *self;
        let _: Result<(), _> = THREAD_TEXT_METRICS_MODE.try_with(|cell: &Cell<u8>| {
            cell.set(prev_mode);
        });
        let _: Result<(), _> = THREAD_TEXT_METRICS_SCALE_BITS.try_with(|cell: &Cell<u32>| {
            cell.set(prev_scale_bits);
        });
    }
}

/// Static associated API wrappers on `SystemFontInfo`.
impl SystemFontInfo {
    /// Returns `true` when `ch` belongs to wide CJK, Kana, Hangul, or fullwidth Unicode blocks.
    ///
    /// # Arguments
    ///
    /// - `char` - Unicode scalar value to classify.
    ///
    /// # Returns
    ///
    /// - `bool` - True when the character occupies a full em advance width.
    #[inline(always)]
    #[must_use]
    pub fn is_wide_unicode(ch: char) -> bool {
        is_wide_unicode(ch)
    }

    /// Executes `body` with an unwind-safe thread-local native text metrics override without mutating process-wide state.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether native OS glyph advance metrics are enabled inside `body`.
    /// - `f32` - Active DPI scale factor inside `body`.
    /// - `BodyFn` - Closure executed under the thread-local text metrics override.
    ///
    /// # Returns
    ///
    /// - `Ret` - Return value produced by `body`.
    pub fn with_native_text_metrics<Ret, BodyFn>(enabled: bool, scale: f32, body: BodyFn) -> Ret
    where
        BodyFn: FnOnce() -> Ret,
    {
        with_native_text_metrics(enabled, scale, body)
    }

    /// Computes the exact physical-pixel horizontal advance of `ch` under `(style, scale)` for renderer cursor stepping (e.g. spaces and tabs), matching layout metrics 1:1.
    ///
    /// # Arguments
    ///
    /// - `char` - Unicode scalar value (typically `' '` or `'\t'`).
    /// - `TextStyle` - Active typography style.
    /// - `f32` - Active display DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `f32` - Exact horizontal advance in physical pixels including `letter_spacing * scale`.
    #[must_use]
    pub fn measure_effective_glyph_advance_phys(ch: char, style: TextStyle, scale: f32) -> f32 {
        measure_effective_glyph_advance_phys(ch, style, scale)
    }

    /// Measures a single BiDi or complex-script line using the same UAX #9 run decomposition and whole-run native shaping as the core text measurer and renderers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Wrapped single-line text slice.
    /// - `TextStyle` - Active typography style.
    /// - `f32` - Physical DPI scale factor.
    /// - `bool` - Whether native OS font shaping metrics are active (`false` uses deterministic metrics).
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Logical shaped line width when `line_text` contains BiDi or complex scripts, or `None` for simple LTR/CJK text.
    #[must_use]
    pub fn measure_complex_shaped_line_width(
        line_text: &str,
        style: TextStyle,
        scale: f32,
        use_native: bool,
    ) -> Option<f32> {
        if !text_has_bidi_or_complex(line_text) {
            return None;
        }
        let width: f32 = Self::with_native_text_metrics(use_native, scale, || {
            let (_, _, runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
                compute_bidi_levels(line_text, None);
            let mut total_w: f32 = 0.0;
            for run in runs.iter() {
                let run_slice: &str = &line_text[run.get_byte_start()..run.get_byte_end()];
                with_shaped_native_line(
                    run_slice,
                    style,
                    run.get_is_rtl(),
                    |shaped: &ShapedGlyphRun| {
                        total_w += shaped.get_total_width();
                    },
                );
            }
            total_w
        });
        Some(width)
    }
}

/// Extended static associated API wrappers on `SystemFontInfo`.
impl SystemFontInfo {
    /// Shelf-packs measured glyph cells into a tight batched strip layout for single-readback or direct-GPU Web upload.
    ///
    /// # Arguments
    ///
    /// - `&[(GlyphKey, u32, u32, u32)]` - Slice of `(key, width, height, advance)` entries to pack.
    /// - `u32` - Maximum strip row width in pixels before wrapping to a new shelf row.
    /// - `u32` - Recorded readback count (`0` for direct WebGL2/WebGPU canvas upload, `<= 1` for software fallback).
    ///
    /// # Returns
    ///
    /// - `WebGlyphStripBatch` - Tight strip dimensions and non-overlapping per-glyph placements.
    #[must_use]
    pub fn pack_glyph_strip_placements(
        items: &[(GlyphKey, u32, u32, u32)],
        max_strip_width: u32,
        readbacks_performed: u32,
    ) -> WebGlyphStripBatch {
        pack_glyph_strip_placements(items, max_strip_width, readbacks_performed)
    }

    /// Registers an external platform-host native glyph rasterizer callback (for example legacy mobile host bridges).
    ///
    /// # Arguments
    ///
    /// - `fn(GlyphKey) -> Option<RasterizedGlyph>` - Anti-aliased native glyph rasterizer function pointer.
    pub fn register_external_glyph_rasterizer(rasterizer: fn(GlyphKey) -> Option<RasterizedGlyph>) {
        register_external_glyph_rasterizer(rasterizer)
    }

    /// Registers or clears an external platform-host native grapheme cluster rasterizer callback (for example Android JNI `Canvas.drawText`).
    ///
    /// # Arguments
    ///
    /// - `Option<ExternalClusterRasterizerFn>` - Optional native cluster rasterizer function pointer (`None` clears the hook).
    pub fn register_external_cluster_rasterizer(rasterizer: Option<ExternalClusterRasterizerFn>) {
        register_external_cluster_rasterizer(rasterizer)
    }

    /// Decodes a FreeType glyph bitmap into `dst` (RGBA8 for `FT_PIXEL_MODE_BGRA`, alpha8 otherwise) with strict `abs_pitch` row-length clamping across all pixel modes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source FreeType bitmap bytes (`rows * abs_pitch`).
    /// - `(u32, u32, i32, u8)` - Source bitmap tuple `(bmp_w, bmp_h, pitch, pixel_mode)`.
    /// - `(u32, u32, i32, i32)` - Destination layout tuple `(out_w, out_h, dst_x0, dst_y0)`.
    /// - `&mut Vec<u8>` - Reusable destination coverage or RGBA8 buffer.
    pub fn decode_freetype_bitmap_into(
        src: &[u8],
        src_spec: (u32, u32, i32, u8),
        dst_spec: (u32, u32, i32, i32),
        dst: &mut Vec<u8>,
    ) {
        decode_freetype_bitmap_into(src, src_spec, dst_spec, dst)
    }

    /// Resamples a straight RGBA8 bitmap to `dst_dims` using premultiplied bilinear interpolation to preserve clean alpha edges on fixed-strike color emoji bitmaps.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source straight RGBA8 pixel bytes (`src_w * src_h * 4`).
    /// - `(u32, u32)` - Source bitmap `(width, height)` in pixels.
    /// - `(u32, u32)` - Destination bitmap `(width, height)` in pixels.
    /// - `&mut Vec<u8>` - Reusable destination straight RGBA8 buffer overwritten with resampled pixels.
    pub fn scale_rgba_bitmap_bilinear(
        src: &[u8],
        src_dims: (u32, u32),
        dst_dims: (u32, u32),
        dst: &mut Vec<u8>,
    ) {
        scale_rgba_bitmap_bilinear(src, src_dims, dst_dims, dst)
    }

    /// Decodes an oversized FreeType `FT_PIXEL_MODE_BGRA` fixed bitmap strike and bilinearly scales it to `size_px`, writing centered straight RGBA8 pixels into `dst`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw FreeType BGRA bitmap bytes (`bmp_h * abs_pitch`).
    /// - `(u32, u32, i32)` - Source bitmap tuple `(bmp_w, bmp_h, pitch)`.
    /// - `f32` - Desired logical-to-physical pixel height.
    /// - `&mut Vec<u8>` - Reusable straight RGBA8 output buffer overwritten with padded glyph pixels.
    ///
    /// # Returns
    ///
    /// - `(u32, u32, u32, u32, i16)` - Scaled glyph metrics `(out_w, out_h, advance, advance_q4, bearing_x)`.
    pub fn decode_and_scale_freetype_color_strike(
        src_slice: &[u8],
        src_spec: (u32, u32, i32),
        size_px: f32,
        dst: &mut Vec<u8>,
    ) -> (u32, u32, u32, u32, i16) {
        let (out_w, out_h, advance, advance_q4, bearing_x, _): (u32, u32, u32, u32, i16, u16) =
            decode_and_scale_freetype_color_strike(src_slice, src_spec, size_px, dst);
        (out_w, out_h, advance, advance_q4, bearing_x)
    }

    /// Decodes a FreeType `FT_PIXEL_MODE_BGRA` fixed bitmap strike and bilinearly scales it to `size_px`, returning full metrics including canonical `baseline_y`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw FreeType BGRA bitmap bytes (`bmp_h * abs_pitch`).
    /// - `(u32, u32, i32)` - Source bitmap tuple `(bmp_w, bmp_h, pitch)`.
    /// - `f32` - Desired logical-to-physical pixel height.
    /// - `&mut Vec<u8>` - Reusable straight RGBA8 output buffer overwritten with padded glyph pixels.
    ///
    /// # Returns
    ///
    /// - `(u32, u32, u32, u32, i16, u16)` - Scaled glyph metrics `(out_w, out_h, advance, advance_q4, bearing_x, baseline_y)`.
    pub fn decode_and_scale_freetype_color_strike_metrics(
        src_slice: &[u8],
        src_spec: (u32, u32, i32),
        size_px: f32,
        dst: &mut Vec<u8>,
    ) -> (u32, u32, u32, u32, i16, u16) {
        decode_and_scale_freetype_color_strike(src_slice, src_spec, size_px, dst)
    }

    /// Enables or disables process-wide native OS glyph advance metrics across layout, wrapping, and rendering.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` when real OS native fonts are active; `false` for deterministic headless layout.
    pub fn set_native_text_metrics_enabled(enabled: bool) {
        set_native_text_metrics_enabled(enabled)
    }

    /// Updates the process-wide active DPI scale factor used when querying native OS glyph advances during layout.
    ///
    /// # Arguments
    ///
    /// - `f32` - Active display DPI scale factor (clamped to `[0.5, 4.0]`).
    pub fn set_native_text_metrics_scale(scale: f32) {
        set_native_text_metrics_scale(scale)
    }

    /// Rasterizes missing glyphs on Web onto one GPU-uploadable strip canvas without `getImageData` readbacks.
    ///
    /// # Arguments
    ///
    /// - `&[GlyphKey]` - Missing glyph keys to pack and draw onto the strip surface.
    ///
    /// # Returns
    ///
    /// - `Option<(HtmlCanvasElement, WebGlyphStripBatch)>` - Ready GPU-uploadable strip canvas and placement batch.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[must_use]
    pub fn rasterize_web_glyph_strip_surface(
        keys: &[GlyphKey],
    ) -> Option<(HtmlCanvasElement, WebGlyphStripBatch)> {
        rasterize_web_glyph_strip_surface(keys)
    }

    /// Returns cumulative `getImageData` readbacks executed by the Web software fallback glyph rasterizer (`0` on non-Web targets).
    ///
    /// # Returns
    ///
    /// - `u64` - Total batched readbacks performed on this thread.
    #[must_use]
    pub fn web_font_readback_count() -> u64 {
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            web_font_readback_count()
        }
        #[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
        {
            0
        }
    }

    /// Returns cumulative zero-readback GPU glyph strip batches prepared for WebGL2/WebGPU upload (`0` on non-Web targets).
    ///
    /// # Returns
    ///
    /// - `u64` - Total GPU strip batches rendered on this thread.
    #[must_use]
    pub fn web_font_gpu_strip_batch_count() -> u64 {
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            web_font_gpu_strip_batch_count()
        }
        #[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
        {
            0
        }
    }
}
