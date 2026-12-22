use super::*;

#[test]
fn platform_routes_mount_with_zero_panics_and_zero_horizontal_overflow_at_390_and_1920() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let routes: [&str; 6] = [
        ROUTE_REACTIVE,
        ROUTE_RENDER,
        ROUTE_WINDOW,
        ROUTE_SYSTEM,
        ROUTE_DYNAMIC,
        ROUTE_AUTOMATION,
    ];
    let sizes: [(u32, u32); 2] = [(390, 844), (1920, 1080)];
    for (vw, vh) in sizes.into_iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        for route in routes.into_iter() {
            let _: bool = state.get_route().set_if_changed(route.to_string());
            let stats: FrameStats = app.step_frame().unwrap();
            assert_ne!(stats.get_frame_hash(), 0);
            let overflows: Vec<(f32, f32, String)> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut out: Vec<(f32, f32, String)> = Vec::new();
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if !tree.is_node_visible(nid) {
                            continue;
                        }
                        let mut clipped_by_scroll: bool = false;
                        let mut anc: Option<NodeId> = node.parent_id();
                        while let Some(pid) = anc {
                            if let Some(pnode) = tree.get_node(pid) {
                                let pb: Rect = pnode.get_layout_box().get_bounds();
                                if pnode.style_ref().get_layout().get_overflow() == Overflow::Scroll
                                    && pb.get_width() > 0.0
                                    && pb.right() <= (vw as f32) + 1.5
                                {
                                    clipped_by_scroll = true;
                                    break;
                                }
                                anc = pnode.parent_id();
                            } else {
                                break;
                            }
                        }
                        if clipped_by_scroll {
                            continue;
                        }
                        let rect_bounds: Rect = node.get_layout_box().get_bounds();
                        if rect_bounds.get_width() > 0.0 && rect_bounds.right() > (vw as f32) + 1.5
                        {
                            let tag: String = match node.get_kind() {
                                NodeKind::Text(blend_factor) => format!("Text({blend_factor})"),
                                other => format!("{other:?}"),
                            };
                            out.push((rect_bounds.get_x(), rect_bounds.right(), tag));
                        }
                    }
                    out
                },
                Vec::new(),
            );
            assert!(
                overflows.is_empty(),
                "route `{route}` overflowed horizontally at {vw}x{vh}: {overflows:?}"
            );
        }
    }
}

#[test]
fn reactive_page_macros_store_pulse_watch_and_keyed_list_update_live() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: bool = state.get_route().set(ROUTE_REACTIVE.to_string());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = scroll_and_click_label(&mut app, "Increment (+1)");
    assert_eq!(state.get_counter().get_untracked(), 2);
    assert_eq!(state.get_doubled().get(), 4);
    let _: FrameStats = scroll_and_click_label(&mut app, "Batch (+10)");
    assert_eq!(state.get_counter().get_untracked(), 12);
    let _: FrameStats = scroll_and_click_label(&mut app, "Emit Reactive Pulse");
    let banner: ShowcaseGlobalBanner = GlobalState::get::<ShowcaseGlobalBanner>().unwrap();
    assert_eq!(banner.get_pulses(), 1);
    assert_eq!(banner.get_last_source(), ROUTE_REACTIVE);
    let has_watch_entry: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(
                        scene_node.get_kind(),
                        NodeKind::Text(time_step) if time_step.contains("watch!(counter) => 12")
                    )
            })
        },
        false,
    );
    assert!(has_watch_entry);
    let _: FrameStats = scroll_and_click_label(&mut app, "Add Item");
    let has_five_keys: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|target_node: &SceneNode| {
                target_node.get_alive()
                    && matches!(
                        target_node.get_kind(),
                        NodeKind::Text(token_val) if token_val.contains("Active Keys: 5 | Mutations: 1")
                    )
            })
        },
        false,
    );
    assert!(has_five_keys);
    let _: FrameStats = scroll_and_click_label(&mut app, "Rotate / Shuffle");
    let _: FrameStats = scroll_and_click_label(&mut app, "Remove First");
    let has_four_keys: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node_entry: &SceneNode| {
                node_entry.get_alive()
                    && matches!(
                        node_entry.get_kind(),
                        NodeKind::Text(target_val) if target_val.contains("Active Keys: 4 | Mutations: 3")
                    )
            })
        },
        false,
    );
    assert!(has_four_keys);
}

