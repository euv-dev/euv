use super::*;

#[test]
fn viewport_metrics_lossless_matrix_preserves_exact_physical_pixels_and_aspect_ratio() {
    let viewports: [(f64, f64); 9] = [
        (320.0, 240.0),
        (1280.0, 720.0),
        (2560.0, 1440.0),
        (3840.0, 2160.0),
        (5120.0, 2880.0),
        (3840.0, 900.0),
        (5120.0, 1440.0),
        (600.0, 2400.0),
        (1440.0, 5120.0),
    ];
    let scales: [f32; 6] = [0.75, 1.0, 1.25, 1.5, 2.0, 3.0];
    for &(logical_w, logical_h) in viewports.iter() {
        let expected_aspect: f64 = logical_w / logical_h;
        for &dpr in scales.iter() {
            let metrics: ViewportMetrics = ViewportMetrics::from_logical(logical_w, logical_h, dpr);
            let expected_pw: u32 = (logical_w * f64::from(dpr)).round() as u32;
            let expected_ph: u32 = (logical_h * f64::from(dpr)).round() as u32;
            assert_eq!(metrics.get_physical_width(), expected_pw);
            assert_eq!(metrics.get_physical_height(), expected_ph);
            assert_eq!(metrics.get_scale_factor().to_bits(), dpr.to_bits());
            let phys_aspect: f64 =
                f64::from(metrics.get_physical_width()) / f64::from(metrics.get_physical_height());
            assert!((phys_aspect - expected_aspect).abs() < 0.01);
            let probe_x: f64 = logical_w * 0.37;
            let probe_y: f64 = logical_h * 0.63;
            let (px, py): (f64, f64) = metrics.logical_to_physical(probe_x, probe_y);
            let (rt_x, rt_y): (f64, f64) = metrics.physical_to_logical(px, py);
            assert!((rt_x - probe_x).abs() < 1.0e-6);
            assert!((rt_y - probe_y).abs() < 1.0e-6);
        }
    }
    let base: ViewportMetrics = ViewportMetrics::from_exact(1000.0, 600.0, 3000, 1800, 3.0);
    let one_phys_px: ViewportMetrics = ViewportMetrics::from_exact(1000.33, 600.0, 3001, 1800, 3.0);
    assert!(one_phys_px.has_changed(base));
    assert!(!base.has_changed(base));
    assert_eq!(clamp_viewport_scale(0.1), VIEWPORT_SCALE_MIN);
    assert_eq!(clamp_viewport_scale(0.75), 0.75);
    assert_eq!(clamp_viewport_scale(8.0), 8.0);
    assert_eq!(clamp_viewport_scale(32.0), VIEWPORT_SCALE_MAX);
}

#[test]
fn tiled_surface_plan_covers_100_percent_and_roundtrips_pointer_hits_under_4096_and_16mp_limits() {
    let limits: SurfaceTileLimit = SurfaceTileLimit::new(4096, 16_777_216);
    let cases: [(f64, f64, f32, bool); 9] = [
        (320.0, 240.0, 1.0, false),
        (1280.0, 720.0, 2.0, false),
        (2560.0, 1440.0, 2.0, true),
        (3840.0, 2160.0, 2.0, true),
        (5120.0, 2880.0, 3.0, true),
        (3840.0, 900.0, 2.0, true),
        (600.0, 2400.0, 3.0, true),
        (1440.0, 5120.0, 1.5, true),
        (2560.0, 1440.0, 1.25, false),
    ];
    for &(logical_w, logical_h, dpr, expect_tiled) in cases.iter() {
        let metrics: ViewportMetrics = ViewportMetrics::from_logical(logical_w, logical_h, dpr);
        let plan: TiledSurfacePlan = metrics.plan_tiled_surface(limits);
        assert_eq!(plan.get_tiled(), expect_tiled);
        assert!(plan.covers_entire_viewport());
        for tile in plan.get_tiles().iter() {
            assert!(tile.get_physical_width() <= 4096);
            assert!(tile.get_physical_height() <= 4096);
            let tile_area: u64 = u64::from(tile.get_physical_width())
                .saturating_mul(u64::from(tile.get_physical_height()));
            assert!(tile_area <= 16_777_216);
        }
        let probes: [(f64, f64); 6] = [
            (0.0, 0.0),
            (logical_w * 0.25, logical_h * 0.25),
            (logical_w * 0.5, logical_h * 0.5),
            (logical_w * 0.75, logical_h * 0.75),
            (logical_w - 0.5, logical_h - 0.5),
            (logical_w, logical_h),
        ];
        for &(lx, ly) in probes.iter() {
            let hit: TileHitResult = plan.hit_test_logical(lx, ly).unwrap();
            let (rt_x, rt_y): (f64, f64) = plan
                .tile_local_to_logical(
                    hit.get_tile_index(),
                    hit.get_local_physical_x(),
                    hit.get_local_physical_y(),
                )
                .unwrap();
            assert!((rt_x - lx).abs() < 1.0e-6);
            assert!((rt_y - ly).abs() < 1.0e-6);
        }
        assert!(plan.hit_test_logical(-1.0, 10.0).is_none());
        assert!(plan.hit_test_logical(logical_w + 1.0, 10.0).is_none());
    }
}

