use super::*;

fn step_blender_frames(app: &mut App, count: usize) -> FrameStats {
    let mut last: FrameStats = app.step_frame().unwrap();
    for _ in 0..count {
        last = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    last
}

#[test]
fn blender_fixtures_parse_offline_with_zero_external_blender() {
    assert!(BLENDER_FIXTURE_BLEND_BYTES.len() < 64 * 1024);
    assert!(BLENDER_FIXTURE_GLB_BYTES.len() < 64 * 1024);
    assert!(BLENDER_FIXTURE_BLEND_BYTES.starts_with(b"BLENDER-"));
    assert_eq!(
        u32::from_le_bytes([
            BLENDER_FIXTURE_GLB_BYTES[0],
            BLENDER_FIXTURE_GLB_BYTES[1],
            BLENDER_FIXTURE_GLB_BYTES[2],
            BLENDER_FIXTURE_GLB_BYTES[3],
        ]),
        0x4654_6C67
    );
    let report: BlendInspectionReport =
        BlendInspector::inspect_bytes(BLENDER_FIXTURE_BLEND_BYTES).unwrap();
    assert!(!report.get_objects().is_empty());
    let blend_scene: ImportedScene3D = parse_blend_bytes(BLENDER_FIXTURE_BLEND_BYTES).unwrap();
    assert!(!blend_scene.get_name().is_empty());
    let glb_scene: ImportedScene3D = parse_glb_bytes(BLENDER_FIXTURE_GLB_BYTES).unwrap();
    assert_eq!(glb_scene.get_meshes().len(), 2);
    assert_eq!(glb_scene.get_materials().len(), 2);
    assert_eq!(glb_scene.get_cameras().len(), 2);
    assert_eq!(glb_scene.get_skins().len(), 1);
    assert_eq!(glb_scene.get_animations().len(), 2);
    let baked_v2: Vec<u8> =
        Euv3dPackage::bake_v2_from_scene(&glb_scene, &Euv3dBakeConfig::default()).unwrap();
    assert!(!baked_v2.is_empty());
    let mut world: World3D = World3D::default();
    let spawned: Vec<usize> = world.load_euv3d_bytes(&baked_v2).unwrap();
    assert!(!spawned.is_empty());
}

#[test]
fn blender_route_is_lazy_preserves_home_zero_idle_raf_and_suspends_on_background() {
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let mut scratch: Vec<Rect> = Vec::new();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.has_blender_studio_initialized());
    assert!(state.get_blender_host().is_paused());
    assert!(!app.has_active_animations());
    assert!(!showcase_has_active_game_viewport(
        &app,
        &state,
        &mut scratch
    ));
    assert_eq!(
        ShowcaseState::breadcrumb_for_route(ROUTE_BLENDER),
        "Blender"
    );
    let _: bool = state.get_route().set_if_changed(ROUTE_BLENDER.to_string());
    let stats: FrameStats = step_blender_frames(&mut app, 6);
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(state.has_blender_studio_initialized());
    assert!(!state.get_blender_host().is_paused());
    assert!(showcase_has_active_game_viewport(
        &app,
        &state,
        &mut scratch
    ));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    assert!(state.get_blender_host().is_paused());
    assert!(!showcase_has_active_game_viewport(
        &app,
        &state,
        &mut scratch
    ));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
    assert!(!state.get_blender_host().is_paused());
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = step_blender_frames(&mut app, 4);
    assert!(state.get_blender_host().is_paused());
    assert!(!showcase_has_active_game_viewport(
        &app,
        &state,
        &mut scratch
    ));
}

