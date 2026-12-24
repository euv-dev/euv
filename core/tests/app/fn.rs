use super::*;

struct FreezeProbeGameScene {
    ticks: Rc<Cell<u32>>,
    renders: Rc<Cell<u32>>,
}

impl GameScene for FreezeProbeGameScene {
    fn fixed_update(&mut self, _dt: f32, _input: &InputState) {
        let Self { ticks, .. } = self;
        ticks.set(ticks.get().saturating_add(1));
    }

    fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let Self { renders, ticks } = self;
        renders.set(renders.get().saturating_add(1));
        let phase: f32 = ((ticks.get() % 60) as f32) * 2.0;
        ctx.clear(Color::hex(0x0F172A));
        ctx.fill_rounded_rect(
            Rect::new(10.0 + phase, 20.0, 24.0, 24.0),
            Color::hex(0x38BDF8),
            4.0,
        );
    }
}

#[test]
fn background_freeze_suspends_logic_layout_paint_render_transitions_game_and_effects_across_120_frames()
 {
    reset_reactive_runtime();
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
        let mut ctx: Context = current_context();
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
        let _: SystemEventSubscription = on_background(move || {
            bg_c.set(bg_c.get().saturating_add(1));
        });
        let _: SystemEventSubscription = on_foreground(move || {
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
                let mut inner_ctx: Context = current_context();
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
fn background_freeze_processes_lifecycle_and_system_events_wakes_and_handles_terminate() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let term_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fg_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let term_c: Rc<Cell<u32>> = term_hits.clone();
    let fg_c: Rc<Cell<u32>> = fg_hits.clone();
    let _: NodeId = app.mount(move || {
        let _: SystemEventSubscription = on_foreground(move || {
            fg_c.set(fg_c.get().saturating_add(1));
        });
        let _: SystemEventSubscription = SystemEventSubscription::on_terminate(move || {
            term_c.set(term_c.get().saturating_add(1));
        });
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::hex(0x1E293B)),
        )
    });
    let first: FrameStats = app.step_frame().unwrap();
    assert!(first.get_pixels_shaded() > 0);
    app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Paused));
    assert!(app.is_background_frozen());
    assert!(!app.should_pump_frames());
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    app.dispatch_system_event(SystemEvent::LocaleChanged("de-DE".to_string()));
    app.dispatch_system_event(SystemEvent::LowPowerModeChanged(true));
    app.dispatch_system_event(SystemEvent::MemoryWarning(MemoryPressure::Warning));
    app.dispatch_window_event(WindowEvent::Resized(wid, 640, 480, 2.0));
    let bg_wait: FrameStats = app.wait_background_events().unwrap();
    assert!(app.is_background_frozen());
    assert_eq!(bg_wait.get_layout_nodes(), 0);
    assert_eq!(bg_wait.get_draw_commands(), 0);
    assert_eq!(bg_wait.get_pixels_shaded(), 0);
    assert_eq!(
        app.get_context().get_theme_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_eq!(app.get_context().get_locale().get_untracked(), "de-DE");
    assert!(app.get_context().get_low_power_mode().get_untracked());
    assert_eq!(
        app.get_context().get_viewport_size().get_untracked(),
        Size::new(640.0, 480.0)
    );
    app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Resumed));
    let woke: FrameStats = app.wait_background_events().unwrap();
    assert!(!app.is_background_frozen());
    assert!(app.should_pump_frames());
    assert_eq!(fg_hits.get(), 1);
    assert!(woke.get_pixels_shaded() > 0);
    app.dispatch_system_event(SystemEvent::Background);
    assert!(app.is_background_frozen());
    app.dispatch_system_event(SystemEvent::Terminate);
    assert_eq!(term_hits.get(), 1);
    assert!(!app.get_running());
    assert!(!app.should_pump_frames());
}

#[test]
fn platform_backends_pause_and_resume_frame_pumps_across_all_seven_targets() {
    for target in PlatformKind::all_targets().into_iter() {
        reset_reactive_runtime();
        let backend: HeadlessPlatform =
            HeadlessPlatform::emulating(target, 2.0, SafeAreaInsets::default());
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(320, 200).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let mut app: App = App::with_platform(config_spec, Box::new(backend)).unwrap();
        let _: NodeId = app.mount(|| {
            let mut ctx: Context = current_context();
            ctx.view(
                Style::default()
                    .width(Length::Number(320.0))
                    .height(Length::Number(200.0))
                    .background(Color::hex(0x0EA5E9)),
            )
        });
        let rendered: FrameStats = app.step_frame().unwrap();
        assert!(rendered.get_pixels_shaded() > 0);
        assert!(!app.is_platform_frame_pump_paused());
        app.dispatch_system_event(SystemEvent::Background);
        assert!(app.is_background_frozen());
        assert!(!app.should_pump_frames());
        assert!(app.is_platform_frame_pump_paused());
        for _ in 0_u32..100 {
            let bg: FrameStats = app.step_frame().unwrap();
            assert_eq!(bg.get_layout_nodes(), 0);
            assert_eq!(bg.get_draw_commands(), 0);
            assert_eq!(bg.get_pixels_shaded(), 0);
        }
        app.dispatch_system_event(SystemEvent::Foreground);
        assert!(!app.is_background_frozen());
        assert!(app.should_pump_frames());
        assert!(!app.is_platform_frame_pump_paused());
        let restored: FrameStats = app.step_frame().unwrap();
        assert!(restored.get_pixels_shaded() > 0);
    }
}

#[test]
fn unresponsive_ui_recovers_from_swallowed_pointer_up_and_pointer_cancel() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cancels: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let btn_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let clicks_c: Rc<Cell<u32>> = clicks.clone();
    let cancels_c: Rc<Cell<u32>> = cancels.clone();
    let btn_c: Rc<Cell<NodeId>> = btn_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0))
                .padding(Edges::all(20.0)),
        );
        let node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(140.0))
                .height(Length::Number(48.0))
                .background(Color::hex(0x2563EB)),
        );
        ctx.on_click(node_id, move |_: &Event| {
            clicks_c.set(clicks_c.get().saturating_add(1));
        });
        ctx.on_pointer_cancel(node_id, move |_: &Event| {
            cancels_c.set(cancels_c.get().saturating_add(1));
        });
        btn_c.set(node_id);
        ctx.append(root, node_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let btn_id: NodeId = btn_cell.get();
    let hit_pt: Point = Point::new(60.0, 44.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 1);
    assert!(cancels.get() >= 1);
    assert_eq!(app.active_gesture(), ActiveGesture::Idle);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            10,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    for _ in 0_u32..55 {
        let _: FrameStats = app.step_game_frame(0.05).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            11,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            11,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 2);
    assert_eq!(app.active_gesture(), ActiveGesture::Idle);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            20,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            hit_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 3);
    let cancels_before: u32 = cancels.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            30,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 30));
    assert_eq!(app.active_gesture(), ActiveGesture::Idle);
    assert!(cancels.get() > cancels_before);
    assert_eq!(
        app.get_context().get_swipe_drag_offset().get_untracked(),
        0.0
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            31,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
    assert_eq!(app.active_gesture(), ActiveGesture::Idle);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            32,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            32,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 4);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            33,
            PointerDevice::Touch,
            hit_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.get_scene()
        .mutate_style(btn_id, |computed_style: &mut Style| {
            let _: &mut LayoutStyle = computed_style.get_mut_layout().set_display(Display::None);
        });
    let _: FrameStats = app.step_frame().unwrap();
    let pressed_after_hide: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().pressed_node(), None);
    assert_eq!(pressed_after_hide, None);
}

#[test]
fn invisible_portals_never_swallow_clicks_while_visible_portal_enforces_tier0_barrier() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let bg_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let modal_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let portal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bg_c: Rc<Cell<u32>> = bg_clicks.clone();
    let modal_c: Rc<Cell<u32>> = modal_clicks.clone();
    let portal_c: Rc<Cell<NodeId>> = portal_cell.clone();
    let root_c: Rc<Cell<NodeId>> = root_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0)),
        );
        let bg_btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0))
                .background(Color::hex(0x0F172A)),
        );
        ctx.on_click(bg_btn, move |_: &Event| {
            bg_c.set(bg_c.get().saturating_add(1));
        });
        let mut portal_style: Style = Style::default()
            .width(Length::Number(360.0))
            .height(Length::Number(240.0))
            .z_index(100)
            .background(Color::rgba(0, 0, 0, 128));
        portal_style
            .get_mut_layout()
            .set_position(Position::Fixed)
            .set_top(Some(0.0))
            .set_right(Some(0.0))
            .set_bottom(Some(0.0))
            .set_left(Some(0.0));
        let portal: NodeId = ctx.portal(portal_style);
        let modal_btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(60.0))
                .background(Color::hex(0x2563EB)),
        );
        ctx.on_click(modal_btn, move |_: &Event| {
            modal_c.set(modal_c.get().saturating_add(1));
        });
        ctx.append(portal, modal_btn);
        ctx.append_many(root, &[bg_btn, portal]);
        portal_c.set(portal);
        root_c.set(root);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let portal_id: NodeId = portal_cell.get();
    let root_id: NodeId = root_cell.get();
    let inside_modal: Point = Point::new(40.0, 30.0);
    let outside_modal: Point = Point::new(260.0, 180.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            outside_modal,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            outside_modal,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(bg_clicks.get(), 0);
    assert_eq!(modal_clicks.get(), 0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(modal_clicks.get(), 1);
    assert_eq!(bg_clicks.get(), 0);
    app.get_scene()
        .mutate_style(portal_id, |computed_style: &mut Style| {
            let _: &mut PaintStyle = computed_style.get_mut_paint().set_opacity(0.0);
        });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(bg_clicks.get(), 1);
    app.get_scene()
        .mutate_style(portal_id, |element_style: &mut Style| {
            let _: &mut PaintStyle = element_style.get_mut_paint().set_opacity(0.0005);
        });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            4,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            4,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(bg_clicks.get(), 2);
    app.get_scene()
        .mutate_style(portal_id, |resolved_style: &mut Style| {
            let _: &mut PaintStyle = resolved_style.get_mut_paint().set_opacity(1.0);
            let _: &mut LayoutStyle = resolved_style.get_mut_layout().set_display(Display::None);
        });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            5,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            5,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(bg_clicks.get(), 3);
    app.get_scene()
        .mutate_style(portal_id, |source_val: &mut Style| {
            let _: &mut LayoutStyle = source_val.get_mut_layout().set_display(Display::Flex);
            let _: &mut PaintStyle = source_val
                .get_mut_paint()
                .set_pointer_events(PointerEvents::None);
        });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            6,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            6,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(bg_clicks.get(), 4);
    app.get_scene()
        .mutate_style(portal_id, |scale_val: &mut Style| {
            let _: &mut PaintStyle = scale_val
                .get_mut_paint()
                .set_pointer_events(PointerEvents::Auto);
        });
    app.get_scene().remove_and_dispose_child(root_id, portal_id);
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            7,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            7,
            PointerDevice::Touch,
            inside_modal,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(bg_clicks.get(), 5);
}

#[test]
fn fifty_cycle_rapid_exit_terminate_background_reentry_keeps_ui_100_percent_interactive() {
    reset_reactive_runtime();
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
        let mut ctx: Context = current_context();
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
fn gesture_arena_vertical_scroll_cancels_pressed_button_and_suppresses_click() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cancels: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let clicks_c: Rc<Cell<u32>> = clicks.clone();
    let cancels_c: Rc<Cell<u32>> = cancels.clone();
    let sc_c: Rc<Cell<NodeId>> = scroll_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0)),
        );
        let node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(80.0))
                .background(Color::hex(0x2563EB)),
        );
        ctx.on_click(node_id, move |_: &Event| {
            clicks_c.set(clicks_c.get().saturating_add(1));
        });
        ctx.on_pointer_cancel(node_id, move |_: &Event| {
            cancels_c.set(cancels_c.get().saturating_add(1));
        });
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(1200.0)),
        );
        ctx.append_many(scroll, &[node_id, filler]);
        sc_c.set(scroll);
        scroll
    });
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_id: NodeId = scroll_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(80.0, 40.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(80.0, 45.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(80.0, 45.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 1);
    assert_eq!(cancels.get(), 0);
    assert_eq!(
        app.get_context()
            .get_gesture()
            .get_untracked()
            .map(|green_val: GestureEvent| green_val.get_kind()),
        Some(GestureEventKind::Tap)
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(80.0, 60.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(80.0, 20.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(
        app.active_gesture(),
        ActiveGesture::VerticalScroll(scroll_id)
    );
    assert_eq!(cancels.get(), 1);
    let pressed_during_scroll: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().pressed_node(), None);
    assert_eq!(pressed_during_scroll, None);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(80.0, 20.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 1);
    assert_eq!(app.active_gesture(), ActiveGesture::Idle);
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
    assert!(scroll_y > 20.0);
}

#[test]
fn gesture_arena_horizontal_scroll_beats_route_swipe_while_non_scrollable_allows_route_swipe() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 260).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let code_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let card_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let h_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_c: Rc<Cell<u32>> = code_clicks.clone();
    let card_c: Rc<Cell<u32>> = card_clicks.clone();
    let hs_c: Rc<Cell<NodeId>> = h_scroll_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(260.0)),
        );
        let h_scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(120.0)),
        );
        let wide_code: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(960.0))
                .height(Length::Number(100.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.on_click(wide_code, move |_: &Event| {
            code_c.set(code_c.get().saturating_add(1));
        });
        ctx.append(h_scroll, wide_code);
        let plain_card: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(120.0))
                .background(Color::hex(0x334155)),
        );
        ctx.on_click(plain_card, move |_: &Event| {
            card_c.set(card_c.get().saturating_add(1));
        });
        ctx.append_many(root, &[h_scroll, plain_card]);
        hs_c.set(h_scroll);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let h_scroll_id: NodeId = h_scroll_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(260.0, 50.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(140.0, 50.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(
        app.active_gesture(),
        ActiveGesture::HorizontalScroll(h_scroll_id)
    );
    assert_eq!(
        app.get_context().get_swipe_drag_offset().get_untracked(),
        0.0
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(140.0, 50.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let scroll_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(h_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(scroll_x > 80.0);
    assert_eq!(code_clicks.get(), 0);
    assert!(app.get_context().get_gesture().get_untracked().is_none());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(260.0, 180.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(130.0, 180.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::RouteSwipe);
    assert!(app.get_context().get_swipe_drag_offset().get_untracked() < -100.0);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(130.0, 180.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(
        app.get_context().get_swipe_drag_offset().get_untracked(),
        0.0
    );
    assert_eq!(card_clicks.get(), 0);
    assert_eq!(
        app.get_context()
            .get_gesture()
            .get_untracked()
            .map(|green_val: GestureEvent| green_val.get_kind()),
        Some(GestureEventKind::SwipeLeft)
    );
    assert_eq!(app.active_gesture(), ActiveGesture::Idle);
}

#[test]
fn gesture_arena_inertial_fling_tap_to_stop_arrests_fling_and_suppresses_click() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 260).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let clicks_c: Rc<Cell<u32>> = clicks.clone();
    let sc_c: Rc<Cell<NodeId>> = scroll_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(260.0)),
        );
        let tall_btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(2400.0))
                .background(Color::hex(0x2563EB)),
        );
        ctx.on_click(tall_btn, move |_: &Event| {
            clicks_c.set(clicks_c.get().saturating_add(1));
        });
        ctx.append(scroll, tall_btn);
        sc_c.set(scroll);
        scroll
    });
    let _: FrameStats = app.step_game_frame(0.016).unwrap();
    let scroll_id: NodeId = scroll_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(120.0, 220.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let mut y_pos: f32 = 220.0;
    for _ in 0_u32..4 {
        y_pos -= 30.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Touch,
                Point::new(120.0, y_pos),
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        let _: FrameStats = app.step_game_frame(0.016).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(120.0, y_pos),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert!(app.get_scroll_velocity().get_y() > 100.0);
    let y_before_coast: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    let _: FrameStats = app.step_game_frame(0.016).unwrap();
    let y_after_coast: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(y_after_coast > y_before_coast + 2.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(120.0, 120.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(app.get_scroll_velocity(), Point::default());
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(120.0, 120.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            Point::new(120.0, 120.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            Point::new(120.0, 120.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 1);
}

#[test]
fn gesture_arena_wheel_scroll_isolation_and_direct_drag_priority() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 260).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cancels: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let drag_moves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let drag_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let clicks_c: Rc<Cell<u32>> = clicks.clone();
    let cancels_c: Rc<Cell<u32>> = cancels.clone();
    let moves_c: Rc<Cell<u32>> = drag_moves.clone();
    let sc_c: Rc<Cell<NodeId>> = scroll_cell.clone();
    let dg_c: Rc<Cell<NodeId>> = drag_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(260.0)),
        );
        let node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(80.0))
                .background(Color::hex(0x2563EB)),
        );
        ctx.on_click(node_id, move |_: &Event| {
            clicks_c.set(clicks_c.get().saturating_add(1));
        });
        ctx.on_pointer_cancel(node_id, move |_: &Event| {
            cancels_c.set(cancels_c.get().saturating_add(1));
        });
        let slider: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(60.0))
                .background(Color::hex(0x0EA5E9)),
        );
        ctx.on_pointer_down(slider, |_: &Event| {});
        ctx.on_pointer_move(slider, move |_: &Event| {
            moves_c.set(moves_c.get().saturating_add(1));
        });
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(1200.0)),
        );
        ctx.append_many(scroll, &[node_id, slider, filler]);
        sc_c.set(scroll);
        dg_c.set(slider);
        scroll
    });
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_id: NodeId = scroll_cell.get();
    let drag_id: NodeId = drag_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(80.0, 40.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 60.0)));
    assert_eq!(cancels.get(), 1);
    assert_eq!(
        app.get_context().get_swipe_drag_offset().get_untracked(),
        0.0
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(80.0, 40.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(clicks.get(), 0);
    let after_wheel_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!((after_wheel_y - 60.0).abs() < 0.5);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 0.0));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(80.0, 110.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(140.0, 110.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::DirectDrag(drag_id));
    assert!(drag_moves.get() >= 1);
    let scroll_after_drag: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert_eq!(scroll_after_drag, 0.0);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(140.0, 110.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::Idle);
}

