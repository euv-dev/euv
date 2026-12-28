use super::*;

pub(crate) fn lock_idle_settle_tests() -> MutexGuard<'static, ()> {
    static IDLE_SETTLE_TEST_LOCK: Mutex<()> = Mutex::new(());
    IDLE_SETTLE_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned: PoisonError<MutexGuard<'static, ()>>| poisoned.into_inner())
}

fn assert_app_idle_no_local_work(app: &App) {
    assert!(!app.has_dirty_scene());
    assert!(!app.has_active_animations());
    assert!(!app.has_active_scroll_motion());
    assert!(!app.get_idle_badge_paint_pending());
}

#[test]
fn transition_to_idle_zeroes_live_and_present_fps_and_preserves_idle_across_badge_paint() {
    let _guard: MutexGuard<'static, ()> = lock_idle_settle_tests();
    ReactiveRuntime::reset();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(360, 220)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless idle settle app");
    let badge_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_out: Rc<Cell<NodeId>> = Rc::clone(&badge_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let idle_sig: Signal<bool> = ctx.get_is_idle();
        let live_fps_sig: Signal<f32> = ctx.get_live_fps();
        let root: NodeId = ctx.view(Style::default());
        let badge: NodeId = ctx.reactive_text(Style::default(), move || {
            if idle_sig.get() || live_fps_sig.get() <= 0.05 {
                "Idle".to_string()
            } else {
                format!("{:.0} FPS", live_fps_sig.get())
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
        ReactiveRuntime::flush_effects();
        if !app.has_dirty_scene() || boot_steps >= 6 {
            break;
        }
    }
    let _: bool = Context::take_frame_needed();
    assert!(boot_steps <= 3);
    assert!(!app.is_idle());
    assert!(!app.get_context().get_is_idle().get_untracked());
    assert!(app.get_context().get_live_fps().get_untracked() > 0.0);
    assert!(app.get_context().get_present_fps().get_untracked() > 0.0);
    assert_app_idle_no_local_work(&app);
    assert!(app.idle_settle_delay_ms().is_some());
    assert!(app.transition_to_idle_if_settled());
    assert!(app.is_idle());
    assert!(app.get_context().get_is_idle().get_untracked());
    assert_eq!(app.get_context().get_present_fps().get_untracked(), 0.0);
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
    assert!(app.has_pending_work());
    let idle_stats: FrameStats = app.step_frame().expect("idle badge paint frame");
    let _: bool = Context::take_frame_needed();
    assert!(idle_stats.get_pixels_shaded() > 0);
    assert!(app.is_idle());
    assert!(app.get_context().get_is_idle().get_untracked());
    assert_eq!(app.get_context().get_present_fps().get_untracked(), 0.0);
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
    assert_app_idle_no_local_work(&app);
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
    app.report_host_refresh_rate(120.0);
    app.update_display_refresh_rate_hz(144.0);
    assert_eq!(app.display_refresh_rate_hz(), 144.0);
    assert!(app.is_idle());
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
    assert_eq!(app.get_context().get_present_fps().get_untracked(), 0.0);
    ReactiveRuntime::reset();
}

#[test]
fn benign_os_events_and_device_motion_do_not_block_idle_settle_or_revert_idle_paint() {
    let _guard: MutexGuard<'static, ()> = lock_idle_settle_tests();
    ReactiveRuntime::reset();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(360, 220)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless benign wake app");
    let wid: WindowId = app.get_window_state().get_id();
    let badge_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_out: Rc<Cell<NodeId>> = Rc::clone(&badge_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let idle_sig: Signal<bool> = ctx.get_is_idle();
        let live_fps_sig: Signal<f32> = ctx.get_live_fps();
        let root: NodeId = ctx.view(Style::default());
        let badge: NodeId = ctx.reactive_text(Style::default(), move || {
            if idle_sig.get() || live_fps_sig.get() <= 0.05 {
                "Idle".to_string()
            } else {
                format!("{:.0} FPS", live_fps_sig.get())
            }
        });
        badge_out.set(badge);
        ctx.append(root, badge);
        root
    });
    for _ in 0..6usize {
        let _: FrameStats = app.step_frame().expect("boot frame");
        ReactiveRuntime::flush_effects();
        if !app.has_dirty_scene() {
            break;
        }
    }
    let _: bool = Context::take_frame_needed();
    assert!(!app.is_idle());
    assert_app_idle_no_local_work(&app);
    thread::sleep(Duration::from_millis(380));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(
        DeviceMotionSample::default(),
    )));
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(300.0, 190.0),
    ));
    let _: bool = Context::take_frame_needed();
    assert_app_idle_no_local_work(&app);
    assert!(app.has_idle_settle_elapsed());
    assert!(app.transition_to_idle_if_settled());
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(
        DeviceMotionSample::default(),
    )));
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(301.0, 191.0),
    ));
    let idle_stats: FrameStats = app.step_frame().expect("idle paint after benign events");
    let _: bool = Context::take_frame_needed();
    assert!(idle_stats.get_pixels_shaded() > 0);
    assert!(app.is_idle());
    assert!(app.get_context().get_is_idle().get_untracked());
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
    assert_eq!(app.get_context().get_present_fps().get_untracked(), 0.0);
    assert_app_idle_no_local_work(&app);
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
}

