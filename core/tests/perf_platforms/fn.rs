use super::*;

#[test]
fn miniapp_and_quickapp_present_framebuffer_zero_clone_by_default() {
    let mut fb: Framebuffer = Framebuffer::allocate(16, 12);
    fb.clear(Color::rgba(0x12, 0x34, 0x56, 0xFF));
    let cfg: WindowConfig = WindowConfig::default();
    let mut mini_off: MiniAppPlatform = MiniAppPlatform::default();
    assert!(!mini_off.get_capture_last_frame());
    let mini_off_state: WindowState = mini_off.create_window(&cfg).unwrap();
    let mini_off_id: WindowId = mini_off_state.get_id();
    mini_off.present_framebuffer(mini_off_id, &fb).unwrap();
    assert!(mini_off.last_framebuffer(mini_off_id).is_none());
    let mini_off_cmds: Vec<MiniAppHostCommand> = mini_off.drain_host_commands();
    assert!(mini_off_cmds.iter().any(|cmd: &MiniAppHostCommand| {
        matches!(
            *cmd,
            MiniAppHostCommand::PresentCanvas {
                width: 16,
                height: 12,
                ..
            }
        )
    }));
    let mut mini_on: MiniAppPlatform = MiniAppPlatform::default();
    let _: &mut MiniAppPlatform = mini_on.set_capture_last_frame(true);
    assert!(mini_on.get_capture_last_frame());
    let mini_on_state: WindowState = mini_on.create_window(&cfg).unwrap();
    let mini_on_id: WindowId = mini_on_state.get_id();
    mini_on.present_framebuffer(mini_on_id, &fb).unwrap();
    let mini_captured: &Framebuffer = mini_on.last_framebuffer(mini_on_id).unwrap();
    assert_eq!(mini_captured.get_width(), 16);
    assert_eq!(mini_captured.get_height(), 12);
    assert_eq!(mini_captured.get_pixels(), fb.get_pixels());
    let mut quick_off: QuickAppPlatform = QuickAppPlatform::default();
    assert!(!quick_off.get_capture_last_frame());
    let quick_off_state: WindowState = quick_off.create_window(&cfg).unwrap();
    let quick_off_id: WindowId = quick_off_state.get_id();
    quick_off.present_framebuffer(quick_off_id, &fb).unwrap();
    assert!(quick_off.last_framebuffer(quick_off_id).is_none());
    let quick_off_cmds: Vec<QuickAppHostCommand> = quick_off.drain_host_commands();
    assert!(quick_off_cmds.iter().any(|cmd: &QuickAppHostCommand| {
        matches!(
            *cmd,
            QuickAppHostCommand::PresentCanvas {
                width: 16,
                height: 12
            }
        )
    }));
    let mut quick_on: QuickAppPlatform = QuickAppPlatform::default();
    let _: &mut QuickAppPlatform = quick_on.set_capture_last_frame(true);
    assert!(quick_on.get_capture_last_frame());
    let quick_on_state: WindowState = quick_on.create_window(&cfg).unwrap();
    let quick_on_id: WindowId = quick_on_state.get_id();
    quick_on.present_framebuffer(quick_on_id, &fb).unwrap();
    let quick_captured: &Framebuffer = quick_on.last_framebuffer(quick_on_id).unwrap();
    assert_eq!(quick_captured.get_width(), 16);
    assert_eq!(quick_captured.get_height(), 12);
    assert_eq!(quick_captured.get_pixels(), fb.get_pixels());
}