#[test]
fn reactive_safe_area_delayed_atomic_island_and_immersive_fullscreen_commands() {
    reset_reactive_runtime();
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
        let mut ctx: Context = current_context();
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
fn horizontal_route_swipe_crossing_code_block_never_scrolls_code_block() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let code_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cs_c: Rc<Cell<NodeId>> = code_scroll_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let page: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(320.0)),
        );
        let header: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(80.0))
                .background(Color::hex(0x0F172A)),
        );
        let code_box: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(140.0)),
        );
        let wide_code: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(1000.0))
                .height(Length::Number(120.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append(code_box, wide_code);
        ctx.append_many(page, &[header, code_box]);
        cs_c.set(code_box);
        page
    });
    let _: FrameStats = app.step_frame().unwrap();
    let code_id: NodeId = code_scroll_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(300.0, 40.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(220.0, 40.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::RouteSwipe);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(100.0, 140.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(100.0, 140.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let code_scroll_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(code_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert_eq!(code_scroll_x, 0.0);
    assert_eq!(app.active_gesture(), ActiveGesture::Idle);
}

#[test]
fn horizontal_code_block_drag_past_edge_never_triggers_route_swipe_or_parent_scroll() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = outer_cell.clone();
    let ic: Rc<Cell<NodeId>> = inner_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(320.0)),
        );
        let wide_outer_row: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(900.0))
                .height(Length::Number(40.0)),
        );
        let code_box: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(140.0)),
        );
        let wide_code: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(500.0))
                .height(Length::Number(120.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append(code_box, wide_code);
        ctx.append_many(outer, &[wide_outer_row, code_box]);
        oc.set(outer);
        ic.set(code_box);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer_id: NodeId = outer_cell.get();
    let inner_id: NodeId = inner_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(320.0, 100.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(20.0, 100.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(
        app.active_gesture(),
        ActiveGesture::HorizontalScroll(outer_id)
    );
    assert_eq!(
        app.get_context().get_swipe_drag_offset().get_untracked(),
        0.0
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(20.0, 100.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let (inner_x, outer_x): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(inner_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(outer_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
            )
        },
        (0.0, 0.0),
    );
    assert!((inner_x - 140.0).abs() <= 1.0);
    assert!(outer_x > 100.0);
    assert_eq!(
        app.get_context().get_swipe_drag_offset().get_untracked(),
        0.0
    );
    assert!(app.get_context().get_gesture().get_untracked().is_none());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(inner_id, Point::default());
            tree.set_scroll_offset(outer_id, Point::default());
            if let Some(item_count) = tree.get_node_mut(inner_id) {
                item_count
                    .get_mut_style()
                    .get_mut_paint()
                    .set_stop_scroll_propagation(true);
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(320.0, 100.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(20.0, 100.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(
        app.active_gesture(),
        ActiveGesture::HorizontalScroll(inner_id)
    );
    assert_eq!(
        app.get_context().get_swipe_drag_offset().get_untracked(),
        0.0
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            Point::new(20.0, 100.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let (locked_inner_x, locked_outer_x): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(inner_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(outer_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
            )
        },
        (0.0, 0.0),
    );
    assert!((locked_inner_x - 140.0).abs() <= 1.0);
    assert_eq!(locked_outer_x, 0.0);
    assert_eq!(
        app.get_context().get_swipe_drag_offset().get_untracked(),
        0.0
    );
    assert!(app.get_context().get_gesture().get_untracked().is_none());
}

#[test]
fn diagonal_vertical_scroll_over_code_block_never_shifts_code_block_horizontally() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let page_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pc: Rc<Cell<NodeId>> = page_cell.clone();
    let cc: Rc<Cell<NodeId>> = code_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let page: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(320.0)),
        );
        let code_box: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(140.0)),
        );
        let wide_code: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(1000.0))
                .height(Length::Number(120.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append(code_box, wide_code);
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(1200.0)),
        );
        ctx.append_many(page, &[code_box, filler]);
        pc.set(page);
        cc.set(code_box);
        page
    });
    let _: FrameStats = app.step_frame().unwrap();
    let page_id: NodeId = page_cell.get();
    let code_id: NodeId = code_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(180.0, 100.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(174.0, 60.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(150.0, 20.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            Point::new(150.0, 20.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let (page_y, code_x): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(page_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
                tree.get_node(code_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
            )
        },
        (0.0, 0.0),
    );
    assert!(page_y > 50.0);
    assert_eq!(code_x, 0.0);
}

#[test]
fn wheel_horizontal_scroll_isolates_single_code_block_and_never_leaks_outside_hover() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = outer_cell.clone();
    let ca: Rc<Cell<NodeId>> = code_a_cell.clone();
    let node_id: Rc<Cell<NodeId>> = code_b_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(320.0)),
        );
        let header: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(60.0)),
        );
        let code_a: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(100.0)),
        );
        let wide_a: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(900.0))
                .height(Length::Number(80.0)),
        );
        ctx.append(code_a, wide_a);
        let code_b: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(100.0)),
        );
        let wide_b: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(900.0))
                .height(Length::Number(80.0)),
        );
        ctx.append(code_b, wide_b);
        ctx.append_many(outer, &[header, code_a, code_b]);
        oc.set(outer);
        ca.set(code_a);
        node_id.set(code_b);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer_id: NodeId = outer_cell.get();
    let code_a_id: NodeId = code_a_cell.get();
    let code_b_id: NodeId = code_b_cell.get();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(100.0, 20.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(120.0, 0.0)));
    let (ax_0, bx_0, ox_0): (f32, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(code_a_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(code_b_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(outer_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
            )
        },
        (0.0, 0.0, 0.0),
    );
    assert_eq!(ax_0, 0.0);
    assert_eq!(bx_0, 0.0);
    assert_eq!(ox_0, 0.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(100.0, 100.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(90.0, 12.0)));
    let (ax_1, bx_1, oy_1): (f32, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(code_a_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(code_b_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(outer_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
            )
        },
        (0.0, 0.0, 0.0),
    );
    assert!((ax_1 - 90.0).abs() < 0.5);
    assert_eq!(bx_1, 0.0);
    assert_eq!(oy_1, 0.0);
}

#[test]
fn newly_created_subtree_text_updates_never_skip_frames_after_initial_layout() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let host_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let hc: Rc<Cell<NodeId>> = host_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let host: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0))
                .background(Color::hex(0xFFFFFF)),
        );
        hc.set(host);
        host
    });
    let _: FrameStats = app.step_frame().unwrap();
    let host_id: NodeId = host_cell.get();
    let txt_id: NodeId = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let label: NodeId = tree.create_text(
                "Counter: 1".to_string(),
                Style::default()
                    .width(Length::Number(220.0))
                    .height(Length::Number(32.0))
                    .font_size(18.0)
                    .color(Color::hex(0x0F172A)),
            );
            tree.append_child(host_id, label);
            label
        },
        NodeId::default(),
    );
    let f1: FrameStats = app.step_frame().unwrap();
    assert!(f1.get_pixels_shaded() > 0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_text(txt_id, "Counter: 2".to_string());
        },
        (),
    );
    let f2: FrameStats = app.step_frame().unwrap();
    assert!(f2.get_pixels_shaded() > 0);
    assert_ne!(f2.get_frame_hash(), f1.get_frame_hash());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_text(txt_id, "Counter: 12".to_string());
        },
        (),
    );
    let f3: FrameStats = app.step_frame().unwrap();
    assert!(f3.get_pixels_shaded() > 0);
    assert_ne!(f3.get_frame_hash(), f2.get_frame_hash());
}

#[test]
fn scroll_chaining_rule_a_non_scrollable_nested_container_bubbles_wheel_and_touch_to_parent() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_no_ov_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let outer_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_h_no_ov_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ov_c: Rc<Cell<NodeId>> = Rc::clone(&outer_v_cell);
    let in_c: Rc<Cell<NodeId>> = Rc::clone(&inner_no_ov_cell);
    let oh_c: Rc<Cell<NodeId>> = Rc::clone(&outer_h_cell);
    let ih_c: Rc<Cell<NodeId>> = Rc::clone(&inner_h_no_ov_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let outer_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(180.0)),
        );
        let inner_no_ov: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(120.0)),
        );
        let short_child: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(60.0))
                .background(Color::hex(0x334155)),
        );
        let tall_filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(500.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append(inner_no_ov, short_child);
        ctx.append_many(outer_v, &[inner_no_ov, tall_filler]);
        let outer_h: NodeId = ctx.scroll_view(
            Style::default()
                .row()
                .width(Length::Number(400.0))
                .height(Length::Number(140.0)),
        );
        let inner_h_no_ov: NodeId = ctx.scroll_view(
            Style::default()
                .row()
                .width(Length::Number(300.0))
                .height(Length::Number(120.0)),
        );
        let narrow_child: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(100.0))
                .background(Color::hex(0x475569)),
        );
        let wide_filler: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(600.0))
                .height(Length::Number(120.0))
                .background(Color::hex(0x0F172A)),
        );
        ctx.append(inner_h_no_ov, narrow_child);
        ctx.append_many(outer_h, &[inner_h_no_ov, wide_filler]);
        ctx.append_many(root, &[outer_v, outer_h]);
        ov_c.set(outer_v);
        in_c.set(inner_no_ov);
        oh_c.set(outer_h);
        ih_c.set(inner_h_no_ov);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer_v: NodeId = outer_v_cell.get();
    let inner_no_ov: NodeId = inner_no_ov_cell.get();
    let outer_h: NodeId = outer_h_cell.get();
    let inner_h_no_ov: NodeId = inner_h_no_ov_cell.get();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 50.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (ov_y1, in_y1): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
                tree.get_node(inner_no_ov)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
            )
        },
        (0.0, 0.0),
    );
    assert!((ov_y1 - 80.0).abs() <= 0.5);
    assert!(in_y1.abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(11, 100.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(11, 100.0, 80.0),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::VerticalScroll(outer_v));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(11, 100.0, 80.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let ov_y2: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(outer_v)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(ov_y2 < ov_y1 - 30.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 240.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(90.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (oh_x1, ih_x1): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_h)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(inner_h_no_ov)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
            )
        },
        (0.0, 0.0),
    );
    assert!((oh_x1 - 90.0).abs() <= 0.5);
    assert!(ih_x1.abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(12, 160.0, 240.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(12, 80.0, 240.0),
    ));
    assert_eq!(
        app.active_gesture(),
        ActiveGesture::HorizontalScroll(outer_h)
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(12, 80.0, 240.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let oh_x2: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(outer_h)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(oh_x2 > oh_x1 + 50.0);
}

#[test]
fn scroll_chaining_rule_b_vertical_horizontal_and_cross_axis_boundaries_and_partial_delta_handoff()
{
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 400).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_h_in_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let outer_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_v_in_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ov_c: Rc<Cell<NodeId>> = Rc::clone(&outer_v_cell);
    let iv_c: Rc<Cell<NodeId>> = Rc::clone(&inner_v_cell);
    let ihv_c: Rc<Cell<NodeId>> = Rc::clone(&inner_h_in_v_cell);
    let oh_c: Rc<Cell<NodeId>> = Rc::clone(&outer_h_cell);
    let ih_c: Rc<Cell<NodeId>> = Rc::clone(&inner_h_cell);
    let ivh_c: Rc<Cell<NodeId>> = Rc::clone(&inner_v_in_h_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(400.0)),
        );
        let outer_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(200.0)),
        );
        let top_pad: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(60.0)),
        );
        let inner_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(80.0)),
        );
        let inner_v_content: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(380.0))
                .height(Length::Number(180.0))
                .background(Color::hex(0x334155)),
        );
        ctx.append(inner_v, inner_v_content);
        let inner_h_in_v: NodeId = ctx.scroll_view(
            Style::default()
                .row()
                .width(Length::Number(400.0))
                .height(Length::Number(60.0)),
        );
        let wide_strip: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(700.0))
                .height(Length::Number(50.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append(inner_h_in_v, wide_strip);
        let bottom_pad: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(400.0)),
        );
        ctx.append_many(outer_v, &[top_pad, inner_v, inner_h_in_v, bottom_pad]);
        let outer_h: NodeId = ctx.scroll_view(
            Style::default()
                .row()
                .width(Length::Number(400.0))
                .height(Length::Number(200.0)),
        );
        let left_pad: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(80.0))
                .height(Length::Number(180.0)),
        );
        let inner_h: NodeId = ctx.scroll_view(
            Style::default()
                .row()
                .width(Length::Number(160.0))
                .height(Length::Number(180.0)),
        );
        let inner_h_content: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(260.0))
                .height(Length::Number(160.0))
                .background(Color::hex(0x475569)),
        );
        ctx.append(inner_h, inner_h_content);
        let inner_v_in_h: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(160.0))
                .height(Length::Number(180.0)),
        );
        let tall_strip: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(140.0))
                .height(Length::Number(360.0))
                .background(Color::hex(0x0F172A)),
        );
        ctx.append(inner_v_in_h, tall_strip);
        let right_pad: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(500.0))
                .height(Length::Number(180.0)),
        );
        ctx.append_many(outer_h, &[left_pad, inner_h, inner_v_in_h, right_pad]);
        ctx.append_many(root, &[outer_v, outer_h]);
        ov_c.set(outer_v);
        iv_c.set(inner_v);
        ihv_c.set(inner_h_in_v);
        oh_c.set(outer_h);
        ih_c.set(inner_h);
        ivh_c.set(inner_v_in_h);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer_v: NodeId = outer_v_cell.get();
    let inner_v: NodeId = inner_v_cell.get();
    let inner_h_in_v: NodeId = inner_h_in_v_cell.get();
    let outer_h: NodeId = outer_h_cell.get();
    let inner_h: NodeId = inner_h_cell.get();
    let inner_v_in_h: NodeId = inner_v_in_h_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer_v, Point::new(0.0, 50.0));
            tree.set_scroll_offset(outer_h, Point::new(60.0, 0.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let iv_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rect_bounds: Rect = tree.node_screen_bounds(inner_v).unwrap();
            Point::new(
                rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(iv_pt.get_x(), iv_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -30.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (ov_y, iv_y): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
                tree.get_node(inner_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
            )
        },
        (0.0, 0.0),
    );
    assert!((iv_y - 0.0).abs() <= 0.5);
    assert!((ov_y - 20.0).abs() <= 0.5);
    let iv_pt2: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let clip_bounds: Rect = tree.node_screen_bounds(inner_v).unwrap();
            Point::new(
                clip_bounds.get_x() + clip_bounds.get_width() * 0.5,
                clip_bounds.get_y() + clip_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(iv_pt2.get_x(), iv_pt2.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 40.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (ov_mid, iv_mid): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
                tree.get_node(inner_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
            )
        },
        (0.0, 0.0),
    );
    assert!((iv_mid - 40.0).abs() <= 0.5);
    assert!((ov_mid - 20.0).abs() <= 0.5);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 110.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (ov_after_partial, iv_at_max): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
                tree.get_node(inner_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
            )
        },
        (0.0, 0.0),
    );
    assert!((iv_at_max - 100.0).abs() <= 0.5);
    assert!((ov_after_partial - 70.0).abs() <= 0.5);
    let iv_pt3: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let region_bounds: Rect = tree.node_screen_bounds(inner_v).unwrap();
            Point::new(
                region_bounds.get_x() + region_bounds.get_width() * 0.5,
                region_bounds.get_y() + region_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(iv_pt3.get_x(), iv_pt3.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 30.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let ov_after_bottom: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(outer_v)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!((ov_after_bottom - 100.0).abs() <= 0.5);
    let ihv_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let blue_val: Rect = tree.node_screen_bounds(inner_h_in_v).unwrap();
            Point::new(
                blue_val.get_x() + blue_val.get_width() * 0.5,
                blue_val.get_y() + blue_val.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(ihv_pt.get_x(), ihv_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 50.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (ov_cross, ihv_x): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
                tree.get_node(inner_h_in_v)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
            )
        },
        (0.0, 0.0),
    );
    assert!((ov_cross - 150.0).abs() <= 0.5);
    assert!(ihv_x.abs() <= 0.01);
    let ih_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let byte_val: Rect = tree.node_screen_bounds(inner_h).unwrap();
            Point::new(
                byte_val.get_x() + byte_val.get_width() * 0.5,
                byte_val.get_y() + byte_val.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(ih_pt.get_x(), ih_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(-25.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (oh_left, ih_left): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_h)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(inner_h)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
            )
        },
        (0.0, 0.0),
    );
    assert!(ih_left.abs() <= 0.5);
    assert!((oh_left - 35.0).abs() <= 0.5);
    let ih_pt2: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds_val: Rect = tree.node_screen_bounds(inner_h).unwrap();
            Point::new(
                bounds_val.get_x() + bounds_val.get_width() * 0.5,
                bounds_val.get_y() + bounds_val.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(ih_pt2.get_x(), ih_pt2.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(140.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (oh_right, ih_right): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_h)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(inner_h)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
            )
        },
        (0.0, 0.0),
    );
    assert!((ih_right - 100.0).abs() <= 0.5);
    assert!((oh_right - 75.0).abs() <= 0.5);
    let ivh_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let second_val: Rect = tree.node_screen_bounds(inner_v_in_h).unwrap();
            Point::new(
                second_val.get_x() + second_val.get_width() * 0.5,
                second_val.get_y() + second_val.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(ivh_pt.get_x(), ivh_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(45.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (oh_cross, ivh_y): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(outer_h)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x(),
                tree.get_node(inner_v_in_h)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
            )
        },
        (0.0, 0.0),
    );
    assert!((oh_cross - 120.0).abs() <= 0.5);
    assert!(ivh_y.abs() <= 0.01);
}