#[test]
fn glyph_atlas_multipage_bounds_lru_eviction_and_dpi_hysteresis_at_high_dpi() {
    let provider: NativeSystemFont = NativeSystemFont::deterministic();
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    atlas.set_memory_budget(32 * 1024 * 1024);
    assert!(!atlas.invalidate_for_render_params(3.0, AntialiasingMode::AnalyticalSdf, 1));
    let key_14_3x: GlyphKey = GlyphKey::from_style('A', 14.0 * 3.0, FontWeight::Normal);
    let key_48_3x: GlyphKey = GlyphKey::from_style('A', 48.0 * 3.0, FontWeight::Normal);
    let key_120_3x: GlyphKey = GlyphKey::from_style('A', 120.0 * 3.0, FontWeight::Bold);
    let key_640_sdf: GlyphKey = GlyphKey::from_style('W', 640.0, FontWeight::Bold);
    assert_eq!(key_120_3x.get_size_tenths(), 3600);
    assert!(!key_120_3x.uses_analytic_sdf_fallback());
    assert!(key_640_sdf.uses_analytic_sdf_fallback());
    let g_14_h: u32 = atlas
        .get_or_rasterize_with(key_14_3x, &provider)
        .get_height();
    let g_48_h: u32 = atlas
        .get_or_rasterize_with(key_48_3x, &provider)
        .get_height();
    let g_120_h: u32 = atlas
        .get_or_rasterize_with(key_120_3x, &provider)
        .get_height();
    let g_640: RasterizedGlyph = atlas.get_or_rasterize_with(key_640_sdf, &provider).clone();
    assert!(g_48_h > g_14_h);
    assert!(g_120_h > g_48_h);
    assert!(g_120_h > 256);
    assert!(g_640.get_height() > 512);
    assert!(g_640.get_coverage().contains(&255));
    assert!(g_640.get_coverage().iter().any(|&a: &u8| a > 0 && a < 255));
    for ch in ['B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M'] {
        let key: GlyphKey = GlyphKey::from_style(ch, 120.0 * 3.0, FontWeight::Normal);
        let _: &RasterizedGlyph = atlas.get_or_rasterize_with(key, &provider);
    }
    let multipage: PackedMultiPageGlyphAtlas = atlas.pack_multipage_rgba_atlas(2048, 8);
    assert_eq!(multipage.get_page_dim_limit(), 2048);
    assert!(!multipage.get_pages().is_empty());
    for page in multipage.get_pages().iter() {
        assert!(page.get_width() <= 2048);
        assert!(page.get_height() <= 2048);
    }
    let constrained: PackedMultiPageGlyphAtlas = atlas.pack_multipage_rgba_atlas(512, 2);
    assert_eq!(constrained.get_page_dim_limit(), 512);
    assert!(constrained.get_pages().len() <= 2);
    assert!(constrained.get_evicted_pages() > 0);
    for page in constrained.get_pages().iter() {
        assert!(page.get_width() <= 512);
        assert!(page.get_height() <= 512);
    }
    let mut dpi_atlas: GlyphAtlas = GlyphAtlas::default();
    assert!(!dpi_atlas.invalidate_for_render_params(1.0, AntialiasingMode::AnalyticalSdf, 1));
    let k_1x: GlyphKey = GlyphKey::from_style('Z', 16.0, FontWeight::Normal);
    let _: &RasterizedGlyph = dpi_atlas.get_or_rasterize_with(k_1x, &provider);
    assert_eq!(dpi_atlas.len(), 1);
    assert!(dpi_atlas.invalidate_for_render_params(2.0, AntialiasingMode::AnalyticalSdf, 1));
    assert_eq!(dpi_atlas.len(), 0);
    assert!(dpi_atlas.lookup(k_1x).is_none());
    assert_eq!(dpi_atlas.recent_dpi_slot_count(), 1);
    let k_2x: GlyphKey = GlyphKey::from_style('Z', 32.0, FontWeight::Normal);
    let _: &RasterizedGlyph = dpi_atlas.get_or_rasterize_with(k_2x, &provider);
    assert!(dpi_atlas.invalidate_for_render_params(1.0, AntialiasingMode::AnalyticalSdf, 1));
    assert_eq!(dpi_atlas.get_dpi_hysteresis_restores(), 1);
    assert!(dpi_atlas.lookup(k_1x).is_some());
    assert!(dpi_atlas.lookup(k_2x).is_none());
    assert!(dpi_atlas.invalidate_for_render_params(1.0, AntialiasingMode::Msaa4x, 1));
    assert_eq!(dpi_atlas.recent_dpi_slot_count(), 0);
    assert_eq!(dpi_atlas.len(), 0);
}

