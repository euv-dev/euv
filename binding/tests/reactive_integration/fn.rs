use super::*;

fn read_scroll_offset(app: &App, id: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset())
                .unwrap_or_default()
        },
        Point::default(),
    )
}

fn read_node_center(app: &App, id: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree.node_screen_bounds(id).unwrap_or_default();
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    )
}

fn find_label_center(app: &App, label: &str) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for node in tree.get_nodes().iter() {
                if !node.get_alive() || node.get_style().get_layout().get_display() == Display::None
                {
                    continue;
                }
                if let NodeKind::Text(text) = node.get_kind()
                    && text.as_str() == label
                {
                    let rect_bounds: Rect = node.get_layout_box().get_bounds();
                    if rect_bounds.get_width() > 0.0 && rect_bounds.get_height() > 0.0 {
                        return Point::new(
                            rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                            rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                        );
                    }
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    )
}

fn click_text(app: &mut App, label: &str) -> FrameStats {
    let point_coords: Point = find_label_center(app, label);
    assert!(
        point_coords.get_x() >= 0.0 && point_coords.get_y() >= 0.0,
        "expected visible dynamic label `{label}`"
    );
    let wid: WindowId = app.get_window_state().get_id();
    let cursor_point: PointerEvent =
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, cursor_point));
    app.step_frame().unwrap()
}

fn make_headless_app() -> App {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).unwrap()
}

#[test]
fn background_freeze_suspends_logic_layout_paint_render_transitions_game_and_effects_across_120_frames()
 {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    app.set_telemetry_enabled(true);
    let wid: WindowId = app.get_window_state().get_id();
    let game_ticks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let game_renders: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let host: GameEngineHost = GameEngineHost::new(
        FreezeProbeGameScene {
            ticks: game_ticks.clone(),
            renders: game_renders.clone(),
        },
        1.0 / 60.0,
    );
    app.attach_game_host(host.clone());
    let active_sig: Signal<i32> = Signal::new(1);
    let frozen_page_sig: Signal<i32> = Signal::new(10);
    let active_effect_runs: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let frozen_effect_runs: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let bg_hook_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fg_hook_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let anim_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let frozen_scope_cell: Rc<Cell<Option<Scope>>> = Rc::new(Cell::new(None));
    let act_eff_c: Rc<Cell<u32>> = active_effect_runs.clone();
    let frz_eff_c: Rc<Cell<u32>> = frozen_effect_runs.clone();
    let bg_c: Rc<Cell<u32>> = bg_hook_count.clone();
    let fg_c: Rc<Cell<u32>> = fg_hook_count.clone();
    let anim_cell_c: Rc<Cell<NodeId>> = anim_node_cell.clone();
    let frz_scope_c: Rc<Cell<Option<Scope>>> = frozen_scope_cell.clone();
    let host_mount: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0)),
        );
        let _: Effect = Effect::new(move || {
            let _: i32 = active_sig.get();
            act_eff_c.set(act_eff_c.get().saturating_add(1));
        });
        let _: SystemEventSubscription = SystemEventSubscription::on_background(move || {
            bg_c.set(bg_c.get().saturating_add(1));
        });
        let _: SystemEventSubscription = SystemEventSubscription::on_foreground(move || {
            fg_c.set(fg_c.get().saturating_add(1));
        });
        let anim_card: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(40.0))
                .background(Color::hex(0x2563EB)),
        );
        anim_cell_c.set(anim_card);
        let viewport_node: NodeId = host_mount.mount_viewport(
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(120.0)),
        );
        let (inactive_scope, inactive_node): (Scope, NodeId) =
            Scope::run(move |_reactive_scope: Scope| {
                let _: Effect = Effect::new(move || {
                    let _: i32 = frozen_page_sig.get();
                    frz_eff_c.set(frz_eff_c.get().saturating_add(1));
                });
                let mut inner_ctx: Context = Context::current();
                inner_ctx.view(Style::default())
            });
        inactive_scope.freeze();
        frz_scope_c.set(Some(inactive_scope));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(inactive_node, inactive_scope);
                tree.start_transition(NodeTransition::route_slide_enter(anim_card, 120.0));
            },
            (),
        );
        ctx.append_many(root, &[anim_card, viewport_node, inactive_node]);
        root
    });
    let initial: FrameStats = app.step_game_frame(0.02).unwrap();
    assert!(!app.is_background_frozen());
    assert!(app.should_pump_frames());
    assert!(!app.is_platform_frame_pump_paused());
    assert!(initial.get_layout_nodes() > 0);
    assert!(initial.get_draw_commands() > 0);
    assert!(initial.get_pixels_shaded() > 0);
    assert_eq!(active_effect_runs.get(), 1);
    assert_eq!(frozen_effect_runs.get(), 1);
    let second: FrameStats = app.step_game_frame(0.02).unwrap();
    assert!(second.get_pixels_shaded() > 0);
    assert!(game_ticks.get() >= 1);
    assert!(game_renders.get() >= 1);
    let anim_node: NodeId = anim_node_cell.get();
    let opacity_before_bg: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(anim_node)
                .map(|scene_node: &SceneNode| scene_node.get_style().get_paint().get_opacity())
                .unwrap_or(0.0)
        },
        0.0,
    );
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    assert_eq!(bg_hook_count.get(), 1);
    assert_eq!(fg_hook_count.get(), 0);
    assert!(app.is_background_frozen());
    assert!(!app.should_pump_frames());
    assert!(app.is_platform_frame_pump_paused());
    assert!(!app.has_active_animations());
    assert_eq!(app.present_fps(), 0.0);
    assert!(app.is_idle());
    let clock_before_bg: u64 = app.get_context().elapsed_ms();
    let game_ticks_before_bg: u32 = game_ticks.get();
    let game_renders_before_bg: u32 = game_renders.get();
    let effect_runs_before_bg: u32 = active_effect_runs.get();
    let frozen_runs_before_bg: u32 = frozen_effect_runs.get();
    let hash_before_bg: u64 = second.get_frame_hash();
    for step_idx in 0_u32..60 {
        let _: bool = active_sig.set(100 + (step_idx as i32));
        let _: bool = frozen_page_sig.set(200 + (step_idx as i32));
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                Point::new(50.0, 50.0),
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        let node_style: FrameStats = app.step_frame().unwrap();
        let tel: FrameTelemetry = app.last_frame_telemetry();
        assert_eq!(node_style.get_layout_nodes(), 0);
        assert_eq!(node_style.get_draw_commands(), 0);
        assert_eq!(node_style.get_draw_batches(), 0);
        assert_eq!(node_style.get_pixels_shaded(), 0);
        assert_eq!(node_style.get_frame_hash(), hash_before_bg);
        assert!(tel.get_is_idle());
        assert_eq!(tel.get_present_fps(), 0.0);
        assert_eq!(tel.get_layout_nodes(), 0);
        assert_eq!(tel.get_draw_commands(), 0);
        assert_eq!(tel.get_pixels_shaded(), 0);
        assert_eq!(tel.get_dirty_area_ratio(), 0.0);
    }
    for _ in 0_u32..60 {
        let active_style: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert_eq!(active_style.get_layout_nodes(), 0);
        assert_eq!(active_style.get_draw_commands(), 0);
        assert_eq!(active_style.get_draw_batches(), 0);
        assert_eq!(active_style.get_pixels_shaded(), 0);
        assert_eq!(active_style.get_frame_hash(), hash_before_bg);
    }
    assert_eq!(active_effect_runs.get(), effect_runs_before_bg);
    assert_eq!(frozen_effect_runs.get(), frozen_runs_before_bg);
    assert_eq!(game_ticks.get(), game_ticks_before_bg);
    assert_eq!(game_renders.get(), game_renders_before_bg);
    assert_eq!(app.get_context().elapsed_ms(), clock_before_bg);
    let opacity_after_bg: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(anim_node)
                .map(|target_node: &SceneNode| target_node.get_style().get_paint().get_opacity())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!((opacity_after_bg - opacity_before_bg).abs() < 1e-6);
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
    assert_eq!(fg_hook_count.get(), 1);
    assert!(!app.is_background_frozen());
    assert!(app.should_pump_frames());
    assert!(!app.is_platform_frame_pump_paused());
    assert_eq!(active_effect_runs.get(), effect_runs_before_bg + 1);
    assert_eq!(frozen_effect_runs.get(), frozen_runs_before_bg);
    assert!(frozen_scope_cell.get().unwrap().is_frozen());
    let restore_stats: FrameStats = app.step_game_frame(300.0).unwrap();
    assert!(restore_stats.get_draw_commands() > 0);
    assert!(restore_stats.get_pixels_shaded() > 0);
    assert_eq!(app.get_context().elapsed_ms(), clock_before_bg);
    assert_eq!(game_ticks.get(), game_ticks_before_bg);
    let opacity_on_restore: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(anim_node)
                .map(|node_entry: &SceneNode| node_entry.get_style().get_paint().get_opacity())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!((opacity_on_restore - opacity_before_bg).abs() < 1e-6);
    let resumed_tick: FrameStats = app.step_game_frame(0.02).unwrap();
    assert!(resumed_tick.get_pixels_shaded() > 0);
    assert!(app.get_context().elapsed_ms() > clock_before_bg);
    assert!(game_ticks.get() > game_ticks_before_bg);
}