#[test]
fn scroll_chaining_touch_boundary_handoff_smooth_wheel_overlay_barrier_and_resize_clamp() {
    reset_reactive_runtime();
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::with_platform(config_spec, Box::new(backend)).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let portal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let ic: Rc<Cell<NodeId>> = Rc::clone(&inner_cell);
    let pc: Rc<Cell<NodeId>> = Rc::clone(&portal_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0)),
        );
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0)),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Number(140.0)),
        );
        let inner_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(220.0))
                .background(Color::hex(0x334155)),
        );
        ctx.append(inner, inner_body);
        let outer_filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(600.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append_many(outer, &[inner, outer_filler]);
        let mut portal_st: Style = Style::default();
        portal_st
            .get_mut_layout()
            .set_display(Display::None)
            .set_position(Position::Fixed)
            .set_top(Some(0.0))
            .set_left(Some(0.0))
            .set_width(Length::Percent(100.0))
            .set_height(Length::Percent(100.0))
            .set_z_index(100);
        portal_st
            .get_mut_paint()
            .set_background(Some(Color::rgba(0, 0, 0, 140)));
        let portal: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_portal(portal_st),
            NodeId::default(),
        );
        ctx.append_many(root, &[outer, portal]);
        oc.set(outer);
        ic.set(inner);
        pc.set(portal);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let inner: NodeId = inner_cell.get();
    let portal: NodeId = portal_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(21, 180.0, 120.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(21, 180.0, 60.0),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::VerticalScroll(inner));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(21, 180.0, 0.0),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::VerticalScroll(outer));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(21, 180.0, 0.0),
    ));
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (inner_y_touch, outer_y_touch): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(inner)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
                tree.get_node(outer)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
            )
        },
        (0.0, 0.0),
    );
    assert!((inner_y_touch - 80.0).abs() <= 1.0);
    assert!(outer_y_touch > 25.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(inner, Point::new(0.0, 50.0));
            tree.set_scroll_offset(outer, Point::new(0.0, 0.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(180.0, 70.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    for _ in 0..45 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (inner_smooth, outer_smooth): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(inner)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
                tree.get_node(outer)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y(),
            )
        },
        (0.0, 0.0),
    );
    assert!((inner_smooth - 80.0).abs() <= 1.0);
    assert!(outer_smooth > 70.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(item_count) = tree.get_node_mut(portal) {
                item_count
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
            }
            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            let dirty_all: u16 = dirty_l | DIRTY_PAINT;
            tree.mark_dirty(portal, dirty_all);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(180.0, 160.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let outer_behind_portal: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(outer)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!((outer_behind_portal - outer_smooth).abs() <= 0.5);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node_entry) = tree.get_node_mut(portal) {
                node_entry
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::None);
            }
            tree.set_scroll_offset(outer, Point::new(0.0, 420.0));
            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            let dirty_all: u16 = dirty_l | DIRTY_PAINT;
            tree.mark_dirty(portal, dirty_all);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.queue_window_command(WindowCommand::SetSize(wid, 360, 680));
    app.dispatch_window_event(WindowEvent::Resized(wid, 360, 680, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    let (clamped_y, new_max_y): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let layout_box: LayoutBox = tree.get_node(outer).unwrap().get_layout_box();
            let max_y: f32 = (layout_box.get_content_size().get_height()
                - layout_box.get_content_bounds().get_height())
            .max(0.0);
            (layout_box.get_scroll_offset().get_y(), max_y)
        },
        (0.0, 0.0),
    );
    assert!(new_max_y < 100.0);
    assert!(clamped_y <= new_max_y + 0.5);
}

#[test]
fn surface_present_distinguishes_skip_submit_failure_and_auto_retries_same_generation() {
    struct FailOncePlatform {
        inner: HeadlessPlatform,
        remaining_failures: u32,
    }
    impl WindowController for FailOncePlatform {
        fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
            self.inner.apply_command(command)
        }
    }
    impl PlatformBackend for FailOncePlatform {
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
        fn present_framebuffer(
            &mut self,
            window_id: WindowId,
            framebuffer: &Framebuffer,
        ) -> Result<(), PlatformError> {
            if self.remaining_failures > 0 {
                self.remaining_failures -= 1;
                return Err(PlatformError::SurfaceError(
                    "transient swapchain timeout".to_string(),
                ));
            }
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
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let backend: Box<dyn PlatformBackend> = Box::new(FailOncePlatform {
        inner: HeadlessPlatform::default(),
        remaining_failures: 1,
    });
    let mut app: App = App::with_platform(config_spec, backend).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(60.0))
                .background(Color::rgb(59, 130, 246)),
        )
    });
    let first_res: Result<FrameStats, PlatformError> = app.step_frame();
    assert!(first_res.is_err());
    assert_eq!(
        app.last_frame_telemetry().get_submit_outcome(),
        FrameSubmitOutcome::SubmitFailed
    );
    assert!(app.get_surface_present().should_retry_same_generation());
    assert!(
        app.last_frame_telemetry()
            .present_timestamp_ns_sample()
            .is_none()
    );
    let retry_stats: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        retry_stats.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
    assert!(!app.get_surface_present().should_retry_same_generation());
    assert!(
        app.last_frame_telemetry()
            .present_timestamp_ns_sample()
            .is_some()
    );
    assert!(
        app.last_frame_telemetry()
            .completed_frame_rate_hz_sample()
            .is_some()
    );
    let idle_stats: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        idle_stats.get_submit_outcome(),
        FrameSubmitOutcome::SkippedNoDamage
    );
    let idle_tel: FrameTelemetry = app.last_frame_telemetry();
    assert!(idle_tel.get_is_idle());
    assert_eq!(
        idle_tel.get_submit_outcome(),
        FrameSubmitOutcome::SkippedNoDamage
    );
    assert!(idle_tel.completed_frame_rate_hz_sample().is_none());
    assert!(idle_tel.present_timestamp_ns_sample().is_none());
}

#[test]
fn route_prewarmer_enforces_budgets_invalidates_context_and_cancels_on_memory_pressure() {
    let mut prewarmer: RoutePrewarmer = RoutePrewarmer::with_limits(8, 128 * 1024, 64 * 1024);
    let ctx_light: PrewarmContextKey = PrewarmContextKey::from_context(1, ThemeMode::Light, 2.0);
    let _: usize = prewarmer.invalidate_context(ctx_light);
    assert!(prewarmer.enqueue(RoutePrewarmTask::new(
        "/details".to_string(),
        PrewarmWorkKind::TextShaping,
        ctx_light,
        16 * 1024,
        600,
    )));
    assert!(prewarmer.enqueue(RoutePrewarmTask::new(
        "/details".to_string(),
        PrewarmWorkKind::ImageDecode,
        ctx_light,
        48 * 1024,
        900,
    )));
    assert!(prewarmer.enqueue(RoutePrewarmTask::new(
        "/settings".to_string(),
        PrewarmWorkKind::PipelineWarmup,
        ctx_light,
        16 * 1024,
        800,
    )));
    let done_slice: usize = prewarmer.step_budgeted(ctx_light, 1_000);
    assert_eq!(done_slice, 1);
    assert!(prewarmer.get_budget_deferrals() >= 1);
    let done_more: usize = prewarmer.step_budgeted(ctx_light, 2_000);
    assert_eq!(done_more, 2);
    let art: PrewarmedRouteArtifact = prewarmer
        .take_ready_artifact("/details", ctx_light)
        .expect("matching context artifact");
    assert_eq!(art.get_prepared_items(), 2);
    let ctx_dark: PrewarmContextKey = PrewarmContextKey::from_context(1, ThemeMode::Dark, 2.0);
    assert!(
        prewarmer
            .take_ready_artifact("/settings", ctx_dark)
            .is_none()
    );
    assert!(prewarmer.get_invalidated_artifacts() >= 1);
    reset_reactive_runtime();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let app_ctx: PrewarmContextKey = app.get_route_prewarmer().get_active_context();
    assert!(app.get_mut_route_prewarmer().enqueue(RoutePrewarmTask::new(
        "/next".to_string(),
        PrewarmWorkKind::GlyphRaster,
        app_ctx,
        8192,
        300,
    )));
    app.dispatch_system_event(SystemEvent::MemoryWarning(MemoryPressure::Critical));
    assert!(!app.get_route_prewarmer().get_enabled());
    assert!(app.get_route_prewarmer().get_pending().is_empty());
    assert!(
        app.get_renderer()
            .get_fallback_policy()
            .verify_no_visual_degradation(&app.get_renderer().semantics_contract(1.0))
    );
}

#[test]
fn page_lifecycle_freeze_resume_evict_destroy_generation_guards_and_boundary_events() {
    let policy: PageBudgetPolicy = PageBudgetPolicy::new(0, 64 * 1024, 32 * 1024);
    let mut ctrl: PageLifecycleController = PageLifecycleController::with_budget(policy);
    let parent_tok: PageGenerationToken = ctrl.register_page(
        "/home".to_string(),
        PageRetention::Freeze,
        None,
        120 * 1024,
        90 * 1024,
    );
    let child_tok: PageGenerationToken = ctrl.register_page(
        "/home/tab".to_string(),
        PageRetention::Freeze,
        Some(parent_tok.get_page_id()),
        40 * 1024,
        10 * 1024,
    );
    let draft_tok: PageGenerationToken = ctrl.register_page(
        "/editor".to_string(),
        PageRetention::Freeze,
        None,
        80 * 1024,
        0,
    );
    let _: usize = ctrl.apply_boundary_event(LifecycleBoundaryEvent::OsBackground);
    assert_eq!(ctrl.get_os_background_events(), 1);
    assert_eq!(
        ctrl.get_pages()[&parent_tok.get_page_id()].get_freeze_count(),
        0
    );
    assert!(ctrl.get_pages()[&parent_tok.get_page_id()].get_os_background_suspended());
    let _: usize = ctrl.apply_boundary_event(LifecycleBoundaryEvent::SurfaceLost {
        surface_generation: 2,
    });
    assert!(ctrl.get_pages()[&parent_tok.get_page_id()].get_has_surface_lost());
    assert_eq!(
        ctrl.get_pages()[&parent_tok.get_page_id()].get_freeze_count(),
        0
    );
    let _: usize = ctrl.apply_boundary_event(LifecycleBoundaryEvent::SurfaceRecreated {
        surface_generation: 3,
    });
    assert!(!ctrl.get_pages()[&parent_tok.get_page_id()].get_has_surface_lost());
    let frozen_first: Vec<u64> = ctrl.freeze_page(
        parent_tok.get_page_id(),
        Some(PageSnapshot::capture(
            "/home".to_string(),
            parent_tok.get_generation(),
            Point::new(0.0, 240.0),
            Some("search_input".to_string()),
            String::new(),
            (false, false),
            1,
        )),
    );
    assert_eq!(
        frozen_first,
        vec![parent_tok.get_page_id(), child_tok.get_page_id()]
    );
    let frozen_again: Vec<u64> = ctrl.freeze_page(parent_tok.get_page_id(), None);
    assert!(frozen_again.is_empty());
    assert_eq!(
        ctrl.get_pages()[&parent_tok.get_page_id()].get_freeze_count(),
        1
    );
    assert_eq!(
        ctrl.get_pages()[&child_tok.get_page_id()].get_freeze_count(),
        1
    );
    let _: Vec<u64> = ctrl.freeze_page(
        draft_tok.get_page_id(),
        Some(PageSnapshot::capture(
            "/editor".to_string(),
            draft_tok.get_generation(),
            Point::new(0.0, 48.0),
            None,
            "unsaved note".to_string(),
            (true, false),
            1,
        )),
    );
    let report1: PageEvictionReport = ctrl.enforce_budget();
    assert!(report1.get_reconstructible_bytes_freed() > 0);
    assert!(
        report1
            .get_evicted_page_ids()
            .contains(&parent_tok.get_page_id())
    );
    assert_eq!(report1.get_protected_unsaved_pages(), 1);
    assert_eq!(
        ctrl.get_pages()[&draft_tok.get_page_id()].get_phase(),
        LifecyclePhase::Frozen
    );
    assert!(ctrl.persist_page_draft(draft_tok.get_page_id(), "persisted note".to_string()));
    let report2: PageEvictionReport = ctrl.enforce_budget();
    assert_eq!(report2.get_protected_unsaved_pages(), 0);
    assert!(!ctrl.is_token_current(parent_tok));
    let mut stale_ran: bool = false;
    assert!(!ctrl.try_commit_async_callback(parent_tok, || {
        stale_ran = true;
    }));
    assert!(!stale_ran);
    assert_eq!(ctrl.get_stale_callbacks_blocked(), 1);
    let (resumed_tok, restored_snap, host_dirty): (
        PageGenerationToken,
        Option<PageSnapshot>,
        bool,
    ) = ctrl.resume_page(parent_tok.get_page_id(), 5).unwrap();
    assert!(resumed_tok.get_generation() > parent_tok.get_generation());
    assert!(host_dirty);
    assert_eq!(
        restored_snap.unwrap().get_scroll_offset(),
        Point::new(0.0, 240.0)
    );
    let mut fresh_ran: bool = false;
    assert!(ctrl.try_commit_async_callback(resumed_tok, || {
        fresh_ran = true;
    }));
    assert!(fresh_ran);
    let destroyed: Vec<PageGenerationToken> = ctrl.destroy_page(parent_tok.get_page_id());
    assert_eq!(destroyed.len(), 2);
    assert_eq!(
        ctrl.get_pages()[&parent_tok.get_page_id()].get_phase(),
        LifecyclePhase::Destroyed
    );
    assert!(!ctrl.get_pages()[&parent_tok.get_page_id()].get_has_snapshot());
    assert!(!ctrl.try_commit_async_callback(resumed_tok, || {}));
    assert!(ctrl.resume_page(parent_tok.get_page_id(), 6).is_none());
}

#[test]
fn resource_accountant_deduplicates_owners_tracks_fence_release_and_attributes_leaks() {
    let mut acc: ResourceAccountant = ResourceAccountant::default();
    let frozen_owner: ResourceOwnerId = ResourceOwnerId::new(ResourceOwnerKind::Page, 1, 1);
    let doomed_owner: ResourceOwnerId = ResourceOwnerId::new(ResourceOwnerKind::Page, 2, 1);
    acc.register_resource(
        frozen_owner,
        TrackedResourceKind::SceneNode,
        100,
        256,
        ResourceRetentionClass::ExpectedRetained,
    );
    acc.register_resource(
        frozen_owner,
        TrackedResourceKind::SceneNode,
        100,
        256,
        ResourceRetentionClass::ExpectedRetained,
    );
    acc.register_resource(
        doomed_owner,
        TrackedResourceKind::Subscription,
        200,
        128,
        ResourceRetentionClass::Active,
    );
    acc.register_resource(
        doomed_owner,
        TrackedResourceKind::GpuTexture,
        300,
        65_536,
        ResourceRetentionClass::Active,
    );
    acc.set_page_counts(0, 1, 0, 1);
    let remaining: usize = acc.mark_owner_destroyed(doomed_owner, 1_000, 10);
    assert_eq!(remaining, 2);
    let snap_before_grace: ResourceAccountingSnapshot = acc.snapshot(1_200, 1_000);
    assert_eq!(snap_before_grace.get_scene_nodes(), 1);
    assert_eq!(snap_before_grace.get_destroyed_owner_live_objects(), 0);
    assert_eq!(snap_before_grace.get_expected_retained_objects(), 3);
    let released_gpu: usize = acc.complete_gpu_fence(10);
    assert_eq!(released_gpu, 1);
    let snap_after_grace: ResourceAccountingSnapshot = acc.snapshot(2_500, 1_000);
    assert_eq!(snap_after_grace.get_gpu_textures(), 0);
    assert_eq!(snap_after_grace.get_expected_retained_objects(), 1);
    assert_eq!(snap_after_grace.get_destroyed_owner_live_objects(), 1);
    assert_eq!(snap_after_grace.get_leaks().len(), 1);
    assert_eq!(snap_after_grace.get_leaks()[0].get_owner(), doomed_owner);
    assert_eq!(
        snap_after_grace.get_leaks()[0].get_kind(),
        TrackedResourceKind::Subscription
    );
}