#[test]
fn render_and_window_controls_stay_widget_scoped_and_system_monitor_moved() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform(PlatformKind::MacOs, RenderMode::Auto).unwrap();
    let initial_mode: RenderMode = app.get_renderer().get_active_mode();
    let initial_cfg: RenderConfig = app.get_renderer().get_config();
    let _: bool = state.get_route().set(ROUTE_RENDER.to_string());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = scroll_and_click_label(&mut app, "Hybrid");
    assert_eq!(state.get_render_mode_index().get_untracked(), 3);
    assert_eq!(app.get_renderer().get_active_mode(), initial_mode);
    assert_eq!(app.get_renderer().get_config(), initial_cfg);
    let _: FrameStats = scroll_and_click_label(&mut app, "Pulse Dirty Rect");
    let has_dirty_pulse: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(
                        scene_node.get_kind(),
                        NodeKind::Text(time_step) if time_step.contains("Surgical DIRTY_PAINT count: 1")
                    )
            })
        },
        false,
    );
    assert!(has_dirty_pulse);
    let _: bool = state.get_route().set(ROUTE_WINDOW.to_string());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let has_moved_monitor: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|target_node: &SceneNode| {
                target_node.get_alive()
                    && matches!(
                        target_node.get_kind(),
                        NodeKind::Text(token_val) if token_val == "System Events & Lifecycle Monitor"
                    )
            })
        },
        false,
    );
    assert!(!has_moved_monitor);
    let _: FrameStats = scroll_and_click_label(&mut app, "Copy to Clipboard");
    let has_clip_status: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node_entry: &SceneNode| {
                node_entry.get_alive()
                    && matches!(
                        node_entry.get_kind(),
                        NodeKind::Text(target_val) if target_val.contains("Clipboard (")
                    )
            })
        },
        false,
    );
    assert!(has_clip_status);
    let _: bool = state.get_demo_fps_cap_index().set(5);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.fps_limit(), None);
    assert_eq!(app.get_renderer().get_config(), initial_cfg);
}

#[test]
fn system_page_records_events_freeze_metrics_and_input_pad() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set(ROUTE_SYSTEM.to_string());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let count_before: u32 = state.get_system_event_count().get_untracked();
    let _: FrameStats = scroll_and_click_label(&mut app, "Sim Memory");
    let _: FrameStats = scroll_and_click_label(&mut app, "Sim Battery");
    assert!(state.get_system_event_count().get_untracked() >= count_before + 2);
    app.dispatch_system_event(SystemEvent::NetworkStatusChanged(NetworkStatus::Wifi));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        state
            .get_system_event_log()
            .get_untracked()
            .iter()
            .any(|line: &String| line.contains("Wifi"))
    );
    let has_freeze_card: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(
                        scene_node.get_kind(),
                        NodeKind::Text(time_step) if time_step == "PageRetention::Freeze Lifecycle Monitor"
                    )
            })
        },
        false,
    );
    assert!(has_freeze_card);
    assert!(state.get_lifecycle_mounts().get_untracked() >= 1);
}

#[test]
fn automation_page_renders_ai_schema_v2_and_clean_anomaly_check() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: bool = state.get_route().set(ROUTE_AUTOMATION.to_string());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    #[cfg(any(debug_assertions, feature = "devtools"))]
    let expected_schema_marker: &str = "euv.ai.schema.v2";
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    let expected_schema_marker: &str = "stripped-in-release";
    let has_schema_marker: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(
                        scene_node.get_kind(),
                        NodeKind::Text(time_step) if time_step.contains(expected_schema_marker)
                    )
            })
        },
        false,
    );
    assert!(has_schema_marker);
    let _: FrameStats = scroll_and_click_label(&mut app, "Run Layout Anomaly Check");
    let anomaly_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|target_node: &&SceneNode| target_node.get_alive())
                .filter_map(|node_entry: &SceneNode| match node_entry.get_kind() {
                    NodeKind::Text(blend_factor)
                        if blend_factor.contains("Run #")
                            || blend_factor.contains("Clean")
                            || blend_factor.contains("anomaly") =>
                    {
                        Some(blend_factor.clone())
                    }
                    _ => None,
                })
                .collect()
        },
        Vec::new(),
    );
    assert!(
        anomaly_texts
            .iter()
            .any(|text_value: &String| text_value.contains("Clean — 0 layout anomalies detected")),
        "expected clean anomaly audit, got: {anomaly_texts:?}"
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Query Scene Nodes");
    let _: FrameStats = scroll_and_click_label(&mut app, "Click Sandbox Target");
    let has_sandbox_hit: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|item_count: &SceneNode| {
                item_count.get_alive()
                    && matches!(
                        item_count.get_kind(),
                        NodeKind::Text(token_val) if token_val.contains("Sandbox Target Clicks: 1")
                    )
            })
        },
        false,
    );
    assert!(has_sandbox_hit);
}