#[test]
fn docs_and_web_js_bridge_zero_dom_thrash_and_demand_driven_raf_contracts() {
    let docs_bundle: &str = include_str!("../../../docs/src/bundle/const.rs");
    let docs_viewer: &str = include_str!("../../../docs/src/viewer/fn.rs");
    let example_const: &str = include_str!("../../../example/src/app/const.rs");
    let example_fn: &str = include_str!("../../../example/src/app/fn.rs");
    let example_main: &str = include_str!("../../../example/src/main.rs");
    assert!(docs_viewer.contains("docs_default_render_config"));
    assert!(docs_viewer.contains("RenderConfig::adaptive()"));
    assert!(docs_viewer.contains("wasm_docs_needs_frame"));
    assert!(docs_viewer.contains("Context::register_frame_wakeup(web_docs_wake_raf)"));
    assert!(!docs_bundle.contains("setInterval("));
    assert!(docs_bundle.contains("devicePixelContentBoxSize"));
    assert!(docs_bundle.contains("euv_docs_needs_frame"));
    assert!(docs_bundle.contains("__euvDocsWake"));
    assert!(docs_bundle.contains("wakeRaf"));
    assert!(docs_bundle.contains("hasPendingMove"));
    assert!(docs_bundle.contains("hasPendingWheel"));
    let macos_fn: &str = include_str!("../../src/platform/macos/fn.rs");
    let macos_const: &str = include_str!("../../src/platform/macos/const.rs");
    let runner_impl: &str = include_str!("../../src/app/runner/impl.rs");
    assert!(!example_const.contains("setInterval("));
    assert!(example_const.contains("devicePixelContentBoxSize"));
    assert!(example_fn.contains("WEB_PENDING_POINTER_MOVE"));
    assert!(example_fn.contains("WEB_PENDING_SCROLL"));
    assert!(example_fn.contains("WEB_PENDING_RESIZE"));
    assert!(example_fn.contains("sync_showcase_adaptive_if_changed"));
    assert!(example_fn.contains("euv_host_needs_frame"));
    assert!(!example_main.contains("macos_install_tracking_resize_timer"));
    assert!(macos_const.contains("EuvWindowDelegate"));
    assert!(macos_const.contains("windowDidResize:"));
    assert!(macos_const.contains("setPresentsWithTransaction:"));
    assert!(macos_fn.contains("macos_delegate_did_resize"));
    assert!(macos_fn.contains("macos_dequeue_native_events"));
    assert!(runner_impl.contains("fn handle_live_resize_now"));
    assert!(runner_impl.contains("fn poll_or_wait_events"));
    assert!(example_main.contains("ShowcaseState::sync_adaptive_if_changed"));
    assert!(example_main.contains("wait_background_events"));
}

