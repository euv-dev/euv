use super::*;

pub(crate) fn lock_idle_settle_tests() -> MutexGuard<'static, ()> {
    static IDLE_TEST_MUTEX: Mutex<()> = Mutex::new(());
    IDLE_TEST_MUTEX
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn pure_imperative_core_acceptance_scene_events_layout_render_cleanup_and_tick_loop() {
    let hooks: CoreRuntimeHooks = CoreRuntimeHooks::active();
    assert!(hooks.get_has_pending_updates().is_none());
    assert!(hooks.get_flush_updates().is_none());
    assert!(hooks.get_run_in_mount_scope().is_none());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_title("Pure Imperative Acceptance".to_string())
        .set_size(400, 300)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    app.set_frame_pump_paused(true);
    assert!(app.is_platform_frame_pump_paused());
    app.set_frame_pump_paused(false);
    assert!(!app.is_platform_frame_pump_paused());
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let key_presses: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cleanups_fired: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let state_fields: Rc<RefCell<Vec<ContextStateField>>> = Rc::new(RefCell::new(Vec::new()));
    let state_fields_clone: Rc<RefCell<Vec<ContextStateField>>> = Rc::clone(&state_fields);
    let sub_id: u64 = app
        .get_context()
        .on_state_change(move |field: ContextStateField| {
            if let Ok(mut guard) = state_fields_clone.try_borrow_mut() {
                guard.push(field);
            }
        });
    let label_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let box_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let extra_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let clicks_click: Rc<Cell<u32>> = Rc::clone(&clicks);
    let keys_key: Rc<Cell<u32>> = Rc::clone(&key_presses);
    let cleanups_extra: Rc<Cell<u32>> = Rc::clone(&cleanups_fired);
    let cleanups_root: Rc<Cell<u32>> = Rc::clone(&cleanups_fired);
    let label_mount: Rc<Cell<NodeId>> = Rc::clone(&label_cell);
    let box_mount: Rc<Cell<NodeId>> = Rc::clone(&box_cell);
    let extra_mount: Rc<Cell<NodeId>> = Rc::clone(&extra_cell);
    let root_id: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let handle: SceneHandle = ctx.get_scene().clone();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0))
                .background(Color::new(240, 240, 240, 255)),
        );
        let btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(50.0))
                .background(Color::new(20, 90, 220, 255)),
        );
        let label: NodeId = ctx.text("Count: 0".to_string(), Style::default().font_size(16.0));
        let extra: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(40.0))
                .background(Color::new(10, 180, 90, 255)),
        );
        handle.append_child(root, btn);
        handle.insert_child(root, 1, label);
        handle.append_child(root, extra);
        handle.set_focusable(btn, true);
        handle.set_owner_tag(extra, Some(77));
        handle.attach_cleanup(extra, move || {
            cleanups_extra.set(cleanups_extra.get() + 1);
        });
        handle.attach_cleanup(root, move || {
            cleanups_root.set(cleanups_root.get() + 1);
        });
        let handle_click: SceneHandle = handle.clone();
        handle.on_click(btn, move |_: &Event| {
            let next: u32 = clicks_click.get() + 1;
            clicks_click.set(next);
            handle_click.set_text(label, format!("Count: {next}"));
            handle_click.set_style(
                btn,
                Style::default()
                    .width(Length::Number(160.0))
                    .height(Length::Number(50.0))
                    .background(Color::new(220, 40, 40, 255)),
            );
        });
        handle.on_key(btn, move |_: &Event| {
            keys_key.set(keys_key.get() + 1);
        });
        label_mount.set(label);
        box_mount.set(btn);
        extra_mount.set(extra);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let before_pixels: Vec<u8> = app
        .get_renderer()
        .framebuffer()
        .map(|frame: &Framebuffer| frame.get_pixels().clone())
        .unwrap_or_default();
    assert!(!before_pixels.is_empty());
    let tags: Vec<u64> = app.get_scene().with_read(
        |tree: &SceneTree| tree.collect_subtree_owner_tags(root_id),
        Vec::new(),
    );
    assert_eq!(tags, vec![77]);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(40.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(40.0, 20.0)));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    assert_eq!(clicks.get(), 2);
    assert_eq!(key_presses.get(), 1);
    let _: FrameStats = app.step_frame().unwrap();
    let after_pixels: Vec<u8> = app
        .get_renderer()
        .framebuffer()
        .map(|frame: &Framebuffer| frame.get_pixels().clone())
        .unwrap_or_default();
    assert_ne!(before_pixels, after_pixels);
    let updated_text: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(label_cell.get())
                .and_then(|n: &SceneNode| match n.get_kind() {
                    NodeKind::Text(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default()
        },
        String::new(),
    );
    assert_eq!(updated_text, "Count: 2");
    let extra_id: NodeId = extra_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            assert!(tree.has_cleanup(extra_id));
            let _: bool = tree.remove_child(root_id, extra_id);
        },
        (),
    );
    app.get_scene().remove_and_dispose_child(root_id, extra_id);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.dispose_subtree(extra_id);
        },
        (),
    );
    assert_eq!(cleanups_fired.get(), 1);
    let _: bool = app.get_context().set_theme_mode(ThemeMode::Dark);
    assert_eq!(app.get_context().theme_mode(), ThemeMode::Dark);
    assert!(
        state_fields
            .borrow()
            .contains(&ContextStateField::ThemeMode)
    );
    assert!(app.get_context().off_state_change(sub_id));
    let ticks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let ticks_cb: Rc<Cell<u32>> = Rc::clone(&ticks);
    let label_for_tick: NodeId = label_cell.get();
    let tick_res: Result<FrameStats, PlatformError> =
        app.run_with_tick(move |ctx: &mut Context, _dt: f32| {
            let count: u32 = ticks_cb.get() + 1;
            ticks_cb.set(count);
            ctx.get_scene()
                .set_text(label_for_tick, format!("Tick: {count}"));
            count < 3
        });
    assert!(tick_res.is_ok());
    assert_eq!(ticks.get(), 3);
    assert!(box_cell.get() != NodeId::default());
    drop(app);
    assert_eq!(cleanups_fired.get(), 2);
}