#[test]
fn fifty_cycle_rapid_exit_terminate_background_reentry_keeps_ui_100_percent_interactive() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let click_sig: Signal<u32> = Signal::new(0);
    let effect_runs: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let eff_c: Rc<Cell<u32>> = effect_runs.clone();
    let sc_c: Rc<Cell<NodeId>> = scroll_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let exit_ctx: Context = ctx.clone();
        let _: SystemEventSubscription = SystemEventSubscription::on_system_back(move || {
            exit_ctx.request_exit();
        });
        let _: Effect = Effect::new(move || {
            let _: u32 = click_sig.get();
            eff_c.set(eff_c.get().saturating_add(1));
        });
        let scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(320.0)),
        );
        let node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(60.0))
                .background(Color::hex(0x2563EB)),
        );
        ctx.on_click(node_id, move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = click_sig.try_get_untracked() {
                    {
                        let item_val: &mut u32 = &mut updated_value;
                        *item_val = item_val.saturating_add(1);
                    }
                    click_sig.set(updated_value)
                } else {
                    false
                }
            };
        });
        let spacer: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(1200.0)),
        );
        ctx.append_many(scroll, &[node_id, spacer]);
        sc_c.set(scroll);
        scroll
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(effect_runs.get(), 1);
    let scroll_id: NodeId = scroll_cell.get();
    for cycle in 0_u32..50 {
        let pid_base: u64 = u64::from(cycle) * 10 + 1;
        match cycle % 5 {
            0 => {
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    PointerEvent::new(
                        pid_base,
                        PointerDevice::Touch,
                        Point::new(80.0, 120.0),
                        PointerButton::Primary,
                        1.0,
                        Modifiers::default(),
                    ),
                ));
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::new(
                        pid_base,
                        PointerDevice::Touch,
                        Point::new(80.0, 90.0),
                        PointerButton::Primary,
                        1.0,
                        Modifiers::default(),
                    ),
                ));
                app.dispatch_system_event(SystemEvent::Inactive);
                app.dispatch_system_event(SystemEvent::Background);
                app.dispatch_system_event(SystemEvent::Foreground);
            }
            1 => {
                app.dispatch_system_event(SystemEvent::BackPressed);
                app.dispatch_window_event(WindowEvent::CloseRequested(wid));
                app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Resumed));
            }
            2 => {
                app.dispatch_system_event(SystemEvent::Background);
                app.dispatch_system_event(SystemEvent::Background);
                app.dispatch_system_event(SystemEvent::Disappear);
                app.dispatch_system_event(SystemEvent::Terminate);
                app.dispatch_system_event(SystemEvent::Background);
                app.dispatch_system_event(SystemEvent::Appear);
                app.dispatch_system_event(SystemEvent::Foreground);
            }
            3 => {
                app.dispatch_window_event(WindowEvent::Focused(wid, true));
                app.dispatch_system_event(SystemEvent::Background);
                app.dispatch_window_event(WindowEvent::Focused(wid, true));
            }
            _ => {
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    PointerEvent::new(
                        pid_base,
                        PointerDevice::Touch,
                        Point::new(80.0, 150.0),
                        PointerButton::Primary,
                        1.0,
                        Modifiers::default(),
                    ),
                ));
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::new(
                        pid_base,
                        PointerDevice::Touch,
                        Point::new(80.0, 110.0),
                        PointerButton::Primary,
                        1.0,
                        Modifiers::default(),
                    ),
                ));
                app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Paused));
                app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Terminated));
                app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Resumed));
            }
        }
        assert!(!app.is_background_frozen());
        assert!(app.get_running());
        assert!(app.should_pump_frames());
        assert_eq!(app.app_state(), AppState::Active);
        assert_eq!(app.active_gesture(), ActiveGesture::Idle);
        assert!(!app.get_context().get_exit_requested().get_untracked());
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(scroll_id, Point::new(0.0, 0.0));
            },
            (),
        );
        let _: FrameStats = app.step_frame().unwrap();
        let tap_pid: u64 = pid_base + 5;
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                tap_pid,
                PointerDevice::Touch,
                Point::new(60.0, 30.0),
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                tap_pid,
                PointerDevice::Touch,
                Point::new(60.0, 30.0),
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let expected_clicks: u32 = cycle + 1;
        assert_eq!(click_sig.get_untracked(), expected_clicks);
        assert_eq!(effect_runs.get(), expected_clicks + 1);
        let drag_pid: u64 = pid_base + 7;
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                drag_pid,
                PointerDevice::Touch,
                Point::new(120.0, 220.0),
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::new(
                drag_pid,
                PointerDevice::Touch,
                Point::new(120.0, 140.0),
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                drag_pid,
                PointerDevice::Touch,
                Point::new(120.0, 140.0),
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        let scroll_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y()
            },
            0.0,
        );
        assert!(scroll_y > 40.0);
        assert_eq!(click_sig.get_untracked(), expected_clicks);
    }
    assert_eq!(click_sig.get_untracked(), 50);
    assert_eq!(effect_runs.get(), 51);
}

#[test]
fn reactive_safe_area_delayed_atomic_island_and_immersive_fullscreen_commands() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let safe_updates: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fs_updates: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let safe_c: Rc<Cell<u32>> = safe_updates.clone();
    let fs_c: Rc<Cell<u32>> = fs_updates.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let safe_sig: Signal<SafeAreaInsets> = ctx.safe_area_signal();
        let fs_sig: Signal<bool> = ctx.immersive_fullscreen_signal();
        let _: Effect = Effect::new(move || {
            let _: SafeAreaInsets = safe_sig.get();
            safe_c.set(safe_c.get().saturating_add(1));
        });
        let _: Effect = Effect::new(move || {
            let _: bool = fs_sig.get();
            fs_c.set(fs_c.get().saturating_add(1));
        });
        ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::hex(0x0F172A)),
        )
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.safe_area_signal().get_untracked(),
        SafeAreaInsets::default()
    );
    assert_eq!(safe_updates.get(), 1);
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(fs_updates.get(), 1);
    let delayed: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, delayed));
    assert_eq!(app.get_context().safe_area(), delayed);
    assert_eq!(safe_updates.get(), 2);
    let relayout_stats: FrameStats = app.step_frame().unwrap();
    assert!(relayout_stats.get_layout_nodes() > 0);
    let island: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, island));
    assert_eq!(app.safe_area_signal().get_untracked(), island);
    assert_eq!(safe_updates.get(), 3);
    let malformed: SafeAreaInsets = SafeAreaInsets::new(-12.0, f32::NAN, 24.0, f32::INFINITY);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, malformed));
    assert_eq!(
        app.get_context().safe_area(),
        SafeAreaInsets::new(0.0, 0.0, 24.0, 0.0)
    );
    app.get_context().enter_immersive_fullscreen();
    app.get_context().enter_immersive_fullscreen();
    assert!(app.is_immersive_fullscreen());
    assert!(app.get_context().is_immersive_fullscreen());
    assert_eq!(fs_updates.get(), 2);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.get_window_state().get_fullscreen(),
        FullscreenMode::Borderless
    );
    app.get_context().exit_immersive_fullscreen();
    assert!(app.is_immersive_fullscreen());
    app.get_context().exit_immersive_fullscreen();
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(fs_updates.get(), 3);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.get_window_state().get_fullscreen(),
        FullscreenMode::Windowed
    );
    app.set_immersive_fullscreen(true);
    assert!(app.is_immersive_fullscreen());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.get_window_state().get_fullscreen(),
        FullscreenMode::Borderless
    );
    app.set_immersive_fullscreen(false);
    assert!(!app.is_immersive_fullscreen());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.get_window_state().get_fullscreen(),
        FullscreenMode::Windowed
    );
}

