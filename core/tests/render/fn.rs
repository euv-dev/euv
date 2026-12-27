use super::*;

#[test]
fn rounded_rect_rasterizes_on_a_default_sized_thread_stack() {
    let handle: thread::JoinHandle<()> = thread::spawn(|| {
        let mut renderer: SoftwareRenderer =
            SoftwareRenderer::with_config(64, 40, RenderConfig::software());
        let mut display_list: DisplayList = DisplayList::default();
        display_list.reset(Size::new(64.0, 40.0), 1.0);
        display_list.push(DrawCommand::Clear(COLOR_WHITE));
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(8.0, 8.0, 48.0, 24.0),
            color: Color::rgb(37, 99, 235),
            radius: CornerRadius::all(6.0),
            border: Border::new(1.0, Color::rgb(15, 23, 42)),
        });
        let (_, shaded): (usize, usize) = renderer.render(&display_list, DamageRegion::full());
        assert!(shaded > 0);
        assert_eq!(renderer.get_framebuffer().get_width(), 64);
    });
    handle.join().unwrap();
}

#[test]
fn cross_platform_pixel_parity_across_all_seven_platforms_and_render_modes() {
    reset_reactive_runtime();
    let mut hashes: Vec<u64> = Vec::new();
    for platform in PlatformKind::all_targets().into_iter() {
        let backend: HeadlessPlatform =
            HeadlessPlatform::emulating(platform, 1.0, SafeAreaInsets::default());
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(240, 140).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let mut app: App = App::with_platform(config_spec, Box::new(backend)).unwrap();
        let _: NodeId = app.mount(|| {
            let mut ctx: Context = current_context();
            let root: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Number(240.0))
                    .height(Length::Number(140.0))
                    .padding(Edges::all(12.0))
                    .gap(8.0)
                    .background(Color::hex(0xF8FAFC)),
            );
            let card: NodeId = ctx.view(
                Style::default()
                    .column()
                    .padding(Edges::all(10.0))
                    .background(Color::hex(0xFFFFFF))
                    .border(1.0, Color::hex(0xCBD5E1))
                    .radius(8.0),
            );
            let label: NodeId = ctx.text(
                "Cross-Platform Parity".to_string(),
                Style::default()
                    .font_size(14.0)
                    .font_weight(FontWeight::Bold)
                    .color(Color::hex(0x0F172A)),
            );
            ctx.append(card, label);
            ctx.append(root, card);
            root
        });
        let sw_stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(sw_stats.get_active_mode(), RenderMode::Software);
        assert_ne!(sw_stats.get_frame_hash(), 0);
        app.set_render_mode(RenderMode::Hybrid);
        let hybrid_stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(hybrid_stats.get_active_mode(), RenderMode::Hybrid);
        assert_eq!(sw_stats.get_frame_hash(), hybrid_stats.get_frame_hash());
        hashes.push(sw_stats.get_frame_hash());
    }
    let expected: u64 = hashes[0];
    for hash in hashes.into_iter() {
        assert_eq!(hash, expected);
    }
}

#[test]
fn hardware_renderer_batches_primitives_and_selects_native_shaders() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let box_a: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(80.0))
            .height(Length::Number(40.0))
            .background(Color::hex(0x2563EB))
            .radius(6.0),
    );
    let box_b: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(80.0))
            .height(Length::Number(40.0))
            .gradient(LinearGradient::new(
                90.0,
                Color::hex(0x10B981),
                Color::hex(0x3B82F6),
            )),
    );
    tree.append_child(root, box_a);
    tree.append_child(root, box_b);
    let mut layout: LayoutEngine = LayoutEngine::default();
    let lstats: LayoutStats = layout.compute(&mut tree, Size::new(200.0, 120.0));
    let mut renderer: Renderer = Renderer::new(
        PlatformKind::MacOs,
        PlatformCapabilities::for_platform(PlatformKind::MacOs),
        200,
        120,
        RenderConfig::hardware(),
    );
    let stats: FrameStats = renderer
        .render_frame(
            &tree,
            Size::new(200.0, 120.0),
            1.0,
            COLOR_WHITE,
            lstats,
            DamageRegion::full(),
        )
        .unwrap();
    assert_eq!(stats.get_active_mode(), RenderMode::Hardware);
    assert_eq!(stats.get_active_backend(), GraphicsBackend::Metal);
    assert!(stats.get_draw_batches() >= 1);
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(
        renderer
            .hardware()
            .unwrap()
            .get_driver()
            .shader_source()
            .contains("metal_stdlib")
    );
}

#[test]
fn app_run_frames_steps_multiple_frames_and_exits_on_close_event() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(200, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        ctx.text("Multi-frame loop".to_string(), Style::default())
    });
    let stats: FrameStats = app.run_frames(Some(3)).unwrap();
    assert_eq!(stats.get_frame_index(), 3);
    assert_ne!(stats.get_frame_hash(), 0);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::CloseRequested(wid));
    assert!(!app.get_running());
    let closed_stats: FrameStats = app.run_frames(None).unwrap();
    assert_eq!(closed_stats.get_frame_index(), 0);
}

#[test]
fn native_system_font_and_unicode_cjk_atlas_packing_work() {
    let sys_font: NativeSystemFont = NativeSystemFont::system();
    let info: SystemFontInfo = sys_font.font_info();
    assert!(!info.get_family_name().is_empty());
    assert!(info.get_supports_unicode());
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let key_ascii: GlyphKey = GlyphKey::new('A', 180, false);
    let key_cjk_a: GlyphKey = GlyphKey::new('中', 180, false);
    let key_cjk_b: GlyphKey = GlyphKey::new('国', 180, false);
    let g_ascii: RasterizedGlyph = atlas.get_or_rasterize_with(key_ascii, &sys_font).clone();
    let g_cjk_a: RasterizedGlyph = atlas.get_or_rasterize_with(key_cjk_a, &sys_font).clone();
    let g_cjk_b: RasterizedGlyph = atlas.get_or_rasterize_with(key_cjk_b, &sys_font).clone();
    assert!(g_ascii.get_coverage().iter().any(|px: &u8| *px > 0));
    assert!(g_cjk_a.get_coverage().iter().any(|px: &u8| *px > 0));
    assert!(g_cjk_b.get_coverage().iter().any(|px: &u8| *px > 0));
    assert_ne!(g_cjk_a.get_coverage(), g_cjk_b.get_coverage());
    let packed: PackedGlyphAtlas = atlas.pack_rgba_atlas();
    assert_eq!(packed.get_regions().len(), 3);
    assert!(packed.get_pixels().iter().any(|px: &u8| *px > 0));
    assert!(is_wide_unicode('中'));
    assert!(!is_wide_unicode('A'));
}

#[test]
fn native_gpu_driver_probes_hardware_compiles_shaders_and_submits_batches() {
    let mut driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
    let info: GpuAdapterInfo = driver.get_adapter().clone();
    assert!(!info.get_device_name().is_empty());
    let quad: GpuQuadInstance = GpuQuadInstance {
        rect: [10.0, 10.0, 120.0, 48.0],
        clip: [0.0, 0.0, 800.0, 600.0],
        color: [0.2, 0.5, 0.95, 1.0],
        secondary_color: [0.1, 0.2, 0.4, 1.0],
        radii: [8.0, 8.0, 8.0, 8.0],
        stroke_or_blur: 1.0,
        angle_rad: 0.0,
        kind: 0,
        reserved: 0,
    };
    let mut batch: GpuBatch = GpuBatch::default();
    batch.set_scissor(Rect::new(0.0, 0.0, 800.0, 600.0));
    batch.set_instances(vec![quad]);
    let calls: usize = driver
        .submit_batches(800, 600, COLOR_WHITE, &[batch])
        .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(driver.get_submitted_frames(), 1);
    assert_eq!(driver.get_uploaded_instances(), 1);
    #[cfg(target_os = "macos")]
    {
        if info.get_hardware_verified() {
            assert!(info.get_shader_compiled());
        }
    }
}

#[cfg(target_os = "macos")]
struct NilDrawableLayerStub {
    class: *mut c_void,
    layer: *mut c_void,
}

#[cfg(target_os = "macos")]
unsafe extern "C" fn nil_drawable_stub_next_drawable(
    _this: *mut c_void,
    _selector: *mut c_void,
) -> *mut c_void {
    null_mut()
}

#[cfg(target_os = "macos")]
unsafe extern "C" fn nil_drawable_stub_set_object(
    _this: *mut c_void,
    _selector: *mut c_void,
    _value: *mut c_void,
) {
}

#[cfg(target_os = "macos")]
unsafe extern "C" fn nil_drawable_stub_set_usize(
    _this: *mut c_void,
    _selector: *mut c_void,
    _value: usize,
) {
}

#[cfg(target_os = "macos")]
unsafe extern "C" fn nil_drawable_stub_set_bool(
    _this: *mut c_void,
    _selector: *mut c_void,
    _value: i8,
) {
}

#[cfg(target_os = "macos")]
unsafe fn add_nil_drawable_stub_method(
    class: *mut c_void,
    name: &CStr,
    implementation: *const c_void,
    encoding: &CStr,
) -> bool {
    let selector: *mut c_void = unsafe { sel_registerName(name.as_ptr()) };
    unsafe {
        !selector.is_null()
            && class_addMethod(class, selector, implementation, encoding.as_ptr()) != 0
    }
}

#[cfg(target_os = "macos")]
impl NilDrawableLayerStub {
    fn new() -> Option<Self> {
        Self::with_name(c"EuvNilDrawableLayerStub")
    }

    fn with_name(name: &CStr) -> Option<Self> {
        unsafe {
            let superclass: *mut c_void = objc_getClass(c"NSObject".as_ptr());
            let class: *mut c_void = objc_allocateClassPair(superclass, name.as_ptr(), 0);
            if class.is_null() {
                return None;
            }
            let methods_added: bool = add_nil_drawable_stub_method(
                class,
                c"nextDrawable",
                nil_drawable_stub_next_drawable as *const c_void,
                c"@@:",
            ) && add_nil_drawable_stub_method(
                class,
                c"setDevice:",
                nil_drawable_stub_set_object as *const c_void,
                c"v@:@",
            ) && add_nil_drawable_stub_method(
                class,
                c"setPixelFormat:",
                nil_drawable_stub_set_usize as *const c_void,
                c"v@:Q",
            ) && add_nil_drawable_stub_method(
                class,
                c"setFramebufferOnly:",
                nil_drawable_stub_set_bool as *const c_void,
                c"v@:B",
            );
            if !methods_added {
                objc_disposeClassPair(class);
                return None;
            }
            objc_registerClassPair(class);
            let layer: *mut c_void = class_createInstance(class, 0);
            if layer.is_null() {
                objc_disposeClassPair(class);
                return None;
            }
            Some(Self { class, layer })
        }
    }

    fn layer_handle(&self) -> usize {
        self.layer as usize
    }
}

#[cfg(target_os = "macos")]
impl Drop for NilDrawableLayerStub {
    fn drop(&mut self) {
        unsafe {
            objc_release(self.layer);
            objc_disposeClassPair(self.class);
        }
    }
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn objc_getClass(name: *const i8) -> *mut c_void;
    fn sel_registerName(name: *const i8) -> *mut c_void;
    fn objc_allocateClassPair(
        superclass: *mut c_void,
        name: *const i8,
        extra_bytes: usize,
    ) -> *mut c_void;
    fn class_addMethod(
        class: *mut c_void,
        selector: *mut c_void,
        implementation: *const c_void,
        types: *const i8,
    ) -> i8;
    fn objc_registerClassPair(class: *mut c_void);
    fn class_createInstance(class: *mut c_void, extra_bytes: usize) -> *mut c_void;
    fn objc_disposeClassPair(class: *mut c_void);
    fn objc_release(object: *mut c_void);
}

#[cfg(target_os = "macos")]
#[test]
fn nil_metal_drawable_is_not_counted_as_presented_and_offscreen_submission_recovers() {
    let stub: NilDrawableLayerStub = NilDrawableLayerStub::new().unwrap();
    let mut driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
    driver.attach_metal_layer(stub.layer_handle());
    let mut batch: GpuBatch = GpuBatch::default();
    batch.set_scissor(Rect::new(0.0, 0.0, 16.0, 16.0));
    batch.set_instances(vec![GpuQuadInstance {
        rect: [0.0, 0.0, 16.0, 16.0],
        clip: [0.0, 0.0, 16.0, 16.0],
        color: [1.0, 0.0, 0.0, 1.0],
        secondary_color: [1.0, 0.0, 0.0, 1.0],
        radii: [0.0; 4],
        stroke_or_blur: 0.0,
        angle_rad: 0.0,
        kind: 0,
        reserved: 0,
    }]);
    for _ in 0..2 {
        let result: Result<usize, PlatformError> =
            driver.submit_batches(16, 16, COLOR_WHITE, slice::from_ref(&batch));
        assert!(
            matches!(result, Err(PlatformError::SurfaceError(_))),
            "{result:?}"
        );
        assert_eq!(driver.get_submitted_frames(), 0);
        assert_eq!(driver.get_uploaded_instances(), 0);
        assert_eq!(driver.get_last_submitted_batches(), 0);
        assert_eq!(driver.get_ring_cursor(), 0);
        assert_eq!(driver.get_last_presented_time_ns(), 0);
        assert_eq!(driver.get_last_gpu_exec_ns(), 0);
    }
    driver.attach_metal_layer(0);
    let offscreen_calls: usize = driver
        .submit_batches(16, 16, COLOR_WHITE, slice::from_ref(&batch))
        .unwrap();
    assert_eq!(offscreen_calls, 1);
    assert_eq!(driver.get_submitted_frames(), 1);
    assert_eq!(driver.get_uploaded_instances(), 1);
}

#[cfg(target_os = "macos")]
fn nil_drawable_display_list(iteration: usize) -> DisplayList {
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(16.0, 16.0), 1.0);
    display_list.push(DrawCommand::Clear(COLOR_WHITE));
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(iteration as f32, 0.0, 8.0, 8.0),
        color: Color::rgb(37, 99, 235),
        radius: CornerRadius::all(1.0),
        border: Border::default(),
    });
    display_list
}

#[cfg(target_os = "macos")]
fn assert_nil_drawable_staging_rollback(stub: &NilDrawableLayerStub, retained: bool) {
    let mut renderer: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        16,
        16,
        RenderConfig::hardware_direct(),
        false,
    );
    let mut display_list: DisplayList = nil_drawable_display_list(0);
    if retained {
        let submitted: (usize, usize) = renderer
            .render(&display_list, DamageRegion::full())
            .unwrap();
        assert_eq!(submitted.0, 1);
        assert_eq!(renderer.get_retained_batch_hits(), 0);
    }
    renderer
        .get_mut_driver()
        .attach_metal_layer(stub.layer_handle());
    let (unrelated_slot, unrelated_fence): (usize, u64) = match renderer
        .get_mut_resource_ring()
        .acquire_staging(4096, GpuUploadPriority::RequiredFrame)
    {
        GpuRingAcquireResult::Acquired {
            slot_index,
            fence_id,
            ..
        } => (slot_index, fence_id),
        _ => panic!("expected unrelated in-flight staging slot"),
    };
    let completed_before: u64 = renderer.get_resource_ring().get_completed_fence_id();
    let in_flight_before: usize = renderer.get_resource_ring().in_flight_slot_count();
    let deferred_before: u64 = renderer.get_resource_ring().get_deferred_frame_uploads();
    let submitted_before: u64 = renderer.get_driver().get_submitted_frames();
    let uploaded_before: u64 = renderer.get_driver().get_uploaded_instances();
    let last_fence_before: u64 = renderer.get_last_fence_id();
    let attempts: usize = GPU_RING_DEFAULT_SLOTS.saturating_mul(3);
    for iteration in 0..attempts {
        if !retained {
            display_list = nil_drawable_display_list(iteration);
        }
        let result: Result<(usize, usize), PlatformError> =
            renderer.render(&display_list, DamageRegion::full());
        assert!(
            matches!(&result, Err(PlatformError::SurfaceError(_))),
            "{result:?}"
        );
        let ring: &GpuResourceRing = renderer.get_resource_ring();
        assert_eq!(
            ring.in_flight_slot_count(),
            in_flight_before,
            "retained={retained}"
        );
        assert_eq!(ring.get_completed_fence_id(), completed_before);
        assert_eq!(ring.get_deferred_frame_uploads(), deferred_before);
        let unrelated: GpuStagingSlot = ring.get_slots()[unrelated_slot];
        assert!(unrelated.get_in_flight());
        assert_eq!(unrelated.get_fence_id(), unrelated_fence);
        assert_eq!(renderer.get_last_fence_id(), last_fence_before);
        assert_eq!(
            renderer.get_driver().get_submitted_frames(),
            submitted_before
        );
    }
    if retained {
        assert_eq!(
            renderer.get_retained_batch_hits(),
            attempts as u64,
            "retained={retained}"
        );
    }
    renderer.get_mut_driver().attach_metal_layer(0);
    let recovered: (usize, usize) = renderer
        .render(&display_list, DamageRegion::full())
        .unwrap();
    assert_eq!(recovered.0, 1);
    assert_eq!(
        renderer.get_driver().get_submitted_frames(),
        submitted_before + 1
    );
    assert_eq!(
        renderer.get_driver().get_uploaded_instances(),
        uploaded_before + 1
    );
    assert_eq!(
        renderer.get_resource_ring().get_deferred_frame_uploads(),
        deferred_before
    );
}

#[cfg(target_os = "macos")]
#[test]
fn nil_metal_drawable_failures_release_compiled_staging_slots() {
    let stub: NilDrawableLayerStub =
        NilDrawableLayerStub::with_name(c"EuvNilDrawableCompiledRendererStub").unwrap();
    assert_nil_drawable_staging_rollback(&stub, false);
}

#[cfg(target_os = "macos")]
#[test]
fn nil_metal_drawable_failures_release_retained_staging_slots() {
    let stub: NilDrawableLayerStub =
        NilDrawableLayerStub::with_name(c"EuvNilDrawableRetainedRendererStub").unwrap();
    assert_nil_drawable_staging_rollback(&stub, true);
}

#[test]
fn transparent_canvas_hover_skips_gray_box_and_hardware_has_readback_framebuffer() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(240, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(240.0))
                .height(Length::Number(120.0))
                .background(COLOR_WHITE),
        );
        let canvas_node: NodeId = ctx.canvas(
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(32.0))
                .cursor(CursorIcon::Pointer),
            |bounds: Rect, display_list: &mut DisplayList| {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(
                        bounds.get_x(),
                        bounds.get_y() + 14.0,
                        bounds.get_width(),
                        4.0,
                    ),
                    color: Color::hex(0x2563EB),
                    radius: CornerRadius::all(2.0),
                    border: Border::default(),
                });
            },
        );
        ctx.append(root, canvas_node);
        root
    });
    let before: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(40.0, 16.0),
    ));
    let after: FrameStats = app.step_frame().unwrap();
    assert_eq!(before.get_frame_hash(), after.get_frame_hash());
    let hw_renderer: Renderer = Renderer::new(
        PlatformKind::Windows,
        PlatformCapabilities::for_platform(PlatformKind::Windows),
        240,
        120,
        RenderConfig::default(),
    );
    assert!(hw_renderer.framebuffer().is_some());
    assert!(WGSL_UI_SHADER.contains("border_a"));
    assert!(MSL_UI_SHADER.contains("border_a"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("border_a"));
    assert!(HLSL_UI_SHADER.contains("border_a"));
    let cov_sdf: f32 = sdf_coverage(0.25, AntialiasingMode::AnalyticalSdf);
    let cov_msaa: f32 = sdf_coverage(0.25, AntialiasingMode::Msaa4x);
    let cov_ssaa: f32 = sdf_coverage(0.25, AntialiasingMode::Ssaa2x);
    assert!(cov_sdf > 0.0 && cov_msaa > 0.0 && cov_ssaa > 0.0);
    assert_ne!(cov_sdf.to_bits(), cov_ssaa.to_bits());
}

#[test]
fn lossless_multi_dpi_viewport_gaussian_shadow_and_supersampled_edges() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(411, 914).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(16.0))
                .background(Color::hex(0xF8FAFC)),
        );
        let card: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(220.0))
                .height(Length::Number(96.0))
                .background(Color::hex(0xFFFFFF))
                .border(1.0, Color::hex(0xE2E8F0))
                .radius(12.0)
                .shadow(Shadow::new(0.0, 6.0, 20.0, 0.0, Color::new(15, 23, 42, 32))),
        );
        ctx.append(root, card);
        root
    });
    let dpi_cases: [(u32, u32, f32); 5] = [
        (1080, 2400, 2.625),
        (1366, 768, 1.25),
        (1920, 1080, 1.5),
        (1179, 2556, 3.0),
        (800, 600, 1.0),
    ];
    for (phys_w, phys_h, scale) in dpi_cases.into_iter() {
        app.set_exact_physical_viewport(phys_w, phys_h, scale);
        let stats: FrameStats = app.step_frame().unwrap();
        assert_ne!(stats.get_frame_hash(), 0);
        let target_framebuffer: &Framebuffer = app.get_renderer().framebuffer().unwrap();
        assert_eq!(target_framebuffer.get_width(), phys_w);
        assert_eq!(target_framebuffer.get_height(), phys_h);
    }
    let f_neg: f32 = SoftwareRenderer::gaussian_shadow_falloff(-12.0, 4.0);
    let f_zero: f32 = SoftwareRenderer::gaussian_shadow_falloff(0.0, 4.0);
    let f_mid: f32 = SoftwareRenderer::gaussian_shadow_falloff(4.0, 4.0);
    let f_far: f32 = SoftwareRenderer::gaussian_shadow_falloff(12.0, 4.0);
    assert!(f_neg > 0.99);
    assert!((f_zero - 0.5).abs() < 0.01);
    assert!(f_mid > 0.10 && f_mid < 0.25);
    assert!(f_far < 0.01);
    assert!(f_neg > f_zero && f_zero > f_mid && f_mid > f_far);
    for sample_idx in -30_i32..=30_i32 {
        let dist: f32 = (sample_idx as f32) * 0.4;
        let exact: f32 = SoftwareRenderer::gaussian_shadow_falloff(dist, 4.0);
        let fast: f32 = fast_gaussian_shadow_falloff(dist, 0.25);
        assert!((exact - fast).abs() < 0.002);
    }
    let (oc_tl, ic_tl): (f32, f32) =
        rounded_box_supersampled_coverage(-18.5, -18.5, 24.0, 24.0, 8.0, 1.5);
    let (oc_br, ic_br): (f32, f32) =
        rounded_box_supersampled_coverage(18.5, 18.5, 24.0, 24.0, 8.0, 1.5);
    assert!((oc_tl - oc_br).abs() < 0.001);
    assert!((ic_tl - ic_br).abs() < 0.001);
    assert!(oc_tl >= ic_tl);
    let tri_cov: f32 = SoftwareRenderer::triangle_supersampled_coverage(
        50.5,
        10.5,
        Point::new(0.0, 10.0),
        Point::new(100.0, 11.0),
        Point::new(50.0, 30.0),
    );
    assert!(tri_cov > 0.0 && tri_cov < 1.0);
    let snapped: Rect = snap_physical_rect(Rect::new(10.0, 10.0, 100.0, 40.0), 2.625);
    assert_eq!(snapped.get_x(), 26.0);
    assert_eq!(snapped.right(), 289.0);
    assert!(WGSL_UI_SHADER.contains("gaussian_falloff"));
    assert!(MSL_UI_SHADER.contains("euv_gaussian_falloff"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("gaussian_falloff"));
    assert!(HLSL_UI_SHADER.contains("GaussianFalloff"));
}

#[test]
fn translucent_rounded_rect_has_uniform_interior_and_no_nested_hover_tint() {
    reset_reactive_runtime();
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(240, 120, RenderConfig::software());
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(240.0, 120.0), 1.0);
    display_list.push(DrawCommand::Clear(COLOR_WHITE));
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(20.0, 20.0, 200.0, 44.0),
        color: Color::rgba(113, 113, 122, 42),
        radius: CornerRadius::all(8.0),
        border: Border::default(),
    });
    let _: (usize, usize) = renderer.render(&display_list, DamageRegion::full());
    let read_px: fn(&Framebuffer, u32, u32) -> Color =
        |target_framebuffer: &Framebuffer, pos_x: u32, pos_y: u32| -> Color {
            let idx: usize = ((pos_y as usize) * (target_framebuffer.get_width() as usize)
                + (pos_x as usize))
                * 4;
            let point_val: &[u8] = target_framebuffer.get_pixels().as_slice();
            Color::new(
                point_val[idx],
                point_val[idx + 1],
                point_val[idx + 2],
                point_val[idx + 3],
            )
        };
    let frame_pixels: &Framebuffer = renderer.get_framebuffer();
    let px_top: Color = read_px(frame_pixels, 120, 23);
    let px_mid: Color = read_px(frame_pixels, 120, 42);
    let px_bot: Color = read_px(frame_pixels, 120, 60);
    assert_eq!(px_top.get_red(), px_mid.get_red());
    assert_eq!(px_top.get_green(), px_mid.get_green());
    assert_eq!(px_top.get_blue(), px_mid.get_blue());
    assert_eq!(px_bot.get_red(), px_mid.get_red());
    assert_eq!(px_bot.get_green(), px_mid.get_green());
    assert_eq!(px_bot.get_blue(), px_mid.get_blue());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut ids: (NodeId, NodeId, NodeId) =
        (NodeId::default(), NodeId::default(), NodeId::default());
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(COLOR_WHITE),
        );
        let scrim: NodeId = ctx.portal(
            Style::default()
                .position(Position::Fixed)
                .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgba(0, 0, 0, 120)),
        );
        ctx.on_click(scrim, |_: &Event| {});
        let outer: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(220.0))
                .height(Length::Number(120.0))
                .padding(Edges::all(16.0))
                .background(COLOR_WHITE),
        );
        ctx.on_click(outer, |_: &Event| {});
        let inner: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(40.0))
                .radius(6.0)
                .background(COLOR_TRANSPARENT),
        );
        ctx.on_click(inner, |_: &Event| {});
        ctx.append(outer, inner);
        ctx.append(scrim, outer);
        ctx.append(root, scrim);
        ids = (scrim, outer, inner);
        root
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let baseline_scrim: Color = read_px(app.get_renderer().framebuffer().unwrap(), 280, 100);
    let baseline_outer: Color = read_px(app.get_renderer().framebuffer().unwrap(), 200, 100);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(60.0, 32.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let hovered_scrim: Color = read_px(app.get_renderer().framebuffer().unwrap(), 280, 100);
    let hovered_outer: Color = read_px(app.get_renderer().framebuffer().unwrap(), 200, 100);
    let hovered_inner: Color = read_px(app.get_renderer().framebuffer().unwrap(), 60, 32);
    assert_eq!(baseline_scrim, hovered_scrim);
    assert_eq!(baseline_outer, hovered_outer);
    assert_ne!(hovered_inner, COLOR_WHITE);
    let _: (NodeId, NodeId, NodeId) = ids;
}

#[test]
fn portal_dismiss_wrapper_and_dialog_barrier_never_tint_backdrop_on_tab_hover() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 300).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(COLOR_WHITE),
        );
        let scrim: NodeId = ctx.portal(
            Style::default()
                .position(Position::Fixed)
                .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgba(0, 0, 0, 120)),
        );
        let dismiss_wrap: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .justify(JustifyContent::Center)
                .align(AlignItems::Center),
        );
        ctx.on_click(dismiss_wrap, |_: &Event| {});
        let dialog: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(220.0))
                .height(Length::Number(140.0))
                .padding(Edges::all(16.0))
                .background(COLOR_WHITE),
        );
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(dialog) {
                    let _: &mut SceneNode =
                        node.set_a11y(Some(A11yProps::new(A11yRole::Dialog, "Dialog".to_string())));
                }
            },
            (),
        );
        let tab: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(90.0))
                .height(Length::Number(32.0))
                .radius(6.0)
                .background(COLOR_WHITE),
        );
        ctx.on_click(tab, |_: &Event| {});
        ctx.append(dialog, tab);
        ctx.append(dismiss_wrap, dialog);
        ctx.append(scrim, dismiss_wrap);
        ctx.append(root, scrim);
        root
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let baseline: Color = app
        .get_renderer()
        .framebuffer()
        .unwrap()
        .get_pixel(20, 20)
        .unwrap();
    for (hx, hy) in [
        (200.0, 200.0),
        (140.0, 110.0),
        (20.0, 150.0),
        (140.0, 110.0),
    ] {
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(hx, hy)));
        let _: FrameStats = app.step_frame().unwrap();
        let after: Color = app
            .get_renderer()
            .framebuffer()
            .unwrap()
            .get_pixel(20, 20)
            .unwrap();
        assert_eq!(after, baseline);
    }
}

#[test]
fn touch_scroll_thumb_lift_reversal_never_flings_backward() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut scroll_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let node_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .gap(8.0)
                .background(COLOR_WHITE),
        );
        for _ in 0..40 {
            let item: NodeId = ctx.view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(56.0))
                    .background(Color::hex(0xF1F5F9)),
            );
            ctx.append(node_id, item);
        }
        scroll_id = node_id;
        node_id
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 180.0, 500.0),
    ));
    let mut pos_y: f32 = 500.0;
    for _ in 0..8 {
        pos_y -= 28.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(1, 180.0, pos_y),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 180.0, pos_y + 3.5),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 180.0, pos_y + 3.5),
    ));
    assert!(app.get_scroll_velocity().get_y() > 0.0);
    let before_inertia: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|scene_node: &SceneNode| {
                    scene_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(0.0)
        },
        0.0,
    );
    let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
    let after_inertia: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|target_node: &SceneNode| {
                    target_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(after_inertia > before_inertia);
}

#[test]
fn keyboard_tab_cycling_and_enter_activation_drive_focus_and_scroll() {
    reset_reactive_runtime();
    let clicks_a: Signal<u32> = Signal::new(0);
    let clicks_b: Signal<u32> = Signal::new(0);
    let mut scroll_id: NodeId = NodeId::default();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let node_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .gap(8.0)
                .background(COLOR_WHITE),
        );
        let btn_a: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(36.0))
                .cursor(CursorIcon::Pointer),
        );
        ctx.on_click(btn_a, move |_: &Event| {
            let _: bool = clicks_a.set(clicks_a.get_untracked() + 1);
        });
        let btn_b: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(36.0))
                .cursor(CursorIcon::Pointer),
        );
        ctx.on_click(btn_b, move |_: &Event| {
            let _: bool = clicks_b.set(clicks_b.get_untracked() + 1);
        });
        ctx.append(node_id, btn_a);
        ctx.append(node_id, btn_b);
        for _ in 0..20 {
            let filler: NodeId = ctx.view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(48.0)),
            );
            ctx.append(node_id, filler);
        }
        scroll_id = node_id;
        node_id
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Tab, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Tab, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::PageDown, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(clicks_a.get_untracked(), 1);
    assert_eq!(clicks_b.get_untracked(), 1);
    let scrolled_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|scene_node: &SceneNode| {
                    scene_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(scrolled_y > 0.0);
}

#[test]
fn layout_single_pass_and_translation_cache_skip_clean_sibling_subtrees() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let page: NodeId = ctx.view(
        Style::default()
            .column()
            .width(Length::Number(960.0))
            .padding(Edges::all(12.0))
            .gap(8.0),
    );
    let mut target_leaf: NodeId = NodeId::default();
    for g_idx in 0..20usize {
        let grid: NodeId = ctx.view(
            Style::default()
                .grid(4)
                .width(Length::Percent(100.0))
                .gap(8.0),
        );
        for c_idx in 0..4usize {
            let card: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Percent(100.0))
                    .padding(Edges::all(8.0))
                    .gap(4.0),
            );
            let txt: NodeId = ctx.text(
                format!("Card {g_idx}-{c_idx}"),
                Style::default().font_size(13.0),
            );
            ctx.append(card, txt);
            ctx.append(grid, card);
            if g_idx == 10 && c_idx == 0 {
                target_leaf = txt;
            }
        }
        ctx.append(page, grid);
    }
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![page]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(960.0, 640.0);
    let init_stats: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, viewport),
        LayoutStats::default(),
    );
    assert!(init_stats.get_nodes_computed() < 400);
    let inc_stats: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| {
            tree.set_text(target_leaf, "Updated Leaf".to_string());
            engine.compute(tree, viewport)
        },
        LayoutStats::default(),
    );
    assert!(inc_stats.get_subtrees_skipped() >= 19);
    assert!(inc_stats.get_nodes_computed() <= 16);
}

#[test]
fn aspect_ratio_and_auto_height_centered_column_keep_children_visible_inside_bounds() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let page: NodeId = ctx.view(
        Style::default()
            .column()
            .width(Length::Number(360.0))
            .padding(Edges::all(16.0))
            .gap(12.0),
    );
    let auto_stage: NodeId = ctx.view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .padding(Edges::all(20.0))
            .justify(JustifyContent::Center)
            .align(AlignItems::Center)
            .overflow(Overflow::Hidden),
    );
    let stage_txt: NodeId = ctx.text("Slide 1".to_string(), Style::default().font_size(14.0));
    ctx.append(auto_stage, stage_txt);
    let aspect: NodeId = ctx.view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .aspect_ratio(16.0 / 9.0)
            .justify(JustifyContent::Center)
            .align(AlignItems::Center)
            .overflow(Overflow::Hidden),
    );
    let aspect_txt: NodeId = ctx.text("16:9 Ratio".to_string(), Style::default().font_size(14.0));
    ctx.append(aspect, aspect_txt);
    ctx.append(page, auto_stage);
    ctx.append(page, aspect);
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![page]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, Size::new(360.0, 900.0)),
        LayoutStats::default(),
    );
    let (sb, stb, ab, atb): (Rect, Rect, Rect, Rect) = scene.with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(auto_stage)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds(),
                tree.get_node(stage_txt)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds(),
                tree.get_node(aspect).unwrap().get_layout_box().get_bounds(),
                tree.get_node(aspect_txt)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds(),
            )
        },
        (
            Rect::default(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
        ),
    );
    assert!(stb.get_y() >= sb.get_y() && stb.bottom() <= sb.bottom() + 1.0);
    assert!(atb.get_y() >= ab.get_y() && atb.bottom() <= ab.bottom() + 1.0);
    assert!((ab.get_height() - ab.get_width() / (16.0 / 9.0)).abs() < 1.5);
}

#[test]
fn tap_jitter_and_right_edge_touch_cause_zero_scroll_drift_and_ime_focus_syncs() {
    reset_reactive_runtime();
    let clicks: Signal<u32> = Signal::new(0);
    let mut scroll_id: NodeId = NodeId::default();
    let mut btn_id: NodeId = NodeId::default();
    let mut inp_id: NodeId = NodeId::default();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let node_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(16.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        let target_node_id: NodeId = ctx.input(
            InputNodeState::new(
                String::new(),
                "Enter text...".to_string(),
                0,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(40.0)),
        );
        let element_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(44.0))
                .cursor(CursorIcon::Pointer)
                .background(Color::hex(0x2563EB)),
        );
        ctx.on_click(element_id, move |_: &Event| {
            let _: bool = clicks.set(clicks.get_untracked() + 1);
        });
        ctx.append(node_id, target_node_id);
        ctx.append(node_id, element_id);
        for _ in 0..25 {
            let row: NodeId = ctx.view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(56.0))
                    .background(Color::hex(0xF1F5F9)),
            );
            ctx.append(node_id, row);
        }
        scroll_id = node_id;
        btn_id = element_id;
        inp_id = target_node_id;
        node_id
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let btn_rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(btn_id)
                .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let bx: f32 = btn_rect.get_x() + btn_rect.get_width() * 0.5;
    let by: f32 = btn_rect.get_y() + btn_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, bx, by),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, bx + 3.0, by + 3.5),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, bx + 3.0, by + 3.5),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_after_tap: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|target_node: &SceneNode| {
                    target_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert_eq!(clicks.get_untracked(), 1);
    assert!(
        scroll_after_tap.abs() < 0.01,
        "tap with 7.2dp jitter must cause 0px drift, got {scroll_after_tap}"
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 355.0, 420.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 355.0, 420.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_after_edge_tap: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|node_entry: &SceneNode| {
                    node_entry.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!(
        scroll_after_edge_tap.abs() < 0.01,
        "right-edge touch tap must not teleport scroll offset, got {scroll_after_edge_tap}"
    );
    let inp_rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inp_id)
                .map(|item_count: &SceneNode| item_count.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let ix: f32 = inp_rect.get_x() + inp_rect.get_width() * 0.5;
    let iy: f32 = inp_rect.get_y() + inp_rect.get_height() * 0.5;
    assert!(!app.is_ime_active());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(3, ix, iy),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::touch(3, ix, iy)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(app.is_ime_active());
    app.dispatch_window_event(WindowEvent::TextInput(wid, "ok".to_string()));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(4, bx, by),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::touch(4, bx, by)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.is_ime_active());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(5, ix, iy),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::touch(5, ix, iy)));
    assert!(app.is_ime_active());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.is_ime_active());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(6, ix, iy),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::touch(6, ix, iy)));
    assert!(app.is_ime_active());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.is_ime_active());
}

#[test]
fn portal_base_scene_cache_matches_uncached_full_redraw_bit_identically() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut panel_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(16.0))
                .gap(12.0)
                .background(Color::hex(0xF8FAFC)),
        );
        for idx in 0..4usize {
            let card: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(72.0))
                    .padding(Edges::all(12.0))
                    .background(COLOR_WHITE)
                    .radius(12.0)
                    .shadow(Shadow::new(
                        0.0,
                        4.0,
                        12.0,
                        0.0,
                        Color::rgba(15, 23, 42, 32),
                    )),
            );
            let txt: NodeId = ctx.text(
                format!("Base Card #{idx}"),
                Style::default().font_size(14.0).color(Color::hex(0x0F172A)),
            );
            ctx.append(card, txt);
            ctx.append(root, card);
        }
        let scrim: NodeId = ctx.portal(
            Style::default()
                .position(Position::Fixed)
                .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .z_index(100)
                .background(Color::rgba(15, 23, 42, 110)),
        );
        let panel: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(220.0))
                .height(Length::Percent(100.0))
                .background(COLOR_WHITE)
                .shadow(Shadow::new(
                    4.0,
                    0.0,
                    16.0,
                    0.0,
                    Color::rgba(15, 23, 42, 45),
                )),
        );
        let ptxt: NodeId = ctx.text(
            "Drawer Panel".to_string(),
            Style::default().font_size(15.0).color(Color::hex(0x0F172A)),
        );
        ctx.append(panel, ptxt);
        ctx.append(scrim, panel);
        ctx.append(root, scrim);
        panel_id = panel;
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.start_transition(
                *NodeTransition::slide_fade(
                    panel_id,
                    Point::new(-220.0, 0.0),
                    Point::default(),
                    1.0,
                    1.0,
                    0.24,
                    false,
                )
                .set_easing(Easing::EaseOutQuint),
            );
        },
        (),
    );
    let cached_stats: FrameStats = app.step_game_frame(0.08).unwrap();
    let mut fresh_list: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(320.0, 480.0),
                1.0,
                COLOR_WHITE,
                &mut fresh_list,
            );
        },
        (),
    );
    let mut fresh_sw: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 480, RenderConfig::software());
    let _: (usize, usize) = fresh_sw.render(&fresh_list, DamageRegion::full());
    let fresh_hash: u64 = fresh_sw.get_framebuffer().fnv1a_hash();
    assert_eq!(
        cached_stats.get_frame_hash(),
        fresh_hash,
        "portal base-scene backdrop cache must remain 100% bit-identical to uncached rasterization"
    );
}

#[test]
fn focused_input_retap_reopens_ime_after_keyboard_dismissal_without_blurring() {
    reset_reactive_runtime();
    let mut inp_id: NodeId = NodeId::default();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let node_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(16.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        let target_node_id: NodeId = ctx.input(
            InputNodeState::new(
                "hello".to_string(),
                "Type here".to_string(),
                5,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(42.0)),
        );
        ctx.append(node_id, target_node_id);
        for _ in 0..20 {
            let filler: NodeId = ctx.view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(48.0)),
            );
            ctx.append(node_id, filler);
        }
        inp_id = target_node_id;
        node_id
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inp_id)
                .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let ix: f32 = rect.get_x() + rect.get_width() * 0.5;
    let iy: f32 = rect.get_y() + rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, ix, iy),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::touch(1, ix, iy)));
    assert!(app.is_ime_active());
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Disabled));
    assert!(!app.is_ime_active());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.is_ime_active());
    let still_focused: bool = app.get_scene().with_read(
        |tree: &SceneTree| tree.get_focus().focused_node() == Some(inp_id),
        false,
    );
    assert!(still_focused);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, ix, iy),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, ix, iy + 36.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, ix, iy + 36.0),
    ));
    assert!(!app.is_ime_active());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(3, ix, iy),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::touch(3, ix, iy)));
    assert!(app.is_ime_active());
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Disabled));
    assert!(!app.is_ime_active());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.is_ime_active());
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(ix, iy)));
    assert!(app.is_ime_active());
}

#[test]
fn rounded_overflow_hidden_clips_child_corners_inside_parent_border() {
    reset_reactive_runtime();
    let bg_blue: Color = Color::hex(0x0000FF);
    let border_dark: Color = Color::hex(0x111111);
    let child_red: Color = Color::hex(0xFF0000);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(200, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    config_spec.set_clear_color(bg_blue);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(200.0))
                .height(Length::Number(120.0))
                .padding(Edges::all(20.0))
                .background(bg_blue),
        );
        let card: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(160.0))
                .height(Length::Number(80.0))
                .background(COLOR_WHITE)
                .border(2.0, border_dark)
                .radius(20.0)
                .overflow(Overflow::Hidden),
        );
        let fill_child: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(child_red),
        );
        ctx.append(card, fill_child);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let mut display_list: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(200.0, 120.0),
                1.0,
                bg_blue,
                &mut display_list,
            );
        },
        (),
    );
    let has_rounded_clip: bool = display_list
        .get_commands()
        .iter()
        .any(|char_item: &DrawCommand| matches!(char_item, DrawCommand::PushRoundedClip { .. }));
    assert!(has_rounded_clip);
    let target_framebuffer: &Framebuffer = app.get_renderer().framebuffer().unwrap();
    let outer_corner: Color = target_framebuffer.get_pixel(21, 21).unwrap();
    assert_eq!(outer_corner, bg_blue);
    let inner_center: Color = target_framebuffer.get_pixel(100, 60).unwrap();
    assert_eq!(inner_center, child_red);
    let border_arc: Color = target_framebuffer.get_pixel(26, 26).unwrap();
    assert!(
        border_arc.get_red() < 80,
        "child fill must not bleed over parent rounded border arc: got {border_arc:?}"
    );
}

#[test]
fn native_display_refresh_rate_updates_context_and_telemetry_above_60hz() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    assert!(app.display_refresh_rate_hz() >= 60.0);
    app.update_display_refresh_rate_hz(180.0);
    assert_eq!(app.display_refresh_rate_hz(), 180.0);
    assert_eq!(
        app.get_context().get_display_refresh_rate().get_untracked(),
        180.0
    );
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 180.0);
    app.report_host_refresh_rate(144.0);
    assert_eq!(app.display_refresh_rate_hz(), 144.0);
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 144.0);
    app.set_fps_limit(Some(120));
    app.report_host_refresh_rate(180.0);
    assert_eq!(app.display_refresh_rate_hz(), 180.0);
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 120.0);
}

#[test]
fn fractional_scroll_keeps_card_height_and_text_offset_strictly_invariant_across_dpis() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let node_id: NodeId = ctx.scroll_view(
        Style::default()
            .column()
            .width(Length::Number(360.0))
            .height(Length::Number(420.0))
            .padding(Edges::all(13.0))
            .gap(11.0)
            .background(COLOR_WHITE),
    );
    let card_bg: Color = Color::hex(0xE2E8F0);
    let card_a: NodeId = ctx.view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .height(Length::Number(63.4))
            .padding(Edges::symmetric(9.3, 12.0))
            .background(card_bg)
            .border(1.0, Color::hex(0x94A3B8))
            .radius(10.0),
    );
    let title_a: NodeId = ctx.text(
        "Coherent Scroll Card".to_string(),
        Style::default().font_size(14.5).color(COLOR_BLACK),
    );
    ctx.append(card_a, title_a);
    ctx.append(node_id, card_a);
    for idx in 0..16u32 {
        let row: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(54.0))
                .background(Color::hex(0xF8FAFC)),
        );
        let target_node_id: NodeId = ctx.text(
            format!("Row #{idx}"),
            Style::default().font_size(13.0).color(COLOR_BLACK),
        );
        ctx.append(row, target_node_id);
        ctx.append(node_id, row);
    }
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![node_id]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(360.0, 420.0);
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, box_size),
        LayoutStats::default(),
    );
    let scales: [f32; 6] = [1.0, 1.25, 1.5, 2.0, 2.625, 3.0];
    let mut display_list: DisplayList = DisplayList::default();
    for scale in scales.into_iter() {
        let mut expected_card_h: Option<i32> = None;
        let mut expected_text_rel_y: Option<i32> = None;
        let mut prev_card_y: Option<i32> = None;
        for step in 0..40u32 {
            let sy: f32 = (step as f32) * 0.73;
            scene.with_write(
                |tree: &mut SceneTree| {
                    tree.set_scroll_offset(node_id, Point::new(0.0, sy));
                },
                (),
            );
            scene.with_read(
                |tree: &SceneTree| {
                    PaintPass::build(tree, box_size, scale, COLOR_WHITE, &mut display_list);
                },
                (),
            );
            let mut card_rect: Option<Rect> = None;
            let mut text_rect: Option<Rect> = None;
            for cmd in display_list.get_commands().iter() {
                match cmd {
                    DrawCommand::FillRoundedRect { rect, color, .. } if *color == card_bg => {
                        card_rect = Some(snap_physical_rect(*rect, scale));
                    }
                    DrawCommand::TextRun { rect, text, .. } if text == "Coherent Scroll Card" => {
                        text_rect = Some(*rect);
                    }
                    _ => {}
                }
            }
            let cr: Rect = card_rect.expect("expected card draw command");
            let rect_bounds: Rect = text_rect.expect("expected text draw command");
            let orig_text_b: Rect = scene.with_read(
                |tree: &SceneTree| {
                    tree.get_node(title_a)
                        .unwrap()
                        .get_layout_box()
                        .get_content_bounds()
                },
                Rect::default(),
            );
            assert!((rect_bounds.get_width() - orig_text_b.get_width()).abs() < 1e-4);
            assert!((rect_bounds.get_height() - orig_text_b.get_height()).abs() < 1e-4);
            let card_y: i32 = cr.get_y().round() as i32;
            let card_h: i32 = cr.get_height().round() as i32;
            let text_y: i32 = (rect_bounds.get_y() * scale).round() as i32;
            if let Some(exp_h) = expected_card_h {
                assert_eq!(
                    card_h, exp_h,
                    "card height shimmered at scale={scale} step={step}: {card_h} != {exp_h}"
                );
            } else {
                expected_card_h = Some(card_h);
            }
            let rel_y: i32 = text_y - card_y;
            if let Some(exp_rel) = expected_text_rel_y {
                assert_eq!(
                    rel_y, exp_rel,
                    "text drifted relative to card at scale={scale} step={step}: {rel_y} != {exp_rel}"
                );
            } else {
                expected_text_rel_y = Some(rel_y);
            }
            if let Some(py) = prev_card_y {
                assert!(
                    card_y <= py,
                    "card jumped backwards during downward scroll at scale={scale} step={step}: {card_y} > {py}"
                );
            }
            prev_card_y = Some(card_y);
        }
    }
}

#[test]
fn hierarchical_transform_propagates_to_children_and_hit_test_in_pixel_lockstep() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let panel_bg: Color = Color::hex(0x1E293B);
    let btn_bg: Color = Color::hex(0x2563EB);
    let panel: NodeId = ctx.view(
        Style::default()
            .column()
            .width(Length::Number(220.0))
            .height(Length::Number(140.0))
            .padding(Edges::all(16.0))
            .background(panel_bg),
    );
    let node_id: NodeId = ctx.view(
        Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(40.0))
            .background(btn_bg),
    );
    let btn_txt: NodeId = ctx.text(
        "Slide Action".to_string(),
        Style::default().font_size(14.0).color(COLOR_WHITE),
    );
    ctx.append(node_id, btn_txt);
    ctx.append(panel, node_id);
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![panel]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(600.0, 400.0);
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, box_size),
        LayoutStats::default(),
    );
    let scale: f32 = 2.0;
    let mut dl_base: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, scale, COLOR_WHITE, &mut dl_base);
        },
        (),
    );
    let extract_positions: &dyn Fn(&DisplayList) -> (i32, i32, i32) =
        &|display_list: &DisplayList| -> (i32, i32, i32) {
            let mut px: i32 = 0;
            let mut bx: i32 = 0;
            let mut tx: i32 = 0;
            for cmd in display_list.get_commands().iter() {
                match cmd {
                    DrawCommand::FillRoundedRect { rect, color, .. } if *color == panel_bg => {
                        px = snap_physical_rect(*rect, scale).get_x().round() as i32;
                    }
                    DrawCommand::FillRoundedRect { rect, color, .. } if *color == btn_bg => {
                        bx = snap_physical_rect(*rect, scale).get_x().round() as i32;
                    }
                    DrawCommand::TextRun { rect, text, .. } if text == "Slide Action" => {
                        tx = (rect.get_x() * scale).round() as i32;
                    }
                    _ => {}
                }
            }
            (px, bx, tx)
        };
    let (p0, b0, t0): (i32, i32, i32) = extract_positions(&dl_base);
    let shift_dp: f32 = 143.7;
    scene.with_write(
        |tree: &mut SceneTree| {
            if let Some(item_count) = tree.get_node_mut(panel) {
                let mut computed_style: Style = item_count.get_style();
                computed_style
                    .get_mut_paint()
                    .set_transform(Transform2D::new(shift_dp, 18.2, 1.0, 1.0, 0.0));
                item_count.set_style(computed_style);
            }
            tree.mark_dirty(panel, DIRTY_PAINT);
        },
        (),
    );
    let mut dl_shifted: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, scale, COLOR_WHITE, &mut dl_shifted);
        },
        (),
    );
    let (p1, b1, t1): (i32, i32, i32) = extract_positions(&dl_shifted);
    let expected_dx: i32 = (shift_dp * scale).round() as i32;
    assert_eq!(p1 - p0, expected_dx);
    assert_eq!(b1 - b0, expected_dx);
    assert_eq!(t1 - t0, expected_dx);
    let hit_shifted: Option<NodeId> = scene.with_read(
        |tree: &SceneTree| {
            let rect_bounds: Rect = tree.node_screen_bounds(node_id).unwrap();
            hit_test(
                tree,
                Point::new(
                    rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                    rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                ),
            )
        },
        None,
    );
    assert!(hit_shifted == Some(node_id) || hit_shifted == Some(btn_txt));
    let hit_old: Option<NodeId> = scene.with_read(
        |tree: &SceneTree| hit_test(tree, Point::new(40.0, 30.0)),
        None,
    );
    assert_ne!(hit_old, Some(node_id));
    assert_ne!(hit_old, Some(btn_txt));
}

#[test]
fn scroll_transitions_and_fixed_size_text_updates_trigger_zero_layout_recomputation() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let root_col: NodeId = ctx.view(
        Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(400.0))
            .background(COLOR_WHITE),
    );
    let fps_txt: NodeId = ctx.text(
        "60 FPS".to_string(),
        Style::default()
            .width(Length::Number(50.0))
            .height(Length::Number(14.0))
            .font_size(11.0),
    );
    let node_id: NodeId = ctx.scroll_view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .height(Length::Number(320.0)),
    );
    for _ in 0..20 {
        let item: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(48.0)),
        );
        ctx.append(node_id, item);
    }
    ctx.append(root_col, fps_txt);
    ctx.append(root_col, node_id);
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![root_col]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(400.0, 400.0);
    let init: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, box_size),
        LayoutStats::default(),
    );
    assert!(init.get_nodes_computed() > 0);
    scene.with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(node_id, Point::new(0.0, 84.5));
            tree.set_text(fps_txt, "180 FPS".to_string());
            tree.start_transition(NodeTransition::route_slide_enter(node_id, 160.0));
        },
        (),
    );
    for _ in 0..10 {
        let step_layout: LayoutStats = scene.with_write(
            |tree: &mut SceneTree| {
                let _: bool = tree.tick_transitions(1.0 / 120.0);
                engine.compute(tree, box_size)
            },
            LayoutStats::default(),
        );
        assert_eq!(step_layout.get_nodes_computed(), 0);
    }
}

#[test]
fn focused_empty_input_caret_precedes_placeholder_without_overlap_across_dpis() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let caret_color: Color = Color::hex(0xEF4444);
    let text_color: Color = Color::hex(0x0F172A);
    let mut inp_state: InputNodeState = InputNodeState::default();
    inp_state.set_placeholder("Search docs...".to_string());
    let input_id: NodeId = scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let id: NodeId = tree.create_node(
                NodeKind::Input(inp_state),
                Style::default()
                    .width(Length::Number(240.0))
                    .height(Length::Number(38.0))
                    .padding(Edges::symmetric(8.0, 12.0))
                    .background(COLOR_WHITE)
                    .color(text_color)
                    .font_size(14.0),
            );
            tree.append_child(root, id);
            id
        },
        NodeId::default(),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(320.0, 120.0);
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, box_size),
        LayoutStats::default(),
    );
    let content_rect: Rect = scene.with_read(
        |tree: &SceneTree| {
            tree.get_node(input_id)
                .unwrap()
                .get_layout_box()
                .get_content_bounds()
        },
        Rect::default(),
    );
    let mut dl_unfocused: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, 1.0, COLOR_WHITE, &mut dl_unfocused);
        },
        (),
    );
    let unfocused_caret: bool = dl_unfocused
        .get_commands()
        .iter()
        .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::TextCaret { .. }));
    assert!(!unfocused_caret);
    let unfocused_run_rect: Rect = dl_unfocused
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == "Search docs..." => Some(*rect),
            _ => None,
        })
        .expect("unfocused placeholder run");
    let expected_text_x_1x: f32 = content_rect.get_x() + INPUT_LEADING_CARET_CLEARANCE_PX.round();
    assert!(
        (unfocused_run_rect.get_x() - expected_text_x_1x).abs() < 0.01,
        "unfocused placeholder must reserve leading caret slot: actual={} expected={expected_text_x_1x}",
        unfocused_run_rect.get_x()
    );
    let scales: [f32; 3] = [1.0, 2.0, 3.0];
    let mut unfocused_rects: Vec<Rect> = Vec::with_capacity(scales.len());
    for scale in scales.into_iter() {
        let mut dl_u: DisplayList = DisplayList::default();
        scene.with_read(
            |tree: &SceneTree| {
                PaintPass::build(tree, box_size, scale, COLOR_WHITE, &mut dl_u);
            },
            (),
        );
        let rect_u: Rect = dl_u
            .get_commands()
            .iter()
            .find_map(|cmd: &DrawCommand| match cmd {
                DrawCommand::TextRun { rect, text, .. } if text == "Search docs..." => Some(*rect),
                _ => None,
            })
            .expect("unfocused placeholder run per scale");
        unfocused_rects.push(rect_u);
    }
    let _: Vec<(EventHandler, Event)> = scene.with_write(
        |tree: &mut SceneTree| {
            tree.set_caret_visible(true);
            tree.update_focus(Some(input_id))
        },
        Vec::new(),
    );
    for (scale_idx, scale) in scales.into_iter().enumerate() {
        let mut display_list: DisplayList = DisplayList::default();
        scene.with_read(
            |tree: &SceneTree| {
                PaintPass::build(tree, box_size, scale, COLOR_WHITE, &mut display_list);
            },
            (),
        );
        let mut caret_cmd: Option<(Rect, String)> = None;
        let mut run_rect_opt: Option<Rect> = None;
        for cmd in display_list.get_commands().iter() {
            match cmd {
                DrawCommand::TextCaret {
                    text_rect, text, ..
                } => {
                    caret_cmd = Some((*text_rect, text.clone()));
                }
                DrawCommand::TextRun { rect, text, .. } if text == "Search docs..." => {
                    run_rect_opt = Some(*rect);
                }
                _ => {}
            }
        }
        let (caret_text_rect, caret_text): (Rect, String) =
            caret_cmd.expect("focused empty input must emit TextCaret");
        let run_rect: Rect = run_rect_opt.expect("focused empty input must emit placeholder");
        let unfocused_rect: Rect = unfocused_rects[scale_idx];
        assert!(
            (run_rect.get_x() - unfocused_rect.get_x()).abs() < 0.001
                && (run_rect.get_y() - unfocused_rect.get_y()).abs() < 0.001
                && (run_rect.get_width() - unfocused_rect.get_width()).abs() < 0.001
                && (run_rect.get_height() - unfocused_rect.get_height()).abs() < 0.001,
            "focusing input must not move placeholder at scale={scale}: unfocused={unfocused_rect:?} focused={run_rect:?}"
        );
        assert!(caret_text.is_empty());
        assert!((caret_text_rect.get_x() - content_rect.get_x()).abs() < 0.01);
        assert!(
            run_rect.get_x() >= caret_text_rect.get_x() + 2.0,
            "placeholder must clear caret at scale={scale}: run_x={} caret_x={}",
            run_rect.get_x(),
            caret_text_rect.get_x()
        );
        let mut color_dl: DisplayList = DisplayList::default();
        color_dl.set_viewport(box_size);
        color_dl.set_scale_factor(scale);
        color_dl.push(DrawCommand::Clear(COLOR_WHITE));
        for cmd in display_list.get_commands().iter() {
            match cmd {
                DrawCommand::TextCaret {
                    text_rect,
                    content_rect,
                    text,
                    style,
                    caret_height,
                    multiline,
                    ..
                } => {
                    color_dl.push(DrawCommand::TextCaret {
                        text_rect: *text_rect,
                        content_rect: *content_rect,
                        text: text.clone(),
                        style: *style,
                        caret_height: *caret_height,
                        color: caret_color,
                        multiline: *multiline,
                    });
                }
                other => {
                    color_dl.push(other.clone());
                }
            }
        }
        let pw: u32 = (box_size.get_width() * scale).round() as u32;
        let ph: u32 = (box_size.get_height() * scale).round() as u32;
        let mut stroke_width: SoftwareRenderer =
            SoftwareRenderer::with_config(pw, ph, RenderConfig::software());
        let _: (usize, usize) = stroke_width.render(&color_dl, DamageRegion::full());
        let target_framebuffer: &Framebuffer = stroke_width.get_framebuffer();
        let mut caret_min_x: u32 = u32::MAX;
        let mut caret_max_x: u32 = 0;
        let mut glyph_min_x: u32 = u32::MAX;
        for py in 0..ph {
            for px in 0..pw {
                let color_value: Color =
                    target_framebuffer.get_pixel(px, py).unwrap_or(COLOR_WHITE);
                if color_value.get_red() > 210
                    && color_value.get_green() < 120
                    && color_value.get_blue() < 120
                {
                    caret_min_x = caret_min_x.min(px);
                    caret_max_x = caret_max_x.max(px);
                } else if color_value != COLOR_WHITE
                    && color_value.get_red() < 235
                    && color_value.get_green() < 235
                    && color_value.get_blue() < 235
                {
                    glyph_min_x = glyph_min_x.min(px);
                }
            }
        }
        assert!(
            caret_min_x <= caret_max_x,
            "caret pixels missing at scale={scale}"
        );
        assert!(
            glyph_min_x < u32::MAX,
            "placeholder pixels missing at scale={scale}"
        );
        let expected_caret_x: u32 = (content_rect.get_x() * scale).round() as u32;
        assert!(
            caret_min_x.abs_diff(expected_caret_x) <= 1,
            "caret must sit at content_x at scale={scale}: caret_min_x={caret_min_x} expected={expected_caret_x}"
        );
        assert!(
            caret_max_x < glyph_min_x,
            "caret overlapped placeholder at scale={scale}: caret_max_x={caret_max_x} glyph_min_x={glyph_min_x}"
        );
    }
    scene.with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(input_id)
                && let NodeKind::Input(node_style) = node.get_mut_kind()
            {
                node_style.set_value("Hi".to_string());
            }
        },
        (),
    );
    let mut dl_non_empty: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, 2.0, COLOR_WHITE, &mut dl_non_empty);
        },
        (),
    );
    let mut val_run_x: Option<f32> = None;
    let mut val_caret_text: Option<String> = None;
    let mut val_caret_rect_x: Option<f32> = None;
    for cmd in dl_non_empty.get_commands().iter() {
        match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == "Hi" => {
                val_run_x = Some(rect.get_x());
            }
            DrawCommand::TextCaret {
                text_rect, text, ..
            } => {
                val_caret_text = Some(text.clone());
                val_caret_rect_x = Some(text_rect.get_x());
            }
            _ => {}
        }
    }
    let expected_text_x_2x: f32 =
        content_rect.get_x() + (INPUT_LEADING_CARET_CLEARANCE_PX * 2.0).round() * 0.5;
    assert!(
        (val_run_x.expect("value run") - expected_text_x_2x).abs() < 0.01,
        "typed value must align with placeholder origin at 2x"
    );
    assert!(
        (val_caret_rect_x.expect("value caret rect") - expected_text_x_2x).abs() < 0.01,
        "non-empty caret anchor must match text origin"
    );
    assert_eq!(val_caret_text.as_deref(), Some("Hi"));
    scene.with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(input_id)
                && let NodeKind::Input(node_style) = node.get_mut_kind()
            {
                node_style.set_caret(0);
            }
        },
        (),
    );
    let mut dl_caret_zero: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, 2.0, COLOR_WHITE, &mut dl_caret_zero);
        },
        (),
    );
    let mut zero_run_x: Option<f32> = None;
    let mut zero_caret_x: Option<f32> = None;
    let mut zero_caret_text: Option<String> = None;
    for cmd in dl_caret_zero.get_commands().iter() {
        match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == "Hi" => {
                zero_run_x = Some(rect.get_x());
            }
            DrawCommand::TextCaret {
                text_rect, text, ..
            } => {
                zero_caret_x = Some(text_rect.get_x());
                zero_caret_text = Some(text.clone());
            }
            _ => {}
        }
    }
    assert!(
        (zero_run_x.expect("caret-zero value run") - expected_text_x_2x).abs() < 0.01,
        "moving caret to index 0 must not shift value text"
    );
    assert!(
        (zero_caret_x.expect("caret-zero x") - content_rect.get_x()).abs() < 0.01,
        "caret at index 0 must sit in leading caret slot before glyph"
    );
    assert_eq!(zero_caret_text.as_deref(), Some(""));
}

#[test]
fn multiline_and_narrow_input_placeholder_stays_stationary_on_focus() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut multi_state: InputNodeState = InputNodeState::default();
    let _: &mut InputNodeState = multi_state
        .set_placeholder("Write a note...".to_string())
        .set_multiline(true);
    let mut narrow_state: InputNodeState = InputNodeState::default();
    let _: &mut InputNodeState = narrow_state.set_placeholder("X".to_string());
    let (multi_id, narrow_id): (NodeId, NodeId) = scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let mid: NodeId = tree.create_node(
                NodeKind::Input(multi_state),
                Style::default()
                    .width(Length::Number(220.0))
                    .height(Length::Number(88.0))
                    .padding(Edges::symmetric(8.0, 12.0))
                    .background(COLOR_WHITE)
                    .color(COLOR_BLACK)
                    .font_size(14.0),
            );
            let nid: NodeId = tree.create_node(
                NodeKind::Input(narrow_state),
                Style::default()
                    .width(Length::Number(6.0))
                    .height(Length::Number(24.0))
                    .background(COLOR_WHITE)
                    .color(COLOR_BLACK)
                    .font_size(12.0),
            );
            tree.append_child(root, mid);
            tree.append_child(root, nid);
            (mid, nid)
        },
        (NodeId::default(), NodeId::default()),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(320.0, 200.0);
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, box_size),
        LayoutStats::default(),
    );
    let (multi_content, narrow_content): (Rect, Rect) = scene.with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(multi_id)
                    .unwrap()
                    .get_layout_box()
                    .get_content_bounds(),
                tree.get_node(narrow_id)
                    .unwrap()
                    .get_layout_box()
                    .get_content_bounds(),
            )
        },
        (Rect::default(), Rect::default()),
    );
    let mut dl_unfocused: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, 2.0, COLOR_WHITE, &mut dl_unfocused);
        },
        (),
    );
    let multi_unfocused: Rect = dl_unfocused
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == "Write a note..." => Some(*rect),
            _ => None,
        })
        .expect("multiline unfocused placeholder");
    let narrow_unfocused: Rect = dl_unfocused
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == "X" => Some(*rect),
            _ => None,
        })
        .expect("narrow unfocused placeholder");
    assert!(
        (narrow_unfocused.get_x() - narrow_content.get_x()).abs() < 0.01,
        "ultra-narrow input must skip leading clearance to avoid starving text width"
    );
    let _: Vec<(EventHandler, Event)> = scene.with_write(
        |tree: &mut SceneTree| {
            tree.set_caret_visible(true);
            tree.update_focus(Some(multi_id))
        },
        Vec::new(),
    );
    let mut dl_focused: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, 2.0, COLOR_WHITE, &mut dl_focused);
        },
        (),
    );
    let multi_focused: Rect = dl_focused
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == "Write a note..." => Some(*rect),
            _ => None,
        })
        .expect("multiline focused placeholder");
    assert!(
        (multi_focused.get_x() - multi_unfocused.get_x()).abs() < 0.001
            && (multi_focused.get_y() - multi_unfocused.get_y()).abs() < 0.001
            && (multi_focused.get_width() - multi_unfocused.get_width()).abs() < 0.001,
        "focusing multiline input must not shift placeholder: unfocused={multi_unfocused:?} focused={multi_focused:?}"
    );
    scene.with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(multi_id)
                && let NodeKind::Input(state) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = state.set_value("Line 1\n".to_string());
                let _: &mut InputNodeState = state.set_caret(7);
            }
        },
        (),
    );
    let mut dl_newline: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, 2.0, COLOR_WHITE, &mut dl_newline);
        },
        (),
    );
    let newline_caret_rect: Rect = dl_newline
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextCaret {
                text_rect, text, ..
            } if text == "Line 1\n" => Some(*text_rect),
            _ => None,
        })
        .expect("multiline trailing-newline caret");
    assert!(
        (newline_caret_rect.get_x() - multi_content.get_x()).abs() < 0.01,
        "multiline caret at start of new line must anchor in leading caret slot"
    );
    assert!(
        (newline_caret_rect.get_width() - multi_focused.get_width()).abs() < 0.01,
        "multiline caret wrap width must match text run width"
    );
    let mut sw: SoftwareRenderer =
        SoftwareRenderer::with_config(640, 400, RenderConfig::software());
    let _: (usize, usize) = sw.render(&dl_newline, DamageRegion::full());
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let gpu_batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&dl_newline, Some(&mut atlas), None, 0);
    assert!(!gpu_batch.get_primitives().is_empty());
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Headless,
        640,
        400,
        RenderConfig::default(),
        false,
    );
    let _: (usize, usize) = hw.render(&dl_newline, DamageRegion::full()).unwrap();
    scene.with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(multi_id)
                && let NodeKind::Input(state) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = state.set_value("Line 1\nAB".to_string());
                let _: &mut InputNodeState = state.set_caret(9);
            }
        },
        (),
    );
    let mut dl_midline: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, 2.0, COLOR_WHITE, &mut dl_midline);
        },
        (),
    );
    let midline_caret_rect: Rect = dl_midline
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextCaret {
                text_rect, text, ..
            } if text == "Line 1\nAB" => Some(*text_rect),
            _ => None,
        })
        .expect("multiline mid-line caret");
    assert!(
        (midline_caret_rect.get_x() - multi_focused.get_x()).abs() < 0.01,
        "multiline mid-line caret must align with text origin"
    );
}

#[test]
fn input_pointer_hit_test_respects_leading_caret_clearance() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 220).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let (input_id, multi_id, narrow_id): (NodeId, NodeId, NodeId) = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let col: NodeId = tree.create_view(Style::default().column().gap(8.0));
            let mut st: InputNodeState = InputNodeState::text("Hello");
            let _: &mut InputNodeState = st.set_placeholder("Type...".to_string());
            let nid: NodeId = tree.create_input(
                st,
                Style::default()
                    .width(Length::Number(220.0))
                    .height(Length::Number(38.0))
                    .padding(Edges::symmetric(8.0, 12.0))
                    .font_size(14.0),
            );
            let mut mst: InputNodeState = InputNodeState::text("First\nSecond");
            let _: &mut InputNodeState = mst.set_multiline(true);
            let mid: NodeId = tree.create_input(
                mst,
                Style::default()
                    .width(Length::Number(220.0))
                    .height(Length::Number(72.0))
                    .padding(Edges::symmetric(8.0, 12.0))
                    .font_size(14.0),
            );
            let nst: InputNodeState = InputNodeState::text("A");
            let tid: NodeId = tree.create_input(
                nst,
                Style::default()
                    .width(Length::Number(6.0))
                    .height(Length::Number(24.0))
                    .font_size(12.0),
            );
            tree.append_child(col, nid);
            tree.append_child(col, mid);
            tree.append_child(col, tid);
            tree.replace_children(root, vec![col]);
            (nid, mid, tid)
        },
        (NodeId::default(), NodeId::default(), NodeId::default()),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (content_rect, multi_rect, narrow_rect): (Rect, Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(input_id)
                    .unwrap()
                    .get_layout_box()
                    .get_content_bounds(),
                tree.get_node(multi_id)
                    .unwrap()
                    .get_layout_box()
                    .get_content_bounds(),
                tree.get_node(narrow_id)
                    .unwrap()
                    .get_layout_box()
                    .get_content_bounds(),
            )
        },
        (Rect::default(), Rect::default(), Rect::default()),
    );
    let wid: WindowId = app.get_window_state().get_id();
    let no_mods: Modifiers = Modifiers::default();
    let mid_y: f32 = content_rect.get_y() + content_rect.get_height() * 0.5;
    let lead_click: Point = Point::new(content_rect.get_x() + 1.0, mid_y);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            lead_click,
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    let caret_start: usize = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(input_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(st)) => st.caret_char_index(),
            _ => usize::MAX,
        },
        usize::MAX,
    );
    assert_eq!(caret_start, 0);
    let end_click: Point = Point::new(content_rect.right() - 4.0, mid_y);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            end_click,
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    let caret_end: usize = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(input_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(st)) => st.caret_char_index(),
            _ => 0,
        },
        0,
    );
    assert_eq!(caret_end, 5);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(multi_rect.get_x() + 1.0, multi_rect.get_y() + 4.0),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    let multi_caret: usize = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(multi_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(st)) => st.caret_char_index(),
            _ => usize::MAX,
        },
        usize::MAX,
    );
    assert_eq!(multi_caret, 0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(
                narrow_rect.get_x() + 1.0,
                narrow_rect.get_y() + narrow_rect.get_height() * 0.5,
            ),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    let narrow_caret: usize = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(narrow_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(st)) => st.caret_char_index(),
            _ => usize::MAX,
        },
        usize::MAX,
    );
    assert!(narrow_caret <= 1);
}

#[test]
fn selectable_text_drag_double_triple_click_highlight_and_clipboard_copy() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 300).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let sel_tint: Color = Color::rgba(37, 99, 235, 96);
    let (locked_txt, sel_txt, opt_out_txt): (NodeId, NodeId, NodeId) = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let col: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .width(Length::Number(440.0))
                    .padding(Edges::all(16.0))
                    .gap(12.0),
            );
            let locked: NodeId = tree.create_text(
                "Locked label".to_string(),
                Style::default().font_size(14.0).color(COLOR_BLACK),
            );
            let sel_box: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .gap(8.0)
                    .selectable(true)
                    .selection_color(sel_tint),
            );
            let sel: NodeId = tree.create_text(
                "Hello Rust World".to_string(),
                Style::default().font_size(14.0).color(COLOR_BLACK),
            );
            let opt_out: NodeId = tree.create_text(
                "OptOut Label".to_string(),
                Style::default()
                    .font_size(14.0)
                    .color(COLOR_BLACK)
                    .selectable(false),
            );
            tree.append_child(sel_box, sel);
            tree.append_child(sel_box, opt_out);
            tree.append_child(col, locked);
            tree.append_child(col, sel_box);
            tree.replace_children(root, vec![col]);
            (locked, sel, opt_out)
        },
        (NodeId::default(), NodeId::default(), NodeId::default()),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (locked_ok, sel_ok, opt_out_ok): (bool, bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.is_node_selectable(locked_txt),
                tree.is_node_selectable(sel_txt),
                tree.is_node_selectable(opt_out_txt),
            )
        },
        (true, false, true),
    );
    assert!(!locked_ok);
    assert!(sel_ok);
    assert!(!opt_out_ok);
    let wid: WindowId = app.get_window_state().get_id();
    let locked_bounds: Rect = app.get_scene().node_screen_bounds(locked_txt).unwrap();
    let sel_bounds: Rect = app.get_scene().node_screen_bounds(sel_txt).unwrap();
    let opt_bounds: Rect = app.get_scene().node_screen_bounds(opt_out_txt).unwrap();
    let no_mods: Modifiers = Modifiers::default();
    let locked_y: f32 = locked_bounds.get_y() + locked_bounds.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(locked_bounds.get_x() + 2.0, locked_y),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(locked_bounds.right() - 2.0, locked_y),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(locked_bounds.right() - 2.0, locked_y),
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    assert_eq!(app.get_scene().get_selected_text(), None);
    let opt_y: f32 = opt_bounds.get_y() + opt_bounds.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(opt_bounds.get_x() + 2.0, opt_y),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(opt_bounds.right() - 2.0, opt_y),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(opt_bounds.right() - 2.0, opt_y),
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    assert_eq!(app.get_scene().get_selected_text(), None);
    let sel_y: f32 = sel_bounds.get_y() + sel_bounds.get_height() * 0.5;
    let mut ts14: TextStyle = TextStyle::default();
    ts14.set_font_size(14.0);
    let prefix_w: f32 = DeterministicTextMeasurer
        .measure("Hello Ru", ts14, None)
        .get_size()
        .get_width();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(sel_bounds.get_x() + 8.0, sel_y),
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    assert_eq!(app.get_last_cursor(), CursorIcon::Text);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(sel_bounds.get_x(), sel_y),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(sel_bounds.get_x() + prefix_w, sel_y),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(sel_bounds.get_x() + prefix_w, sel_y),
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    let dragged: String = app
        .get_scene()
        .get_selected_text()
        .expect("drag must select substring");
    assert!(!dragged.is_empty());
    assert!(dragged.len() < "Hello Rust World".len());
    assert!("Hello Rust World".starts_with(dragged.as_str()));
    let mut display_list: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(480.0, 300.0),
                1.0,
                COLOR_WHITE,
                &mut display_list,
            );
        },
        (),
    );
    let mut highlight_idx: Option<usize> = None;
    let mut text_run_idx: Option<usize> = None;
    for (idx, cmd) in display_list.get_commands().iter().enumerate() {
        match cmd {
            DrawCommand::FillRoundedRect { color, .. } if *color == sel_tint => {
                highlight_idx = Some(idx);
            }
            DrawCommand::TextRun { text, .. } if text == "Hello Rust World" => {
                text_run_idx = Some(idx);
            }
            _ => {}
        }
    }
    let h_idx: usize = highlight_idx.expect("selection highlight rect must be emitted");
    let t_idx: usize = text_run_idx.expect("selected TextRun must be emitted");
    assert!(h_idx < t_idx);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('c'),
            Modifiers::new(false, false, false, true),
            false,
        ),
    ));
    assert_eq!(app.read_clipboard().as_deref(), Some(dragged.as_str()));
    let rust_x: f32 = sel_bounds.get_x() + prefix_w;
    let rust_pt: Point = Point::new(rust_x, sel_y);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            rust_pt,
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            rust_pt,
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            rust_pt,
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            rust_pt,
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    assert_eq!(app.get_scene().get_selected_text().as_deref(), Some("Rust"));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('c'),
            Modifiers::new(false, true, false, false),
            false,
        ),
    ));
    assert_eq!(app.read_clipboard().as_deref(), Some("Rust"));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            rust_pt,
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            rust_pt,
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    assert_eq!(
        app.get_scene().get_selected_text().as_deref(),
        Some("Hello Rust World")
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, no_mods, false),
    ));
    assert_eq!(app.get_scene().get_selected_text(), None);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('a'),
            Modifiers::new(false, false, false, true),
            false,
        ),
    ));
    assert_eq!(
        app.get_scene().get_selected_text().as_deref(),
        Some("Hello Rust World")
    );
    assert_eq!(app.copy_selection().as_deref(), Some("Hello Rust World"));
    assert_eq!(app.read_clipboard().as_deref(), Some("Hello Rust World"));
}

#[test]
fn viewport_and_scroll_clip_culling_preserves_bit_exact_parity_and_emits_zero_offscreen_commands() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let root_col: NodeId = ctx.view(
        Style::default()
            .column()
            .width(Length::Number(360.0))
            .height(Length::Number(640.0))
            .background(Color::hex(0xF8FAFC)),
    );
    let scroll: NodeId = ctx.scroll_view(
        Style::default()
            .column()
            .width(Length::Number(360.0))
            .height(Length::Number(560.0))
            .padding(Edges::all(12.0))
            .gap(12.0),
    );
    for idx in 0..24usize {
        let is_bleed_shadow: bool = idx == 5;
        let is_transformed_up: bool = idx == 6;
        let mut card_style: Style = Style::default()
            .column()
            .width(Length::Percent(100.0))
            .height(Length::Number(100.0))
            .padding(Edges::all(12.0))
            .gap(6.0)
            .background(COLOR_WHITE)
            .border(1.0, Color::hex(0xCBD5E1))
            .radius(12.0)
            .overflow(Overflow::Hidden);
        if is_bleed_shadow {
            card_style = card_style.shadow(Shadow::new(
                0.0,
                -14.0,
                20.0,
                4.0,
                Color::rgba(15, 23, 42, 90),
            ));
        } else {
            card_style = card_style.shadow(Shadow::new(
                0.0,
                4.0,
                10.0,
                0.0,
                Color::rgba(15, 23, 42, 32),
            ));
        }
        if is_transformed_up {
            card_style
                .get_mut_paint()
                .set_transform(Transform2D::new(0.0, -180.0, 1.0, 1.0, 0.0));
        }
        let card: NodeId = ctx.view(card_style);
        let label_text: String = if idx >= 10 {
            format!("OFFSCREEN_CARD_{idx:02}")
        } else {
            format!("VISIBLE_CARD_{idx:02}")
        };
        let title: NodeId = ctx.text(
            label_text,
            Style::default().font_size(14.0).color(Color::hex(0x0F172A)),
        );
        ctx.append(card, title);
        if idx == 15 {
            let fixed_bar: NodeId = ctx.view(
                Style::default()
                    .row()
                    .position(Position::Fixed)
                    .inset(None, Some(0.0), Some(0.0), Some(0.0))
                    .width(Length::Number(360.0))
                    .height(Length::Number(52.0))
                    .padding(Edges::all(10.0))
                    .background(Color::hex(0x1E293B)),
            );
            let fixed_lbl: NodeId = ctx.text(
                "FIXED_ESCAPED".to_string(),
                Style::default().font_size(13.0).color(COLOR_WHITE),
            );
            ctx.append(fixed_bar, fixed_lbl);
            ctx.append(card, fixed_bar);
        }
        if idx == 18 {
            let portal_badge: NodeId = ctx.portal(
                Style::default()
                    .position(Position::Fixed)
                    .inset(Some(16.0), Some(16.0), None, None)
                    .width(Length::Number(120.0))
                    .height(Length::Number(32.0))
                    .padding(Edges::all(6.0))
                    .z_index(20)
                    .background(Color::hex(0x2563EB))
                    .radius(8.0),
            );
            let portal_lbl: NodeId = ctx.text(
                "PORTAL_ESCAPED".to_string(),
                Style::default().font_size(12.0).color(COLOR_WHITE),
            );
            ctx.append(portal_badge, portal_lbl);
            ctx.append(card, portal_badge);
        }
        ctx.append(scroll, card);
    }
    ctx.append(root_col, scroll);
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![root_col]);
        },
        (),
    );
    let box_size: Size = Size::new(360.0, 640.0);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| layout_engine.compute(tree, box_size),
        LayoutStats::default(),
    );
    for scale in [1.0_f32, 2.0_f32].into_iter() {
        let mut dl_culled: DisplayList = DisplayList::default();
        let mut dl_full: DisplayList = DisplayList::default();
        scene.with_read(
            |tree: &SceneTree| {
                PaintPass::build(tree, box_size, scale, Color::hex(0xF8FAFC), &mut dl_culled);
                PaintPass::build(
                    tree,
                    Size::new(360.0, 4800.0),
                    scale,
                    Color::hex(0xF8FAFC),
                    &mut dl_full,
                );
            },
            (),
        );
        let offscreen_cmds: usize = dl_culled
            .get_commands()
            .iter()
            .filter(|cmd: &&DrawCommand| {
                matches!(cmd, DrawCommand::TextRun { text, .. } if text.starts_with("OFFSCREEN_CARD_"))
            })
            .count();
        assert_eq!(offscreen_cmds, 0);
        let has_fixed_escaped: bool = dl_culled
            .get_commands()
            .iter()
            .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::TextRun { text, .. } if text == "FIXED_ESCAPED"));
        let has_portal_escaped: bool = dl_culled
            .get_commands()
            .iter()
            .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::TextRun { text, .. } if text == "PORTAL_ESCAPED"));
        let has_transformed_card: bool = dl_culled
            .get_commands()
            .iter()
            .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::TextRun { text, .. } if text == "VISIBLE_CARD_06"));
        let has_bleeding_shadow: bool = dl_culled.get_commands().iter().any(|cmd: &DrawCommand| {
            matches!(cmd, DrawCommand::BoxShadow { rect, shadow, .. } if rect.get_y() > 560.0 && shadow.get_offset_y() < -10.0)
        });
        assert!(has_fixed_escaped);
        assert!(has_portal_escaped);
        assert!(has_transformed_card);
        assert!(has_bleeding_shadow);
        dl_full.set_viewport(box_size);
        let pw: u32 = (box_size.get_width() * scale).round() as u32;
        let ph: u32 = (box_size.get_height() * scale).round() as u32;
        let mut sw_culled: SoftwareRenderer =
            SoftwareRenderer::with_config(pw, ph, RenderConfig::software());
        let mut sw_full: SoftwareRenderer =
            SoftwareRenderer::with_config(pw, ph, RenderConfig::software());
        let _: (usize, usize) = sw_culled.render(&dl_culled, DamageRegion::full());
        let _: (usize, usize) = sw_full.render(&dl_full, DamageRegion::full());
        assert_eq!(
            sw_culled.get_framebuffer().fnv1a_hash(),
            sw_full.get_framebuffer().fnv1a_hash()
        );
    }
    scene.with_write(
        |tree: &mut SceneTree| {
            if let Some(sc_node) = tree.get_node_mut(scroll) {
                let mut computed_style: Style = sc_node.get_style();
                computed_style
                    .get_mut_layout()
                    .set_overflow(Overflow::Visible);
                sc_node.set_style(computed_style);
            }
        },
        (),
    );
    let mut dl_vp_culled: DisplayList = DisplayList::default();
    let mut dl_vp_full: DisplayList = DisplayList::default();
    scene.with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, box_size, 1.0, Color::hex(0xF8FAFC), &mut dl_vp_culled);
            PaintPass::build(
                tree,
                Size::new(360.0, 4800.0),
                1.0,
                Color::hex(0xF8FAFC),
                &mut dl_vp_full,
            );
        },
        (),
    );
    assert!(dl_vp_culled.len() < dl_vp_full.len() / 2);
    dl_vp_full.set_viewport(box_size);
    let mut sw_vp_culled: SoftwareRenderer =
        SoftwareRenderer::with_config(360, 640, RenderConfig::software());
    let mut sw_vp_full: SoftwareRenderer =
        SoftwareRenderer::with_config(360, 640, RenderConfig::software());
    let _: (usize, usize) = sw_vp_culled.render(&dl_vp_culled, DamageRegion::full());
    let _: (usize, usize) = sw_vp_full.render(&dl_vp_full, DamageRegion::full());
    assert_eq!(
        sw_vp_culled.get_framebuffer().fnv1a_hash(),
        sw_vp_full.get_framebuffer().fnv1a_hash()
    );
}

#[test]
fn lazy_native_font_fallback_skips_cjk_on_cold_ascii_and_renders_cjk_on_demand() {
    let handle: thread::JoinHandle<()> = thread::spawn(|| {
        let font: NativeSystemFont = NativeSystemFont::system();
        let before: usize = NativeSystemFont::thread_fallback_font_loads();
        assert_eq!(before, 0);
        let mut atlas: GlyphAtlas = GlyphAtlas::default();
        let ascii_sample: &str =
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 .,:;-";
        for ch in ascii_sample.chars() {
            let key: GlyphKey = GlyphKey::new(ch, 160, false);
            let glyph: &RasterizedGlyph = atlas.get_or_rasterize_with(key, &font);
            if ch != ' ' {
                assert!(
                    glyph
                        .get_coverage()
                        .iter()
                        .any(|&first_val: &u8| first_val > 0)
                );
            }
        }
        let after_ascii: usize = NativeSystemFont::thread_fallback_font_loads();
        assert_eq!(after_ascii, before);
        let mut cjk_bitmaps: Vec<Vec<u8>> = Vec::new();
        for ch in ['中', '国', '启', '动'].into_iter() {
            let key: GlyphKey = GlyphKey::new(ch, 160, false);
            let glyph: &RasterizedGlyph = atlas.get_or_rasterize_with(key, &font);
            assert!(
                glyph
                    .get_coverage()
                    .iter()
                    .any(|&area_val: &u8| area_val > 0)
            );
            cjk_bitmaps.push(glyph.get_coverage().clone());
        }
        assert_ne!(cjk_bitmaps[0], cjk_bitmaps[1]);
        if font.font_info().get_backend() != FontRenderBackend::DeterministicBitmap {
            let after_cjk: usize = NativeSystemFont::thread_fallback_font_loads();
            #[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
            assert!(after_cjk > before);
            assert!(after_cjk <= before + 2);
            for ch in ['框', '架'].into_iter() {
                let key: GlyphKey = GlyphKey::new(ch, 160, false);
                let glyph: &RasterizedGlyph = atlas.get_or_rasterize_with(key, &font);
                assert!(
                    glyph
                        .get_coverage()
                        .iter()
                        .any(|&alpha_val_primary: &u8| alpha_val_primary > 0)
                );
            }
            assert_eq!(NativeSystemFont::thread_fallback_font_loads(), after_cjk);
        }
    });
    assert!(handle.join().is_ok());
}

#[test]
fn lazy_game_cold_start_constructors_allocate_on_first_active_step_and_render() {
    let mut particles: ParticleSystem = ParticleSystem::default();
    assert_eq!(particles.update(0.016), 0);
    assert!(particles.active_particle(0).is_none());
    particles.emit_burst(Point::new(10.0, 20.0), 12, ParticleEmitterConfig::default());
    assert_eq!(particles.get_active_count(), 12);
    assert!(particles.active_particle(0).is_some());
    assert_eq!(particles.update(0.016), 12);
    let mut physics: PhysicsWorld2D = PhysicsWorld2D::default();
    let mut world: GameWorld = GameWorld::default();
    let alpha_val: EntityId = world.spawn(EntityTag::Player, Point::new(0.0, 0.0));
    let blue_val: EntityId = world.spawn(EntityTag::Enemy, Point::new(6.0, 0.0));
    if let Some(ent) = world.get_entity_mut(alpha_val) {
        ent.set_body(Some(RigidBody2D::dynamic(1.0, 0.5, 0.0)));
        ent.set_collider(Some(Collider2D::circle(
            8.0,
            COLLISION_LAYER_PLAYER,
            COLLISION_LAYER_ENEMY,
            false,
        )));
    }
    if let Some(ent) = world.get_entity_mut(blue_val) {
        ent.set_body(Some(RigidBody2D::dynamic(1.0, 0.5, 0.0)));
        ent.set_collider(Some(Collider2D::circle(
            8.0,
            COLLISION_LAYER_ENEMY,
            COLLISION_LAYER_PLAYER,
            false,
        )));
    }
    let events: Vec<CollisionEvent> = physics.step(&mut world, 0.016);
    assert_eq!(events.len(), 1);
    let mut audio: AudioBus = AudioBus::default();
    assert!(audio.drain().is_empty());
    audio.play(SoundCue::Explosion, 0.8, 0.0, 1.0);
    assert_eq!(audio.drain().len(), 1);
    let empty_bvh: Bvh3D = Bvh3D::build(Vec::new());
    assert!(empty_bvh.get_nodes().is_empty());
    let mut renderer3d: Renderer3D = Renderer3D::default();
    let mut world3d: World3D = World3D::default();
    let low_q: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
    let img_low: ImageBuffer = renderer3d.render_world(&mut world3d, 240, 144, &low_q);
    assert_eq!(img_low.get_width(), 240);
    assert_eq!(img_low.get_height(), 144);
    let high_q: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let img_high: ImageBuffer = renderer3d.render_world(&mut world3d, 240, 144, &high_q);
    assert_eq!(img_high.get_width(), 240);
    assert_eq!(img_high.get_height(), 144);
}

#[test]
fn flex_wrap_row_distributes_flex_grow_per_wrapped_line_without_trailing_gap() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let wrap_row: NodeId = ctx.view(
        Style::default()
            .row()
            .wrap(FlexWrap::Wrap)
            .width(Length::Percent(100.0))
            .gap(8.0),
    );
    let mut buttons: Vec<NodeId> = Vec::new();
    for idx in 0..5usize {
        let node_id: NodeId = ctx.view(
            Style::default()
                .flex_grow(1.0)
                .min_width(Length::Number(110.0))
                .height(Length::Number(36.0))
                .background(COLOR_WHITE),
        );
        let target_node_id: NodeId = ctx.text(
            format!("Btn {idx}"),
            Style::default().font_size(13.0).color(COLOR_BLACK),
        );
        ctx.append(node_id, target_node_id);
        ctx.append(wrap_row, node_id);
        buttons.push(node_id);
    }
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![wrap_row]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, Size::new(360.0, 400.0)),
        LayoutStats::default(),
    );
    let bounds_narrow: Vec<Rect> = scene.with_read(
        |tree: &SceneTree| {
            buttons
                .iter()
                .map(|&id: &NodeId| tree.get_node(id).unwrap().get_layout_box().get_bounds())
                .collect()
        },
        Vec::new(),
    );
    assert!((bounds_narrow[0].get_y() - 0.0).abs() < 0.05);
    assert!((bounds_narrow[1].get_y() - 0.0).abs() < 0.05);
    assert!((bounds_narrow[2].get_y() - 0.0).abs() < 0.05);
    assert!((bounds_narrow[2].right() - 360.0).abs() < 0.1);
    assert!((bounds_narrow[3].get_y() - 44.0).abs() < 0.05);
    assert!((bounds_narrow[4].get_y() - 44.0).abs() < 0.05);
    assert!((bounds_narrow[4].right() - 360.0).abs() < 0.1);
    assert!((bounds_narrow[3].get_width() - 176.0).abs() < 0.1);
    assert!((bounds_narrow[4].get_width() - 176.0).abs() < 0.1);
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, Size::new(640.0, 400.0)),
        LayoutStats::default(),
    );
    let bounds_wide: Vec<Rect> = scene.with_read(
        |tree: &SceneTree| {
            buttons
                .iter()
                .map(|&id: &NodeId| tree.get_node(id).unwrap().get_layout_box().get_bounds())
                .collect()
        },
        Vec::new(),
    );
    for rect in bounds_wide.iter() {
        assert!((rect.get_y() - 0.0).abs() < 0.05);
    }
    assert!((bounds_wide[4].right() - 640.0).abs() < 0.1);
}

#[test]
fn gpu_direct_draw_skips_steady_state_cpu_rgba_mirror_and_supports_on_demand_readback() {
    reset_reactive_runtime();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let card: NodeId = ctx.view(
        Style::default()
            .width(Length::Number(180.0))
            .height(Length::Number(96.0))
            .radius(12.0)
            .background(Color::rgb(37, 99, 235))
            .shadow(Shadow::new(
                0.0,
                4.0,
                12.0,
                0.0,
                Color::rgba(15, 23, 42, 80),
            )),
    );
    let label: NodeId = ctx.text(
        "GPU Direct".to_string(),
        Style::default().font_size(14.0).color(COLOR_WHITE),
    );
    ctx.append(card, label);
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![card]);
        },
        (),
    );
    let mut layout: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(320.0, 200.0);
    let lstats: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| layout.compute(tree, box_size),
        LayoutStats::default(),
    );
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(PlatformKind::MacOs);
    let mut direct_renderer: Renderer = Renderer::new(
        PlatformKind::MacOs,
        caps,
        320,
        200,
        RenderConfig::hardware_direct(),
    );
    let mut sw_renderer: Renderer = Renderer::new(
        PlatformKind::MacOs,
        PlatformCapabilities::default(),
        320,
        200,
        RenderConfig::software(),
    );
    sw_renderer.set_compute_pixel_hash(true);
    assert!(direct_renderer.framebuffer().is_none());
    for _ in 0..8usize {
        let stats: FrameStats = scene
            .with_read(
                |tree: &SceneTree| {
                    direct_renderer.render_frame(
                        tree,
                        box_size,
                        1.0,
                        COLOR_WHITE,
                        lstats,
                        DamageRegion::full(),
                    )
                },
                Err(PlatformError::Unsupported("missing".to_string())),
            )
            .unwrap();
        assert!(stats.get_gpu_direct_draw());
        assert_eq!(stats.get_cpu_rgba_upload_bytes(), 0);
        assert_eq!(stats.get_submit_outcome(), FrameSubmitOutcome::Submitted);
    }
    assert_eq!(
        direct_renderer.hardware().unwrap().get_direct_gpu_frames(),
        8
    );
    assert_eq!(
        direct_renderer
            .hardware()
            .unwrap()
            .get_cpu_readback_frames(),
        0
    );
    let ring: &GpuResourceRing = direct_renderer.hardware().unwrap().get_resource_ring();
    assert!(ring.get_total_allocations() <= GPU_RING_DEFAULT_SLOTS as u64);
    assert!(ring.get_total_reuses() >= 5);
    let sw_stats: FrameStats = scene
        .with_read(
            |tree: &SceneTree| {
                sw_renderer.render_frame(
                    tree,
                    box_size,
                    1.0,
                    COLOR_WHITE,
                    lstats,
                    DamageRegion::full(),
                )
            },
            Err(PlatformError::Unsupported("missing".to_string())),
        )
        .unwrap();
    let ref_hash: u64 = direct_renderer
        .capture_reference_framebuffer(DamageRegion::full())
        .fnv1a_hash();
    assert_eq!(ref_hash, sw_stats.get_frame_hash());
    assert_eq!(
        direct_renderer
            .hardware()
            .unwrap()
            .get_cpu_readback_frames(),
        0
    );
}

#[test]
fn fallback_policy_never_degrades_visual_quality_and_prevents_cadence_oscillation() {
    let config_spec: RenderConfig = RenderConfig::hardware_direct();
    let baseline: RenderSemanticsContract =
        RenderSemanticsContract::from_render_config(config_spec, 2.0);
    let mut policy: FallbackPolicyEngine = FallbackPolicyEngine::with_display_hz(144.0, baseline);
    let warn_act: FallbackAction = policy.evaluate_trigger(
        FallbackTrigger::MemoryPressure(MemoryPressure::Warning),
        100,
    );
    assert!(matches!(
        warn_act,
        FallbackAction::TrimPrefetchAndColdCache { .. }
    ));
    assert!(!policy.get_prefetch_enabled());
    assert!(policy.verify_no_visual_degradation(&baseline));
    let mut step_down_hz: Option<f32> = None;
    for item_index in 0..u64::from(FALLBACK_DEFAULT_OVERRUN_STREAK) + 2 {
        let act: FallbackAction = policy.record_frame_duration_ms(12.0, 200 + item_index * 10);
        if let FallbackAction::AdjustPresentCadence { target_hz } = act {
            step_down_hz = Some(target_hz);
        }
    }
    assert_eq!(step_down_hz, Some(120.0));
    assert_eq!(policy.get_active_cadence_hz(), 120.0);
    let blocked_during_dwell: FallbackAction =
        policy.evaluate_trigger(FallbackTrigger::SustainedFrameOverrun, 700);
    assert_eq!(blocked_during_dwell, FallbackAction::None);
    assert_eq!(policy.get_active_cadence_hz(), 120.0);
    let allowed_after_dwell: FallbackAction =
        policy.evaluate_trigger(FallbackTrigger::SustainedFrameOverrun, 4_500);
    assert_eq!(
        allowed_after_dwell,
        FallbackAction::AdjustPresentCadence { target_hz: 90.0 }
    );
    let mut recovered_hz: Option<f32> = None;
    for outer_index in 0..u64::from(FALLBACK_DEFAULT_RECOVERY_STREAK) + 5 {
        let act: FallbackAction = policy.record_frame_duration_ms(3.0, 8_000 + outer_index * 20);
        if let FallbackAction::AdjustPresentCadence { target_hz } = act {
            recovered_hz = Some(target_hz);
        }
    }
    assert_eq!(recovered_hz, Some(120.0));
    assert_eq!(
        policy.evaluate_trigger(
            FallbackTrigger::MissingGpuEffectPath { isolatable: true },
            10_000
        ),
        FallbackAction::RouteLayerToCpuReference
    );
    assert_eq!(
        policy.evaluate_trigger(
            FallbackTrigger::MissingGpuEffectPath { isolatable: false },
            10_100
        ),
        FallbackAction::SwitchToCpuReference {
            reason: FallbackCpuReason::UnisolatableEffectPath,
        }
    );
    assert!(policy.get_cpu_reference_forced());
    assert!(policy.verify_no_visual_degradation(&baseline));
}

#[test]
fn gpu_resource_ring_reuses_bounded_slots_handles_backpressure_and_defers_reclaim() {
    let mut ring: GpuResourceRing = GpuResourceRing::with_limits(3, 3 * 64 * 1024, 128 * 1024);
    let mut fences: Vec<u64> = Vec::new();
    for _ in 0..3usize {
        match ring.acquire_staging(4096, GpuUploadPriority::RequiredFrame) {
            GpuRingAcquireResult::Acquired {
                fence_id, reused, ..
            } => {
                assert!(!reused);
                fences.push(fence_id);
            }
            _ => panic!("expected staging slot"),
        }
    }
    assert_eq!(ring.in_flight_slot_count(), 3);
    assert_eq!(
        ring.acquire_staging(4096, GpuUploadPriority::OptionalPrefetch),
        GpuRingAcquireResult::DroppedPrefetchRingFull
    );
    assert_eq!(
        ring.acquire_staging(4096, GpuUploadPriority::RequiredFrame),
        GpuRingAcquireResult::DeferredFrameRingFull
    );
    let _: usize = ring.complete_fence(fences[0]);
    match ring.acquire_staging(4096, GpuUploadPriority::RequiredFrame) {
        GpuRingAcquireResult::Acquired { reused, .. } => assert!(reused),
        _ => panic!("expected reused slot after fence completion"),
    }
    assert_eq!(ring.get_total_reuses(), 1);
    ring.begin_tile_frame();
    let vis_key: GpuScrollTileKey = GpuScrollTileKey::new(1, 1, 0, 0, 2.0_f32.to_bits(), 11);
    let cold_key: GpuScrollTileKey = GpuScrollTileKey::new(1, 1, 0, 1, 2.0_f32.to_bits(), 22);
    let (_, hit0): (RenderResourceHandle, bool) =
        ring.acquire_scroll_tile(cold_key, 160, 160, 10, false);
    assert!(!hit0);
    let (_, hit1): (RenderResourceHandle, bool) =
        ring.acquire_scroll_tile(vis_key, 160, 160, 10, true);
    assert!(!hit1);
    assert_eq!(ring.get_tiles().len(), 1);
    assert_eq!(ring.get_tiles()[0].get_key(), vis_key);
    assert!(ring.get_pending_reclaim_bytes() > 0);
    let reclaimed: usize = ring.complete_fence(10);
    assert!(reclaimed >= 1);
    assert_eq!(ring.get_pending_reclaim_bytes(), 0);
}

#[test]
fn backdrop_blur_effect_damage_propagation_fallback_and_order_preserving_occlusion_culling() {
    reset_reactive_runtime();
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let bg_node: NodeId = tree.create_view(
        Style::default()
            .position(Position::Absolute)
            .inset(Some(20.0), None, None, Some(20.0))
            .width(Length::Number(120.0))
            .height(Length::Number(80.0))
            .background(Color::rgb(239, 68, 68)),
    );
    let blur_node: NodeId = tree.create_view(
        Style::default()
            .position(Position::Absolute)
            .inset(Some(40.0), None, None, Some(60.0))
            .width(Length::Number(120.0))
            .height(Length::Number(80.0))
            .radius(8.0)
            .background(Color::rgba(255, 255, 255, 64)),
    );
    let far_node: NodeId = tree.create_view(
        Style::default()
            .position(Position::Absolute)
            .inset(Some(20.0), None, None, Some(320.0))
            .width(Length::Number(60.0))
            .height(Length::Number(40.0))
            .background(Color::rgb(34, 197, 94)),
    );
    tree.append_children(root, &[bg_node, blur_node, far_node]);
    tree.set_backdrop_blur(blur_node, 12.0);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(420.0, 200.0);
    let lstats: LayoutStats = engine.compute(&mut tree, box_size);
    let _: DamageRegion = tree.collect_paint_damage(1.0);
    let _: bool = tree.mutate_style(bg_node, |computed_style: &mut Style| {
        let _: &mut PaintStyle = computed_style
            .get_mut_paint()
            .set_background(Some(Color::rgb(59, 130, 246)));
    });
    let mut dmg: DamageRegion = tree.collect_paint_damage(1.0);
    let added: usize = tree.propagate_effect_damage(&mut dmg, 1.0);
    assert_eq!(added, 1);
    let dmg_bounds: Rect = dmg.bounds_rect().unwrap();
    assert!(dmg_bounds.right() >= 180.0);
    assert!(dmg_bounds.bottom() >= 120.0);
    let _: bool = tree.mutate_style(far_node, |element_style: &mut Style| {
        let _: &mut PaintStyle = element_style
            .get_mut_paint()
            .set_background(Some(Color::rgb(16, 185, 129)));
    });
    let mut far_dmg: DamageRegion = tree.collect_paint_damage(1.0);
    assert_eq!(tree.propagate_effect_damage(&mut far_dmg, 1.0), 0);
    let mut hw_renderer: Renderer = Renderer::new(
        PlatformKind::MacOs,
        PlatformCapabilities::for_platform(PlatformKind::MacOs),
        420,
        200,
        RenderConfig::hardware_direct(),
    );
    let fallback_stats: FrameStats = hw_renderer
        .render_frame(
            &tree,
            box_size,
            1.0,
            COLOR_WHITE,
            lstats,
            DamageRegion::full(),
        )
        .unwrap();
    assert_eq!(fallback_stats.get_active_mode(), RenderMode::Hardware);
    assert!(fallback_stats.get_gpu_direct_draw());
    assert_eq!(hw_renderer.get_cpu_fallback_frames(), 0);
    assert!(
        hw_renderer
            .get_fallback_policy()
            .verify_no_visual_degradation(&hw_renderer.semantics_contract(1.0))
    );
    let mut multi: DamageRegion = DamageRegion::default();
    multi.add_rect(Rect::new(0.0, 0.0, 20.0, 20.0));
    multi.add_rect(Rect::new(300.0, 150.0, 20.0, 20.0));
    assert!(!multi.optimize_for_viewport(400, 200, 0.70));
    assert_eq!(multi.active_rect_count(), 2);
    let mut big: DamageRegion = DamageRegion::default();
    big.add_rect(Rect::new(0.0, 0.0, 360.0, 180.0));
    assert!(big.optimize_for_viewport(400, 200, 0.70));
    assert!(big.get_full_damage());
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(200.0, 200.0), 1.0);
    display_list.push(DrawCommand::Clear(COLOR_WHITE));
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(30.0, 30.0, 40.0, 40.0),
        color: Color::rgb(255, 0, 0),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(20.0, 20.0, 100.0, 100.0),
        color: Color::rgb(0, 128, 255),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(40.0, 40.0, 60.0, 60.0),
        color: Color::rgba(255, 255, 0, 128),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    let mut stroke_width: SoftwareRenderer =
        SoftwareRenderer::with_config(200, 200, RenderConfig::software());
    let _: (usize, usize) = stroke_width.render(&display_list, DamageRegion::full());
    assert!(stroke_width.get_culled_occluded_commands() >= 1);
    let blended: Color = stroke_width.get_framebuffer().get_pixel(50, 50).unwrap();
    assert!(blended.get_red() > 100 && blended.get_blue() > 100);
}

#[test]
fn split_text_shaping_cache_and_glyph_atlas_fence_deferred_reclamation() {
    let mut shaping: TextShapingCache = TextShapingCache::with_budget(8192);
    let style: TextStyle = *TextStyle::default().set_font_size(14.0);
    let key: TextShapingKey = TextShapingKey::from_text(
        "Hello independent shaping cache",
        style,
        "en-US",
        false,
        shaping.get_font_chain_revision(),
    );
    let _: &ShapedGlyphRun = shaping.get_or_shape(key, || (vec![8.0; 31], 248.0));
    let _: &ShapedGlyphRun = shaping.get_or_shape(key, || panic!("must hit shaping cache"));
    assert_eq!(shaping.get_shaping_hits(), 1);
    assert_eq!(shaping.get_shaping_misses(), 1);
    let lb_narrow: LineBreakKey = key.line_break_key(Some(100.0), style);
    let lb_wide: LineBreakKey = key.line_break_key(Some(300.0), style);
    let _: &TextLayoutResult = shaping.get_or_break_lines(lb_narrow, || {
        DeterministicTextMeasurer.measure("Hello independent shaping cache", style, Some(100.0))
    });
    let _: &TextLayoutResult = shaping.get_or_break_lines(lb_wide, || {
        DeterministicTextMeasurer.measure("Hello independent shaping cache", style, Some(300.0))
    });
    assert_eq!(shaping.get_line_break_misses(), 2);
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    atlas.begin_frame_fence(5);
    assert!(!atlas.invalidate_for_render_params(1.0, AntialiasingMode::AnalyticalSdf, 1));
    let _: &RasterizedGlyph =
        atlas.get_or_rasterize(GlyphKey::from_style('A', 14.0, FontWeight::default()));
    let _: &RasterizedGlyph =
        atlas.get_or_rasterize(GlyphKey::from_style('B', 14.0, FontWeight::default()));
    assert_eq!(atlas.len(), 2);
    assert!(atlas.invalidate_for_render_params(2.0, AntialiasingMode::AnalyticalSdf, 1));
    assert_eq!(atlas.len(), 0);
    assert!(atlas.get_pending_reclaim_bytes() > 0);
    assert_eq!(shaping.total_entries(), 3);
    assert_eq!(atlas.complete_fence(4), 0);
    assert!(atlas.get_pending_reclaim_bytes() > 0);
    assert_eq!(atlas.complete_fence(5), 2);
    assert_eq!(atlas.get_pending_reclaim_bytes(), 0);
    assert_eq!(atlas.get_reclaimed_entries(), 2);
    assert!(shaping.invalidate_font_chain(2));
    assert_eq!(shaping.total_entries(), 0);
}

#[test]
fn adaptive_stripe_scheduler_keeps_small_dirty_rects_serial() {
    let mut stroke_width: SoftwareRenderer =
        SoftwareRenderer::with_config(800, 600, RenderConfig::software());
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(800.0, 600.0), 1.0);
    display_list.push(DrawCommand::Clear(COLOR_WHITE));
    for idx in 0..12u32 {
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new((idx * 4) as f32, (idx * 4) as f32, 32.0, 32.0),
            color: Color::rgb(59, 130, 246),
            radius: CornerRadius::all(4.0),
            border: Border::default(),
        });
    }
    let mut small_dmg: DamageRegion = DamageRegion::default();
    small_dmg.add_rect(Rect::new(0.0, 0.0, 64.0, 64.0));
    let _: (usize, usize) = stroke_width.render(&display_list, small_dmg);
    assert_eq!(stroke_width.get_serial_dispatches(), 1);
    assert_eq!(stroke_width.get_parallel_dispatches(), 0);
    assert!(stroke_width.adaptive_parallel_threshold() >= 32_768);
    stroke_width.set_adaptive_parallel_threshold(Some(65_536));
    assert_eq!(stroke_width.adaptive_parallel_threshold(), 65_536);
    stroke_width.set_adaptive_parallel_threshold(None);
    assert_eq!(stroke_width.adaptive_parallel_threshold(), 49_152);
}

#[test]
fn startup_telemetry_and_present_outcome_record_stages_and_retry_state() {
    let mut telemetry: StartupTelemetry = StartupTelemetry::with_boot_ns(1_000_000);
    assert_eq!(telemetry.get_t0_process_boot_ns(), 1_000_000);
    assert!(!telemetry.is_complete());
    assert_eq!(telemetry.total_ttff_ms(), None);
    assert!(telemetry.record_stage_once(StartupStage::RuntimeReady, 2_500_000));
    assert!(!telemetry.record_stage_once(StartupStage::RuntimeReady, 9_999_999));
    assert_eq!(
        telemetry.stage_timestamp_ns(StartupStage::RuntimeReady),
        Some(2_500_000)
    );
    assert!(telemetry.record_stage_once(StartupStage::FontReady, 3_250_000));
    assert!(telemetry.record_stage_once(StartupStage::MountDone, 5_250_000));
    assert!(telemetry.record_stage_once(StartupStage::LayoutDone, 6_000_000));
    assert!(telemetry.record_stage_once(StartupStage::PaintDone, 7_500_000));
    assert!(telemetry.record_stage_once(StartupStage::GpuSubmit, 8_000_000));
    assert!(telemetry.record_stage_once(StartupStage::FirstPresent, 10_000_000));
    assert!(telemetry.is_complete());
    assert_eq!(telemetry.total_ttff_ms(), Some(9.0));
    assert_eq!(telemetry.runtime_ready_ms(), Some(1.5));
    assert_eq!(telemetry.font_ready_ms(), Some(0.75));
    assert_eq!(telemetry.mount_ms(), Some(2.0));
    assert_eq!(telemetry.layout_ms(), Some(0.75));
    assert_eq!(telemetry.paint_ms(), Some(1.5));
    assert_eq!(telemetry.gpu_submit_ms(), Some(0.5));
    assert_eq!(telemetry.first_present_ms(), Some(2.0));
    assert_eq!(
        telemetry.elapsed_since_boot_ms(StartupStage::FirstPresent),
        Some(9.0)
    );
    let mut present_state: SurfacePresentState = SurfacePresentState::default();
    present_state.record_present_outcome(PresentOutcome::SkippedNoDamage, None);
    assert_eq!(
        present_state.get_last_present_outcome(),
        PresentOutcome::SkippedNoDamage
    );
    assert_eq!(present_state.get_total_skipped(), 1);
    present_state.record_present_outcome(PresentOutcome::WaitInFlight, None);
    assert_eq!(
        present_state.get_last_present_outcome(),
        PresentOutcome::WaitInFlight
    );
    assert_eq!(present_state.get_total_wait_in_flight(), 1);
    present_state.record_present_outcome(PresentOutcome::PresentFailedRetry, None);
    assert_eq!(
        present_state.get_last_present_outcome(),
        PresentOutcome::PresentFailedRetry
    );
    assert!(present_state.should_retry_same_generation());
    present_state.record_present_outcome(PresentOutcome::Presented, Some(10_000_000));
    assert_eq!(
        present_state.get_last_present_outcome(),
        PresentOutcome::Presented
    );
    assert!(!present_state.should_retry_same_generation());
    assert_eq!(present_state.get_total_submitted(), 1);
    assert_eq!(present_state.present_timestamp_ns(), Some(10_000_000));
    let mut stats: FrameStats = FrameStats::default();
    stats.record_present_outcome(PresentOutcome::WaitInFlight);
    assert_eq!(stats.present_outcome(), PresentOutcome::WaitInFlight);
    stats.record_present_outcome(PresentOutcome::PresentFailedRetry);
    assert_eq!(stats.present_outcome(), PresentOutcome::PresentFailedRetry);
    stats.record_present_outcome(PresentOutcome::Presented);
    assert_eq!(stats.present_outcome(), PresentOutcome::Presented);
}

#[test]
fn fallback_policy_1000hz_nine_tiers_and_four_step_hysteresis_ladder() {
    assert!((MAX_REFRESH_RATE_HZ - 1000.0).abs() < 0.001);
    assert_eq!(
        FallbackPolicyEngine::cadence_tiers_hz(),
        [480.0, 360.0, 240.0, 180.0, 144.0, 120.0, 90.0, 60.0, 30.0]
    );
    let baseline: RenderSemanticsContract =
        RenderSemanticsContract::from_render_config(RenderConfig::hardware_direct(), 2.0);
    let high_1000: FallbackPolicyEngine = FallbackPolicyEngine::with_display_hz(1000.0, baseline);
    assert!((high_1000.get_display_refresh_hz() - 1000.0).abs() < 0.01);
    assert!((high_1000.get_active_cadence_hz() - 1000.0).abs() < 0.01);
    let clamped_1500: FallbackPolicyEngine =
        FallbackPolicyEngine::with_display_hz(1500.0, baseline);
    assert!((clamped_1500.get_display_refresh_hz() - 1000.0).abs() < 0.01);
    let mut policy: FallbackPolicyEngine = FallbackPolicyEngine::with_display_hz(540.0, baseline);
    assert!((policy.get_active_cadence_hz() - 540.0).abs() < 0.01);
    assert_eq!(policy.get_active_ladder_step(), FallbackLadderStep::Normal);
    for item_index in 0..29u64 {
        let act: FallbackAction = policy.record_frame_duration_ms(3.0, 100 + item_index * 3);
        if item_index == 0 {
            assert!(matches!(
                act,
                FallbackAction::TrimPrefetchAndColdCache { .. }
            ));
            assert_eq!(
                policy.get_active_ladder_step(),
                FallbackLadderStep::Tier1CacheAndPrefetchTrim
            );
        } else {
            assert_eq!(act, FallbackAction::None);
        }
    }
    assert!((policy.get_active_cadence_hz() - 540.0).abs() < 0.01);
    let step_down_act: FallbackAction = policy.record_frame_duration_ms(3.0, 200);
    assert_eq!(
        step_down_act,
        FallbackAction::AdjustPresentCadence { target_hz: 480.0 }
    );
    assert_eq!(
        policy.get_active_ladder_step(),
        FallbackLadderStep::Tier2CadenceStepDown
    );
    for outer_index in 0..119u64 {
        let act: FallbackAction = policy.record_frame_duration_ms(0.8, 5_000 + outer_index * 3);
        assert_eq!(act, FallbackAction::None);
    }
    let recover_act: FallbackAction = policy.record_frame_duration_ms(0.8, 5_500);
    assert_eq!(
        recover_act,
        FallbackAction::AdjustPresentCadence { target_hz: 540.0 }
    );
    let isolated_act: FallbackAction = policy.evaluate_trigger(
        FallbackTrigger::MissingGpuEffectPath { isolatable: true },
        6_000,
    );
    assert_eq!(isolated_act, FallbackAction::RouteLayerToCpuReference);
    assert_eq!(
        policy.get_active_ladder_step(),
        FallbackLadderStep::Tier3IsolatedCpuEffect
    );
    assert_eq!(
        policy.evaluate_trigger(FallbackTrigger::DeviceLost, 6_100),
        FallbackAction::TrimPrefetchAndColdCache {
            retain_ratio: FALLBACK_CRITICAL_RETAIN_RATIO,
        }
    );
    assert_eq!(
        policy.evaluate_trigger(FallbackTrigger::DeviceLost, 6_200),
        FallbackAction::TrimPrefetchAndColdCache {
            retain_ratio: FALLBACK_CRITICAL_RETAIN_RATIO,
        }
    );
    assert_eq!(
        policy.evaluate_trigger(FallbackTrigger::DeviceLost, 6_300),
        FallbackAction::SwitchToCpuReference {
            reason: FallbackCpuReason::DeviceLost,
        }
    );
    assert_eq!(
        policy.get_active_ladder_step(),
        FallbackLadderStep::Tier4FullCpuReference
    );
    assert!(policy.get_cpu_reference_forced());
    assert!(policy.verify_no_visual_degradation(&baseline));
}

#[test]
fn renderer_single_backend_lazy_fallback_zero_cpu_fb_and_software_reference_config() {
    let default_cfg: RenderConfig = RenderConfig::default();
    assert_eq!(default_cfg.max_fps_limit(), None);
    assert_eq!(default_cfg.get_max_frames_in_flight(), 1);
    let capped_cfg: RenderConfig = default_cfg
        .with_max_fps(Some(240))
        .with_max_frames_in_flight(2);
    assert_eq!(capped_cfg.max_fps_limit(), Some(240));
    assert_eq!(capped_cfg.get_max_frames_in_flight(), 2);
    let sw_ref_cfg: RenderConfig = RenderConfig::software();
    assert_eq!(sw_ref_cfg.get_mode(), RenderMode::Software);
    assert!(!sw_ref_cfg.get_direct_gpu_present());
    assert_eq!(sw_ref_cfg.get_max_frames_in_flight(), 1);
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(PlatformKind::MacOs);
    let mut renderer: Renderer = Renderer::with_display_hz(
        PlatformKind::MacOs,
        caps,
        1280,
        720,
        RenderConfig::hardware_direct(),
        240.0,
    );
    assert!(matches!(
        renderer.active_backend_ref(),
        ActiveRenderBackend::Hardware(_)
    ));
    assert!(renderer.hardware().is_some());
    assert!(renderer.software().is_none());
    assert!(renderer.hybrid().is_none());
    assert!(!renderer.has_fallback_software());
    assert_eq!(renderer.allocated_cpu_framebuffer_bytes(), 0);
    assert!(renderer.framebuffer().is_none());
    assert!((renderer.get_fallback_policy().get_display_refresh_hz() - 240.0).abs() < 0.01);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let card: NodeId = tree.create_node(
        NodeKind::View,
        Style::default()
            .width(Length::Number(200.0))
            .height(Length::Number(120.0))
            .background(Color::hex(0x2563EB))
            .radius(12.0),
    );
    tree.append_child(root, card);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let lstats: LayoutStats = engine.compute(&mut tree, Size::new(640.0, 360.0));
    let stats: FrameStats = renderer
        .render_frame(
            &tree,
            Size::new(640.0, 360.0),
            1.0,
            COLOR_WHITE,
            lstats,
            DamageRegion::full(),
        )
        .unwrap();
    assert!(stats.get_gpu_direct_draw());
    assert_eq!(stats.get_cpu_rgba_upload_bytes(), 0);
    assert_eq!(renderer.allocated_cpu_framebuffer_bytes(), 0);
    assert!(!renderer.has_fallback_software());
    let ref_fb_hash: u64 = renderer
        .capture_reference_framebuffer(DamageRegion::full())
        .fnv1a_hash();
    assert_ne!(ref_fb_hash, 0);
    assert!(renderer.has_fallback_software());
    assert!(renderer.allocated_cpu_framebuffer_bytes() >= 640 * 360 * 4);
}

#[test]
fn parallel_separable_backdrop_blur_matches_reference_and_reuses_scratch() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        assert!(align_of::<BandWorkerSlot>() >= 128);
        assert!(align_of::<BandPoolShared>() >= 128);
        assert!(align_of::<BandJob>() >= 128);
    }
    let width_val: u32 = 320;
    let height_val: u32 = 240;
    let blur_rect: Rect = Rect::new(40.0, 32.0, 240.0, 176.0);
    let blur_radius_logical: f32 = 16.0;
    let corner_radius: CornerRadius = CornerRadius::all(18.0);
    let mut base_dl: DisplayList = DisplayList::default();
    base_dl.reset(Size::new(width_val as f32, height_val as f32), 1.0);
    base_dl.push(DrawCommand::Clear(Color::rgb(24, 30, 48)));
    for gy in 0..8u32 {
        for gx in 0..10u32 {
            let color: Color = Color::rgb(
                ((gx * 29 + gy * 17 + 40) % 256) as u8,
                ((gx * 13 + gy * 41 + 80) % 256) as u8,
                ((gx * 53 + gy * 19 + 120) % 256) as u8,
            );
            base_dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new((gx * 32) as f32, (gy * 30) as f32, 28.0, 26.0),
                color,
                radius: CornerRadius::all(4.0),
                border: Border::default(),
            });
        }
    }
    let mut ref_sw: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let _: (usize, usize) = ref_sw.render(&base_dl, DamageRegion::full());
    let mut expected_pixels: Vec<u8> = ref_sw.get_framebuffer().get_pixels().clone();
    let kawase_off: f32 = (blur_radius_logical.clamp(0.5, 96.0) * 0.25).clamp(0.5, 8.0);
    let kawase_sigma: f32 = kawase_off * 2.4 + 0.2;
    let rad: u32 = ((((1.0 + 12.0 * kawase_sigma * kawase_sigma).sqrt() - 1.0) * 0.5).round()
        as u32)
        .clamp(1, 34);
    let x0: u32 = 40;
    let x1: u32 = 280;
    let y0: u32 = 32;
    let y1: u32 = 208;
    let sx0: u32 = x0.saturating_sub(rad);
    let sx1: u32 = (x1 + rad).min(width_val);
    let sy0: u32 = y0.saturating_sub(rad);
    let sy1: u32 = (y1 + rad).min(height_val);
    let sw_i: isize = (sx1 - sx0) as isize;
    let sh_i: isize = (sy1 - sy0) as isize;
    let r_i: isize = rad as isize;
    let sw_u: usize = (sx1 - sx0) as usize;
    let sh_u: usize = (sy1 - sy0) as usize;
    let mut horiz: Vec<[u8; 4]> = vec![[0, 0, 0, 0]; sw_u * sh_u];
    for ly in 0..sh_u {
        let fy: usize = (sy0 as usize) + ly;
        for lx in 0..sw_u {
            let mut ar: u32 = 0;
            let mut ag: u32 = 0;
            let mut ab: u32 = 0;
            let mut aa: u32 = 0;
            let mut cnt: u32 = 0;
            for dx in -r_i..=r_i {
                let nx: usize = ((lx as isize) + dx).clamp(0, sw_i - 1) as usize;
                let off: usize = (fy * (width_val as usize) + (sx0 as usize) + nx) * 4;
                ar += expected_pixels[off] as u32;
                ag += expected_pixels[off + 1] as u32;
                ab += expected_pixels[off + 2] as u32;
                aa += expected_pixels[off + 3] as u32;
                cnt += 1;
            }
            horiz[ly * sw_u + lx] = [
                (ar / cnt) as u8,
                (ag / cnt) as u8,
                (ab / cnt) as u8,
                (aa / cnt) as u8,
            ];
        }
    }
    let cx: f32 = blur_rect.get_x() + blur_rect.get_width() * 0.5;
    let cy: f32 = blur_rect.get_y() + blur_rect.get_height() * 0.5;
    let hx: f32 = blur_rect.get_width() * 0.5;
    let hy: f32 = blur_rect.get_height() * 0.5;
    for pos_y in y0..y1 {
        let ly: isize = (pos_y - sy0) as isize;
        for pos_x in x0..x1 {
            let px_f: f32 = (pos_x as f32) + 0.5 - cx;
            let py_f: f32 = (pos_y as f32) + 0.5 - cy;
            let cr: f32 = 18.0_f32.min(hx).min(hy);
            let qx: f32 = px_f.abs() - (hx - cr);
            let qy: f32 = py_f.abs() - (hy - cr);
            let dist: f32 = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - cr;
            if dist > 0.5 {
                continue;
            }
            let lx: usize = (pos_x - sx0) as usize;
            let mut ar: u32 = 0;
            let mut ag: u32 = 0;
            let mut ab: u32 = 0;
            let mut aa: u32 = 0;
            let mut cnt: u32 = 0;
            for dy in -r_i..=r_i {
                let ny: usize = (ly + dy).clamp(0, sh_i - 1) as usize;
                let px: [u8; 4] = horiz[ny * sw_u + lx];
                ar += px[0] as u32;
                ag += px[1] as u32;
                ab += px[2] as u32;
                aa += px[3] as u32;
                cnt += 1;
            }
            let off: usize = ((pos_y as usize) * (width_val as usize) + (pos_x as usize)) * 4;
            expected_pixels[off] = (ar / cnt) as u8;
            expected_pixels[off + 1] = (ag / cnt) as u8;
            expected_pixels[off + 2] = (ab / cnt) as u8;
            expected_pixels[off + 3] = (aa / cnt) as u8;
        }
    }
    let mut blur_dl: DisplayList = base_dl.clone();
    blur_dl.push(DrawCommand::BackdropBlur {
        rect: blur_rect,
        radius: corner_radius,
        blur_radius: blur_radius_logical,
    });
    let mut stroke_width: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let _: (usize, usize) = stroke_width.render(&blur_dl, DamageRegion::full());
    assert_eq!(stroke_width.get_rendered_frames(), 1);
    assert_eq!(stroke_width.get_parallel_dispatches(), 0);
    assert_eq!(
        stroke_width.get_framebuffer().get_pixels().as_slice(),
        expected_pixels.as_slice()
    );
    let cap_after_f1: usize = stroke_width.blur_scratch_capacity();
    assert!(cap_after_f1 >= sw_u * sh_u);
    for _ in 0..500u32 {
        if SoftwareRenderer::is_band_worker_pool_ready() {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    assert!(SoftwareRenderer::is_band_worker_pool_ready());
    stroke_width.set_high_frequency_active(true);
    assert_eq!(
        SoftwareRenderer::band_worker_active_spin_limit(),
        BAND_WORKER_SPIN_LIMIT_ACTIVE
    );
    stroke_width.set_high_frequency_active(false);
    assert_eq!(SoftwareRenderer::band_worker_active_spin_limit(), 0);
    let _: (usize, usize) = stroke_width.render(&blur_dl, DamageRegion::full());
    assert_eq!(
        stroke_width.get_framebuffer().get_pixels().as_slice(),
        expected_pixels.as_slice()
    );
    let cap_after_f2: usize = stroke_width.blur_scratch_capacity();
    assert_eq!(cap_after_f2, cap_after_f1);
    let _: (usize, usize) = stroke_width.render(&blur_dl, DamageRegion::full());
    assert_eq!(stroke_width.blur_scratch_capacity(), cap_after_f2);
    assert_eq!(
        stroke_width.get_framebuffer().get_pixels().as_slice(),
        expected_pixels.as_slice()
    );
    if thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        > 1
    {
        assert!(stroke_width.get_parallel_dispatches() >= 1);
    }
}

#[test]
fn rounded_card_inner_inscribed_occlusion_and_positioned_glyph_run_scroll_cache() {
    let width_val: u32 = 400;
    let height_val: u32 = 300;
    let mut culled_dl: DisplayList = DisplayList::default();
    culled_dl.reset(Size::new(width_val as f32, height_val as f32), 1.0);
    culled_dl.push(DrawCommand::Clear(COLOR_WHITE));
    culled_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(130.0, 80.0, 140.0, 100.0),
        color: Color::rgb(220, 38, 38),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    culled_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(102.0, 52.0, 24.0, 24.0),
        color: Color::rgb(34, 197, 94),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    culled_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(100.0, 50.0, 200.0, 160.0),
        color: Color::rgb(30, 41, 59),
        radius: CornerRadius::all(20.0),
        border: Border::default(),
    });
    let mut ref_dl: DisplayList = DisplayList::default();
    ref_dl.reset(Size::new(width_val as f32, height_val as f32), 1.0);
    ref_dl.push(DrawCommand::Clear(COLOR_WHITE));
    ref_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(102.0, 52.0, 24.0, 24.0),
        color: Color::rgb(34, 197, 94),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    ref_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(100.0, 50.0, 200.0, 160.0),
        color: Color::rgb(30, 41, 59),
        radius: CornerRadius::all(20.0),
        border: Border::default(),
    });
    let mut stroke_width: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let mut sw_ref: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let _: (usize, usize) = stroke_width.render(&culled_dl, DamageRegion::full());
    let _: (usize, usize) = sw_ref.render(&ref_dl, DamageRegion::full());
    assert!(stroke_width.get_culled_occluded_commands() >= 1);
    assert_eq!(
        stroke_width.get_framebuffer().fnv1a_hash(),
        sw_ref.get_framebuffer().fnv1a_hash()
    );
    let labels: [&str; 5] = [
        "Latency budget 0.8ms",
        "Zero-alloc blur pass",
        "Inner rounded occlusion",
        "Positioned glyph cache",
        "1000Hz cadence ladder",
    ];
    let mut text_style: TextStyle = TextStyle::default();
    text_style
        .set_font_size(16.0)
        .set_color(Color::rgb(15, 23, 42));
    let mut scroll_f1: DisplayList = DisplayList::default();
    scroll_f1.reset(Size::new(width_val as f32, height_val as f32), 1.0);
    scroll_f1.push(DrawCommand::Clear(COLOR_WHITE));
    for (idx, label) in labels.iter().enumerate() {
        scroll_f1.push(DrawCommand::TextRun {
            rect: Rect::new(24.0, 20.0 + (idx as f32) * 32.0, 320.0, 24.0),
            text: (*label).to_string(),
            style: text_style,
        });
    }
    let mut scroll_f2: DisplayList = DisplayList::default();
    scroll_f2.reset(Size::new(width_val as f32, height_val as f32), 1.0);
    scroll_f2.push(DrawCommand::Clear(COLOR_WHITE));
    for (idx, label) in labels.iter().enumerate() {
        scroll_f2.push(DrawCommand::TextRun {
            rect: Rect::new(24.0, 64.0 + (idx as f32) * 32.0, 320.0, 24.0),
            text: (*label).to_string(),
            style: text_style,
        });
    }
    let mut text_sw: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let _: (usize, usize) = text_sw.render(&scroll_f1, DamageRegion::full());
    let (hits_f1, misses_f1, entries_f1): (u64, u64, usize) =
        text_sw.positioned_glyph_run_cache_stats();
    assert_eq!(hits_f1, 0);
    assert_eq!(misses_f1, 5);
    assert_eq!(entries_f1, 5);
    let atlas_hits_f1: u64 = text_sw.get_glyph_atlas().get_cache_hits();
    let _: (usize, usize) = text_sw.render(&scroll_f2, DamageRegion::full());
    let (hits_f2, misses_f2, entries_f2): (u64, u64, usize) =
        text_sw.positioned_glyph_run_cache_stats();
    assert_eq!(hits_f2, 5);
    assert_eq!(misses_f2, 5);
    assert_eq!(entries_f2, 5);
    assert_eq!(text_sw.get_glyph_atlas().get_cache_hits(), atlas_hits_f1);
    let mut fresh_sw: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let _: (usize, usize) = fresh_sw.render(&scroll_f2, DamageRegion::full());
    assert_eq!(
        text_sw.get_framebuffer().fnv1a_hash(),
        fresh_sw.get_framebuffer().fnv1a_hash()
    );
}

fn decode_f16_bits(bits: u16) -> f32 {
    let sign: u32 = ((bits as u32) & 0x8000) << 16;
    let exp: u32 = ((bits as u32) >> 10) & 0x1F;
    let mant: u32 = (bits as u32) & 0x03FF;
    if exp == 0 {
        if mant == 0 {
            return f32::from_bits(sign);
        }
        let mut matrix_elems: u32 = mant;
        let mut event_ref: i32 = -14;
        while (matrix_elems & 0x0400) == 0 {
            matrix_elems <<= 1;
            event_ref -= 1;
        }
        matrix_elems &= 0x03FF;
        let f_exp: u32 = ((event_ref + 127) as u32) << 23;
        return f32::from_bits((sign | f_exp) + (matrix_elems << 13));
    }
    if exp == 31 {
        return f32::from_bits((sign | 0x7F80_0000) + (mant << 13));
    }
    let f_exp: u32 = (exp + 112) << 23;
    f32::from_bits((sign | f_exp) + (mant << 13))
}

fn eval_wgsl_sdf_box(px: f32, py: f32, hx: f32, hy: f32, red_val: f32) -> f32 {
    let cr: f32 = red_val.min(hx.min(hy));
    let qx: f32 = px.abs() - hx + cr;
    let qy: f32 = py.abs() - hy + cr;
    let ox: f32 = qx.max(0.0);
    let oy: f32 = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - cr
}

fn eval_wgsl_gaussian_falloff(dist: f32, sigma: f32) -> f32 {
    let source_val: f32 = sigma.max(0.5);
    let pos_x: f32 = dist / (source_val * core::f32::consts::SQRT_2);
    let ax: f32 = pos_x.abs();
    let blend_factor: f32 = 1.0 / (1.0 + 0.327_591_1 * ax);
    let poly: f32 = blend_factor
        * (0.254_829_6
            + blend_factor
                * (-0.284_496_72
                    + blend_factor
                        * (1.421_413_7
                            + blend_factor * (-1.453_152 + blend_factor * 1.061_405_4))));
    let erfc_abs: f32 = poly * (-ax * ax).exp();
    if pos_x >= 0.0 {
        (0.5 * erfc_abs).clamp(0.0, 1.0)
    } else {
        (1.0 - 0.5 * erfc_abs).clamp(0.0, 1.0)
    }
}

fn unpack_rgba8_f32(word: u32) -> [f32; 4] {
    [
        ((word & 0xFF) as f32) * (1.0 / 255.0),
        (((word >> 8) & 0xFF) as f32) * (1.0 / 255.0),
        (((word >> 16) & 0xFF) as f32) * (1.0 / 255.0),
        (((word >> 24) & 0xFF) as f32) * (1.0 / 255.0),
    ]
}

fn rasterize_gpu_primitives_wgsl_reference(
    width_val: u32,
    height_val: u32,
    clear: Color,
    batches: &[GpuBatch],
) -> Vec<u8> {
    let total_px: usize = (width_val as usize) * (height_val as usize);
    let mut frame_pixels: Vec<u8> = vec![0u8; total_px * 4];
    for idx in 0..total_px {
        let off: usize = idx * 4;
        frame_pixels[off] = clear.get_red();
        frame_pixels[off + 1] = clear.get_green();
        frame_pixels[off + 2] = clear.get_blue();
        frame_pixels[off + 3] = clear.get_alpha();
    }
    for batch in batches.iter() {
        let scissor: Rect = batch.get_scissor();
        let sc_x0: f32 = scissor.get_x();
        let sc_y0: f32 = scissor.get_y();
        let sc_x1: f32 = scissor.right();
        let sc_y1: f32 = scissor.bottom();
        for prim in batch.get_primitives().iter() {
            let kind: PrimKind = prim.prim_kind();
            let rect: [f32; 4] = prim.get_rect();
            let clip: [f32; 4] = prim.get_clip_rect();
            let cx0: f32 = rect[0].max(clip[0]).max(sc_x0).max(0.0);
            let cy0: f32 = rect[1].max(clip[1]).max(sc_y0).max(0.0);
            let cx1: f32 = (rect[0] + rect[2])
                .min(clip[2])
                .min(sc_x1)
                .min(width_val as f32);
            let cy1: f32 = (rect[1] + rect[3])
                .min(clip[3])
                .min(sc_y1)
                .min(height_val as f32);
            if cx1 <= cx0 || cy1 <= cy0 {
                continue;
            }
            let x_start: u32 = cx0.floor() as u32;
            let y_start: u32 = cy0.floor() as u32;
            let x_end: u32 = (cx1.ceil() as u32).min(width_val);
            let y_end: u32 = (cy1.ceil() as u32).min(height_val);
            let half_x: f32 = rect[2] * 0.5;
            let half_y: f32 = rect[3] * 0.5;
            let center_x: f32 = rect[0] + half_x;
            let center_y: f32 = rect[1] + half_y;
            let col: [f32; 4] = unpack_rgba8_f32(prim.get_color_rgba());
            let aux: [f32; 4] = unpack_rgba8_f32(prim.get_aux_color_rgba());
            let rb: [u16; 4] = prim.get_radii_border();
            let radii: [f32; 4] = [
                (rb[0] as f32) * (1.0 / 16.0),
                (rb[1] as f32) * (1.0 / 16.0),
                (rb[2] as f32) * (1.0 / 16.0),
                (rb[3] as f32) * (1.0 / 16.0),
            ];
            let extra: u32 = prim.get_extra_param();
            let param_lo: f32 = decode_f16_bits((extra & 0xFFFF) as u16);
            let param_hi: f32 = decode_f16_bits(((extra >> 16) & 0xFFFF) as u16);
            for py in y_start..y_end {
                let fy: f32 = (py as f32) + 0.5;
                if fy < cy0 || fy > cy1 {
                    continue;
                }
                let ly: f32 = fy - center_y;
                for px in x_start..x_end {
                    let fx: f32 = (px as f32) + 0.5;
                    if fx < cx0 || fx > cx1 {
                        continue;
                    }
                    let lx: f32 = fx - center_x;
                    let r_top: f32 = if lx < 0.0 { radii[0] } else { radii[1] };
                    let r_bot: f32 = if lx < 0.0 { radii[3] } else { radii[2] };
                    let r_quad: f32 = if ly < 0.0 { r_top } else { r_bot };
                    let red_val: f32 = r_quad.min(half_x.min(half_y));
                    let cov_box: f32 =
                        (0.5 - eval_wgsl_sdf_box(lx, ly, half_x, half_y, red_val)).clamp(0.0, 1.0);
                    let out_rgba: [f32; 4] = match kind {
                        PrimKind::LinearGradientRect => {
                            let dx: f32 = param_hi.sin();
                            let dy: f32 = param_hi.cos();
                            let nx: f32 = lx / half_x.max(1.0);
                            let ny: f32 = ly / half_y.max(1.0);
                            let blend_factor: f32 =
                                ((nx * dx + ny * dy) * 0.5 + 0.5).clamp(0.0, 1.0);
                            let gr: f32 = (col[0] * (1.0 - blend_factor) + aux[0] * blend_factor)
                                .clamp(0.0, 1.0);
                            let gg: f32 = (col[1] * (1.0 - blend_factor) + aux[1] * blend_factor)
                                .clamp(0.0, 1.0);
                            let gb: f32 = (col[2] * (1.0 - blend_factor) + aux[2] * blend_factor)
                                .clamp(0.0, 1.0);
                            let ga: f32 =
                                (col[3] * (1.0 - blend_factor) + aux[3] * blend_factor) * cov_box;
                            [gr, gg, gb, ga]
                        }
                        PrimKind::Shadow => {
                            let chx: f32 = (half_x - param_hi).max(0.5);
                            let chy: f32 = (half_y - param_hi).max(0.5);
                            let sdist: f32 = eval_wgsl_sdf_box(lx, ly, chx, chy, r_quad);
                            let sa: f32 = col[3] * eval_wgsl_gaussian_falloff(sdist, param_lo);
                            [col[0], col[1], col[2], sa.clamp(0.0, 1.0)]
                        }
                        PrimKind::RoundedRect => {
                            let border_width: f32 = param_lo;
                            let ihx: f32 = (half_x - border_width).max(0.0);
                            let ihy: f32 = (half_y - border_width).max(0.0);
                            let ir: f32 = (red_val - border_width).max(0.0);
                            let inner_cov: f32 = if border_width > 0.0 {
                                if ihx > 0.0 && ihy > 0.0 {
                                    (0.5 - eval_wgsl_sdf_box(lx, ly, ihx, ihy, ir)).clamp(0.0, 1.0)
                                } else {
                                    0.0
                                }
                            } else {
                                cov_box
                            };
                            let border_cov: f32 = (cov_box - inner_cov).clamp(0.0, 1.0);
                            let fill_a: f32 = col[3] * inner_cov;
                            let border_a: f32 = aux[3] * border_cov;
                            let total_a: f32 = (fill_a + border_a).clamp(0.0, 1.0);
                            if total_a <= 0.0001 {
                                [0.0, 0.0, 0.0, 0.0]
                            } else {
                                let lr: f32 = (col[0] * fill_a + aux[0] * border_a) / total_a;
                                let lg: f32 = (col[1] * fill_a + aux[1] * border_a) / total_a;
                                let lb: f32 = (col[2] * fill_a + aux[2] * border_a) / total_a;
                                [
                                    lr.clamp(0.0, 1.0),
                                    lg.clamp(0.0, 1.0),
                                    lb.clamp(0.0, 1.0),
                                    total_a,
                                ]
                            }
                        }
                        _ => continue,
                    };
                    let sa: f32 = out_rgba[3];
                    if sa <= 0.0 {
                        continue;
                    }
                    let off: usize = ((py as usize) * (width_val as usize) + (px as usize)) * 4;
                    let dr: f32 = (frame_pixels[off] as f32) * (1.0 / 255.0);
                    let dg: f32 = (frame_pixels[off + 1] as f32) * (1.0 / 255.0);
                    let db: f32 = (frame_pixels[off + 2] as f32) * (1.0 / 255.0);
                    let inv: f32 = 1.0 - sa;
                    let nr: f32 = (out_rgba[0] * sa + dr * inv).clamp(0.0, 1.0);
                    let ng: f32 = (out_rgba[1] * sa + dg * inv).clamp(0.0, 1.0);
                    let nb: f32 = (out_rgba[2] * sa + db * inv).clamp(0.0, 1.0);
                    frame_pixels[off] = (nr * 255.0).round().clamp(0.0, 255.0) as u8;
                    frame_pixels[off + 1] = (ng * 255.0).round().clamp(0.0, 255.0) as u8;
                    frame_pixels[off + 2] = (nb * 255.0).round().clamp(0.0, 255.0) as u8;
                    frame_pixels[off + 3] = 255;
                }
            }
        }
    }
    frame_pixels
}

fn compute_rgba_ssim(alpha_val: &[u8], blue_val: &[u8], width_val: u32, height_val: u32) -> f64 {
    assert_eq!(alpha_val.len(), blue_val.len());
    let ww: usize = width_val as usize;
    let hh: usize = height_val as usize;
    let c1: f64 = 6.5025;
    let c2: f64 = 58.5225;
    let mut ssim_sum: f64 = 0.0;
    let mut win_count: usize = 0;
    let mut pos_y: usize = 0;
    while pos_y + 8 <= hh {
        let mut pos_x: usize = 0;
        while pos_x + 8 <= ww {
            let mut sum_a: f64 = 0.0;
            let mut sum_b: f64 = 0.0;
            let mut sum_aa: f64 = 0.0;
            let mut sum_bb: f64 = 0.0;
            let mut sum_ab: f64 = 0.0;
            for dy in 0..8usize {
                for dx in 0..8usize {
                    let off: usize = ((pos_y + dy) * ww + (pos_x + dx)) * 4;
                    let la: f64 = 0.2126 * (alpha_val[off] as f64)
                        + 0.7152 * (alpha_val[off + 1] as f64)
                        + 0.0722 * (alpha_val[off + 2] as f64);
                    let lb: f64 = 0.2126 * (blue_val[off] as f64)
                        + 0.7152 * (blue_val[off + 1] as f64)
                        + 0.0722 * (blue_val[off + 2] as f64);
                    sum_a += la;
                    sum_b += lb;
                    sum_aa += la * la;
                    sum_bb += lb * lb;
                    sum_ab += la * lb;
                }
            }
            let item_count: f64 = 64.0;
            let mu_a: f64 = sum_a / item_count;
            let mu_b: f64 = sum_b / item_count;
            let var_a: f64 = (sum_aa / item_count - mu_a * mu_a).max(0.0);
            let var_b: f64 = (sum_bb / item_count - mu_b * mu_b).max(0.0);
            let cov_ab: f64 = sum_ab / item_count - mu_a * mu_b;
            let num: f64 = (2.0 * mu_a * mu_b + c1) * (2.0 * cov_ab + c2);
            let den: f64 = (mu_a * mu_a + mu_b * mu_b + c1) * (var_a + var_b + c2);
            ssim_sum += num / den;
            win_count += 1;
            pos_x += 4;
        }
        pos_y += 4;
    }
    ssim_sum / (win_count.max(1) as f64)
}

#[test]
fn deterministic_gpu_vs_software_visual_parity_ssim_and_primitive_fidelity() {
    let width_val: u32 = 320;
    let height_val: u32 = 240;
    let clear_color: Color = Color::rgb(241, 245, 249);
    let mut full_dl: DisplayList = DisplayList::default();
    full_dl.reset(Size::new(width_val as f32, height_val as f32), 1.0);
    full_dl.push(DrawCommand::Clear(clear_color));
    full_dl.push(DrawCommand::BoxShadow {
        rect: Rect::new(20.0, 18.0, 132.0, 96.0),
        radius: CornerRadius::all(12.0),
        shadow: Shadow::new(0.0, 4.0, 12.0, 1.0, Color::rgba(15, 23, 42, 72)),
    });
    full_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(20.0, 18.0, 132.0, 96.0),
        color: Color::rgb(255, 255, 255),
        radius: CornerRadius::all(12.0),
        border: Border::new(1.5, Color::rgb(203, 213, 225)),
    });
    let mut title_style: TextStyle = TextStyle::default();
    title_style
        .set_font_size(14.0)
        .set_weight(FontWeight::Bold)
        .set_color(Color::rgb(15, 23, 42));
    full_dl.push(DrawCommand::TextRun {
        rect: Rect::new(32.0, 30.0, 108.0, 22.0),
        text: "GPU Parity Card".to_string(),
        style: title_style,
    });
    let mut body_style: TextStyle = TextStyle::default();
    body_style
        .set_font_size(12.0)
        .set_color(Color::rgb(71, 85, 105));
    full_dl.push(DrawCommand::TextRun {
        rect: Rect::new(32.0, 58.0, 108.0, 40.0),
        text: "SSIM >= 0.998".to_string(),
        style: body_style,
    });
    full_dl.push(DrawCommand::LinearGradientRect {
        rect: Rect::new(168.0, 18.0, 132.0, 96.0),
        gradient: LinearGradient::new(135.0, Color::rgb(37, 99, 235), Color::rgb(124, 58, 237)),
        radius: CornerRadius::all(14.0),
    });
    full_dl.push(DrawCommand::PushClip(Rect::new(20.0, 132.0, 132.0, 88.0)));
    full_dl.push(DrawCommand::PushRoundedClip {
        rect: Rect::new(20.0, 132.0, 132.0, 88.0),
        radius: CornerRadius::all(10.0),
    });
    full_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(8.0, 124.0, 156.0, 104.0),
        color: Color::rgb(14, 116, 144),
        radius: CornerRadius::all(6.0),
        border: Border::new(2.0, Color::rgb(34, 211, 238)),
    });
    full_dl.push(DrawCommand::PopClip);
    full_dl.push(DrawCommand::PopClip);
    let blur_rect: Rect = Rect::new(146.0, 100.0, 150.0, 112.0);
    let blur_radius_px: f32 = 10.0;
    full_dl.push(DrawCommand::BackdropBlur {
        rect: blur_rect,
        radius: CornerRadius::all(14.0),
        blur_radius: blur_radius_px,
    });
    full_dl.push(DrawCommand::FillRoundedRect {
        rect: blur_rect,
        color: Color::rgba(255, 255, 255, 110),
        radius: CornerRadius::all(14.0),
        border: Border::new(1.0, Color::rgba(255, 255, 255, 190)),
    });
    let mut sw_full: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let _: (usize, usize) = sw_full.render(&full_dl, DamageRegion::full());
    let mut hw_metal: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        width_val,
        height_val,
        RenderConfig::hardware(),
        true,
    );
    let (metal_batches, _): (usize, usize) =
        hw_metal.render(&full_dl, DamageRegion::full()).unwrap();
    let mut hw_webgpu: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::WebGpu,
        width_val,
        height_val,
        RenderConfig::hardware(),
        false,
    );
    let _: (usize, usize) = hw_webgpu.render(&full_dl, DamageRegion::full()).unwrap();
    let mut hw_vulkan: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Vulkan,
        width_val,
        height_val,
        RenderConfig::hardware(),
        false,
    );
    let _: (usize, usize) = hw_vulkan.render(&full_dl, DamageRegion::full()).unwrap();
    assert!(metal_batches >= 1);
    assert_eq!(hw_metal.batch_hash(), hw_webgpu.batch_hash());
    assert_eq!(hw_metal.batch_hash(), hw_vulkan.batch_hash());
    assert_eq!(hw_webgpu.get_last_cpu_rgba_upload_bytes(), 0);
    assert_eq!(
        hw_metal.get_last_uploaded_primitive_bytes(),
        hw_metal
            .get_last_uploaded_instances()
            .saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES)
    );
    let mut rounded_count: usize = 0;
    let mut gradient_count: usize = 0;
    let mut shadow_count: usize = 0;
    let mut glyph_count: usize = 0;
    for batch in hw_metal.active_batches_slice().iter() {
        for prim in batch.get_primitives().iter() {
            match prim.prim_kind() {
                PrimKind::RoundedRect => rounded_count += 1,
                PrimKind::LinearGradientRect => gradient_count += 1,
                PrimKind::Shadow => shadow_count += 1,
                PrimKind::GlyphAlpha8 => glyph_count += 1,
                _ => {}
            }
        }
    }
    assert!(rounded_count >= 3);
    assert_eq!(gradient_count, 1);
    assert_eq!(shadow_count, 1);
    assert_eq!(glyph_count, 2);
    let blur_passes: &[GpuBackdropBlurPass] = hw_metal.get_blur_passes();
    assert_eq!(blur_passes.len(), 1);
    let blur_pass: GpuBackdropBlurPass = blur_passes[0];
    assert!((blur_pass.get_blur_radius() - blur_radius_px).abs() <= 0.01);
    assert_eq!(blur_pass.get_bounds(), blur_rect);
    assert!(blur_pass.get_input_bounds().get_x() <= blur_rect.get_x() - blur_radius_px + 0.01);
    assert!(blur_pass.get_input_bounds().get_y() <= blur_rect.get_y() - blur_radius_px + 0.01);
    assert!(
        blur_pass.get_input_bounds().get_width()
            >= blur_rect.get_width() + blur_radius_px * 2.0 - 0.01
    );
    let ssim_readback: f64 = compute_rgba_ssim(
        sw_full.get_framebuffer().get_pixels(),
        hw_metal.get_readback().get_framebuffer().get_pixels(),
        width_val,
        height_val,
    );
    assert!(
        ssim_readback >= 0.998,
        "GPU readback vs Software SSIM below 0.998: {ssim_readback}"
    );
    assert_eq!(
        sw_full.get_framebuffer().fnv1a_hash(),
        hw_metal.get_readback().get_framebuffer().fnv1a_hash()
    );
    let mut shader_dl: DisplayList = DisplayList::default();
    shader_dl.reset(Size::new(width_val as f32, height_val as f32), 1.0);
    shader_dl.push(DrawCommand::Clear(clear_color));
    shader_dl.push(DrawCommand::BoxShadow {
        rect: Rect::new(22.0, 20.0, 128.0, 92.0),
        radius: CornerRadius::all(12.0),
        shadow: Shadow::new(0.0, 4.0, 10.0, 0.0, Color::rgba(15, 23, 42, 68)),
    });
    shader_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(22.0, 20.0, 128.0, 92.0),
        color: Color::rgb(255, 255, 255),
        radius: CornerRadius::all(12.0),
        border: Border::new(2.0, Color::rgb(148, 163, 184)),
    });
    shader_dl.push(DrawCommand::LinearGradientRect {
        rect: Rect::new(170.0, 20.0, 128.0, 92.0),
        gradient: LinearGradient::new(90.0, Color::rgb(14, 165, 233), Color::rgb(99, 102, 241)),
        radius: CornerRadius::all(14.0),
    });
    shader_dl.push(DrawCommand::PushClip(Rect::new(22.0, 134.0, 276.0, 84.0)));
    shader_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(10.0, 126.0, 300.0, 100.0),
        color: Color::rgb(30, 41, 59),
        radius: CornerRadius::all(16.0),
        border: Border::new(2.0, Color::rgb(56, 189, 248)),
    });
    shader_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(40.0, 152.0, 240.0, 48.0),
        color: Color::rgba(56, 189, 248, 96),
        radius: CornerRadius::all(8.0),
        border: Border::new(1.0, Color::rgb(186, 230, 253)),
    });
    shader_dl.push(DrawCommand::PopClip);
    let mut sw_shader: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let _: (usize, usize) = sw_shader.render(&shader_dl, DamageRegion::full());
    let mut hw_shader: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::WebGpu,
        width_val,
        height_val,
        RenderConfig::hardware(),
        false,
    );
    let _: (usize, usize) = hw_shader.render(&shader_dl, DamageRegion::full()).unwrap();
    let wgsl_pixels: Vec<u8> = rasterize_gpu_primitives_wgsl_reference(
        width_val,
        height_val,
        clear_color,
        hw_shader.active_batches_slice(),
    );
    let ssim_wgsl: f64 = compute_rgba_ssim(
        sw_shader.get_framebuffer().get_pixels(),
        &wgsl_pixels,
        width_val,
        height_val,
    );
    assert!(
        ssim_wgsl >= 0.998,
        "WGSL GPU primitive shader vs Software SSIM below 0.998: {ssim_wgsl}"
    );
}

#[test]
fn webgl2_and_glsl_es3_shaders_enforce_highp_precision() {
    let shaders: [(&str, &str); 5] = [
        ("WEB_GL2_BLIT_VERT_SHADER", WEB_GL2_BLIT_VERT_SHADER),
        ("WEB_GL2_BLIT_FRAG_SHADER", WEB_GL2_BLIT_FRAG_SHADER),
        ("GLSL_ES3_UI_VERTEX_SHADER", GLSL_ES3_UI_VERTEX_SHADER),
        ("GLSL_ES3_UI_FRAGMENT_SHADER", GLSL_ES3_UI_FRAGMENT_SHADER),
        (
            "GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER",
            GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER,
        ),
    ];
    for (name, src) in shaders {
        assert!(
            src.contains("precision highp float;"),
            "{name} must declare precision highp float"
        );
        assert!(
            !src.contains("precision mediump float;"),
            "{name} must not declare precision mediump float"
        );
        assert!(
            !src.contains("mediump"),
            "{name} must not use mediump precision"
        );
    }
    assert!(WEB_GL2_BLIT_FRAG_SHADER.contains("texelFetch("));
    assert!(WEB_GL2_BLIT_FRAG_SHADER.contains("u_view"));
}

#[test]
fn adaptive_telemetry_unobservable_serializes_null_never_fake_zero_and_144hz_ref() {
    let target_144: f64 = AdaptiveFrameMetrics::target_frame_interval_ms_for_hz(144.0);
    assert!((target_144 - TARGET_FRAME_INTERVAL_144HZ_MS).abs() < 1e-9);
    assert!((target_144 - 6.944444444444445).abs() < 1e-6);
    let mut metrics: AdaptiveFrameMetrics = AdaptiveFrameMetrics::with_context(
        ObservableMetric::Measured(144.0),
        PresentTimingSource::SubmissionProxy,
        AdaptiveRouterSnapshot::default(),
    );
    metrics.set_frame_callback_count(144);
    metrics.set_frame_callback_interval_ms(ObservableMetric::Proxy(6.94));
    metrics.set_present_outcome(SurfacePresentOutcome::Submitted);
    metrics.set_upload_strategy(UploadStrategy::DirectGpu);
    metrics.set_cpu_mirror_active(false);
    metrics.set_texture_upload_bytes(0);
    assert!(metrics.get_gpu_exec_ms().is_unobservable());
    assert!(metrics.get_gpu_wait_ms().is_unobservable());
    assert!(metrics.get_input_to_present_latency_ms().is_unobservable());
    assert!(metrics.get_actual_presented_new_frames().is_unobservable());
    assert!(metrics.get_os_refresh_throttled().is_unobservable());
    let json_text: String = metrics.to_json_pretty();
    let parsed: Value = from_str(&json_text).unwrap();
    assert_eq!(parsed["gpu_exec_ms"]["status"], "unobservable");
    assert!(parsed["gpu_exec_ms"]["value"].is_null());
    assert!(parsed["gpu_exec_ms"]["reason"].is_string());
    assert_eq!(parsed["gpu_wait_ms"]["status"], "unobservable");
    assert!(parsed["gpu_wait_ms"]["value"].is_null());
    assert_eq!(
        parsed["input_to_present_latency_ms"]["status"],
        "unobservable"
    );
    assert!(parsed["input_to_present_latency_ms"]["value"].is_null());
    assert_eq!(parsed["frame_callback_interval_ms"]["status"], "proxy");
    assert_eq!(parsed["display_mode_hz"]["status"], "measured");
    assert_eq!(parsed["present_timing_source"], "submission_proxy");
    assert_eq!(parsed["upload_strategy"], "direct_gpu");
    assert_eq!(parsed["present_outcome"], "submitted");
    assert_eq!(
        SurfacePresentOutcome::from(PresentOutcome::Presented),
        SurfacePresentOutcome::Submitted
    );
    assert_eq!(
        SurfacePresentOutcome::from(PresentOutcome::SkippedNoDamage),
        SurfacePresentOutcome::SkippedUnchanged
    );
    assert_eq!(
        SurfacePresentOutcome::from(PresentOutcome::PresentFailedRetry),
        SurfacePresentOutcome::Failed
    );
}

#[test]
fn adaptive_router_startup_winner_cache_hit_failover_and_invalidation() {
    let profile: HostCapabilityProfile = HostCapabilityProfile::from_platform(
        PlatformKind::Android,
        PlatformCapabilities::for_platform(PlatformKind::Android),
    );
    let mut router: AdaptiveRenderRouter =
        AdaptiveRenderRouter::new(AdaptiveRouterConfig::default(), profile, 144.0);
    let _: usize = router.update_environment("pixel-9", "vulkan-531.1", 144.0, "build-047");
    let first: AdaptiveDecision = router.select_startup_candidate(SceneProfile::SmoothScroll);
    assert_eq!(first.get_kind(), AdaptiveDecisionKind::StartupGpuDirect);
    assert_eq!(
        first.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    let fail_dec: AdaptiveDecision =
        router.on_startup_candidate_failed(RenderBackendCandidate::GpuDirect, 100);
    assert_eq!(fail_dec.get_kind(), AdaptiveDecisionKind::StartupFailover);
    assert_ne!(
        fail_dec.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    let key: WinnerCacheKey = router.cache_key_for(SceneProfile::SmoothScroll);
    router.get_mut_winner_cache().record(
        key,
        WinnerCacheEntry::new(RenderBackendCandidate::GpuUpload, 200, 4.8, 5.6, 0.0, 7.1),
    );
    let cached: AdaptiveDecision = router.select_startup_candidate(SceneProfile::SmoothScroll);
    assert_eq!(cached.get_kind(), AdaptiveDecisionKind::UseCachedWinner);
    assert_eq!(
        cached.get_active_candidate(),
        RenderBackendCandidate::GpuUpload
    );
    assert_eq!(router.get_cache_hits(), 1);
    let evicted_driver: usize =
        router.update_environment("pixel-9", "vulkan-532.0", 144.0, "build-047");
    assert_eq!(evicted_driver, 1);
    let after_driver: AdaptiveDecision =
        router.select_startup_candidate(SceneProfile::SmoothScroll);
    assert_eq!(
        after_driver.get_kind(),
        AdaptiveDecisionKind::StartupGpuDirect
    );
    let key_144: WinnerCacheKey = router.cache_key_for(SceneProfile::Game3d);
    router.get_mut_winner_cache().record(
        key_144,
        WinnerCacheEntry::new(RenderBackendCandidate::Software, 300, 5.0, 6.0, 0.0, 8.0),
    );
    let evicted_hz: usize =
        router.update_environment("pixel-9", "vulkan-532.0", 120.0, "build-047");
    assert_eq!(evicted_hz, 1);
    let key_120: WinnerCacheKey = router.cache_key_for(SceneProfile::Game3d);
    router.get_mut_winner_cache().record(
        key_120,
        WinnerCacheEntry::new(RenderBackendCandidate::Software, 350, 5.0, 6.0, 0.0, 8.0),
    );
    let evicted_build: usize =
        router.update_environment("pixel-9", "vulkan-532.0", 120.0, "build-048");
    assert_eq!(evicted_build, 1);
    let single_profile: HostCapabilityProfile = HostCapabilityProfile::single_channel(
        PlatformKind::MiniApp,
        RenderBackendCandidate::Software,
        GraphicsBackend::Canvas2d,
    );
    let mut single_router: AdaptiveRenderRouter =
        AdaptiveRenderRouter::new(AdaptiveRouterConfig::default(), single_profile, 60.0);
    let single_dec: AdaptiveDecision =
        single_router.select_startup_candidate(SceneProfile::StaticUi);
    assert_eq!(
        single_dec.get_kind(),
        AdaptiveDecisionKind::LockedSingleChannel
    );
    assert!(
        single_router
            .should_trigger_probe(true, 1.0, 16.67, 10_000)
            .is_err()
    );
    assert_eq!(single_router.get_probe_runs(), 0);
}

#[test]
fn adaptive_router_visual_equivalence_and_simulated_profile_gate() {
    let mut gpu_cap: CandidateCapabilities = CandidateCapabilities::supported_equivalent(
        RenderBackendCandidate::GpuDirect,
        GraphicsBackend::Vulkan,
        false,
    );
    let mut degraded_contract: VisualEquivalenceContract = VisualEquivalenceContract::strict();
    degraded_contract.set_blur_identical(false);
    gpu_cap.set_visual_contract(degraded_contract);
    assert_eq!(
        gpu_cap.passes_gate(&VisualEquivalenceContract::strict()),
        Err(VisualEquivalenceFailure::BackdropBlurMismatch)
    );
    let mut sim_cap: CandidateCapabilities = CandidateCapabilities::supported_equivalent(
        RenderBackendCandidate::GpuDirect,
        GraphicsBackend::Vulkan,
        false,
    );
    sim_cap.set_is_simulated_profile(true);
    sim_cap.set_direct_gpu_verified_on_device(false);
    assert_eq!(
        sim_cap.passes_gate(&VisualEquivalenceContract::strict()),
        Err(VisualEquivalenceFailure::UnverifiedSimulatedGpu)
    );
    let mut profile: HostCapabilityProfile = HostCapabilityProfile::from_platform(
        PlatformKind::Android,
        PlatformCapabilities::for_platform(PlatformKind::Android),
    );
    profile.get_mut_candidates()[0] = gpu_cap;
    let mut router: AdaptiveRenderRouter =
        AdaptiveRenderRouter::new(AdaptiveRouterConfig::default(), profile, 120.0);
    let start: AdaptiveDecision = router.select_startup_candidate(SceneProfile::StaticUi);
    assert_ne!(
        start.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
}

#[test]
fn adaptive_router_runtime_bounded_queue_drop_oldest_and_headroom_gated_probing() {
    let mut queue: BoundedTelemetryQueue = BoundedTelemetryQueue::with_capacity(4);
    for idx in 0_u64..6_u64 {
        let mut sample: TelemetrySample = TelemetrySample::default();
        sample.set_frame_index(idx);
        sample.set_present_outcome(SurfacePresentOutcome::Submitted);
        sample.set_present_interval_ms(6.0 + (idx as f64));
        sample.set_present_timing_source(PresentTimingSource::CompositorMeasured);
        sample.set_missed_deadline(idx >= 3);
        sample.set_input_latency_measured(true);
        sample.set_input_to_present_ms(9.0 + (idx as f64));
        sample.set_display_mode_hz(144.0);
        let pushed_without_drop: bool = queue.push(sample);
        if idx < 4 {
            assert!(pushed_without_drop);
        } else {
            assert!(!pushed_without_drop);
        }
    }
    assert_eq!(queue.get_len(), 4);
    assert_eq!(queue.get_dropped_oldest_count(), 2);
    let agg: AggregatedTelemetryWindow = queue.aggregate_and_drain();
    assert_eq!(agg.get_sample_count(), 4);
    assert_eq!(agg.get_presented_frames(), 4);
    assert_eq!(agg.get_missed_deadline_frames(), 3);
    assert!(agg.get_has_compositor_timing());
    assert!(agg.get_has_input_latency());
    assert!(agg.get_present_p95_ms() >= agg.get_present_p50_ms());
    assert_eq!(queue.get_len(), 0);
    let profile: HostCapabilityProfile = HostCapabilityProfile::from_platform(
        PlatformKind::MacOs,
        PlatformCapabilities::for_platform(PlatformKind::MacOs),
    );
    let mut router: AdaptiveRenderRouter =
        AdaptiveRenderRouter::new(AdaptiveRouterConfig::default(), profile, 144.0);
    assert!(
        router
            .should_trigger_probe(true, 1.0, TARGET_FRAME_INTERVAL_144HZ_MS, 1000)
            .is_err()
    );
    for idx in 0_u64..6_u64 {
        let mut sample: TelemetrySample = TelemetrySample::default();
        sample.set_frame_index(idx);
        sample.set_present_outcome(SurfacePresentOutcome::Submitted);
        sample.set_missed_deadline(true);
        sample.set_display_mode_hz(144.0);
        let _: bool = router.record_runtime_sample(sample);
    }
    assert!(!router.has_probe_headroom(false, 6.5, TARGET_FRAME_INTERVAL_144HZ_MS));
    assert!(
        router
            .should_trigger_probe(false, 6.5, TARGET_FRAME_INTERVAL_144HZ_MS, 2000)
            .is_err()
    );
    assert_eq!(router.get_probe_skips_no_headroom(), 1);
    assert_eq!(router.get_probe_runs(), 0);
    assert!(router.has_probe_headroom(false, 4.0, TARGET_FRAME_INTERVAL_144HZ_MS));
    let probe_ok: Result<ProbeTriggerReason, &'static str> =
        router.should_trigger_probe(false, 4.0, TARGET_FRAME_INTERVAL_144HZ_MS, 2100);
    assert_eq!(probe_ok, Ok(ProbeTriggerReason::SustainedDeadlineMiss));
    assert_eq!(router.get_probe_runs(), 1);
}

#[test]
fn adaptive_router_selection_recommend_only_vs_auto_switch_hybrid_gate_and_dwell() {
    let profile: HostCapabilityProfile = HostCapabilityProfile::from_platform(
        PlatformKind::Windows,
        PlatformCapabilities::for_platform(PlatformKind::Windows),
    );
    let mut shadow_router: AdaptiveRenderRouter =
        AdaptiveRenderRouter::new(AdaptiveRouterConfig::default(), profile.clone(), 144.0);
    let _: AdaptiveDecision = shadow_router.select_startup_candidate(SceneProfile::RouteTransition);
    assert_eq!(
        shadow_router.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    let cur_score: CandidateScore = CandidateScore::from_metrics(
        RenderBackendCandidate::GpuDirect,
        SceneProfile::RouteTransition,
        hz_to_millihz(144.0),
        (0.20, 10.5, 12.0, 14.0),
        60,
    );
    let wrong_scene: CandidateScore = CandidateScore::from_metrics(
        RenderBackendCandidate::Software,
        SceneProfile::StaticUi,
        hz_to_millihz(144.0),
        (0.0, 3.0, 4.0, 5.0),
        60,
    );
    assert_eq!(
        shadow_router
            .evaluate_candidates(cur_score, wrong_scene, 1000)
            .get_kind(),
        AdaptiveDecisionKind::KeepCurrent
    );
    let mut bad_hybrid: CandidateScore = CandidateScore::from_metrics(
        RenderBackendCandidate::Hybrid,
        SceneProfile::RouteTransition,
        hz_to_millihz(144.0),
        (0.0, 3.0, 4.0, 5.0),
        60,
    );
    let _: &mut CandidateScore = bad_hybrid.set_hybrid_net_gain_ms(0.0);
    assert_eq!(
        shadow_router
            .evaluate_candidates(cur_score, bad_hybrid, 1100)
            .get_kind(),
        AdaptiveDecisionKind::KeepCurrent
    );
    let better_sw: CandidateScore = CandidateScore::from_metrics(
        RenderBackendCandidate::Software,
        SceneProfile::RouteTransition,
        hz_to_millihz(144.0),
        (0.0, 3.5, 4.2, 5.0),
        60,
    );
    assert_eq!(
        shadow_router
            .evaluate_candidates(cur_score, better_sw, 1200)
            .get_kind(),
        AdaptiveDecisionKind::KeepCurrent
    );
    assert_eq!(
        shadow_router
            .evaluate_candidates(cur_score, better_sw, 1300)
            .get_kind(),
        AdaptiveDecisionKind::KeepCurrent
    );
    let rec_dec: AdaptiveDecision = shadow_router.evaluate_candidates(cur_score, better_sw, 1400);
    assert_eq!(rec_dec.get_kind(), AdaptiveDecisionKind::RecommendSwitch);
    assert!(!rec_dec.get_applied());
    assert_eq!(
        shadow_router.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    assert_eq!(
        rec_dec.get_recommended_candidate(),
        RenderBackendCandidate::Software
    );
    assert_eq!(shadow_router.get_recommendations_logged(), 1);
    let mut live_cfg: AdaptiveRouterConfig = AdaptiveRouterConfig::default();
    live_cfg.set_switch_mode(AdaptiveSwitchMode::AutoSwitch);
    let mut live_router: AdaptiveRenderRouter = AdaptiveRenderRouter::new(live_cfg, profile, 144.0);
    let _: AdaptiveDecision = live_router.select_startup_candidate(SceneProfile::RouteTransition);
    let _: AdaptiveDecision = live_router.evaluate_candidates(cur_score, better_sw, 1000);
    let _: AdaptiveDecision = live_router.evaluate_candidates(cur_score, better_sw, 1100);
    let go_dec: AdaptiveDecision = live_router.evaluate_candidates(cur_score, better_sw, 1200);
    assert_eq!(go_dec.get_kind(), AdaptiveDecisionKind::BeginHandoff);
    assert!(go_dec.get_applied());
    live_router.set_last_switch_ms(1200);
    live_router.set_has_switched_once(true);
    live_router.set_cooldown_until_ms(4200);
    let dwell_blocked: AdaptiveDecision =
        live_router.evaluate_candidates(cur_score, better_sw, 2000);
    assert_eq!(dwell_blocked.get_kind(), AdaptiveDecisionKind::KeepCurrent);
    assert!(!dwell_blocked.get_applied());
}

#[test]
fn handoff_coordinator_frame_boundary_commit_aborts_deferred_release_and_state_invariance() {
    let profile: HostCapabilityProfile = HostCapabilityProfile::from_platform(
        PlatformKind::MacOs,
        PlatformCapabilities::for_platform(PlatformKind::MacOs),
    );
    let mut config_spec: AdaptiveRouterConfig = AdaptiveRouterConfig::default();
    config_spec.set_switch_mode(AdaptiveSwitchMode::AutoSwitch);
    let mut router: AdaptiveRenderRouter = AdaptiveRenderRouter::new(config_spec, profile, 144.0);
    let _: AdaptiveDecision = router.select_startup_candidate(SceneProfile::SmoothScroll);
    let state_before: RuntimeStateSnapshot =
        RuntimeStateSnapshot::new(0.0, 420.5, 99, 17, 5, 12_345_678, 144.0);
    router
        .begin_seamless_handoff(
            RenderBackendCandidate::Software,
            (1920, 1080, 2.0, 42),
            1000,
            state_before,
        )
        .unwrap();
    assert_eq!(router.get_handoff().get_stage(), HandoffStage::WarmingUp);
    assert!(router.get_handoff().get_old_resources_retained());
    assert_eq!(
        router.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    assert_eq!(
        router.get_mut_handoff().step_warmup(1.0, true, 1007),
        Ok(HandoffStage::WarmingUp)
    );
    assert_eq!(
        router.get_mut_handoff().step_warmup(1.0, true, 1014),
        Ok(HandoffStage::WarmingUp)
    );
    assert_eq!(
        router.get_mut_handoff().step_warmup(1.0, true, 1021),
        Ok(HandoffStage::ReadyForBoundary)
    );
    let stale_frame: HandoffFrameDescriptor =
        HandoffFrameDescriptor::new(1920, 1080, 2.0, 41, 3.2, 6.94, true);
    let sw_score: CandidateScore = CandidateScore::from_metrics(
        RenderBackendCandidate::Software,
        SceneProfile::SmoothScroll,
        hz_to_millihz(144.0),
        (0.0, 3.2, 4.0, 5.0),
        30,
    );
    let stale_dec: AdaptiveDecision =
        router.commit_handoff_at_boundary(stale_frame, (1920, 1080, 2.0, 42), 10, 1028, sw_score);
    assert_eq!(stale_dec.get_kind(), AdaptiveDecisionKind::AbortHandoff);
    assert_eq!(
        router.get_handoff().last_abort_reason_value(),
        Some(HandoffAbortReason::StaleSceneVersion)
    );
    assert_eq!(
        router.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    assert_eq!(router.get_handoff().get_abort_count(), 1);
    router
        .begin_seamless_handoff(
            RenderBackendCandidate::Software,
            (1920, 1080, 2.0, 43),
            2000,
            state_before,
        )
        .unwrap();
    assert_eq!(
        router.get_mut_handoff().step_warmup(1.0, true, 2600),
        Err(HandoffAbortReason::TimedOut)
    );
    assert_eq!(router.get_handoff().get_abort_count(), 2);
    router
        .begin_seamless_handoff(
            RenderBackendCandidate::Software,
            (1920, 1080, 2.0, 44),
            3000,
            state_before,
        )
        .unwrap();
    for step_idx in 0_u64..3_u64 {
        let _: Result<HandoffStage, HandoffAbortReason> =
            router
                .get_mut_handoff()
                .step_warmup(0.9, true, 3007 + step_idx * 7);
    }
    let valid_frame: HandoffFrameDescriptor =
        HandoffFrameDescriptor::new(1920, 1080, 2.0, 44, 3.1, 6.94, true);
    let commit_dec: AdaptiveDecision =
        router.commit_handoff_at_boundary(valid_frame, (1920, 1080, 2.0, 44), 55, 3030, sw_score);
    assert_eq!(commit_dec.get_kind(), AdaptiveDecisionKind::CommitHandoff);
    assert_eq!(
        router.get_active_candidate(),
        RenderBackendCandidate::Software
    );
    assert_eq!(
        router.get_handoff().get_stage(),
        HandoffStage::AwaitingPresentConfirmation
    );
    assert!(router.get_handoff().get_old_resources_retained());
    assert!(
        !router
            .get_mut_handoff()
            .confirm_post_handoff_present(true, 54)
    );
    assert!(router.get_handoff().get_old_resources_retained());
    assert!(
        router
            .get_mut_handoff()
            .confirm_post_handoff_present(true, 55)
    );
    assert!(!router.get_handoff().get_old_resources_retained());
    assert_eq!(router.get_handoff().get_stage(), HandoffStage::Committed);
    assert_eq!(router.get_handoff().get_seamless_success_count(), 1);
    let state_after: RuntimeStateSnapshot =
        RuntimeStateSnapshot::new(0.0, 420.5, 99, 17, 5, 12_345_678, 144.0);
    assert!(
        router
            .get_handoff()
            .get_preserved_state()
            .is_preserved_by(&state_after)
    );
    let lowered_hz: RuntimeStateSnapshot =
        RuntimeStateSnapshot::new(0.0, 420.5, 99, 17, 5, 12_345_678, 60.0);
    assert!(
        !router
            .get_handoff()
            .get_preserved_state()
            .is_preserved_by(&lowered_hz)
    );
}

#[test]
fn adaptive_router_fault_handling_device_loss_no_blank_and_excluded_from_seamless() {
    let profile: HostCapabilityProfile = HostCapabilityProfile::from_platform(
        PlatformKind::Android,
        PlatformCapabilities::for_platform(PlatformKind::Android),
    );
    let mut router: AdaptiveRenderRouter =
        AdaptiveRenderRouter::new(AdaptiveRouterConfig::default(), profile, 120.0);
    let _: AdaptiveDecision = router.select_startup_candidate(SceneProfile::Game2d);
    assert_eq!(
        router.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    let lost_dec: AdaptiveDecision = router.handle_fault(FaultEventKind::DeviceLost, true, 500);
    assert_eq!(lost_dec.get_kind(), AdaptiveDecisionKind::FaultFailover);
    assert!(lost_dec.get_applied());
    assert!(lost_dec.get_preserve_last_valid_frame());
    assert_eq!(lost_dec.fault_tag_value(), Some(FaultEventKind::DeviceLost));
    assert_ne!(
        router.get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    assert_eq!(router.get_fault_failover_count(), 1);
    assert_eq!(router.get_handoff().get_seamless_success_count(), 0);
    let surf_dec: AdaptiveDecision =
        router.handle_fault(FaultEventKind::SurfaceDestroyed, false, 600);
    assert!(!surf_dec.get_preserve_last_valid_frame());
    assert_eq!(
        surf_dec.fault_tag_value(),
        Some(FaultEventKind::SurfaceDestroyed)
    );
    let drv_dec: AdaptiveDecision = router.handle_fault(FaultEventKind::DriverSuspended, true, 700);
    assert_eq!(
        drv_dec.fault_tag_value(),
        Some(FaultEventKind::DriverSuspended)
    );
    let therm_dec: AdaptiveDecision =
        router.handle_fault(FaultEventKind::ThermalThrottled, true, 800);
    assert_eq!(
        therm_dec.fault_tag_value(),
        Some(FaultEventKind::ThermalThrottled)
    );
    assert_eq!(router.get_tagged_fault_events().len(), 4);
    assert_eq!(router.get_handoff().get_seamless_success_count(), 0);
}

#[test]
fn hybrid_renderer_sparse_effect_partition_zero_full_frame_cpu_and_net_gain() {
    let mut dl_gpu_only: DisplayList = DisplayList::default();
    dl_gpu_only.reset(Size::new(400.0, 300.0), 1.0);
    dl_gpu_only.push(DrawCommand::Clear(COLOR_WHITE));
    dl_gpu_only.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(20.0, 20.0, 160.0, 80.0),
        color: Color::hex(0x2563EB),
        radius: CornerRadius::all(8.0),
        border: Border::default(),
    });
    let mut hybrid: HybridRenderer =
        HybridRenderer::with_backend(GraphicsBackend::Metal, 400, 300, RenderConfig::hybrid());
    let (batches_a, pixels_a): (usize, usize) =
        hybrid.render(&dl_gpu_only, DamageRegion::full()).unwrap();
    assert!(batches_a >= 1);
    assert!(pixels_a > 0);
    assert_eq!(hybrid.get_last_cpu_tile_count(), 0);
    assert_eq!(hybrid.get_last_cpu_upload_bytes(), 0);
    assert_eq!(hybrid.get_last_cpu_rasterized_pixels(), 0);
    assert!(hybrid.get_last_cpu_effect_regions().is_empty());
    let zero_gain: HybridNetGainEstimate = hybrid.evaluate_last_frame_net_gain(3.0, 6.0, 0.0, 3.0);
    assert!(!zero_gain.get_should_use_hybrid());
    assert!(zero_gain.get_net_gain_ms() <= 0.0);
    assert_eq!(
        zero_gain.get_recommended_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    let mut dl_sparse: DisplayList = DisplayList::default();
    dl_sparse.reset(Size::new(400.0, 300.0), 1.0);
    dl_sparse.push(DrawCommand::Clear(COLOR_WHITE));
    dl_sparse.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(10.0, 10.0, 380.0, 280.0),
        color: Color::hex(0xF8FAFC),
        radius: CornerRadius::all(6.0),
        border: Border::default(),
    });
    dl_sparse.push(DrawCommand::BackdropBlur {
        rect: Rect::new(40.0, 40.0, 80.0, 40.0),
        radius: CornerRadius::all(8.0),
        blur_radius: 6.0,
    });
    let (_, _): (usize, usize) = hybrid.render(&dl_sparse, DamageRegion::full()).unwrap();
    assert_eq!(hybrid.get_last_cpu_effect_regions().len(), 1);
    assert!(hybrid.get_last_cpu_tile_count() >= 1);
    let full_frame_bytes: usize = 400 * 300 * 4;
    assert!(hybrid.get_last_cpu_upload_bytes() > 0);
    assert!(hybrid.get_last_cpu_upload_bytes() < full_frame_bytes / 10);
    let sparse_gain: HybridNetGainEstimate =
        hybrid.evaluate_last_frame_net_gain(8.0, 7.5, 1.5, 2.0);
    assert!(sparse_gain.get_should_use_hybrid());
    assert!(sparse_gain.get_net_gain_ms() > 0.0);
    assert_eq!(
        sparse_gain.get_recommended_candidate(),
        RenderBackendCandidate::Hybrid
    );
    let broad_regions: Vec<Rect> = vec![Rect::new(0.0, 0.0, 380.0, 280.0)];
    let broad_gain: HybridNetGainEstimate =
        estimate_hybrid_net_gain(400, 300, &broad_regions, 8.0, 5.0, 4.0, 2.0);
    assert!(!broad_gain.get_should_use_hybrid());
    assert!(broad_gain.get_net_gain_ms() < 0.0);
    assert_eq!(
        broad_gain.get_recommended_candidate(),
        RenderBackendCandidate::Software
    );
}

#[test]
fn renderer_adaptive_config_alignment_and_truthful_frame_metrics() {
    let shadow_cfg: RenderConfig = RenderConfig::adaptive();
    assert_eq!(shadow_cfg.get_mode(), RenderMode::Auto);
    assert!(shadow_cfg.get_direct_gpu_present());
    assert_eq!(
        shadow_cfg.get_adaptive_switch_mode(),
        AdaptiveSwitchMode::RecommendOnly
    );
    let _: AdaptiveSwitchMode = shadow_cfg.get_adaptive_switch_mode();
    assert!(RenderBackendCandidate::GpuDirect.is_direct_gpu());
    assert!(!RenderBackendCandidate::GpuUpload.is_direct_gpu());
    assert!(!RenderBackendCandidate::Software.is_direct_gpu());
    let auto_cfg: RenderConfig = RenderConfig::adaptive_auto_switch();
    assert_eq!(
        auto_cfg.get_adaptive_switch_mode(),
        AdaptiveSwitchMode::AutoSwitch
    );
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(PlatformKind::MacOs);
    let mut renderer: Renderer =
        Renderer::with_display_hz(PlatformKind::MacOs, caps, 320, 200, shadow_cfg, 144.0);
    assert_eq!(
        renderer.adaptive_router_snapshot().get_active_candidate(),
        RenderBackendCandidate::GpuDirect
    );
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let box_node: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(60.0))
            .background(Color::hex(0x2563EB)),
    );
    tree.append_child(root, box_node);
    let mut layout: LayoutEngine = LayoutEngine::default();
    let lstats: LayoutStats = layout.compute(&mut tree, Size::new(320.0, 200.0));
    let _: FrameStats = renderer
        .render_frame(
            &tree,
            Size::new(320.0, 200.0),
            1.0,
            COLOR_WHITE,
            lstats,
            DamageRegion::full(),
        )
        .unwrap();
    let metrics: AdaptiveFrameMetrics = renderer.get_last_adaptive_metrics();
    assert!(!metrics.get_cpu_mirror_active());
    assert_eq!(metrics.get_upload_strategy(), UploadStrategy::DirectGpu);
    assert_eq!(metrics.get_texture_upload_bytes(), 0);
    assert!((metrics.get_target_frame_interval_ms() - TARGET_FRAME_INTERVAL_144HZ_MS).abs() < 1e-6);
    assert!(metrics.get_gpu_exec_ms().is_unobservable());
    renderer.apply_adaptive_candidate(PlatformKind::MacOs, caps, RenderBackendCandidate::Software);
    assert_eq!(renderer.get_active_mode(), RenderMode::Software);
    assert!(!renderer.get_config().get_direct_gpu_present());
}

#[test]
fn dirty_rect_strategy_and_mobile_telemetry_bridge_into_unified_adaptive_metrics() {
    let empty_set: DirtyRectSet = DirtyRectSet::default();
    assert_eq!(empty_set.upload_strategy(1080, 2400), UploadStrategy::None);
    assert_eq!(
        empty_set.mobile_upload_strategy(1080, 2400),
        MobileUploadStrategy::None
    );
    let mut multi: DirtyRectSet = DirtyRectSet::default();
    multi.add_rect_clamped(Rect::new(0.0, 0.0, 64.0, 64.0), 1080, 2400);
    multi.add_rect_clamped(Rect::new(900.0, 2200.0, 64.0, 64.0), 1080, 2400);
    assert_eq!(multi.upload_strategy(1080, 2400), UploadStrategy::MultiRect);
    assert_eq!(
        multi.mobile_upload_strategy(1080, 2400),
        MobileUploadStrategy::MultiRect
    );
    let mut clustered: DirtyRectSet = DirtyRectSet::default();
    clustered.add_rect_clamped(Rect::new(100.0, 100.0, 80.0, 80.0), 1080, 2400);
    clustered.add_rect_clamped(Rect::new(170.0, 100.0, 80.0, 80.0), 1080, 2400);
    assert_eq!(
        clustered.upload_strategy(1080, 2400),
        UploadStrategy::MergedBbox
    );
    assert_eq!(
        clustered.mobile_upload_strategy(1080, 2400),
        MobileUploadStrategy::MergedBbox
    );
    let full: DirtyRectSet = DirtyRectSet::full();
    assert_eq!(full.upload_strategy(1080, 2400), UploadStrategy::FullFrame);
    assert_eq!(
        full.mobile_upload_strategy(1080, 2400),
        MobileUploadStrategy::FullFrame
    );
    let mut mobile_real: MobilePresentTelemetry = MobilePresentTelemetry::default();
    mobile_real.set_active_path(MobilePresentPath::GpuDirect);
    mobile_real.set_upload_strategy(MobileUploadStrategy::DirectGpu);
    mobile_real.set_cpu_mirror_active(false);
    mobile_real.set_timing_source(MobilePresentTimingSource::CompositorMeasured);
    mobile_real.set_is_simulator(false);
    mobile_real.set_display_mode_hz(144.0);
    mobile_real.set_actual_presented_frames(12);
    mobile_real.set_upload_bytes_last_frame(0);
    let mut metrics_real: AdaptiveFrameMetrics = AdaptiveFrameMetrics::default();
    metrics_real.apply_mobile_telemetry(&mobile_real);
    assert!(!metrics_real.get_cpu_mirror_active());
    assert_eq!(
        metrics_real.get_upload_strategy(),
        UploadStrategy::DirectGpu
    );
    assert_eq!(
        metrics_real.get_present_timing_source(),
        PresentTimingSource::CompositorMeasured
    );
    assert_eq!(
        metrics_real.get_actual_presented_new_frames(),
        ObservableMetric::Measured(12)
    );
    assert!(
        (metrics_real.get_target_frame_interval_ms() - TARGET_FRAME_INTERVAL_144HZ_MS).abs() < 1e-6
    );
    let mut mobile_sim: MobilePresentTelemetry = mobile_real;
    mobile_sim.set_is_simulator(true);
    let mut metrics_sim: AdaptiveFrameMetrics = AdaptiveFrameMetrics::default();
    metrics_sim.apply_mobile_telemetry(&mobile_sim);
    assert!(
        metrics_sim
            .get_actual_present_interval_p50_ms()
            .is_unobservable()
    );
    assert!(
        metrics_sim
            .get_actual_present_interval_p95_ms()
            .is_unobservable()
    );
    assert!(
        metrics_sim
            .get_actual_present_interval_p99_ms()
            .is_unobservable()
    );
    let mut term_tel: TerminalNonGpuTelemetry = TerminalNonGpuTelemetry::default();
    term_tel.set_gpu_routing_opted_out(true);
    term_tel.set_uses_screen_hz(false);
    term_tel.set_input_to_output_ms(Some(1.8));
    term_tel.set_unchanged_frame_skipped(false);
    let mut metrics_term: AdaptiveFrameMetrics = AdaptiveFrameMetrics::default();
    metrics_term.apply_terminal_telemetry(&term_tel);
    assert!(metrics_term.get_display_mode_hz().is_unobservable());
    assert_eq!(
        metrics_term.get_present_timing_source(),
        PresentTimingSource::Unobservable
    );
    assert!(!metrics_term.get_cpu_mirror_active());
    assert_eq!(metrics_term.get_upload_strategy(), UploadStrategy::None);
    assert_eq!(
        metrics_term.get_input_to_present_latency_ms(),
        ObservableMetric::Measured(1.8)
    );
    let strict_gate: HostVisualEquivalenceGate = HostVisualEquivalenceGate {
        fonts_equivalent: true,
        layout_equivalent: true,
        color_equivalent: true,
        aa_equivalent: true,
        shadow_equivalent: true,
        blur_equivalent: true,
        visible_tiles_equivalent: true,
        media_quality_equivalent: true,
    };
    let sim_host_caps: HostChannelCapabilities = HostChannelCapabilities {
        host_name: "harmony-sim",
        supported_channels: vec![
            HostRenderChannel::GpuDirect,
            HostRenderChannel::SoftwareBuffer,
        ],
        preferred_channel: HostRenderChannel::GpuDirect,
        visual_equivalence: strict_gate,
        simulated_profile: true,
        direct_gpu_verified_on_device: false,
    };
    let host_profile: HostCapabilityProfile = HostCapabilityProfile::from_host_channel_capabilities(
        PlatformKind::HarmonyOs,
        &sim_host_caps,
    );
    assert!(
        host_profile
            .candidate_passes_gate(RenderBackendCandidate::GpuDirect)
            .is_err()
    );
    assert!(
        host_profile
            .candidate_passes_gate(RenderBackendCandidate::Software)
            .is_ok()
    );
    let single_host_caps: HostChannelCapabilities = HostChannelCapabilities {
        host_name: "miniapp-2d",
        supported_channels: vec![HostRenderChannel::Canvas2d],
        preferred_channel: HostRenderChannel::Canvas2d,
        visual_equivalence: strict_gate,
        simulated_profile: false,
        direct_gpu_verified_on_device: false,
    };
    let single_profile: HostCapabilityProfile =
        HostCapabilityProfile::from_host_channel_capabilities(
            PlatformKind::MiniApp,
            &single_host_caps,
        );
    assert!(single_profile.is_single_channel());
    let mut app_cfg: AppConfig = AppConfig::default();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(320, 200)
        .set_render(RenderConfig::adaptive());
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    assert_eq!(
        app.adaptive_switch_mode(),
        AdaptiveSwitchMode::RecommendOnly
    );
    app.set_adaptive_switch_mode(AdaptiveSwitchMode::AutoSwitch);
    assert_eq!(app.adaptive_switch_mode(), AdaptiveSwitchMode::AutoSwitch);
    assert_eq!(
        app.adaptive_router_snapshot().get_switch_mode(),
        AdaptiveSwitchMode::AutoSwitch
    );
    assert_eq!(
        app.adaptive_frame_metrics()
            .get_adaptive_router()
            .get_switch_mode(),
        AdaptiveSwitchMode::AutoSwitch
    );
}

#[test]
fn premultiplied_bilinear_image_filter_avoids_dark_edge_halo() {
    let src_bytes: Vec<u8> = vec![
        0, 0, 0, 0, 255, 220, 120, 255, 0, 0, 0, 0, 255, 220, 120, 255,
    ];
    let horiz: [u8; 4] = sample_bilinear_fixed(&src_bytes, (0, 2, 0, 256), (0, 1, 128));
    assert_eq!(horiz[3], 128);
    assert!(horiz[0] >= 250, "r={}", horiz[0]);
    assert!(horiz[1] >= 216, "g={}", horiz[1]);
    assert!(horiz[2] >= 116, "b={}", horiz[2]);
    let diag_src: Vec<u8> = vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 220, 120, 255];
    let diag: [u8; 4] = sample_bilinear_fixed(&diag_src, (0, 2, 128, 128), (0, 1, 128));
    assert!(diag[3] >= 60 && diag[3] <= 68, "a={}", diag[3]);
    assert!(diag[0] >= 250, "r={}", diag[0]);
    assert!(diag[1] >= 216, "g={}", diag[1]);
    assert!(diag[2] >= 116, "b={}", diag[2]);
    let img: ImageBuffer = ImageBuffer::new(2, 2, src_bytes);
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(20.0, 20.0), 2.0);
    display_list.push(DrawCommand::Clear(Color::rgb(255, 255, 255)));
    display_list.push(DrawCommand::Image {
        rect: Rect::new(2.0, 2.0, 16.0, 16.0),
        buffer: img,
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(40, 40, RenderConfig::software());
    let _: (usize, usize) = renderer.render(&display_list, DamageRegion::full());
    let target_framebuffer: &Framebuffer = renderer.get_framebuffer();
    let pixels: &[u8] = target_framebuffer.get_pixels().as_slice();
    let fb_w: usize = target_framebuffer.get_width() as usize;
    for pos_y in 6_u32..34_u32 {
        for pos_x in 6_u32..34_u32 {
            let idx: usize = ((pos_y as usize) * fb_w + (pos_x as usize)) * 4;
            let red_val: u8 = pixels[idx];
            let green_val: u8 = pixels[idx + 1];
            let blue_val: u8 = pixels[idx + 2];
            assert!(
                red_val >= 250 && green_val >= 215 && blue_val >= 115,
                "dark fringe pixel at ({pos_x},{pos_y}): rgba=({red_val},{green_val},{blue_val},{})",
                pixels[idx + 3]
            );
        }
    }
}

#[test]
fn exact_physical_viewport_preserves_fractional_and_high_dpr_without_truncation() {
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(1280, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let cases: [(u32, u32, f32); 7] = [
        (1280, 800, 1.0),
        (1600, 1000, 1.25),
        (1920, 1200, 1.5),
        (2560, 1600, 2.0),
        (1080, 2400, 2.625),
        (1170, 2532, 3.0),
        (2200, 1650, 5.5),
    ];
    for (phys_w, phys_h, dpr) in cases {
        app.set_exact_physical_viewport(phys_w, phys_h, dpr);
        let ws: WindowState = app.get_window_state();
        assert_eq!(ws.get_physical_width(), phys_w);
        assert_eq!(ws.get_physical_height(), phys_h);
        assert!((ws.get_scale_factor() - dpr).abs() < 0.001);
        let _: FrameStats = app.step_frame().unwrap();
        let target_framebuffer: &Framebuffer = app.get_renderer().framebuffer().unwrap();
        assert_eq!(target_framebuffer.get_width(), phys_w);
        assert_eq!(target_framebuffer.get_height(), phys_h);
    }
}

#[test]
fn gles3_ui_shaders_declare_highp_int_and_sampler_and_direct_gpu_honors_text_align_and_blur_cutoff()
{
    assert!(GLSL_ES3_UI_VERTEX_SHADER.contains("precision highp int;"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("precision highp int;"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("precision highp sampler2D;"));
    assert!(GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER.contains("precision highp int;"));
    assert!(GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER.contains("precision highp sampler2D;"));
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(360.0, 200.0), 4.0);
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 360.0, 200.0),
        color: Color::rgb(250, 250, 250),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    display_list.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 0.0, 360.0, 56.0),
        radius: CornerRadius::default(),
        blur_radius: 12.0,
    });
    let mut centered_style: TextStyle = TextStyle::default();
    centered_style
        .set_font_size(16.0)
        .set_align(TextAlign::Center)
        .set_color(Color::rgb(17, 24, 39));
    display_list.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 16.0, 320.0, 28.0),
        text: "Hi".to_string(),
        style: centered_style,
    });
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&display_list, Some(&mut atlas), None, 0);
    assert_eq!(batch.get_backdrop_blurs().len(), 1);
    assert_eq!(batch.get_backdrop_blurs()[0].get_layer_id(), 0);
    assert!(batch.get_draw_ranges().len() >= 2);
    assert_eq!(batch.get_draw_ranges()[0].get_layer_id(), 0);
    assert_eq!(batch.get_draw_ranges().last().unwrap().get_layer_id(), 1);
    let glyph_prims: Vec<&GpuPrimitiveInstance> = batch
        .get_primitives()
        .iter()
        .filter(|point_val: &&GpuPrimitiveInstance| {
            (point_val.get_kind_flags() & 0xF) == (PrimKind::GlyphAlpha8 as u32)
        })
        .collect();
    assert_eq!(glyph_prims.len(), 2);
    let first_x: f32 = glyph_prims[0].get_rect()[0];
    assert!(
        first_x > 200.0,
        "centered text at 4x scale should offset right of left edge, got x={first_x}"
    );
}

#[test]
fn gpu_line_primitive_pads_quad_symmetrically_and_canvas_attenuates_ancestor_opacity() {
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(64.0, 64.0), 2.0);
    display_list.push(DrawCommand::Line {
        from: Point::new(10.0, 20.0),
        to: Point::new(26.0, 20.0),
        color: Color::rgb(39, 39, 42),
        width: 2.0,
    });
    let batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&display_list, None, None, 0);
    assert_eq!(batch.get_primitives().len(), 1);
    let prim: GpuPrimitiveInstance = batch.get_primitives()[0];
    assert_eq!(prim.prim_kind(), PrimKind::VectorShape);
    assert_eq!(prim.clip_or_sub_kind(), VectorSubKind::Line as u16);
    let rect: [f32; 4] = prim.get_rect();
    assert!(
        rect[1] <= 36.6 && (rect[1] + rect[3]) >= 43.4,
        "horizontal GPU line quad must pad symmetrically above and below y=40px, got {rect:?}"
    );
    assert!(
        rect[0] <= 16.6 && (rect[0] + rect[2]) >= 55.4,
        "horizontal GPU line quad must pad round caps past x=[20, 52], got {rect:?}"
    );
    let uv: [u16; 4] = prim.get_uv_rect();
    assert!(
        (uv[1] as i32 - 32768).abs() <= 64 && (uv[3] as i32 - 32768).abs() <= 64,
        "horizontal line endpoints must center vertically at uv.y ~= 0.5, got {uv:?}"
    );

    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.get_node_mut(root)
        .unwrap()
        .get_mut_style()
        .get_mut_layout()
        .set_width(Length::Number(120.0))
        .set_height(Length::Number(80.0));
    let mut wrap_style: Style = Style::default();
    wrap_style
        .get_mut_layout()
        .set_width(Length::Number(100.0))
        .set_height(Length::Number(60.0));
    wrap_style.get_mut_paint().set_opacity(0.25);
    let wrapper: NodeId = tree.create_view(wrap_style);
    tree.append_child(root, wrapper);
    let mut canvas_style: Style = Style::default();
    canvas_style
        .get_mut_layout()
        .set_width(Length::Number(100.0))
        .set_height(Length::Number(60.0));
    let paint_opaque: CanvasDrawCallback =
        Rc::new(RefCell::new(move |bounds: Rect, out: &mut DisplayList| {
            out.push(DrawCommand::FillRoundedRect {
                rect: bounds,
                color: Color::rgba(255, 255, 255, 255),
                radius: CornerRadius::default(),
                border: Border::default(),
            });
        }));
    let canvas_id: NodeId = tree.create_canvas(canvas_style, paint_opaque);
    tree.append_child(wrapper, canvas_id);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_engine.compute(&mut tree, Size::new(120.0, 80.0));
    let mut out_dl: DisplayList = DisplayList::default();
    PaintPass::build(
        &tree,
        Size::new(120.0, 80.0),
        1.0,
        COLOR_TRANSPARENT,
        &mut out_dl,
    );
    let fill_alpha: Option<u8> =
        out_dl
            .get_commands()
            .iter()
            .find_map(|char_item: &DrawCommand| {
                if let DrawCommand::FillRoundedRect { color, .. } = char_item {
                    Some(color.get_alpha())
                } else {
                    None
                }
            });
    assert_eq!(fill_alpha, Some(64));
}

#[test]
fn flex_row_min_height_and_boxed_text_and_direct_gpu_tight_line_height_vertically_center_text() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.get_node_mut(root)
        .unwrap()
        .get_mut_style()
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Number(320.0))
        .set_height(Length::Number(240.0));
    let mut row_st: Style = Style::default();
    row_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Percent(100.0))
        .set_min_height(Length::Number(36.0))
        .set_align_items(AlignItems::Center)
        .set_padding(Edges::symmetric(4.0, 8.0));
    row_st
        .get_mut_paint()
        .set_background(Some(Color::rgb(24, 24, 27)));
    let row_id: NodeId = tree.create_view(row_st);
    let mut lbl_st: Style = Style::default();
    lbl_st
        .get_mut_text()
        .set_font_size(12.5)
        .set_line_height(1.25);
    let lbl_id: NodeId = tree.create_text("Sidebar Active Item".to_string(), lbl_st);
    tree.append_child(row_id, lbl_id);
    let mut boxed_txt_st: Style = Style::default();
    boxed_txt_st
        .get_mut_layout()
        .set_width(Length::Number(140.0))
        .set_height(Length::Number(36.0));
    boxed_txt_st
        .get_mut_paint()
        .set_background(Some(Color::rgb(37, 99, 235)));
    boxed_txt_st
        .get_mut_text()
        .set_font_size(13.0)
        .set_line_height(1.25)
        .set_color(Color::rgb(255, 255, 255));
    let boxed_txt_id: NodeId = tree.create_text("Direct Pill".to_string(), boxed_txt_st);
    tree.append_children(root, &[row_id, boxed_txt_id]);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_engine.compute(&mut tree, Size::new(320.0, 240.0));
    let row_b: Rect = tree.node_screen_bounds(row_id).unwrap();
    let lbl_b: Rect = tree.node_screen_bounds(lbl_id).unwrap();
    assert!((row_b.get_height() - 36.0).abs() <= 0.5);
    let row_cy: f32 = row_b.get_y() + row_b.get_height() * 0.5;
    let lbl_cy: f32 = lbl_b.get_y() + lbl_b.get_height() * 0.5;
    assert!(
        (row_cy - lbl_cy).abs() <= 0.5,
        "min_height flex row must vertically center text child: row_cy={row_cy}, lbl_cy={lbl_cy}"
    );
    let mut display_list: DisplayList = DisplayList::default();
    PaintPass::build(
        &tree,
        Size::new(320.0, 240.0),
        2.0,
        COLOR_TRANSPARENT,
        &mut display_list,
    );
    let boxed_b: Rect = tree.node_screen_bounds(boxed_txt_id).unwrap();
    let boxed_cy: f32 = boxed_b.get_y() + boxed_b.get_height() * 0.5;
    let pill_run_rect: Rect = display_list
        .get_commands()
        .iter()
        .find_map(|char_item: &DrawCommand| match char_item {
            DrawCommand::TextRun { rect, text, .. } if text == "Direct Pill" => Some(*rect),
            _ => None,
        })
        .expect("boxed TextRun");
    let pill_cy: f32 = pill_run_rect.get_y() + pill_run_rect.get_height() * 0.5;
    assert!(
        (boxed_cy - pill_cy).abs() <= 0.75,
        "standalone backgrounded Text node must vertically center TextRun: boxed_cy={boxed_cy}, pill_cy={pill_cy}"
    );
    let mut gpu_dl: DisplayList = DisplayList::default();
    gpu_dl.reset(Size::new(120.0, 40.0), 2.0);
    let mut tight_ts: TextStyle = TextStyle::default();
    tight_ts.set_font_size(14.0).set_line_height(1.0);
    gpu_dl.push(DrawCommand::TextRun {
        rect: Rect::new(10.0, 12.0, 80.0, 14.0),
        text: "H".to_string(),
        style: tight_ts,
    });
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&gpu_dl, Some(&mut atlas), None, 0);
    assert_eq!(batch.get_primitives().len(), 1);
    let g_rect: [f32; 4] = batch.get_primitives()[0].get_rect();
    let line_cy_phys: f32 = (12.0 + 7.0) * 2.0;
    let glyph_cy_phys: f32 = g_rect[1] + g_rect[3] * 0.5;
    assert!(
        (glyph_cy_phys - line_cy_phys).abs() <= 1.0,
        "DirectGpu tight line_height glyph must center symmetrically: glyph_cy={glyph_cy_phys}, line_cy={line_cy_phys}"
    );
}

#[test]
fn text_selection_rects_are_continuous_flush_and_square_across_lines_and_spans() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.get_node_mut(root)
        .unwrap()
        .get_mut_style()
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Number(220.0))
        .set_height(Length::Number(240.0));
    let mut para_st: Style = Style::default().text_select(TextSelectMode::SelectAndCopy);
    para_st.get_mut_layout().set_width(Length::Number(180.0));
    para_st
        .get_mut_text()
        .set_font_size(14.0)
        .set_line_height(1.4);
    let para_text: String =
        "Selection highlight across multiple wrapped lines should be seamless without gaps or wavy corners".to_string();
    let para_len: usize = para_text.chars().count();
    let para_id: NodeId = tree.create_text(para_text, para_st);
    let mut span_row_st: Style = Style::default().text_select(TextSelectMode::SelectAndCopy);
    span_row_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Number(220.0));
    let span_row: NodeId = tree.create_view(span_row_st);
    let mut tok_st: Style = Style::default();
    tok_st
        .get_mut_text()
        .set_font_size(13.0)
        .set_line_height(1.62)
        .set_family(FontFamily::Monospace)
        .set_overflow(TextOverflow::Clip);
    let s0: NodeId = tree.create_text("let".to_string(), tok_st);
    let s1: NodeId = tree.create_text(" ".to_string(), tok_st);
    let s2: NodeId = tree.create_text("count".to_string(), tok_st);
    tree.append_children(span_row, &[s0, s1, s2]);
    tree.append_children(root, &[para_id, span_row]);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(220.0, 240.0));
    tree.set_text_selection(Some(SelectionState::new(para_id, 0, para_id, para_len)));
    for scale in [1.0_f32, 1.5, 2.0] {
        let mut display_list: DisplayList = DisplayList::default();
        PaintPass::build(
            &tree,
            Size::new(220.0, 240.0),
            scale,
            COLOR_TRANSPARENT,
            &mut display_list,
        );
        let expected_sel_color: Color = tree.effective_selection_color(para_id);
        let sel_rects: Vec<(Rect, CornerRadius)> = display_list
            .get_commands()
            .iter()
            .filter_map(|cmd: &DrawCommand| match cmd {
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    ..
                } if *color == expected_sel_color => Some((*rect, *radius)),
                _ => None,
            })
            .collect();
        assert!(
            sel_rects.len() >= 3,
            "expected multi-line selection rects at scale {scale}, got {}",
            sel_rects.len()
        );
        for &(red_val, rad) in sel_rects.iter() {
            assert_eq!(
                rad,
                CornerRadius::default(),
                "selection highlight rect {red_val:?} must have 0 corner radius to avoid wavy notches"
            );
        }
        for pair in sel_rects.windows(2) {
            let gap: f32 = (pair[1].0.get_y() - pair[0].0.bottom()).abs();
            assert!(
                gap <= 1e-3,
                "consecutive selection lines must be flush at scale {scale}: prev={:?}, next={:?}, gap={gap}",
                pair[0].0,
                pair[1].0
            );
        }
    }
    tree.set_text_selection(Some(SelectionState::new(s0, 1, s2, 3)));
    let mut dl_spans: DisplayList = DisplayList::default();
    PaintPass::build(
        &tree,
        Size::new(220.0, 240.0),
        2.0,
        COLOR_TRANSPARENT,
        &mut dl_spans,
    );
    let expected_span_color: Color = tree.effective_selection_color(s0);
    let span_rects: Vec<(Rect, CornerRadius)> = dl_spans
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect {
                rect,
                color,
                radius,
                ..
            } if *color == expected_span_color => Some((*rect, *radius)),
            _ => None,
        })
        .collect();
    assert_eq!(span_rects.len(), 3);
    for &(radius_val, rad) in span_rects.iter() {
        assert_eq!(rad, CornerRadius::default());
        assert!(radius_val.get_width() > 0.0);
    }
    for pair in span_rects.windows(2) {
        let h_gap: f32 = (pair[1].0.get_x() - pair[0].0.right()).abs();
        assert!(
            h_gap <= 1e-3,
            "adjacent selected spans must join flush horizontally: prev={:?}, next={:?}, gap={h_gap}",
            pair[0].0,
            pair[1].0
        );
    }
    let mut circle_dl: DisplayList = DisplayList::default();
    circle_dl.reset(Size::new(64.0, 64.0), 2.0);
    circle_dl.push(DrawCommand::Circle {
        center: Point::new(16.0, 16.0),
        radius: 4.0,
        color: Color::rgb(24, 24, 27),
    });
    let gpu_circle: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&circle_dl, None, None, 0);
    assert_eq!(gpu_circle.get_primitives().len(), 1);
    let c_prim: GpuPrimitiveInstance = gpu_circle.get_primitives()[0];
    let c_rect: [f32; 4] = c_prim.get_rect();
    assert!(
        c_rect[2] >= 18.5 && c_rect[3] >= 18.5,
        "GPU circle primitive must include symmetric AA quad padding: {c_rect:?}"
    );
    assert_ne!(
        c_prim.get_extra_param() & 0xFFFF,
        0,
        "GPU circle primitive must encode exact physical radius in extra_param"
    );
}

#[test]
fn paint_pass_emits_single_border_and_gpu_encodes_per_corner_rounded_clip() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default();
    root_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Number(200.0))
        .set_height(Length::Number(120.0))
        .set_padding(Edges::all(16.0));
    root_style.get_mut_paint().set_background(Some(COLOR_WHITE));
    tree.set_style(root, root_style);
    let mut box_style: Style = Style::default();
    box_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Number(160.0))
        .set_height(Length::Number(80.0))
        .set_overflow(Overflow::Hidden);
    box_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(40, 44, 52)))
        .set_border(Border::new(1.0, Color::rgb(62, 68, 81)))
        .set_radius(CornerRadius::all(6.0));
    let card_node: NodeId = tree.create_view(box_style);
    let mut header_style: Style = Style::default();
    header_style
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(28.0));
    header_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(33, 37, 43)));
    let header_node: NodeId = tree.create_view(header_style);
    let mut scroll_style: Style = Style::default();
    scroll_style
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_flex_grow(1.0);
    let scroll_node: NodeId = tree.create_scroll_view(scroll_style);
    let mut body_style: Style = Style::default();
    body_style
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(50.0));
    body_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(50, 56, 66)));
    let body_node: NodeId = tree.create_view(body_style);
    tree.append_child(scroll_node, body_node);
    tree.append_children(card_node, &[header_node, scroll_node]);
    tree.append_child(root, card_node);
    let viewport: Size = Size::new(200.0, 120.0);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_engine.compute(&mut tree, viewport);
    let mut display_list: DisplayList = DisplayList::default();
    PaintPass::build(&tree, viewport, 2.0, COLOR_WHITE, &mut display_list);
    let card_bounds: Rect = tree
        .get_node(card_node)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let border_strokes: usize = display_list
        .get_commands()
        .iter()
        .filter(|cmd: &&DrawCommand| {
            matches!(
                cmd,
                DrawCommand::FillRoundedRect { rect, border, .. }
                    if (*rect == card_bounds) && border.get_width() > 0.0
            )
        })
        .count();
    assert_eq!(
        border_strokes, 1,
        "clipped rounded container must emit its outer border strictly once, got {border_strokes}"
    );
    let direct_batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&display_list, None, None, 0);
    let header_prims: Vec<&GpuPrimitiveInstance> = direct_batch
        .get_primitives()
        .iter()
        .filter(|prim: &&GpuPrimitiveInstance| {
            let rect: [f32; 4] = prim.get_rect();
            (rect[1] - 34.0).abs() <= 1.0 && (rect[3] - 56.0).abs() <= 2.0
        })
        .collect();
    assert!(!header_prims.is_empty());
    let header_clip_corners: u32 = (header_prims[0].get_kind_flags() >> 6) & 0xF;
    assert_eq!(
        header_clip_corners, 0xF,
        "header quad inside PushRoundedClip must receive all 4 rounded clip corner bits"
    );
    let body_prims: Vec<&GpuPrimitiveInstance> = direct_batch
        .get_primitives()
        .iter()
        .filter(|prim: &&GpuPrimitiveInstance| {
            let rect: [f32; 4] = prim.get_rect();
            rect[1] >= 88.0 && (rect[1] + rect[3]) >= 188.0
        })
        .collect();
    assert!(!body_prims.is_empty());
    let body_clip_corners: u32 = (body_prims[0].get_kind_flags() >> 6) & 0xF;
    assert_eq!(
        body_clip_corners, 0xC,
        "nested scroll body touching bottom corners must retain BR|BL rounded clip bits (0xC), got {body_clip_corners:#x}"
    );
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Headless,
        400,
        240,
        RenderConfig::default(),
        false,
    );
    let _: (usize, usize) = hw.render(&display_list, DamageRegion::full()).unwrap();
    let has_hw_rounded_clip: bool = hw.active_batches_slice().iter().any(|batch: &GpuBatch| {
        batch
            .get_primitives()
            .iter()
            .any(|prim: &GpuPrimitiveInstance| ((prim.get_kind_flags() >> 6) & 0xF) != 0)
    });
    assert!(
        has_hw_rounded_clip,
        "HardwareRenderer must propagate rounded_clip_bits into GpuPrimitiveInstance"
    );
}

#[test]
fn shader_precompilation_compiles_all_four_programs_and_hits_warm_pso_cache() {
    let headless_first: ShaderPrecompileReport = precompile_shaders(GraphicsBackend::Headless);
    assert_eq!(headless_first.get_total_programs(), 4);
    assert_eq!(headless_first.get_ready_programs(), 4);
    assert!(headless_first.is_all_ready());
    for program in ShaderProgramId::all() {
        let entry: &ShaderProgramCacheEntry = headless_first
            .entry_for(program)
            .expect("missing shader precompile entry");
        assert!(entry.get_pipeline_ready());
        assert!(entry.get_source_bytes() > 64);
        assert_ne!(entry.get_source_hash(), 0);
    }
    let headless_second: ShaderPrecompileReport = precompile_shaders(GraphicsBackend::Headless);
    assert!(headless_second.get_cache_hit());
    assert!(headless_second.is_all_ready());
    let native_backend: GraphicsBackend = default_native_gpu_backend();
    let native_first: ShaderPrecompileReport = precompile_shaders(native_backend);
    assert_eq!(native_first.get_total_programs(), 4);
    assert!(native_first.is_all_ready());
    assert!(!native_first.summary_line().is_empty());
    let native_second: ShaderPrecompileReport = precompile_shaders(native_backend);
    assert!(native_second.get_cache_hit());
    assert!(
        native_second.get_last_call_us() <= native_first.get_cold_compile_us().saturating_add(500)
    );
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    if native_first.get_hardware_gpu() {
        assert_eq!(
            native_first.get_hardware_compiled_programs(),
            4,
            "all 4 Metal shaders (UI, Blur, 3D PBR, Fluid Ocean) must compile cleanly: {:?}",
            native_first.get_entries()
        );
        let driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
        assert_eq!(driver.precompiled_pipeline_count(), 4);
    }
}

#[test]
fn shader_precompilation_async_and_route_prewarmer_pipeline_warmup_work() {
    let backend: GraphicsBackend = default_native_gpu_backend();
    precompile_shaders_async(backend);
    let mut prewarmer: RoutePrewarmer = RoutePrewarmer::default();
    let ctx: PrewarmContextKey = prewarmer.get_active_context();
    let task: RoutePrewarmTask = RoutePrewarmTask::new(
        "/render".to_string(),
        PrewarmWorkKind::PipelineWarmup,
        ctx,
        4096,
        50,
    );
    assert!(prewarmer.enqueue(task));
    let completed: usize = prewarmer.step_budgeted(ctx, 2000);
    assert_eq!(completed, 1);
    let ready: ShaderPrecompileReport = precompile_shaders(backend);
    assert!(ready.is_all_ready());
    let cached: ShaderPrecompileReport =
        shader_precompile_status().expect("shader precompile cache should be populated");
    assert!(cached.is_all_ready());
    let _: bool = is_shader_precompile_in_flight();
}

#[test]
fn backdrop_blur_increments_layer_id_clamps_clip_and_isolates_software_sampling() {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(320.0, 240.0), 1.0);
    dl.push(DrawCommand::Clear(Color::rgb(20, 30, 40)));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 320.0, 56.0),
        color: Color::rgb(255, 0, 0),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    dl.push(DrawCommand::PushClip(Rect::new(0.0, 56.0, 320.0, 184.0)));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 56.0, 320.0, 184.0),
        color: Color::rgb(0, 0, 255),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(40.0, 20.0, 160.0, 100.0),
        radius: CornerRadius::all(12.0),
        blur_radius: 16.0,
    });
    dl.push(DrawCommand::PopClip);
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 320.0, 56.0),
        color: Color::rgb(255, 0, 0),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        320,
        240,
        RenderConfig::hardware(),
        false,
    );
    let _: (usize, usize) = hw
        .render(&dl, DamageRegion::full())
        .expect("hw blur render");
    assert_eq!(hw.get_blur_passes().len(), 1);
    let pass: GpuBackdropBlurPass = hw.get_blur_passes()[0];
    assert_eq!(pass.get_layer_id(), 0);
    assert!(pass.get_input_bounds().get_y() >= 56.0);
    assert!(pass.get_clip_rect().get_y() >= 56.0);
    let active_len: usize = hw.get_active_batches();
    let blur_idx: usize = hw
        .get_batches()
        .iter()
        .take(active_len)
        .position(|batch: &GpuBatch| {
            batch
                .get_primitives()
                .iter()
                .any(|prim: &GpuPrimitiveInstance| prim.prim_kind() == PrimKind::BackdropBlur)
        })
        .expect("blur batch present");
    assert_eq!(hw.get_batches()[blur_idx].get_primitives().len(), 1);
    let after_blur_max_layer: u8 = hw
        .get_batches()
        .iter()
        .take(active_len)
        .skip(blur_idx + 1)
        .map(GpuBatch::get_layer_id)
        .max()
        .unwrap_or(0);
    assert!(after_blur_max_layer >= 1);
    let mut sw: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 240, RenderConfig::software());
    let _: (usize, usize) = sw.render(&dl, DamageRegion::full());
    let fb: &Framebuffer = sw.get_framebuffer();
    let nav_px: Color = fb.get_pixel(80, 30).unwrap();
    assert_eq!(nav_px.get_red(), 255);
    assert_eq!(nav_px.get_blue(), 0);
    let blur_top_px: Color = fb.get_pixel(80, 58).unwrap();
    assert_eq!(blur_top_px.get_red(), 0);
    assert_eq!(blur_top_px.get_blue(), 255);
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("gl_FragCoord.xy / max(u_viewport, vec2(1.0))"));
    assert!(MSL_UI_SHADER.contains("in.position.xy / in.vp_size"));
}

#[test]
fn hardware_renderer_mid_frame_glyph_and_image_atlas_growth_preserves_exact_uvs() {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(800.0, 600.0), 3.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    let mut text_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = text_style.set_font_size(28.0).set_color(COLOR_BLACK);
    let alphabet: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()-_=+[]{}|;:',.<>?/~`";
    for row in 0..14usize {
        let mut sized_style: TextStyle = text_style;
        let _: &mut TextStyle = sized_style.set_font_size(24.0 + (row as f32) * 4.0);
        dl.push(DrawCommand::TextRun {
            rect: Rect::new(8.0, 8.0 + (row as f32) * 36.0, 780.0, 36.0),
            text: alphabet.to_string(),
            style: sized_style,
        });
    }
    let mut hw_cfg: RenderConfig = RenderConfig::hardware();
    let _: &mut RenderConfig = hw_cfg.set_direct_gpu_present(true);
    let mut hw: HardwareRenderer =
        HardwareRenderer::with_backend(GraphicsBackend::WebGl2, 2400, 1800, hw_cfg, false);
    let init_glyph_h: u32 = hw.get_gpu_glyph_atlas().get_height();
    let _: (usize, usize) = hw
        .render(&dl, DamageRegion::full())
        .expect("mid-frame glyph atlas growth render");
    let final_glyph_h: u32 = hw.get_gpu_glyph_atlas().get_height();
    assert!(final_glyph_h > init_glyph_h);
    let active_len: usize = hw.get_active_batches();
    let mut glyph_v_max: u16 = 0;
    let mut glyph_count: usize = 0;
    for batch in hw.get_batches().iter().take(active_len) {
        for prim in batch.get_primitives().iter() {
            if prim.prim_kind() == PrimKind::GlyphAlpha8 {
                let uv: [u16; 4] = prim.get_uv_rect();
                assert!(uv[2] > uv[0]);
                assert!(uv[3] > uv[1]);
                glyph_v_max = glyph_v_max.max(uv[3]);
                glyph_count += 1;
            }
        }
    }
    assert!(glyph_count > 100);
    assert!(glyph_v_max > 33_000);
    let mut img_dl: DisplayList = DisplayList::default();
    img_dl.reset(Size::new(800.0, 600.0), 1.0);
    img_dl.push(DrawCommand::Clear(COLOR_WHITE));
    for idx in 0..8u8 {
        let mut pixels: Vec<u8> = vec![0u8; 320 * 240 * 4];
        for px in pixels.as_chunks_mut::<4>().0 {
            px[0] = idx.wrapping_mul(37).wrapping_add(11);
            px[1] = 128;
            px[2] = 220;
            px[3] = 255;
        }
        img_dl.push(DrawCommand::SharedImage {
            rect: Rect::new(10.0 + f32::from(idx) * 20.0, 10.0, 120.0, 90.0),
            width: 320,
            height: 240,
            pixels: Arc::from(pixels),
            radius: CornerRadius::default(),
            opacity: 1.0,
        });
    }
    let init_img_h: u32 = hw.get_gpu_image_atlas().get_height();
    let _: (usize, usize) = hw
        .render(&img_dl, DamageRegion::full())
        .expect("mid-frame image atlas growth render");
    let final_img_h: u32 = hw.get_gpu_image_atlas().get_height();
    assert!(final_img_h > init_img_h);
    let img_batches: usize = hw.get_active_batches();
    let mut img_v_max: u16 = 0;
    let mut img_count: usize = 0;
    for batch in hw.get_batches().iter().take(img_batches) {
        for prim in batch.get_primitives().iter() {
            if prim.prim_kind() == PrimKind::ImageTexture {
                let uv: [u16; 4] = prim.get_uv_rect();
                assert!(uv[2] > uv[0]);
                assert!(uv[3] > uv[1]);
                img_v_max = img_v_max.max(uv[3]);
                img_count += 1;
            }
        }
    }
    assert_eq!(img_count, 8);
    assert!(img_v_max > 33_000);
}

#[test]
fn translucent_portal_lightbox_pointer_sweep_zero_drift_and_zero_spurious_invalidation() {
    fn read_px(frame_buf: &Framebuffer, px: u32, py: u32) -> Color {
        let stride: usize = (frame_buf.get_width() as usize) * 4;
        let off: usize = (py as usize) * stride + (px as usize) * 4;
        let data: &[u8] = frame_buf.get_pixels().as_slice();
        Color::rgba(data[off], data[off + 1], data[off + 2], data[off + 3])
    }
    for dirty_rect_enabled in [true, false] {
        reset_reactive_runtime();
        let mut img_pixels: Vec<u8> = vec![0u8; 320 * 100 * 4];
        for py in 10..90usize {
            for px in 10..310usize {
                let off: usize = (py * 320 + px) * 4;
                img_pixels[off] = 15;
                img_pixels[off + 1] = 23;
                img_pixels[off + 2] = 42;
                img_pixels[off + 3] = 255;
            }
        }
        let sample_img: ImageBuffer = ImageBuffer::new(320, 100, img_pixels);
        let mut win: WindowConfig = WindowConfig::default();
        let mut rcfg: RenderConfig = RenderConfig::software();
        let _: &mut RenderConfig = rcfg.set_dirty_rect_optimization(dirty_rect_enabled);
        let _: &mut WindowConfig = win.set_size(640, 420).set_render(rcfg);
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).unwrap();
        let ids_slot: Rc<Cell<[NodeId; 7]>> = Rc::new(Cell::new([NodeId::default(); 7]));
        let ids_write: Rc<Cell<[NodeId; 7]>> = Rc::clone(&ids_slot);
        let img_mount: ImageBuffer = sample_img.clone();
        let _: NodeId = app.mount(move || {
            let mut ctx: Context = current_context();
            let root: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Percent(100.0))
                    .height(Length::Percent(100.0))
                    .background(Color::rgb(37, 99, 235))
                    .padding(Edges::all(20.0))
                    .gap(16.0),
            );
            let top_band: NodeId = ctx.view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(80.0))
                    .background(Color::rgb(16, 185, 129)),
            );
            let parent_card: NodeId = ctx.view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(140.0))
                    .background(Color::rgb(245, 158, 11))
                    .cursor(CursorIcon::Pointer),
            );
            ctx.on_click(parent_card, |_: &Event| {});
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(parent_card) {
                        let mut hover_p: PaintStyle = node.style_ref().get_paint();
                        let _: &mut PaintStyle =
                            hover_p.set_background(Some(Color::rgb(239, 68, 68)));
                        let _: &mut SceneNode = node.set_hover_style(Some(hover_p));
                    }
                },
                (),
            );
            let mut portal_st: Style = Style::default();
            let _: &mut LayoutStyle = portal_st
                .get_mut_layout()
                .set_display(Display::Flex)
                .set_position(Position::Fixed)
                .set_top(Some(0.0))
                .set_right(Some(0.0))
                .set_bottom(Some(0.0))
                .set_left(Some(0.0))
                .set_width(Length::Percent(100.0))
                .set_height(Length::Percent(100.0))
                .set_justify_content(JustifyContent::Center)
                .set_align_items(AlignItems::Center);
            let _: &mut PaintStyle = portal_st
                .get_mut_paint()
                .set_background(Some(Color::rgba(9, 9, 11, 219)))
                .set_stop_scroll_propagation(true)
                .set_stop_event_propagation(true);
            let portal: NodeId = ctx.portal(portal_st);
            ctx.on_click(portal, |_: &Event| {});
            let mut stage_st: Style = Style::default();
            let _: &mut LayoutStyle = stage_st
                .get_mut_layout()
                .set_position(Position::Absolute)
                .set_top(Some(0.0))
                .set_right(Some(0.0))
                .set_bottom(Some(0.0))
                .set_left(Some(0.0))
                .set_width(Length::Percent(100.0))
                .set_height(Length::Percent(100.0))
                .set_justify_content(JustifyContent::Center)
                .set_align_items(AlignItems::Center);
            let stage: NodeId = ctx.view(stage_st);
            ctx.on_click(stage, |_: &Event| {});
            let mut preview_st: Style = Style::default();
            let _: &mut LayoutStyle = preview_st
                .get_mut_layout()
                .set_width(Length::Number(320.0))
                .set_height(Length::Number(100.0));
            let _: &mut PaintStyle = preview_st
                .get_mut_paint()
                .set_radius(CornerRadius::all(8.0))
                .set_cursor(CursorIcon::Pointer)
                .set_stop_event_propagation(true);
            let preview_img: NodeId = ctx.get_scene().with_write(
                |tree: &mut SceneTree| tree.create_image(img_mount, preview_st),
                NodeId::default(),
            );
            ctx.on_click(preview_img, |_: &Event| {});
            ctx.append(stage, preview_img);
            let mut chrome_st: Style = Style::default();
            let _: &mut LayoutStyle = chrome_st
                .get_mut_layout()
                .set_position(Position::Absolute)
                .set_bottom(Some(20.0))
                .set_left(Some(0.0))
                .set_right(Some(0.0))
                .set_flex_direction(FlexDirection::Column)
                .set_justify_content(JustifyContent::Center)
                .set_align_items(AlignItems::Center)
                .set_row_gap(8.0);
            let chrome: NodeId = ctx.view(chrome_st);
            ctx.on_click(chrome, |_: &Event| {});
            let mut pill_st: Style = Style::default();
            let _: &mut LayoutStyle = pill_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_align_items(AlignItems::Center)
                .set_padding(Edges::symmetric(6.0, 12.0))
                .set_column_gap(10.0);
            let _: &mut PaintStyle = pill_st
                .get_mut_paint()
                .set_background(Some(Color::rgba(24, 24, 27, 238)))
                .set_radius(CornerRadius::all(999.0))
                .set_stop_event_propagation(true);
            let pill: NodeId = ctx.view(pill_st);
            let mut btn_st: Style = Style::default();
            let _: &mut LayoutStyle = btn_st
                .get_mut_layout()
                .set_width(Length::Number(32.0))
                .set_height(Length::Number(32.0));
            let _: &mut PaintStyle = btn_st
                .get_mut_paint()
                .set_background(Some(Color::rgb(39, 39, 42)))
                .set_radius(CornerRadius::all(999.0))
                .set_cursor(CursorIcon::Pointer)
                .set_stop_event_propagation(true);
            let btn_a: NodeId = ctx.view(btn_st);
            let btn_b: NodeId = ctx.view(btn_st);
            ctx.on_click(btn_a, |_: &Event| {});
            ctx.on_click(btn_b, |_: &Event| {});
            let mut cap_st: Style = Style::default();
            let _: &mut LayoutStyle = cap_st
                .get_mut_layout()
                .set_width(Length::Number(180.0))
                .set_height(Length::Number(24.0));
            let _: &mut PaintStyle = cap_st
                .get_mut_paint()
                .set_background(Some(Color::rgba(24, 24, 27, 214)))
                .set_radius(CornerRadius::all(8.0))
                .set_stop_event_propagation(true);
            let caption: NodeId = ctx.view(cap_st);
            ctx.append(pill, btn_a);
            ctx.append(pill, btn_b);
            ctx.append(chrome, pill);
            ctx.append(chrome, caption);
            ctx.append(portal, stage);
            ctx.append(portal, chrome);
            ctx.append(parent_card, portal);
            ctx.append(root, top_band);
            ctx.append(root, parent_card);
            ids_write.set([
                parent_card,
                portal,
                preview_img,
                chrome,
                pill,
                btn_a,
                caption,
            ]);
            root
        });
        let wid: WindowId = app.get_window_state().get_id();
        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        let [
            parent_card,
            _portal,
            preview_img,
            chrome,
            pill,
            btn_a,
            caption,
        ]: [NodeId; 7] = ids_slot.get();
        let (img_r, chrome_r, pill_r, btn_a_r, cap_r): (Rect, Rect, Rect, Rect, Rect) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    (
                        tree.node_screen_bounds(preview_img).unwrap_or_default(),
                        tree.node_screen_bounds(chrome).unwrap_or_default(),
                        tree.node_screen_bounds(pill).unwrap_or_default(),
                        tree.node_screen_bounds(btn_a).unwrap_or_default(),
                        tree.node_screen_bounds(caption).unwrap_or_default(),
                    )
                },
                (
                    Rect::default(),
                    Rect::default(),
                    Rect::default(),
                    Rect::default(),
                    Rect::default(),
                ),
            );
        let probes: [(u32, u32); 7] = [
            (36, 36),
            (600, 36),
            (40, 150),
            (600, 150),
            (32, (chrome_r.get_y() + chrome_r.get_height() * 0.5) as u32),
            (608, (chrome_r.get_y() + chrome_r.get_height() * 0.5) as u32),
            ((img_r.get_x() + 2.0) as u32, (img_r.get_y() + 2.0) as u32),
        ];
        let baseline: [Color; 7] = {
            let fb: &Framebuffer = app.get_renderer().framebuffer().unwrap();
            let mut arr: [Color; 7] = [COLOR_TRANSPARENT; 7];
            for (idx, &(px, py)) in probes.iter().enumerate() {
                arr[idx] = read_px(fb, px, py);
            }
            arr
        };
        let btn_a_px: (u32, u32) = (
            (btn_a_r.get_x() + btn_a_r.get_width() * 0.5) as u32,
            (btn_a_r.get_y() + btn_a_r.get_height() * 0.5) as u32,
        );
        let baseline_btn_a: Color = read_px(
            app.get_renderer().framebuffer().unwrap(),
            btn_a_px.0,
            btn_a_px.1,
        );
        let passive_points: [(f32, f32); 6] = [
            (36.0, 36.0),
            (
                img_r.get_x() + img_r.get_width() * 0.5,
                img_r.get_y() + img_r.get_height() * 0.5,
            ),
            (600.0, 36.0),
            (32.0, chrome_r.get_y() + chrome_r.get_height() * 0.5),
            (
                pill_r.get_x() + 4.0,
                pill_r.get_y() + pill_r.get_height() * 0.5,
            ),
            (
                cap_r.get_x() + cap_r.get_width() * 0.5,
                cap_r.get_y() + cap_r.get_height() * 0.5,
            ),
        ];
        let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
            GraphicsBackend::Metal,
            640,
            420,
            RenderConfig::hardware_direct(),
            false,
        );
        let mut hybrid: HybridRenderer =
            HybridRenderer::with_backend(GraphicsBackend::Metal, 640, 420, RenderConfig::hybrid());
        let hover_tint_packed: u32 =
            GpuPrimitiveInstance::pack_color_rgba8(Color::rgba(113, 113, 122, 26));
        let press_tint_packed: u32 =
            GpuPrimitiveInstance::pack_color_rgba8(Color::rgba(113, 113, 122, 42));
        for &(mx, my) in passive_points.iter() {
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(mx, my)));
            let stats: FrameStats = app.step_frame().unwrap();
            assert_eq!(
                stats.get_submit_outcome(),
                FrameSubmitOutcome::SkippedNoDamage,
                "unexpected repaint at ({mx}, {my}) dirty_rect={dirty_rect_enabled} reason={:?} dirty_ratio={}",
                app.get_last_frame_telemetry().get_full_redraw_reason(),
                app.get_last_frame_telemetry().get_dirty_area_ratio()
            );
            let fb: &Framebuffer = app.get_renderer().framebuffer().unwrap();
            for (idx, &(px, py)) in probes.iter().enumerate() {
                assert_eq!(read_px(fb, px, py), baseline[idx]);
            }
            let parent_hovered: bool = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(parent_card)
                        .is_some_and(|node: &SceneNode| node.get_interaction().get_hovered())
                },
                true,
            );
            assert!(!parent_hovered);
            let dl: &DisplayList = app.get_renderer().get_display_list();
            let _: (usize, usize) = hw.render(dl, DamageRegion::full()).unwrap();
            let _: (usize, usize) = hybrid.render(dl, DamageRegion::full()).unwrap();
            for batch in hw.active_batches_slice().iter() {
                for prim in batch.get_primitives().iter() {
                    assert_ne!(prim.get_color_rgba(), hover_tint_packed);
                    assert_ne!(prim.get_color_rgba(), press_tint_packed);
                }
            }
        }
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(
                btn_a_r.get_x() + btn_a_r.get_width() * 0.5,
                btn_a_r.get_y() + btn_a_r.get_height() * 0.5,
            ),
        ));
        let btn_stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            btn_stats.get_submit_outcome(),
            FrameSubmitOutcome::Submitted
        );
        let hovered_btn_a: Color = read_px(
            app.get_renderer().framebuffer().unwrap(),
            btn_a_px.0,
            btn_a_px.1,
        );
        assert_ne!(hovered_btn_a, baseline_btn_a);
        for (idx, &(px, py)) in probes.iter().enumerate() {
            assert_eq!(
                read_px(app.get_renderer().framebuffer().unwrap(), px, py),
                baseline[idx]
            );
        }
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(36.0, 36.0),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            read_px(
                app.get_renderer().framebuffer().unwrap(),
                btn_a_px.0,
                btn_a_px.1
            ),
            baseline_btn_a
        );
        for (idx, &(px, py)) in probes.iter().enumerate() {
            assert_eq!(
                read_px(app.get_renderer().framebuffer().unwrap(), px, py),
                baseline[idx]
            );
        }
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(
                img_r.get_x() + img_r.get_width() * 0.5,
                img_r.get_y() + img_r.get_height() * 0.5,
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(
                img_r.get_x() + img_r.get_width() * 0.5,
                img_r.get_y() + img_r.get_height() * 0.5,
            ),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        for (idx, &(px, py)) in probes.iter().enumerate() {
            assert_eq!(
                read_px(app.get_renderer().framebuffer().unwrap(), px, py),
                baseline[idx]
            );
        }
    }
}

#[test]
fn uncapped_fps_default_present_mode_plumbing_and_sub_ms_transition_accuracy() {
    reset_reactive_runtime();
    let default_cfg: RenderConfig = RenderConfig::default();
    assert_eq!(default_cfg.get_present_mode(), PresentMode::VSync);
    assert_eq!(default_cfg.max_fps_limit(), None);
    let mut immediate_cfg: RenderConfig = default_cfg.with_max_fps(Some(240));
    let _: &mut RenderConfig = immediate_cfg.set_present_mode(PresentMode::Immediate);
    assert_eq!(immediate_cfg.get_present_mode(), PresentMode::Immediate);
    assert_eq!(immediate_cfg.max_fps_limit(), Some(240));
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(320, 240)
        .set_render(RenderConfig::software().with_max_fps(Some(1440)));
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    assert_eq!(app.present_mode(), PresentMode::VSync);
    assert_eq!(app.fps_limit(), Some(1440));
    app.update_display_refresh_rate_hz(60.0);
    assert!((app.target_hz() - 60.0).abs() < 0.01);
    app.set_present_mode(PresentMode::Immediate);
    assert_eq!(app.present_mode(), PresentMode::Immediate);
    assert!((app.target_hz() - 1440.0).abs() < 0.01);
    app.set_present_mode(PresentMode::VSync);
    assert_eq!(app.present_mode(), PresentMode::VSync);
    assert!((app.target_hz() - 60.0).abs() < 0.01);
    app.set_present_mode(PresentMode::Immediate);
    app.set_fps_limit(Some(0));
    assert_eq!(app.fps_limit(), None);
    assert!((app.target_hz() - 60.0).abs() < 0.01);
    assert_eq!(app.min_frame_interval_secs(), 0.0);
    app.set_fps_limit(Some(2400));
    assert_eq!(app.fps_limit(), Some(2400));
    assert!((app.target_hz() - 2400.0).abs() < 0.01);
    let mut tree: SceneTree = SceneTree::default();
    let node_id: NodeId = tree.create_node(NodeKind::View, Style::default());
    tree.append_child(tree.get_root(), node_id);
    tree.start_transition(
        *NodeTransition::for_node(node_id)
            .with_duration(1.0)
            .with_opacity(0.0, 1.0)
            .set_easing(Easing::Linear),
    );
    for _ in 0..500usize {
        let _: bool = tree.tick_transitions(0.000_2);
    }
    let opacity_after: f32 = tree
        .get_node(node_id)
        .unwrap()
        .get_style()
        .get_paint()
        .get_opacity();
    assert!(
        (opacity_after - 0.10).abs() < 0.015,
        "500 frames at 5000 FPS (0.10s total) must reach ~0.10 opacity without 1ms floor acceleration, got {opacity_after}"
    );
}

#[test]
fn app_live_resize_renders_synchronously_updates_reactive_layout_and_wakes_idle() {
    reset_reactive_runtime();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(1200, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let box_node: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let box_node_c: Rc<Cell<NodeId>> = Rc::clone(&box_node);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0)),
        );
        let child: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(vp_sig.get_untracked().get_width()))
                .height(Length::Number(48.0))
                .background(Color::hex(0x2563EB)),
        );
        box_node_c.set(child);
        ctx.append(root, child);
        let scene_ref: SceneHandle = ctx.get_scene().clone();
        let _: Effect = Effect::new(move || {
            let sz: Size = vp_sig.get();
            scene_ref.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(child) {
                        node.set_style(
                            Style::default()
                                .width(Length::Number(sz.get_width()))
                                .height(Length::Number(48.0))
                                .background(Color::hex(0x2563EB)),
                        );
                    }
                    tree.mark_dirty(child, DIRTY_LAYOUT | DIRTY_PAINT);
                },
                (),
            );
        });
        root
    });
    let frame_0: FrameStats = app.step_frame().unwrap();
    let frames_before: u64 = app.get_renderer().get_frame_index();
    let wid: WindowId = app.get_window_state().get_id();
    let rendered_live: bool = app
        .handle_live_resize_now(wid, 390, 844, 390, 844, 1.0)
        .unwrap();
    assert!(rendered_live);
    assert_eq!(app.get_window_state().get_logical_width(), 390.0);
    assert_eq!(app.get_window_state().get_logical_height(), 844.0);
    assert_eq!(
        app.get_context().get_breakpoint().get_untracked(),
        Breakpoint::Compact
    );
    assert!(
        app.get_renderer().get_frame_index() > frames_before,
        "handle_live_resize_now must render and present synchronously in-place"
    );
    let child_bounds: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.node_screen_bounds(box_node.get()),
            None,
        )
        .expect("resized child layout bounds");
    assert!(
        (child_bounds.get_width() - 390.0).abs() < 1.0,
        "reactive child width must refresh synchronously during live resize (got {})",
        child_bounds.get_width()
    );
    assert_ne!(frame_0.get_frame_hash(), 0);
}

#[test]
fn app_coalesces_burst_resize_events_and_dispatches_single_system_resize_per_change() {
    reset_reactive_runtime();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(1200, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let resize_events: Rc<RefCell<Vec<(f32, f32, f32)>>> = Rc::new(RefCell::new(Vec::new()));
    let resize_events_c: Rc<RefCell<Vec<(f32, f32, f32)>>> = Rc::clone(&resize_events);
    let _: NodeId = app.mount(move || {
        let _: SystemEventSubscription = on_system_event(move |ev: &SystemEvent| {
            if let SystemEvent::Resize {
                width,
                height,
                scale_factor,
            } = *ev
            {
                resize_events_c
                    .borrow_mut()
                    .push((width, height, scale_factor));
            }
        });
        current_context().view(Style::default())
    });
    let _: FrameStats = app.step_frame().unwrap();
    resize_events.borrow_mut().clear();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 900, 640, 1.0));
    assert_eq!(
        resize_events.borrow().len(),
        1,
        "single WindowEvent::Resized must emit exactly one SystemEvent::Resize"
    );
    resize_events.borrow_mut().clear();
    app.dispatch_coalesced_window_events(vec![
        WindowEvent::Resized(wid, 800, 600, 1.0),
        WindowEvent::Resized(wid, 960, 680, 1.0),
        WindowEvent::Resized(wid, 1024, 720, 1.0),
    ]);
    let seen: Vec<(f32, f32, f32)> = resize_events.borrow().clone();
    assert_eq!(
        seen.len(),
        1,
        "burst of consecutive WindowEvent::Resized must coalesce to latest dimensions"
    );
    assert!((seen[0].0 - 1024.0).abs() < 0.5 && (seen[0].1 - 720.0).abs() < 0.5);
}

#[test]
fn live_resize_trampoline_lifecycle_reentrancy_unwind_and_app_modal_dispatch() {
    struct ModalLiveResizePlatform {
        inner: HeadlessPlatform,
        live_active_log: Rc<RefCell<Vec<(WindowId, bool)>>>,
        sync_log: Rc<RefCell<Vec<[u32; 4]>>>,
        finish_calls: Rc<Cell<usize>>,
        emit_modal_once: Cell<bool>,
    }
    impl WindowController for ModalLiveResizePlatform {
        fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
            self.inner.apply_command(command)
        }
    }
    impl PlatformBackend for ModalLiveResizePlatform {
        fn kind(&self) -> PlatformKind {
            self.inner.kind()
        }
        fn capabilities(&self) -> PlatformCapabilities {
            self.inner.capabilities()
        }
        fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
            self.inner.create_window(config)
        }
        fn window_state(&self, id: WindowId) -> Option<WindowState> {
            self.inner.window_state(id)
        }
        fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
            self.inner.raw_window_handle(id)
        }
        fn poll_events(&mut self) -> Vec<WindowEvent> {
            self.inner.poll_events()
        }
        fn dequeue_native_events(&mut self, wait: NativeEventWait) -> NativeEventBatch {
            let mut batch: NativeEventBatch = self.inner.dequeue_native_events(wait);
            if self.emit_modal_once.replace(false) {
                batch
                    .get_mut_modal_tokens()
                    .push(NativeModalToken::MacOsEvent(0));
                batch.set_needs_post_sync(true);
            }
            batch
        }
        fn finish_native_events(&mut self, events: Vec<WindowEvent>) -> Vec<WindowEvent> {
            self.finish_calls.set(self.finish_calls.get() + 1);
            self.inner.finish_native_events(events)
        }
        fn window_id_for_native_handle(&self, native_window: usize) -> Option<WindowId> {
            if native_window == 0x55AA {
                self.inner.window_id_for_native_handle(native_window)
            } else {
                None
            }
        }
        fn set_live_resize_active(&mut self, id: WindowId, active: bool) {
            self.live_active_log.borrow_mut().push((id, active));
            self.inner.set_live_resize_active(id, active);
        }
        fn sync_live_resize_surface(
            &mut self,
            id: WindowId,
            logical_width: u32,
            logical_height: u32,
            physical_width: u32,
            physical_height: u32,
            scale_factor: f32,
        ) {
            self.sync_log.borrow_mut().push([
                logical_width,
                logical_height,
                physical_width,
                physical_height,
            ]);
            self.inner.sync_live_resize_surface(
                id,
                logical_width,
                logical_height,
                physical_width,
                physical_height,
                scale_factor,
            );
        }
        fn present_framebuffer(
            &mut self,
            window_id: WindowId,
            framebuffer: &Framebuffer,
        ) -> Result<(), PlatformError> {
            self.inner.present_framebuffer(window_id, framebuffer)
        }
        fn read_clipboard(&self) -> Option<String> {
            self.inner.read_clipboard()
        }
        fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
            self.inner.write_clipboard(text)
        }
        fn system_theme(&self) -> ThemeMode {
            self.inner.system_theme()
        }
    }

    assert!(!notify_native_live_resize(NativeLiveResizeAction::Begin {
        native_window: 0,
    }));
    dispatch_native_modal_tokens(Vec::new());
    App::dispatch_live_resize_trampoline(0, NativeLiveResizeAction::Begin { native_window: 0 });

    let reenter_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    fn reentrant_cb(ctx_addr: usize, _action: NativeLiveResizeAction) {
        let counter: &Cell<usize> = unsafe { &*(ctx_addr as *const Cell<usize>) };
        counter.set(counter.get() + 1);
        let nested_ok: bool =
            notify_native_live_resize(NativeLiveResizeAction::End { native_window: 1 });
        assert!(nested_ok);
    }
    {
        let _guard: LiveResizeTrampolineGuard = install_live_resize_trampoline(
            reentrant_cb,
            (&*reenter_hits as *const Cell<usize>) as usize,
        );
        assert!(notify_native_live_resize(NativeLiveResizeAction::Begin {
            native_window: 1,
        }));
        assert_eq!(reenter_hits.get(), 1);
    }
    assert!(!notify_native_live_resize(NativeLiveResizeAction::End {
        native_window: 1,
    }));

    fn panicking_cb(_ctx_addr: usize, _action: NativeLiveResizeAction) {
        panic!("simulated live resize callback panic");
    }
    {
        let _guard: LiveResizeTrampolineGuard = install_live_resize_trampoline(panicking_cb, 1);
        let caught: thread::Result<bool> = catch_unwind(AssertUnwindSafe(|| {
            notify_native_live_resize(NativeLiveResizeAction::Begin { native_window: 2 })
        }));
        assert!(caught.unwrap());
        let second_handled: bool =
            notify_native_live_resize(NativeLiveResizeAction::End { native_window: 2 });
        assert!(second_handled);
    }
    assert!(!notify_native_live_resize(NativeLiveResizeAction::Begin {
        native_window: 2,
    }));

    let mut plain_headless: HeadlessPlatform = HeadlessPlatform::default();
    assert_eq!(plain_headless.present_mode(), PresentMode::VSync);
    plain_headless.set_present_mode(PresentMode::Immediate);
    assert_eq!(plain_headless.present_mode(), PresentMode::Immediate);
    plain_headless.set_present_mode(PresentMode::VSync);
    assert_eq!(plain_headless.present_mode(), PresentMode::VSync);
    let _b_inf: NativeEventBatch = plain_headless.dequeue_native_events(NativeEventWait::Infinite);
    let _b_to: NativeEventBatch = plain_headless.dequeue_native_events(NativeEventWait::Timeout(1));
    assert!(plain_headless.finish_native_events(Vec::new()).is_empty());
    assert!(plain_headless.window_id_for_native_handle(0).is_none());

    reset_reactive_runtime();
    let live_active_log: Rc<RefCell<Vec<(WindowId, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let sync_log: Rc<RefCell<Vec<[u32; 4]>>> = Rc::new(RefCell::new(Vec::new()));
    let finish_calls: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let platform: Box<dyn PlatformBackend> = Box::new(ModalLiveResizePlatform {
        inner: HeadlessPlatform::default(),
        live_active_log: Rc::clone(&live_active_log),
        sync_log: Rc::clone(&sync_log),
        finish_calls: Rc::clone(&finish_calls),
        emit_modal_once: Cell::new(true),
    });
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(960, 640)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let mut app: App = App::with_platform(app_cfg, platform).unwrap();
    assert_eq!(app.present_mode(), PresentMode::VSync);
    let _: NodeId = app.mount(|| current_context().view(Style::default()));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(finish_calls.get(), 1);
    let _idle_inf: bool = app.wait_idle_events().unwrap();
    let _idle_to: bool = app.wait_idle_events_timeout(1).unwrap();

    let mut vsync_rc: RenderConfig = RenderConfig::software();
    vsync_rc.set_present_mode(PresentMode::VSync);
    vsync_rc.set_max_fps(30);
    let mut vsync_win: WindowConfig = WindowConfig::default();
    vsync_win.set_size(320, 200).set_render(vsync_rc);
    let mut vsync_app_cfg: AppConfig = AppConfig::default();
    vsync_app_cfg.set_window(vsync_win);
    let _: &mut AppConfig = vsync_app_cfg.set_mode(AppMode::Headless);
    let vsync_app: App = App::new(vsync_app_cfg).unwrap();
    assert!(vsync_app.target_hz() <= 60.0);

    let app_addr: usize = (&mut app as *mut App) as usize;
    {
        let _guard: LiveResizeTrampolineGuard =
            install_live_resize_trampoline(App::dispatch_live_resize_trampoline, app_addr);
        assert!(notify_native_live_resize(NativeLiveResizeAction::Begin {
            native_window: 0x55AA,
        }));
        assert!(notify_native_live_resize(NativeLiveResizeAction::Resize {
            native_window: 0x55AA,
            logical_width: 520,
            logical_height: 760,
            physical_width: 1040,
            physical_height: 1520,
            scale_factor: 2.0,
        }));
        assert!(notify_native_live_resize(NativeLiveResizeAction::End {
            native_window: 0x55AA,
        }));
    }
    assert_eq!(live_active_log.borrow().len(), 2);
    assert!(live_active_log.borrow()[0].1);
    assert!(!live_active_log.borrow()[1].1);
    assert_eq!(sync_log.borrow().as_slice(), &[[520, 760, 1040, 1520]]);

    let wid: WindowId = app.get_window_state().get_id();
    app.set_background_frozen(true);
    let frozen_res: bool = app
        .handle_live_resize_now(wid, 400, 400, 400, 400, 1.0)
        .unwrap();
    assert!(!frozen_res);
    app.set_background_frozen(false);
    app.set_fps_limit(Some(500));
    let _: FrameStats = app.run_frames(Some(2)).unwrap();
    app.set_fps_limit(None);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_headless_metal_layer_delegate_and_platform_live_resize_contracts() {
    unsafe extern "C" fn mock_content_view(this: *mut c_void, _cmd: *mut c_void) -> *mut c_void {
        this
    }
    unsafe extern "C" fn mock_bounds(_this: *mut c_void, _cmd: *mut c_void) -> CgRect {
        CgRect {
            origin: CgPoint { x: 0.0, y: 0.0 },
            size: CgSize {
                width: 800.0,
                height: 600.0,
            },
        }
    }
    unsafe extern "C" fn mock_backing_scale(_this: *mut c_void, _cmd: *mut c_void) -> f64 {
        2.0
    }
    unsafe extern "C" fn mock_set_delegate(
        _this: *mut c_void,
        _cmd: *mut c_void,
        _delegate: *mut c_void,
    ) {
    }
    unsafe extern "C" fn mock_set_content_size(
        _this: *mut c_void,
        _cmd: *mut c_void,
        _size: CgSize,
    ) {
    }
    unsafe extern "C" fn mock_close(_this: *mut c_void, _cmd: *mut c_void) {}
    unsafe extern "C" fn mock_ev_type_app_def(_this: *mut c_void, _cmd: *mut c_void) -> usize {
        15
    }
    unsafe extern "C" fn mock_ev_type_key_up(_this: *mut c_void, _cmd: *mut c_void) -> usize {
        12
    }
    unsafe extern "C" fn mock_ev_window(_this: *mut c_void, _cmd: *mut c_void) -> *mut c_void {
        null_mut()
    }
    unsafe extern "C" fn mock_ev_mods(_this: *mut c_void, _cmd: *mut c_void) -> usize {
        0
    }
    unsafe extern "C" fn mock_ev_loc(_this: *mut c_void, _cmd: *mut c_void) -> CgPoint {
        CgPoint { x: 20.0, y: 20.0 }
    }
    fn record_action_cb(ctx_addr: usize, action: NativeLiveResizeAction) {
        let log: &RefCell<Vec<NativeLiveResizeAction>> =
            unsafe { &*(ctx_addr as *const RefCell<Vec<NativeLiveResizeAction>>) };
        log.borrow_mut().push(action);
    }

    let orig_uncapped: Option<String> = env::var(ENV_UNCAPPED_PRESENT).ok();
    let orig_sync: Option<String> = env::var(ENV_METAL_DISPLAY_SYNC).ok();
    unsafe {
        env::remove_var(ENV_UNCAPPED_PRESENT);
        env::remove_var(ENV_METAL_DISPLAY_SYNC);
    }
    assert!(metal_preferred_display_sync_enabled());
    assert!(!metal_preferred_display_sync_enabled_for_mode(
        PresentMode::Immediate
    ));
    assert!(metal_preferred_display_sync_enabled_for_mode(
        PresentMode::VSync
    ));
    unsafe {
        env::set_var(ENV_UNCAPPED_PRESENT, "1");
    }
    assert!(!metal_preferred_display_sync_enabled_for_mode(
        PresentMode::VSync
    ));
    unsafe {
        env::set_var(ENV_UNCAPPED_PRESENT, "false");
    }
    assert!(metal_preferred_display_sync_enabled_for_mode(
        PresentMode::Immediate
    ));
    unsafe {
        env::remove_var(ENV_UNCAPPED_PRESENT);
        env::set_var(ENV_METAL_DISPLAY_SYNC, "0");
    }
    assert!(!metal_preferred_display_sync_enabled_for_mode(
        PresentMode::VSync
    ));
    unsafe {
        env::set_var(ENV_METAL_DISPLAY_SYNC, "true");
    }
    assert!(metal_preferred_display_sync_enabled_for_mode(
        PresentMode::Immediate
    ));
    unsafe {
        match orig_uncapped {
            Some(v) => env::set_var(ENV_UNCAPPED_PRESENT, v),
            None => env::remove_var(ENV_UNCAPPED_PRESENT),
        }
        match orig_sync {
            Some(v) => env::set_var(ENV_METAL_DISPLAY_SYNC, v),
            None => env::remove_var(ENV_METAL_DISPLAY_SYNC),
        }
    }

    metal_set_layer_presents_with_transaction(0, true);
    macos_configure_metal_layer_defaults(null_mut(), PresentMode::Immediate);

    let layer_cls: *mut c_void = objc_class("CAMetalLayer\0");
    let metal_layer: *mut c_void = if !layer_cls.is_null() {
        objc_send_ptr0(layer_cls, objc_sel("layer\0"))
    } else {
        null_mut()
    };
    if !metal_layer.is_null() {
        macos_configure_metal_layer_defaults(metal_layer, PresentMode::Immediate);
        macos_configure_metal_layer_defaults(metal_layer, PresentMode::VSync);
        metal_set_layer_presents_with_transaction(metal_layer as usize, true);
        metal_set_layer_presents_with_transaction(metal_layer as usize, false);
    }

    let delegate_a: *mut c_void = macos_create_window_delegate();
    let delegate_b: *mut c_void = macos_create_window_delegate();
    assert!(!delegate_a.is_null());
    assert!(!delegate_b.is_null());

    unsafe {
        macos_delegate_will_start_live_resize(delegate_a, null_mut(), null_mut());
        macos_delegate_did_resize(delegate_a, null_mut(), null_mut());
        macos_delegate_did_end_live_resize(delegate_a, null_mut(), null_mut());
    }

    let mock_cls_name: &str = "EuvTestMockResizeWindow\0";
    let existing_mock: *mut c_void = objc_class(mock_cls_name);
    let mock_cls: *mut c_void = if !existing_mock.is_null() {
        existing_mock
    } else {
        let super_cls: *mut c_void = objc_class("NSObject\0");
        unsafe {
            let cls: *mut c_void =
                objc_allocateClassPair(super_cls, mock_cls_name.as_ptr().cast::<c_char>(), 0);
            if !cls.is_null() {
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("contentView\0"),
                    mock_content_view as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("bounds\0"),
                    mock_bounds as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("backingScaleFactor\0"),
                    mock_backing_scale as *const c_void,
                    c"d@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("setDelegate:\0"),
                    mock_set_delegate as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("setContentSize:\0"),
                    mock_set_content_size as *const c_void,
                    c"v@:{CGSize=dd}".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("close\0"),
                    mock_close as *const c_void,
                    c"v@:".as_ptr(),
                );
                objc_registerClassPair(cls);
            }
            cls
        }
    };
    let mut kept_mock_win: *mut c_void = null_mut();
    if !mock_cls.is_null() {
        let alloc_win: *mut c_void = objc_send_ptr0(mock_cls, objc_sel("alloc\0"));
        let mock_win: *mut c_void = objc_send_ptr0(alloc_win, objc_sel("init\0"));
        let notif_cls: *mut c_void = objc_class("NSNotification\0");
        let name_ns: *mut c_void = macos_ns_string("EuvTestLiveResize");
        let notif_sel: *mut c_void = objc_sel("notificationWithName:object:\0");
        let notif: *mut c_void = unsafe {
            let ctor: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> *mut c_void = transmute(objc_msgSend as *const ());
            ctor(notif_cls, notif_sel, name_ns, mock_win)
        };
        let empty_notif: *mut c_void = unsafe {
            let ctor: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> *mut c_void = transmute(objc_msgSend as *const ());
            ctor(notif_cls, notif_sel, name_ns, null_mut())
        };
        unsafe {
            macos_delegate_did_resize(delegate_a, null_mut(), empty_notif);
        }
        let actions: Rc<RefCell<Vec<NativeLiveResizeAction>>> = Rc::new(RefCell::new(Vec::new()));
        {
            let _guard: LiveResizeTrampolineGuard = install_live_resize_trampoline(
                record_action_cb,
                (&*actions as *const RefCell<Vec<NativeLiveResizeAction>>) as usize,
            );
            unsafe {
                macos_delegate_will_start_live_resize(delegate_a, null_mut(), notif);
                macos_delegate_did_resize(delegate_a, null_mut(), notif);
                macos_delegate_did_end_live_resize(delegate_a, null_mut(), notif);
            }
        }
        assert_eq!(actions.borrow().len(), 3);
        unsafe {
            macos_delegate_did_resize(delegate_a, null_mut(), notif);
            macos_delegate_did_end_live_resize(delegate_a, null_mut(), notif);
        }
        kept_mock_win = mock_win;
    }

    let mut mac_plat: MacOsPlatform = MacOsPlatform::default();
    assert_eq!(mac_plat.present_mode(), PresentMode::VSync);
    macos_dispatch_retained_modal_events(&[]);
    let wid: WindowId = WindowId::new(99);
    let mut w_cfg: WindowConfig = WindowConfig::default();
    w_cfg.set_size(640, 480);
    let w_state: WindowState = WindowState::from_config(wid, &w_cfg, 1.0);
    let mut metal_driver: Option<Arc<RwLock<NativeGpuDriver>>> = None;
    if !metal_layer.is_null() {
        let mut drv: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
        if drv.get_device_handle() != 0 {
            drv.attach_metal_layer(metal_layer as usize);
            drv.set_present_with_transaction(true);
            let _: Result<usize, PlatformError> =
                drv.submit_batches(64, 64, Color::rgb(0, 0, 0), &[]);
            drv.set_present_with_transaction(false);
            let _: Result<usize, PlatformError> =
                drv.submit_batches(64, 64, Color::rgb(0, 0, 0), &[]);
            metal_driver = Some(Arc::new(RwLock::new(drv)));
        }
    }
    let mock_win_addr: usize = kept_mock_win as usize;
    let _: Option<MacOsWindowRecord> = mac_plat.get_mut_windows().insert(
        wid,
        MacOsWindowRecord {
            config: w_cfg,
            state: w_state,
            ns_window: mock_win_addr,
            ns_view: 0,
            metal_layer: metal_layer as usize,
            ns_delegate: delegate_a as usize,
            revealed: false,
            last_screen_ptr: 0,
            saved_windowed_frame: None,
            saved_style_mask: 0,
            presentation_path: MacOsPresentationPath::GpuDirect,
            cpu_mirror_active: false,
            last_telemetry: MacOsPresentTelemetry::default(),
            metal_driver,
            pointer_inside: false,
            pointer_locked: false,
            cached_glyph_atlas: (0, 0, 0),
            cached_image_atlas: (0, 0, 0),
        },
    );
    assert_eq!(
        mac_plat.window_id_for_native_handle(mock_win_addr),
        Some(wid)
    );
    assert_eq!(mac_plat.window_id_for_native_handle(0xDEAD), None);
    let ev_app_cls_name: &str = "EuvTestMockNsEventAppDef\0";
    let ev_app_cls: *mut c_void = if !objc_class(ev_app_cls_name).is_null() {
        objc_class(ev_app_cls_name)
    } else {
        let super_cls: *mut c_void = objc_class("NSObject\0");
        unsafe {
            let cls: *mut c_void =
                objc_allocateClassPair(super_cls, ev_app_cls_name.as_ptr().cast::<c_char>(), 0);
            if !cls.is_null() {
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("type\0"),
                    mock_ev_type_app_def as *const c_void,
                    c"Q@:".as_ptr(),
                );
                objc_registerClassPair(cls);
            }
            cls
        }
    };
    let ev_key_cls_name: &str = "EuvTestMockNsEventKeyUp\0";
    let ev_key_cls: *mut c_void = if !objc_class(ev_key_cls_name).is_null() {
        objc_class(ev_key_cls_name)
    } else {
        let super_cls: *mut c_void = objc_class("NSObject\0");
        unsafe {
            let cls: *mut c_void =
                objc_allocateClassPair(super_cls, ev_key_cls_name.as_ptr().cast::<c_char>(), 0);
            if !cls.is_null() {
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("type\0"),
                    mock_ev_type_key_up as *const c_void,
                    c"Q@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("window\0"),
                    mock_ev_window as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("modifierFlags\0"),
                    mock_ev_mods as *const c_void,
                    c"Q@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel("locationInWindow\0"),
                    mock_ev_loc as *const c_void,
                    c"{CGPoint=dd}@:".as_ptr(),
                );
                objc_registerClassPair(cls);
            }
            cls
        }
    };
    if !ev_app_cls.is_null() && !ev_key_cls.is_null() {
        let ev_app_alloc: *mut c_void = objc_send_ptr0(ev_app_cls, objc_sel("alloc\0"));
        let ev_app: *mut c_void = objc_send_ptr0(ev_app_alloc, objc_sel("init\0"));
        let ev_key_alloc: *mut c_void = objc_send_ptr0(ev_key_cls, objc_sel("alloc\0"));
        let ev_key: *mut c_void = objc_send_ptr0(ev_key_alloc, objc_sel("init\0"));
        let mut translated: Vec<WindowEvent> = Vec::new();
        assert!(!macos_translate_single_event(
            ev_app,
            mac_plat.get_mut_windows(),
            &mut translated
        ));
        assert!(macos_translate_single_event(
            ev_key,
            mac_plat.get_mut_windows(),
            &mut translated
        ));
        assert_eq!(translated.len(), 1);
        let _: *mut c_void = objc_send_ptr0(ev_app, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(ev_key, objc_sel("release\0"));
    }
    mac_plat.set_present_mode(PresentMode::VSync);
    assert_eq!(mac_plat.present_mode(), PresentMode::VSync);
    mac_plat.set_present_mode(PresentMode::Immediate);
    mac_plat.set_live_resize_active(WindowId::new(999), true);
    mac_plat.set_live_resize_active(wid, true);
    mac_plat.set_live_resize_active(wid, false);
    mac_plat.sync_live_resize_surface(WindowId::new(999), 640, 480, 640, 480, 1.0);
    mac_plat.sync_live_resize_surface(wid, 720, 540, 1440, 1080, 2.0);
    let updated_state: WindowState = mac_plat.window_state(wid).unwrap();
    assert_eq!(updated_state.get_physical_width(), 1440);
    assert_eq!(updated_state.get_physical_height(), 1080);
    mac_plat
        .apply_command(WindowCommand::SetSize(wid, 800, 600))
        .unwrap();
    assert!(!mac_plat.get_pending_events().is_empty());
    mac_plat.apply_command(WindowCommand::Close(wid)).unwrap();
    let _: *mut c_void = objc_send_ptr0(delegate_b, objc_sel("release\0"));
}

#[cfg(target_os = "linux")]
#[test]
fn linux_headless_wayland_xdg_shm_and_present_mode_contracts() {
    let mut shm_ring: WaylandShmSwapchain = WaylandShmSwapchain::with_ring_slots(0, 3);
    assert_eq!(shm_ring.slots.len(), 3);
    let shm_min: WaylandShmSwapchain = WaylandShmSwapchain::with_ring_slots(0, 0);
    assert_eq!(shm_min.slots.len(), 2);
    let _: &mut WaylandShmSwapchain = &mut shm_ring;

    let xdg_state: Arc<WaylandXdgState> = Arc::new(WaylandXdgState::default());
    let state_ptr: *mut c_void = Arc::as_ptr(&xdg_state).cast_mut().cast::<c_void>();
    unsafe {
        linux_xdg_wm_base_ping(null_mut(), null_mut(), 7);
        linux_xdg_toplevel_configure(null_mut(), null_mut(), 800, 600, null_mut());
        linux_xdg_toplevel_configure(state_ptr, null_mut(), 0, 0, null_mut());
        linux_xdg_toplevel_configure(state_ptr, null_mut(), 1280, 720, null_mut());
        linux_xdg_surface_configure(null_mut(), null_mut(), 11);
        linux_xdg_surface_configure(state_ptr, null_mut(), 12);
        linux_xdg_toplevel_close(null_mut(), null_mut());
        linux_xdg_toplevel_close(state_ptr, null_mut());
    }
    assert_eq!(xdg_state.pending_width.load(Ordering::Acquire), 1280);
    assert_eq!(xdg_state.pending_height.load(Ordering::Acquire), 720);
    assert!(xdg_state.configure_ready.load(Ordering::Acquire));
    assert!(xdg_state.close_requested.load(Ordering::Acquire));
    linux_wayland_destroy_xdg_proxies(0, 0);
    linux_wayland_set_title(0, "Headless Wayland");

    let mut linux_plat: LinuxPlatform = LinuxPlatform::default();
    assert_eq!(linux_plat.present_mode(), PresentMode::VSync);
    linux_plat.set_present_mode(PresentMode::VSync);
    assert_eq!(linux_plat.present_mode(), PresentMode::VSync);
    linux_plat.set_present_mode(PresentMode::Immediate);
    let wid: WindowId = WindowId::new(77);
    let mut w_cfg: WindowConfig = WindowConfig::default();
    w_cfg.set_size(640, 480);
    let w_state: WindowState = WindowState::from_config(wid, &w_cfg, 1.0);
    let _: Option<LinuxWindowRecord> = linux_plat.get_mut_windows().insert(
        wid,
        LinuxWindowRecord {
            config: w_cfg,
            state: w_state,
            is_wayland: true,
            display: 0,
            window: 0,
            gc: 0,
            visual: 0,
            depth: 24,
            wm_delete_atom: 0,
            revealed: true,
            mit_shm_available: false,
            wayland_vulkan_wsi: false,
            xlib_vulkan_wsi: false,
            wl_compositor: 0,
            wl_shm: 0,
            wl_surface_version: 4,
            wayland_output_refresh_milli_hz: 0,
            wayland_presentation_time_ns: 0,
            wayland_frame_callback_pending: false,
            presentation_mode: LinuxPresentationMode::WaylandShmSoftware,
            cpu_mirror_active: true,
            last_telemetry: LinuxPresentTelemetry::default(),
            wayland_shm: Some(Arc::new(RwLock::new(WaylandShmSwapchain::with_ring_slots(
                0, 3,
            )))),
            egl_gles: None,
            xdg_wm_base: 0,
            xdg_surface: 0,
            xdg_toplevel: 0,
            xdg_state: Some(Arc::clone(&xdg_state)),
            pointer_locked: false,
            pointer_lock_center: (0, 0),
        },
    );
    let mut drained: Vec<WindowEvent> = Vec::new();
    linux_drain_wayland_xdg_events(linux_plat.get_mut_windows(), &mut drained);
    assert!(drained.iter().any(|ev: &WindowEvent| matches!(
        *ev,
        WindowEvent::CloseRequested(id) if id == wid
    )));
    assert!(drained.iter().any(|ev: &WindowEvent| matches!(
        *ev,
        WindowEvent::Resized(id, 1280, 720, _) if id == wid
    )));
    linux_plat
        .apply_command(WindowCommand::SetTitle(wid, "Wayland Title".to_string()))
        .unwrap();
    linux_plat
        .apply_command(WindowCommand::SetSize(wid, 900, 600))
        .unwrap();
    assert!(
        linux_plat
            .get_pending_events()
            .iter()
            .any(|ev: &WindowEvent| matches!(
                *ev,
                WindowEvent::Resized(id, 900, 600, _) if id == wid
            ))
    );
    linux_plat.apply_command(WindowCommand::Close(wid)).unwrap();
}

#[test]
fn hover_style_without_radius_inherits_base_corner_radius() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(240, 160).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut btn_id: NodeId = NodeId::default();
    let bg_color: Color = Color::hex(0xFFFFFF);
    let idle_color: Color = Color::hex(0xE2E8F0);
    let hover_color: Color = Color::hex(0x2563EB);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(24.0))
                .background(bg_color),
        );
        btn_id = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(44.0))
                .radius(14.0)
                .background(idle_color)
                .cursor(CursorIcon::Pointer),
        );
        ctx.on_click(btn_id, |_: &Event| {});
        let mut hover_paint: PaintStyle = PaintStyle::default();
        let _: &mut PaintStyle = hover_paint.set_background(Some(hover_color));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(btn_id) {
                    let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                }
            },
            (),
        );
        ctx.append(root, btn_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let btn_rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(btn_id)
                .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            btn_rect.get_x() + btn_rect.get_width() * 0.5,
            btn_rect.get_y() + btn_rect.get_height() * 0.5,
        ),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let dl: &DisplayList = app.get_renderer().get_display_list();
    let hovered_radius: Option<f32> = dl.get_commands().iter().find_map(|cmd: &DrawCommand| {
        if let DrawCommand::FillRoundedRect { color, radius, .. } = cmd
            && *color == hover_color
        {
            Some(radius.max_radius())
        } else {
            None
        }
    });
    assert_eq!(hovered_radius, Some(14.0));
    let fb: &Framebuffer = app.get_renderer().framebuffer().unwrap();
    let corner_px: Color = fb
        .get_pixel(btn_rect.get_x() as u32, btn_rect.get_y() as u32)
        .unwrap();
    assert_eq!(corner_px, bg_color);
    let center_px: Color = fb
        .get_pixel(
            (btn_rect.get_x() + btn_rect.get_width() * 0.5) as u32,
            (btn_rect.get_y() + btn_rect.get_height() * 0.5) as u32,
        )
        .unwrap();
    assert_eq!(center_px, hover_color);
}

#[test]
fn paint_pass_retained_scroll_index_matches_uncached_display_list_bit_exactly() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut scroll_style: Style = Style::default().column();
    scroll_style
        .get_mut_layout()
        .set_width(Length::Number(640.0));
    scroll_style
        .get_mut_layout()
        .set_height(Length::Number(320.0));
    scroll_style.get_mut_layout().set_overflow(Overflow::Scroll);
    let scroll_id: NodeId = tree.create_scroll_view(scroll_style);
    tree.append_child(root, scroll_id);
    let mut row_style: Style = Style::default().row();
    row_style.get_mut_layout().set_width(Length::Percent(100.0));
    row_style.get_mut_layout().set_height(Length::Number(28.0));
    row_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(28, 34, 48)));
    let mut text_style: Style = Style::default();
    text_style.get_mut_text().set_font_size(12.0);
    for idx in 0..256usize {
        let row_node: NodeId = tree.create_view(row_style);
        let label: NodeId = tree.create_text(format!("Row #{idx}"), text_style);
        tree.append_child(row_node, label);
        tree.append_child(scroll_id, row_node);
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(640.0, 320.0);
    let _: LayoutStats = engine.compute(&mut tree, viewport);
    let mut retained_dl: DisplayList = DisplayList::default();
    let mut uncached_dl: DisplayList = DisplayList::default();
    let mut cache: PaintFragmentCache = PaintFragmentCache::default();
    PaintPass::build_retained(
        &tree,
        viewport,
        2.0,
        Color::rgb(12, 16, 24),
        true,
        &mut retained_dl,
        &mut cache,
    );
    for scroll_y in [0.0_f32, 320.0, 1800.0, 4200.0, 6800.0] {
        tree.set_scroll_offset(scroll_id, Point::new(0.0, scroll_y));
        PaintPass::build_retained(
            &tree,
            viewport,
            2.0,
            Color::rgb(12, 16, 24),
            false,
            &mut retained_dl,
            &mut cache,
        );
        PaintPass::build(
            &tree,
            viewport,
            2.0,
            Color::rgb(12, 16, 24),
            &mut uncached_dl,
        );
        assert_eq!(retained_dl.get_commands(), uncached_dl.get_commands());
    }
    assert!(cache.get_scroll_index_hits() >= 4);
}

#[test]
fn hardware_renderer_retained_batch_cache_and_empty_clip_cull_preserve_exact_output() {
    let viewport: Size = Size::new(800.0, 600.0);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(viewport, 2.0);
    dl.push(DrawCommand::Clear(Color::rgb(14, 18, 28)));
    dl.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 400.0, 300.0)));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(20.0, 20.0, 160.0, 48.0),
        color: Color::rgb(32, 48, 84),
        radius: CornerRadius::all(8.0),
        border: Border::new(1.0, Color::rgb(96, 120, 164)),
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(32.0, 32.0, 136.0, 22.0),
        text: "Hardware Cache Check".to_string(),
        style: *TextStyle::default()
            .set_font_size(14.0)
            .set_color(COLOR_WHITE),
    });
    dl.push(DrawCommand::PushClip(Rect::new(500.0, 400.0, 100.0, 80.0)));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(510.0, 410.0, 60.0, 40.0),
        color: Color::rgb(220, 40, 40),
        radius: CornerRadius::all(4.0),
        border: Border::default(),
    });
    dl.push(DrawCommand::PopClip);
    dl.push(DrawCommand::PopClip);
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        1600,
        1200,
        RenderConfig::hardware(),
        false,
    );
    let first_res: (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    let first_batches: Vec<GpuBatch> = hw.active_batches_slice().to_vec();
    let first_telemetry: (usize, usize, usize, usize, usize) = hw.last_frame_telemetry();
    let second_res: (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    let second_batches: Vec<GpuBatch> = hw.active_batches_slice().to_vec();
    let second_telemetry: (usize, usize, usize, usize, usize) = hw.last_frame_telemetry();
    assert_eq!(first_res, second_res);
    assert_eq!(first_batches, second_batches);
    assert_eq!(first_telemetry, second_telemetry);
    assert!(hw.get_retained_batch_hits() >= 1);
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(420.0, 20.0, 80.0, 40.0),
        color: Color::rgb(40, 180, 110),
        radius: CornerRadius::all(6.0),
        border: Border::default(),
    });
    let _: (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    assert_ne!(hw.active_batches_slice(), first_batches.as_slice());
}

#[test]
fn software_multi_rect_damage_matches_full_redraw_and_uses_single_prepare_pass() {
    let viewport: Size = Size::new(640.0, 480.0);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(viewport, 1.0);
    dl.push(DrawCommand::Clear(Color::rgb(14, 18, 28)));
    let text_style: TextStyle = *TextStyle::default()
        .set_font_size(13.0)
        .set_color(Color::rgb(235, 240, 250));
    for row in 0..4usize {
        for col in 0..4usize {
            let x: f32 = 16.0 + (col as f32) * 154.0;
            let y: f32 = 16.0 + (row as f32) * 112.0;
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(x, y, 140.0, 96.0),
                color: Color::rgb(28 + ((row * 10) as u8), 36 + ((col * 10) as u8), 58),
                radius: CornerRadius::all(8.0),
                border: Border::new(1.0, Color::rgb(78, 92, 120)),
            });
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(x + 8.0, y + 10.0, 124.0, 22.0),
                text: format!("Card {row}:{col}"),
                style: text_style,
            });
        }
    }
    let mut sw_ref: SoftwareRenderer =
        SoftwareRenderer::with_config(640, 480, RenderConfig::software());
    let _: (usize, usize) = sw_ref.render(&dl, DamageRegion::full());
    let mut sw_multi: SoftwareRenderer =
        SoftwareRenderer::with_config(640, 480, RenderConfig::software());
    let _: (usize, usize) = sw_multi.render(&dl, DamageRegion::full());
    let before_prepares: u64 = sw_multi.get_prepare_pass_count();
    let mut damage: DamageRegion = DamageRegion::default();
    damage.add_rect(Rect::new(16.0, 16.0, 140.0, 96.0));
    damage.add_rect(Rect::new(324.0, 16.0, 140.0, 96.0));
    damage.add_rect(Rect::new(170.0, 240.0, 140.0, 96.0));
    damage.add_rect(Rect::new(478.0, 352.0, 140.0, 96.0));
    let _: (usize, usize) = sw_multi.render(&dl, damage);
    assert_eq!(sw_multi.get_prepare_pass_count() - before_prepares, 1);
    assert_eq!(
        sw_multi.get_framebuffer().fnv1a_hash(),
        sw_ref.get_framebuffer().fnv1a_hash()
    );
}

#[test]
fn visual_quality_gamma_glyph_blending_and_gpu_gradient_dithering_are_active() {
    let mut fb: Framebuffer = Framebuffer::allocate(4, 1);
    fb.clear(COLOR_BLACK);
    let cov: [u8; 4] = [0, 128, 128, 255];
    let shaded: usize = fb.blend_glyph_row(0, 0, &cov, COLOR_WHITE);
    assert_eq!(shaded, 3);
    let mid_px: Color = fb.get_pixel(1, 0).unwrap();
    assert!(
        mid_px.get_red().abs_diff(128) <= 1,
        "canonical sRGB straight-alpha 50% white-on-black glyph coverage should be 128 +/- 1, got {}",
        mid_px.get_red()
    );
    assert!(WGSL_UI_SHADER.contains("grad_dither"));
    assert!(MSL_UI_SHADER.contains("grad_dither"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("grad_dither"));
    assert!(HLSL_UI_SHADER.contains("grad_dither"));
}

#[test]
fn software_portal_scrim_fade_reuses_lut_and_matches_full_redraw_bit_exactly() {
    let viewport: Size = Size::new(240.0, 180.0);
    let mut cached_sw: SoftwareRenderer =
        SoftwareRenderer::with_config(240, 180, RenderConfig::software());
    let mut uncached_sw: SoftwareRenderer =
        SoftwareRenderer::with_config(240, 180, RenderConfig::software());
    let mut dl: DisplayList = DisplayList::default();
    let alphas: [u8; 6] = [24, 48, 72, 96, 128, 64];
    for (step, &alpha) in alphas.iter().enumerate() {
        dl.reset(viewport, 1.0);
        dl.push(DrawCommand::Clear(Color::rgb(240, 244, 250)));
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(16.0, 16.0, 208.0, 64.0),
            color: Color::rgb(40, 96, 180),
            radius: CornerRadius::all(10.0),
            border: Border::new(1.0, Color::rgb(20, 50, 110)),
        });
        let split: usize = dl.len();
        dl.finalize_base_layer(split);
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(0.0, 0.0, 240.0, 180.0),
            color: Color::rgba(15, 23, 42, alpha),
            radius: CornerRadius::all(0.0),
            border: Border::default(),
        });
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(140.0 - (step as f32) * 8.0, 0.0, 100.0, 180.0),
            color: COLOR_WHITE,
            radius: CornerRadius::all(0.0),
            border: Border::default(),
        });
        let _: (usize, usize) = cached_sw.render(&dl, DamageRegion::full());
        uncached_sw.set_base_cache_hash(0);
        uncached_sw.set_prev_base_hash(0);
        let _: (usize, usize) = uncached_sw.render(&dl, DamageRegion::full());
        assert_eq!(
            cached_sw.get_framebuffer().fnv1a_hash(),
            uncached_sw.get_framebuffer().fnv1a_hash()
        );
    }
}

#[test]
fn hardware_renderer_mid_frame_image_atlas_shelf_reset_preserves_all_visible_images() {
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        1440,
        2400,
        RenderConfig::hardware(),
        false,
    );
    let tile_w: u32 = 2048;
    let tile_h: u32 = 1538;
    let make_solid = move |r: u8, g: u8, b: u8| -> Arc<Vec<u8>> {
        let mut px: Vec<u8> = vec![0u8; (tile_w * tile_h * 4) as usize];
        for chunk in px.as_chunks_mut::<4>().0.iter_mut() {
            *chunk = [r, g, b, 255];
        }
        Arc::new(px)
    };
    let expected: [[u8; 4]; 6] = [
        [220, 30, 40, 255],
        [30, 210, 80, 255],
        [40, 90, 230, 255],
        [235, 185, 25, 255],
        [195, 55, 215, 255],
        [35, 195, 210, 255],
    ];
    let mut scroll_dl: DisplayList = DisplayList::default();
    scroll_dl.reset(Size::new(1440.0, 2400.0), 1.0);
    for (idx, &[r, g, b, _]) in expected.iter().enumerate() {
        scroll_dl.push(DrawCommand::SharedImage {
            rect: Rect::new(24.0, 16.0 + (idx as f32) * 380.0, 680.0, 360.0),
            width: tile_w,
            height: tile_h,
            pixels: make_solid(r, g, b),
            radius: CornerRadius::default(),
            opacity: 1.0,
        });
    }
    let _: (usize, usize) = hw.render(&scroll_dl, DamageRegion::full()).unwrap();
    let atlas: &IncrementalGpuImageAtlas = hw.get_gpu_image_atlas();
    let atlas_w: u32 = atlas.get_width();
    let atlas_h: u32 = atlas.get_height();
    let pixels: &[u8] = atlas.get_pixels().as_slice();
    let mut sampled_colors: Vec<[u8; 4]> = Vec::new();
    for batch in hw.active_batches_slice().iter() {
        for prim in batch.get_primitives().iter() {
            if (prim.get_kind_flags() & 0xF) == (PrimKind::ImageTexture as u32) {
                let uv: [u16; 4] = prim.get_uv_rect();
                let u_mid: f32 = ((f32::from(uv[0]) + f32::from(uv[2])) * 0.5) / 65535.0;
                let v_mid: f32 = ((f32::from(uv[1]) + f32::from(uv[3])) * 0.5) / 65535.0;
                let tx: usize = ((u_mid * (atlas_w as f32)) as usize).min((atlas_w - 1) as usize);
                let ty: usize = ((v_mid * (atlas_h as f32)) as usize).min((atlas_h - 1) as usize);
                let off: usize = (ty * (atlas_w as usize) + tx) * 4;
                sampled_colors.push([
                    pixels[off],
                    pixels[off + 1],
                    pixels[off + 2],
                    pixels[off + 3],
                ]);
            }
        }
    }
    assert_eq!(sampled_colors.len(), 6);
    for (idx, &exp_col) in expected.iter().enumerate() {
        assert_eq!(sampled_colors[idx], exp_col);
    }
}

#[test]
fn hardware_renderer_full_command_lowering_culling_caret_and_cache_paths() {
    let clip_arr: [f32; 4] = [0.0, 0.0, 800.0, 600.0];
    let rr_rounded: GpuQuadInstance = GpuQuadInstance::from_rounded_rect(
        Rect::new(10.0, 12.0, 80.0, 40.0),
        Color::rgb(20, 40, 60),
        CornerRadius::all(6.0),
        Border::new(1.3, Color::rgb(200, 210, 220)),
        clip_arr,
        2.0,
        true,
    );
    assert_eq!(rr_rounded.stroke_or_blur, 3.0);
    let rr_unrounded: GpuQuadInstance = GpuQuadInstance::from_rounded_rect(
        Rect::new(10.0, 12.0, 80.0, 40.0),
        Color::rgb(20, 40, 60),
        CornerRadius::all(6.0),
        Border::new(1.3, Color::rgb(200, 210, 220)),
        clip_arr,
        2.0,
        false,
    );
    assert!((rr_unrounded.stroke_or_blur - 2.6).abs() < 0.01);
    let rr_noborder: GpuQuadInstance = GpuQuadInstance::from_rounded_rect(
        Rect::new(10.0, 12.0, 80.0, 40.0),
        Color::rgb(20, 40, 60),
        CornerRadius::default(),
        Border::default(),
        clip_arr,
        1.0,
        true,
    );
    assert_eq!(rr_noborder.stroke_or_blur, 0.0);
    let grad_inst: GpuQuadInstance = GpuQuadInstance::from_linear_gradient(
        Rect::new(0.0, 0.0, 100.0, 50.0),
        LinearGradient::new(45.0, Color::rgb(10, 20, 30), Color::rgb(200, 180, 160)),
        CornerRadius::all(4.0),
        clip_arr,
        1.0,
    );
    assert_eq!(grad_inst.kind, GpuPrimitiveKind::Gradient as u32);
    let sh_inst: GpuQuadInstance = GpuQuadInstance::from_box_shadow(
        Rect::new(20.0, 20.0, 100.0, 40.0),
        CornerRadius::all(8.0),
        Shadow::new(2.0, 4.0, 10.0, 1.0, Color::rgba(0, 0, 0, 96)),
        clip_arr,
        1.0,
        64.0,
    );
    assert_eq!(sh_inst.kind, GpuPrimitiveKind::Shadow as u32);
    let circ_inst: GpuQuadInstance = GpuQuadInstance::from_circle(
        Point::new(50.0, 50.0),
        12.0,
        Color::rgb(255, 0, 0),
        clip_arr,
        1.0,
    );
    assert_eq!(circ_inst.kind, GpuPrimitiveKind::Circle as u32);
    let line_inst: GpuQuadInstance = GpuQuadInstance::from_line(
        Point::new(10.0, 10.0),
        Point::new(90.0, 40.0),
        Color::rgb(0, 255, 0),
        2.0,
        clip_arr,
        1.0,
    );
    assert_eq!(line_inst.kind, GpuPrimitiveKind::Line as u32);
    let tri_inst: GpuQuadInstance = GpuQuadInstance::from_triangle(
        Point::new(10.0, 10.0),
        Point::new(60.0, 10.0),
        Point::new(35.0, 50.0),
        Color::rgb(0, 0, 255),
        clip_arr,
        1.0,
    );
    assert_eq!(tri_inst.kind, GpuPrimitiveKind::Triangle as u32);
    let mut glyph_atlas: GlyphAtlas = GlyphAtlas::default();
    let font_prov: NativeSystemFont = NativeSystemFont::default();
    let caret_style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_letter_spacing(0.5);
    let caret_rect: Rect = Rect::new(10.0, 10.0, 200.0, 80.0);
    let q_atlas_fp: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "line1\nhi\tthere   ",
        Some(("hi\tthere", 2, 18.0)),
        (caret_rect, caret_rect),
        caret_style,
        (16.0, 2.0, true),
        Some(&mut glyph_atlas),
        Some(&font_prov),
    );
    assert!(q_atlas_fp[0] > 20.0);
    let q_atlas_nofp: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "abc  ",
        Some(("abc", 1, 18.0)),
        (caret_rect, caret_rect),
        caret_style,
        (16.0, 1.0, false),
        Some(&mut glyph_atlas),
        None,
    );
    assert!(q_atlas_nofp[0] > 10.0);
    let q_no_atlas: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "hello",
        Some(("hello", 1, 18.0)),
        (caret_rect, caret_rect),
        caret_style,
        (16.0, 1.0, false),
        None,
        None,
    );
    assert!(q_no_atlas[0] > 10.0);
    let q_empty: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "",
        None,
        (caret_rect, caret_rect),
        caret_style,
        (16.0, 1.0, false),
        None,
        None,
    );
    assert_eq!(q_empty[0], 10.0);
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        640,
        480,
        RenderConfig::hardware(),
        false,
    );
    let _: &mut HardwareRenderer = hw.set_font_provider(NativeSystemFont::default());
    let _: &mut HardwareRenderer = hw.set_per_glyph_atlas(true);
    let mut img_px: Vec<u8> = vec![0u8; 64 * 64 * 4];
    for chunk in img_px.as_chunks_mut::<4>().0.iter_mut() {
        *chunk = [120, 180, 240, 255];
    }
    let img_buf: ImageBuffer = ImageBuffer::new(64, 64, img_px.clone());
    let shared_px: Arc<Vec<u8>> = Arc::new(img_px);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(640.0, 480.0), 1.0);
    dl.push(DrawCommand::Clear(Color::rgb(12, 16, 24)));
    dl.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 640.0, 480.0)));
    dl.push(DrawCommand::PushClip(Rect::new(2000.0, 2000.0, 40.0, 40.0)));
    dl.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 10.0, 10.0)));
    dl.push(DrawCommand::PushRoundedClip {
        rect: Rect::new(0.0, 0.0, 10.0, 10.0),
        radius: CornerRadius::all(4.0),
    });
    dl.push(DrawCommand::Clear(Color::rgb(15, 20, 28)));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(10.0, 10.0, 20.0, 20.0),
        color: Color::rgb(90, 90, 90),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    dl.push(DrawCommand::PopClip);
    dl.push(DrawCommand::PopClip);
    dl.push(DrawCommand::PopClip);
    dl.push(DrawCommand::PushRoundedClip {
        rect: Rect::new(2000.0, 2000.0, 40.0, 40.0),
        radius: CornerRadius::all(6.0),
    });
    dl.push(DrawCommand::PopClip);
    dl.push(DrawCommand::PushRoundedClip {
        rect: Rect::new(8.0, 8.0, 624.0, 464.0),
        radius: CornerRadius::all(10.0),
    });
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(20.0, 20.0, 120.0, 60.0),
        color: Color::rgb(40, 80, 160),
        radius: CornerRadius::all(8.0),
        border: Border::new(1.0, Color::rgb(200, 200, 200)),
    });
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(900.0, 900.0, 40.0, 40.0),
        color: Color::rgb(40, 80, 160),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    dl.push(DrawCommand::LinearGradientRect {
        rect: Rect::new(150.0, 20.0, 120.0, 60.0),
        gradient: LinearGradient::new(90.0, Color::rgb(255, 80, 40), Color::rgb(40, 80, 255)),
        radius: CornerRadius::all(6.0),
    });
    dl.push(DrawCommand::LinearGradientRect {
        rect: Rect::new(900.0, 900.0, 40.0, 40.0),
        gradient: LinearGradient::new(0.0, Color::rgb(255, 80, 40), Color::rgb(40, 80, 255)),
        radius: CornerRadius::default(),
    });
    dl.push(DrawCommand::BoxShadow {
        rect: Rect::new(20.0, 100.0, 100.0, 40.0),
        radius: CornerRadius::all(6.0),
        shadow: Shadow::new(0.0, 4.0, 8.0, 0.0, Color::rgba(0, 0, 0, 80)),
    });
    dl.push(DrawCommand::BoxShadow {
        rect: Rect::new(950.0, 950.0, 40.0, 40.0),
        radius: CornerRadius::default(),
        shadow: Shadow::new(0.0, 2.0, 4.0, 0.0, Color::rgba(0, 0, 0, 80)),
    });
    dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(140.0, 100.0, 100.0, 40.0),
        radius: CornerRadius::all(8.0),
        blur_radius: 10.0,
    });
    dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(950.0, 950.0, 40.0, 40.0),
        radius: CornerRadius::default(),
        blur_radius: 8.0,
    });
    let center_style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_align(TextAlign::Center)
        .set_overflow(TextOverflow::Clip);
    let right_style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_align(TextAlign::Right)
        .set_overflow(TextOverflow::Ellipsis);
    let wrap_style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_overflow(TextOverflow::Wrap);
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 160.0, 140.0, 24.0),
        text: "Hello\tWorld 中文".to_string(),
        style: center_style,
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 190.0, 80.0, 24.0),
        text: "Right aligned very long text".to_string(),
        style: right_style,
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 220.0, 120.0, 60.0),
        text: "Multi line wrapped text spanning two lines easily".to_string(),
        style: wrap_style,
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(900.0, 900.0, 100.0, 24.0),
        text: "Culled text".to_string(),
        style: center_style,
    });
    dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(20.0, 290.0, 180.0, 24.0),
        content_rect: Rect::new(20.0, 290.0, 180.0, 24.0),
        text: "caret single  ".to_string(),
        style: center_style,
        caret_height: 16.0,
        color: Color::rgb(255, 255, 255),
        multiline: false,
    });
    dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(20.0, 320.0, 180.0, 48.0),
        content_rect: Rect::new(20.0, 320.0, 180.0, 48.0),
        text: "line one\nline two".to_string(),
        style: wrap_style,
        caret_height: 16.0,
        color: Color::rgb(255, 255, 255),
        multiline: true,
    });
    dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(900.0, 900.0, 100.0, 24.0),
        content_rect: Rect::new(900.0, 900.0, 100.0, 24.0),
        text: "offscreen".to_string(),
        style: center_style,
        caret_height: 16.0,
        color: Color::rgb(255, 255, 255),
        multiline: false,
    });
    dl.push(DrawCommand::Image {
        rect: Rect::new(280.0, 20.0, 64.0, 64.0),
        buffer: img_buf.clone(),
        radius: CornerRadius::all(6.0),
        opacity: 1.0,
    });
    dl.push(DrawCommand::Image {
        rect: Rect::new(900.0, 900.0, 64.0, 64.0),
        buffer: img_buf.clone(),
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    dl.push(DrawCommand::SharedImage {
        rect: Rect::new(360.0, 20.0, 64.0, 64.0),
        width: 64,
        height: 64,
        pixels: shared_px.clone(),
        radius: CornerRadius::all(4.0),
        opacity: 1.0,
    });
    dl.push(DrawCommand::SharedImage {
        rect: Rect::new(900.0, 900.0, 64.0, 64.0),
        width: 64,
        height: 64,
        pixels: shared_px,
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    dl.push(DrawCommand::Circle {
        center: Point::new(480.0, 50.0),
        radius: 20.0,
        color: Color::rgb(255, 160, 40),
    });
    dl.push(DrawCommand::Circle {
        center: Point::new(950.0, 950.0),
        radius: 10.0,
        color: Color::rgb(255, 160, 40),
    });
    dl.push(DrawCommand::Line {
        from: Point::new(280.0, 120.0),
        to: Point::new(420.0, 150.0),
        color: Color::rgb(60, 220, 140),
        width: 2.0,
    });
    dl.push(DrawCommand::Line {
        from: Point::new(900.0, 900.0),
        to: Point::new(940.0, 940.0),
        color: Color::rgb(60, 220, 140),
        width: 2.0,
    });
    dl.push(DrawCommand::Triangle {
        p0: Point::new(450.0, 110.0),
        p1: Point::new(510.0, 110.0),
        p2: Point::new(480.0, 160.0),
        color: Color::rgb(180, 90, 255),
    });
    dl.push(DrawCommand::Triangle {
        p0: Point::new(900.0, 900.0),
        p1: Point::new(920.0, 900.0),
        p2: Point::new(910.0, 920.0),
        color: Color::rgb(180, 90, 255),
    });
    dl.push(DrawCommand::SpriteRegion {
        rect: Rect::new(280.0, 180.0, 48.0, 48.0),
        buffer: img_buf.clone(),
        src_rect: Rect::new(0.0, 0.0, 32.0, 32.0),
        tint: Color::rgb(255, 255, 255),
    });
    dl.push(DrawCommand::SpriteRegion {
        rect: Rect::new(900.0, 900.0, 48.0, 48.0),
        buffer: img_buf,
        src_rect: Rect::new(0.0, 0.0, 32.0, 32.0),
        tint: Color::rgb(255, 255, 255),
    });
    dl.push(DrawCommand::ExternalSurface {
        rect: Rect::new(350.0, 180.0, 120.0, 80.0),
        radius: CornerRadius::all(8.0),
    });
    dl.push(DrawCommand::ExternalSurface {
        rect: Rect::new(950.0, 950.0, 40.0, 40.0),
        radius: CornerRadius::default(),
    });
    dl.push(DrawCommand::PopClip);
    dl.push(DrawCommand::PopClip);
    let (sub1, px1): (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    assert!(sub1 > 0 && px1 == 640 * 480);
    let (sub2, _): (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    assert!(sub2 > 0);
    let _: &mut HardwareRenderer = hw.set_enable_readback(true);
    let (sub3, _): (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    assert!(sub3 > 0);
    let rb: &Framebuffer = hw.capture_reference_readback(&dl, DamageRegion::full());
    assert_eq!(rb.get_width(), 640);
    let _: usize = hw.complete_gpu_fence(hw.get_last_fence_id());
    let _: usize = hw.trim_gpu_caches(0.5);
    let _: &mut HardwareRenderer = hw.set_per_glyph_atlas(false);
    let (sub4, _): (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    assert!(sub4 > 0);
    let mut repack_hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        1440,
        2400,
        RenderConfig::hardware(),
        false,
    );
    let mut big_dl: DisplayList = DisplayList::default();
    big_dl.reset(Size::new(1440.0, 2400.0), 1.0);
    let big_w: u32 = 1100;
    let big_h: u32 = 1100;
    for idx in 0..17u8 {
        let mut px: Vec<u8> = vec![0u8; (big_w * big_h * 4) as usize];
        px[0] = idx.wrapping_mul(13);
        px[1] = 200;
        px[2] = 100;
        px[3] = 255;
        let buf: ImageBuffer = ImageBuffer::new(big_w, big_h, px);
        if idx < 15 {
            big_dl.push(DrawCommand::Image {
                rect: Rect::new(10.0, 10.0 + f32::from(idx) * 120.0, 100.0, 100.0),
                buffer: buf,
                radius: CornerRadius::default(),
                opacity: 1.0,
            });
        } else {
            big_dl.push(DrawCommand::SpriteRegion {
                rect: Rect::new(200.0, 10.0 + f32::from(idx - 15) * 120.0, 100.0, 100.0),
                buffer: buf,
                src_rect: Rect::new(0.0, 0.0, 500.0, 500.0),
                tint: COLOR_WHITE,
            });
        }
    }
    let (repack_sub, _): (usize, usize) = repack_hw.render(&big_dl, DamageRegion::full()).unwrap();
    assert!(repack_sub > 0);
}

#[test]
fn app_runner_pointer_leave_ime_preedit_input_shortcuts_and_clipped_hscroll() {
    reset_reactive_runtime();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win_cfg
        .set_size(480, 360)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let scene: SceneHandle = app.get_scene().clone();
    let wid: WindowId = app.get_window_state().get_id();
    let (hover_id, multi_input_id, single_input_id, text_id, scroll_id): (
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
    ) = scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let col: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .width(Length::Number(480.0))
                    .height(Length::Number(360.0))
                    .gap(4.0),
            );
            let hover_btn: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(120.0))
                    .height(Length::Number(28.0))
                    .cursor(CursorIcon::Pointer)
                    .background(Color::rgb(30, 40, 60)),
            );
            let mut multi_st: InputNodeState = InputNodeState::text("alpha beta\ngamma delta");
            let _: &mut InputNodeState = multi_st.set_multiline(true);
            let multi_in: NodeId = tree.create_input(
                multi_st,
                Style::default()
                    .width(Length::Number(300.0))
                    .height(Length::Number(64.0))
                    .font_size(14.0),
            );
            let single_st: InputNodeState = InputNodeState::text("single");
            let single_in: NodeId = tree.create_input(
                single_st,
                Style::default()
                    .width(Length::Number(240.0))
                    .height(Length::Number(28.0))
                    .font_size(14.0),
            );
            let sel_txt: NodeId = tree.create_text(
                "Selectable copy text line".to_string(),
                Style::default()
                    .width(Length::Number(240.0))
                    .height(Length::Number(24.0))
                    .font_size(14.0)
                    .selectable(true),
            );
            let clip_outer: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(240.0))
                    .height(Length::Number(100.0))
                    .overflow(Overflow::Hidden)
                    .border(1.0, Color::rgb(80, 90, 100)),
            );
            let scroller: NodeId = tree.create_scroll_view(
                Style::default()
                    .column()
                    .width(Length::Number(240.0))
                    .height(Length::Number(140.0))
                    .overflow(Overflow::Scroll),
            );
            let wide_tall: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(900.0))
                    .height(Length::Number(600.0)),
            );
            tree.append_child(scroller, wide_tall);
            tree.append_child(clip_outer, scroller);
            tree.append_child(col, hover_btn);
            tree.append_child(col, multi_in);
            tree.append_child(col, single_in);
            tree.append_child(col, sel_txt);
            tree.append_child(col, clip_outer);
            tree.append_child(root, col);
            (hover_btn, multi_in, single_in, sel_txt, scroller)
        },
        (
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
        ),
    );
    scene.with_write(
        |tree: &mut SceneTree| {
            let noop_a: EventHandler = Rc::new(RefCell::new(|_: &Event| {}));
            let noop_b: EventHandler = Rc::new(RefCell::new(|_: &Event| {}));
            if let Some(node) = tree.get_node_mut(multi_input_id) {
                let _: &mut EventHandlers = node.get_mut_handlers().set_on_change(Some(noop_a));
            }
            if let Some(node) = tree.get_node_mut(single_input_id) {
                let _: &mut EventHandlers = node.get_mut_handlers().set_on_change(Some(noop_b));
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let _: NodeId = hover_id;
    let no_mods: Modifiers = Modifiers::default();
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("ignored".to_string(), None),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(20.0, 12.0),
    ));
    app.set_idle_badge_paint_pending(true);
    app.dispatch_coalesced_window_events(vec![
        WindowEvent::PointerLeave(wid),
        WindowEvent::PointerLeave(wid),
    ]);
    assert_eq!(app.get_last_cursor(), CursorIcon::Default);
    let outside_ptr: PointerEvent = PointerEvent::mouse(-12.0, -5.0);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, outside_ptr));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, outside_ptr));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::End, no_mods, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Home, no_mods, false),
    ));
    let hbar_rect: Rect = scene.with_read(
        |tree: &SceneTree| tree.node_screen_bounds(scroll_id).unwrap_or_default(),
        Rect::default(),
    );
    let hbar_down: PointerEvent = PointerEvent::new(
        2,
        PointerDevice::Mouse,
        Point::new(hbar_rect.get_x() + 40.0, hbar_rect.get_y() + 94.0),
        PointerButton::Primary,
        1.0,
        no_mods,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, hbar_down));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, hbar_down));
    let txt_rect: Rect = scene.with_read(
        |tree: &SceneTree| tree.node_screen_bounds(text_id).unwrap_or_default(),
        Rect::default(),
    );
    let txt_down: PointerEvent = PointerEvent::new(
        3,
        PointerDevice::Mouse,
        Point::new(txt_rect.get_x() + 8.0, txt_rect.get_y() + 8.0),
        PointerButton::Primary,
        1.0,
        no_mods,
    );
    let txt_drag: PointerEvent = PointerEvent::new(
        3,
        PointerDevice::Mouse,
        Point::new(txt_rect.get_x() + 80.0, txt_rect.get_y() + 8.0),
        PointerButton::Primary,
        1.0,
        no_mods,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, txt_down));
    app.dispatch_window_event(WindowEvent::PointerMove(wid, txt_drag));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, txt_drag));
    let in_rect: Rect = scene.with_read(
        |tree: &SceneTree| tree.node_screen_bounds(multi_input_id).unwrap_or_default(),
        Rect::default(),
    );
    let in_down: PointerEvent = PointerEvent::new(
        4,
        PointerDevice::Mouse,
        Point::new(in_rect.get_x() + 10.0, in_rect.get_y() + 10.0),
        PointerButton::Primary,
        1.0,
        no_mods,
    );
    let in_drag: PointerEvent = PointerEvent::new(
        4,
        PointerDevice::Mouse,
        Point::new(in_rect.get_x() + 90.0, in_rect.get_y() + 10.0),
        PointerButton::Primary,
        1.0,
        no_mods,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, in_down));
    app.dispatch_window_event(WindowEvent::PointerMove(wid, in_drag));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, in_drag));
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("ni".to_string(), Some((0, 2))),
    ));
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Commit("ok\r\n\u{F702}\x07!".to_string()),
    ));
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Disabled));
    let mut ctrl_mod: Modifiers = Modifiers::default();
    ctrl_mod.set_ctrl(true);
    let mut ctrl_shift_mod: Modifiers = Modifiers::default();
    ctrl_shift_mod.set_ctrl(true);
    ctrl_shift_mod.set_shift(true);
    let mut alt_mod: Modifiers = Modifiers::default();
    alt_mod.set_alt(true);
    let mut meta_mod: Modifiers = Modifiers::default();
    meta_mod.set_meta(true);
    let send_key = move |app_ref: &mut App, code: KeyCode, mods: Modifiers| {
        app_ref.dispatch_window_event(WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, false)));
    };
    send_key(&mut app, KeyCode::Enter, no_mods);
    send_key(&mut app, KeyCode::Character('z'), ctrl_mod);
    send_key(&mut app, KeyCode::Character('z'), ctrl_shift_mod);
    send_key(&mut app, KeyCode::Character('y'), ctrl_mod);
    send_key(&mut app, KeyCode::ArrowLeft, alt_mod);
    send_key(&mut app, KeyCode::ArrowRight, no_mods);
    send_key(&mut app, KeyCode::ArrowUp, no_mods);
    send_key(&mut app, KeyCode::ArrowUp, meta_mod);
    send_key(&mut app, KeyCode::ArrowDown, no_mods);
    send_key(&mut app, KeyCode::ArrowDown, meta_mod);
    send_key(&mut app, KeyCode::Home, ctrl_mod);
    send_key(&mut app, KeyCode::End, ctrl_mod);
    send_key(&mut app, KeyCode::Backspace, no_mods);
    send_key(&mut app, KeyCode::Backspace, alt_mod);
    send_key(&mut app, KeyCode::Backspace, meta_mod);
    send_key(&mut app, KeyCode::Home, ctrl_mod);
    send_key(&mut app, KeyCode::Delete, no_mods);
    send_key(&mut app, KeyCode::Delete, alt_mod);
    send_key(&mut app, KeyCode::Delete, meta_mod);
    let _: Vec<(EventHandler, Event)> = scene.with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(single_input_id)),
        Vec::new(),
    );
    app.dispatch_window_event(WindowEvent::TextInput(wid, "a\nb".to_string()));
    send_key(&mut app, KeyCode::Enter, no_mods);
    assert!(scene.with_read(
        |tree: &SceneTree| tree.get_focus().focused_node().is_none(),
        false,
    ));
}

#[test]
fn input_emoji_grapheme_editing_color_render_and_caret_alignment_parity() {
    let mut state: InputNodeState = InputNodeState::text("Hi 👨‍👩‍👧‍👦🇨🇳👍🏽❤️e\u{0301}");
    state.backspace();
    assert_eq!(state.get_value(), "Hi 👨‍👩‍👧‍👦🇨🇳👍🏽❤️");
    state.backspace();
    assert_eq!(state.get_value(), "Hi 👨‍👩‍👧‍👦🇨🇳👍🏽");
    state.backspace();
    assert_eq!(state.get_value(), "Hi 👨‍👩‍👧‍👦🇨🇳");
    state.backspace();
    assert_eq!(state.get_value(), "Hi 👨‍👩‍👧‍👦");
    state.backspace();
    assert_eq!(state.get_value(), "Hi ");
    let mut nav: InputNodeState = InputNodeState::text("A👨‍👩‍👧‍👦🇨🇳B");
    nav.move_left(false, false, false);
    assert_eq!(nav.get_caret(), "A👨‍👩‍👧‍👦🇨🇳".len());
    nav.move_left(false, false, false);
    assert_eq!(nav.get_caret(), "A👨‍👩‍👧‍👦".len());
    nav.move_left(false, false, false);
    assert_eq!(nav.get_caret(), "A".len());
    nav.delete_forward();
    assert_eq!(nav.get_value(), "A🇨🇳B");
    nav.delete_forward();
    assert_eq!(nav.get_value(), "AB");
    let sample: &str = "Hi中文😀🚀❤️👍🏽👨‍👩‍👧‍👦🇨🇳";
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let input_state: InputNodeState = InputNodeState::text(sample);
    let input_style: Style = Style::default()
        .width(Length::Number(360.0))
        .height(Length::Number(36.0))
        .padding(Edges::symmetric(8.0, 12.0))
        .background(COLOR_WHITE)
        .color(Color::rgb(15, 23, 42))
        .font_size(14.0);
    let input_id: NodeId = tree.create_node(NodeKind::Input(input_state), input_style);
    tree.append_child(root, input_id);
    let mut layout: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(400.0, 80.0);
    let _: LayoutStats = layout.compute(&mut tree, viewport);
    tree.set_caret_visible(true);
    let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
    let content_b: Rect = tree
        .get_node(input_id)
        .unwrap()
        .get_layout_box()
        .get_content_bounds();
    let mut dl: DisplayList = DisplayList::default();
    PaintPass::build(&tree, viewport, 2.0, COLOR_WHITE, &mut dl);
    let mut text_run_rect_opt: Option<Rect> = None;
    let mut caret_cmd_opt: Option<(Rect, Rect, String, TextStyle, f32)> = None;
    for cmd in dl.get_commands().iter() {
        match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == sample => {
                text_run_rect_opt = Some(*rect);
            }
            DrawCommand::TextCaret {
                text_rect,
                content_rect,
                text,
                style,
                caret_height,
                ..
            } => {
                caret_cmd_opt = Some((
                    *text_rect,
                    *content_rect,
                    text.clone(),
                    *style,
                    *caret_height,
                ));
            }
            _ => {}
        }
    }
    let text_run_rect: Rect = text_run_rect_opt.expect("input must emit TextRun");
    let (caret_text_rect, caret_content_rect, caret_prefix, caret_style, caret_h): (
        Rect,
        Rect,
        String,
        TextStyle,
        f32,
    ) = caret_cmd_opt.expect("focused input must emit TextCaret");
    let content_center_y: f32 = content_b.get_y() + content_b.get_height() * 0.5;
    let text_center_y: f32 = text_run_rect.get_y() + text_run_rect.get_height() * 0.5;
    assert!(
        (text_center_y - content_center_y).abs() <= 0.5,
        "input text must vertically center inside content box: text_cy={text_center_y} content_cy={content_center_y}"
    );
    let mut sw: SoftwareRenderer =
        SoftwareRenderer::with_config(800, 160, RenderConfig::software());
    sw.set_font_provider(NativeSystemFont::system());
    let _: (usize, usize) = sw.render(&dl, DamageRegion::full());
    let fb: &Framebuffer = sw.get_framebuffer();
    let mut colorful_pixels: usize = 0;
    let x0: u32 = (content_b.get_x() * 2.0).floor().max(0.0) as u32;
    let x1: u32 = (content_b.right() * 2.0).ceil().min(800.0) as u32;
    let y0: u32 = (content_b.get_y() * 2.0).floor().max(0.0) as u32;
    let y1: u32 = (content_b.bottom() * 2.0).ceil().min(160.0) as u32;
    for py in y0..y1 {
        for px in x0..x1 {
            let color: Color = fb.get_pixel(px, py).unwrap_or(COLOR_WHITE);
            let max_c: u8 = color.get_red().max(color.get_green()).max(color.get_blue());
            let min_c: u8 = color.get_red().min(color.get_green()).min(color.get_blue());
            if max_c.saturating_sub(min_c) >= 24 {
                colorful_pixels += 1;
            }
        }
    }
    assert!(
        colorful_pixels >= 20,
        "SoftwareRenderer must render colorful emoji pixels inside input: colorful_pixels={colorful_pixels}"
    );
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        800,
        160,
        RenderConfig::hardware(),
        false,
    );
    let _: &mut HardwareRenderer = hw.set_font_provider(NativeSystemFont::system());
    let _: &mut HardwareRenderer = hw.set_per_glyph_atlas(true);
    let _: (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    let mut color_emoji_prims: usize = 0;
    let mut alpha_glyph_prims: usize = 0;
    for batch in hw.get_batches().iter().take(hw.get_active_batches()) {
        for prim in batch.get_primitives().iter() {
            match prim.prim_kind() {
                PrimKind::ImageTexture => color_emoji_prims += 1,
                PrimKind::GlyphAlpha8 => alpha_glyph_prims += 1,
                _ => {}
            }
        }
    }
    assert!(
        alpha_glyph_prims >= 4,
        "Latin/CJK glyphs must emit GlyphAlpha8"
    );
    assert!(
        color_emoji_prims >= 6,
        "color emoji clusters must emit ImageTexture quads on HardwareRenderer: got {color_emoji_prims}"
    );
    let hw_caret_quad: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        caret_prefix.as_str(),
        Some((
            caret_prefix.as_str(),
            1,
            caret_style.get_font_size() * caret_style.get_line_height(),
        )),
        (caret_text_rect, caret_content_rect),
        caret_style,
        (caret_h, 2.0, false),
        Some(sw.get_mut_glyph_atlas()),
        Some(&NativeSystemFont::system()),
    );
    let hw_caret_cy: f32 = (hw_caret_quad[1] + hw_caret_quad[3] * 0.5) * 0.5;
    assert!(
        (hw_caret_cy - content_center_y).abs() <= 0.5,
        "caret vertical center must match content box center: caret_cy={hw_caret_cy} content_cy={content_center_y}"
    );
    assert!(
        hw_caret_quad[1] > content_b.get_y() * 2.0
            && hw_caret_quad[1] + hw_caret_quad[3] < content_b.bottom() * 2.0,
        "caret must not touch top/bottom borders: quad={hw_caret_quad:?} content={content_b:?}"
    );
    let caret_color_probe: Color = Color::rgb(255, 0, 0);
    for scale in [1.0_f32, 2.0_f32] {
        let mut prefix_tree: SceneTree = SceneTree::default();
        let p_root: NodeId = prefix_tree.get_root();
        let full_val: &str = "Hello中文😀👨‍👩‍👧‍👦";
        let p_state: InputNodeState = InputNodeState::text(full_val);
        let p_style: Style = Style::default()
            .width(Length::Number(340.0))
            .height(Length::Number(24.0))
            .padding(Edges::symmetric(4.0, 10.0))
            .background(COLOR_WHITE)
            .color(Color::rgb(15, 23, 42))
            .font_size(14.0);
        let p_id: NodeId = prefix_tree.create_node(NodeKind::Input(p_state), p_style);
        prefix_tree.append_child(p_root, p_id);
        let mut p_layout: LayoutEngine = LayoutEngine::default();
        let p_vp: Size = Size::new(380.0, 60.0);
        let _: LayoutStats = p_layout.compute(&mut prefix_tree, p_vp);
        prefix_tree.set_caret_visible(true);
        let _: Vec<(EventHandler, Event)> = prefix_tree.update_focus(Some(p_id));
        let p_content: Rect = prefix_tree
            .get_node(p_id)
            .unwrap()
            .get_layout_box()
            .get_content_bounds();
        let p_center_y: f32 = p_content.get_y() + p_content.get_height() * 0.5;
        for caret_byte in [
            "Hello".len(),
            "Hello中文".len(),
            "Hello中文😀".len(),
            full_val.len(),
        ] {
            if let Some(node) = prefix_tree.get_node_mut(p_id)
                && let NodeKind::Input(st) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = st.set_caret(caret_byte);
            }
            let mut p_dl: DisplayList = DisplayList::default();
            PaintPass::build(&prefix_tree, p_vp, scale, COLOR_WHITE, &mut p_dl);
            let mut color_dl: DisplayList = DisplayList::default();
            color_dl.set_viewport(p_vp);
            color_dl.set_scale_factor(scale);
            color_dl.push(DrawCommand::Clear(COLOR_WHITE));
            let mut captured_caret: Option<(Rect, Rect, String, TextStyle, f32)> = None;
            let mut captured_text_y: Option<Rect> = None;
            for cmd in p_dl.get_commands().iter() {
                match cmd {
                    DrawCommand::TextRun { rect, text, .. } if text == full_val => {
                        captured_text_y = Some(*rect);
                        color_dl.push(cmd.clone());
                    }
                    DrawCommand::TextCaret {
                        text_rect,
                        content_rect,
                        text,
                        style,
                        caret_height,
                        multiline,
                        ..
                    } => {
                        captured_caret = Some((
                            *text_rect,
                            *content_rect,
                            text.clone(),
                            *style,
                            *caret_height,
                        ));
                        color_dl.push(DrawCommand::TextCaret {
                            text_rect: *text_rect,
                            content_rect: *content_rect,
                            text: text.clone(),
                            style: *style,
                            caret_height: *caret_height,
                            color: caret_color_probe,
                            multiline: *multiline,
                        });
                    }
                    other => color_dl.push(other.clone()),
                }
            }
            let tr_rect: Rect = captured_text_y.expect("compact input text run");
            let tr_cy: f32 = tr_rect.get_y() + tr_rect.get_height() * 0.5;
            assert!(
                (tr_cy - p_center_y).abs() <= 0.5,
                "compact input text center mismatch at scale={scale}: tr_cy={tr_cy} p_center_y={p_center_y}"
            );
            let (ct_rect, cc_rect, c_text, c_style, c_h): (Rect, Rect, String, TextStyle, f32) =
                captured_caret.expect("compact input caret");
            let pw: u32 = (p_vp.get_width() * scale).round() as u32;
            let ph: u32 = (p_vp.get_height() * scale).round() as u32;
            let mut sw_p: SoftwareRenderer =
                SoftwareRenderer::with_config(pw, ph, RenderConfig::software());
            sw_p.set_font_provider(NativeSystemFont::system());
            let _: (usize, usize) = sw_p.render(&color_dl, DamageRegion::full());
            let fb_p: &Framebuffer = sw_p.get_framebuffer();
            let mut sw_caret_min_x: u32 = u32::MAX;
            for py in 0..ph {
                for px in 0..pw {
                    let px_col: Color = fb_p.get_pixel(px, py).unwrap_or(COLOR_WHITE);
                    if px_col.get_red() > 210 && px_col.get_green() < 80 && px_col.get_blue() < 80 {
                        sw_caret_min_x = sw_caret_min_x.min(px);
                    }
                }
            }
            assert!(sw_caret_min_x < u32::MAX, "software caret must render");
            let hw_q: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
                c_text.as_str(),
                Some((
                    c_text.as_str(),
                    1,
                    c_style.get_font_size() * c_style.get_line_height(),
                )),
                (ct_rect, cc_rect),
                c_style,
                (c_h, scale, false),
                Some(sw_p.get_mut_glyph_atlas()),
                Some(&NativeSystemFont::system()),
            );
            let sw_x_logical: f32 = (sw_caret_min_x as f32) / scale;
            let hw_x_logical: f32 = hw_q[0] / scale;
            assert!(
                (sw_x_logical - hw_x_logical).abs() <= 0.5,
                "software vs hardware caret X drift at scale={scale} caret_byte={caret_byte}: sw={sw_x_logical} hw={hw_x_logical}"
            );
            let mut expected_w_phys: f32 = 0.0;
            let mut b_pos: usize = 0;
            let sys_p: NativeSystemFont = NativeSystemFont::system();
            let phys_sz: f32 = c_style.get_font_size() * scale;
            let atlas_ref: &mut GlyphAtlas = sw_p.get_mut_glyph_atlas();
            while b_pos < c_text.len() {
                let nxt: usize = next_grapheme_boundary(c_text.as_str(), b_pos);
                let cl: &str = &c_text[b_pos..nxt];
                b_pos = nxt;
                let first: char = cl.chars().next().unwrap();
                let glyph_ref: &RasterizedGlyph = if cl.len() == first.len_utf8() {
                    atlas_ref.get_or_rasterize_with(
                        GlyphKey::from_text_style(first, phys_sz, c_style),
                        &sys_p,
                    )
                } else {
                    atlas_ref.get_or_rasterize_cluster_with(cl, phys_sz, c_style, &sys_p)
                };
                expected_w_phys += glyph_ref.advance_px().max(1.0);
            }
            let expected_x_logical: f32 =
                ((ct_rect.get_x() * scale).round() + expected_w_phys) / scale;
            assert!(
                (hw_x_logical - expected_x_logical).abs() <= 0.5,
                "caret X drifted from shaped prefix width at scale={scale} caret_byte={caret_byte}: hw={hw_x_logical} expected={expected_x_logical}"
            );
        }
    }
}

#[test]
fn input_scene_software_and_hardware_emoji_complex_paths_coverage() {
    let mut empty_st: InputNodeState = InputNodeState::text("");
    empty_st.select_word_at_char(0);
    assert_eq!(empty_st.get_caret(), 0);
    assert_eq!(empty_st.selected_text(), None);
    let mut word_st: InputNodeState = InputNodeState::text("hello 👨‍👩‍👧‍👦   world!!");
    word_st.select_word_at_char(1);
    assert_eq!(word_st.selected_text(), Some("hello"));
    word_st.select_word_at_char(6);
    assert_eq!(word_st.selected_text(), Some("👨‍👩‍👧‍👦"));
    word_st.select_word_at_char(14);
    assert_eq!(word_st.selected_text(), Some("   "));
    word_st.select_word_at_char(999);
    assert_eq!(word_st.selected_text(), Some("!!"));
    let _: &mut InputNodeState = word_st.set_caret(0);
    let _: bool = word_st.clear_selection();
    word_st.move_right(true, false, false);
    assert_eq!(word_st.get_caret(), "hello".len());
    word_st.move_right(true, false, false);
    assert_eq!(word_st.get_caret(), "hello 👨‍👩‍👧‍👦".len());
    word_st.move_right(true, false, false);
    assert_eq!(word_st.get_caret(), "hello 👨‍👩‍👧‍👦   world".len());
    word_st.move_right(true, false, false);
    assert_eq!(word_st.get_caret(), word_st.get_value().len());
    word_st.move_left(true, false, false);
    assert_eq!(word_st.get_caret(), "hello 👨‍👩‍👧‍👦   world".len());
    word_st.move_left(true, false, false);
    assert_eq!(word_st.get_caret(), "hello 👨‍👩‍👧‍👦   ".len());
    word_st.move_left(true, false, false);
    assert_eq!(word_st.get_caret(), "hello ".len());
    word_st.move_left(true, false, false);
    assert_eq!(word_st.get_caret(), 0);
    let mut multi_st: InputNodeState = InputNodeState::text("a👨‍👩‍👧‍👦b\nc🇨🇳d");
    let _: &mut InputNodeState = multi_st.set_multiline(true);
    let _: &mut InputNodeState = multi_st.set_caret("a👨‍👩‍👧‍👦".len());
    multi_st.move_down(false);
    assert_eq!(multi_st.get_caret(), "a👨‍👩‍👧‍👦b\nc🇨🇳".len());
    multi_st.move_up(false);
    assert_eq!(multi_st.get_caret(), "a👨‍👩‍👧‍👦".len());
    let mut pwd_st: InputNodeState = InputNodeState::text("🔒👨‍👩‍👧‍👦a");
    let _: &mut InputNodeState = pwd_st.set_password(true);
    let _: &mut InputNodeState = pwd_st.set_caret("🔒👨‍👩‍👧‍👦".len());
    assert_eq!(pwd_st.caret_prefix_for_display("•••"), "••");
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let container: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(420.0))
            .height(Length::Number(280.0))
            .gap(4.0)
            .background(COLOR_WHITE),
    );
    let pwd_id: NodeId = tree.create_node(
        NodeKind::Input(pwd_st),
        Style::default()
            .width(Length::Number(220.0))
            .height(Length::Number(28.0))
            .padding(Edges::symmetric(4.0, 8.0))
            .font_size(14.0)
            .color(COLOR_BLACK),
    );
    let mut ime_st: InputNodeState = InputNodeState::text("hi👨‍👩‍👧‍👦");
    let _: &mut InputNodeState = ime_st.set_preedit("ni".to_string());
    let ime_id: NodeId = tree.create_node(
        NodeKind::Input(ime_st),
        Style::default()
            .width(Length::Number(220.0))
            .height(Length::Number(28.0))
            .padding(Edges::symmetric(4.0, 8.0))
            .font_size(14.0)
            .color(COLOR_BLACK),
    );
    let tight_id: NodeId = tree.create_node(
        NodeKind::Input(InputNodeState::text("x😀")),
        Style::default()
            .width(Length::Number(140.0))
            .height(Length::Number(14.0))
            .padding(Edges::all(2.0))
            .font_size(14.0)
            .color(COLOR_BLACK),
    );
    let half_alpha_emoji: NodeId = tree.create_text(
        "😀 🚀 👨‍👩‍👧‍👦".to_string(),
        Style::default()
            .font_size(16.0)
            .color(COLOR_BLACK)
            .opacity(0.5),
    );
    let zero_alpha_emoji: NodeId = tree.create_text(
        "😀 🚀".to_string(),
        Style::default()
            .font_size(16.0)
            .color(COLOR_BLACK)
            .opacity(0.0),
    );
    let mono_non_ascii: NodeId = tree.create_text(
        "code 😀 中文 e\u{0301}".to_string(),
        Style::default()
            .width(Length::Number(320.0))
            .font_family(FontFamily::Monospace)
            .text_align(TextAlign::Center)
            .font_size(14.0)
            .color(COLOR_BLACK),
    );
    let multi_non_ascii: NodeId = tree.create_text(
        "第一行 😀 e\u{0301}\n第二行 🚀 🇨🇳".to_string(),
        Style::default()
            .width(Length::Number(320.0))
            .text_align(TextAlign::Right)
            .font_size(14.0)
            .color(COLOR_BLACK),
    );
    for child in [
        pwd_id,
        ime_id,
        tight_id,
        half_alpha_emoji,
        zero_alpha_emoji,
        mono_non_ascii,
        multi_non_ascii,
    ] {
        tree.append_child(container, child);
    }
    tree.append_child(root, container);
    let mut layout: LayoutEngine = LayoutEngine::default();
    let vp: Size = Size::new(420.0, 280.0);
    let _: LayoutStats = layout.compute(&mut tree, vp);
    tree.set_caret_visible(true);
    let mut sw: SoftwareRenderer =
        SoftwareRenderer::with_config(420, 280, RenderConfig::software());
    sw.set_font_provider(NativeSystemFont::system());
    for focus_id in [pwd_id, ime_id, tight_id] {
        let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(focus_id));
        let mut dl: DisplayList = DisplayList::default();
        PaintPass::build(&tree, vp, 1.0, COLOR_WHITE, &mut dl);
        let _: (usize, usize) = sw.render(&dl, DamageRegion::full());
    }
    let mut hw_dl: DisplayList = DisplayList::default();
    hw_dl.set_viewport(Size::new(420.0, 260.0));
    hw_dl.set_scale_factor(2.0);
    hw_dl.push(DrawCommand::Clear(COLOR_WHITE));
    let mut style_mixed: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style_mixed
        .set_font_size(18.0)
        .set_color(COLOR_BLACK)
        .set_overflow(TextOverflow::Clip);
    hw_dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 8.0, 400.0, 32.0),
        text: "e\u{0301} a\u{0308} o\u{0302} n\u{0303}\t\u{200B}😀 Hi".to_string(),
        style: style_mixed,
    });
    let mut style_big: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style_big
        .set_font_size(48.0)
        .set_color(Color::rgba(15, 23, 42, 220))
        .set_overflow(TextOverflow::Clip);
    let big_emoji_line: &str =
        "e\u{0301} 😀😃😄😁😆😅😂🤣😊😇🙂🙃😉😌😍🥰😘😗😙😚😋😛😝😜🤪🤨🧐🤓😎🤩🥳😏😒";
    hw_dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 56.0, 2400.0, 64.0),
        text: big_emoji_line.to_string(),
        style: style_big,
    });
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        840,
        520,
        RenderConfig::hardware(),
        false,
    );
    let _: &mut HardwareRenderer = hw.set_font_provider(NativeSystemFont::system());
    let _: &mut HardwareRenderer = hw.set_per_glyph_atlas(true);
    let (batch_count, instance_count): (usize, usize) =
        hw.render(&hw_dl, DamageRegion::full()).unwrap();
    assert!(batch_count > 0 && instance_count > 0);
    let mut hw_image_instances: usize = 0;
    for batch in hw.get_batches().iter().take(hw.get_active_batches()) {
        for prim in batch.get_primitives().iter() {
            if prim.prim_kind() == PrimKind::ImageTexture {
                hw_image_instances += 1;
            }
        }
    }
    assert!(
        hw_image_instances >= 5,
        "hardware text run must emit both tinted combining clusters and color emoji ImageTexture quads: got {hw_image_instances}"
    );
    let caret_q: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
        "e\u{0301}\u{200B} 😀",
        Some(("e\u{0301}\u{200B} 😀", 1, 24.0)),
        (
            Rect::new(8.0, 8.0, 200.0, 24.0),
            Rect::new(8.0, 8.0, 200.0, 24.0),
        ),
        style_mixed,
        (20.0, 2.0, false),
        Some(sw.get_mut_glyph_atlas()),
        Some(&NativeSystemFont::system()),
    );
    assert!(caret_q[0] > 16.0 && caret_q[2] >= 2.0);
}

#[test]
fn gles3_scissor_from_top_down_clamps_out_of_bounds_and_height_shrink() {
    assert_eq!(
        NativeGpuDriver::gles3_scissor_from_top_down(1080, 10, 100, 400, 200),
        [10, 780, 400, 200]
    );
    assert_eq!(
        NativeGpuDriver::gles3_scissor_from_top_down(1080, 10, 900, 400, 400),
        [10, 0, 400, 180]
    );
    assert_eq!(
        NativeGpuDriver::gles3_scissor_from_top_down(1080, 10, 1200, 400, 300),
        [10, 0, 0, 0]
    );
    assert_eq!(
        NativeGpuDriver::gles3_scissor_from_top_down(1080, 10, 1080, 400, 1),
        [10, 0, 0, 0]
    );
    assert_eq!(
        NativeGpuDriver::gles3_scissor_from_top_down(0, 10, 0, 400, 300),
        [10, 0, 0, 0]
    );
    assert_eq!(
        NativeGpuDriver::gles3_scissor_from_top_down(1080, 10, 50, 0, 100),
        [10, 0, 0, 0]
    );
    assert_eq!(
        NativeGpuDriver::gles3_scissor_from_top_down(1080, 10, 50, 100, 0),
        [10, 0, 0, 0]
    );
}

#[test]
fn renderer_invalidate_gpu_surface_resources_forces_full_atlas_reupload_and_scale_reset() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let root_style: Style = Style::default()
        .column()
        .width(Length::Number(320.0))
        .height(Length::Number(240.0));
    tree.set_style(root, root_style);
    let mut text_style: Style = Style::default()
        .width(Length::Number(200.0))
        .height(Length::Number(32.0));
    let _: &mut TextStyle = text_style
        .get_mut_text()
        .set_font_size(16.0)
        .set_color(COLOR_BLACK);
    let text_id: NodeId =
        tree.create_node(NodeKind::Text("Rotate Surface".to_string()), text_style);
    tree.append_child(root, text_id);
    let img_px: Vec<u8> = [40_u8, 120, 220, 255].repeat(16 * 16);
    let img_buf: ImageBuffer = ImageBuffer::new(16, 16, img_px);
    let img_style: Style = Style::default()
        .width(Length::Number(16.0))
        .height(Length::Number(16.0));
    let img_id: NodeId = tree.create_node(NodeKind::Image(img_buf), img_style);
    tree.append_child(root, img_id);
    let mut layout: LayoutEngine = LayoutEngine::default();
    let vp: Size = Size::new(320.0, 240.0);
    let lstats: LayoutStats = layout.compute(&mut tree, vp);
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(PlatformKind::Android);
    let mut cfg: RenderConfig = RenderConfig::hardware();
    let _: &mut RenderConfig = cfg.set_direct_gpu_present(true);
    let mut renderer: Renderer = Renderer::new(PlatformKind::Android, caps, 320, 240, cfg);
    let mut params_1x: FrameRenderParams = FrameRenderParams::new(vp)
        .with_scale(1.0)
        .with_physical_size(320, 240);
    let _: &mut FrameRenderParams = params_1x
        .set_clear_color(COLOR_WHITE)
        .set_layout_stats(lstats)
        .set_damage(DamageRegion::full());
    let stats_1: FrameStats = renderer.render_with(&tree, &params_1x).unwrap();
    assert_eq!(stats_1.get_submit_outcome(), FrameSubmitOutcome::Submitted);
    let first_uploads: (bool, bool) = renderer
        .with_direct_gpu_submission(COLOR_WHITE, |sub: &GpuFrameSubmission| {
            (
                sub.glyph_atlas_r8_ref().is_some(),
                sub.image_atlas_rgba8_ref().is_some(),
            )
        })
        .unwrap();
    assert_eq!(first_uploads, (true, true));
    let stats_2: FrameStats = renderer.render_with(&tree, &params_1x).unwrap();
    assert_eq!(stats_2.get_submit_outcome(), FrameSubmitOutcome::Submitted);
    let second_uploads: (bool, bool) = renderer
        .with_direct_gpu_submission(COLOR_WHITE, |sub: &GpuFrameSubmission| {
            (
                sub.glyph_atlas_r8_ref().is_some(),
                sub.image_atlas_rgba8_ref().is_some(),
            )
        })
        .unwrap();
    assert_eq!(second_uploads, (false, false));
    let hits_before_inv: u64 = renderer.hardware().unwrap().get_retained_batch_hits();
    renderer.invalidate_gpu_surface_resources();
    let mut params_no_dmg: FrameRenderParams = FrameRenderParams::new(vp)
        .with_scale(1.0)
        .with_physical_size(320, 240);
    let _: &mut FrameRenderParams = params_no_dmg
        .set_clear_color(COLOR_WHITE)
        .set_layout_stats(LayoutStats::default())
        .set_damage(DamageRegion::default());
    let stats_3: FrameStats = renderer.render_with(&tree, &params_no_dmg).unwrap();
    assert_eq!(stats_3.get_submit_outcome(), FrameSubmitOutcome::Submitted);
    assert_eq!(
        renderer.hardware().unwrap().get_retained_batch_hits(),
        hits_before_inv
    );
    let recreated_uploads: (bool, bool) = renderer
        .with_direct_gpu_submission(COLOR_WHITE, |sub: &GpuFrameSubmission| {
            (
                sub.glyph_atlas_r8_ref().is_some() && !sub.get_glyph_dirty_rects().is_empty(),
                sub.image_atlas_rgba8_ref().is_some() && !sub.get_image_dirty_rects().is_empty(),
            )
        })
        .unwrap();
    assert_eq!(recreated_uploads, (true, true));
    let _: bool = renderer.recover_gpu_present_fault(DamageRegion::full());
    let post_fault_sub: GpuFrameSubmission =
        renderer.build_direct_gpu_submission(COLOR_WHITE).unwrap();
    assert!(post_fault_sub.glyph_atlas_r8_ref().is_some());
    assert!(post_fault_sub.image_atlas_rgba8_ref().is_some());
    let mut params_2x: FrameRenderParams = FrameRenderParams::new(vp)
        .with_scale(2.0)
        .with_physical_size(640, 480);
    let _: &mut FrameRenderParams = params_2x
        .set_clear_color(COLOR_WHITE)
        .set_layout_stats(lstats)
        .set_damage(DamageRegion::full());
    let _: FrameStats = renderer.render_with(&tree, &params_2x).unwrap();
    let scale_change_uploads: (bool, bool) = renderer
        .with_direct_gpu_submission(COLOR_WHITE, |sub: &GpuFrameSubmission| {
            (
                sub.glyph_atlas_r8_ref().is_some(),
                sub.image_atlas_rgba8_ref().is_some(),
            )
        })
        .unwrap();
    assert!(scale_change_uploads.0);
    renderer.set_direct_gpu_present(true);
    let reenabled_sub: GpuFrameSubmission =
        renderer.build_direct_gpu_submission(COLOR_WHITE).unwrap();
    assert!(reenabled_sub.glyph_atlas_r8_ref().is_some());
    assert!(reenabled_sub.image_atlas_rgba8_ref().is_some());
    renderer.switch_mode(PlatformKind::Android, caps, RenderMode::Hybrid);
    let _: FrameStats = renderer.render_with(&tree, &params_1x).unwrap();
    renderer.invalidate_gpu_surface_resources();
    assert!(
        renderer
            .hybrid()
            .unwrap()
            .get_gpu_glyph_atlas()
            .get_submission_needs_full_upload()
    );
    let _: FrameStats = renderer.render_with(&tree, &params_2x).unwrap();
    assert!(
        renderer
            .hybrid()
            .unwrap()
            .get_gpu_glyph_atlas()
            .get_submission_needs_full_upload()
    );
}

#[test]
fn renderer_render_with_and_software_honor_authoritative_physical_size() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let root_style: Style = Style::default()
        .width(Length::Number(393.0))
        .height(Length::Number(851.0))
        .background(Color::rgba(30, 64, 175, 255));
    tree.set_style(root, root_style);
    let mut layout: LayoutEngine = LayoutEngine::default();
    let portrait_vp: Size = Size::new(393.0, 851.0);
    let lstats_p: LayoutStats = layout.compute(&mut tree, portrait_vp);
    let mut renderer: Renderer = Renderer::new(
        PlatformKind::Android,
        PlatformCapabilities::default(),
        393,
        851,
        RenderConfig::software(),
    );
    let mut params_p: FrameRenderParams = FrameRenderParams::new(portrait_vp)
        .with_scale(2.625)
        .with_physical_size(1080, 2400);
    let _: &mut FrameRenderParams = params_p
        .set_clear_color(COLOR_WHITE)
        .set_layout_stats(lstats_p)
        .set_damage(DamageRegion::full());
    let _: FrameStats = renderer.render_with(&tree, &params_p).unwrap();
    let fb_p: &Framebuffer = renderer.framebuffer().unwrap();
    assert_eq!((fb_p.get_width(), fb_p.get_height()), (1080, 2400));
    let landscape_vp: Size = Size::new(851.0, 393.0);
    let root_style_l: Style = Style::default()
        .width(Length::Number(851.0))
        .height(Length::Number(393.0))
        .background(Color::rgba(30, 64, 175, 255));
    tree.set_style(root, root_style_l);
    let lstats_l: LayoutStats = layout.compute(&mut tree, landscape_vp);
    let mut params_l: FrameRenderParams = FrameRenderParams::new(landscape_vp)
        .with_scale(2.625)
        .with_physical_size(2400, 1080);
    let _: &mut FrameRenderParams = params_l
        .set_clear_color(COLOR_WHITE)
        .set_layout_stats(lstats_l)
        .set_damage(DamageRegion::full());
    let _: FrameStats = renderer.render_with(&tree, &params_l).unwrap();
    let fb_l: &Framebuffer = renderer.framebuffer().unwrap();
    assert_eq!((fb_l.get_width(), fb_l.get_height()), (2400, 1080));
}

#[test]
fn hybrid_renderer_rotation_swap_invalidates_software_caches_and_surface_resources() {
    let mut dl_p: DisplayList = DisplayList::default();
    dl_p.reset(Size::new(120.0, 200.0), 1.0);
    dl_p.push(DrawCommand::Clear(COLOR_WHITE));
    dl_p.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 120.0, 200.0),
        color: Color::rgba(24, 90, 180, 255),
        radius: CornerRadius::all(0.0),
        border: Border::default(),
    });
    dl_p.push(DrawCommand::BackdropBlur {
        rect: Rect::new(10.0, 10.0, 80.0, 60.0),
        radius: CornerRadius::all(8.0),
        blur_radius: 6.0,
    });
    let mut hy: HybridRenderer =
        HybridRenderer::with_backend(GraphicsBackend::Vulkan, 120, 200, RenderConfig::hybrid());
    let _: (usize, usize) = hy
        .render_with_physical_size(&dl_p, DamageRegion::full(), Some((120, 200)))
        .unwrap();
    assert_eq!(hy.get_software().get_framebuffer().get_width(), 120);
    assert_eq!(hy.get_software().get_framebuffer().get_height(), 200);
    hy.get_mut_software().set_base_cache_width(120);
    hy.get_mut_software().set_base_cache_height(200);
    hy.get_mut_software().set_base_cache_hash(0x1234_5678);
    let mut dl_l: DisplayList = DisplayList::default();
    dl_l.reset(Size::new(200.0, 120.0), 1.0);
    dl_l.push(DrawCommand::Clear(COLOR_WHITE));
    dl_l.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 200.0, 120.0),
        color: Color::rgba(180, 40, 60, 255),
        radius: CornerRadius::all(0.0),
        border: Border::default(),
    });
    let _: (usize, usize) = hy
        .render_with_physical_size(&dl_l, DamageRegion::full(), Some((200, 120)))
        .unwrap();
    assert_eq!(hy.get_software().get_framebuffer().get_width(), 200);
    assert_eq!(hy.get_software().get_framebuffer().get_height(), 120);
    assert_eq!(hy.get_software().get_base_cache_width(), 0);
    assert_eq!(hy.get_software().get_base_cache_height(), 0);
    assert_eq!(hy.get_software().get_base_cache_hash(), 0);
    hy.invalidate_gpu_surface_resources();
    assert!(hy.get_gpu_glyph_atlas().get_submission_needs_full_upload());
    assert!(hy.get_gpu_glyph_atlas().get_needs_full_upload());
}

#[test]
fn render_boundary_sanitizes_nan_inf_zero_and_oversized_dimensions_across_all_backends() {
    let fb_zero: Framebuffer = Framebuffer::allocate(0, 0);
    assert_eq!((fb_zero.get_width(), fb_zero.get_height()), (1, 1));
    assert_eq!(fb_zero.allocated_bytes(), 4);
    let mut fb_huge: Framebuffer = Framebuffer::allocate(4, 4);
    let resized: bool = fb_huge.resize(200_000, 200_000);
    assert!(resized);
    let huge_pixels: usize = (fb_huge.get_width() as usize) * (fb_huge.get_height() as usize);
    assert!(fb_huge.get_width() <= 16_384);
    assert!(fb_huge.get_height() <= 16_384);
    assert!(huge_pixels <= 67_108_864);
    assert_eq!(fb_huge.allocated_bytes(), huge_pixels * 4);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(f32::NAN, f32::INFINITY), f32::NAN);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 0.0, 20.0, 20.0),
        radius: CornerRadius::all(4.0),
        blur_radius: f32::NAN,
    });
    dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 0.0, 20.0, 20.0),
        radius: CornerRadius::all(4.0),
        blur_radius: -5.0,
    });
    let mut sw: SoftwareRenderer = SoftwareRenderer::with_config(16, 16, RenderConfig::software());
    let _: (usize, usize) = sw.render_with_physical_size(&dl, DamageRegion::full(), None);
    assert_eq!(sw.get_framebuffer().get_width(), 1);
    assert_eq!(sw.get_framebuffer().get_height(), 1);
    let mut dl_inf: DisplayList = DisplayList::default();
    dl_inf.reset(Size::new(64.0, 64.0), f32::INFINITY);
    dl_inf.push(DrawCommand::Clear(COLOR_WHITE));
    let _: (usize, usize) = sw.render_with_physical_size(&dl_inf, DamageRegion::full(), None);
    assert_eq!(sw.get_framebuffer().get_width(), 64);
    assert_eq!(sw.get_framebuffer().get_height(), 64);
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Headless,
        16,
        16,
        RenderConfig::default(),
        false,
    );
    let _: (usize, usize) = hw
        .render_with_physical_size(&dl, DamageRegion::full(), None)
        .unwrap();
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut inp: InputNodeState = InputNodeState::text("a🚀b");
    let _: &mut InputNodeState = inp.set_caret(2).set_preedit("x".to_string());
    let inp_id: NodeId = tree.create_input(
        inp,
        Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(32.0)),
    );
    tree.append_child(root, inp_id);
    let mut layout_eng: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_eng.compute(&mut tree, Size::new(160.0, 80.0));
    let mut pipe: Renderer = Renderer::new(
        PlatformKind::Headless,
        PlatformCapabilities::default(),
        32,
        32,
        RenderConfig::software(),
    );
    let mut params: FrameRenderParams =
        FrameRenderParams::new(Size::new(f32::NAN, -10.0)).with_scale(f32::NAN);
    let _: &mut FrameRenderParams = params
        .set_clear_color(COLOR_WHITE)
        .set_damage(DamageRegion::full());
    let _: FrameStats = pipe
        .render_frame_composite_aware(&tree, &params, false)
        .unwrap();
    let pipe_fb: &Framebuffer = pipe.framebuffer().unwrap();
    assert_eq!((pipe_fb.get_width(), pipe_fb.get_height()), (1, 1));
}

#[test]
fn direct_gpu_image_atlas_caps_extreme_tall_sheets_without_oom() {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(2048.0, 2048.0), 1.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    for idx in 0..9usize {
        let tall_pixels: Arc<Vec<u8>> =
            Arc::new(vec![(idx as u8).wrapping_mul(29); 1024 * 2048 * 4]);
        dl.push(DrawCommand::SharedImage {
            rect: Rect::new(0.0, (idx as f32) * 32.0, 1024.0, 2048.0),
            width: 1024,
            height: 2048,
            pixels: tall_pixels,
            radius: CornerRadius::default(),
            opacity: 1.0,
        });
    }
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&dl, Some(&mut atlas), None, 0);
    let upload: &DirectGpuAtlasUpload = batch
        .try_get_image_rgba8_atlas()
        .as_ref()
        .expect("capped direct-GPU image atlas");
    assert!(upload.get_width() > 0);
    assert!(upload.get_width() <= 8_192);
    assert!(upload.get_height() <= 8_192);
    assert!(upload.get_pixels().len() <= 67_108_864);
}

#[test]
fn mixed_cjk_latin_symbols_hardware_and_software_renderers_zero_glyph_overlap_and_zero_fit_crush() {
    let scale: f32 = 2.0;
    let viewport: Size = Size::new(960.0, 240.0);
    let phys_w: u32 = 1920;
    let phys_h: u32 = 480;
    let segments: [(&str, FontWeight, bool, FontFamily); 4] = [
        (
            "中英文(Mix)与符号：—…【测试】",
            FontWeight::Normal,
            false,
            FontFamily::Sans,
        ),
        ("Bold粗体→100%!", FontWeight::Bold, false, FontFamily::Sans),
        (
            "Italic斜体/v2.0",
            FontWeight::Normal,
            true,
            FontFamily::Sans,
        ),
        (
            "code_fn(中文)🚀℃№™",
            FontWeight::Normal,
            false,
            FontFamily::Monospace,
        ),
    ];
    with_native_text_metrics(true, scale, || {
        let mut tree: SceneTree = SceneTree::default();
        let root: NodeId = tree.get_root();
        let row_style: Style = Style::default()
            .row()
            .width(Length::Number(940.0))
            .height(Length::Number(64.0))
            .background(COLOR_WHITE);
        let row_id: NodeId = tree.create_view(row_style);
        tree.append_child(root, row_id);
        let mut seg_ids: Vec<NodeId> = Vec::with_capacity(segments.len());
        for &(seg_text, weight, italic, family) in segments.iter() {
            let mut st: Style = Style::default();
            let _: &mut TextStyle = st
                .get_mut_text()
                .set_font_size(16.0)
                .set_weight(weight)
                .set_italic(italic)
                .set_family(family)
                .set_overflow(TextOverflow::Wrap)
                .set_color(Color::rgb(20, 24, 34));
            let node_id: NodeId = tree.create_text(seg_text.to_string(), st);
            tree.append_child(row_id, node_id);
            seg_ids.push(node_id);
        }
        let mut engine: LayoutEngine = LayoutEngine::default();
        let _: LayoutStats = engine.compute(&mut tree, viewport);
        let mut dl: DisplayList = DisplayList::default();
        PaintPass::build(&tree, viewport, scale, COLOR_WHITE, &mut dl);
        let mut hw_cfg: RenderConfig = RenderConfig::hardware();
        let _: &mut RenderConfig = hw_cfg.set_direct_gpu_present(true);
        let mut hw: HardwareRenderer = HardwareRenderer::with_backend_and_font(
            GraphicsBackend::Metal,
            phys_w,
            phys_h,
            hw_cfg,
            false,
            NativeSystemFont::system(),
        );
        let _: (usize, usize) = hw
            .render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)))
            .unwrap();
        let hw_glyphs: Vec<(i32, u16)> = hw
            .active_batches_slice()
            .iter()
            .flat_map(|batch: &GpuBatch| batch.get_primitives().iter())
            .filter(|prim: &&GpuPrimitiveInstance| {
                matches!(
                    prim.prim_kind(),
                    PrimKind::GlyphAlpha8 | PrimKind::ImageTexture
                )
            })
            .map(|prim: &GpuPrimitiveInstance| {
                let rect_arr: [f32; 4] = prim.get_rect();
                (rect_arr[0].round() as i32, rect_arr[2].round() as u16)
            })
            .collect();
        let mut sw: SoftwareRenderer = SoftwareRenderer::with_font_provider(
            phys_w,
            phys_h,
            RenderConfig::software(),
            NativeSystemFont::system(),
        );
        let _: (usize, usize) =
            sw.render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)));
        let sw_glyphs: Vec<(i32, u16)> = sw
            .get_positioned_glyphs_scratch()
            .iter()
            .map(|glyph: &PositionedGlyph| (glyph.get_x(), glyph.get_width()))
            .collect();
        assert!(!hw_glyphs.is_empty());
        assert_eq!(hw_glyphs, sw_glyphs);

        let mut prev_right_phys: f32 = 0.0;
        for (idx, &seg_id) in seg_ids.iter().enumerate() {
            let bounds: Rect = tree
                .get_node(seg_id)
                .expect("segment node")
                .get_layout_box()
                .get_content_bounds();
            if idx > 0 {
                assert!(
                    bounds.get_x() * scale >= prev_right_phys - 1.0,
                    "adjacent mixed-script sibling boxes overlapped at index {idx}"
                );
            }
            let seg_left: f32 = bounds.get_x() * scale;
            let seg_right: f32 = bounds.right() * scale;
            let seg_run_glyphs: Vec<i32> = hw_glyphs
                .iter()
                .filter(|&&(gx, _)| (gx as f32) >= seg_left - 4.0 && (gx as f32) <= seg_right + 4.0)
                .map(|&(gx, _)| gx)
                .collect();
            assert!(!seg_run_glyphs.is_empty());
            for pair in seg_run_glyphs.windows(2) {
                assert!(
                    pair[1] > pair[0],
                    "intra-line glyphs collided or reversed: {} -> {}",
                    pair[0],
                    pair[1]
                );
            }
            prev_right_phys = seg_right;
        }

        let probe_text: &str = "Mix(API)_v2.0_100%";
        let probe_style: TextStyle = *TextStyle::default()
            .set_font_size(16.0)
            .set_overflow(TextOverflow::Clip)
            .set_color(Color::rgb(20, 24, 34));
        let mut wide_dl: DisplayList = DisplayList::default();
        wide_dl.reset(viewport, scale);
        wide_dl.push(DrawCommand::Clear(COLOR_WHITE));
        wide_dl.push(DrawCommand::TextRun {
            rect: Rect::new(10.0, 10.0, 600.0, 32.0),
            text: probe_text.to_string(),
            style: probe_style,
        });
        let mut tight_dl: DisplayList = DisplayList::default();
        tight_dl.reset(viewport, scale);
        tight_dl.push(DrawCommand::Clear(COLOR_WHITE));
        tight_dl.push(DrawCommand::TextRun {
            rect: Rect::new(10.0, 10.0, 100.0, 32.0),
            text: probe_text.to_string(),
            style: probe_style,
        });
        let _: (usize, usize) = hw
            .render_with_physical_size(&wide_dl, DamageRegion::full(), Some((phys_w, phys_h)))
            .unwrap();
        let wide_hw_xs: Vec<i32> = hw
            .active_batches_slice()
            .iter()
            .flat_map(|batch: &GpuBatch| batch.get_primitives().iter())
            .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::GlyphAlpha8)
            .map(|prim: &GpuPrimitiveInstance| prim.get_rect()[0].round() as i32)
            .collect();
        let _: (usize, usize) = hw
            .render_with_physical_size(&tight_dl, DamageRegion::full(), Some((phys_w, phys_h)))
            .unwrap();
        let tight_hw_xs: Vec<i32> = hw
            .active_batches_slice()
            .iter()
            .flat_map(|batch: &GpuBatch| batch.get_primitives().iter())
            .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::GlyphAlpha8)
            .map(|prim: &GpuPrimitiveInstance| prim.get_rect()[0].round() as i32)
            .collect();
        assert_eq!(wide_hw_xs, tight_hw_xs);

        let _: (usize, usize) =
            sw.render_with_physical_size(&wide_dl, DamageRegion::full(), Some((phys_w, phys_h)));
        let wide_sw_xs: Vec<i32> = sw
            .get_positioned_glyphs_scratch()
            .iter()
            .map(|glyph: &PositionedGlyph| glyph.get_x())
            .collect();
        let _: (usize, usize) =
            sw.render_with_physical_size(&tight_dl, DamageRegion::full(), Some((phys_w, phys_h)));
        let tight_sw_xs: Vec<i32> = sw
            .get_positioned_glyphs_scratch()
            .iter()
            .map(|glyph: &PositionedGlyph| glyph.get_x())
            .collect();
        assert_eq!(wide_sw_xs, tight_sw_xs);
        assert_eq!(wide_hw_xs, wide_sw_xs);
    });
}

#[test]
fn paint_pass_and_renderers_clip_text_overflow_clip_without_sibling_bleed() {
    let scale: f32 = 2.0;
    let viewport: Size = Size::new(320.0, 80.0);
    let phys_w: u32 = 640;
    let phys_h: u32 = 160;
    with_native_text_metrics(true, scale, || {
        let mut tree: SceneTree = SceneTree::default();
        let root: NodeId = tree.get_root();
        let row_style: Style = Style::default()
            .row()
            .width(Length::Number(300.0))
            .height(Length::Number(40.0))
            .background(COLOR_WHITE);
        let row_id: NodeId = tree.create_view(row_style);
        tree.append_child(root, row_id);
        let mut left_style: Style = Style::default()
            .width(Length::Number(48.0))
            .height(Length::Number(32.0));
        let _: &mut TextStyle = left_style
            .get_mut_text()
            .set_font_size(16.0)
            .set_overflow(TextOverflow::Clip)
            .set_color(COLOR_BLACK);
        let left_id: NodeId = tree.create_text(
            "超长混合文本(Overflow)——测试裁剪→100%".to_string(),
            left_style,
        );
        let right_box: NodeId = tree.create_view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(32.0))
                .background(COLOR_WHITE),
        );
        tree.append_child(row_id, left_id);
        tree.append_child(row_id, right_box);
        let mut engine: LayoutEngine = LayoutEngine::default();
        let _: LayoutStats = engine.compute(&mut tree, viewport);
        let mut dl: DisplayList = DisplayList::default();
        PaintPass::build(&tree, viewport, scale, COLOR_WHITE, &mut dl);
        let push_clip_w: Option<f32> = dl.get_commands().iter().find_map(|cmd: &DrawCommand| {
            if let DrawCommand::PushClip(clip_rect) = cmd {
                Some(clip_rect.get_width())
            } else {
                None
            }
        });
        assert!(push_clip_w.is_some_and(|w_val: f32| w_val <= 49.0));

        let mut hw_cfg: RenderConfig = RenderConfig::hardware();
        let _: &mut RenderConfig = hw_cfg.set_direct_gpu_present(true);
        let mut hw: HardwareRenderer = HardwareRenderer::with_backend_and_font(
            GraphicsBackend::Metal,
            phys_w,
            phys_h,
            hw_cfg,
            false,
            NativeSystemFont::system(),
        );
        let _: (usize, usize) = hw
            .render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)))
            .unwrap();
        let max_glyph_clip_right: f32 = hw
            .active_batches_slice()
            .iter()
            .flat_map(|batch: &GpuBatch| batch.get_primitives().iter())
            .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::GlyphAlpha8)
            .map(|prim: &GpuPrimitiveInstance| prim.get_clip_rect()[2])
            .fold(0.0_f32, f32::max);
        assert!(max_glyph_clip_right > 0.0);
        assert!(max_glyph_clip_right <= 49.0 * scale + 1.0);

        let mut sw: SoftwareRenderer = SoftwareRenderer::with_font_provider(
            phys_w,
            phys_h,
            RenderConfig::software(),
            NativeSystemFont::system(),
        );
        let _: (usize, usize) =
            sw.render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)));
        let fb: &Framebuffer = sw.get_framebuffer();
        for py in 0..phys_h {
            for px in 104..phys_w {
                assert_eq!(fb.get_pixel(px, py), Some(COLOR_WHITE));
            }
        }
    });
}

#[test]
fn software_and_hardware_renderers_tab_advance_parity_on_mixed_non_ascii_text() {
    let scale: f32 = 2.0;
    let viewport: Size = Size::new(640.0, 120.0);
    let phys_w: u32 = 1280;
    let phys_h: u32 = 240;
    let style: TextStyle = *TextStyle::default()
        .set_font_size(16.0)
        .set_overflow(TextOverflow::Wrap)
        .set_color(COLOR_BLACK);
    with_native_text_metrics(true, scale, || {
        let mut dl: DisplayList = DisplayList::default();
        dl.reset(viewport, scale);
        dl.push(DrawCommand::Clear(COLOR_WHITE));
        dl.push(DrawCommand::TextRun {
            rect: Rect::new(12.0, 16.0, 600.0, 32.0),
            text: "中文\tMix(符号)\t100%".to_string(),
            style,
        });
        let mut hw_cfg: RenderConfig = RenderConfig::hardware();
        let _: &mut RenderConfig = hw_cfg.set_direct_gpu_present(true);
        let mut hw: HardwareRenderer = HardwareRenderer::with_backend_and_font(
            GraphicsBackend::Metal,
            phys_w,
            phys_h,
            hw_cfg,
            false,
            NativeSystemFont::system(),
        );
        let _: (usize, usize) = hw
            .render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)))
            .unwrap();
        let hw_xs: Vec<i32> = hw
            .active_batches_slice()
            .iter()
            .flat_map(|batch: &GpuBatch| batch.get_primitives().iter())
            .filter(|prim: &&GpuPrimitiveInstance| prim.prim_kind() == PrimKind::GlyphAlpha8)
            .map(|prim: &GpuPrimitiveInstance| prim.get_rect()[0].round() as i32)
            .collect();
        let mut sw: SoftwareRenderer = SoftwareRenderer::with_font_provider(
            phys_w,
            phys_h,
            RenderConfig::software(),
            NativeSystemFont::system(),
        );
        let _: (usize, usize) =
            sw.render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)));
        let sw_xs: Vec<i32> = sw
            .get_positioned_glyphs_scratch()
            .iter()
            .map(|glyph: &PositionedGlyph| glyph.get_x())
            .collect();
        assert_eq!(hw_xs.len(), 13);
        assert_eq!(hw_xs, sw_xs);
        let tab_phys: f32 = measure_effective_glyph_advance_phys('\t', style, scale);
        assert!(
            ((hw_xs[2] - hw_xs[1]) as f32) > tab_phys,
            "expected tab gap > {tab_phys}px, got {}",
            hw_xs[2] - hw_xs[1]
        );
    });
}

#[test]
fn hardware_gpu_text_run_cache_warm_hit_multiline_clipping_and_slab_limits() {
    let scale: f32 = 2.0;
    let viewport: Size = Size::new(400.0, 220.0);
    let phys_w: u32 = 800;
    let phys_h: u32 = 440;
    let style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_overflow(TextOverflow::Wrap)
        .set_color(COLOR_BLACK);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(viewport, scale);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(12.0, 12.0, 360.0, 24.0),
        text: "Warm single-line GPU text run cache test".to_string(),
        style,
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(12.0, 44.0, 140.0, 80.0),
        text: "First line of wrapped text\nSecond line for line_idx > 0 branch coverage"
            .to_string(),
        style,
    });
    dl.push(DrawCommand::PushClip(Rect::new(12.0, 130.0, 60.0, 24.0)));
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(12.0, 130.0, 320.0, 24.0),
        text: "Partially clipped cached text run exercises culled_instances branch".to_string(),
        style,
    });
    dl.push(DrawCommand::PopClip);
    let mut hw_cfg: RenderConfig = RenderConfig::hardware();
    let _: &mut RenderConfig = hw_cfg.set_direct_gpu_present(true);
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend_and_font(
        GraphicsBackend::Metal,
        phys_w,
        phys_h,
        hw_cfg,
        false,
        NativeSystemFont::system(),
    );
    let (inst_cold, _): (usize, usize) = hw
        .render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)))
        .unwrap();
    let (inst_warm, _): (usize, usize) = hw
        .render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)))
        .unwrap();
    assert!(inst_cold > 0);
    assert_eq!(inst_cold, inst_warm);
    const MAX_RUN: usize = 1024;
    let mut cache: GpuTextRunCache = GpuTextRunCache::default();
    cache.validate_epoch((1, 512, 512, 1, 0, 0, false));
    let key: GpuTextRunCacheKey = GpuTextRunCache::make_key("slab-test", style, 140, 200.0);
    assert!(cache.lookup(key).is_none());
    let start: usize = cache.begin_record();
    let sample_glyph: CachedGpuGlyph = CachedGpuGlyph {
        rel_x: 0.0,
        glyph_y_off: 0.0,
        w: 8.0,
        h: 12.0,
        uv_rect: [0, 0, 6553, 6553],
        line_idx: 0,
        kind: 0,
    };
    let mut overflow_hit: bool = false;
    for _ in 0..=MAX_RUN {
        if !cache.push_recorded(start, sample_glyph) {
            overflow_hit = true;
        }
    }
    assert!(overflow_hit);
    cache.commit_record(key, 18.0, start);
    assert!(cache.lookup(key).is_some());
    for i in 0..80 {
        let k: GpuTextRunCacheKey =
            GpuTextRunCache::make_key(&format!("slab-fill-{i}"), style, 140, 200.0);
        let s: usize = cache.begin_record();
        for _ in 0..MAX_RUN {
            let _: bool = cache.push_recorded(s, sample_glyph);
        }
        cache.commit_record(k, 18.0, s);
    }
    cache.validate_epoch((1, 512, 512, 1, 0, 1, false));
    assert!(cache.lookup(key).is_none());
}

#[test]
fn touch_selection_toolbar_select_all_pressed_and_custom_selection_color_rendering() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let custom_sel: Color = Color::rgba(220, 40, 120, 96);
    let mut txt_style: Style = Style::default();
    let _: &mut TextStyle = txt_style
        .get_mut_text()
        .set_font_size(14.0)
        .set_color(COLOR_BLACK)
        .set_selection_color(Some(custom_sel))
        .set_text_select(Some(TextSelectMode::SelectAndCopy));
    let txt_id: NodeId = tree.create_text("Custom accent selectable text".to_string(), txt_style);
    tree.append_child(root, txt_id);
    let mut input_style: Style = Style::default();
    let _: &mut LayoutStyle = input_style
        .get_mut_layout()
        .set_width(Length::Number(240.0))
        .set_height(Length::Number(36.0));
    let _: &mut TextStyle = input_style
        .get_mut_text()
        .set_font_size(14.0)
        .set_color(COLOR_BLACK)
        .set_selection_color(Some(custom_sel));
    let mut inp_st: InputNodeState = InputNodeState::text("Editable accent text");
    let _: &mut InputNodeState = inp_st.set_selection_anchor(Some(0)).set_caret(8);
    let input_id: NodeId = tree.create_input(inp_st, input_style);
    tree.append_child(root, input_id);
    let viewport: Size = Size::new(400.0, 260.0);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, viewport);
    tree.set_text_selection(Some(SelectionState::new(txt_id, 0, txt_id, 12)));
    let _: &mut SceneTree = tree.set_touch_selection_active(true);
    tree.set_touch_selection_pressed(Some(TouchSelectionToolbarAction::SelectAll));
    assert_eq!(
        tree.touch_selection_pressed(),
        Some(TouchSelectionToolbarAction::SelectAll)
    );
    let mut dl: DisplayList = DisplayList::default();
    PaintPass::build(&tree, viewport, 1.0, COLOR_WHITE, &mut dl);
    assert!(!dl.get_commands().is_empty());
    tree.set_touch_selection_pressed(Some(TouchSelectionToolbarAction::Copy));
    let mut dl_copy: DisplayList = DisplayList::default();
    PaintPass::build(&tree, viewport, 1.0, COLOR_WHITE, &mut dl_copy);
    assert!(!dl_copy.get_commands().is_empty());
    tree.set_text_selection(None);
    tree.set_touch_selection_input_node(Some(input_id));
    let _: &mut SceneTree = tree.set_touch_selection_active(true);
    tree.set_touch_selection_pressed(Some(TouchSelectionToolbarAction::SelectAll));
    let mut dl_input: DisplayList = DisplayList::default();
    PaintPass::build(&tree, viewport, 1.0, COLOR_WHITE, &mut dl_input);
    assert!(!dl_input.get_commands().is_empty());
    tree.dismiss_touch_selection();
}

#[test]
fn parallel_layout_solver_rebuilds_spatial_child_index_for_large_row_and_column() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default();
    let _: &mut LayoutStyle = root_style
        .get_mut_layout()
        .set_display(Display::Flex)
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Number(800.0))
        .set_height(Length::Number(600.0));
    if let Some(r) = tree.get_node_mut(root) {
        let _: &mut SceneNode = r.set_style(root_style);
    }
    let mut col_style: Style = Style::default();
    let _: &mut LayoutStyle = col_style
        .get_mut_layout()
        .set_display(Display::Flex)
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Number(400.0))
        .set_height(Length::Number(300.0))
        .set_overflow(Overflow::Scroll);
    let col_id: NodeId = tree.create_view(col_style);
    tree.append_child(root, col_id);
    let mut row_style: Style = Style::default();
    let _: &mut LayoutStyle = row_style
        .get_mut_layout()
        .set_display(Display::Flex)
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Number(400.0))
        .set_height(Length::Number(80.0))
        .set_overflow(Overflow::Scroll);
    let row_id: NodeId = tree.create_view(row_style);
    tree.append_child(root, row_id);
    for _ in 0..40 {
        let mut c_style: Style = Style::default();
        let _: &mut LayoutStyle = c_style
            .get_mut_layout()
            .set_width(Length::Number(40.0))
            .set_height(Length::Number(24.0));
        let cid: NodeId = tree.create_view(c_style);
        tree.append_child(col_id, cid);
        let rid: NodeId = tree.create_view(c_style);
        tree.append_child(row_id, rid);
    }
    let viewport: Size = Size::new(800.0, 600.0);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, viewport);
    tree.mark_dirty(col_id, DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT);
    tree.mark_dirty(row_id, DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT);
    let _: LayoutStats = engine.compute(&mut tree, viewport);
    assert!(
        tree.get_node(col_id)
            .unwrap()
            .get_layout_box()
            .get_bounds()
            .get_height()
            > 0.0
    );
    assert!(
        tree.get_node(row_id)
            .unwrap()
            .get_layout_box()
            .get_bounds()
            .get_width()
            > 0.0
    );
}

#[cfg(target_os = "macos")]
#[test]
fn metal_direct_gpu_scene_pass_exercises_4x_msaa_resolve_resize_ocean_and_drop() {
    let fallback_drv: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Vulkan);
    assert_eq!(fallback_drv.get_scene_msaa_samples(), 1);
    let layer_cls: *mut c_void = objc_class("CAMetalLayer\0");
    if layer_cls.is_null() {
        return;
    }
    let metal_layer: *mut c_void = objc_send_ptr0(layer_cls, objc_sel("layer\0"));
    if metal_layer.is_null() {
        return;
    }
    macos_configure_metal_layer_defaults(metal_layer, PresentMode::Immediate);
    let mut drv: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
    if drv.get_device_handle() == 0 || drv.get_pipeline_handle() == 0 {
        return;
    }
    assert!(drv.get_scene_msaa_samples() >= 1);
    drv.attach_metal_layer(metal_layer as usize);
    let world: World3D = World3D::create_open_world_city();
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let init_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 1, true, Vec::new(), Vec::new());
    let snapshots: DoubleBufferedSnapshot<World3DSnapshot> = DoubleBufferedSnapshot::new(init_snap);
    let (mesh_buf, mesh_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        world.build_gpu_mesh_buffer(World3D::allocate_gpu_mesh_revision());
    let pass_3d_a: DirectGpuScenePass =
        DirectGpuScenePass::World3d(Box::new(world.build_gpu_scene_pass(
            &snapshots,
            0.5,
            (128, 96),
            &quality,
            (&mesh_buf, mesh_ranges.as_slice()),
        )));
    let res_a: Result<usize, PlatformError> =
        drv.submit_batches_with_scene_pass(128, 96, Color::rgb(0, 0, 0), &[], Some(&pass_3d_a));
    assert!(res_a.is_ok());
    let pass_3d_b: DirectGpuScenePass =
        DirectGpuScenePass::World3d(Box::new(world.build_gpu_scene_pass(
            &snapshots,
            0.5,
            (160, 120),
            &quality,
            (&mesh_buf, mesh_ranges.as_slice()),
        )));
    let res_b: Result<usize, PlatformError> =
        drv.submit_batches_with_scene_pass(160, 120, Color::rgb(0, 0, 0), &[], Some(&pass_3d_b));
    assert!(res_b.is_ok());
    let mut pbr_pass: GpuPbrScenePass = GpuPbrScenePass::default();
    pbr_pass.set_target_width(128);
    pbr_pass.set_target_height(96);
    let pass_pbr: DirectGpuScenePass = DirectGpuScenePass::PbrScene(Box::new(pbr_pass));
    let res_pbr: Result<usize, PlatformError> =
        drv.submit_batches_with_scene_pass(128, 96, Color::rgb(0, 0, 0), &[], Some(&pass_pbr));
    assert!(res_pbr.is_ok());
    let solver: LiquidFluidSolver = LiquidFluidSolver::default();
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    solver.capture_snapshot_into(&mut snap);
    let mut fluid_renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut ocean_pass: Box<GpuOceanScenePass> = take_recycled_ocean_scene_pass();
    fluid_renderer.build_gpu_ocean_pass_into(&snap, 128, 96, &mut ocean_pass);
    let pass_ocean: DirectGpuScenePass = DirectGpuScenePass::OceanFluid(ocean_pass);
    let res_ocean: Result<usize, PlatformError> =
        drv.submit_batches_with_scene_pass(128, 96, Color::rgb(0, 0, 0), &[], Some(&pass_ocean));
    assert!(res_ocean.is_ok());
    drop(drv);
}

#[test]
fn hardware_renderer_ring_full_retry_and_staging_rollback_preserve_slot_state() {
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Vulkan,
        160,
        120,
        RenderConfig::hardware_direct(),
        false,
    );
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(160.0, 120.0), 1.0);
    dl.push(DrawCommand::Clear(Color::rgb(12, 16, 24)));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(8.0, 8.0, 64.0, 32.0),
        color: Color::rgb(56, 189, 248),
        radius: CornerRadius::all(4.0),
        border: Border::default(),
    });
    while matches!(
        hw.get_mut_resource_ring()
            .acquire_staging(64, GpuUploadPriority::RequiredFrame),
        GpuRingAcquireResult::Acquired { .. }
    ) {}
    let first: Result<(usize, usize), PlatformError> = hw.render(&dl, DamageRegion::full());
    assert!(first.is_ok());
    while matches!(
        hw.get_mut_resource_ring()
            .acquire_staging(64, GpuUploadPriority::RequiredFrame),
        GpuRingAcquireResult::Acquired { .. }
    ) {}
    let retained: Result<(usize, usize), PlatformError> = hw.render(&dl, DamageRegion::full());
    assert!(retained.is_ok());
    let mut ring: GpuResourceRing = GpuResourceRing::default();
    let (slot_idx, fence_id): (usize, u64) =
        match ring.acquire_staging(64, GpuUploadPriority::RequiredFrame) {
            GpuRingAcquireResult::Acquired {
                slot_index,
                fence_id,
                ..
            } => (slot_index, fence_id),
            _ => panic!("fresh staging ring must acquire slot"),
        };
    assert!(ring.get_slots()[slot_idx].get_in_flight());
    HardwareRenderer::rollback_staging_acquisition(&mut ring, slot_idx, fence_id.wrapping_add(1));
    assert!(ring.get_slots()[slot_idx].get_in_flight());
    HardwareRenderer::rollback_staging_acquisition(&mut ring, slot_idx, fence_id);
    assert!(!ring.get_slots()[slot_idx].get_in_flight());
}

#[test]
fn input_single_line_caret_and_ime_preedit_emit_expected_draw_commands() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.set_style(
        root,
        Style::default()
            .width(Length::Number(240.0))
            .height(Length::Number(80.0)),
    );
    let mut input_state: InputNodeState = InputNodeState::text("Hello world typing test");
    let _: &mut InputNodeState = input_state.set_caret(input_state.get_value().len());
    let _: &mut InputNodeState = input_state.set_selection_anchor(Some(0));
    let _: &mut InputNodeState = input_state.set_preedit("ni".to_string());
    let input_node: NodeId = tree.create_node(
        NodeKind::Input(input_state),
        Style::default()
            .width(Length::Number(140.0))
            .height(Length::Number(36.0))
            .padding(Edges::all(6.0))
            .font_size(14.0)
            .color(COLOR_BLACK),
    );
    tree.append_child(root, input_node);
    let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_node));
    tree.set_caret_visible(true);
    let mut layout: LayoutEngine = LayoutEngine::default();
    let vp: Size = Size::new(240.0, 80.0);
    let _: LayoutStats = layout.compute(&mut tree, vp);
    let mut dl: DisplayList = DisplayList::default();
    PaintPass::build(&tree, vp, 2.0, COLOR_WHITE, &mut dl);
    let mut found_text: Option<String> = None;
    let mut found_caret: Option<String> = None;
    let mut fill_count: usize = 0;
    let mut has_underline_fill: bool = false;
    let mut has_selection_fill: bool = false;
    for cmd in dl.get_commands().iter() {
        match cmd {
            DrawCommand::TextRun { text, .. } => {
                found_text = Some(text.clone());
            }
            DrawCommand::TextCaret { text, .. } => {
                found_caret = Some(text.clone());
            }
            DrawCommand::FillRoundedRect { rect, .. } => {
                fill_count += 1;
                if rect.get_height() <= 2.5 {
                    has_underline_fill = true;
                } else {
                    has_selection_fill = true;
                }
            }
            _ => {}
        }
    }
    assert_eq!(found_text.as_deref(), Some("Hello world typing testni"));
    assert_eq!(found_caret.as_deref(), Some("Hello world typing testni"));
    assert_eq!(fill_count, 1);
    assert!(has_underline_fill);
    assert!(!has_selection_fill);
    if let Some(node) = tree.get_node_mut(input_node)
        && let NodeKind::Input(st) = node.get_mut_kind()
    {
        let _: &mut InputNodeState = st.set_preedit(String::new());
    }
    let mut dl_plain: DisplayList = DisplayList::default();
    PaintPass::build(&tree, vp, 2.0, COLOR_WHITE, &mut dl_plain);
    let mut plain_fill_count: usize = 0;
    let mut plain_has_selection: bool = false;
    let mut plain_has_underline: bool = false;
    for cmd in dl_plain.get_commands().iter() {
        if let DrawCommand::FillRoundedRect { rect, .. } = cmd {
            plain_fill_count += 1;
            if rect.get_height() <= 2.5 {
                plain_has_underline = true;
            } else {
                plain_has_selection = true;
            }
        }
    }
    assert_eq!(plain_fill_count, 1);
    assert!(plain_has_selection);
    assert!(!plain_has_underline);
}

#[test]
fn hardware_renderer_reuses_rgba_scratch_across_color_glyph_frames() {
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        256,
        128,
        RenderConfig::hardware(),
        false,
    );
    let mut dl: DisplayList = DisplayList::default();
    dl.set_viewport(Size::new(128.0, 64.0));
    dl.set_scale_factor(2.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 8.0, 200.0, 40.0),
        text: "Rocket 🚀 Spark ✨ Check ✅".to_string(),
        style: *TextStyle::default().set_font_size(20.0),
    });
    let first: (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    assert!(first.0 > 0);
    let mut dl2: DisplayList = DisplayList::default();
    dl2.set_viewport(Size::new(128.0, 64.0));
    dl2.set_scale_factor(2.0);
    dl2.push(DrawCommand::Clear(COLOR_WHITE));
    dl2.push(DrawCommand::TextRun {
        rect: Rect::new(12.0, 12.0, 200.0, 40.0),
        text: "Rocket 🚀 Spark ✨ Fire 🔥".to_string(),
        style: *TextStyle::default().set_font_size(20.0),
    });
    let second: (usize, usize) = hw.render(&dl2, DamageRegion::full()).unwrap();
    assert!(second.0 > 0);
}

#[test]
fn damage_region_normalized_rects_and_partial_text_repaint_match_fresh_full_redraw() {
    let empty: DamageRegion = DamageRegion::default();
    assert_eq!(empty.normalized_rects(100, 80).1, 0);
    assert_eq!(DamageRegion::full().normalized_rects(0, 80).1, 0);
    let (full_rects, full_count): ([Rect; 8], usize) =
        DamageRegion::full().normalized_rects(100, 80);
    assert_eq!(full_count, 1);
    assert_eq!(full_rects[0], Rect::new(0.0, 0.0, 100.0, 80.0));
    let mut partial: DamageRegion = DamageRegion::default();
    partial.add_rect(Rect::new(-10.0, 5.0, 30.0, 20.0));
    partial.add_rect(Rect::new(80.0, 60.0, 40.0, 30.0));
    let (rects, count): ([Rect; 8], usize) = partial.normalized_rects(100, 80);
    assert!(count >= 1);
    for rect in rects[..count].iter() {
        assert!(rect.get_x() >= 0.0 && rect.get_y() >= 0.0);
        assert!(rect.right() <= 100.0 && rect.bottom() <= 80.0);
    }
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(360, 140).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    app.set_partial_layout_damage(true);
    let text_sig: Signal<String> =
        Signal::new("Long initial text line verifying zero stale glyph remnants".to_string());
    let text_mount: Signal<String> = text_sig;
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(140.0))
                .padding(Edges::all(12.0))
                .background(COLOR_WHITE),
        );
        let mut t_style: Style = Style::default();
        let _: &mut TextStyle = t_style
            .get_mut_text()
            .set_font_size(14.0)
            .set_color(Color::rgb(24, 24, 27));
        let dyn_node: NodeId = ctx.reactive_text(t_style, move || text_mount.get());
        ctx.append(root, dyn_node);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    for next in ["Short", ""] {
        let _: bool = text_sig.set(next.to_string());
        let _: FrameStats = app.step_frame().unwrap();
        let actual: &Framebuffer = app.get_renderer().framebuffer().unwrap();
        let phys_w: u32 = actual.get_width();
        let phys_h: u32 = actual.get_height();
        let vp: Size = Size::new(360.0, 140.0);
        let mut sw_cfg: RenderConfig = app.get_renderer().get_config();
        let _: &mut RenderConfig = sw_cfg
            .set_mode(RenderMode::Software)
            .set_direct_gpu_present(false);
        let fp: NativeSystemFont = app
            .get_renderer()
            .get_font_service()
            .get_font_provider()
            .clone();
        let expected: Framebuffer = SystemFontInfo::with_native_text_metrics(false, 1.0, || {
            let mut dl: DisplayList = DisplayList::default();
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl);
                },
                (),
            );
            let mut sw: SoftwareRenderer =
                SoftwareRenderer::with_font_provider(phys_w, phys_h, sw_cfg, fp);
            let (_, _): (usize, usize) =
                sw.render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)));
            sw.get_framebuffer().clone()
        });
        assert_eq!(actual.get_pixels(), expected.get_pixels(), "next={next:?}");
    }
}

#[test]
fn modal_dialog_barrier_blocks_backdrop_press_tint_and_click_bubble() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 300).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let dismiss_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let dismiss_clicks_cb: Rc<Cell<u32>> = Rc::clone(&dismiss_clicks);
    let dismiss_wrap_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let dismiss_wrap_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&dismiss_wrap_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(COLOR_WHITE),
        );
        let scrim: NodeId = ctx.portal(
            Style::default()
                .position(Position::Fixed)
                .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgba(0, 0, 0, 120)),
        );
        let dismiss_wrap: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .justify(JustifyContent::Center)
                .align(AlignItems::Center),
        );
        ctx.on_click(dismiss_wrap, move |_: &Event| {
            dismiss_clicks_cb.set(dismiss_clicks_cb.get() + 1);
        });
        let dialog: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(220.0))
                .height(Length::Number(140.0))
                .padding(Edges::all(16.0))
                .background(COLOR_WHITE),
        );
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(dialog) {
                    let _: &mut SceneNode =
                        node.set_a11y(Some(A11yProps::new(A11yRole::Dialog, "Dialog".to_string())));
                }
            },
            (),
        );
        ctx.append(dismiss_wrap, dialog);
        ctx.append(scrim, dismiss_wrap);
        ctx.append(root, scrim);
        dismiss_wrap_mount.set(Some(dismiss_wrap));
        root
    });
    let dismiss_wrap_id: NodeId = dismiss_wrap_slot.get().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let baseline: Color = app
        .get_renderer()
        .framebuffer()
        .unwrap()
        .get_pixel(20, 20)
        .unwrap();
    let has_auto_tint: fn(&App) -> bool = |app_ref: &App| -> bool {
        let mut dl: DisplayList = DisplayList::default();
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                PaintPass::build(tree, Size::new(400.0, 300.0), 1.0, COLOR_WHITE, &mut dl);
            },
            (),
        );
        dl.get_commands().iter().any(|cmd: &DrawCommand| {
            matches!(cmd, DrawCommand::FillRoundedRect { color, .. } if *color == Color::rgba(113, 113, 122, 42))
        })
    };
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(200.0, 150.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let pressed_after_dialog: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().pressed_node(), None);
    assert_ne!(pressed_after_dialog, Some(dismiss_wrap_id));
    assert!(!has_auto_tint(&app));
    assert_eq!(
        app.get_renderer()
            .framebuffer()
            .unwrap()
            .get_pixel(20, 20)
            .unwrap(),
        baseline
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(200.0, 150.0),
    ));
    assert_eq!(dismiss_clicks.get(), 0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(20.0, 20.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!has_auto_tint(&app));
    assert_eq!(
        app.get_renderer()
            .framebuffer()
            .unwrap()
            .get_pixel(20, 20)
            .unwrap(),
        baseline
    );
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(20.0, 20.0)));
    assert_eq!(dismiss_clicks.get(), 1);
}

#[test]
fn scroll_clamp_dispatches_scroll_event_on_shrink_and_hidden_children() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let last_dy: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let scroll_calls: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let last_dy_cb: Rc<Cell<f32>> = Rc::clone(&last_dy);
    let scroll_calls_cb: Rc<Cell<u32>> = Rc::clone(&scroll_calls);
    let scroll_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let child_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let scroll_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&scroll_slot);
    let child_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&child_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0))
                .background(COLOR_WHITE),
        );
        let scroller: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(120.0))
                .overflow(Overflow::Scroll),
        );
        let child: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(400.0)),
        );
        ctx.on_scroll(scroller, move |ev: &Event| {
            if let EventKind::Scroll(delta) = ev.get_kind() {
                last_dy_cb.set(delta.get_y());
                scroll_calls_cb.set(scroll_calls_cb.get() + 1);
            }
        });
        ctx.append(scroller, child);
        ctx.append(root, scroller);
        scroll_mount.set(Some(scroller));
        child_mount.set(Some(child));
        root
    });
    let scroll_id: NodeId = scroll_slot.get().unwrap();
    let child_id: NodeId = child_slot.get().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 200.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(scroll_calls.get(), 0);
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(child_id) {
                let _: &mut SceneNode = node.set_style(
                    Style::default()
                        .width(Length::Number(320.0))
                        .height(Length::Number(160.0)),
                );
            }
            let scroll_mask: u16 = DIRTY_LAYOUT | DIRTY_CHILDREN;
            tree.mark_dirty(child_id, DIRTY_LAYOUT | DIRTY_PAINT);
            tree.mark_dirty(scroll_id, scroll_mask | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let off_after_shrink: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!(
        (off_after_shrink - 40.0).abs() < 0.5,
        "off={off_after_shrink}"
    );
    assert_eq!(scroll_calls.get(), 1);
    assert!((last_dy.get() + 160.0).abs() < 0.5, "dy={}", last_dy.get());
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(child_id) {
                let _: &mut SceneNode = node.set_style(
                    Style::default()
                        .width(Length::Number(320.0))
                        .height(Length::Number(160.0))
                        .display(Display::None),
                );
            }
            let scroll_mask: u16 = DIRTY_LAYOUT | DIRTY_CHILDREN;
            tree.mark_dirty(child_id, DIRTY_LAYOUT | DIRTY_PAINT);
            tree.mark_dirty(scroll_id, scroll_mask | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let off_after_hide: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!(off_after_hide.abs() < 0.5, "off={off_after_hide}");
    assert_eq!(scroll_calls.get(), 2);
    assert!((last_dy.get() + 40.0).abs() < 0.5, "dy={}", last_dy.get());
}

#[test]
fn input_caret_screen_rect_tracks_preedit_cursor_multiline_scroll_and_password_graphemes() {
    let mut masked: InputNodeState =
        InputNodeState::new("👨‍👩‍👧‍👦a".to_string(), String::new(), 0, true, false, false);
    masked.set_caret_char_index(0, false);
    masked.set_caret_char_index("👨‍👩‍👧‍👦".chars().count(), true);
    assert_eq!(masked.selection_char_range(), Some((0, 1)));
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(360, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let enter_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let enter_hits_cb: Rc<Cell<u32>> = Rc::clone(&enter_hits);
    let single_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let multi_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let pwd_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let single_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&single_slot);
    let multi_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&multi_slot);
    let pwd_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&pwd_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0))
                .background(COLOR_WHITE),
        );
        let single: NodeId = ctx.input(
            InputNodeState::new("ab".to_string(), String::new(), 2, false, false, false),
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(36.0)),
        );
        ctx.on_key(single, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::KeyDown(KeyCode::Enter, _)) {
                enter_hits_cb.set(enter_hits_cb.get() + 1);
            }
        });
        let multi: NodeId = ctx.input(
            InputNodeState::new(
                "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8".to_string(),
                String::new(),
                5,
                false,
                true,
                false,
            ),
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(48.0))
                .font_size(14.0)
                .overflow(Overflow::Scroll),
        );
        let pwd: NodeId = ctx.input(
            InputNodeState::new("secret".to_string(), String::new(), 6, true, false, false),
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(36.0)),
        );
        ctx.append(root, single);
        ctx.append(root, multi);
        ctx.append(root, pwd);
        single_mount.set(Some(single));
        multi_mount.set(Some(multi));
        pwd_mount.set(Some(pwd));
        root
    });
    let single_id: NodeId = single_slot.get().unwrap();
    let multi_id: NodeId = multi_slot.get().unwrap();
    let pwd_id: NodeId = pwd_slot.get().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(single_id)),
        Vec::new(),
    );
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("ni好".to_string(), Some((2, 2))),
    ));
    let mid_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(single_id),
            None,
        )
        .unwrap();
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("ni好".to_string(), Some((5, 5))),
    ));
    let end_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(single_id),
            None,
        )
        .unwrap();
    assert!(end_rect.get_x() > mid_rect.get_x());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    assert_eq!(enter_hits.get(), 0);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(single_id)
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Commit(String::new())));
    let (preedit_after, cursor_after, dirty_after): (String, Option<(usize, usize)>, u16) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(single_id)
                    .and_then(|n: &SceneNode| match n.get_kind() {
                        NodeKind::Input(st) => Some((
                            st.get_preedit().clone(),
                            st.get_preedit_cursor(),
                            n.get_dirty().get_bits(),
                        )),
                        _ => None,
                    })
                    .unwrap_or_default()
            },
            (String::new(), None, 0),
        );
    assert!(preedit_after.is_empty());
    assert_eq!(cursor_after, None);
    assert_ne!(dirty_after & (DIRTY_LAYOUT | DIRTY_TEXT), 0);
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(single_id));
            if let Some(n) = tree.get_node_mut(single_id)
                && let NodeKind::Input(st) = n.get_mut_kind()
            {
                let _: &mut InputNodeState = st.set_preedit("zh".to_string());
                let _: &mut InputNodeState = st.set_preedit_cursor(Some((0, 2)));
            }
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(pwd_id));
        },
        (),
    );
    let (cleared_pe, cleared_cur): (String, Option<(usize, usize)>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(single_id)
                .and_then(|n: &SceneNode| match n.get_kind() {
                    NodeKind::Input(st) => {
                        Some((st.get_preedit().clone(), st.get_preedit_cursor()))
                    }
                    _ => None,
                })
                .unwrap_or_default()
        },
        (String::new(), None),
    );
    assert!(cleared_pe.is_empty());
    assert_eq!(cleared_cur, None);
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("ignored".to_string(), Some((0, 7))),
    ));
    let pwd_pe_empty: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(pwd_id)
                .is_some_and(|n: &SceneNode| match n.get_kind() {
                    NodeKind::Input(st) => st.get_preedit().is_empty(),
                    _ => false,
                })
        },
        false,
    );
    assert!(pwd_pe_empty);
    let multi_before: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(multi_id),
            None,
        )
        .unwrap();
    let stored_scroll_y: f32 = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(multi_id, Point::new(0.0, 20.0));
            tree.get_node(multi_id)
                .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        (stored_scroll_y - 20.0).abs() < 0.5,
        "scroll_y={stored_scroll_y}"
    );
    let multi_after: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(multi_id),
            None,
        )
        .unwrap();
    assert!(
        multi_after.get_y() < multi_before.get_y() - 10.0,
        "before={multi_before:?} after={multi_after:?}"
    );
}

#[test]
fn input_caret_screen_rect_accumulates_ancestor_scale_and_syncs_window_bg() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let dark_bg: Color = Color::rgb(18, 22, 30);
    let unscaled_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let scaled_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let unscaled_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&unscaled_slot);
    let scaled_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&scaled_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(dark_bg),
        );
        let plain: NodeId = ctx.input(
            InputNodeState::new("abc".to_string(), String::new(), 3, false, false, false),
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(32.0)),
        );
        let wrap: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(32.0))
                .transform(Transform2D::new(0.0, 0.0, 2.0, 2.0, 0.0)),
        );
        let scaled: NodeId = ctx.input(
            InputNodeState::new("abc".to_string(), String::new(), 3, false, false, false),
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(32.0)),
        );
        ctx.append(wrap, scaled);
        ctx.append(root, plain);
        ctx.append(root, wrap);
        unscaled_mount.set(Some(plain));
        scaled_mount.set(Some(scaled));
        root
    });
    let unscaled_id: NodeId = unscaled_slot.get().unwrap();
    let scaled_id: NodeId = scaled_slot.get().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let App {
        last_synced_window_bg,
        ..
    } = &app;
    assert_eq!(*last_synced_window_bg, Some(dark_bg));
    let rect_plain: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(unscaled_id),
            None,
        )
        .unwrap();
    let rect_scaled: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(scaled_id),
            None,
        )
        .unwrap();
    assert!(
        rect_scaled.get_height() > rect_plain.get_height() * 1.5,
        "plain={rect_plain:?} scaled={rect_scaled:?}"
    );
}

#[test]
fn ime_caret_rect_deferred_modal_flush_and_software_caret_edge_coverage() {
    struct DeferredModalPlatform {
        inner: HeadlessPlatform,
        live_log: Rc<RefCell<Vec<(WindowId, bool)>>>,
        bg_log: Rc<RefCell<Vec<Color>>>,
        ime_ctx_log: Rc<RefCell<Vec<(String, usize, usize)>>>,
    }
    impl WindowController for DeferredModalPlatform {
        fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
            self.inner.apply_command(command)
        }
    }
    impl PlatformBackend for DeferredModalPlatform {
        fn kind(&self) -> PlatformKind {
            self.inner.kind()
        }
        fn capabilities(&self) -> PlatformCapabilities {
            self.inner.capabilities()
        }
        fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
            self.inner.create_window(config)
        }
        fn window_state(&self, id: WindowId) -> Option<WindowState> {
            self.inner.window_state(id)
        }
        fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
            self.inner.raw_window_handle(id)
        }
        fn poll_events(&mut self) -> Vec<WindowEvent> {
            self.inner.poll_events()
        }
        fn set_live_resize_active(&mut self, id: WindowId, active: bool) {
            self.live_log.borrow_mut().push((id, active));
            self.inner.set_live_resize_active(id, active);
        }
        fn set_window_background_color(&mut self, _id: WindowId, color: Color) {
            self.bg_log.borrow_mut().push(color);
        }
        fn sync_ime_context(
            &mut self,
            _id: WindowId,
            text: &str,
            sel_utf16_start: usize,
            sel_utf16_len: usize,
        ) {
            self.ime_ctx_log
                .borrow_mut()
                .push((text.to_string(), sel_utf16_start, sel_utf16_len));
        }
        fn apply_command_or_defer_modal(
            &mut self,
            cmd: WindowCommand,
        ) -> Result<Option<(WindowId, NativeModalToken)>, PlatformError> {
            match cmd {
                WindowCommand::ToggleMaximize(id) => {
                    Ok(Some((id, NativeModalToken::MacOsEvent(0))))
                }
                other => {
                    self.inner.apply_command(other)?;
                    Ok(None)
                }
            }
        }
        fn present_framebuffer(
            &mut self,
            window_id: WindowId,
            framebuffer: &Framebuffer,
        ) -> Result<(), PlatformError> {
            self.inner.present_framebuffer(window_id, framebuffer)
        }
        fn read_clipboard(&self) -> Option<String> {
            self.inner.read_clipboard()
        }
        fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
            self.inner.write_clipboard(text)
        }
        fn system_theme(&self) -> ThemeMode {
            self.inner.system_theme()
        }
    }
    reset_reactive_runtime();
    let live_log: Rc<RefCell<Vec<(WindowId, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let bg_log: Rc<RefCell<Vec<Color>>> = Rc::new(RefCell::new(Vec::new()));
    let ime_ctx_log: Rc<RefCell<Vec<(String, usize, usize)>>> = Rc::new(RefCell::new(Vec::new()));
    let backend: DeferredModalPlatform = DeferredModalPlatform {
        inner: HeadlessPlatform::default(),
        live_log: Rc::clone(&live_log),
        bg_log: Rc::clone(&bg_log),
        ime_ctx_log: Rc::clone(&ime_ctx_log),
    };
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let multi_changes: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let multi_changes_cb: Rc<Cell<u32>> = Rc::clone(&multi_changes);
    let root_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let root_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&root_slot);
    let text_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let text_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&text_slot);
    let utf_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let utf_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&utf_slot);
    let multi_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let multi_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&multi_slot);
    let bottom_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let bottom_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&bottom_slot);
    let center_s_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let center_s_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&center_s_slot);
    let right_s_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let right_s_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&right_s_slot);
    let center_m_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let center_m_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&center_m_slot);
    let right_m_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let right_m_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&right_m_slot);
    let narrow_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let narrow_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&narrow_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(320.0))
                .background(COLOR_WHITE),
        );
        let sel_txt: NodeId = ctx.text(
            "Select this text".to_string(),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(24.0))
                .font_size(14.0)
                .selectable(true),
        );
        let utf_inp: NodeId = ctx.input(
            InputNodeState::new("a好b".to_string(), String::new(), 4, false, false, false),
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(28.0)),
        );
        let multi_inp: NodeId = ctx.input(
            InputNodeState::new(
                "a\u{3000} ".to_string(),
                String::new(),
                5,
                false,
                true,
                false,
            ),
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(44.0))
                .overflow(Overflow::Scroll),
        );
        ctx.on_change(multi_inp, move |_: &Event| {
            multi_changes_cb.set(multi_changes_cb.get() + 1);
        });
        let center_s: NodeId = ctx.input(
            InputNodeState::new("hi".to_string(), String::new(), 2, false, false, false),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(24.0))
                .text_align(TextAlign::Center),
        );
        let right_s: NodeId = ctx.input(
            InputNodeState::new("hi".to_string(), String::new(), 2, false, false, false),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(24.0))
                .text_align(TextAlign::Right),
        );
        let center_m: NodeId = ctx.input(
            InputNodeState::new("hi\n".to_string(), String::new(), 3, false, true, false),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(40.0))
                .text_align(TextAlign::Center),
        );
        let right_m: NodeId = ctx.input(
            InputNodeState::new("hi".to_string(), String::new(), 2, false, true, false),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(40.0))
                .text_align(TextAlign::Right),
        );
        let narrow: NodeId = ctx.input(
            InputNodeState::new(
                "abcdefghijklmnopqrst".to_string(),
                String::new(),
                20,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(24.0)),
        );
        let scroller: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(200.0))
                .height(Length::Number(60.0))
                .overflow(Overflow::Scroll),
        );
        let spacer: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(220.0)),
        );
        let bottom_inp: NodeId = ctx.input(
            InputNodeState::new("end".to_string(), String::new(), 3, false, false, false),
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(28.0)),
        );
        ctx.append(scroller, spacer);
        ctx.append(scroller, bottom_inp);
        ctx.append(root, sel_txt);
        ctx.append(root, utf_inp);
        ctx.append(root, multi_inp);
        ctx.append(root, center_s);
        ctx.append(root, right_s);
        ctx.append(root, center_m);
        ctx.append(root, right_m);
        ctx.append(root, narrow);
        ctx.append(root, scroller);
        root_mount.set(Some(root));
        text_mount.set(Some(sel_txt));
        utf_mount.set(Some(utf_inp));
        multi_mount.set(Some(multi_inp));
        bottom_mount.set(Some(bottom_inp));
        center_s_mount.set(Some(center_s));
        right_s_mount.set(Some(right_s));
        center_m_mount.set(Some(center_m));
        right_m_mount.set(Some(right_m));
        narrow_mount.set(Some(narrow));
        root
    });
    let root_id: NodeId = root_slot.get().unwrap();
    let text_id: NodeId = text_slot.get().unwrap();
    let utf_id: NodeId = utf_slot.get().unwrap();
    let multi_id: NodeId = multi_slot.get().unwrap();
    let bottom_id: NodeId = bottom_slot.get().unwrap();
    let center_s_id: NodeId = center_s_slot.get().unwrap();
    let right_s_id: NodeId = right_s_slot.get().unwrap();
    let center_m_id: NodeId = center_m_slot.get().unwrap();
    let right_m_id: NodeId = right_m_slot.get().unwrap();
    let narrow_id: NodeId = narrow_slot.get().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    app.queue_window_command(WindowCommand::ToggleMaximize(wid));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(live_log.borrow().as_slice(), &[(wid, true), (wid, false)]);
    live_log.borrow_mut().clear();
    let app_addr: usize = (&mut app as *mut App) as usize;
    App::dispatch_live_resize_trampoline(
        app_addr,
        NativeLiveResizeAction::Begin { native_window: 0 },
    );
    App::dispatch_live_resize_trampoline(
        app_addr,
        NativeLiveResizeAction::Begin { native_window: 0 },
    );
    App::dispatch_live_resize_trampoline(
        app_addr,
        NativeLiveResizeAction::End { native_window: 0 },
    );
    App::dispatch_live_resize_trampoline(
        app_addr,
        NativeLiveResizeAction::Resize {
            native_window: 0,
            logical_width: 320,
            logical_height: 320,
            physical_width: 320,
            physical_height: 320,
            scale_factor: 1.0,
        },
    );
    App::dispatch_live_resize_trampoline(
        app_addr,
        NativeLiveResizeAction::End { native_window: 0 },
    );
    assert_eq!(
        live_log.borrow().as_slice(),
        &[(wid, true), (wid, false), (wid, true), (wid, false)]
    );
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    assert!(bg_log.borrow().len() >= 2);
    let txt_bounds: Rect = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.node_screen_bounds(text_id), None)
        .unwrap();
    let ty: f32 = txt_bounds.get_y() + 10.0;
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(10.0, ty)));
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(80.0, ty)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(80.0, ty)));
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(utf_id));
            if let Some(n) = tree.get_node_mut(utf_id)
                && let NodeKind::Input(st) = n.get_mut_kind()
            {
                let _: &mut InputNodeState = st
                    .set_selection_anchor(Some(2))
                    .set_caret(3)
                    .set_preedit("中".to_string())
                    .set_preedit_cursor(Some((0, 2)));
            }
            assert!(tree.input_caret_screen_rect(root_id).is_none());
            assert!(tree.input_caret_screen_rect(utf_id).is_some());
            if let Some(n) = tree.get_node_mut(utf_id) {
                let prev_style: Style = *n.style_ref();
                let st_copy: Style =
                    prev_style.transform(Transform2D::new(0.0, 0.0, 0.0, f32::NAN, 0.0));
                let _: &mut SceneNode = n.set_style(st_copy);
                let _: &mut LayoutBox = n
                    .get_mut_layout_box()
                    .set_scroll_offset(Point::new(f32::NAN, f32::INFINITY));
            }
            assert!(tree.input_caret_screen_rect(utf_id).is_some());
            if let Some(n) = tree.get_node_mut(utf_id) {
                let _: &mut SceneNode = n.set_style(
                    Style::default()
                        .width(Length::Number(180.0))
                        .height(Length::Number(28.0)),
                );
                let _: &mut LayoutBox = n.get_mut_layout_box().set_scroll_offset(Point::default());
            }
            let cs_r: Rect = tree.input_caret_screen_rect(center_s_id).unwrap();
            let rs_r: Rect = tree.input_caret_screen_rect(right_s_id).unwrap();
            let cm_r: Rect = tree.input_caret_screen_rect(center_m_id).unwrap();
            let rm_r: Rect = tree.input_caret_screen_rect(right_m_id).unwrap();
            assert!(rs_r.get_x() > cs_r.get_x());
            assert!(rm_r.get_x() >= cm_r.get_x());
            assert!(tree.input_caret_screen_rect(multi_id).is_some());
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(narrow_id));
            assert!(tree.input_caret_screen_rect(narrow_id).is_some());
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(utf_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("a好".to_string(), Some((2, 3))),
    ));
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(n) = tree.get_node_mut(utf_id)
                && let NodeKind::Input(st) = n.get_mut_kind()
            {
                let _: &mut InputNodeState = st
                    .set_preedit(String::new())
                    .set_preedit_cursor(Some((0, 0)));
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Commit(String::new())));
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(multi_id)),
        Vec::new(),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    assert_eq!(multi_changes.get(), 1);
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.request_scroll_into_view(bottom_id);
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(bottom_id));
        },
        (),
    );
    let _: bool = app.get_context().get_keyboard_height().set(180.0);
    let _: bool = app.get_context().get_keyboard_visible().set(true);
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!ime_ctx_log.borrow().is_empty());
    let mut sw: SoftwareRenderer =
        SoftwareRenderer::with_config(260, 140, RenderConfig::software());
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(260.0, 140.0), 1.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
        let mut st: TextStyle = TextStyle::default();
        let _: &mut TextStyle = st
            .set_font_size(14.0)
            .set_align(align)
            .set_color(COLOR_BLACK);
        dl.push(DrawCommand::TextCaret {
            text_rect: Rect::new(8.0, 8.0, 200.0, 80.0),
            content_rect: Rect::new(8.0, 8.0, 200.0, 80.0),
            text: "a \t\u{3000}\u{00A0}".to_string(),
            style: st,
            caret_height: 16.0,
            color: COLOR_BLACK,
            multiline: true,
        });
    }
    let mut serif_st: TextStyle = TextStyle::default();
    let _: &mut TextStyle = serif_st
        .set_font_size(16.0)
        .set_family(FontFamily::Serif)
        .set_weight(FontWeight::SemiBold)
        .set_color(COLOR_BLACK);
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 96.0, 200.0, 32.0),
        text: "你好世界".to_string(),
        style: serif_st,
    });
    let (_, shaded): (usize, usize) = sw.render(&dl, DamageRegion::full());
    assert!(shaded > 0);
}

#[test]
fn input_ensure_caret_visible_auto_scrolls_on_nav_typing_preedit_and_paste() {
    let mut s_pwd_empty: InputNodeState =
        InputNodeState::new(String::new(), "Pass".to_string(), 0, true, false, false);
    assert_eq!(s_pwd_empty.layout_sample().as_ref(), "Pass");
    let _: &mut InputNodeState = s_pwd_empty.set_value("👨‍👩‍👧‍👦a".to_string());
    let _: &mut InputNodeState = s_pwd_empty.set_caret("👨‍👩‍👧‍👦a".len());
    assert_eq!(s_pwd_empty.layout_sample().as_ref(), "**");
    assert_eq!(s_pwd_empty.caret_prefix_with_preedit(true), "**");
    let mut s_plain: InputNodeState =
        InputNodeState::new(String::new(), "Hint".to_string(), 0, false, true, false);
    assert_eq!(s_plain.layout_sample().as_ref(), "Hint");
    let _: &mut InputNodeState = s_plain.set_preedit("ab".to_string());
    assert_eq!(s_plain.layout_sample().as_ref(), "ab");
    let _: &mut InputNodeState = s_plain.set_value("xy".to_string());
    let _: &mut InputNodeState = s_plain.set_caret(1);
    let _: &mut InputNodeState = s_plain
        .set_preedit("你好".to_string())
        .set_preedit_cursor(Some((0, 2)));
    assert_eq!(s_plain.layout_sample().as_ref(), "x你好y");
    assert_eq!(s_plain.caret_prefix_with_preedit(true), "x");
    assert_eq!(s_plain.caret_prefix_with_preedit(false), "x");
    let _: &mut InputNodeState = s_plain.set_preedit(String::new()).set_preedit_cursor(None);
    assert_eq!(s_plain.layout_sample().as_ref(), "xy");
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 260).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let root_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&root_slot);
    let single_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let single_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&single_slot);
    let noscroll_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let noscroll_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&noscroll_slot);
    let zero_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let zero_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&zero_slot);
    let multi_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let multi_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&multi_slot);
    let auto_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let auto_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&auto_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(260.0))
                .background(COLOR_WHITE),
        );
        let single: NodeId = ctx.input(
            InputNodeState::new("one".to_string(), String::new(), 3, false, false, false),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(28.0))
                .overflow(Overflow::Scroll),
        );
        let noscroll: NodeId = ctx.input(
            InputNodeState::new("a\nb\nc".to_string(), String::new(), 5, false, true, false),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(28.0)),
        );
        let zero: NodeId = ctx.input(
            InputNodeState::new("a\nb".to_string(), String::new(), 3, false, true, false),
            Style::default()
                .width(Length::Number(0.0))
                .height(Length::Number(0.0))
                .overflow(Overflow::Scroll),
        );
        let multi: NodeId = ctx.input(
            InputNodeState::new(
                "l1\nl2\nl3\nl4\nl5".to_string(),
                String::new(),
                0,
                false,
                true,
                false,
            ),
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(42.0))
                .font_size(14.0)
                .overflow(Overflow::Scroll),
        );
        let auto_inp: NodeId = ctx.input(
            InputNodeState::new("a".to_string(), String::new(), 1, false, true, false),
            Style::default()
                .width(Length::Number(180.0))
                .font_size(14.0),
        );
        ctx.append(root, single);
        ctx.append(root, noscroll);
        ctx.append(root, zero);
        ctx.append(root, multi);
        ctx.append(root, auto_inp);
        root_m.set(Some(root));
        single_m.set(Some(single));
        noscroll_m.set(Some(noscroll));
        zero_m.set(Some(zero));
        multi_m.set(Some(multi));
        auto_m.set(Some(auto_inp));
        root
    });
    let root_id: NodeId = root_slot.get().unwrap();
    let single_id: NodeId = single_slot.get().unwrap();
    let noscroll_id: NodeId = noscroll_slot.get().unwrap();
    let zero_id: NodeId = zero_slot.get().unwrap();
    let multi_id: NodeId = multi_slot.get().unwrap();
    let auto_id: NodeId = auto_slot.get().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let auto_h_before: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(auto_id)
                .map(|n: &SceneNode| n.layout_box_ref().get_bounds().get_height())
                .unwrap_or(0.0)
        },
        0.0,
    );
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            assert!(!tree.ensure_input_caret_visible(root_id));
            assert!(!tree.ensure_input_caret_visible(single_id));
            assert!(!tree.ensure_input_caret_visible(noscroll_id));
            assert!(!tree.ensure_input_caret_visible(zero_id));
            assert!(!tree.ensure_input_caret_visible(multi_id));
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(auto_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("\np2\np3\np4".to_string(), Some((9, 9))),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let auto_h_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(auto_id)
                .map(|n: &SceneNode| n.layout_box_ref().get_bounds().get_height())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(auto_h_after > auto_h_before + 20.0);
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(multi_id)),
        Vec::new(),
    );
    let read_sy: fn(&App, NodeId) -> f32 = |app_ref: &App, nid: NodeId| -> f32 {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(nid)
                    .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                    .unwrap_or(0.0)
            },
            0.0,
        )
    };
    let no_mods: Modifiers = Modifiers::default();
    let mut ctrl_mod: Modifiers = Modifiers::default();
    let _: &mut Modifiers = ctrl_mod.set_ctrl(true);
    for _ in 0..4 {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::ArrowDown, no_mods, false),
        ));
    }
    let sy_after_down: f32 = read_sy(&app, multi_id);
    assert!(sy_after_down > 0.0, "sy_after_down={sy_after_down}");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::End, no_mods, false),
    ));
    let _: Result<(), PlatformError> = app.write_clipboard("\nl6\nl7\nl8");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('v'), ctrl_mod, false),
    ));
    let sy_after_paste: f32 = read_sy(&app, multi_id);
    assert!(sy_after_paste > sy_after_down);
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("\np9\np10".to_string(), Some((7, 7))),
    ));
    let sy_after_preedit: f32 = read_sy(&app, multi_id);
    assert!(sy_after_preedit > sy_after_paste);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(read_sy(&app, multi_id) > sy_after_paste);
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Commit(String::new())));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), ctrl_mod, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('x'), ctrl_mod, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('z'), ctrl_mod, false),
    ));
    for _ in 0..8 {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::ArrowUp, no_mods, false),
        ));
    }
    assert!(read_sy(&app, multi_id) < sy_after_down);
}

#[test]
fn input_move_vertical_wrapped_steps_soft_lines_and_preserves_goal_x() {
    let mut st: TextStyle = TextStyle::default();
    let _: &mut TextStyle = st.set_font_size(14.0);
    let mut single: InputNodeState =
        InputNodeState::new("hello".to_string(), String::new(), 2, false, false, false);
    assert_eq!(
        single.move_vertical_wrapped(true, false, st, 50.0, None),
        None
    );
    assert_eq!(single.get_caret(), 5);
    assert_eq!(
        single.move_vertical_wrapped(false, false, st, 50.0, None),
        None
    );
    assert_eq!(single.get_caret(), 0);
    let mut empty: InputNodeState =
        InputNodeState::new(String::new(), String::new(), 0, false, true, false);
    assert_eq!(
        empty.move_vertical_wrapped(true, false, st, 50.0, None),
        None
    );
    let mut wrapped: InputNodeState = InputNodeState::new(
        "hello world again".to_string(),
        String::new(),
        3,
        false,
        true,
        false,
    );
    let g1: Option<f32> = wrapped.move_vertical_wrapped(true, false, st, 50.0, None);
    assert!(g1.is_some());
    assert!(
        (6..=11).contains(&wrapped.get_caret()),
        "c={}",
        wrapped.get_caret()
    );
    let g2: Option<f32> = wrapped.move_vertical_wrapped(true, true, st, 50.0, g1);
    assert!(
        (12..=17).contains(&wrapped.get_caret()),
        "c={}",
        wrapped.get_caret()
    );
    assert!(wrapped.selection_byte_range().is_some());
    let _: Option<f32> = wrapped.move_vertical_wrapped(true, false, st, 50.0, g2);
    assert_eq!(wrapped.get_caret(), 17);
    let _: Option<f32> = wrapped.move_vertical_wrapped(false, false, st, 50.0, g2);
    assert!((6..=11).contains(&wrapped.get_caret()));
    let _: Option<f32> = wrapped.move_vertical_wrapped(false, false, st, 50.0, g2);
    assert!(wrapped.get_caret() <= 5);
    let _: Option<f32> = wrapped.move_vertical_wrapped(false, false, st, 50.0, g2);
    assert_eq!(wrapped.get_caret(), 0);
    assert_eq!(
        wrapped.move_vertical_wrapped(true, false, st, 0.0, None),
        None
    );
    assert_eq!(
        wrapped.move_vertical_wrapped(false, false, st, f32::NAN, None),
        None
    );
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(280, 140).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let inp_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let inp_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&inp_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(280.0))
                .height(Length::Number(140.0))
                .background(COLOR_WHITE),
        );
        let inp: NodeId = ctx.input(
            InputNodeState::new(
                "abcdef\n\nabcdef".to_string(),
                String::new(),
                5,
                false,
                true,
                false,
            ),
            Style::default()
                .width(Length::Number(220.0))
                .height(Length::Number(90.0))
                .font_size(14.0),
        );
        ctx.append(root, inp);
        inp_m.set(Some(inp));
        root
    });
    let inp_id: NodeId = inp_slot.get().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(inp_id)),
        Vec::new(),
    );
    let read_caret: fn(&App, NodeId) -> usize = |app_ref: &App, nid: NodeId| -> usize {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(nid)
                    .and_then(|n: &SceneNode| match n.get_kind() {
                        NodeKind::Input(s) => Some(s.get_caret()),
                        _ => None,
                    })
                    .unwrap_or(0)
            },
            0,
        )
    };
    let no_mods: Modifiers = Modifiers::default();
    let mut meta_mod: Modifiers = Modifiers::default();
    let _: &mut Modifiers = meta_mod.set_meta(true);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowDown, no_mods, false),
    ));
    assert_eq!(read_caret(&app, inp_id), 7);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowDown, no_mods, false),
    ));
    assert_eq!(read_caret(&app, inp_id), 13);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, no_mods, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowUp, no_mods, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowUp, no_mods, false),
    ));
    assert_eq!(read_caret(&app, inp_id), 4);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowUp, meta_mod, false),
    ));
    assert_eq!(read_caret(&app, inp_id), 0);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowDown, meta_mod, false),
    ));
    assert_eq!(read_caret(&app, inp_id), 14);
}

#[test]
fn input_escape_enter_order_and_modal_dialog_escape_bubbling() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 220).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let handled_esc: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let handled_esc_cb: Rc<Cell<u32>> = Rc::clone(&handled_esc);
    let handled_enter: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let handled_enter_cb: Rc<Cell<u32>> = Rc::clone(&handled_enter);
    let dialog_esc: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let dialog_esc_cb: Rc<Cell<u32>> = Rc::clone(&dialog_esc);
    let portal_esc: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let portal_esc_cb: Rc<Cell<u32>> = Rc::clone(&portal_esc);
    let root_esc: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let root_esc_cb: Rc<Cell<u32>> = Rc::clone(&root_esc);
    let handled_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let handled_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&handled_slot);
    let plain_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let plain_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&plain_slot);
    let dlg_child_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let dlg_child_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&dlg_child_slot);
    let bare_child_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let bare_child_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&bare_child_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(220.0))
                .background(COLOR_WHITE),
        );
        ctx.on_key(root, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::KeyDown(KeyCode::Escape, _)) {
                root_esc_cb.set(root_esc_cb.get() + 1);
            }
        });
        let handled_inp: NodeId = ctx.input(
            InputNodeState::new("abc".to_string(), String::new(), 3, false, false, false),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(28.0)),
        );
        ctx.on_key(handled_inp, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::KeyDown(KeyCode::Escape, _)) {
                handled_esc_cb.set(handled_esc_cb.get() + 1);
            } else if matches!(ev.get_kind(), EventKind::KeyDown(KeyCode::Enter, _)) {
                handled_enter_cb.set(handled_enter_cb.get() + 1);
            }
        });
        let plain_inp: NodeId = ctx.input(
            InputNodeState::new("xyz".to_string(), String::new(), 3, false, false, false),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(28.0)),
        );
        let portal: NodeId = ctx.portal(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(220.0)),
        );
        ctx.on_key(portal, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::KeyDown(KeyCode::Escape, _)) {
                portal_esc_cb.set(portal_esc_cb.get() + 1);
            }
        });
        let dialog: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(120.0)),
        );
        ctx.on_key(dialog, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::KeyDown(KeyCode::Escape, _)) {
                dialog_esc_cb.set(dialog_esc_cb.get() + 1);
            }
        });
        let dlg_child: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(24.0)),
        );
        let bare_portal: NodeId = ctx.portal(
            Style::default()
                .width(Length::Number(100.0))
                .height(Length::Number(60.0)),
        );
        let bare_child: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(24.0)),
        );
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(n) = tree.get_node_mut(dialog) {
                    let _: &mut SceneNode =
                        n.set_a11y(Some(A11yProps::new(A11yRole::Dialog, "Modal".to_string())));
                }
                for cid in [dlg_child, bare_child] {
                    if let Some(n) = tree.get_node_mut(cid) {
                        n.get_mut_interaction().set_focusable(true);
                    }
                }
            },
            (),
        );
        ctx.append(dialog, dlg_child);
        ctx.append(portal, dialog);
        ctx.append(bare_portal, bare_child);
        ctx.append(root, handled_inp);
        ctx.append(root, plain_inp);
        ctx.append(root, portal);
        ctx.append(root, bare_portal);
        handled_m.set(Some(handled_inp));
        plain_m.set(Some(plain_inp));
        dlg_child_m.set(Some(dlg_child));
        bare_child_m.set(Some(bare_child));
        root
    });
    let handled_id: NodeId = handled_slot.get().unwrap();
    let plain_id: NodeId = plain_slot.get().unwrap();
    let dlg_child_id: NodeId = dlg_child_slot.get().unwrap();
    let bare_child_id: NodeId = bare_child_slot.get().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let no_mods: Modifiers = Modifiers::default();
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(handled_id));
            if let Some(n) = tree.get_node_mut(handled_id)
                && let NodeKind::Input(s) = n.get_mut_kind()
            {
                let _: &mut InputNodeState = s
                    .set_selection_anchor(Some(0))
                    .set_preedit("ni".to_string())
                    .set_preedit_cursor(Some((0, 2)));
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, no_mods, false),
    ));
    assert_eq!(handled_esc.get(), 0);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, no_mods, false),
    ));
    assert_eq!(handled_esc.get(), 0);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, no_mods, false),
    ));
    assert_eq!(handled_esc.get(), 1);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(handled_id)
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, no_mods, false),
    ));
    assert_eq!(handled_enter.get(), 1);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(handled_id)
    );
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(plain_id)),
        Vec::new(),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, no_mods, false),
    ));
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| tree.get_focus().focused_node().is_none(),
        false
    ));
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(plain_id)),
        Vec::new(),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, no_mods, false),
    ));
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| tree.get_focus().focused_node().is_none(),
        false
    ));
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(dlg_child_id)),
        Vec::new(),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, no_mods, false),
    ));
    assert_eq!(dialog_esc.get(), 1);
    assert_eq!(portal_esc.get(), 0);
    assert_eq!(root_esc.get(), 0);
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(bare_child_id)),
        Vec::new(),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, no_mods, false),
    ));
    assert_eq!(root_esc.get(), 0);
    assert_eq!(portal_esc.get(), 0);
}

#[test]
fn context_current_works_inside_event_and_timeout_callbacks() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(120, 80).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let move_timer: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let move_timer_cb: Rc<Cell<u32>> = Rc::clone(&move_timer);
    let move_scheduled: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let click_timer: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let click_timer_cb: Rc<Cell<u32>> = Rc::clone(&click_timer);
    let chained_timer: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let chained_timer_cb: Rc<Cell<u32>> = Rc::clone(&chained_timer);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(80.0))
                .background(COLOR_WHITE),
        );
        ctx.on_pointer_move(root, move |_: &Event| {
            if !move_scheduled.replace(true) {
                assert!(Context::has());
                let mt: Rc<Cell<u32>> = Rc::clone(&move_timer_cb);
                let _: u64 = Context::current().schedule_timeout(60_000, move || {
                    assert!(Context::has());
                    mt.set(mt.get() + 1);
                });
            }
        });
        ctx.on_click(root, move |_: &Event| {
            assert!(Context::has());
            let ct: Rc<Cell<u32>> = Rc::clone(&click_timer_cb);
            let ch: Rc<Cell<u32>> = Rc::clone(&chained_timer_cb);
            let _: u64 = Context::current().schedule_timeout(60_000, move || {
                assert!(Context::has());
                ct.set(ct.get() + 1);
                let _: u64 = Context::current().schedule_timeout(60_000, move || {
                    assert!(Context::has());
                    ch.set(ch.get() + 1);
                });
            });
        });
        root
    });
    assert!(!Context::has());
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(20.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(20.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(20.0, 20.0)));
    assert!(!Context::has());
    assert_eq!(app.get_context().drain_due_timeouts(), 0);
    app.get_context().advance_clock_ms(60_000);
    assert_eq!(app.get_context().drain_due_timeouts(), 2);
    assert!(!Context::has());
    assert_eq!(move_timer.get(), 1);
    assert_eq!(click_timer.get(), 1);
    assert_eq!(chained_timer.get(), 0);
    assert_eq!(app.get_context().drain_due_timeouts(), 0);
    app.get_context().advance_clock_ms(60_000);
    assert_eq!(app.get_context().drain_due_timeouts(), 1);
    assert!(!Context::has());
    assert_eq!(chained_timer.get(), 1);
}

#[test]
fn software_renderer_bidi_l2_visual_order_l4_mirroring_and_controls() {
    fn render_sample(
        text: &str,
        rect: Rect,
        style: TextStyle,
        scale: f32,
        deterministic: bool,
    ) -> Vec<u8> {
        let provider: NativeSystemFont = if deterministic {
            NativeSystemFont::deterministic()
        } else {
            NativeSystemFont::system()
        };
        let mut renderer: SoftwareRenderer =
            SoftwareRenderer::with_font_provider(200, 72, RenderConfig::software(), provider);
        let mut dl: DisplayList = DisplayList::default();
        dl.reset(Size::new(200.0 / scale, 72.0 / scale), scale);
        dl.push(DrawCommand::Clear(COLOR_WHITE));
        dl.push(DrawCommand::TextRun {
            rect,
            text: text.to_string(),
            style,
        });
        let (_, _): (usize, usize) = renderer.render(&dl, DamageRegion::full());
        renderer.get_framebuffer().get_pixels().clone()
    }
    fn slice_region(buf: &[u8], x0: usize, x1: usize, y0: usize, y1: usize) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        for py in y0..y1 {
            let row_start: usize = (py * 200 + x0) * 4;
            let row_end: usize = (py * 200 + x1) * 4;
            out.extend_from_slice(&buf[row_start..row_end]);
        }
        out
    }
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(16.0).set_color(COLOR_BLACK);
    let box_rect: Rect = Rect::new(4.0, 4.0, 180.0, 28.0);
    let rtl_open_paren: Vec<u8> = render_sample("\u{05D0}   (", box_rect, style, 1.0, true);
    let lit_close_paren: Vec<u8> = render_sample(")", box_rect, style, 1.0, true);
    let lit_open_paren: Vec<u8> = render_sample("(", box_rect, style, 1.0, true);
    let rtl_open_left: Vec<u8> = slice_region(rtl_open_paren.as_slice(), 4, 16, 4, 30);
    let close_left: Vec<u8> = slice_region(lit_close_paren.as_slice(), 4, 16, 4, 30);
    let open_left: Vec<u8> = slice_region(lit_open_paren.as_slice(), 4, 16, 4, 30);
    assert_eq!(rtl_open_left, close_left);
    assert_ne!(rtl_open_left, open_left);
    let rtl_then_w: Vec<u8> = render_sample("\u{05D0}   W", box_rect, style, 1.0, true);
    let lit_w: Vec<u8> = render_sample("W", box_rect, style, 1.0, true);
    let lit_alef: Vec<u8> = render_sample("\u{05D0}", box_rect, style, 1.0, true);
    let rtl_w_left: Vec<u8> = slice_region(rtl_then_w.as_slice(), 4, 16, 4, 30);
    let lit_w_left: Vec<u8> = slice_region(lit_w.as_slice(), 4, 16, 4, 30);
    let lit_alef_left: Vec<u8> = slice_region(lit_alef.as_slice(), 4, 16, 4, 30);
    assert_eq!(rtl_w_left, lit_w_left);
    assert_ne!(rtl_w_left, lit_alef_left);
    let with_controls: Vec<u8> = render_sample(
        "\u{061C}\u{200F}\u{202B}\u{2067}\u{05D0}\u{2069}\u{202C}",
        box_rect,
        style,
        1.0,
        true,
    );
    assert_eq!(with_controls, lit_alef);
    let mut wrap_style: TextStyle = style;
    let _: &mut TextStyle = wrap_style
        .set_overflow(TextOverflow::Wrap)
        .set_align(TextAlign::Right);
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(240, 120, RenderConfig::software());
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(120.0, 60.0), 2.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(4.0, 4.0, 100.0, 40.0),
        text: "caf\u{00E9}\te\u{0301} \u{4E2D}\u{6587}".to_string(),
        style: wrap_style,
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(-2.0, 20.0, 110.0, 20.0),
        text: "ab\t\u{05E9}\u{05DC}\u{05D5}\u{05DD} (12) e\u{0301}".to_string(),
        style,
    });
    let long_bidi: String = "\u{05E9}\u{05DC}\u{05D5}\u{05DD} ab ".repeat(24);
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(4.0, 32.0, 90.0, 26.0),
        text: long_bidi,
        style: wrap_style,
    });
    dl.push(DrawCommand::TextCaret {
        text_rect: Rect::new(4.0, 4.0, 100.0, 20.0),
        content_rect: Rect::new(4.0, 4.0, 100.0, 20.0),
        text: "\u{05E9}\u{05DC}\u{05D5}\u{05DD} ab".to_string(),
        style,
        caret_height: 16.0,
        color: COLOR_BLACK,
        multiline: false,
    });
    let (cmds, shaded): (usize, usize) = renderer.render(&dl, DamageRegion::full());
    assert!(cmds > 0 && shaded > 0);
    let native_bidi: Vec<u8> = render_sample(
        "ab \u{05E9}\u{05DC}\u{05D5}\u{05DD} (123) \u{0645}\u{0631}\u{062D}\u{0628}\u{0627}",
        box_rect,
        style,
        1.0,
        false,
    );
    let has_ink: bool = native_bidi
        .as_chunks::<4>()
        .0
        .iter()
        .any(|px: &[u8; 4]| px[0].min(px[1]).min(px[2]) < 250);
    assert!(has_ink);
}

#[test]
fn input_caret_screen_rect_and_paint_handle_rtl_and_mixed_bidi() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(260, 180).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let rtl_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let rtl_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&rtl_slot);
    let narrow_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let narrow_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&narrow_slot);
    let multi_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let multi_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&multi_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(260.0))
                .height(Length::Number(180.0))
                .background(COLOR_WHITE),
        );
        let rtl_inp: NodeId = ctx.input(
            InputNodeState::new(
                "\u{05E9}\u{05DC}\u{05D5}\u{05DD}".to_string(),
                String::new(),
                0,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(32.0))
                .font_size(14.0)
                .color(COLOR_BLACK),
        );
        let narrow_inp: NodeId = ctx.input(
            InputNodeState::new(
                "\u{05E9}\u{05DC}\u{05D5}\u{05DD} \u{05E2}\u{05D5}\u{05DC}\u{05DD} \u{05E9}\u{05DC}\u{05D5}\u{05DD} \u{05E2}\u{05D5}\u{05DC}\u{05DD}"
                    .to_string(),
                String::new(),
                0,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Number(48.0))
                .height(Length::Number(32.0))
                .font_size(14.0)
                .color(COLOR_BLACK),
        );
        let multi_inp: NodeId = ctx.input(
            InputNodeState::new(
                "\u{05E9}\u{05DC}\u{05D5}\u{05DD}\nab \u{05E9}\u{05DC}\u{05D5}\u{05DD}\n"
                    .to_string(),
                String::new(),
                0,
                false,
                true,
                false,
            ),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(96.0))
                .font_size(14.0)
                .color(COLOR_BLACK),
        );
        ctx.append(root, rtl_inp);
        ctx.append(root, narrow_inp);
        ctx.append(root, multi_inp);
        rtl_m.set(Some(rtl_inp));
        narrow_m.set(Some(narrow_inp));
        multi_m.set(Some(multi_inp));
        root
    });
    let rtl_id: NodeId = rtl_slot.get().unwrap();
    let narrow_id: NodeId = narrow_slot.get().unwrap();
    let multi_id: NodeId = multi_slot.get().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let unfocused_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(rtl_id),
            None,
        )
        .unwrap();
    assert!(unfocused_rect.get_x() > 4.0);
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(rtl_id)),
        Vec::new(),
    );
    let mut xs: Vec<f32> = Vec::new();
    for caret_b in [0usize, 2, 4, 6, 8] {
        let rect: Rect = app
            .get_scene()
            .with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(rtl_id)
                        && let NodeKind::Input(st) = node.get_mut_kind()
                    {
                        let _: &mut InputNodeState = st.set_caret(caret_b);
                    }
                    tree.input_caret_screen_rect(rtl_id)
                },
                None,
            )
            .unwrap();
        xs.push(rect.get_x());
    }
    assert!(xs[0] > xs[1]);
    assert!(xs[1] > xs[2]);
    assert!(xs[2] > xs[3]);
    assert!(xs[3] > xs[4]);
    let mut dl_start: DisplayList = DisplayList::default();
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_caret_visible(true);
            if let Some(node) = tree.get_node_mut(rtl_id)
                && let NodeKind::Input(st) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = st.set_caret(0);
            }
            PaintPass::build(
                tree,
                Size::new(260.0, 180.0),
                1.0,
                COLOR_WHITE,
                &mut dl_start,
            );
        },
        (),
    );
    let has_text_caret: bool = dl_start
        .get_commands()
        .iter()
        .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::TextCaret { .. }));
    assert!(!has_text_caret);
    let bidi_caret_x: Option<f32> = dl_start
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| {
            if let DrawCommand::FillRoundedRect { rect, .. } = cmd
                && rect.get_width() <= 3.0
                && rect.get_height() >= 10.0
            {
                Some(rect.get_x())
            } else {
                None
            }
        });
    assert!(bidi_caret_x.unwrap() > xs[4] + 8.0);
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(rtl_id)
                && let NodeKind::Input(st) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = st
                    .set_caret(4)
                    .set_preedit("\u{05D0}\u{05D1}".to_string())
                    .set_preedit_cursor(Some((0, 4)));
            }
        },
        (),
    );
    let pe_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(rtl_id),
            None,
        )
        .unwrap();
    assert!(pe_rect.get_x() >= 0.0 && pe_rect.get_x() <= 200.0);
    let _: FrameStats = app.step_frame().unwrap();
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(narrow_id)),
        Vec::new(),
    );
    let narrow_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.input_caret_screen_rect(narrow_id),
            None,
        )
        .unwrap();
    assert!(narrow_rect.get_x() <= 48.0);
    let _: FrameStats = app.step_frame().unwrap();
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(multi_id)),
        Vec::new(),
    );
    let mut multi_rects: Vec<Rect> = Vec::new();
    for caret_b in [0usize, 8, 9, 11, 12, 20, 21] {
        let rect: Rect = app
            .get_scene()
            .with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(multi_id)
                        && let NodeKind::Input(st) = node.get_mut_kind()
                    {
                        let _: &mut InputNodeState = st.set_caret(caret_b);
                    }
                    tree.input_caret_screen_rect(multi_id)
                },
                None,
            )
            .unwrap();
        multi_rects.push(rect);
    }
    assert!(multi_rects[0].get_x() > multi_rects[1].get_x());
    assert!((multi_rects[0].get_y() - multi_rects[1].get_y()).abs() < 1.0);
    assert!(multi_rects[2].get_y() > multi_rects[0].get_y() + 8.0);
    assert!(multi_rects[3].get_x() > multi_rects[2].get_x());
    assert!(multi_rects[4].get_x() > multi_rects[3].get_x());
    assert!(multi_rects[5].get_x() < multi_rects[4].get_x());
    assert!(multi_rects[6].get_y() > multi_rects[2].get_y() + 8.0);
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn input_bidi_visual_arrow_navigation_and_vertical_goal_x() {
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(14.0);
    assert_eq!(InputNodeState::bidi_line_caret_x("", 0, style), (0.0, 0.0));
    let mut mixed_ltr: InputNodeState = InputNodeState::new(
        "ab \u{05E9}\u{05DC}\u{05D5}\u{05DD} cd".to_string(),
        String::new(),
        0,
        false,
        false,
        false,
    );
    let mut fwd: Vec<usize> = vec![mixed_ltr.get_caret()];
    for _ in 0..12 {
        let prev: usize = mixed_ltr.get_caret();
        mixed_ltr.move_right(false, false, false);
        if mixed_ltr.get_caret() == prev {
            break;
        }
        fwd.push(mixed_ltr.get_caret());
    }
    assert_eq!(fwd, vec![0, 1, 2, 9, 7, 5, 3, 11, 12, 13, 14]);
    let mut rev: Vec<usize> = vec![mixed_ltr.get_caret()];
    for _ in 0..12 {
        let prev: usize = mixed_ltr.get_caret();
        mixed_ltr.move_left(false, false, false);
        if mixed_ltr.get_caret() == prev {
            break;
        }
        rev.push(mixed_ltr.get_caret());
    }
    assert_eq!(rev, vec![14, 13, 12, 11, 3, 5, 7, 9, 2, 1, 0]);
    let _: &mut InputNodeState = mixed_ltr.set_selection_anchor(Some(0)).set_caret(2);
    mixed_ltr.move_left(false, false, false);
    assert_eq!(mixed_ltr.get_caret(), 0);
    let _: &mut InputNodeState = mixed_ltr.set_selection_anchor(Some(0)).set_caret(2);
    mixed_ltr.move_right(false, false, false);
    assert_eq!(mixed_ltr.get_caret(), 2);
    let mut mixed_rtl: InputNodeState = InputNodeState::new(
        "\u{05E9}\u{05DC}\u{05D5}\u{05DD} ab".to_string(),
        String::new(),
        9,
        false,
        false,
        false,
    );
    let mut rtl_fwd: Vec<usize> = vec![mixed_rtl.get_caret()];
    for _ in 0..10 {
        let prev: usize = mixed_rtl.get_caret();
        mixed_rtl.move_right(false, false, false);
        if mixed_rtl.get_caret() == prev {
            break;
        }
        rtl_fwd.push(mixed_rtl.get_caret());
    }
    assert_eq!(rtl_fwd, vec![9, 10, 11, 8, 6, 4, 2, 0]);
    mixed_rtl.move_left(false, true, false);
    assert_eq!(mixed_rtl.get_caret(), 9);
    mixed_rtl.move_right(false, true, false);
    assert_eq!(mixed_rtl.get_caret(), 0);
    let mut cross_ltr: InputNodeState = InputNodeState::new(
        "ab\n\u{05E9}\u{05DC}\u{05D5}\u{05DD}\ncd".to_string(),
        String::new(),
        11,
        false,
        true,
        false,
    );
    cross_ltr.move_left(false, false, false);
    assert_eq!(cross_ltr.get_caret(), 2);
    let _: &mut InputNodeState = cross_ltr.set_caret(3);
    cross_ltr.move_right(false, false, false);
    assert_eq!(cross_ltr.get_caret(), 12);
    let mut cross_rtl: InputNodeState = InputNodeState::new(
        "\u{05E9}\u{05DC}\u{05D5}\u{05DD}\n\u{0645}\u{0631}\u{062D}\u{0628}\u{0627}".to_string(),
        String::new(),
        0,
        false,
        true,
        false,
    );
    cross_rtl.move_right(false, false, false);
    assert_eq!(cross_rtl.get_caret(), 19);
    cross_rtl.move_left(false, false, false);
    assert_eq!(cross_rtl.get_caret(), 0);
    let gx_opt: Option<f32> = cross_rtl.move_vertical_wrapped(true, false, style, 200.0, None);
    assert!(gx_opt.unwrap() > 0.0);
    assert!(cross_rtl.get_caret() >= 9);
    let _: Option<f32> = cross_rtl.move_vertical_wrapped(false, false, style, 200.0, gx_opt);
    assert!(cross_rtl.get_caret() <= 8);
    let mut pwd_rtl: InputNodeState = InputNodeState::new(
        "\u{05E9}\u{05DC}\u{05D5}\u{05DD}".to_string(),
        String::new(),
        0,
        true,
        false,
        false,
    );
    pwd_rtl.move_right(false, false, false);
    assert_eq!(pwd_rtl.get_caret(), 2);
    let _: &mut InputNodeState = pwd_rtl.set_selection_anchor(Some(0)).set_caret(4);
    pwd_rtl.move_left(false, false, false);
    assert_eq!(pwd_rtl.get_caret(), 0);
    let mut ltr_words: InputNodeState = InputNodeState::new(
        "hello world".to_string(),
        String::new(),
        0,
        false,
        false,
        false,
    );
    ltr_words.move_right(true, false, false);
    assert!(ltr_words.get_caret() >= 5);
    ltr_words.move_left(true, false, false);
    assert_eq!(ltr_words.get_caret(), 0);
    ltr_words.move_right(false, true, false);
    assert_eq!(ltr_words.get_caret(), 11);
    ltr_words.move_left(false, true, false);
    assert_eq!(ltr_words.get_caret(), 0);
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(200, 80).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let inp_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let inp_m: Rc<Cell<Option<NodeId>>> = Rc::clone(&inp_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(80.0))
                .background(COLOR_WHITE),
        );
        let inp: NodeId = ctx.input(
            InputNodeState::new(
                "\u{05E9}\u{05DC}\u{05D5}\u{05DD}".to_string(),
                String::new(),
                0,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(32.0)),
        );
        ctx.append(root, inp);
        inp_m.set(Some(inp));
        root
    });
    let inp_id: NodeId = inp_slot.get().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(inp_id)),
        Vec::new(),
    );
    let no_mods: Modifiers = Modifiers::default();
    let shift_mods: Modifiers = Modifiers::new(true, false, false, false);
    for expected in [2usize, 4, 6, 8, 8] {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::ArrowLeft, no_mods, false),
        ));
        let cur: usize = app.get_scene().with_read(
            |tree: &SceneTree| match tree.get_node(inp_id).map(SceneNode::get_kind) {
                Some(NodeKind::Input(st)) => st.get_caret(),
                _ => usize::MAX,
            },
            usize::MAX,
        );
        assert_eq!(cur, expected);
    }
    for expected in [6usize, 4, 2, 0, 0] {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::ArrowRight, no_mods, false),
        ));
        let cur: usize = app.get_scene().with_read(
            |tree: &SceneTree| match tree.get_node(inp_id).map(SceneNode::get_kind) {
                Some(NodeKind::Input(st)) => st.get_caret(),
                _ => usize::MAX,
            },
            usize::MAX,
        );
        assert_eq!(cur, expected);
    }
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, shift_mods, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, shift_mods, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, no_mods, false),
    ));
    let collapsed_left: usize = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(inp_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(st)) => st.get_caret(),
            _ => usize::MAX,
        },
        usize::MAX,
    );
    assert_eq!(collapsed_left, 4);
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(inp_id)
                && let NodeKind::Input(st) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = st.set_selection_anchor(Some(0)).set_caret(4);
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowRight, no_mods, false),
    ));
    let collapsed_right: usize = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(inp_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(st)) => st.get_caret(),
            _ => usize::MAX,
        },
        usize::MAX,
    );
    assert_eq!(collapsed_right, 0);
}

fn find_display_list_fill_for_rect(dl: &DisplayList, target: Rect) -> Option<Color> {
    let mut found: Option<Color> = None;
    for cmd in dl.get_commands().iter() {
        if let DrawCommand::FillRoundedRect { rect, color, .. } = cmd
            && (rect.get_x() - target.get_x()).abs() <= 1.0
            && (rect.get_y() - target.get_y()).abs() <= 1.0
            && (rect.get_width() - target.get_width()).abs() <= 1.0
            && (rect.get_height() - target.get_height()).abs() <= 1.0
        {
            found = Some(*color);
        }
    }
    found
}

#[test]
fn disable_auto_interactive_tint_preserves_display_list_fill_across_hover_and_press() {
    reset_reactive_runtime();
    let opted_out_style: Style = Style::default().disable_auto_interactive_tint(true);
    assert!(
        opted_out_style
            .get_paint()
            .get_disable_auto_interactive_tint()
    );
    assert!(
        Style::default()
            .merge_overrides(&opted_out_style)
            .get_paint()
            .get_disable_auto_interactive_tint()
    );
    assert!(
        CompactPaintStyle::from_paint(&opted_out_style.get_paint(), EFFECT_ID_NONE)
            .disable_auto_interactive_tint()
    );
    assert!(
        !CompactPaintStyle::from_paint(&PaintStyle::default(), EFFECT_ID_NONE)
            .disable_auto_interactive_tint()
    );
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("macos headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let bar_bg: Color = Color::rgb(248, 250, 252);
    let btn_bg: Color = Color::rgb(255, 255, 255);
    let bar_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let opt_btn_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let norm_btn_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bar_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let opt_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let norm_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let bar_out: Rc<Cell<NodeId>> = Rc::clone(&bar_cell);
    let opt_out: Rc<Cell<NodeId>> = Rc::clone(&opt_btn_cell);
    let norm_out: Rc<Cell<NodeId>> = Rc::clone(&norm_btn_cell);
    let bar_cb: Rc<Cell<u32>> = Rc::clone(&bar_clicks);
    let opt_cb: Rc<Cell<u32>> = Rc::clone(&opt_clicks);
    let norm_cb: Rc<Cell<u32>> = Rc::clone(&norm_clicks);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(200.0))
                .background(Color::rgb(240, 240, 240)),
        );
        let bar_id: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(400.0))
                .height(Length::Number(52.0))
                .background(bar_bg)
                .disable_auto_interactive_tint(true),
        );
        ctx.on_click(bar_id, move |_: &Event| {
            bar_cb.set(bar_cb.get().saturating_add(1));
        });
        let mut opt_btn_st: Style = Style::default()
            .width(Length::Number(64.0))
            .height(Length::Number(32.0))
            .background(btn_bg)
            .disable_auto_interactive_tint(true);
        let _: &mut PaintStyle = opt_btn_st.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let opt_btn_id: NodeId = ctx.view(opt_btn_st);
        ctx.on_click(opt_btn_id, move |_: &Event| {
            opt_cb.set(opt_cb.get().saturating_add(1));
        });
        ctx.append(bar_id, opt_btn_id);
        let mut norm_btn_st: Style = Style::default()
            .width(Length::Number(64.0))
            .height(Length::Number(32.0))
            .background(btn_bg);
        let _: &mut PaintStyle = norm_btn_st.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let norm_btn_id: NodeId = ctx.view(norm_btn_st);
        ctx.on_click(norm_btn_id, move |_: &Event| {
            norm_cb.set(norm_cb.get().saturating_add(1));
        });
        ctx.append_many(root, &[bar_id, norm_btn_id]);
        bar_out.set(bar_id);
        opt_out.set(opt_btn_id);
        norm_out.set(norm_btn_id);
        root
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let _: FrameStats = app.step_frame().expect("settle frame");
    let bar_id: NodeId = bar_cell.get();
    let opt_btn_id: NodeId = opt_btn_cell.get();
    let norm_btn_id: NodeId = norm_btn_cell.get();
    let (bar_rect, opt_rect, norm_rect): (Rect, Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.node_screen_bounds(bar_id).unwrap(),
                tree.node_screen_bounds(opt_btn_id).unwrap(),
                tree.node_screen_bounds(norm_btn_id).unwrap(),
            )
        },
        (Rect::default(), Rect::default(), Rect::default()),
    );
    let mut dl: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, Size::new(400.0, 200.0), 1.0, COLOR_WHITE, &mut dl);
        },
        (),
    );
    assert_eq!(find_display_list_fill_for_rect(&dl, bar_rect), Some(bar_bg));
    assert_eq!(find_display_list_fill_for_rect(&dl, opt_rect), Some(btn_bg));
    assert_eq!(
        find_display_list_fill_for_rect(&dl, norm_rect),
        Some(btn_bg)
    );
    let bar_empty_pt: Point = Point::new(bar_rect.get_x() + 260.0, bar_rect.get_y() + 24.0);
    let rev_before_bar_hover: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(bar_empty_pt.get_x(), bar_empty_pt.get_y()),
    ));
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_dirty_paint_nodes().is_empty() && tree.get_revision() == rev_before_bar_hover
        },
        false,
    ));
    let bar_hover_stats: FrameStats = app.step_frame().expect("bar hover");
    assert_eq!(
        bar_hover_stats.get_submit_outcome(),
        FrameSubmitOutcome::SkippedNoDamage
    );
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, Size::new(400.0, 200.0), 1.0, COLOR_WHITE, &mut dl);
        },
        (),
    );
    assert_eq!(find_display_list_fill_for_rect(&dl, bar_rect), Some(bar_bg));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(bar_empty_pt.get_x(), bar_empty_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("bar press");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, Size::new(400.0, 200.0), 1.0, COLOR_WHITE, &mut dl);
        },
        (),
    );
    assert_eq!(find_display_list_fill_for_rect(&dl, bar_rect), Some(bar_bg));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(bar_empty_pt.get_x(), bar_empty_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("bar release");
    assert_eq!(bar_clicks.get(), 1);
    let opt_pt: Point = Point::new(
        opt_rect.get_x() + opt_rect.get_width() * 0.5,
        opt_rect.get_y() + opt_rect.get_height() * 0.5,
    );
    let rev_before_opt_hover: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(opt_pt.get_x(), opt_pt.get_y()),
    ));
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_dirty_paint_nodes().is_empty() && tree.get_revision() == rev_before_opt_hover
        },
        false,
    ));
    let opt_hover_stats: FrameStats = app.step_frame().expect("opt btn hover");
    assert_eq!(
        opt_hover_stats.get_submit_outcome(),
        FrameSubmitOutcome::SkippedNoDamage
    );
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, Size::new(400.0, 200.0), 1.0, COLOR_WHITE, &mut dl);
        },
        (),
    );
    assert_eq!(find_display_list_fill_for_rect(&dl, opt_rect), Some(btn_bg));
    assert_eq!(find_display_list_fill_for_rect(&dl, bar_rect), Some(bar_bg));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(opt_pt.get_x(), opt_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("opt btn press");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, Size::new(400.0, 200.0), 1.0, COLOR_WHITE, &mut dl);
        },
        (),
    );
    assert_eq!(find_display_list_fill_for_rect(&dl, opt_rect), Some(btn_bg));
    assert_eq!(find_display_list_fill_for_rect(&dl, bar_rect), Some(bar_bg));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(opt_pt.get_x(), opt_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("opt btn release");
    assert_eq!(opt_clicks.get(), 1);
    let norm_pt: Point = Point::new(
        norm_rect.get_x() + norm_rect.get_width() * 0.5,
        norm_rect.get_y() + norm_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(norm_pt.get_x(), norm_pt.get_y()),
    ));
    let norm_hover_stats: FrameStats = app.step_frame().expect("norm btn hover");
    assert_eq!(
        norm_hover_stats.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, Size::new(400.0, 200.0), 1.0, COLOR_WHITE, &mut dl);
        },
        (),
    );
    let norm_hover_fill: Color =
        find_display_list_fill_for_rect(&dl, norm_rect).expect("norm hover fill");
    assert_ne!(norm_hover_fill, btn_bg);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(norm_pt.get_x(), norm_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("norm btn press");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, Size::new(400.0, 200.0), 1.0, COLOR_WHITE, &mut dl);
        },
        (),
    );
    let norm_press_fill: Color =
        find_display_list_fill_for_rect(&dl, norm_rect).expect("norm press fill");
    assert_ne!(norm_press_fill, btn_bg);
    assert_ne!(norm_press_fill, norm_hover_fill);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(norm_pt.get_x(), norm_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("norm btn release");
    assert_eq!(norm_clicks.get(), 1);
    reset_reactive_runtime();
}

fn ref_gpu_unpack_rgba(packed: u32) -> [f32; 4] {
    [
        ((packed & 0xFF) as f32) * (1.0 / 255.0),
        (((packed >> 8) & 0xFF) as f32) * (1.0 / 255.0),
        (((packed >> 16) & 0xFF) as f32) * (1.0 / 255.0),
        (((packed >> 24) & 0xFF) as f32) * (1.0 / 255.0),
    ]
}

fn ref_gpu_ign_dither(px: f32, py: f32) -> f32 {
    (52.982_918 * (px * 0.067_110_56 + py * 0.005_837_15).fract()).fract() - 0.5
}

fn ref_gpu_sdf_box(lx: f32, ly: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let cr: f32 = r.min(hx.min(hy)).max(0.0);
    let qx: f32 = lx.abs() - hx + cr;
    let qy: f32 = ly.abs() - hy + cr;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - cr
}

fn ref_gpu_blend_unorm_straight(dst: &mut [u8; 4], src_rgba: [f32; 4]) {
    let sa: f32 = src_rgba[3].clamp(0.0, 1.0);
    if sa <= 0.0001 {
        return;
    }
    let inv_a: f32 = 1.0 - sa;
    let dr: f32 = (dst[0] as f32) * (1.0 / 255.0);
    let dg: f32 = (dst[1] as f32) * (1.0 / 255.0);
    let db: f32 = (dst[2] as f32) * (1.0 / 255.0);
    let da: f32 = (dst[3] as f32) * (1.0 / 255.0);
    dst[0] =
        ((src_rgba[0].clamp(0.0, 1.0) * sa + dr * inv_a) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    dst[1] =
        ((src_rgba[1].clamp(0.0, 1.0) * sa + dg * inv_a) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    dst[2] =
        ((src_rgba[2].clamp(0.0, 1.0) * sa + db * inv_a) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    dst[3] = ((sa + da * inv_a) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
}

fn ref_gpu_eval_batches(
    width: u32,
    height: u32,
    clear: Color,
    batches: &[GpuBatch],
    img_atlas: &IncrementalGpuImageAtlas,
) -> Vec<u8> {
    let mut fb: Vec<u8> = vec![0u8; (width as usize) * (height as usize) * 4];
    for px in fb.as_chunks_mut::<4>().0.iter_mut() {
        *px = [
            clear.get_red(),
            clear.get_green(),
            clear.get_blue(),
            clear.get_alpha(),
        ];
    }
    let img_w: u32 = img_atlas.get_width();
    let img_h: u32 = img_atlas.get_height();
    let img_px: &[u8] = img_atlas.get_pixels().as_slice();
    for batch in batches.iter() {
        let scissor: Rect = batch.get_scissor();
        let sc_x0: u32 = (scissor.get_x().floor().max(0.0) as u32).min(width);
        let sc_y0: u32 = (scissor.get_y().floor().max(0.0) as u32).min(height);
        let sc_x1: u32 = (scissor.right().ceil().max(0.0) as u32).min(width);
        let sc_y1: u32 = (scissor.bottom().ceil().max(0.0) as u32).min(height);
        for prim in batch.get_primitives().iter() {
            let kind: u32 = prim.get_kind_flags() & 0xFu32;
            let sub_kind: u32 = (prim.get_kind_flags() >> 4) & 0x3u32;
            let rect: [f32; 4] = prim.get_rect();
            let clip: [f32; 4] = prim.get_clip_rect();
            let (param0, param1): (f32, f32) =
                GpuPrimitiveInstance::unpack_f16x2(prim.get_extra_param());
            let snap_bounds: bool = kind == 7
                || kind == 8
                || (kind == 0 && (param0 > 0.0 || rect[2] <= 2.5 || rect[3] <= 2.5));
            let snap_origin: bool = kind == 3 || kind == 4 || (kind == 5 && sub_kind == 1);
            let qx: f32 = if snap_bounds || snap_origin {
                rect[0].round()
            } else {
                rect[0]
            };
            let qy: f32 = if snap_bounds || snap_origin {
                rect[1].round()
            } else {
                rect[1]
            };
            let qw: f32 = if snap_bounds {
                ((rect[0] + rect[2]).round() - qx).max(1.0)
            } else {
                rect[2]
            };
            let qh: f32 = if snap_bounds {
                ((rect[1] + rect[3]).round() - qy).max(1.0)
            } else {
                rect[3]
            };
            let x0: u32 = (qx.floor().max(clip[0].floor()).max(0.0) as u32).clamp(sc_x0, sc_x1);
            let y0: u32 = (qy.floor().max(clip[1].floor()).max(0.0) as u32).clamp(sc_y0, sc_y1);
            let x1: u32 =
                ((qx + qw).ceil().min(clip[2].ceil()).max(0.0) as u32).clamp(sc_x0, sc_x1);
            let y1: u32 =
                ((qy + qh).ceil().min(clip[3].ceil()).max(0.0) as u32).clamp(sc_y0, sc_y1);
            let color: [f32; 4] = ref_gpu_unpack_rgba(prim.get_color_rgba());
            let aux_color: [f32; 4] = ref_gpu_unpack_rgba(prim.get_aux_color_rgba());
            let radii_u16: [u16; 4] = prim.get_radii_border();
            let radii: [f32; 4] = [
                (radii_u16[0] as f32) * (1.0 / 16.0),
                (radii_u16[1] as f32) * (1.0 / 16.0),
                (radii_u16[2] as f32) * (1.0 / 16.0),
                (radii_u16[3] as f32) * (1.0 / 16.0),
            ];
            let uv_u16: [u16; 4] = prim.get_uv_rect();
            let uv_raw: [f32; 4] = [
                (uv_u16[0] as f32) * (1.0 / 65535.0),
                (uv_u16[1] as f32) * (1.0 / 65535.0),
                (uv_u16[2] as f32) * (1.0 / 65535.0),
                (uv_u16[3] as f32) * (1.0 / 65535.0),
            ];
            let hx: f32 = qw * 0.5;
            let hy: f32 = qh * 0.5;
            let cx: f32 = qx + hx;
            let cy: f32 = qy + hy;
            let clip_hx: f32 = ((clip[2] - clip[0]) * 0.5).max(0.5);
            let clip_hy: f32 = ((clip[3] - clip[1]) * 0.5).max(0.5);
            let clip_cx: f32 = (clip[0] + clip[2]) * 0.5;
            let clip_cy: f32 = (clip[1] + clip[3]) * 0.5;
            let rounded_clip_r: f32 = (((prim.get_kind_flags() >> 10) & 0x3Fu32) as f32) * 2.0;
            for py in y0..y1 {
                let fy: f32 = (py as f32) + 0.5;
                let ly: f32 = fy - cy;
                for px in x0..x1 {
                    let fx: f32 = (px as f32) + 0.5;
                    let inside_x: bool = fx >= clip[0] && fx <= clip[2];
                    let inside_y: bool = fy >= clip[1] && fy <= clip[3];
                    if !inside_x || !inside_y {
                        continue;
                    }
                    let clip_cov: f32 = if rounded_clip_r > 0.0 {
                        let d_clip: f32 = ref_gpu_sdf_box(
                            fx - clip_cx,
                            fy - clip_cy,
                            clip_hx,
                            clip_hy,
                            rounded_clip_r,
                        );
                        (0.5 - d_clip).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    if clip_cov <= 0.001 {
                        continue;
                    }
                    let lx: f32 = fx - cx;
                    let r_top: f32 = if lx < 0.0 { radii[0] } else { radii[1] };
                    let r_bot: f32 = if lx < 0.0 { radii[3] } else { radii[2] };
                    let r_quad: f32 = if ly < 0.0 { r_top } else { r_bot };
                    let dist: f32 = ref_gpu_sdf_box(lx, ly, hx, hy, r_quad);
                    let cov_box: f32 = (0.5 - dist).clamp(0.0, 1.0);
                    let out_rgba: [f32; 4] = if kind == 1 {
                        let dir_x: f32 = param1.sin();
                        let dir_y: f32 = param1.cos();
                        let norm_x: f32 = lx / hx.max(1.0);
                        let norm_y: f32 = ly / hy.max(1.0);
                        let t: f32 =
                            ((norm_x * dir_x + norm_y * dir_y) * 0.5 + 0.5).clamp(0.0, 1.0);
                        let dither: f32 = ref_gpu_ign_dither(fx, fy) * (1.0 / 255.0);
                        [
                            (color[0] + (aux_color[0] - color[0]) * t + dither).clamp(0.0, 1.0),
                            (color[1] + (aux_color[1] - color[1]) * t + dither).clamp(0.0, 1.0),
                            (color[2] + (aux_color[2] - color[2]) * t + dither).clamp(0.0, 1.0),
                            (color[3] + (aux_color[3] - color[3]) * t) * cov_box * clip_cov,
                        ]
                    } else if kind == 5 && img_w > 0 && img_h > 0 {
                        let u: f32 =
                            uv_raw[0] + (uv_raw[2] - uv_raw[0]) * ((fx - qx) / qw.max(1.0));
                        let v: f32 =
                            uv_raw[1] + (uv_raw[3] - uv_raw[1]) * ((fy - qy) / qh.max(1.0));
                        let sx: u32 = ((u * (img_w as f32)).floor() as i32)
                            .clamp(0, (img_w as i32) - 1)
                            as u32;
                        let sy: u32 = ((v * (img_h as f32)).floor() as i32)
                            .clamp(0, (img_h as i32) - 1)
                            as u32;
                        let off: usize = ((sy * img_w + sx) as usize) * 4;
                        if off + 4 <= img_px.len() {
                            [
                                (img_px[off] as f32) * (1.0 / 255.0) * color[0],
                                (img_px[off + 1] as f32) * (1.0 / 255.0) * color[1],
                                (img_px[off + 2] as f32) * (1.0 / 255.0) * color[2],
                                (img_px[off + 3] as f32)
                                    * (1.0 / 255.0)
                                    * color[3]
                                    * cov_box
                                    * clip_cov,
                            ]
                        } else {
                            [0.0; 4]
                        }
                    } else if kind == 6 && sub_kind == 0 {
                        let c_rad: f32 = hx.min(hy);
                        let c_cov: f32 = (0.5 - (lx.hypot(ly) - c_rad)).clamp(0.0, 1.0);
                        [color[0], color[1], color[2], color[3] * c_cov * clip_cov]
                    } else if kind == 0 {
                        let bw: f32 = param0.max(0.0);
                        let inner_cov: f32 = if bw > 0.0 {
                            (0.5 - (dist + bw)).clamp(0.0, 1.0)
                        } else {
                            cov_box
                        };
                        let border_cov: f32 = (cov_box - inner_cov).max(0.0);
                        let fill_a: f32 = color[3] * inner_cov;
                        let border_a: f32 = aux_color[3] * border_cov;
                        let total_a: f32 = (fill_a + border_a).clamp(0.0, 1.0);
                        if total_a <= 0.0001 {
                            [0.0; 4]
                        } else {
                            [
                                ((color[0] * fill_a + aux_color[0] * border_a) / total_a)
                                    .clamp(0.0, 1.0),
                                ((color[1] * fill_a + aux_color[1] * border_a) / total_a)
                                    .clamp(0.0, 1.0),
                                ((color[2] * fill_a + aux_color[2] * border_a) / total_a)
                                    .clamp(0.0, 1.0),
                                total_a * clip_cov,
                            ]
                        }
                    } else {
                        [0.0; 4]
                    };
                    let idx: usize = ((py * width + px) as usize) * 4;
                    let mut dst_px: [u8; 4] = [fb[idx], fb[idx + 1], fb[idx + 2], fb[idx + 3]];
                    ref_gpu_blend_unorm_straight(&mut dst_px, out_rgba);
                    fb[idx] = dst_px[0];
                    fb[idx + 1] = dst_px[1];
                    fb[idx + 2] = dst_px[2];
                    fb[idx + 3] = dst_px[3];
                }
            }
        }
    }
    fb
}

fn ref_gpu_sample_bilinear_rgba(pixels: &[u8], w: u32, h: u32, u: f32, v: f32) -> [f32; 4] {
    let fx_full: f32 = (u * (w as f32) - 0.5).clamp(0.0, (w.saturating_sub(1)) as f32);
    let fy_full: f32 = (v * (h as f32) - 0.5).clamp(0.0, (h.saturating_sub(1)) as f32);
    let x0: u32 = fx_full.floor() as u32;
    let y0: u32 = fy_full.floor() as u32;
    let x1: u32 = (x0 + 1).min(w.saturating_sub(1));
    let y1: u32 = (y0 + 1).min(h.saturating_sub(1));
    let tx: f32 = fx_full - (x0 as f32);
    let ty: f32 = fy_full - (y0 as f32);
    let o00: usize = ((y0 * w + x0) as usize) * 4;
    let o10: usize = ((y0 * w + x1) as usize) * 4;
    let o01: usize = ((y1 * w + x0) as usize) * 4;
    let o11: usize = ((y1 * w + x1) as usize) * 4;
    let w00: f32 = (1.0 - tx) * (1.0 - ty);
    let w10: f32 = tx * (1.0 - ty);
    let w01: f32 = (1.0 - tx) * ty;
    let w11: f32 = tx * ty;
    [
        (pixels[o00] as f32) * w00
            + (pixels[o10] as f32) * w10
            + (pixels[o01] as f32) * w01
            + (pixels[o11] as f32) * w11,
        (pixels[o00 + 1] as f32) * w00
            + (pixels[o10 + 1] as f32) * w10
            + (pixels[o01 + 1] as f32) * w01
            + (pixels[o11 + 1] as f32) * w11,
        (pixels[o00 + 2] as f32) * w00
            + (pixels[o10 + 2] as f32) * w10
            + (pixels[o01 + 2] as f32) * w01
            + (pixels[o11 + 2] as f32) * w11,
        (pixels[o00 + 3] as f32) * w00
            + (pixels[o10 + 3] as f32) * w10
            + (pixels[o01 + 3] as f32) * w01
            + (pixels[o11 + 3] as f32) * w11,
    ]
}

fn ref_gpu_dual_kawase_blur(src: &[u8], w: u32, h: u32, phys_blur: f32) -> Vec<u8> {
    let off: f32 = (phys_blur.clamp(0.5, 96.0) * 0.25).clamp(0.5, 8.0);
    let bw: u32 = (w / 2).max(1);
    let bh: u32 = (h / 2).max(1);
    let mut down: Vec<u8> = vec![0u8; (bw as usize) * (bh as usize) * 4];
    let tx0: f32 = 1.0 / (w as f32);
    let ty0: f32 = 1.0 / (h as f32);
    let hx0: f32 = tx0 * off;
    let hy0: f32 = ty0 * off;
    for y in 0..bh {
        let v: f32 = ((y as f32) + 0.5) / (bh as f32);
        for x in 0..bw {
            let u: f32 = ((x as f32) + 0.5) / (bw as f32);
            let c0: [f32; 4] = ref_gpu_sample_bilinear_rgba(src, w, h, u, v);
            let c1: [f32; 4] = ref_gpu_sample_bilinear_rgba(
                src,
                w,
                h,
                (u - hx0).clamp(0.0, 1.0),
                (v - hy0).clamp(0.0, 1.0),
            );
            let c2: [f32; 4] = ref_gpu_sample_bilinear_rgba(
                src,
                w,
                h,
                (u + hx0).clamp(0.0, 1.0),
                (v + hy0).clamp(0.0, 1.0),
            );
            let c3: [f32; 4] = ref_gpu_sample_bilinear_rgba(
                src,
                w,
                h,
                (u + hx0).clamp(0.0, 1.0),
                (v - hy0).clamp(0.0, 1.0),
            );
            let c4: [f32; 4] = ref_gpu_sample_bilinear_rgba(
                src,
                w,
                h,
                (u - hx0).clamp(0.0, 1.0),
                (v + hy0).clamp(0.0, 1.0),
            );
            let dst_off: usize = ((y * bw + x) as usize) * 4;
            for ch in 0..4usize {
                down[dst_off + ch] = ((c0[ch] * 4.0 + c1[ch] + c2[ch] + c3[ch] + c4[ch]) * 0.125
                    + 0.5)
                    .clamp(0.0, 255.0) as u8;
            }
        }
    }
    let mut up: Vec<u8> = vec![0u8; (bw as usize) * (bh as usize) * 4];
    let tx1: f32 = 1.0 / (bw as f32);
    let ty1: f32 = 1.0 / (bh as f32);
    let hx1: f32 = tx1 * off;
    let hy1: f32 = ty1 * off;
    for y in 0..bh {
        let v: f32 = ((y as f32) + 0.5) / (bh as f32);
        for x in 0..bw {
            let u: f32 = ((x as f32) + 0.5) / (bw as f32);
            let s0: [f32; 4] =
                ref_gpu_sample_bilinear_rgba(&down, bw, bh, (u - hx1 * 2.0).clamp(0.0, 1.0), v);
            let s1: [f32; 4] = ref_gpu_sample_bilinear_rgba(
                &down,
                bw,
                bh,
                (u - hx1).clamp(0.0, 1.0),
                (v + hy1).clamp(0.0, 1.0),
            );
            let s2: [f32; 4] =
                ref_gpu_sample_bilinear_rgba(&down, bw, bh, u, (v + hy1 * 2.0).clamp(0.0, 1.0));
            let s3: [f32; 4] = ref_gpu_sample_bilinear_rgba(
                &down,
                bw,
                bh,
                (u + hx1).clamp(0.0, 1.0),
                (v + hy1).clamp(0.0, 1.0),
            );
            let s4: [f32; 4] =
                ref_gpu_sample_bilinear_rgba(&down, bw, bh, (u + hx1 * 2.0).clamp(0.0, 1.0), v);
            let s5: [f32; 4] = ref_gpu_sample_bilinear_rgba(
                &down,
                bw,
                bh,
                (u + hx1).clamp(0.0, 1.0),
                (v - hy1).clamp(0.0, 1.0),
            );
            let s6: [f32; 4] =
                ref_gpu_sample_bilinear_rgba(&down, bw, bh, u, (v - hy1 * 2.0).clamp(0.0, 1.0));
            let s7: [f32; 4] = ref_gpu_sample_bilinear_rgba(
                &down,
                bw,
                bh,
                (u - hx1).clamp(0.0, 1.0),
                (v - hy1).clamp(0.0, 1.0),
            );
            let dst_off: usize = ((y * bw + x) as usize) * 4;
            for ch in 0..4usize {
                let sum: f32 = s0[ch]
                    + s1[ch] * 2.0
                    + s2[ch]
                    + s3[ch] * 2.0
                    + s4[ch]
                    + s5[ch] * 2.0
                    + s6[ch]
                    + s7[ch] * 2.0;
                up[dst_off + ch] = (sum * (1.0 / 12.0) + 0.5).clamp(0.0, 255.0) as u8;
            }
        }
    }
    let mut out: Vec<u8> = vec![0u8; (w as usize) * (h as usize) * 4];
    for y in 0..h {
        let v: f32 = ((y as f32) + 0.5) / (h as f32);
        for x in 0..w {
            let u: f32 = ((x as f32) + 0.5) / (w as f32);
            let sample: [f32; 4] = ref_gpu_sample_bilinear_rgba(&up, bw, bh, u, v);
            let dst_off: usize = ((y * w + x) as usize) * 4;
            for ch in 0..4usize {
                out[dst_off + ch] = (sample[ch] + 0.5).clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

#[test]
fn golden_pixel_parity_software_vs_reference_gpu_option_s_across_scales() {
    let scales: [f32; 4] = [1.0, 1.5, 2.0, 3.0];
    let solid_img_bytes: Vec<u8> = vec![
        42, 180, 230, 255, 42, 180, 230, 255, 42, 180, 230, 255, 42, 180, 230, 255,
    ];
    let solid_img: ImageBuffer = ImageBuffer::new(2, 2, solid_img_bytes);
    for scale in scales {
        let vp: Size = Size::new(160.0, 120.0);
        let phys_w: u32 = (vp.get_width() * scale).round() as u32;
        let phys_h: u32 = (vp.get_height() * scale).round() as u32;
        let clear_col: Color = Color::rgb(0, 0, 0);
        let mut dl: DisplayList = DisplayList::default();
        dl.reset(vp, scale);
        dl.push(DrawCommand::Clear(clear_col));
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(4.0, 4.0, 32.0, 24.0),
            color: Color::rgba(255, 255, 255, 128),
            radius: CornerRadius::default(),
            border: Border::default(),
        });
        dl.push(DrawCommand::LinearGradientRect {
            rect: Rect::new(40.0, 4.0, 36.0, 24.0),
            gradient: LinearGradient::new(0.0, Color::rgb(255, 0, 0), Color::rgb(0, 255, 0)),
            radius: CornerRadius::default(),
        });
        dl.push(DrawCommand::LinearGradientRect {
            rect: Rect::new(80.0, 4.0, 36.0, 24.0),
            gradient: LinearGradient::new(45.0, Color::rgb(20, 40, 220), Color::rgb(240, 180, 30)),
            radius: CornerRadius::default(),
        });
        dl.push(DrawCommand::LinearGradientRect {
            rect: Rect::new(120.0, 4.0, 36.0, 24.0),
            gradient: LinearGradient::new(90.0, Color::rgb(255, 0, 0), Color::rgb(0, 255, 0)),
            radius: CornerRadius::default(),
        });
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(4.0, 34.0, 44.0, 28.0),
            color: Color::rgba(30, 120, 240, 192),
            radius: CornerRadius::all(6.0),
            border: Border::new(2.0, Color::rgb(250, 210, 40)),
        });
        dl.push(DrawCommand::PushClip(Rect::new(54.0, 34.0, 44.0, 28.0)));
        dl.push(DrawCommand::PushRoundedClip {
            rect: Rect::new(58.0, 38.0, 36.0, 20.0),
            radius: CornerRadius::all(4.0),
        });
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(54.0, 34.0, 44.0, 28.0),
            color: Color::rgba(220, 60, 120, 160),
            radius: CornerRadius::default(),
            border: Border::default(),
        });
        dl.push(DrawCommand::PopClip);
        dl.push(DrawCommand::PopClip);
        dl.push(DrawCommand::Circle {
            center: Point::new(124.0, 48.0),
            radius: 12.0,
            color: Color::rgba(80, 220, 140, 200),
        });
        dl.push(DrawCommand::Image {
            rect: Rect::new(4.0, 72.0, 32.0, 24.0),
            buffer: solid_img.clone(),
            radius: CornerRadius::default(),
            opacity: 1.0,
        });
        let mut sw: SoftwareRenderer =
            SoftwareRenderer::with_config(phys_w, phys_h, RenderConfig::software());
        let _: (usize, usize) =
            sw.render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)));
        let sw_px: &[u8] = sw.get_framebuffer().get_pixels().as_slice();
        let mut hw_cfg: RenderConfig = RenderConfig::hardware();
        let _: &mut RenderConfig = hw_cfg.set_direct_gpu_present(true);
        let mut hw: HardwareRenderer = HardwareRenderer::with_backend_and_font(
            GraphicsBackend::Metal,
            phys_w,
            phys_h,
            hw_cfg,
            false,
            NativeSystemFont::deterministic(),
        );
        let _: (usize, usize) = hw
            .render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)))
            .expect("hardware render");
        let gpu_px: Vec<u8> = ref_gpu_eval_batches(
            phys_w,
            phys_h,
            clear_col,
            hw.active_batches_slice(),
            hw.get_gpu_image_atlas(),
        );
        let sample_points: [(f32, f32); 8] = [
            (20.0, 16.0),
            (58.0, 16.0),
            (98.0, 16.0),
            (138.0, 16.0),
            (26.0, 48.0),
            (76.0, 48.0),
            (124.0, 48.0),
            (20.0, 84.0),
        ];
        for (lx, ly) in sample_points {
            let px: u32 = ((lx * scale).floor() as u32).min(phys_w - 1);
            let py: u32 = ((ly * scale).floor() as u32).min(phys_h - 1);
            let off: usize = ((py * phys_w + px) as usize) * 4;
            for ch in 0..3usize {
                let diff: u8 = sw_px[off + ch].abs_diff(gpu_px[off + ch]);
                assert!(diff <= 1);
            }
        }
        let overlay_x: u32 = ((20.0 * scale).floor() as u32).min(phys_w - 1);
        let overlay_y: u32 = ((16.0 * scale).floor() as u32).min(phys_h - 1);
        let overlay_off: usize = ((overlay_y * phys_w + overlay_x) as usize) * 4;
        assert!(sw_px[overlay_off].abs_diff(128) <= 1);
        assert!(gpu_px[overlay_off].abs_diff(128) <= 1);
        let grad90_x: u32 = ((138.0 * scale).floor() as u32).min(phys_w - 1);
        let grad90_y: u32 = ((16.0 * scale).floor() as u32).min(phys_h - 1);
        let grad90_off: usize = ((grad90_y * phys_w + grad90_x) as usize) * 4;
        assert!(sw_px[grad90_off].abs_diff(128) <= 5);
        assert!(sw_px[grad90_off + 1].abs_diff(128) <= 5);
        assert!(sw_px[grad90_off].abs_diff(gpu_px[grad90_off]) <= 1);
        assert!(sw_px[grad90_off + 1].abs_diff(gpu_px[grad90_off + 1]) <= 1);
    }
}

#[test]
fn golden_pixel_parity_backdrop_blur_software_vs_gpu_dual_kawase() {
    let w: u32 = 96;
    let h: u32 = 96;
    let radii: [f32; 4] = [8.0, 16.0, 32.0, 96.0];
    for blur_r in radii {
        let mut base_dl: DisplayList = DisplayList::default();
        base_dl.reset(Size::new(w as f32, h as f32), 1.0);
        base_dl.push(DrawCommand::Clear(Color::rgb(140, 140, 140)));
        base_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(0.0, 0.0, 48.0, 48.0),
            color: Color::rgb(200, 120, 90),
            radius: CornerRadius::default(),
            border: Border::default(),
        });
        base_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(0.0, 48.0, 48.0, 48.0),
            color: Color::rgb(80, 170, 210),
            radius: CornerRadius::default(),
            border: Border::default(),
        });
        let mut sw_base: SoftwareRenderer =
            SoftwareRenderer::with_config(w, h, RenderConfig::software());
        let _: (usize, usize) = sw_base.render(&base_dl, DamageRegion::full());
        let base_pixels: Vec<u8> = sw_base.get_framebuffer().get_pixels().clone();
        let gpu_blur: Vec<u8> = ref_gpu_dual_kawase_blur(&base_pixels, w, h, blur_r);
        let mut blur_dl: DisplayList = base_dl;
        blur_dl.push(DrawCommand::BackdropBlur {
            rect: Rect::new(0.0, 0.0, w as f32, h as f32),
            radius: CornerRadius::default(),
            blur_radius: blur_r,
        });
        let mut sw_blur: SoftwareRenderer =
            SoftwareRenderer::with_config(w, h, RenderConfig::software());
        let _: (usize, usize) = sw_blur.render(&blur_dl, DamageRegion::full());
        let sw_pixels: &[u8] = sw_blur.get_framebuffer().get_pixels().as_slice();
        let mut total_abs_diff: u64 = 0;
        let mut sample_count: u64 = 0;
        for y in 16..80u32 {
            for x in 16..80u32 {
                let off: usize = ((y * w + x) as usize) * 4;
                for ch in 0..3usize {
                    total_abs_diff += sw_pixels[off + ch].abs_diff(gpu_blur[off + ch]) as u64;
                    sample_count += 1;
                }
            }
        }
        let mean_diff: f64 = (total_abs_diff as f64) / (sample_count as f64);
        assert!(mean_diff <= 4.0);
    }
}

#[test]
fn golden_pixel_parity_direct_gpu_resident_r8_atlas_and_cached_image_reuse() {
    let img_pixels: Vec<u8> = vec![
        255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255,
    ];
    let img: ImageBuffer = ImageBuffer::new(2, 2, img_pixels);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(240.0, 120.0), 2.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    let mut text_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = text_style.set_font_size(16.0).set_color(COLOR_BLACK);
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(12.0, 12.0, 200.0, 32.0),
        text: "Parity 0.73.34".to_string(),
        style: text_style,
    });
    dl.push(DrawCommand::Image {
        rect: Rect::new(12.0, 56.0, 32.0, 32.0),
        buffer: img,
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let font: NativeSystemFont = NativeSystemFont::deterministic();
    let frame1: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&dl, Some(&mut atlas), Some(&font), 0);
    assert!(!frame1.get_cpu_mirror_active());
    assert!(frame1.glyph_r8_atlas_ref().is_some());
    assert!(frame1.image_rgba8_atlas_ref().is_some());
    let rev1: u64 = atlas.get_revision();
    let frame2: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch(&dl, Some(&mut atlas), Some(&font), rev1);
    assert!(frame2.glyph_r8_atlas_ref().is_none());
    assert_eq!(frame1.get_primitives(), frame2.get_primitives());
    assert_eq!(
        frame1
            .image_rgba8_atlas_ref()
            .map(|a: &DirectGpuAtlasUpload| (a.get_width(), a.get_height())),
        frame2
            .image_rgba8_atlas_ref()
            .map(|a: &DirectGpuAtlasUpload| (a.get_width(), a.get_height()))
    );
}

#[test]
fn golden_pixel_parity_software_pre_setup_occlusion_and_hybrid_scratch_reuse() {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(200.0, 120.0), 1.0);
    dl.push(DrawCommand::Clear(Color::rgb(20, 20, 20)));
    let mut ts: TextStyle = TextStyle::default();
    let _: &mut TextStyle = ts.set_font_size(14.0).set_color(COLOR_WHITE);
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(10.0, 10.0, 120.0, 24.0),
        text: "Hidden Behind Modal".to_string(),
        style: ts,
    });
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(10.0, 40.0, 80.0, 30.0),
        color: Color::rgb(255, 0, 0),
        radius: CornerRadius::all(4.0),
        border: Border::default(),
    });
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 200.0, 120.0),
        color: Color::rgb(40, 80, 160),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    let mut sw: SoftwareRenderer =
        SoftwareRenderer::with_config(200, 120, RenderConfig::software());
    let _: (usize, usize) = sw.render(&dl, DamageRegion::full());
    assert!(sw.get_culled_occluded_commands() >= 2);
    let sw_px: &[u8] = sw.get_framebuffer().get_pixels().as_slice();
    assert_eq!(&sw_px[0..4], &[40, 80, 160, 255]);
    let mut hybrid: HybridRenderer =
        HybridRenderer::with_backend(GraphicsBackend::Metal, 200, 120, RenderConfig::hybrid());
    let (b1, p1): (usize, usize) = hybrid
        .render(&dl, DamageRegion::full())
        .expect("hybrid frame 1");
    let (b2, p2): (usize, usize) = hybrid
        .render(&dl, DamageRegion::full())
        .expect("hybrid frame 2");
    assert!(b1 >= 1 && p1 >= 1);
    assert_eq!(b1, b2);
    assert_eq!(p1, p2);
}

#[test]
fn golden_shader_and_host_surface_option_s_parity_structural_gate() {
    let shaders_rs: &str = include_str!("../../src/render/hardware/const.rs");
    let macos_const: &str = include_str!("../../src/platform/macos/const.rs");
    let macos_fn: &str = include_str!("../../src/platform/macos/fn.rs");
    let gpu_fn: &str = include_str!("../../src/render/gpu/fn.rs");
    let web_const: &str = include_str!("../../src/platform/web/const.rs");
    let web_fn: &str = include_str!("../../src/platform/web/fn.rs");
    let ios_m: &str = include_str!("../../../cli/src/builder/apple/ios_main.m.tmpl");
    let watch_swift: &str = include_str!("../../../cli/src/builder/apple/watchos_app.swift.tmpl");
    let android_host: &str = include_str!("../../../cli/src/builder/android/host_lib.rs.tmpl");
    let harmony_cpp: &str =
        include_str!("../../../cli/src/builder/ecosystem/harmony_napi_init.cpp.tmpl");
    assert!(!shaders_rs.contains("in.color.rgb * in.color.rgb"));
    assert!(!shaders_rs.contains("v_color.rgb * v_color.rgb"));
    assert!(!shaders_rs.contains("input.color.rgb * input.color.rgb"));
    assert!(shaders_rs.contains("euv_texel_coord"));
    assert!(shaders_rs.contains("in.position.xy / in.vp_size"));
    assert!(shaders_rs.contains("ign_dither(frag_top)"));
    assert!(!shaders_rs.contains("ign_dither(gl_FragCoord.xy)"));
    assert!(macos_const.contains("setColorspace:"));
    assert!(macos_fn.contains("OBJC_SEL_SET_COLORSPACE"));
    assert!(gpu_fn.contains("OBJC_SEL_SET_COLORSPACE"));
    assert!(ios_m.contains("kCGColorSpaceSRGB"));
    assert!(ios_m.contains("ml.colorspace"));
    assert!(watch_swift.contains("CGColorSpace.sRGB"));
    assert!(watch_swift.contains("CGImageAlphaInfo.last"));
    assert!(!watch_swift.contains("CGImageAlphaInfo.premultipliedLast"));
    assert!(web_const.contains("colorSpace"));
    assert!(web_const.contains("drawingBufferColorSpace"));
    assert!(web_fn.contains("WEB_COLOR_SPACE_SRGB"));
    assert!(android_host.contains("RasterizedGlyph::decode_android_bridge_bytes"));
    assert!(harmony_cpp.contains("runDualKawaseBlurLocked"));
    assert!(harmony_cpp.contains("blur_fbo_a"));
    assert!(harmony_cpp.contains("blur_fbo_b"));
    assert!(harmony_cpp.contains("g_egl.blur_tex_b"));
}

#[test]
fn direct_gpu_compiler_tiny_image_cache_glyph_sync_and_hybrid_partition_paths() {
    let tiny_img: ImageBuffer = ImageBuffer::new(1, 1, vec![255_u8, 128, 64, 255]);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(64.0, 64.0), 1.0);
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 64.0, 64.0),
        color: Color::rgb(20, 30, 40),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    dl.push(DrawCommand::Image {
        rect: Rect::new(4.0, 4.0, 16.0, 16.0),
        buffer: tiny_img,
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(8.0, 8.0, 24.0, 24.0),
        radius: CornerRadius::all(4.0),
        blur_radius: 6.0,
    });
    let part: HybridCommandPartition = HybridRenderer::partition_commands(&dl);
    assert!(part.get_gpu_native_count() >= 2);
    assert_eq!(part.get_cpu_effect_regions().len(), 1);
    let mut empty_hybrid: HybridRenderer =
        HybridRenderer::with_backend(GraphicsBackend::Metal, 64, 64, RenderConfig::hybrid());
    let (empty_batches, empty_pixels): (usize, usize) = empty_hybrid
        .render(&DisplayList::default(), DamageRegion::full())
        .expect("empty hybrid render");
    assert_eq!(empty_batches, 1);
    assert_eq!(empty_pixels, 1);
    let dl_for_t1: DisplayList = dl.clone();
    let t1_ok: bool = thread::spawn(move || {
        let mut empty_atlas: GlyphAtlas = GlyphAtlas::default();
        let cold: DirectGpuFrameBatch =
            compile_display_list_direct_gpu_batch(&dl_for_t1, Some(&mut empty_atlas), None, 0);
        let warm: DirectGpuFrameBatch =
            compile_display_list_direct_gpu_batch(&dl_for_t1, Some(&mut empty_atlas), None, 0);
        cold.get_primitives().len() == warm.get_primitives().len()
            && !cold.get_primitives().is_empty()
            && warm.image_rgba8_atlas_ref().is_some()
    })
    .join()
    .expect("t1 join");
    assert!(t1_ok);
    let dl_for_t2: DisplayList = dl;
    let t2_ok: bool = thread::spawn(move || {
        let mut populated_atlas: GlyphAtlas = GlyphAtlas::default();
        let _: &RasterizedGlyph = populated_atlas.get_or_rasterize(GlyphKey::new('A', 160, false));
        let rev: u64 = populated_atlas.get_revision();
        let batch: DirectGpuFrameBatch =
            compile_display_list_direct_gpu_batch(&dl_for_t2, Some(&mut populated_atlas), None, 0);
        rev > 0 && batch.glyph_r8_atlas_ref().is_some()
    })
    .join()
    .expect("t2 join");
    assert!(t2_ok);
}

#[test]
fn software_renderer_backdrop_blur_and_tab_text_alignment_paths() {
    let mut dl: DisplayList = DisplayList::default();
    dl.push(DrawCommand::Clear(Color::rgb(24, 36, 48)));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 120.0, 120.0),
        color: Color::rgb(90, 140, 200),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(10.0, 10.0, 80.0, 80.0),
        radius: CornerRadius::all(6.0),
        blur_radius: 6.0,
    });
    let left_style: TextStyle = TextStyle::default();
    let mut center_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = center_style.set_align(TextAlign::Center);
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 16.0, 104.0, 24.0),
        text: "a\tb".to_string(),
        style: left_style,
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 52.0, 104.0, 24.0),
        text: "x\ty".to_string(),
        style: center_style,
    });
    let mut sw: SoftwareRenderer =
        SoftwareRenderer::with_config(120, 120, RenderConfig::software());
    let (tiles, pixels): (usize, usize) = sw.render(&dl, DamageRegion::full());
    assert!(tiles >= 1 && pixels >= 1);
}

#[test]
fn layout_hit_test_portal_ordering_z_sorted_children_and_scene_dispose_guards() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.set_style(
        root,
        Style::default()
            .width(Length::Number(300.0))
            .height(Length::Number(300.0)),
    );
    let mut z_children: Vec<NodeId> = Vec::new();
    for z_val in [1_i32, 2, 3] {
        let mut st: Style = Style::default()
            .width(Length::Number(80.0))
            .height(Length::Number(80.0))
            .background(Color::rgb(50, 60, 70));
        let _: &mut LayoutStyle = st
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(10.0))
            .set_top(Some(10.0))
            .set_z_index(z_val);
        let child: NodeId = tree.create_view(st);
        tree.append_child(root, child);
        z_children.push(child);
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let vp: Size = Size::new(300.0, 300.0);
    let _: LayoutStats = engine.compute(&mut tree, vp);
    let mut visited: usize = 0;
    let hit_z: Option<NodeId> =
        hit_test_with_cache(&tree, Point::new(40.0, 40.0), None, &mut visited);
    assert_eq!(hit_z, Some(z_children[2]));
    let mut p_high_st: Style = Style::default()
        .width(Length::Number(80.0))
        .height(Length::Number(80.0))
        .background(Color::rgb(10, 20, 30));
    let _: &mut LayoutStyle = p_high_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(120.0))
        .set_top(Some(20.0))
        .set_z_index(20);
    let p_high: NodeId = tree.create_node(NodeKind::Portal, p_high_st);
    let mut p_low_st: Style = Style::default()
        .width(Length::Number(80.0))
        .height(Length::Number(80.0))
        .background(Color::rgb(40, 50, 60));
    let _: &mut LayoutStyle = p_low_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(120.0))
        .set_top(Some(20.0))
        .set_z_index(10);
    let p_low: NodeId = tree.create_node(NodeKind::Portal, p_low_st);
    tree.append_children(root, &[p_high, p_low]);
    let _: LayoutStats = engine.compute(&mut tree, vp);
    assert_eq!(
        hit_test_with_cache(&tree, Point::new(150.0, 50.0), None, &mut visited),
        Some(p_high)
    );
    let mut p_eq_st: Style = Style::default()
        .width(Length::Number(80.0))
        .height(Length::Number(80.0))
        .background(Color::rgb(70, 80, 90));
    let _: &mut LayoutStyle = p_eq_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(120.0))
        .set_top(Some(20.0))
        .set_z_index(20);
    tree.set_style(p_low, p_eq_st);
    let _: LayoutStats = engine.compute(&mut tree, vp);
    assert_eq!(
        hit_test_with_cache(&tree, Point::new(150.0, 50.0), None, &mut visited),
        Some(p_low)
    );
    let mut p_mid_st: Style = Style::default()
        .width(Length::Number(80.0))
        .height(Length::Number(80.0))
        .background(Color::rgb(100, 110, 120));
    let _: &mut LayoutStyle = p_mid_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(120.0))
        .set_top(Some(20.0))
        .set_z_index(30);
    let p_mid: NodeId = tree.create_node(NodeKind::Portal, p_mid_st);
    tree.append_child(root, p_mid);
    let _: LayoutStats = engine.compute(&mut tree, vp);
    assert_eq!(
        hit_test_with_cache(&tree, Point::new(150.0, 50.0), None, &mut visited),
        Some(p_mid)
    );
    let mut scopes: Vec<Scope> = Vec::new();
    let mut observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = Vec::new();
    tree.dispose_subtree_collect_into(root, &mut scopes, &mut observers);
    assert!(scopes.is_empty());
    assert!(observers.is_empty());
    let mut big_children: Vec<NodeId> = Vec::with_capacity(40);
    for _ in 0..40_usize {
        big_children.push(tree.create_view(Style::default()));
    }
    let container: NodeId = tree.create_view(Style::default());
    tree.append_child(root, container);
    tree.replace_children(container, big_children.clone());
    tree.replace_children(container, big_children[..20].to_vec());
    assert_eq!(tree.children_vec(container).len(), 20);
}

#[test]
fn reactive_large_effect_batch_sort_and_edge_index_tombstone_rehash_paths() {
    let ok: bool = thread::spawn(|| {
        reset_reactive_runtime();
        let mut edge_map: ReactiveEdgeIndex = ReactiveEdgeIndex::default();
        assert_eq!(edge_map.insert(7, 10), None);
        assert_eq!(edge_map.insert(7, 20), Some(10));
        assert_eq!(edge_map.remove(&999), None);
        for round in 0..12_u64 {
            let k: u64 = 100 + round;
            assert_eq!(edge_map.insert(k, round as u32), None);
            assert_eq!(edge_map.remove(&k), Some(round as u32));
        }
        assert_eq!(edge_map.get(&7).copied(), Some(20));
        let sig_a: Signal<u32> = Signal::new(0);
        let sig_b: Signal<u32> = Signal::new(0);
        let memo_b: Memo<u32> = Memo::new(move || sig_b.get() + 1);
        let hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
        let mut effects: Vec<Effect> = Vec::with_capacity(30);
        for idx in 0..30_usize {
            let hits_cb: Rc<Cell<usize>> = Rc::clone(&hits);
            let eff: Effect = Effect::new(move || {
                let val: u32 = if idx.is_multiple_of(5) {
                    memo_b.get() + sig_a.get()
                } else {
                    sig_a.get()
                };
                if val > 0 {
                    hits_cb.set(hits_cb.get() + 1);
                }
            });
            effects.push(eff);
        }
        hits.set(0);
        batch(|| {
            let _: bool = sig_a.set(5);
            let _: bool = sig_b.set(3);
        });
        let count: usize = hits.get();
        drop(effects);
        reset_reactive_runtime();
        count == 30
    })
    .join()
    .expect("reactive thread join");
    assert!(ok);
}

#[test]
fn round7_radial_conic_gradients_dashed_lines_and_lut_rasterization() {
    let default_radial: RadialGradient = RadialGradient::default();
    assert_eq!(default_radial.get_radius(), 0.5);
    let default_conic: ConicGradient = ConicGradient::default();
    assert_eq!(default_conic.get_center_x(), 0.5);
    let default_dash: StrokeDash = StrokeDash::default();
    assert!(default_dash.is_valid());
    let lut: GradientColorLut =
        GradientColorLut::from_two_stops(Color::rgba(255, 0, 0, 255), Color::rgba(0, 0, 255, 255));
    assert!(lut.is_fully_opaque());
    assert_eq!(lut.sample(0.0).get_red(), 255);
    assert_eq!(lut.sample(1.0).get_blue(), 255);
    let mid_dither: Color = lut.sample_dithered(0.5, 3, 2);
    assert!(mid_dither.get_red() > 100 && mid_dither.get_blue() > 100);
    let trans_lut: GradientColorLut =
        GradientColorLut::from_two_stops(Color::rgba(255, 0, 0, 128), Color::rgba(0, 255, 0, 255));
    assert!(!trans_lut.is_fully_opaque());
    let mut segs: Vec<(Point, Point)> = Vec::new();
    let count: usize = StrokeDash::new(10.0, 5.0, 2.0).emit_segments(
        Point::new(0.0, 0.0),
        Point::new(50.0, 0.0),
        |a: Point, b: Point| segs.push((a, b)),
    );
    assert!(count >= 3 && segs.len() == count);
    let zero_len: usize = default_dash.emit_segments(
        Point::new(5.0, 5.0),
        Point::new(5.0, 5.0),
        |_a: Point, _b: Point| {},
    );
    assert_eq!(zero_len, 0);
    let solid_fallback: usize = StrokeDash::new(-1.0, 4.0, 0.0).emit_segments(
        Point::new(0.0, 0.0),
        Point::new(20.0, 0.0),
        |_a: Point, _b: Point| {},
    );
    assert_eq!(solid_fallback, 1);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(160.0, 120.0), 1.0);
    dl.push(DrawCommand::Clear(Color::rgba(16, 18, 24, 255)));
    dl.push(DrawCommand::RadialGradientRect {
        rect: Rect::new(8.0, 8.0, 64.0, 64.0),
        gradient: RadialGradient::new(
            0.5,
            0.5,
            0.5,
            Color::rgba(255, 220, 40, 255),
            Color::rgba(20, 40, 220, 255),
        ),
        radius: CornerRadius::all(10.0),
    });
    dl.push(DrawCommand::ConicGradientRect {
        rect: Rect::new(84.0, 8.0, 64.0, 64.0),
        gradient: ConicGradient::new(
            0.5,
            0.5,
            45.0,
            Color::rgba(255, 40, 80, 255),
            Color::rgba(40, 220, 160, 255),
        ),
        radius: CornerRadius::all(8.0),
    });
    dl.push(DrawCommand::RadialGradientRect {
        rect: Rect::new(12.0, 78.0, 48.0, 32.0),
        gradient: RadialGradient::new(
            0.5,
            0.5,
            0.5,
            Color::rgba(255, 255, 255, 140),
            Color::rgba(0, 0, 0, 60),
        ),
        radius: CornerRadius::all(6.0),
    });
    dl.push(DrawCommand::ConicGradientRect {
        rect: Rect::new(88.0, 78.0, 48.0, 32.0),
        gradient: ConicGradient::new(
            0.5,
            0.5,
            0.0,
            Color::rgba(255, 255, 255, 160),
            Color::rgba(20, 40, 80, 90),
        ),
        radius: CornerRadius::all(6.0),
    });
    dl.push(DrawCommand::DashedLine {
        from: Point::new(8.0, 114.0),
        to: Point::new(152.0, 114.0),
        color: Color::rgba(250, 250, 250, 255),
        width: 3.0,
        dash: StrokeDash::new(10.0, 6.0, 0.0),
    });
    dl.push(DrawCommand::DashedLine {
        from: Point::new(8.0, 118.0),
        to: Point::new(40.0, 118.0),
        color: Color::rgba(255, 0, 0, 0),
        width: 2.0,
        dash: StrokeDash::default(),
    });
    let mut sw: SoftwareRenderer = SoftwareRenderer::default();
    let (_, shaded): (usize, usize) = sw.render(&dl, DamageRegion::full());
    assert!(shaded > 4_000);
    let fb: &[u8] = sw.framebuffer_opt().unwrap().get_pixels();
    let center_idx: usize = (40 * 160 + 40) * 4;
    let edge_idx: usize = (12 * 160 + 12) * 4;
    assert!(fb[center_idx] > fb[edge_idx]);
    assert!(fb[edge_idx + 2] > fb[center_idx + 2]);
    let mut hw: HardwareRenderer = HardwareRenderer::default();
    let (hw_batches, _): (usize, usize) = hw.render(&dl, DamageRegion::full()).unwrap();
    assert!(hw.get_has_unsupported_effect());
    assert!(hw_batches >= 1);
    let mut hybrid: HybridRenderer = HybridRenderer::default();
    let (hybrid_batches, hybrid_pixels): (usize, usize) =
        hybrid.render(&dl, DamageRegion::full()).unwrap();
    assert!(hybrid_batches >= 1 && hybrid_pixels > 0);
    let mut scratch: DirectGpuCompilerScratch = DirectGpuCompilerScratch::default();
    let gpu_batch: DirectGpuFrameBatch =
        compile_display_list_direct_gpu_batch_with_scratch(&dl, None, None, 0, &mut scratch);
    assert!(gpu_batch.get_primitives().len() >= 6);
    let mut att_dl: DisplayList = dl.clone();
    let cmd_len: usize = att_dl.len();
    att_dl.attenuate_range_opacity(0, cmd_len, 0.5);
    assert_ne!(att_dl.fast_digest(), dl.fast_digest());
    let mut canvas_dl: DisplayList = DisplayList::default();
    canvas_dl.reset(Size::new(100.0, 100.0), 1.0);
    {
        let mut gctx: GameRenderContext<'_> =
            GameRenderContext::new(Rect::new(0.0, 0.0, 100.0, 100.0), &mut canvas_dl);
        gctx.draw_radial_gradient_rect(
            Rect::new(4.0, 4.0, 30.0, 30.0),
            RadialGradient::default(),
            CornerRadius::all(4.0),
        );
        gctx.draw_conic_gradient_rect(
            Rect::new(40.0, 4.0, 30.0, 30.0),
            ConicGradient::default(),
            CornerRadius::all(4.0),
        );
        gctx.draw_dashed_line(
            Point::new(4.0, 50.0),
            Point::new(90.0, 50.0),
            2.0,
            COLOR_WHITE,
            StrokeDash::default(),
        );
    }
    assert_eq!(canvas_dl.len(), 3);
    let mut tree: SceneTree = SceneTree::default();
    let root_id: NodeId = tree.get_root();
    let mut root_st: Style = Style::default();
    let _: &mut LayoutStyle = root_st
        .get_mut_layout()
        .set_width(Length::Number(160.0))
        .set_height(Length::Number(160.0))
        .set_flex_direction(FlexDirection::Column);
    tree.set_style(root_id, root_st);
    let mut dash_st: Style = Style::default();
    let _: &mut LayoutStyle = dash_st
        .get_mut_layout()
        .set_width(Length::Number(120.0))
        .set_height(Length::Number(120.0));
    let grad_painter: CanvasDrawCallback =
        Rc::new(RefCell::new(|bounds: Rect, draw_list: &mut DisplayList| {
            draw_list.push(DrawCommand::RadialGradientRect {
                rect: Rect::new(bounds.get_x(), bounds.get_y(), 40.0, 40.0),
                gradient: RadialGradient::default(),
                radius: CornerRadius::all(4.0),
            });
            draw_list.push(DrawCommand::ConicGradientRect {
                rect: Rect::new(bounds.get_x() + 44.0, bounds.get_y(), 40.0, 40.0),
                gradient: ConicGradient::default(),
                radius: CornerRadius::all(4.0),
            });
            draw_list.push(DrawCommand::DashedLine {
                from: Point::new(bounds.get_x(), bounds.get_y() + 60.0),
                to: Point::new(bounds.right(), bounds.get_y() + 60.0),
                color: COLOR_WHITE,
                width: 2.0,
                dash: StrokeDash::default(),
            });
        }));
    let grad_node: NodeId = tree.create_canvas(dash_st, grad_painter);
    tree.append_child(root_id, grad_node);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let mut cache: PaintFragmentCache = PaintFragmentCache::default();
    let mut cache_dl: DisplayList = DisplayList::default();
    let vp: Size = Size::new(160.0, 160.0);
    let _: LayoutStats = layout_engine.compute(&mut tree, vp);
    PaintPass::build_retained(&tree, vp, 1.0, COLOR_BLACK, true, &mut cache_dl, &mut cache);
    let first_len: usize = cache_dl.len();
    assert!(first_len >= 4);
    PaintPass::build_retained(
        &tree,
        vp,
        1.0,
        COLOR_BLACK,
        false,
        &mut cache_dl,
        &mut cache,
    );
    assert_eq!(cache_dl.len(), first_len);
    if let Some(root_n) = tree.get_node_mut(root_id) {
        let _: &mut LayoutStyle = root_n
            .get_mut_style()
            .get_mut_layout()
            .set_padding(Edges::new(6.0, 0.0, 0.0, 8.0));
    }
    tree.mark_dirty(root_id, DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT);
    let _: LayoutStats = layout_engine.compute(&mut tree, vp);
    PaintPass::build_retained(
        &tree,
        vp,
        1.0,
        COLOR_BLACK,
        false,
        &mut cache_dl,
        &mut cache,
    );
    assert_eq!(cache_dl.len(), first_len);
}

#[test]
fn app_launch_bg_native_action_syncs_and_deduplicates_light_and_dark_surfaces() {
    static CAPTURED: OnceLock<Mutex<Vec<(String, String, String)>>> = OnceLock::new();
    fn capture_launch_bg(kind: &str, arg1: &str, arg2: &str) -> bool {
        if let Ok(mut guard) = CAPTURED.get_or_init(|| Mutex::new(Vec::new())).lock() {
            guard.push((kind.to_string(), arg1.to_string(), arg2.to_string()));
        }
        true
    }
    reset_reactive_runtime();
    if let Ok(mut guard) = CAPTURED.get_or_init(|| Mutex::new(Vec::new())).lock() {
        guard.clear();
    }
    register_native_action_bridge(capture_launch_bg);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(240, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let mut app: App = App::with_platform(cfg, Box::new(HeadlessPlatform::default())).unwrap();
    let bg_sig: Signal<Color> = Signal::new(COLOR_WHITE);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(240.0))
                .height(Length::Number(240.0))
                .background(bg_sig.get_untracked()),
        );
        let root_scene: SceneHandle = ctx.get_scene().clone();
        let _: Effect = Effect::new(move || {
            let next_c: Color = bg_sig.get();
            root_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(root) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_c));
                        tree.mark_dirty(root, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    let _: bool = bg_sig.set(Color::rgb(9, 9, 11));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = bg_sig.set(Color::rgba(20, 30, 40, 128));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = bg_sig.set(Color::rgba(0, 0, 0, 0));
    let _: FrameStats = app.step_frame().unwrap();
    EXTERNAL_NATIVE_ACTION_BRIDGE.store(null_mut(), Ordering::Release);
    let events: Vec<(String, String, String)> = CAPTURED
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .map(|g: MutexGuard<'_, Vec<(String, String, String)>>| {
            g.iter()
                .filter(|item: &&(String, String, String)| item.0 == NATIVE_ACTION_LAUNCH_BG)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        events,
        vec![
            (
                NATIVE_ACTION_LAUNCH_BG.to_string(),
                "FFFFFF".to_string(),
                "0".to_string(),
            ),
            (
                NATIVE_ACTION_LAUNCH_BG.to_string(),
                "09090B".to_string(),
                "1".to_string(),
            ),
        ]
    );
}

#[test]
fn opaque_fullscreen_portal_never_overwrites_persisted_launch_bg() {
    static CAPTURED_FS: OnceLock<Mutex<Vec<(String, String, String)>>> = OnceLock::new();
    fn capture_fs_launch_bg(kind: &str, arg1: &str, arg2: &str) -> bool {
        if let Ok(mut guard) = CAPTURED_FS.get_or_init(|| Mutex::new(Vec::new())).lock() {
            guard.push((kind.to_string(), arg1.to_string(), arg2.to_string()));
        }
        true
    }
    reset_reactive_runtime();
    if let Ok(mut guard) = CAPTURED_FS.get_or_init(|| Mutex::new(Vec::new())).lock() {
        guard.clear();
    }
    register_native_action_bridge(capture_fs_launch_bg);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let mut app: App = App::with_platform(cfg, Box::new(HeadlessPlatform::default())).unwrap();
    let open_sig: Signal<bool> = Signal::new(false);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(240.0))
                .background(COLOR_WHITE),
        );
        let mut portal_style: Style = Style::default()
            .column()
            .width(Length::Number(320.0))
            .height(Length::Number(240.0))
            .background(Color::rgb(9, 9, 11));
        let _: &mut LayoutStyle = portal_style
            .get_mut_layout()
            .set_display(Display::None)
            .set_position(Position::Fixed)
            .set_top(Some(0.0))
            .set_right(Some(0.0))
            .set_bottom(Some(0.0))
            .set_left(Some(0.0))
            .set_z_index(1200);
        let portal: NodeId = ctx.portal(portal_style);
        let root_scene: SceneHandle = ctx.get_scene().clone();
        let _: () = root_scene.with_write(
            |tree: &mut SceneTree| {
                tree.append_child(root, portal);
            },
            (),
        );
        let portal_scene: SceneHandle = ctx.get_scene().clone();
        let _: Effect = Effect::new(move || {
            let show: bool = open_sig.get();
            portal_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(portal) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if show { Display::Flex } else { Display::None });
                        tree.mark_dirty(portal, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = open_sig.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    EXTERNAL_NATIVE_ACTION_BRIDGE.store(null_mut(), Ordering::Release);
    let events: Vec<(String, String, String)> = CAPTURED_FS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .map(|g: MutexGuard<'_, Vec<(String, String, String)>>| {
            g.iter()
                .filter(|item: &&(String, String, String)| item.0 == NATIVE_ACTION_LAUNCH_BG)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        events,
        vec![(
            NATIVE_ACTION_LAUNCH_BG.to_string(),
            "FFFFFF".to_string(),
            "0".to_string(),
        )],
        "opaque dark fullscreen portal must not overwrite persisted light launch_bg"
    );
}

#[test]
fn webgl2_gles3_shaders_remove_flat_qualifiers_and_align_world_space_sky_with_metal() {
    let shaders: [(&str, &str); 6] = [
        ("GLSL_ES3_UI_VERTEX_SHADER", GLSL_ES3_UI_VERTEX_SHADER),
        ("GLSL_ES3_UI_FRAGMENT_SHADER", GLSL_ES3_UI_FRAGMENT_SHADER),
        ("GLSL_ES3_PBR_SKY_VERT_SHADER", GLSL_ES3_PBR_SKY_VERT_SHADER),
        ("GLSL_ES3_PBR_SKY_FRAG_SHADER", GLSL_ES3_PBR_SKY_FRAG_SHADER),
        (
            "GLSL_ES3_PBR_SCENE_VERT_SHADER",
            GLSL_ES3_PBR_SCENE_VERT_SHADER,
        ),
        (
            "GLSL_ES3_PBR_SCENE_FRAG_SHADER",
            GLSL_ES3_PBR_SCENE_FRAG_SHADER,
        ),
    ];
    for (name, src) in shaders {
        assert!(
            !src.contains("flat out") && !src.contains("flat in"),
            "{name} must not declare flat out/in varyings that fail Android ANGLE GLES 3.1 link"
        );
    }
    assert!(
        GLSL_ES3_PBR_SCENE_VERT_SHADER.contains("gl_VertexID + u_draw_offsets.x"),
        "GLSL ES3 PBR vertex shader must offset morph vertex index by u_draw_offsets.x"
    );
    assert!(
        GLSL_ES3_PBR_SKY_FRAG_SHADER.contains("uniform mat4 u_view_proj;")
            && GLSL_ES3_PBR_SKY_FRAG_SHADER.contains("pbr_inverse_mat4")
            && GLSL_ES3_PBR_SKY_FRAG_SHADER.contains("pbr_eval_sky_radiance")
            && !GLSL_ES3_PBR_SKY_FRAG_SHADER.contains("length(v_uv - sun_uv)"),
        "GLSL ES3 PBR sky shader must use world-space ray unprojection matching Metal"
    );
}

#[test]
fn software_renderer_distinguishes_serif_and_sans_families_in_pixels() {
    let mut sans_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = sans_style
        .set_font_size(28.0)
        .set_family(FontFamily::Sans)
        .set_color(Color::rgb(255, 255, 255));
    let mut serif_style: TextStyle = sans_style;
    let _: &mut TextStyle = serif_style.set_family(FontFamily::Serif);
    let mut dl_sans: DisplayList = DisplayList::default();
    dl_sans.reset(Size::new(160.0, 64.0), 1.0);
    dl_sans.push(DrawCommand::Clear(Color::rgb(0, 0, 0)));
    dl_sans.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 8.0, 140.0, 48.0),
        text: "HIT".to_string(),
        style: sans_style,
    });
    let mut dl_serif: DisplayList = DisplayList::default();
    dl_serif.reset(Size::new(160.0, 64.0), 1.0);
    dl_serif.push(DrawCommand::Clear(Color::rgb(0, 0, 0)));
    dl_serif.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 8.0, 140.0, 48.0),
        text: "HIT".to_string(),
        style: serif_style,
    });
    let mut sw: SoftwareRenderer = SoftwareRenderer::with_font_provider(
        160,
        64,
        RenderConfig::software(),
        NativeSystemFont::deterministic(),
    );
    let _: (usize, usize) =
        sw.render_with_physical_size(&dl_sans, DamageRegion::full(), Some((160, 64)));
    let sans_px: Vec<u8> = sw.get_framebuffer().get_pixels().to_vec();
    let _: (usize, usize) =
        sw.render_with_physical_size(&dl_serif, DamageRegion::full(), Some((160, 64)));
    let serif_px: Vec<u8> = sw.get_framebuffer().get_pixels().to_vec();
    assert_ne!(
        sans_px, serif_px,
        "SoftwareRenderer must produce distinct pixels for FontFamily::Serif vs FontFamily::Sans"
    );
}

#[test]
fn large_surface_first_frame_parallel_band_dispatch_matches_serial_bit_exact() {
    let mut warmup: SoftwareRenderer =
        SoftwareRenderer::with_config(64, 64, RenderConfig::software());
    let mut warm_dl: DisplayList = DisplayList::default();
    warm_dl.reset(Size::new(64.0, 64.0), 1.0);
    warm_dl.push(DrawCommand::Clear(Color::rgb(255, 255, 255)));
    let _: (usize, usize) = warmup.render(&warm_dl, DamageRegion::full());
    for _ in 0..500u32 {
        if SoftwareRenderer::is_band_worker_pool_ready() {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    assert!(SoftwareRenderer::is_band_worker_pool_ready());
    let width_val: u32 = 1024;
    let height_val: u32 = 512;
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(width_val as f32, height_val as f32), 1.0);
    dl.push(DrawCommand::Clear(Color::rgb(248, 250, 252)));
    for idx in 0..8u32 {
        let col: u32 = idx % 4;
        let row: u32 = idx / 4;
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                (24 + col * 248) as f32,
                (24 + row * 236) as f32,
                224.0,
                200.0,
            ),
            color: Color::rgb(
                (30 + idx * 24) as u8,
                (70 + idx * 17) as u8,
                (140 + idx * 11) as u8,
            ),
            radius: CornerRadius::all(10.0),
            border: Border::default(),
        });
    }
    let mut serial_ref: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    serial_ref.set_adaptive_parallel_threshold(Some(usize::MAX));
    let _: (usize, usize) = serial_ref.render(&dl, DamageRegion::full());
    assert_eq!(serial_ref.get_parallel_dispatches(), 0);
    let mut parallel_first: SoftwareRenderer =
        SoftwareRenderer::with_config(width_val, height_val, RenderConfig::software());
    let _: (usize, usize) = parallel_first.render(&dl, DamageRegion::full());
    assert_eq!(parallel_first.get_rendered_frames(), 1);
    if thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        > 1
    {
        assert!(parallel_first.get_parallel_dispatches() >= 1);
    }
    assert_eq!(
        parallel_first.get_framebuffer().get_pixels().as_slice(),
        serial_ref.get_framebuffer().get_pixels().as_slice()
    );
}
