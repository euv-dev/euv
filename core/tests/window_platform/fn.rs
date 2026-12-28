use super::*;

#[test]
fn all_seven_platforms_expose_accurate_capabilities_and_form_factors() {
    let targets: [PlatformKind; 7] = PlatformKind::all_targets();
    assert_eq!(targets.len(), 7);
    assert_eq!(PlatformKind::IpadOs.form_factor(), DeviceFormFactor::Tablet);
    assert_eq!(PlatformKind::Ios.form_factor(), DeviceFormFactor::Phone);
    assert_eq!(PlatformKind::MacOs.form_factor(), DeviceFormFactor::Desktop);
    let ipad_caps: PlatformCapabilities = PlatformCapabilities::for_platform(PlatformKind::IpadOs);
    assert!(ipad_caps.get_multi_window());
    assert!(ipad_caps.get_stylus());
    assert!(ipad_caps.get_hover_pointer());
    assert!(ipad_caps.get_touch());
    assert!(ipad_caps.get_safe_area_insets());
    let ios_caps: PlatformCapabilities = PlatformCapabilities::for_platform(PlatformKind::Ios);
    assert!(!ios_caps.get_multi_window());
    assert!(ios_caps.get_touch());
}

#[test]
fn pointer_click_input_typing_window_commands_and_router_work_end_to_end() {
    let clicked: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let typed: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let clicked_cb: Rc<Cell<u32>> = Rc::clone(&clicked);
    let typed_cb: Rc<RefCell<String>> = Rc::clone(&typed);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_title("euv test".to_string())
        .set_size(400, 300)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0))
                .gap(8.0),
        );
        let node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(40.0))
                .background(Color::hex(0x111827)),
        );
        ctx.on_click(node_id, move |_: &Event| {
            clicked_cb.set(clicked_cb.get() + 1);
        });
        let input: NodeId = ctx.input(
            InputNodeState::new(String::new(), "Type...".to_string(), 0, false, false, false),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(36.0)),
        );
        ctx.on_change(input, move |ui_event: &Event| {
            if let EventKind::Change(val) = ui_event.get_kind() {
                *typed_cb.borrow_mut() = val.clone();
            }
        });
        ctx.append(root, node_id);
        ctx.append(root, input);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(20.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(20.0, 20.0)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(20.0, 20.0)));
    assert_eq!(clicked.get(), 1);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(20.0, 60.0),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "Hello".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
    ));
    assert_eq!(typed.borrow().as_str(), "Hell");
    app.queue_window_command(WindowCommand::SetSize(wid, 600, 480));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((app.get_window_state().get_logical_width() - 600.0).abs() < 0.01);
    let mut router: Router = Router::default();
    router.push("/settings".to_string());
    assert_eq!(router.path(), "/settings");
    assert!(router.back());
    assert_eq!(router.path(), "/");
    assert!(router.forward());
    assert_eq!(router.path(), "/settings");
}