#[test]
fn passive_canvas_in_scroll_view_scrolls_and_chains_while_interactive_canvas_keeps_direct_drag() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 520).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let page_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_scroll_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let passive_canvas_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let interactive_scroll_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let interactive_canvas_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let interactive_drag_moves: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let page_c: Rc<Cell<NodeId>> = Rc::clone(&page_slot);
    let inner_c: Rc<Cell<NodeId>> = Rc::clone(&inner_scroll_slot);
    let passive_c: Rc<Cell<NodeId>> = Rc::clone(&passive_canvas_slot);
    let inter_scroll_c: Rc<Cell<NodeId>> = Rc::clone(&interactive_scroll_slot);
    let inter_canvas_c: Rc<Cell<NodeId>> = Rc::clone(&interactive_canvas_slot);
    let inter_moves_c: Rc<Cell<usize>> = Rc::clone(&interactive_drag_moves);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scene: SceneHandle = ctx.get_scene().clone();
        let mut page_st: Style = Style::default();
        page_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Number(360.0))
            .set_height(Length::Number(520.0));
        let mut inner_st: Style = Style::default();
        inner_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_align_items(AlignItems::Start)
            .set_width(Length::Number(340.0))
            .set_height(Length::Number(220.0))
            .set_flex_shrink(0.0);
        let mut passive_st: Style = Style::default();
        passive_st
            .get_mut_layout()
            .set_width(Length::Number(720.0))
            .set_height(Length::Number(520.0))
            .set_flex_shrink(0.0);
        let mut inter_scroll_st: Style = Style::default();
        inter_scroll_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_align_items(AlignItems::Start)
            .set_width(Length::Number(340.0))
            .set_height(Length::Number(180.0))
            .set_flex_shrink(0.0);
        let mut inter_canvas_st: Style = Style::default();
        inter_canvas_st
            .get_mut_layout()
            .set_width(Length::Number(640.0))
            .set_height(Length::Number(420.0))
            .set_flex_shrink(0.0);
        let mut spacer_st: Style = Style::default();
        spacer_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Number(900.0))
            .set_flex_shrink(0.0);
        let (root_id, inner_id, passive_id, inter_sc_id, inter_cv_id): (
            NodeId,
            NodeId,
            NodeId,
            NodeId,
            NodeId,
        ) = scene.with_write(
            |tree: &mut SceneTree| {
                let p_id: NodeId = tree.create_scroll_view(page_st);
                let in_sc: NodeId = tree.create_scroll_view(inner_st);
                let p_cv: NodeId = tree.create_canvas(
                    passive_st,
                    Rc::new(RefCell::new(
                        |_rect_bounds: Rect, _display_list: &mut DisplayList| {},
                    )),
                );
                tree.append_child(in_sc, p_cv);
                let it_sc: NodeId = tree.create_scroll_view(inter_scroll_st);
                let it_cv: NodeId = tree.create_canvas(
                    inter_canvas_st,
                    Rc::new(RefCell::new(
                        |_clip_bounds: Rect, _draw_commands: &mut DisplayList| {},
                    )),
                );
                tree.append_child(it_sc, it_cv);
                let sp: NodeId = tree.create_view(spacer_st);
                tree.append_children(p_id, &[in_sc, it_sc, sp]);
                (p_id, in_sc, p_cv, it_sc, it_cv)
            },
            (
                NodeId::default(),
                NodeId::default(),
                NodeId::default(),
                NodeId::default(),
                NodeId::default(),
            ),
        );
        let moves_down: Rc<Cell<usize>> = Rc::clone(&inter_moves_c);
        ctx.on_pointer_down(inter_cv_id, move |_: &Event| {
            let _: usize = moves_down.get();
        });
        ctx.on_pointer_move(inter_cv_id, move |_: &Event| {
            inter_moves_c.set(inter_moves_c.get() + 1);
        });
        page_c.set(root_id);
        inner_c.set(inner_id);
        passive_c.set(passive_id);
        inter_scroll_c.set(inter_sc_id);
        inter_canvas_c.set(inter_cv_id);
        root_id
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let page_id: NodeId = page_slot.get();
    let inner_id: NodeId = inner_scroll_slot.get();
    let passive_id: NodeId = passive_canvas_slot.get();
    let inter_sc_id: NodeId = interactive_scroll_slot.get();
    let inter_cv_id: NodeId = interactive_canvas_slot.get();
    let passive_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let sc_b: Rect = tree.node_screen_bounds(inner_id).unwrap();
            let cv_b: Rect = tree.node_screen_bounds(passive_id).unwrap();
            let point_coords: Point = Point::new(
                sc_b.get_x() + sc_b.get_width() * 0.5,
                sc_b.get_y() + sc_b.get_height() * 0.5,
            );
            assert!(cv_b.contains(point_coords));
            assert_eq!(hit_test(tree, point_coords), Some(passive_id));
            point_coords
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(passive_center.get_x(), passive_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(48.0, 52.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let off_after_2d_wheel: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(off_after_2d_wheel.get_x() > 30.0);
    assert!(off_after_2d_wheel.get_y() > 30.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(inner_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, passive_center.get_x(), passive_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, passive_center.get_x() - 80.0, passive_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, passive_center.get_x() - 80.0, passive_center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let off_after_touch_x: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(off_after_touch_x.get_x() > 40.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, passive_center.get_x(), passive_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, passive_center.get_x(), passive_center.get_y() - 90.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, passive_center.get_x(), passive_center.get_y() - 90.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let off_after_touch_y: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(off_after_touch_y.get_y() > 40.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(inner_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(passive_center.get_x(), passive_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(passive_center.get_x() - 60.0, passive_center.get_y() - 55.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(passive_center.get_x() - 60.0, passive_center.get_y() - 55.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let off_after_mouse_pan: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(off_after_mouse_pan.get_x() > 30.0);
    assert!(off_after_mouse_pan.get_y() > 30.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(inner_id, Point::new(0.0, 9999.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(3, passive_center.get_x(), passive_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(3, passive_center.get_x(), passive_center.get_y() - 90.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(3, passive_center.get_x(), passive_center.get_y() - 90.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_after_chain: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(page_y_after_chain > 35.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let inter_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let sc_b: Rect = tree.node_screen_bounds(inter_sc_id).unwrap();
            let cursor_point: Point = Point::new(
                sc_b.get_x() + sc_b.get_width() * 0.5,
                sc_b.get_y() + sc_b.get_height() * 0.5,
            );
            assert_eq!(hit_test(tree, cursor_point), Some(inter_cv_id));
            cursor_point
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(4, inter_center.get_x(), inter_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(4, inter_center.get_x() - 75.0, inter_center.get_y() - 65.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(4, inter_center.get_x() - 75.0, inter_center.get_y() - 65.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let inter_scroll_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inter_sc_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert_eq!(inter_scroll_off, Point::default());
    assert!(interactive_drag_moves.get() >= 1);
}

#[test]
fn text_select_mode_none_blocks_drag_and_multi_span_multi_line_select_and_copy() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 420).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let sel_tint: Color = Color::rgba(37, 99, 235, 96);
    let ids: (
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
    ) = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let col: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .width(Length::Number(600.0))
                    .padding(Edges::all(16.0))
                    .gap(10.0),
            );
            let default_txt: NodeId = tree.create_text(
                "Default disabled text".to_string(),
                Style::default().font_size(14.0).color(COLOR_BLACK),
            );
            let code_box: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .gap(4.0)
                    .text_select(TextSelectMode::SelectAndCopy)
                    .selection_color(sel_tint),
            );
            fn make_span(scene_tree: &mut SceneTree, text_value: &str) -> NodeId {
                scene_tree.create_text(
                    text_value.to_string(),
                    Style::default()
                        .font_size(14.0)
                        .font_family(FontFamily::Monospace)
                        .color(COLOR_BLACK),
                )
            }
            fn make_gutter(scene_tree: &mut SceneTree, num: &str) -> NodeId {
                let g_row: NodeId = scene_tree.create_view(
                    Style::default()
                        .row()
                        .width(Length::Number(32.0))
                        .text_select(TextSelectMode::None),
                );
                let g_txt: NodeId = scene_tree.create_text(
                    num.to_string(),
                    Style::default()
                        .font_size(13.0)
                        .font_family(FontFamily::Monospace)
                        .color(COLOR_BLACK)
                        .text_select(TextSelectMode::None),
                );
                scene_tree.append_child(g_row, g_txt);
                g_row
            }
            let row1: NodeId = tree.create_view(Style::default().row());
            let g1: NodeId = make_gutter(tree, "1");
            let r1_code: NodeId = tree.create_view(Style::default().row());
            let s1_a: NodeId = make_span(tree, "pub ");
            let s1_b: NodeId = make_span(tree, "fn ");
            let s1_c: NodeId = make_span(tree, "demo()");
            tree.append_children(r1_code, &[s1_a, s1_b, s1_c]);
            tree.append_children(row1, &[g1, r1_code]);
            let row2: NodeId = tree.create_view(Style::default().row());
            let g2: NodeId = make_gutter(tree, "2");
            let r2_code: NodeId = tree.create_view(Style::default().row());
            let s2_a: NodeId = make_span(tree, "let ");
            let s2_b: NodeId = make_span(tree, "val = 42;");
            tree.append_children(r2_code, &[s2_a, s2_b]);
            tree.append_children(row2, &[g2, r2_code]);
            let row3: NodeId = tree.create_view(Style::default().row());
            let g3: NodeId = make_gutter(tree, "3");
            let r3_code: NodeId = tree.create_view(Style::default().row());
            let s3_a: NodeId = make_span(tree, "val + 1");
            tree.append_child(r3_code, s3_a);
            tree.append_children(row3, &[g3, r3_code]);
            tree.append_children(code_box, &[row1, row2, row3]);
            let all_box: NodeId = tree.create_view(
                Style::default()
                    .row()
                    .gap(4.0)
                    .text_select(TextSelectMode::All),
            );
            let all_badge: NodeId = tree.create_text(
                "SKIP".to_string(),
                Style::default()
                    .font_size(12.0)
                    .color(COLOR_BLACK)
                    .text_select(TextSelectMode::None),
            );
            let all_a: NodeId = make_span(tree, "token_alpha");
            let all_b: NodeId = make_span(tree, "_beta");
            tree.append_children(all_box, &[all_badge, all_a, all_b]);
            tree.append_children(col, &[default_txt, code_box, all_box]);
            tree.replace_children(root, vec![col]);
            (default_txt, g1, s1_a, s1_c, s2_a, s2_b, s3_a, all_a)
        },
        (
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
        ),
    );
    let (default_txt, g1, s1_a, s1_c, s2_a, s2_b, s3_a, all_a): (
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
    ) = ids;
    let _: FrameStats = app.step_frame().unwrap();
    let (m_def, m_gut, m_code, m_all): (
        TextSelectMode,
        TextSelectMode,
        TextSelectMode,
        TextSelectMode,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.effective_text_select_mode(default_txt),
                tree.effective_text_select_mode(g1),
                tree.effective_text_select_mode(s1_a),
                tree.effective_text_select_mode(all_a),
            )
        },
        (
            TextSelectMode::SelectAndCopy,
            TextSelectMode::SelectAndCopy,
            TextSelectMode::None,
            TextSelectMode::None,
        ),
    );
    assert_eq!(m_def, TextSelectMode::None);
    assert_eq!(m_gut, TextSelectMode::None);
    assert_eq!(m_code, TextSelectMode::SelectAndCopy);
    assert_eq!(m_all, TextSelectMode::All);
    let wid: WindowId = app.get_window_state().get_id();
    let no_mods: Modifiers = Modifiers::default();
    let cmd_mods: Modifiers = Modifiers::new(false, false, false, true);
    let def_b: Rect = app.get_scene().node_screen_bounds(default_txt).unwrap();
    let def_y: f32 = def_b.get_y() + def_b.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(def_b.get_x() + 1.0, def_y),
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
            Point::new(def_b.right() - 1.0, def_y),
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
            Point::new(def_b.right() - 1.0, def_y),
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    assert_eq!(app.get_scene().get_selected_text(), None);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('c'), cmd_mods, false),
    ));
    assert_eq!(app.read_clipboard(), None);
    let b1_a: Rect = app.get_scene().node_screen_bounds(s1_a).unwrap();
    let b1_c: Rect = app.get_scene().node_screen_bounds(s1_c).unwrap();
    let b2_a: Rect = app.get_scene().node_screen_bounds(s2_a).unwrap();
    let b2_b: Rect = app.get_scene().node_screen_bounds(s2_b).unwrap();
    let b3_a: Rect = app.get_scene().node_screen_bounds(s3_a).unwrap();
    let y1: f32 = b1_a.get_y() + b1_a.get_height() * 0.5;
    let y2: f32 = b2_a.get_y() + b2_a.get_height() * 0.5;
    let y3: f32 = b3_a.get_y() + b3_a.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Mouse,
            Point::new(b1_a.get_x() + 0.5, y1),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Mouse,
            Point::new(b1_c.right() - 0.5, y1),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Mouse,
            Point::new(b1_c.right() - 0.5, y1),
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    let row1_sel: String = app.get_scene().get_selected_text().unwrap();
    assert!(row1_sel.contains("fn "));
    assert!(!row1_sel.contains('\n'));
    assert!(!row1_sel.starts_with('1'));
    let _: FrameStats = app.step_game_frame(1.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Mouse,
            Point::new(b1_a.get_x(), y1),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Mouse,
            Point::new(b3_a.right() - 0.5, y3),
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Mouse,
            Point::new(b3_a.right() - 0.5, y3),
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    let multi_sel: String = app.get_scene().get_selected_text().unwrap();
    assert!(multi_sel.contains("pub fn demo()\nlet val = 42;\n"));
    assert!(!multi_sel.contains("1pub"));
    assert!(!multi_sel.contains("2let"));
    assert!(!multi_sel.contains("3val"));
    let mut display_list: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(640.0, 420.0),
                1.0,
                COLOR_WHITE,
                &mut display_list,
            );
        },
        (),
    );
    let hl_count: usize = display_list
        .get_commands()
        .iter()
        .filter(|cmd: &&DrawCommand| {
            matches!(cmd, DrawCommand::FillRoundedRect { color, .. } if *color == sel_tint)
        })
        .count();
    assert!(hl_count >= 5);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('c'), cmd_mods, false),
    ));
    assert_eq!(app.read_clipboard().as_deref(), Some(multi_sel.as_str()));
    let r2_pt: Point = Point::new(b2_b.get_x() + 4.0, y2);
    for idx in 0_u64..3 {
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                10 + idx,
                PointerDevice::Mouse,
                r2_pt,
                PointerButton::Primary,
                1.0,
                no_mods,
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                10 + idx,
                PointerDevice::Mouse,
                r2_pt,
                PointerButton::Primary,
                0.0,
                no_mods,
            ),
        ));
    }
    assert_eq!(
        app.get_scene().get_selected_text().as_deref(),
        Some("let val = 42;")
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), cmd_mods, false),
    ));
    assert_eq!(
        app.get_scene().get_selected_text().as_deref(),
        Some("pub fn demo()\nlet val = 42;\nval + 1")
    );
    let all_b: Rect = app.get_scene().node_screen_bounds(all_a).unwrap();
    let all_pt: Point = Point::new(
        all_b.get_x() + all_b.get_width() * 0.5,
        all_b.get_y() + all_b.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            20,
            PointerDevice::Mouse,
            all_pt,
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            20,
            PointerDevice::Mouse,
            all_pt,
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    assert_eq!(
        app.get_scene().get_selected_text().as_deref(),
        Some("token_alpha_beta")
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('c'), cmd_mods, false),
    ));
    assert_eq!(app.read_clipboard().as_deref(), Some("token_alpha_beta"));
}

#[test]
fn surgical_portal_backdrop_non_intersecting_damage_never_escalates_full_frame() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1200, 800).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let far_badge_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let near_badge_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let far_c: Rc<Cell<NodeId>> = far_badge_cell.clone();
    let near_c: Rc<Cell<NodeId>> = near_badge_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1200.0))
                .height(Length::Number(800.0))
                .background(Color::hex(0x0F172A)),
        );
        let mut far_style: Style = Style::default()
            .width(Length::Number(64.0))
            .height(Length::Number(36.0))
            .background(Color::hex(0x2563EB));
        far_style
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(20.0))
            .set_top(Some(700.0));
        let far_badge: NodeId = ctx.view(far_style);
        let mut near_style: Style = Style::default()
            .width(Length::Number(10.0))
            .height(Length::Number(24.0))
            .background(Color::hex(0x10B981));
        near_style
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(948.0))
            .set_top(Some(30.0));
        let near_badge: NodeId = ctx.view(near_style);
        let mut portal_style: Style = Style::default()
            .width(Length::Number(180.0))
            .height(Length::Number(60.0))
            .background(Color::rgba(30, 41, 59, 180));
        portal_style
            .get_mut_layout()
            .set_position(Position::Fixed)
            .set_left(Some(960.0))
            .set_top(Some(20.0))
            .set_z_index(200);
        let portal: NodeId = ctx.portal(portal_style);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_backdrop_blur(portal, 10.0);
            },
            (),
        );
        ctx.append_many(root, &[far_badge, near_badge, portal]);
        far_c.set(far_badge);
        near_c.set(near_badge);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let far_id: NodeId = far_badge_cell.get();
    let near_id: NodeId = near_badge_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(far_id) {
                node.get_mut_style()
                    .get_mut_paint()
                    .set_background(Some(Color::hex(0xF97316)));
            }
            tree.mark_dirty(far_id, DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.get_last_frame_damage().get_full_damage());
    assert_eq!(
        app.get_last_frame_telemetry().get_full_redraw_reason(),
        FullRedrawReason::None
    );
    assert!(app.get_last_frame_telemetry().get_dirty_area_ratio() < 0.05);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(near_id) {
                node.get_mut_style()
                    .get_mut_paint()
                    .set_background(Some(Color::hex(0xEC4899)));
            }
            tree.mark_dirty(near_id, DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.get_last_frame_damage().get_full_damage());
    assert_eq!(
        app.get_last_frame_telemetry().get_full_redraw_reason(),
        FullRedrawReason::None
    );
    let near_bbox: Rect = app.get_last_frame_damage().bounds_rect().unwrap();
    assert!(near_bbox.get_x() <= 940.0);
    assert!(near_bbox.right() >= 1160.0);
    assert!(near_bbox.bottom() >= 100.0);
    assert!(app.get_last_frame_telemetry().get_dirty_area_ratio() < 0.15);
}

#[test]
fn distant_small_dirty_rects_stay_multi_rect_instead_of_giant_merged_bbox() {
    reset_reactive_runtime();
    let mut set: DirtyRectSet = DirtyRectSet::default();
    set.add_rect_clamped(Rect::new(1120.0, 12.0, 64.0, 24.0), 1200, 800);
    set.add_rect_clamped(Rect::new(16.0, 760.0, 24.0, 24.0), 1200, 800);
    assert_eq!(set.get_len(), 2);
    assert_eq!(
        set.select_default_strategy(1200, 800),
        DirtyRectStrategy::MultiRect
    );
    assert!(set.total_dirty_area() < 3000.0);
    let merged: Rect = set.merged_bbox().unwrap();
    assert!(merged.get_width() * merged.get_height() > 800_000.0);
    assert!(set.union_waste_ratio() > 100.0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1200, 800).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let top_right_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bottom_left_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tr_c: Rc<Cell<NodeId>> = top_right_cell.clone();
    let bl_c: Rc<Cell<NodeId>> = bottom_left_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1200.0))
                .height(Length::Number(800.0))
                .background(Color::hex(0x0F172A)),
        );
        let mut fps_style: Style = Style::default()
            .width(Length::Number(64.0))
            .height(Length::Number(24.0))
            .background(Color::hex(0x16A34A));
        fps_style
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(1120.0))
            .set_top(Some(12.0));
        let fps_badge: NodeId = ctx.view(fps_style);
        let mut cursor_style: Style = Style::default()
            .width(Length::Number(24.0))
            .height(Length::Number(24.0))
            .background(Color::hex(0x38BDF8));
        cursor_style
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(16.0))
            .set_top(Some(760.0));
        let cursor_dot: NodeId = ctx.view(cursor_style);
        ctx.append_many(root, &[fps_badge, cursor_dot]);
        tr_c.set(fps_badge);
        bl_c.set(cursor_dot);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let tr_id: NodeId = top_right_cell.get();
    let bl_id: NodeId = bottom_left_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(item_count) = tree.get_node_mut(tr_id) {
                item_count
                    .get_mut_style()
                    .get_mut_paint()
                    .set_background(Some(Color::hex(0xEAB308)));
            }
            if let Some(node_entry) = tree.get_node_mut(bl_id) {
                node_entry
                    .get_mut_style()
                    .get_mut_paint()
                    .set_background(Some(Color::hex(0xF43F5E)));
            }
            tree.mark_dirty(tr_id, DIRTY_PAINT);
            tree.mark_dirty(bl_id, DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.get_last_dirty_strategy(), DirtyRectStrategy::MultiRect);
    assert_eq!(app.get_last_dirty_rect_set().get_len(), 2);
    assert!(!app.get_last_frame_damage().get_full_damage());
    assert_eq!(app.get_last_frame_damage().active_rect_count(), 2);
    assert!(app.get_last_frame_telemetry().get_dirty_area_ratio() < 0.02);
}

