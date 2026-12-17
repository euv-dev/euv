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