#[test]
fn gpu_primitive_instance_64_bytes_and_all_8_kinds() {
    assert_eq!(size_of::<GpuPrimitiveInstance>(), 64);
    assert_eq!(GPU_PRIMITIVE_INSTANCE_BYTES, 64);
    assert_eq!(size_of::<GpuLayerUniform>(), 16);
    let kinds: [PrimKind; 8] = [
        PrimKind::RoundedRect,
        PrimKind::LinearGradientRect,
        PrimKind::Shadow,
        PrimKind::GlyphAlpha8,
        PrimKind::GlyphColorRgba8,
        PrimKind::ImageTexture,
        PrimKind::VectorShape,
        PrimKind::ExternalGpuSurface,
    ];
    for (idx, kind) in kinds.iter().enumerate() {
        let sub: u16 = if *kind == PrimKind::VectorShape {
            VectorSubKind::Triangle as u16
        } else {
            idx as u16
        };
        let slot: u8 = (idx as u8) + 1;
        let layer: u8 = (idx as u8) + 10;
        let flags: u32 = GpuPrimitiveInstance::pack_kind_flags(*kind, sub, slot, layer);
        let mut inst: GpuPrimitiveInstance = GpuPrimitiveInstance::default();
        inst.set_rect([10.0, 20.0, 100.0, 40.0])
            .set_clip_rect([0.0, 0.0, 320.0, 240.0])
            .set_color_rgba(GpuPrimitiveInstance::pack_color_rgba8(Color::rgba(
                255, 128, 64, 255,
            )))
            .set_aux_color_rgba(GpuPrimitiveInstance::pack_color_rgba8(Color::rgba(
                16, 32, 48, 255,
            )))
            .set_radii_border([GpuPrimitiveInstance::pack_u16_q4(8.0); 4])
            .set_kind_flags(flags)
            .set_extra_param(GpuPrimitiveInstance::pack_f16x2(2.0, 1.5));
        assert_eq!(inst.prim_kind(), *kind);
        assert_eq!(inst.clip_or_sub_kind(), sub);
        assert_eq!(inst.texture_slot(), slot);
        assert_eq!(inst.layer_id(), layer);
    }
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(320.0, 240.0), 1.0);
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(4.0, 4.0, 40.0, 24.0),
        color: Color::hex(0x2563EB),
        radius: CornerRadius::all(6.0),
        border: Border::default(),
    });
    display_list.push(DrawCommand::LinearGradientRect {
        rect: Rect::new(50.0, 4.0, 40.0, 24.0),
        gradient: LinearGradient::new(45.0, Color::hex(0x2563EB), Color::hex(0x9333EA)),
        radius: CornerRadius::all(4.0),
    });
    display_list.push(DrawCommand::BoxShadow {
        rect: Rect::new(4.0, 40.0, 40.0, 24.0),
        radius: CornerRadius::all(4.0),
        shadow: Shadow::new(0.0, 4.0, 8.0, 0.0, Color::rgba(0, 0, 0, 120)),
    });
    display_list.push(DrawCommand::Circle {
        center: Point::new(80.0, 60.0),
        radius: 12.0,
        color: Color::hex(0x10B981),
    });
    display_list.push(DrawCommand::Line {
        from: Point::new(10.0, 90.0),
        to: Point::new(100.0, 110.0),
        color: Color::hex(0xF59E0B),
        width: 2.0,
    });
    display_list.push(DrawCommand::Triangle {
        p0: Point::new(120.0, 80.0),
        p1: Point::new(150.0, 120.0),
        p2: Point::new(100.0, 120.0),
        color: Color::hex(0xEF4444),
    });
    display_list.push(DrawCommand::BackdropBlur {
        rect: Rect::new(8.0, 130.0, 100.0, 40.0),
        radius: CornerRadius::all(8.0),
        blur_radius: 12.0,
    });
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Headless,
        320,
        240,
        RenderConfig::hardware(),
        false,
    );
    let (submitted, _): (usize, usize) = hw.render(&display_list, DamageRegion::full()).unwrap();
    assert!(submitted >= 1);
    assert_eq!(hw.get_last_cpu_rgba_upload_bytes(), 0);
    assert_eq!(hw.get_blur_passes().len(), 1);
    assert_eq!(
        hw.get_last_uploaded_primitive_bytes(),
        hw.get_last_uploaded_instances() * 64
    );
}

#[test]
fn all_four_uber_shaders_and_blur_passes_complete() {
    let required_kind_tokens: [&str; 7] = [
        "kind == 1u",
        "kind == 2u",
        "kind == 3u",
        "kind == 4u",
        "kind == 5u",
        "kind == 6u",
        "kind == 7u",
    ];
    let shaders: [&str; 4] = [
        WGSL_UI_SHADER,
        MSL_UI_SHADER,
        GLSL_ES3_UI_FRAGMENT_SHADER,
        HLSL_UI_SHADER,
    ];
    for shader in shaders.iter() {
        for token in required_kind_tokens.iter() {
            assert!(shader.contains(token));
        }
        assert!(shader.contains("clip_rect"));
    }
    assert!(WGSL_UI_SHADER.contains("scroll_offset"));
    assert!(MSL_UI_SHADER.contains("scroll_offset"));
    assert!(GLSL_ES3_UI_VERTEX_SHADER.contains("u_scroll_offset"));
    assert!(HLSL_UI_SHADER.contains("VSMain"));
    assert!(HLSL_UI_SHADER.contains("PSMain"));
    assert!(HLSL_UI_SHADER.contains("scroll_offset"));
    assert!(WGSL_BACKDROP_BLUR_SHADER.contains("fs_blur_downsample"));
    assert!(WGSL_BACKDROP_BLUR_SHADER.contains("fs_blur_upsample"));
    assert!(MSL_BACKDROP_BLUR_SHADER.contains("euv_blur_downsample"));
    assert!(MSL_BACKDROP_BLUR_SHADER.contains("euv_blur_upsample"));
    assert!(GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER.contains("u_blur_pass_mode"));
    assert!(HLSL_BACKDROP_BLUR_SHADER.contains("PSBlurDownsample"));
    assert!(HLSL_BACKDROP_BLUR_SHADER.contains("PSBlurUpsample"));
}

