use super::*;

fn headless_test_app() -> (App, WindowId) {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let app: App = App::new(cfg).expect("headless app should initialize");
    let wid: WindowId = app.get_window_state().get_id();
    (app, wid)
}

fn click_point(app: &mut App, wid: WindowId, pt: Point) {
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            pt,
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
            pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
}

fn collect_subtree_texts(tree: &SceneTree, root: NodeId) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if let NodeKind::Text(text) = node.get_kind() {
                out.push(text.clone());
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    out
}

#[test]
fn scene_error_boundary_isolates_mount_panic_and_recovers_on_retry_and_reset_key() {
    reset_reactive_runtime();
    let (mut app, wid): (App, WindowId) = headless_test_app();
    let should_crash: Signal<bool> = Signal::new(true);
    let reset_key: Signal<u64> = Signal::new(1);
    let captured_retry: Rc<RefCell<Option<ErrorBoundaryRetryHandle>>> = Rc::new(RefCell::new(None));
    let retry_slot: Rc<RefCell<Option<ErrorBoundaryRetryHandle>>> = Rc::clone(&captured_retry);
    let notice_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let notice_clone: Rc<Cell<u32>> = Rc::clone(&notice_count);
    let sibling_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let sibling_hits_btn: Rc<Cell<u32>> = Rc::clone(&sibling_hits);
    let sibling_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sibling_id_mount: Rc<Cell<NodeId>> = Rc::clone(&sibling_id_cell);
    let boundary_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let boundary_id_mount: Rc<Cell<NodeId>> = Rc::clone(&boundary_id_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root_node: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(640.0))
                .height(Length::Number(400.0)),
        );
        let mut sibling_style: Style = Style::default();
        let _: &mut LayoutStyle = sibling_style
            .get_mut_layout()
            .set_width(Length::Number(120.0))
            .set_height(Length::Number(40.0));
        let sibling_btn: NodeId = ctx.view(sibling_style);
        let sibling_label: NodeId = ctx.text("sibling-alive".to_string(), Style::default());
        ctx.append(sibling_btn, sibling_label);
        ctx.on_click(sibling_btn, move |_: &Event| {
            sibling_hits_btn.set(sibling_hits_btn.get().saturating_add(1));
        });
        sibling_id_mount.set(sibling_btn);
        ctx.append(root_node, sibling_btn);
        let cfg: SceneErrorBoundaryConfig = {
            let mut item_val: SceneErrorBoundaryConfig =
                SceneErrorBoundaryConfig::named("mount-iso").with_max_consecutive_faults(2);
            let _: &mut SceneErrorBoundaryConfig = item_val.set_reset_key(Some(reset_key));
            item_val
        }
        .with_on_error(Rc::new(
            move |rec: &FaultRecord, _: ErrorBoundaryTelemetry| {
                assert_eq!(rec.get_origin(), FaultOrigin::ComponentMount);
                notice_clone.set(notice_clone.get().saturating_add(1));
            },
        ));
        let boundary_host: NodeId = ctx.mount_error_boundary(
            cfg,
            move || {
                if should_crash.get_untracked() {
                    panic!("intentional-mount-boom");
                }
                let mut inner_ctx: Context = current_context();
                inner_ctx.text("mount-recovered-ok".to_string(), Style::default())
            },
            move |rec: &FaultRecord,
                  tel: ErrorBoundaryTelemetry,
                  retry: ErrorBoundaryRetryHandle| {
                if let Ok(mut slot) = retry_slot.try_borrow_mut() {
                    *slot = Some(retry);
                }
                let mut fb_ctx: Context = current_context();
                let msg: String = format!(
                    "fallback:{}:{}:{}",
                    rec.get_scope(),
                    rec.get_message(),
                    tel.get_total_faults()
                );
                fb_ctx.text(msg, Style::default())
            },
        );
        boundary_id_mount.set(boundary_host);
        ctx.append(root_node, boundary_host);
        root_node
    });
    let _: FrameStats = app.step_frame().expect("first frame should succeed");
    assert_eq!(notice_count.get(), 1);
    let initial_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, boundary_id_cell.get()),
        Vec::new(),
    );
    assert!(
        initial_texts
            .iter()
            .any(|line: &String| line.contains("intentional-mount-boom")),
        "expected mount fallback text, got {initial_texts:?}"
    );
    let sibling_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(sibling_id_cell.get())
                .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let click_pt: Point = Point::new(
        sibling_bounds.get_x() + sibling_bounds.get_width() * 0.5,
        sibling_bounds.get_y() + sibling_bounds.get_height() * 0.5,
    );
    click_point(&mut app, wid, click_pt);
    assert_eq!(sibling_hits.get(), 1);
    let retry_handle: ErrorBoundaryRetryHandle = captured_retry
        .try_borrow()
        .ok()
        .and_then(|slot: Ref<'_, Option<ErrorBoundaryRetryHandle>>| slot.clone())
        .expect("retry handle should be captured");
    assert!(!retry_handle.is_tripped());
    assert!(retry_handle.retry());
    let _: FrameStats = app.step_frame().expect("second crash frame should succeed");
    assert_eq!(notice_count.get(), 2);
    assert!(retry_handle.is_tripped());
    assert!(!retry_handle.retry());
    should_crash.set(false);
    reset_key.set(2);
    let _: FrameStats = app.step_frame().expect("reset_key recovery frame");
    assert!(!retry_handle.is_tripped());
    let recovered_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, boundary_id_cell.get()),
        Vec::new(),
    );
    assert!(
        recovered_texts
            .iter()
            .any(|line: &String| line == "mount-recovered-ok"),
        "expected recovered mount text, got {recovered_texts:?}"
    );
}

#[test]
fn scene_error_boundary_isolates_reactive_effect_and_event_handler_panics() {
    reset_reactive_runtime();
    let (mut app, wid): (App, WindowId) = headless_test_app();
    let trigger_effect: Signal<u32> = Signal::new(0);
    let effect_boundary_id: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let effect_boundary_mount: Rc<Cell<NodeId>> = Rc::clone(&effect_boundary_id);
    let event_boundary_id: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let event_boundary_mount: Rc<Cell<NodeId>> = Rc::clone(&event_boundary_id);
    let crash_btn_id: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let crash_btn_mount: Rc<Cell<NodeId>> = Rc::clone(&crash_btn_id);
    let healthy_btn_id: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let healthy_btn_mount: Rc<Cell<NodeId>> = Rc::clone(&healthy_btn_id);
    let healthy_clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let healthy_clicks_cb: Rc<Cell<u32>> = Rc::clone(&healthy_clicks);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root_node: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(640.0))
                .height(Length::Number(400.0)),
        );
        let eb_effect: NodeId = ctx.mount_error_boundary(
            SceneErrorBoundaryConfig::named("effect-iso"),
            move || {
                let mut inner_ctx: Context = current_context();
                let label: NodeId = inner_ctx.text("effect-healthy".to_string(), Style::default());
                let _: Effect = Effect::new(move || {
                    if trigger_effect.get() >= 2 {
                        panic!("intentional-effect-boom");
                    }
                });
                label
            },
            move |rec: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut fb_ctx: Context = current_context();
                fb_ctx.text(
                    format!(
                        "effect-fallback:{:?}:{}",
                        rec.get_origin(),
                        rec.get_message()
                    ),
                    Style::default(),
                )
            },
        );
        effect_boundary_mount.set(eb_effect);
        ctx.append(root_node, eb_effect);
        let eb_event: NodeId = ctx.mount_error_boundary(
            SceneErrorBoundaryConfig::named("event-iso"),
            move || {
                let mut inner_ctx: Context = current_context();
                let mut btn_style: Style = Style::default();
                let _: &mut LayoutStyle = btn_style
                    .get_mut_layout()
                    .set_width(Length::Number(140.0))
                    .set_height(Length::Number(40.0));
                let btn: NodeId = inner_ctx.view(btn_style);
                let txt: NodeId = inner_ctx.text("crash-button".to_string(), Style::default());
                inner_ctx.append(btn, txt);
                inner_ctx.on_click(btn, move |_: &Event| {
                    panic!("intentional-click-boom");
                });
                crash_btn_mount.set(btn);
                btn
            },
            move |rec: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut fb_ctx: Context = current_context();
                fb_ctx.text(
                    format!(
                        "event-fallback:{:?}:{}",
                        rec.get_origin(),
                        rec.get_message()
                    ),
                    Style::default(),
                )
            },
        );
        event_boundary_mount.set(eb_event);
        ctx.append(root_node, eb_event);
        let mut ok_style: Style = Style::default();
        let _: &mut LayoutStyle = ok_style
            .get_mut_layout()
            .set_width(Length::Number(140.0))
            .set_height(Length::Number(40.0));
        let ok_btn: NodeId = ctx.view(ok_style);
        ctx.on_click(ok_btn, move |_: &Event| {
            healthy_clicks_cb.set(healthy_clicks_cb.get().saturating_add(1));
        });
        healthy_btn_mount.set(ok_btn);
        ctx.append(root_node, ok_btn);
        root_node
    });
    let _: FrameStats = app.step_frame().expect("initial healthy frame");
    trigger_effect.set(2);
    let _: FrameStats = app.step_frame().expect("frame after effect panic");
    let eff_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, effect_boundary_id.get()),
        Vec::new(),
    );
    assert!(
        eff_texts.iter().any(|line: &String| {
            line.contains("ReactiveEffect") && line.contains("intentional-effect-boom")
        }),
        "expected reactive effect fallback, got {eff_texts:?}"
    );
    let crash_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(crash_btn_id.get())
                .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let crash_pt: Point = Point::new(
        crash_bounds.get_x() + crash_bounds.get_width() * 0.5,
        crash_bounds.get_y() + crash_bounds.get_height() * 0.5,
    );
    click_point(&mut app, wid, crash_pt);
    let _: FrameStats = app.step_frame().expect("frame after click panic");
    let ev_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, event_boundary_id.get()),
        Vec::new(),
    );
    assert!(
        ev_texts.iter().any(|line: &String| {
            line.contains("UserCallback") && line.contains("intentional-click-boom")
        }),
        "expected event handler fallback, got {ev_texts:?}"
    );
    let ok_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(healthy_btn_id.get())
                .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let ok_pt: Point = Point::new(
        ok_bounds.get_x() + ok_bounds.get_width() * 0.5,
        ok_bounds.get_y() + ok_bounds.get_height() * 0.5,
    );
    click_point(&mut app, wid, ok_pt);
    assert_eq!(healthy_clicks.get(), 1);
}

#[test]
fn scene_error_boundary_isolates_canvas_paint_panic_with_atomic_display_list_rollback() {
    reset_reactive_runtime();
    let (mut app, _): (App, WindowId) = headless_test_app();
    let paint_should_crash: Signal<bool> = Signal::new(true);
    let boundary_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let boundary_id_mount: Rc<Cell<NodeId>> = Rc::clone(&boundary_id_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root_node: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(640.0))
                .height(Length::Number(400.0)),
        );
        let eb_canvas: NodeId = ctx.mount_error_boundary(
            SceneErrorBoundaryConfig::named("canvas-iso"),
            move || {
                let mut inner_ctx: Context = current_context();
                let mut cv_style: Style = Style::default();
                let _: &mut LayoutStyle = cv_style
                    .get_mut_layout()
                    .set_width(Length::Number(200.0))
                    .set_height(Length::Number(120.0));
                inner_ctx.canvas(cv_style, move |bounds: Rect, dl: &mut DisplayList| {
                    dl.push(DrawCommand::PushClip(bounds));
                    if paint_should_crash.get_untracked() {
                        panic!("intentional-canvas-paint-boom");
                    }
                    dl.push(DrawCommand::PopClip);
                })
            },
            move |rec: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut fb_ctx: Context = current_context();
                fb_ctx.text(
                    format!(
                        "canvas-fallback:{:?}:{}",
                        rec.get_origin(),
                        rec.get_message()
                    ),
                    Style::default(),
                )
            },
        );
        boundary_id_mount.set(eb_canvas);
        ctx.append(root_node, eb_canvas);
        let sibling_after: NodeId =
            ctx.text("sibling-after-canvas-intact".to_string(), Style::default());
        ctx.append(root_node, sibling_after);
        root_node
    });
    let _: FrameStats = app
        .step_frame()
        .expect("canvas paint panic should recover cleanly in same frame");
    let canvas_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, boundary_id_cell.get()),
        Vec::new(),
    );
    assert!(
        canvas_texts.iter().any(|line: &String| {
            line.contains("RenderHook") && line.contains("intentional-canvas-paint-boom")
        }),
        "expected canvas paint fallback on first frame, got {canvas_texts:?}"
    );
    let root_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, tree.get_root()),
        Vec::new(),
    );
    assert!(
        root_texts
            .iter()
            .any(|line: &String| line == "sibling-after-canvas-intact"),
        "expected sibling after crashing canvas to remain intact"
    );
}

#[test]
fn nested_error_boundaries_isolate_inner_fault_and_clean_up_on_disposal() {
    reset_reactive_runtime();
    let (mut app, _): (App, WindowId) = headless_test_app();
    let show_outer: Signal<bool> = Signal::new(true);
    let outer_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let outer_id_mount: Rc<Cell<NodeId>> = Rc::clone(&outer_id_cell);
    let inner_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_id_mount: Rc<Cell<NodeId>> = Rc::clone(&inner_id_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let host: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(640.0))
                .height(Length::Number(400.0)),
        );
        let outer_slot: Rc<Cell<NodeId>> = Rc::clone(&outer_id_mount);
        let inner_slot: Rc<Cell<NodeId>> = Rc::clone(&inner_id_mount);
        ctx.bind_children(host, move || {
            if !show_outer.get() {
                return Vec::new();
            }
            let mut b_ctx: Context = current_context();
            let inner_for_outer: Rc<Cell<NodeId>> = Rc::clone(&inner_slot);
            let outer_eb: NodeId = b_ctx.mount_error_boundary(
                SceneErrorBoundaryConfig::named("outer-boundary"),
                move || {
                    let mut o_ctx: Context = current_context();
                    let wrap: NodeId = o_ctx.view(Style::default());
                    let outer_label: NodeId =
                        o_ctx.text("outer-still-healthy".to_string(), Style::default());
                    o_ctx.append(wrap, outer_label);
                    let inner_eb: NodeId = o_ctx.mount_error_boundary(
                        SceneErrorBoundaryConfig::named("inner-boundary"),
                        move || {
                            panic!("inner-only-crash");
                        },
                        move |_: &FaultRecord,
                              _: ErrorBoundaryTelemetry,
                              _: ErrorBoundaryRetryHandle| {
                            panic!("even-custom-fallback-panics");
                        },
                    );
                    inner_for_outer.set(inner_eb);
                    o_ctx.append(wrap, inner_eb);
                    wrap
                },
                move |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                    let mut fb_ctx: Context = current_context();
                    fb_ctx.text("outer-should-not-trip".to_string(), Style::default())
                },
            );
            outer_slot.set(outer_eb);
            vec![outer_eb]
        });
        host
    });
    let _: FrameStats = app.step_frame().expect("nested boundary frame");
    assert!(app.get_scene().has_error_boundaries());
    let live_boundaries: usize = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.error_boundary_count(), 0);
    assert_eq!(live_boundaries, 2);
    let outer_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, outer_id_cell.get()),
        Vec::new(),
    );
    assert!(
        outer_texts
            .iter()
            .any(|line: &String| line == "outer-still-healthy"),
        "outer boundary should remain healthy: {outer_texts:?}"
    );
    assert!(
        !outer_texts
            .iter()
            .any(|line: &String| line == "outer-should-not-trip"),
        "outer fallback must not trigger on inner crash"
    );
    let inner_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, inner_id_cell.get()),
        Vec::new(),
    );
    assert!(
        inner_texts
            .iter()
            .any(|line: &String| line.contains("even-custom-fallback-panics")),
        "emergency fallback must catch panicking custom fallback: {inner_texts:?}"
    );
    show_outer.set(false);
    let _: FrameStats = app.step_frame().expect("frame after disposing boundaries");
    let remaining_boundaries: usize = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.error_boundary_count(), 99);
    assert_eq!(remaining_boundaries, 0);
    assert!(!app.get_scene().has_error_boundaries());
}

#[test]
fn close_requested_short_circuits_present_and_app_drop_closes_window() {
    reset_reactive_runtime();
    let (mut app, wid): (App, WindowId) = headless_test_app();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        ctx.text("close-safety-check".to_string(), Style::default())
    });
    let first: FrameStats = app.step_frame().expect("initial frame should succeed");
    assert!(app.get_running());
    assert!(first.get_draw_commands() > 0);
    app.dispatch_window_event(WindowEvent::CloseRequested(wid));
    let after_close: FrameStats = app
        .step_frame()
        .expect("step_frame after CloseRequested should exit cleanly");
    assert!(!app.get_running());
    assert_eq!(after_close.get_draw_commands(), 0);
    let post_run: FrameStats = app
        .run_frames(Some(4))
        .expect("run_frames when already stopped should exit cleanly");
    assert_eq!(post_run.get_draw_commands(), 0);
    drop(app);
}

#[test]
fn scene_error_boundary_edge_paths_cover_empty_stale_disposed_sync_fault_and_style() {
    reset_reactive_runtime();
    let (mut app, _wid): (App, WindowId) = headless_test_app();
    let handle: SceneHandle = app.get_scene().clone();
    assert!(
        handle
            .find_enclosing_error_boundary(NodeId::new(0, 1))
            .is_none()
    );
    let empty_tree_hit: bool = handle.with_read(
        |tree: &SceneTree| {
            tree.find_enclosing_error_boundary(NodeId::new(0, 1))
                .is_some()
        },
        true,
    );
    assert!(!empty_tree_hit);
    let dead_disposed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let dead_boundary: Rc<RefCell<ErrorBoundary>> = Rc::new(RefCell::new(ErrorBoundary::default()));
    let dead_tripper: Rc<ErrorBoundaryTripper> = Rc::new(ErrorBoundaryTripper::new(
        Rc::clone(&dead_disposed),
        dead_boundary,
        Rc::new(|_: FaultOrigin, _: String| {}),
    ));
    let dead_node: NodeId = NodeId::new(999_999, 1);
    handle.with_write(
        |tree: &mut SceneTree| {
            tree.register_error_boundary(dead_node, Rc::clone(&dead_tripper));
            tree.unregister_error_boundary(dead_node);
        },
        (),
    );
    assert!(dead_disposed.get());
    let reset_key: Signal<u64> = Signal::new(1);
    let host_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let host_mount: Rc<Cell<NodeId>> = Rc::clone(&host_cell);
    let child_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let child_mount: Rc<Cell<NodeId>> = Rc::clone(&child_cell);
    let should_sync_fail: Signal<bool> = Signal::new(true);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root_node: NodeId = ctx.view(Style::default());
        let mut eb_cfg: SceneErrorBoundaryConfig =
            SceneErrorBoundaryConfig::named("edge-sync-fault");
        let _: &mut SceneErrorBoundaryConfig = eb_cfg.set_reset_key(Some(reset_key));
        let _: &mut SceneErrorBoundaryConfig = eb_cfg.set_style(Some(Style::default()));
        let eb_host: NodeId = ctx.mount_error_boundary(
            eb_cfg,
            move || {
                let mut inner_ctx: Context = current_context();
                let leaf: NodeId = inner_ctx.view(Style::default());
                child_mount.set(leaf);
                if should_sync_fail.get_untracked() {
                    let _: Effect = Effect::new(|| {
                        panic!("intentional-sync-mount-effect-boom");
                    });
                }
                leaf
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut inner_ctx: Context = current_context();
                inner_ctx.text("sync-fault-fallback".to_string(), Style::default())
            },
        );
        host_mount.set(eb_host);
        ctx.append(root_node, eb_host);
        root_node
    });
    let _: FrameStats = app.step_frame().expect("sync fault frame");
    let texts: Vec<String> = handle.with_read(
        |tree: &SceneTree| collect_subtree_texts(tree, host_cell.get()),
        Vec::new(),
    );
    assert!(texts.iter().any(|t: &String| t == "sync-fault-fallback"));
    should_sync_fail.set(false);
    reset_key.set(2);
    let _: FrameStats = app.step_frame().expect("reset key frame");
    reset_key.set(2);
    let _: FrameStats = app.step_frame().expect("same reset key frame");
    let captured_tripper: Rc<ErrorBoundaryTripper> = handle
        .find_enclosing_error_boundary(host_cell.get())
        .expect("enclosing tripper");
    let oob_hit: bool = handle.with_read(
        |tree: &SceneTree| tree.find_enclosing_error_boundary(dead_node).is_some(),
        true,
    );
    assert!(!oob_hit);
    let stale_child: NodeId = NodeId::new(
        child_cell.get().get_index(),
        child_cell.get().get_generation().wrapping_add(7),
    );
    let stale_hit: bool = handle.with_read(
        |tree: &SceneTree| tree.find_enclosing_error_boundary(stale_child).is_some(),
        true,
    );
    assert!(!stale_hit);
    handle.with_write(
        |tree: &mut SceneTree| {
            tree.unregister_error_boundary(host_cell.get());
        },
        (),
    );
    captured_tripper.trip(FaultOrigin::UserCallback, "after-dispose".to_string());
    assert!(
        handle
            .find_enclosing_error_boundary(host_cell.get())
            .is_none()
    );
}

#[test]
fn drag_cursor_stays_anchored_to_pressed_node_and_resolves_hit_on_release() {
    reset_reactive_runtime();
    let (mut app, wid): (App, WindowId) = headless_test_app();
    let sibling_hovered: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let sibling_hovered_enter: Rc<Cell<bool>> = Rc::clone(&sibling_hovered);
    let sibling_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sibling_id_capture: Rc<Cell<NodeId>> = Rc::clone(&sibling_id_cell);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = current_context();
        let mut root_st: Style = Style::default();
        let _: &mut LayoutStyle = root_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Number(320.0))
            .set_height(Length::Number(120.0));
        let root: NodeId = ctx.view(root_st);
        let mut gutter_st: Style = Style::default();
        let _: &mut LayoutStyle = gutter_st
            .get_mut_layout()
            .set_width(Length::Number(6.0))
            .set_height(Length::Number(120.0));
        let _: &mut PaintStyle = gutter_st
            .get_mut_paint()
            .set_cursor(CursorIcon::ColResize)
            .set_stop_event_propagation(true);
        let gutter: NodeId = ctx.view(gutter_st);
        ctx.on_pointer_down(gutter, move |_: &Event| {});
        ctx.on_pointer_move(gutter, move |_: &Event| {});
        let mut pane_st: Style = Style::default();
        let _: &mut LayoutStyle = pane_st
            .get_mut_layout()
            .set_width(Length::Number(300.0))
            .set_height(Length::Number(120.0));
        let _: &mut PaintStyle = pane_st.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let pane: NodeId = ctx.view(pane_st);
        ctx.on_pointer_enter(pane, move |_: &Event| {
            sibling_hovered_enter.set(true);
        });
        sibling_id_capture.set(pane);
        ctx.append(root, gutter);
        ctx.append(root, pane);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(3.0, 40.0),
    ));
    assert_eq!(app.get_last_cursor(), CursorIcon::ColResize);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(180.0, 40.0),
    ));
    assert_eq!(app.get_last_cursor(), CursorIcon::ColResize);
    assert!(!sibling_hovered.get());
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(3.0, 40.0)));
    assert_eq!(app.get_last_cursor(), CursorIcon::ColResize);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(3.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(180.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(180.0, 40.0),
    ));
    assert_eq!(app.get_last_cursor(), CursorIcon::Pointer);
    assert_ne!(sibling_id_cell.get(), NodeId::default());
    drop(app);
}

#[test]
fn cursor_icon_round_trip_and_platform_mappings_cover_all_fourteen_variants() {
    let all: [CursorIcon; 14] = [
        CursorIcon::Default,
        CursorIcon::Pointer,
        CursorIcon::Text,
        CursorIcon::Crosshair,
        CursorIcon::Move,
        CursorIcon::NotAllowed,
        CursorIcon::EwResize,
        CursorIcon::NsResize,
        CursorIcon::ColResize,
        CursorIcon::RowResize,
        CursorIcon::EResize,
        CursorIcon::WResize,
        CursorIcon::Grab,
        CursorIcon::Grabbing,
    ];
    for cursor in all {
        let mut paint: PaintStyle = PaintStyle::default();
        let _: &mut PaintStyle = paint.set_cursor(cursor);
        let compact: CompactPaintStyle = CompactPaintStyle::from_paint(&paint, 0);
        assert_eq!(compact.cursor(), cursor);
        let _: i32 = HarmonyPlatform::cursor_to_pointer_style(cursor);
    }
    let harmony: HarmonyPlatform = HarmonyPlatform::default();
    drop(harmony);
    #[cfg(target_os = "macos")]
    {
        for cursor in all {
            let (primary, fallback): (&str, &str) = macos_cursor_selectors(cursor);
            assert!(primary.ends_with('\0'));
            assert!(fallback.ends_with('\0'));
            let code: u8 = macos_encode_cursor(cursor);
            assert_eq!(macos_decode_cursor(code), cursor);
        }
        assert_eq!(macos_decode_cursor(255), CursorIcon::Default);
        let (col_primary, col_fallback): (&str, &str) =
            macos_cursor_selectors(CursorIcon::ColResize);
        assert_eq!(col_primary, OBJC_SEL_COLUMN_RESIZE_CURSOR);
        assert_eq!(col_fallback, OBJC_SEL_RESIZE_LEFT_RIGHT_CURSOR);
        assert!(macos_drain_pending_close_windows().is_empty());
        assert!(!macos_record_pending_close_window(0));
        assert!(macos_record_pending_close_window(0x1234));
        assert!(!macos_record_pending_close_window(0x1234));
        assert_eq!(macos_drain_pending_close_windows(), vec![0x1234]);
        assert!(macos_drain_pending_close_windows().is_empty());
        unsafe {
            assert_eq!(
                macos_delegate_window_should_close(null_mut(), null_mut(), null_mut()),
                0
            );
            macos_delegate_window_will_close(null_mut(), null_mut(), null_mut());
        }
        let mac: MacOsPlatform = MacOsPlatform::default();
        drop(mac);
    }
    #[cfg(windows)]
    {
        for cursor in all {
            let rid: usize = win32_cursor_resource_id(cursor);
            assert!(rid >= WIN32_IDC_ARROW);
        }
        assert_eq!(
            win32_cursor_resource_id(CursorIcon::ColResize),
            WIN32_IDC_SIZEWE
        );
        assert_eq!(
            win32_cursor_resource_id(CursorIcon::RowResize),
            WIN32_IDC_SIZENS
        );
        let win_plat: WindowsPlatform = WindowsPlatform::default();
        drop(win_plat);
    }
    #[cfg(target_os = "linux")]
    {
        for cursor in all {
            let shape: Option<u32> = linux_x11_cursor_shape(cursor);
            if cursor == CursorIcon::Default {
                assert!(shape.is_none());
            } else {
                assert!(shape.is_some());
            }
        }
        linux_x11_set_cursor(0, 0, CursorIcon::ColResize);
        static CREATED: AtomicUsize = AtomicUsize::new(0);
        static DEFINED: AtomicUsize = AtomicUsize::new(0);
        static UNDEFINED: AtomicUsize = AtomicUsize::new(0);
        static FREED: AtomicUsize = AtomicUsize::new(0);
        static FLUSHED: AtomicUsize = AtomicUsize::new(0);
        unsafe extern "C" fn mock_create(_dpy: *mut c_void, shape: u32) -> u64 {
            let _: usize = CREATED.fetch_add(1, Ordering::AcqRel);
            u64::from(shape)
        }
        unsafe extern "C" fn mock_define(_dpy: *mut c_void, _win: u64, _cur: u64) -> i32 {
            let _: usize = DEFINED.fetch_add(1, Ordering::AcqRel);
            0
        }
        unsafe extern "C" fn mock_undef(_dpy: *mut c_void, _win: u64) -> i32 {
            let _: usize = UNDEFINED.fetch_add(1, Ordering::AcqRel);
            0
        }
        unsafe extern "C" fn mock_free(_dpy: *mut c_void, _cur: u64) -> i32 {
            let _: usize = FREED.fetch_add(1, Ordering::AcqRel);
            0
        }
        unsafe extern "C" fn mock_flush(_dpy: *mut c_void) -> i32 {
            let _: usize = FLUSHED.fetch_add(1, Ordering::AcqRel);
            0
        }
        let syms: LinuxX11Syms = LinuxX11Syms {
            create_font_cursor: mock_create as *const () as usize,
            define_cursor: mock_define as *const () as usize,
            undefine_cursor: mock_undef as *const () as usize,
            free_cursor: mock_free as *const () as usize,
            flush: mock_flush as *const () as usize,
            ..LinuxX11Syms::default()
        };
        linux_x11_set_cursor_with_syms(&syms, 1, 42, CursorIcon::ColResize);
        linux_x11_set_cursor_with_syms(&syms, 1, 42, CursorIcon::Default);
        assert_eq!(CREATED.load(Ordering::Acquire), 1);
        assert_eq!(DEFINED.load(Ordering::Acquire), 1);
        assert_eq!(FREED.load(Ordering::Acquire), 1);
        assert_eq!(UNDEFINED.load(Ordering::Acquire), 1);
        assert_eq!(FLUSHED.load(Ordering::Acquire), 2);
        let linux_plat: LinuxPlatform = LinuxPlatform::default();
        drop(linux_plat);
    }
    #[cfg(target_os = "android")]
    {
        let mut android: AndroidPlatform = AndroidPlatform::default();
        android.reset_session();
        drop(android);
    }
    #[cfg(target_os = "ios")]
    {
        let mut ios: IosPlatform = IosPlatform::default();
        ios.reset_session();
        drop(ios);
    }
}

