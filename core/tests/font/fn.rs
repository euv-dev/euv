use super::*;

struct BatchCountingProvider {
    single_calls: Cell<usize>,
    batch_calls: Cell<usize>,
    total_batch_keys: Cell<usize>,
}

impl BatchCountingProvider {
    fn new() -> Self {
        Self {
            single_calls: Cell::new(0),
            batch_calls: Cell::new(0),
            total_batch_keys: Cell::new(0),
        }
    }
}

impl SystemFontProvider for BatchCountingProvider {
    fn font_info(&self) -> SystemFontInfo {
        NativeSystemFont::deterministic().font_info()
    }

    fn rasterize(&self, key: GlyphKey) -> Option<RasterizedGlyph> {
        let Self { single_calls, .. } = self;
        single_calls.set(single_calls.get() + 1);
        Some(rasterize_glyph(key))
    }

    fn rasterize_batch(&self, keys: &[GlyphKey]) -> Vec<Option<RasterizedGlyph>> {
        let Self {
            batch_calls,
            total_batch_keys,
            ..
        } = self;
        batch_calls.set(batch_calls.get() + 1);
        total_batch_keys.set(total_batch_keys.get() + keys.len());
        let mut out: Vec<Option<RasterizedGlyph>> = Vec::with_capacity(keys.len());
        for &key in keys.iter() {
            out.push(Some(rasterize_glyph(key)));
        }
        out
    }
}

#[test]
fn zero_sync_probe_lazy_font_binds_defer_until_first_glyph_and_cjk_on_demand() {
    let handle: thread::JoinHandle<()> = thread::spawn(|| {
        assert_eq!(NativeSystemFont::thread_primary_font_binds(), 0);
        assert_eq!(NativeSystemFont::thread_fallback_font_loads(), 0);
        let font_a: NativeSystemFont = NativeSystemFont::system();
        let font_b: NativeSystemFont = NativeSystemFont::system();
        let _: SystemFontInfo = font_a.font_info();
        let _: SystemFontInfo = font_b.font_info();
        assert_eq!(NativeSystemFont::thread_primary_font_binds(), 0);
        assert_eq!(NativeSystemFont::thread_fallback_font_loads(), 0);
        let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
        let style: TextStyle = *TextStyle::default().set_font_size(16.0);
        let measured: TextLayoutResult = measurer.measure("Hello EUV 480Hz!", style, Some(240.0));
        assert!(measured.get_size().get_width() > 0.0);
        assert_eq!(NativeSystemFont::thread_primary_font_binds(), 0);
        assert_eq!(NativeSystemFont::thread_fallback_font_loads(), 0);
        let mut atlas: GlyphAtlas = GlyphAtlas::default();
        let inserted_ascii: usize =
            atlas.prewarm_text_with("Hello EUV 480Hz!", 16.0, style, &font_a);
        assert!(inserted_ascii > 0);
        let binds_after_ascii: usize = NativeSystemFont::thread_primary_font_binds();
        if font_a.font_info().get_backend() != FontRenderBackend::DeterministicBitmap {
            assert_eq!(binds_after_ascii, 1);
        }
        assert_eq!(NativeSystemFont::thread_fallback_font_loads(), 0);
        let mono_style: TextStyle = *style.clone().set_family(FontFamily::Monospace);
        let _: &RasterizedGlyph =
            atlas.get_or_rasterize_with(GlyphKey::from_text_style('X', 16.0, mono_style), &font_a);
        if font_a.font_info().get_backend() != FontRenderBackend::DeterministicBitmap {
            assert!(NativeSystemFont::thread_primary_font_binds() >= binds_after_ascii);
        }
        assert_eq!(NativeSystemFont::thread_fallback_font_loads(), 0);
        let g_zh_a: RasterizedGlyph = atlas
            .get_or_rasterize_with(GlyphKey::from_text_style('极', 16.0, style), &font_a)
            .clone();
        let g_zh_b: RasterizedGlyph = atlas
            .get_or_rasterize_with(GlyphKey::from_text_style('速', 16.0, style), &font_a)
            .clone();
        assert!(
            g_zh_a
                .get_coverage()
                .iter()
                .any(|&first_val: &u8| first_val > 0)
        );
        assert!(
            g_zh_b
                .get_coverage()
                .iter()
                .any(|&area_val: &u8| area_val > 0)
        );
        assert_ne!(g_zh_a.get_coverage(), g_zh_b.get_coverage());
        let fb_after_cjk: usize = NativeSystemFont::thread_fallback_font_loads();
        let _: &RasterizedGlyph =
            atlas.get_or_rasterize_with(GlyphKey::from_text_style('启', 16.0, style), &font_a);
        assert_eq!(NativeSystemFont::thread_fallback_font_loads(), fb_after_cjk);
    });
    assert!(handle.join().is_ok());
}

#[test]
fn clock_lru_font_cache_eviction_and_exact_dirty_bbox_clear_have_zero_bleed() {
    let handle: thread::JoinHandle<()> = thread::spawn(|| {
        let font: NativeSystemFont = NativeSystemFont::system();
        let hot_style: TextStyle = *TextStyle::default().set_font_size(14.0);
        let hot_key: GlyphKey = GlyphKey::from_text_style('H', 14.0, hot_style);
        let baseline_hot: RasterizedGlyph = font.rasterize(hot_key).unwrap();
        let italic_bold: TextStyle = *TextStyle::default()
            .set_font_size(24.0)
            .set_weight(FontWeight::Bold)
            .set_italic(true);
        let italic_f: GlyphKey = GlyphKey::from_text_style('f', 24.0, italic_bold);
        let italic_j: GlyphKey = GlyphKey::from_text_style('j', 24.0, italic_bold);
        let wide_w: GlyphKey =
            GlyphKey::from_text_style('W', 24.0, *TextStyle::default().set_font_size(24.0));
        let space_key: GlyphKey =
            GlyphKey::from_text_style(' ', 24.0, *TextStyle::default().set_font_size(24.0));
        let clean_w: RasterizedGlyph = font.rasterize(wide_w).unwrap();
        let _: Option<RasterizedGlyph> = font.rasterize(italic_f);
        let _: Option<RasterizedGlyph> = font.rasterize(italic_j);
        let after_italic_w: RasterizedGlyph = font.rasterize(wide_w).unwrap();
        assert_eq!(clean_w.get_coverage(), after_italic_w.get_coverage());
        let space_after: RasterizedGlyph = font.rasterize(space_key).unwrap();
        assert!(
            space_after
                .get_coverage()
                .iter()
                .all(|&first_val: &u8| first_val == 0)
        );
        for step in 0..48u32 {
            let sz: f32 = 10.0 + (step as f32) * 0.5;
            let text_style: TextStyle = *TextStyle::default()
                .set_font_size(sz)
                .set_weight(if step % 2 == 0 {
                    FontWeight::Normal
                } else {
                    FontWeight::Bold
                })
                .set_italic(step % 3 == 0)
                .set_family(if step % 4 == 0 {
                    FontFamily::Monospace
                } else {
                    FontFamily::Sans
                });
            let entry_index: GlyphKey = GlyphKey::from_text_style('A', sz, text_style);
            let green_val: RasterizedGlyph = font.rasterize(entry_index).unwrap();
            assert!(
                green_val
                    .get_coverage()
                    .iter()
                    .any(|&area_val: &u8| area_val > 0)
            );
            if step % 4 == 0 {
                let _: Option<RasterizedGlyph> = font.rasterize(hot_key);
            }
        }
        let hot_after: RasterizedGlyph = font.rasterize(hot_key).unwrap();
        assert_eq!(baseline_hot.get_coverage(), hot_after.get_coverage());
    });
    assert!(handle.join().is_ok());
}

#[test]
fn native_rasterize_into_reuses_caller_staging_buffer_without_reallocation() {
    let font: NativeSystemFont = NativeSystemFont::system();
    let mut staging: Vec<u8> = Vec::with_capacity(8192);
    let initial_cap: usize = staging.capacity();
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    for ch in "EUV0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ中国".chars() {
        let key: GlyphKey = GlyphKey::from_text_style(ch, 16.0, style);
        let (width_val, height_val, adv): (u32, u32, u32) =
            font.rasterize_into(key, &mut staging).unwrap();
        assert_eq!(staging.len(), (width_val as usize) * (height_val as usize));
        assert!(adv > 0);
        let expected: RasterizedGlyph = font.rasterize(key).unwrap();
        assert_eq!(width_val, expected.get_width());
        assert_eq!(height_val, expected.get_height());
        assert_eq!(adv, expected.get_advance());
        assert_eq!(staging.as_slice(), expected.get_coverage().as_slice());
    }
    assert_eq!(staging.capacity(), initial_cap);
}

#[test]
fn single_probe_text_shaping_cache_preserves_fidelity_and_prehashed_keys() {
    let mut cache: TextShapingCache = TextShapingCache::with_budget(16_384);
    let sans: TextStyle = *TextStyle::default().set_font_size(15.0);
    let bold: TextStyle = *sans.clone().set_weight(FontWeight::Bold);
    let italic: TextStyle = *sans.clone().set_italic(true);
    let mono: TextStyle = *sans.clone().set_family(FontFamily::Monospace);
    let k_sans: TextShapingKey = TextShapingKey::from_text("Alpha Beta", sans, "en-US", false, 1);
    let k_bold: TextShapingKey = TextShapingKey::from_text("Alpha Beta", bold, "en-US", false, 1);
    let k_italic: TextShapingKey =
        TextShapingKey::from_text("Alpha Beta", italic, "en-US", false, 1);
    let k_mono: TextShapingKey = TextShapingKey::from_text("Alpha Beta", mono, "en-US", false, 1);
    let k_rtl: TextShapingKey = TextShapingKey::from_text("Alpha Beta", sans, "ar-SA", true, 1);
    let k_prehashed: TextShapingKey =
        TextShapingKey::from_text_hash(0x1234_5678_9ABC_DEF0, 10, sans, 0xCAFE, false, 1);
    assert_ne!(k_sans, k_bold);
    assert_ne!(k_sans, k_italic);
    assert_ne!(k_sans, k_mono);
    assert_ne!(k_sans, k_rtl);
    assert_ne!(k_sans.fast_hash(), k_prehashed.fast_hash());
    assert!(cache.peek_shaped(&k_sans).is_none());
    let _: &ShapedGlyphRun = cache.get_or_shape(k_sans, || (vec![8.0; 10], 80.0));
    let _: &ShapedGlyphRun = cache.get_or_shape(k_bold, || (vec![8.5; 10], 85.0));
    let _: &ShapedGlyphRun = cache.get_or_shape(k_italic, || (vec![8.1; 10], 81.0));
    let _: &ShapedGlyphRun = cache.get_or_shape(k_mono, || (vec![9.0; 10], 90.0));
    let _: &ShapedGlyphRun = cache.get_or_shape(k_rtl, || (vec![8.2; 10], 82.0));
    let _: &ShapedGlyphRun = cache.get_or_shape(k_prehashed, || (vec![7.5; 10], 75.0));
    assert_eq!(cache.get_shaping_misses(), 6);
    assert_eq!(cache.get_shaping_hits(), 0);
    assert_eq!(cache.peek_shaped(&k_sans).unwrap().get_total_width(), 80.0);
    assert_eq!(cache.peek_shaped(&k_bold).unwrap().get_total_width(), 85.0);
    assert_eq!(
        cache.peek_shaped(&k_prehashed).unwrap().get_total_width(),
        75.0
    );
    assert_eq!(cache.get_shaping_hits(), 0);
    let hit_sans: &ShapedGlyphRun =
        cache.get_or_shape(k_sans, || panic!("single-probe cache must hit"));
    assert_eq!(hit_sans.get_total_width(), 80.0);
    let hit_pre: &ShapedGlyphRun =
        cache.get_or_shape(k_prehashed, || panic!("prehashed key must hit"));
    assert_eq!(hit_pre.get_total_width(), 75.0);
    assert_eq!(cache.get_shaping_hits(), 2);
    let lb_sans: LineBreakKey = k_sans.line_break_key(Some(120.0), sans);
    let lb_bold: LineBreakKey = k_bold.line_break_key(Some(120.0), bold);
    let lb_unbounded: LineBreakKey = k_sans.line_break_key(None, sans);
    assert_ne!(lb_sans, lb_bold);
    assert_ne!(lb_sans, lb_unbounded);
    assert!(cache.peek_line_break(&lb_sans).is_none());
    let _: &TextLayoutResult = cache.get_or_break_lines(lb_sans, || {
        DeterministicTextMeasurer.measure("Alpha Beta", sans, Some(120.0))
    });
    let _: &TextLayoutResult = cache.get_or_break_lines(lb_bold, || {
        DeterministicTextMeasurer.measure("Alpha Beta", bold, Some(120.0))
    });
    assert!(cache.peek_line_break(&lb_sans).is_some());
    let _: &TextLayoutResult = cache.get_or_break_lines(lb_sans, || {
        panic!("line break entry must hit in single probe")
    });
    assert_eq!(cache.get_line_break_hits(), 1);
    assert_eq!(cache.get_line_break_misses(), 2);
    assert_eq!(cache.total_entries(), 8);
    assert!(cache.invalidate_font_chain(2));
    assert_eq!(cache.total_entries(), 0);
    assert_eq!(cache.get_resident_bytes(), 0);
    assert!(cache.peek_shaped(&k_sans).is_none());
    assert!(cache.peek_line_break(&lb_sans).is_none());
}

#[test]
fn text_shaping_cache_o1_intrusive_lru_eviction_respects_mru_order_and_rehash() {
    let mut cache: TextShapingCache = TextShapingCache::with_budget(TEXT_SHAPING_MIN_BUDGET_BYTES);
    let style: TextStyle = *TextStyle::default().set_font_size(14.0);
    let k_hot: TextShapingKey =
        TextShapingKey::from_text("HOT_PINNED_LABEL", style, "en", false, 1);
    let lb_hot: LineBreakKey = k_hot.line_break_key(Some(200.0), style);
    let _: &ShapedGlyphRun = cache.get_or_shape(k_hot, || (vec![8.0; 16], 128.0));
    let _: &TextLayoutResult = cache.get_or_break_lines(lb_hot, || {
        DeterministicTextMeasurer.measure("HOT_PINNED_LABEL", style, Some(200.0))
    });
    for idx in 0..140u64 {
        let cold_key: TextShapingKey =
            TextShapingKey::from_text_hash(0xA000_0000 + idx, 32, style, 1, false, 1);
        let _: &ShapedGlyphRun = cache.get_or_shape(cold_key, || (vec![7.0; 32], 224.0));
        let cold_lb: LineBreakKey = cold_key.line_break_key(Some(160.0), style);
        let _: &TextLayoutResult = cache.get_or_break_lines(cold_lb, || {
            DeterministicTextMeasurer.measure("Cold streaming paragraph entry", style, Some(160.0))
        });
        if idx % 3 == 0 {
            let _: &ShapedGlyphRun =
                cache.get_or_shape(k_hot, || panic!("hot shape key must stay MRU"));
            let _: &TextLayoutResult =
                cache.get_or_break_lines(lb_hot, || panic!("hot line-break key must stay MRU"));
        }
    }
    assert!(cache.get_resident_bytes() <= TEXT_SHAPING_MIN_BUDGET_BYTES);
    assert!(cache.get_evictions() >= 100);
    assert!(cache.peek_shaped(&k_hot).is_some());
    assert!(cache.peek_line_break(&lb_hot).is_some());
    let oldest_cold: TextShapingKey =
        TextShapingKey::from_text_hash(0xA000_0000, 32, style, 1, false, 1);
    assert!(cache.peek_shaped(&oldest_cold).is_none());
}

#[test]
fn glyph_atlas_zero_alloc_lookup_fast_paths_and_fence_reclamation() {
    let provider: NativeSystemFont = NativeSystemFont::deterministic();
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    atlas.begin_frame_fence(7);
    let key_a: GlyphKey = GlyphKey::new('A', 160, false);
    let key_cjk: GlyphKey = GlyphKey::new('中', 160, false);
    assert!(atlas.lookup_slot(key_a).is_none());
    assert!(atlas.lookup(key_a).is_none());
    let _: &RasterizedGlyph = atlas.get_or_rasterize_with(key_a, &provider);
    let _: &RasterizedGlyph = atlas.get_or_rasterize_with(key_cjk, &provider);
    let hits_before: u64 = atlas.get_cache_hits();
    let slot_a: u32 = atlas.lookup_slot(key_a).unwrap();
    let slot_cjk: u32 = atlas.lookup_slot(key_cjk).unwrap();
    assert_eq!(
        atlas.lookup(key_a).unwrap().get_advance(),
        atlas.get_glyph_by_slot(slot_a).unwrap().get_advance()
    );
    assert_eq!(
        atlas.lookup(key_cjk).unwrap().get_advance(),
        atlas.get_glyph_by_slot(slot_cjk).unwrap().get_advance()
    );
    assert_eq!(atlas.lookup_ascii_slot(0, b'A'), Some(slot_a));
    assert_eq!(atlas.lookup_ascii_slot(0, b'Z'), None);
    assert_eq!(atlas.lookup_ascii_slot(0, 200), None);
    assert_eq!(atlas.get_cache_hits(), hits_before);
    assert!(!atlas.invalidate_for_render_params(1.0, AntialiasingMode::AnalyticalSdf, 1));
    assert!(atlas.invalidate_for_render_params(2.0, AntialiasingMode::AnalyticalSdf, 1));
    assert_eq!(atlas.len(), 0);
    assert!(atlas.lookup(key_a).is_none());
    assert!(atlas.get_pending_reclaim_bytes() > 0);
    assert_eq!(atlas.complete_fence(6), 0);
    assert_eq!(atlas.complete_fence(7), 2);
    assert_eq!(atlas.get_pending_reclaim_bytes(), 0);
}

#[test]
fn glyph_atlas_collect_missing_and_prewarm_batch_amortize_provider_calls() {
    let provider: BatchCountingProvider = BatchCountingProvider::new();
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    let inserted_first: usize = atlas.prewarm_text_with("AAA BBB CCC", 16.0, style, &provider);
    assert_eq!(inserted_first, 4);
    assert_eq!(provider.batch_calls.get(), 1);
    assert_eq!(provider.single_calls.get(), 0);
    assert_eq!(provider.total_batch_keys.get(), 4);
    let inserted_second: usize = atlas.prewarm_text_with("AAA BBB CCC", 16.0, style, &provider);
    assert_eq!(inserted_second, 0);
    assert_eq!(provider.batch_calls.get(), 1);
    let keys: [GlyphKey; 5] = [
        GlyphKey::from_text_style('A', 16.0, style),
        GlyphKey::from_text_style('D', 16.0, style),
        GlyphKey::from_text_style('E', 16.0, style),
        GlyphKey::from_text_style('D', 16.0, style),
        GlyphKey::from_text_style('B', 16.0, style),
    ];
    let mut missing: Vec<GlyphKey> = Vec::with_capacity(8);
    let missing_count: usize = atlas.collect_missing_keys(&keys, &mut missing);
    assert_eq!(missing_count, 2);
    assert_eq!(missing.len(), 2);
    let inserted_third: usize = atlas.prewarm_batch_with(&keys, &provider);
    assert_eq!(inserted_third, 2);
    assert_eq!(provider.batch_calls.get(), 2);
    assert_eq!(provider.total_batch_keys.get(), 6);
    assert!(
        atlas
            .lookup(GlyphKey::from_text_style('D', 16.0, style))
            .is_some()
    );
    assert!(
        atlas
            .lookup(GlyphKey::from_text_style('E', 16.0, style))
            .is_some()
    );
}

#[test]
fn web_css_font_cache_avoids_redundant_formatting_and_formats_all_styles() {
    let mut cache: WebCssFontCache = WebCssFontCache::new();
    assert!(cache.is_empty());
    let sans: TextStyle = *TextStyle::default().set_font_size(16.0);
    let bold_italic_mono: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_weight(FontWeight::Bold)
        .set_italic(true)
        .set_family(FontFamily::Monospace);
    let k_sans: GlyphKey = GlyphKey::from_text_style('A', 16.0, sans);
    let k_mono: GlyphKey = GlyphKey::from_text_style('B', 14.0, bold_italic_mono);
    let (sig_sans, css_sans): (u32, String) = {
        let (sig, decl): (u32, &str) = cache.resolve(k_sans);
        (sig, decl.to_string())
    };
    assert!(css_sans.starts_with("400 16px "));
    assert!(css_sans.contains(FONT_FAMILY_WEB_SYSTEM));
    let (sig_mono, css_mono): (u32, String) = {
        let (sig, decl): (u32, &str) = cache.resolve(k_mono);
        (sig, decl.to_string())
    };
    assert_ne!(sig_sans, sig_mono);
    assert!(css_mono.starts_with("italic 700 14px "));
    assert!(css_mono.contains(FONT_FAMILY_WEB_MONO));
    assert_eq!(css_mono, format_web_css_font(k_mono));
    for _ in 0..100 {
        let (s1, _): (u32, &str) = cache.resolve(k_sans);
        let (s2, _): (u32, &str) = cache.resolve(k_mono);
        assert_eq!(s1, sig_sans);
        assert_eq!(s2, sig_mono);
    }
    assert_eq!(cache.get_misses(), 2);
    assert_eq!(cache.get_hits(), 200);
    for idx in 0..80u16 {
        let entry_index: GlyphKey = GlyphKey::new('A', 100 + idx, idx % 2 == 1);
        let _: (u32, &str) = cache.resolve(entry_index);
    }
    assert!(cache.len() <= 64);
    cache.clear();
    assert!(cache.is_empty());
}

#[test]
fn web_glyph_strip_packer_produces_non_overlapping_shelves_within_budget() {
    let mut items: Vec<(GlyphKey, u32, u32, u32)> = Vec::with_capacity(96);
    for idx in 0..96u32 {
        let ch: char = char::from_u32(33 + (idx % 90)).unwrap_or('A');
        let key: GlyphKey = GlyphKey::new(ch, 160, idx % 3 == 0);
        let width_val: u32 = 10 + (idx % 12);
        let height_val: u32 = 18 + (idx % 6);
        let adv: u32 = width_val - 2;
        items.push((key, width_val, height_val, adv));
    }
    let gpu_batch: WebGlyphStripBatch = SystemFontInfo::pack_glyph_strip_placements(&items, 256, 0);
    assert_eq!(gpu_batch.get_readbacks_performed(), 0);
    assert_eq!(gpu_batch.get_placements().len(), 96);
    assert!(gpu_batch.get_strip_width() <= 256);
    assert!(gpu_batch.get_strip_height() > 18);
    let sw_batch: WebGlyphStripBatch =
        SystemFontInfo::pack_glyph_strip_placements(&items, WEB_GLYPH_STRIP_MAX_WIDTH, 1);
    assert_eq!(sw_batch.get_readbacks_performed(), 1);
    assert_eq!(sw_batch.get_placements().len(), 96);
    let placements: &[GlyphStripPlacement] = gpu_batch.get_placements().as_slice();
    for (item_index, alpha_val) in placements.iter().enumerate() {
        assert!(alpha_val.get_x() + alpha_val.get_width() < gpu_batch.get_strip_width());
        assert!(alpha_val.get_y() + alpha_val.get_height() < gpu_batch.get_strip_height());
        for blue_val in placements.iter().skip(item_index + 1) {
            let sep_x: bool = alpha_val.get_x() + alpha_val.get_width() < blue_val.get_x()
                || blue_val.get_x() + blue_val.get_width() < alpha_val.get_x();
            let sep_y: bool = alpha_val.get_y() + alpha_val.get_height() < blue_val.get_y()
                || blue_val.get_y() + blue_val.get_height() < alpha_val.get_y();
            assert!(sep_x || sep_y);
        }
    }
    let empty_batch: WebGlyphStripBatch = SystemFontInfo::pack_glyph_strip_placements(&[], 256, 0);
    assert_eq!(empty_batch.get_strip_width(), 0);
    assert_eq!(empty_batch.get_strip_height(), 0);
    assert!(empty_batch.get_placements().is_empty());
}