#[test]
fn interactive_wake_restores_nonzero_live_fps_then_returns_cleanly_to_idle() {
    let _guard: MutexGuard<'static, ()> = lock_idle_settle_tests();
    ReactiveRuntime::reset();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(360, 220)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless wake cycle app");
    let counter: Signal<u32> = Signal::new(0);
    let badge_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_out: Rc<Cell<NodeId>> = Rc::clone(&badge_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let idle_sig: Signal<bool> = ctx.get_is_idle();
        let live_fps_sig: Signal<f32> = ctx.get_live_fps();
        let root: NodeId = ctx.view(Style::default());
        let badge: NodeId = ctx.reactive_text(Style::default(), move || {
            let count_now: u32 = counter.get();
            if idle_sig.get() || live_fps_sig.get() <= 0.05 {
                format!("Idle #{count_now}")
            } else {
                format!("{:.0} FPS #{count_now}", live_fps_sig.get())
            }
        });
        badge_out.set(badge);
        ctx.append(root, badge);
        root
    });
    for _ in 0..6usize {
        let _: FrameStats = app.step_frame().expect("boot frame");
        ReactiveRuntime::flush_effects();
        if !app.has_dirty_scene() {
            break;
        }
    }
    let _: bool = Context::take_frame_needed();
    assert!(app.transition_to_idle_if_settled());
    let _: FrameStats = app.step_frame().expect("first idle frame");
    let _: bool = Context::take_frame_needed();
    assert!(app.is_idle());
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
    let _: bool = counter.set(1);
    let _: FrameStats = app.step_frame().expect("active wake frame");
    assert!(!app.is_idle());
    assert!(!app.get_context().get_is_idle().get_untracked());
    assert!(app.get_context().get_live_fps().get_untracked() > 0.0);
    assert!(app.get_context().get_present_fps().get_untracked() > 0.0);
    for _ in 0..6usize {
        ReactiveRuntime::flush_effects();
        if !app.has_dirty_scene() {
            break;
        }
        let _: FrameStats = app.step_frame().expect("drain wake badge frame");
    }
    let _: bool = Context::take_frame_needed();
    assert_app_idle_no_local_work(&app);
    assert!(app.transition_to_idle_if_settled());
    let _: FrameStats = app.step_frame().expect("second idle frame");
    let _: bool = Context::take_frame_needed();
    assert!(app.is_idle());
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
    assert_eq!(app.get_context().get_present_fps().get_untracked(), 0.0);
    assert_app_idle_no_local_work(&app);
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
    assert_eq!(badge_text, "Idle #1");
    ReactiveRuntime::reset();
}

#[test]
fn unchanged_safe_area_theme_resize_and_refresh_updates_preserve_idle_badge() {
    let _guard: MutexGuard<'static, ()> = lock_idle_settle_tests();
    ReactiveRuntime::reset();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(400, 820)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless idempotent idle app");
    let window_id: WindowId = app.get_window_state().get_id();
    let initial_safe_area: SafeAreaInsets = SafeAreaInsets::new(42.0, 0.0, 24.0, 0.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(window_id, initial_safe_area));
    let badge_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_out: Rc<Cell<NodeId>> = Rc::clone(&badge_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let idle_sig: Signal<bool> = ctx.get_is_idle();
        let live_fps_sig: Signal<f32> = ctx.get_live_fps();
        let root: NodeId = ctx.view(Style::default());
        let badge: NodeId = ctx.reactive_text(Style::default(), move || {
            if idle_sig.get() || live_fps_sig.get() <= 0.05 {
                "Idle".to_string()
            } else {
                format!("{:.0} FPS", live_fps_sig.get())
            }
        });
        badge_out.set(badge);
        ctx.append(root, badge);
        root
    });
    for _ in 0..6usize {
        let _: FrameStats = app.step_frame().expect("boot frame");
        ReactiveRuntime::flush_effects();
        if !app.has_dirty_scene() {
            break;
        }
    }
    let _: bool = Context::take_frame_needed();
    assert!(!app.is_idle());
    let active_theme: ThemeMode = app.get_window_state().get_system_theme();
    let active_scale: f32 = app.get_window_state().get_scale_factor();
    app.update_display_refresh_rate_hz(120.0);
    app.report_host_refresh_rate(90.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(window_id, initial_safe_area));
    app.dispatch_window_event(WindowEvent::ThemeChanged(window_id, active_theme));
    app.dispatch_window_event(WindowEvent::Resized(window_id, 400, 820, active_scale));
    assert!(!Context::is_frame_needed());
    assert_app_idle_no_local_work(&app);
    assert!(app.transition_to_idle_if_settled());
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(window_id, initial_safe_area));
    app.dispatch_window_event(WindowEvent::ThemeChanged(window_id, active_theme));
    app.dispatch_window_event(WindowEvent::Resized(window_id, 400, 820, active_scale));
    assert!(app.get_idle_badge_paint_pending());
    let idle_stats: FrameStats = app.step_frame().expect("idle badge paint");
    let _: bool = Context::take_frame_needed();
    assert!(idle_stats.get_pixels_shaded() > 0);
    assert!(app.is_idle());
    assert!(app.get_context().get_is_idle().get_untracked());
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(window_id, initial_safe_area));
    app.dispatch_window_event(WindowEvent::ThemeChanged(window_id, active_theme));
    app.dispatch_window_event(WindowEvent::Resized(window_id, 400, 820, active_scale));
    app.update_display_refresh_rate_hz(60.0);
    app.update_display_refresh_rate_hz(120.0);
    assert!(!Context::is_frame_needed());
    assert!(!app.has_pending_work());
    assert!(app.is_idle());
    assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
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
}