fn build_stored_gzip_tar_with_wasm(entry_name: &str, wasm_bytes: &[u8]) -> Vec<u8> {
    let mut tar: Vec<u8> = Vec::new();
    let mut header: [u8; 512] = [0u8; 512];
    let name_bytes: &[u8] = entry_name.as_bytes();
    let copy_len: usize = name_bytes.len().min(100);
    header[..copy_len].copy_from_slice(&name_bytes[..copy_len]);
    let size_oct: String = format!("{:011o}\0", wasm_bytes.len());
    header[124..136].copy_from_slice(size_oct.as_bytes());
    tar.extend_from_slice(&header);
    tar.extend_from_slice(wasm_bytes);
    let pad: usize = (512 - (wasm_bytes.len() % 512)) % 512;
    tar.resize(tar.len() + pad + 1024, 0u8);
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in tar.iter() {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc = !crc;
    let mut gz: Vec<u8> = vec![0x1F, 0x8B, 0x08, 0x00, 0, 0, 0, 0, 0, 0xFF];
    let len16: u16 = tar.len() as u16;
    let nlen16: u16 = !len16;
    gz.push(0x01);
    gz.extend_from_slice(&len16.to_le_bytes());
    gz.extend_from_slice(&nlen16.to_le_bytes());
    gz.extend_from_slice(&tar);
    gz.extend_from_slice(&crc.to_le_bytes());
    gz.extend_from_slice(&(tar.len() as u32).to_le_bytes());
    gz
}

fn poll_controller_until<Pred>(
    ctrl: &mut ReleaseUpdateController,
    mgr: Option<&WasmDynamicManager>,
    pred: Pred,
) -> ReleaseUpdateSnapshot
where
    Pred: Fn(&ReleaseUpdateSnapshot) -> bool,
{
    for _ in 0..400 {
        let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(mgr, RELEASE_HOT_UPDATE_SLOT);
        let snap: ReleaseUpdateSnapshot = ctrl.snapshot();
        if pred(&snap) {
            return snap;
        }
        thread::sleep(Duration::from_millis(10));
    }
    ctrl.snapshot()
}

#[test]
fn error_boundary_isolates_reused_callbacks_scope_dispose_lifecycle_memo_and_report_fault() {
    reset_reactive_runtime();
    assert_eq!(
        ErrorBoundary::is_panic_unwind_supported(),
        cfg!(panic = "unwind")
    );
    let (mut app, wid): (App, WindowId) = headless_test_app();
    let faults_move: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let faults_move_cb: Rc<Cell<u32>> = Rc::clone(&faults_move);
    let faults_canvas: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let faults_canvas_cb: Rc<Cell<u32>> = Rc::clone(&faults_canvas);
    let faults_memo: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let faults_memo_cb: Rc<Cell<u32>> = Rc::clone(&faults_memo);
    let trigger_memo: Signal<bool> = Signal::new(false);
    let dispose_flag: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let dispose_flag_cb: Rc<Cell<bool>> = Rc::clone(&dispose_flag);
    let cleanup_second_ran: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let cleanup_second_cb: Rc<Cell<bool>> = Rc::clone(&cleanup_second_ran);
    let unmount_host_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let unmount_host_set: Rc<Cell<NodeId>> = Rc::clone(&unmount_host_cell);
    let unmount_child_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let unmount_child_set: Rc<Cell<NodeId>> = Rc::clone(&unmount_child_cell);
    let memo_cell: Rc<Cell<Option<Memo<i32>>>> = Rc::new(Cell::new(None));
    let memo_set: Rc<Cell<Option<Memo<i32>>>> = Rc::clone(&memo_cell);
    struct PanicLifecycle {
        destroyed: Rc<Cell<bool>>,
    }
    impl Lifecycle for PanicLifecycle {
        fn on_unmount(&self, _node: NodeId) {
            panic_any("simulated unmount panic");
        }
        fn on_destroy(&self) {
            self.destroyed.set(true);
            panic_any("simulated destroy panic");
        }
    }
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(640.0))
                .height(Length::Number(400.0)),
        );
        let cfg_move: SceneErrorBoundaryConfig = SceneErrorBoundaryConfig::named("move-iso")
            .with_on_error(Rc::new(
                move |_: &FaultRecord, _: ErrorBoundaryTelemetry| {
                    faults_move_cb.set(faults_move_cb.get().saturating_add(1));
                },
            ));
        let move_host: NodeId = ctx.mount_error_boundary(
            cfg_move,
            move || {
                let mut inner_ctx: Context = current_context();
                let mut box_style: Style = Style::default();
                let _: &mut LayoutStyle = box_style
                    .get_mut_layout()
                    .set_width(Length::Number(120.0))
                    .set_height(Length::Number(60.0));
                let target: NodeId = inner_ctx.view(box_style);
                inner_ctx.on_pointer_move(target, |_: &Event| {
                    panic_any("simulated pointer move panic");
                });
                target
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                current_context().text("move-fallback".to_string(), Style::default())
            },
        );
        ctx.append(root, move_host);
        let cfg_canvas: SceneErrorBoundaryConfig = SceneErrorBoundaryConfig::named("canvas-report")
            .with_on_error(Rc::new(
                move |_: &FaultRecord, _: ErrorBoundaryTelemetry| {
                    faults_canvas_cb.set(faults_canvas_cb.get().saturating_add(1));
                },
            ));
        let canvas_host: NodeId = ctx.mount_error_boundary(
            cfg_canvas,
            move || {
                let mut inner_ctx: Context = current_context();
                let mut c_style: Style = Style::default();
                let _: &mut LayoutStyle = c_style
                    .get_mut_layout()
                    .set_width(Length::Number(120.0))
                    .set_height(Length::Number(60.0));
                inner_ctx.canvas(c_style, |_: Rect, _: &mut DisplayList| {
                    let _: bool = ErrorBoundary::report_active_fault(
                        FaultOrigin::RenderHook,
                        "deferred canvas fault report".to_string(),
                    );
                })
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                current_context().text("canvas-report-fallback".to_string(), Style::default())
            },
        );
        ctx.append(root, canvas_host);
        let cfg_memo: SceneErrorBoundaryConfig = SceneErrorBoundaryConfig::named("memo-iso")
            .with_on_error(Rc::new(
                move |_: &FaultRecord, _: ErrorBoundaryTelemetry| {
                    faults_memo_cb.set(faults_memo_cb.get().saturating_add(1));
                },
            ));
        let memo_set_inner: Rc<Cell<Option<Memo<i32>>>> = Rc::clone(&memo_set);
        let memo_host: NodeId = ctx.mount_error_boundary(
            cfg_memo,
            move || {
                let mut inner_ctx: Context = current_context();
                let derived: Memo<i32> = Memo::new(move || {
                    if trigger_memo.get() {
                        panic_any("simulated memo panic");
                    }
                    7
                });
                memo_set_inner.set(Some(derived));
                inner_ctx.text(format!("memo={}", derived.get()), Style::default())
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                current_context().text("memo-fallback".to_string(), Style::default())
            },
        );
        ctx.append(root, memo_host);
        let lifecycle_parent: NodeId = ctx.view(Style::default());
        let lifecycle_child: NodeId = ctx.view(Style::default());
        let hook: Rc<dyn Lifecycle> = Rc::new(PanicLifecycle {
            destroyed: Rc::clone(&dispose_flag_cb),
        });
        ctx.get_scene().mutate(move |tree: &mut SceneTree| {
            tree.attach_lifecycle(lifecycle_child, hook);
        });
        ctx.append(lifecycle_parent, lifecycle_child);
        ctx.append(root, lifecycle_parent);
        unmount_host_set.set(lifecycle_parent);
        unmount_child_set.set(lifecycle_child);
        let (scope, _): (Scope, ()) = Scope::run(|_: Scope| {
            on_cleanup(|| {
                panic_any("simulated first cleanup panic");
            });
            on_cleanup(move || {
                cleanup_second_cb.set(true);
            });
        });
        scope.dispose();
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(cleanup_second_ran.get());
    assert!(faults_canvas.get() >= 1);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(20.0, 20.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(faults_move.get() >= 1);
    let _: bool = trigger_memo.set(true);
    if let Some(derived) = memo_cell.get() {
        let _: i32 = derived.get();
    }
    let _: FrameStats = app.step_frame().unwrap();
    assert!(faults_memo.get() >= 1);
    let host_to_clear: NodeId = unmount_host_cell.get();
    let child_to_clear: NodeId = unmount_child_cell.get();
    app.get_scene()
        .remove_and_dispose_child(host_to_clear, child_to_clear);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(dispose_flag.get());
    assert!(!ErrorBoundary::report_active_fault(
        FaultOrigin::UserCallback,
        "no-op outside boundary".to_string(),
    ));
}

#[test]
fn capabilities_progress_notification_and_installer_validation() {
    let ok_active: bool = SystemCapabilities::notify_progress(
        "dl-test",
        "Updating \"App\"",
        "Step 1 <ok> & done",
        Some(42),
        true,
        None,
    );
    assert!(ok_active);
    let rec: ProgressNotificationRecord =
        SystemCapabilities::last_progress_notification().expect("notification recorded");
    assert_eq!(rec.0, "dl-test");
    assert_eq!(rec.3, Some(42));
    assert!(rec.4);
    assert!(SystemCapabilities::notify_progress(
        "dl-test",
        "Clamped",
        "Body",
        Some(180),
        false,
        None
    ));
    assert_eq!(
        SystemCapabilities::last_progress_notification()
            .and_then(|r: ProgressNotificationRecord| r.3),
        Some(100)
    );
    assert!(SystemCapabilities::notify_progress(
        "dl-test",
        "Indeterminate",
        "Body",
        None,
        true,
        None
    ));
    assert!(SystemCapabilities::cancel_progress_notification("dl-test"));
    assert!(SystemCapabilities::last_progress_notification().is_none());
    assert!(!SystemCapabilities::install_local_package(""));
    assert!(!SystemCapabilities::install_local_package("bad\npath.dmg"));
    assert!(!SystemCapabilities::install_local_package(
        "/tmp/not-an-installer.txt"
    ));
    assert!(!SystemCapabilities::install_local_package(
        "/tmp/euv-does-not-exist-999999.dmg"
    ));
    let tmp_apk: PathBuf = env::temp_dir().join("euv-cap-test-pkg.apk");
    let _: io::Result<()> = fs::write(&tmp_apk, b"fake-apk");
    let tmp_str: String = tmp_apk.to_string_lossy().into_owned();
    assert!(SystemCapabilities::install_local_package(&tmp_str));
    assert_eq!(
        SystemCapabilities::last_install_package_path().as_deref(),
        Some(tmp_str.as_str())
    );
    let _: io::Result<()> = fs::remove_file(&tmp_apk);
}

#[test]
fn release_updater_covers_parsing_selection_verification_lifecycle_and_local_curl() {
    reset_reactive_runtime();
    assert!(ReleaseInfo::is_newer("0.73.24", "v0.73.25"));
    assert!(!ReleaseInfo::is_newer("0.73.25", "0.73.25"));
    assert!(!ReleaseInfo::is_newer("0.73.26", "0.73.25"));
    assert!(!ReleaseInfo::is_newer("bad", "1.0.0"));
    assert!(!ReleaseInfo::is_newer("1.0.0.1", "2.0.0"));
    assert_eq!(ReleaseInfo::version_code("v1.2.3-rc1"), 1_002_003);
    assert_eq!(ReleaseInfo::version_code("invalid"), 1);
    assert_eq!(ReleaseInfo::format_bytes(512), "512 B");
    assert_eq!(ReleaseInfo::format_bytes(2048), "2.0 KB");
    assert_eq!(ReleaseInfo::format_bytes(2_097_152), "2.00 MB");
    let cur_target: ReleaseTarget = ReleaseTarget::current();
    assert!(!cur_target.label().is_empty());
    let sim_target: ReleaseTarget =
        ReleaseTarget::new(PlatformKind::Ios, "aarch64".to_string(), true);
    assert!(sim_target.label().contains("sim"));
    assert!(ReleaseInfo::from_github_json("{not-json").is_err());
    assert!(ReleaseInfo::from_github_json(r#"{"name":"no tag"}"#).is_err());
    let raw_json: String = json!({
        "tag_name": "v0.74.0",
        "name": "",
        "body": "Notes",
        "html_url": "https://github.com/euv-dev/euv/releases/tag/v0.74.0",
        "published_at": "2026-12-18T00:00:00Z",
        "prerelease": false,
        "assets": [
            {"name": "EuvShowcase-0.74.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/mac-arm64.dmg", "size": 100, "content_type": "application/octet-stream"},
            {"name": "EuvShowcase-0.74.0-macos-x86_64.dmg", "browser_download_url": "https://example.invalid/mac-x64.dmg", "size": 100, "content_type": "application/octet-stream"},
            {"name": "EuvShowcase-0.74.0-windows-x86_64-setup.exe", "browser_download_url": "https://example.invalid/win-x64.exe", "size": 100, "content_type": "application/octet-stream"},
            {"name": "EuvShowcase-0.74.0-windows-aarch64-setup.exe", "browser_download_url": "https://example.invalid/win-arm64.exe", "size": 100, "content_type": "application/octet-stream"},
            {"name": "euv-showcase-0.74.0-linux-amd64.deb", "browser_download_url": "https://example.invalid/lin-amd64.deb", "size": 100, "content_type": "application/octet-stream"},
            {"name": "euv-showcase-0.74.0-linux-arm64.deb", "browser_download_url": "https://example.invalid/lin-arm64.deb", "size": 100, "content_type": "application/octet-stream"},
            {"name": "EuvShowcase-0.74.0-android-arm64.apk", "browser_download_url": "https://example.invalid/and-arm64.apk", "size": 100, "content_type": "application/octet-stream"},
            {"name": "EuvShowcase-0.74.0-android-armeabi-v7a.apk", "browser_download_url": "https://example.invalid/and-armv7.apk", "size": 100, "content_type": "application/octet-stream"},
            {"name": "EuvShowcase-0.74.0-android-x86_64.apk", "browser_download_url": "https://example.invalid/and-x64.apk", "size": 100, "content_type": "application/octet-stream"},
            {"name": "EuvShowcase-0.74.0-ios-sim.tar.gz", "browser_download_url": "https://example.invalid/ios-sim.tar.gz", "size": 100, "content_type": "application/gzip"},
            {"name": "EuvShowcase-0.74.0-ios-sim-x86_64.tar.gz", "browser_download_url": "https://example.invalid/ios-sim-x64.tar.gz", "size": 100, "content_type": "application/gzip"},
            {"name": "EuvShowcase-0.74.0-ios-arm64.tar.gz", "browser_download_url": "https://example.invalid/ios-arm64.tar.gz", "size": 100, "content_type": "application/gzip"},
            {"name": "euv-0.74.0-web-wasm.tar.gz", "browser_download_url": "https://example.invalid/web-wasm.tar.gz", "size": 100, "content_type": "application/gzip"},
            {"name": "euv-0.74.0-dynamic.wasm", "browser_download_url": "https://example.invalid/dynamic.wasm", "size": 64, "content_type": "application/wasm"},
            {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.invalid/SHA256SUMS.txt", "size": 64, "content_type": "text/plain"},
            {"name": "", "browser_download_url": "https://example.invalid/empty", "size": 0},
            {"name": "bad-scheme.dmg", "browser_download_url": "javascript:alert(1)", "size": 10}
        ]
    })
    .to_string();
    let info: ReleaseInfo = ReleaseInfo::from_github_json(&raw_json).expect("valid release JSON");
    assert_eq!(info.get_version(), "0.74.0");
    assert_eq!(info.get_title(), "v0.74.0");
    assert_eq!(info.get_assets().len(), 15);
    let cases: [(PlatformKind, &str, bool, Option<&str>); 16] = [
        (
            PlatformKind::MacOs,
            "aarch64",
            false,
            Some("EuvShowcase-0.74.0-macos-arm64.dmg"),
        ),
        (
            PlatformKind::MacOs,
            "x86_64",
            false,
            Some("EuvShowcase-0.74.0-macos-x86_64.dmg"),
        ),
        (
            PlatformKind::Windows,
            "x86_64",
            false,
            Some("EuvShowcase-0.74.0-windows-x86_64-setup.exe"),
        ),
        (
            PlatformKind::Windows,
            "aarch64",
            false,
            Some("EuvShowcase-0.74.0-windows-aarch64-setup.exe"),
        ),
        (
            PlatformKind::Linux,
            "x86_64",
            false,
            Some("euv-showcase-0.74.0-linux-amd64.deb"),
        ),
        (
            PlatformKind::Linux,
            "aarch64",
            false,
            Some("euv-showcase-0.74.0-linux-arm64.deb"),
        ),
        (PlatformKind::Linux, "riscv64", false, None),
        (
            PlatformKind::Android,
            "aarch64",
            false,
            Some("EuvShowcase-0.74.0-android-arm64.apk"),
        ),
        (
            PlatformKind::Android,
            "arm",
            false,
            Some("EuvShowcase-0.74.0-android-armeabi-v7a.apk"),
        ),
        (
            PlatformKind::Android,
            "x86_64",
            false,
            Some("EuvShowcase-0.74.0-android-x86_64.apk"),
        ),
        (PlatformKind::Android, "riscv64", false, None),
        (
            PlatformKind::Ios,
            "aarch64",
            true,
            Some("EuvShowcase-0.74.0-ios-sim.tar.gz"),
        ),
        (
            PlatformKind::Ios,
            "x86_64",
            true,
            Some("EuvShowcase-0.74.0-ios-sim-x86_64.tar.gz"),
        ),
        (
            PlatformKind::Ios,
            "aarch64",
            false,
            Some("EuvShowcase-0.74.0-ios-arm64.tar.gz"),
        ),
        (
            PlatformKind::Web,
            "wasm32",
            false,
            Some("euv-0.74.0-web-wasm.tar.gz"),
        ),
        (PlatformKind::HarmonyOs, "aarch64", false, None),
    ];
    for (plat, arch, is_sim, expected) in cases {
        let sel: ReleaseAssetSelection =
            info.select_assets(&ReleaseTarget::new(plat, arch.to_string(), is_sim));
        assert_eq!(
            sel.installer()
                .map(|a: &ReleaseAsset| a.get_name().as_str()),
            expected
        );
        assert_eq!(
            sel.wasm().map(|a: &ReleaseAsset| a.get_name().as_str()),
            Some("euv-0.74.0-dynamic.wasm")
        );
        assert!(sel.checksums().is_some());
    }
    let sums: BTreeMap<String, String> = ReleaseInfo::parse_sha256sums(
        "# comment\n\nABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789  *file.dmg\nshort bad.dmg\nonlyone\n",
    );
    assert_eq!(sums.len(), 1);
    assert_eq!(
        sums.get("file.dmg").map(String::as_str),
        Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789")
    );
    let mut empty_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    assert_eq!(empty_snap.progress_fraction(), 0.0);
    assert_eq!(empty_snap.progress_percent(), None);
    assert!(!empty_snap.is_busy());
    empty_snap.set_phase(ReleaseUpdatePhase::Verifying);
    assert_eq!(empty_snap.progress_fraction(), 1.0);
    assert!(empty_snap.is_busy());
    let widget_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("euv v0.74.0", 74_000, 0x2563EB);
    let tar_gz_wasm: Vec<u8> = build_stored_gzip_tar_with_wasm("app.wasm", &widget_wasm);
    let dmg_bytes: Vec<u8> = b"fake-dmg-payload".to_vec();
    let wasm_sha: String = DynamicCrypto::sha256_hex(&widget_wasm);
    let dmg_sha: String = DynamicCrypto::sha256_hex(&dmg_bytes);
    let sums_good: Vec<u8> = format!(
        "{wasm_sha}  euv-0.74.0-dynamic.wasm\n{dmg_sha}  EuvShowcase-0.74.0-macos-arm64.dmg\n"
    )
    .into_bytes();
    let sums_bad: Vec<u8> = format!("{}  euv-0.74.0-dynamic.wasm\n", "0".repeat(64)).into_bytes();
    let mode_flag: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let mode_cb: Arc<AtomicU8> = Arc::clone(&mode_flag);
    let json_bytes: Vec<u8> = raw_json.into_bytes();
    let tar_json_bytes: Vec<u8> = json!({
        "tag_name": "v0.74.0",
        "assets": [
            {"name": "euv-0.74.0-web-wasm.tar.gz", "browser_download_url": "https://example.invalid/web-wasm.tar.gz", "size": tar_gz_wasm.len()}
        ]
    })
    .to_string()
    .into_bytes();
    let wasm_cb: Vec<u8> = widget_wasm.clone();
    let tar_cb: Vec<u8> = tar_gz_wasm;
    let dmg_cb: Vec<u8> = dmg_bytes;
    let sums_good_cb: Vec<u8> = sums_good;
    let sums_bad_cb: Vec<u8> = sums_bad;
    ReleaseUpdateController::register_http_handler(Some(Arc::new(
        move |url: &str, dest: Option<&Path>, on_prog: &dyn Fn(u64, u64), cancel: &AtomicBool| {
            let mode: u8 = mode_cb.load(Ordering::Acquire);
            if mode == 1 {
                return Err("network down".to_string());
            }
            if mode == 2 && url.ends_with("/releases?per_page=20") {
                return Ok(b"{broken".to_vec());
            }
            if mode == 3 && dest.is_some() {
                for _ in 0..200 {
                    if cancel.load(Ordering::Acquire) {
                        return Err("download cancelled".to_string());
                    }
                    on_prog(10, 100);
                    thread::sleep(Duration::from_millis(5));
                }
                return Err("download cancelled".to_string());
            }
            let data: &[u8] = if url.ends_with("/releases?per_page=20") {
                if mode == 5 {
                    &tar_json_bytes
                } else {
                    &json_bytes
                }
            } else if url.ends_with("dynamic.wasm") {
                &wasm_cb
            } else if url.ends_with("web-wasm.tar.gz") {
                &tar_cb
            } else if url.ends_with("mac-arm64.dmg") {
                &dmg_cb
            } else if url.ends_with("SHA256SUMS.txt") {
                if mode == 4 {
                    &sums_bad_cb
                } else {
                    &sums_good_cb
                }
            } else {
                return Err(format!("unexpected url {url}"));
            };
            if let Some(path) = dest {
                if let Some(parent) = path.parent() {
                    let _: io::Result<()> = fs::create_dir_all(parent);
                }
                on_prog(data.len() as u64 / 2, data.len() as u64);
                fs::write(path, data).map_err(|e: io::Error| e.to_string())?;
                on_prog(data.len() as u64, data.len() as u64);
                Ok(Vec::new())
            } else {
                Ok(data.to_vec())
            }
        },
    )));
    let stage_dir: PathBuf = env::temp_dir().join("euv-updater-test-stage");
    let _: io::Result<()> = fs::remove_dir_all(&stage_dir);
    let mut bad_ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("../invalid/repo".to_string(), "0.73.25".to_string());
    assert!(!bad_ctrl.start_check());
    assert_eq!(bad_ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Failed);
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let mgr: WasmDynamicManager = WasmDynamicManager::new(
        hub,
        Rc::new(RegistryWasmFetcher::default()),
        WasmSandboxConfig::default(),
    );
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.73.25".to_string());
    ctrl.set_api_base_url("https://example.invalid/".to_string());
    ctrl.set_download_dir(stage_dir.clone());
    ctrl.set_target(ReleaseTarget::new(
        PlatformKind::MacOs,
        "aarch64".to_string(),
        false,
    ));
    assert!(!ctrl.cancel());
    assert!(!ctrl.install_ready_package());
    assert!(!ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    mode_flag.store(1, Ordering::Release);
    assert!(ctrl.start_check());
    let s_err: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_err.get_phase(), ReleaseUpdatePhase::Failed);
    mode_flag.store(2, Ordering::Release);
    assert!(ctrl.start_check());
    let s_bad_json: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_bad_json.get_phase(), ReleaseUpdatePhase::Failed);
    mode_flag.store(0, Ordering::Release);
    assert!(ctrl.start_check());
    let s_avail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_avail.get_phase(), ReleaseUpdatePhase::Available);
    assert!(s_avail.has_update());
    mode_flag.store(4, Ordering::Release);
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    assert!(!ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let s_sha_fail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_sha_fail.get_phase(), ReleaseUpdatePhase::Failed);
    assert!(s_sha_fail.get_error().contains("SHA-256"));
    mode_flag.store(0, Ordering::Release);
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let s_wasm_ok: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_wasm_ok.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert!(s_wasm_ok.get_sha256_verified());
    assert_eq!(
        s_wasm_ok.active_kind(),
        Some(ReleaseUpdateKind::WasmDynamic)
    );
    assert!(s_wasm_ok.get_wasm_version() >= 74_000);
    assert!(!s_wasm_ok.has_update());
    assert_eq!(
        ReleaseInfo::format_version_code(s_wasm_ok.get_wasm_version()),
        "0.74.0"
    );
    ctrl.clear_wasm_update();
    assert_eq!(ctrl.snapshot().get_wasm_version(), 0);
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Available);
    assert!(ctrl.snapshot().has_update());
    ctrl.set_auto_install(false);
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let s_ready: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_ready.get_phase(), ReleaseUpdatePhase::ReadyToInstall);
    assert!(ctrl.install_ready_package());
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Installing);
    ctrl.set_auto_install(true);
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let s_inst: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_inst.get_phase(), ReleaseUpdatePhase::Installing);
    mode_flag.store(3, Ordering::Release);
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    assert!(ctrl.cancel());
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Available);
    mode_flag.store(5, Ordering::Release);
    assert!(ctrl.start_check());
    let s_tar_avail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_tar_avail.get_phase(), ReleaseUpdatePhase::Available);
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let s_tar_ok: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_tar_ok.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    let mut utd_ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.74.0".to_string());
    utd_ctrl.set_api_base_url("https://example.invalid".to_string());
    mode_flag.store(0, Ordering::Release);
    assert!(utd_ctrl.start_check());
    let s_utd: ReleaseUpdateSnapshot =
        poll_controller_until(&mut utd_ctrl, None, |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(s_utd.get_phase(), ReleaseUpdatePhase::UpToDate);
    assert!(!s_utd.has_update());
    assert_updater_cache_reuse_and_semver_rules();
    assert_updater_published_artifact_rules();
    assert_updater_wasm_live_mount_persistence_and_abi_rejection();
    assert_updater_round2_authoritative_progress_and_stale_part_cleanup();
    ReleaseUpdateController::register_http_handler(None);
    if let Ok(listener) = TcpListener::bind("127.0.0.1:0")
        && let Ok(addr) = listener.local_addr()
    {
        let body: String = json!([{
            "tag_name": "v0.99.0",
            "draft": false,
            "prerelease": false,
            "assets": [{
                "name": "euv-0.99.0-dynamic.wasm",
                "browser_download_url": "https://example.invalid/euv-0.99.0-dynamic.wasm",
                "size": 64
            }]
        }])
        .to_string();
        let resp: String = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let srv: thread::JoinHandle<()> = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut req_buf: [u8; 512] = [0u8; 512];
                let _: io::Result<usize> = stream.read(&mut req_buf);
                let _: io::Result<()> = stream.write_all(resp.as_bytes());
            }
        });
        let mut live_ctrl: ReleaseUpdateController =
            ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.73.25".to_string());
        live_ctrl.set_api_base_url(format!("http://{addr}"));
        live_ctrl.set_download_dir(stage_dir.clone());
        assert!(live_ctrl.start_check());
        let s_live: ReleaseUpdateSnapshot =
            poll_controller_until(&mut live_ctrl, None, |s: &ReleaseUpdateSnapshot| {
                !s.is_busy()
            });
        let _: thread::Result<()> = srv.join();
        assert_eq!(s_live.get_phase(), ReleaseUpdatePhase::Available);
        assert_eq!(s_live.get_latest_version(), "0.99.0");
        assert!(s_live.has_update());
    }
    let _: io::Result<()> = fs::remove_dir_all(&stage_dir);
}

#[test]
fn scene_tree_error_boundary_snapshots_returns_sorted_active_entries_excluding_disposed() {
    reset_reactive_runtime();
    let (mut app, _wid): (App, WindowId) = headless_test_app();
    let healthy_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let healthy_mount: Rc<Cell<NodeId>> = Rc::clone(&healthy_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0)),
        );
        let healthy_cfg: SceneErrorBoundaryConfig = SceneErrorBoundaryConfig::named("eb-one");
        let healthy_id: NodeId = ctx.mount_error_boundary(
            healthy_cfg,
            || -> NodeId {
                let mut inner: Context = current_context();
                inner.text("ok".to_string(), Style::default())
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut inner: Context = current_context();
                inner.text("fb".to_string(), Style::default())
            },
        );
        let tripped_cfg: SceneErrorBoundaryConfig =
            SceneErrorBoundaryConfig::named("eb-two").with_max_consecutive_faults(1);
        let tripped_id: NodeId = ctx.mount_error_boundary(
            tripped_cfg,
            || -> NodeId {
                panic!("trip-snapshot");
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut inner: Context = current_context();
                inner.text("fb2".to_string(), Style::default())
            },
        );
        healthy_mount.set(healthy_id);
        ctx.append(root, healthy_id);
        ctx.append(root, tripped_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let snaps: Vec<(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)> = app
        .get_scene()
        .with_read(SceneTree::error_boundary_snapshots, Vec::new());
    assert_eq!(snaps.len(), 2);
    assert!(snaps[0].0.get_index() < snaps[1].0.get_index());
    assert_eq!(snaps[0].1, "eb-one");
    assert_eq!(snaps[0].2.get_state(), ErrorBoundaryState::Healthy);
    assert_eq!(snaps[1].1, "eb-two");
    assert_eq!(snaps[1].2.get_state(), ErrorBoundaryState::Tripped);
    assert!(snaps[1].3.is_some());
    let dispose_id: NodeId = healthy_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.dispose_subtree(dispose_id);
        },
        (),
    );
    let after: Vec<(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)> = app
        .get_scene()
        .with_read(SceneTree::error_boundary_snapshots, Vec::new());
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].1, "eb-two");
}

#[test]
fn weak_scene_handle_forwards_while_alive_and_noops_after_drop() {
    let empty_weak: WeakSceneHandle = WeakSceneHandle::default();
    assert!(empty_weak.upgrade().is_none());
    let scene: SceneHandle = SceneHandle::new_tree();
    assert_eq!(scene.strong_count(), 1);
    let weak: WeakSceneHandle = scene.downgrade();
    assert_eq!(scene.strong_count(), 1);
    let weak_clone: WeakSceneHandle = weak.clone();
    assert!(weak_clone.upgrade().is_some());
    assert_eq!(scene.strong_count(), 1);
    let root: NodeId = weak.with_read(SceneTree::get_root, NodeId::default());
    let child: NodeId = weak.with_write(
        |tree: &mut SceneTree| {
            let created: NodeId = tree.create_node(NodeKind::View, Style::default());
            tree.append_child(root, created);
            created
        },
        NodeId::default(),
    );
    assert_ne!(child, NodeId::default());
    weak.mutate(move |tree: &mut SceneTree| {
        if let Some(node) = tree.get_node_mut(child) {
            node.set_kind(NodeKind::Text("live".to_string()));
        }
    });
    weak.mark_dirty(child, DIRTY_PAINT);
    assert!(weak.node_screen_bounds(child).is_some());
    assert_eq!(weak.with_read(SceneTree::live_node_count, 0), 2);
    weak.remove_and_dispose_child(root, child);
    assert_eq!(weak.with_read(SceneTree::live_node_count, 0), 1);
    drop(scene);
    assert!(weak.upgrade().is_none());
    assert_eq!(weak.with_read(SceneTree::live_node_count, 77), 77);
    assert_eq!(weak.with_write(|_: &mut SceneTree| 11, 88), 88);
    let mutate_ran: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let mutate_flag: Rc<Cell<bool>> = Rc::clone(&mutate_ran);
    weak.mutate(move |_: &mut SceneTree| {
        mutate_flag.set(true);
    });
    assert!(!mutate_ran.get());
    weak.mark_dirty(root, DIRTY_PAINT);
    assert!(weak.node_screen_bounds(root).is_none());
    weak.remove_and_dispose_child(root, child);
}

#[test]
fn app_drop_clears_scene_cycles_observers_timers_and_deferred_writes() {
    struct DropCounter {
        count: Rc<Cell<u32>>,
    }
    impl Drop for DropCounter {
        fn drop(&mut self) {
            let Self { count } = self;
            count.set(count.get().saturating_add(1));
        }
    }
    struct DropLifecycle {
        unmounts: Rc<Cell<u32>>,
        destroys: Rc<Cell<u32>>,
        sentinel: DropCounter,
    }
    impl Lifecycle for DropLifecycle {
        fn on_unmount(&self, _node: NodeId) {
            let Self {
                unmounts, sentinel, ..
            } = self;
            let _: u32 = sentinel.count.get();
            unmounts.set(unmounts.get().saturating_add(1));
            panic_any("drop-unmount-panic");
        }
        fn on_destroy(&self) {
            let Self { destroys, .. } = self;
            destroys.set(destroys.get().saturating_add(1));
            panic_any("drop-destroy-panic");
        }
    }
    reset_reactive_runtime();
    let (mut app, _wid): (App, WindowId) = headless_test_app();
    let probe: SceneHandle = app.get_scene().clone();
    let weak: WeakSceneHandle = probe.downgrade();
    let tree_root: NodeId = probe.with_read(SceneTree::get_root, NodeId::default());
    let dropped: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let unmounts: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let destroys: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let mount_cleanup_ran: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let node_scope_cleanup_ran: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let child_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let detached_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dropped_mount: Rc<Cell<u32>> = Rc::clone(&dropped);
    let mount_cleanup_flag: Rc<Cell<bool>> = Rc::clone(&mount_cleanup_ran);
    let child_set: Rc<Cell<NodeId>> = Rc::clone(&child_cell);
    let detached_set: Rc<Cell<NodeId>> = Rc::clone(&detached_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let container: NodeId = ctx.view(Style::default());
        let child: NodeId = ctx.view(Style::default());
        let detached: NodeId = ctx.view(Style::default());
        ctx.append(container, child);
        let child_scene: SceneHandle = ctx.get_scene().clone();
        let child_ctx: Context = ctx.clone();
        let child_drop: DropCounter = DropCounter {
            count: Rc::clone(&dropped_mount),
        };
        ctx.on_scroll(child, move |_: &Event| {
            let _: usize = child_scene.strong_count();
            let _: usize = child_ctx.get_scene().strong_count();
            let _: u32 = child_drop.count.get();
        });
        let detached_scene: SceneHandle = ctx.get_scene().clone();
        let detached_drop: DropCounter = DropCounter {
            count: Rc::clone(&dropped_mount),
        };
        ctx.on_scroll(detached, move |_: &Event| {
            let _: usize = detached_scene.strong_count();
            let _: u32 = detached_drop.count.get();
        });
        let root_scene: SceneHandle = ctx.get_scene().clone();
        let root_drop: DropCounter = DropCounter {
            count: Rc::clone(&dropped_mount),
        };
        ctx.on_scroll(tree_root, move |_: &Event| {
            let _: usize = root_scene.strong_count();
            let _: u32 = root_drop.count.get();
        });
        let cleanup_scene: SceneHandle = ctx.get_scene().clone();
        let cleanup_drop: DropCounter = DropCounter {
            count: Rc::clone(&dropped_mount),
        };
        on_cleanup(move || {
            mount_cleanup_flag.set(true);
            let _: usize = cleanup_scene.strong_count();
            let _: u32 = cleanup_drop.count.get();
        });
        let timer_ctx: Context = ctx.clone();
        let timer_drop: DropCounter = DropCounter {
            count: Rc::clone(&dropped_mount),
        };
        let _: u64 = ctx.schedule_timeout(60_000, move || {
            let _: usize = timer_ctx.get_scene().strong_count();
            let _: u32 = timer_drop.count.get();
        });
        let eb_host: NodeId = ctx.mount_error_boundary(
            SceneErrorBoundaryConfig::named("drop-eb"),
            || -> NodeId {
                let mut inner_ctx: Context = current_context();
                inner_ctx.text("ok".to_string(), Style::default())
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut inner_ctx: Context = current_context();
                inner_ctx.text("fb".to_string(), Style::default())
            },
        );
        ctx.append(container, eb_host);
        child_set.set(child);
        detached_set.set(detached);
        container
    });
    let child_id: NodeId = child_cell.get();
    let detached_id: NodeId = detached_cell.get();
    let node_scope_flag: Rc<Cell<bool>> = Rc::clone(&node_scope_cleanup_ran);
    let node_scope_scene: SceneHandle = probe.clone();
    let node_scope_drop: DropCounter = DropCounter {
        count: Rc::clone(&dropped),
    };
    let (node_scope, ()): (Scope, ()) = Scope::run(|_: Scope| {
        on_cleanup(move || {
            node_scope_flag.set(true);
            let _: usize = node_scope_scene.strong_count();
            let _: u32 = node_scope_drop.count.get();
        });
    });
    let direct_disposed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let eb_scene: SceneHandle = probe.clone();
    let eb_drop: DropCounter = DropCounter {
        count: Rc::clone(&dropped),
    };
    let direct_tripper: Rc<ErrorBoundaryTripper> = Rc::new(ErrorBoundaryTripper::new(
        Rc::clone(&direct_disposed),
        Rc::new(RefCell::new(ErrorBoundary::default())),
        Rc::new(move |_: FaultOrigin, _: String| {
            let _: usize = eb_scene.strong_count();
            let _: u32 = eb_drop.count.get();
        }),
    ));
    probe.register_error_boundary(detached_id, direct_tripper);
    let observer: Rc<dyn Lifecycle> = Rc::new(DropLifecycle {
        unmounts: Rc::clone(&unmounts),
        destroys: Rc::clone(&destroys),
        sentinel: DropCounter {
            count: Rc::clone(&dropped),
        },
    });
    let pending_scene: SceneHandle = probe.clone();
    let pending_drop: DropCounter = DropCounter {
        count: Rc::clone(&dropped),
    };
    let pending_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let _: usize = pending_scene.strong_count();
        let _: u32 = pending_drop.count.get();
    }));
    probe.with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(child_id, node_scope);
            tree.attach_lifecycle(child_id, observer);
            tree.set_active_webview_node(Some(child_id));
            tree.pending_interaction_events
                .push((pending_handler, Event::new(child_id, EventKind::Blur)));
        },
        (),
    );
    let deferred_scene: SceneHandle = probe.clone();
    let deferred_drop: DropCounter = DropCounter {
        count: Rc::clone(&dropped),
    };
    if let Ok(mut queue) = probe.inner.deferred_writes.try_borrow_mut() {
        queue.push(Box::new(move |_: &mut SceneTree| {
            let _: usize = deferred_scene.strong_count();
            let _: u32 = deferred_drop.count.get();
        }));
        probe.inner.has_deferred.set(true);
    }
    assert!(probe.strong_count() > 3);
    assert!(probe.has_error_boundaries());
    assert!(probe.has_deferred_writes());
    drop(app);
    assert_eq!(probe.strong_count(), 1);
    assert_eq!(dropped.get(), 10);
    assert_eq!(unmounts.get(), 1);
    assert_eq!(destroys.get(), 1);
    assert!(mount_cleanup_ran.get());
    assert!(node_scope_cleanup_ran.get());
    assert!(direct_disposed.get());
    assert!(!probe.has_error_boundaries());
    assert!(!probe.has_deferred_writes());
    assert_eq!(probe.with_read(SceneTree::live_node_count, 99), 1);
    assert_eq!(probe.with_read(SceneTree::get_live_lifecycle_count, 99), 0);
    assert!(
        probe
            .with_read(SceneTree::active_webview_node, Some(NodeId::default()))
            .is_none()
    );
    assert!(
        probe
            .with_read(SceneTree::error_boundary_snapshots, Vec::new())
            .is_empty()
    );
    drop(probe);
    assert!(weak.upgrade().is_none());
    let (borrowed_app, _): (App, WindowId) = headless_test_app();
    let held: SceneHandle = borrowed_app.get_scene().clone();
    let held_weak: WeakSceneHandle = held.downgrade();
    let mut app_slot: Option<App> = Some(borrowed_app);
    held.with_read(
        |_: &SceneTree| {
            let _: Option<App> = app_slot.take();
        },
        (),
    );
    assert_eq!(held.strong_count(), 1);
    drop(held);
    assert!(held_weak.upgrade().is_none());
}