#[test]
fn optical_size_invariant_glyph_advances_match_deterministic_measurer_across_dpr_and_scripts() {
    let font: NativeSystemFont = NativeSystemFont::system();
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let regular_14: TextStyle = *TextStyle::default().set_font_size(14.0);
    let medium_14: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_weight(FontWeight::Medium);
    let bold_14: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_weight(FontWeight::SemiBold);
    assert_eq!(text_bold_advance_factor(medium_14), 1.0);
    assert_eq!(
        measure_char_advance('a', medium_14),
        measure_char_advance('a', regular_14)
    );
    assert_eq!(
        measure_char_advance('文', bold_14),
        measure_char_advance('文', regular_14)
    );
    assert!(measure_char_advance('🚀', regular_14) >= 14.0);
    assert!(measure_char_advance('α', regular_14) < measure_char_advance('文', regular_14));
    let samples: [(&str, TextStyle); 6] = [
        (
            "highlighted callouts",
            *TextStyle::default()
                .set_font_size(13.5)
                .set_weight(FontWeight::Medium),
        ),
        ("https://euv-dev.github.io/euv/", bold_14),
        ("Documentation Links", bold_14),
        ("0% CPU", regular_14),
        ("查看完整文档链接", bold_14),
        ("高亮标签与超链接", medium_14),
    ];
    let linux_freetype: bool =
        cfg!(target_os = "linux") && font.font_info().get_backend() == FontRenderBackend::FreeType;
    let deterministic_font: NativeSystemFont = NativeSystemFont::deterministic();
    for (sample_text, style) in samples.into_iter() {
        let measured_w: f32 = measurer.measure_size(sample_text, style, None).get_width();
        let min_det_delta: f32 = -(measured_w * 0.04).max(5.0);
        let min_native_delta: f32 = if linux_freetype {
            -(measured_w * 0.16).max(10.0)
        } else {
            min_det_delta
        };
        for (provider_label, provider, min_delta) in [
            ("native", &font, min_native_delta),
            ("deterministic", &deterministic_font, min_det_delta),
        ]
        .into_iter()
        {
            let mut widths_by_dpr: [f32; 3] = [0.0; 3];
            for (dpr_idx, scale) in [1.0_f32, 2.0_f32, 3.0_f32].into_iter().enumerate() {
                let mut total_phys: f32 = 0.0;
                for ch in sample_text.chars() {
                    if ch == ' ' {
                        total_phys += measure_char_advance(' ', style) * scale;
                    } else {
                        let key: GlyphKey =
                            GlyphKey::from_text_style(ch, style.get_font_size() * scale, style);
                        let glyph: RasterizedGlyph = provider
                            .rasterize(key)
                            .unwrap_or_else(|| rasterize_glyph(key));
                        total_phys += glyph.get_advance() as f32;
                    }
                }
                widths_by_dpr[dpr_idx] = total_phys / scale;
            }
            let char_count: f32 = sample_text.chars().count() as f32;
            let max_1x_2x_drift: f32 = (char_count * 0.30).max(5.0);
            let max_2x_3x_drift: f32 = (char_count * 0.15).max(3.0);
            assert!(
                (widths_by_dpr[1] - widths_by_dpr[0]).abs() <= max_1x_2x_drift
                    && (widths_by_dpr[2] - widths_by_dpr[1]).abs() <= max_2x_3x_drift,
                "DPR optical advance drift ({provider_label}) for {sample_text:?}: dpr_widths={widths_by_dpr:?}"
            );
            for (dpr_idx, rendered_w) in widths_by_dpr.into_iter().enumerate() {
                let delta: f32 = measured_w - rendered_w;
                assert!(
                    (min_delta..=10.0).contains(&delta),
                    "excess width mismatch ({provider_label}) for {sample_text:?} at dpr_idx={dpr_idx}: measured={measured_w} rendered={rendered_w} delta={delta} range={min_delta}..=10.0"
                );
            }
        }
    }
}

#[test]
fn glyph_atlas_pack_rgba_shares_backing_buffers_across_same_revision() {
    let provider: NativeSystemFont = NativeSystemFont::deterministic();
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    for ch in ['A', 'g', '9', '跨', '端'] {
        let key: GlyphKey = GlyphKey::new(ch, 160, false);
        let _: &RasterizedGlyph = atlas.get_or_rasterize_with(key, &provider);
    }
    let packed_a: PackedGlyphAtlas = atlas.pack_rgba_atlas();
    let packed_b: PackedGlyphAtlas = atlas.pack_rgba_atlas();
    assert_eq!(packed_a.get_revision(), packed_b.get_revision());
    assert_eq!(packed_a.get_width(), packed_b.get_width());
    assert_eq!(packed_a.get_height(), packed_b.get_height());
    assert_eq!(packed_a.get_regions().len(), 5);
    assert_eq!(packed_b.get_regions().len(), 5);
    assert_eq!(
        packed_a.get_pixels().as_ptr(),
        packed_b.get_pixels().as_ptr()
    );
    let extra_key: GlyphKey = GlyphKey::new('框', 160, false);
    let _: &RasterizedGlyph = atlas.get_or_rasterize_with(extra_key, &provider);
    let packed_c: PackedGlyphAtlas = atlas.pack_rgba_atlas();
    assert_ne!(packed_c.get_revision(), packed_a.get_revision());
    assert_eq!(packed_c.get_regions().len(), 6);
    assert!(packed_c.get_regions().contains_key(&extra_key));
}

#[test]
fn deterministic_measurer_ascii_fast_paths_match_char_sum_exactly() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let mono_style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_family(FontFamily::Monospace)
        .set_letter_spacing(0.5);
    let prop_style: TextStyle = *TextStyle::default()
        .set_font_size(15.5)
        .set_weight(FontWeight::Bold)
        .set_letter_spacing(0.25);
    let samples: [&str; 3] = [
        "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!@#$%^&*()",
        "Monospace line with tabs\tand spaces   12345",
        "The quick brown fox jumps over the lazy dog 480Hz!",
    ];
    for style in [mono_style, prop_style] {
        for sample in samples {
            let expected_w: f32 = sample
                .chars()
                .map(|ch: char| measure_char_advance(ch, style))
                .sum();
            let measured: TextLayoutResult = measurer.measure(sample, style, None);
            let measured_sz: Size = measurer.measure_size(sample, style, None);
            assert!((measured.get_size().get_width() - expected_w).abs() <= 1e-3);
            assert!((measured_sz.get_width() - expected_w).abs() <= 1e-3);
        }
    }
}

#[test]
fn emoji_and_complex_grapheme_clusters_measure_and_rasterize_without_tofu() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    let single_emoji_w: f32 = measurer.measure_size("😀", style, None).get_width();
    let zwj_family_w: f32 = measurer.measure_size("👨‍👩‍👧‍👦", style, None).get_width();
    let flag_cn_w: f32 = measurer.measure_size("🇨🇳", style, None).get_width();
    let skin_thumb_w: f32 = measurer.measure_size("👍🏽", style, None).get_width();
    let red_heart_w: f32 = measurer.measure_size("❤️", style, None).get_width();
    assert!(
        (zwj_family_w - single_emoji_w).abs() <= 1.0,
        "ZWJ family emoji must measure as one emoji width: zwj={zwj_family_w} single={single_emoji_w}"
    );
    assert!(
        (flag_cn_w - single_emoji_w).abs() <= 1.0,
        "flag emoji must measure as one emoji width: flag={flag_cn_w} single={single_emoji_w}"
    );
    assert!(
        (skin_thumb_w - single_emoji_w).abs() <= 1.0,
        "skin-tone emoji must measure as one emoji width: skin={skin_thumb_w} single={single_emoji_w}"
    );
    assert!(
        (red_heart_w - single_emoji_w).abs() <= 1.0,
        "VS16 heart emoji must measure as one emoji width: heart={red_heart_w} single={single_emoji_w}"
    );
    let zwj_glyph: RasterizedGlyph =
        rasterize_glyph(GlyphKey::from_text_style('\u{200D}', 16.0, style));
    let vs16_glyph: RasterizedGlyph =
        rasterize_glyph(GlyphKey::from_text_style('\u{FE0F}', 16.0, style));
    assert_eq!(zwj_glyph.get_advance(), 0);
    assert!(zwj_glyph.get_coverage().iter().all(|&px: &u8| px == 0));
    assert_eq!(vs16_glyph.get_advance(), 0);
    assert!(vs16_glyph.get_coverage().iter().all(|&px: &u8| px == 0));
    let sys_font: NativeSystemFont = NativeSystemFont::system();
    let det_font: NativeSystemFont = NativeSystemFont::deterministic();
    for provider in [&sys_font, &det_font] {
        for emoji_ch in ['😀', '🚀'] {
            let key: GlyphKey = GlyphKey::from_text_style(emoji_ch, 24.0, style);
            let glyph: RasterizedGlyph = provider.rasterize(key).unwrap();
            let px_count: usize = (glyph.get_width() as usize) * (glyph.get_height() as usize);
            assert!(px_count > 0);
            assert_eq!(
                glyph.get_coverage().len(),
                px_count * 4,
                "emoji glyph must rasterize as color RGBA8"
            );
            let has_visible: bool = glyph
                .get_coverage()
                .as_chunks::<4>()
                .0
                .iter()
                .any(|px: &[u8; 4]| px[3] > 32);
            assert!(has_visible, "emoji glyph must contain visible pixels");
        }
        let mut atlas: GlyphAtlas = GlyphAtlas::default();
        for cluster in ["❤️", "👍🏽", "👨‍👩‍👧‍👦", "🇨🇳"] {
            let glyph: RasterizedGlyph = atlas
                .get_or_rasterize_cluster_with(cluster, 24.0, style, provider)
                .clone();
            assert!(
                glyph.is_color_rgba(),
                "cluster {cluster:?} must rasterize as color RGBA8"
            );
            assert!(glyph.get_advance() > 0);
            let has_visible: bool = glyph
                .get_coverage()
                .as_chunks::<4>()
                .0
                .iter()
                .any(|px: &[u8; 4]| px[3] > 32);
            assert!(
                has_visible,
                "cluster {cluster:?} must produce visible pixels"
            );
        }
    }
    let flags: &str = "🇨🇳🇺🇸";
    let first_flag_end: usize = next_grapheme_boundary(flags, 0);
    assert_eq!(&flags[..first_flag_end], "🇨🇳");
    assert_eq!(next_grapheme_boundary(flags, first_flag_end), flags.len());
    assert_eq!(prev_grapheme_boundary(flags, flags.len()), first_flag_end);
    assert_eq!(prev_grapheme_boundary(flags, first_flag_end), 0);
    let family: &str = "👨‍👩‍👧‍👦";
    assert_eq!(next_grapheme_boundary(family, 0), family.len());
    assert_eq!(prev_grapheme_boundary(family, family.len()), 0);
    assert_eq!(snap_grapheme_boundary(family, 4), 0);
    let keycap: &str = "1\u{FE0F}\u{20E3}";
    assert_eq!(next_grapheme_boundary(keycap, 0), keycap.len());
    assert_eq!(prev_grapheme_boundary(keycap, keycap.len()), 0);
}

#[test]
fn emoji_grapheme_combining_atlas_and_measurer_coverage_matrix() {
    let combining_samples: [char; 34] = [
        '\u{200B}',
        '\u{200D}',
        '\u{FE0F}',
        '\u{20E3}',
        '\u{1F3FB}',
        '\u{E0020}',
        '\u{0301}',
        '\u{0483}',
        '\u{0591}',
        '\u{05BF}',
        '\u{05C1}',
        '\u{05C2}',
        '\u{05C4}',
        '\u{05C5}',
        '\u{05C7}',
        '\u{0610}',
        '\u{064B}',
        '\u{0670}',
        '\u{06D6}',
        '\u{06DF}',
        '\u{06E7}',
        '\u{06E8}',
        '\u{06EA}',
        '\u{0900}',
        '\u{093A}',
        '\u{0951}',
        '\u{0962}',
        '\u{0963}',
        '\u{0E31}',
        '\u{0E34}',
        '\u{0E47}',
        '\u{1AB0}',
        '\u{1DC0}',
        '\u{FE20}',
    ];
    for ch in combining_samples {
        assert!(is_zero_width_or_combining(ch));
    }
    let extra_combining: [char; 4] = ['\u{20D0}', '\u{302A}', '\u{3099}', '\u{309A}'];
    for ch in extra_combining {
        assert!(is_zero_width_or_combining(ch));
    }
    assert!(!is_zero_width_or_combining('A'));
    assert!(!is_zero_width_or_combining('中'));
    let emoji_samples: [char; 14] = [
        '\u{203C}',
        '\u{2049}',
        '\u{2122}',
        '\u{2139}',
        '\u{2194}',
        '\u{21A9}',
        '\u{21AA}',
        '\u{231A}',
        '\u{2934}',
        '\u{3030}',
        '\u{303D}',
        '\u{3297}',
        '\u{3299}',
        '\u{1F600}',
    ];
    for ch in emoji_samples {
        assert!(is_emoji_unicode(ch));
    }
    assert!(!is_emoji_unicode('A'));
    assert!(!is_emoji_presentation_cluster(""));
    assert!(!is_emoji_presentation_cluster("A"));
    assert!(!is_emoji_presentation_cluster("e\u{0301}"));
    assert!(!is_emoji_presentation_cluster("\u{2764}\u{FE0E}"));
    assert!(is_emoji_presentation_cluster("❤️"));
    assert!(is_emoji_presentation_cluster("1\u{FE0F}\u{20E3}"));
    assert!(is_emoji_presentation_cluster("👍🏽"));
    assert!(is_emoji_presentation_cluster("🇨🇳"));
    assert!(is_emoji_presentation_cluster("👨‍👩‍👧‍👦"));
    assert_eq!(next_grapheme_boundary("", 0), 0);
    assert_eq!(next_grapheme_boundary("abc", 99), 3);
    assert_eq!(next_grapheme_boundary("\r\nab", 0), 2);
    assert_eq!(next_grapheme_boundary("😀a", 1), 4);
    assert_eq!(next_grapheme_boundary("🇨", 0), "🇨".len());
    let trailing_zwj: &str = "👨\u{200D}";
    assert_eq!(next_grapheme_boundary(trailing_zwj, 0), trailing_zwj.len());
    assert_eq!(prev_grapheme_boundary("abc", 0), 0);
    assert_eq!(prev_grapheme_boundary("😀a", 2), 0);
    assert_eq!(prev_grapheme_boundary("e\u{0301}x", 3), 0);
    assert_eq!(snap_grapheme_boundary("😀a", 2), 0);
    assert_eq!(snap_grapheme_boundary("e\u{0301}x", 1), 0);
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    assert_eq!(GlyphKey::measure_grapheme_advance("", style), 0.0);
    assert!(GlyphKey::measure_grapheme_advance("A", style) > 0.0);
    assert!(GlyphKey::measure_grapheme_advance("👨‍👩‍👧‍👦", style) > 0.0);
    assert!(GlyphKey::measure_grapheme_advance("e\u{0301}", style) > 0.0);
    assert_eq!(GlyphKey::measure_grapheme_advance("\u{0301}", style), 0.0);
    for skin_cluster in ["👍🏻", "👍🏼", "👍🏽", "👍🏾", "👍🏿", "💖", "💗", "💙", "💚", "⭐"]
    {
        let g: RasterizedGlyph = rasterize_emoji_deterministic(skin_cluster, 24.0);
        assert!(g.is_color_rgba());
        assert!(g.get_advance() > 0);
    }
    let empty_cluster: RasterizedGlyph = rasterize_cluster_deterministic("", 20.0, style);
    assert_eq!(empty_cluster.get_advance(), 0);
    let accent_cluster: RasterizedGlyph = rasterize_cluster_deterministic("e\u{0301}", 20.0, style);
    assert!(accent_cluster.get_advance() > 0);
    let combining_only: RasterizedGlyph = rasterize_cluster_deterministic("\u{0301}", 20.0, style);
    assert_eq!(combining_only.get_advance(), 0);
    let zw_uni: RasterizedGlyph =
        rasterize_unicode_deterministic(GlyphKey::from_text_style('\u{200B}', 20.0, style));
    assert_eq!(zw_uni.get_advance(), 0);
    let sys: NativeSystemFont = NativeSystemFont::system();
    let empty_sys: RasterizedGlyph = sys.rasterize_cluster("", 20.0, style).unwrap();
    assert_eq!(empty_sys.get_advance(), 0);
    let zw_sys: RasterizedGlyph = sys
        .rasterize(GlyphKey::from_text_style('\u{200B}', 20.0, style))
        .unwrap();
    assert_eq!(zw_sys.get_advance(), 0);
    let mut zw_buf: Vec<u8> = vec![1, 2, 3];
    let zw_into: (u32, u32, u32) = rasterize_native_glyph_into(
        GlyphKey::from_text_style('\u{200B}', 20.0, style),
        &mut zw_buf,
    )
    .unwrap();
    assert_eq!(zw_into, (0, 0, 0));
    assert!(zw_buf.is_empty());
    let mono_a_key: GlyphKey = GlyphKey::from_text_style('A', 20.0, style);
    let mono_check_key: GlyphKey = GlyphKey::from_text_style('✓', 20.0, style);
    let color_smile_key: GlyphKey = GlyphKey::from_text_style('😀', 20.0, style);
    assert!(should_accept_native_glyph_bitmap(mono_a_key, 12, 16, 192));
    assert!(should_accept_native_glyph_bitmap(
        mono_check_key,
        12,
        16,
        192
    ));
    assert!(!should_accept_native_glyph_bitmap(
        color_smile_key,
        28,
        31,
        868
    ));
    assert!(!should_accept_native_glyph_bitmap(color_smile_key, 0, 0, 0));
    assert!(should_accept_native_glyph_bitmap(
        color_smile_key,
        28,
        31,
        3472
    ));
    let batch_keys: [GlyphKey; 3] = [
        GlyphKey::from_text_style('\u{200B}', 20.0, style),
        mono_a_key,
        color_smile_key,
    ];
    let batch_out: Vec<Option<RasterizedGlyph>> = sys.rasterize_batch(&batch_keys);
    assert_eq!(batch_out.len(), 3);
    assert_eq!(batch_out[0].as_ref().unwrap().get_advance(), 0);
    assert!(batch_out[2].as_ref().unwrap().is_color_rgba());
    let accent_sys: RasterizedGlyph = sys.rasterize_cluster("e\u{0301}", 24.0, style).unwrap();
    assert!(accent_sys.get_advance() > 0);
    assert!(!accent_sys.is_color_rgba());
    let batch_provider: BatchCountingProvider = BatchCountingProvider::new();
    let default_trait_glyph: RasterizedGlyph =
        batch_provider.rasterize_cluster("👨‍👩‍👧‍👦", 24.0, style).unwrap();
    assert!(default_trait_glyph.is_color_rgba());
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let slot_first: u32 = atlas.get_or_rasterize_cluster_slot_with("👍🏽", 24.0, style, &sys);
    let hits_before: u64 = atlas.get_cache_hits();
    let slot_second: u32 = atlas.get_or_rasterize_cluster_slot_with("👍🏽", 24.0, style, &sys);
    assert_eq!(slot_first, slot_second);
    assert_eq!(atlas.get_cache_hits(), hits_before + 1);
    let emoji_key: GlyphKey = GlyphKey::from_text_style('😀', 24.0, style);
    let _: &RasterizedGlyph = atlas.get_or_rasterize_with(emoji_key, &sys);
    let packed_single: PackedGlyphAtlas = atlas.pack_rgba_atlas();
    assert!(packed_single.get_width() > 0 && packed_single.get_height() > 0);
    assert!(packed_single.get_regions().contains_key(&emoji_key));
    let packed_multi: PackedMultiPageGlyphAtlas = atlas.pack_multipage_rgba_atlas(512, 4);
    assert!(!packed_multi.get_pages().is_empty());
    assert!(packed_multi.get_placements().contains_key(&emoji_key));
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let mixed: &str = "Hi 中文 😀 👨‍👩‍👧‍👦 e\u{0301} \u{200B} world café";
    let wrapped_sz: Size = measurer.measure_size(mixed, style, Some(64.0));
    assert!(wrapped_sz.get_width() > 0.0 && wrapped_sz.get_height() > 16.0);
    let wrapped_layout: TextLayoutResult = measurer.measure(mixed, style, Some(64.0));
    assert!(wrapped_layout.get_lines().len() >= 2);
    let unwrapped_layout: TextLayoutResult = measurer.measure("e\u{0301} 😀 \u{200B}", style, None);
    assert_eq!(unwrapped_layout.get_lines().len(), 1);
    let mut ellip_style: TextStyle = style;
    let _: &mut TextStyle = ellip_style.set_overflow(TextOverflow::Ellipsis);
    let ellip_layout: TextLayoutResult = measurer.measure(mixed, ellip_style, Some(52.0));
    assert_eq!(ellip_layout.get_lines().len(), 1);
    let ellip_plain: TextLayoutResult =
        measurer.measure("e\u{0301} 😀 👨‍👩‍👧‍👦 中文", ellip_style, Some(40.0));
    assert_eq!(ellip_plain.get_lines().len(), 1);
}

#[test]
fn font_nan_inf_and_malformed_buffer_defensive_boundaries_never_panic() {
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    let key_nan_style: GlyphKey = GlyphKey::from_style('A', f32::NAN, FontWeight::Bold);
    let key_inf_text: GlyphKey = GlyphKey::from_text_style('A', f32::INFINITY, style);
    let key_resized: GlyphKey = key_nan_style.with_physical_size(f32::NEG_INFINITY);
    assert!(key_nan_style.physical_size_px() >= GLYPH_MIN_PHYSICAL_PX);
    assert!(key_inf_text.physical_size_px() <= GLYPH_ANALYTIC_MAX_PHYSICAL_PX);
    assert!(key_resized.physical_size_px() >= GLYPH_MIN_PHYSICAL_PX);
    let truncated_glyph: RasterizedGlyph = RasterizedGlyph::new(8, 8, 8, vec![255, 255, 0, 0]);
    let sdf: SdfGlyphField = build_glyph_sdf_field(&truncated_glyph, f32::NAN, f32::NAN);
    assert_eq!(sdf.get_width(), 8);
    assert_eq!(sdf.get_height(), 8);
    let eval_nan: RasterizedGlyph = evaluate_glyph_sdf(&sdf, f32::NAN);
    assert!(eval_nan.get_advance() >= 4);
    let malformed_sdf: SdfGlyphField = SdfGlyphField::new(8, 8, f32::NAN, 4.0, f32::NAN, vec![0.0]);
    let eval_malformed: RasterizedGlyph = evaluate_glyph_sdf(&malformed_sdf, 24.0);
    assert!(eval_malformed.get_advance() >= 4);
    let nan_emoji: RasterizedGlyph = rasterize_emoji_deterministic("😀", f32::NAN);
    assert!(nan_emoji.is_color_rgba());
    assert!(nan_emoji.get_advance() >= 8);
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let det: NativeSystemFont = NativeSystemFont::deterministic();
    let slot: u32 = atlas.get_or_rasterize_cluster_slot_with("👨‍👩‍👧‍👦", f32::NAN, style, &det);
    assert!(atlas.get_glyph_by_slot(slot).is_some());
    let mut nan_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = nan_style
        .set_font_size(f32::NAN)
        .set_letter_spacing(f32::NAN);
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let sz: Size = measurer.measure_size("Hello 😀 中文", nan_style, Some(100.0));
    assert!(sz.get_width().is_finite() && sz.get_height().is_finite());
    let layout: TextLayoutResult = measurer.measure("Hello 😀 中文", nan_style, Some(100.0));
    assert!(layout.get_size().get_width().is_finite());
}

