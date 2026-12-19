use super::*;

fn headless_test_app() -> (App, WindowId) {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let app: App = App::headless(cfg).expect("headless app should initialize");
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
        let cfg: SceneErrorBoundaryConfig = SceneErrorBoundaryConfig::named("mount-iso")
            .with_max_consecutive_faults(2)
            .with_reset_key(reset_key)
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
            SceneErrorBoundaryConfig::named("edge-sync-fault").with_reset_key(reset_key);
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
        false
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
        true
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
    assert!(
        upgraded_ctrl
            .restore_persisted_wasm(Some(&restart_mgr), RELEASE_HOT_UPDATE_SLOT)
            .is_none()
    );
    assert!(!active_wasm_manifest_path(&stage_dir).exists());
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
}

#[test]
fn indefinite_column_ignores_percent_flex_basis_on_mobile_portrait() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(412, 915).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::headless(cfg).expect("portrait headless app should initialize");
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