fn assert_updater_cache_reuse_and_semver_rules() {
    assert!(!ReleaseInfo::is_newer("0.73.28", "0.73.28"));
    assert!(!ReleaseInfo::is_newer("0.73.28", "v0.73.28"));
    assert!(!ReleaseInfo::is_newer("v0.73.28", "V0.73.28"));
    assert!(!ReleaseInfo::is_newer("0.73.28+b1", "0.73.28+b2"));
    assert!(!ReleaseInfo::is_newer("0.73.29", "0.73.28"));
    assert!(!ReleaseInfo::is_newer("0.73.28", "0.73.28-rc.1"));
    assert!(!ReleaseInfo::is_newer("0.73.28", "v0.74.0-rc.1"));
    assert!(!ReleaseInfo::is_newer("0.74.0-rc.1", "0.74.0-rc.2"));
    assert!(ReleaseInfo::is_newer("0.74.0-rc.1", "0.74.0"));
    assert!(ReleaseInfo::is_newer("0.73.28", "0.73.29+build-1"));
    let apk_bytes: Vec<u8> = b"valid-apk-123456".to_vec();
    let corrupt_same: Vec<u8> = b"BAD!!-apk-123456".to_vec();
    assert_eq!(apk_bytes.len(), corrupt_same.len());
    let wasm_bytes: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("euv cache", 75_000, 0x16A34A);
    let apk_sha: String = DynamicCrypto::sha256_hex(&apk_bytes);
    let wasm_sha: String = DynamicCrypto::sha256_hex(&wasm_bytes);
    let sums_bytes: Vec<u8> = format!(
        "{apk_sha}  EuvShowcase-0.75.0-android-arm64.apk\n{wasm_sha}  euv-0.75.0-dynamic.wasm\n"
    )
    .into_bytes();
    let rel_exact: Vec<u8> = json!({
        "tag_name": "v0.75.0",
        "prerelease": false,
        "assets": [
            {"name": "EuvShowcase-0.75.0-android-arm64.apk", "browser_download_url": "https://example.invalid/cache-arm64.apk", "size": apk_bytes.len()},
            {"name": "euv-0.75.0-dynamic.wasm", "browser_download_url": "https://example.invalid/cache-dynamic.wasm", "size": wasm_bytes.len()},
            {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.invalid/cache-SHA256SUMS.txt", "size": sums_bytes.len()}
        ]
    })
    .to_string()
    .into_bytes();
    let rel_zero_size: Vec<u8> = json!({
        "tag_name": "v0.75.0",
        "prerelease": false,
        "assets": [
            {"name": "EuvShowcase-0.75.0-android-arm64.apk", "browser_download_url": "https://example.invalid/cache-arm64.apk", "size": 0},
            {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.invalid/cache-SHA256SUMS.txt", "size": sums_bytes.len()}
        ]
    })
    .to_string()
    .into_bytes();
    let rel_pre_flag: Vec<u8> = json!({
        "tag_name": "v0.99.0",
        "prerelease": true,
        "assets": []
    })
    .to_string()
    .into_bytes();
    let rel_pre_tag: Vec<u8> = json!({
        "tag_name": "v0.76.0-rc.1",
        "prerelease": false,
        "assets": []
    })
    .to_string()
    .into_bytes();
    let rel_equal: Vec<u8> = json!({
        "tag_name": "v0.74.0",
        "prerelease": false,
        "assets": []
    })
    .to_string()
    .into_bytes();
    let rel_older: Vec<u8> = json!({
        "tag_name": "v0.73.0",
        "prerelease": false,
        "assets": []
    })
    .to_string()
    .into_bytes();
    let mode: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let apk_hits: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let wasm_hits: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let sums_entered: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let sums_exited: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mode_cb: Arc<AtomicU8> = Arc::clone(&mode);
    let apk_hits_cb: Arc<AtomicU8> = Arc::clone(&apk_hits);
    let wasm_hits_cb: Arc<AtomicU8> = Arc::clone(&wasm_hits);
    let sums_entered_cb: Arc<AtomicBool> = Arc::clone(&sums_entered);
    let sums_exited_cb: Arc<AtomicBool> = Arc::clone(&sums_exited);
    let apk_cb: Vec<u8> = apk_bytes.clone();
    let wasm_cb: Vec<u8> = wasm_bytes;
    let sums_cb: Vec<u8> = sums_bytes;
    ReleaseUpdateController::register_http_handler(Some(Arc::new(
        move |url: &str, dest: Option<&Path>, on_prog: &dyn Fn(u64, u64), cancel: &AtomicBool| {
            let cur_mode: u8 = mode_cb.load(Ordering::Acquire);
            let data: &[u8] = if url.ends_with("/releases?per_page=20") {
                match cur_mode {
                    2 => &rel_zero_size,
                    3 => &rel_pre_flag,
                    4 => &rel_pre_tag,
                    5 => &rel_equal,
                    6 => &rel_older,
                    _ => &rel_exact,
                }
            } else if url.ends_with("cache-SHA256SUMS.txt") {
                if cur_mode == 1 {
                    return Err("rate limited".to_string());
                }
                if cur_mode == 7 {
                    sums_entered_cb.store(true, Ordering::Release);
                    for _ in 0..200 {
                        if cancel.load(Ordering::Acquire) {
                            break;
                        }
                        thread::sleep(Duration::from_millis(5));
                    }
                    sums_exited_cb.store(true, Ordering::Release);
                    return Err("download cancelled".to_string());
                }
                &sums_cb
            } else if url.ends_with("cache-arm64.apk") {
                let _: u8 = apk_hits_cb.fetch_add(1, Ordering::AcqRel);
                &apk_cb
            } else if url.ends_with("cache-dynamic.wasm") {
                let _: u8 = wasm_hits_cb.fetch_add(1, Ordering::AcqRel);
                &wasm_cb
            } else {
                return Err(format!("unexpected url {url}"));
            };
            if let Some(path) = dest {
                if let Some(parent) = path.parent() {
                    let _: io::Result<()> = fs::create_dir_all(parent);
                }
                fs::write(path, data).map_err(|err: io::Error| err.to_string())?;
                on_prog(data.len() as u64, data.len() as u64);
                Ok(Vec::new())
            } else {
                Ok(data.to_vec())
            }
        },
    )));
    let cache_dir: PathBuf = env::temp_dir().join("euv-updater-cache-reuse-test");
    let _: io::Result<()> = fs::remove_dir_all(&cache_dir);
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.74.0".to_string());
    ctrl.set_api_base_url("https://example.invalid".to_string());
    ctrl.set_download_dir(cache_dir.clone());
    ctrl.set_auto_install(false);
    ctrl.set_target(ReleaseTarget::new(
        PlatformKind::Android,
        "aarch64".to_string(),
        false,
    ));
    for utd_mode in [3u8, 4u8, 5u8, 6u8] {
        mode.store(utd_mode, Ordering::Release);
        assert!(ctrl.start_check());
        let snap: ReleaseUpdateSnapshot =
            poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
        assert_eq!(snap.get_phase(), ReleaseUpdatePhase::UpToDate);
        assert!(!snap.has_update());
    }
    mode.store(0, Ordering::Release);
    assert!(ctrl.start_check());
    let avail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(avail.get_phase(), ReleaseUpdatePhase::Available);
    assert!(avail.has_update());
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let first: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(first.get_phase(), ReleaseUpdatePhase::ReadyToInstall);
    assert!(first.get_sha256_verified());
    assert_eq!(apk_hits.load(Ordering::Acquire), 1);
    let dest_file: PathBuf = cache_dir
        .join("0.75.0")
        .join("EuvShowcase-0.75.0-android-arm64.apk");
    let sidecar: PathBuf = PathBuf::from(format!("{}.sha256", dest_file.display()));
    assert!(dest_file.is_file());
    assert!(sidecar.is_file());
    assert_eq!(
        fs::read_to_string(&sidecar).ok().as_deref(),
        Some(apk_sha.as_str())
    );
    assert!(ctrl.install_ready_package());
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Installing);
    assert!(ctrl.install_ready_package());
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Installing);
    assert_eq!(
        ctrl.snapshot().get_local_path().as_str(),
        dest_file.to_string_lossy().as_ref()
    );
    assert!(ctrl.snapshot().get_error().is_empty());
    assert!(dest_file.is_file());
    assert!(sidecar.is_file());
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let reused_online: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(
        reused_online.get_phase(),
        ReleaseUpdatePhase::ReadyToInstall
    );
    assert!(reused_online.get_sha256_verified());
    assert_eq!(reused_online.get_downloaded_bytes(), apk_bytes.len() as u64);
    assert_eq!(reused_online.get_total_bytes(), apk_bytes.len() as u64);
    assert_eq!(apk_hits.load(Ordering::Acquire), 1);
    mode.store(1, Ordering::Release);
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let reused_offline: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(
        reused_offline.get_phase(),
        ReleaseUpdatePhase::ReadyToInstall
    );
    assert!(reused_offline.get_sha256_verified());
    assert_eq!(
        reused_offline.get_downloaded_bytes(),
        apk_bytes.len() as u64
    );
    assert_eq!(reused_offline.get_total_bytes(), apk_bytes.len() as u64);
    assert_eq!(apk_hits.load(Ordering::Acquire), 1);
    let _: io::Result<()> = fs::write(&sidecar, "0".repeat(64));
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let redown_sidecar: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(
        redown_sidecar.get_phase(),
        ReleaseUpdatePhase::ReadyToInstall
    );
    assert!(!redown_sidecar.get_sha256_verified());
    assert!(!sidecar.exists());
    assert_eq!(apk_hits.load(Ordering::Acquire), 2);
    mode.store(0, Ordering::Release);
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let healed: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert!(healed.get_sha256_verified());
    assert!(sidecar.is_file());
    assert_eq!(apk_hits.load(Ordering::Acquire), 2);
    let _: io::Result<()> = fs::write(&dest_file, &corrupt_same);
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let fixed_same: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(fixed_same.get_phase(), ReleaseUpdatePhase::ReadyToInstall);
    assert!(fixed_same.get_sha256_verified());
    assert_eq!(apk_hits.load(Ordering::Acquire), 3);
    assert_eq!(
        fs::read(&dest_file).ok().as_deref(),
        Some(apk_bytes.as_slice())
    );
    let _: io::Result<()> = fs::write(&dest_file, b"");
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let fixed_empty: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert!(fixed_empty.get_sha256_verified());
    assert_eq!(apk_hits.load(Ordering::Acquire), 4);
    assert_eq!(
        fs::read(&dest_file).ok().as_deref(),
        Some(apk_bytes.as_slice())
    );
    mode.store(2, Ordering::Release);
    assert!(ctrl.start_check());
    let _: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let reused_zero: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert!(reused_zero.get_sha256_verified());
    assert_eq!(reused_zero.get_downloaded_bytes(), apk_bytes.len() as u64);
    assert_eq!(reused_zero.get_total_bytes(), apk_bytes.len() as u64);
    assert_eq!(apk_hits.load(Ordering::Acquire), 4);
    mode.store(7, Ordering::Release);
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    for _ in 0..200 {
        if sums_entered.load(Ordering::Acquire) {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(ctrl.cancel());
    for _ in 0..200 {
        if sums_exited.load(Ordering::Acquire) {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(dest_file.is_file());
    assert!(sidecar.is_file());
    mode.store(0, Ordering::Release);
    assert!(ctrl.start_check());
    let _: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    let wasm_hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let wasm_mgr: WasmDynamicManager = WasmDynamicManager::new(
        wasm_hub,
        Rc::new(RegistryWasmFetcher::default()),
        WasmSandboxConfig::default(),
    );
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let wasm_one: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&wasm_mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(wasm_one.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert!(wasm_one.get_sha256_verified());
    assert_eq!(wasm_hits.load(Ordering::Acquire), 1);
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let wasm_two: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&wasm_mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(wasm_two.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert!(wasm_two.get_sha256_verified());
    assert_eq!(wasm_hits.load(Ordering::Acquire), 1);
    let _: io::Result<()> = fs::remove_dir_all(&cache_dir);
}

fn assert_updater_published_artifact_rules() {
    assert_eq!(ReleaseInfo::format_version_code(0), "0.0.0");
    assert_eq!(ReleaseInfo::format_version_code(1), "0.0.1");
    assert_eq!(ReleaseInfo::format_version_code(6_024), "0.6.24");
    assert_eq!(ReleaseInfo::format_version_code(73_030), "0.73.30");
    assert_eq!(ReleaseInfo::format_version_code(1_002_003), "1.2.3");
    assert!(ReleaseInfo::from_github_releases_json("{bad").is_err());
    assert!(ReleaseInfo::from_github_releases_json("42").is_err());
    let single_obj: Vec<ReleaseInfo> = ReleaseInfo::from_github_releases_json(
        r#"{"tag_name":"v0.74.0","draft":true,"prerelease":false,"assets":[]}"#,
    )
    .expect("single release object fallback should parse");
    assert_eq!(single_obj.len(), 1);
    assert!(single_obj[0].get_draft());
    let feed_json: String = json!([
        {"name": "missing-tag-entry"},
        {
            "tag_name": "v0.79.0",
            "draft": true,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-0.79.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/079.dmg", "size": 100}
            ]
        },
        {
            "tag_name": "v0.78.0",
            "draft": false,
            "prerelease": true,
            "assets": [
                {"name": "EuvShowcase-0.78.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/078.dmg", "size": 100}
            ]
        },
        {
            "tag_name": "v0.77.0-rc.1",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-0.77.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/077.dmg", "size": 100}
            ]
        },
        {
            "tag_name": "nightly",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-macos-arm64.dmg", "browser_download_url": "https://example.invalid/nightly.dmg", "size": 100}
            ]
        },
        {
            "tag_name": "v0.76.0",
            "draft": false,
            "prerelease": false,
            "assets": []
        },
        {
            "tag_name": "v0.75.5",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-0.75.5-windows-x86_64-setup.exe", "browser_download_url": "https://example.invalid/win.exe", "size": 100},
                {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.invalid/sums.txt", "size": 64}
            ]
        },
        {
            "tag_name": "v0.75.4",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-0.74.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/stale.dmg", "size": 100}
            ]
        },
        {
            "tag_name": "v0.73.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-0.73.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/073.dmg", "size": 100}
            ]
        },
        {
            "tag_name": "v0.75.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "app-0.75.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/075.dmg", "size": 200},
                {"name": "patch-0.75.0.wasm", "browser_download_url": "https://example.invalid/075.wasm", "size": 64}
            ]
        },
        {
            "tag_name": "v0.74.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-1.0.0.1-macos-arm64.dmg", "browser_download_url": "https://example.invalid/074.dmg", "size": 100}
            ]
        }
    ])
    .to_string();
    let parsed_feed: Vec<ReleaseInfo> =
        ReleaseInfo::from_github_releases_json(&feed_json).expect("release feed should parse");
    assert_eq!(parsed_feed.len(), 10);
    let mac_target: ReleaseTarget =
        ReleaseTarget::new(PlatformKind::MacOs, "aarch64".to_string(), false);
    let (winner, win_sel): (ReleaseInfo, ReleaseAssetSelection) =
        ReleaseInfo::select_latest_published(&parsed_feed, &mac_target)
            .expect("should select v0.75.0");
    assert_eq!(winner.get_version(), "0.75.0");
    assert!(win_sel.has_downloadable_asset());
    assert_eq!(
        win_sel
            .installer()
            .map(|a: &ReleaseAsset| a.get_name().as_str()),
        Some("app-0.75.0-macos-arm64.dmg")
    );
    assert_eq!(
        win_sel.wasm().map(|a: &ReleaseAsset| a.get_name().as_str()),
        Some("patch-0.75.0.wasm")
    );
    assert!(ReleaseInfo::select_latest_published(&[], &mac_target).is_none());
    let mut snap_no_asset: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap_no_asset
        .set_current_version("0.73.30".to_string())
        .set_latest_version("0.75.0".to_string());
    assert!(!snap_no_asset.has_update());
    let mut snap_draft: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let mut draft_rel: ReleaseInfo = ReleaseInfo::default();
    let _: &mut ReleaseInfo = draft_rel.set_draft(true);
    let _: &mut ReleaseUpdateSnapshot = snap_draft
        .set_current_version("0.73.30".to_string())
        .set_latest_version("0.75.0".to_string())
        .set_selection(win_sel.clone())
        .set_release(Some(draft_rel));
    assert!(!snap_draft.has_update());
    let mut snap_wasm_eq: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap_wasm_eq
        .set_current_version("0.73.29".to_string())
        .set_latest_version("0.75.0".to_string())
        .set_wasm_version(75_000)
        .set_selection(win_sel.clone());
    assert!(!snap_wasm_eq.has_update());
    let mut snap_wasm_low: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap_wasm_low
        .set_current_version("0.73.29".to_string())
        .set_latest_version("0.75.0".to_string())
        .set_wasm_version(3)
        .set_selection(win_sel.clone());
    assert!(snap_wasm_low.has_update());
    let mut snap_wasm_mid: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap_wasm_mid
        .set_current_version("0.73.29".to_string())
        .set_latest_version("0.75.0".to_string())
        .set_wasm_version(73_030)
        .set_selection(win_sel.clone());
    assert!(snap_wasm_mid.has_update());
    let mut snap_pre_cur: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap_pre_cur
        .set_current_version("0.75.0-rc.1".to_string())
        .set_latest_version("0.75.0".to_string())
        .set_selection(win_sel.clone());
    assert!(snap_pre_cur.has_update());
    let _: &mut ReleaseUpdateSnapshot = snap_pre_cur.set_wasm_version(75_000);
    assert!(!snap_pre_cur.has_update());
    let mut snap_bad_cand: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap_bad_cand
        .set_current_version("0.73.29".to_string())
        .set_latest_version("not-semver".to_string())
        .set_selection(win_sel);
    assert!(!snap_bad_cand.has_update());
    let wasm_payload: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("euv published", 74_000, 0x2563EB);
    let feed_empty_assets: Vec<u8> = json!([
        {"tag_name": "v0.76.0", "draft": false, "prerelease": false, "assets": []},
        {
            "tag_name": "v0.75.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-0.75.0-windows-x86_64-setup.exe", "browser_download_url": "https://example.invalid/win.exe", "size": 100}
            ]
        }
    ])
    .to_string()
    .into_bytes();
    let feed_v74: Vec<u8> = json!([
        {
            "tag_name": "v0.76.0",
            "draft": true,
            "prerelease": false,
            "assets": [
                {"name": "euv-0.76.0-dynamic.wasm", "browser_download_url": "https://example.invalid/pub-076.wasm", "size": wasm_payload.len()}
            ]
        },
        {
            "tag_name": "v0.74.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "euv-0.74.0-dynamic.wasm", "browser_download_url": "https://example.invalid/pub-074.wasm", "size": wasm_payload.len()}
            ]
        }
    ])
    .to_string()
    .into_bytes();
    let feed_v75: Vec<u8> = json!([
        {
            "tag_name": "v0.75.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "EuvShowcase-0.75.0-macos-arm64.dmg", "browser_download_url": "https://example.invalid/pub-075.dmg", "size": 128}
            ]
        }
    ])
    .to_string()
    .into_bytes();
    let mode: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let mode_cb: Arc<AtomicU8> = Arc::clone(&mode);
    let wasm_cb: Vec<u8> = wasm_payload;
    ReleaseUpdateController::register_http_handler(Some(Arc::new(
        move |url: &str, dest: Option<&Path>, on_prog: &dyn Fn(u64, u64), _: &AtomicBool| {
            let cur_mode: u8 = mode_cb.load(Ordering::Acquire);
            let data: &[u8] = if url.ends_with("/releases?per_page=20") {
                match cur_mode {
                    1 => &feed_v74,
                    2 => &feed_v75,
                    _ => &feed_empty_assets,
                }
            } else if url.ends_with("pub-074.wasm") {
                &wasm_cb
            } else {
                return Err(format!("unexpected url {url}"));
            };
            if let Some(path) = dest {
                if let Some(parent) = path.parent() {
                    let _: io::Result<()> = fs::create_dir_all(parent);
                }
                fs::write(path, data).map_err(|err: io::Error| err.to_string())?;
                on_prog(data.len() as u64, data.len() as u64);
                Ok(Vec::new())
            } else {
                Ok(data.to_vec())
            }
        },
    )));
    let stage_dir: PathBuf = env::temp_dir().join("euv-updater-published-artifact-test");
    let _: io::Result<()> = fs::remove_dir_all(&stage_dir);
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.73.29".to_string());
    ctrl.set_api_base_url("https://example.invalid".to_string());
    ctrl.set_download_dir(stage_dir.clone());
    ctrl.set_target(mac_target);
    mode.store(0, Ordering::Release);
    assert!(ctrl.start_check());
    let snap_none: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(snap_none.get_phase(), ReleaseUpdatePhase::UpToDate);
    assert!(!snap_none.has_update());
    assert!(snap_none.release().is_none());
    assert!(snap_none.get_latest_version().is_empty());
    mode.store(1, Ordering::Release);
    assert!(ctrl.start_check());
    let snap_avail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(snap_avail.get_phase(), ReleaseUpdatePhase::Available);
    assert_eq!(snap_avail.get_latest_version(), "0.74.0");
    assert!(snap_avail.has_update());
    let pub_hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let pub_mgr: WasmDynamicManager = WasmDynamicManager::new(
        pub_hub,
        Rc::new(RegistryWasmFetcher::default()),
        WasmSandboxConfig::default(),
    );
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let snap_applied: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&pub_mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(snap_applied.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert_eq!(snap_applied.get_wasm_version(), 74_000);
    assert!(!snap_applied.has_update());
    assert!(ctrl.start_check());
    let snap_recheck: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&pub_mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(snap_recheck.get_phase(), ReleaseUpdatePhase::UpToDate);
    assert!(!snap_recheck.has_update());
    assert!(snap_recheck.get_detail().is_empty());
    assert_eq!(snap_recheck.get_wasm_version(), 74_000);
    ctrl.clear_wasm_update();
    let snap_restored: ReleaseUpdateSnapshot = ctrl.snapshot();
    assert_eq!(snap_restored.get_wasm_version(), 0);
    assert_eq!(snap_restored.get_phase(), ReleaseUpdatePhase::Available);
    assert!(snap_restored.has_update());
    mode.store(2, Ordering::Release);
    assert!(ctrl.start_check());
    let snap_v75: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&pub_mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(snap_v75.get_phase(), ReleaseUpdatePhase::Available);
    assert_eq!(snap_v75.get_latest_version(), "0.75.0");
    assert!(snap_v75.get_local_path().is_empty());
    assert!(!snap_v75.get_sha256_verified());
    assert!(snap_v75.active_kind().is_none());
    let _: io::Result<()> = fs::remove_dir_all(&stage_dir);
}

fn assert_updater_wasm_live_mount_persistence_and_abi_rejection() {
    let default_ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.73.33".to_string());
    let default_dir: PathBuf = default_updates_dir("euv-dev/euv");
    assert!(default_dir.to_string_lossy().ends_with("euv-dev_euv"));
    assert_eq!(default_ctrl.snapshot().get_wasm_version(), 0);
    let direct_hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let direct_mgr: WasmDynamicManager = WasmDynamicManager::new(
        direct_hub,
        Rc::new(RegistryWasmFetcher::default()),
        WasmSandboxConfig::default(),
    );
    let slot_scope: WasmDynamicScope = WasmDynamicScope::Partial {
        slot_id: RELEASE_HOT_UPDATE_SLOT.to_string(),
    };
    let valid_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("euv hotfix v0.74.2", 74_002, 0x059669);
    let mounted_ver: u64 = direct_mgr
        .mount_verified_bytes(slot_scope.clone(), 74_002, valid_wasm.clone(), "")
        .expect("mount_verified_bytes should mount valid dynamic wasm directly");
    assert_eq!(mounted_ver, 74_002);
    assert_eq!(direct_mgr.dispatch_wasm_event(&slot_scope, 1), Ok(1));
    assert_eq!(direct_mgr.dispatch_wasm_event(&slot_scope, 1), Ok(0));
    let missing_export_wasm: Vec<u8> =
        WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::MissingExport);
    let missing_err: WasmDynamicError = direct_mgr
        .mount_verified_bytes(
            slot_scope.clone(),
            74_003,
            missing_export_wasm.clone(),
            "bindgen.wasm",
        )
        .unwrap_err();
    assert!(matches!(missing_err, WasmDynamicError::MissingExport(_)));
    let bad_abi_wasm: Vec<u8> = WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::AbiMismatch);
    let abi_err: WasmDynamicError = direct_mgr
        .mount_verified_bytes(slot_scope.clone(), 74_004, bad_abi_wasm, "abi.wasm")
        .unwrap_err();
    assert!(matches!(abi_err, WasmDynamicError::AbiMismatch { .. }));
    let oversized_wasm: Vec<u8> =
        WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::OversizedBinary);
    let size_err: WasmDynamicError = direct_mgr
        .mount_verified_bytes(slot_scope.clone(), 74_005, oversized_wasm, "big.wasm")
        .unwrap_err();
    assert!(matches!(size_err, WasmDynamicError::BinaryTooLarge { .. }));
    let valid_sha: String = DynamicCrypto::sha256_hex(&valid_wasm);
    let invalid_sha: String = DynamicCrypto::sha256_hex(&missing_export_wasm);
    let sums_valid: Vec<u8> = format!("{valid_sha}  euv-0.74.2-dynamic.wasm\n").into_bytes();
    let sums_invalid: Vec<u8> = format!("{invalid_sha}  euv-0.74.2-dynamic.wasm\n").into_bytes();
    let feed_valid: Vec<u8> = json!([
        {
            "tag_name": "v0.74.2",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "euv-0.74.2-dynamic.wasm", "browser_download_url": "https://example.invalid/live-0742-dynamic.wasm", "size": valid_wasm.len()},
                {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.invalid/live-SHA256SUMS.txt", "size": sums_valid.len()}
            ]
        }
    ])
    .to_string()
    .into_bytes();
    let feed_invalid: Vec<u8> = json!([
        {
            "tag_name": "v0.74.2",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "euv-0.74.2-dynamic.wasm", "browser_download_url": "https://example.invalid/bad-0742-dynamic.wasm", "size": missing_export_wasm.len()},
                {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.invalid/bad-SHA256SUMS.txt", "size": sums_invalid.len()}
            ]
        }
    ])
    .to_string()
    .into_bytes();
    let mode: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let mode_cb: Arc<AtomicU8> = Arc::clone(&mode);
    let valid_cb: Vec<u8> = valid_wasm.clone();
    let invalid_cb: Vec<u8> = missing_export_wasm;
    let sums_valid_cb: Vec<u8> = sums_valid;
    let sums_invalid_cb: Vec<u8> = sums_invalid;
    ReleaseUpdateController::register_http_handler(Some(Arc::new(
        move |url: &str, dest: Option<&Path>, on_prog: &dyn Fn(u64, u64), _: &AtomicBool| {
            let cur_mode: u8 = mode_cb.load(Ordering::Acquire);
            let data: &[u8] = if url.ends_with("/releases?per_page=20") {
                if cur_mode == 1 {
                    &feed_invalid
                } else {
                    &feed_valid
                }
            } else if url.ends_with("live-0742-dynamic.wasm") {
                &valid_cb
            } else if url.ends_with("bad-0742-dynamic.wasm") {
                &invalid_cb
            } else if url.ends_with("live-SHA256SUMS.txt") {
                &sums_valid_cb
            } else if url.ends_with("bad-SHA256SUMS.txt") {
                &sums_invalid_cb
            } else {
                return Err(format!("unexpected url {url}"));
            };
            if let Some(path) = dest {
                if let Some(parent) = path.parent() {
                    let _: io::Result<()> = fs::create_dir_all(parent);
                }
                fs::write(path, data).map_err(|err: io::Error| err.to_string())?;
                on_prog(data.len() as u64, data.len() as u64);
                Ok(Vec::new())
            } else {
                Ok(data.to_vec())
            }
        },
    )));
    let stage_dir: PathBuf = env::temp_dir().join("euv-updater-persist-abi-test");
    let _: io::Result<()> = fs::remove_dir_all(&stage_dir);
    let mac_target: ReleaseTarget =
        ReleaseTarget::new(PlatformKind::MacOs, "aarch64".to_string(), false);
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.73.33".to_string());
    ctrl.set_api_base_url("https://example.invalid".to_string());
    ctrl.set_download_dir(stage_dir.clone());
    ctrl.set_target(mac_target.clone());
    mode.store(1, Ordering::Release);
    assert!(ctrl.start_check());
    let bad_avail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&direct_mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(bad_avail.get_phase(), ReleaseUpdatePhase::Available);
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let bad_fail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&direct_mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(bad_fail.get_phase(), ReleaseUpdatePhase::Failed);
    assert_eq!(bad_fail.get_wasm_version(), 0);
    assert!(bad_fail.get_error().contains(WASM_EXPORT_RENDER));
    assert!(!active_wasm_manifest_path(&stage_dir).exists());
    mode.store(0, Ordering::Release);
    let _: io::Result<()> = fs::remove_dir_all(&stage_dir);
    assert!(ctrl.start_check());
    let ok_avail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(ok_avail.get_phase(), ReleaseUpdatePhase::Available);
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let no_mgr_fail: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, None, |s: &ReleaseUpdateSnapshot| !s.is_busy());
    assert_eq!(no_mgr_fail.get_phase(), ReleaseUpdatePhase::Failed);
    assert_eq!(no_mgr_fail.get_wasm_version(), 0);
    assert!(!no_mgr_fail.get_error().is_empty());
    assert!(!active_wasm_manifest_path(&stage_dir).exists());
    let live_hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let live_mgr: WasmDynamicManager = WasmDynamicManager::new(
        live_hub,
        Rc::new(RegistryWasmFetcher::default()),
        WasmSandboxConfig::default(),
    );
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    let ok_applied: ReleaseUpdateSnapshot =
        poll_controller_until(&mut ctrl, Some(&live_mgr), |s: &ReleaseUpdateSnapshot| {
            !s.is_busy()
        });
    assert_eq!(ok_applied.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert_eq!(ok_applied.get_wasm_version(), 74_002);
    assert!(ok_applied.get_sha256_verified());
    assert!(
        ok_applied
            .get_detail()
            .contains("Hot-applied dynamic .wasm")
    );
    assert_eq!(live_mgr.dispatch_wasm_event(&slot_scope, 1), Ok(1));
    assert!(active_wasm_manifest_path(&stage_dir).is_file());
    let restart_hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let restart_mgr: WasmDynamicManager = WasmDynamicManager::new(
        restart_hub,
        Rc::new(RegistryWasmFetcher::default()),
        WasmSandboxConfig::default(),
    );
    let mut restart_ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.73.33".to_string());
    restart_ctrl.set_download_dir(stage_dir.clone());
    restart_ctrl.set_target(mac_target.clone());
    let restored: ReleaseUpdateSnapshot = restart_ctrl
        .restore_persisted_wasm(Some(&restart_mgr), RELEASE_HOT_UPDATE_SLOT)
        .expect("cold restart should restore persisted dynamic wasm");
    assert_eq!(restored.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert_eq!(restored.get_wasm_version(), 74_002);
    assert_eq!(restored.get_latest_version(), "0.74.2");
    assert!(restored.get_sha256_verified());
    assert_eq!(restart_mgr.dispatch_wasm_event(&slot_scope, 1), Ok(1));
    let mut upgraded_ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.74.2".to_string());
    upgraded_ctrl.set_download_dir(stage_dir.clone());
    let preserved_same_ver: ReleaseUpdateSnapshot = upgraded_ctrl
        .restore_persisted_wasm(Some(&restart_mgr), RELEASE_HOT_UPDATE_SLOT)
        .expect("pinned dynamic wasm must not auto-retire");
    assert_eq!(preserved_same_ver.get_wasm_version(), 74_002);
    assert!(active_wasm_manifest_path(&stage_dir).exists());
    let record: PersistedWasmRecord = PersistedWasmRecord::new(
        "0.74.2".to_string(),
        74_002,
        "euv-0.74.2-dynamic.wasm".to_string(),
        ok_applied.get_local_path().clone(),
        DynamicCrypto::sha256_hex(&valid_wasm),
        true,
    );
    save_active_wasm_manifest(&stage_dir, &record).unwrap();
    let _: io::Result<()> = fs::write(ok_applied.get_local_path(), b"tampered-wasm-bytes");
    let mut tamper_ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.73.33".to_string());
    tamper_ctrl.set_download_dir(stage_dir.clone());
    assert!(
        tamper_ctrl
            .restore_persisted_wasm(Some(&restart_mgr), RELEASE_HOT_UPDATE_SLOT)
            .is_none()
    );
    assert!(!active_wasm_manifest_path(&stage_dir).exists());
    let _: io::Result<()> = fs::write(ok_applied.get_local_path(), &valid_wasm);
    save_active_wasm_manifest(&stage_dir, &record).unwrap();
    let mut clear_ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.73.33".to_string());
    clear_ctrl.set_download_dir(stage_dir.clone());
    let _: Option<ReleaseUpdateSnapshot> =
        clear_ctrl.restore_persisted_wasm(Some(&restart_mgr), RELEASE_HOT_UPDATE_SLOT);
    assert!(active_wasm_manifest_path(&stage_dir).is_file());
    clear_ctrl.clear_wasm_update();
    assert!(!active_wasm_manifest_path(&stage_dir).exists());
    assert_eq!(clear_ctrl.snapshot().get_wasm_version(), 0);
    let _: io::Result<()> = fs::remove_dir_all(&stage_dir);
    assert_release_updater_resumes_stalled_and_failed_downloads_on_foreground_return();
}

#[test]
fn indefinite_column_ignores_percent_flex_basis_on_mobile_portrait() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(412, 915).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("portrait headless app should initialize");
    let cards_cell: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let def_child_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cards_set: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&cards_cell);
    let def_child_set: Rc<Cell<NodeId>> = Rc::clone(&def_child_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0)),
        );
        let indef_col: NodeId = ctx.view(Style::default().column().width(Length::Percent(100.0)));
        let mut card_style: Style = Style::default().row().padding(Edges::all(12.0));
        let _: &mut LayoutStyle = card_style
            .get_mut_layout()
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_flex_basis(Length::Percent(100.0))
            .set_min_width(Length::Percent(100.0))
            .set_align_self(AlignSelf::Stretch);
        for _ in 0..4 {
            let card: NodeId = ctx.view(card_style);
            let label: NodeId = ctx.text("Explore Diff".to_string(), Style::default());
            ctx.append(card, label);
            ctx.append(indef_col, card);
            if let Ok(mut list) = cards_set.try_borrow_mut() {
                list.push(card);
            }
        }
        ctx.append(scroll, indef_col);
        let def_col: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Number(400.0)),
        );
        let mut half_style: Style = Style::default().row();
        let _: &mut LayoutStyle = half_style
            .get_mut_layout()
            .set_flex_basis(Length::Percent(50.0));
        let def_child: NodeId = ctx.view(half_style);
        let def_label: NodeId = ctx.text("Half".to_string(), Style::default());
        ctx.append(def_child, def_label);
        ctx.append(def_col, def_child);
        ctx.append(scroll, def_col);
        def_child_set.set(def_child);
        scroll
    });
    let _: FrameStats = app
        .step_frame()
        .expect("portrait layout frame should succeed");
    let scene: SceneHandle = app.get_scene().clone();
    let card_ids: Vec<NodeId> = cards_cell
        .try_borrow()
        .map(|list: Ref<'_, Vec<NodeId>>| list.clone())
        .unwrap_or_default();
    assert_eq!(card_ids.len(), 4);
    for card_id in card_ids {
        let height: f32 = scene.with_read(
            |tree: &SceneTree| {
                tree.get_node(card_id).map_or(0.0, |node: &SceneNode| {
                    node.get_layout_box().get_bounds().get_height()
                })
            },
            0.0,
        );
        assert!(
            height > 20.0 && height < 120.0,
            "card height {height} must stay compact"
        );
    }
    let def_id: NodeId = def_child_cell.get();
    let def_height: f32 = scene.with_read(
        |tree: &SceneTree| {
            tree.get_node(def_id).map_or(0.0, |node: &SceneNode| {
                node.get_layout_box().get_bounds().get_height()
            })
        },
        0.0,
    );
    assert!(
        (def_height - 200.0).abs() <= 1.0,
        "definite column half basis was {def_height}"
    );
}