fn find_ancestor_vertical_scroll_container(app: &App, start: NodeId) -> (NodeId, f32) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut cursor: Option<NodeId> = Some(start);
            while let Some(nid) = cursor {
                let Some(node) = tree.get_node(nid) else {
                    break;
                };
                if node.get_alive()
                    && tree.is_node_visible(nid)
                    && node.style_ref().get_layout().get_overflow() == Overflow::Scroll
                {
                    let lb: LayoutBox = node.get_layout_box();
                    let view_h: f32 = lb.get_content_bounds().get_height();
                    let content_h: f32 = lb.get_content_size().get_height();
                    let max_y: f32 = (content_h - view_h).max(0.0);
                    return (nid, max_y);
                }
                cursor = node.parent_id();
            }
            (NodeId::default(), 0.0)
        },
        (NodeId::default(), 0.0),
    )
}

fn read_node_scroll_y(app: &App, scroll_id: NodeId) -> f32 {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    )
}

fn dispatch_live_showcase_system_event(app: &mut App, step_idx: u32) {
    let cycle: u32 = step_idx / 6;
    match step_idx % 6 {
        0 => {
            let mut sample: DeviceMotionSample = DeviceMotionSample::default();
            sample.set_gravity_x((step_idx as f32) * 0.05);
            sample.set_gravity_y(9.80665 - ((step_idx % 10) as f32) * 0.02);
            app.dispatch_system_event(SystemEvent::DeviceMotion(sample));
        }
        1 => {
            let net: NetworkStatus = if cycle.is_multiple_of(2) {
                NetworkStatus::Wifi
            } else {
                NetworkStatus::Cellular
            };
            app.dispatch_system_event(SystemEvent::NetworkStatusChanged(net));
        }
        2 => {
            let pressure: MemoryPressure = if cycle.is_multiple_of(2) {
                MemoryPressure::Warning
            } else {
                MemoryPressure::Normal
            };
            app.dispatch_system_event(SystemEvent::MemoryWarning(pressure));
        }
        3 => {
            app.dispatch_system_event(SystemEvent::LowPowerModeChanged(cycle.is_multiple_of(2)));
        }
        4 => {
            app.dispatch_system_event(SystemEvent::ClipboardChanged);
        }
        _ => {
            let orient: ScreenOrientation = if cycle.is_multiple_of(2) {
                ScreenOrientation::Portrait
            } else {
                ScreenOrientation::Landscape
            };
            app.dispatch_system_event(SystemEvent::OrientationChanged(orient));
        }
    }
}

fn find_system_log_box_and_slots(app: &App) -> (NodeId, Point, Vec<NodeId>) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(content) = node.get_kind()
                    && content.starts_with("#")
                    && let Some(parent_id) = node.parent_id()
                {
                    let slots: Vec<NodeId> = tree.children_iter(parent_id).collect();
                    let bounds: Rect = tree
                        .node_screen_bounds(nid)
                        .unwrap_or_else(|| node.get_layout_box().get_bounds());
                    let center: Point = Point::new(
                        bounds.get_x() + bounds.get_width() * 0.5,
                        bounds.get_y() + bounds.get_height() * 0.5,
                    );
                    return (parent_id, center, slots);
                }
            }
            (NodeId::default(), Point::new(-1.0, -1.0), Vec::new())
        },
        (NodeId::default(), Point::new(-1.0, -1.0), Vec::new()),
    )
}