#[test]
fn pure_imperative_router_and_dynamic_outlet_update_without_reactive_runtime() {
    let mut router: Router = Router::at("/home".to_string());
    let changes: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let changes_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&changes);
    let sub: u64 = router.on_change(move |next_path: &str| {
        if let Ok(mut guard) = changes_cb.try_borrow_mut() {
            guard.push(next_path.to_string());
        }
    });
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let router_mount: Router = router.clone();
    let outlet_host: NodeId = app.mount(move || {
        let outlet: DynamicPageOutlet = DynamicPageOutlet::from_router(
            router_mount.clone(),
            Rc::new(|route: &str| {
                let mut ctx: Context = Context::current();
                ctx.text(format!("Route:{route}"), Style::default())
            }),
        );
        outlet.mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn read_outlet_text(app_ref: &App, outlet_host: NodeId) -> String {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                tree.children_iter(outlet_host)
                    .next()
                    .and_then(|cid: NodeId| tree.get_node(cid))
                    .and_then(|node: &SceneNode| match node.get_kind() {
                        NodeKind::Text(s) => Some(s.clone()),
                        _ => None,
                    })
                    .unwrap_or_default()
            },
            String::new(),
        )
    }
    assert_eq!(read_outlet_text(&app, outlet_host), "Route:/home");
    router.push("/detail".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(read_outlet_text(&app, outlet_host), "Route:/detail");
    assert!(router.back());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(read_outlet_text(&app, outlet_host), "Route:/home");
    assert_eq!(changes.borrow().as_slice(), &["/detail", "/home"]);
    assert!(router.off_change(sub));
}