#[cfg(not(target_arch = "wasm32"))]
fn eb_push_uleb32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn eb_push_sleb32(out: &mut Vec<u8>, mut value: i32) {
    loop {
        let byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        let done: bool = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn eb_push_sleb64(out: &mut Vec<u8>, mut value: i64) {
    loop {
        let byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        let done: bool = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn eb_push_wasm_section(module: &mut Vec<u8>, section_id: u8, payload: &[u8]) {
    module.push(section_id);
    eb_push_uleb32(module, payload.len() as u32);
    module.extend_from_slice(payload);
}

#[cfg(not(target_arch = "wasm32"))]
fn build_eb_guest_v2_wasm(
    version: &str,
    clear_color: Color,
    trap_on_tick: bool,
    unchanged_render: bool,
) -> Vec<u8> {
    let mut dl: DisplayList = DisplayList::default();
    dl.set_viewport(Size::new(240.0, 160.0));
    dl.set_scale_factor(1.0);
    dl.push(DrawCommand::Clear(clear_color));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(10.0, 10.0, 220.0, 140.0),
        color: Color::rgba(40, 140, 240, 255),
        radius: CornerRadius::all(8.0),
        border: Border::default(),
    });
    let mut dl_bytes: Vec<u8> = Vec::new();
    let _: Result<(), GuestAbiError> = DisplayListWireCodec::encode(&dl, &mut dl_bytes);
    let snap: GuestSwapEnvelope = GuestSwapEnvelope::new(
        1,
        version.to_string(),
        version.as_bytes().to_vec(),
        Vec::new(),
    );
    let snap_bytes: Vec<u8> = snap.encode_bytes().expect("encode snap");
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut type_sec, 6);
    type_sec.extend_from_slice(&[0x60, 0, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 2, 0x7f, 0x7f, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 3, 0x7f, 0x7f, 0x7f, 0]);
    type_sec.extend_from_slice(&[0x60, 2, 0x7e, 0x7e, 1, 0x7e]);
    type_sec.extend_from_slice(&[0x60, 5, 0x7d, 0x7d, 0x7d, 0x7f, 0x7f, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 0, 0]);
    eb_push_wasm_section(&mut module, 1, &type_sec);
    let func_types: [u8; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut fn_sec: Vec<u8> = Vec::with_capacity(11);
    eb_push_uleb32(&mut fn_sec, func_types.len() as u32);
    fn_sec.extend_from_slice(&func_types);
    eb_push_wasm_section(&mut module, 3, &fn_sec);
    eb_push_wasm_section(&mut module, 5, &[0x01, 0x00, 0x02]);
    let mut glob_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut glob_sec, 1);
    glob_sec.extend_from_slice(&[0x7f, 0x01, 0x41]);
    eb_push_sleb32(&mut glob_sec, 16_384);
    glob_sec.push(0x0b);
    eb_push_wasm_section(&mut module, 6, &glob_sec);
    let exports: [(&str, u8, u32); 11] = [
        (GUEST_EXPORT_MEMORY, 0x02, 0),
        (GUEST_EXPORT_ABI_VERSION, 0x00, 0),
        (GUEST_EXPORT_ALLOC, 0x00, 1),
        (GUEST_EXPORT_DEALLOC, 0x00, 2),
        (GUEST_EXPORT_INIT, 0x00, 3),
        (GUEST_EXPORT_HANDLE_EVENT, 0x00, 4),
        (GUEST_EXPORT_TICK, 0x00, 5),
        (GUEST_EXPORT_RENDER, 0x00, 6),
        (GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 7),
        (GUEST_EXPORT_RESTORE_STATE, 0x00, 8),
        (GUEST_EXPORT_SHUTDOWN, 0x00, 9),
    ];
    let mut exp_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut exp_sec, exports.len() as u32);
    for (name, kind, idx) in exports {
        eb_push_uleb32(&mut exp_sec, name.len() as u32);
        exp_sec.extend_from_slice(name.as_bytes());
        exp_sec.push(kind);
        eb_push_uleb32(&mut exp_sec, idx);
    }
    eb_push_wasm_section(&mut module, 7, &exp_sec);
    let mut bodies: Vec<Vec<u8>> = Vec::with_capacity(10);
    bodies.push(vec![0x00, 0x41, GUEST_APP_ABI_VERSION as u8, 0x0b]);
    bodies.push(vec![
        0x01, 0x01, 0x7f, 0x23, 0x00, 0x21, 0x02, 0x23, 0x00, 0x20, 0x00, 0x41, 0x0f, 0x6a, 0x41,
        0x78, 0x71, 0x6a, 0x24, 0x00, 0x20, 0x02, 0x0b,
    ]);
    bodies.push(vec![0x00, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    if trap_on_tick {
        bodies.push(vec![0x00, 0x00, 0x0b]);
    } else {
        let flags: u32 = if unchanged_render {
            0
        } else {
            GUEST_TICK_FLAG_NEEDS_RENDER
        };
        let mut tick_body: Vec<u8> = vec![0x00, 0x42];
        eb_push_sleb64(
            &mut tick_body,
            GuestTickOutcome::new(16, flags).pack_u64() as i64,
        );
        tick_body.push(0x0b);
        bodies.push(tick_body);
    }
    if unchanged_render {
        bodies.push(vec![0x00, 0x41, GUEST_RENDER_STATUS_UNCHANGED as u8, 0x0b]);
    } else {
        let mut render_body: Vec<u8> = vec![0x00, 0x20, 0x03, 0x41];
        eb_push_sleb32(&mut render_body, 4_096);
        render_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x04, 0x41]);
        eb_push_sleb32(&mut render_body, dl_bytes.len() as i32);
        render_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00, 0x0b]);
        bodies.push(render_body);
    }
    let mut snap_body: Vec<u8> = vec![0x00, 0x20, 0x00, 0x41];
    eb_push_sleb32(&mut snap_body, 1_024);
    snap_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x01, 0x41]);
    eb_push_sleb32(&mut snap_body, snap_bytes.len() as i32);
    snap_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00, 0x0b]);
    bodies.push(snap_body);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x0b]);
    let mut code_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut code_sec, bodies.len() as u32);
    for body in bodies {
        eb_push_uleb32(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(&body);
    }
    eb_push_wasm_section(&mut module, 10, &code_sec);
    let mut data_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut data_sec, 2);
    data_sec.extend_from_slice(&[0x00, 0x41]);
    eb_push_sleb32(&mut data_sec, 1_024);
    data_sec.push(0x0b);
    eb_push_uleb32(&mut data_sec, snap_bytes.len() as u32);
    data_sec.extend_from_slice(&snap_bytes);
    data_sec.extend_from_slice(&[0x00, 0x41]);
    eb_push_sleb32(&mut data_sec, 4_096);
    data_sec.push(0x0b);
    eb_push_uleb32(&mut data_sec, dl_bytes.len() as u32);
    data_sec.extend_from_slice(&dl_bytes);
    eb_push_wasm_section(&mut module, 11, &data_sec);
    module
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn guest_sdk_host_full_lifecycle_cache_and_error_paths() {
    GuestSdkHost::native_reset();
    assert_eq!(GuestSdkHost::abi_version(), GUEST_APP_ABI_VERSION);
    assert_eq!(GuestSdkHost::alloc(-1, 4), 0);
    assert_eq!(GuestSdkHost::alloc(16, 0), 0);
    assert_eq!(GuestSdkHost::alloc(16, 3), 0);
    assert_eq!(GuestSdkHost::alloc(16, 128), 0);
    GuestSdkHost::dealloc(0, 0, 1);
    GuestSdkHost::dealloc(-4, 4, 4);
    assert_eq!(
        GuestSdkHost::handle_event::<DemoGuestSdkApp>(0, -1),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(-1.0, 100.0, 1.0, 8, 12),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(100.0, 100.0, 0.0, 8, 12),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(100.0, 100.0, 1.0, 8, 12),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    assert_eq!(
        GuestSdkHost::snapshot_state::<DemoGuestSdkApp>(8, 12),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    let uninit_tick: GuestTickOutcome =
        GuestTickOutcome::unpack_u64(GuestSdkHost::tick::<DemoGuestSdkApp>(0.016, 10.0, 0));
    assert_eq!(uninit_tick.get_flags(), 0);
    let mut init: GuestHostInit = GuestHostInit::default();
    init.set_viewport_width(320.0);
    init.set_viewport_height(200.0);
    init.set_scale_factor(2.0);
    init.set_app_version("0.74.0".to_string());
    let init_json: Vec<u8> = init.encode_json().expect("init json");
    let bad_ptr: i32 = GuestSdkHost::alloc(4, 4);
    assert!(bad_ptr > 0);
    assert!(GuestSdkHost::native_write_bytes(bad_ptr, b"{bad"));
    assert_eq!(
        GuestSdkHost::init_app::<DemoGuestSdkApp>(bad_ptr, 4),
        GUEST_SDK_STATUS_DECODE_ERROR
    );
    assert_eq!(
        GuestSdkHost::init_app::<DemoGuestSdkApp>(0, 4),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::restore_state::<DemoGuestSdkApp>(bad_ptr, 4),
        GUEST_SDK_STATUS_DECODE_ERROR
    );
    assert_eq!(
        GuestSdkHost::restore_state::<DemoGuestSdkApp>(0, 4),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    let init_ptr: i32 = GuestSdkHost::alloc(init_json.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(init_ptr, &init_json));
    assert_eq!(
        GuestSdkHost::init_app::<DemoGuestSdkApp>(init_ptr, init_json.len() as i32),
        GUEST_SDK_STATUS_OK
    );
    let mut ev_bytes: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::Custom {
            channel: "bump".to_string(),
            payload: vec![1, 2, 3],
        },
        &mut ev_bytes,
    )
    .expect("encode event");
    let ev_ptr: i32 = GuestSdkHost::alloc(ev_bytes.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(ev_ptr, &ev_bytes));
    assert_eq!(
        GuestSdkHost::handle_event::<DemoGuestSdkApp>(ev_ptr, ev_bytes.len() as i32),
        GUEST_SDK_STATUS_OK
    );
    assert_eq!(
        GuestSdkHost::handle_event::<DemoGuestSdkApp>(bad_ptr, 4),
        GUEST_SDK_STATUS_DECODE_ERROR
    );
    let ticked: GuestTickOutcome = GuestTickOutcome::unpack_u64(GuestSdkHost::tick_ns::<
        DemoGuestSdkApp,
    >(1_000_000_000, 16_666_666));
    assert!(ticked.needs_render());
    let slot_ptr: i32 = GuestSdkHost::alloc(8, 4);
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(320.0, 200.0, 2.0, slot_ptr, slot_ptr + 4),
        GUEST_RENDER_STATUS_OK as i32
    );
    let dl_ptr: u32 = GuestSdkHost::native_read_u32(slot_ptr).expect("dl ptr");
    let dl_len: u32 = GuestSdkHost::native_read_u32(slot_ptr + 4).expect("dl len");
    let dl_raw: Vec<u8> =
        GuestSdkHost::native_read_bytes(dl_ptr as i32, dl_len as usize).expect("dl bytes");
    let mut decoded_dl: DisplayList = DisplayList::default();
    DisplayListWireCodec::decode_into(&dl_raw, &mut decoded_dl).expect("decode dl");
    assert_eq!(decoded_dl.len(), 2);
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(320.0, 200.0, 2.0, slot_ptr, slot_ptr + 4),
        GUEST_RENDER_STATUS_UNCHANGED as i32
    );
    assert_eq!(
        GuestSdkHost::snapshot_state::<DemoGuestSdkApp>(slot_ptr, slot_ptr + 4),
        GUEST_SDK_STATUS_OK
    );
    let snap_ptr: u32 = GuestSdkHost::native_read_u32(slot_ptr).expect("snap ptr");
    let snap_len: u32 = GuestSdkHost::native_read_u32(slot_ptr + 4).expect("snap len");
    let snap_raw: Vec<u8> =
        GuestSdkHost::native_read_bytes(snap_ptr as i32, snap_len as usize).expect("snap bytes");
    let snap_env: GuestSwapEnvelope =
        GuestSwapEnvelope::decode_bytes(&snap_raw).expect("decode snap");
    assert_eq!(snap_env.get_state_bytes(), b"8:1");
    assert_eq!(snap_env.get_active_streams().len(), 1);
    let restore_env: GuestSwapEnvelope =
        GuestSwapEnvelope::new(1, "0.74.0".to_string(), b"99:2".to_vec(), Vec::new());
    let restore_bytes: Vec<u8> = restore_env.encode_bytes().expect("encode restore");
    let restore_ptr: i32 = GuestSdkHost::alloc(restore_bytes.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(
        restore_ptr,
        &restore_bytes
    ));
    assert_eq!(
        GuestSdkHost::restore_state::<DemoGuestSdkApp>(restore_ptr, restore_bytes.len() as i32),
        GUEST_SDK_STATUS_OK
    );
    let bad_schema: GuestSwapEnvelope =
        GuestSwapEnvelope::new(99, "0.74.0".to_string(), b"1:0".to_vec(), Vec::new());
    let bad_schema_bytes: Vec<u8> = bad_schema.encode_bytes().expect("encode bad schema");
    let bad_schema_ptr: i32 = GuestSdkHost::alloc(bad_schema_bytes.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(
        bad_schema_ptr,
        &bad_schema_bytes
    ));
    assert_eq!(
        GuestSdkHost::restore_state::<DemoGuestSdkApp>(
            bad_schema_ptr,
            bad_schema_bytes.len() as i32
        ),
        GUEST_SDK_STATUS_RESTORE_ERROR
    );
    GuestSdkHost::clear_text_measure_cache();
    let style: TextStyle = TextStyle::default();
    let m1: Size = GuestSdkHost::host_measure_text("Hello Guest ABI v2", &style, 0.0);
    let m2: Size = GuestSdkHost::host_measure_text("Hello Guest ABI v2", &style, 0.0);
    let m_wrap: Size = GuestSdkHost::host_measure_text("Hello Guest ABI v2", &style, 24.0);
    assert_eq!(m1, m2);
    assert!(m_wrap.get_height() > m1.get_height());
    let (cached_len, hits, misses): (usize, u64, u64) = GuestSdkHost::text_measure_cache_stats();
    assert_eq!(cached_len, 2);
    assert_eq!(hits, 1);
    assert_eq!(misses, 2);
    let mut small_cache: GuestTextMeasureCache = GuestTextMeasureCache::new(1);
    assert!(small_cache.is_empty());
    small_cache.clear();
    assert_eq!(small_cache.len(), 0);
    assert!(GuestSdkHost::host_now_unix_ms() > 0);
    assert!(GuestSdkHost::host_now_monotonic_ns() > 0);
    let mut rand_buf: [u8; 16] = [0u8; 16];
    assert!(GuestSdkHost::host_random_fill(&mut rand_buf));
    assert!(GuestSdkHost::host_random_fill(&mut []));
    GuestSdkHost::host_log(1, "sdk-log");
    GuestSdkHost::host_set_cursor(2);
    GuestSdkHost::host_set_ime_rect(Rect::new(1.0, 2.0, 3.0, 4.0));
    assert!(GuestSdkHost::host_push_window_command(b"cmd"));
    GuestSdkHost::host_request_frame_wakeup();
    assert_eq!(GuestSdkHost::host_http_start(b"req"), 0);
    GuestSdkHost::host_http_cancel(1);
    assert_eq!(GuestSdkHost::host_storage_op(b"op"), 0);
    assert_eq!(GuestSdkHost::host_fs_op(b"op"), 0);
    assert_eq!(GuestSdkHost::host_exec_start(b"cmd"), 0);
    GuestSdkHost::host_exec_cancel(1);
    assert_eq!(GuestSdkHost::host_audio_op(b"aud"), 0);
    assert_eq!(GuestSdkHost::host_clipboard_read(), 0);
    assert!(GuestSdkHost::host_notify(b"notif"));
    GuestSdkHost::host_haptic(1);
    assert_eq!(
        GuestSdkHost::host_register_image(1, 1, &[255, 0, 0, 255]),
        0
    );
    GuestSdkHost::host_release_image(1);
    GuestSdkHost::dealloc(bad_ptr, 4, 4);
    GuestSdkHost::dealloc(init_ptr, init_json.len() as i32, 4);
    GuestSdkHost::dealloc(ev_ptr, ev_bytes.len() as i32, 4);
    GuestSdkHost::dealloc(slot_ptr, 8, 4);
    GuestSdkHost::dealloc(restore_ptr, restore_bytes.len() as i32, 4);
    GuestSdkHost::dealloc(bad_schema_ptr, bad_schema_bytes.len() as i32, 4);
    GuestSdkHost::shutdown::<DemoGuestSdkApp>();
    assert_eq!(
        GuestSdkHost::snapshot_state::<DemoGuestSdkApp>(8, 12),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    GuestSdkHost::native_reset();
}

#[test]
fn renderer_render_display_list_executes_software_hardware_dpi_and_skip_paths() {
    let mut dl: DisplayList = DisplayList::default();
    dl.set_viewport(Size::new(160.0, 96.0));
    dl.set_scale_factor(1.0);
    dl.push(DrawCommand::Clear(Color::rgba(12, 18, 28, 255)));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(8.0, 8.0, 144.0, 80.0),
        color: Color::rgba(48, 130, 246, 255),
        radius: CornerRadius::all(10.0),
        border: Border::default(),
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 20.0, 128.0, 24.0),
        text: "Guest Frame".to_string(),
        style: TextStyle::default(),
    });
    let mut sw_renderer: Renderer = Renderer::new(
        PlatformKind::Headless,
        PlatformCapabilities::default(),
        160,
        96,
        RenderConfig::software(),
    );
    let mut params_1x: FrameRenderParams =
        FrameRenderParams::new(Size::new(160.0, 96.0)).with_scale(1.0);
    let _: &mut FrameRenderParams = params_1x
        .set_clear_color(Color::rgba(12, 18, 28, 255))
        .set_damage(DamageRegion::full());
    let stats_1: FrameStats = sw_renderer
        .render_display_list(&dl, &params_1x)
        .expect("software render_display_list 1x");
    assert_eq!(stats_1.get_draw_commands(), 3);
    assert!(stats_1.get_pixels_shaded() > 0);
    assert_eq!(stats_1.get_submit_outcome(), FrameSubmitOutcome::Submitted);
    let mut params_empty: FrameRenderParams =
        FrameRenderParams::new(Size::new(160.0, 96.0)).with_scale(1.0);
    let _: &mut FrameRenderParams = params_empty
        .set_clear_color(Color::rgba(12, 18, 28, 255))
        .set_damage(DamageRegion::default());
    let stats_skip: FrameStats = sw_renderer
        .render_current_display_list(&params_empty)
        .expect("empty damage skip");
    assert_eq!(
        stats_skip.get_submit_outcome(),
        FrameSubmitOutcome::SkippedNoDamage
    );
    let mut params_2x: FrameRenderParams =
        FrameRenderParams::new(Size::new(160.0, 96.0)).with_scale(2.0);
    let _: &mut FrameRenderParams = params_2x
        .set_clear_color(Color::rgba(12, 18, 28, 255))
        .set_damage(DamageRegion::full());
    let stats_2x: FrameStats = sw_renderer
        .render_display_list(&dl, &params_2x)
        .expect("software render_display_list 2x");
    assert_eq!(sw_renderer.get_surface_width(), 320);
    assert_eq!(sw_renderer.get_surface_height(), 192);
    assert!(stats_2x.get_pixels_shaded() > 0);
    let mut hw_renderer: Renderer = Renderer::new(
        PlatformKind::Headless,
        PlatformCapabilities::default(),
        160,
        96,
        RenderConfig::hardware(),
    );
    let hw_stats: FrameStats = hw_renderer
        .render_display_list(&dl, &params_1x)
        .expect("hardware render_display_list");
    assert_eq!(hw_stats.get_draw_commands(), 3);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn app_guest_hot_swap_lifecycle_native_handoff_swap_clipboard_and_trap_rollback() {
    ReactiveRuntime::reset();
    let mut bridge: AppGuestHostBridge = AppGuestHostBridge::default();
    assert!(bridge.now_unix_ms() > 0);
    let _mono: u64 = bridge.now_monotonic_ns();
    let mut bytes: [u8; 8] = [0u8; 8];
    assert_eq!(bridge.random_fill(&mut bytes), 0);
    let measured: Size = bridge.measure_text("Guest Layout", &TextStyle::default(), 0.0);
    let wrapped: Size = bridge.measure_text("Guest Layout Wrapped", &TextStyle::default(), 20.0);
    assert!(measured.get_width() > 0.0);
    assert!(wrapped.get_height() >= measured.get_height());
    let clip_rc: u32 = bridge.clipboard_write("guest-clip");
    assert!(clip_rc == 0 || clip_rc == 1);
    assert_eq!(bridge.open_external_url("https://example.com"), 0);
    assert_eq!(bridge.register_image(0, 1, Vec::new()), 0);
    let img_id: u64 = bridge.register_image(2, 2, vec![255u8; 16]);
    assert!(img_id > 0);
    assert!(bridge.resolve_image(img_id).is_some());
    bridge.release_image(img_id);
    assert!(bridge.resolve_image(img_id).is_none());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(240, 160)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        ctx.view(Style::default().background(Color::rgba(200, 50, 50, 255)))
    });
    let native_stats: FrameStats = app.step_frame().expect("native frame");
    assert!(native_stats.get_pixels_shaded() > 0);
    assert!(!app.is_guest_hot_swap_active());
    let restored_native: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let restored_flag: Rc<Cell<bool>> = Rc::clone(&restored_native);
    app.set_native_state_hooks(
        Rc::new(|| {
            GuestSwapEnvelope::new(
                1,
                "0.74.0".to_string(),
                b"route=/settings".to_vec(),
                Vec::new(),
            )
        }),
        Rc::new(move |env: GuestSwapEnvelope| {
            if env.get_state_bytes() == b"route=/settings" {
                restored_flag.set(true);
            }
            Ok(())
        }),
    );
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    )));
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    assert!(app.guest_hot_swap_manager().is_some());
    let wasm_v1: Vec<u8> =
        build_eb_guest_v2_wasm("0.74.1", Color::rgba(10, 90, 200, 255), false, false);
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_v1, "0.74.1".to_string(), None, None)
        .expect("stage v1");
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        sleep(Duration::from_millis(1));
    }
    let swap1_stats: FrameStats = app.step_frame().expect("swap to v1");
    assert!(app.is_guest_hot_swap_active());
    assert_eq!(swap1_stats.get_draw_commands(), 2);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    app.dispatch_system_event(SystemEvent::ThemeChanged(ThemeMode::Dark));
    let v1_frame2: FrameStats = app.step_frame().expect("v1 second frame");
    assert_eq!(v1_frame2.get_draw_commands(), 2);
    let wasm_unchanged: Vec<u8> =
        build_eb_guest_v2_wasm("0.74.2", Color::rgba(20, 140, 80, 255), false, true);
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_unchanged, "0.74.2".to_string(), None, None)
        .expect("stage v2 unchanged");
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        sleep(Duration::from_millis(1));
    }
    let _: FrameStats = app.step_frame().expect("swap to v2 unchanged");
    let skip_stats: FrameStats = app.step_frame().expect("v2 idle skip");
    assert_eq!(
        skip_stats.get_submit_outcome(),
        FrameSubmitOutcome::SkippedNoDamage
    );
    let wasm_trap: Vec<u8> =
        build_eb_guest_v2_wasm("0.74.3", Color::rgba(255, 0, 0, 255), true, false);
    let mut trap_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = trap_cfg.set_auto_rollback(true);
    let trap_mgr: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(trap_cfg)));
    let trap_init: GuestHostInit = app.build_guest_host_init("0.74.3");
    trap_mgr
        .borrow_mut()
        .load_initial(
            wasm_trap,
            "0.74.3".to_string(),
            None,
            None,
            &trap_init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load trap guest");
    app.enable_guest_hot_swap(Rc::clone(&trap_mgr));
    let fallback_stats: FrameStats = app.step_frame().expect("trap fallback to native");
    assert!(!app.is_guest_hot_swap_active());
    assert!(restored_native.get());
    assert!(fallback_stats.get_pixels_shaded() > 0);
    ReactiveRuntime::reset();
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn release_update_controller_abi_v2_guest_asset_selection_staging_restore_rollback_and_clear() {
    let guest_json: String = json!({
        "tag_name": "v0.75.0",
        "name": "v0.75.0",
        "body": "Full-app guest release",
        "html_url": "https://github.com/euv-dev/euv/releases/tag/v0.75.0",
        "published_at": "2026-12-20T00:00:00Z",
        "prerelease": false,
        "assets": [
            {"name": "euv-0.75.0-guest.wasm", "browser_download_url": "https://example.invalid/guest.wasm", "size": 512, "content_type": "application/wasm"},
            {"name": "euv-0.75.0-dynamic.wasm", "browser_download_url": "https://example.invalid/dynamic.wasm", "size": 64, "content_type": "application/wasm"},
            {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.invalid/SHA256SUMS.txt", "size": 64, "content_type": "text/plain"}
        ]
    })
    .to_string();
    let guest_info: ReleaseInfo = ReleaseInfo::from_github_json(&guest_json).expect("guest json");
    let sel: ReleaseAssetSelection = guest_info.select_assets(&ReleaseTarget::current());
    assert_eq!(
        sel.wasm().map(|a: &ReleaseAsset| a.get_name().as_str()),
        Some("euv-0.75.0-guest.wasm")
    );
    let wasm_v1: Vec<u8> =
        build_eb_guest_v2_wasm("0.75.0", Color::rgba(10, 40, 80, 255), false, false);
    let wasm_v2: Vec<u8> =
        build_eb_guest_v2_wasm("0.75.1", Color::rgba(20, 80, 40, 255), false, false);
    let legacy_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm("Legacy", 1, 0x112233);
    assert!(wasm_exports_symbol(&wasm_v1, GUEST_EXPORT_ABI_VERSION));
    assert!(!wasm_exports_symbol(&legacy_wasm, GUEST_EXPORT_ABI_VERSION));
    assert!(!wasm_exports_symbol(b"not-wasm", GUEST_EXPORT_ABI_VERSION));
    let mut raw_gz: Vec<u8> = vec![
        0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x01,
    ];
    let len_u16: u16 = wasm_v1.len() as u16;
    raw_gz.extend_from_slice(&len_u16.to_le_bytes());
    raw_gz.extend_from_slice(&(!len_u16).to_le_bytes());
    raw_gz.extend_from_slice(&wasm_v1);
    let mut crc: u32 = 0xffff_ffffu32;
    for &byte in wasm_v1.iter() {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask: u32 = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320u32 & mask);
        }
    }
    raw_gz.extend_from_slice(&(!crc).to_le_bytes());
    raw_gz.extend_from_slice(&(wasm_v1.len() as u32).to_le_bytes());
    let extracted_gz: Vec<u8> = extract_wasm_from_payload(&raw_gz).expect("extract raw wasm.gz");
    assert_eq!(extracted_gz, wasm_v1);
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(1);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-guest-updater-test-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(&tmp_dir);
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.74.0".to_string());
    ctrl.set_download_dir(tmp_dir.clone());
    assert_eq!(ctrl.snapshot().effective_version(), "0.74.0");
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    )));
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let store: GuestPersistenceStore = GuestPersistenceStore::new(tmp_dir.clone());
    let sha_v1: String = DynamicCrypto::sha256_hex(&wasm_v1);
    let _: GuestPersistenceMetadata = store
        .record_active("0.75.0", &sha_v1, "", &wasm_v1)
        .expect("record persisted v1");
    let restored: ReleaseUpdateSnapshot = ctrl
        .restore_persisted_app_wasm()
        .expect("restore persisted v1");
    assert!(restored.get_full_app_wasm_active());
    assert_eq!(restored.effective_version(), "0.75.0");
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        sleep(Duration::from_millis(1));
    }
    let init_v1: GuestHostInit = GuestHostInit::default();
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &init_v1,
            Box::new(AppGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit v1");
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_v2, "0.75.1".to_string(), None, None)
        .expect("stage v2");
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            break;
        }
        sleep(Duration::from_millis(1));
    }
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &init_v1,
            Box::new(AppGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit v2");
    let rolled: ReleaseUpdateSnapshot = ctrl.rollback_app_wasm().expect("rollback to warm lkg");
    assert!(rolled.get_full_app_wasm_active());
    assert_eq!(rolled.effective_version(), "0.75.0");
    let to_builtin: ReleaseUpdateSnapshot = ctrl
        .rollback_app_wasm()
        .expect("rollback to builtin when lkg empty");
    assert!(!to_builtin.get_full_app_wasm_active());
    assert_eq!(to_builtin.effective_version(), "0.74.0");
    assert!(ctrl.rollback_app_wasm().is_none());
    let mut newer_ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.76.0".to_string());
    newer_ctrl.set_download_dir(tmp_dir.clone());
    newer_ctrl.bind_guest_hot_swap(Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    ))));
    assert!(newer_ctrl.restore_persisted_app_wasm().is_none());
    ctrl.clear_app_wasm();
    assert!(!ctrl.snapshot().get_full_app_wasm_active());
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
}

