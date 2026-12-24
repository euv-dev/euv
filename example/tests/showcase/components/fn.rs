use super::*;

fn navigate_and_settle(app: &mut App, state: &ShowcaseState, route: &str) {
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(route.to_string());
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
}

fn collect_horizontal_overflows(app: &App, vw: f32) -> Vec<(f32, f32, String)> {
    app.get_scene().with_read(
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
                        if pnode.get_style().get_layout().get_overflow() == Overflow::Scroll
                            && pb.get_width() > 0.0
                            && pb.right() <= vw + 1.5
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
                if rect_bounds.get_width() > 0.0 && rect_bounds.right() > vw + 1.5 {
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
    )
}

#[test]
fn component_pages_mount_with_zero_panics_and_zero_horizontal_overflow_at_390_and_1920() {
    let routes: [&str; 6] = [
        ROUTE_FORMS,
        ROUTE_CONTROLS,
        ROUTE_DATA,
        ROUTE_DISPLAY,
        ROUTE_OVERLAYS,
        ROUTE_LAB,
    ];
    let sizes: [(u32, u32); 2] = [(390, 844), (1920, 1080)];
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    for (vw, vh) in sizes.into_iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        for route in routes.iter() {
            let _: bool = state.get_route().set_if_changed((*route).to_string());
            for _ in 0..20 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            let stats: FrameStats = app.step_frame().unwrap();
            assert_ne!(stats.get_frame_hash(), 0);
            let overflows: Vec<(f32, f32, String)> = collect_horizontal_overflows(&app, vw as f32);
            assert!(
                overflows.is_empty(),
                "route `{route}` overflowed horizontally at {vw}x{vh}: {overflows:?}"
            );
        }
    }
}

#[test]
fn forms_page_interactions_toggle_switch_pin_and_validation() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    navigate_and_settle(&mut app, &state, ROUTE_FORMS);
    let before_hw: bool = state.get_hardware_accel().get_untracked();
    let _: FrameStats = scroll_and_click_label(&mut app, FORMS_SWITCH_HW_LABEL);
    assert_eq!(state.get_hardware_accel().get_untracked(), !before_hw);
    let before_pin: bool = state.get_pin_toggled().get_untracked();
    let _: FrameStats = scroll_and_click_label(&mut app, FORMS_PIN_LABEL);
    assert_eq!(state.get_pin_toggled().get_untracked(), !before_pin);
    let _: FrameStats = scroll_and_click_label(&mut app, FORMS_BTN_FIX_EMAIL);
    let has_valid: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().enumerate().any(|(idx, scene_node): (usize, &SceneNode)| {
                let nid: NodeId = NodeId::new(idx as u32, scene_node.get_generation());
                scene_node.get_alive()
                    && tree.is_node_visible(nid)
                    && matches!(scene_node.get_kind(), NodeKind::Text(time_step) if time_step.contains(FORMS_STATUS_VALID))
            })
        },
        false,
    );
    assert!(has_valid);
}

#[test]
fn controls_page_interactions_switch_tabs_loading_and_steps() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    navigate_and_settle(&mut app, &state, ROUTE_CONTROLS);
    let _: FrameStats = scroll_and_click_label(&mut app, CONTROLS_TAB_GRAPHICS);
    assert_eq!(state.get_active_tab().get_untracked(), 1);
    let _: FrameStats = scroll_and_click_label(&mut app, CONTROLS_BTN_LOADING_TOGGLE);
    let shows_loading: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().enumerate().any(|(idx, scene_node): (usize, &SceneNode)| {
                let nid: NodeId = NodeId::new(idx as u32, scene_node.get_generation());
                scene_node.get_alive()
                    && tree.is_node_visible(nid)
                    && matches!(scene_node.get_kind(), NodeKind::Text(time_step) if time_step.contains(CONTROLS_LOADING_ACTIVE))
            })
        },
        false,
    );
    assert!(shows_loading);
    let step_before: usize = state.get_step_index().get_untracked();
    let _: FrameStats = scroll_and_click_label(&mut app, CONTROLS_BTN_NEXT_STEP);
    assert_eq!(
        state.get_step_index().get_untracked(),
        (step_before + 1).min(2)
    );
}

