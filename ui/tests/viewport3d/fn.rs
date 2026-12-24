use super::*;

fn collect_subtree_ids(tree: &SceneTree, root: NodeId) -> Vec<NodeId> {
    let mut visited: Vec<NodeId> = Vec::new();
    let mut queue: Vec<NodeId> = vec![root];
    while let Some(current) = queue.pop() {
        visited.push(current);
        for child in tree.children_iter(current) {
            queue.push(child);
        }
    }
    visited
}

fn count_nodes_with_hint(tree: &SceneTree, root: NodeId, hint: &str) -> usize {
    let mut matches: usize = 0;
    for node_id in collect_subtree_ids(tree, root) {
        if let Some(node) = tree.get_node(node_id)
            && let Some(a11y) = node.a11y_props_ref()
            && a11y.get_hint().as_str() == hint
        {
            matches += 1;
        }
    }
    matches
}

fn find_first_node_with_hint(tree: &SceneTree, root: NodeId, hint: &str) -> Option<NodeId> {
    for node_id in collect_subtree_ids(tree, root) {
        if let Some(node) = tree.get_node(node_id)
            && let Some(a11y) = node.a11y_props_ref()
            && a11y.get_hint().as_str() == hint
        {
            return Some(node_id);
        }
    }
    None
}

#[test]
fn viewport3d_camera_orbit_pan_zoom_keyboard_and_presets_are_deterministic() {
    let mut cam: EuvViewport3DCameraState = EuvViewport3DCameraState::default();
    let initial_yaw: f32 = cam.get_yaw_rad();
    let initial_pitch: f32 = cam.get_pitch_rad();
    let initial_dist: f32 = cam.get_distance();
    cam.apply_orbit_delta(40.0, -25.0);
    assert_ne!(cam.get_yaw_rad(), initial_yaw);
    assert_ne!(cam.get_pitch_rad(), initial_pitch);
    cam.apply_orbit_delta(0.0, 5000.0);
    assert!(cam.get_pitch_rad() >= -1.421 && cam.get_pitch_rad() <= 1.421);
    let target_before_pan: Vec3 = cam.get_target();
    cam.apply_pan_delta(30.0, 20.0);
    assert_ne!(cam.get_target(), target_before_pan);
    cam.apply_zoom_delta(-120.0);
    assert!(cam.get_distance() < initial_dist);
    cam.apply_zoom_delta(-99_999.0);
    assert!(cam.get_distance() >= 0.59);
    let target_before_wasd: Vec3 = cam.get_target();
    assert!(cam.apply_key_navigation(KeyCode::Character('w'), Modifiers::default()));
    assert_ne!(cam.get_target(), target_before_wasd);
    assert!(cam.apply_key_navigation(KeyCode::Character('e'), Modifiers::default()));
    assert!(cam.get_target().get_y() > target_before_wasd.get_y());
    assert!(cam.apply_key_navigation(KeyCode::Character('r'), Modifiers::default()));
    assert!((cam.get_distance() - VIEWPORT3D_DEFAULT_DISTANCE).abs() < 1e-4);
    cam.apply_preset_top();
    assert!(cam.get_pitch_rad() < -1.3);
    cam.apply_preset_front();
    assert!((cam.get_pitch_rad()).abs() < 1e-4);
    cam.apply_preset_side();
    assert!((cam.get_yaw_rad()).abs() < 1e-4);
    let cam3d: Camera3D = cam.to_camera3d();
    let vp: Mat4 = cam3d.view_projection(16.0 / 9.0);
    let projected: Option<Point> = EuvViewport3DCameraState::project_world_point(
        cam.get_target(),
        &vp,
        Rect::new(0.0, 0.0, 800.0, 450.0),
    );
    assert!(projected.is_some());
    let readout: String = EuvViewport3DCameraState::format_camera_readout(cam);
    assert!(readout.contains("Eye:"));
    assert!(readout.contains("FOV:"));
}