#[cfg(not(target_arch = "wasm32"))]
fn build_eb_guest_v2_wasm_custom(version: &str, clear_color: Color, flags: u8) -> Vec<u8> {
    let init_fail: bool = (flags & 0x01) != 0;
    let trap_on_event: bool = (flags & 0x02) != 0;
    let trap_on_tick: bool = (flags & 0x04) != 0;
    let trap_on_render: bool = (flags & 0x08) != 0;
    let unchanged_render: bool = (flags & 0x10) != 0;
    let restore_fail: bool = (flags & 0x20) != 0;
    let tick_needs_render: bool = (flags & 0x40) != 0;
    let mut dl: DisplayList = DisplayList::default();
    dl.set_viewport(Size::new(240.0, 160.0));
    dl.set_scale_factor(1.0);
    dl.push(DrawCommand::Clear(clear_color));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(10.0, 10.0, 220.0, 140.0),
        color: Color::rgba(40, 140, 240, 255),
        radius: CornerRadius::all(8.0),
        border: Border::default(),
    });
    let mut dl_bytes: Vec<u8> = Vec::new();
    let _: Result<(), GuestAbiError> = DisplayListWireCodec::encode(&dl, &mut dl_bytes);
    let snap: GuestSwapEnvelope = GuestSwapEnvelope::new(
        1,
        version.to_string(),
        version.as_bytes().to_vec(),
        Vec::new(),
    );
    let snap_bytes: Vec<u8> = snap.encode_bytes().expect("encode snap");
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut type_sec, 6);
    type_sec.extend_from_slice(&[0x60, 0, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 2, 0x7f, 0x7f, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 3, 0x7f, 0x7f, 0x7f, 0]);
    type_sec.extend_from_slice(&[0x60, 2, 0x7e, 0x7e, 1, 0x7e]);
    type_sec.extend_from_slice(&[0x60, 5, 0x7d, 0x7d, 0x7d, 0x7f, 0x7f, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 0, 0]);
    eb_push_wasm_section(&mut module, 1, &type_sec);
    let func_types: [u8; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut fn_sec: Vec<u8> = Vec::with_capacity(11);
    eb_push_uleb32(&mut fn_sec, func_types.len() as u32);
    fn_sec.extend_from_slice(&func_types);
    eb_push_wasm_section(&mut module, 3, &fn_sec);
    eb_push_wasm_section(&mut module, 5, &[0x01, 0x00, 0x02]);
    let mut glob_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut glob_sec, 1);
    glob_sec.extend_from_slice(&[0x7f, 0x01, 0x41]);
    eb_push_sleb32(&mut glob_sec, 16_384);
    glob_sec.push(0x0b);
    eb_push_wasm_section(&mut module, 6, &glob_sec);
    let exports: [(&str, u8, u32); 11] = [
        (GUEST_EXPORT_MEMORY, 0x02, 0),
        (GUEST_EXPORT_ABI_VERSION, 0x00, 0),
        (GUEST_EXPORT_ALLOC, 0x00, 1),
        (GUEST_EXPORT_DEALLOC, 0x00, 2),
        (GUEST_EXPORT_INIT, 0x00, 3),
        (GUEST_EXPORT_HANDLE_EVENT, 0x00, 4),
        (GUEST_EXPORT_TICK, 0x00, 5),
        (GUEST_EXPORT_RENDER, 0x00, 6),
        (GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 7),
        (GUEST_EXPORT_RESTORE_STATE, 0x00, 8),
        (GUEST_EXPORT_SHUTDOWN, 0x00, 9),
    ];
    let mut exp_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut exp_sec, exports.len() as u32);
    for (name, kind, idx) in exports {
        eb_push_uleb32(&mut exp_sec, name.len() as u32);
        exp_sec.extend_from_slice(name.as_bytes());
        exp_sec.push(kind);
        eb_push_uleb32(&mut exp_sec, idx);
    }
    eb_push_wasm_section(&mut module, 7, &exp_sec);
    let mut bodies: Vec<Vec<u8>> = Vec::with_capacity(10);
    bodies.push(vec![0x00, 0x41, GUEST_APP_ABI_VERSION as u8, 0x0b]);
    bodies.push(vec![
        0x01, 0x01, 0x7f, 0x23, 0x00, 0x21, 0x02, 0x23, 0x00, 0x20, 0x00, 0x41, 0x0f, 0x6a, 0x41,
        0x78, 0x71, 0x6a, 0x24, 0x00, 0x20, 0x02, 0x0b,
    ]);
    bodies.push(vec![0x00, 0x0b]);
    if init_fail {
        bodies.push(vec![0x00, 0x41, 0x01, 0x0b]);
    } else {
        bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    }
    if trap_on_event {
        bodies.push(vec![0x00, 0x00, 0x0b]);
    } else {
        bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    }
    if trap_on_tick {
        bodies.push(vec![0x00, 0x00, 0x0b]);
    } else {
        let tick_flags: u32 = if tick_needs_render {
            GUEST_TICK_FLAG_NEEDS_RENDER
        } else {
            0
        };
        let mut tick_body: Vec<u8> = vec![0x00, 0x42];
        eb_push_sleb64(
            &mut tick_body,
            GuestTickOutcome::new(16, tick_flags).pack_u64() as i64,
        );
        tick_body.push(0x0b);
        bodies.push(tick_body);
    }
    if trap_on_render {
        bodies.push(vec![0x00, 0x00, 0x0b]);
    } else if unchanged_render {
        bodies.push(vec![0x00, 0x41, GUEST_RENDER_STATUS_UNCHANGED as u8, 0x0b]);
    } else {
        let mut render_body: Vec<u8> = vec![0x00, 0x20, 0x03, 0x41];
        eb_push_sleb32(&mut render_body, 4_096);
        render_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x04, 0x41]);
        eb_push_sleb32(&mut render_body, dl_bytes.len() as i32);
        render_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00, 0x0b]);
        bodies.push(render_body);
    }
    let mut snap_body: Vec<u8> = vec![0x00, 0x20, 0x00, 0x41];
    eb_push_sleb32(&mut snap_body, 1_024);
    snap_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x01, 0x41]);
    eb_push_sleb32(&mut snap_body, snap_bytes.len() as i32);
    snap_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00, 0x0b]);
    bodies.push(snap_body);
    if restore_fail {
        bodies.push(vec![0x00, 0x41, 0x01, 0x0b]);
    } else {
        bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    }
    bodies.push(vec![0x00, 0x0b]);
    let mut code_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut code_sec, bodies.len() as u32);
    for body in bodies {
        eb_push_uleb32(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(&body);
    }
    eb_push_wasm_section(&mut module, 10, &code_sec);
    let mut data_sec: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut data_sec, 2);
    data_sec.extend_from_slice(&[0x00, 0x41]);
    eb_push_sleb32(&mut data_sec, 1_024);
    data_sec.push(0x0b);
    eb_push_uleb32(&mut data_sec, snap_bytes.len() as u32);
    data_sec.extend_from_slice(&snap_bytes);
    data_sec.extend_from_slice(&[0x00, 0x41]);
    eb_push_sleb32(&mut data_sec, 4_096);
    data_sec.push(0x0b);
    eb_push_uleb32(&mut data_sec, dl_bytes.len() as u32);
    data_sec.extend_from_slice(&dl_bytes);
    eb_push_wasm_section(&mut module, 11, &data_sec);
    module
}

#[cfg(not(target_arch = "wasm32"))]
fn wait_eb_guest_staged(mgr_rc: &Rc<RefCell<GuestHotSwapManager>>) -> bool {
    for _ in 0..3000 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            return true;
        }
        sleep(Duration::from_millis(1));
    }
    mgr_rc.borrow().has_staged_ready()
}

#[cfg(not(target_arch = "wasm32"))]
fn run_eb_mock_gpu_guest_frame(
    gpu_mode_val: u8,
    fb_fail_val: bool,
    render_cfg: RenderConfig,
) -> Result<FrameStats, PlatformError> {
    let mock_plat: EbMockGpuPlatform = EbMockGpuPlatform {
        inner: HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default()),
        gpu_mode: Rc::new(Cell::new(gpu_mode_val)),
        fb_fail: Rc::new(Cell::new(fb_fail_val)),
    };
    let mut gpu_cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = gpu_cfg
        .get_mut_window()
        .set_size(240, 160)
        .set_render(render_cfg);
    let mut gpu_app: App = App::with_platform(gpu_cfg, Box::new(mock_plat)).expect("mock gpu app");
    let gpu_mgr: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default()),
    ));
    let wasm_gpu: Vec<u8> =
        build_eb_guest_v2_wasm_custom("0.74.6", Color::rgba(15, 35, 55, 255), 0x40);
    let gpu_init: GuestHostInit = gpu_app.build_guest_host_init("0.74.6");
    gpu_mgr
        .borrow_mut()
        .load_initial(
            wasm_gpu,
            "0.74.6".to_string(),
            None,
            None,
            &gpu_init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load gpu guest");
    gpu_app.enable_guest_hot_swap(Rc::clone(&gpu_mgr));
    gpu_app.step_frame()
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn app_guest_runner_platform_inits_event_traps_render_paths_and_gpu_present_recovery() {
    ReactiveRuntime::reset();
    let platform_cases: [(PlatformKind, &str); 11] = [
        (PlatformKind::MacOs, GUEST_PLAT_MACOS),
        (PlatformKind::Windows, GUEST_PLAT_WINDOWS),
        (PlatformKind::Linux, GUEST_PLAT_LINUX),
        (PlatformKind::Android, GUEST_PLAT_ANDROID),
        (PlatformKind::Ios, GUEST_PLAT_IOS),
        (PlatformKind::IpadOs, GUEST_PLAT_IPADOS),
        (PlatformKind::Web, GUEST_PLAT_WEB),
        (PlatformKind::HarmonyOs, GUEST_PLAT_HARMONYOS),
        (PlatformKind::Wearable, GUEST_PLAT_WEARABLE),
        (PlatformKind::Headless, GUEST_PLAT_HEADLESS),
        (PlatformKind::Terminal, GUEST_PLAT_OTHER),
    ];
    for (kind, expected_name) in platform_cases {
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut WindowConfig = cfg
            .get_mut_window()
            .set_size(240, 160)
            .set_render(RenderConfig::software());
        let backend: HeadlessPlatform =
            HeadlessPlatform::emulating(kind, 2.0, SafeAreaInsets::default());
        let app: App = App::with_platform(cfg, Box::new(backend)).expect("emulated app");
        let init_desc: GuestHostInit = app.build_guest_host_init("0.74.0");
        assert_eq!(init_desc.get_platform_name(), expected_name);
    }
    let mut bridge: AppGuestHostBridge = AppGuestHostBridge::new();
    assert_eq!(bridge.open_external_url(""), 1);
    assert_eq!(bridge.open_external_url("javascript:alert(1)"), 1);
    assert_eq!(bridge.register_image(2, 0, Vec::new()), 0);
    assert_eq!(bridge.register_image(2, 2, vec![0u8; 4]), 0);
    let nan_size: Size = bridge.measure_text("", &TextStyle::default(), f32::NAN);
    assert_eq!(nan_size.get_width(), 0.0);
    let wide_size: Size = bridge.measure_text("hi", &TextStyle::default(), 400.0);
    assert!(wide_size.get_width() > 0.0);
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(1);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-guest-runner-cov-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(&tmp_dir);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(240, 160)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        ctx.view(Style::default().background(Color::rgba(20, 40, 60, 255)))
    });
    let _: FrameStats = app.step_frame().expect("native warmup");
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    let _: FrameStats = app.step_frame().expect("settle focus");
    let restore_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let restore_flag: Rc<Cell<u32>> = Rc::clone(&restore_hits);
    app.set_native_state_hooks(
        Rc::new(|| {
            GuestSwapEnvelope::new(1, "0.74.0".to_string(), b"native-snap".to_vec(), Vec::new())
        }),
        Rc::new(move |_env: GuestSwapEnvelope| {
            restore_flag.set(restore_flag.get().saturating_add(1));
            Ok(())
        }),
    );
    let store: GuestPersistenceStore = GuestPersistenceStore::new(tmp_dir.clone());
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default()).with_persistence(store),
    ));
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    let _: bool = app.has_pending_work();
    let wasm_clean: Vec<u8> =
        build_eb_guest_v2_wasm_custom("0.74.1", Color::rgba(10, 20, 30, 255), 0x00);
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_clean, "0.74.1".to_string(), None, None)
        .expect("stage clean guest");
    assert!(wait_eb_guest_staged(&mgr_rc));
    assert!(app.has_pending_work());
    app.dispatch_window_event(WindowEvent::Focused(wid, false));
    assert!(mgr_rc.borrow().buffered_event_count() >= 1);
    let _: FrameStats = app.step_frame().expect("swap clean guest");
    assert!(app.is_guest_hot_swap_active());
    let _: bool = app.has_pending_work();
    {
        let _borrowed: RefMut<'_, GuestHotSwapManager> = mgr_rc.borrow_mut();
        let _: bool = app.has_pending_work();
    }
    let wasm_ev_trap: Vec<u8> =
        build_eb_guest_v2_wasm_custom("0.74.1-trap", Color::rgba(10, 20, 30, 255), 0x02);
    let mut trap_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = trap_cfg.set_auto_rollback(true);
    let ev_trap_mgr: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(trap_cfg)
            .with_persistence(GuestPersistenceStore::new(tmp_dir.clone())),
    ));
    let ev_trap_init: GuestHostInit = app.build_guest_host_init("0.74.1-trap");
    ev_trap_mgr
        .borrow_mut()
        .load_initial(
            wasm_ev_trap,
            "0.74.1-trap".to_string(),
            None,
            None,
            &ev_trap_init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load ev trap guest");
    app.enable_guest_hot_swap(Rc::clone(&ev_trap_mgr));
    assert!(app.is_guest_hot_swap_active());
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    assert!(!app.is_guest_hot_swap_active());
    assert!(restore_hits.get() >= 1);
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    mgr_rc.borrow_mut().active = None;
    let wasm_restore_fail: Vec<u8> =
        build_eb_guest_v2_wasm_custom("0.74.2", Color::rgba(30, 50, 70, 255), 0x60);
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_restore_fail, "0.74.2".to_string(), None, None)
        .expect("stage restore fail");
    assert!(wait_eb_guest_staged(&mgr_rc));
    let _: FrameStats = app.step_frame().expect("restore fail fallback");
    assert!(!app.is_guest_hot_swap_active());
    assert!(restore_hits.get() >= 1);
    let wasm_init_fail: Vec<u8> =
        build_eb_guest_v2_wasm_custom("0.74.3", Color::rgba(40, 60, 80, 255), 0x41);
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_init_fail, "0.74.3".to_string(), None, None)
        .expect("stage init fail");
    assert!(wait_eb_guest_staged(&mgr_rc));
    let _: FrameStats = app.step_frame().expect("init fail stays native");
    assert!(!app.is_guest_hot_swap_active());
    let wasm_render_unchanged: Vec<u8> =
        build_eb_guest_v2_wasm_custom("0.74.4", Color::rgba(50, 70, 90, 255), 0x50);
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_render_unchanged, "0.74.4".to_string(), None, None)
        .expect("stage render unchanged");
    assert!(wait_eb_guest_staged(&mgr_rc));
    let _: FrameStats = app.step_frame().expect("swap render unchanged");
    let skip_render: FrameStats = app.step_frame().expect("render returns unchanged");
    assert_eq!(
        skip_render.get_submit_outcome(),
        FrameSubmitOutcome::SkippedNoDamage
    );
    let wasm_render_trap: Vec<u8> =
        build_eb_guest_v2_wasm_custom("0.74.5", Color::rgba(60, 80, 100, 255), 0x48);
    let mut rtrap_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = rtrap_cfg.set_auto_rollback(true);
    let rtrap_mgr: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(rtrap_cfg)));
    let rtrap_init: GuestHostInit = app.build_guest_host_init("0.74.5");
    rtrap_mgr
        .borrow_mut()
        .load_initial(
            wasm_render_trap,
            "0.74.5".to_string(),
            None,
            None,
            &rtrap_init,
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load render trap");
    app.enable_guest_hot_swap(Rc::clone(&rtrap_mgr));
    let _: FrameStats = app.step_frame().expect("render trap fallback");
    assert!(!app.is_guest_hot_swap_active());
    let direct_ok: FrameStats =
        run_eb_mock_gpu_guest_frame(0, false, RenderConfig::hardware_direct())
            .expect("direct gpu ok");
    assert_eq!(
        direct_ok.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
    let fallback_not_presented: FrameStats =
        run_eb_mock_gpu_guest_frame(1, false, RenderConfig::hardware_direct())
            .expect("gpu not presented recovers software");
    assert_eq!(
        fallback_not_presented.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
    let fallback_surface_err: FrameStats =
        run_eb_mock_gpu_guest_frame(2, false, RenderConfig::hardware_direct())
            .expect("gpu surface err recovers software");
    assert_eq!(
        fallback_surface_err.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
    let gpu_other_err: Result<FrameStats, PlatformError> =
        run_eb_mock_gpu_guest_frame(3, false, RenderConfig::hardware_direct());
    assert!(matches!(gpu_other_err, Err(PlatformError::Unsupported(_))));
    let gpu_fb_fail_err: Result<FrameStats, PlatformError> =
        run_eb_mock_gpu_guest_frame(1, true, RenderConfig::hardware_direct());
    assert!(matches!(
        gpu_fb_fail_err,
        Err(PlatformError::SurfaceError(_))
    ));
    let sw_fb_fail_err: Result<FrameStats, PlatformError> =
        run_eb_mock_gpu_guest_frame(0, true, RenderConfig::software());
    assert!(matches!(
        sw_fb_fail_err,
        Err(PlatformError::SurfaceError(_))
    ));
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    ReactiveRuntime::reset();
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn release_updater_full_app_wasm_ready_lkg_restore_rollback_clear_and_export_parser_edges() {
    assert!(!wasm_exports_symbol(
        &[0x00, 0x61, 0x73, 0x6d, 0x02, 0x00, 0x00, 0x00],
        GUEST_EXPORT_ABI_VERSION
    ));
    assert!(!wasm_exports_symbol(
        &[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 7, 0x80],
        GUEST_EXPORT_ABI_VERSION
    ));
    assert!(!wasm_exports_symbol(
        &[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 7, 50, 0x00],
        GUEST_EXPORT_ABI_VERSION
    ));
    assert!(!wasm_exports_symbol(
        &[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 7, 1, 0x80],
        GUEST_EXPORT_ABI_VERSION
    ));
    assert!(!wasm_exports_symbol(
        &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 7, 2, 1, 0x80
        ],
        GUEST_EXPORT_ABI_VERSION
    ));
    assert!(!wasm_exports_symbol(
        &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 7, 3, 1, 10, b'a'
        ],
        GUEST_EXPORT_ABI_VERSION
    ));
    assert!(!wasm_exports_symbol(
        &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 7, 3, 1, 1, b'a'
        ],
        GUEST_EXPORT_ABI_VERSION
    ));
    assert!(!wasm_exports_symbol(
        &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 7, 5, 1, 1, b'a', 0x00, 0x80
        ],
        GUEST_EXPORT_ABI_VERSION
    ));
    assert!(!wasm_exports_symbol(
        &[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0, 1, 0x00],
        GUEST_EXPORT_ABI_VERSION
    ));
    let mut mixed_exp_wasm: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut exp_payload: Vec<u8> = Vec::new();
    eb_push_uleb32(&mut exp_payload, 2);
    eb_push_uleb32(&mut exp_payload, 2);
    exp_payload.extend_from_slice(&[0xff, 0xfe]);
    exp_payload.push(0x00);
    eb_push_uleb32(&mut exp_payload, 0);
    eb_push_uleb32(&mut exp_payload, GUEST_EXPORT_ABI_VERSION.len() as u32);
    exp_payload.extend_from_slice(GUEST_EXPORT_ABI_VERSION.as_bytes());
    exp_payload.push(0x00);
    eb_push_uleb32(&mut exp_payload, 1);
    eb_push_wasm_section(&mut mixed_exp_wasm, 7, &exp_payload);
    assert!(wasm_exports_symbol(
        &mixed_exp_wasm,
        GUEST_EXPORT_ABI_VERSION
    ));
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(2);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-updater-cov-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(&tmp_dir);
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.74.0".to_string());
    ctrl.set_download_dir(tmp_dir.clone());
    assert!(ctrl.restore_persisted_app_wasm().is_none());
    assert!(ctrl.rollback_app_wasm().is_none());
    let wasm_v1: Vec<u8> =
        build_eb_guest_v2_wasm("0.75.0", Color::rgba(10, 20, 30, 255), false, false);
    let wasm_v2: Vec<u8> =
        build_eb_guest_v2_wasm("0.75.1", Color::rgba(30, 40, 50, 255), false, false);
    let sha_v1: String = DynamicCrypto::sha256_hex(&wasm_v1);
    let sha_v2: String = DynamicCrypto::sha256_hex(&wasm_v2);
    let store: GuestPersistenceStore = GuestPersistenceStore::new(tmp_dir.clone());
    let _: GuestPersistenceMetadata = store
        .record_active("0.75.0", &sha_v1, "", &wasm_v1)
        .expect("record v1");
    store.confirm_healthy(&sha_v1).expect("confirm v1");
    let _: GuestPersistenceMetadata = store
        .record_active("0.75.1", &sha_v2, "", &wasm_v2)
        .expect("record v2");
    fs::write(store.active_wasm_path(), b"corrupt-active").expect("corrupt active");
    let mut lkg_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = lkg_cfg.set_auto_rollback(true);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> =
        Rc::new(RefCell::new(GuestHotSwapManager::new(lkg_cfg)));
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    mgr_rc.borrow_mut().persistence = None;
    let lkg_snap: ReleaseUpdateSnapshot = ctrl
        .restore_persisted_app_wasm()
        .expect("restore lkg fallback");
    assert!(lkg_snap.get_full_app_wasm_active());
    assert!(lkg_snap.get_detail().contains("Restored LKG full-app"));
    {
        let _hold: RefMut<'_, GuestHotSwapManager> = mgr_rc.borrow_mut();
        assert!(ctrl.restore_persisted_app_wasm().is_none());
    }
    assert!(wait_eb_guest_staged(&mgr_rc));
    let init_v1: GuestHostInit = GuestHostInit::default();
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &init_v1,
            Box::new(AppGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit lkg v1");
    let (tx, rx): (
        mpsc::Sender<ReleaseUpdateEvent>,
        mpsc::Receiver<ReleaseUpdateEvent>,
    ) = mpsc::channel();
    ctrl.rx = Some(rx);
    let wasm_v2_clean: Vec<u8> =
        build_eb_guest_v2_wasm("0.75.2", Color::rgba(35, 45, 55, 255), false, false);
    tx.send(ReleaseUpdateEvent::WasmReady {
        version: "0.75.2".to_string(),
        asset_name: "euv-0.75.2-guest.wasm".to_string(),
        local_path: tmp_dir.join("v2.wasm").to_string_lossy().into_owned(),
        wasm_bytes: wasm_v2_clean,
        sha256_verified: true,
    })
    .expect("send wasm ready ok");
    let staged_snap: ReleaseUpdateSnapshot = ctrl
        .poll(None, RELEASE_HOT_UPDATE_SLOT)
        .expect("poll wasm ready ok");
    assert_eq!(staged_snap.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert!(staged_snap.get_full_app_wasm_active());
    assert!(wait_eb_guest_staged(&mgr_rc));
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &init_v1,
            Box::new(AppGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit v2 so lkg stack non-empty");
    tx.send(ReleaseUpdateEvent::WasmReady {
        version: "0.75.3".to_string(),
        asset_name: "euv-0.75.3-guest.wasm".to_string(),
        local_path: tmp_dir.join("v3.wasm").to_string_lossy().into_owned(),
        wasm_bytes: wasm_v2.clone(),
        sha256_verified: true,
    })
    .expect("send wasm ready busy");
    {
        let _hold: RefMut<'_, GuestHotSwapManager> = mgr_rc.borrow_mut();
        let busy_snap: ReleaseUpdateSnapshot = ctrl
            .poll(None, RELEASE_HOT_UPDATE_SLOT)
            .expect("poll while borrowed");
        assert_eq!(busy_snap.get_phase(), ReleaseUpdatePhase::Failed);
        assert_eq!(busy_snap.get_error(), UPDATER_ERR_GUEST_STAGE_FAILED);
    }
    let (_keep_stage_tx, busy_stage_rx): GuestStagingChannel = mpsc::channel();
    mgr_rc.borrow_mut().staging_rx = Some(busy_stage_rx);
    tx.send(ReleaseUpdateEvent::WasmReady {
        version: "0.75.4".to_string(),
        asset_name: "euv-0.75.4-guest.wasm".to_string(),
        local_path: tmp_dir.join("v4.wasm").to_string_lossy().into_owned(),
        wasm_bytes: wasm_v2,
        sha256_verified: true,
    })
    .expect("send wasm ready already staging");
    let q_snap: ReleaseUpdateSnapshot = ctrl
        .poll(None, RELEASE_HOT_UPDATE_SLOT)
        .expect("poll already staging");
    assert_eq!(q_snap.get_phase(), ReleaseUpdatePhase::Failed);
    assert!(q_snap.get_error().contains(UPDATER_ERR_GUEST_STAGE_FAILED));
    mgr_rc.borrow_mut().staging_rx = None;
    ctrl.clear_app_wasm();
    assert!(!ctrl.snapshot().get_full_app_wasm_active());
    assert_eq!(mgr_rc.borrow().lkg_depth(), 0);
    ctrl.snapshot.set_full_app_wasm_active(true);
    let cleared_from_flag: ReleaseUpdateSnapshot =
        ctrl.rollback_app_wasm().expect("rollback clears flag");
    assert!(!cleared_from_flag.get_full_app_wasm_active());
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn guest_sdk_host_cache_eviction_arena_bounds_type_mismatch_and_publish_errors() {
    let default_cache: GuestTextMeasureCache = GuestTextMeasureCache::default();
    assert!(default_cache.is_empty());
    let mut tiny_cache: GuestTextMeasureCache = GuestTextMeasureCache::new(0);
    let k1: GuestTextMeasureKey = GuestTextMeasureCache::key_for("alpha", &[1, 2], f32::NAN);
    let k2: GuestTextMeasureKey = GuestTextMeasureCache::key_for("beta", &[1, 2], 120.0);
    assert!(tiny_cache.get(k1).is_none());
    tiny_cache.insert(k1, Size::new(10.0, 14.0));
    tiny_cache.insert(k1, Size::new(12.0, 14.0));
    assert_eq!(tiny_cache.get(k1), Some(Size::new(12.0, 14.0)));
    tiny_cache.insert(k2, Size::new(20.0, 14.0));
    assert_eq!(tiny_cache.len(), 1);
    assert!(tiny_cache.get(k1).is_none());
    assert_eq!(tiny_cache.get(k2), Some(Size::new(20.0, 14.0)));
    let (hits, misses): (u64, u64) = tiny_cache.stats();
    assert_eq!(hits, 2);
    assert_eq!(misses, 2);
    let mut arena: GuestNativeArena = GuestNativeArena::new();
    assert!(arena.alloc(4, 0).is_none());
    assert!(arena.alloc(4, 3).is_none());
    assert!(arena.alloc(4, GUEST_SDK_MAX_ALIGN * 2).is_none());
    let p1: u32 = arena.alloc(1, 1).expect("alloc 1");
    let p2: u32 = arena.alloc(4, 8).expect("alloc aligned 8");
    assert_eq!(p2 % 8, 0);
    assert!(!arena.write_bytes(0, b"a"));
    assert!(!arena.write_bytes(u32::MAX, b"ab"));
    assert!(!arena.write_bytes(p2, &[0u8; 64]));
    assert_eq!(arena.read_bytes(0, 0), Some(&[][..]));
    assert!(arena.read_bytes(0, 4).is_none());
    assert!(arena.read_bytes(p2, 64).is_none());
    assert!(arena.write_u32(p2, 0x1234_5678));
    assert_eq!(arena.read_u32(p2), Some(0x1234_5678));
    assert!(arena.read_u32(0).is_none());
    arena.dealloc(p1);
    arena.dealloc(p2);
    arena.reset();
    GuestSdkHost::native_reset();
    assert!(!GuestSdkHost::native_write_bytes(0, b"x"));
    assert!(!GuestSdkHost::native_write_bytes(-1, b"x"));
    assert_eq!(GuestSdkHost::native_read_bytes(0, 0), Some(Vec::new()));
    assert!(GuestSdkHost::native_read_bytes(0, 4).is_none());
    assert!(GuestSdkHost::native_read_bytes(-1, 4).is_none());
    assert!(GuestSdkHost::native_read_u32(0).is_none());
    assert!(GuestSdkHost::native_read_u32(-1).is_none());
    assert_eq!(
        GuestSdkHost::init_app::<DemoGuestSdkApp>(0, 0),
        GUEST_SDK_STATUS_DECODE_ERROR
    );
    let mut ev_bytes: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::Custom {
            channel: "ping".to_string(),
            payload: Vec::new(),
        },
        &mut ev_bytes,
    )
    .expect("encode ping");
    let ev_ptr: i32 = GuestSdkHost::alloc(ev_bytes.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(ev_ptr, &ev_bytes));
    assert_eq!(
        GuestSdkHost::handle_event::<DemoGuestSdkApp>(ev_ptr, ev_bytes.len() as i32),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    let env_ok: GuestSwapEnvelope =
        GuestSwapEnvelope::new(1, "0.74.0".to_string(), b"5:0".to_vec(), Vec::new());
    let env_bytes: Vec<u8> = env_ok.encode_bytes().expect("encode env");
    let env_ptr: i32 = GuestSdkHost::alloc(env_bytes.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(env_ptr, &env_bytes));
    assert_eq!(
        GuestSdkHost::restore_state::<DemoGuestSdkApp>(env_ptr, env_bytes.len() as i32),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    let init_json: Vec<u8> = GuestHostInit::default().encode_json().expect("init json");
    let init_ptr: i32 = GuestSdkHost::alloc(init_json.len() as i32, 4);
    assert!(GuestSdkHost::native_write_bytes(init_ptr, &init_json));
    assert_eq!(
        GuestSdkHost::init_app::<DemoGuestSdkApp>(init_ptr, init_json.len() as i32),
        GUEST_SDK_STATUS_OK
    );
    assert_eq!(
        GuestSdkHost::handle_event::<AltGuestSdkApp>(ev_ptr, ev_bytes.len() as i32),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    let wrong_tick: GuestTickOutcome =
        GuestTickOutcome::unpack_u64(GuestSdkHost::tick::<AltGuestSdkApp>(f32::NAN, f64::NAN, 0));
    assert_eq!(wrong_tick.get_flags(), 0);
    assert_eq!(
        GuestSdkHost::render::<AltGuestSdkApp>(100.0, 100.0, 1.0, 8, 12),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    assert_eq!(
        GuestSdkHost::snapshot_state::<AltGuestSdkApp>(8, 12),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    assert_eq!(
        GuestSdkHost::restore_state::<AltGuestSdkApp>(env_ptr, env_bytes.len() as i32),
        GUEST_SDK_STATUS_NOT_INITIALIZED
    );
    GuestSdkHost::shutdown::<AltGuestSdkApp>();
    let clamped_tick: GuestTickOutcome =
        GuestTickOutcome::unpack_u64(GuestSdkHost::tick::<DemoGuestSdkApp>(-1.0, -5.0, 0));
    assert!(clamped_tick.needs_render());
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(f32::NAN, 100.0, 1.0, 8, 12),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(100.0, -1.0, 1.0, 8, 12),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(100.0, 100.0, f32::NAN, 8, 12),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::render::<DemoGuestSdkApp>(100.0, 100.0, 1.0, 0, 12),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::snapshot_state::<DemoGuestSdkApp>(0, 12),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    assert_eq!(
        GuestSdkHost::snapshot_state::<DemoGuestSdkApp>(999_999, 999_999),
        GUEST_SDK_STATUS_INVALID_ARGS
    );
    let _clip_ok: bool = GuestSdkHost::host_clipboard_write("sdk-clip");
    assert!(GuestSdkHost::host_open_external_url("https://example.com"));
    assert!(!GuestSdkHost::host_open_external_url("javascript:alert(1)"));
    GuestSdkHost::shutdown::<DemoGuestSdkApp>();
    GuestSdkHost::native_reset();
}

#[test]
fn platform_kind_is_mobile_is_desktop_is_web_exhaustive_matrix() {
    let cases: [(PlatformKind, bool, bool, bool); 14] = [
        (PlatformKind::Ios, true, false, false),
        (PlatformKind::IpadOs, true, false, false),
        (PlatformKind::Android, true, false, false),
        (PlatformKind::HarmonyOs, true, false, false),
        (PlatformKind::Wearable, true, false, false),
        (PlatformKind::MacOs, false, true, false),
        (PlatformKind::Windows, false, true, false),
        (PlatformKind::Linux, false, true, false),
        (PlatformKind::Web, false, false, true),
        (PlatformKind::MiniApp, false, false, true),
        (PlatformKind::QuickApp, false, false, true),
        (PlatformKind::Terminal, false, false, false),
        (PlatformKind::TerminalCli, false, false, false),
        (PlatformKind::Headless, false, false, false),
    ];
    for (kind, exp_mobile, exp_desktop, exp_web) in cases {
        assert_eq!(kind.is_mobile(), exp_mobile);
        assert_eq!(kind.is_desktop(), exp_desktop);
        assert_eq!(kind.is_web(), exp_web);
    }
}

#[test]
fn system_back_focused_input_and_single_emit_across_harmony_wearable_quickapp() {
    reset_reactive_runtime();
    let (mut app, wid): (App, WindowId) = headless_test_app();
    let input_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_slot: Rc<Cell<NodeId>> = Rc::clone(&input_cell);
    let custom_key_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let custom_key_flag: Rc<Cell<u32>> = Rc::clone(&custom_key_hits);
    let guarded_input_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let guarded_input_slot: Rc<Cell<NodeId>> = Rc::clone(&guarded_input_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0)),
        );
        let inp: NodeId = ctx.input(
            InputNodeState::new(
                "hello world".to_string(),
                "type...".to_string(),
                11,
                false,
                false,
                false,
            ),
            Style::default(),
        );
        input_slot.set(inp);
        ctx.append(root, inp);
        let guarded: NodeId = ctx.input(
            InputNodeState::new(
                "guarded".to_string(),
                "type...".to_string(),
                7,
                false,
                false,
                false,
            ),
            Style::default(),
        );
        ctx.on_key(guarded, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::KeyDown(KeyCode::Escape, _)) {
                custom_key_flag.set(custom_key_flag.get().saturating_add(1));
            }
        });
        guarded_input_slot.set(guarded);
        ctx.append(root, guarded);
        root
    });
    let _: FrameStats = app.step_frame().expect("mount input frame");
    let inp_id: NodeId = input_cell.get();
    let guarded_id: NodeId = guarded_input_cell.get();
    let back_sig: Signal<u64> = app.get_context().get_system_back();
    let base_back: u64 = back_sig.get_untracked();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            drop(tree.update_focus(Some(inp_id)));
            if let Some(node) = tree.get_node_mut(inp_id)
                && let NodeKind::Input(st) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = st.set_preedit("ni".to_string());
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    assert_eq!(back_sig.get_untracked(), base_back);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(inp_id)
                && let NodeKind::Input(st) = node.get_mut_kind()
            {
                st.select_all();
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    assert_eq!(back_sig.get_untracked(), base_back);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    assert_eq!(back_sig.get_untracked(), base_back + 1);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            drop(tree.update_focus(Some(inp_id)));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    assert_eq!(back_sig.get_untracked(), base_back + 2);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            drop(tree.update_focus(Some(guarded_id)));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    assert_eq!(custom_key_hits.get(), 1);
    assert_eq!(back_sig.get_untracked(), base_back + 2);
    let mut harmony: HarmonyPlatform = HarmonyPlatform::default();
    let _: WindowState = harmony
        .create_window(&WindowConfig::default())
        .expect("harmony window");
    let h_evs: Vec<WindowEvent> = harmony.handle_lifecycle_hook(HarmonyLifecycleHook::OnBackPress);
    assert_eq!(h_evs.len(), 1);
    assert!(matches!(
        h_evs[0],
        WindowEvent::System(SystemEvent::BackPressed)
    ));
    let mut watch: WearablePlatform = WearablePlatform::default();
    let _: WindowState = watch
        .create_window(&WindowConfig::default())
        .expect("watch window");
    let w_evs: Vec<WindowEvent> =
        watch.handle_hardware_gesture(WearableHardwareGesture::SideButtonPress);
    assert_eq!(w_evs.len(), 1);
    assert!(matches!(
        w_evs[0],
        WindowEvent::System(SystemEvent::BackPressed)
    ));
    let mut quickapp: QuickAppPlatform = QuickAppPlatform::default();
    let _: WindowState = quickapp
        .create_window(&WindowConfig::default())
        .expect("quickapp window");
    let q_evs: Vec<WindowEvent> =
        quickapp.handle_lifecycle_hook(QuickAppLifecycleHook::OnBackPress);
    assert_eq!(q_evs.len(), 1);
    assert!(matches!(
        q_evs[0],
        WindowEvent::System(SystemEvent::BackPressed)
    ));
    reset_reactive_runtime();
}

#[test]
fn stress_uncapped_fps_ceiling_and_immediate_zero_cpu_idle() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let mut rcfg: RenderConfig = RenderConfig::software();
    let _: &mut RenderConfig = rcfg.set_present_mode(PresentMode::Immediate);
    win.set_size(320, 200).set_render(rcfg.with_max_fps(None));
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default())
            .with_refresh_rate_hz(120.0);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("uncapped macos app");
    let tick_sig: Signal<u32> = Signal::new(0);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0)),
        );
        let box_node: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(40.0))
                .background(Color::rgb(40, 120, 220)),
        );
        ctx.append(root, box_node);
        let ctx_eff: Context = ctx.clone();
        let _: Effect = Effect::new(move || {
            let v: u32 = tick_sig.get();
            ctx_eff.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(n) = tree.get_node_mut(box_node) {
                        let c: u8 = ((v * 7) % 250) as u8;
                        let _: &mut PaintStyle = n
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(Color::rgb(c, 120, 220)));
                        tree.mark_dirty(box_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        root
    });
    let wid: WindowId = app.get_window_state().get_id();
    app.get_mut_command_queue()
        .push(WindowCommand::SetTitle(wid, "Uncapped".to_string()));
    let _: FrameStats = app.step_frame().expect("warmup frame");
    let mut submitted_count: u32 = 0;
    for step in 1..=60u32 {
        let _: bool = tick_sig.set(step);
        let stats: FrameStats = app.step_frame().expect("uncapped animated frame");
        if stats.get_submit_outcome() == FrameSubmitOutcome::Submitted {
            submitted_count += 1;
        }
    }
    assert!(submitted_count >= 55);
    let idle_stats: FrameStats = app.step_frame().expect("idle settle frame");
    assert_eq!(
        idle_stats.get_submit_outcome(),
        FrameSubmitOutcome::SkippedNoDamage
    );
    app.set_present_mode(PresentMode::VSync);
    let _: bool = tick_sig.set(61);
    let vsync_stats: FrameStats = app.step_frame().expect("vsync frame");
    assert_eq!(
        vsync_stats.get_submit_outcome(),
        FrameSubmitOutcome::Submitted
    );
    let mut driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Headless);
    assert!(!driver.should_attach_presented_handler());
    assert!(!driver.needs_drawable_resize(0, 200));
    assert!(driver.needs_drawable_resize(320, 200));
    driver.cached_drawable_dims = (320, 200);
    assert!(!driver.needs_drawable_resize(320, 200));
    assert!(driver.needs_drawable_resize(640, 400));
    driver.set_display_sync_enabled(true);
    assert!(driver.should_attach_presented_handler());
    driver.set_display_sync_enabled(false);
    assert!(!driver.should_attach_presented_handler());
    driver.set_present_with_transaction(true);
    assert!(driver.should_attach_presented_handler());
    driver.attach_metal_layer(0);
    assert_eq!(driver.get_cached_drawable_dims(), (0, 0));
    reset_reactive_runtime();
}