#[test]
fn decode_freetype_bitmap_into_enforces_abs_pitch_bounds_across_all_pixel_modes() {
    let mut dst: Vec<u8> = Vec::new();
    let gray_src: [u8; 4] = [10, 20, 30, 40];
    SystemFontInfo::decode_freetype_bitmap_into(
        &gray_src,
        (6, 2, 2, FT_PIXEL_MODE_GRAY),
        (8, 4, 1, 1),
        &mut dst,
    );
    assert_eq!(dst.len(), 32);
    assert_eq!(dst[8 + 1], 10);
    assert_eq!(dst[8 + 2], 20);
    assert_eq!(dst[8 + 3], 0);
    assert_eq!(dst[16 + 1], 30);
    assert_eq!(dst[16 + 2], 40);
    SystemFontInfo::decode_freetype_bitmap_into(
        &gray_src,
        (2, 2, -2, FT_PIXEL_MODE_GRAY),
        (4, 2, 0, 0),
        &mut dst,
    );
    assert_eq!(dst[0], 30);
    assert_eq!(dst[1], 40);
    assert_eq!(dst[4], 10);
    assert_eq!(dst[5], 20);
    let mono_src: [u8; 1] = [0b1010_0000];
    SystemFontInfo::decode_freetype_bitmap_into(
        &mono_src,
        (16, 1, 1, FT_PIXEL_MODE_MONO),
        (16, 1, 0, 0),
        &mut dst,
    );
    assert_eq!(dst[0], 255);
    assert_eq!(dst[1], 0);
    assert_eq!(dst[2], 255);
    assert_eq!(dst[8], 0);
    let gray2_src: [u8; 1] = [0b11_10_01_00];
    SystemFontInfo::decode_freetype_bitmap_into(
        &gray2_src,
        (8, 1, 1, FT_PIXEL_MODE_GRAY2),
        (8, 1, 0, 0),
        &mut dst,
    );
    assert_eq!(dst[0], 255);
    assert_eq!(dst[1], 170);
    assert_eq!(dst[2], 85);
    assert_eq!(dst[3], 0);
    assert_eq!(dst[4], 0);
    let gray4_src: [u8; 1] = [0xF8];
    SystemFontInfo::decode_freetype_bitmap_into(
        &gray4_src,
        (6, 1, 1, FT_PIXEL_MODE_GRAY4),
        (6, 1, 0, 0),
        &mut dst,
    );
    assert_eq!(dst[0], 255);
    assert_eq!(dst[1], 136);
    assert_eq!(dst[2], 0);
    let bgra_src: [u8; 8] = [10, 20, 30, 255, 64, 32, 16, 128];
    SystemFontInfo::decode_freetype_bitmap_into(
        &bgra_src,
        (4, 1, 8, FT_PIXEL_MODE_BGRA),
        (4, 1, 0, 0),
        &mut dst,
    );
    assert_eq!(dst.len(), 16);
    assert_eq!(&dst[0..4], &[30, 20, 10, 255]);
    assert_eq!(dst[7], 128);
    assert_eq!(&dst[8..12], &[0, 0, 0, 0]);
    let unknown_src: [u8; 2] = [77, 88];
    SystemFontInfo::decode_freetype_bitmap_into(
        &unknown_src,
        (8, 1, 2, 99),
        (8, 1, -1, 0),
        &mut dst,
    );
    assert_eq!(dst[0], 88);
    assert_eq!(dst[1], 0);
    SystemFontInfo::decode_freetype_bitmap_into(
        &[],
        (4, 1, 4, FT_PIXEL_MODE_GRAY),
        (4, 1, 0, 0),
        &mut dst,
    );
    assert_eq!(dst, vec![0, 0, 0, 0]);
    SystemFontInfo::decode_freetype_bitmap_into(
        &gray_src,
        (2, 2, 2, FT_PIXEL_MODE_GRAY),
        (4, 2, 4, 0),
        &mut dst,
    );
    assert_eq!(dst, vec![0; 8]);
    SystemFontInfo::decode_freetype_bitmap_into(
        &gray_src,
        (2, 3, 2, FT_PIXEL_MODE_GRAY),
        (4, 2, 0, -1),
        &mut dst,
    );
    assert_eq!(dst[0], 30);
    assert_eq!(dst[1], 40);
    let bgra_zero_alpha: [u8; 4] = [10, 20, 30, 0];
    SystemFontInfo::decode_freetype_bitmap_into(
        &bgra_zero_alpha,
        (1, 1, 4, FT_PIXEL_MODE_BGRA),
        (1, 1, 0, 0),
        &mut dst,
    );
    assert_eq!(dst, vec![0, 0, 0, 0]);
}

#[test]
fn native_text_metrics_single_source_matches_rasterized_advances_for_mixed_cjk_latin_symbols() {
    for wide_ch in [
        '©', '™', '℃', '℉', '№', '㎡', '【', '】', '（', '）', '—', '…', '→', '🚀', '中',
    ] {
        assert!(
            is_wide_unicode(wide_ch),
            "expected {wide_ch:?} (U+{:04X}) to be classified as wide",
            wide_ch as u32
        );
    }
    let font: NativeSystemFont = NativeSystemFont::system();
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let regular_14: TextStyle = *TextStyle::default().set_font_size(14.0);
    let bold_14: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_weight(FontWeight::Bold);
    let italic_14: TextStyle = *TextStyle::default().set_font_size(14.0).set_italic(true);
    let mono_13: TextStyle = *TextStyle::default()
        .set_font_size(13.0)
        .set_family(FontFamily::Monospace);
    let samples: [&str; 4] = [
        "中英文(Mix)与符号：—…【测试】→ 100% ©™℃℉№㎡ 🚀",
        "Euv 框架（Zero-WebView）支持 CJK/English & 符号—测试！",
        "let msg: &str = \"Hello! 中文(OK)\"; // 100%",
        "Emoji 组合 👨‍💻✨ 与 [链接] + **加粗**",
    ];
    let styles: [TextStyle; 4] = [regular_14, bold_14, italic_14, mono_13];
    for scale in [1.0_f32, 2.0_f32] {
        with_native_text_metrics(true, scale, || {
            assert!(native_text_metrics_enabled());
            assert!((native_text_metrics_scale() - scale).abs() < 1e-4);
            for style in styles.into_iter() {
                for text in samples.into_iter() {
                    let measured_sz: Size = measurer.measure_size(text, style, None);
                    let measured_full: TextLayoutResult = measurer.measure(text, style, None);
                    assert!(
                        (measured_sz.get_width() - measured_full.get_size().get_width()).abs()
                            <= 0.05
                    );
                    let wrapped_sz: Size = measurer.measure_size(text, style, Some(180.0));
                    let wrapped_full: TextLayoutResult = measurer.measure(text, style, Some(180.0));
                    assert!(
                        (wrapped_sz.get_width() - wrapped_full.get_size().get_width()).abs()
                            <= 0.05
                    );
                    assert!(
                        (wrapped_sz.get_height() - wrapped_full.get_size().get_height()).abs()
                            <= 0.05
                    );
                    let mut sum_phys: f32 = 0.0;
                    let mut byte_idx: usize = 0;
                    let phys_fs: f32 = style.get_font_size() * scale;
                    while byte_idx < text.len() {
                        let next_idx: usize = next_grapheme_boundary(text, byte_idx);
                        let cluster: &str = &text[byte_idx..next_idx];
                        byte_idx = next_idx;
                        let Some(first_ch) = cluster.chars().next() else {
                            continue;
                        };
                        if cluster.len() == first_ch.len_utf8() {
                            if is_zero_width_or_combining(first_ch) {
                                continue;
                            }
                            if first_ch == ' ' {
                                sum_phys += measure_effective_glyph_advance_phys(' ', style, scale);
                            } else {
                                let key: GlyphKey =
                                    GlyphKey::from_text_style(first_ch, phys_fs, style);
                                let glyph: RasterizedGlyph =
                                    font.rasterize(key).unwrap_or_else(|| rasterize_glyph(key));
                                sum_phys += glyph.advance_px();
                            }
                        } else {
                            let glyph: RasterizedGlyph = font
                                .rasterize_cluster(cluster, phys_fs, style)
                                .unwrap_or_else(|| {
                                    let fallback_key: GlyphKey =
                                        GlyphKey::from_text_style(first_ch, phys_fs, style);
                                    rasterize_glyph(fallback_key)
                                });
                            sum_phys += glyph.advance_px();
                        }
                    }
                    let measured_phys: f32 = measured_sz.get_width() * scale;
                    assert!(
                        (measured_phys - sum_phys).abs() <= 0.75,
                        "native metric vs rasterized mismatch for {text:?} scale={scale}: measured_phys={measured_phys} sum_phys={sum_phys}"
                    );
                }
            }
        });
    }
    assert!(!native_text_metrics_enabled());
    let italic_slash_key: GlyphKey = GlyphKey::from_text_style('/', 28.0, italic_14);
    let italic_slash: RasterizedGlyph = font
        .rasterize(italic_slash_key)
        .unwrap_or_else(|| rasterize_glyph(italic_slash_key));
    assert!(italic_slash.advance_px() > 0.0);
    assert!(italic_slash.get_width() >= italic_slash.get_advance());
    assert!(italic_slash.get_bearing_x() <= 0);
}

#[test]
fn for_each_wrapped_line_matches_measure_across_ascii_cjk_emoji_and_overflow_modes() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let samples: [&str; 7] = [
        "",
        "Single line ASCII",
        "Line one\nLine two\nLine three",
        "The quick brown fox jumps over the lazy dog with    multiple spaces",
        "中文混排 English 文本自动换行测试 480Hz 引擎",
        "Emoji 🚀👨‍👩‍👧‍👦🇨🇳 and café accents wrapping test",
        "SupercalifragilisticexpialidociousLongUnbreakableWord1234567890",
    ];
    let overflows: [TextOverflow; 3] = [
        TextOverflow::Wrap,
        TextOverflow::Ellipsis,
        TextOverflow::Clip,
    ];
    let widths: [Option<f32>; 4] = [None, Some(48.0), Some(110.0), Some(240.0)];
    for overflow in overflows {
        let mut style: TextStyle = *TextStyle::default().set_font_size(14.0);
        let _: &mut TextStyle = style.set_overflow(overflow);
        for &max_w in widths.iter() {
            for &sample in samples.iter() {
                let measured: TextLayoutResult = measurer.measure(sample, style, max_w);
                let expected: Vec<&str> = measured
                    .get_lines()
                    .iter()
                    .map(|line: &TextLine| line.get_text().as_str())
                    .collect();
                let mut streamed: Vec<String> = Vec::new();
                let line_h: f32 =
                    measurer.for_each_wrapped_line(sample, style, max_w, |line: &str| {
                        streamed.push(line.to_string());
                    });
                assert!((line_h - measured.get_line_height_px()).abs() <= 1e-4);
                let streamed_refs: Vec<&str> =
                    streamed.iter().map(|s: &String| s.as_str()).collect();
                assert_eq!(streamed_refs, expected);
            }
        }
    }
}

#[test]
fn pack_rgba_atlas_incremental_append_matches_full_pack_and_resets_on_clear_and_eviction() {
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    let mut incremental: GlyphAtlas = GlyphAtlas::default();
    let batch_one: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    for ch in batch_one.chars() {
        let key: GlyphKey = GlyphKey::from_text_style(ch, 16.0, style);
        let _: &RasterizedGlyph = incremental.get_or_rasterize(key);
    }
    let packed_one: PackedGlyphAtlas = incremental.pack_rgba_atlas();
    let packed_one_cached: PackedGlyphAtlas = incremental.pack_rgba_atlas();
    assert_eq!(packed_one.get_width(), packed_one_cached.get_width());
    assert_eq!(packed_one.get_height(), packed_one_cached.get_height());
    assert_eq!(packed_one.get_revision(), packed_one_cached.get_revision());
    drop(packed_one);
    drop(packed_one_cached);

    let batch_two: &str = "!@#$%^&*()-_=+[]{}|;:',.<>?/`~";
    for ch in batch_two.chars() {
        let key: GlyphKey = GlyphKey::from_text_style(ch, 16.0, style);
        let _: &RasterizedGlyph = incremental.get_or_rasterize(key);
    }
    let packed_two: PackedGlyphAtlas = incremental.pack_rgba_atlas();
    let mut fresh: GlyphAtlas = GlyphAtlas::default();
    for ch in batch_one.chars().chain(batch_two.chars()) {
        let key: GlyphKey = GlyphKey::from_text_style(ch, 16.0, style);
        let _: &RasterizedGlyph = fresh.get_or_rasterize(key);
    }
    let packed_fresh: PackedGlyphAtlas = fresh.pack_rgba_atlas();
    assert_eq!(packed_two.get_width(), packed_fresh.get_width());
    assert_eq!(packed_two.get_height(), packed_fresh.get_height());
    assert_eq!(packed_two.get_regions(), packed_fresh.get_regions());
    assert_eq!(packed_two.get_pixels(), packed_fresh.get_pixels());
    drop(packed_two);

    for code in 0x4E00u32..0x4EC0u32 {
        if let Some(ch) = char::from_u32(code) {
            let key: GlyphKey = GlyphKey::from_text_style(ch, 16.0, style);
            let _: &RasterizedGlyph = incremental.get_or_rasterize(key);
        }
    }
    let packed_grown: PackedGlyphAtlas = incremental.pack_rgba_atlas();
    for code in 0x4E00u32..0x4EC0u32 {
        if let Some(ch) = char::from_u32(code) {
            let key: GlyphKey = GlyphKey::from_text_style(ch, 16.0, style);
            let _: &RasterizedGlyph = fresh.get_or_rasterize(key);
        }
    }
    let packed_fresh_grown: PackedGlyphAtlas = fresh.pack_rgba_atlas();
    assert_eq!(packed_grown.get_width(), packed_fresh_grown.get_width());
    assert_eq!(packed_grown.get_height(), packed_fresh_grown.get_height());
    assert_eq!(packed_grown.get_regions(), packed_fresh_grown.get_regions());
    assert_eq!(packed_grown.get_pixels(), packed_fresh_grown.get_pixels());

    incremental.set_budget_bytes(2048);
    let extra_key: GlyphKey = GlyphKey::from_text_style('Z', 28.0, style);
    let _: &RasterizedGlyph = incremental.get_or_rasterize(extra_key);
    let packed_after_evict: PackedGlyphAtlas = incremental.pack_rgba_atlas();
    assert_eq!(
        packed_after_evict.get_regions().len(),
        incremental.get_entries().len()
    );
    assert!(packed_after_evict.get_regions().contains_key(&extra_key));

    incremental.clear();
    let solo_key: GlyphKey = GlyphKey::from_text_style('A', 16.0, style);
    let _: &RasterizedGlyph = incremental.get_or_rasterize(solo_key);
    let packed_after_clear: PackedGlyphAtlas = incremental.pack_rgba_atlas();
    assert_eq!(packed_after_clear.get_regions().len(), 1);
    assert!(packed_after_clear.get_regions().contains_key(&solo_key));
}

#[test]
fn scale_rgba_bitmap_bilinear_resamples_emoji_strikes_and_handles_empty_bounds() {
    let mut dst: Vec<u8> = Vec::new();
    let mut src: Vec<u8> = vec![0u8; 4 * 4 * 4];
    for y in 0..4usize {
        for x in 0..4usize {
            let off: usize = (y * 4 + x) * 4;
            if x < 2 {
                src[off] = 240;
                src[off + 1] = 80;
                src[off + 2] = 20;
                src[off + 3] = 255;
            } else {
                src[off] = 0;
                src[off + 1] = 0;
                src[off + 2] = 0;
                src[off + 3] = 0;
            }
        }
    }
    SystemFontInfo::scale_rgba_bitmap_bilinear(&src, (4, 4), (2, 2), &mut dst);
    assert_eq!(dst.len(), 2 * 2 * 4);
    assert!(dst[0] >= 230 && dst[1] >= 70 && dst[2] <= 30 && dst[3] >= 240);
    assert_eq!(dst[7], 0);
    SystemFontInfo::scale_rgba_bitmap_bilinear(&src, (4, 4), (6, 6), &mut dst);
    assert_eq!(dst.len(), 6 * 6 * 4);
    assert!(dst[3] > 200);
    SystemFontInfo::scale_rgba_bitmap_bilinear(&src[..4], (4, 4), (2, 2), &mut dst);
    assert_eq!(dst, vec![0u8; 16]);
    SystemFontInfo::scale_rgba_bitmap_bilinear(&src, (0, 4), (2, 2), &mut dst);
    assert_eq!(dst, vec![0u8; 16]);
    let mut bgra_strike: Vec<u8> = vec![0u8; 32 * 32 * 4];
    for px in bgra_strike.as_chunks_mut::<4>().0 {
        px[0] = 30;
        px[1] = 180;
        px[2] = 250;
        px[3] = 255;
    }
    let (sw, sh, sadv, sadv_q4, sbx): (u32, u32, u32, u32, i16) =
        SystemFontInfo::decode_and_scale_freetype_color_strike(
            &bgra_strike,
            (32, 32, 32 * 4),
            16.0,
            &mut dst,
        );
    assert_eq!(sw, 20);
    assert_eq!(sh, 19);
    assert_eq!(sadv, 18);
    assert!(sadv_q4 >= sadv);
    assert_eq!(sbx, 0);
    assert_eq!(dst.len(), (sw as usize) * (sh as usize) * 4);
    let mid_off: usize = ((sh as usize / 2) * (sw as usize) + (sw as usize / 2)) * 4;
    assert!(dst[mid_off] >= 240 && dst[mid_off + 1] >= 170 && dst[mid_off + 2] <= 40);
    let (nw, nh, _, _, _): (u32, u32, u32, u32, i16) =
        SystemFontInfo::decode_and_scale_freetype_color_strike(
            &bgra_strike,
            (32, 32, 32 * 4),
            f32::NAN,
            &mut dst,
        );
    assert!(nw >= 4 && nh >= 8);
}

#[test]
fn external_cluster_rasterizer_hook_and_input_state_preserve_verbatim_emoji() {
    fn mock_color_cluster(
        cluster: &str,
        _physical_size: f32,
        _style: TextStyle,
    ) -> Option<RasterizedGlyph> {
        if cluster == "👨‍👩‍👧‍👦" {
            let rgba: Vec<u8> = vec![
                255, 200, 40, 255, 255, 200, 40, 255, 40, 120, 255, 255, 40, 120, 255, 255,
            ];
            return Some(RasterizedGlyph::new(2, 2, 20, rgba));
        }
        None
    }
    let style: TextStyle = *TextStyle::default().set_font_size(20.0);
    SystemFontInfo::register_external_cluster_rasterizer(Some(mock_color_cluster));
    let hooked: RasterizedGlyph =
        rasterize_native_cluster("👨‍👩‍👧‍👦", 20.0, style).expect("hooked cluster");
    assert!(hooked.is_color_rgba());
    assert_eq!(hooked.get_width(), 2);
    assert_eq!(hooked.get_advance(), 20);
    SystemFontInfo::register_external_cluster_rasterizer(None);
    let mut input: InputNodeState = InputNodeState::default();
    input.insert_str("Hi 😀👨‍👩‍👧‍👦👍🏽🇨🇳");
    assert_eq!(input.get_value(), "Hi 😀👨‍👩‍👧‍👦👍🏽🇨🇳");
    input.backspace();
    assert_eq!(input.get_value(), "Hi 😀👨‍👩‍👧‍👦👍🏽");
    input.move_left(false, false, false);
    input.move_left(false, false, true);
    assert_eq!(input.selected_text(), Some("👨‍👩‍👧‍👦"));
}

#[cfg(target_os = "linux")]
#[test]
fn linux_freetype_color_emoji_and_cluster_rasterization_smoke() {
    let style: TextStyle = *TextStyle::default().set_font_size(24.0);
    let emoji_key: GlyphKey = GlyphKey::from_text_style('😀', 24.0, style);
    let _: Option<RasterizedGlyph> = rasterize_native_glyph(emoji_key);
    let cluster: RasterizedGlyph =
        rasterize_native_cluster("😀", 24.0, style).expect("linux emoji cluster");
    assert!(cluster.is_color_rgba());
    assert!(cluster.get_width() > 0 && cluster.get_height() > 0);
    let zwj: RasterizedGlyph =
        rasterize_native_cluster("👨‍👩‍👧‍👦", 24.0, style).expect("linux zwj cluster");
    assert!(zwj.is_color_rgba());
}