#[test]
fn gpu_resource_ring_fence_wrapping_and_dirty_texture_uploads() {
    assert_eq!(GpuResourceRing::next_monotonic_fence(u64::MAX), 1);
    assert!(GpuResourceRing::fence_is_completed(0, 0));
    assert!(!GpuResourceRing::fence_is_completed(1, 0));
    assert!(GpuResourceRing::fence_is_completed(u64::MAX, 1));
    assert!(!GpuResourceRing::fence_is_completed(2, u64::MAX));
    let mut ring: GpuResourceRing = GpuResourceRing::with_limits(2, 65536, 1024 * 1024);
    let r0: GpuRingAcquireResult = ring.acquire_staging(4096, GpuUploadPriority::RequiredFrame);
    let f0: u64 = match r0 {
        GpuRingAcquireResult::Acquired { fence_id, .. } => fence_id,
        _ => panic!("expected first slot"),
    };
    let r1: GpuRingAcquireResult = ring.acquire_staging(4096, GpuUploadPriority::RequiredFrame);
    assert!(matches!(r1, GpuRingAcquireResult::Acquired { .. }));
    assert_eq!(ring.in_flight_slot_count(), 2);
    assert_eq!(
        ring.acquire_staging(4096, GpuUploadPriority::OptionalPrefetch),
        GpuRingAcquireResult::DroppedPrefetchRingFull
    );
    assert_eq!(
        ring.acquire_staging(4096, GpuUploadPriority::RequiredFrame),
        GpuRingAcquireResult::DeferredFrameRingFull
    );
    let _: usize = ring.complete_fence(f0);
    let r2: GpuRingAcquireResult = ring.acquire_staging(2048, GpuUploadPriority::RequiredFrame);
    assert!(matches!(
        r2,
        GpuRingAcquireResult::Acquired { reused: true, .. }
    ));
    ring.queue_texture_dirty_rect(GpuTextureUploadRect::new(
        GpuAtlasPixelFormat::R8Unorm,
        0,
        4,
        8,
        32,
        16,
        f0,
    ));
    ring.queue_texture_dirty_rect(GpuTextureUploadRect::new(
        GpuAtlasPixelFormat::Rgba8Unorm,
        1,
        0,
        0,
        16,
        16,
        f0,
    ));
    assert_eq!(ring.get_total_texture_upload_bytes(), 32 * 16 + 16 * 16 * 4);
    let drained: Vec<GpuTextureUploadRect> = ring.drain_texture_uploads();
    assert_eq!(drained.len(), 2);
    assert!(ring.drain_texture_uploads().is_empty());
}

