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
    let gpu_batch: WebGlyphStripBatch = pack_glyph_strip_placements(&items, 256, 0);
    assert_eq!(gpu_batch.get_readbacks_performed(), 0);
    assert_eq!(gpu_batch.get_placements().len(), 96);
    assert!(gpu_batch.get_strip_width() <= 256);
    assert!(gpu_batch.get_strip_height() > 18);
    let sw_batch: WebGlyphStripBatch =
        pack_glyph_strip_placements(&items, WEB_GLYPH_STRIP_MAX_WIDTH, 1);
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
    let empty_batch: WebGlyphStripBatch = pack_glyph_strip_placements(&[], 256, 0);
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
