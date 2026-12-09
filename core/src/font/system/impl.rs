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
#[cfg(target_arch = "wasm32")]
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
    /// Deletes every cached `HFONT`, the persistent memory `HDC`, and any lazily initialized `IDWriteFactory`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dropping Win32 GDI cache.
    fn drop(&mut self) {
        let Self {
            hdc,
            dwrite_factory,
            count,
            slots,
            ..
        } = self;
        release_win32_cache(*hdc, *dwrite_factory, &mut slots[..*count]);
        *hdc = null_mut();
        *dwrite_factory = null_mut();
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
            cluster_cursor: 0,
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