#[test]
fn capture_last_frame_zero_clone_headless_harmony_wearable() {
    let mut framebuffer: Framebuffer = Framebuffer::allocate(16, 16);
    framebuffer.clear(Color::rgba(12, 34, 56, 255));
    let config_spec: WindowConfig = WindowConfig::default();
    let mut headless_off: HeadlessPlatform = HeadlessPlatform::default();
    assert!(!headless_off.get_capture_last_frame());
    let h_wid: WindowId = headless_off.create_window(&config_spec).unwrap().get_id();
    headless_off
        .present_framebuffer(h_wid, &framebuffer)
        .unwrap();
    assert!(headless_off.last_framebuffer(h_wid).is_none());
    let mut headless_on: HeadlessPlatform = HeadlessPlatform::default();
    let _: &mut HeadlessPlatform = headless_on.set_capture_last_frame(true);
    let h_wid2: WindowId = headless_on.create_window(&config_spec).unwrap().get_id();
    headless_on
        .present_framebuffer(h_wid2, &framebuffer)
        .unwrap();
    assert_eq!(
        headless_on
            .last_framebuffer(h_wid2)
            .unwrap()
            .get_pixels()
            .len(),
        framebuffer.get_pixels().len()
    );
    let mut harmony_off: HarmonyPlatform = HarmonyPlatform::default();
    assert!(!harmony_off.get_capture_last_frame());
    let hm_wid: WindowId = harmony_off.create_window(&config_spec).unwrap().get_id();
    harmony_off
        .present_framebuffer(hm_wid, &framebuffer)
        .unwrap();
    assert!(harmony_off.last_framebuffer(hm_wid).is_none());
    let mut harmony_on: HarmonyPlatform = HarmonyPlatform::default();
    let _: &mut HarmonyPlatform = harmony_on.set_capture_last_frame(true);
    let hm_wid2: WindowId = harmony_on.create_window(&config_spec).unwrap().get_id();
    harmony_on
        .present_framebuffer(hm_wid2, &framebuffer)
        .unwrap();
    assert_eq!(
        harmony_on
            .last_framebuffer(hm_wid2)
            .unwrap()
            .get_pixels()
            .as_slice()[0..4],
        [12, 34, 56, 255]
    );
    let mut wearable_off: WearablePlatform = WearablePlatform::default();
    assert!(!wearable_off.get_capture_last_frame());
    let w_wid: WindowId = wearable_off.create_window(&config_spec).unwrap().get_id();
    wearable_off
        .present_framebuffer(w_wid, &framebuffer)
        .unwrap();
    assert!(wearable_off.last_framebuffer(w_wid).is_none());
    let mut wearable_on: WearablePlatform = WearablePlatform::default();
    let _: &mut WearablePlatform = wearable_on.set_capture_last_frame(true);
    let w_wid2: WindowId = wearable_on.create_window(&config_spec).unwrap().get_id();
    wearable_on
        .present_framebuffer(w_wid2, &framebuffer)
        .unwrap();
    assert_eq!(
        wearable_on
            .last_framebuffer(w_wid2)
            .unwrap()
            .get_pixels()
            .as_slice()[0..4],
        [12, 34, 56, 255]
    );
}