#[test]
fn retained_layer_restore_never_refocuses_input_node() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.create_view(Style::default());
    let wrapper: NodeId = tree.create_view(Style::default());
    let input_id: NodeId = tree.create_input(InputNodeState::default(), Style::default());
    let button_id: NodeId = tree.create_view(Style::default());
    tree.append_child(root, wrapper);
    tree.append_child(wrapper, input_id);
    tree.append_child(wrapper, button_id);
    let mut reg: RetainedLayerRegistry = RetainedLayerRegistry::default();
    tree.get_mut_focus().set_focused(Some(input_id));
    let _: RetainedScrollLayer = reg.capture_page_state(&mut tree, "/forms", wrapper, 0.0);
    tree.get_mut_focus().set_focused(None);
    let restored: Option<RetainedScrollLayer> = reg.restore_page_state(&mut tree, "/forms");
    assert!(restored.is_some());
    assert!(
        tree.get_focus().focused_node().is_none(),
        "restoring a retained frozen page must never restore focus onto NodeKind::Input"
    );
    tree.get_mut_focus().set_focused(Some(button_id));
    let _: RetainedScrollLayer = reg.capture_page_state(&mut tree, "/forms", wrapper, 0.0);
    tree.get_mut_focus().set_focused(None);
    let restored_btn: Option<RetainedScrollLayer> = reg.restore_page_state(&mut tree, "/forms");
    assert!(restored_btn.is_some());
    assert_eq!(tree.get_focus().focused_node(), Some(button_id));
}

#[test]
fn run_frames_survives_transient_surface_error_and_aborts_after_threshold() {
    #[derive(Clone, Copy)]
    enum FaultMode {
        TransientSurface(u32),
        GpuDeviceLostAndSwSurfaceError(u32),
        GpuUnpresentedAndSwSurfaceError(u32),
        PermanentUnsupported,
    }
    struct FaultInjectPlatform {
        inner: HeadlessPlatform,
        mode: FaultMode,
        gpu_calls: u32,
        fb_calls: u32,
    }
    impl WindowController for FaultInjectPlatform {
        fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
            self.inner.apply_command(command)
        }
    }
    impl PlatformBackend for FaultInjectPlatform {
        fn kind(&self) -> PlatformKind {
            PlatformKind::Headless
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
        fn present_gpu_frame(
            &mut self,
            id: WindowId,
            submission: &GpuFrameSubmission,
        ) -> Result<GpuPresentReceipt, PlatformError> {
            self.gpu_calls = self.gpu_calls.saturating_add(1);
            match self.mode {
                FaultMode::GpuDeviceLostAndSwSurfaceError(rem) if rem > 0 => {
                    Ok(GpuPresentReceipt::new(false, 0, 0, 0, 0, true))
                }
                FaultMode::GpuUnpresentedAndSwSurfaceError(rem) if rem > 0 => {
                    Ok(GpuPresentReceipt::new(false, 0, 0, 0, 0, false))
                }
                _ => self.inner.present_gpu_frame(id, submission),
            }
        }
        fn present_framebuffer(
            &mut self,
            window_id: WindowId,
            framebuffer: &Framebuffer,
        ) -> Result<(), PlatformError> {
            self.fb_calls = self.fb_calls.saturating_add(1);
            match &mut self.mode {
                FaultMode::TransientSurface(rem) if *rem > 0 => {
                    *rem -= 1;
                    Err(PlatformError::SurfaceError(String::from(
                        "transient rotation surface recreated",
                    )))
                }
                FaultMode::GpuDeviceLostAndSwSurfaceError(rem) if *rem > 0 => {
                    *rem -= 1;
                    Err(PlatformError::SurfaceError(String::from(
                        "egl context lost during rotation",
                    )))
                }
                FaultMode::GpuUnpresentedAndSwSurfaceError(rem) if *rem > 0 => {
                    *rem -= 1;
                    Err(PlatformError::SurfaceError(String::from(
                        "unpresented surface busy",
                    )))
                }
                FaultMode::PermanentUnsupported => Err(PlatformError::Unsupported(String::from(
                    "fatal backend unsupported",
                ))),
                _ => self.inner.present_framebuffer(window_id, framebuffer),
            }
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
    let mut win_sw: WindowConfig = WindowConfig::default();
    win_sw
        .set_size(320, 200)
        .set_render(RenderConfig::software());
    let mut cfg_sw: AppConfig = AppConfig::default();
    cfg_sw.set_window(win_sw);
    let mut app_recover: App = App::with_platform(
        cfg_sw.clone(),
        Box::new(FaultInjectPlatform {
            inner: HeadlessPlatform::default(),
            mode: FaultMode::TransientSurface(2),
            gpu_calls: 0,
            fb_calls: 0,
        }),
    )
    .unwrap();
    let _: NodeId = app_recover.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(60.0))
                .background(Color::rgb(59, 130, 246)),
        )
    });
    let recovered_stats: FrameStats = app_recover.run_frames(Some(3)).unwrap();
    assert_eq!(
        recovered_stats.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
    let mut app_exceed: App = App::with_platform(
        cfg_sw.clone(),
        Box::new(FaultInjectPlatform {
            inner: HeadlessPlatform::default(),
            mode: FaultMode::TransientSurface(32),
            gpu_calls: 0,
            fb_calls: 0,
        }),
    )
    .unwrap();
    let _: NodeId = app_exceed.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(40.0))
                .background(Color::rgb(239, 68, 68)),
        )
    });
    let exceed_res: Result<FrameStats, PlatformError> = app_exceed.run_frames(Some(32));
    assert!(matches!(exceed_res, Err(PlatformError::SurfaceError(_))));
    let mut app_fatal: App = App::with_platform(
        cfg_sw,
        Box::new(FaultInjectPlatform {
            inner: HeadlessPlatform::default(),
            mode: FaultMode::PermanentUnsupported,
            gpu_calls: 0,
            fb_calls: 0,
        }),
    )
    .unwrap();
    let _: NodeId = app_fatal.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(40.0))
                .background(Color::rgb(34, 197, 94)),
        )
    });
    let fatal_res: Result<FrameStats, PlatformError> = app_fatal.run_frames(Some(4));
    assert!(matches!(fatal_res, Err(PlatformError::Unsupported(_))));
    let mut gpu_cfg: RenderConfig = RenderConfig::hardware();
    gpu_cfg.set_direct_gpu_present(true);
    let mut win_gpu: WindowConfig = WindowConfig::default();
    win_gpu.set_size(400, 800).set_render(gpu_cfg);
    let mut cfg_gpu: AppConfig = AppConfig::default();
    cfg_gpu.set_window(win_gpu);
    let mut app_gpu_lost: App = App::with_platform(
        cfg_gpu.clone(),
        Box::new(FaultInjectPlatform {
            inner: HeadlessPlatform::default(),
            mode: FaultMode::GpuDeviceLostAndSwSurfaceError(1),
            gpu_calls: 0,
            fb_calls: 0,
        }),
    )
    .unwrap();
    let _: NodeId = app_gpu_lost.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgb(15, 23, 42)),
        )
    });
    let lost_first: Result<FrameStats, PlatformError> = app_gpu_lost.step_frame();
    assert!(matches!(lost_first, Err(PlatformError::SurfaceError(_))));
    assert_eq!(
        app_gpu_lost.last_frame_telemetry().get_submit_outcome(),
        FrameSubmitOutcome::SubmitFailed
    );
    assert_eq!(app_gpu_lost.get_last_rendered_viewport(), Size::default());
    let lost_retry: FrameStats = app_gpu_lost.step_frame().unwrap();
    assert_eq!(
        lost_retry.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
    assert_eq!(
        app_gpu_lost.get_last_rendered_viewport(),
        Size::new(400.0, 800.0)
    );
    let mut app_gpu_unpres: App = App::with_platform(
        cfg_gpu,
        Box::new(FaultInjectPlatform {
            inner: HeadlessPlatform::default(),
            mode: FaultMode::GpuUnpresentedAndSwSurfaceError(1),
            gpu_calls: 0,
            fb_calls: 0,
        }),
    )
    .unwrap();
    let _: NodeId = app_gpu_unpres.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgb(30, 41, 59)),
        )
    });
    let unpres_first: Result<FrameStats, PlatformError> = app_gpu_unpres.step_frame();
    assert!(matches!(unpres_first, Err(PlatformError::SurfaceError(_))));
    let unpres_retry: FrameStats = app_gpu_unpres.step_frame().unwrap();
    assert_eq!(
        unpres_retry.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
}

#[test]
fn notify_surface_recreated_and_resize_sync_orientation_dirty_root_and_wakeup() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgb(16, 185, 129)),
        )
    });
    assert_eq!(
        app.get_context().get_orientation().get_untracked(),
        ScreenOrientation::Portrait
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.has_dirty_scene());
    app.set_exact_physical_viewport(800, 400, 1.0);
    assert_eq!(
        app.get_context().get_orientation().get_untracked(),
        ScreenOrientation::Landscape
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::Resized(wid, 420, 840, 1.0));
    assert_eq!(
        app.get_context().get_orientation().get_untracked(),
        ScreenOrientation::Portrait
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_system_event(SystemEvent::Resize {
        width: 920.0,
        height: 420.0,
        scale_factor: 1.0,
    });
    assert_eq!(
        app.get_context().get_orientation().get_untracked(),
        ScreenOrientation::Landscape
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.has_dirty_scene());
    let lost_gen: u64 = app.notify_surface_lost();
    let recreated_gen: u64 = app.notify_surface_recreated();
    assert!(recreated_gen > lost_gen);
    assert!(app.has_dirty_scene());
    assert!(app.has_pending_work());
    assert!(app.get_pending_damage().get_full_damage());
    assert!(
        app.get_scene()
            .with_read(SceneTree::root_has_layout_dirty, false)
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.has_dirty_scene());
    app.dispatch_system_event(SystemEvent::SafeAreaChanged(SafeAreaInsets::new(
        24.0, 0.0, 16.0, 0.0,
    )));
    assert!(app.has_dirty_scene());
    assert!(app.get_pending_damage().get_full_damage());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.has_dirty_scene());
    app.dispatch_system_event(SystemEvent::Background);
    app.dispatch_system_event(SystemEvent::Foreground);
    assert!(app.has_dirty_scene());
    assert!(app.get_pending_damage().get_full_damage());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.has_dirty_scene());
    app.dispatch_system_event(SystemEvent::Disappear);
    app.dispatch_system_event(SystemEvent::Appear);
    assert!(app.has_dirty_scene());
    assert!(app.get_pending_damage().get_full_damage());
}

#[test]
fn with_current_context_allows_reentrant_with_context_without_refcell_panic() {
    let outer_ctx: Context = Context::new(SceneHandle::new_tree(), PlatformKind::Android);
    let inner_ctx: Context = Context::new(SceneHandle::new_tree(), PlatformKind::Ios);
    let fallback_kind: PlatformKind = with_current_context(|ctx: &Context| ctx.get_platform());
    assert_eq!(fallback_kind, PlatformKind::Headless);
    let observed: (PlatformKind, PlatformKind, PlatformKind) = with_context(outer_ctx, || {
        with_current_context(|outer: &Context| {
            let outer_plat: PlatformKind = outer.get_platform();
            let inner_plat: PlatformKind = with_context(inner_ctx, || {
                with_current_context(|inner: &Context| inner.get_platform())
            });
            let restored_plat: PlatformKind =
                with_current_context(|restored: &Context| restored.get_platform());
            (outer_plat, inner_plat, restored_plat)
        })
    });
    assert_eq!(
        observed,
        (
            PlatformKind::Android,
            PlatformKind::Ios,
            PlatformKind::Android
        )
    );
}

#[test]
fn app_handles_non_finite_events_zero_resize_cycle_rejection_stale_teardown_and_panicking_prewarm()
{
    let mut cfg: AppConfig = AppConfig::default();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 600);
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let clicked: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let clicked_cb: Rc<Cell<bool>> = Rc::clone(&clicked);
    let btn_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_slot_mount: Rc<Cell<NodeId>> = Rc::clone(&btn_slot);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let host: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0)),
        );
        let btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(44.0)),
        );
        btn_slot_mount.set(btn);
        let scene_cb: SceneHandle = ctx.get_scene().clone();
        ctx.on_click(btn, move |_: &Event| {
            clicked_cb.set(true);
            scene_cb.with_write(
                |tree: &mut SceneTree| {
                    tree.dispose_subtree(btn);
                },
                (),
            );
        });
        ctx.append(host, btn);
        host
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let wid: WindowId = app.get_window_state().get_id();
    for (w, h, scale) in [
        (0u32, 0u32, f32::NAN),
        (0u32, 0u32, f32::INFINITY),
        (320u32, 480u32, -3.0_f32),
        (320u32, 480u32, 99.0_f32),
        (400u32, 600u32, 2.0_f32),
    ]
    .into_iter()
    {
        app.dispatch_window_event(WindowEvent::Resized(wid, w, h, scale));
        let ws: WindowState = app.get_window_state();
        assert!(ws.get_scale_factor().is_finite());
        assert!(ws.get_scale_factor() >= 0.5 && ws.get_scale_factor() <= 16.0);
        assert!(ws.get_physical_width() >= 1 && ws.get_physical_height() >= 1);
    }
    let mut bad_ptr: PointerEvent = PointerEvent::default();
    let _: &mut PointerEvent = bad_ptr.set_position(Point::new(f32::NAN, f32::INFINITY));
    app.dispatch_window_event(WindowEvent::PointerMove(wid, bad_ptr));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, bad_ptr));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, bad_ptr));
    app.dispatch_window_event(WindowEvent::Scroll(
        wid,
        Point::new(f32::NAN, f32::NEG_INFINITY),
    ));
    let mut press_ptr: PointerEvent = PointerEvent::default();
    let _: &mut PointerEvent = press_ptr
        .set_position(Point::new(40.0, 20.0))
        .set_pressure(1.0);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, press_ptr));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, press_ptr));
    let mut release_ptr: PointerEvent = press_ptr;
    let _: &mut PointerEvent = release_ptr.set_pressure(0.0);
    app.dispatch_window_event(WindowEvent::PointerUp(wid, release_ptr));
    assert!(clicked.get());
    let _: FrameStats = app.step_frame().expect("post self-dispose frame");
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let node_a: NodeId = tree.create_view(Style::default().width(Length::Number(40.0)));
    let node_b: NodeId = tree.create_view(Style::default().width(Length::Number(40.0)));
    let node_c: NodeId = tree.create_view(Style::default().width(Length::Number(40.0)));
    tree.append_child(root, node_a);
    tree.append_child(node_a, node_b);
    tree.append_child(node_b, node_c);
    assert!(tree.is_ancestor_of(node_a, node_c));
    assert!(!tree.is_ancestor_of(node_c, node_a));
    tree.append_child(node_c, node_a);
    tree.append_children(node_c, &[node_a, node_b]);
    tree.replace_children(node_c, vec![node_a]);
    assert!(tree.children_vec(node_c).is_empty());
    assert_eq!(tree.get_node(node_a).unwrap().parent_id(), Some(root));
    assert!(!axis_can_scroll(f32::NAN, f32::NAN, 10.0));
    assert!(!axis_can_scroll(0.0, -5.0, 10.0));
    let (next_neg, cons_neg, _): (f32, f32, f32) = consume_scroll_axis(10.0, -5.0, 20.0);
    assert_eq!(next_neg, 0.0);
    assert_eq!(cons_neg, 0.0);
    let (next_nan, cons_nan, rem_nan): (f32, f32, f32) =
        consume_scroll_axis(f32::NAN, 100.0, f32::NAN);
    assert_eq!((next_nan, cons_nan, rem_nan), (0.0, 0.0, 0.0));
    let ctx: Context = Context::new(SceneHandle::new_tree(), PlatformKind::Headless);
    let storage: PlatformStorageHandle = ctx.storage_handle();
    ctx.set_storage(storage);
    assert!(!has_context());
    let bound_check: bool = with_context(ctx, || {
        has_context() && current_context().get_platform() == PlatformKind::Headless
    });
    assert!(bound_check);
    clear_network_image_cache();
    cache_network_image("https://example.test/ok.png", ImageBuffer::default());
    assert!(cached_network_image("https://example.test/ok.png").is_some());
    Context::complete_network_image_load("https://example.test/fail.png", None);
    clear_network_image_cache();
    let panicking_task: BackgroundTask<u32> = BackgroundTask::spawn(|| -> u32 {
        panic!("intentional worker failure for guard verification");
    });
    assert_eq!(panicking_task.take_blocking(), None);
    assert!(panicking_task.is_ready());
}

#[test]
fn inline_data_uri_image_decodes_synchronously_and_caches() {
    clear_network_image_cache();
    let one_px_png: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let first: ImageBuffer = cached_network_image(one_px_png).expect("decode 1x1 png data uri");
    assert_eq!(first.get_width(), 1);
    assert_eq!(first.get_height(), 1);
    let second: ImageBuffer = cached_network_image(one_px_png).expect("hit cached 1x1 png");
    assert_eq!(second.get_width(), 1);
    assert!(cached_network_image("data:image/png;base64,@@@invalid@@@").is_none());
    assert!(cached_network_image("data:image/svg+xml;utf8,<svg/>").is_none());
    clear_network_image_cache();
}