#[test]
fn mobile_and_ecosystem_host_templates_zero_alloc_dirty_rect_and_demand_vsync() {
    let ios_rust: &str = include_str!("../../../cli/src/builder/apple/ios_host_lib.rs.tmpl");
    let ios_objc: &str = include_str!("../../../cli/src/builder/apple/ios_main.m.tmpl");
    let android_rust: &str = include_str!("../../../cli/src/builder/android/host_lib.rs.tmpl");
    let android_java: &str =
        include_str!("../../../cli/src/builder/android/euv_activity.java.tmpl");
    let android_bridge: &str =
        include_str!("../../../cli/src/builder/android/euv_native_bridge.java.tmpl");
    let harmony_rust: &str =
        include_str!("../../../cli/src/builder/ecosystem/harmony_host_lib.rs.tmpl");
    let harmony_cpp: &str =
        include_str!("../../../cli/src/builder/ecosystem/harmony_napi_init.cpp.tmpl");
    let harmony_ets: &str =
        include_str!("../../../cli/src/builder/ecosystem/harmony_entry_ability.ets.tmpl");
    let miniapp_js: &str =
        include_str!("../../../cli/src/builder/ecosystem/miniapp_bridge.js.tmpl");
    let quickapp_js: &str =
        include_str!("../../../cli/src/builder/ecosystem/quickapp_bridge.js.tmpl");
    let wearable_js: &str =
        include_str!("../../../cli/src/builder/ecosystem/wearable_wasm_bridge.js.tmpl");
    let oppo_java: &str =
        include_str!("../../../cli/src/builder/ecosystem/oppo_watch_activity.java.tmpl");
    assert!(!ios_rust.contains("get_display_list().clone()"));
    assert!(!ios_rust.contains("compile_display_list_direct_gpu_batch"));
    assert!(!ios_rust.contains("compute_dirty_row_span"));
    assert!(!ios_rust.contains("get_mut_software()"));
    assert!(ios_rust.contains("euv_ios_attach_metal_layer"));
    assert!(ios_rust.contains("NativeGpuDriver::probe"));
    assert!(ios_rust.contains("set_pending_gpu_scene_pass"));
    assert!(ios_rust.contains("PresentOutcome::SkippedNoDamage"));
    assert!(ios_rust.contains("euv_ios_needs_frame"));
    assert!(ios_rust.contains("euv_ios_request_frame_wakeup"));
    assert!(ios_objc.contains("euv_ios_attach_metal_layer"));
    assert!(ios_objc.contains("CAFrameRateRangeMake(maxHz, maxHz, maxHz)"));
    assert!(ios_objc.contains("maximumDrawableCount = 3"));
    assert!(ios_objc.contains("framebufferOnly = YES"));
    assert!(ios_objc.contains("_displayLink.paused = YES"));
    assert!(ios_objc.contains("wakeDisplayLink"));
    assert!(!ios_objc.contains("presentMetalDirectFrame"));
    assert!(!android_rust.contains("get_display_list().clone()"));
    assert!(android_rust.contains("present_direct_gpu_hardware"));
    assert!(android_rust.contains("DirectGpuScenePass"));
    assert!(!android_rust.contains("compile_display_list_direct_gpu_batch"));
    assert!(!android_rust.contains("eglClientWaitSyncKHR"));
    assert!(!android_rust.contains("compute_dirty_row_span"));
    assert!(android_rust.contains("glTexStorage2D"));
    assert!(android_rust.contains("glTexSubImage2D"));
    assert!(!android_rust.contains("glTexImage2D"));
    assert!(android_rust.contains("glBlitFramebuffer"));
    assert!(!android_rust.contains("glCopyTexSubImage2D"));
    assert!(android_rust.contains("nativeNeedsFrame"));
    assert!(android_bridge.contains("nativeNeedsFrame"));
    assert!(android_java.contains("choreographerArmed"));
    assert!(android_java.contains("surface.setFrameRate"));
    assert!(android_java.contains("pendingDeepLinkUtf8"));
    assert!(android_java.contains("EuvNativeBridge.nativeNeedsFrame"));
    assert!(!harmony_rust.contains("get_display_list().clone()"));
    assert!(harmony_rust.contains("euv_harmony_host_step_direct_gpu"));
    assert!(harmony_rust.contains("euv_harmony_host_needs_frame"));
    assert!(harmony_cpp.contains("glDrawArraysInstanced"));
    assert!(harmony_cpp.contains("glTexStorage2D"));
    assert!(harmony_cpp.contains("euv_harmony_host_needs_frame"));
    assert!(harmony_cpp.contains("napi_create_threadsafe_function"));
    assert!(!harmony_ets.contains("setInterval("));
    assert!(harmony_ets.contains("euvHarmonySetCommandHandler"));
    for js_bridge in [miniapp_js, quickapp_js, wearable_js] {
        assert!(js_bridge.contains("getCachedRgbaView"));
        assert!(js_bridge.contains("drawArraysInstanced"));
        assert!(js_bridge.contains("texStorage2D"));
        assert!(js_bridge.contains("texSubImage2D"));
        assert!(js_bridge.contains("putImageData"));
        assert!(js_bridge.contains("wakeLoop"));
        assert!(js_bridge.contains("hostNeedsFrame"));
        assert!(!js_bridge.contains("new Uint8ClampedArray(wasmMemory.buffer"));
        assert!(!js_bridge.contains("new Uint8ClampedArray(state.wasmMemory.buffer"));
    }
    assert!(oppo_java.contains("choreographerArmed"));
    assert!(oppo_java.contains("nativeNeedsFrame"));
    assert!(oppo_java.contains("wakeFramePump"));
}