#[test]
fn harmony_strided_copy_and_vsync_refresh_estimation() {
    let mut framebuffer: Framebuffer = Framebuffer::allocate(8, 8);
    framebuffer.clear(Color::rgba(90, 120, 150, 255));
    let stride: usize = 8 * 4 + 16;
    let mut dst: Vec<u8> = vec![0xAA; stride * 8];
    let dirty: Rect = Rect::new(2.0, 2.0, 4.0, 3.0);
    let copied: usize = HarmonyPlatform::copy_rgba_to_strided_buffer(
        &framebuffer,
        &mut dst,
        8,
        8,
        stride,
        Some(dirty),
    );
    assert_eq!(copied, 4 * 3 * 4);
    assert_eq!(dst[0], 0xAA);
    let row2_col2: usize = 2 * stride + 2 * 4;
    assert_eq!(&dst[row2_col2..row2_col2 + 4], &[90, 120, 150, 255]);
    let row5_col2: usize = 5 * stride + 2 * 4;
    assert_eq!(dst[row5_col2], 0xAA);
    let mut plat: HarmonyPlatform = HarmonyPlatform::default();
    let wid: WindowId = plat
        .create_window(&WindowConfig::default())
        .unwrap()
        .get_id();
    let _: Vec<WindowEvent> = plat.poll_events();
    let _: f32 = plat.on_vsync_frame(1_000_000_000);
    let hz: f32 = plat.on_vsync_frame(1_004_166_667);
    assert!((235.0..=245.0).contains(&hz));
    let events: Vec<WindowEvent> = plat.poll_events();
    assert!(events.contains(&WindowEvent::RedrawRequested(wid)));
    let _: Vec<WindowEvent> = plat.handle_lifecycle_hook(HarmonyLifecycleHook::OnBackground);
    let _: Vec<WindowEvent> = plat.poll_events();
    let _: f32 = plat.on_vsync_frame(1_008_333_334);
    assert!(plat.poll_events().is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_metal_cached_pipeline_and_display_helpers() {
    let mut driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
    assert_eq!(driver.backend(), GraphicsBackend::Metal);
    let r8_pixels: Vec<u8> = vec![255; 16 * 16];
    let rgba_pixels: Vec<u8> = vec![200; 8 * 8 * 4];
    if driver.get_adapter().get_hardware_verified() {
        assert_ne!(driver.get_device_handle(), 0);
        assert_ne!(driver.get_queue_handle(), 0);
        assert_ne!(driver.get_pipeline_handle(), 0);
        assert_ne!(driver.get_blur_pipeline_handle(), 0);
        assert!(driver.upload_texture_dirty_rect(
            GpuAtlasPixelFormat::R8Unorm,
            0,
            (64, 64),
            (0, 0, 16, 16),
            &r8_pixels,
            16,
        ));
        assert!(driver.upload_texture_dirty_rect(
            GpuAtlasPixelFormat::Rgba8Unorm,
            1,
            (64, 64),
            (4, 4, 8, 8),
            &rgba_pixels,
            8 * 4,
        ));
    } else {
        assert_eq!(driver.get_adapter().get_device_name(), GPU_DEVICE_FALLBACK);
        assert_eq!(driver.get_device_handle(), 0);
        assert_eq!(driver.get_queue_handle(), 0);
        assert_eq!(driver.get_pipeline_handle(), 0);
        assert_eq!(driver.get_blur_pipeline_handle(), 0);
        assert!(!driver.upload_texture_dirty_rect(
            GpuAtlasPixelFormat::R8Unorm,
            0,
            (64, 64),
            (0, 0, 16, 16),
            &r8_pixels,
            16,
        ));
        assert!(!driver.upload_texture_dirty_rect(
            GpuAtlasPixelFormat::Rgba8Unorm,
            1,
            (64, 64),
            (4, 4, 8, 8),
            &rgba_pixels,
            8 * 4,
        ));
    }
    let hz: f32 = macos_display_refresh_rate_hz();
    assert!((MIN_REFRESH_RATE_HZ..=MAX_REFRESH_RATE_HZ).contains(&hz));
    let mut plat: MacOsPlatform = MacOsPlatform::default();
    assert!(!plat.reveal_window_after_first_present(WindowId::new(999)));
}

#[test]
fn input_chinese_utf8_navigation_selection_delete_copy_cut_and_multiline_keys() {
    let mut config_spec: AppConfig = AppConfig::default();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 200).set_render(RenderConfig::software());
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut input_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let tree_handle: SceneHandle = current_context().get_scene().clone();
        let mut computed_style: Style = Style::default();
        computed_style
            .get_mut_layout()
            .set_width(Length::Number(320.0))
            .set_height(Length::Number(36.0));
        let id: NodeId = tree_handle.with_write(
            |tree: &mut SceneTree| {
                let id: NodeId = tree.create_input(InputNodeState::text(""), computed_style);
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(id));
                id
            },
            NodeId::default(),
        );
        input_id = id;
        id
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let none: Modifiers = Modifiers::default();
    let shift: Modifiers = Modifiers::new(true, false, false, false);
    let ctrl: Modifiers = Modifiers::new(false, true, false, false);
    let alt: Modifiers = Modifiers::new(false, false, true, false);
    app.dispatch_window_event(WindowEvent::TextInput(wid, "你好世界".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, none, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, none, false),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "的".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Delete, none, false),
    ));
    let val_after_mid_edit: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(input_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(source_val)) => source_val.get_value().clone(),
            _ => String::new(),
        },
        String::new(),
    );
    assert_eq!(val_after_mid_edit, "你好的界");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Home, none, false),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "A".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::End, none, false),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "Z".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, none, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, shift, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, shift, false),
    ));
    let selected_two: Option<String> = app.get_scene().get_selected_text();
    assert_eq!(selected_two.as_deref(), Some("的界"));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('c'), ctrl, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('x'), ctrl, false),
    ));
    let after_cut: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(input_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(scale_val)) => scale_val.get_value().clone(),
            _ => String::new(),
        },
        String::new(),
    );
    assert_eq!(after_cut, "A你好");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), ctrl, false),
    ));
    assert_eq!(
        app.get_scene().get_selected_text().as_deref(),
        Some("A你好")
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, none, false),
    ));
    assert_eq!(app.get_scene().get_selected_text(), None);
    assert!(app.get_scene().with_read(
        |scene_tree: &SceneTree| scene_tree.get_focus().focused_node() == Some(input_id),
        false
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, " hello world".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, alt, false),
    ));
    let after_word_bs: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(input_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(series_item)) => series_item.get_value().clone(),
            _ => String::new(),
        },
        String::new(),
    );
    assert_eq!(after_word_bs, "A你好 hello ");

    let mut ml: InputNodeState = InputNodeState::text("abcde\n你好世界\n12");
    let _: &mut InputNodeState = ml.set_multiline(true);
    ml.move_home(false, false);
    ml.move_right(false, false, false);
    ml.move_right(false, false, false);
    assert_eq!(ml.caret_char_index(), 13);
    ml.move_up(false);
    assert_eq!(ml.caret_char_index(), 8);
    ml.move_up(false);
    assert_eq!(ml.caret_char_index(), 2);
    ml.move_down(false);
    assert_eq!(ml.caret_char_index(), 8);
    ml.move_down(false);
    assert_eq!(ml.caret_char_index(), 13);
}