#[test]
fn with_effective_ascii_advances_zero_copy_matches_copy_across_native_and_deterministic_modes() {
    let style: TextStyle = *TextStyle::default().set_font_size(15.0);
    let spaced_style: TextStyle = *style.clone().set_letter_spacing(1.5);
    let nan_spaced_style: TextStyle = *style.clone().set_letter_spacing(f32::NAN);
    let zero_size_style: TextStyle = *TextStyle::default().set_font_size(0.0);
    with_native_text_metrics(false, 1.0, || {
        let det_is_none: bool =
            with_effective_ascii_advances(style, true, |tbl: Option<&[f32; 128]>| tbl.is_none());
        assert!(det_is_none);
    });
    with_native_text_metrics(true, 1.5, || {
        let cold_borrowed: Option<[f32; 128]> =
            with_effective_ascii_advances(style, true, |tbl: Option<&[f32; 128]>| tbl.copied());
        let warm_borrowed: Option<[f32; 128]> =
            with_effective_ascii_advances(style, true, |tbl: Option<&[f32; 128]>| tbl.copied());
        let copied_ref: Option<[f32; 128]> = copy_effective_ascii_advances(style);
        assert!(cold_borrowed.is_some());
        assert_eq!(cold_borrowed, warm_borrowed);
        assert_eq!(warm_borrowed, copied_ref);
        let non_ascii_fallback: Option<[f32; 128]> =
            with_effective_ascii_advances(style, false, |tbl: Option<&[f32; 128]>| tbl.copied());
        assert_eq!(non_ascii_fallback, copied_ref);
        let spaced_fallback: Option<[f32; 128]> =
            with_effective_ascii_advances(spaced_style, true, |tbl: Option<&[f32; 128]>| {
                tbl.copied()
            });
        assert_eq!(spaced_fallback, copy_effective_ascii_advances(spaced_style));
        let nan_fallback: Option<[f32; 128]> =
            with_effective_ascii_advances(nan_spaced_style, true, |tbl: Option<&[f32; 128]>| {
                tbl.copied()
            });
        assert_eq!(nan_fallback, copied_ref);
        let zero_fallback: Option<[f32; 128]> =
            with_effective_ascii_advances(zero_size_style, true, |tbl: Option<&[f32; 128]>| {
                tbl.copied()
            });
        assert_eq!(
            zero_fallback,
            copy_effective_ascii_advances(zero_size_style)
        );
        let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
        let ellipsis_style: TextStyle = *style.clone().set_overflow(TextOverflow::Ellipsis);
        let clip_style: TextStyle = *style.clone().set_overflow(TextOverflow::Clip);
        let wrap_style: TextStyle = *style.clone().set_overflow(TextOverflow::Wrap);
        let ascii_short: &str = "ZeroCopyFastPath";
        let ascii_multi: &str =
            "First wrapped line of ASCII text\nSecond wrapped line of ASCII text";
        let mixed_text: &str = "ASCII + 中文混合文本\nSecond 混合 line";
        let ell_fit: TextLayoutResult = measurer.measure(ascii_short, ellipsis_style, Some(400.0));
        let ell_fit_sz: Size = measurer.measure_size(ascii_short, ellipsis_style, Some(400.0));
        assert_eq!(ell_fit.get_size(), ell_fit_sz);
        let ell_cut: TextLayoutResult = measurer.measure(ascii_short, ellipsis_style, Some(36.0));
        let ell_cut_sz: Size = measurer.measure_size(ascii_short, ellipsis_style, Some(36.0));
        assert_eq!(ell_cut.get_size(), ell_cut_sz);
        let clip_res: TextLayoutResult = measurer.measure(ascii_multi, clip_style, Some(120.0));
        let clip_sz: Size = measurer.measure_size(ascii_multi, clip_style, Some(120.0));
        assert_eq!(clip_res.get_size(), clip_sz);
        let wrap_single: TextLayoutResult = measurer.measure(ascii_short, wrap_style, Some(400.0));
        let wrap_single_sz: Size = measurer.measure_size(ascii_short, wrap_style, Some(400.0));
        assert_eq!(wrap_single.get_size(), wrap_single_sz);
        let wrap_multi: TextLayoutResult = measurer.measure(ascii_multi, wrap_style, Some(90.0));
        let wrap_multi_sz: Size = measurer.measure_size(ascii_multi, wrap_style, Some(90.0));
        assert_eq!(wrap_multi.get_size(), wrap_multi_sz);
        let mixed_res: TextLayoutResult = measurer.measure(mixed_text, wrap_style, Some(100.0));
        let mixed_sz: Size = measurer.measure_size(mixed_text, wrap_style, Some(100.0));
        assert_eq!(mixed_res.get_size(), mixed_sz);
        let mut visited_single: usize = 0;
        let _: f32 = measurer.for_each_wrapped_line(
            ascii_short,
            ellipsis_style,
            Some(400.0),
            |_line: &str| {
                visited_single += 1;
            },
        );
        assert_eq!(visited_single, 1);
        let mut visited_wrap: usize = 0;
        let _: f32 =
            measurer.for_each_wrapped_line(ascii_multi, wrap_style, Some(90.0), |_line: &str| {
                visited_wrap += 1;
            });
        assert_eq!(visited_wrap, wrap_multi.get_lines().len());
        let mut visited_clip: usize = 0;
        let _: f32 =
            measurer.for_each_wrapped_line(ascii_multi, clip_style, Some(90.0), |_line: &str| {
                visited_clip += 1;
            });
        assert_eq!(visited_clip, 2);
        let mut visited_wrap_single: usize = 0;
        let _: f32 = measurer.for_each_wrapped_line(
            "One long single ASCII paragraph without explicit newlines for wrapping",
            wrap_style,
            Some(90.0),
            |_line: &str| {
                visited_wrap_single += 1;
            },
        );
        assert!(visited_wrap_single >= 2);
    });
}

#[test]
fn uax29_grapheme_clusters_emoji_presentation_wide_ext_and_utf16_offsets() {
    let flags: &str = "🇨🇳🇺🇸🇯";
    let f1: usize = next_grapheme_boundary(flags, 0);
    let f2: usize = next_grapheme_boundary(flags, f1);
    let f3: usize = next_grapheme_boundary(flags, f2);
    assert_eq!(&flags[..f1], "🇨🇳");
    assert_eq!(&flags[f1..f2], "🇺🇸");
    assert_eq!(&flags[f2..f3], "🇯");
    assert_eq!(next_grapheme_boundary(flags, "🇨".len()), f1);
    assert_eq!(next_grapheme_boundary(flags, f1 + "🇺".len()), f2);
    let flag_vs16: &str = "🇨🇳\u{FE0F}x";
    assert_eq!(next_grapheme_boundary(flag_vs16, 0), "🇨🇳\u{FE0F}".len());
    let england: &str = "🏴\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}";
    assert_eq!(next_grapheme_boundary(england, 0), england.len());
    assert!(is_emoji_presentation_cluster(england));
    let heart_fire: &str = "\u{2764}\u{FE0F}\u{200D}\u{1F525}";
    assert_eq!(next_grapheme_boundary(heart_fire, 0), heart_fire.len());
    assert!(is_emoji_presentation_cluster(heart_fire));
    let rainbow_flag: &str = "\u{1F3F3}\u{FE0F}\u{200D}\u{1F308}";
    assert_eq!(next_grapheme_boundary(rainbow_flag, 0), rainbow_flag.len());
    assert!(is_emoji_presentation_cluster(rainbow_flag));
    let latin_zwj: &str = "a\u{200D}b";
    let latin_zwj_end: usize = next_grapheme_boundary(latin_zwj, 0);
    assert_eq!(&latin_zwj[..latin_zwj_end], "a\u{200D}");
    assert!(!is_emoji_presentation_cluster(&latin_zwj[..latin_zwj_end]));
    let arabic_zwnj: &str = "ا\u{200C}ب";
    assert_eq!(next_grapheme_boundary(arabic_zwnj, 0), "ا\u{200C}".len());
    let arabic_zwj: &str = "ا\u{200D}ب";
    let ar_end: usize = next_grapheme_boundary(arabic_zwj, 0);
    assert_eq!(&arabic_zwj[..ar_end], "ا\u{200D}");
    assert!(!is_emoji_presentation_cluster(&arabic_zwj[..ar_end]));
    let hangul_lvt: &str = "\u{1100}\u{1161}\u{11A8}";
    assert_eq!(next_grapheme_boundary(hangul_lvt, 0), hangul_lvt.len());
    let hangul_lv_t: &str = "\u{AC00}\u{11A8}";
    assert_eq!(next_grapheme_boundary(hangul_lv_t, 0), hangul_lv_t.len());
    let indic_conjunct: &str = "\u{0915}\u{094D}\u{0937}";
    assert_eq!(
        next_grapheme_boundary(indic_conjunct, 0),
        indic_conjunct.len()
    );
    let indic_nukta: &str = "\u{0915}\u{094D}\u{093C}\u{0937}";
    assert_eq!(next_grapheme_boundary(indic_nukta, 0), indic_nukta.len());
    let indic_zwj: &str = "\u{0915}\u{094D}\u{200D}\u{0937}";
    assert_eq!(next_grapheme_boundary(indic_zwj, 0), indic_zwj.len());
    assert!(!is_emoji_presentation_cluster(indic_zwj));
    let indic_zwnj: &str = "\u{0915}\u{094D}\u{200C}\u{0937}";
    assert_eq!(
        next_grapheme_boundary(indic_zwnj, 0),
        "\u{0915}\u{094D}\u{200C}".len()
    );
    let spacing_mark: &str = "\u{0915}\u{093E}";
    assert_eq!(next_grapheme_boundary(spacing_mark, 0), spacing_mark.len());
    let prepend_seq: &str = "\u{0600}a";
    assert_eq!(next_grapheme_boundary(prepend_seq, 0), prepend_seq.len());
    let crlf: &str = "\r\na";
    assert_eq!(prev_grapheme_boundary(crlf, 2), 0);
    assert_eq!(prev_grapheme_boundary(crlf, 3), 2);
    assert_eq!(next_grapheme_boundary("\x07\u{0301}", 0), 1);
    assert!(is_default_color_emoji_scalar('\u{231A}'));
    assert!(is_default_color_emoji_scalar('\u{26A1}'));
    assert!(is_default_color_emoji_scalar('\u{2705}'));
    assert!(is_default_color_emoji_scalar('\u{2728}'));
    assert!(is_default_color_emoji_scalar('\u{274C}'));
    assert!(is_default_color_emoji_scalar('\u{2B50}'));
    assert!(is_default_color_emoji_scalar('\u{1F600}'));
    assert!(is_default_color_emoji_scalar('\u{1F3FD}'));
    assert!(!is_default_color_emoji_scalar('\u{2764}'));
    assert!(!is_default_color_emoji_scalar('\u{2600}'));
    assert!(!is_default_color_emoji_scalar('\u{1F321}'));
    assert!(!is_default_color_emoji_scalar('\u{1F3F3}'));
    assert!(!is_default_color_emoji_scalar('\u{00A9}'));
    assert!(!is_default_color_emoji_scalar('\u{2122}'));
    assert!(!is_default_color_emoji_scalar('\u{2192}'));
    assert!(!is_emoji_unicode('\u{2192}'));
    assert!(!is_emoji_unicode('\u{2605}'));
    assert!(!is_emoji_unicode('\u{2713}'));
    assert!(!is_emoji_unicode('\u{2500}'));
    assert!(!is_emoji_presentation_cluster("\u{2764}"));
    assert!(!is_emoji_presentation_cluster("\u{2600}"));
    assert!(is_emoji_presentation_cluster("\u{2764}\u{FE0F}"));
    assert!(is_emoji_presentation_cluster("\u{2600}\u{FE0F}"));
    assert!(!is_emoji_presentation_cluster("A\u{FE0F}"));
    assert!(!is_emoji_presentation_cluster("\u{1F600}\u{FE0E}"));
    assert!(is_wide_unicode('\u{20000}'));
    assert!(is_wide_unicode('\u{20BB7}'));
    assert!(is_wide_unicode('\u{30000}'));
    assert!(is_wide_unicode('\u{323AF}'));
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    assert!(measure_char_advance('\u{1F3FD}', style) > 0.0);
    assert!(measure_grapheme_advance("\u{1F3FD}", style) > 0.0);
    let skin_glyph: RasterizedGlyph =
        rasterize_glyph(GlyphKey::from_text_style('\u{1F3FD}', 20.0, style));
    assert!(skin_glyph.is_color_rgba());
    assert!(skin_glyph.get_advance() > 0);
    let sample: &str = "a\u{1F600}\u{4E2D}";
    assert_eq!(utf16_offset_to_utf8_byte(sample, 0), 0);
    assert_eq!(utf16_offset_to_utf8_byte(sample, 1), 1);
    assert_eq!(utf16_offset_to_utf8_byte(sample, 2), 1);
    assert_eq!(utf16_offset_to_utf8_byte(sample, 3), 5);
    assert_eq!(utf16_offset_to_utf8_byte(sample, 4), sample.len());
    assert_eq!(
        GlyphKey::utf16_offset_to_utf8_byte(sample, 99),
        sample.len()
    );
}

#[test]
fn image_atlas_reused_scratch_buffer_and_sampling_do_not_collide() {
    let mut atlas: IncrementalGpuImageAtlas = IncrementalGpuImageAtlas::default();
    let w: u32 = 32;
    let h: u32 = 32;
    let total: usize = (w as usize) * (h as usize) * 4;
    let mut scratch: Vec<u8> = vec![0_u8; total];
    for px in scratch.as_chunks_mut::<4>().0.iter_mut() {
        *px = [255, 255, 255, 0];
    }
    let p_a: GpuImagePlacement = atlas.insert_or_get(w, h, &scratch).unwrap();
    let mut placements: Vec<GpuImagePlacement> = vec![p_a];
    for offset in [4_usize, 12, 68, 260, 1028, 2052, 3076] {
        scratch.fill(0);
        for px in scratch.as_chunks_mut::<4>().0.iter_mut() {
            *px = [255, 255, 255, 0];
        }
        scratch[offset] = 255;
        scratch[offset + 1] = 255;
        scratch[offset + 2] = 255;
        scratch[offset + 3] = 200;
        let next_p: GpuImagePlacement = atlas.insert_or_get(w, h, &scratch).unwrap();
        assert!(
            placements
                .iter()
                .all(|prev: &GpuImagePlacement| prev.get_x() != next_p.get_x()
                    || prev.get_y() != next_p.get_y()),
            "distinct scratch bitmap at offset {offset} aliased an existing placement"
        );
        placements.push(next_p);
    }
    let repeat_p: GpuImagePlacement = atlas.insert_or_get(w, h, &scratch).unwrap();
    assert_eq!(repeat_p, *placements.last().unwrap());
    let mut large_a: Vec<u8> = vec![10_u8; 64 * 64 * 4];
    let mut large_b: Vec<u8> = large_a.clone();
    large_b[17 * 4 + 3] = 240;
    assert_ne!(
        hash_rgba8_image_content_pair(64, 64, &large_a),
        hash_rgba8_image_content_pair(64, 64, &large_b)
    );
    let key_a: (u64, u64) = glyph_image_atlas_cache_key(1, 0x00A0, false, (w, h), "e\u{0301}");
    let key_b: (u64, u64) = glyph_image_atlas_cache_key(1, 0x00A0, false, (w, h), "a\u{0300}");
    let key_c: (u64, u64) = glyph_image_atlas_cache_key(1, 0x00A0, true, (w, h), "e\u{0301}");
    assert_ne!(key_a, key_b);
    assert_ne!(key_a, key_c);
    large_a.truncate(total);
    let kp_a: GpuImagePlacement = atlas
        .insert_or_get_with_key(key_a, w, h, &large_a, GPU_IMAGE_ATLAS_DEFAULT_SLOT_MAX_DIM)
        .unwrap();
    let kp_b: GpuImagePlacement = atlas
        .insert_or_get_with_key(key_b, w, h, &large_a, GPU_IMAGE_ATLAS_DEFAULT_SLOT_MAX_DIM)
        .unwrap();
    let kp_a_hit: GpuImagePlacement = atlas
        .insert_or_get_with_key(key_a, w, h, &large_a, GPU_IMAGE_ATLAS_DEFAULT_SLOT_MAX_DIM)
        .unwrap();
    assert_eq!(kp_a, kp_a_hit);
    assert!(kp_a.get_x() != kp_b.get_x() || kp_a.get_y() != kp_b.get_y());
    assert!(
        atlas
            .insert_or_get_with_key(key_a, 0, h, &large_a, 256)
            .is_none()
    );
}

#[test]
fn selection_hit_test_caret_and_gpu_hybrid_text_handle_clusters_and_align() {
    let style: TextStyle = *TextStyle::default()
        .set_font_size(16.0)
        .set_letter_spacing(2.0);
    let text: &str = "a👨‍👩‍👧‍👦b";
    let rect: Rect = Rect::new(0.0, 0.0, 400.0, 40.0);
    let rects_a: Vec<Rect> = compute_text_selection_rects(text, style, rect, (0, 1));
    let rects_emoji: Vec<Rect> = compute_text_selection_rects(text, style, rect, (1, 8));
    let rects_ab: Vec<Rect> = compute_text_selection_rects(text, style, rect, (0, 8));
    assert_eq!(rects_a.len(), 1);
    assert_eq!(rects_emoji.len(), 1);
    let expected_a: f32 = measure_grapheme_advance("a", style);
    let expected_emoji: f32 = measure_grapheme_advance("👨‍👩‍👧‍👦", style);
    assert!((rects_a[0].get_width() - expected_a).abs() <= 0.05);
    assert!((rects_emoji[0].get_width() - expected_emoji).abs() <= 0.05);
    assert!((rects_ab[0].get_width() - (expected_a + expected_emoji)).abs() <= 0.05);
    let mid_left: usize = hit_test_text_char(text, style, rect, Point::new(expected_a + 1.0, 10.0));
    let mid_right: usize = hit_test_text_char(
        text,
        style,
        rect,
        Point::new(expected_a + expected_emoji - 1.0, 10.0),
    );
    assert_eq!(mid_left, 1);
    assert_eq!(mid_right, 8);
    let mut glyph_atlas: GlyphAtlas = GlyphAtlas::default();
    let det: NativeSystemFont = NativeSystemFont::deterministic();
    let scrolled_text_rect: Rect = Rect::new(10.0, -20.0, 200.0, 120.0);
    let content_rect: Rect = Rect::new(10.0, 10.0, 200.0, 60.0);
    let caret_scrolled: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "l1\nl2\nl3",
        Some(("l3", 3, 20.0)),
        (scrolled_text_rect, content_rect),
        style,
        (16.0, 1.0, true),
        Some(&mut glyph_atlas),
        Some(&det),
    );
    assert!((caret_scrolled[1] - 22.0).abs() <= 1.0);
    let box_rect: Rect = Rect::new(0.0, 0.0, 200.0, 30.0);
    let right_style: TextStyle = *style.clone().set_align(TextAlign::Right);
    let center_style: TextStyle = *style.clone().set_align(TextAlign::Center);
    let q_left: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "hi",
        Some(("hi", 1, 20.0)),
        (box_rect, box_rect),
        style,
        (16.0, 1.0, false),
        Some(&mut glyph_atlas),
        Some(&det),
    );
    let q_center: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "hi",
        Some(("hi", 1, 20.0)),
        (box_rect, box_rect),
        center_style,
        (16.0, 1.0, false),
        Some(&mut glyph_atlas),
        Some(&det),
    );
    let q_right: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "hi",
        Some(("hi", 1, 20.0)),
        (box_rect, box_rect),
        right_style,
        (16.0, 1.0, false),
        Some(&mut glyph_atlas),
        Some(&det),
    );
    assert!(q_left[0] < q_center[0] && q_center[0] < q_right[0]);
    let q_ws_base: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "hi",
        Some(("hi", 1, 20.0)),
        (box_rect, box_rect),
        style,
        (16.0, 1.0, false),
        Some(&mut glyph_atlas),
        Some(&det),
    );
    let q_ws_ext: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "hi\t\u{00A0}\u{3000}",
        Some(("hi", 1, 20.0)),
        (box_rect, box_rect),
        style,
        (16.0, 1.0, false),
        Some(&mut glyph_atlas),
        Some(&det),
    );
    assert!(q_ws_ext[0] > q_ws_base[0]);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(320.0, 120.0), 1.0);
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 8.0, 300.0, 40.0),
        text: "A e\u{0301} 👨‍👩‍👧‍👦 😀".to_string(),
        style: *TextStyle::default()
            .set_font_size(18.0)
            .set_color(COLOR_BLACK),
    });
    let mut direct_atlas: GlyphAtlas = GlyphAtlas::default();
    let batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&dl, Some(&mut direct_atlas), Some(&det), 0);
    assert!(batch.image_rgba8_atlas_ref().is_some());
    let direct_img_count: usize = batch
        .get_primitives()
        .iter()
        .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::ImageTexture)
        .count();
    assert_eq!(direct_img_count, 3);
    let mut hy: HybridRenderer = HybridRenderer::with_backend_and_font(
        GraphicsBackend::Headless,
        320,
        120,
        RenderConfig::hybrid(),
        det,
    );
    assert!(hy.render(&dl, DamageRegion::full()).is_ok());
    assert!(!hy.get_gpu_image_atlas().get_placements().is_empty());
    let hy_img_count: usize = hy
        .get_last_batches()
        .iter()
        .flat_map(|gpu_batch: &GpuBatch| gpu_batch.get_primitives().iter())
        .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::ImageTexture)
        .count();
    assert_eq!(hy_img_count, 3);
}