#[test]
fn windows_and_linux_native_gpu_and_idle_sleep_contracts() {
    let win_const: &str = include_str!("../../src/platform/windows/const.rs");
    let win_fn: &str = include_str!("../../src/platform/windows/fn.rs");
    let win_impl: &str = include_str!("../../src/platform/windows/impl.rs");
    let linux_const: &str = include_str!("../../src/platform/linux/const.rs");
    let linux_fn: &str = include_str!("../../src/platform/linux/fn.rs");
    let linux_impl: &str = include_str!("../../src/platform/linux/impl.rs");
    assert!(win_const.contains("dxgi.dll"));
    assert!(win_const.contains("d3d11.dll"));
    assert!(win_const.contains("DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT"));
    assert!(win_fn.contains("MsgWaitForMultipleObjects"));
    assert!(win_fn.contains("CreateEventW"));
    assert!(win_fn.contains("SetEvent"));
    assert!(win_fn.contains("LoadLibraryA"));
    assert!(win_fn.contains("DrawInstanced"));
    assert!(win_fn.contains("SetDIBitsToDevice"));
    assert!(win_impl.contains("fn wait_for_events"));
    assert!(win_impl.contains("fn wake_event_loop"));
    assert!(win_impl.contains("fn present_direct_gpu_batch"));
    assert!(linux_const.contains("libEGL.so.1"));
    assert!(linux_const.contains("libGLESv2.so.2"));
    assert!(linux_const.contains("glDrawArraysInstanced"));
    assert!(linux_const.contains("glTexStorage2D"));
    assert!(linux_fn.contains("fn poll("));
    assert!(linux_fn.contains("fn pipe2("));
    assert!(linux_fn.contains("dlopen"));
    assert!(linux_fn.contains("wl_display_prepare_read"));
    assert!(linux_fn.contains("XConnectionNumber"));
    assert!(linux_fn.contains("linux_wl_arm_frame_callback"));
    assert!(linux_impl.contains("fn wait_for_events"));
    assert!(linux_impl.contains("fn wake_event_loop"));
    assert!(linux_impl.contains("fn present_direct_gpu_batch"));
}

#[test]
fn qa_round1_static_idle_with_fps_hud_enters_true_zero_render_sleep() {
    let _guard: MutexGuard<'static, ()> = super::super::idle_settle::r#fn::lock_idle_settle_tests();
    reset_reactive_runtime();
    let _: bool = take_frame_needed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    app.set_telemetry_enabled(true);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(640.0))
                .height(Length::Number(400.0)),
        );
        let is_idle_sig: Signal<bool> = ctx.get_is_idle();
        let fps_sig: Signal<f32> = ctx.get_present_fps();
        let badge: NodeId = ctx.reactive_text(Style::default().font_size(12.0), move || {
            let idle: bool = is_idle_sig.get();
            let fps: f32 = fps_sig.get();
            if idle {
                "Idle".to_string()
            } else {
                format!("{fps:.0} FPS")
            }
        });
        ctx.append(root, badge);
        root
    });
    let mut initial_steps: usize = 0;
    let mut shaded_any: bool = false;
    loop {
        let stats: FrameStats = app.step_frame().expect("initial frame");
        if stats.get_pixels_shaded() > 0 {
            shaded_any = true;
        }
        initial_steps += 1;
        let _: bool = take_frame_needed();
        if !app.has_dirty_scene()
            && !app.has_active_animations()
            && !app.has_active_scroll_motion()
            && !app.get_idle_badge_paint_pending()
        {
            break;
        }
        if initial_steps >= 8 {
            break;
        }
    }
    assert!(shaded_any);
    assert!(!app.has_dirty_scene());
    assert!(initial_steps <= 3);
    thread::sleep(Duration::from_millis(420));
    let mut idle_settle_steps: usize = 0;
    loop {
        let _: FrameStats = app.step_frame().expect("idle settle frame");
        idle_settle_steps += 1;
        let _: bool = take_frame_needed();
        if !app.has_dirty_scene() && !app.get_idle_badge_paint_pending() {
            break;
        }
        if idle_settle_steps >= 8 {
            break;
        }
    }
    assert!(!app.has_dirty_scene());
    assert!(idle_settle_steps <= 2);
    for _ in 0..10usize {
        let _: bool = take_frame_needed();
        let stats: FrameStats = app.step_frame().expect("steady idle frame");
        assert_eq!(stats.get_pixels_shaded(), 0);
        assert_eq!(
            app.last_frame_telemetry().get_submit_outcome(),
            FrameSubmitOutcome::SkippedNoDamage
        );
        assert!(app.is_idle());
        assert!(!app.has_dirty_scene());
        assert!(!app.has_active_animations());
        assert!(!app.has_active_scroll_motion());
    }
    assert!(app.last_frame_telemetry().get_is_idle());
}