#[test]
fn blender_massive_asset_stress_lab_burst_is_budget_compliant_and_non_zero() {
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_BLENDER.to_string());
    let _: FrameStats = step_blender_frames(&mut app, 4);
    let _: bool = state.get_blender_active_tab().set_if_changed(1);
    let _: bool = state.get_blender_fly_through().set_if_changed(true);
    state.trigger_blender_streaming_burst();
    let _: FrameStats = step_blender_frames(&mut app, 28);
    let tele: BlenderStudioTelemetry = state.get_blender_telemetry().get_untracked();
    assert_eq!(
        tele.get_pak_entry_count(),
        BLENDER_STRESS_TEXTURE_COUNT * 2 + BLENDER_STRESS_MESH_COUNT
    );
    assert!(tele.get_pak_byte_len() > 0);
    assert!(tele.get_burst_runs() >= 1);
    assert!(tele.get_vfs_syscalls_saved() > 0);
    assert!(tele.get_coalesced_hits() > 0);
    assert!(tele.get_cancelled_jobs() > 0);
    let total_mips: u32 = tele
        .get_textures_mip_tail()
        .saturating_add(tele.get_textures_mid_mip())
        .saturating_add(tele.get_textures_full_res());
    assert_eq!(total_mips, BLENDER_STRESS_TEXTURE_COUNT as u32);
    assert!(tele.get_meshlets_tested() > 0);
    assert!(tele.get_meshlets_culled() > 0);
    assert!(tele.get_draw_calls() > 0 && tele.get_draw_calls() <= 25);
    assert!(tele.get_upload_mb_per_frame() <= 4.01);
    assert!(tele.get_upload_ms_per_frame() <= 1.51);
    assert!(tele.get_vram_used_bytes() <= tele.get_vram_budget_bytes());
    assert!(tele.get_ram_used_bytes() <= tele.get_ram_budget_bytes());
    assert!(tele.get_budget_compliant());
    let _: bool = state.get_blender_vram_budget_idx().set_if_changed(0);
    state.trigger_blender_streaming_burst();
    let _: FrameStats = step_blender_frames(&mut app, 32);
    let mobile_tele: BlenderStudioTelemetry = state.get_blender_telemetry().get_untracked();
    assert_eq!(mobile_tele.get_vram_budget_bytes(), 64 * 1024 * 1024);
    assert!(mobile_tele.get_vram_used_bytes() <= 64 * 1024 * 1024);
    assert!(mobile_tele.get_evictions_to_mip_tail() > 0);
    assert!(mobile_tele.get_budget_compliant());
}

#[test]
fn blender_route_zero_ui_anomalies_mobile_and_desktop_light_and_dark() {
    reset_reactive_runtime();
    set_reduced_motion(false);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: bool = state.get_route().set_if_changed(ROUTE_BLENDER.to_string());
    let _: FrameStats = step_blender_frames(&mut app, 4);
    let matrix: [(&str, u32, u32, SafeAreaInsets, ThemeMode); 4] = [
        (
            "desktop-light",
            1280,
            800,
            SafeAreaInsets::default(),
            ThemeMode::Light,
        ),
        (
            "desktop-dark",
            1280,
            800,
            SafeAreaInsets::default(),
            ThemeMode::Dark,
        ),
        (
            "mobile-light",
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            ThemeMode::Light,
        ),
        (
            "mobile-dark",
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            ThemeMode::Dark,
        ),
    ];
    let mut violations: Vec<String> = Vec::new();
    for (label, vw, vh, safe_area, mode) in matrix {
        let _: bool = state.get_theme().get_mode().set_if_changed(mode);
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_area));
        for tab_idx in [0usize, 1usize] {
            let _: bool = state.get_blender_active_tab().set_if_changed(tab_idx);
            let frame: FrameStats = step_blender_frames(&mut app, 6);
            assert_ne!(frame.get_frame_hash(), 0);
            let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            if report.get_error_count() > 0 {
                for finding in report.get_findings().iter() {
                    if finding.get_severity() == UiAnomalySeverity::Error {
                        violations.push(format!(
                            "[{label} tab={tab_idx}] {:?} bounds={:?}: {}",
                            finding.get_rule(),
                            finding.get_bounds(),
                            finding.get_message()
                        ));
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "UiAnomalyAuditor reported findings on /blender:\n{}",
        violations.join("\n")
    );
}

#[test]
fn blender_tab2_trigger_burst_button_has_clickable_height_and_width() {
    reset_reactive_runtime();
    set_reduced_motion(true);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set_if_changed(ROUTE_BLENDER.to_string());
    let _: bool = state.get_blender_active_tab().set_if_changed(1usize);
    for (viewport_w, viewport_h) in [(1280u32, 800u32), (390u32, 844u32)] {
        app.dispatch_window_event(WindowEvent::Resized(wid, viewport_w, viewport_h, 1.0));
        let _: FrameStats = step_blender_frames(&mut app, 6);
        let btn_bounds: Option<Rect> = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let matched: bool = node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                        props
                            .get_label()
                            .contains("Trigger 1,024-Tex + 256-Mesh Burst")
                    });
                    if matched {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        return tree.node_screen_bounds(nid);
                    }
                }
                None
            },
            None,
        );
        let rect: Rect = btn_bounds.expect("Trigger Burst button bounds on /blender Tab 2");
        assert!(
            rect.get_height() >= 32.0,
            "Trigger Burst button collapsed vertically at {viewport_w}x{viewport_h}: {rect:?}"
        );
        assert!(
            rect.get_width() >= 72.0,
            "Trigger Burst button collapsed horizontally at {viewport_w}x{viewport_h}: {rect:?}"
        );
    }
    reset_reactive_runtime();
}