#[test]
fn uax29_grapheme_categories_breaks_emoji_presentation_and_deterministic_edge_cases() {
    assert_eq!(grapheme_category('\n'), GRAPHEME_CAT_LF);
    assert_eq!(grapheme_category('\r'), GRAPHEME_CAT_CR);
    assert_eq!(grapheme_category('\x07'), GRAPHEME_CAT_CONTROL);
    assert_eq!(grapheme_category('\x7F'), GRAPHEME_CAT_CONTROL);
    assert_eq!(grapheme_category('A'), GRAPHEME_CAT_ANY);
    assert_eq!(grapheme_category('\u{AC00}'), GRAPHEME_CAT_LV);
    assert_eq!(grapheme_category('\u{AC01}'), GRAPHEME_CAT_LVT);
    assert_eq!(grapheme_category('\u{1100}'), GRAPHEME_CAT_L);
    assert_eq!(grapheme_category('\u{1161}'), GRAPHEME_CAT_V);
    assert_eq!(grapheme_category('\u{11A8}'), GRAPHEME_CAT_T);
    assert_eq!(grapheme_category('\u{4E2D}'), GRAPHEME_CAT_ANY);
    assert!(is_zero_width_or_combining('\u{200B}'));
    assert!(is_zero_width_or_combining('\u{0301}'));
    assert!(is_zero_width_or_combining('\u{1F3FB}'));
    assert!(!is_zero_width_or_combining('A'));
    assert!(!is_zero_width_or_combining('\u{0915}'));
    assert_eq!(next_grapheme_boundary("\u{0085}a", 0), 2);
    assert_eq!(next_grapheme_boundary("\u{00E9}\n", 0), 2);
    assert_eq!(next_grapheme_boundary("\u{00E9}\r", 0), 2);
    assert_eq!(next_grapheme_boundary("\u{00E9}\u{0085}", 0), 2);
    assert_eq!(next_grapheme_boundary("\x7F\u{0301}", 0), 1);
    assert_eq!(next_grapheme_boundary("\r\n", 0), 2);
    assert_eq!(next_grapheme_boundary("\n\u{0301}", 0), 1);
    assert_eq!(next_grapheme_boundary("\u{1100}\u{1100}", 0), 6);
    assert_eq!(next_grapheme_boundary("\u{1100}\u{AC00}", 0), 6);
    assert_eq!(next_grapheme_boundary("\u{1100}\u{AC01}", 0), 6);
    assert_eq!(next_grapheme_boundary("\u{1161}\u{1161}", 0), 6);
    assert_eq!(next_grapheme_boundary("\u{AC00}\u{1161}", 0), 6);
    assert_eq!(next_grapheme_boundary("\u{AC01}\u{11A8}", 0), 6);
    assert_eq!(next_grapheme_boundary("\u{11A8}\u{11A8}", 0), 6);
    assert_eq!(next_grapheme_boundary("\u{0915}\u{0916}", 0), 3);
    assert_eq!(
        next_grapheme_boundary("\u{0915}\u{093C}\u{094D}\u{0937}", 0),
        12
    );
    assert_eq!(next_grapheme_boundary("\u{0915}\u{093C}\u{0916}", 0), 6);
    assert_eq!(next_grapheme_boundary("\u{093C}\u{0915}", 0), 3);
    assert_eq!(next_grapheme_boundary("\u{0995}\u{09CD}\u{09B7}", 0), 9);
    assert_eq!(next_grapheme_boundary("\u{200D}\u{1F600}", 0), 3);
    assert_eq!(next_grapheme_boundary("a\u{200D}\u{1F600}", 0), 4);
    assert_eq!(
        next_grapheme_boundary("\u{1F469}\u{1F3FB}\u{200D}\u{1F52C}", 0),
        15
    );
    assert_eq!(next_grapheme_boundary("a🇨🇳🇺🇸", 1), 9);
    assert_eq!(next_grapheme_boundary("a🇨🇳🇺🇸", 9), 17);
    assert_eq!(prev_grapheme_boundary("a\nb", 2), 1);
    assert_eq!(prev_grapheme_boundary("a\r\nb", 3), 1);
    assert_eq!(prev_grapheme_boundary("\n", 1), 0);
    assert_eq!(prev_grapheme_boundary("a\r\nb", 4), 3);
    assert_eq!(utf16_offset_to_utf8_byte("", 0), 0);
    assert!(!is_emoji_presentation_cluster(""));
    assert!(!is_emoji_presentation_cluster("abc"));
    assert!(is_emoji_presentation_cluster("1\u{FE0F}\u{20E3}"));
    assert!(is_emoji_presentation_cluster("#\u{20E3}"));
    assert!(is_emoji_presentation_cluster("*\u{FE0F}\u{20E3}"));
    assert!(!is_emoji_presentation_cluster("A\u{20E3}"));
    assert!(is_emoji_presentation_cluster("\u{1F3FD}"));
    assert!(is_emoji_presentation_cluster("🇨🇳"));
    assert!(!is_emoji_presentation_cluster("🇨"));
    assert!(!is_emoji_presentation_cluster("\u{2764}\u{FE0E}"));
    assert!(is_emoji_presentation_cluster("1\u{FE0E}\u{20E3}"));
    assert!(is_emoji_presentation_cluster("\u{2764}\u{FE0E}\u{FE0F}"));
    assert!(!is_default_color_emoji_scalar('A'));
    assert!(is_default_color_emoji_scalar('\u{2705}'));
    assert!(!is_wide_unicode('\u{10FFFF}'));
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    assert_eq!(measure_char_advance('\u{0301}', style), 0.0);
    assert_eq!(measure_char_advance('\u{200B}', style), 0.0);
    assert!(measure_char_advance('\u{20BB7}', style) > 0.0);
    assert!(measure_char_advance('\u{2705}', style) > 0.0);
    let zw_det: RasterizedGlyph =
        rasterize_unicode_deterministic(GlyphKey::from_text_style('\u{0301}', 18.0, style));
    assert_eq!(zw_det.get_width(), 0);
    assert_eq!(zw_det.get_advance(), 0);
    let skin_det: RasterizedGlyph =
        rasterize_unicode_deterministic(GlyphKey::from_text_style('\u{1F3FD}', 18.0, style));
    assert!(skin_det.is_color_rgba());
    let ext_b_det: RasterizedGlyph =
        rasterize_unicode_deterministic(GlyphKey::from_text_style('\u{20BB7}', 18.0, style));
    assert!(!ext_b_det.is_color_rgba());
    assert!(ext_b_det.get_advance() > 0);
    let heart_det: RasterizedGlyph =
        rasterize_unicode_deterministic(GlyphKey::from_text_style('\u{2764}', 18.0, style));
    assert!(!heart_det.is_color_rgba());
    with_native_text_metrics(false, 1.0, || {
        assert_eq!(measure_effective_char_advance('\u{0301}', style), 0.0);
        assert!(measure_effective_char_advance('\u{1F3FD}', style) > 0.0);
        assert!(measure_effective_grapheme_advance("e\u{0301}", style) > 0.0);
        assert!(measure_effective_grapheme_advance("👨‍👩‍👧‍👦", style) > 0.0);
    });
}

#[test]
fn image_atlas_probe_collisions_downscale_large_growth_and_repack_reset() {
    let mut atlas: IncrementalGpuImageAtlas = IncrementalGpuImageAtlas::default();
    let px_1: [u8; 4] = [10, 20, 30, 255];
    let h_1_pair: (u64, u64) = hash_rgba8_image_content_pair(1, 1, &px_1);
    assert_eq!(hash_rgba8_image_content(1, 1, &px_1), h_1_pair.0);
    let p_1: GpuImagePlacement = atlas.insert_or_get(1, 1, &px_1).unwrap();
    let px_a: [u8; 16] = [1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 255, 10, 11, 12, 255];
    let mut px_b: [u8; 16] = px_a;
    px_b[15] = 200;
    let p_b: GpuImagePlacement = atlas.insert_or_get(2, 2, &px_b).unwrap();
    let h_a: u64 = hash_rgba8_image_content(2, 2, &px_a);
    let _: Option<GpuImagePlacement> = atlas.get_mut_placements().insert(h_a, p_b);
    let _: Option<GpuImagePlacement> = atlas.get_mut_placements().insert(h_a.wrapping_add(1), p_1);
    let p_a: GpuImagePlacement = atlas.insert_or_get(2, 2, &px_a).unwrap();
    assert_eq!(atlas.insert_or_get(2, 2, &px_a).unwrap(), p_a);
    assert_eq!(
        atlas.get_placements().get(&h_a.wrapping_add(2)).copied(),
        Some(p_a)
    );
    let key_c: (u64, u64) = glyph_image_atlas_cache_key(7, 0x0100, true, (2, 2), "🇨🇳");
    let colliding_slot: u64 = key_c.0 ^ 0x517c_c1b7_2722_0a95_u64;
    let _: Option<GpuImagePlacement> = atlas.get_mut_placements().insert(colliding_slot, p_1);
    let p_c: GpuImagePlacement = atlas
        .insert_or_get_with_key(key_c, 2, 2, &px_a, 64)
        .unwrap();
    assert_eq!(
        atlas.get_placements().get(&colliding_slot).copied(),
        Some(p_1)
    );
    assert_eq!(
        atlas
            .insert_or_get_with_key(key_c, 2, 2, &px_a, 64)
            .unwrap(),
        p_c
    );
    assert!(
        atlas
            .insert_or_get_with_key(key_c, 2, 0, &px_a, 64)
            .is_none()
    );
    assert!(
        atlas
            .insert_or_get_with_key(key_c, 2, 2, &px_a[..4], 64)
            .is_none()
    );
    let wide_px: Vec<u8> = vec![0x7F_u8; 128 * 16 * 4];
    let p_wide: GpuImagePlacement = atlas
        .insert_or_get_with_max_dim(128, 16, &wide_px, 64)
        .unwrap();
    assert_eq!(p_wide.get_width(), 64);
    assert_eq!(p_wide.get_height(), 8);
    assert_eq!(
        atlas
            .insert_or_get_with_max_dim(128, 16, &wide_px, 64)
            .unwrap(),
        p_wide
    );
    let large_px: Vec<u8> = vec![0x33_u8; 257 * 257 * 4];
    let p_large: GpuImagePlacement = atlas.insert_or_get(257, 257, &large_px).unwrap();
    assert_eq!(atlas.insert_or_get(257, 257, &large_px).unwrap(), p_large);
    let mut grow_atlas: IncrementalGpuImageAtlas = IncrementalGpuImageAtlas::default();
    let small_px: Vec<u8> = vec![0xAA_u8; 32 * 32 * 4];
    let gk: (u64, u64) = (42, 99);
    let small_before: GpuImagePlacement = grow_atlas
        .insert_or_get_with_key(gk, 32, 32, &small_px, 64)
        .unwrap();
    let slab: Vec<u8> = vec![0x55_u8; 500 * 500 * 4];
    let _: GpuImagePlacement = grow_atlas
        .insert_or_get_with_key((101, 0), 500, 500, &slab, 1024)
        .unwrap();
    let _: GpuImagePlacement = grow_atlas
        .insert_or_get_with_key((102, 0), 500, 500, &slab, 1024)
        .unwrap();
    assert_eq!(grow_atlas.get_height(), 1024);
    let small_after: GpuImagePlacement = grow_atlas
        .insert_or_get_with_key(gk, 32, 32, &small_px, 64)
        .unwrap();
    assert!(small_after.get_uv_rect()[3] < small_before.get_uv_rect()[3]);
    assert_eq!(small_after.get_x(), small_before.get_x());
    assert_eq!(small_after.get_y(), small_before.get_y());
    let epoch_before: u64 = grow_atlas.get_shelf_reset_epoch();
    grow_atlas.reset_for_frame_repack();
    assert_eq!(grow_atlas.get_shelf_reset_epoch(), epoch_before + 1);
    assert!(grow_atlas.get_placements().is_empty());
    let repacked: GpuImagePlacement = grow_atlas
        .insert_or_get_with_key((101, 0), 32, 32, &small_px, 64)
        .unwrap();
    assert_eq!(repacked.get_x(), GPU_IMAGE_ATLAS_PAD_PX);
    assert_eq!(repacked.get_y(), GPU_IMAGE_ATLAS_PAD_PX);
}

#[test]
fn direct_gpu_hardware_hybrid_and_selection_cover_cluster_dedup_growth_and_submission() {
    let style: TextStyle = *TextStyle::default()
        .set_font_size(18.0)
        .set_color(COLOR_BLACK);
    let mut clip_style: TextStyle = style;
    let _: &mut TextStyle = clip_style.set_overflow(TextOverflow::Clip);
    let mut center_wrap: TextStyle = style;
    let _: &mut TextStyle = center_wrap
        .set_align(TextAlign::Center)
        .set_overflow(TextOverflow::Wrap);
    let mut right_style: TextStyle = style;
    let _: &mut TextStyle = right_style.set_align(TextAlign::Right);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(360.0, 160.0), 1.0);
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(4.0, 4.0, 340.0, 30.0),
        text: "A e\u{0301} e\u{0301} 😀 😀 \t\u{200B}\u{0301}\t\u{0301}\u{0302}\t\u{1F3FD}"
            .to_string(),
        style: clip_style,
    });
    dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(4.0, 40.0, 200.0, 24.0),
        content_rect: Rect::new(4.0, 40.0, 200.0, 24.0),
        text: "hi".to_string(),
        style,
        caret_height: 16.0,
        color: COLOR_BLACK,
        multiline: false,
    });
    dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(4.0, 70.0, 200.0, 48.0),
        content_rect: Rect::new(4.0, 70.0, 200.0, 48.0),
        text: "a\nb".to_string(),
        style,
        caret_height: 16.0,
        color: COLOR_BLACK,
        multiline: true,
    });
    dl.push(DrawCommand::PushClip(Rect::default()));
    dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(4.0, 40.0, 200.0, 24.0),
        content_rect: Rect::new(4.0, 40.0, 200.0, 24.0),
        text: "x".to_string(),
        style,
        caret_height: 16.0,
        color: COLOR_BLACK,
        multiline: false,
    });
    dl.push(DrawCommand::PopClip);
    let det: NativeSystemFont = NativeSystemFont::deterministic();
    let mut direct_atlas: GlyphAtlas = GlyphAtlas::default();
    let batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&dl, Some(&mut direct_atlas), Some(&det), 0);
    assert!(batch.image_rgba8_atlas_ref().is_some());
    let img_count: usize = batch
        .get_primitives()
        .iter()
        .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::ImageTexture)
        .count();
    let alpha_count: usize = batch
        .get_primitives()
        .iter()
        .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::GlyphAlpha8)
        .count();
    let caret_count: usize = batch
        .get_primitives()
        .iter()
        .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::RoundedRect)
        .count();
    assert_eq!(img_count, 5);
    assert_eq!(alpha_count, 1);
    assert_eq!(caret_count, 2);
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend_and_font(
        GraphicsBackend::Headless,
        360,
        160,
        RenderConfig::hardware_direct(),
        false,
        det.clone(),
    );
    assert!(hw.render(&dl, DamageRegion::full()).is_ok());
    assert_eq!(hw.get_gpu_image_atlas().get_placements().len(), 3);
    let IncrementalGpuImageAtlas {
        keyed_placements, ..
    } = hw.get_gpu_image_atlas();
    assert_eq!(keyed_placements.len(), 3);
    let box_rect: Rect = Rect::new(0.0, 0.0, 200.0, 30.0);
    let mut caret_atlas: GlyphAtlas = GlyphAtlas::default();
    let q_empty: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "",
        Some(("", 1, 20.0)),
        (box_rect, box_rect),
        style,
        (16.0, 1.0, false),
        Some(&mut caret_atlas),
        Some(&det),
    );
    let q_zw: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "\u{0301}",
        Some(("\u{0301}", 1, 20.0)),
        (box_rect, box_rect),
        style,
        (16.0, 1.0, false),
        Some(&mut caret_atlas),
        Some(&det),
    );
    let q_skin: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "\u{1F3FD}",
        Some(("\u{1F3FD}", 1, 20.0)),
        (box_rect, box_rect),
        style,
        (16.0, 1.0, false),
        Some(&mut caret_atlas),
        Some(&det),
    );
    assert!((q_zw[0] - q_empty[0]).abs() <= 0.01);
    assert!(q_skin[0] > q_empty[0]);
    let mut hy: HybridRenderer = HybridRenderer::with_backend_and_font(
        GraphicsBackend::Headless,
        360,
        160,
        RenderConfig::hybrid(),
        det,
    );
    let img_w_before: u32 = hy.get_gpu_image_atlas().get_width();
    let img_h_before: u32 = hy.get_gpu_image_atlas().get_height();
    let glyph_h_before: u32 = hy.get_gpu_glyph_atlas().get_height();
    let img_filler: Vec<u8> = vec![0x40_u8; 960 * 504 * 4];
    let _: GpuImagePlacement = hy
        .get_mut_gpu_image_atlas()
        .insert_or_get_with_key((800, 0), 960, 504, &img_filler, 1024)
        .unwrap();
    let glyph_filler: RasterizedGlyph = RasterizedGlyph::new(960, 504, 960, vec![0_u8; 960 * 504]);
    let _: GpuGlyphPlacement = hy
        .get_mut_gpu_glyph_atlas()
        .insert_or_get(GlyphKey::from_text_style('~', 6.0, style), &glyph_filler);
    let mut hy_dl: DisplayList = DisplayList::default();
    hy_dl.reset(Size::new(360.0, 160.0), 1.0);
    hy_dl.push(DrawCommand::TextRun {
        rect: Rect::new(4.0, 4.0, 340.0, 28.0),
        text: "A😀".to_string(),
        style,
    });
    hy_dl.push(DrawCommand::TextRun {
        rect: Rect::new(4.0, 36.0, 340.0, 28.0),
        text: "BCDEFGHIJKLMNOP e\u{0301} e\u{0301} 🇨🇳 👍🏽 😀 😃 😄 😁 😆 \t\u{200B}\u{0301}\t\u{0301}\u{0302}\t\u{1F3FD}"
            .to_string(),
        style: clip_style,
    });
    hy_dl.push(DrawCommand::TextRun {
        rect: Rect::new(4.0, 68.0, 200.0, 28.0),
        text: "hi".to_string(),
        style: center_wrap,
    });
    hy_dl.push(DrawCommand::TextRun {
        rect: Rect::new(4.0, 100.0, 200.0, 28.0),
        text: "hi".to_string(),
        style: right_style,
    });
    hy_dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(4.0, 130.0, 200.0, 24.0),
        content_rect: Rect::new(4.0, 130.0, 200.0, 24.0),
        text: "hi".to_string(),
        style,
        caret_height: 16.0,
        color: COLOR_BLACK,
        multiline: false,
    });
    hy_dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(4.0, 130.0, 200.0, 24.0),
        content_rect: Rect::new(4.0, 130.0, 200.0, 24.0),
        text: "a\nb".to_string(),
        style,
        caret_height: 16.0,
        color: COLOR_BLACK,
        multiline: true,
    });
    assert!(hy.render(&hy_dl, DamageRegion::full()).is_ok());
    assert!(
        hy.get_gpu_image_atlas().get_width() > img_w_before
            || hy.get_gpu_image_atlas().get_height() > img_h_before
    );
    assert!(hy.get_gpu_glyph_atlas().get_height() > glyph_h_before);
    hy.invalidate_gpu_surface_resources();
    assert!(hy.get_gpu_image_atlas().get_submission_needs_full_upload());
    let slot0_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
        rect: [0.0, 0.0, 10.0, 10.0],
        clip_rect: [0.0, 0.0, 100.0, 100.0],
        color_rgba: u32::MAX,
        aux_color_rgba: 0,
        uv_rect: [1000, 2000, 3000, 4000],
        radii_border: [0; 4],
        kind_flags: GpuPrimitiveInstance::pack_kind_flags(PrimKind::ImageTexture, 1, 0, 0),
        extra_param: 0,
    };
    let slot2_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
        kind_flags: GpuPrimitiveInstance::pack_kind_flags(PrimKind::ImageTexture, 0, 2, 0),
        ..slot0_prim
    };
    let glyph_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
        kind_flags: GpuPrimitiveInstance::pack_kind_flags(PrimKind::GlyphAlpha8, 0, 0, 0),
        ..slot0_prim
    };
    let mut uv_batch: GpuBatch = GpuBatch::default();
    uv_batch
        .get_mut_primitives()
        .extend_from_slice(&[slot0_prim, slot2_prim, glyph_prim]);
    let mut uv_batches: Vec<GpuBatch> = vec![uv_batch];
    HardwareRenderer::rescale_emitted_image_uvs(
        uv_batches.as_mut_slice(),
        1,
        (1024, 512),
        (2048, 1024),
    );
    assert_eq!(
        uv_batches[0].get_primitives()[0].get_uv_rect(),
        [500, 1000, 1500, 2000]
    );
    assert_eq!(
        uv_batches[0].get_primitives()[1].get_uv_rect(),
        [1000, 2000, 3000, 4000]
    );
    assert_eq!(
        uv_batches[0].get_primitives()[2].get_uv_rect(),
        [1000, 2000, 3000, 4000]
    );
    HardwareRenderer::rescale_emitted_image_uvs(
        uv_batches.as_mut_slice(),
        1,
        (0, 512),
        (2048, 1024),
    );
    let gp: GpuGlyphPlacement = GpuGlyphPlacement::new(0, 0, 10, 10, [1000, 2000, 3000, 4000]);
    let ip: GpuImagePlacement = GpuImagePlacement::new(0, 0, 10, 10, [1000, 2000, 3000, 4000]);
    let mut line_slots: Vec<(LineGlyphSlot, f32, i16, u16)> = vec![
        (LineGlyphSlot::ColorImage(ip), 10.0, 0, 12),
        (LineGlyphSlot::TintedImage(ip), 10.0, 0, 12),
        (LineGlyphSlot::Alpha(gp), 10.0, 0, 12),
        (LineGlyphSlot::Space, 4.0, 0, 0),
    ];
    HardwareRenderer::rescale_line_image_uvs(line_slots.as_mut_slice(), (1024, 512), (2048, 1024));
    HardwareRenderer::rescale_line_image_uvs(line_slots.as_mut_slice(), (1024, 512), (1024, 512));
    HardwareRenderer::rescale_emitted_glyph_uvs(
        uv_batches.as_mut_slice(),
        1,
        line_slots.as_mut_slice(),
        512,
        1024,
    );
    HardwareRenderer::rescale_emitted_glyph_uvs(
        uv_batches.as_mut_slice(),
        1,
        line_slots.as_mut_slice(),
        512,
        512,
    );
    assert_eq!(
        uv_batches[0].get_primitives()[2].get_uv_rect(),
        [1000, 1000, 3000, 2000]
    );
    match line_slots[0].0 {
        LineGlyphSlot::ColorImage(pl) => assert_eq!(pl.get_uv_rect(), [500, 1000, 1500, 2000]),
        _ => panic!("expected color image slot"),
    }
    match line_slots[1].0 {
        LineGlyphSlot::TintedImage(pl) => assert_eq!(pl.get_uv_rect(), [500, 1000, 1500, 2000]),
        _ => panic!("expected tinted image slot"),
    }
    match line_slots[2].0 {
        LineGlyphSlot::Alpha(pl) => assert_eq!(pl.get_uv_rect(), [1000, 1000, 3000, 2000]),
        _ => panic!("expected alpha glyph slot"),
    }
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.set_style(
        root,
        Style::default()
            .width(Length::Number(320.0))
            .height(Length::Number(120.0)),
    );
    let txt: NodeId = tree.create_text(
        "e\u{0301} 😀".to_string(),
        Style::default()
            .width(Length::Number(300.0))
            .height(Length::Number(40.0))
            .font_size(18.0),
    );
    tree.append_child(root, txt);
    let mut layout: LayoutEngine = LayoutEngine::default();
    let vp: Size = Size::new(320.0, 120.0);
    let lstats: LayoutStats = layout.compute(&mut tree, vp);
    let mut renderer: Renderer = Renderer::new(
        PlatformKind::Headless,
        PlatformCapabilities::for_platform(PlatformKind::Headless),
        320,
        120,
        RenderConfig::hybrid(),
    );
    let fstats: FrameStats = renderer
        .render_frame(&tree, vp, 1.0, COLOR_WHITE, lstats, DamageRegion::full())
        .unwrap();
    assert_eq!(fstats.get_active_mode(), RenderMode::Hybrid);
    let had_upload_first: Option<bool> = renderer
        .with_direct_gpu_submission(COLOR_WHITE, |sub: &GpuFrameSubmission| {
            sub.image_atlas_rgba8_ref().is_some()
        });
    assert_eq!(had_upload_first, Some(true));
    assert!(
        !renderer
            .hybrid()
            .unwrap()
            .get_gpu_image_atlas()
            .get_pixels()
            .is_empty()
    );
    let had_upload_clean: Option<bool> = renderer
        .with_direct_gpu_submission(COLOR_WHITE, |sub: &GpuFrameSubmission| {
            sub.image_atlas_rgba8_ref().is_some()
        });
    assert_eq!(had_upload_clean, Some(false));
    renderer.invalidate_gpu_surface_resources();
    let rebuilt_sub: GpuFrameSubmission =
        renderer.build_direct_gpu_submission(COLOR_WHITE).unwrap();
    assert!(rebuilt_sub.image_atlas_rgba8_ref().is_some());
    let sel_rect: Rect = Rect::new(0.0, 0.0, 400.0, 40.0);
    let combo: &str = "e\u{0301}x";
    let w_e: f32 = measure_grapheme_advance("e\u{0301}", style);
    assert_eq!(
        hit_test_text_char(combo, style, sel_rect, Point::new(w_e * 0.25, 10.0)),
        0
    );
    assert_eq!(
        hit_test_text_char(combo, style, sel_rect, Point::new(w_e * 0.75, 10.0)),
        2
    );
    assert_eq!(
        hit_test_text_char(combo, style, sel_rect, Point::new(350.0, 10.0)),
        3
    );
    assert!(compute_text_selection_rects(combo, style, sel_rect, (1, 1)).is_empty());
    let sel_e: Vec<Rect> = compute_text_selection_rects(combo, style, sel_rect, (0, 2));
    assert_eq!(sel_e.len(), 1);
    assert!((sel_e[0].get_width() - w_e).abs() <= 0.05);
    let sel_mid: Vec<Rect> = compute_text_selection_rects(combo, style, sel_rect, (1, 3));
    assert_eq!(sel_mid.len(), 1);
    let sel_zw: Vec<Rect> = compute_text_selection_rects("a\u{200B}b", style, sel_rect, (0, 3));
    let expected_ab: f32 =
        measure_grapheme_advance("a", style) + measure_grapheme_advance("b", style);
    assert!((sel_zw[0].get_width() - expected_ab).abs() <= 0.05);
    let sel_multi: Vec<Rect> = compute_text_selection_rects(
        "a👨‍👩‍👧‍👦\ne\u{0301}b",
        style,
        Rect::new(0.0, 0.0, 400.0, 120.0),
        (1, 11),
    );
    assert_eq!(sel_multi.len(), 2);
    let sel_r: Vec<Rect> = compute_text_selection_rects("a👨‍👩‍👧‍👦b", right_style, sel_rect, (0, 8));
    assert_eq!(sel_r.len(), 1);
    assert!(sel_r[0].get_x() > 100.0);
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[test]
fn apple_coretext_color_emoji_fallback_cluster_bounds_and_eviction() {
    let style: TextStyle = *TextStyle::default().set_font_size(24.0);
    let mut bold_style: TextStyle = style;
    let _: &mut TextStyle = bold_style.set_weight(FontWeight::Bold);
    let mut mono_style: TextStyle = style;
    let _: &mut TextStyle = mono_style.set_family(FontFamily::Monospace);
    let mut italic_style: TextStyle = style;
    let _: &mut TextStyle = italic_style.set_italic(true);
    let zw: RasterizedGlyph =
        rasterize_native_glyph(GlyphKey::from_text_style('\u{0301}', 16.0, style)).unwrap();
    assert_eq!(zw.get_width(), 0);
    assert_eq!(zw.get_advance(), 0);
    let mut scratch: Vec<u8> = vec![1_u8; 8];
    let zw_into: Option<(u32, u32, u32)> = rasterize_native_glyph_into(
        GlyphKey::from_text_style('\u{0301}', 16.0, style),
        &mut scratch,
    );
    assert_eq!(zw_into, Some((0, 0, 0)));
    assert!(scratch.is_empty());
    if let Some(skin) = rasterize_native_glyph(GlyphKey::from_text_style('\u{1F3FD}', 24.0, style))
    {
        assert!(skin.get_advance() > 0);
        assert!(skin.is_color_rgba());
    }
    if let Some((w, h, adv)) = rasterize_native_glyph_into(
        GlyphKey::from_text_style('\u{1F3FD}', 24.0, style),
        &mut scratch,
    ) {
        assert!(adv > 0);
        assert_eq!(scratch.len(), (w as usize) * (h as usize) * 4);
    }
    for (ch, sz, st) in [
        ('\u{1F600}', 10.0_f32, style),
        ('\u{1F600}', 24.0, style),
        ('\u{1F601}', 24.0, style),
        ('\u{1F600}', 24.0, bold_style),
        ('\u{1F600}', 24.0, mono_style),
        ('\u{231A}', 24.0, style),
        ('\u{26A1}', 24.0, style),
        ('\u{2705}', 24.0, style),
        ('\u{2728}', 24.0, style),
        ('\u{2B50}', 24.0, style),
    ] {
        let g: RasterizedGlyph =
            rasterize_native_glyph(GlyphKey::from_text_style(ch, sz, st)).unwrap();
        assert!(g.get_advance() > 0);
        assert!(g.is_color_rgba());
    }
    for ch in ['\u{2764}', '\u{2192}', '\u{4E2D}', '\u{4E2E}'] {
        if let Some(g) = rasterize_native_glyph(GlyphKey::from_text_style(ch, 24.0, style)) {
            assert!(g.get_advance() > 0);
        }
    }
    let empty_cluster: RasterizedGlyph = rasterize_native_cluster("", 24.0, style).unwrap();
    assert_eq!(empty_cluster.get_width(), 0);
    assert_eq!(empty_cluster.get_advance(), 0);
    let mono_cluster: RasterizedGlyph = rasterize_native_cluster("e\u{0301}", 24.0, style).unwrap();
    assert!(mono_cluster.get_width() > 0);
    assert!(!mono_cluster.is_color_rgba());
    for cluster in ["j\u{0301}", "f\u{0301}"] {
        let it_cluster: RasterizedGlyph =
            rasterize_native_cluster(cluster, 24.0, italic_style).unwrap();
        assert!(it_cluster.get_width() > 0);
    }
    for cluster in [
        "👨‍👩‍👧‍👦",
        "\u{2764}\u{FE0F}\u{200D}\u{1F525}",
        "1\u{FE0F}\u{20E3}",
        "🇨🇳",
        "🏴\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}",
    ] {
        let color_cluster: RasterizedGlyph =
            rasterize_native_cluster(cluster, 24.0, style).unwrap();
        assert!(color_cluster.get_width() > 0);
        assert!(color_cluster.is_color_rgba());
    }
    if let Some(vs15_heart) = rasterize_native_cluster("\u{2764}\u{FE0E}", 24.0, style) {
        assert!(vs15_heart.get_width() > 0);
    }
    with_native_text_metrics(true, 1.0, || {
        assert_eq!(measure_effective_char_advance('\u{0301}', style), 0.0);
        assert!(measure_effective_char_advance('\u{1F3FD}', style) > 0.0);
        assert!(measure_effective_grapheme_advance("👨‍👩‍👧‍👦", style) > 0.0);
        assert!(measure_effective_grapheme_advance("e\u{0301}", style) > 0.0);
    });
    for step in 0_u32..36 {
        let sz: f32 = 16.0 + (step as f32);
        let evicted: RasterizedGlyph =
            rasterize_native_glyph(GlyphKey::from_text_style('\u{1F600}', sz, style)).unwrap();
        assert!(evicted.is_color_rgba());
        assert!(evicted.get_advance() > 0);
    }
}