#[test]
fn viewport3d_game_mode_exposes_only_single_fullscreen_button_without_inspector() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let camera_sig: Signal<EuvViewport3DCameraState> =
        Signal::new(EuvViewport3DCameraState::default());
    let fs_sig: Signal<bool> = Signal::new(false);
    let keys_seen: Rc<RefCell<Vec<KeyCode>>> = Rc::new(RefCell::new(Vec::new()));
    let keys_hook: Rc<RefCell<Vec<KeyCode>>> = Rc::clone(&keys_seen);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(|| {
        let on_key = move |code: KeyCode, _: Modifiers| {
            if let Ok(mut guard) = keys_hook.try_borrow_mut() {
                guard.push(code);
            }
        };
        view! {
            EuvViewport3D {
                title: "Game 3D".to_string()
                camera: camera_sig
                fullscreen: fs_sig
                tokens: tokens
                on_key_input: on_key
            }
        }
    });
    let frame0: FrameStats = app.step_frame().unwrap();
    assert!(frame0.get_draw_commands() > 0);
    let (canvas_count, fs_btn_count, inspector_count, canvas_center): (usize, usize, usize, Point) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let c_id: NodeId =
                    find_first_node_with_hint(tree, root_id, "euv-viewport3d-canvas").unwrap();
                let bounds: Rect = tree
                    .get_node(c_id)
                    .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                    .unwrap_or_default();
                let center: Point = Point::new(
                    bounds.get_x() + bounds.get_width() * 0.5,
                    bounds.get_y() + bounds.get_height() * 0.5,
                );
                (
                    count_nodes_with_hint(tree, root_id, "euv-viewport3d-canvas"),
                    count_nodes_with_hint(tree, root_id, "euv-viewport3d-fullscreen-btn"),
                    count_nodes_with_hint(tree, root_id, "euv-viewport3d-inspector"),
                    center,
                )
            },
            (0, 0, 0, Point::default()),
        );
    assert_eq!(canvas_count, 1);
    assert_eq!(fs_btn_count, 1);
    assert_eq!(inspector_count, 0);
    let wid: WindowId = app.get_window_state().get_id();
    let yaw_before: f32 = camera_sig.get_untracked().get_yaw_rad();
    let dist_before: f32 = camera_sig.get_untracked().get_distance();
    let target_before: Vec3 = camera_sig.get_untracked().get_target();
    let down_pt: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        canvas_center,
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    let drag_pt: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(canvas_center.get_x() + 60.0, canvas_center.get_y() + 20.0),
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, down_pt));
    app.dispatch_window_event(WindowEvent::PointerMove(wid, drag_pt));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, drag_pt));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -150.0)));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_ne!(camera_sig.get_untracked().get_yaw_rad(), yaw_before);
    assert!(camera_sig.get_untracked().get_distance() < dist_before);
    assert_ne!(camera_sig.get_untracked().get_target(), target_before);
    assert_eq!(keys_seen.borrow().as_slice(), &[KeyCode::Character('w')]);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('f'), Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(fs_sig.get_untracked());
    let _: bool = fs_sig.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!fs_sig.get_untracked());
}