#[test]
fn component_level_dynamic_update_is_surgical_preserves_siblings_and_rolls_back() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let sibling_state: Signal<i32> = Signal::new(42);
    let mounts_a: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let mounts_b: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let mounts_a_fb: Rc<Cell<u32>> = mounts_a.clone();
    let mounts_b_fb: Rc<Cell<u32>> = mounts_b.clone();
    let captured_actions: Rc<RefCell<Vec<DynamicActionEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let captured_c: Rc<RefCell<Vec<DynamicActionEvent>>> = captured_actions.clone();
    hub.on_action(move |ui_event: &DynamicActionEvent| {
        if let Ok(mut list) = captured_c.try_borrow_mut() {
            list.push(ui_event.clone());
        }
    });
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .padding(Edges::all(12.0))
                .gap(8.0),
        );
        let slot_a: NodeId = DynamicComponentSlot::new(
            "slot_a".to_string(),
            Rc::new(move || {
                mounts_a_fb.set(mounts_a_fb.get() + 1);
                let mut ui_context: Context = Context::current();
                ui_context.text("Fallback A".to_string(), Style::default().font_size(14.0))
            }),
        )
        .mount();
        let slot_b: NodeId = DynamicComponentSlot::new(
            "slot_b".to_string(),
            Rc::new(move || {
                mounts_b_fb.set(mounts_b_fb.get() + 1);
                let mut active_context: Context = Context::current();
                active_context.text("Fallback B".to_string(), Style::default().font_size(14.0))
            }),
        )
        .mount();
        let sib: NodeId = ctx.reactive_text(Style::default().font_size(13.0), move || {
            format!("Sibling={}", sibling_state.get())
        });
        ctx.append(root, slot_a);
        ctx.append(root, slot_b);
        ctx.append(root, sib);
        root
    });
    let f0: FrameStats = app.step_frame().unwrap();
    assert_ne!(f0.get_frame_hash(), 0);
    assert_eq!(mounts_a.get(), 1);
    assert_eq!(mounts_b.get(), 1);
    let mut btn_spec: DynamicNodeSpec =
        DynamicNodeSpec::button("Upgrade Pro".to_string(), "upgrade_pro".to_string());
    btn_spec.set_payload("tier-1".to_string());
    let spec_v1: DynamicNodeSpec = DynamicNodeSpec::card("Banner v1".to_string())
        .child(DynamicNodeSpec::badge("LIVE".to_string()))
        .child(btn_spec);
    let mut upd_v1: DynamicComponentUpdate =
        DynamicComponentUpdate::new("slot_a".to_string(), 1, spec_v1);
    upd_v1.sign();
    let json_v1: String = upd_v1.to_json().unwrap();
    let applied_v1: u64 = hub.apply_component_json(&json_v1).unwrap();
    assert_eq!(applied_v1, 1);
    let f1: FrameStats = app.step_frame().unwrap();
    assert_ne!(f1.get_frame_hash(), f0.get_frame_hash());
    assert_eq!(mounts_b.get(), 1);
    assert_eq!(sibling_state.get_untracked(), 42);
    let _: FrameStats = click_text(&mut app, "Upgrade Pro");
    let count_actions: usize = captured_actions
        .try_borrow()
        .map(|line_item: Ref<'_, Vec<DynamicActionEvent>>| line_item.len())
        .unwrap_or(0);
    assert_eq!(count_actions, 1);
    let last: DynamicActionEvent = hub.last_action().get_untracked().unwrap();
    assert_eq!(last.get_source_id().as_str(), "slot_a");
    assert_eq!(last.get_action().as_str(), "upgrade_pro");
    assert_eq!(last.get_payload().as_str(), "tier-1");
    let applied_v2: u64 = hub
        .swap_component_builder("slot_a".to_string(), 2, || {
            let mut char_item: Context = Context::current();
            char_item.text(
                "Native Hot-Swap v2".to_string(),
                Style::default().font_size(16.0).color(Color::hex(0x059669)),
            )
        })
        .unwrap();
    assert_eq!(applied_v2, 2);
    assert_eq!(hub.component_history_len("slot_a"), 2);
    let f2: FrameStats = app.step_frame().unwrap();
    assert_ne!(f2.get_frame_hash(), f1.get_frame_hash());
    assert_eq!(mounts_b.get(), 1);
    let rb1: u64 = hub.rollback_component("slot_a").unwrap();
    assert_eq!(rb1, 1);
    let f_rb1: FrameStats = app.step_frame().unwrap();
    assert_eq!(f_rb1.get_frame_hash(), f1.get_frame_hash());
    let rb0: u64 = hub.rollback_component("slot_a").unwrap();
    assert_eq!(rb0, 0);
    let f_rb0: FrameStats = app.step_frame().unwrap();
    assert_eq!(f_rb0.get_frame_hash(), f0.get_frame_hash());
    assert_eq!(mounts_b.get(), 1);
    assert!(matches!(
        hub.rollback_component("slot_a"),
        Err(DynamicUpdateError::NoHistoryToRollback(_))
    ));
}

#[test]
fn page_level_dynamic_update_swaps_active_page_and_injects_new_runtime_routes() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let mut router: Router = Router::at("/home".to_string());
    let route_sig: Signal<String> = router.get_current();
    let _: NodeId = app.mount(move || {
        DynamicPageOutlet::new(
            route_sig,
            Rc::new(|path: &str| {
                let mut ui_context: Context = Context::current();
                ui_context.text(
                    format!("Compiled Fallback Route: {path}"),
                    Style::default().font_size(15.0),
                )
            }),
        )
        .mount()
    });
    let f_home_0: FrameStats = app.step_frame().unwrap();
    let mut home_v1: DynamicPageUpdate = DynamicPageUpdate::new(
        "/home".to_string(),
        "Home Live v1".to_string(),
        1,
        DynamicNodeSpec::card("Dynamic Home v1".to_string())
            .child(DynamicNodeSpec::text("Updated live in place".to_string())),
    );
    home_v1.sign();
    let home_json: String = home_v1.to_json().unwrap();
    assert_eq!(hub.apply_page_json(&home_json).unwrap(), 1);
    assert_eq!(hub.page_title("/home").as_deref(), Some("Home Live v1"));
    let f_home_1: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_home_1.get_frame_hash(), f_home_0.get_frame_hash());
    let mut camp_btn: DynamicNodeSpec =
        DynamicNodeSpec::button("Launch Campaign".to_string(), "start_campaign".to_string());
    camp_btn.set_payload("autumn-sale".to_string());
    let mut camp_v1: DynamicPageUpdate = DynamicPageUpdate::new(
        "/campaign-live".to_string(),
        "Autumn Campaign".to_string(),
        1,
        DynamicNodeSpec::column().child(
            DynamicNodeSpec::card("Injected Campaign Page".to_string())
                .child(DynamicNodeSpec::divider())
                .child(camp_btn),
        ),
    );
    camp_v1.sign();
    assert_eq!(hub.apply_page(camp_v1).unwrap(), 1);
    assert!(hub.has_dynamic_page("/campaign-live"));
    assert_eq!(
        hub.registered_routes(),
        vec!["/campaign-live".to_string(), "/home".to_string()]
    );
    router.push("/campaign-live".to_string());
    let f_camp_1: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_camp_1.get_frame_hash(), f_home_1.get_frame_hash());
    let _: FrameStats = click_text(&mut app, "Launch Campaign");
    let act: DynamicActionEvent = hub.last_action().get_untracked().unwrap();
    assert_eq!(act.get_source_id().as_str(), "/campaign-live");
    assert_eq!(act.get_action().as_str(), "start_campaign");
    assert_eq!(
        hub.swap_page_builder(
            "/campaign-live".to_string(),
            "Autumn Campaign v2".to_string(),
            2,
            || {
                let mut color_item: Context = Context::current();
                color_item.text(
                    "Native Campaign v2".to_string(),
                    Style::default().font_size(18.0).color(Color::hex(0xDC2626)),
                )
            },
        )
        .unwrap(),
        2
    );
    let f_camp_2: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_camp_2.get_frame_hash(), f_camp_1.get_frame_hash());
    assert_eq!(hub.rollback_page("/campaign-live").unwrap(), 1);
    assert_eq!(hub.rollback_page("/campaign-live").unwrap(), 0);
    assert!(!hub.has_dynamic_page("/campaign-live"));
}