#[test]
fn glyph_atlas_cluster_lru_eviction_fence_safety_collision_chain_and_clear() {
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    assert_eq!(
        atlas.effective_cluster_budget_bytes(),
        GLYPH_ATLAS_CLUSTER_DEFAULT_BUDGET_BYTES
    );
    atlas.set_memory_budget(4096);
    assert_eq!(atlas.effective_cluster_budget_bytes(), 2048);
    atlas.set_memory_budget(GLYPH_ATLAS_MIN_BUDGET_BYTES);
    assert_eq!(atlas.effective_cluster_budget_bytes(), 512);
    atlas.set_memory_budget(32 * 1024);
    let det: NativeSystemFont = NativeSystemFont::deterministic();
    let style: TextStyle = *TextStyle::default().set_font_size(24.0);
    atlas.begin_frame_fence(1);
    let s0: u32 = atlas.get_or_rasterize_cluster_slot_with("👨‍👩‍👧‍👦", 24.0, style, &det);
    let s1: u32 = atlas.get_or_rasterize_cluster_slot_with("🇨🇳", 24.0, style, &det);
    let s2: u32 = atlas.get_or_rasterize_cluster_slot_with("👍🏽", 24.0, style, &det);
    assert_ne!(s0 & CLUSTER_GLYPH_SLOT_BIT, 0);
    assert_ne!(s0, s1);
    assert_ne!(s1, s2);
    assert_eq!(atlas.get_cluster_live_count(), 3);
    assert!(atlas.get_cluster_resident_bytes() > 512);
    assert!(atlas.get_glyph_by_slot(s0).is_some());
    atlas.begin_frame_fence(2);
    let hits_before: u64 = atlas.get_cache_hits();
    let s0_hit: u32 = atlas.get_or_rasterize_cluster_slot_with("👨‍👩‍👧‍👦", 24.0, style, &det);
    assert_eq!(s0_hit, s0);
    assert_eq!(atlas.get_cache_hits(), hits_before + 1);
    atlas.evict_clusters_with_limits(64, 1, None);
    assert_eq!(atlas.get_cluster_live_count(), 3);
    let _: usize = atlas.complete_fence(1);
    let _: &mut GlyphAtlas = atlas.set_slots_pinned(true);
    atlas.evict_clusters_with_limits(64, 1, None);
    assert_eq!(atlas.get_cluster_live_count(), 3);
    let _: &mut GlyphAtlas = atlas.set_slots_pinned(false);
    let epoch_before: u64 = atlas.get_slot_epoch();
    atlas.evict_clusters_with_limits(usize::MAX, 2, Some(s1 & !CLUSTER_GLYPH_SLOT_BIT));
    assert_eq!(atlas.get_cluster_live_count(), 2);
    assert!(atlas.get_glyph_by_slot(s1).is_some());
    assert!(atlas.get_glyph_by_slot(s2).is_none());
    assert_eq!(atlas.get_evictions(), 1);
    assert_eq!(atlas.get_slot_epoch(), epoch_before.wrapping_add(1));
    let s3: u32 = atlas.get_or_rasterize_cluster_slot_with("🇯🇵", 24.0, style, &det);
    assert_eq!(s3, s2);
    assert_eq!(atlas.get_cluster_live_count(), 3);
    let _: usize = atlas.complete_fence(2);
    atlas.set_memory_budget(GLYPH_ATLAS_MIN_BUDGET_BYTES);
    assert!(atlas.get_cluster_live_count() < 3);
    assert!(atlas.get_cluster_resident_bytes() <= 512);
    atlas.set_memory_budget(32 * 1024);
    let mut col: GlyphAtlas = GlyphAtlas::default();
    let small: TextStyle = *TextStyle::default().set_font_size(12.0);
    let c0: u32 = col.get_or_rasterize_cluster_slot_with("a\u{0301}", 12.0, small, &det);
    let c1: u32 = col.get_or_rasterize_cluster_slot_with("b\u{0301}", 12.0, small, &det);
    let c2: u32 = col.get_or_rasterize_cluster_slot_with("c\u{0301}", 12.0, small, &det);
    let i0: u32 = c0 & !CLUSTER_GLYPH_SLOT_BIT;
    let i2: u32 = c2 & !CLUSTER_GLYPH_SLOT_BIT;
    assert_ne!(c1, c0);
    {
        let GlyphAtlas {
            cluster_index,
            cluster_index_occupied,
            ..
        } = &mut col;
        let cap: usize = cluster_index.len();
        let mask: usize = cap - 1;
        let (home_pos, packed_i0): (usize, u64) = cluster_index
            .iter()
            .enumerate()
            .find_map(|(pos, &val): (usize, &u64)| {
                if val != CLUSTER_INDEX_EMPTY
                    && val != CLUSTER_INDEX_TOMBSTONE
                    && (val as u32) == i0
                {
                    Some((pos, val))
                } else {
                    None
                }
            })
            .unwrap();
        let tag_i0: u64 = packed_i0 & CLUSTER_INDEX_TAG_MASK;
        cluster_index.fill(CLUSTER_INDEX_EMPTY);
        cluster_index[home_pos] = tag_i0 | (i2 as u64);
        cluster_index[(home_pos + 1) & mask] = CLUSTER_INDEX_TOMBSTONE;
        cluster_index[(home_pos + 2) & mask] = packed_i0;
        *cluster_index_occupied = 3;
    }
    let walked_hit: u32 = col.get_or_rasterize_cluster_slot_with("a\u{0301}", 12.0, small, &det);
    assert_eq!(walked_hit, c0);
    let mut tomb: GlyphAtlas = GlyphAtlas::default();
    let t0: u32 = tomb.get_or_rasterize_cluster_slot_with("a\u{0301}", 12.0, small, &det);
    let _: u32 = tomb.get_or_rasterize_cluster_slot_with("b\u{0301}", 12.0, small, &det);
    let _: u32 = tomb.get_or_rasterize_cluster_slot_with("c\u{0301}", 12.0, small, &det);
    tomb.evict_clusters_with_limits(0, 1, Some(t0 & !CLUSTER_GLYPH_SLOT_BIT));
    assert_eq!(tomb.get_cluster_live_count(), 1);
    assert!(tomb.cluster_index.contains(&CLUSTER_INDEX_TOMBSTONE));
    assert_eq!(
        tomb.get_or_rasterize_cluster_slot_with("a\u{0301}", 12.0, small, &det),
        t0
    );
    let _: u32 = tomb.get_or_rasterize_cluster_slot_with("b\u{0301}", 12.0, small, &det);
    assert_eq!(tomb.get_cluster_live_count(), 2);
    let mut clr: GlyphAtlas = GlyphAtlas::default();
    let _: u32 = clr.get_or_rasterize_cluster_slot_with("e\u{0301}", f32::NAN, small, &det);
    let _: u32 = clr.get_or_rasterize_cluster_slot_with("i\u{0301}", 12.0, small, &det);
    let _: u32 = clr.get_or_rasterize_cluster_slot_with("u\u{0301}", 12.0, small, &det);
    clr.evict_clusters_with_limits(usize::MAX, 1, None);
    clr.begin_frame_fence(10);
    let _: u32 = clr.get_or_rasterize_cluster_slot_with("o\u{0301}", 12.0, small, &det);
    clr.clear();
    assert_eq!(clr.get_cluster_live_count(), 0);
    assert_eq!(clr.get_cluster_resident_bytes(), 0);
    assert!(clr.get_pending_reclaim_bytes() > 0);
    assert!(clr.complete_fence(10) >= 1);
    assert_eq!(clr.get_pending_reclaim_bytes(), 0);
}

#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
#[test]
fn linux_fontconfig_harfbuzz_fallback_and_cluster_compositor_coverage() {
    assert!(
        load_fontconfig_lib_from(&["libeuv_missing_fc_0.so", "libeuv_bad\0fc.so", "libc.so.6"])
            .is_none()
    );
    assert!(
        load_harfbuzz_lib_from(&["libeuv_missing_hb_0.so", "libeuv_bad\0hb.so", "libc.so.6"])
            .is_none()
    );
    let alpha_bits: Vec<ShapedClusterBitmap> = vec![
        (-2, -1, 2, 2, false, vec![100, 200, 50, 250]),
        (0, 0, 1, 1, false, vec![180]),
        (0, 0, 0, 0, false, Vec::new()),
    ];
    let alpha_glyph: RasterizedGlyph =
        composite_freetype_shaped_glyphs(alpha_bits.as_slice(), (12, 4, 8 << 6));
    assert!(!alpha_glyph.is_color_rgba());
    assert_eq!(alpha_glyph.get_bearing_x(), -2);
    assert_eq!(alpha_glyph.get_advance(), 8);
    assert!(alpha_glyph.get_width() >= 8);
    assert!(alpha_glyph.get_height() >= 18);
    let mixed_bits: Vec<ShapedClusterBitmap> = vec![
        (0, 0, 2, 1, true, vec![200, 100, 50, 128, 0, 0, 0, 0]),
        (0, 0, 1, 1, false, vec![128]),
        (-1, 0, 1, 1, true, vec![10, 20, 30, 255]),
    ];
    let mixed_glyph: RasterizedGlyph =
        composite_freetype_shaped_glyphs(mixed_bits.as_slice(), (10, 2, 6 << 6));
    assert!(mixed_glyph.is_color_rgba());
    assert_eq!(mixed_glyph.get_bearing_x(), -1);
    assert_eq!(
        mixed_glyph.get_coverage().len(),
        (mixed_glyph.get_width() as usize) * (mixed_glyph.get_height() as usize) * 4
    );
    let style: TextStyle = *TextStyle::default().set_font_size(16.0);
    assert!(rasterize_freetype_cluster("", 16.0, style).is_none());
    thread::spawn(move || {
        let mut bold_mono: TextStyle = style;
        let _: &mut TextStyle = bold_mono
            .set_weight(FontWeight::Bold)
            .set_italic(true)
            .set_family(FontFamily::Monospace);
        let _: Option<RasterizedGlyph> = rasterize_freetype_cluster("e\u{0301}", 16.0, style);
        let _: Option<RasterizedGlyph> = rasterize_freetype_cluster("e\u{0301}", 28.0, style);
        let _: Option<RasterizedGlyph> = rasterize_freetype_cluster("a\u{0300}", 20.0, bold_mono);
        for cluster in [
            "😀",
            "👨‍👩‍👧‍👦",
            "🇨🇳",
            "\u{0915}\u{094D}\u{0937}",
            "\u{0644}\u{0627}",
            "\u{0E19}\u{0E49}\u{0E33}",
            "\u{1780}\u{17D2}\u{1781}",
            "\u{0F40}\u{0FB1}",
        ] {
            let _: Option<RasterizedGlyph> = rasterize_native_cluster(cluster, 24.0, style);
        }
        for ch in ['\u{4E2D}', '\u{0644}', '\u{0915}', '😀', '\u{10FFFF}'] {
            let _: Option<RasterizedGlyph> =
                rasterize_native_glyph(GlyphKey::from_text_style(ch, 20.0, style));
        }
        if let Some(mut rt) = init_freetype_runtime() {
            for (idx, slot) in rt.linux_fallbacks.iter_mut().enumerate() {
                *slot = FtLinuxFallbackFace {
                    path_hash: (idx as u64) + 1,
                    collection_index: 0,
                    referenced: true,
                    slot: FtLazyFace::unprobed(),
                };
            }
            if let Some(evicted_idx) = linux_resolve_fontconfig_slot(
                &mut rt,
                '\u{00E9}',
                (false, false, FontFamily::Sans),
                false,
            ) {
                assert!(evicted_idx < LINUX_FALLBACK_CACHE_SLOTS);
                let hit_idx: Option<usize> = linux_resolve_fontconfig_slot(
                    &mut rt,
                    '\u{00E9}',
                    (false, false, FontFamily::Sans),
                    false,
                );
                assert_eq!(hit_idx, Some(evicted_idx));
            }
            let _: Option<usize> = linux_resolve_fontconfig_slot(
                &mut rt,
                '\u{1F600}',
                (true, true, FontFamily::Monospace),
                true,
            );
            drop(rt);
        }
    })
    .join()
    .unwrap();
}