#[test]
fn data_page_interactions_sort_datatable_and_scroll_100k_virtual_list() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    navigate_and_settle(&mut app, &state, ROUTE_DATA);
    let prev_y: f32 = state.get_list_scroll_y().get_untracked();
    let _: FrameStats = click_label(&mut app, DATA_BTN_SCROLL_DOWN);
    assert!((state.get_list_scroll_y().get_untracked() - (prev_y + 160.0)).abs() < 0.01);
    let _: FrameStats = click_label(&mut app, DATA_BTN_SCROLL_TOP);
    assert!(state.get_list_scroll_y().get_untracked().abs() < 0.01);
    let sort_before: bool = state.get_lab_table_sort_asc().get_untracked();
    let _: FrameStats = scroll_and_click_label(&mut app, "Toggle Sort (A-Z / Z-A)");
    assert_eq!(state.get_lab_table_sort_asc().get_untracked(), !sort_before);
}

#[test]
fn display_page_interactions_open_hover_card_and_toggle_collapsible() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    navigate_and_settle(&mut app, &state, ROUTE_DISPLAY);
    let _: FrameStats = click_label(&mut app, DISPLAY_HOVER_TRIGGER);
    assert!(state.get_hover_card_open().get_untracked());
    let before_open: bool = state.get_collapsible_open().get_untracked();
    let _: FrameStats = scroll_and_click_label(&mut app, DISPLAY_COLLAPSE_TITLE);
    assert_eq!(state.get_collapsible_open().get_untracked(), !before_open);
}

#[test]
fn overlays_page_lazy_mounts_portals_on_open_and_launches_command_palette() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    navigate_and_settle(&mut app, &state, ROUTE_OVERLAYS);
    let has_eager_modal: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(scene_node.get_kind(), NodeKind::Text(time_step) if time_step == OVERLAYS_MODAL_TITLE || time_step == OVERLAYS_DRAWER_TITLE || time_step == OVERLAYS_SHEET_TITLE)
            })
        },
        false,
    );
    assert!(!has_eager_modal);
    let _: FrameStats = click_label(&mut app, OVERLAYS_BTN_OPEN_MODAL);
    assert!(state.get_modal_open().get_untracked());
    let _: FrameStats = click_label(&mut app, OVERLAYS_BTN_CLOSE_MODAL);
    assert!(!state.get_modal_open().get_untracked());
    let _: FrameStats = click_label(&mut app, OVERLAYS_BTN_TOGGLE_DRAWER);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_drawer_open().get_untracked());
    let _: FrameStats = click_label(&mut app, OVERLAYS_BTN_CLOSE_DRAWER);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!state.get_drawer_open().get_untracked());
    let _: FrameStats = click_label(&mut app, OVERLAYS_BTN_TOGGLE_SHEET);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_sheet_open().get_untracked());
    let _: FrameStats = click_label(&mut app, OVERLAYS_BTN_CLOSE_SHEET);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!state.get_sheet_open().get_untracked());
    let _: FrameStats = click_label(&mut app, OVERLAYS_BTN_CMD_PALETTE);
    assert!(state.get_cmd_palette_open().get_untracked());
    assert!(EuvOverlayStack::dismiss_top());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_cmd_palette_open().get_untracked());
}

#[test]
fn lab_page_omits_ai_bridge_and_persists_architecture_rtl_and_counter() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    navigate_and_settle(&mut app, &state, ROUTE_LAB);
    let has_ai_bridge_text: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().enumerate().any(|(idx, scene_node): (usize, &SceneNode)| {
                let nid: NodeId = NodeId::new(idx as u32, scene_node.get_generation());
                scene_node.get_alive()
                    && tree.is_node_visible(nid)
                    && matches!(scene_node.get_kind(), NodeKind::Text(time_step) if time_step.contains("AI Schema") || time_step.contains("Refresh AI Telemetry"))
            })
        },
        false,
    );
    assert!(!has_ai_bridge_text);
    let _: FrameStats = click_label(&mut app, LAB_NAV_ARCH_LABEL);
    assert_eq!(state.get_lab_nav_menu_active().get_untracked(), Some(0));
    let rtl_before: bool = state.get_lab_rtl_mode().get_untracked();
    let _: FrameStats = scroll_and_click_label(&mut app, LAB_SWITCH_RTL);
    assert_eq!(state.get_lab_rtl_mode().get_untracked(), !rtl_before);
    let cnt_before: u32 = state.get_lab_resize_preserve_count().get_untracked();
    let _: FrameStats = scroll_and_click_label(&mut app, LAB_BTN_PRESERVE);
    assert_eq!(
        state.get_lab_resize_preserve_count().get_untracked(),
        cnt_before + 1
    );
}