#[cfg(target_os = "macos")]
#[test]
fn tier1_macos_coretext_cjk_fallback_cache_bypasses_cascade_after_first_lookup() {
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(15.0);
    let first_adv: f32 =
        with_native_text_metrics(true, 1.0, || measure_effective_char_advance('中', style));
    assert!(first_adv > 0.0);
    let hits_before: usize = THREAD_CORETEXT_FALLBACK_CACHE_HITS.with(Cell::get);
    let cascades_before: usize = THREAD_CORETEXT_CASCADE_CALLS.with(Cell::get);
    let samples: [char; 10] = ['文', '测', '试', '性', '能', '优', '化', '字', '体', '渲'];
    for ch in samples.into_iter() {
        let adv: f32 =
            with_native_text_metrics(true, 1.0, || measure_effective_char_advance(ch, style));
        assert!(adv > 0.0);
    }
    let hits_after: usize = THREAD_CORETEXT_FALLBACK_CACHE_HITS.with(Cell::get);
    let cascades_after: usize = THREAD_CORETEXT_CASCADE_CALLS.with(Cell::get);
    assert!(
        hits_after.saturating_sub(hits_before) >= samples.len(),
        "expected >= {} cached CoreText CJK fallback hits, got {}",
        samples.len(),
        hits_after.saturating_sub(hits_before)
    );
    assert_eq!(
        cascades_after.saturating_sub(cascades_before),
        0,
        "expected 0 CTFontCreateForString cascade calls after caching CJK fallback font"
    );
    let emoji_adv: f32 =
        with_native_text_metrics(true, 1.0, || measure_effective_char_advance('😀', style));
    assert!(emoji_adv > 0.0);
}