#[test]
fn glyph_atlas_ascii_digit_prewarm_eviction_never_returns_out_of_bounds_slot() {
    let provider: NativeSystemFont = NativeSystemFont::deterministic();
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    atlas.set_memory_budget(8 * 1024);
    for ch in 'A'..='Z' {
        let key: GlyphKey = GlyphKey::from_style(ch, 64.0, FontWeight::Bold);
        let _: &RasterizedGlyph = atlas.get_or_rasterize_with(key, &provider);
    }
    let size_tenths: u16 = 640;
    let key_meta: (u16, bool, FontFamily, bool) = (size_tenths, true, FontFamily::Sans, false);
    let table_idx: usize = atlas.ascii_table_index(size_tenths, true, FontFamily::Sans, false);
    for digit in b'0'..=b'9' {
        let slot: u32 =
            atlas.get_or_rasterize_ascii_slot_with(table_idx, digit, key_meta, &provider);
        let glyph: &RasterizedGlyph = atlas.glyph_by_slot(slot);
        assert!(glyph.advance_px() > 0.0);
    }
    assert!(atlas.get_evictions() > 0);
}

#[test]
fn fluid_optical_renderer_and_platform_adapters_preserve_lossless_physical_scaling() {
    let fluid_cases: [(u32, u32); 6] = [
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (5120, 2880),
        (3840, 900),
        (600, 2400),
    ];
    for &(phys_w, phys_h) in fluid_cases.iter() {
        let (rw, rh): (u32, u32) = LiquidOpticalRenderer::resolve_render_dimensions(phys_w, phys_h);
        assert_eq!(rw, phys_w);
        assert_eq!(rh, phys_h);
        let (half_w, half_h): (u32, u32) =
            LiquidOpticalRenderer::resolve_render_dimensions_with_scale(phys_w, phys_h, 0.5);
        assert_eq!(half_w, (phys_w / 2).max(FLUID_RENDER_MIN_DIM));
        assert_eq!(half_h, (phys_h / 2).max(FLUID_RENDER_MIN_DIM));
    }
    let mut scene_4x: GyroLiquidGameScene = GyroLiquidGameScene::default();
    assert_eq!(scene_4x.resolution_scale(), FLUID_DEFAULT_RESOLUTION_SCALE);
    let mut dl_4x: DisplayList = DisplayList::default();
    dl_4x.reset(Size::new(200.0, 120.0), 4.0);
    let mut ctx_4x: GameRenderContext<'_> =
        GameRenderContext::new(Rect::new(0.0, 0.0, 200.0, 120.0), &mut dl_4x);
    scene_4x.render(1.0, &mut ctx_4x);
    assert_eq!(scene_4x.stats().get_render_width(), 800);
    assert_eq!(scene_4x.stats().get_render_height(), 480);
    scene_4x.set_resolution_scale(0.5);
    assert_eq!(scene_4x.resolution_scale(), 0.5);
    scene_4x.render(1.0, &mut ctx_4x);
    assert_eq!(scene_4x.stats().get_render_width(), 400);
    assert_eq!(scene_4x.stats().get_render_height(), 240);
    let mut harmony: HarmonyPlatform = HarmonyPlatform::for_device_type(HarmonyDeviceType::Pc2In1);
    let win_cfg: WindowConfig = WindowConfig::default();
    let harmony_ws: WindowState = harmony.create_window(&win_cfg).unwrap();
    let _: Vec<WindowEvent> =
        harmony.handle_lifecycle_hook(HarmonyLifecycleHook::OnConfigurationUpdate {
            theme: ThemeMode::Dark,
            locale: String::new(),
            density: 6.0,
            fold_state: None,
        });
    harmony.attach_xcomponent(1, 2, 5120, 2880);
    let updated_harmony: WindowState = harmony.window_state(harmony_ws.get_id()).unwrap();
    assert_eq!(updated_harmony.get_physical_width(), 5120);
    assert_eq!(updated_harmony.get_physical_height(), 2880);
    assert_eq!(updated_harmony.get_scale_factor(), 6.0);
    assert!((updated_harmony.get_logical_width() - (5120.0 / 6.0)).abs() < 0.01);
    let mut quickapp: QuickAppPlatform = QuickAppPlatform::default();
    let qa_ws: WindowState = quickapp.create_window(&win_cfg).unwrap();
    quickapp.handle_resize(3840, 2160, 6.0);
    let updated_qa: WindowState = quickapp.window_state(qa_ws.get_id()).unwrap();
    assert_eq!(updated_qa.get_physical_width(), 3840);
    assert_eq!(updated_qa.get_physical_height(), 2160);
    assert_eq!(updated_qa.get_scale_factor(), 6.0);
    let mut miniapp: MiniAppPlatform = MiniAppPlatform::default();
    let ma_ws: WindowState = miniapp.create_window(&win_cfg).unwrap();
    let _: Vec<WindowEvent> = miniapp.handle_lifecycle_hook(MiniAppLifecycleHook::OnResize {
        width: 1280,
        height: 720,
        pixel_ratio: 6.0,
    });
    let updated_ma: WindowState = miniapp.window_state(ma_ws.get_id()).unwrap();
    assert_eq!(updated_ma.get_scale_factor(), 6.0);
    assert_eq!(updated_ma.get_physical_width(), 7680);
    assert_eq!(updated_ma.get_physical_height(), 4320);
}