#[test]
fn lab_page_bind_children_rebuilds_use_live_theme_after_mode_switch() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    navigate_and_settle(&mut app, &state, ROUTE_LAB);
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let active_tok: ThemeTokens =
        ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let expected_fg: Color = active_tok.get_palette().get_foreground();
    let _: bool = {
        if let Some(mut updated_value) = (state.get_lab_block_scroll_chain()).try_get_untracked() {
            {
                let item_val: &mut bool = &mut updated_value;
                *item_val = !*item_val;
            }
            (state.get_lab_block_scroll_chain()).set(updated_value)
        } else {
            false
        }
    };
    let _: bool = {
        if let Some(mut updated_value) = (state.get_lab_rtl_mode()).try_get_untracked() {
            {
                let tex_v: &mut bool = &mut updated_value;
                *tex_v = !*tex_v;
            }
            (state.get_lab_rtl_mode()).set(updated_value)
        } else {
            false
        }
    };
    let _: FrameStats = app.step_frame().unwrap();
    let (nested_fg, dir_fg): (Option<Color>, Option<Color>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_nested: Option<Color> = None;
            let mut found_dir: Option<Color> = None;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(blend_factor) = item_count.get_kind() {
                    if blend_factor.starts_with("Nested Scroll Row #1") {
                        found_nested = Some(item_count.style_ref().get_text().get_color());
                    } else if blend_factor.starts_with("Direction preview (") {
                        found_dir = Some(item_count.style_ref().get_text().get_color());
                    }
                }
            }
            (found_nested, found_dir)
        },
        (None, None),
    );
    assert_eq!(nested_fg, Some(expected_fg));
    assert_eq!(dir_fg, Some(expected_fg));
}

#[test]
fn settings_page_and_preference_signals_mount_and_reset_cleanly() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    assert!(state.get_auto_hide_chrome().get_untracked());
    assert!(state.get_show_fps_hud().get_untracked());
    assert!(state.get_swipe_routing().get_untracked());
    assert!(!state.get_reduced_motion().get_untracked());
    assert_eq!(PROJECT_GITHUB_URL, "https://github.com/euv-dev/euv");
    assert_eq!(ROUTE_SETTINGS, "/settings");
    assert_eq!(
        ShowcaseState::breadcrumb_for_route(ROUTE_SETTINGS),
        "Settings"
    );
    let _: bool = state.get_auto_hide_chrome().set(false);
    let _: bool = state.get_show_fps_hud().set(false);
    let _: bool = state.get_swipe_routing().set(false);
    let _: bool = state.get_reduced_motion().set(true);
    assert!(!state.get_auto_hide_chrome().get_untracked());
    assert!(!state.get_show_fps_hud().get_untracked());
    assert!(!state.get_swipe_routing().get_untracked());
    assert!(state.get_reduced_motion().get_untracked());
    state.reset_preferences_to_defaults();
    assert!(state.get_auto_hide_chrome().get_untracked());
    assert!(state.get_show_fps_hud().get_untracked());
    assert!(state.get_swipe_routing().get_untracked());
    assert!(!state.get_reduced_motion().get_untracked());
    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
}

#[test]
fn settings_page_syncs_mode_and_scheme_with_topbar_live_and_across_freeze_resume() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let find_segmented_bg: fn(&App, &str) -> Option<Color> =
        |app_ref: &App, label: &str| -> Option<Color> {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if !tree.is_node_visible(nid) {
                            continue;
                        }
                        if let NodeKind::Text(txt) = node.get_kind()
                            && txt == label
                            && let Some(tab_id) = node.parent_id()
                            && let Some(tab_node) = tree.get_node(tab_id)
                            && let Some(list_id) = tab_node.parent_id()
                            && let Some(list_node) = tree.get_node(list_id)
                            && list_node.a11y_props_ref().is_some_and(|a11y: &A11yProps| {
                                a11y.get_role() == A11yRole::TabList
                            })
                        {
                            return tab_node.style_ref().paint_ref().background_color();
                        }
                    }
                    None
                },
                None,
            )
        };
    let find_visible_text: fn(&App, &str) -> bool = |app_ref: &App, needle: &str| -> bool {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt == needle
                    {
                        return true;
                    }
                }
                false
            },
            false,
        )
    };
    state.toggle_theme_mode();
    state.next_scheme();
    let _: FrameStats = app.step_frame().unwrap();
    let dark_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
    let dark_tokens: ThemeTokens = ThemeTokens::resolve(dark_scheme, ThemeMode::Dark);
    let expected_active_dark_bg: Color = dark_tokens
        .get_palette()
        .interaction_colors(InteractionRole::SegmentedPill, true, false, false)
        .get_bg();
    assert_eq!(
        find_segmented_bg(&app, "Dark"),
        Some(expected_active_dark_bg)
    );
    assert!(find_visible_text(&app, scheme_display_label(dark_scheme)));
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    state.toggle_theme_mode();
    state.next_scheme();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let light_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
    let light_tokens: ThemeTokens = ThemeTokens::resolve(light_scheme, ThemeMode::Light);
    let expected_active_light_bg: Color = light_tokens
        .get_palette()
        .interaction_colors(InteractionRole::SegmentedPill, true, false, false)
        .get_bg();
    assert_eq!(
        find_segmented_bg(&app, "Light"),
        Some(expected_active_light_bg)
    );
    assert!(find_visible_text(&app, scheme_display_label(light_scheme)));
    ReactiveRuntime::reset();
}