#[test]
fn software_vs_gpu_option_s_direct_blend_and_5tap_fxaa_parity() {
    let mut fb: Framebuffer = Framebuffer::allocate(16, 4);
    fb.clear(Color::rgb(0, 0, 0));
    fb.fill_span_linear(0, 8, 0, Color::rgba(255, 255, 255, 128));
    let span_px: Color = fb.get_pixel(2, 0).expect("span pixel");
    assert!(span_px.get_red().abs_diff(128) <= 1);
    assert!(span_px.get_green().abs_diff(128) <= 1);
    assert!(span_px.get_blue().abs_diff(128) <= 1);
    fb.blend_pixel_linear_dithered(1, 1, Color::rgba(255, 255, 255, 128), 0.0);
    let d_px: Color = fb.get_pixel(1, 1).expect("dithered pixel");
    assert!(d_px.get_red().abs_diff(128) <= 1);
    fb.blend_pixel_f32_dithered(2, 1, Color::rgb(255, 255, 255), 0.5, 0.0);
    let f_px: Color = fb.get_pixel(2, 1).expect("f32 dithered pixel");
    assert!(f_px.get_red().abs_diff(128) <= 1);
    let mut band_pixels: Vec<u8> = vec![0u8; 8 * 4 * 4];
    for px in band_pixels.as_chunks_mut::<4>().0.iter_mut() {
        px[3] = 255;
    }
    let mut band: PixelBand<'_> = PixelBand {
        pixels: band_pixels.as_mut_slice(),
        width: 8,
        y_offset: 0,
        height: 4,
    };
    band.blend_pixel_linear_dithered(1, 0, Color::rgba(255, 255, 255, 128), 0.0);
    assert!(band.pixels[4].abs_diff(128) <= 1);
    band.blend_pixel_f32_dithered(2, 0, Color::rgb(255, 255, 255), 0.5, 0.0);
    assert!(band.pixels[8].abs_diff(128) <= 1);
    band.pixels[12] = 255;
    band.pixels[13] = 255;
    band.pixels[14] = 255;
    band.lerp_pixel_from_saved_linear(3, 0, [0, 0, 0, 255], 0.5);
    assert!(band.pixels[12].abs_diff(128) <= 1);
    let mut slice_px: [u8; 4] = [255, 255, 255, 255];
    lerp_pixel_slice_from_saved_linear(&mut slice_px, [0, 0, 0, 255], 0.5);
    assert!(slice_px[0].abs_diff(128) <= 1);
    let fb_mix: Color = SoftwareRenderer::composite_fill_and_border(
        Color::rgb(255, 255, 255),
        Color::rgb(0, 0, 0),
        1.0,
        0.5,
    );
    assert!(fb_mix.get_red().abs_diff(128) <= 1);
    let small: Vec<u8> = vec![120u8; 32 * 32 * 4];
    assert_eq!(
        SoftwareRenderer::apply_fxaa_5tap_srgb(&small, 32, 32),
        small
    );
    assert_eq!(
        SoftwareRenderer::apply_fxaa_5tap_srgb(&small, 64, 64),
        small
    );
    let w: u32 = 64;
    let h: u32 = 64;
    let flat: Vec<u8> = vec![90u8; (w * h * 4) as usize];
    assert_eq!(SoftwareRenderer::apply_fxaa_5tap_srgb(&flat, w, h), flat);
    let mut diag: Vec<u8> = vec![0u8; (w * h * 4) as usize];
    for py in 0..h {
        for px in 0..w {
            let off: usize = ((py * w + px) as usize) * 4;
            let val: u8 = if px >= py { 255 } else { 0 };
            diag[off] = val;
            diag[off + 1] = val;
            diag[off + 2] = val;
            diag[off + 3] = 255;
        }
    }
    let spike_off: usize = ((10 * w + 50) as usize) * 4;
    diag[spike_off] = 0;
    diag[spike_off + 1] = 0;
    diag[spike_off + 2] = 0;
    let fxaa_out: Vec<u8> = SoftwareRenderer::apply_fxaa_5tap_srgb(&diag, w, h);
    assert_eq!(fxaa_out.len(), diag.len());
    let flat_black: usize = ((40 * w + 10) as usize) * 4;
    let flat_white: usize = ((10 * w + 40) as usize) * 4;
    assert_eq!(fxaa_out[flat_black], 0);
    assert_eq!(fxaa_out[flat_white], 255);
    let edge_off: usize = ((32 * w + 32) as usize) * 4;
    assert!(fxaa_out[edge_off] > 0 && fxaa_out[edge_off] < 255);
    let mut reused: Vec<u8> = Vec::with_capacity(diag.len());
    SoftwareRenderer::apply_fxaa_5tap_srgb_into(&diag, w, h, &mut reused);
    assert_eq!(reused, fxaa_out);
    let cap_before: usize = reused.capacity();
    SoftwareRenderer::apply_fxaa_5tap_srgb_into(&flat, w, h, &mut reused);
    assert_eq!(reused, flat);
    assert_eq!(reused.capacity(), cap_before);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(320.0, 240.0), 1.0);
    let saved_pre: (u64, u64) = dl.snapshot_digest_state();
    dl.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 100.0, 100.0)));
    dl.pop_empty_clip(saved_pre);
    dl.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 100.0, 100.0)));
    dl.rollback_to(0, saved_pre);
    assert_eq!(dl.get_commands().len(), 0);
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 64.0, 64.0),
        color: Color::rgba(40, 80, 120, 255),
        radius: CornerRadius::all(4.0),
        border: Border::default(),
    });
    let hash_pre: u64 = dl.base_layer_hash();
    assert!(hash_pre != 0);
    dl.attenuate_range_opacity(0, 1, 0.5);
    let saved_base: (u64, u64) = dl.snapshot_digest_state();
    dl.push(DrawCommand::PopClip);
    dl.sanitize_clip_balance(1, saved_base);
    dl.finalize_base_layer(dl.get_commands().len());
    let ver1: u64 = dl.base_layer_hash();
    assert!(ver1 >= 1);
    let saved_post: (u64, u64) = dl.snapshot_digest_state();
    dl.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 20.0, 20.0)));
    dl.pop_empty_clip(saved_post);
    let saved_rb: (u64, u64) = dl.snapshot_digest_state();
    dl.push(DrawCommand::PopClip);
    dl.sanitize_clip_balance(dl.get_commands().len() - 1, saved_rb);
    dl.rollback_to(1, saved_post);
    assert_eq!(dl.get_commands().len(), 1);
    let mut rtl_long: String = String::new();
    for _ in 0..72 {
        rtl_long.push('א');
    }
    let mut renderer_rtl: SoftwareRenderer =
        SoftwareRenderer::with_config(400, 160, RenderConfig::software());
    let mut caret_dl: DisplayList = DisplayList::default();
    caret_dl.reset(Size::new(400.0, 160.0), 1.0);
    caret_dl.push(DrawCommand::TextCaret {
        text: "مرحبا ".to_string(),
        text_rect: Rect::new(8.0, 8.0, 300.0, 32.0),
        content_rect: Rect::new(8.0, 8.0, 300.0, 32.0),
        style: TextStyle::default(),
        color: Color::rgba(255, 255, 255, 255),
        caret_height: 18.0,
        multiline: false,
    });
    caret_dl.push(DrawCommand::TextCaret {
        text: rtl_long,
        text_rect: Rect::new(8.0, 48.0, 380.0, 32.0),
        content_rect: Rect::new(8.0, 48.0, 380.0, 32.0),
        style: TextStyle::default(),
        color: Color::rgba(255, 255, 255, 255),
        caret_height: 18.0,
        multiline: false,
    });
    let _: (usize, usize) = renderer_rtl.render(&caret_dl, DamageRegion::full());
}

#[test]
fn platform_audio_bridge_telemetry_storage_kind_and_tui_unified_api_coverage() {
    let cur_plat: PlatformKind = PlatformKind::current();
    assert!(!cur_plat.storage_root_label().is_empty());
    assert!(cur_plat.default_gpu_pixel_budget(1280.0) > 0);
    for kind in [
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::Ios,
        PlatformKind::IpadOs,
        PlatformKind::Android,
        PlatformKind::HarmonyOs,
        PlatformKind::Wearable,
        PlatformKind::Web,
        PlatformKind::MiniApp,
        PlatformKind::QuickApp,
        PlatformKind::Terminal,
        PlatformKind::TerminalCli,
        PlatformKind::Headless,
    ] {
        assert!(!kind.storage_root_label().is_empty());
        let wide_budget: u64 = kind.default_gpu_pixel_budget(1280.0);
        let narrow_budget: u64 = kind.default_gpu_pixel_budget(390.0);
        assert_eq!(wide_budget, PLATFORM_UNIFORM_GPU_PIXEL_BUDGET);
        assert_eq!(narrow_budget, PLATFORM_UNIFORM_GPU_PIXEL_BUDGET);
    }
    let bad_cfg: AudioInputConfig = AudioInputConfig::new(100, 0, 1, false);
    assert_eq!(
        bad_cfg.sanitized().get_sample_rate_hz(),
        AUDIO_MIN_SAMPLE_RATE_HZ
    );
    assert_eq!(bad_cfg.sanitized().get_channels(), 1);
    assert_eq!(bad_cfg.sanitized().get_frame_ms(), AUDIO_MIN_FRAME_MS);
    let hi_cfg: AudioInputConfig = AudioInputConfig::new(999_999, 8, 999, true);
    assert_eq!(
        hi_cfg.sanitized().get_sample_rate_hz(),
        AUDIO_MAX_SAMPLE_RATE_HZ
    );
    assert_eq!(hi_cfg.sanitized().get_channels(), AUDIO_MAX_CHANNELS);
    assert_eq!(hi_cfg.sanitized().get_frame_ms(), AUDIO_MAX_FRAME_MS);
    let def_cfg: AudioInputConfig = AudioInputConfig::default();
    assert_eq!(def_cfg.expected_frame_samples(), 320);
    for (route, alias) in [
        (AudioRouteKind::SystemDefault, "default"),
        (AudioRouteKind::BuiltInSpeaker, "speaker"),
        (AudioRouteKind::Earpiece, "earpiece"),
        (AudioRouteKind::Bluetooth, "bt"),
        (AudioRouteKind::WiredHeadset, "wired"),
        (AudioRouteKind::UsbAudio, "usb"),
    ] {
        assert_eq!(AudioRouteKind::from_str_id(route.as_str()), Some(route));
        assert_eq!(AudioRouteKind::from_str_id(alias), Some(route));
    }
    assert_eq!(AudioRouteKind::from_str_id("unknown"), None);
    PlatformAudioBridge::clear_hooks();
    assert_eq!(
        PlatformAudioBridge::audio_route_current(),
        AudioRouteKind::SystemDefault
    );
    assert!(PlatformAudioBridge::audio_route_respects_external_headset());
    assert_eq!(
        PlatformAudioBridge::audio_route_set(AudioRouteKind::Bluetooth),
        AudioRouteKind::Bluetooth
    );
    assert!(PlatformAudioBridge::audio_route_respects_external_headset());
    assert_eq!(
        PlatformAudioBridge::audio_route_set(AudioRouteKind::BuiltInSpeaker),
        AudioRouteKind::Bluetooth
    );
    assert_eq!(
        PlatformAudioBridge::audio_route_set_force(AudioRouteKind::BuiltInSpeaker),
        AudioRouteKind::BuiltInSpeaker
    );
    assert!(!PlatformAudioBridge::audio_route_respects_external_headset());
    let hook_route: Arc<RwLock<AudioRouteKind>> =
        Arc::new(RwLock::new(AudioRouteKind::WiredHeadset));
    let hook_route_q: Arc<RwLock<AudioRouteKind>> = Arc::clone(&hook_route);
    let hook_route_s: Arc<RwLock<AudioRouteKind>> = Arc::clone(&hook_route);
    PlatformAudioBridge::register_route_hooks(
        Some(Arc::new(move || -> AudioRouteKind {
            safe_rwlock_read(&hook_route_q).map_or(
                AudioRouteKind::SystemDefault,
                |g: RwLockReadGuard<'_, AudioRouteKind>| *g,
            )
        })),
        Some(Arc::new(move |target: AudioRouteKind| -> bool {
            if let Some(mut g) = safe_rwlock_write(&hook_route_s) {
                *g = target;
                true
            } else {
                false
            }
        })),
    );
    assert_eq!(
        PlatformAudioBridge::audio_route_current(),
        AudioRouteKind::WiredHeadset
    );
    assert_eq!(
        PlatformAudioBridge::audio_route_set(AudioRouteKind::Earpiece),
        AudioRouteKind::WiredHeadset
    );
    assert_eq!(
        PlatformAudioBridge::audio_route_set_force(AudioRouteKind::Earpiece),
        AudioRouteKind::Earpiece
    );
    assert!(PlatformAudioBridge::audio_capture_read_pcm(160).is_none());
    assert!(PlatformAudioBridge::audio_capture_start(def_cfg));
    assert!(PlatformAudioBridge::audio_capture_is_active());
    assert_eq!(PlatformAudioBridge::audio_capture_config(), Some(def_cfg));
    for idx in 0..70u64 {
        PlatformAudioBridge::audio_capture_push_fallback_frame(AudioCaptureFrame::new(
            16_000,
            1,
            vec![idx as i16; 400],
            idx,
        ));
    }
    let popped: AudioCaptureFrame = PlatformAudioBridge::audio_capture_read_pcm(0).expect("frame");
    assert_eq!(popped.get_samples_i16().len(), 320);
    let popped_short: AudioCaptureFrame =
        PlatformAudioBridge::audio_capture_read_pcm(64).expect("short frame");
    assert_eq!(popped_short.get_samples_i16().len(), 64);
    let stop_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_flag_cb: Arc<AtomicBool> = Arc::clone(&stop_flag);
    PlatformAudioBridge::register_capture_hooks(
        Some(Arc::new(|_cfg: &AudioInputConfig| -> bool { true })),
        Some(Arc::new(|limit: usize| -> Option<AudioCaptureFrame> {
            Some(AudioCaptureFrame::new(16_000, 1, vec![7i16; limit], 99))
        })),
        Some(Arc::new(move || {
            stop_flag_cb.store(true, Ordering::Release);
        })),
    );
    assert!(PlatformAudioBridge::audio_capture_start(def_cfg));
    let hooked_frame: AudioCaptureFrame =
        PlatformAudioBridge::audio_capture_read_pcm(16).expect("hooked frame");
    assert_eq!(hooked_frame.get_samples_i16().len(), 16);
    PlatformAudioBridge::audio_capture_stop();
    assert!(!PlatformAudioBridge::audio_capture_is_active());
    assert!(stop_flag.load(Ordering::Acquire));
    PlatformAudioBridge::clear_hooks();
    let mut metrics: AdaptiveFrameMetrics = AdaptiveFrameMetrics::default();
    let mut plat_tel: PlatformPresentTelemetry = PlatformPresentTelemetry::default();
    let _: &mut PlatformPresentTelemetry = plat_tel
        .set_timing_source(PresentTimingSource::CompositorMeasured)
        .set_upload_strategy(UploadStrategy::DirectGpu)
        .set_cpu_mirror_active(false)
        .set_upload_bytes(0)
        .set_presented_frames(12)
        .set_failed_frames(0)
        .set_gpu_exec_ns(1_500_000)
        .set_frame_callback_count(12)
        .set_skipped_unchanged(false);
    metrics.apply_platform_telemetry(&plat_tel);
    assert_eq!(
        metrics.get_present_outcome(),
        SurfacePresentOutcome::Submitted
    );
    assert!(metrics.get_actual_presented_new_frames().is_measured());
    assert!(metrics.get_gpu_exec_ms().is_measured());
    let mut skip_tel: PlatformPresentTelemetry = PlatformPresentTelemetry::default();
    let _: &mut PlatformPresentTelemetry = skip_tel
        .set_timing_source(PresentTimingSource::SubmissionProxy)
        .set_presented_frames(1)
        .set_skipped_unchanged(true);
    metrics.apply_platform_telemetry(&skip_tel);
    assert_eq!(
        metrics.get_present_outcome(),
        SurfacePresentOutcome::SkippedUnchanged
    );
    assert!(metrics.get_actual_presented_new_frames().is_proxy());
    let mut fail_tel: PlatformPresentTelemetry = PlatformPresentTelemetry::default();
    let _: &mut PlatformPresentTelemetry = fail_tel
        .set_timing_source(PresentTimingSource::Unobservable)
        .set_failed_frames(2);
    metrics.apply_platform_telemetry(&fail_tel);
    assert_eq!(metrics.get_present_outcome(), SurfacePresentOutcome::Failed);
    let _def_store: PlatformStorageHandle = PlatformStorageHandle::platform_default();
    let _ns_store: PlatformStorageHandle = PlatformStorageHandle::persistent("euv/unit test");
    let _empty_ns: PlatformStorageHandle = PlatformStorageHandle::persistent("   ");
    #[cfg(not(target_arch = "wasm32"))]
    {
        let stamp: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d: Duration| d.as_nanos())
            .unwrap_or(1);
        let p_path: PathBuf = env::temp_dir().join(format!("euv-plat-kv-{stamp}.json"));
        let handle: PlatformStorageHandle = PlatformStorageHandle::persistent_at(p_path.clone());
        assert!(handle.set("k", "v").is_ok());
        assert_eq!(handle.get("k").as_deref(), Some("v"));
        let _: io::Result<()> = fs::remove_file(&p_path);
    }
    let mut tui_renderer: TerminalRenderer = TerminalRenderer::default();
    tui_renderer.record_input_received();
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.create_view(Style::default());
    let lbl: NodeId = tree.create_text("hello".to_string(), Style::default());
    tree.append_child(root, lbl);
    let mut out_buf: Vec<u8> = Vec::new();
    let write_res: TerminalWriteResult = tui_renderer.render_tree_to_writer(
        &tree,
        40,
        10,
        TerminalRenderMode::InteractiveTui,
        &mut out_buf,
    );
    assert_eq!(write_res.get_status(), CliWriteStatus::Written);
    let mut cli_out: Vec<u8> = Vec::new();
    let mut cli_err: Vec<u8> = Vec::new();
    assert_eq!(
        TerminalCellGrid::write_cli_streams(
            &tree,
            40,
            10,
            Some("diag"),
            &mut cli_out,
            &mut cli_err,
        ),
        CliWriteStatus::Written
    );
    let mut batch_out: Vec<u8> = Vec::new();
    let batch_res: TerminalWriteResult =
        TerminalCellGrid::write_cli_batched_output(&mut batch_out, &["alpha", "beta"], 4);
    assert_eq!(batch_res.get_status(), CliWriteStatus::Written);
}

#[test]
fn zero_quality_downgrade_invariance_under_sustained_load_and_fallback() {
    assert!((FRAME_BUDGET_MIN_SCALE_GPU - 1.0).abs() < 1.0e-6);
    assert!((FRAME_BUDGET_MIN_SCALE_SOFTWARE - 1.0).abs() < 1.0e-6);
    let mut stab: FrameBudgetStabilizer = FrameBudgetStabilizer::with_min_scale(0.35);
    assert!((stab.get_min_scale() - 1.0).abs() < 1.0e-6);
    assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-6);
    for _ in 0..80_usize {
        let scale: f32 = stab.record_frame(33.3, 28.0, 120.0);
        assert!((scale - 1.0).abs() < 1.0e-6);
        assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-6);
    }
    assert!(stab.get_over_budget_streak() >= 80);
    assert!(stab.get_p95_frame_ms() > 30.0);
    for _ in 0..70_usize {
        let scale: f32 = stab.record_frame(4.0, 2.0, 120.0);
        assert!((scale - 1.0).abs() < 1.0e-6);
    }
    assert!(stab.get_under_budget_streak() > 0);
    let _mid: f32 = stab.record_frame(8.5, 6.9, 120.0);
    assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-6);
    let baseline: RenderSemanticsContract =
        RenderSemanticsContract::from_render_config(RenderConfig::software(), 0.5);
    assert!((baseline.get_resolution_scale() - 1.0).abs() < 1.0e-6);
    let nan_contract: RenderSemanticsContract =
        RenderSemanticsContract::from_render_config(RenderConfig::software(), f32::NAN);
    assert!((nan_contract.get_resolution_scale() - 1.0).abs() < 1.0e-6);
    assert!(baseline.matches_visual_fidelity(&nan_contract));
    let mut fallback: FallbackPolicyEngine = FallbackPolicyEngine::with_display_hz(120.0, baseline);
    for step in 0..20_u64 {
        let _: FallbackAction = fallback.record_frame_duration_ms(30.0, step * 500);
        assert!(fallback.verify_no_visual_degradation(&baseline));
    }
    let (app, _wid): (App, WindowId) = headless_test_app();
    assert!((app.scene_workload_scale() - 1.0).abs() < 1.0e-6);
    assert_eq!(
        PlatformKind::Ios.default_gpu_pixel_budget(390.0),
        PlatformKind::MacOs.default_gpu_pixel_budget(2560.0)
    );
    assert_eq!(
        PlatformKind::Wearable.default_gpu_pixel_budget(200.0),
        PLATFORM_UNIFORM_GPU_PIXEL_BUDGET
    );
}

#[test]
fn builtin_bitmap_fallback_renders_common_unicode_punctuation_without_tofu() {
    let punct_chars: [char; 8] = [
        '\u{00B7}', '\u{2014}', '\u{2013}', '\u{2022}', '\u{2026}', '\u{00D7}', '\u{2039}',
        '\u{203A}',
    ];
    let det_font: NativeSystemFont = NativeSystemFont::deterministic();
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(16.0);
    for ch in punct_chars {
        let rows: [u8; BITMAP_GLYPH_HEIGHT] = glyph_bitmap_rows(ch);
        assert_ne!(rows, FALLBACK_GLYPH_ROWS);
        let key: GlyphKey = GlyphKey::from_style(ch, 16.0, FontWeight::Normal);
        let glyph: RasterizedGlyph = rasterize_glyph(key);
        let det_glyph: RasterizedGlyph = det_font
            .rasterize(key)
            .expect("deterministic punctuation glyph");
        assert_eq!(glyph.get_width(), det_glyph.get_width());
        assert_eq!(glyph.get_height(), det_glyph.get_height());
        assert_eq!(glyph.get_coverage(), det_glyph.get_coverage());
        let w: usize = glyph.get_width() as usize;
        let h: usize = glyph.get_height() as usize;
        assert!(w >= 3 && h >= 7);
        let px: &[u8] = glyph.get_coverage().as_slice();
        assert!(px.iter().any(|&a: &u8| a > 0));
        if matches!(ch, '\u{00B7}' | '\u{2014}' | '\u{2013}' | '\u{2022}') {
            assert!(px[..w].iter().all(|&a: &u8| a == 0));
            assert!(px[(h - 1) * w..].iter().all(|&a: &u8| a == 0));
        }
    }
    let dot_adv: f32 = measure_char_advance('\u{00B7}', style);
    let em_adv: f32 = measure_char_advance('\u{2014}', style);
    assert!(dot_adv > 0.0 && em_adv > dot_adv);
    let mut mono_style: TextStyle = style;
    let _: &mut TextStyle = mono_style.set_family(FontFamily::Monospace);
    assert!(measure_char_advance('\u{00B7}', mono_style) > 0.0);
    assert_eq!(glyph_bitmap_rows('\u{2603}'), FALLBACK_GLYPH_ROWS);
}

#[test]
fn headless_system_font_layout_matches_rasterizer_metrics_without_premature_truncation() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::Headless, 2.0, SafeAreaInsets::default());
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("headless app");
    assert!(!app.uses_native_text_metrics());
    let label_nodes: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let label_slot: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&label_nodes);
    let samples: [&str; 4] = ["Euv 0.74.3", "Boats", "Camera", "START"];
    let mut text_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = text_style.set_font_size(14.0);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(640.0))
                .height(Length::Number(240.0)),
        );
        for sample in samples {
            let mut st: Style = Style::default();
            let _: &mut TextStyle = st.get_mut_text().set_font_size(14.0);
            let nid: NodeId = ctx.text(sample.to_string(), st);
            label_slot.borrow_mut().push(nid);
            ctx.append(root, nid);
        }
        root
    });
    let _: FrameStats = app.step_frame().expect("deterministic frame");
    let nodes: Vec<NodeId> = label_nodes.borrow().clone();
    for (sample, &nid) in samples.iter().zip(nodes.iter()) {
        let det_expected: f32 = with_native_text_metrics(false, 2.0, || {
            DeterministicTextMeasurer
                .measure(sample, text_style, None)
                .get_size()
                .get_width()
        });
        let box_w: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(nid).map_or(0.0, |n: &SceneNode| {
                    n.get_layout_box().get_bounds().get_width()
                })
            },
            0.0,
        );
        assert!((box_w - det_expected).abs() <= 1.5);
    }
    app.get_mut_renderer()
        .get_mut_software()
        .set_font_provider(NativeSystemFont::system());
    assert!(app.uses_native_text_metrics());
    assert!(app.has_pending_work());
    let _: FrameStats = app.step_frame().expect("native system font frame");
    for (sample, &nid) in samples.iter().zip(nodes.iter()) {
        let native_expected: f32 = with_native_text_metrics(true, 2.0, || {
            DeterministicTextMeasurer
                .measure(sample, text_style, None)
                .get_size()
                .get_width()
        });
        let box_w: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(nid).map_or(0.0, |n: &SceneNode| {
                    n.get_layout_box().get_bounds().get_width()
                })
            },
            0.0,
        );
        assert!((box_w - native_expected).abs() <= 1.5);
    }
    let hyb_det: Renderer = Renderer::new(
        PlatformKind::Headless,
        PlatformCapabilities::for_platform(PlatformKind::Headless),
        320,
        200,
        RenderConfig::hybrid(),
    );
    assert!(!hyb_det.uses_native_text_metrics());
    let hyb_sys: Renderer = Renderer::new(
        PlatformKind::MacOs,
        PlatformCapabilities::for_platform(PlatformKind::MacOs),
        320,
        200,
        RenderConfig::hybrid(),
    );
    assert!(hyb_sys.uses_native_text_metrics());
    let hw_det: Renderer = Renderer::new(
        PlatformKind::Headless,
        PlatformCapabilities::for_platform(PlatformKind::Headless),
        320,
        200,
        RenderConfig::hardware(),
    );
    assert!(!hw_det.uses_native_text_metrics());
    let hw_sys: Renderer = Renderer::new(
        PlatformKind::MacOs,
        PlatformCapabilities::for_platform(PlatformKind::MacOs),
        320,
        200,
        RenderConfig::hardware(),
    );
    assert!(hw_sys.uses_native_text_metrics());
    reset_reactive_runtime();
}

