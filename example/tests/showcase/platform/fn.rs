use super::*;

#[test]
fn platform_routes_mount_with_zero_panics_and_zero_horizontal_overflow_at_390_and_1920() {
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_for_platform(PlatformKind::MacOs, RenderMode::Auto).unwrap();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: bool = state.get_route().set(ROUTE_AUTOMATION.to_string());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let has_schema_v2: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(
                        scene_node.get_kind(),
                        NodeKind::Text(time_step) if time_step.contains("euv.ai.schema.v2")
                    )
            })
        },
        false,
    );
    assert!(has_schema_v2);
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