#[test]
fn dynamic_slot_disposes_previous_reactive_scope_and_cleanups_on_swap() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let cleanups: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cleanups_fb: Rc<Cell<u32>> = cleanups.clone();
    let _: NodeId = app.mount(move || {
        DynamicComponentSlot::new(
            "scoped_widget".to_string(),
            Rc::new(move || {
                let c_flag: Rc<Cell<u32>> = cleanups_fb.clone();
                ReactiveRuntime::on_cleanup(move || {
                    c_flag.set(c_flag.get() + 1);
                });
                let mut ui_context: Context = Context::current();
                ui_context.text("Scoped Fallback".to_string(), Style::default())
            }),
        )
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(cleanups.get(), 0);
    let cleanups_v1: Rc<Cell<u32>> = cleanups.clone();
    assert_eq!(
        hub.swap_component_builder("scoped_widget".to_string(), 1, move || {
            let c_flag: Rc<Cell<u32>> = cleanups_v1.clone();
            ReactiveRuntime::on_cleanup(move || {
                c_flag.set(c_flag.get() + 1);
            });
            let mut color_item: Context = Context::current();
            color_item.text("Scoped v1".to_string(), Style::default())
        })
        .unwrap(),
        1
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(cleanups.get(), 1);
    assert_eq!(hub.rollback_component("scoped_widget").unwrap(), 0);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(cleanups.get(), 2);
}

#[test]
fn mount_dynamic_unsubscribes_action_listener_when_owner_scope_disposes_and_remounts() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let show_slot: Signal<bool> = Signal::new(true);
    let fired_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fired_for_cb: Rc<Cell<u32>> = Rc::clone(&fired_count);
    let slot_key_str: String = SlotKey::from_str_key("product-card").scoped_for_route("/cleanup");
    let slot_key_mount: String = slot_key_str.clone();
    let _: NodeId = app.mount(move || {
        let mut cx: Context = Context::current();
        let root: NodeId = cx.view(Style::default().column());
        let fired_inner: Rc<Cell<u32>> = Rc::clone(&fired_for_cb);
        let key_inner: String = slot_key_mount.clone();
        cx.bind_children(root, move || {
            if !show_slot.get() {
                return Vec::new();
            }
            let mut inner_cx: Context = Context::current();
            let fired_handler: Rc<Cell<u32>> = Rc::clone(&fired_inner);
            let node: NodeId = inner_cx.mount_dynamic::<ProductCardContract, _>(
                SlotKey::new(key_inner.clone()),
                ProductCardProps::new("sku-clean".to_string(), 1),
                move |_ev: ProductCardEvent| {
                    fired_handler.set(fired_handler.get().saturating_add(1));
                },
            );
            vec![node]
        });
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let action_evt: DynamicActionEvent = DynamicActionEvent::new(
        slot_key_str.clone(),
        PRODUCT_CARD_ACTION_INC.to_string(),
        String::new(),
    );
    assert_eq!(hub.action_handler_count(), 1);
    hub.dispatch_action(action_evt.clone());
    assert_eq!(fired_count.get(), 1);
    let _: bool = show_slot.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(hub.action_handler_count(), 0);
    hub.dispatch_action(action_evt.clone());
    assert_eq!(fired_count.get(), 1);
    for cycle in 0..3u32 {
        let _: bool = show_slot.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(hub.action_handler_count(), 1);
        hub.dispatch_action(action_evt.clone());
        assert_eq!(fired_count.get(), 2 + cycle);
        let _: bool = show_slot.set(false);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(hub.action_handler_count(), 0);
    }
    hub.dispatch_action(action_evt);
    assert_eq!(fired_count.get(), 4);
}

#[test]
fn qa_round1_static_idle_with_fps_hud_enters_true_zero_render_sleep() {
    let _guard: MutexGuard<'static, ()> = super::super::idle_settle::r#fn::lock_idle_settle_tests();
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let _: bool = Context::take_frame_needed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    app.set_telemetry_enabled(true);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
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
        let _: bool = Context::take_frame_needed();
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
        let _: bool = Context::take_frame_needed();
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
        let _: bool = Context::take_frame_needed();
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
fn static_scene_idle_settle_timer_paints_idle_badge_then_parks_at_zero_work() {
    let _guard: MutexGuard<'static, ()> = super::super::idle_settle::r#fn::lock_idle_settle_tests();
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let _: bool = Context::take_frame_needed();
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
        let mut ctx: Context = Context::current();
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
        let _: bool = Context::take_frame_needed();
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
    let _: bool = Context::take_frame_needed();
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
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
}

#[test]
fn scoped_system_event_hooks_reactive_signals_cleanup_and_freeze_work_end_to_end() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 700).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let all_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let appear_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let disappear_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fg_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let bg_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let inactive_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let terminate_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let last_focus: Rc<Cell<Option<bool>>> = Rc::new(Cell::new(None));
    let last_resize: Rc<Cell<(f32, f32, f32)>> = Rc::new(Cell::new((0.0, 0.0, 0.0)));
    let last_safe: Rc<Cell<SafeAreaInsets>> = Rc::new(Cell::new(SafeAreaInsets::default()));
    let last_orient: Rc<Cell<Option<ScreenOrientation>>> = Rc::new(Cell::new(None));
    let last_theme: Rc<Cell<Option<ThemeMode>>> = Rc::new(Cell::new(None));
    let last_locale: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let last_kb: Rc<Cell<(bool, f32)>> = Rc::new(Cell::new((false, 0.0)));
    let last_mem: Rc<Cell<Option<MemoryPressure>>> = Rc::new(Cell::new(None));
    let last_low_power: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let last_net: Rc<Cell<Option<NetworkStatus>>> = Rc::new(Cell::new(None));
    let back_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let last_link: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let clip_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let frozen_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let active_terminate_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let manual_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let state_sig_cell: Rc<Cell<Option<Signal<AppState>>>> = Rc::new(Cell::new(None));
    let theme_sig_cell: Rc<Cell<Option<Signal<ThemeMode>>>> = Rc::new(Cell::new(None));
    let net_sig_cell: Rc<Cell<Option<Signal<NetworkStatus>>>> = Rc::new(Cell::new(None));
    let kb_sig_cell: Rc<Cell<Option<Signal<f32>>>> = Rc::new(Cell::new(None));
    let safe_sig_cell: Rc<Cell<Option<Signal<SafeAreaInsets>>>> = Rc::new(Cell::new(None));
    let scope_a_cell: Rc<Cell<Option<Scope>>> = Rc::new(Cell::new(None));
    let scope_b_cell: Rc<Cell<Option<Scope>>> = Rc::new(Cell::new(None));
    let manual_sub_cell: Rc<Cell<Option<SystemEventSubscription>>> = Rc::new(Cell::new(None));
    let all_c: Rc<Cell<u32>> = all_count.clone();
    let app_c: Rc<Cell<u32>> = appear_count.clone();
    let dis_c: Rc<Cell<u32>> = disappear_count.clone();
    let fg_c: Rc<Cell<u32>> = fg_count.clone();
    let bg_c: Rc<Cell<u32>> = bg_count.clone();
    let inact_c: Rc<Cell<u32>> = inactive_count.clone();
    let term_c: Rc<Cell<u32>> = terminate_count.clone();
    let foc_c: Rc<Cell<Option<bool>>> = last_focus.clone();
    let res_c: Rc<Cell<(f32, f32, f32)>> = last_resize.clone();
    let safe_c: Rc<Cell<SafeAreaInsets>> = last_safe.clone();
    let ori_c: Rc<Cell<Option<ScreenOrientation>>> = last_orient.clone();
    let thm_c: Rc<Cell<Option<ThemeMode>>> = last_theme.clone();
    let loc_c: Rc<RefCell<String>> = last_locale.clone();
    let kb_c: Rc<Cell<(bool, f32)>> = last_kb.clone();
    let mem_c: Rc<Cell<Option<MemoryPressure>>> = last_mem.clone();
    let lp_c: Rc<Cell<bool>> = last_low_power.clone();
    let net_c: Rc<Cell<Option<NetworkStatus>>> = last_net.clone();
    let back_c: Rc<Cell<u32>> = back_count.clone();
    let link_c: Rc<RefCell<String>> = last_link.clone();
    let clip_c: Rc<Cell<u32>> = clip_count.clone();
    let frz_c: Rc<Cell<u32>> = frozen_hits.clone();
    let act_term_c: Rc<Cell<u32>> = active_terminate_hits.clone();
    let man_c: Rc<Cell<u32>> = manual_hits.clone();
    let st_sig_c: Rc<Cell<Option<Signal<AppState>>>> = state_sig_cell.clone();
    let th_sig_c: Rc<Cell<Option<Signal<ThemeMode>>>> = theme_sig_cell.clone();
    let nt_sig_c: Rc<Cell<Option<Signal<NetworkStatus>>>> = net_sig_cell.clone();
    let kb_sig_c: Rc<Cell<Option<Signal<f32>>>> = kb_sig_cell.clone();
    let sf_sig_c: Rc<Cell<Option<Signal<SafeAreaInsets>>>> = safe_sig_cell.clone();
    let sa_cell_c: Rc<Cell<Option<Scope>>> = scope_a_cell.clone();
    let sb_cell_c: Rc<Cell<Option<Scope>>> = scope_b_cell.clone();
    let ms_cell_c: Rc<Cell<Option<SystemEventSubscription>>> = manual_sub_cell.clone();
    let _: NodeId = app.mount(move || {
        st_sig_c.set(Some(SystemEventSubscription::use_app_state()));
        th_sig_c.set(Some(SystemEventSubscription::use_system_theme()));
        nt_sig_c.set(Some(SystemEventSubscription::use_network_status()));
        kb_sig_c.set(Some(SystemEventSubscription::use_keyboard_height()));
        sf_sig_c.set(Some(SystemEventSubscription::use_safe_area()));
        let (scope_a, _): (Scope, ()) = Scope::run(move |_reactive_scope: Scope| {
            let _: SystemEventSubscription =
                SystemEventSubscription::on_system_event(move |_system_event: &SystemEvent| {
                    all_c.set(all_c.get() + 1);
                });
            let _: SystemEventSubscription = SystemEventSubscription::on_appear(move || {
                app_c.set(app_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_disappear(move || {
                dis_c.set(dis_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_foreground(move || {
                fg_c.set(fg_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_background(move || {
                bg_c.set(bg_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_inactive(move || {
                inact_c.set(inact_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_terminate(move || {
                term_c.set(term_c.get() + 1);
            });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_focus_change(move |focused: bool| {
                    foc_c.set(Some(focused));
                });
            let _: SystemEventSubscription = SystemEventSubscription::on_resize(
                move |width_val: f32, height_val: f32, source_val: f32| {
                    res_c.set((width_val, height_val, source_val));
                },
            );
            let _: SystemEventSubscription =
                SystemEventSubscription::on_safe_area_change(move |insets: SafeAreaInsets| {
                    safe_c.set(insets);
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_orientation_change(move |orient: ScreenOrientation| {
                    ori_c.set(Some(orient));
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_theme_change(move |theme: ThemeMode| {
                    thm_c.set(Some(theme));
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_locale_change(move |loc: &str| {
                    *loc_c.borrow_mut() = loc.to_string();
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_keyboard_change(move |vis: bool, span_height: f32| {
                    kb_c.set((vis, span_height));
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_memory_warning(move |point_val: MemoryPressure| {
                    mem_c.set(Some(point_val));
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_low_power_change(move |en: bool| {
                    lp_c.set(en);
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_network_change(move |node_style: NetworkStatus| {
                    net_c.set(Some(node_style));
                });
            let _: SystemEventSubscription = SystemEventSubscription::on_system_back(move || {
                back_c.set(back_c.get() + 1);
            });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_deep_link(move |uri: &str| {
                    *link_c.borrow_mut() = uri.to_string();
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_clipboard_change(move || {
                    clip_c.set(clip_c.get() + 1);
                });
        });
        let (scope_b, _): (Scope, ()) = Scope::run(move |_owner_scope: Scope| {
            let _: SystemEventSubscription = SystemEventSubscription::on_system_back(move || {
                frz_c.set(frz_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_terminate(move || {
                act_term_c.set(act_term_c.get() + 1);
            });
        });
        let manual_sub: SystemEventSubscription =
            SystemEventSubscription::on_system_back(move || {
                man_c.set(man_c.get() + 1);
            });
        sa_cell_c.set(Some(scope_a));
        sb_cell_c.set(Some(scope_b));
        ms_cell_c.set(Some(manual_sub));
        let mut ctx: Context = Context::current();
        ctx.view(Style::default())
    });
    let state_sig: Signal<AppState> = state_sig_cell.get().unwrap();
    let theme_sig: Signal<ThemeMode> = theme_sig_cell.get().unwrap();
    let net_sig: Signal<NetworkStatus> = net_sig_cell.get().unwrap();
    let kb_sig: Signal<f32> = kb_sig_cell.get().unwrap();
    let safe_sig: Signal<SafeAreaInsets> = safe_sig_cell.get().unwrap();
    assert_eq!(app.app_state(), AppState::Active);
    assert_eq!(app.app_state_signal().get_untracked(), AppState::Active);
    assert_eq!(state_sig.get_untracked(), AppState::Active);
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    assert_eq!(app.app_state(), AppState::Background);
    assert_eq!(state_sig.get_untracked(), AppState::Background);
    assert_eq!(inactive_count.get(), 1);
    assert_eq!(disappear_count.get(), 1);
    assert_eq!(bg_count.get(), 1);
    app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Resumed));
    assert_eq!(app.app_state(), AppState::Active);
    assert_eq!(appear_count.get(), 1);
    assert_eq!(fg_count.get(), 1);
    app.dispatch_window_event(WindowEvent::Focused(wid, false));
    assert_eq!(last_focus.get(), Some(false));
    app.dispatch_window_event(WindowEvent::Resized(wid, 800, 400, 2.0));
    assert_eq!(last_resize.get(), (800.0, 400.0, 2.0));
    app.dispatch_window_event(WindowEvent::Resized(wid, 400, 800, 2.0));
    assert_eq!(last_orient.get(), Some(ScreenOrientation::Portrait));
    let safe_insets: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_insets));
    assert_eq!(last_safe.get(), safe_insets);
    assert_eq!(safe_sig.get_untracked(), safe_insets);
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    assert_eq!(last_theme.get(), Some(ThemeMode::Dark));
    assert_eq!(theme_sig.get_untracked(), ThemeMode::Dark);
    app.dispatch_system_event(SystemEvent::LocaleChanged("ja-JP".to_string()));
    assert_eq!(last_locale.borrow().as_str(), "ja-JP");
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 290.0,
    });
    assert_eq!(last_kb.get(), (true, 290.0));
    assert!((kb_sig.get_untracked() - 290.0).abs() < 0.01);
    app.dispatch_system_event(SystemEvent::MemoryWarning(MemoryPressure::Critical));
    assert_eq!(last_mem.get(), Some(MemoryPressure::Critical));
    app.dispatch_system_event(SystemEvent::LowPowerModeChanged(true));
    assert!(last_low_power.get());
    app.dispatch_system_event(SystemEvent::NetworkStatusChanged(NetworkStatus::Cellular));
    assert_eq!(last_net.get(), Some(NetworkStatus::Cellular));
    assert_eq!(net_sig.get_untracked(), NetworkStatus::Cellular);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    assert_eq!(back_count.get(), 1);
    assert_eq!(frozen_hits.get(), 1);
    assert_eq!(manual_hits.get(), 1);
    manual_sub_cell.get().unwrap().unsubscribe();
    let scope_b: Scope = scope_b_cell.get().unwrap();
    scope_b.freeze();
    app.dispatch_system_event(SystemEvent::BackPressed);
    assert_eq!(back_count.get(), 2);
    assert_eq!(frozen_hits.get(), 1);
    assert_eq!(manual_hits.get(), 1);
    scope_b.resume();
    app.dispatch_system_event(SystemEvent::BackPressed);
    assert_eq!(back_count.get(), 3);
    assert_eq!(frozen_hits.get(), 2);
    let parsed_link: DeepLinkEvent = DeepLinkEvent::parse("euv://docs/lifecycle").unwrap();
    app.dispatch_window_event(WindowEvent::DeepLink(parsed_link));
    assert_eq!(last_link.borrow().as_str(), "euv://docs/lifecycle");
    app.write_clipboard("copied-by-test").unwrap();
    assert_eq!(clip_count.get(), 1);
    assert!(all_count.get() >= 18);
    let scope_a: Scope = scope_a_cell.get().unwrap();
    scope_a.dispose();
    let count_before_dispose_events: u32 = all_count.get();
    app.dispatch_system_event(SystemEvent::Terminate);
    assert_eq!(app.app_state(), AppState::Terminated);
    assert_eq!(terminate_count.get(), 0);
    assert_eq!(active_terminate_hits.get(), 1);
    assert_eq!(all_count.get(), count_before_dispose_events);
    scope_b.dispose();
}

#[test]
fn page_and_subtree_visibility_dispatch_isolates_target_subtree() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let page_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let log_c: Rc<RefCell<Vec<String>>> = log.clone();
    let pa_c: Rc<Cell<NodeId>> = page_a_cell.clone();
    let pb_c: Rc<Cell<NodeId>> = page_b_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(Style::default().column());
        let log_a1: Rc<RefCell<Vec<String>>> = log_c.clone();
        let log_a2: Rc<RefCell<Vec<String>>> = log_c.clone();
        let (scope_a, page_a): (Scope, NodeId) = Scope::run(move |_reactive_scope: Scope| {
            let _: SystemEventSubscription = SystemEventSubscription::on_appear(move || {
                log_a1.borrow_mut().push("hook:a:appear".to_string());
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_disappear(move || {
                log_a2.borrow_mut().push("hook:a:disappear".to_string());
            });
            let mut inner: Context = Context::current();
            inner.view(Style::default())
        });
        let log_b1: Rc<RefCell<Vec<String>>> = log_c.clone();
        let log_b2: Rc<RefCell<Vec<String>>> = log_c.clone();
        let (scope_b, page_b): (Scope, NodeId) = Scope::run(move |_owner_scope: Scope| {
            let _: SystemEventSubscription = SystemEventSubscription::on_appear(move || {
                log_b1.borrow_mut().push("hook:b:appear".to_string());
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_disappear(move || {
                log_b2.borrow_mut().push("hook:b:disappear".to_string());
            });
            let mut inner: Context = Context::current();
            inner.view(Style::default())
        });
        let probe_a: Rc<dyn Lifecycle> = Rc::new(SubtreePageProbe {
            label: "a",
            log: log_c.clone(),
        });
        let probe_b: Rc<dyn Lifecycle> = Rc::new(SubtreePageProbe {
            label: "b",
            log: log_c.clone(),
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(page_a, scope_a);
                tree.attach_lifecycle(page_a, probe_a);
                tree.attach_scope(page_b, scope_b);
                tree.attach_lifecycle(page_b, probe_b);
            },
            (),
        );
        ctx.append_many(root, &[page_a, page_b]);
        pa_c.set(page_a);
        pb_c.set(page_b);
        root
    });
    let page_a: NodeId = page_a_cell.get();
    let page_b: NodeId = page_b_cell.get();
    app.get_context().emit_subtree_disappear(page_a);
    app.get_context().emit_subtree_appear(page_b);
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "lc:a:disappear".to_string(),
            "hook:a:disappear".to_string(),
            "lc:b:appear".to_string(),
            "hook:b:appear".to_string(),
        ]
    );
    log.borrow_mut().clear();
    app.get_context().emit_page_disappear();
    app.get_context().emit_page_appear();
    assert!(
        log.borrow()
            .iter()
            .any(|content_text: &String| content_text == "lc:a:disappear")
    );
    assert!(
        log.borrow()
            .iter()
            .any(|scale_val: &String| scale_val == "lc:b:appear")
    );
}

#[test]
fn with_current_context_bind_children_scope_cleanup_and_keyed_reconciliation_work() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let list_sig: Signal<Vec<u32>> = Signal::new(vec![1, 2]);
    let keyed_sig: Signal<Vec<u32>> = Signal::new(vec![10, 20, 30]);
    let unkeyed_drops: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let keyed_drops: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let unkeyed_drops_c: Rc<Cell<u32>> = Rc::clone(&unkeyed_drops);
    let keyed_drops_c: Rc<Cell<u32>> = Rc::clone(&keyed_drops);
    let keyed_parent_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let keyed_parent_c: Rc<Cell<NodeId>> = Rc::clone(&keyed_parent_cell);
    let _: NodeId = app.mount(move || {
        let plat: PlatformKind = Context::with_current(|ctx: &Context| ctx.get_platform());
        assert_eq!(plat, Context::current_platform());
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(Style::default().column());
        let unkeyed_parent: NodeId = ctx.view(Style::default().column());
        let keyed_parent: NodeId = ctx.view(Style::default().column());
        ctx.append_many(root, &[unkeyed_parent, keyed_parent]);
        let ud: Rc<Cell<u32>> = Rc::clone(&unkeyed_drops_c);
        ctx.bind_children(unkeyed_parent, move || {
            let vals: Vec<u32> = list_sig.get();
            if vals.is_empty() {
                return Vec::new();
            }
            let ud_inner: Rc<Cell<u32>> = Rc::clone(&ud);
            ReactiveRuntime::on_cleanup(move || {
                ud_inner.set(ud_inner.get() + 1);
            });
            vals.into_iter()
                .map(|item_val: u32| {
                    Context::with_current(|ui_context: &Context| {
                        ui_context.get_scene().with_write(
                            |scene_tree: &mut SceneTree| {
                                scene_tree.create_text(format!("u{item_val}"), Style::default())
                            },
                            NodeId::default(),
                        )
                    })
                })
                .collect()
        });
        let kd: Rc<Cell<u32>> = Rc::clone(&keyed_drops_c);
        ctx.bind_children_keyed(
            keyed_parent,
            move || keyed_sig.get(),
            |item: &u32| *item,
            move |item: u32| {
                let kd_inner: Rc<Cell<u32>> = Rc::clone(&kd);
                ReactiveRuntime::on_cleanup(move || {
                    kd_inner.set(kd_inner.get() + 1);
                });
                Context::with_current(|active_context: &Context| {
                    active_context.get_scene().with_write(
                        |tree_ref: &mut SceneTree| {
                            tree_ref.create_text(format!("k{item}"), Style::default())
                        },
                        NodeId::default(),
                    )
                })
            },
        );
        keyed_parent_c.set(keyed_parent);
        root
    });
    let keyed_parent: NodeId = keyed_parent_cell.get();
    let initial_keyed: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(keyed_parent),
        Vec::new(),
    );
    assert_eq!(initial_keyed.len(), 3);
    assert_eq!(unkeyed_drops.get(), 0);
    let _: bool = list_sig.set(Vec::new());
    assert_eq!(unkeyed_drops.get(), 1);
    let _: bool = keyed_sig.set(vec![30, 10, 40]);
    let reordered_keyed: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(keyed_parent),
        Vec::new(),
    );
    assert_eq!(reordered_keyed.len(), 3);
    assert_eq!(reordered_keyed[0], initial_keyed[2]);
    assert_eq!(reordered_keyed[1], initial_keyed[0]);
    assert_ne!(reordered_keyed[2], initial_keyed[1]);
    assert_eq!(keyed_drops.get(), 1);
}

#[test]
fn app_a11y_modal_focus_trap_restore_actions_and_headless_bridge_sync() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut backend: HeadlessPlatform = HeadlessPlatform::default();
    let _: &mut HeadlessPlatform =
        backend.set_a11y_preferences(A11yPreferences::new(true, true, true, 1.25));
    let mut app: App = App::with_platform(cfg, Box::new(backend)).unwrap();
    let clicked: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicked_cb: Rc<Cell<u32>> = Rc::clone(&clicked);
    let changed_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let changed_cb: Rc<RefCell<String>> = Rc::clone(&changed_val);
    let inc_dec: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let inc_dec_cb: Rc<Cell<i32>> = Rc::clone(&inc_dec);
    let dismissed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let dismissed_cb: Rc<Cell<bool>> = Rc::clone(&dismissed);
    let scrolled: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let scrolled_cb: Rc<Cell<bool>> = Rc::clone(&scrolled);
    let modal_visible: Signal<bool> = Signal::new(false);
    let mut btn_a: NodeId = NodeId::default();
    let mut btn_disabled: NodeId = NodeId::default();
    let mut input_id: NodeId = NodeId::default();
    let mut slider_id: NodeId = NodeId::default();
    let mut scroll_id: NodeId = NodeId::default();
    let mut modal_root: NodeId = NodeId::default();
    let mut modal_btn_1: NodeId = NodeId::default();
    let mut modal_btn_2: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(480.0))
                .height(Length::Number(320.0)),
        );
        btn_a = ctx.view(
            Style::default()
                .width(Length::Number(100.0))
                .height(Length::Number(32.0)),
        );
        ctx.set_focusable(btn_a, true);
        ctx.set_a11y(btn_a, A11yProps::new(A11yRole::Button, "Alpha".to_string()));
        ctx.on_click(btn_a, move |_: &Event| {
            clicked_cb.set(clicked_cb.get() + 1);
        });
        btn_disabled = ctx.view(
            Style::default()
                .width(Length::Number(100.0))
                .height(Length::Number(32.0)),
        );
        ctx.set_focusable(btn_disabled, true);
        ctx.set_a11y(btn_disabled, {
            let mut item_val: A11yProps = A11yProps::new(A11yRole::Button, "Disabled".to_string());
            let _: &mut A11yProps = item_val.set_disabled(true);
            item_val
        });
        input_id = ctx.input(
            InputNodeState::new(
                "init".to_string(),
                "Name".to_string(),
                4,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Number(140.0))
                .height(Length::Number(32.0)),
        );
        ctx.set_focusable(input_id, true);
        ctx.on_change(input_id, move |ev: &Event| {
            if let EventKind::Change(text) = ev.get_kind() {
                *changed_cb.borrow_mut() = text.clone();
            }
        });
        slider_id = ctx.view(
            Style::default()
                .width(Length::Number(100.0))
                .height(Length::Number(24.0)),
        );
        ctx.set_a11y(
            slider_id,
            A11yProps::new(A11yRole::Slider, "Level".to_string()),
        );
        ctx.on_key(slider_id, move |ev: &Event| {
            if let EventKind::KeyDown(KeyCode::ArrowRight, _) = ev.get_kind() {
                inc_dec_cb.set(inc_dec_cb.get() + 1);
            } else if let EventKind::KeyDown(KeyCode::ArrowLeft, _) = ev.get_kind() {
                inc_dec_cb.set(inc_dec_cb.get() - 1);
            }
        });
        scroll_id = ctx.scroll_view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(60.0)),
        );
        ctx.on_scroll(scroll_id, move |_: &Event| {
            scrolled_cb.set(true);
        });
        modal_root = ctx.view(
            Style::default()
                .column()
                .display(Display::None)
                .width(Length::Number(240.0))
                .height(Length::Number(120.0)),
        );
        ctx.set_a11y(modal_root, {
            let mut item_val: A11yProps =
                A11yProps::new(A11yRole::Dialog, "Confirm Dialog".to_string());
            let _: &mut A11yProps = item_val.set_modal(true);
            item_val
        });
        ctx.on_key(modal_root, move |ev: &Event| {
            if let EventKind::KeyDown(KeyCode::Escape, _) = ev.get_kind() {
                dismissed_cb.set(true);
            }
        });
        modal_btn_1 = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(28.0)),
        );
        ctx.set_focusable(modal_btn_1, true);
        ctx.set_a11y(
            modal_btn_1,
            A11yProps::new(A11yRole::Button, "Modal OK".to_string()),
        );
        modal_btn_2 = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(28.0)),
        );
        ctx.set_focusable(modal_btn_2, true);
        ctx.set_a11y(
            modal_btn_2,
            A11yProps::new(A11yRole::Button, "Modal Cancel".to_string()),
        );
        ctx.append(modal_root, modal_btn_1);
        ctx.append(modal_root, modal_btn_2);
        let h_mod: SceneHandle = ctx.get_scene().clone();
        let _: Effect = Effect::new(move || {
            let show: bool = modal_visible.get();
            h_mod.with_write(
                |tree: &mut SceneTree| {
                    if let Some(n) = tree.get_node_mut(modal_root) {
                        let _: &mut LayoutStyle = n
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if show { Display::Flex } else { Display::None });
                        tree.mark_dirty(modal_root, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        ctx.append(root, btn_a);
        ctx.append(root, btn_disabled);
        ctx.append(root, input_id);
        ctx.append(root, slider_id);
        ctx.append(root, scroll_id);
        ctx.append(root, modal_root);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let prefs: A11yPreferences = app.a11y_preferences();
    assert!(prefs.get_reduced_motion());
    assert!(prefs.get_high_contrast());
    assert!(prefs.get_screen_reader_active());
    assert_eq!(prefs.get_font_scale(), 1.25);

    let wid: WindowId = app.get_window_state().get_id();
    let tab_ev: WindowEvent = WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Tab, Modifiers::default(), false),
    );
    app.dispatch_window_event(tab_ev.clone());
    assert_eq!(app.a11y_tree().focused_node(), Some(btn_a));
    app.dispatch_window_event(tab_ev.clone());
    assert_eq!(app.a11y_tree().focused_node(), Some(input_id));

    assert!(app.dispatch_a11y_action(btn_a, A11yAction::Focus));
    assert_eq!(app.a11y_tree().focused_node(), Some(btn_a));
    let _: bool = modal_visible.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(tab_ev.clone());
    assert_eq!(app.a11y_tree().focused_node(), Some(modal_btn_1));
    app.dispatch_window_event(tab_ev.clone());
    assert_eq!(app.a11y_tree().focused_node(), Some(modal_btn_2));
    app.dispatch_window_event(tab_ev);
    assert_eq!(app.a11y_tree().focused_node(), Some(modal_btn_1));
    assert!(app.dispatch_a11y_action(modal_root, A11yAction::Dismiss));
    assert!(dismissed.get());
    let _: bool = modal_visible.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.a11y_tree().focused_node(), Some(btn_a));

    assert!(app.dispatch_a11y_action(btn_a, A11yAction::Click));
    assert_eq!(clicked.get(), 1);
    assert!(!app.dispatch_a11y_action(btn_disabled, A11yAction::Click));
    assert!(app.dispatch_a11y_action(input_id, A11yAction::SetValue("Ada".to_string())));
    assert_eq!(changed_val.borrow().as_str(), "Ada");
    assert!(app.dispatch_a11y_action(slider_id, A11yAction::Increment));
    assert!(app.dispatch_a11y_action(slider_id, A11yAction::Decrement));
    assert_eq!(inc_dec.get(), 0);
    assert!(app.dispatch_a11y_action(scroll_id, A11yAction::ScrollBy(0.0, 24.0)));
    assert!(scrolled.get());
    assert!(app.dispatch_a11y_action(btn_a, A11yAction::Blur));
    assert_eq!(app.a11y_tree().focused_node(), None);
    app.get_mut_services()
        .announce_a11y("Ready".to_string(), A11yLiveRegion::Assertive);
    let _: A11yTreeDiff = app.sync_accessibility_to_platform();
    assert!(app.get_services().get_announcements().is_empty());

    let props_only: NodeId = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let tree_root: NodeId = tree.get_root();
            let id: NodeId = tree.create_node(NodeKind::View, Style::default());
            tree.append_child(tree_root, id);
            if let Some(node) = tree.get_node_mut(id) {
                let _: &mut SceneNode = node.set_a11y(Some(A11yProps::new(
                    A11yRole::ComboBox,
                    "Picker".to_string(),
                )));
            }
            id
        },
        NodeId::default(),
    );
    assert!(app.dispatch_a11y_action(props_only, A11yAction::SetValue("Option B".to_string())));
    assert!(!app.dispatch_a11y_action(btn_disabled, A11yAction::Focus));
    assert!(!app.dispatch_a11y_action(btn_disabled, A11yAction::Increment));
    assert!(!app.dispatch_a11y_action(btn_disabled, A11yAction::SetValue("X".to_string())));
    assert!(!app.dispatch_a11y_action(NodeId::new(999_999, 0), A11yAction::Click));
    assert!(!app.dispatch_a11y_action(btn_a, A11yAction::Blur));
    let _: bool = app.dispatch_a11y_action(btn_a, A11yAction::ScrollBy(0.0, 12.0));

    let sample_tree: A11yTree = app.a11y_tree();
    let sample_diff: A11yTreeDiff = A11yTree::diff(Some(&A11yTree::default()), &sample_tree);
    let sample_ann: A11yAnnouncement =
        A11yAnnouncement::new("Bridge check".to_string(), A11yLiveRegion::Polite);
    let mut term: TerminalPlatform = TerminalPlatform::default();
    term.sync_accessibility(wid, &sample_tree, &sample_diff);
    term.announce_accessibility(wid, &sample_ann);
    let _: A11yPreferences = term.accessibility_preferences();
    assert!(term.poll_accessibility_actions().is_empty());
    let mut harmony: HarmonyPlatform = HarmonyPlatform::default();
    harmony.sync_accessibility(wid, &sample_tree, &sample_diff);
    harmony.announce_accessibility(wid, &sample_ann);
    let _: A11yPreferences = harmony.accessibility_preferences();
    assert!(harmony.poll_accessibility_actions().is_empty());
    #[cfg(target_os = "macos")]
    {
        let mut mac: MacOsPlatform = MacOsPlatform::default();
        mac.sync_accessibility(wid, &sample_tree, &sample_diff);
        mac.announce_accessibility(wid, &sample_ann);
        let mac_prefs: A11yPreferences = mac.accessibility_preferences();
        assert!(mac_prefs.get_font_scale() >= 0.5);
        assert!(mac.poll_accessibility_actions().is_empty());
    }
}

#[test]
fn wheel_and_touch_drag_scroll_smoothly_during_per_frame_text_and_child_refresh() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::with_platform(config_spec, Box::new(backend)).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let tick_sig: Signal<u32> = Signal::new(0);
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let list_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let lc: Rc<Cell<NodeId>> = Rc::clone(&list_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let header: NodeId = ctx.text(
            "tick-0".to_string(),
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(24.0))
                .flex_shrink(0.0),
        );
        let list_box: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .flex_shrink(0.0),
        );
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(1200.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x1E293B)),
        );
        ctx.append_many(outer, &[header, list_box, filler]);
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let ctx_clone: Context = ctx.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let tick: u32 = tick_sig.get();
                let header_txt: String = format!("live-event-tick-{tick}");
                let mut rows: Vec<NodeId> = Vec::with_capacity(6);
                let mut c_build: Context = ctx_clone.clone();
                for row_idx in 0..6u32 {
                    let row_label: String = format!("#{tick}-row-{row_idx}");
                    let row_node: NodeId = c_build.text(
                        row_label,
                        Style::default()
                            .width(Length::Percent(100.0))
                            .height(Length::Number(22.0))
                            .flex_shrink(0.0),
                    );
                    rows.push(row_node);
                }
                scene_h.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_text_str(header, header_txt.as_str());
                    },
                    (),
                );
                scene_h.replace_children_safe(list_box, &rows);
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outer, scope);
            },
            (),
        );
        oc.set(outer);
        lc.set(list_box);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let list_box: NodeId = list_cell.get();
    let list_pt: Point = read_node_center(&app, list_box);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(list_pt.get_x(), list_pt.get_y()),
    ));
    let mut prev_wheel_y: f32 = 0.0;
    for step_idx in 1..=30u32 {
        let _: bool = tick_sig.set(step_idx);
        if step_idx % 3 == 1 {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 24.0)));
        }
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_scroll_offset(&app, outer).get_y();
        assert!(cur_y + 0.01 >= prev_wheel_y);
        prev_wheel_y = cur_y;
    }
    for step_idx in 31..=60u32 {
        let _: bool = tick_sig.set(step_idx);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_scroll_offset(&app, outer).get_y();
        assert!(cur_y + 0.01 >= prev_wheel_y);
        prev_wheel_y = cur_y;
    }
    assert!(prev_wheel_y > 180.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let first_leaf_before: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_iter(list_box).next().unwrap_or_default(),
        NodeId::default(),
    );
    let leaf_pt: Point = read_node_center(&app, first_leaf_before);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(9, leaf_pt.get_x(), leaf_pt.get_y()),
    ));
    let _: bool = tick_sig.set(61);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let leaf_still_alive: bool = app.get_scene().with_read(
        |tree: &SceneTree| tree.get_node(first_leaf_before).is_some(),
        true,
    );
    assert!(!leaf_still_alive);
    let mut touch_y: f32 = leaf_pt.get_y();
    let mut prev_touch_scroll: f32 = 0.0;
    for step_idx in 62..=91u32 {
        let _: bool = tick_sig.set(step_idx);
        touch_y -= 7.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(9, leaf_pt.get_x(), touch_y),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_scroll_offset(&app, outer).get_y();
        assert!(cur_y + 0.01 >= prev_touch_scroll);
        prev_touch_scroll = cur_y;
    }
    assert_eq!(app.active_gesture(), ActiveGesture::VerticalScroll(outer));
    assert!(prev_touch_scroll > 150.0);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(9, leaf_pt.get_x(), touch_y),
    ));
    let scroll_at_release: f32 = read_scroll_offset(&app, outer).get_y();
    let mut prev_fling_y: f32 = scroll_at_release;
    for step_idx in 92..=115u32 {
        let _: bool = tick_sig.set(step_idx);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_scroll_offset(&app, outer).get_y();
        assert!(cur_y + 0.01 >= prev_fling_y);
        prev_fling_y = cur_y;
    }
    assert!(prev_fling_y > scroll_at_release + 10.0);
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
}