#[test]
fn settings_navbar_mode_toggle_updates_active_theme_with_consistent_transition_across_triggers() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(false);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let mut audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: &mut UiAnomalyAuditConfig = audit_cfg.set_check_display_list_z_order(true);
    fn inspect_segment(
        app_ref: &App,
        label: &str,
    ) -> Option<(Option<Color>, Color, FontWeight, Option<bool>)> {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt == label
                        && let Some(tab_id) = node.parent_id()
                        && let Some(tab_node) = tree.get_node(tab_id)
                        && let Some(list_id) = tab_node.parent_id()
                        && let Some(list_node) = tree.get_node(list_id)
                        && list_node
                            .a11y_props_ref()
                            .is_some_and(|a11y: &A11yProps| a11y.get_role() == A11yRole::TabList)
                    {
                        return Some((
                            tab_node.style_ref().paint_ref().background_color(),
                            node.style_ref().get_text().get_color(),
                            node.style_ref().get_text().get_weight(),
                            tab_node
                                .a11y_props_ref()
                                .and_then(|a11y: &A11yProps| a11y.checked_state()),
                        ));
                    }
                }
                None
            },
            None,
        )
    }
    let find_visible_text: fn(&App, &str) -> bool = |app_ref: &App, needle: &str| -> bool {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt.contains(needle)
                    {
                        return true;
                    }
                }
                false
            },
            false,
        )
    };
    let settle_animations: fn(&mut App) = |app_ref: &mut App| {
        for _ in 0..24 {
            let _: FrameStats = app_ref.step_game_frame(1.0 / 60.0).unwrap();
        }
        assert!(!app_ref.has_active_animations());
    };
    for (vw, vh) in [(1280_u32, 800_u32), (390_u32, 844_u32)].into_iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
        settle_animations(&mut app);
        let init_mode: ThemeMode = state.get_theme().get_mode().get_untracked();
        assert_eq!(init_mode, ThemeMode::Light);
        let mode_btn_pt: Point = find_a11y_center(&app, BTN_MODE_A11Y);
        assert!(mode_btn_pt.get_x() >= 0.0);
        let _: FrameStats = click_at(&mut app, mode_btn_pt);
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Dark
        );
        assert!(app.has_active_animations());
        let cur_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
        let dark_pill: SurfaceColors = ThemeTokens::resolve(cur_scheme, ThemeMode::Dark)
            .get_palette()
            .interaction_colors(InteractionRole::SegmentedPill, true, false, false);
        let dark_seg: (Option<Color>, Color, FontWeight, Option<bool>) =
            inspect_segment(&app, MODE_DARK_STR).unwrap();
        let light_seg: (Option<Color>, Color, FontWeight, Option<bool>) =
            inspect_segment(&app, MODE_LIGHT_STR).unwrap();
        let sys_seg: (Option<Color>, Color, FontWeight, Option<bool>) =
            inspect_segment(&app, MODE_SYSTEM_STR).unwrap();
        assert_eq!(dark_seg.0, Some(dark_pill.get_bg()));
        assert_eq!(dark_seg.1, dark_pill.get_fg());
        assert_eq!(dark_seg.2, FontWeight::SemiBold);
        assert_eq!(dark_seg.3, Some(true));
        assert_eq!(light_seg.0, Some(COLOR_TRANSPARENT));
        assert_eq!(light_seg.2, FontWeight::Medium);
        assert_eq!(light_seg.3, Some(false));
        assert_eq!(sys_seg.0, Some(COLOR_TRANSPARENT));
        assert_eq!(sys_seg.3, Some(false));
        let mid_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert_eq!(
            mid_report.get_error_count(),
            0,
            "mid-transition auditor errors at {vw}x{vh}: {:?}",
            mid_report.get_findings()
        );
        settle_animations(&mut app);
        let settled_dark_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert_eq!(
            settled_dark_report.get_error_count(),
            0,
            "settled dark auditor errors at {vw}x{vh}: {:?}",
            settled_dark_report.get_findings()
        );
        let light_tab_pt: Point = find_a11y_center(&app, MODE_LIGHT_STR);
        assert!(light_tab_pt.get_x() >= 0.0);
        let _: FrameStats = click_at(&mut app, light_tab_pt);
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Light
        );
        assert!(app.has_active_animations());
        let light_pill: SurfaceColors = ThemeTokens::resolve(cur_scheme, ThemeMode::Light)
            .get_palette()
            .interaction_colors(InteractionRole::SegmentedPill, true, false, false);
        let light_seg_after: (Option<Color>, Color, FontWeight, Option<bool>) =
            inspect_segment(&app, MODE_LIGHT_STR).unwrap();
        let dark_seg_after: (Option<Color>, Color, FontWeight, Option<bool>) =
            inspect_segment(&app, MODE_DARK_STR).unwrap();
        assert_eq!(light_seg_after.0, Some(light_pill.get_bg()));
        assert_eq!(light_seg_after.1, light_pill.get_fg());
        assert_eq!(light_seg_after.2, FontWeight::SemiBold);
        assert_eq!(light_seg_after.3, Some(true));
        assert_eq!(dark_seg_after.0, Some(COLOR_TRANSPARENT));
        assert_eq!(dark_seg_after.2, FontWeight::Medium);
        assert_eq!(dark_seg_after.3, Some(false));
        settle_animations(&mut app);
    }
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let sys_tab_pt: Point = find_a11y_center(&app, MODE_SYSTEM_STR);
    assert!(sys_tab_pt.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, sys_tab_pt);
    assert_eq!(
        inspect_segment(&app, MODE_SYSTEM_STR).unwrap().3,
        Some(true)
    );
    settle_animations(&mut app);
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_eq!(
        inspect_segment(&app, MODE_SYSTEM_STR).unwrap().3,
        Some(true)
    );
    settle_animations(&mut app);
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Light));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    assert_eq!(
        inspect_segment(&app, MODE_SYSTEM_STR).unwrap().3,
        Some(true)
    );
    settle_animations(&mut app);
    let mode_btn_sys: Point = find_a11y_center(&app, BTN_MODE_A11Y);
    let _: FrameStats = click_at(&mut app, mode_btn_sys);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert!(app.has_active_animations());
    assert_eq!(inspect_segment(&app, MODE_DARK_STR).unwrap().3, Some(true));
    assert_eq!(
        inspect_segment(&app, MODE_SYSTEM_STR).unwrap().3,
        Some(false)
    );
    settle_animations(&mut app);
    let palette_btn_pt: Point = find_a11y_center(&app, BTN_SCHEME_A11Y);
    assert!(palette_btn_pt.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, palette_btn_pt);
    assert!(app.has_active_animations());
    let material_pt: Point = find_a11y_center(&app, "Material");
    assert!(material_pt.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, material_pt);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        DesignScheme::Material
    );
    assert!(app.has_active_animations());
    assert!(find_visible_text(
        &app,
        scheme_display_label(DesignScheme::Material)
    ));
    settle_animations(&mut app);
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    settle_animations(&mut app);
    let mode_btn_away: Point = find_a11y_center(&app, BTN_MODE_A11Y);
    let _: FrameStats = click_at(&mut app, mode_btn_away);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    settle_animations(&mut app);
    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    settle_animations(&mut app);
    assert_eq!(inspect_segment(&app, MODE_LIGHT_STR).unwrap().3, Some(true));
    assert_eq!(inspect_segment(&app, MODE_DARK_STR).unwrap().3, Some(false));
    let _: bool = state.get_route().set_if_changed(ROUTE_THEMES.to_string());
    settle_animations(&mut app);
    let mode_btn_themes: Point = find_a11y_center(&app, BTN_MODE_A11Y);
    let _: FrameStats = click_at(&mut app, mode_btn_themes);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert!(app.has_active_animations());
    assert!(find_visible_text(&app, "(Dark)"));
    settle_animations(&mut app);
    let themes_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    assert_eq!(
        themes_report.get_error_count(),
        0,
        "/themes dark auditor errors: {:?}",
        themes_report.get_findings()
    );
    ReactiveRuntime::reset();
}