#[test]
fn viewport3d_studio_mode_renders_collapsible_inspector_and_scene_summary() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Light);
    let mut graph: SceneGraph3D = SceneGraph3D::default();
    let _: u64 = graph
        .get_mut_collections()
        .register_collection("HeroCollection");
    let mut node: SceneNode3D = SceneNode3D::from_name("Suzanne", None);
    let _: &mut SceneNode3D = node.set_mesh_id(Some(0));
    let _: u32 = graph.add_node(node);
    let mut mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    let _: &mut PrincipledMaterial3D = mat
        .set_name("StudioGold".to_string())
        .set_metallic_factor(0.9)
        .set_roughness_factor(0.25)
        .set_clearcoat_factor(0.4);
    let mut imported: ImportedScene3D = ImportedScene3D::default();
    let _: &mut ImportedScene3D = imported
        .set_name("BlenderShowcase".to_string())
        .set_generator("Khronos glTF Blender I/O".to_string())
        .set_scene_graph(graph)
        .set_materials(vec![mat]);
    let summary: EuvViewport3DSceneSummary =
        EuvViewport3DSceneSummary::from_imported_scene(&imported);
    assert_eq!(summary.get_scene_name(), "BlenderShowcase");
    assert_eq!(summary.get_nodes().len(), 1);
    assert_eq!(summary.get_materials().len(), 1);
    assert_eq!(summary.get_materials()[0].get_name(), "StudioGold");
    let summary_sig: Signal<EuvViewport3DSceneSummary> = Signal::new(summary);
    let link_sig: Signal<EuvViewport3DLiveLinkState> =
        Signal::new(EuvViewport3DLiveLinkState::default());
    let inspector_open: Signal<bool> = Signal::new(true);
    let active_tab: Signal<EuvViewport3DInspectorTab> =
        Signal::new(EuvViewport3DInspectorTab::Scene);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1024, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(|| {
        view! {
            EuvViewport3D {
                title: "Blender Studio".to_string()
                studio()
                inspector_open: inspector_open
                active_tab: active_tab
                scene_summary: Some(summary_sig)
                live_link: Some(link_sig)
                tokens: tokens
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let inspector_count: usize = app.get_scene().with_read(
        |tree: &SceneTree| count_nodes_with_hint(tree, root_id, "euv-viewport3d-inspector"),
        0,
    );
    assert_eq!(inspector_count, 1);
    for next_tab in [
        EuvViewport3DInspectorTab::Materials,
        EuvViewport3DInspectorTab::Camera,
        EuvViewport3DInspectorTab::LiveLink,
        EuvViewport3DInspectorTab::Scene,
    ] {
        let _: bool = active_tab.set(next_tab);
        let _: FrameStats = app.step_frame().unwrap();
    }
    let _: bool = inspector_open.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!inspector_open.get_untracked());
    assert_eq!(
        EuvViewport3DCameraState::status_tone(EuvViewport3DLiveLinkStatus::Connected),
        EuvTone::Success
    );
    assert_eq!(
        EuvViewport3DCameraState::status_label(EuvViewport3DLiveLinkStatus::Syncing),
        "Syncing"
    );
}

#[test]
fn viewport3d_emits_hardware_pbr_scene_pass_and_falls_back_to_cpu_on_software() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut world: World3D = World3D::default();
    let mesh: Mesh3D = Mesh3D::box_mesh("TestCube", 1.5, 1.5, 1.5, false, PbrMaterial::default());
    let mesh_id: usize = world.register_mesh(MeshLodChain::from_mesh(mesh));
    let mut desc: SpawnObjectDesc = SpawnObjectDesc::new("HeroCube", mesh_id);
    let _: &mut SpawnObjectDesc = desc.set_transform(Transform3D::new(
        Vec3::new(0.0, 0.5, 0.0),
        0.0,
        Vec3::new(1.0, 1.0, 1.0),
    ));
    let _: usize = world.spawn_with(&desc);
    let world_rc: Rc<RefCell<World3D>> = Rc::new(RefCell::new(world));
    let renderer_rc: Rc<RefCell<Option<Box<Renderer3D>>>> = Rc::new(RefCell::new(None));
    let belt_rc: Rc<RefCell<GpuUploadBelt>> = Rc::new(RefCell::new(GpuUploadBelt::default()));
    let stats_cell: Rc<Cell<GpuPbrCullStats>> = Rc::new(Cell::new(GpuPbrCullStats::default()));
    let cam: EuvViewport3DCameraState = EuvViewport3DCameraState::default();
    let bounds: Rect = Rect::new(0.0, 0.0, 640.0, 360.0);
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Medium);

    let mut gpu_list: DisplayList = DisplayList::default();
    gpu_list.set_direct_gpu_scene_enabled(true);
    gpu_list.set_scale_factor(2.0);
    EuvViewport3DCameraState::render_world_frame(
        &world_rc,
        &renderer_rc,
        &belt_rc,
        cam,
        EuvViewport3DFrameOptions::new(None, EuvViewport3DDebugView::Meshlets, Some(0), quality),
        (bounds, tokens, Some(&stats_cell)),
        &mut gpu_list,
    );
    let pass_opt: Option<DirectGpuScenePass> = gpu_list.gpu_scene_pass_clone();
    match pass_opt {
        Some(DirectGpuScenePass::PbrScene(pbr_pass)) => {
            assert_eq!(pbr_pass.get_debug_view_mode(), 1);
            assert_eq!(pbr_pass.get_target_width(), 1280);
            assert_eq!(pbr_pass.get_target_height(), 720);
        }
        other => panic!("expected DirectGpuScenePass::PbrScene, got {other:?}"),
    }
    let has_external: bool = gpu_list
        .get_commands()
        .iter()
        .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::ExternalSurface { .. }));
    let has_image: bool = gpu_list
        .get_commands()
        .iter()
        .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::Image { .. }));
    assert!(has_external);
    assert!(!has_image);

    let mut cpu_list: DisplayList = DisplayList::default();
    cpu_list.set_direct_gpu_scene_enabled(false);
    EuvViewport3DCameraState::render_world_frame(
        &world_rc,
        &renderer_rc,
        &belt_rc,
        cam,
        EuvViewport3DFrameOptions::new(None, EuvViewport3DDebugView::LitPbr, None, quality),
        (bounds, tokens, None),
        &mut cpu_list,
    );
    assert!(cpu_list.gpu_scene_pass_clone().is_none());
    let cpu_has_image: bool = cpu_list
        .get_commands()
        .iter()
        .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::Image { .. }));
    let cpu_has_external: bool = cpu_list
        .get_commands()
        .iter()
        .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::ExternalSurface { .. }));
    assert!(cpu_has_image);
    assert!(!cpu_has_external);
}