#[test]
fn qa_round1_ultrawide_camera_fov_and_gpu_scene_pass_builders() {
    let fov_16_9: f32 = Camera3D::effective_vertical_fov_rad(56.0, 16.0 / 9.0);
    let fov_32_9: f32 = Camera3D::effective_vertical_fov_rad(56.0, 32.0 / 9.0);
    let fov_ultra: f32 = Camera3D::effective_vertical_fov_rad(56.0, 6.69);
    assert!(fov_32_9 < fov_16_9);
    assert!(fov_ultra.to_degrees() >= 41.9);
    let horiz_half_tan: f32 = (fov_32_9 * 0.5).tan() * (32.0 / 9.0);
    assert!(horiz_half_tan <= 1.66);
    #[cfg(target_os = "macos")]
    {
        let ui_cache: &MetalSharedPipelineCache =
            init_apple_metal_shared_cache(GraphicsBackend::Metal);
        assert_ne!(ui_cache.pipeline, 0);
        let scene_cache: &MetalScene3dPipelineCache =
            init_apple_metal_scene_3d_cache(GraphicsBackend::Metal);
        assert_ne!(scene_cache.scene_ocean_pipeline, 0);
        assert_ne!(scene_cache.scene_boat_pipeline, 0);
        assert_ne!(scene_cache.scene_3d_sky_pipeline, 0);
        assert_ne!(scene_cache.scene_3d_mesh_pipeline, 0);
    }
    let solver: LiquidFluidSolver = LiquidFluidSolver::with_config(GyroLiquidConfig::default());
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    solver.capture_snapshot_into(&mut snap);
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let ocean: GpuOceanScenePass = renderer.build_gpu_ocean_pass(&snap, 1280, 400);
    assert_eq!(ocean.get_wake_width(), 96);
    assert_eq!(ocean.get_wake_height(), 72);
    assert_eq!(ocean.get_wake_rgba8().len(), 96 * 72 * 4);
    assert!(!ocean.get_boat_vertices().is_empty());
    let world: World3D = World3D::create_open_world_city();
    let world_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let snaps: DoubleBufferedSnapshot<World3DSnapshot> = DoubleBufferedSnapshot::new(world_snap);
    let (mesh_buf, mesh_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        world.build_gpu_mesh_buffer(1);
    assert!(!mesh_buf.get_vertices().is_empty());
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let pass3d: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &snaps,
        1.0,
        (1280, 400),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
    );
    assert!(!pass3d.get_instances().is_empty());
    assert_eq!(pass3d.get_target_width(), 1280);
    let has_road_detail: bool = pass3d
        .get_instances()
        .iter()
        .any(|inst: &GpuWorld3dInstance| (inst.get_model()[15] - 1.0).abs() < 0.01);
    let has_facade_detail: bool = pass3d
        .get_instances()
        .iter()
        .any(|inst: &GpuWorld3dInstance| (inst.get_model()[15] - 2.0).abs() < 0.01);
    assert!(has_road_detail);
    assert!(has_facade_detail);
}