#[test]
fn default_vsync_device_max_refresh_cap_across_display_rates_and_immediate_opt_in() {
    reset_reactive_runtime();
    assert_eq!(PresentMode::default(), PresentMode::VSync);
    let default_rc: RenderConfig = RenderConfig::default();
    assert_eq!(default_rc.get_present_mode(), PresentMode::VSync);
    assert_eq!(default_rc.max_fps_limit(), None);

    let (mut app, _wid): (App, WindowId) = headless_test_app();
    assert_eq!(app.present_mode(), PresentMode::VSync);
    assert_eq!(app.fps_limit(), None);

    let display_rates: [f32; 8] = [60.0, 90.0, 120.0, 144.0, 240.0, 360.0, 480.0, 540.0];
    for hz in display_rates {
        app.update_display_refresh_rate_hz(hz);
        assert!((app.target_hz() - hz).abs() < 0.01);
        let expected_interval: f32 = 1.0 / hz;
        assert!((app.min_frame_interval_secs() - expected_interval).abs() < 1.0e-6);
    }

    app.update_display_refresh_rate_hz(120.0);
    app.set_fps_limit(Some(30));
    assert!((app.target_hz() - 30.0).abs() < 0.01);
    assert!((app.min_frame_interval_secs() - (1.0 / 30.0)).abs() < 1.0e-6);
    app.set_fps_limit(Some(240));
    assert!((app.target_hz() - 120.0).abs() < 0.01);
    assert!((app.min_frame_interval_secs() - (1.0 / 120.0)).abs() < 1.0e-6);

    app.set_present_mode(PresentMode::Immediate);
    assert!((app.target_hz() - 240.0).abs() < 0.01);
    assert!((app.min_frame_interval_secs() - (1.0 / 240.0)).abs() < 1.0e-6);
    app.set_fps_limit(None);
    assert_eq!(app.min_frame_interval_secs(), 0.0);
    app.set_present_mode(PresentMode::Mailbox);
    assert_eq!(app.min_frame_interval_secs(), 0.0);
    reset_reactive_runtime();
}

#[test]
fn app_guest_display_list_and_host_event_bridge_drives_full_reactive_app() {
    reset_reactive_runtime();
    let (mut app, _local_wid): (App, WindowId) = headless_test_app();
    let click_count: Signal<u32> = Signal::new(0);
    let click_count_view: Signal<u32> = click_count;
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgb(245, 247, 250)),
        );
        let btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(48.0))
                .background(Color::rgb(37, 99, 235)),
        );
        ctx.on_click(btn, move |_: &Event| {
            let next: u32 = click_count_view.get_untracked().saturating_add(1);
            let _: bool = click_count_view.set(next);
        });
        let label: NodeId = ctx.text("Tap Counter".to_string(), Style::default());
        ctx.append(btn, label);
        ctx.append(root, btn);
        root
    });

    let first_dl: &DisplayList = app.render_guest_display_list(Size::new(640.0, 400.0), 2.0);
    assert!(!first_dl.get_commands().is_empty());
    assert_eq!(first_dl.get_viewport(), Size::new(640.0, 400.0));
    assert!((first_dl.get_scale_factor() - 2.0).abs() < 1.0e-4);

    let foreign_wid: WindowId = WindowId::new(999);
    let down_ev: GuestHostEvent = GuestHostEvent::Window(WindowEvent::PointerDown(
        foreign_wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(40.0, 20.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let up_ev: GuestHostEvent = GuestHostEvent::Window(WindowEvent::PointerUp(
        foreign_wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(40.0, 20.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: bool = app.dispatch_guest_host_event(&down_ev);
    let _: bool = app.dispatch_guest_host_event(&up_ev);
    assert_eq!(click_count.get_untracked(), 1);

    let theme_ev: GuestHostEvent =
        GuestHostEvent::System(SystemEvent::ThemeChanged(ThemeMode::Dark));
    assert!(app.dispatch_guest_host_event(&theme_ev));

    let resize_ev: GuestHostEvent =
        GuestHostEvent::Window(WindowEvent::Resized(foreign_wid, 1000, 700, 2.0));
    assert!(app.dispatch_guest_host_event(&resize_ev));
    let resized_dl: &DisplayList = app.render_guest_display_list(Size::new(500.0, 350.0), 2.0);
    assert!(!resized_dl.get_commands().is_empty());
    assert_eq!(resized_dl.get_viewport(), Size::new(500.0, 350.0));
    reset_reactive_runtime();
}

#[test]
fn app_guest_host_bridge_native_text_persistent_kv_and_http_forwarding() {
    let storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let seen_urls: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));
    let seen_clone: Arc<RwLock<Vec<String>>> = Arc::clone(&seen_urls);
    let handler: ReleaseHttpHandler = Arc::new(
        move |url: &str,
              _dest: Option<&Path>,
              _on_progress: &dyn Fn(u64, u64),
              cancel: &AtomicBool| {
            if let Some(mut guard) = SafeSync::rwlock_write(&seen_clone) {
                guard.push(url.to_string());
            }
            if cancel.load(Ordering::Acquire) {
                return Err("cancelled".to_string());
            }
            Ok(format!("ok:{url}").into_bytes())
        },
    );
    let mut bridge: AppGuestHostBridge =
        AppGuestHostBridge::with_host_services(storage.clone(), true, 2.0)
            .with_http_handler(Some(handler));

    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(16.0).set_line_height(1.4);
    let sample_text: &str = "Native guest host typography measurement";
    let measured: Size = bridge.measure_text(sample_text, &style, 120.0);
    let expected: Size = with_native_text_metrics(true, 2.0, || {
        DeterministicTextMeasurer.measure_size(sample_text, style, Some(120.0))
    });
    assert!((measured.get_width() - expected.get_width()).abs() < 1.0e-3);
    assert!((measured.get_height() - expected.get_height()).abs() < 1.0e-3);
    assert!(measured.get_height() > style.get_font_size() * 1.4);

    let set_op_id: u64 = bridge.storage_op(b"SET\0theme\0dark");
    assert!(set_op_id > 0);
    assert_eq!(storage.get("theme").as_deref(), Some("dark"));
    let get_op_id: u64 = bridge.storage_op(b"GET\0theme");
    assert!(get_op_id > set_op_id);
    let mut bin_set: Vec<u8> = vec![APP_GUEST_STORAGE_OP_SET];
    bin_set.extend_from_slice(&(6u32).to_le_bytes());
    bin_set.extend_from_slice(b"locale");
    bin_set.extend_from_slice(&(5u32).to_le_bytes());
    bin_set.extend_from_slice(b"zh-CN");
    let bin_set_id: u64 = bridge.storage_op(&bin_set);
    assert!(bin_set_id > get_op_id);
    assert_eq!(
        bridge.storage_handle().get("locale").as_deref(),
        Some("zh-CN")
    );

    let mut bin_get: Vec<u8> = vec![APP_GUEST_STORAGE_OP_GET];
    bin_get.extend_from_slice(&(6u32).to_le_bytes());
    bin_get.extend_from_slice(b"locale");
    let bin_get_id: u64 = bridge.storage_op(&bin_get);
    let events_after_kv: Vec<GuestHostEvent> = bridge.drain_pending_events();
    assert_eq!(events_after_kv.len(), 4);
    assert!(matches!(
        &events_after_kv[1],
        GuestHostEvent::StorageResult { op_id, ok: true, payload }
            if *op_id == get_op_id && payload.as_slice() == b"dark"
    ));
    assert!(matches!(
        &events_after_kv[3],
        GuestHostEvent::StorageResult { op_id, ok: true, payload }
            if *op_id == bin_get_id && payload.as_slice() == b"zh-CN"
    ));
    let del_id: u64 = bridge.storage_op(b"DEL\0theme");
    assert!(del_id > bin_get_id);
    assert_eq!(storage.get("theme"), None);
    let clear_id: u64 = bridge.storage_op(b"CLEAR");
    assert!(clear_id > del_id);
    assert_eq!(storage.get("locale"), None);
    let _: Vec<GuestHostEvent> = bridge.drain_pending_events();

    let raw_req_id: u64 = bridge.http_start(b"https://example.test/raw");
    assert!(raw_req_id > 0);
    let json_req_id: u64 =
        bridge.http_start(b"{\"method\":\"GET\",\"url\":\"https://example.test/json\"}");
    assert!(json_req_id > raw_req_id);
    let bad_req_id: u64 = bridge.http_start(b"ftp://invalid.test/file");
    assert_eq!(bad_req_id, 0);
    bridge.http_cancel(raw_req_id);

    let http_events: Vec<GuestHostEvent> = bridge.drain_pending_events();
    assert_eq!(http_events.len(), 3);
    assert!(matches!(
        &http_events[0],
        GuestHostEvent::HttpChunk { request_id, status: 200, chunk, done: true, .. }
            if *request_id == raw_req_id && chunk.as_slice() == b"ok:https://example.test/raw"
    ));
    assert!(matches!(
        &http_events[1],
        GuestHostEvent::HttpChunk { request_id, status: 200, chunk, done: true, .. }
            if *request_id == json_req_id && chunk.as_slice() == b"ok:https://example.test/json"
    ));
    assert!(matches!(&http_events[2], GuestHostEvent::HttpError { .. }));
    let recorded: Vec<String> = SafeSync::rwlock_read(&seen_urls)
        .map(|g: RwLockReadGuard<'_, Vec<String>>| g.clone())
        .unwrap_or_default();
    assert_eq!(
        recorded,
        vec![
            "https://example.test/raw".to_string(),
            "https://example.test/json".to_string()
        ]
    );
}

#[test]
fn scroll_inertia_preserves_velocity_across_zero_dt_sub_ms_zero_delta_lift_and_repeated_cycles() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut app: App =
        App::with_platform(cfg, Box::new(backend)).expect("interactive emulated app");
    app.update_display_refresh_rate_hz(120.0);
    let wid: WindowId = app.get_window_state().get_id();
    let scroll_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroll_slot: Rc<Cell<NodeId>> = Rc::clone(&scroll_node_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroller: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0))
                .overflow(Overflow::Scroll),
        );
        let content: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(4800.0)),
        );
        ctx.append(scroller, content);
        scroll_slot.set(scroller);
        scroller
    });
    let _: FrameStats = app.step_frame().expect("initial layout frame");
    let scroller_id: NodeId = scroll_node_cell.get();
    fn read_scroll_y(a: &App, scroller_id: NodeId) -> f32 {
        a.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroller_id).map_or(0.0, |n: &SceneNode| {
                    n.get_layout_box().get_scroll_offset().get_y()
                })
            },
            0.0,
        )
    }
    fn touch_ev(pt: Point, pressure: f32) -> PointerEvent {
        PointerEvent::new(
            7,
            PointerDevice::Touch,
            pt,
            PointerButton::Primary,
            pressure,
            Modifiers::default(),
        )
    }

    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        touch_ev(Point::new(200.0, 260.0), 1.0),
    ));
    app.get_mut_frame_clock().tick(0.016);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        touch_ev(Point::new(200.0, 220.0), 1.0),
    ));
    let _: FrameStats = app.step_frame().expect("drag step 1");
    app.get_mut_frame_clock().tick(0.016);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        touch_ev(Point::new(200.0, 150.0), 1.0),
    ));
    let _: FrameStats = app.step_frame().expect("drag step 2");
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        touch_ev(Point::new(200.0, 150.0), 0.0),
    ));
    let vel_after_up: f32 = app.get_scroll_velocity().get_y();
    assert!(vel_after_up > 150.0);

    app.set_resume_zero_dt_pending(true);
    let _: FrameStats = app.step_frame().expect("zero dt frame after pointer up");
    assert!((app.get_scroll_velocity().get_y() - vel_after_up).abs() < 1.0);

    app.get_mut_frame_clock().tick(0.000_05);
    let _: FrameStats = app.step_frame().expect("sub ms frame after pointer up");
    assert!(app.get_scroll_velocity().get_y() > 150.0);

    let y_before_glide: f32 = read_scroll_y(&app, scroller_id);
    for _ in 0..8_usize {
        app.get_mut_frame_clock().tick(0.016);
        let _: FrameStats = app.step_frame().expect("inertia glide frame");
    }
    let y_after_glide: f32 = read_scroll_y(&app, scroller_id);
    assert!(y_after_glide > y_before_glide + 40.0);

    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        touch_ev(Point::new(200.0, 260.0), 1.0),
    ));
    app.get_mut_frame_clock().tick(0.016);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        touch_ev(Point::new(200.0, 210.0), 1.0),
    ));
    let _: FrameStats = app.step_frame().expect("zero lift drag 1");
    app.get_mut_frame_clock().tick(0.016);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        touch_ev(Point::new(200.0, 130.0), 1.0),
    ));
    let _: FrameStats = app.step_frame().expect("zero lift drag 2");
    app.get_mut_frame_clock().tick(0.008);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        touch_ev(Point::new(200.0, 130.0), 1.0),
    ));
    let _: FrameStats = app.step_frame().expect("zero delta move before lift");
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        touch_ev(Point::new(200.0, 130.0), 0.0),
    ));
    assert!(app.get_scroll_velocity().get_y() > 150.0);

    let y_before_zero_lift_glide: f32 = read_scroll_y(&app, scroller_id);
    for _ in 0..6_usize {
        app.get_mut_frame_clock().tick(0.016);
        let _: FrameStats = app.step_frame().expect("zero lift glide");
    }
    assert!(read_scroll_y(&app, scroller_id) > y_before_zero_lift_glide + 30.0);

    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(200.0, 160.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    for _cycle in 0..4_usize {
        let cycle_start_y: f32 = read_scroll_y(&app, scroller_id);
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 60.0)));
        app.set_resume_zero_dt_pending(true);
        let _: FrameStats = app.step_frame().expect("smooth scroll zero dt");
        app.get_mut_frame_clock().tick(0.000_05);
        let _: FrameStats = app.step_frame().expect("smooth scroll sub ms");
        for _ in 0..8_usize {
            app.get_mut_frame_clock().tick(0.016);
            let _: FrameStats = app.step_frame().expect("smooth scroll glide");
        }
        let after_wheel_y: f32 = read_scroll_y(&app, scroller_id);
        assert!(after_wheel_y > cycle_start_y + 20.0);

        let trackpad_deltas: [f32; 4] = [14.2, 8.1, 3.4, 1.2];
        let mut prev_tp_y: f32 = read_scroll_y(&app, scroller_id);
        for dy in trackpad_deltas {
            app.get_mut_frame_clock().tick(0.008);
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
            let _: FrameStats = app.step_frame().expect("precision trackpad frame");
            let cur_tp_y: f32 = read_scroll_y(&app, scroller_id);
            assert!(cur_tp_y >= prev_tp_y + dy * 0.5);
            prev_tp_y = cur_tp_y;
        }

        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            touch_ev(Point::new(200.0, 250.0), 1.0),
        ));
        app.get_mut_frame_clock().tick(0.016);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            touch_ev(Point::new(200.0, 190.0), 1.0),
        ));
        let _: FrameStats = app.step_frame().expect("cycle fling drag 1");
        app.get_mut_frame_clock().tick(0.016);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            touch_ev(Point::new(200.0, 120.0), 1.0),
        ));
        let _: FrameStats = app.step_frame().expect("cycle fling drag 2");
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            touch_ev(Point::new(200.0, 120.0), 0.0),
        ));
        assert!(app.get_scroll_velocity().get_y() > 150.0);
        let y_fling_start: f32 = read_scroll_y(&app, scroller_id);
        for _ in 0..5_usize {
            app.get_mut_frame_clock().tick(0.016);
            let _: FrameStats = app.step_frame().expect("cycle fling glide");
        }
        assert!(read_scroll_y(&app, scroller_id) > y_fling_start + 25.0);
    }
    reset_reactive_runtime();
}

#[test]
fn headless_e2e_natural_scroll_torture_nested_and_ten_cycle_matrix() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 360).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("nested scroll app");
    app.update_display_refresh_rate_hz(120.0);
    let wid: WindowId = app.get_window_state().get_id();
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let outer_slot: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let inner_slot: Rc<Cell<NodeId>> = Rc::clone(&inner_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(360.0))
                .overflow(Overflow::Scroll),
        );
        let inner: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(180.0))
                .flex_shrink(0.0)
                .overflow(Overflow::Scroll),
        );
        let inner_body: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(360.0))
                .flex_shrink(0.0),
        );
        ctx.append(inner, inner_body);
        let outer_body: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(12000.0))
                .flex_shrink(0.0),
        );
        ctx.append(outer, inner);
        ctx.append(outer, outer_body);
        outer_slot.set(outer);
        inner_slot.set(inner);
        outer
    });
    let _: FrameStats = app.step_frame().expect("nested initial frame");
    let outer_id: NodeId = outer_cell.get();
    let inner_id: NodeId = inner_cell.get();

    fn scroll_y_of(a: &App, id: NodeId) -> f32 {
        a.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(id).map_or(0.0, |n: &SceneNode| {
                    n.get_layout_box().get_scroll_offset().get_y()
                })
            },
            0.0,
        )
    }

    fn nested_touch(pt: Point, pressure: f32) -> PointerEvent {
        PointerEvent::new(
            11,
            PointerDevice::Touch,
            pt,
            PointerButton::Primary,
            pressure,
            Modifiers::default(),
        )
    }

    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(200.0, 90.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let nested_tp: [f32; 6] = [48.5, 48.5, 48.5, 48.5, 32.5, 24.5];
    for dy in nested_tp {
        app.get_mut_frame_clock().tick(0.008);
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
        let _: FrameStats = app.step_frame().expect("nested trackpad chain frame");
    }
    assert!(scroll_y_of(&app, inner_id) >= 179.0);
    assert!(scroll_y_of(&app, outer_id) >= 50.0);

    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(200.0, 260.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));

    for _cycle in 0..10_usize {
        let start_y: f32 = scroll_y_of(&app, outer_id);
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 60.0)));
        app.set_resume_zero_dt_pending(true);
        let _: FrameStats = app.step_frame().expect("torture smooth zero dt");
        app.get_mut_frame_clock().tick(0.000_05);
        let _: FrameStats = app.step_frame().expect("torture smooth sub ms");
        for _ in 0..6_usize {
            app.get_mut_frame_clock().tick(0.016);
            let _: FrameStats = app.step_frame().expect("torture smooth glide");
        }
        assert!(scroll_y_of(&app, outer_id) > start_y + 15.0);

        let decel_stream: [f32; 5] = [28.5, 14.2, 8.1, 3.4, 1.2];
        let mut prev_tp: f32 = scroll_y_of(&app, outer_id);
        for dy in decel_stream {
            app.get_mut_frame_clock().tick(0.008);
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
            let _: FrameStats = app.step_frame().expect("torture decel trackpad");
            let cur_tp: f32 = scroll_y_of(&app, outer_id);
            assert!(cur_tp >= prev_tp + dy * 0.9);
            prev_tp = cur_tp;
        }

        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            nested_touch(Point::new(200.0, 310.0), 1.0),
        ));
        app.get_mut_frame_clock().tick(0.016);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            nested_touch(Point::new(200.0, 255.0), 1.0),
        ));
        let _: FrameStats = app.step_frame().expect("torture drag 1");
        app.get_mut_frame_clock().tick(0.016);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            nested_touch(Point::new(200.0, 195.0), 1.0),
        ));
        let _: FrameStats = app.step_frame().expect("torture drag 2");
        app.get_mut_frame_clock().tick(0.008);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            nested_touch(Point::new(200.0, 195.0), 1.0),
        ));
        let _: FrameStats = app.step_frame().expect("torture zero delta lift");
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            nested_touch(Point::new(200.0, 195.0), 0.0),
        ));
        let launch_vel: f32 = app.get_scroll_velocity().get_y();
        assert!(launch_vel > 150.0);

        app.set_resume_zero_dt_pending(true);
        let _: FrameStats = app.step_frame().expect("torture fling zero dt");
        assert!((app.get_scroll_velocity().get_y() - launch_vel).abs() < 1.0);
        app.get_mut_frame_clock().tick(0.000_05);
        let _: FrameStats = app.step_frame().expect("torture fling sub ms");
        assert!(app.get_scroll_velocity().get_y() > 150.0);

        let fling_start_y: f32 = scroll_y_of(&app, outer_id);
        for _ in 0..5_usize {
            app.get_mut_frame_clock().tick(0.016);
            let _: FrameStats = app.step_frame().expect("torture fling glide");
        }
        assert!(scroll_y_of(&app, outer_id) > fling_start_y + 25.0);

        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            nested_touch(Point::new(200.0, 260.0), 1.0),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            nested_touch(Point::new(200.0, 260.0), 0.0),
        ));
        assert_eq!(app.get_scroll_velocity(), Point::default());
    }
    reset_reactive_runtime();
}

#[test]
fn headless_e2e_system_back_focused_input_and_multi_platform_single_emit() {
    let platforms: [PlatformKind; 7] = [
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::Android,
        PlatformKind::Ios,
        PlatformKind::HarmonyOs,
        PlatformKind::Web,
    ];
    for kind in platforms {
        reset_reactive_runtime();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(420, 320).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(win);
        let backend: HeadlessPlatform =
            HeadlessPlatform::emulating(kind, 2.0, SafeAreaInsets::default());
        let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("platform back app");
        let wid: WindowId = app.get_window_state().get_id();
        let input_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let input_slot: Rc<Cell<NodeId>> = Rc::clone(&input_cell);
        let _: NodeId = app.mount(move || {
            let mut ctx: Context = current_context();
            let root: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Number(420.0))
                    .height(Length::Number(320.0)),
            );
            let inp: NodeId = ctx.input(
                InputNodeState::new(
                    "system back test".to_string(),
                    "placeholder".to_string(),
                    16,
                    false,
                    false,
                    false,
                ),
                Style::default()
                    .width(Length::Number(240.0))
                    .height(Length::Number(40.0)),
            );
            input_slot.set(inp);
            ctx.append(root, inp);
            root
        });
        let _: FrameStats = app.step_frame().expect("back test initial frame");
        let inp_id: NodeId = input_cell.get();
        let back_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
        let back_count_cb: Rc<Cell<u32>> = Rc::clone(&back_count);
        let sub: SystemEventSubscription = on_system_back(move || {
            back_count_cb.set(back_count_cb.get().saturating_add(1));
        });

        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(inp_id));
                if let Some(node) = tree.get_node_mut(inp_id)
                    && let NodeKind::Input(state) = node.get_mut_kind()
                {
                    let _: bool = state.select_all();
                }
            },
            (),
        );
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        ));
        assert_eq!(back_count.get(), 0);
        let still_focused: bool = app.get_scene().with_read(
            |tree: &SceneTree| tree.get_focus().focused_node() == Some(inp_id),
            false,
        );
        assert!(still_focused);

        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
        ));
        assert_eq!(back_count.get(), 1);
        let cleared_focus: bool = app.get_scene().with_read(
            |tree: &SceneTree| tree.get_focus().focused_node().is_none(),
            false,
        );
        assert!(cleared_focus);

        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        ));
        assert_eq!(back_count.get(), 2);

        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
        ));
        assert_eq!(back_count.get(), 3);

        app.dispatch_window_event(WindowEvent::System(SystemEvent::BackPressed));
        assert_eq!(back_count.get(), 4);

        let guest_back: GuestHostEvent = GuestHostEvent::Window(WindowEvent::KeyDown(
            WindowId::new(777),
            KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
        ));
        let _: bool = app.dispatch_guest_host_event(&guest_back);
        assert_eq!(back_count.get(), 5);

        let _: SystemEventSubscription = sub;
    }
    reset_reactive_runtime();
}

#[test]
fn headless_e2e_device_max_refresh_pacing_and_guest_bridge_full_matrix() {
    let platforms: [PlatformKind; 7] = [
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::Android,
        PlatformKind::Ios,
        PlatformKind::HarmonyOs,
        PlatformKind::Web,
    ];
    let rates: [f32; 7] = [60.0, 90.0, 120.0, 144.0, 240.0, 360.0, 480.0];
    for kind in platforms {
        reset_reactive_runtime();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(320, 240).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(win);
        let backend: HeadlessPlatform =
            HeadlessPlatform::emulating(kind, 2.0, SafeAreaInsets::default());
        let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("pacing app");
        assert_eq!(app.present_mode(), PresentMode::VSync);
        for hz in rates {
            app.update_display_refresh_rate_hz(hz);
            assert!((app.target_hz() - hz).abs() < 0.01);
            assert!((app.min_frame_interval_secs() - (1.0 / hz)).abs() < 1.0e-6);
        }
        app.set_present_mode(PresentMode::Immediate);
        assert_eq!(app.min_frame_interval_secs(), 0.0);
        app.set_present_mode(PresentMode::VSync);
        assert!((app.min_frame_interval_secs() - (1.0 / 480.0)).abs() < 1.0e-6);
    }

    let scales: [f32; 3] = [1.0, 2.0, 3.0];
    for scale in scales {
        let storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
        let handler: ReleaseHttpHandler = Arc::new(
            |url: &str,
             _dest: Option<&Path>,
             _on_progress: &dyn Fn(u64, u64),
             _cancel: &AtomicBool| { Ok(format!("body:{url}").into_bytes()) },
        );
        let mut bridge: AppGuestHostBridge =
            AppGuestHostBridge::with_host_services(storage.clone(), true, scale)
                .with_http_handler(Some(handler));

        let mut style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = style.set_font_size(15.0).set_line_height(1.35);
        let text: &str = "Cross-platform guest bridge text metrics";
        let got: Size = bridge.measure_text(text, &style, 160.0);
        let expected: Size = with_native_text_metrics(true, scale, || {
            DeterministicTextMeasurer.measure_size(text, style, Some(160.0))
        });
        assert!((got.get_width() - expected.get_width()).abs() < 1.0e-3);
        assert!((got.get_height() - expected.get_height()).abs() < 1.0e-3);

        let img_id: u64 = bridge.register_image(2, 2, vec![255u8; 16]);
        assert!(img_id > 0);
        assert!(bridge.resolve_image(img_id).is_some());
        bridge.release_image(img_id);
        assert!(bridge.resolve_image(img_id).is_none());

        assert!(bridge.storage_op(b"SET\0route\0/settings") > 0);
        assert_eq!(storage.get("route").as_deref(), Some("/settings"));
        let url_bytes: &[u8] = b"https://api.example.test/v1/health";
        let mut len_prefixed: Vec<u8> = (url_bytes.len() as u32).to_le_bytes().to_vec();
        len_prefixed.extend_from_slice(url_bytes);
        let req_id: u64 = bridge.http_start(&len_prefixed);
        assert!(req_id > 0);
        let drained: Vec<GuestHostEvent> = bridge.drain_pending_events();
        assert_eq!(drained.len(), 2);
        assert!(matches!(
            &drained[1],
            GuestHostEvent::HttpChunk { request_id, status: 200, chunk, done: true, .. }
                if *request_id == req_id && chunk.as_slice() == b"body:https://api.example.test/v1/health"
        ));
    }
    reset_reactive_runtime();
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn app_guest_host_bridge_and_event_rebind_covers_all_variants_and_local_curl() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless guest rebind app");
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0))
                .background(Color::hex(0x18181B)),
        )
    });
    let _: FrameStats = app.step_game_frame(0.016).expect("seed frame clock");
    let guest_handler: ReleaseHttpHandler = Arc::new(
        |url: &str, _dest: Option<&Path>, _on_progress: &dyn Fn(u64, u64), cancel: &AtomicBool| {
            if url.contains("cancel") {
                cancel.store(true, Ordering::Release);
                return Ok(b"cancelled-body".to_vec());
            }
            if url.contains("fail") {
                return Err("synthetic-http-err".to_string());
            }
            Ok(format!("ok:{url}").into_bytes())
        },
    );
    app.set_guest_http_handler(Some(Arc::clone(&guest_handler)));
    app.set_guest_http_handler(None);

    let nan_dl_len: usize = app
        .render_guest_display_list(Size::new(f32::NAN, f32::NAN), f32::NAN)
        .get_commands()
        .len();
    assert!(nan_dl_len > 0);
    let valid_dl_len: usize = app
        .render_guest_display_list(Size::new(360.0, 240.0), 1.0)
        .get_commands()
        .len();
    assert!(valid_dl_len > 0);

    let foreign_wid: WindowId = WindowId::new(99);
    let deep_link: DeepLinkEvent = DeepLinkEvent::new(
        "euv://overview".to_string(),
        "euv".to_string(),
        "overview".to_string(),
        "/".to_string(),
        HashMap::new(),
    );
    let all_guest_events: Vec<GuestHostEvent> = vec![
        GuestHostEvent::Window(WindowEvent::SafeAreaChanged(
            foreign_wid,
            SafeAreaInsets::new(12.0, 0.0, 16.0, 0.0),
        )),
        GuestHostEvent::Window(WindowEvent::ThemeChanged(foreign_wid, ThemeMode::Dark)),
        GuestHostEvent::Window(WindowEvent::Focused(foreign_wid, true)),
        GuestHostEvent::Window(WindowEvent::PointerDown(
            foreign_wid,
            PointerEvent::mouse(20.0, 20.0),
        )),
        GuestHostEvent::Window(WindowEvent::PointerMove(
            foreign_wid,
            PointerEvent::mouse(24.0, 24.0),
        )),
        GuestHostEvent::Window(WindowEvent::PointerUp(
            foreign_wid,
            PointerEvent::mouse(24.0, 24.0),
        )),
        GuestHostEvent::Window(WindowEvent::PointerLeave(foreign_wid)),
        GuestHostEvent::Window(WindowEvent::PointerCancel(foreign_wid, 7)),
        GuestHostEvent::Window(WindowEvent::Scroll(foreign_wid, Point::new(0.0, 12.0))),
        GuestHostEvent::Window(WindowEvent::KeyDown(
            foreign_wid,
            KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
        )),
        GuestHostEvent::Window(WindowEvent::KeyUp(
            foreign_wid,
            KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
        )),
        GuestHostEvent::Window(WindowEvent::TextInput(foreign_wid, "hi".to_string())),
        GuestHostEvent::Window(WindowEvent::Ime(foreign_wid, ImeEvent::Enabled)),
        GuestHostEvent::Window(WindowEvent::Lifecycle(LifecycleEvent::Resumed)),
        GuestHostEvent::Window(WindowEvent::RedrawRequested(foreign_wid)),
        GuestHostEvent::Window(WindowEvent::DeepLink(deep_link)),
        GuestHostEvent::Window(WindowEvent::System(SystemEvent::LocaleChanged(
            "en-US".to_string(),
        ))),
        GuestHostEvent::Window(WindowEvent::CloseRequested(foreign_wid)),
        GuestHostEvent::System(SystemEvent::ThemeChanged(ThemeMode::Light)),
        GuestHostEvent::HttpChunk {
            request_id: 1,
            status: 200,
            headers_json: String::new(),
            chunk: b"ok".to_vec(),
            done: true,
        },
        GuestHostEvent::StorageResult {
            op_id: 2,
            ok: true,
            payload: Vec::new(),
        },
    ];
    for ev in all_guest_events.iter() {
        let _: bool = app.dispatch_guest_host_event(ev);
    }

    let storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let mut bridge: AppGuestHostBridge =
        AppGuestHostBridge::with_host_services(storage.clone(), false, 1.0)
            .with_http_handler(Some(guest_handler));
    assert_eq!(bridge.http_start(&[]), 0);
    assert_eq!(bridge.http_start(b"{\"url\":\"ftp://bad.test\"}"), 0);
    assert_eq!(bridge.http_start(&[20, 0, 0, 0, b'x']), 0);
    let json_http_id: u64 = bridge.http_start(b"{\"url\":\"http://127.0.0.1/json\"}");
    assert!(json_http_id > 0);
    let bin_http_url: &[u8] = b"http://127.0.0.1/bin";
    let mut bin_http_req: Vec<u8> = (bin_http_url.len() as u32).to_le_bytes().to_vec();
    bin_http_req.extend_from_slice(bin_http_url);
    assert!(bridge.http_start(&bin_http_req) > 0);
    assert!(bridge.http_start(b"http://127.0.0.1/cancel") > 0);
    assert!(bridge.http_start(b"http://127.0.0.1/fail") > 0);
    bridge.http_cancel(999_999);
    let custom_events: Vec<GuestHostEvent> = bridge.drain_pending_events();
    assert!(custom_events.len() >= 4);

    assert_eq!(bridge.storage_op(&[]), 0);
    assert_eq!(bridge.storage_op(&[APP_GUEST_STORAGE_OP_GET, 0]), 0);
    assert_eq!(
        bridge.storage_op(&[APP_GUEST_STORAGE_OP_GET, 10, 0, 0, 0, b'a']),
        0
    );
    assert_eq!(
        bridge.storage_op(&[APP_GUEST_STORAGE_OP_SET, 1, 0, 0, 0, b'k']),
        0
    );
    assert_eq!(
        bridge.storage_op(&[
            APP_GUEST_STORAGE_OP_SET,
            1,
            0,
            0,
            0,
            b'k',
            10,
            0,
            0,
            0,
            b'v'
        ]),
        0
    );
    assert_eq!(bridge.storage_op(b"NOOP\0key"), 0);
    assert_eq!(bridge.storage_op(&[0xff, 0xfe]), 0);
    assert!(bridge.storage_op(b"SET\0only_key") > 0);
    assert_eq!(storage.get("only_key").as_deref(), Some(""));
    let mut bin_get_missing: Vec<u8> = vec![APP_GUEST_STORAGE_OP_GET];
    bin_get_missing.extend_from_slice(&(7u32).to_le_bytes());
    bin_get_missing.extend_from_slice(b"missing");
    assert!(bridge.storage_op(&bin_get_missing) > 0);
    let mut bin_rm: Vec<u8> = vec![APP_GUEST_STORAGE_OP_REMOVE];
    bin_rm.extend_from_slice(&(8u32).to_le_bytes());
    bin_rm.extend_from_slice(b"only_key");
    assert!(bridge.storage_op(&bin_rm) > 0);
    assert!(bridge.storage_op(&[APP_GUEST_STORAGE_OP_CLEAR]) > 0);
    let _: Vec<GuestHostEvent> = bridge.drain_pending_events();

    if let Ok(listener) = TcpListener::bind("127.0.0.1:0")
        && let Ok(addr) = listener.local_addr()
        && listener.set_nonblocking(true).is_ok()
    {
        let stop_srv: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let stop_srv_worker: Arc<AtomicBool> = Arc::clone(&stop_srv);
        let srv: thread::JoinHandle<()> = thread::spawn(move || {
            let mut served: u8 = 0;
            let srv_deadline: Instant = Instant::now() + Duration::from_secs(10);
            while served < 3
                && !stop_srv_worker.load(Ordering::Acquire)
                && Instant::now() < srv_deadline
            {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _: io::Result<()> = stream.set_nonblocking(false);
                        let mut req_buf: [u8; 512] = [0u8; 512];
                        let _: io::Result<usize> = stream.read(&mut req_buf);
                        if served == 0 {
                            let _: io::Result<()> = stream.write_all(
                                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                            );
                        } else if served == 1 {
                            let _: io::Result<()> = stream.write_all(
                                b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                            );
                        } else {
                            thread::sleep(Duration::from_millis(120));
                            let _: io::Result<()> = stream.write_all(
                                b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nlate",
                            );
                        }
                        let _: io::Result<()> = stream.flush();
                        served += 1;
                    }
                    Err(_) => {
                        thread::sleep(Duration::from_millis(5));
                    }
                }
            }
        });
        let mut curl_bridge: AppGuestHostBridge =
            AppGuestHostBridge::with_host_services(storage, false, 1.0);
        let ok_url: String = format!("http://{addr}/ok");
        let err_url: String = format!("http://{addr}/err");
        let slow_url: String = format!("http://{addr}/slow");
        let ok_id: u64 = curl_bridge.http_start(ok_url.as_bytes());
        assert!(ok_id > 0);
        let mut got_ok: bool = false;
        let mut got_err: bool = false;
        let mut got_cancel: bool = false;
        let deadline_ok: Instant = Instant::now() + Duration::from_secs(5);
        while !got_ok && Instant::now() < deadline_ok {
            for ev in curl_bridge.drain_pending_events().into_iter() {
                if matches!(
                    ev,
                    GuestHostEvent::HttpChunk {
                        request_id,
                        status: 200,
                        ref chunk,
                        done: true,
                        ..
                    } if request_id == ok_id && chunk.as_slice() == b"ok"
                ) {
                    got_ok = true;
                }
            }
            if !got_ok {
                thread::sleep(Duration::from_millis(10));
            }
        }
        assert!(got_ok);

        let err_id: u64 = curl_bridge.http_start(err_url.as_bytes());
        assert!(err_id > 0);
        let deadline_err: Instant = Instant::now() + Duration::from_secs(5);
        while !got_err && Instant::now() < deadline_err {
            for ev in curl_bridge.drain_pending_events().into_iter() {
                if matches!(ev, GuestHostEvent::HttpError { request_id, .. } if request_id == err_id)
                {
                    got_err = true;
                }
            }
            if !got_err {
                thread::sleep(Duration::from_millis(10));
            }
        }
        assert!(got_err);

        let cancel_id: u64 = curl_bridge.http_start(slow_url.as_bytes());
        assert!(cancel_id > 0);
        thread::sleep(Duration::from_millis(25));
        curl_bridge.http_cancel(cancel_id);
        let deadline_cancel: Instant = Instant::now() + Duration::from_secs(5);
        while !got_cancel && Instant::now() < deadline_cancel {
            for ev in curl_bridge.drain_pending_events().into_iter() {
                if matches!(ev, GuestHostEvent::HttpError { request_id, .. } if request_id == cancel_id)
                {
                    got_cancel = true;
                }
            }
            if !got_cancel {
                thread::sleep(Duration::from_millis(10));
            }
        }
        assert!(got_cancel);
        stop_srv.store(true, Ordering::Release);
        let _: thread::Result<()> = srv.join();
    }
    reset_reactive_runtime();
}