#[test]
fn blender_jianlai_studio_actions_render_modes_and_rig_controls_work_end_to_end() {
    reset_reactive_runtime();
    set_reduced_motion(true);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_BLENDER.to_string());
    let _: FrameStats = step_blender_frames(&mut app, 6);
    if let Some(rt) = state.get_blender_runtime_cell().borrow_mut().as_mut() {
        let init_m: JianlaiRigMetrics = rt.current_jianlai_metrics();
        assert_eq!(init_m.get_bone_count(), JIANLAI_BONE_COUNT);
        assert!(init_m.get_hero_triangles() >= 1_200);
        assert!(init_m.get_total_triangles() >= 8_000);
        rt.select_jianlai_action(JianlaiAction::MyriadSwordsReturn);
        rt.step_frame(1.0 / 30.0, true, false, None);
        assert_eq!(
            rt.current_jianlai_metrics().get_flying_swords_active(),
            JIANLAI_MYRIAD_SWORD_COUNT
        );
        rt.select_jianlai_action(JianlaiAction::SkyCleavingSwordQi);
        for _ in 0..24usize {
            rt.step_frame(1.0 / 30.0, true, false, None);
        }
        assert!(rt.current_jianlai_metrics().get_niagara_particles() > 0);
        rt.set_jianlai_render_mode(JianlaiRenderMode::WireframeArmature);
        assert_eq!(
            rt.current_jianlai_metrics().get_render_mode(),
            JianlaiRenderMode::WireframeArmature
        );
        rt.set_jianlai_render_mode(JianlaiRenderMode::ShaderDebugPass);
        rt.set_jianlai_debug_channel(JianlaiDebugChannel::FreestyleInkContour);
        assert_eq!(
            rt.current_jianlai_metrics().get_debug_channel(),
            JianlaiDebugChannel::FreestyleInkContour
        );
        rt.set_jianlai_render_mode(JianlaiRenderMode::InkWashDonghua);
        rt.set_jianlai_skinning_dqs(false);
        assert_eq!(
            rt.current_jianlai_metrics().get_skinning_mode(),
            SkinningMode::LinearBlend
        );
        rt.set_jianlai_skinning_dqs(true);
        rt.set_jianlai_bones_visible(true);
        assert!(rt.current_jianlai_metrics().get_show_bones());
        rt.set_jianlai_morph_aura(0.85);
        assert!((rt.current_jianlai_metrics().get_morph_aura_weight() - 0.85).abs() < 1.0e-4);
    } else {
        panic!("blender runtime initialized");
    }
    for preset_idx in [1usize, 2usize, 0usize] {
        state.switch_blender_preset(preset_idx);
        let frame: FrameStats = step_blender_frames(&mut app, 4);
        assert_ne!(frame.get_frame_hash(), 0);
    }
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    assert_eq!(report.get_error_count(), 0);
    reset_reactive_runtime();
}