#[test]
fn qa_round1_incremental_glyph_and_image_atlas_submission_dirty_tracking() {
    let mut glyph_atlas: IncrementalGpuGlyphAtlas = IncrementalGpuGlyphAtlas::default();
    let key: GlyphKey = GlyphKey::new('A', 160, false);
    let glyph: RasterizedGlyph = RasterizedGlyph::new(8, 10, 8, vec![255u8; 80]);
    let _: GpuGlyphPlacement = glyph_atlas.insert_or_get(key, &glyph);
    let driver_dirty: Vec<PixelDirtyRect> = glyph_atlas.take_dirty_rects();
    assert!(!driver_dirty.is_empty());
    let sub_dirty: Vec<PixelDirtyRect> = glyph_atlas.take_submission_dirty_rects();
    assert!(!sub_dirty.is_empty());
    assert!(glyph_atlas.take_submission_dirty_rects().is_empty());
    let mut img_atlas: IncrementalGpuImageAtlas = IncrementalGpuImageAtlas::default();
    let rgba: Vec<u8> = vec![255u8; 16 * 16 * 4];
    let placed: Option<GpuImagePlacement> = img_atlas.insert_or_get(16, 16, &rgba);
    assert!(placed.is_some());
    let img_dirty: Vec<PixelDirtyRect> = img_atlas.take_submission_dirty_rects();
    assert!(!img_dirty.is_empty());
    assert!(img_atlas.take_submission_dirty_rects().is_empty());
}

#[test]
fn static_scene_idle_settle_timer_paints_idle_badge_then_parks_at_zero_work() {
    let _guard: MutexGuard<'static, ()> = super::super::idle_settle::r#fn::lock_idle_settle_tests();
    reset_reactive_runtime();
    let _: bool = take_frame_needed();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(320, 200)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless idle pill app");
    let badge_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_out: Rc<Cell<NodeId>> = Rc::clone(&badge_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let idle_sig: Signal<bool> = ctx.get_is_idle();
        let fps_sig: Signal<f32> = ctx.get_present_fps();
        let root: NodeId = ctx.view(Style::default());
        let badge: NodeId = ctx.reactive_text(Style::default(), move || {
            if idle_sig.get() {
                "Idle".to_string()
            } else {
                format!("{:.0} FPS", fps_sig.get())
            }
        });
        badge_out.set(badge);
        ctx.append(root, badge);
        root
    });
    let mut boot_steps: usize = 0;
    loop {
        let _: FrameStats = app.step_frame().expect("boot frame");
        boot_steps += 1;
        let _: bool = take_frame_needed();
        if !app.has_dirty_scene()
            && !app.has_active_animations()
            && !app.has_active_scroll_motion()
            && !app.get_idle_badge_paint_pending()
        {
            break;
        }
        if boot_steps >= 6 {
            break;
        }
    }
    assert!(boot_steps <= 3);
    assert!(!app.is_idle());
    assert!(!app.has_dirty_scene());
    assert!(!app.get_idle_badge_paint_pending());
    let settle_delay: Option<u64> = app.idle_settle_delay_ms();
    assert!(settle_delay.is_some());
    assert!(app.transition_to_idle_if_settled());
    assert!(app.has_pending_work());
    let idle_stats: FrameStats = app.step_frame().expect("idle badge paint frame");
    assert!(idle_stats.get_pixels_shaded() > 0);
    assert!(app.is_idle());
    let _: bool = take_frame_needed();
    assert!(!app.has_dirty_scene());
    assert!(!app.has_active_animations());
    assert!(!app.has_active_scroll_motion());
    assert!(!app.get_idle_badge_paint_pending());
    assert!(app.idle_settle_delay_ms().is_none());
    let badge_id: NodeId = badge_cell.get();
    let badge_text: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(badge_id)
                .and_then(|node: &SceneNode| match node.get_kind() {
                    NodeKind::Text(content) => Some(content.clone()),
                    _ => None,
                })
                .unwrap_or_default()
        },
        String::new(),
    );
    assert_eq!(badge_text, "Idle");
    reset_reactive_runtime();
}