#[test]
fn guest_wasm_browser_trap_free_fallback_contracts() {
    reset_reactive_runtime();
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_retain_data_on_uninstall(true);
    let mut app: App =
        App::with_platform(cfg, Box::new(HeadlessPlatform::default())).expect("headless app");
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::rgb(248, 250, 252)),
        );
        let heading: NodeId = ctx.text("Guest Safe Runtime".to_string(), Style::default());
        ctx.append(root, heading);
        root
    });

    let dl: &DisplayList = app.render_guest_display_list(Size::new(800.0, 480.0), 2.0);
    assert!(!dl.get_commands().is_empty());
    assert_eq!(dl.get_viewport(), Size::new(800.0, 480.0));

    let mono_a: u64 = GuestSdkHost::host_now_monotonic_ns();
    let mono_b: u64 = GuestSdkHost::host_now_monotonic_ns();
    assert!(mono_b >= mono_a);

    let storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    assert!(storage.set("guest.theme", "dark").is_ok());
    assert_eq!(storage.get("guest.theme").as_deref(), Some("dark"));
    assert!(storage.remove("guest.theme").is_ok());
    assert_eq!(storage.get("guest.theme"), None);
    assert!(storage.set("guest.lang", "en").is_ok());
    assert!(storage.clear().is_ok());
    assert_eq!(storage.get("guest.lang"), None);

    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(15.0).set_line_height(1.3);
    let det_size: Size = with_native_text_metrics(false, 2.0, || {
        DeterministicTextMeasurer.measure_size("Guest ABI v2 中文 🚀", style, Some(240.0))
    });
    assert!(det_size.get_width() > 0.0);
    assert!(det_size.get_height() > 0.0);
    assert!(GuestSdkHost::host_notify(b"guest:ready"));
    let _clip_ok: bool = SystemCapabilities::write_clipboard("guest-clipboard");
    let _url_ok: bool = SystemCapabilities::open_external_url("https://example.test/guest");
    reset_reactive_runtime();
}

#[test]
fn cjk_kinsoku_prevents_forbidden_line_start_punctuation_and_preserves_size_parity() {
    let forbidden: [char; 11] = [
        '、', '，', '。', '）', '！', '？', '：', '；', '》', '”', '’',
    ];
    let samples: [&str; 3] = [
        "支持中文、英文、数字混合换行测试。",
        "（示例标题）：确认列表项、备注信息，以及结束句号！是否正常？《测试》“引用”‘单引’；结束。",
        "Hello、World，测试布局（自动换行）！",
    ];
    let widths: [f32; 6] = [48.0, 64.0, 80.0, 96.0, 112.0, 128.0];
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style
        .set_font_size(16.0)
        .set_line_height(1.4)
        .set_overflow(TextOverflow::Wrap);

    with_native_text_metrics(false, 1.0, || {
        for sample in samples.iter().copied() {
            for max_w in widths.iter().copied() {
                let layout: TextLayoutResult =
                    DeterministicTextMeasurer.measure(sample, style, Some(max_w));
                let size_only: Size =
                    DeterministicTextMeasurer.measure_size(sample, style, Some(max_w));
                assert!(
                    (layout.get_size().get_width() - size_only.get_width()).abs() < 0.05,
                    "width mismatch for max_w={max_w}: layout={:?} size_only={:?}",
                    layout.get_size(),
                    size_only
                );
                assert!(
                    (layout.get_size().get_height() - size_only.get_height()).abs() < 0.05,
                    "height mismatch for max_w={max_w}: layout={:?} size_only={:?}",
                    layout.get_size(),
                    size_only
                );
                let mut spans: Vec<TextLineSpan> = Vec::new();
                DeterministicTextMeasurer.wrap_text_spans_into(
                    sample,
                    style,
                    Some(max_w),
                    &mut spans,
                );
                assert_eq!(spans.len(), layout.get_lines().len());
                for (line_idx, line) in layout.get_lines().iter().enumerate() {
                    if line_idx > 0 {
                        let first_ch: Option<char> = line.get_text().chars().next();
                        assert!(
                            first_ch.is_none_or(|ch: char| !forbidden.contains(&ch)),
                            "line {line_idx} starts with forbidden CJK punctuation {:?} at max_w={max_w}: {:?}",
                            first_ch,
                            line.get_text()
                        );
                    }
                }
            }
        }
    });
}

#[test]
fn platform_kind_guest_host_platform_override_and_host_locale_propagation() {
    reset_reactive_runtime();
    let native_plat: PlatformKind = PlatformKind::current();
    PlatformKind::set_guest_host_platform(PlatformKind::Android);
    assert_eq!(PlatformKind::current(), PlatformKind::Android);
    assert!(PlatformKind::current().is_mobile());
    assert_eq!(
        GpuFrameSubmission::detect_current_platform(),
        PlatformKind::Android
    );
    PlatformKind::set_guest_host_platform(PlatformKind::Ios);
    assert_eq!(PlatformKind::current(), PlatformKind::Ios);
    assert!(PlatformKind::current().is_mobile());
    PlatformKind::clear_guest_host_platform();
    assert_eq!(PlatformKind::current(), native_plat);

    let (app, _wid): (App, WindowId) = headless_test_app();
    let _: bool = app
        .get_context()
        .get_locale()
        .set_if_changed("zh-CN".to_string());
    let init: GuestHostInit = app.build_guest_host_init("0.75.3");
    assert_eq!(init.get_locale(), "zh-CN");
    reset_reactive_runtime();
}

#[test]
fn guest_hot_swap_record_active_preserves_confirmed_health_and_staging_state() {
    let tmp_dir: PathBuf = env::temp_dir().join(format!(
        "euv-test-guest-cold-confirm-{}",
        GuestSdkHost::host_now_monotonic_ns()
    ));
    let _: Result<(), io::Error> = fs::create_dir_all(&tmp_dir);
    let wasm_bytes: Vec<u8> = b"\0asm\x01\0\0\0".to_vec();
    let sha: String = DynamicCrypto::sha256_hex(&wasm_bytes);
    let store: GuestPersistenceStore = GuestPersistenceStore::new(tmp_dir.clone());
    let meta1: GuestPersistenceMetadata = store
        .record_active("0.75.3", &sha, "", &wasm_bytes)
        .expect("record active");
    assert!(!meta1.get_health_confirmed());
    assert_eq!(meta1.get_boot_attempts(), 0);
    store.confirm_healthy(&sha).expect("confirm healthy");

    let meta_after_same: GuestPersistenceMetadata = store
        .record_active("0.75.3", &sha, "", &wasm_bytes)
        .expect("idempotent record active");
    assert!(meta_after_same.get_health_confirmed());
    assert_eq!(meta_after_same.get_boot_attempts(), 0);

    let decision1: GuestBootDecision = store
        .prepare_cold_start("0.75.0", None)
        .expect("cold start 1");
    assert!(matches!(decision1, GuestBootDecision::LoadActive { .. }));
    let decision2: GuestBootDecision = store
        .prepare_cold_start("0.75.0", None)
        .expect("cold start 2");
    assert!(matches!(decision2, GuestBootDecision::LoadActive { .. }));
    let decision3: GuestBootDecision = store
        .prepare_cold_start("0.75.0", None)
        .expect("cold start 3");
    assert!(matches!(decision3, GuestBootDecision::LoadActive { .. }));

    let mgr: GuestHotSwapManager = GuestHotSwapManager::new(GuestRuntimeConfig::default());
    assert!(!mgr.is_staging());
    assert!(!mgr.is_health_confirmed());
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn touch_drag_engages_at_six_dp_slop_without_ten_dp_dead_zone() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(360, 640).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless scroll app");
    let wid: WindowId = app.get_window_state().get_id();
    let scroll_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroll_node_capture: Rc<Cell<NodeId>> = Rc::clone(&scroll_node_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroller: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(640.0))
                .overflow(Overflow::Scroll),
        );
        let tall: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(2400.0))
                .background(Color::rgb(240, 244, 248)),
        );
        ctx.append(scroller, tall);
        scroll_node_capture.set(scroller);
        scroller
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let scroller_id: NodeId = scroll_node_cell.get();
    assert_ne!(scroller_id, NodeId::default());

    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 180.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 180.0, 312.0),
    ));
    let _: FrameStats = app.step_frame().expect("drag frame");
    let offset_after_8dp: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroller_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                .unwrap_or_default()
        },
        Point::default(),
    );
    assert!(
        offset_after_8dp.get_y() > 0.5,
        "8dp vertical finger drag must already exceed 6dp touch slop and scroll, got y={}",
        offset_after_8dp.get_y()
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 180.0, 312.0),
    ));
    reset_reactive_runtime();
}

fn assert_release_updater_resumes_stalled_and_failed_downloads_on_foreground_return() {
    let curl_args: Vec<String> = build_curl_args(
        "https://example.com/app.dmg",
        "/tmp/app.hdr",
        "/tmp/app.dmg.part",
        true,
        false,
    );
    assert!(curl_args.iter().any(|a: &String| a == "--speed-limit"));
    assert!(curl_args.iter().any(|a: &String| a == "--speed-time"));
    assert!(curl_args.iter().any(|a: &String| a == "-C"));
    assert!(should_remove_partial_file(true, 256, "socket reset"));
    assert!(should_remove_partial_file(false, 0, "socket reset"));
    assert!(should_remove_partial_file(
        false,
        256,
        "HTTP 416 range error"
    ));
    assert!(!should_remove_partial_file(false, 256, "socket reset"));
    let tmp_dir: PathBuf =
        env::temp_dir().join(format!("euv-ota-bg-resume-{}", context_monotonic_wall_ms()));
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let release_json: String = json!([{
        "tag_name": "v0.99.1",
        "name": "v0.99.1",
        "body": "OTA resume test",
        "html_url": "https://github.com/euv-dev/euv/releases/tag/v0.99.1",
        "published_at": "2026-12-23T00:00:00Z",
        "draft": false,
        "prerelease": false,
        "assets": [
            {
                "name": "EuvShowcase-0.99.1-macos-arm64.dmg",
                "browser_download_url": "https://example.com/releases/download/v0.99.1/EuvShowcase-0.99.1-macos-arm64.dmg",
                "size": 1024,
                "content_type": "application/octet-stream"
            }
        ]
    }])
    .to_string();
    let attempt_counter: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let attempt_for_cb: Arc<AtomicU64> = Arc::clone(&attempt_counter);
    let json_for_cb: String = release_json.clone();
    ReleaseUpdateController::register_http_handler(Some(Arc::new(
        move |_url: &str,
              dest: Option<&Path>,
              on_prog: &dyn Fn(u64, u64),
              cancel: &AtomicBool|
              -> Result<Vec<u8>, String> {
            if dest.is_none() {
                return Ok(json_for_cb.as_bytes().to_vec());
            }
            let dest_path: &Path = dest.unwrap();
            let part_path: PathBuf =
                PathBuf::from(format!("{}{RELEASE_PART_EXT}", dest_path.display()));
            if let Some(parent) = dest_path.parent() {
                let _: io::Result<()> = fs::create_dir_all(parent);
            }
            let call_num: u64 = attempt_for_cb.fetch_add(1, Ordering::SeqCst);
            if call_num == 0 {
                fs::write(&part_path, vec![0xAB_u8; 256]).unwrap();
                on_prog(256, 1024);
                for _ in 0..80 {
                    if cancel.load(Ordering::Acquire) {
                        return Err(UPDATER_ERR_CANCELLED.to_string());
                    }
                    sleep(Duration::from_millis(10));
                }
                return Err("simulated stall".to_string());
            }
            if call_num == 1 {
                let resumed_len: u64 = fs::metadata(&part_path)
                    .map(|m: fs::Metadata| m.len())
                    .unwrap_or(0);
                assert_eq!(resumed_len, 256);
                fs::write(dest_path, vec![0xCD_u8; 1024]).unwrap();
                let _: io::Result<()> = fs::remove_file(&part_path);
                on_prog(1024, 1024);
                return Ok(Vec::new());
            }
            if call_num == 2 {
                fs::write(&part_path, vec![0xEF_u8; 128]).unwrap();
                on_prog(128, 1024);
                return Err("socket dropped in background".to_string());
            }
            let resumed_len: u64 = fs::metadata(&part_path)
                .map(|m: fs::Metadata| m.len())
                .unwrap_or(0);
            assert_eq!(resumed_len, 128);
            fs::write(dest_path, vec![0x77_u8; 1024]).unwrap();
            let _: io::Result<()> = fs::remove_file(&part_path);
            on_prog(1024, 1024);
            Ok(Vec::new())
        },
    )));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.76.5".to_string());
    ctrl.set_download_dir(tmp_dir.clone());
    ctrl.set_auto_install(false);
    ctrl.set_target(ReleaseTarget::new(
        PlatformKind::MacOs,
        "aarch64".to_string(),
        false,
    ));
    ctrl.on_background();
    assert!(ctrl.on_foreground().is_none());
    assert!(ctrl.start_check());
    let mut checked: bool = false;
    for _ in 0..50 {
        if let Some(snap) = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT)
            && snap.get_phase() == ReleaseUpdatePhase::Available
        {
            checked = true;
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(checked);
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    let mut saw_part: bool = false;
    for _ in 0..50 {
        if let Some(snap) = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT)
            && snap.get_downloaded_bytes() == 256
        {
            saw_part = true;
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(saw_part);
    assert!(ctrl.on_foreground().is_none());
    ctrl.on_background();
    let resumed_snap: ReleaseUpdateSnapshot = ctrl
        .on_foreground()
        .expect("foreground return must resume backgrounded active download");
    assert_eq!(resumed_snap.get_phase(), ReleaseUpdatePhase::Downloading);
    assert_eq!(resumed_snap.get_downloaded_bytes(), 256);
    assert_eq!(resumed_snap.get_detail(), UPDATER_DETAIL_RESUMING);
    let mut ready_after_resume: bool = false;
    for _ in 0..80 {
        if let Some(snap) = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT)
            && snap.get_phase() == ReleaseUpdatePhase::ReadyToInstall
        {
            ready_after_resume = true;
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(ready_after_resume);
    assert!(ctrl.on_foreground().is_none());
    let _: io::Result<()> = fs::remove_file(
        tmp_dir
            .join("0.99.1")
            .join("EuvShowcase-0.99.1-macos-arm64.dmg"),
    );
    assert!(ctrl.start_download(ReleaseUpdateKind::Installer));
    ctrl.on_background();
    let mut saw_bg_fail: bool = false;
    for _ in 0..50 {
        if let Some(snap) = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT)
            && snap.get_phase() == ReleaseUpdatePhase::Failed
        {
            saw_bg_fail = true;
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(saw_bg_fail);
    let recovered_snap: ReleaseUpdateSnapshot = ctrl
        .on_foreground()
        .expect("foreground return must recover download that failed while backgrounded");
    assert_eq!(recovered_snap.get_phase(), ReleaseUpdatePhase::Downloading);
    assert_eq!(recovered_snap.get_downloaded_bytes(), 128);
    let mut ready_after_fail: bool = false;
    for _ in 0..80 {
        if let Some(snap) = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT)
            && snap.get_phase() == ReleaseUpdatePhase::ReadyToInstall
        {
            ready_after_fail = true;
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(ready_after_fail);
    ReleaseUpdateController::register_http_handler(None);
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn updater_content_length_handles_redirects_206_resume_and_active_wasm_check() {
    let redirect_only: &str =
        "HTTP/2 302 \r\nlocation: https://objects.example/app.wasm\r\ncontent-length: 562\r\n\r\n";
    assert_eq!(parse_final_content_length_with_resume(redirect_only, 0), 0);
    let redirect_then_200: &str =
        "HTTP/2 302 \r\ncontent-length: 562\r\n\r\nHTTP/2 200 \r\ncontent-length: 10485760\r\n\r\n";
    assert_eq!(
        parse_final_content_length_with_resume(redirect_then_200, 0),
        10_485_760
    );
    let resumed_206: &str = "HTTP/2 302 \r\ncontent-length: 0\r\n\r\nHTTP/2 206 \r\ncontent-length: 4000000\r\ncontent-range: bytes 6000000-9999999/10000000\r\n\r\n";
    assert_eq!(
        parse_final_content_length_with_resume(resumed_206, 0),
        10_000_000
    );
    let mut snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_downloaded_bytes(6_000_000)
        .set_total_bytes(10_000_000);
    assert_eq!(snap.progress_percent(), Some(60));
    assert!((snap.progress_fraction() - 0.60).abs() < 0.001);
    let mut headless_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
    assert!(headless_cfg.get_mode() == AppMode::Headless);
    let headless_app: App = App::new(headless_cfg).expect("unified App::new headless");
    assert_eq!(headless_app.platform_kind(), PlatformKind::Headless);
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(1);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-active-guest-poll-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(&tmp_dir);
    let wasm_v1: Vec<u8> =
        build_eb_guest_v2_wasm("0.77.1", Color::rgba(16, 48, 96, 255), false, false);
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.77.0".to_string());
    ctrl.set_download_dir(tmp_dir.clone());
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    )));
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_v1, "0.77.1".to_string(), None, None)
        .expect("stage active guest");
    assert!(wait_eb_guest_staged(&mgr_rc));
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &GuestHostInit::default(),
            Box::new(AppGuestHostBridge::new()),
            Size::new(320.0, 200.0),
            1.0,
        )
        .expect("commit active guest");
    assert!(ctrl.poll(None, "").is_some());
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert!(ctrl.snapshot().get_full_app_wasm_active());
    assert!(ctrl.poll(None, "").is_none());
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn guest_display_list_ticks_caret_blink_maximize_scroll_cancel_and_exit() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 300);
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::new(cfg).expect("headless guest runner app");
    let inp_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inp_slot: Rc<Cell<NodeId>> = Rc::clone(&inp_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root_style: Style = Style::default()
            .width(Length::Percent(100.0))
            .height(Length::Percent(100.0));
        let root: NodeId = ctx.view(root_style);
        let inp_style: Style = Style::default()
            .width(Length::Number(240.0))
            .height(Length::Number(36.0));
        let inp: NodeId = ctx.input(InputNodeState::default(), inp_style);
        inp_slot.set(inp);
        ctx.append(root, inp);
        root
    });
    let _: &DisplayList = app.render_guest_display_list(Size::new(400.0, 300.0), 2.0);
    assert!(!app.has_active_guest_animation());
    let real_inp: NodeId = inp_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(real_inp));
        },
        (),
    );
    for _ in 0..16 {
        let _: &DisplayList =
            app.render_guest_display_list_with_dt(Size::new(400.0, 300.0), 2.0, 0.04);
    }
    assert!(app.get_caret_blink_secs() > 0.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(None);
        },
        (),
    );
    let _: &DisplayList =
        app.render_guest_display_list_with_dt(Size::new(400.0, 300.0), 2.0, 0.016);
    assert_eq!(app.get_caret_blink_secs(), 0.0);
    request_toggle_window_maximize();
    request_cancel_scroll_inertia();
    let _: &DisplayList =
        app.render_guest_display_list_with_dt(Size::new(400.0, 300.0), 2.0, 0.016);
    assert!(app.get_running());
    let _: bool = app.get_context().get_exit_requested().set(true);
    let _: &DisplayList =
        app.render_guest_display_list_with_dt(Size::new(400.0, 300.0), 2.0, 0.016);
    assert!(!app.get_running());
}

#[test]
fn round2_app_mode_enum_and_updater_progress_and_size_invariants() {
    assert_eq!(AppMode::default(), AppMode::Windowed);
    let default_cfg: AppConfig = AppConfig::default();
    assert_eq!(default_cfg.get_mode(), AppMode::Windowed);
    let mut headless_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
    assert_eq!(headless_cfg.get_mode(), AppMode::Headless);
    let headless_app: App = App::new(headless_cfg).expect("AppMode::Headless app");
    assert_eq!(headless_app.platform_kind(), PlatformKind::Headless);
    let partial_no_range: &str = "HTTP/2 206 \r\ncontent-length: 2500\r\n\r\n";
    assert_eq!(
        parse_final_content_length_with_resume(partial_no_range, 1000),
        3500
    );
    let partial_with_range: &str =
        "HTTP/2 206 \r\ncontent-length: 2500\r\ncontent-range: bytes 1000-3499/4000\r\n\r\n";
    assert_eq!(
        parse_final_content_length_with_resume(partial_with_range, 1000),
        4000
    );
    let redirect_then_206: &str =
        "HTTP/2 302 \r\ncontent-length: 120\r\n\r\nHTTP/2 206 \r\ncontent-length: 500\r\n\r\n";
    assert_eq!(
        parse_final_content_length_with_resume(redirect_then_206, 200),
        700
    );
    let curl_args: Vec<String> = build_curl_args(
        "https://example.com/a.wasm",
        "/tmp/h",
        "/tmp/p",
        true,
        false,
    );
    assert!(
        curl_args
            .iter()
            .any(|arg: &String| arg == UPDATER_CURL_NO_BUFFER)
    );
    let mut snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_downloaded_bytes(0)
        .set_total_bytes(0);
    assert_eq!(snap.progress_fraction(), 0.0);
    assert_eq!(snap.progress_percent(), None);
    let _: &mut ReleaseUpdateSnapshot = snap
        .set_phase(ReleaseUpdatePhase::Verifying)
        .set_downloaded_bytes(400)
        .set_total_bytes(1000);
    assert_eq!(snap.progress_fraction(), 1.0);
    assert_eq!(snap.progress_percent(), Some(100));
    let _: &mut ReleaseUpdateSnapshot = snap.set_total_bytes(0);
    assert_eq!(snap.progress_fraction(), 1.0);
    assert_eq!(snap.progress_percent(), None);
}

fn assert_updater_round2_authoritative_progress_and_stale_part_cleanup() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(2);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-r2-updater-prog-{stamp}"));
    let ver_dir: PathBuf = tmp_dir.join("0.77.9");
    let _: io::Result<()> = fs::create_dir_all(&ver_dir);
    let stale_part: PathBuf = ver_dir.join("euv-showcase-guest.wasm.part");
    let _: io::Result<()> = fs::write(&stale_part, vec![0xAAu8; 2048]);
    let wasm_payload: Vec<u8> =
        build_eb_guest_v2_wasm("0.77.9", Color::rgba(20, 40, 80, 255), false, false);
    let actual_len: u64 = wasm_payload.len() as u64;
    let fake_declared: u64 = actual_len.saturating_add(500);
    let wasm_clone: Vec<u8> = wasm_payload.clone();
    let asset_url: String = format!(
        "{}{}{}",
        "https:", "/", "/example.invalid/euv-showcase-guest.wasm"
    );
    ReleaseUpdateController::register_http_handler(Some(Arc::new(
        move |url: &str,
              dest: Option<&Path>,
              on_progress: &dyn Fn(u64, u64),
              _cancel: &AtomicBool| {
            if url.contains("/releases") {
                let json: String = format!(
                    r#"[{{"tag_name":"v0.77.9","name":"v0.77.9","draft":false,"prerelease":false,"assets":[{{"name":"euv-showcase-guest.wasm","browser_download_url":"{asset_url}","size":{fake_declared}}}]}}]"#
                );
                return Ok(json.into_bytes());
            }
            let half: u64 = actual_len / 2;
            on_progress(half, actual_len);
            on_progress(actual_len, actual_len);
            if let Some(path) = dest {
                let _: io::Result<()> = fs::write(path, &wasm_clone);
                return Ok(Vec::new());
            }
            Ok(wasm_clone.clone())
        },
    )));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.77.0".to_string());
    ctrl.set_download_dir(tmp_dir.clone());
    assert!(ctrl.start_check());
    let mut available: bool = false;
    for _ in 0..80 {
        if let Some(s) = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT)
            && s.get_phase() == ReleaseUpdatePhase::Available
        {
            available = true;
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(available);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    )));
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    assert!(!stale_part.exists());
    let mut saw_authoritative_total: bool = false;
    let mut saw_complete: bool = false;
    for _ in 0..120 {
        if let Some(s) = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT) {
            if s.get_total_bytes() == actual_len && s.get_downloaded_bytes() > 0 {
                saw_authoritative_total = true;
            }
            if matches!(
                s.get_phase(),
                ReleaseUpdatePhase::Verifying | ReleaseUpdatePhase::AppliedWasm
            ) {
                assert_eq!(s.progress_fraction(), 1.0);
                saw_complete = true;
                break;
            }
        }
        sleep(Duration::from_millis(10));
    }
    assert!(saw_authoritative_total);
    assert!(saw_complete);
    ReleaseUpdateController::register_http_handler(None);
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn notification_target_route_propagates_across_progress_system_island_and_updater() {
    let ok_active: bool = SystemCapabilities::notify_progress(
        "dl-route-test",
        "Downloading Update",
        "45% complete",
        Some(45),
        true,
        Some("euv://settings"),
    );
    assert!(ok_active);
    let rec: ProgressNotificationRecord =
        SystemCapabilities::last_progress_notification().expect("progress notification recorded");
    assert_eq!(rec.0, "dl-route-test");
    assert_eq!(rec.3, Some(45));
    assert!(rec.4);
    assert_eq!(rec.5, "euv://settings");
    let header_with_route: String = format_progress_notification_header(
        "dl-route-test",
        "Downloading Update",
        Some(45),
        "active",
        "euv://settings",
    );
    assert_eq!(
        header_with_route,
        "dl-route-test|45|active|Downloading Update|euv://settings"
    );
    let header_plain: String = format_progress_notification_header(
        "dl-route-test",
        "Downloading Update",
        Some(45),
        "active",
        "",
    );
    assert_eq!(header_plain, "dl-route-test|45|active|Downloading Update");
    let mut sys_notif: SystemNotification = SystemNotification::new(
        "notif-win".to_string(),
        "Window Alert".to_string(),
        "Tap to jump".to_string(),
    );
    let _: &mut SystemNotification = sys_notif.set_target_route("euv://window".to_string());
    assert_eq!(sys_notif.get_target_route(), "euv://window");
    let mut island: LiveActivityContent =
        LiveActivityContent::new("Live Task".to_string(), "Active".to_string());
    let _: &mut LiveActivityContent = island.set_target_route("euv://window".to_string());
    assert_eq!(island.get_target_route(), "euv://window");
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.77.14".to_string());
    ctrl.set_notification_target("euv://settings".to_string());
    assert_eq!(ctrl.get_notification_target(), "euv://settings");
    assert!(SystemCapabilities::cancel_progress_notification(
        "dl-route-test"
    ));
}

#[test]
fn hot_update_url_matching_handles_loopback_ports_paths_and_events() {
    assert!(UpdateClientConfig::hot_update_url_matches(
        "http://127.0.0.1:8787/",
        "http://localhost:8787"
    ));
    assert!(UpdateClientConfig::hot_update_url_matches(
        "http://[::1]:8787",
        "http://127.0.0.1:8787/"
    ));
    assert!(!UpdateClientConfig::hot_update_url_matches(
        "http://127.0.0.1:8787",
        "http://127.0.0.1:8788"
    ));
    assert!(!UpdateClientConfig::hot_update_url_matches(
        "http://192.168.1.5:8787",
        "http://192.168.1.6:8787"
    ));
    assert!(UpdateClientConfig::hot_update_url_matches(
        "http://example.com:80/ota",
        "http://example.com/ota/"
    ));
    assert!(UpdateClientConfig::hot_update_url_matches(
        "https://example.com:443/ota",
        "https://example.com/ota"
    ));
    assert!(!UpdateClientConfig::hot_update_url_matches(
        "http://example.com/ota",
        "https://example.com/ota"
    ));
    let mut evt: ReleaseActivatedEvent = ReleaseActivatedEvent::new(
        1,
        "demo".to_string(),
        "dev".to_string(),
        "abi1-data".to_string(),
        1,
        2,
        "0".repeat(64),
    );
    let _: &mut ReleaseActivatedEvent = evt
        .set_server_url("http://127.0.0.1:8788".to_string())
        .set_advertised_urls(vec!["http://192.168.1.10:8788".to_string()]);
    assert!(UpdateClientConfig::hot_update_url_matches_event(
        "http://localhost:8788",
        &evt
    ));
    assert!(UpdateClientConfig::hot_update_url_matches_event(
        "http://192.168.1.10:8788/",
        &evt
    ));
    assert!(!UpdateClientConfig::hot_update_url_matches_event(
        "http://127.0.0.1:8787",
        &evt
    ));
}
