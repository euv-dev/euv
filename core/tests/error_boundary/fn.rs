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
    let dead_tripper: Rc<ErrorBoundaryTripper> = Rc::new(ErrorBoundaryTripper::new(
        Rc::clone(&dead_disposed),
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