#[test]
fn bidi_uax9_tables_levels_isolates_weak_brackets_mirroring_and_reordering() {
    for pair in BIDI_CLASS_RANGES.windows(2) {
        assert!(pair[0].0 <= pair[0].1);
        assert!(pair[0].1 < pair[1].0);
    }
    for pair in BIDI_PAIRED_BRACKETS.windows(2) {
        assert!(pair[0].0 < pair[1].0);
    }
    for pair in BIDI_MIRRORED_PAIRS.windows(2) {
        assert!(pair[0].0 < pair[1].0);
    }
    assert_eq!(bidi_class('A'), BIDI_L);
    assert_eq!(bidi_class('0'), BIDI_EN);
    assert_eq!(bidi_class('+'), BIDI_ES);
    assert_eq!(bidi_class(','), BIDI_CS);
    assert_eq!(bidi_class('$'), BIDI_ET);
    assert_eq!(bidi_class(' '), BIDI_WS);
    assert_eq!(bidi_class('\n'), BIDI_B);
    assert_eq!(bidi_class('\t'), BIDI_S);
    assert_eq!(bidi_class('\0'), BIDI_BN);
    assert_eq!(bidi_class('א'), BIDI_R);
    assert_eq!(bidi_class('م'), BIDI_AL);
    assert_eq!(bidi_class('\u{0660}'), BIDI_AN);
    assert_eq!(bidi_class('\u{06F0}'), BIDI_EN);
    assert_eq!(bidi_class('\u{0301}'), BIDI_NSM);
    assert_eq!(bidi_class('\u{200E}'), BIDI_L);
    assert_eq!(bidi_class('\u{200F}'), BIDI_R);
    assert_eq!(bidi_class('\u{202E}'), BIDI_RLO);
    assert_eq!(bidi_class('\u{2067}'), BIDI_RLI);
    assert_eq!(bidi_class('\u{2069}'), BIDI_PDI);
    assert_eq!(bidi_class('😀'), BIDI_ON);
    assert_eq!(bidi_class('中'), BIDI_L);
    assert_eq!(bidi_class('\u{10800}'), BIDI_R);
    assert_eq!(bidi_class('\u{E0020}'), BIDI_BN);
    assert_eq!(bidi_mirror_char('('), ')');
    assert_eq!(bidi_mirror_char(')'), '(');
    assert_eq!(bidi_mirror_char('['), ']');
    assert_eq!(bidi_mirror_char('{'), '}');
    assert_eq!(bidi_mirror_char('<'), '>');
    assert_eq!(bidi_mirror_char('«'), '»');
    assert_eq!(bidi_mirror_char('\u{3008}'), '\u{3009}');
    assert_eq!(bidi_mirror_char('A'), 'A');
    assert_eq!(bidi_mirror_char('א'), 'א');
    assert!(!text_has_bidi_or_complex(""));
    assert!(!text_has_bidi_or_complex("Hello 123"));
    assert!(!text_has_bidi_or_complex("中文"));
    assert!(!text_has_bidi_or_complex("e\u{0301}"));
    assert!(!text_has_bidi_or_complex("👨‍👩‍👧‍👦"));
    assert!(!text_has_bidi_or_complex("🇨🇳"));
    assert!(!text_has_bidi_or_complex(
        "Emoji 组合 👨\u{200d}💻✨ 与 [链接] + **加粗**"
    ));
    assert!(text_has_bidi_or_complex("שלום"));
    assert!(text_has_bidi_or_complex("مرحبا"));
    assert!(text_has_bidi_or_complex("\u{0915}\u{094D}\u{0937}"));
    assert!(text_has_bidi_or_complex("\u{0E19}\u{0E49}\u{0E33}"));
    assert!(text_has_bidi_or_complex("\u{1780}\u{17D2}\u{1781}"));
    assert!(text_has_bidi_or_complex("\u{0F40}\u{0FB1}"));
    assert!(text_has_bidi_or_complex("\u{2067}x\u{2069}"));
    let (empty_rtl, empty_lvls, empty_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("", None);
    assert!(!empty_rtl);
    assert!(empty_lvls.is_empty());
    assert!(empty_runs.is_empty());
    let (empty_forced, _, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("", Some(true));
    assert!(empty_forced);
    let (ascii_rtl, ascii_lvls, ascii_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("Hello 123", None);
    assert!(!ascii_rtl);
    assert_eq!(ascii_lvls, vec![0_u8; 9]);
    assert_eq!(ascii_runs.len(), 1);
    assert!(!ascii_runs[0].get_is_rtl());
    let (forced_rtl, forced_lvls, forced_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("abc", Some(true));
    assert!(forced_rtl);
    assert_eq!(forced_lvls, vec![2, 2, 2]);
    assert_eq!(forced_runs.len(), 1);
    assert!(!forced_runs[0].get_is_rtl());
    let (heb_rtl, heb_lvls, heb_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("שלום", None);
    assert!(heb_rtl);
    assert_eq!(heb_lvls, vec![1, 1, 1, 1]);
    assert_eq!(heb_runs.len(), 1);
    assert!(heb_runs[0].get_is_rtl());
    let arabic_num: &str = "مرحبا 123";
    let (ar_rtl, ar_lvls, ar_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels(arabic_num, None);
    assert!(ar_rtl);
    assert_eq!(ar_lvls, vec![1, 1, 1, 1, 1, 1, 2, 2, 2]);
    assert_eq!(ar_runs.len(), 2);
    assert_eq!(
        &arabic_num[ar_runs[0].get_byte_start()..ar_runs[0].get_byte_end()],
        "123"
    );
    assert!(!ar_runs[0].get_is_rtl());
    assert!(ar_runs[1].get_is_rtl());
    let (mix_rtl, _, mix_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("Hi שלום Ok", None);
    assert!(!mix_rtl);
    assert_eq!(mix_runs.len(), 3);
    assert!(!mix_runs[0].get_is_rtl());
    assert!(mix_runs[1].get_is_rtl());
    assert!(!mix_runs[2].get_is_rtl());
    let (_, rlo_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("\u{202E}abc\u{202C}", None);
    assert_eq!(&rlo_lvls[1..4], &[1, 1, 1]);
    let (_, lro_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("\u{202D}שלום\u{202C}", Some(true));
    assert_eq!(&lro_lvls[1..5], &[2, 2, 2, 2]);
    let (_, _, _): (bool, Vec<u8>, Vec<BidiVisualRun>) = compute_bidi_levels(
        "\u{202B}hi\u{202C}\u{202A}שלום\u{202C}\u{202C}\u{200B}",
        None,
    );
    let (fsi_rtl_para, fsi_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("\u{2068}שלום\u{2069} A", None);
    assert!(!fsi_rtl_para);
    assert_eq!(fsi_lvls[1], 1);
    let (_, fsi_ltr_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("\u{2068}abc\u{2069}", Some(true));
    assert_eq!(fsi_ltr_lvls[1], 2);
    let (_, _, iso_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) = compute_bidi_levels(
        "A \u{2067}שלום\u{2069} B \u{2066}\u{2067}א\u{2069}\u{2069} \u{2068}\u{2069} \u{2067}\u{202A}a\u{2069} \u{2069} \u{2067}ש",
        None,
    );
    assert!(iso_runs.len() >= 3);
    let mut deep_emb: String = String::new();
    let mut deep_iso: String = String::new();
    for _ in 0..130 {
        deep_emb.push('\u{202B}');
        deep_iso.push('\u{2067}');
    }
    deep_emb.push('a');
    deep_iso.push('a');
    for _ in 0..130 {
        deep_emb.push('\u{202C}');
        deep_iso.push('\u{2069}');
    }
    let (_, deep_emb_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels(deep_emb.as_str(), None);
    let (_, deep_iso_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels(deep_iso.as_str(), None);
    assert!(!deep_emb_lvls.is_empty());
    assert!(!deep_iso_lvls.is_empty());
    let (_, weak_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("א\u{05B8} \u{2067}\u{0301}\u{2069} 1+2,3 $45% + $ ,", None);
    assert!(!weak_lvls.is_empty());
    let (_, an_cs_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("م 1,2", None);
    assert_eq!(&an_cs_lvls[2..5], &[2, 2, 2]);
    let (_, w7_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("a 123", Some(true));
    assert_eq!(w7_lvls, vec![2, 2, 2, 2, 2]);
    let (_, br_rtl_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("שלום (Hi)!", None);
    assert_eq!(br_rtl_lvls[5], 1);
    assert_eq!(br_rtl_lvls[8], 1);
    let (_, br_ltr_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("Hi (שלום)!", None);
    assert_eq!(br_ltr_lvls[3], 0);
    assert_eq!(br_ltr_lvls[8], 0);
    let (_, br_emb_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("שלום (א Hi) \u{2329}א\u{232A}\u{0301} () )", None);
    assert_eq!(br_emb_lvls[5], 1);
    let mut deep_br: String = String::from("ש");
    for _ in 0..66 {
        deep_br.push('(');
    }
    deep_br.push('a');
    for _ in 0..66 {
        deep_br.push(')');
    }
    let (_, deep_br_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels(deep_br.as_str(), None);
    assert!(!deep_br_lvls.is_empty());
    let (_, l1_ws_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("שלום   ", Some(false));
    assert_eq!(&l1_ws_lvls[4..7], &[0, 0, 0]);
    let (_, l1_sep_lvls, _): (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels("א \tב \nג", Some(false));
    assert_eq!(l1_sep_lvls[1], 0);
    assert_eq!(l1_sep_lvls[2], 0);
    assert_eq!(l1_sep_lvls[4], 0);
    assert_eq!(l1_sep_lvls[5], 0);
}

#[test]
fn bidi_selection_disjoint_rects_hit_testing_measurer_and_renderers() {
    let style: TextStyle = *TextStyle::default()
        .set_font_size(16.0)
        .set_color(COLOR_BLACK);
    let empty_shaped: ShapedGlyphRun = shape_native_line("", style, false);
    assert_eq!(empty_shaped.get_cluster_count(), 0);
    assert_eq!(empty_shaped.get_total_width(), 0.0);
    let s_miss: ShapedGlyphRun = shape_native_line("שלום", style, true);
    let s_hit: ShapedGlyphRun = shape_native_line("שלום", style, true);
    assert_eq!(s_miss.get_cluster_count(), 4);
    assert_eq!(s_hit.get_cluster_count(), 4);
    assert!(s_miss.get_total_width() > 0.0);
    assert_eq!(s_miss.get_total_width(), s_hit.get_total_width());
    with_native_text_metrics(true, 1.0, || {
        let zero_style: TextStyle = *TextStyle::default().set_font_size(0.0);
        let _: ShapedGlyphRun = shape_native_line("שלום", zero_style, true);
        for sample in ["Hi", "שלום", "مرحبا 123", "e\u{0301}", "👨‍👩‍👧‍👦"]
        {
            let shaped: ShapedGlyphRun = shape_native_line(sample, style, false);
            assert!(shaped.get_cluster_count() >= 1);
            assert!(shaped.get_total_width() > 0.0);
        }
    });
    let mut visual_empty: Vec<(usize, usize, usize, usize, bool, f32)> = Vec::new();
    fill_visual_line_clusters("", style, &mut visual_empty);
    assert!(visual_empty.is_empty());
    let layout_mixed: TextLayoutResult =
        DeterministicTextMeasurer.measure("Hi שלום Ok", style, None);
    assert_eq!(layout_mixed.get_lines().len(), 1);
    assert!(layout_mixed.get_size().get_width() > 0.0);
    let rect: Rect = Rect::new(10.0, 10.0, 300.0, 40.0);
    let rtl_adv: f32 = measure_effective_grapheme_advance("ש", style);
    assert_eq!(
        hit_test_text_char("שלום", style, rect, Point::new(0.0, 18.0)),
        4
    );
    assert_eq!(
        hit_test_text_char("שלום", style, rect, Point::new(280.0, 18.0)),
        0
    );
    assert_eq!(
        hit_test_text_char("שלום", style, rect, Point::new(10.0 + 1.0, 18.0)),
        4
    );
    assert_eq!(
        hit_test_text_char("שלום", style, rect, Point::new(10.0 + rtl_adv * 0.75, 18.0)),
        3
    );
    let h_adv: f32 = measure_effective_grapheme_advance("H", style);
    assert_eq!(
        hit_test_text_char("Hi שלום Ok", style, rect, Point::new(0.0, 18.0)),
        0
    );
    assert_eq!(
        hit_test_text_char("Hi שלום Ok", style, rect, Point::new(280.0, 18.0)),
        10
    );
    assert_eq!(
        hit_test_text_char("Hi שלום Ok", style, rect, Point::new(10.0 + 1.0, 18.0)),
        0
    );
    assert_eq!(
        hit_test_text_char(
            "Hi שלום Ok",
            style,
            rect,
            Point::new(10.0 + h_adv * 0.75, 18.0)
        ),
        1
    );
    let disjoint: Vec<Rect> = compute_text_selection_rects("Hi שלום Ok", style, rect, (1, 5));
    assert_eq!(disjoint.len(), 2);
    assert!(disjoint[0].right() < disjoint[1].get_x());
    let full_sel: Vec<Rect> = compute_text_selection_rects("Hi שלום Ok", style, rect, (0, 10));
    assert_eq!(full_sel.len(), 1);
    let mut dl: DisplayList = DisplayList::default();
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 8.0, 360.0, 36.0),
        text: "Hi (שלום)!\tمرحبا \u{200F}e\u{0301}".to_string(),
        style: *TextStyle::default()
            .set_font_size(16.0)
            .set_overflow(TextOverflow::Clip)
            .set_color(COLOR_BLACK),
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 48.0, 360.0, 36.0),
        text: "Plain\tASCII line".to_string(),
        style: *TextStyle::default()
            .set_font_size(16.0)
            .set_overflow(TextOverflow::Clip)
            .set_color(COLOR_BLACK),
    });
    let det: NativeSystemFont = NativeSystemFont::deterministic();
    let mut direct_atlas: GlyphAtlas = GlyphAtlas::default();
    let batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&dl, Some(&mut direct_atlas), Some(&det), 0);
    assert!(!batch.get_primitives().is_empty());
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend_and_font(
        GraphicsBackend::Headless,
        400,
        160,
        RenderConfig::hardware_direct(),
        false,
        det.clone(),
    );
    assert!(hw.render(&dl, DamageRegion::full()).is_ok());
    let mut hy: HybridRenderer = HybridRenderer::with_backend_and_font(
        GraphicsBackend::Headless,
        400,
        160,
        RenderConfig::hybrid(),
        det,
    );
    assert!(hy.render(&dl, DamageRegion::full()).is_ok());
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn apple_coretext_whole_run_shaping_bidi_arabic_and_devanagari() {
    let style: TextStyle = *TextStyle::default().set_font_size(18.0);
    let zero_style: TextStyle = *TextStyle::default().set_font_size(0.0);
    with_native_text_metrics(true, 2.0, || {
        assert_eq!(shape_coretext_run("", style, false), Some(Vec::new()));
        assert!(shape_coretext_run("abc", zero_style, false).is_none());
        for (sample, rtl, expected_clusters) in [
            ("Hello", false, 5_usize),
            ("مرحبا بالعالم", true, 13_usize),
            ("שלום עולם", true, 9_usize),
            ("\u{0915}\u{094D}\u{0937}\u{0924}", false, 2_usize),
            ("e\u{0301}👨‍👩‍👧‍👦", false, 2_usize),
        ] {
            let advs: Vec<f32> = shape_coretext_run(sample, style, rtl).unwrap();
            assert_eq!(advs.len(), expected_clusters);
            let sum: f32 = advs.iter().copied().sum();
            assert!(sum > 0.0);
            let cached: ShapedGlyphRun = shape_native_line(sample, style, rtl);
            assert_eq!(cached.get_cluster_count(), expected_clusters);
            assert!(cached.get_total_width() > 0.0);
        }
    });
}

#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
#[test]
fn linux_harfbuzz_whole_run_shaping_and_fallback_coverage() {
    let style: TextStyle = *TextStyle::default().set_font_size(18.0);
    let zero_style: TextStyle = *TextStyle::default().set_font_size(0.0);
    thread::spawn(move || {
        with_native_text_metrics(true, 1.0, || {
            assert_eq!(
                shape_freetype_harfbuzz_run("", style, false),
                Some(Vec::new())
            );
            assert!(shape_freetype_harfbuzz_run("abc", zero_style, false).is_none());
            assert!(shape_freetype_harfbuzz_run("😀", style, false).is_none());
            assert!(shape_freetype_harfbuzz_run("Hello \u{10FFFF}", style, false).is_none());
            for (sample, rtl) in [
                ("Hello", false),
                ("e\u{0301}a", false),
                ("שלום", true),
                ("مرحبا", true),
                ("\u{0915}\u{094D}\u{0937}", false),
            ] {
                let _: Option<Vec<f32>> = shape_freetype_harfbuzz_run(sample, style, rtl);
                let shaped: ShapedGlyphRun = shape_native_line(sample, style, rtl);
                assert!(shaped.get_cluster_count() >= 1);
                assert!(shaped.get_total_width() > 0.0);
            }
        });
    })
    .join()
    .unwrap();
}

#[test]
fn canonical_line_baseline_offset_and_line_y_offset_align_mixed_height_glyphs_to_same_baseline() {
    let line_h: f32 = 24.0;
    let font_size: f32 = 16.0;
    let expected_base: f32 = canonical_line_baseline_offset(line_h, font_size);
    assert_eq!(
        expected_base,
        RasterizedGlyph::canonical_line_baseline_offset(line_h, font_size)
    );
    assert_eq!(expected_base, 17.0);
    assert_eq!(canonical_line_baseline_offset(f32::NAN, -4.0), 0.0);
    assert_eq!(quantize_physical_font_size(16.04), 16.0);
    assert_eq!(quantize_physical_font_size(16.06), 16.1);
    assert_eq!(quantize_physical_font_size(f32::NAN), GLYPH_MIN_PHYSICAL_PX);
    assert_eq!(
        quantize_physical_font_size(9999.0),
        GLYPH_DIRECT_RASTER_MAX_PX
    );
    let mut latin: RasterizedGlyph = RasterizedGlyph::new(8, 18, 9, vec![255u8; 8 * 18]);
    let _: &mut RasterizedGlyph = latin.set_baseline_y(14);
    let mut cjk: RasterizedGlyph = RasterizedGlyph::new(16, 22, 16, vec![255u8; 16 * 22]);
    let _: &mut RasterizedGlyph = cjk.set_baseline_y(18);
    let mut emoji: RasterizedGlyph = RasterizedGlyph::new(18, 18, 18, vec![255u8; 18 * 18 * 4]);
    let _: &mut RasterizedGlyph = emoji
        .set_advance_q4(288)
        .set_bearing_x(-1)
        .set_baseline_y(15);
    assert_eq!(emoji.get_advance_q4(), 288);
    assert_eq!(emoji.get_bearing_x(), -1);
    assert_eq!(emoji.get_baseline_y(), 15);
    assert!(emoji.is_color_rgba());
    let latin_y: f32 = latin.line_y_offset(line_h, font_size);
    let cjk_y: f32 = cjk.line_y_offset(line_h, font_size);
    let emoji_y: f32 = emoji.line_y_offset(line_h, font_size);
    assert_eq!(latin_y + (latin.get_baseline_y() as f32), expected_base);
    assert_eq!(cjk_y + (cjk.get_baseline_y() as f32), expected_base);
    assert_eq!(emoji_y + (emoji.get_baseline_y() as f32), expected_base);
    let legacy: RasterizedGlyph = RasterizedGlyph::new(10, 14, 10, vec![255u8; 10 * 14]);
    assert_eq!(legacy.get_baseline_y(), 0);
    assert_eq!(legacy.line_y_offset(line_h, font_size), 5.0);
}

#[test]
fn deterministic_and_sdf_glyphs_populate_nonzero_baseline_y() {
    let style: TextStyle = *TextStyle::default().set_font_size(20.0);
    for ch in ['A', 'g', '中', '😀'] {
        let key: GlyphKey = GlyphKey::from_text_style(ch, 20.0, style);
        let glyph: RasterizedGlyph = rasterize_glyph(key);
        let base_y: u16 = glyph.get_baseline_y();
        assert!(base_y > 0);
        assert!((base_y as u32) <= glyph.get_height());
    }
    let canonical_key: GlyphKey = GlyphKey::from_text_style('A', GLYPH_SDF_CANONICAL_PX, style);
    let canonical_glyph: RasterizedGlyph = rasterize_glyph(canonical_key);
    let field: SdfGlyphField = build_glyph_sdf_field(
        &canonical_glyph,
        GLYPH_SDF_CANONICAL_PX,
        GLYPH_SDF_DEFAULT_SPREAD_PX,
    );
    assert!(field.get_baseline_ratio() > 0.5 && field.get_baseline_ratio() <= 1.0);
    let scaled: RasterizedGlyph = evaluate_glyph_sdf(&field, 640.0);
    assert!(scaled.get_baseline_y() > 0);
    assert!((scaled.get_baseline_y() as u32) <= scaled.get_height());
}

#[test]
fn android_bridge_bytes_decoder_supports_v3_baseline_v2_and_v1_packets() {
    assert!(RasterizedGlyph::decode_android_bridge_bytes(&[]).is_none());
    assert!(RasterizedGlyph::decode_android_bridge_bytes(&[0u8; 11]).is_none());
    let mut v3_alpha: Vec<u8> = Vec::with_capacity(20 + 6);
    v3_alpha.extend_from_slice(&3u32.to_le_bytes());
    v3_alpha.extend_from_slice(&2u32.to_le_bytes());
    v3_alpha.extend_from_slice(&168u32.to_le_bytes());
    v3_alpha.extend_from_slice(&(-2i16).to_le_bytes());
    v3_alpha.extend_from_slice(&2u16.to_le_bytes());
    v3_alpha.extend_from_slice(&13u16.to_le_bytes());
    v3_alpha.extend_from_slice(&0u16.to_le_bytes());
    v3_alpha.extend_from_slice(&[10, 40, 80, 120, 200, 255]);
    let decoded_v3_a: RasterizedGlyph =
        RasterizedGlyph::decode_android_bridge_bytes(&v3_alpha).expect("v3 alpha");
    assert_eq!(decoded_v3_a.get_width(), 3);
    assert_eq!(decoded_v3_a.get_height(), 2);
    assert_eq!(decoded_v3_a.get_advance(), 11);
    assert_eq!(decoded_v3_a.get_advance_q4(), 168);
    assert_eq!(decoded_v3_a.get_bearing_x(), -2);
    assert_eq!(decoded_v3_a.get_baseline_y(), 13);
    assert!(!decoded_v3_a.is_color_rgba());
    let mut v3_rgba: Vec<u8> = Vec::with_capacity(20 + 16);
    v3_rgba.extend_from_slice(&2u32.to_le_bytes());
    v3_rgba.extend_from_slice(&2u32.to_le_bytes());
    v3_rgba.extend_from_slice(&320u32.to_le_bytes());
    v3_rgba.extend_from_slice(&1i16.to_le_bytes());
    v3_rgba.extend_from_slice(&3u16.to_le_bytes());
    v3_rgba.extend_from_slice(&15u16.to_le_bytes());
    v3_rgba.extend_from_slice(&0u16.to_le_bytes());
    v3_rgba.extend_from_slice(&[255u8; 16]);
    let decoded_v3_c: RasterizedGlyph =
        RasterizedGlyph::decode_android_bridge_bytes(&v3_rgba).expect("v3 rgba");
    assert!(decoded_v3_c.is_color_rgba());
    assert_eq!(decoded_v3_c.get_advance(), 20);
    assert_eq!(decoded_v3_c.get_advance_q4(), 320);
    assert_eq!(decoded_v3_c.get_bearing_x(), 1);
    assert_eq!(decoded_v3_c.get_baseline_y(), 15);
    let mut v2_alpha: Vec<u8> = Vec::with_capacity(16 + 4);
    v2_alpha.extend_from_slice(&2u32.to_le_bytes());
    v2_alpha.extend_from_slice(&2u32.to_le_bytes());
    v2_alpha.extend_from_slice(&160u32.to_le_bytes());
    v2_alpha.extend_from_slice(&(-1i16).to_le_bytes());
    v2_alpha.extend_from_slice(&0u16.to_le_bytes());
    v2_alpha.extend_from_slice(&[1, 2, 3, 4]);
    let decoded_v2: RasterizedGlyph =
        RasterizedGlyph::decode_android_bridge_bytes(&v2_alpha).expect("v2 alpha");
    assert_eq!(decoded_v2.get_advance(), 10);
    assert_eq!(decoded_v2.get_advance_q4(), 160);
    assert_eq!(decoded_v2.get_bearing_x(), -1);
    assert_eq!(decoded_v2.get_baseline_y(), 0);
    let mut v1_alpha: Vec<u8> = Vec::with_capacity(12 + 4);
    v1_alpha.extend_from_slice(&2u32.to_le_bytes());
    v1_alpha.extend_from_slice(&2u32.to_le_bytes());
    v1_alpha.extend_from_slice(&9u32.to_le_bytes());
    v1_alpha.extend_from_slice(&[5, 6, 7, 8]);
    let decoded_v1: RasterizedGlyph =
        RasterizedGlyph::decode_android_bridge_bytes(&v1_alpha).expect("v1 alpha");
    assert_eq!(decoded_v1.get_advance(), 9);
    assert_eq!(decoded_v1.get_baseline_y(), 0);
    let mut v1_rgba: Vec<u8> = Vec::with_capacity(12 + 16);
    v1_rgba.extend_from_slice(&2u32.to_le_bytes());
    v1_rgba.extend_from_slice(&2u32.to_le_bytes());
    v1_rgba.extend_from_slice(&12u32.to_le_bytes());
    v1_rgba.extend_from_slice(&[200u8; 16]);
    let decoded_v1_c: RasterizedGlyph =
        RasterizedGlyph::decode_android_bridge_bytes(&v1_rgba).expect("v1 rgba");
    assert!(decoded_v1_c.is_color_rgba());
    assert_eq!(decoded_v1_c.get_advance(), 12);
    let mut zero_dim: Vec<u8> = vec![0u8; 20];
    zero_dim[4..8].copy_from_slice(&2u32.to_le_bytes());
    assert!(RasterizedGlyph::decode_android_bridge_bytes(&zero_dim).is_none());
    let mut truncated: Vec<u8> = Vec::with_capacity(14);
    truncated.extend_from_slice(&4u32.to_le_bytes());
    truncated.extend_from_slice(&4u32.to_le_bytes());
    truncated.extend_from_slice(&8u32.to_le_bytes());
    truncated.extend_from_slice(&[1, 2]);
    assert!(RasterizedGlyph::decode_android_bridge_bytes(&truncated).is_none());
}

#[test]
fn freetype_color_strike_metrics_scales_non_135x_strikes_and_preserves_fractional_advance_and_baseline()
 {
    let mut bgra_strike: Vec<u8> = vec![0u8; 18 * 18 * 4];
    for px in bgra_strike.as_chunks_mut::<4>().0 {
        px[0] = 20;
        px[1] = 160;
        px[2] = 245;
        px[3] = 255;
    }
    let mut dst: Vec<u8> = Vec::new();
    let (sw, sh, sadv, sadv_q4, sbx, sbase): (u32, u32, u32, u32, i16, u16) =
        SystemFontInfo::decode_and_scale_freetype_color_strike_metrics(
            &bgra_strike,
            (18, 18, 18 * 4),
            16.0,
            &mut dst,
        );
    assert!(sw > 0 && sh > 0);
    assert_eq!(sbx, 0);
    assert!(sadv_q4 >= sadv);
    assert!(sbase > 0 && (sbase as u32) <= sh);
    assert_eq!(dst.len(), (sw as usize) * (sh as usize) * 4);
    let mid_off: usize = ((sh as usize / 2) * (sw as usize) + (sw as usize / 2)) * 4;
    assert!(dst[mid_off] >= 235 && dst[mid_off + 1] >= 150 && dst[mid_off + 2] <= 30);
}

#[test]
fn glyph_atlas_flat_cluster_index_handles_insert_hit_evict_and_reinsert() {
    let det: NativeSystemFont = NativeSystemFont::deterministic();
    let style: TextStyle = *TextStyle::default().set_font_size(18.0);
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    atlas.begin_frame_fence(1);
    let mut clusters: Vec<String> = Vec::with_capacity(96);
    for idx in 0..96usize {
        clusters.push(format!("c{idx}\u{0301}"));
    }
    let mut initial_slots: Vec<u32> = Vec::with_capacity(clusters.len());
    for cluster in clusters.iter() {
        let slot: u32 = atlas.get_or_rasterize_cluster_slot_with(cluster, 18.0, style, &det);
        initial_slots.push(slot);
    }
    let hits_before: u64 = atlas.get_cache_hits();
    for (idx, cluster) in clusters.iter().enumerate() {
        let hit_slot: u32 = atlas.get_or_rasterize_cluster_slot_with(cluster, 18.0, style, &det);
        assert_eq!(hit_slot, initial_slots[idx]);
    }
    assert!(atlas.get_cache_hits() >= hits_before + (clusters.len() as u64));
    let first_dims: (u32, u32) = {
        let g: &RasterizedGlyph =
            atlas.get_or_rasterize_cluster_with(&clusters[0], 18.0, style, &det);
        (g.get_width(), g.get_height())
    };
    atlas.set_memory_budget(4096);
    atlas.begin_frame_fence(2);
    let _: usize = atlas.complete_fence(1);
    for idx in 96..180usize {
        let extra: String = format!("e{idx}\u{0301}");
        let _: u32 = atlas.get_or_rasterize_cluster_slot_with(&extra, 18.0, style, &det);
    }
    let _: usize = atlas.complete_fence(2);
    let reinserted: &RasterizedGlyph =
        atlas.get_or_rasterize_cluster_with(&clusters[0], 18.0, style, &det);
    assert_eq!(
        (reinserted.get_width(), reinserted.get_height()),
        first_dims
    );
    let slot_after_a: u32 =
        atlas.get_or_rasterize_cluster_slot_with(&clusters[0], 18.0, style, &det);
    let slot_after_b: u32 =
        atlas.get_or_rasterize_cluster_slot_with(&clusters[0], 18.0, style, &det);
    assert_eq!(slot_after_a, slot_after_b);
}

#[test]
fn wrap_text_spans_into_matches_measure_across_ascii_mono_cjk_emoji_and_bidi() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let base_wrap: TextStyle = *TextStyle::default()
        .set_font_size(16.0)
        .set_overflow(TextOverflow::Wrap);
    let mono_wrap: TextStyle = *base_wrap.clone().set_family(FontFamily::Monospace);
    let bold_wrap: TextStyle = *base_wrap.clone().set_weight(FontWeight::Bold);
    let clip_style: TextStyle = *base_wrap.clone().set_overflow(TextOverflow::Clip);
    let ellipsis_style: TextStyle = *base_wrap.clone().set_overflow(TextOverflow::Ellipsis);
    let samples: [&str; 6] = [
        "",
        "Short ASCII line",
        "First wrapped line of proportional ASCII text\nSecond line with trailing\n",
        "中文测试 👨‍👩‍👧‍👦 👍🏽 🇨🇳 wrapped across narrow container width",
        "Hello مرحبا بالعالم שלום 123 mixed BiDi wrapping paragraph",
        "SupercalifragilisticexpialidociousWordWithoutSpacesToForceCharBreak",
    ];
    let mut spans: Vec<TextLineSpan> = Vec::new();
    for (native_enabled, scale) in [(false, 1.0_f32), (true, 2.0_f32)] {
        with_native_text_metrics(native_enabled, scale, || {
            for style in [base_wrap, mono_wrap, bold_wrap, clip_style] {
                for sample in samples {
                    let layout: TextLayoutResult = measurer.measure(sample, style, Some(96.0));
                    let measured_sz: Size = measurer.measure_size(sample, style, Some(96.0));
                    assert_eq!(layout.get_size(), measured_sz);
                    let line_h: f32 =
                        measurer.wrap_text_spans_into(sample, style, Some(96.0), &mut spans);
                    assert_eq!(line_h, layout.get_line_height_px());
                    assert_eq!(spans.len(), layout.get_lines().len());
                    for (span, line) in spans.iter().zip(layout.get_lines().iter()) {
                        let start: usize = span.get_byte_start() as usize;
                        let end: usize = span.get_byte_end() as usize;
                        assert_eq!(&sample[start..end], line.get_text().as_str());
                        assert!((span.get_width() - line.get_width()).abs() < 1e-3);
                    }
                }
            }
            let ell_sample: &str = "Truncated ellipsis verification line";
            let ell_layout: TextLayoutResult =
                measurer.measure(ell_sample, ellipsis_style, Some(48.0));
            let ell_h: f32 =
                measurer.wrap_text_spans_into(ell_sample, ellipsis_style, Some(48.0), &mut spans);
            assert_eq!(ell_h, ell_layout.get_line_height_px());
            assert_eq!(spans.len(), 1);
            assert!((spans[0].get_width() - ell_layout.get_lines()[0].get_width()).abs() < 1e-3);
            let mut ltr_visual: Vec<(usize, usize, usize, usize, bool, f32)> = Vec::new();
            fill_visual_line_clusters("Plain LTR 中文 😀", base_wrap, &mut ltr_visual);
            assert!(ltr_visual.len() >= 10);
            for &(_, _, _, _, rtl_flag, adv) in ltr_visual.iter() {
                assert!(!rtl_flag);
                assert!(adv >= 0.0);
            }
            for (run_text, rtl_flag) in [("", false), ("Hello", false), ("مرحبا بالعالم", true)]
            {
                let expected: ShapedGlyphRun = shape_native_line(run_text, base_wrap, rtl_flag);
                let borrowed: (usize, f32) = with_shaped_native_line(
                    run_text,
                    base_wrap,
                    rtl_flag,
                    |run: &ShapedGlyphRun| (run.get_cluster_count(), run.get_total_width()),
                );
                assert_eq!(borrowed.0, expected.get_cluster_count());
                assert_eq!(borrowed.1, expected.get_total_width());
            }
        });
    }
}

#[test]
fn measurer_wide_and_long_word_wrapping_shaping_fallback_atlas_fences_and_font_styles() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let style: TextStyle = *TextStyle::default().set_font_size(14.0);
    let samples: [&str; 4] = [
        "hi supercalifragilisticexpialidocious alpha中文beta世界gamma测试 delta ",
        "مرحبا hi supercalifragilisticexpialidocious alpha中文beta世界 ",
        "a   b   superlongunbreakabletoken1234567890   中文测试   end",
        "word1 word2 superlongunbreakableasciiword9876543210 tail",
    ];
    let widths: [f32; 3] = [36.0, 54.0, 78.0];
    let mut spans: Vec<TextLineSpan> = Vec::new();
    for sample in samples {
        for max_w in widths {
            let layout: TextLayoutResult = measurer.measure(sample, style, Some(max_w));
            assert!(!layout.get_lines().is_empty());
            assert!(layout.get_size().get_height() >= layout.get_line_height_px());
            let sz: Size = measurer.measure_size(sample, style, Some(max_w));
            assert!(sz.get_height() >= layout.get_line_height_px());
            let span_h: f32 = measurer.wrap_text_spans_into(sample, style, Some(max_w), &mut spans);
            assert_eq!(span_h, layout.get_line_height_px());
            assert!(!spans.is_empty());
            let mut visited: usize = 0;
            let visit_h: f32 =
                measurer.for_each_wrapped_line(sample, style, Some(max_w), |line: &str| {
                    let _: usize = line.len();
                    visited = visited.saturating_add(1);
                });
            assert_eq!(visit_h, layout.get_line_height_px());
            assert!(visited >= 1);
        }
    }
    let nested_width: f32 =
        with_shaped_native_line("OuterRun", style, false, |outer: &ShapedGlyphRun| {
            let inner_w: f32 = with_shaped_native_line(
                "InnerReentrantRun",
                style,
                false,
                |inner: &ShapedGlyphRun| inner.get_total_width(),
            );
            outer.get_total_width() + inner_w
        });
    assert!(nested_width > 0.0);
    let mut fallback_visual: Vec<(usize, usize, usize, usize, bool, f32)> = Vec::new();
    BIDI_LINE_SCRATCH.with(|cell: &RefCell<BidiLineScratch>| {
        let _hold: RefMut<'_, BidiLineScratch> = cell.borrow_mut();
        fill_visual_line_clusters("Hello مرحبا بالعالم World", style, &mut fallback_visual);
    });
    assert!(fallback_visual.len() >= 10);
    let has_rtl: bool = fallback_visual
        .iter()
        .any(|&(_, _, _, _, rtl, _): &(usize, usize, usize, usize, bool, f32)| rtl);
    let has_ltr: bool = fallback_visual
        .iter()
        .any(|&(_, _, _, _, rtl, _): &(usize, usize, usize, usize, bool, f32)| !rtl);
    assert!(has_rtl);
    assert!(has_ltr);
    let font: NativeSystemFont = NativeSystemFont::system();
    let style_variants: [TextStyle; 6] = [
        *TextStyle::default().set_font_size(16.0),
        *TextStyle::default()
            .set_font_size(16.0)
            .set_weight(FontWeight::Bold),
        *TextStyle::default().set_font_size(16.0).set_italic(true),
        *TextStyle::default()
            .set_font_size(16.0)
            .set_weight(FontWeight::Bold)
            .set_italic(true),
        *TextStyle::default()
            .set_font_size(16.0)
            .set_family(FontFamily::Monospace),
        *TextStyle::default()
            .set_font_size(16.0)
            .set_family(FontFamily::Monospace)
            .set_weight(FontWeight::Bold),
    ];
    for variant in style_variants {
        let ltr_run: ShapedGlyphRun = shape_native_line("Hello 123 中文 😀", variant, false);
        assert!(ltr_run.get_total_width() > 0.0);
        let rtl_run: ShapedGlyphRun = shape_native_line("مرحبا 123", variant, true);
        assert!(rtl_run.get_total_width() > 0.0);
        for ch in ['A', 'g', '中', '😀'] {
            let gk: GlyphKey = GlyphKey::from_text_style(ch, 16.0, variant);
            let _: Option<RasterizedGlyph> = font.rasterize(gk);
        }
        for cluster in ["fi", "中文", "👨‍👩‍👧"] {
            let _: Option<RasterizedGlyph> = font.rasterize_cluster(cluster, 16.0, variant);
        }
    }
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    atlas.begin_frame_fence(1);
    let table_idx: usize = atlas.ascii_table_index(140, false, FontFamily::Sans, false);
    let slot_a1: u32 = atlas.get_or_rasterize_ascii_slot_with(
        table_idx,
        b'A',
        (140, false, FontFamily::Sans, false),
        &font,
    );
    let key_b: GlyphKey = GlyphKey::from_text_style('B', 14.0, style);
    let key_cjk: GlyphKey = GlyphKey::from_text_style('中', 14.0, style);
    let slot_b1: u32 = atlas.get_or_rasterize_slot(key_b);
    let slot_cjk1: u32 = atlas.get_or_rasterize_slot(key_cjk);
    atlas.begin_frame_fence(2);
    let slot_a2: u32 = atlas.get_or_rasterize_ascii_slot_with(
        table_idx,
        b'A',
        (140, false, FontFamily::Sans, false),
        &font,
    );
    let slot_b2: u32 = atlas.get_or_rasterize_slot(key_b);
    let slot_cjk2: u32 = atlas.get_or_rasterize_slot(key_cjk);
    assert_eq!(slot_a1, slot_a2);
    assert_eq!(slot_b1, slot_b2);
    assert_eq!(slot_cjk1, slot_cjk2);
    let _: usize = atlas.complete_fence(1);
    atlas.set_memory_budget(4096);
    for idx in 0..48u32 {
        let cluster_text: String = format!("cl_{idx:02}_😀");
        let slot: u32 =
            atlas.get_or_rasterize_cluster_slot_with(cluster_text.as_str(), 18.0, style, &font);
        let glyph_ref: &RasterizedGlyph = atlas.glyph_by_slot(slot);
        assert!(glyph_ref.get_advance() > 0);
    }
    let _: usize = atlas.complete_fence(2);
}

#[test]
fn bidi_level_cache_hits_on_repeat_and_preserves_exact_runs() {
    clear_bidi_level_cache();
    let samples: [(&str, Option<bool>); 3] = [
        ("Hi שלום 123", None),
        ("مرحبا العالم 42", Some(true)),
        ("中文混排 שלום 测试", Some(false)),
    ];
    for (sample, base_rtl) in samples {
        let first: (bool, Vec<u8>, Vec<BidiVisualRun>) = compute_bidi_levels(sample, base_rtl);
        let (hits_1, misses_1): (u64, u64) = bidi_level_cache_stats();
        let second: (bool, Vec<u8>, Vec<BidiVisualRun>) = compute_bidi_levels(sample, base_rtl);
        let (hits_2, misses_2): (u64, u64) = bidi_level_cache_stats();
        assert_eq!(first, second);
        assert_eq!(hits_2, hits_1 + 1);
        assert_eq!(misses_2, misses_1);
    }
    let long_rtl: String = "שלום ".repeat(120);
    assert!(long_rtl.len() > BIDI_LEVEL_CACHE_MAX_BYTES);
    let (hits_before, misses_before): (u64, u64) = bidi_level_cache_stats();
    let long_res: (bool, Vec<u8>, Vec<BidiVisualRun>) =
        compute_bidi_levels(long_rtl.as_str(), None);
    let (hits_after, misses_after): (u64, u64) = bidi_level_cache_stats();
    assert!(long_res.0);
    assert_eq!(hits_after, hits_before);
    assert_eq!(misses_after, misses_before);
}

#[test]
fn kinsoku_line_end_rules_keep_opening_delimiters_with_following_glyph_across_all_paths() {
    for ch in [
        '（', '「', '『', '【', '《', '〈', '“', '‘', '〔', '［', '｛', '￥', '＄',
    ] {
        assert!(DeterministicTextMeasurer::is_kinsoku_line_end_forbidden(ch));
    }
    assert!(!DeterministicTextMeasurer::is_kinsoku_line_end_forbidden(
        '中'
    ));
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(14.0).set_overflow(TextOverflow::Wrap);
    let cjk_cases: [(&str, f32); 3] = [
        ("一二三「四五」", 62.0),
        ("一二「（三四）」", 62.0),
        ("一二三「 空格", 62.0),
    ];
    for (sample, max_w) in cjk_cases {
        let layout: TextLayoutResult = measurer.measure(sample, style, Some(max_w));
        let size: Size = measurer.measure_size(sample, style, Some(max_w));
        let mut visited: Vec<String> = Vec::new();
        let _: f32 = measurer.for_each_wrapped_line(sample, style, Some(max_w), |line: &str| {
            visited.push(line.to_string());
        });
        let mut spans: Vec<TextLineSpan> = Vec::new();
        let _: f32 = measurer.wrap_text_spans_into(sample, style, Some(max_w), &mut spans);
        assert_eq!(layout.get_lines().len(), visited.len());
        assert_eq!(spans.len(), visited.len());
        assert!((size.get_height() - layout.get_size().get_height()).abs() <= 0.5);
        if !sample.contains(' ') {
            for line in layout.get_lines().iter() {
                if let Some(last_ch) = line.get_text().chars().last() {
                    assert!(
                        !DeterministicTextMeasurer::is_kinsoku_line_end_forbidden(last_ch),
                        "opening delimiter '{last_ch}' stranded at line end in {:?}",
                        layout.get_lines()
                    );
                }
            }
        }
    }
    let bidi_cases: [(&str, f32); 3] = [
        ("שלום 一二「三四」", 96.0),
        ("שלום 一「（二三）」", 96.0),
        ("שלום 一二「 空格", 96.0),
    ];
    for (sample, max_w) in bidi_cases {
        let layout: TextLayoutResult = measurer.measure(sample, style, Some(max_w));
        let size: Size = measurer.measure_size(sample, style, Some(max_w));
        let mut visited_count: usize = 0;
        let _: f32 = measurer.for_each_wrapped_line(sample, style, Some(max_w), |_: &str| {
            visited_count += 1;
        });
        let mut spans: Vec<TextLineSpan> = Vec::new();
        let _: f32 = measurer.wrap_text_spans_into(sample, style, Some(max_w), &mut spans);
        assert_eq!(layout.get_lines().len(), visited_count);
        assert_eq!(spans.len(), visited_count);
        assert!((size.get_height() - layout.get_size().get_height()).abs() <= 0.5);
        if !sample.contains(' ') {
            for line in layout.get_lines().iter() {
                if let Some(last_ch) = line.get_text().chars().last() {
                    assert!(
                        !DeterministicTextMeasurer::is_kinsoku_line_end_forbidden(last_ch),
                        "BiDi opening delimiter '{last_ch}' stranded at line end in {:?}",
                        layout.get_lines()
                    );
                }
            }
        }
    }
}

#[test]
fn glyph_atlas_dpi_hysteresis_moves_entries_and_preserves_fence_deferral() {
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let style: TextStyle = *TextStyle::default().set_font_size(14.0);
    atlas.begin_frame_fence(10);
    let _: bool = atlas.invalidate_for_render_params(1.0, AntialiasingMode::AnalyticalSdf, 1);
    for ch in ['A', 'B', '中', '文'] {
        let key: GlyphKey = GlyphKey::from_text_style(ch, 14.0, style);
        let _: u32 = atlas.get_or_rasterize_slot(key);
    }
    let bytes_1x: usize = atlas.get_resident_bytes();
    assert!(bytes_1x > 0);
    assert!(atlas.invalidate_for_render_params(2.0, AntialiasingMode::AnalyticalSdf, 1));
    assert!(atlas.get_pending_reclaim_bytes() >= bytes_1x);
    let key_2x: GlyphKey = GlyphKey::from_text_style('Z', 28.0, style);
    let _: u32 = atlas.get_or_rasterize_slot(key_2x);
    assert!(atlas.invalidate_for_render_params(1.0, AntialiasingMode::AnalyticalSdf, 1));
    assert_eq!(atlas.get_dpi_hysteresis_restores(), 1);
    assert_eq!(atlas.get_resident_bytes(), bytes_1x);
    assert!(atlas.invalidate_for_render_params(1.0, AntialiasingMode::Msaa4x, 1));
    assert_eq!(atlas.get_resident_bytes(), 0);
    let _: usize = atlas.complete_fence(10);
    assert_eq!(atlas.get_pending_reclaim_bytes(), 0);
}

#[test]
fn round7_bidi_cjk_fast_path_and_expanded_kinsoku() {
    assert!(!BidiVisualRun::has_bidi_or_complex("Hello EUV 123"));
    assert!(!BidiVisualRun::has_bidi_or_complex("日本語と中文テキスト"));
    assert!(BidiVisualRun::has_bidi_or_complex("مرحبا بالعالم"));
    assert!(BidiVisualRun::has_bidi_or_complex("שלום"));
    let (cjk_rtl, cjk_runs): (bool, Vec<BidiVisualRun>) =
        BidiVisualRun::analyze_line("工作区浏览器测试", None);
    assert!(!cjk_rtl);
    assert_eq!(cjk_runs.len(), 1);
    assert!(!cjk_runs[0].get_is_rtl());
    assert_eq!(cjk_runs[0].get_char_end(), 8);
    let (ar_rtl, ar_runs): (bool, Vec<BidiVisualRun>) =
        BidiVisualRun::analyze_line("مرحبا EUV 2026", None);
    assert!(ar_rtl);
    assert!(ar_runs.len() >= 2);
    assert_eq!(BidiVisualRun::mirror_char('('), ')');
    assert_eq!(BidiVisualRun::mirror_char('A'), 'A');
    assert!(DeterministicTextMeasurer::is_kinsoku_line_start_forbidden(
        'っ'
    ));
    assert!(DeterministicTextMeasurer::is_kinsoku_line_start_forbidden(
        'ー'
    ));
    assert!(DeterministicTextMeasurer::is_kinsoku_line_start_forbidden(
        '］'
    ));
    assert!(DeterministicTextMeasurer::is_kinsoku_line_start_forbidden(
        '‼'
    ));
    assert!(DeterministicTextMeasurer::is_kinsoku_line_end_forbidden(
        '〝'
    ));
    assert!(DeterministicTextMeasurer::is_kinsoku_line_end_forbidden(
        '〖'
    ));
    assert!(DeterministicTextMeasurer::is_kinsoku_line_end_forbidden(
        '€'
    ));
    let style: TextStyle = *TextStyle::default().set_font_size(14.0);
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let wrapped: TextLayoutResult = measurer.measure(
        "テストのメッセージって素敵ですー〖重要〗確認します",
        style,
        Some(120.0),
    );
    assert!(wrapped.get_lines().len() >= 2);
    for line in wrapped.get_lines().iter().skip(1) {
        if let Some(first_ch) = line.get_text().chars().next() {
            assert!(!DeterministicTextMeasurer::is_kinsoku_line_start_forbidden(
                first_ch
            ));
        }
    }
}

#[test]
fn glyph_key_and_deterministic_rasterizer_separate_serif_sans_and_calibrated_advances() {
    let mut sans_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = sans_style.set_font_size(24.0).set_family(FontFamily::Sans);
    let mut serif_style: TextStyle = sans_style;
    let _: &mut TextStyle = serif_style.set_family(FontFamily::Serif);
    let mut mono_style: TextStyle = sans_style;
    let _: &mut TextStyle = mono_style.set_family(FontFamily::Monospace);
    let k_sans: GlyphKey = GlyphKey::from_text_style('H', 24.0, sans_style);
    let k_serif: GlyphKey = GlyphKey::from_text_style('H', 24.0, serif_style);
    let k_mono: GlyphKey = GlyphKey::from_text_style('H', 24.0, mono_style);
    assert_ne!(k_sans.pack_u64(), k_serif.pack_u64());
    assert_ne!(k_serif.pack_u64(), k_mono.pack_u64());
    assert_ne!(k_sans.pack_u64(), k_mono.pack_u64());
    assert_eq!(
        k_serif.with_physical_size(32.0).get_family(),
        FontFamily::Serif
    );
    let sig_sans: u32 = GlyphAtlas::pack_style_sig(240, false, FontFamily::Sans, false);
    let sig_serif: u32 = GlyphAtlas::pack_style_sig(240, false, FontFamily::Serif, false);
    let sig_mono: u32 = GlyphAtlas::pack_style_sig(240, false, FontFamily::Monospace, false);
    assert_ne!(sig_sans, sig_serif);
    assert_ne!(sig_serif, sig_mono);
    for ch in ['H', 'I', 'T'] {
        let g_sans: RasterizedGlyph =
            rasterize_glyph(GlyphKey::from_text_style(ch, 24.0, sans_style));
        let g_serif: RasterizedGlyph =
            rasterize_glyph(GlyphKey::from_text_style(ch, 24.0, serif_style));
        assert_ne!(
            g_sans.get_coverage(),
            g_serif.get_coverage(),
            "serif and sans deterministic glyph bitmaps must differ for '{ch}'"
        );
    }
    let css_sans: String = format_web_css_font(k_sans);
    let css_serif: String = format_web_css_font(k_serif);
    let css_mono: String = format_web_css_font(k_mono);
    assert!(css_sans.contains("sans-serif"));
    assert!(css_serif.contains("Georgia") && css_serif.contains("serif"));
    assert!(css_mono.contains("monospace"));
    let adv_a: f32 = measure_char_advance('a', sans_style);
    assert!((adv_a - 24.0 * ASCII_ADVANCE_LUT[b'a' as usize]).abs() < 0.01);
    let sys_font: NativeSystemFont = NativeSystemFont::system();
    let mut serif_bold: TextStyle = serif_style;
    let _: &mut TextStyle = serif_bold.set_weight(FontWeight::Bold).set_italic(true);
    let nat_serif_reg: RasterizedGlyph = sys_font
        .rasterize(GlyphKey::from_text_style('H', 24.0, serif_style))
        .expect("native serif regular must rasterize");
    let nat_serif_bi: RasterizedGlyph = sys_font
        .rasterize(GlyphKey::from_text_style('H', 24.0, serif_bold))
        .expect("native serif bold italic must rasterize");
    assert!(nat_serif_reg.get_width() > 0 && nat_serif_bi.get_width() > 0);
}
