use super::*;

#[test]
fn svg_lossless_vector_and_physical_dimensions_scale_without_2048_cap() {
    let doc: SvgDocument = SvgDocument::sample_svg();
    let cases: [(f32, f32, f32); 5] = [
        (320.0, 240.0, 1.0),
        (1280.0, 720.0, 2.0),
        (2560.0, 1440.0, 2.0),
        (3840.0, 900.0, 2.0),
        (600.0, 2400.0, 3.0),
    ];
    for &(width, height, dpr) in cases.iter() {
        let bounds: Rect = Rect::new(0.0, 0.0, width, height);
        let (pw, ph): (u32, u32) = resolve_svg_physical_dimensions(bounds, dpr);
        assert_eq!(pw, (f64::from(width) * f64::from(dpr)).ceil() as u32);
        assert_eq!(ph, (f64::from(height) * f64::from(dpr)).ceil() as u32);
        let mut dl: DisplayList = DisplayList::default();
        dl.reset(Size::new(width, height), dpr);
        let emitted: usize = paint_svg_document_lossless(&doc, bounds, &mut dl);
        assert!(emitted > 0);
        assert_eq!(dl.get_commands().len(), emitted);
        assert!(
            !dl.get_commands()
                .iter()
                .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::Image { .. }))
        );
    }
}

#[test]
fn brand_logo_vector_and_scaled_raster_preserve_full_dpi_resolution() {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(512.0, 512.0), 3.0);
    draw_euv_brand_logo(Rect::new(0.0, 0.0, 512.0, 512.0), &mut dl);
    assert!(dl.get_commands().len() >= 5);
    let scaled_144: ImageBuffer = euv_brand_logo_image_for_scale(48.0, 3.0);
    assert_eq!(scaled_144.get_width(), 144);
    assert_eq!(scaled_144.get_height(), 144);
    assert!(scaled_144.get_pixels().iter().any(|&b: &u8| b > 0));
    let scaled_384: ImageBuffer = euv_brand_logo_image_for_scale(128.0, 3.0);
    assert_eq!(scaled_384.get_width(), 384);
    assert_eq!(scaled_384.get_height(), 384);
}

#[test]
fn mermaid_component_propagates_live_scale_factor_across_dpi_transitions() {
    let tokens: ThemeTokens = ThemeTokens::default();
    let mut app_mut: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let _: NodeId = app_mut.mount(|| {
        view! {
            EuvMermaid {
                source: "graph TD\nA[Start] --> B[Lossless HiDPI]".to_string()
                tokens: tokens
            }
        }
    });
    app_mut.set_exact_physical_viewport(1280, 720, 1.0);
    let stats_1x: FrameStats = app_mut.step_frame().unwrap();
    app_mut.set_exact_physical_viewport(3840, 2160, 3.0);
    let stats_3x: FrameStats = app_mut.step_frame().unwrap();
    assert_ne!(stats_1x.get_frame_hash(), stats_3x.get_frame_hash());
    assert!(stats_3x.get_draw_commands() > 0);
}