#[test]
fn scroll_anchoring_and_non_destructive_clamping_across_dynamic_height_changes() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let top_h_sig: Signal<f32> = Signal::new(160.0);
    let bottom_h_sig: Signal<f32> = Signal::new(600.0);
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let anchor_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let ac: Rc<Cell<NodeId>> = Rc::clone(&anchor_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let top_dynamic: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(160.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x334155)),
        );
        let anchor_card: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(240.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x475569)),
        );
        let bottom_card: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(600.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x1E293B)),
        );
        ctx.append_many(outer, &[top_dynamic, anchor_card, bottom_card]);
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let top_h: f32 = top_h_sig.get();
                let bottom_h: f32 = bottom_h_sig.get();
                scene_h.with_write(
                    |tree: &mut SceneTree| {
                        let _: bool = tree.mutate_style(top_dynamic, |st: &mut Style| {
                            st.get_mut_layout().set_height(Length::Number(top_h));
                        });
                        let _: bool = tree.mutate_style(bottom_card, |st: &mut Style| {
                            st.get_mut_layout().set_height(Length::Number(bottom_h));
                        });
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outer, scope);
            },
            (),
        );
        oc.set(outer);
        ac.set(anchor_card);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let anchor_card: NodeId = anchor_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::new(0.0, 200.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let anchor_y_before: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(anchor_card)
                .unwrap_or_default()
                .get_y()
        },
        0.0,
    );
    let _: bool = top_h_sig.set(260.0);
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_after_grow: f32 = read_scroll_offset(&app, outer).get_y();
    let anchor_y_after_grow: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(anchor_card)
                .unwrap_or_default()
                .get_y()
        },
        0.0,
    );
    assert!((scroll_after_grow - 300.0).abs() <= 1.0);
    assert!((anchor_y_after_grow - anchor_y_before).abs() <= 1.0);
    let _: bool = top_h_sig.set(120.0);
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_after_shrink: f32 = read_scroll_offset(&app, outer).get_y();
    let anchor_y_after_shrink: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(anchor_card)
                .unwrap_or_default()
                .get_y()
        },
        0.0,
    );
    assert!((scroll_after_shrink - 160.0).abs() <= 1.0);
    assert!((anchor_y_after_shrink - anchor_y_before).abs() <= 1.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::new(0.0, 620.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = bottom_h_sig.set(100.0);
    let _: FrameStats = app.step_frame().unwrap();
    let clamped_scroll_y: f32 = read_scroll_offset(&app, outer).get_y();
    assert!(clamped_scroll_y > 100.0);
    assert!((clamped_scroll_y - 140.0).abs() <= 1.0);
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
}

#[test]
fn app_live_resize_renders_synchronously_updates_reactive_layout_and_wakes_idle() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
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
        let mut ctx: Context = Context::current();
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
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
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
        let mut ctx: Context = Context::current();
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
fn system_event_terminate_flushes_storage_and_drop_disposes_root_scope() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(240, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let cleanup_ran: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let cleanup_clone: Rc<Cell<bool>> = Rc::clone(&cleanup_ran);
    let _: NodeId = app.mount(move || {
        let flag: Rc<Cell<bool>> = Rc::clone(&cleanup_clone);
        ReactiveRuntime::on_cleanup(move || {
            flag.set(true);
        });
        let mut ctx: Context = Context::current();
        ctx.view(Style::default())
    });
    app.get_mut_storage()
        .set_item("session_key".to_string(), "persisted_val".to_string());
    assert!(app.get_running());
    assert!(!cleanup_ran.get());
    app.dispatch_system_event(SystemEvent::Terminate);
    assert!(!app.get_running());
    assert_eq!(app.app_state(), AppState::Terminated);
    assert!(!cleanup_ran.get());
    assert_eq!(
        app.get_context().storage_get("session_key"),
        Some("persisted_val".to_string())
    );
    drop(app);
    assert!(cleanup_ran.get());
}

#[test]
fn bind_text_into_updates_node_in_place_and_defers_when_scene_borrowed() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(240, 120).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let count_sig: Signal<u32> = Signal::new(1);
    let node_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let node_slot_c: Rc<Cell<NodeId>> = Rc::clone(&node_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let txt: NodeId = ctx.text("init".to_string(), Style::default());
        let _: Effect = ctx
            .get_scene()
            .bind_text_into(txt, move |buf: &mut String| {
                let val: u32 = count_sig.get();
                buf.push_str("count=");
                buf.push_str(&val.to_string());
            });
        node_slot_c.set(txt);
        txt
    });
    let txt_id: NodeId = node_slot.get();
    fn read_txt(scene: &SceneHandle, target_id: NodeId) -> String {
        scene.with_read(
            |tree: &SceneTree| {
                tree.get_node(target_id)
                    .and_then(|n: &SceneNode| match n.get_kind() {
                        NodeKind::Text(s) => Some(s.clone()),
                        _ => None,
                    })
                    .unwrap_or_default()
            },
            String::new(),
        )
    }
    assert_eq!(read_txt(app.get_scene(), txt_id), "count=1");
    let _: bool = count_sig.set(7);
    assert_eq!(read_txt(app.get_scene(), txt_id), "count=7");
    let scene_clone: SceneHandle = app.get_scene().clone();
    scene_clone.with_read(
        |_: &SceneTree| {
            let _: bool = count_sig.set(9);
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("flush deferred bind_text_into");
    assert_eq!(read_txt(app.get_scene(), txt_id), "count=9");
    ReactiveRuntime::reset();
}