#[test]
fn terminal_input_parser_decodes_modified_csi_arrow_sequence() {
    let mut parser: TerminalInputParser = TerminalInputParser::default();
    let wid: WindowId = WindowId::new(1);
    let events: Vec<WindowEvent> = parser.feed(wid, b"\x1b[1;5A");
    assert_eq!(events.len(), 1);
    let matched: bool = match events.first() {
        Some(WindowEvent::KeyDown(ev_wid, key)) => {
            *ev_wid == wid && key.get_code() == KeyCode::ArrowUp && key.get_modifiers().get_ctrl()
        }
        _ => false,
    };
    assert!(matched, "expected Ctrl+ArrowUp, got {events:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn macos_cf_string_preference_and_theme_notify_cover_branches() {
    let locale: Option<String> = macos_cf_string_preference("AppleLocale");
    assert!(locale.is_some());
    assert!(macos_cf_string_preference("AppleLanguages").is_none());
    assert!(macos_cf_string_preference("__euv_nonexistent_pref_key__").is_none());
    assert!(macos_cf_string_preference("bad\0key").is_none());
    macos_notify_system_theme_changed();
    let _: ThemeMode = macos_system_theme();
}

#[test]
fn gpu_present_fault_recovery_and_scene_nan_text_hit_test_branches_stay_safe() {
    #[derive(Clone, Copy)]
    enum GpuFaultKind {
        UnpresentedOnce,
        SurfaceErrOnce,
        FatalUnsupported,
    }
    struct GpuFaultPlatform {
        inner: HeadlessPlatform,
        kind: GpuFaultKind,
        fired: bool,
    }
    impl WindowController for GpuFaultPlatform {
        fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
            self.inner.apply_command(command)
        }
    }
    impl PlatformBackend for GpuFaultPlatform {
        fn kind(&self) -> PlatformKind {
            PlatformKind::Headless
        }
        fn capabilities(&self) -> PlatformCapabilities {
            PlatformCapabilities {
                hardware_gpu: true,
                ..self.inner.capabilities()
            }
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
        fn present_gpu_frame(
            &mut self,
            id: WindowId,
            submission: &GpuFrameSubmission,
        ) -> Result<GpuPresentReceipt, PlatformError> {
            match self.kind {
                GpuFaultKind::UnpresentedOnce if !self.fired => {
                    self.fired = true;
                    Ok(GpuPresentReceipt::new(false, 0, 0, 0, 0, false))
                }
                GpuFaultKind::SurfaceErrOnce if !self.fired => {
                    self.fired = true;
                    Err(PlatformError::SurfaceError(String::from(
                        "direct gpu present surface lost",
                    )))
                }
                GpuFaultKind::FatalUnsupported => Err(PlatformError::Unsupported(String::from(
                    "direct gpu unsupported",
                ))),
                _ => self.inner.present_gpu_frame(id, submission),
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
    for (fault_kind, expect_ok) in [
        (GpuFaultKind::UnpresentedOnce, true),
        (GpuFaultKind::SurfaceErrOnce, true),
        (GpuFaultKind::FatalUnsupported, false),
    ]
    .into_iter()
    {
        reset_reactive_runtime();
        let mut gpu_cfg: RenderConfig = RenderConfig::hardware();
        let _: &mut RenderConfig = gpu_cfg.set_direct_gpu_present(true);
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(240, 160).set_render(gpu_cfg);
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let mut app: App = App::with_platform(
            cfg,
            Box::new(GpuFaultPlatform {
                inner: HeadlessPlatform::default(),
                kind: fault_kind,
                fired: false,
            }),
        )
        .expect("gpu fault platform app");
        let _: NodeId = app.mount(|| {
            let mut ctx: Context = current_context();
            ctx.view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Percent(100.0))
                    .background(Color::rgb(30, 64, 175)),
            )
        });
        let step_res: Result<FrameStats, PlatformError> = app.step_frame();
        assert_eq!(step_res.is_ok(), expect_ok);
    }
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let txt_style: Style = Style::default()
        .font_size(14.0)
        .text_select(TextSelectMode::SelectAndCopy);
    let txt_id: NodeId = tree.create_text("Selectable Coverage Text".to_string(), txt_style);
    tree.append_child(root, txt_id);
    assert!(tree.is_ancestor_of(root, root));
    assert!(tree.is_ancestor_of(txt_id, txt_id));
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute_serial(&mut tree, Size::new(320.0, 120.0));
    assert!(
        tree.hit_test_selectable_scope(txt_id, Point::new(f32::NAN, 10.0))
            .is_none()
    );
    assert!(
        tree.hit_test_selectable_scope(txt_id, Point::new(f32::INFINITY, 10.0))
            .is_none()
    );
    assert!(
        tree.hit_test_selectable_scope(txt_id, Point::new(12.0, 10.0))
            .is_some()
    );
}

#[test]
fn mobile_touch_long_press_word_select_handle_drag_crossing_and_copy() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg.get_mut_window().set_width(420).set_height(640);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicks_cb: Rc<Cell<u32>> = Rc::clone(&clicks);
    let text_id_cell: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let text_id_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&text_id_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root_node: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(420.0))
                .height(Length::Number(640.0))
                .padding(Edges::new(140.0, 24.0, 24.0, 24.0))
                .background(Color::rgb(255, 255, 255)),
        );
        let text_node: NodeId = ctx.text(
            "Hello 世界🚀 world!".to_string(),
            Style::default()
                .font_size(18.0)
                .text_select(TextSelectMode::SelectAndCopy),
        );
        let clicks_inner: Rc<Cell<u32>> = Rc::clone(&clicks_cb);
        ctx.on_click(root_node, move |_ev: &Event| {
            clicks_inner.set(clicks_inner.get() + 1);
        });
        ctx.append(root_node, text_node);
        text_id_mount.set(Some(text_node));
        root_node
    });
    let _: FrameStats = app.step_frame().expect("initial layout");
    let text_id: NodeId = text_id_cell.get().expect("text node id");
    let text_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.text_node_screen_content_rect(text_id),
            None,
        )
        .expect("text rect");
    let press_pt: Point = Point::new(text_rect.get_x() + 16.0, text_rect.get_y() + 12.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            press_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    for _ in 0..32 {
        let _: FrameStats = app.step_frame().expect("hold frame");
    }
    assert!(app.get_scene().is_touch_selection_active());
    assert_eq!(
        app.get_scene().get_selected_text(),
        Some("Hello".to_string())
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            press_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("post release frame");
    assert_eq!(clicks.get(), 0);
    assert!(app.get_scene().is_touch_selection_active());
    assert_eq!(
        app.get_scene().get_selected_text(),
        Some("Hello".to_string())
    );
    let viewport: Size = app.get_window_state().logical_size();
    let overlay: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("touch overlay");
    assert!(overlay.get_toolbar_visible());
    assert!(overlay.get_toolbar_rect().get_y() < overlay.get_start_top_y());
    assert!(overlay.get_toolbar_rect().get_x() >= 0.0);
    assert!(overlay.get_toolbar_rect().right() <= viewport.get_width());
    let mut dl: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, viewport, 2.0, COLOR_WHITE, &mut dl);
        },
        (),
    );
    let has_copy_label: bool = dl.get_commands().iter().any(
        |cmd: &DrawCommand| matches!(cmd, DrawCommand::TextRun { text, .. } if text == "Copy"),
    );
    let has_select_all_label: bool = dl.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(cmd, DrawCommand::TextRun { text, .. } if text == "Select All")
    });
    let handle_circles: usize = dl
        .get_commands()
        .iter()
        .filter(|cmd: &&DrawCommand| matches!(cmd, DrawCommand::Circle { .. }))
        .count();
    assert!(has_copy_label);
    assert!(has_select_all_label);
    assert!(handle_circles >= 2);
    let end_grab: Point = overlay.get_end_handle_center();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            end_grab,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("grab end handle");
    let during_drag: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("drag overlay");
    assert!(!during_drag.get_toolbar_visible());
    let drag_end_target: Point = Point::new(text_rect.get_x() + 102.0, text_rect.get_y() + 12.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            drag_end_target,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("drag end handle move");
    let expanded_text: String = app
        .get_scene()
        .get_selected_text()
        .expect("expanded selection");
    assert!(expanded_text.starts_with("Hello"));
    assert!(expanded_text.contains("世界"));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            drag_end_target,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("release end handle");
    let after_end_drag: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("overlay after end drag");
    assert!(after_end_drag.get_toolbar_visible());
    let start_grab: Point = after_end_drag.get_start_handle_center();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            start_grab,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let cross_target: Point = Point::new(text_rect.right() + 24.0, text_rect.get_y() + 12.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            cross_target,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            cross_target,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("post crossing frame");
    let crossed_text: String = app
        .get_scene()
        .get_selected_text()
        .expect("crossed selection");
    assert!(crossed_text.contains("world") || crossed_text.ends_with('!'));
    let post_cross_ov: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("post cross overlay");
    assert!(post_cross_ov.get_start_x() < post_cross_ov.get_end_x());
    let select_all_rect: Rect = post_cross_ov.get_select_all_rect();
    let select_all_pt: Point = Point::new(
        select_all_rect.get_x() + select_all_rect.get_width() * 0.5,
        select_all_rect.get_y() + select_all_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            4,
            PointerDevice::Touch,
            select_all_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            4,
            PointerDevice::Touch,
            select_all_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("select all frame");
    assert_eq!(
        app.get_scene().get_selected_text(),
        Some("Hello 世界🚀 world!".to_string())
    );
    assert!(app.get_scene().is_touch_selection_active());
    let copy_ov: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("copy overlay");
    let copy_rect: Rect = copy_ov.get_copy_rect();
    let copy_pt: Point = Point::new(
        copy_rect.get_x() + copy_rect.get_width() * 0.5,
        copy_rect.get_y() + copy_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            5,
            PointerDevice::Touch,
            copy_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            5,
            PointerDevice::Touch,
            copy_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("copy frame");
    assert_eq!(
        app.read_clipboard(),
        Some("Hello 世界🚀 world!".to_string())
    );
    assert!(!app.get_scene().is_touch_selection_active());
    assert_eq!(app.get_scene().get_selected_text(), None);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            6,
            PointerDevice::Touch,
            press_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    for _ in 0..32 {
        let _: FrameStats = app.step_frame().expect("reselect hold frame");
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            6,
            PointerDevice::Touch,
            press_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert!(app.get_scene().is_touch_selection_active());
    let outside_pt: Point = Point::new(380.0, 580.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            7,
            PointerDevice::Touch,
            outside_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            7,
            PointerDevice::Touch,
            outside_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("dismiss outside frame");
    assert!(!app.get_scene().is_touch_selection_active());
    assert_eq!(app.get_scene().get_selected_text(), None);
    let mouse_start: Point = Point::new(text_rect.get_x() + 2.0, text_rect.get_y() + 12.0);
    let mouse_end: Point = Point::new(text_rect.get_x() + 50.0, text_rect.get_y() + 12.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            8,
            PointerDevice::Mouse,
            mouse_start,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            8,
            PointerDevice::Mouse,
            mouse_end,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            8,
            PointerDevice::Mouse,
            mouse_end,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("mouse selection frame");
    assert!(app.get_scene().get_selected_text().is_some());
    assert!(!app.get_scene().is_touch_selection_active());
    assert!(app.get_scene().touch_selection_overlay(viewport).is_none());
}

#[test]
fn mobile_touch_selection_cross_node_paragraphs_and_toolbar_auto_flip() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg.get_mut_window().set_width(360).set_height(480);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let p1_cell: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let p2_cell: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let p1_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&p1_cell);
    let p2_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&p2_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let container: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(480.0))
                .direction(FlexDirection::Column)
                .gap(12.0)
                .padding(Edges::new(8.0, 16.0, 16.0, 16.0))
                .text_select(TextSelectMode::SelectAndCopy),
        );
        let p1: NodeId = ctx.text("Alpha Beta".to_string(), Style::default().font_size(16.0));
        let p2: NodeId = ctx.text("Gamma Delta".to_string(), Style::default().font_size(16.0));
        ctx.append(container, p1);
        ctx.append(container, p2);
        p1_mount.set(Some(p1));
        p2_mount.set(Some(p2));
        container
    });
    let _: FrameStats = app.step_frame().expect("initial layout");
    let p1_id: NodeId = p1_cell.get().expect("p1");
    let p2_id: NodeId = p2_cell.get().expect("p2");
    let p1_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.text_node_screen_content_rect(p1_id),
            None,
        )
        .expect("p1 rect");
    let p2_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.text_node_screen_content_rect(p2_id),
            None,
        )
        .expect("p2 rect");
    let press_pt: Point = Point::new(p1_rect.get_x() + 14.0, p1_rect.get_y() + 10.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Stylus,
            press_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    for _ in 0..32 {
        let _: FrameStats = app.step_frame().expect("stylus hold");
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Stylus,
            press_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("post stylus release");
    assert_eq!(
        app.get_scene().get_selected_text(),
        Some("Alpha".to_string())
    );
    let viewport: Size = app.get_window_state().logical_size();
    let ov: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("top-flipped overlay");
    assert!(ov.get_toolbar_visible());
    assert!(ov.get_toolbar_rect().get_y() > ov.get_end_bottom_y());
    let end_grab: Point = ov.get_end_handle_center();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            end_grab,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let p2_target: Point = Point::new(p2_rect.get_x() + 55.0, p2_rect.get_y() + 10.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            p2_target,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            p2_target,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("cross-node drag end");
    let cross_selected: String = app
        .get_scene()
        .get_selected_text()
        .expect("cross-node selection");
    assert!(cross_selected.contains("Alpha"));
    assert!(cross_selected.contains('\n'));
    assert!(cross_selected.contains("Gamma"));
    let copy_ov: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("cross copy overlay");
    let copy_rect: Rect = copy_ov.get_copy_rect();
    let copy_pt: Point = Point::new(
        copy_rect.get_x() + copy_rect.get_width() * 0.5,
        copy_rect.get_y() + copy_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            copy_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            copy_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("cross copy frame");
    assert_eq!(app.read_clipboard(), Some(cross_selected));
    assert!(!app.get_scene().is_touch_selection_active());
}

#[test]
fn mobile_touch_selection_input_word_drag_select_all_and_copy() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg.get_mut_window().set_width(400).set_height(480);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let input_cell: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let input_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&input_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root_node: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(480.0))
                .padding(Edges::new(120.0, 20.0, 20.0, 20.0)),
        );
        let input_id: NodeId = ctx.input(
            InputNodeState::text("alpha beta gamma").with_placeholder("Type here"),
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(40.0))
                .padding(Edges::all(8.0))
                .font_size(16.0),
        );
        ctx.append(root_node, input_id);
        input_mount.set(Some(input_id));
        root_node
    });
    let _: FrameStats = app.step_frame().expect("initial input frame");
    let input_id: NodeId = input_cell.get().expect("input id");
    let input_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.text_node_screen_content_rect(input_id),
            None,
        )
        .expect("input rect");
    let press_pt: Point = Point::new(input_rect.get_x() + 68.0, input_rect.get_y() + 12.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            press_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    for _ in 0..32 {
        let _: FrameStats = app.step_frame().expect("input hold frame");
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Touch,
            press_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("post input release");
    assert!(app.get_scene().is_touch_selection_active());
    assert_eq!(
        app.get_scene().get_selected_text(),
        Some("beta".to_string())
    );
    let viewport: Size = app.get_window_state().logical_size();
    let ov: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("input touch overlay");
    let end_grab: Point = ov.get_end_handle_center();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            end_grab,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let extend_pt: Point = Point::new(input_rect.get_x() + 180.0, input_rect.get_y() + 12.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            extend_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            2,
            PointerDevice::Touch,
            extend_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("input drag end");
    let extended_input: String = app
        .get_scene()
        .get_selected_text()
        .expect("extended input selection");
    assert!(extended_input.starts_with("beta"));
    assert!(extended_input.contains("gamma"));
    let ov_after: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("input overlay after drag");
    let all_rect: Rect = ov_after.get_select_all_rect();
    let all_pt: Point = Point::new(
        all_rect.get_x() + all_rect.get_width() * 0.5,
        all_rect.get_y() + all_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            all_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Touch,
            all_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("input select all");
    assert_eq!(
        app.get_scene().get_selected_text(),
        Some("alpha beta gamma".to_string())
    );
    let copy_ov: TouchSelectionOverlayGeometry = app
        .get_scene()
        .touch_selection_overlay(viewport)
        .expect("input copy overlay");
    let copy_rect: Rect = copy_ov.get_copy_rect();
    let copy_pt: Point = Point::new(
        copy_rect.get_x() + copy_rect.get_width() * 0.5,
        copy_rect.get_y() + copy_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            4,
            PointerDevice::Touch,
            copy_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            4,
            PointerDevice::Touch,
            copy_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("input copy");
    assert_eq!(app.read_clipboard(), Some("alpha beta gamma".to_string()));
    assert!(!app.get_scene().is_touch_selection_active());
    assert_eq!(app.get_scene().get_selected_text(), None);
}

#[test]
fn mobile_touch_selection_edge_branches_and_overlay_invariants() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg.get_mut_window().set_width(420).set_height(640);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let viewport: Size = Size::new(420.0, 640.0);
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_mount: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root_node: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(420.0))
                .height(Length::Number(640.0))
                .direction(FlexDirection::Column)
                .gap(8.0)
                .padding(Edges::all(16.0)),
        );
        let text_box: NodeId = ctx.view(
            Style::default()
                .direction(FlexDirection::Column)
                .gap(8.0)
                .text_select(TextSelectMode::SelectAndCopy),
        );
        let p1: NodeId = ctx.text(
            "First paragraph".to_string(),
            Style::default().font_size(16.0),
        );
        let p2: NodeId = ctx.text(
            "Second paragraph".to_string(),
            Style::default().font_size(16.0),
        );
        let non_sel: NodeId = ctx.text(
            "Locked text".to_string(),
            Style::default()
                .font_size(16.0)
                .text_select(TextSelectMode::None),
        );
        let empty_input: NodeId = ctx.input(
            InputNodeState::text(""),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(36.0))
                .font_size(16.0),
        );
        let disabled_input: NodeId = ctx.input(
            {
                let mut item_val: InputNodeState = InputNodeState::text("Disabled value");
                let _: &mut InputNodeState = item_val.set_disabled(true);
                item_val
            },
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(36.0))
                .font_size(16.0),
        );
        let secret_narrow_input: NodeId = ctx.input(
            {
                let mut item_val: InputNodeState = InputNodeState::text("secret_pw_1234567890");
                let _: &mut InputNodeState = item_val.set_password(true);
                item_val
            },
            Style::default()
                .width(Length::Number(4.0))
                .height(Length::Number(32.0))
                .font_size(16.0),
        );
        let multiline_input: NodeId = ctx.input(
            {
                let mut item_val: InputNodeState = InputNodeState::text("line one\nline two");
                let _: &mut InputNodeState = item_val.set_multiline(true);
                item_val
            },
            Style::default()
                .width(Length::Number(220.0))
                .height(Length::Number(64.0))
                .font_size(16.0),
        );
        let long_pan_input: NodeId = ctx.input(
            InputNodeState::text(
                "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
            ),
            Style::default()
                .width(Length::Number(96.0))
                .height(Length::Number(36.0))
                .padding(Edges::all(4.0))
                .font_size(16.0),
        );
        ctx.append(text_box, p1);
        ctx.append(text_box, p2);
        ctx.append(root_node, text_box);
        ctx.append(root_node, non_sel);
        ctx.append(root_node, empty_input);
        ctx.append(root_node, disabled_input);
        ctx.append(root_node, secret_narrow_input);
        ctx.append(root_node, multiline_input);
        ctx.append(root_node, long_pan_input);
        *ids_mount.borrow_mut() = vec![
            root_node,
            p1,
            p2,
            non_sel,
            empty_input,
            disabled_input,
            secret_narrow_input,
            multiline_input,
            long_pan_input,
        ];
        root_node
    });
    let _: FrameStats = app.step_frame().expect("initial layout");
    let captured: Vec<NodeId> = ids.borrow().clone();
    let root_node: NodeId = captured[0];
    let p1: NodeId = captured[1];
    let p2: NodeId = captured[2];
    let non_sel: NodeId = captured[3];
    let empty_input: NodeId = captured[4];
    let disabled_input: NodeId = captured[5];
    let secret_narrow_input: NodeId = captured[6];
    let multiline_input: NodeId = captured[7];
    let long_pan_input: NodeId = captured[8];

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            assert!(tree.compute_touch_selection_overlay(viewport).is_none());
            tree.dismiss_touch_selection();
            let _: &mut SceneTree = tree.set_touch_selection_active(true);
            assert!(tree.compute_touch_selection_overlay(viewport).is_none());
            tree.set_touch_selection_input_node(Some(p1));
            assert!(tree.compute_touch_selection_overlay(viewport).is_none());
            tree.set_text_selection(None);
            assert!(tree.is_touch_selection_active());
            tree.dismiss_touch_selection();
            assert!(!tree.is_touch_selection_active());

            tree.set_text_selection(Some(SelectionState::single(p1, 2, 2)));
            assert!(tree.ordered_text_selection_endpoints().is_none());
            tree.set_text_selection(Some(SelectionState::new(p1, 0, p2, 6)));
            assert_eq!(
                tree.ordered_text_selection_endpoints(),
                Some((p1, 0, p2, 6))
            );
            tree.set_text_selection(Some(SelectionState::new(p2, 6, p1, 0)));
            assert_eq!(
                tree.ordered_text_selection_endpoints(),
                Some((p1, 0, p2, 6))
            );

            assert_eq!(tree.compare_text_positions(p1, (p1, 1), (p1, 4)), -1);
            assert_eq!(tree.compare_text_positions(p1, (p1, 4), (p1, 1)), 1);
            assert_eq!(tree.compare_text_positions(p1, (p1, 2), (p1, 2)), 0);
            assert_eq!(tree.compare_text_positions(p1, (p1, 0), (p2, 0)), -1);
            assert_eq!(tree.compare_text_positions(p1, (p2, 0), (p1, 0)), 1);
            assert_eq!(tree.compare_text_positions(p1, (root_node, 0), (p2, 0)), 0);

            assert!(tree.input_node_text_layout_rect(p1).is_none());
            assert!(tree.input_node_text_layout_rect(empty_input).is_none());
            let secret_layout: Option<(Rect, Rect, TextStyle, String)> =
                tree.input_node_text_layout_rect(secret_narrow_input);
            assert!(secret_layout.is_some());
            if let Some((_, _, _, masked)) = secret_layout {
                assert!(masked.chars().all(|ch: char| ch == '*'));
            }
            assert!(tree.input_node_text_layout_rect(multiline_input).is_some());
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(long_pan_input));
            let pan_layout: Option<(Rect, Rect, TextStyle, String)> =
                tree.input_node_text_layout_rect(long_pan_input);
            assert!(pan_layout.is_some());
            if let Some(node) = tree.get_node_mut(multiline_input)
                && let NodeKind::Input(state) = node.get_mut_kind()
            {
                state.select_all();
            }
            let _: &mut SceneTree = tree.set_touch_selection_active(true);
            tree.set_touch_selection_input_node(Some(multiline_input));
            let ov: TouchSelectionOverlayGeometry = tree
                .compute_touch_selection_overlay(viewport)
                .expect("input overlay");
            assert!(tree.is_point_inside_active_selection(Point::new(
                (ov.get_start_x() + ov.get_end_x()) * 0.5,
                (ov.get_start_top_y() + ov.get_start_bottom_y()) * 0.5,
            )));
            assert!(!tree.is_point_inside_active_selection(Point::new(400.0, 620.0)));
            tree.dismiss_touch_selection();

            tree.set_text_selection(Some(SelectionState::single(p1, 0, 5)));
            let _: &mut SceneTree = tree.set_touch_selection_active(true);
            let p1_rect: Rect = tree.text_node_screen_content_rect(p1).expect("p1 rect");
            assert!(tree.is_point_inside_active_selection(Point::new(
                p1_rect.get_x() + 8.0,
                p1_rect.get_y() + p1_rect.get_height() * 0.5,
            )));
            assert!(!tree.is_point_inside_active_selection(Point::new(400.0, 620.0)));
            tree.dismiss_touch_selection();
        },
        (),
    );

    for (idx, target_id) in [non_sel, empty_input, disabled_input]
        .into_iter()
        .enumerate()
    {
        let rect: Rect = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| tree.text_node_screen_content_rect(target_id),
                None,
            )
            .expect("target rect");
        let pt: Point = Point::new(rect.get_x() + 12.0, rect.get_y() + rect.get_height() * 0.5);
        let pid: u64 = 100 + idx as u64;
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                pid,
                PointerDevice::Touch,
                pt,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        for _ in 0..32 {
            let _: FrameStats = app.step_frame().expect("hold tick");
        }
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                pid,
                PointerDevice::Touch,
                pt,
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        let _: FrameStats = app.step_frame().expect("release tick");
        assert!(!app.get_scene().is_touch_selection_active());
    }

    let p1_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| tree.text_node_screen_content_rect(p1),
            None,
        )
        .expect("p1 rect");
    let p1_pt: Point = Point::new(
        p1_rect.get_x() + 14.0,
        p1_rect.get_y() + p1_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            200,
            PointerDevice::Touch,
            p1_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    for _ in 0..32 {
        let _: FrameStats = app.step_frame().expect("p1 long press");
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            200,
            PointerDevice::Touch,
            p1_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("p1 release");
    assert!(app.get_scene().is_touch_selection_active());

    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            201,
            PointerDevice::Touch,
            p1_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            201,
            PointerDevice::Touch,
            p1_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app
        .step_frame()
        .expect("tap inside selection keeps touch mode");
    assert!(app.get_scene().is_touch_selection_active());

    let outside_pt: Point = Point::new(380.0, 580.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            202,
            PointerDevice::Mouse,
            outside_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            202,
            PointerDevice::Mouse,
            outside_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().expect("mouse down dismisses touch mode");
    assert!(!app.get_scene().is_touch_selection_active());
}

#[test]
fn slide_fade_transition_invalidates_subtree_bounds_so_revealed_controls_stay_clickable() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let dock_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dock_cell_build: Rc<Cell<NodeId>> = Rc::clone(&dock_cell);
    let btn_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_cell_build: Rc<Cell<NodeId>> = Rc::clone(&btn_cell);
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicks_build: Rc<Cell<u32>> = Rc::clone(&clicks);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0)),
        );
        let portal: NodeId = ctx.portal(
            Style::default()
                .position(Position::Absolute)
                .inset(None, Some(0.0), Some(0.0), Some(0.0))
                .width(Length::Percent(100.0))
                .direction(FlexDirection::Column)
                .z_index(100),
        );
        let spacer_hidden: NodeId = ctx.view(Style::default().display(Display::None));
        let dock: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(160.0))
                .padding(Edges::all(8.0))
                .background(Color::rgb(255, 255, 255)),
        );
        let btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(40.0))
                .background(Color::rgb(37, 99, 235)),
        );
        let clicks_cb: Rc<Cell<u32>> = Rc::clone(&clicks_build);
        ctx.on_click(btn, move |_ev: &Event| {
            clicks_cb.set(clicks_cb.get().saturating_add(1));
        });
        ctx.append(dock, btn);
        ctx.append_many(portal, &[spacer_hidden, dock]);
        ctx.append(root, portal);
        dock_cell_build.set(dock);
        btn_cell_build.set(btn);
        root
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let dock_id: NodeId = dock_cell.get();
    let btn_id: NodeId = btn_cell.get();
    let wid: WindowId = app.get_window_state().get_id();

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.start_transition(NodeTransition::fade(dock_id, 1.0, 0.9, 0.05, false));
        },
        (),
    );
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fade step");
    }

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.start_transition(NodeTransition::slide_fade(
                dock_id,
                Point::new(0.0, 0.0),
                Point::new(0.0, 172.0),
                1.0,
                0.0,
                0.15,
                true,
            ));
        },
        (),
    );
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("hide step");
    }

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.start_transition(NodeTransition::slide_fade(
                dock_id,
                Point::new(0.0, 172.0),
                Point::new(0.0, 0.0),
                0.0,
                1.0,
                0.15,
                false,
            ));
        },
        (),
    );
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("reveal step");
    }

    let btn_rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(btn_id).unwrap_or_default(),
        Rect::default(),
    );
    let click_pt: Point = Point::new(
        btn_rect.get_x() + btn_rect.get_width() * 0.5,
        btn_rect.get_y() + btn_rect.get_height() * 0.5,
    );
    let hit_id: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| hit_test(tree, click_pt), None);
    assert_eq!(
        hit_id,
        Some(btn_id),
        "revealed slide-fade child button must be hit-testable at {click_pt:?}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(click_pt.get_x(), click_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(click_pt.get_x(), click_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(click_pt.get_x(), click_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("post click frame");
    assert_eq!(
        clicks.get(),
        1,
        "revealed slide-fade child button must fire click"
    );
}