#[test]
fn viewport3d_raycast_click_to_pick_debug_views_and_theme_switch_work() {
    ReactiveRuntime::reset();
    let mut world: World3D = World3D::default();
    let mesh: Mesh3D = Mesh3D::box_mesh("PickCube", 2.2, 2.2, 2.2, false, PbrMaterial::default());
    let mesh_id: usize = world.register_mesh(MeshLodChain::from_mesh(mesh));
    let mut desc: SpawnObjectDesc = SpawnObjectDesc::new("PickTarget", mesh_id);
    let _: &mut SpawnObjectDesc = desc.set_transform(Transform3D::new(
        Vec3::new(0.0, 0.5, 0.0),
        0.0,
        Vec3::new(1.0, 1.0, 1.0),
    ));
    let _: usize = world.spawn_with(&desc);
    let world_rc: Rc<RefCell<World3D>> = Rc::new(RefCell::new(world));
    let picked_sig: Signal<Option<ScenePickHit3D>> = Signal::new(None);
    let debug_sig: Signal<EuvViewport3DDebugView> = Signal::new(EuvViewport3DDebugView::LitPbr);
    let active_tab: Signal<EuvViewport3DInspectorTab> =
        Signal::new(EuvViewport3DInspectorTab::Scene);
    let pick_events: Rc<RefCell<Vec<Option<ScenePickHit3D>>>> = Rc::new(RefCell::new(Vec::new()));
    let pick_hook: Rc<RefCell<Vec<Option<ScenePickHit3D>>>> = Rc::clone(&pick_events);
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| theme.get_tokens().get());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1024, 680).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(|| {
        provide_theme(theme.clone());
        let on_pick_cb = move |hit: Option<ScenePickHit3D>| {
            if let Ok(mut guard) = pick_hook.try_borrow_mut() {
                guard.push(hit);
            }
        };
        view! {
            EuvViewport3D {
                title: "Raycast Studio".to_string()
                studio()
                active_tab: active_tab
                debug_view: debug_sig
                picked_hit: picked_sig
                world: Some(Rc::clone(&world_rc))
                on_pick: on_pick_cb
                tokens: tokens
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let canvas_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let c_id: NodeId =
                find_first_node_with_hint(tree, root_id, "euv-viewport3d-canvas").unwrap();
            let b: Rect = tree
                .get_node(c_id)
                .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                .unwrap_or_default();
            Point::new(
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    let click_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        canvas_center,
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, click_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, click_ev));
    let _: FrameStats = app.step_frame().unwrap();
    let hit: ScenePickHit3D = picked_sig
        .get_untracked()
        .expect("center click must hit cube");
    assert_eq!(hit.get_object_index(), 0);
    assert_eq!(pick_events.borrow().len(), 1);
    assert!(pick_events.borrow()[0].is_some());
    for mode in [
        EuvViewport3DDebugView::LitPbr,
        EuvViewport3DDebugView::Meshlets,
        EuvViewport3DDebugView::LodHeatmap,
        EuvViewport3DDebugView::MipResidency,
    ] {
        let _: bool = debug_sig.set(mode);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(debug_sig.get_untracked().as_u8(), mode as u8);
    }
    for next_tab in [
        EuvViewport3DInspectorTab::Animation,
        EuvViewport3DInspectorTab::Materials,
        EuvViewport3DInspectorTab::Camera,
        EuvViewport3DInspectorTab::LiveLink,
        EuvViewport3DInspectorTab::Scene,
    ] {
        let _: bool = active_tab.set(next_tab);
        let _: FrameStats = app.step_frame().unwrap();
    }
    let _: bool = theme.get_mode().set_if_changed(ThemeMode::Dark);
    let dark_stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(dark_stats.get_frame_hash(), 0);
}

#[test]
fn viewport3d_defer_host_reuses_cached_cpu_frame_across_deferred_resume() {
    struct NoopDeferredScene;
    impl GameScene for NoopDeferredScene {
        fn fixed_update(&mut self, _dt: f32, _input: &InputState) {}
        fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
            ctx.clear(Color::hex(0x000000));
        }
    }
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut world: World3D = World3D::default();
    let mesh: Mesh3D =
        Mesh3D::box_mesh("DeferredCube", 1.2, 1.2, 1.2, false, PbrMaterial::default());
    let mesh_id: usize = world.register_mesh(MeshLodChain::from_mesh(mesh));
    let mut desc: SpawnObjectDesc = SpawnObjectDesc::new("DeferredCube", mesh_id);
    let _: &mut SpawnObjectDesc = desc.set_transform(Transform3D::new(
        Vec3::new(0.0, 0.5, 0.0),
        0.0,
        Vec3::new(1.0, 1.0, 1.0),
    ));
    let _: usize = world.spawn_with(&desc);
    let world_rc: Rc<RefCell<World3D>> = Rc::new(RefCell::new(world));
    let host: GameEngineHost = GameEngineHost::new(NoopDeferredScene, 1.0 / 60.0)
        .with_resume_defer_frames(DEFAULT_DEFERRED_RESUME_FRAMES);
    host.freeze();
    host.resume_clean();
    assert!(host.is_resume_defer_active());
    let mut wcfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = wcfg.set_size(640, 400).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(wcfg);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    app.attach_game_host(host.clone());
    let cam_sig: Signal<EuvViewport3DCameraState> =
        Signal::new(EuvViewport3DCameraState::default());
    let fs_sig: Signal<bool> = Signal::new(false);
    let world_mount: Rc<RefCell<World3D>> = Rc::clone(&world_rc);
    let host_mount: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        let pump_style: Style = style! {
            Width::Size(Length::Number(1.0))
            Height::Size(Length::Number(1.0))
        };
        let root_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        let pump_node: NodeId = host_mount.mount_viewport(pump_style);
        view! {
            column {
                style: root_style
                { pump_node }
                EuvViewport3D {
                    title: "Deferred Studio".to_string()
                    camera: cam_sig
                    fullscreen: fs_sig
                    world: Some(world_mount)
                    defer_host: Some(host_mount)
                    tokens: tokens
                }
            }
        }
    });
    let cold_stats: FrameStats = app.step_game_frame(1.0 / 60.0).expect("cold layout frame");
    assert!(host.is_resume_defer_active());
    assert_ne!(cold_stats.get_frame_hash(), 0);
    let defer_step_stats: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("cold deferred step frame");
    assert!(host.is_resume_defer_active());
    assert_ne!(defer_step_stats.get_frame_hash(), 0);
    let live_stats: FrameStats = app.step_game_frame(1.0 / 60.0).expect("live render frame");
    assert!(!host.is_resume_defer_active());
    assert_ne!(live_stats.get_frame_hash(), 0);
    host.freeze();
    host.resume_clean();
    assert!(host.is_resume_defer_active());
    let cached_stats: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("cached deferred resume frame");
    assert!(host.is_resume_defer_active());
    assert_eq!(cached_stats.get_frame_hash(), live_stats.get_frame_hash());
    let post_resume_stats: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("post-resume live frame");
    assert!(!host.is_resume_defer_active());
    assert_ne!(post_resume_stats.get_frame_hash(), 0);
}