#[test]
fn tier1_non_ascii_advance_cache_2048_slots_and_paint_retention_limits() {
    assert_eq!(NATIVE_NON_ASCII_CACHE_CAP, 2048);
    assert_eq!(NATIVE_NON_ASCII_CACHE_MASK, 2047);
    assert_eq!(CANVAS_STABILITY_SLOTS, 256);
    assert_eq!(PAINT_FRAGMENT_MAX_CHILDREN, 192);
    assert_eq!(PAINT_FRAGMENT_MAX_NODES, 256);
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(14.0);
    let mut baseline: Vec<f32> = Vec::with_capacity(512);
    for offset in 0_u32..512_u32 {
        let ch: char = char::from_u32(0x4E00 + offset).unwrap_or('中');
        let adv: f32 =
            with_native_text_metrics(true, 1.0, || measure_effective_char_advance(ch, style));
        assert!(adv > 0.0);
        baseline.push(adv);
    }
    for offset in 0_u32..512_u32 {
        let ch: char = char::from_u32(0x4E00 + offset).unwrap_or('中');
        let adv: f32 =
            with_native_text_metrics(true, 1.0, || measure_effective_char_advance(ch, style));
        assert!((adv - baseline[offset as usize]).abs() < 1e-4);
    }
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.set_style(
        root,
        Style::default()
            .column()
            .padding(Edges::all(8.0))
            .width(Length::Number(800.0))
            .height(Length::Number(600.0)),
    );
    let canvas_row: NodeId = tree.create_view(
        Style::default()
            .row()
            .width(Length::Number(760.0))
            .height(Length::Number(64.0)),
    );
    tree.append_child(root, canvas_row);
    for idx in 0_u32..64_u32 {
        let painter: CanvasDrawCallback =
            Rc::new(RefCell::new(move |bounds: Rect, dl: &mut DisplayList| {
                let color: Color = Color::new((idx as u8).wrapping_mul(3), 120, 220, 255);
                dl.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color,
                    radius: CornerRadius::all(2.0),
                    border: Border::default(),
                });
            }));
        let icon: NodeId = tree.create_canvas_with_caching(
            Style::default()
                .width(Length::Number(12.0))
                .height(Length::Number(12.0)),
            CanvasCaching::DynamicPerFrame,
            painter,
        );
        tree.append_child(canvas_row, icon);
    }
    let paragraph: NodeId = tree.create_view(
        Style::default()
            .row()
            .overflow(Overflow::Hidden)
            .width(Length::Number(760.0))
            .height(Length::Number(200.0)),
    );
    tree.append_child(root, paragraph);
    for idx in 0_u32..80_u32 {
        let span: NodeId = tree.create_text(format!("词{idx}"), Style::default().font_size(14.0));
        tree.append_child(paragraph, span);
    }
    let sibling: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(100.0))
            .height(Length::Number(20.0))
            .background(Color::new(10, 20, 30, 255)),
    );
    tree.append_child(root, sibling);
    let viewport: Size = Size::new(800.0, 600.0);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_engine.compute(&mut tree, viewport);
    let mut dl: DisplayList = DisplayList::default();
    let mut cache: PaintFragmentCache = PaintFragmentCache::default();
    PaintPass::build_retained(&tree, viewport, 1.0, COLOR_WHITE, true, &mut dl, &mut cache);
    PaintPass::build_retained(
        &tree,
        viewport,
        1.0,
        COLOR_WHITE,
        false,
        &mut dl,
        &mut cache,
    );
    PaintPass::build_retained(
        &tree,
        viewport,
        1.0,
        COLOR_WHITE,
        false,
        &mut dl,
        &mut cache,
    );
    assert!(
        cache.get_whole_list_hits() >= 1,
        "expected 64 static icon canvases to stabilize in 256-slot table without collision"
    );
    tree.set_style(
        sibling,
        Style::default()
            .width(Length::Number(100.0))
            .height(Length::Number(20.0))
            .background(Color::new(200, 30, 40, 255)),
    );
    PaintPass::build_retained(
        &tree,
        viewport,
        1.0,
        COLOR_WHITE,
        false,
        &mut dl,
        &mut cache,
    );
    assert!(
        cache.get_fragment_hits() >= 1,
        "expected 80-child paragraph container to hit PaintFragmentCache (max children 192, max nodes 256)"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn test_macos_content_bounds_and_occlusion_helpers() {
    assert!(macos_point_inside_content_bounds(0.0, 0.0, 400.0, 300.0));
    assert!(macos_point_inside_content_bounds(
        399.5, 299.5, 400.0, 300.0
    ));
    assert!(!macos_point_inside_content_bounds(
        -0.1, 100.0, 400.0, 300.0
    ));
    assert!(!macos_point_inside_content_bounds(
        100.0, -0.1, 400.0, 300.0
    ));
    assert!(!macos_point_inside_content_bounds(
        400.0, 100.0, 400.0, 300.0
    ));
    assert!(!macos_point_inside_content_bounds(
        520.0, 100.0, 400.0, 300.0
    ));
    assert!(!macos_point_inside_content_bounds(
        100.0, 300.0, 400.0, 300.0
    ));
    assert!(!macos_point_inside_content_bounds(
        f32::NAN,
        100.0,
        400.0,
        300.0
    ));
    assert!(!macos_point_inside_content_bounds(
        100.0,
        f32::INFINITY,
        400.0,
        300.0
    ));
    assert!(!macos_point_inside_content_bounds(10.0, 10.0, 0.0, 300.0));
    assert!(macos_window_number_is_unoccluded(42, 42));
    assert!(!macos_window_number_is_unoccluded(42, 99));
    assert!(!macos_window_number_is_unoccluded(42, 0));
    assert!(!macos_window_number_is_unoccluded(0, 0));
    assert!(!macos_window_number_is_unoccluded(-1, -1));
    let viewport: Size = Size::new(400.0, 300.0);
    assert!(MacOsPlatform::pointer_event_targets_unoccluded_window(
        0x1000,
        0x1000,
        42,
        42,
        Point::new(120.0, 80.0),
        viewport,
    ));
    assert!(!MacOsPlatform::pointer_event_targets_unoccluded_window(
        0,
        0x1000,
        42,
        42,
        Point::new(120.0, 80.0),
        viewport,
    ));
    assert!(!MacOsPlatform::pointer_event_targets_unoccluded_window(
        0x2000,
        0x1000,
        42,
        42,
        Point::new(120.0, 80.0),
        viewport,
    ));
    assert!(!MacOsPlatform::pointer_event_targets_unoccluded_window(
        0x1000,
        0x1000,
        42,
        77,
        Point::new(120.0, 80.0),
        viewport,
    ));
    assert!(!MacOsPlatform::pointer_event_targets_unoccluded_window(
        0x1000,
        0x1000,
        42,
        42,
        Point::new(420.0, 80.0),
        viewport,
    ));
}

#[test]
fn active_touches_inline_overflow_and_listener_fast_paths_stay_coherent() {
    let scene: SceneHandle = SceneHandle::new_tree();
    let ctx: Context = Context::new(scene, PlatformKind::Headless);
    let hits_a: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let hits_b: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let a_c: Rc<Cell<u32>> = Rc::clone(&hits_a);
    let b_c: Rc<Cell<u32>> = Rc::clone(&hits_b);
    assert!(ctx.update_active_touches_from_iter([(3_u64, Point::new(3.0, 4.0))]));
    let l1: u64 = ctx.on_state_change(move |_: ContextStateField| {
        a_c.set(a_c.get() + 1);
    });
    assert!(!ctx.update_active_touches_from_iter([(3_u64, Point::new(3.0, 4.0))]));
    assert!(ctx.update_active_touches_from_iter([
        (5_u64, Point::new(5.0, 6.0)),
        (1_u64, Point::new(1.0, 2.0)),
        (3_u64, Point::new(3.0, 4.0)),
    ]));
    assert_eq!(
        ctx.active_touches(),
        vec![
            (1_u64, Point::new(1.0, 2.0)),
            (3_u64, Point::new(3.0, 4.0)),
            (5_u64, Point::new(5.0, 6.0)),
        ]
    );
    assert_eq!(hits_a.get(), 1);
    let l2: u64 = ctx.on_state_change(move |_: ContextStateField| {
        b_c.set(b_c.get() + 1);
    });
    let mut ten: Vec<(u64, Point)> = Vec::new();
    for idx in (1_u64..=10_u64).rev() {
        ten.push((idx, Point::new(idx as f32, 0.0)));
    }
    assert!(ctx.update_active_touches_from_iter(ten));
    assert_eq!(ctx.active_touches().len(), 10);
    assert_eq!(ctx.active_touches()[0].0, 1);
    assert_eq!(ctx.active_touches()[9].0, 10);
    assert_eq!(hits_a.get(), 2);
    assert_eq!(hits_b.get(), 1);
    assert!(ctx.set_active_touches(vec![(2_u64, Point::new(2.0, 2.0))]));
    assert!(!ctx.set_active_touches(vec![(2_u64, Point::new(2.0, 2.0))]));
    assert_eq!(ctx.active_touches(), vec![(2_u64, Point::new(2.0, 2.0))]);
    assert!(ctx.off_state_change(l1));
    assert!(ctx.off_state_change(l2));
    let mut router: Router = Router::at("/".to_string());
    let rh1: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let rh2: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let rh1_c: Rc<Cell<u32>> = Rc::clone(&rh1);
    let rh2_c: Rc<Cell<u32>> = Rc::clone(&rh2);
    router.push("/zero".to_string());
    let rl1: u64 = router.on_change(move |_: &str| {
        rh1_c.set(rh1_c.get() + 1);
    });
    router.push("/one".to_string());
    assert_eq!(rh1.get(), 1);
    let rl2: u64 = router.on_change(move |_: &str| {
        rh2_c.set(rh2_c.get() + 1);
    });
    router.push("/two".to_string());
    assert_eq!(rh1.get(), 2);
    assert_eq!(rh2.get(), 1);
    assert!(router.off_change(rl1));
    assert!(router.off_change(rl2));
}