#[test]
fn secondary_right_click_dispatches_context_menu_without_triggering_click() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let ctx_pos: Rc<Cell<Option<Point>>> = Rc::new(Cell::new(None));
    let clicks_build: Rc<Cell<u32>> = Rc::clone(&clicks);
    let ctx_pos_build: Rc<Cell<Option<Point>>> = Rc::clone(&ctx_pos);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .direction(FlexDirection::Column)
                .padding(Edges::all(12.0)),
        );
        let row_btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(48.0))
                .direction(FlexDirection::Row)
                .background(Color::rgb(240, 244, 248)),
        );
        let label: NodeId = ctx.text("Thread Row".to_string(), Style::default());
        let c_cb: Rc<Cell<u32>> = Rc::clone(&clicks_build);
        ctx.on_click(row_btn, move |_: &Event| {
            c_cb.set(c_cb.get().saturating_add(1));
        });
        let cm_cb: Rc<Cell<Option<Point>>> = Rc::clone(&ctx_pos_build);
        ctx.on_context_menu(row_btn, move |ev: &Event| {
            if let EventKind::ContextMenu(pt) = ev.get_kind() {
                cm_cb.set(Some(*pt));
            }
        });
        ctx.append(row_btn, label);
        ctx.append(root, row_btn);
        root
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let wid: WindowId = app.get_window_state().get_id();
    let right_pt: Point = Point::new(80.0, 32.0);
    let right_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        right_pt,
        PointerButton::Secondary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, right_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, right_ev));
    let _: FrameStats = app.step_frame().expect("post right-click frame");
    assert_eq!(ctx_pos.get(), Some(right_pt));
    assert_eq!(clicks.get(), 0);
}

#[test]
fn interactive_wheel_event_on_custom_scroll_handler_delivers_full_delta_without_truncation() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 300).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::Web, 2.0, SafeAreaInsets::default());
    let mut app: App = App::with_platform(config_spec, Box::new(backend)).unwrap();
    let received_dy: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let received_cb: Rc<Cell<f32>> = Rc::clone(&received_dy);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let stage: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgb(12, 12, 16)),
        );
        let dy_cell: Rc<Cell<f32>> = Rc::clone(&received_cb);
        ctx.on_scroll(stage, move |ev: &Event| {
            if let EventKind::Scroll(delta) = ev.get_kind() {
                dy_cell.set(dy_cell.get() + delta.get_y());
            }
        });
        stage
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(200.0, 150.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("wheel frame");
    assert!(
        (received_dy.get() + 48.0).abs() < 0.05,
        "non-ScrollView custom wheel handler must receive full delta (-48.0) on interactive platforms, got {}",
        received_dy.get()
    );
}

#[test]
fn incremental_gpu_image_atlas_widens_to_4096_before_resetting_shelves() {
    let mut atlas: IncrementalGpuImageAtlas = IncrementalGpuImageAtlas::default();
    let mut placements: Vec<GpuImagePlacement> = Vec::with_capacity(4);
    for idx in 0..4u32 {
        let mut pixels: Vec<u8> = vec![0u8; 2044 * 1533 * 4];
        let val: u8 = ((idx + 1) * 53) as u8;
        pixels[0] = val;
        let last_idx: usize = pixels.len() - 4;
        pixels[last_idx] = val;
        let placed: GpuImagePlacement = atlas
            .insert_or_get(2044, 1533, pixels.as_slice())
            .expect("2044x1533 photo placement");
        placements.push(placed);
    }
    assert_eq!(atlas.get_width(), 4096);
    assert_eq!(atlas.get_height(), 4096);
    assert_eq!(
        atlas.get_shelf_reset_epoch(),
        0,
        "4 large 2044x1533 photos must fit by widening 2048 -> 4096 with zero shelf resets"
    );
    assert_eq!(placements.len(), 4);
}

#[test]
fn input_select_all_cut_prioritizes_focused_input_and_spans_full_panned_width() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(420, 220).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let doc_text_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let changed_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let doc_set: Rc<Cell<NodeId>> = Rc::clone(&doc_text_slot);
    let input_set: Rc<Cell<NodeId>> = Rc::clone(&input_slot);
    let changed_cb: Rc<RefCell<String>> = Rc::clone(&changed_val);
    let long_value: String = "abcdefghijklmnopqrstuvwxyz0123456789_long_tail".to_string();
    let long_mount: String = long_value.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .direction(FlexDirection::Column)
                .gap(12.0)
                .padding(Edges::all(12.0)),
        );
        let doc_txt: NodeId = ctx.text("Document Heading".to_string(), Style::default());
        let mut input_st: Style = Style::default()
            .width(Length::Number(140.0))
            .height(Length::Number(36.0))
            .padding(Edges::symmetric(8.0, 10.0))
            .background(Color::rgb(255, 255, 255));
        let _: &mut TextStyle = input_st.get_mut_text().set_font_size(14.0);
        let input_id: NodeId = ctx.input(
            InputNodeState::new(
                long_mount.clone(),
                String::new(),
                long_mount.len(),
                false,
                false,
                false,
            ),
            input_st,
        );
        let cb_ref: Rc<RefCell<String>> = Rc::clone(&changed_cb);
        ctx.on_change(input_id, move |ev: &Event| {
            if let EventKind::Change(next_val) = ev.get_kind() {
                *cb_ref.borrow_mut() = next_val.clone();
            }
        });
        doc_set.set(doc_txt);
        input_set.set(input_id);
        ctx.append(root, doc_txt);
        ctx.append(root, input_id);
        root
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let doc_id: NodeId = doc_text_slot.get();
    let input_id: NodeId = input_slot.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_text_selection(Some(SelectionState::single(doc_id, 0, 8)));
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
            if let Some(node) = tree.get_node_mut(input_id)
                && let NodeKind::Input(state) = node.get_mut_kind()
            {
                state.set_caret(long_value.len());
            }
            let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_PAINT + DIRTY_TEXT;
            tree.mark_dirty(input_id, dirty_mask);
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("focused input frame");
    let wid: WindowId = app.get_window_state().get_id();
    let cmd_mods: Modifiers = Modifiers::new(false, false, false, true);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), cmd_mods, false),
    ));
    assert_eq!(
        app.get_scene().get_selected_text().as_deref(),
        Some(long_value.as_str())
    );
    let mut dl: DisplayList = DisplayList::default();
    let sel_color: Color = app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, Size::new(420.0, 220.0), 1.0, COLOR_WHITE, &mut dl);
            tree.effective_selection_color(input_id)
        },
        DEFAULT_TEXT_SELECTION_COLOR,
    );
    let max_sel_w: f32 = dl
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect { rect, color, .. } if *color == sel_color => {
                Some(rect.get_width())
            }
            _ => None,
        })
        .fold(0.0_f32, f32::max);
    assert!(
        max_sel_w >= 120.0,
        "panned single-line Cmd+A selection highlight must span full text width, got {max_sel_w}"
    );
    let caret_count: usize = dl
        .get_commands()
        .iter()
        .filter(|cmd: &&DrawCommand| {
            matches!(
                cmd,
                DrawCommand::FillRoundedRect { rect, .. }
                    if rect.get_width() <= 2.5 && rect.get_height() >= 10.0
            )
        })
        .count();
    assert_eq!(
        caret_count, 0,
        "blinking caret must be hidden while an active input range selection is displayed"
    );
    let cut_res: Option<String> = app.cut_selection();
    assert_eq!(cut_res.as_deref(), Some(long_value.as_str()));
    assert_eq!(changed_val.borrow().as_str(), "");
    assert_eq!(app.read_clipboard().as_deref(), Some(long_value.as_str()));
}