#[test]
fn system_page_scrolls_smoothly_under_rapid_live_system_events_on_desktop_and_mobile() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform(PlatformKind::MacOs, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set(ROUTE_SYSTEM.to_string());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    dispatch_live_showcase_system_event(&mut app, 0);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let (desktop_log_box, desktop_log_pt, desktop_slots_before): (NodeId, Point, Vec<NodeId>) =
        find_system_log_box_and_slots(&app);
    assert!(desktop_log_pt.get_x() >= 0.0);
    assert!(!desktop_slots_before.is_empty());
    let (desktop_scroll, desktop_max_y): (NodeId, f32) =
        find_ancestor_vertical_scroll_container(&app, desktop_log_box);
    assert!(
        desktop_max_y > 40.0,
        "expected scrollable desktop /system page, got max_y={desktop_max_y}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(desktop_log_pt.get_x(), desktop_log_pt.get_y()),
    ));
    let mut prev_desktop_y: f32 = read_node_scroll_y(&app, desktop_scroll);
    for step_idx in 1..=60u32 {
        dispatch_live_showcase_system_event(&mut app, step_idx);
        if step_idx % 2 == 1 {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 28.0)));
        }
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_node_scroll_y(&app, desktop_scroll);
        assert!(
            cur_y + 0.5 >= prev_desktop_y,
            "desktop /system scroll regressed at step {step_idx}: {prev_desktop_y} -> {cur_y}"
        );
        prev_desktop_y = cur_y;
    }
    let desktop_slots_after: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_iter(desktop_log_box).collect(),
        Vec::new(),
    );
    assert_eq!(desktop_slots_after, desktop_slots_before);
    assert!(
        prev_desktop_y >= (desktop_max_y * 0.7).min(120.0),
        "desktop /system scroll did not advance: final={prev_desktop_y}, max_y={desktop_max_y}"
    );
    assert!(state.get_system_event_count().get_untracked() >= 60);
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let desktop_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    assert_eq!(
        desktop_report.get_error_count(),
        0,
        "desktop /system audit errors: {:?}",
        desktop_report.get_findings()
    );
    ReactiveRuntime::reset();
    let (mut mobile_app, mobile_state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform(PlatformKind::Ios, RenderMode::Software).unwrap();
    let mwid: WindowId = mobile_app.get_window_state().get_id();
    mobile_app.queue_window_command(WindowCommand::SetSize(mwid, 390, 844));
    mobile_app.dispatch_window_event(WindowEvent::Resized(mwid, 390, 844, 2.0));
    let _: FrameStats = mobile_app.step_frame().unwrap();
    let _: bool = mobile_state.get_route().set(ROUTE_SYSTEM.to_string());
    for _ in 0..20 {
        let _: FrameStats = mobile_app.step_game_frame(1.0 / 60.0).unwrap();
    }
    dispatch_live_showcase_system_event(&mut mobile_app, 0);
    dispatch_live_showcase_system_event(&mut mobile_app, 1);
    let _: FrameStats = mobile_app.step_game_frame(1.0 / 60.0).unwrap();
    let (mobile_log_box, mobile_log_pt, mobile_slots_before): (NodeId, Point, Vec<NodeId>) =
        find_system_log_box_and_slots(&mobile_app);
    assert!(mobile_log_pt.get_x() >= 0.0);
    assert!(!mobile_slots_before.is_empty());
    let (mobile_scroll, mobile_max_y): (NodeId, f32) =
        find_ancestor_vertical_scroll_container(&mobile_app, mobile_log_box);
    assert!(
        mobile_max_y > 200.0,
        "expected scrollable mobile /system page, got max_y={mobile_max_y}"
    );
    mobile_app.dispatch_window_event(WindowEvent::PointerDown(
        mwid,
        PointerEvent::touch(7, mobile_log_pt.get_x(), mobile_log_pt.get_y()),
    ));
    for pre_idx in 2..=4u32 {
        dispatch_live_showcase_system_event(&mut mobile_app, pre_idx);
    }
    let _: FrameStats = mobile_app.step_game_frame(1.0 / 60.0).unwrap();
    let mut touch_y: f32 = mobile_log_pt.get_y();
    let mut prev_mobile_y: f32 = read_node_scroll_y(&mobile_app, mobile_scroll);
    for step_idx in 5..=34u32 {
        dispatch_live_showcase_system_event(&mut mobile_app, step_idx);
        touch_y -= 9.0;
        mobile_app.dispatch_window_event(WindowEvent::PointerMove(
            mwid,
            PointerEvent::touch(7, mobile_log_pt.get_x(), touch_y),
        ));
        let _: FrameStats = mobile_app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_node_scroll_y(&mobile_app, mobile_scroll);
        assert!(cur_y + 0.5 >= prev_mobile_y);
        prev_mobile_y = cur_y;
    }
    assert_eq!(
        mobile_app.active_gesture(),
        ActiveGesture::VerticalScroll(mobile_scroll)
    );
    assert!(prev_mobile_y > 180.0);
    mobile_app.dispatch_window_event(WindowEvent::PointerUp(
        mwid,
        PointerEvent::touch(7, mobile_log_pt.get_x(), touch_y),
    ));
    let release_y: f32 = read_node_scroll_y(&mobile_app, mobile_scroll);
    let mut prev_fling_y: f32 = release_y;
    for step_idx in 35..=55u32 {
        dispatch_live_showcase_system_event(&mut mobile_app, step_idx);
        let _: FrameStats = mobile_app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_node_scroll_y(&mobile_app, mobile_scroll);
        assert!(cur_y + 0.5 >= prev_fling_y);
        prev_fling_y = cur_y;
    }
    assert!(prev_fling_y > release_y + 10.0);
    let mobile_slots_after: Vec<NodeId> = mobile_app.get_scene().with_read(
        |tree: &SceneTree| tree.children_iter(mobile_log_box).collect(),
        Vec::new(),
    );
    assert_eq!(mobile_slots_after, mobile_slots_before);
    let mobile_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&mobile_app, &audit_cfg);
    assert_eq!(
        mobile_report.get_error_count(),
        0,
        "mobile /system audit errors: {:?}",
        mobile_report.get_findings()
    );
    ReactiveRuntime::reset();
}