#[test]
fn input_text_caret_prefix_and_selection_rects_update_on_arrow_left() {
    let mut config_spec: AppConfig = AppConfig::default();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 200).set_render(RenderConfig::software());
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let tree_handle: SceneHandle = current_context().get_scene().clone();
        let mut computed_style: Style = Style::default();
        computed_style
            .get_mut_layout()
            .set_width(Length::Number(320.0))
            .set_height(Length::Number(36.0));
        tree_handle.with_write(
            |tree: &mut SceneTree| {
                let id: NodeId =
                    tree.create_input(InputNodeState::text("你好世界"), computed_style);
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(id));
                id
            },
            NodeId::default(),
        )
    });
    let _: FrameStats = app.step_frame().unwrap();
    let extract_caret_text: fn(&SceneHandle) -> String = |scene: &SceneHandle| -> String {
        scene.with_read(
            |tree: &SceneTree| {
                let mut display_list: DisplayList = DisplayList::default();
                PaintPass::build(
                    tree,
                    Size::new(480.0, 200.0),
                    1.0,
                    COLOR_WHITE,
                    &mut display_list,
                );
                for cmd in display_list.get_commands().iter() {
                    if let DrawCommand::TextCaret { text, .. } = cmd {
                        return text.clone();
                    }
                }
                String::new()
            },
            String::new(),
        )
    };
    assert_eq!(extract_caret_text(app.get_scene()), "你好世界");
    let wid: WindowId = app.get_window_state().get_id();
    let none: Modifiers = Modifiers::default();
    let shift: Modifiers = Modifiers::new(true, false, false, false);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, none, false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, none, false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(extract_caret_text(app.get_scene()), "你好");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, shift, false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(extract_caret_text(app.get_scene()), "你");
    assert_eq!(app.get_scene().get_selected_text().as_deref(), Some("好"));
}