#[test]
fn take_cut_selection_returns_removed_text_and_none_when_unfocused() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(400, 200)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("take cut selection app");
    let input_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_set: Rc<Cell<NodeId>> = Rc::clone(&input_slot);
    let last_change: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let change_sink: Rc<RefCell<String>> = Rc::clone(&last_change);
    let mount_fn = move || -> NodeId {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .direction(FlexDirection::Column)
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0)),
        );
        let init_val: String = "cut me please".to_string();
        let inp: NodeId = ctx.input(
            InputNodeState::new(
                init_val.clone(),
                String::new(),
                init_val.len(),
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(36.0)),
        );
        let on_change_cb = move |ev: &Event| {
            if let EventKind::Change(val) = ev.get_kind() {
                *change_sink.borrow_mut() = val.clone();
            }
        };
        ctx.on_change(inp, on_change_cb);
        ctx.append(root, inp);
        input_set.set(inp);
        root
    };
    let _: NodeId = app.mount(mount_fn);
    let _: FrameStats = app.step_frame().expect("cut frame 1");
    assert_eq!(app.take_cut_selection(), None);
    let inp_id: NodeId = input_slot.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(inp_id));
            if let Some(node) = tree.get_node_mut(inp_id)
                && let NodeKind::Input(state) = node.get_mut_kind()
            {
                state.select_all();
            }
            let mask: u16 = DIRTY_LAYOUT + DIRTY_PAINT + DIRTY_TEXT;
            tree.mark_dirty(inp_id, mask);
        },
        (),
    );
    assert_eq!(app.take_cut_selection().as_deref(), Some("cut me please"));
    assert_eq!(last_change.borrow().as_str(), "");
    assert_eq!(app.take_cut_selection(), None);
    let plain_view_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let disabled_inp_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let fixed_barrier_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pv_set: Rc<Cell<NodeId>> = Rc::clone(&plain_view_slot);
    let di_set: Rc<Cell<NodeId>> = Rc::clone(&disabled_inp_slot);
    let fb_set: Rc<Cell<NodeId>> = Rc::clone(&fixed_barrier_slot);
    let mut cfg2: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg2
        .get_mut_window()
        .set_size(400, 240)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg2.set_mode(AppMode::Headless);
    let mut app2: App = App::new(cfg2).expect("context menu branches app");
    let mount_fn2 = move || -> NodeId {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .direction(FlexDirection::Column)
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0)),
        );
        let plain: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(40.0)),
        );
        let disabled_inp: NodeId = ctx.input(
            InputNodeState::new("locked".to_string(), String::new(), 6, false, false, true),
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(40.0)),
        );
        let no_cb_inp: NodeId = ctx.input(
            InputNodeState::new(
                "plain cut".to_string(),
                String::new(),
                9,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(40.0)),
        );
        let mut barrier_st: Style = Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(40.0));
        let _: &mut LayoutStyle = barrier_st
            .get_mut_layout()
            .set_position(Position::Fixed)
            .set_left(Some(220.0))
            .set_top(Some(10.0));
        let _: &mut PaintStyle = barrier_st.get_mut_paint().set_stop_event_propagation(true);
        let barrier: NodeId = ctx.view(barrier_st);
        ctx.append_many(root, &[plain, disabled_inp, no_cb_inp, barrier]);
        pv_set.set(plain);
        di_set.set(disabled_inp);
        fb_set.set(no_cb_inp);
        root
    };
    let _: NodeId = app2.mount(mount_fn2);
    let _: FrameStats = app2.step_frame().expect("ctx branches frame");
    let wid2: WindowId = app2.get_window_state().get_id();
    let pv_id: NodeId = plain_view_slot.get();
    let no_cb_id: NodeId = fixed_barrier_slot.get();
    app2.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(pv_id));
        },
        (),
    );
    assert_eq!(app2.take_cut_selection(), None);
    app2.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(no_cb_id));
            if let Some(node) = tree.get_node_mut(no_cb_id)
                && let NodeKind::Input(state) = node.get_mut_kind()
            {
                state.select_all();
            }
        },
        (),
    );
    assert_eq!(app2.take_cut_selection().as_deref(), Some("plain cut"));
    let _dis_id: NodeId = disabled_inp_slot.get();
    let pts: [Point; 4] = [
        Point::new(-50.0, -50.0),
        Point::new(20.0, 20.0),
        Point::new(20.0, 60.0),
        Point::new(250.0, 25.0),
    ];
    for pt in pts.into_iter() {
        app2.dispatch_window_event(WindowEvent::PointerDown(
            wid2,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                pt,
                PointerButton::Secondary,
                1.0,
                Modifiers::default(),
            ),
        ));
    }
}

#[test]
fn scroll_into_view_and_keyboard_avoidance_emit_surgical_container_damage() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app");
    app.set_telemetry_enabled(true);
    let scroll_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let target_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let s_mount: Rc<Cell<NodeId>> = Rc::clone(&scroll_slot);
    let t_mount: Rc<Cell<NodeId>> = Rc::clone(&target_slot);
    let i_mount: Rc<Cell<NodeId>> = Rc::clone(&input_slot);
    let mount_fn = move || -> NodeId {
        let mut ctx: Context = current_context();
        let root_st: Style = Style::default()
            .column()
            .width(Length::Number(800.0))
            .height(Length::Number(600.0));
        let root: NodeId = ctx.view(root_st);
        let mut scroll_st: Style = Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(300.0));
        scroll_st.get_mut_layout().set_overflow(Overflow::Scroll);
        let scroll: NodeId = ctx.view(scroll_st);
        ctx.append(root, scroll);
        let mut spacer_st: Style = Style::default()
            .width(Length::Number(380.0))
            .height(Length::Number(520.0));
        spacer_st.get_mut_layout().set_flex_shrink(0.0);
        let spacer: NodeId = ctx.view(spacer_st);
        ctx.append(scroll, spacer);
        let mut target_st: Style = Style::default()
            .width(Length::Number(380.0))
            .height(Length::Number(40.0));
        target_st.get_mut_layout().set_flex_shrink(0.0);
        let target: NodeId = ctx.view(target_st);
        ctx.append(scroll, target);
        let mut inp_st: Style = Style::default()
            .width(Length::Number(380.0))
            .height(Length::Number(40.0));
        inp_st.get_mut_layout().set_flex_shrink(0.0);
        let inp: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_input(InputNodeState::default(), inp_st),
            NodeId::default(),
        );
        ctx.append(scroll, inp);
        s_mount.set(scroll);
        t_mount.set(target);
        i_mount.set(inp);
        root
    };
    let _: NodeId = app.mount(mount_fn);
    let _: FrameStats = app.step_frame().expect("frame 0");
    let _: FrameStats = app.step_frame().expect("frame 1");

    let scroll_id: NodeId = scroll_slot.get();
    let target_id: NodeId = target_slot.get();
    let input_id: NodeId = input_slot.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.request_scroll_into_view(target_id);
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("scroll into view frame");
    let scroll_y_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(scroll_y_after > 100.0);
    let tel_siv: FrameTelemetry = app.last_frame_telemetry();
    assert_eq!(tel_siv.get_full_redraw_reason(), FullRedrawReason::None);

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 0.0));
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
            let _: &mut SceneTree = tree
                .set_keyboard_inset_height(360.0)
                .set_keyboard_avoidance_pending(true);
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("keyboard avoidance frame");
    let scroll_y_kb: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(scroll_y_kb > 0.0);
}

#[test]
fn clickable_row_with_pointer_move_inside_scroll_allows_vertical_touch_scroll() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 420).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let scroll_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let row_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let sc_c: Rc<Cell<NodeId>> = Rc::clone(&scroll_slot);
    let row_c: Rc<Cell<NodeId>> = Rc::clone(&row_slot);
    let clicks_c: Rc<Cell<usize>> = Rc::clone(&clicks);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scene: SceneHandle = ctx.get_scene().clone();
        let mut sc_st: Style = Style::default();
        sc_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Number(320.0))
            .set_height(Length::Number(420.0));
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Number(64.0))
            .set_flex_shrink(0.0);
        let (sc_id, first_row): (NodeId, NodeId) = scene.with_write(
            |tree: &mut SceneTree| {
                let sid: NodeId = tree.create_scroll_view(sc_st);
                let mut first: NodeId = NodeId::default();
                for idx in 0..16_usize {
                    let r: NodeId = tree.create_view(row_st);
                    tree.append_child(sid, r);
                    if idx == 0 {
                        first = r;
                    }
                }
                (sid, first)
            },
            (NodeId::default(), NodeId::default()),
        );
        ctx.on_pointer_down(first_row, move |_: &Event| {});
        ctx.on_pointer_move(first_row, move |_: &Event| {});
        ctx.on_click(first_row, move |_: &Event| {
            clicks_c.set(clicks_c.get() + 1);
        });
        sc_c.set(sc_id);
        row_c.set(first_row);
        sc_id
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_id: NodeId = scroll_slot.get();
    let first_row: NodeId = row_slot.get();
    assert_eq!(
        app.get_scene()
            .with_read(|t: &SceneTree| hit_test(t, Point::new(120.0, 32.0)), None),
        Some(first_row)
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 120.0, 32.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 120.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 120.0, -40.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 120.0, -40.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_y: f32 = app.get_scene().with_read(
        |t: &SceneTree| {
            t.get_node(scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(scroll_y > 30.0);
    assert_eq!(clicks.get(), 0);
}

#[test]
fn cold_start_clear_color_matches_dark_system_theme_and_preserves_custom_override() {
    reset_reactive_runtime();
    let dark_cfg: AppConfig = AppConfig::default().with_theme_clear_color(ThemeMode::Dark);
    assert_eq!(dark_cfg.get_clear_color(), APP_DARK_CLEAR_COLOR);
    let light_cfg: AppConfig = AppConfig::default().with_theme_clear_color(ThemeMode::Light);
    assert_eq!(light_cfg.get_clear_color(), COLOR_WHITE);

    let mut dark_plat: HeadlessPlatform = HeadlessPlatform::default();
    let _: &mut HeadlessPlatform = dark_plat.set_theme(ThemeMode::Dark);
    let app_auto: App = App::with_platform(AppConfig::default(), Box::new(dark_plat)).unwrap();
    assert_eq!(
        app_auto.get_config().get_clear_color(),
        APP_DARK_CLEAR_COLOR
    );

    let custom_bg: Color = Color::rgba(18, 24, 38, 255);
    let mut custom_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = custom_cfg.set_clear_color(custom_bg);
    let mut dark_plat2: HeadlessPlatform = HeadlessPlatform::default();
    let _: &mut HeadlessPlatform = dark_plat2.set_theme(ThemeMode::Dark);
    let app_custom: App = App::with_platform(custom_cfg, Box::new(dark_plat2)).unwrap();
    assert_eq!(app_custom.get_config().get_clear_color(), custom_bg);
}

#[test]
fn static_associated_core_wrappers_smoke_cover_all_public_entry_points() {
    ReactiveRuntime::reset();
    let _: DynamicUpdateHub = DynamicUpdateHub::current();
    SystemFontInfo::set_native_text_metrics_enabled(false);
    SystemFontInfo::set_native_text_metrics_scale(1.0);
    let w: f32 = SvgfDenoiser::edge_stopping_weight(
        [Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)],
        [1.0, 1.0],
        [0.5, 0.5],
        0.1,
        1.0,
        SvgfConfig::default(),
    );
    assert!(w.is_finite() && w > 0.0);
    let h: f32 = RaytraceScene::halton_sequence(3, 2);
    assert!(h > 0.0 && h < 1.0);
    let _: Vec<RuntimeEventBreadcrumb> = PanicForensicsRecord::snapshot_runtime_breadcrumbs();
    let _: bool = PanicForensicsRecord::is_terminal_panic_restore_enabled();
    let _: usize = PanicForensicsRecord::count();
    #[cfg(target_os = "macos")]
    {
        let _: u64 = MacOsPlatform::display_link_tick_count();
    }
    assert_eq!(
        MiniAppPlatform::memory_level_to_pressure(15),
        MemoryPressure::Critical
    );
    let dirty: Vec<PixelDirtyRect> =
        NativeGpuDriver::damage_region_to_pixel_dirty_rects(DamageRegion::full(), 100, 100);
    assert_eq!(dirty.len(), 1);
    let ign: f32 = SoftwareRenderer::interleaved_gradient_noise(4, 7);
    assert!(ign.is_finite() && (-1.0..=1.0).contains(&ign));
    let blended: Color =
        SoftwareRenderer::composite_fill_and_border(COLOR_WHITE, COLOR_BLACK, 1.0, 0.5);
    assert!(blended.get_alpha() > 0);
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let _: NodeId = app.mount(|| -> NodeId {
        let frag: NodeId = NodeInitPatch::mount_fragment();
        let empty: NodeId = NodeInitPatch::empty_slot_fallback()();
        let fallback_col: NodeId = NodeInitPatch::mount_slot_fallback_column();
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(Style::default());
                tree.append_child(root, frag);
                tree.append_child(root, empty);
                tree.append_child(root, fallback_col);
                root
            },
            NodeId::default(),
        )
    });
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn window_min_size_toggle_maximize_and_resume_frame_needed_work() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(1024, 720)
        .set_min_window_size(800, 600)
        .set_render(RenderConfig::software());
    assert_eq!(win.min_size_value(), Some((800, 600)));
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let _: NodeId = app.mount(|| -> NodeId {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_view(Style::default()),
            NodeId::default(),
        )
    });
    let _: FrameStats = app.step_frame().expect("first frame");
    assert!(!Context::take_toggle_window_maximize_request());
    Context::request_toggle_window_maximize();
    let _: FrameStats = app.step_frame().expect("maximize toggle frame");
    assert!(!Context::take_toggle_window_maximize_request());
    app.toggle_window_maximize();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Paused));
    let _: bool = Context::take_frame_needed();
    app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Resumed));
    assert!(Context::is_frame_needed());
    let _: WindowId = wid;
}

#[test]
fn event_handlers_has_handler_for_and_spatial_runner_hit_test_match_semantics() {
    let empty: EventHandlers = EventHandlers::empty();
    let pt: Point = Point::new(12.0, 24.0);
    let all_kinds: Vec<EventKind> = vec![
        EventKind::Click(pt),
        EventKind::ContextMenu(pt),
        EventKind::PointerDown(pt),
        EventKind::PointerMove(pt),
        EventKind::PointerUp(pt),
        EventKind::PointerCancel,
        EventKind::PointerEnter,
        EventKind::PointerLeave,
        EventKind::Scroll(pt),
        EventKind::KeyDown(KeyCode::Enter, Modifiers::default()),
        EventKind::KeyUp(KeyCode::Enter, Modifiers::default()),
        EventKind::TextInput(String::from("a")),
        EventKind::Change(String::from("b")),
        EventKind::Focus,
        EventKind::Blur,
    ];
    for kind in all_kinds.iter() {
        assert!(!empty.has_handler_for(kind));
        assert!(empty.handler_for(kind).is_none());
    }
    let noop: EventHandler = Rc::new(RefCell::new(|_event: &Event| {}));
    let mut full: EventHandlers = EventHandlers::empty();
    let _: &mut EventHandlers = full
        .set_on_click(Some(noop.clone()))
        .set_on_context_menu(Some(noop.clone()))
        .set_on_pointer_down(Some(noop.clone()))
        .set_on_pointer_move(Some(noop.clone()))
        .set_on_pointer_up(Some(noop.clone()))
        .set_on_pointer_cancel(Some(noop.clone()))
        .set_on_pointer_enter(Some(noop.clone()))
        .set_on_pointer_leave(Some(noop.clone()))
        .set_on_scroll(Some(noop.clone()))
        .set_on_key_down(Some(noop.clone()))
        .set_on_change(Some(noop.clone()))
        .set_on_focus(Some(noop.clone()))
        .set_on_blur(Some(noop));
    for kind in all_kinds.iter() {
        let expected: bool = !matches!(kind, EventKind::KeyUp(_, _) | EventKind::TextInput(_));
        assert_eq!(full.has_handler_for(kind), expected);
        assert_eq!(full.handler_for(kind).is_some(), expected);
    }
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let ctx_menus: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let hovers: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicks_c: Rc<Cell<u32>> = clicks.clone();
    let ctx_c: Rc<Cell<u32>> = ctx_menus.clone();
    let hovers_c: Rc<Cell<u32>> = hovers.clone();
    let scroll_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroll_cell_c: Rc<Cell<NodeId>> = scroll_node_cell.clone();
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(240.0)),
        );
        let scroller: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0))
                .overflow(Overflow::Scroll),
        );
        scroll_cell_c.set(scroller);
        let btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(60.0))
                .background(Color::hex(0x2563EB)),
        );
        ctx.on_click(btn, move |_ev: &Event| {
            clicks_c.set(clicks_c.get().saturating_add(1));
        });
        ctx.on_context_menu(btn, move |_ev: &Event| {
            ctx_c.set(ctx_c.get().saturating_add(1));
        });
        ctx.on_pointer_enter(btn, move |_ev: &Event| {
            hovers_c.set(hovers_c.get().saturating_add(1));
        });
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(500.0)),
        );
        let hidden: NodeId = ctx.view(
            Style::default()
                .display(Display::None)
                .width(Length::Number(80.0))
                .height(Length::Number(40.0)),
        );
        let fixed_badge: NodeId = ctx.view(
            Style::default()
                .position(Position::Fixed)
                .width(Length::Number(40.0))
                .height(Length::Number(20.0)),
        );
        ctx.append_many(scroller, &[btn, filler]);
        ctx.append_many(root, &[scroller, hidden, fixed_badge]);
        root
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let wid: WindowId = app.get_window_state().get_id();
    let hit_pt: Point = Point::new(40.0, 20.0);
    let left_ev: PointerEvent = PointerEvent::mouse(hit_pt.get_x(), hit_pt.get_y());
    let right_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        hit_pt,
        PointerButton::Secondary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, left_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, left_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, left_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, right_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, right_ev));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 64.0)));
    let _: FrameStats = app.step_frame().expect("post-input frame");
    assert_eq!(clicks.get(), 1);
    assert_eq!(ctx_menus.get(), 1);
    assert!(hovers.get() >= 1);
    let scrolled_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_node_cell.get())
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(scrolled_y > 0.0);
}