#[test]
fn example_guest_app_host_parity_updater_sync_and_settings_history_ui_audit() {
    ReactiveRuntime::reset();
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(2.0)
        .set_platform_name("macos".to_string())
        .set_host_arch("aarch64".to_string())
        .set_host_is_simulator(false)
        .set_locale("en-US".to_string())
        .set_app_version("0.75.9".to_string());
    let mut guest: ExampleGuestApp = ExampleGuestApp::init(init);
    assert_eq!(PlatformKind::current(), PlatformKind::MacOs);
    assert_eq!(ReleaseTarget::current().label(), "MacOs aarch64");
    let mut snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap.set_current_version("0.75.9".to_string());
    let mut hist_github: GuestVersionHistoryEntry = GuestVersionHistoryEntry::default();
    let _: &mut GuestVersionHistoryEntry = hist_github
        .set_version("0.75.9".to_string())
        .set_sha256("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string())
        .set_source(GUEST_SOURCE_GITHUB.to_string())
        .set_size_bytes(2_097_152)
        .set_active(true);
    let mut hist_proxy: GuestVersionHistoryEntry = GuestVersionHistoryEntry::default();
    let _: &mut GuestVersionHistoryEntry = hist_proxy
        .set_version("0.75.8".to_string())
        .set_sha256("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_string())
        .set_source(GUEST_SOURCE_PROXY.to_string())
        .set_source_url("http://127.0.0.1:8787".to_string())
        .set_size_bytes(1_887_436)
        .set_active(false);
    let _: &mut ReleaseUpdateSnapshot = snap
        .set_full_app_wasm_active(true)
        .set_active_source(GUEST_SOURCE_GITHUB.to_string())
        .set_active_sha256(hist_github.get_sha256().clone())
        .set_version_history(vec![hist_github, hist_proxy]);
    let mut live: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = live
        .set_connected(true)
        .set_server_url("http://127.0.0.1:8787".to_string());
    let sync_state: GuestUpdaterSyncState = GuestUpdaterSyncState::new(snap.clone(), live);
    let payload: Vec<u8> = sync_state.encode_json().unwrap();
    guest.handle_event(GuestHostEvent::Custom {
        channel: GUEST_CHANNEL_UPDATER_SYNC.to_string(),
        payload,
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: ROUTE_SETTINGS.as_bytes().to_vec(),
    });
    let mut dl: DisplayList = DisplayList::default();
    assert!(guest.render(1280.0, 800.0, 2.0, &mut dl));
    assert!(!dl.get_commands().is_empty());
    PlatformKind::clear_guest_host_platform();
    ReleaseTarget::clear_guest_host_target();
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 1.0).unwrap();
    let _: bool = state.get_release_update_snapshot().set(snap);
    let _: bool = state.get_route().set(ROUTE_SETTINGS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..40 {
        if !app.has_active_animations() {
            break;
        }
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    assert_eq!(
        report.get_error_count(),
        0,
        "unified settings history UI audit errors: {:?}",
        report.get_findings()
    );
    ReactiveRuntime::reset();
}