#[test]
fn round7_extended_keycodes_file_drop_gamepad_and_ime_anchor() {
    let web_cases: [(&str, KeyCode); 44] = [
        ("Enter", KeyCode::Enter),
        ("Escape", KeyCode::Escape),
        ("Tab", KeyCode::Tab),
        ("Backspace", KeyCode::Backspace),
        ("Delete", KeyCode::Delete),
        ("Space", KeyCode::Space),
        ("ArrowUp", KeyCode::ArrowUp),
        ("ArrowDown", KeyCode::ArrowDown),
        ("ArrowLeft", KeyCode::ArrowLeft),
        ("ArrowRight", KeyCode::ArrowRight),
        ("Home", KeyCode::Home),
        ("End", KeyCode::End),
        ("PageUp", KeyCode::PageUp),
        ("PageDown", KeyCode::PageDown),
        ("Insert", KeyCode::Insert),
        ("CapsLock", KeyCode::CapsLock),
        ("PrintScreen", KeyCode::PrintScreen),
        ("F1", KeyCode::F1),
        ("F2", KeyCode::F2),
        ("F3", KeyCode::F3),
        ("F4", KeyCode::F4),
        ("F5", KeyCode::F5),
        ("F6", KeyCode::F6),
        ("F7", KeyCode::F7),
        ("F8", KeyCode::F8),
        ("F9", KeyCode::F9),
        ("F10", KeyCode::F10),
        ("F11", KeyCode::F11),
        ("F12", KeyCode::F12),
        ("Numpad0", KeyCode::Numpad0),
        ("Numpad1", KeyCode::Numpad1),
        ("Numpad2", KeyCode::Numpad2),
        ("Numpad3", KeyCode::Numpad3),
        ("Numpad4", KeyCode::Numpad4),
        ("Numpad5", KeyCode::Numpad5),
        ("Numpad6", KeyCode::Numpad6),
        ("Numpad7", KeyCode::Numpad7),
        ("Numpad8", KeyCode::Numpad8),
        ("Numpad9", KeyCode::Numpad9),
        ("NumpadAdd", KeyCode::NumpadAdd),
        ("NumpadSubtract", KeyCode::NumpadSubtract),
        ("NumpadMultiply", KeyCode::NumpadMultiply),
        ("NumpadDivide", KeyCode::NumpadDivide),
        ("NumpadDecimal", KeyCode::NumpadDecimal),
    ];
    for (code, expected) in web_cases {
        assert_eq!(KeyCode::from_web_code(code), expected);
    }
    assert_eq!(KeyCode::from_web_code("NumpadEnter"), KeyCode::NumpadEnter);
    assert_eq!(
        KeyCode::from_web_code("MediaPlayPause"),
        KeyCode::MediaPlayPause
    );
    assert_eq!(KeyCode::from_web_code("MediaStop"), KeyCode::MediaStop);
    assert_eq!(
        KeyCode::from_web_code("MediaTrackNext"),
        KeyCode::MediaNextTrack
    );
    assert_eq!(
        KeyCode::from_web_code("MediaTrackPrevious"),
        KeyCode::MediaPrevTrack
    );
    assert_eq!(KeyCode::from_web_code("AudioVolumeUp"), KeyCode::VolumeUp);
    assert_eq!(
        KeyCode::from_web_code("AudioVolumeDown"),
        KeyCode::VolumeDown
    );
    assert_eq!(
        KeyCode::from_web_code("AudioVolumeMute"),
        KeyCode::VolumeMute
    );
    assert_eq!(KeyCode::from_web_code("NumpadBogus"), KeyCode::Unknown);
    assert_eq!(KeyCode::from_web_code("UnknownKeyXYZ"), KeyCode::Unknown);
    assert!(KeyCode::F1.is_function_key());
    assert!(KeyCode::F12.is_function_key());
    assert!(!KeyCode::Enter.is_function_key());
    assert!(KeyCode::Numpad0.is_numpad());
    assert!(KeyCode::NumpadEnter.is_numpad());
    assert!(!KeyCode::F5.is_numpad());
    assert!(KeyCode::MediaPlayPause.is_media_key());
    assert!(KeyCode::VolumeMute.is_media_key());
    assert!(!KeyCode::Space.is_media_key());
    let mut input: InputState = InputState::default();
    let wid: WindowId = WindowId::new(1);
    let mods: Modifiers = Modifiers::default();
    for (_, key) in web_cases {
        input.ingest(&WindowEvent::KeyDown(wid, KeyEvent::new(key, mods, false)));
        assert!(input.is_key_down(key));
        input.ingest(&WindowEvent::KeyUp(wid, KeyEvent::new(key, mods, false)));
        assert!(!input.is_key_down(key));
    }
    for extra in [
        KeyCode::NumpadEnter,
        KeyCode::MediaPlayPause,
        KeyCode::MediaStop,
        KeyCode::MediaNextTrack,
        KeyCode::MediaPrevTrack,
        KeyCode::VolumeUp,
        KeyCode::VolumeDown,
        KeyCode::VolumeMute,
        KeyCode::Unknown,
    ] {
        input.ingest(&WindowEvent::KeyDown(
            wid,
            KeyEvent::new(extra, mods, false),
        ));
        input.ingest(&WindowEvent::KeyUp(wid, KeyEvent::new(extra, mods, false)));
    }
    input.ingest(&WindowEvent::Gamepad(
        wid,
        GamepadEvent::Connected {
            id: 0,
            name: "Pad".to_string(),
        },
    ));
    input.ingest(&WindowEvent::Gamepad(
        wid,
        GamepadEvent::Axis {
            id: 0,
            axis: GamepadAxis::LeftStickX,
            value: 0.75,
        },
    ));
    input.ingest(&WindowEvent::Gamepad(
        wid,
        GamepadEvent::Axis {
            id: 0,
            axis: GamepadAxis::LeftStickY,
            value: -0.5,
        },
    ));
    assert!((input.get_virtual_axis().get_x() - 0.75).abs() < 1e-4);
    assert!((input.get_virtual_axis().get_y() + 0.5).abs() < 1e-4);
    input.ingest(&WindowEvent::Gamepad(
        wid,
        GamepadEvent::Axis {
            id: 0,
            axis: GamepadAxis::LeftStickX,
            value: 0.02,
        },
    ));
    assert_eq!(input.get_virtual_axis().get_x(), 0.0);
    input.ingest(&WindowEvent::Gamepad(
        wid,
        GamepadEvent::Axis {
            id: 0,
            axis: GamepadAxis::RightTrigger,
            value: 0.8,
        },
    ));
    assert!(input.get_virtual_boost());
    input.ingest(&WindowEvent::Gamepad(
        wid,
        GamepadEvent::Axis {
            id: 0,
            axis: GamepadAxis::LeftTrigger,
            value: 0.9,
        },
    ));
    assert!(input.get_virtual_drift());
    for btn in [
        GamepadButton::South,
        GamepadButton::East,
        GamepadButton::West,
        GamepadButton::North,
        GamepadButton::LeftBumper,
        GamepadButton::RightBumper,
        GamepadButton::LeftTrigger,
        GamepadButton::RightTrigger,
        GamepadButton::DPadUp,
        GamepadButton::DPadDown,
        GamepadButton::DPadLeft,
        GamepadButton::DPadRight,
        GamepadButton::Start,
    ] {
        input.ingest(&WindowEvent::Gamepad(
            wid,
            GamepadEvent::Button {
                id: 0,
                button: btn,
                pressed: true,
                value: 1.0,
            },
        ));
        input.ingest(&WindowEvent::Gamepad(
            wid,
            GamepadEvent::Button {
                id: 0,
                button: btn,
                pressed: false,
                value: 0.0,
            },
        ));
    }
    input.ingest(&WindowEvent::Gamepad(
        wid,
        GamepadEvent::Disconnected { id: 0 },
    ));
    assert_eq!(input.get_virtual_axis(), Point::default());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(640, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let tree_handle: SceneHandle = current_context().get_scene().clone();
        let mut inp_style: Style = Style::default();
        let _: &mut LayoutStyle = inp_style
            .get_mut_layout()
            .set_width(Length::Number(240.0))
            .set_height(Length::Number(36.0));
        tree_handle.with_write(
            |tree: &mut SceneTree| tree.create_input(InputNodeState::text("abc"), inp_style),
            NodeId::default(),
        )
    });
    let _: FrameStats = app.step_frame().unwrap();
    let inactive_anchor: ImeCandidateAnchor = app.ime_candidate_anchor();
    assert!(!inactive_anchor.get_active());
    let app_wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        app_wid,
        PointerEvent::mouse(20.0, 16.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        app_wid,
        PointerEvent::mouse(20.0, 16.0),
    ));
    app.dispatch_window_event(WindowEvent::Ime(
        app_wid,
        ImeEvent::Preedit("nihao".to_string(), Some((0, 5))),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let active_anchor: ImeCandidateAnchor = app.ime_candidate_anchor();
    assert!(active_anchor.get_active());
    assert!(active_anchor.get_font_size() > 0.0);
    assert!(active_anchor.get_rect().get_height() > 0.0);
    app.dispatch_window_event(WindowEvent::FileDrop(
        app_wid,
        FileDropEvent::Hovered(vec!["/tmp/a.txt".to_string()], Point::new(10.0, 10.0)),
    ));
    app.dispatch_window_event(WindowEvent::FileDrop(
        app_wid,
        FileDropEvent::Dropped(vec!["/tmp/a.txt".to_string()], Point::new(10.0, 10.0)),
    ));
    app.dispatch_window_event(WindowEvent::FileDrop(app_wid, FileDropEvent::Cancelled));
    app.dispatch_window_event(WindowEvent::Gamepad(
        app_wid,
        GamepadEvent::Connected {
            id: 1,
            name: "DualSense".to_string(),
        },
    ));
    let _: FrameStats = app.step_frame().unwrap();
}
