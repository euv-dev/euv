use super::*;

fn hover_mouse_event(pos_x: f32, pos_y: f32) -> PointerEvent {
    PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(pos_x, pos_y),
        PointerButton::Primary,
        0.0,
        Modifiers::default(),
    )
}

fn pressed_mouse_event(pos_x: f32, pos_y: f32) -> PointerEvent {
    PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(pos_x, pos_y),
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    )
}

fn build_headless_hover_app(width: u32, height: u32) -> (App, WindowId) {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    (app, wid)
}

#[test]
fn test_hover_clears_when_pointer_moves_outside_viewport_all_edges() {
    let (mut app, wid): (App, WindowId) = build_headless_hover_app(400, 300);
    let enters: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let leaves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let box_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let box_c: Rc<Cell<NodeId>> = Rc::clone(&box_cell);
    let enters_c: Rc<Cell<u32>> = Rc::clone(&enters);
    let leaves_c: Rc<Cell<u32>> = Rc::clone(&leaves);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = current_context();
        let mut style: Style = Style::default()
            .width(Length::Number(400.0))
            .height(Length::Number(300.0))
            .background(Color::hex(0x1E293B));
        style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let box_id: NodeId = ctx.view(style);
        ctx.on_hover(box_id, move |ev: &Event| match ev.get_kind() {
            EventKind::PointerEnter => {
                enters_c.set(enters_c.get().saturating_add(1));
            }
            EventKind::PointerLeave => {
                leaves_c.set(leaves_c.get().saturating_add(1));
            }
            _ => {}
        });
        box_c.set(box_id);
        box_id
    });
    let box_id: NodeId = box_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let mut hover_paint: PaintStyle = PaintStyle::default();
            hover_paint.set_background(Some(Color::hex(0x334155)));
            if let Some(node) = tree.get_node_mut(box_id) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let outside_samples: [(f32, f32); 6] = [
        (-1.0, 150.0),
        (200.0, -0.5),
        (400.0, 150.0),
        (450.0, 150.0),
        (200.0, 300.0),
        (f32::NAN, 100.0),
    ];
    for (idx, (out_x, out_y)) in outside_samples.iter().copied().enumerate() {
        let expected: u32 = (idx as u32) + 1;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            hover_mouse_event(200.0, 150.0),
        ));
        assert_eq!(enters.get(), expected);
        assert_eq!(app.get_last_cursor(), CursorIcon::Pointer);
        let hovered_before: bool = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_focus().hovered_node() == Some(box_id)
                    && tree
                        .get_node(box_id)
                        .is_some_and(|n: &SceneNode| n.get_interaction().get_hovered())
            },
            false,
        );
        assert!(hovered_before);
        let rev_before: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            hover_mouse_event(out_x, out_y),
        ));
        let rev_after: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
        assert!(rev_after > rev_before);
        assert_eq!(leaves.get(), expected);
        assert_eq!(app.get_last_cursor(), CursorIcon::Default);
        let hovered_after: bool = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_focus().hovered_node().is_some()
                    || tree
                        .get_node(box_id)
                        .is_some_and(|n: &SceneNode| n.get_interaction().get_hovered())
            },
            true,
        );
        assert!(!hovered_after);
    }
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(f32::INFINITY, 50.0),
    ));
    assert_eq!(enters.get(), outside_samples.len() as u32);
    assert_eq!(leaves.get(), outside_samples.len() as u32);
}

#[test]
fn test_hover_outside_viewport_never_hits_overflowing_or_edge_nodes() {
    let (mut app, wid): (App, WindowId) = build_headless_hover_app(300, 200);
    let enters: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let enters_wide: Rc<Cell<u32>> = Rc::clone(&enters);
    let enters_neg: Rc<Cell<u32>> = Rc::clone(&enters);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(300.0))
                .height(Length::Number(200.0)),
        );
        let mut wide_style: Style = Style::default()
            .width(Length::Number(600.0))
            .height(Length::Number(400.0))
            .background(Color::hex(0x2563EB));
        wide_style.get_mut_layout().set_position(Position::Absolute);
        wide_style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let wide_id: NodeId = ctx.view(wide_style);
        let mut neg_style: Style = Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(120.0))
            .background(Color::hex(0x0EA5E9));
        neg_style.get_mut_layout().set_position(Position::Absolute);
        neg_style
            .get_mut_paint()
            .set_transform(Transform2D::new(-60.0, -30.0, 1.0, 1.0, 0.0));
        neg_style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let neg_id: NodeId = ctx.view(neg_style);
        ctx.on_hover(wide_id, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::PointerEnter) {
                enters_wide.set(enters_wide.get().saturating_add(1));
            }
        });
        ctx.on_hover(neg_id, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::PointerEnter) {
                enters_neg.set(enters_neg.get().saturating_add(1));
            }
        });
        ctx.append_many(root, &[wide_id, neg_id]);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outside_points: [(f32, f32); 6] = [
        (-25.0, 20.0),
        (10.0, -10.0),
        (300.0, 50.0),
        (450.0, 100.0),
        (100.0, 200.0),
        (500.0, 350.0),
    ];
    for (out_x, out_y) in outside_points.iter().copied() {
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            hover_mouse_event(out_x, out_y),
        ));
    }
    assert_eq!(enters.get(), 0);
    assert_eq!(app.get_last_cursor(), CursorIcon::Default);
    let hovered_opt: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().hovered_node(), None);
    assert_eq!(hovered_opt, None);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(150.0, 100.0),
    ));
    assert_eq!(enters.get(), 1);
    assert_eq!(app.get_last_cursor(), CursorIcon::Pointer);
}

#[test]
fn test_pointer_leave_clears_hover_and_scroll_does_not_rehover() {
    let (mut app, wid): (App, WindowId) = build_headless_hover_app(400, 300);
    let enters: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let leaves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let item_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let item_c: Rc<Cell<NodeId>> = Rc::clone(&item_cell);
    let enters_c: Rc<Cell<u32>> = Rc::clone(&enters);
    let leaves_c: Rc<Cell<u32>> = Rc::clone(&leaves);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = current_context();
        let scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0)),
        );
        let mut item_style: Style = Style::default()
            .width(Length::Number(380.0))
            .height(Length::Number(200.0))
            .background(Color::hex(0x1E293B));
        item_style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let item_id: NodeId = ctx.view(item_style);
        ctx.on_hover(item_id, move |ev: &Event| match ev.get_kind() {
            EventKind::PointerEnter => {
                enters_c.set(enters_c.get().saturating_add(1));
            }
            EventKind::PointerLeave => {
                leaves_c.set(leaves_c.get().saturating_add(1));
            }
            _ => {}
        });
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(380.0))
                .height(Length::Number(800.0)),
        );
        ctx.append_many(scroll, &[item_id, filler]);
        item_c.set(item_id);
        scroll
    });
    let item_id: NodeId = item_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let mut hover_paint: PaintStyle = PaintStyle::default();
            hover_paint.set_background(Some(Color::hex(0x475569)));
            if let Some(node) = tree.get_node_mut(item_id) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(100.0, 100.0),
    ));
    assert_eq!(enters.get(), 1);
    assert_eq!(leaves.get(), 0);
    assert_eq!(app.get_last_cursor(), CursorIcon::Pointer);
    let rev_before: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
    app.dispatch_window_event(WindowEvent::PointerLeave(wid));
    let rev_after: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
    assert!(rev_after > rev_before);
    assert_eq!(leaves.get(), 1);
    assert_eq!(app.get_last_cursor(), CursorIcon::Default);
    let hovered_after_leave: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().hovered_node(), None);
    assert_eq!(hovered_after_leave, None);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 40.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(enters.get(), 1);
    let hovered_after_scroll: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().hovered_node(), None);
    assert_eq!(hovered_after_scroll, None);
}

#[test]
fn test_focus_lost_clears_hover_and_resets_cursor() {
    let (mut app, wid): (App, WindowId) = build_headless_hover_app(320, 240);
    let leaves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let leaves_c: Rc<Cell<u32>> = Rc::clone(&leaves);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = current_context();
        let mut style: Style = Style::default()
            .width(Length::Number(320.0))
            .height(Length::Number(240.0));
        style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let btn_id: NodeId = ctx.view(style);
        ctx.on_hover(btn_id, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::PointerLeave) {
                leaves_c.set(leaves_c.get().saturating_add(1));
            }
        });
        btn_id
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(wid, hover_mouse_event(80.0, 80.0)));
    assert_eq!(app.get_last_cursor(), CursorIcon::Pointer);
    app.dispatch_window_event(WindowEvent::Focused(wid, false));
    assert_eq!(leaves.get(), 1);
    assert_eq!(app.get_last_cursor(), CursorIcon::Default);
    let hovered_opt: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().hovered_node(), None);
    assert_eq!(hovered_opt, None);
}

#[test]
fn test_active_drag_continues_outside_viewport_without_spurious_hover() {
    let (mut app, wid): (App, WindowId) = build_headless_hover_app(300, 200);
    let drag_moves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let outside_enters: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let drag_moves_c: Rc<Cell<u32>> = Rc::clone(&drag_moves);
    let outside_enters_c: Rc<Cell<u32>> = Rc::clone(&outside_enters);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(300.0))
                .height(Length::Number(200.0)),
        );
        let drag_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(120.0))
                .background(Color::hex(0x0EA5E9)),
        );
        ctx.on_pointer_down(drag_id, |_: &Event| {});
        ctx.on_pointer_move(drag_id, move |_: &Event| {
            drag_moves_c.set(drag_moves_c.get().saturating_add(1));
        });
        let mut overflow_style: Style = Style::default()
            .width(Length::Number(200.0))
            .height(Length::Number(120.0))
            .background(Color::hex(0x22C55E));
        overflow_style
            .get_mut_layout()
            .set_position(Position::Absolute);
        overflow_style
            .get_mut_paint()
            .set_transform(Transform2D::new(320.0, 0.0, 1.0, 1.0, 0.0));
        let overflow_id: NodeId = ctx.view(overflow_style);
        ctx.on_hover(overflow_id, move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::PointerEnter) {
                outside_enters_c.set(outside_enters_c.get().saturating_add(1));
            }
        });
        ctx.append_many(root, &[drag_id, overflow_id]);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        pressed_mouse_event(80.0, 60.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        pressed_mouse_event(380.0, 60.0),
    ));
    assert!(drag_moves.get() >= 1);
    assert_eq!(outside_enters.get(), 0);
    let hovered_opt: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().hovered_node(), None);
    assert_eq!(hovered_opt, None);
    app.dispatch_window_event(WindowEvent::PointerUp(wid, hover_mouse_event(380.0, 60.0)));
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

fn touch_event(pid: u64, pos_x: f32, pos_y: f32, pressure: f32) -> PointerEvent {
    PointerEvent::new(
        pid,
        PointerDevice::Touch,
        Point::new(pos_x, pos_y),
        PointerButton::Primary,
        pressure,
        Modifiers::default(),
    )
}

fn build_emulated_hover_app(kind: PlatformKind, width: u32, height: u32) -> (App, WindowId) {
    reset_reactive_runtime();
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(kind, 1.0, SafeAreaInsets::default())
            .with_refresh_rate_hz(60.0);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let app: App = App::with_platform(cfg, Box::new(backend)).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    (app, wid)
}

fn mount_scrollable_hover_list(
    app: &mut App,
    hovered_sigs: &[Signal<bool>],
    pressed_sigs: &[Signal<bool>],
    enters: &Rc<Cell<u32>>,
    leaves: &Rc<Cell<u32>>,
) -> (NodeId, Vec<NodeId>) {
    let item_count: usize = hovered_sigs.len();
    let vp: Size = app.get_window_state().logical_size();
    let list_w: f32 = vp.get_width();
    let list_h: f32 = vp.get_height();
    let item_w: f32 = (list_w - 20.0).max(100.0);
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let items_cell: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let scroll_c: Rc<Cell<NodeId>> = Rc::clone(&scroll_cell);
    let items_c: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&items_cell);
    let hov_c: Vec<Signal<bool>> = hovered_sigs.to_vec();
    let prs_c: Vec<Signal<bool>> = pressed_sigs.to_vec();
    let enters_c: Rc<Cell<u32>> = Rc::clone(enters);
    let leaves_c: Rc<Cell<u32>> = Rc::clone(leaves);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = current_context();
        let scroll_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(list_w))
                .height(Length::Number(list_h)),
        );
        let mut mounted: Vec<NodeId> = Vec::with_capacity(item_count);
        for idx in 0..item_count {
            let mut row_style: Style = Style::default()
                .width(Length::Number(item_w))
                .height(Length::Number(80.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x1E293B));
            row_style.get_mut_paint().set_cursor(CursorIcon::Pointer);
            let item_id: NodeId = ctx.view(row_style);
            let h_sig: Signal<bool> = hov_c[idx];
            let p_sig: Signal<bool> = prs_c[idx];
            let ec: Rc<Cell<u32>> = Rc::clone(&enters_c);
            let lc: Rc<Cell<u32>> = Rc::clone(&leaves_c);
            ctx.on_hover(item_id, move |ev: &Event| match ev.get_kind() {
                EventKind::PointerEnter => {
                    let _: bool = h_sig.set_if_changed(true);
                    ec.set(ec.get().saturating_add(1));
                }
                EventKind::PointerLeave => {
                    let _: bool = h_sig.set_if_changed(false);
                    let _: bool = p_sig.set_if_changed(false);
                    lc.set(lc.get().saturating_add(1));
                }
                _ => {}
            });
            let p_down: Signal<bool> = prs_c[idx];
            ctx.on_pointer_down(item_id, move |_: &Event| {
                let _: bool = p_down.set_if_changed(true);
            });
            let p_up: Signal<bool> = prs_c[idx];
            ctx.on_pointer_up(item_id, move |_: &Event| {
                let _: bool = p_up.set_if_changed(false);
            });
            mounted.push(item_id);
        }
        ctx.append_many(scroll_id, &mounted);
        scroll_c.set(scroll_id);
        *items_c.borrow_mut() = mounted;
        scroll_id
    });
    let items: Vec<NodeId> = items_cell.borrow().clone();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let mut hover_paint: PaintStyle = PaintStyle::default();
            hover_paint.set_background(Some(Color::hex(0x334155)));
            for &item_id in &items {
                if let Some(node) = tree.get_node_mut(item_id) {
                    let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                }
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    (scroll_cell.get(), items)
}

fn any_item_hovered(app: &App, items: &[NodeId], hovered_sigs: &[Signal<bool>]) -> bool {
    let tree_hovered: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let has_focus: bool = tree.get_focus().hovered_node().is_some();
            let any_hovered: bool = items.iter().copied().any(|id: NodeId| {
                tree.get_node(id)
                    .is_some_and(|n: &SceneNode| n.get_interaction().get_hovered())
            });
            has_focus || any_hovered
        },
        true,
    );
    let sig_hovered: bool = hovered_sigs
        .iter()
        .any(|sig: &Signal<bool>| sig.get_untracked());
    tree_hovered || sig_hovered
}

#[test]
fn test_hover_clears_on_direct_and_smooth_wheel_scroll_and_fires_leave() {
    let (mut app, wid): (App, WindowId) = build_emulated_hover_app(PlatformKind::MacOs, 400, 300);
    let enters: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let leaves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let hovered_sigs: Vec<Signal<bool>> = (0..10).map(|_: usize| Signal::new(false)).collect();
    let pressed_sigs: Vec<Signal<bool>> = (0..10).map(|_: usize| Signal::new(false)).collect();
    let (scroll_id, items): (NodeId, Vec<NodeId>) =
        mount_scrollable_hover_list(&mut app, &hovered_sigs, &pressed_sigs, &enters, &leaves);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(100.0, 40.0),
    ));
    assert_eq!(enters.get(), 1);
    assert_eq!(leaves.get(), 0);
    assert!(hovered_sigs[0].get_untracked());
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 180.0)));
    assert_eq!(leaves.get(), 1);
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    }
    let scrolled_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(scrolled_y > 100.0);
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(120.0, 40.0),
    ));
    assert!(enters.get() >= 2);
    let (mut h_app, h_wid): (App, WindowId) = build_headless_hover_app(400, 300);
    let h_enters: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let h_leaves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let h_sigs: Vec<Signal<bool>> = (0..10).map(|_: usize| Signal::new(false)).collect();
    let h_prs: Vec<Signal<bool>> = (0..10).map(|_: usize| Signal::new(false)).collect();
    let (_, h_items): (NodeId, Vec<NodeId>) =
        mount_scrollable_hover_list(&mut h_app, &h_sigs, &h_prs, &h_enters, &h_leaves);
    h_app.dispatch_window_event(WindowEvent::PointerMove(
        h_wid,
        hover_mouse_event(100.0, 40.0),
    ));
    assert_eq!(h_enters.get(), 1);
    assert!(h_sigs[0].get_untracked());
    h_app.dispatch_window_event(WindowEvent::Scroll(h_wid, Point::new(0.0, 120.0)));
    assert_eq!(h_leaves.get(), 1);
    assert!(!any_item_hovered(&h_app, &h_items, &h_sigs));
}

#[test]
fn test_hover_clears_on_touch_drag_scroll_fling_and_release_with_zero_stuck_state() {
    let (mut app, wid): (App, WindowId) = build_emulated_hover_app(PlatformKind::MacOs, 400, 300);
    let enters: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let leaves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let hovered_sigs: Vec<Signal<bool>> = (0..12).map(|_: usize| Signal::new(false)).collect();
    let pressed_sigs: Vec<Signal<bool>> = (0..12).map(|_: usize| Signal::new(false)).collect();
    let (scroll_id, items): (NodeId, Vec<NodeId>) =
        mount_scrollable_hover_list(&mut app, &hovered_sigs, &pressed_sigs, &enters, &leaves);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(100.0, 40.0),
    ));
    assert!(hovered_sigs[0].get_untracked());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        touch_event(7, 100.0, 220.0, 1.0),
    ));
    assert_eq!(leaves.get(), 1);
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    for step in 1..=6 {
        let next_y: f32 = 220.0 - (step as f32) * 24.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            touch_event(7, 100.0, next_y, 1.0),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        touch_event(7, 100.0, 76.0, 0.0),
    ));
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    assert!(
        !pressed_sigs
            .iter()
            .any(|sig: &Signal<bool>| sig.get_untracked())
    );
    for _ in 0..15 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    }
    let scrolled_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(scrolled_y > 100.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(100.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        touch_event(9, 100.0, 120.0, 1.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 9));
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    assert!(
        !pressed_sigs
            .iter()
            .any(|sig: &Signal<bool>| sig.get_untracked())
    );
}

#[test]
fn test_hover_clears_on_scrollbar_drag_track_click_and_held_button_wheel_scroll() {
    let (mut app, wid): (App, WindowId) = build_headless_hover_app(960, 600);
    let enters: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let leaves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let hovered_sigs: Vec<Signal<bool>> = (0..20).map(|_: usize| Signal::new(false)).collect();
    let pressed_sigs: Vec<Signal<bool>> = (0..20).map(|_: usize| Signal::new(false)).collect();
    let (scroll_id, items): (NodeId, Vec<NodeId>) =
        mount_scrollable_hover_list(&mut app, &hovered_sigs, &pressed_sigs, &enters, &leaves);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(100.0, 40.0),
    ));
    assert!(hovered_sigs[0].get_untracked());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        pressed_mouse_event(100.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 160.0)));
    assert_eq!(leaves.get(), 1);
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, hover_mouse_event(100.0, 40.0)));
    assert!(!hovered_sigs[0].get_untracked());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(100.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        pressed_mouse_event(956.0, 540.0),
    ));
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    let after_track_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(after_track_y > 160.0);
    app.dispatch_window_event(WindowEvent::PointerUp(wid, hover_mouse_event(956.0, 540.0)));
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        hover_mouse_event(100.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        pressed_mouse_event(956.0, 480.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        pressed_mouse_event(956.0, 200.0),
    ));
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
    let scrolled_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(scrolled_y < after_track_y);
    app.dispatch_window_event(WindowEvent::PointerUp(wid, hover_mouse_event(956.0, 200.0)));
    assert!(!any_item_hovered(&app, &items, &hovered_sigs));
}

#[test]
fn test_hover_clears_and_fires_leave_on_freeze_route_switch_hide_and_dispose() {
    let (mut app, wid): (App, WindowId) = build_headless_hover_app(400, 300);
    let page_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let item_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let hovered_sig: Signal<bool> = Signal::new(false);
    let leaves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let page_c: Rc<Cell<NodeId>> = Rc::clone(&page_cell);
    let item_c: Rc<Cell<NodeId>> = Rc::clone(&item_cell);
    let leaves_c: Rc<Cell<u32>> = Rc::clone(&leaves);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0)),
        );
        let page: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0)),
        );
        let item: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(300.0))
                .height(Length::Number(80.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.on_hover(item, move |ev: &Event| match ev.get_kind() {
            EventKind::PointerEnter => {
                let _: bool = hovered_sig.set_if_changed(true);
            }
            EventKind::PointerLeave => {
                let _: bool = hovered_sig.set_if_changed(false);
                leaves_c.set(leaves_c.get().saturating_add(1));
            }
            _ => {}
        });
        ctx.append(page, item);
        ctx.append(root, page);
        page_c.set(page);
        item_c.set(item);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let page_id: NodeId = page_cell.get();
    let item_id: NodeId = item_cell.get();
    app.dispatch_window_event(WindowEvent::PointerMove(wid, hover_mouse_event(80.0, 40.0)));
    assert!(hovered_sig.get_untracked());
    assert_eq!(leaves.get(), 0);
    app.get_scene().freeze_subtree(page_id);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!hovered_sig.get_untracked());
    assert_eq!(leaves.get(), 1);
    app.get_scene().resume_subtree(page_id);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!hovered_sig.get_untracked());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, hover_mouse_event(80.0, 40.0)));
    assert!(hovered_sig.get_untracked());
    let _: bool = app.get_scene().mutate_style(item_id, |s: &mut Style| {
        let _: &mut PaintStyle = s.get_mut_paint().set_pointer_events(PointerEvents::None);
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!hovered_sig.get_untracked());
    assert_eq!(leaves.get(), 2);
}

#[test]
fn test_window_resize_and_live_resize_always_render_non_blank_pixels() {
    let modes: [RenderConfig; 2] = [RenderConfig::software(), RenderConfig::hardware()];
    for render_cfg in modes {
        reset_reactive_runtime();
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(800, 600).set_render(render_cfg);
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let card_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let root_c: Rc<Cell<NodeId>> = Rc::clone(&root_cell);
        let card_c: Rc<Cell<NodeId>> = Rc::clone(&card_cell);
        let _: NodeId = app.mount(move || -> NodeId {
            let mut ctx: Context = current_context();
            let root: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Percent(100.0))
                    .height(Length::Percent(100.0))
                    .background(Color::hex(0x0F172A)),
            );
            let card: NodeId = ctx.view(
                Style::default()
                    .width(Length::Percent(60.0))
                    .height(Length::Number(180.0))
                    .background(Color::hex(0x2563EB)),
            );
            ctx.append(root, card);
            root_c.set(root);
            card_c.set(card);
            root
        });
        let root_id: NodeId = root_cell.get();
        let card_id: NodeId = card_cell.get();
        let first_stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            first_stats.get_submit_outcome(),
            FrameSubmitOutcome::Submitted
        );
        assert!(first_stats.get_draw_commands() > 0);
        let idle_stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            idle_stats.get_submit_outcome(),
            FrameSubmitOutcome::SkippedNoDamage
        );
        app.dispatch_window_event(WindowEvent::Resized(wid, 800, 600, 1.0));
        assert!(!app.has_dirty_scene());
        app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 720, 1.0));
        assert!(app.has_dirty_scene());
        assert_eq!(
            app.get_context().get_viewport_size().get_untracked(),
            Size::new(1280.0, 720.0)
        );
        let resized_stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            resized_stats.get_submit_outcome(),
            FrameSubmitOutcome::Submitted
        );
        assert!(resized_stats.get_draw_commands() > 0);
        let (root_w_1, root_h_1, card_w_1): (f32, f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let rb: Rect = tree
                    .get_node(root_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let cb: Rect = tree
                    .get_node(card_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                (rb.get_width(), rb.get_height(), cb.get_width())
            },
            (0.0, 0.0, 0.0),
        );
        assert!((root_w_1 - 1280.0).abs() < 1.0);
        assert!((root_h_1 - 720.0).abs() < 1.0);
        assert!((card_w_1 - 768.0).abs() < 1.0);
        if let Some(fb) = app.get_renderer().framebuffer() {
            assert_eq!(fb.get_width(), 1280);
            assert_eq!(fb.get_height(), 720);
            let non_white: usize = fb
                .get_pixels()
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|px: &&[u8; 4]| px[0].min(px[1]).min(px[2]) < 245)
                .count();
            assert!(non_white > 10_000);
        }
        let handled_shrink: bool = app
            .handle_live_resize_now(wid, 500, 700, 500, 700, 1.0)
            .unwrap();
        assert!(handled_shrink);
        assert_eq!(
            app.last_frame_telemetry().get_submit_outcome(),
            FrameSubmitOutcome::Submitted
        );
        assert_eq!(
            app.get_context().get_viewport_size().get_untracked(),
            Size::new(500.0, 700.0)
        );
        let (root_w_2, root_h_2, card_w_2): (f32, f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let rb: Rect = tree
                    .get_node(root_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let cb: Rect = tree
                    .get_node(card_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                (rb.get_width(), rb.get_height(), cb.get_width())
            },
            (0.0, 0.0, 0.0),
        );
        assert!((root_w_2 - 500.0).abs() < 1.0);
        assert!((root_h_2 - 700.0).abs() < 1.0);
        assert!((card_w_2 - 300.0).abs() < 1.0);
        let handled_same: bool = app
            .handle_live_resize_now(wid, 500, 700, 500, 700, 1.0)
            .unwrap();
        assert!(handled_same);
        assert_eq!(
            app.last_frame_telemetry().get_submit_outcome(),
            FrameSubmitOutcome::Submitted
        );
        app.dispatch_system_event(SystemEvent::Resize {
            width: 900.0,
            height: 500.0,
            scale_factor: 1.0,
        });
        assert!(app.has_dirty_scene());
        let sys_resize_stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            sys_resize_stats.get_submit_outcome(),
            FrameSubmitOutcome::Submitted
        );
        assert!(sys_resize_stats.get_draw_commands() > 0);
        let (root_w_3, card_w_3): (f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let rb: Rect = tree
                    .get_node(root_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let cb: Rect = tree
                    .get_node(card_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                (rb.get_width(), cb.get_width())
            },
            (0.0, 0.0),
        );
        assert!((root_w_3 - 900.0).abs() < 1.0);
        assert!((card_w_3 - 540.0).abs() < 1.0);
    }
}

#[test]
fn test_context_system_prefers_dark_initializes_and_reacts_to_live_theme_changes() {
    let dark_backend: HeadlessPlatform = HeadlessPlatform::default().with_system_dark_mode(true);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg.get_mut_window().set_width(400).set_height(300);
    let mut app: App = App::with_platform(cfg.clone(), Box::new(dark_backend)).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let ctx: Context = app.get_context().clone();
    assert!(ctx.system_prefers_dark());
    assert!(ctx.system_prefers_dark_signal().get_untracked());
    assert_eq!(ctx.get_theme_mode().get_untracked(), ThemeMode::Dark);
    assert_eq!(app.get_window_state().get_system_theme(), ThemeMode::Dark);
    let observed: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
    let observed_ref: Rc<RefCell<Vec<bool>>> = observed.clone();
    let ctx_effect: Context = ctx.clone();
    let effect_handle: Effect = Effect::new(move || {
        let dark: bool = ctx_effect.system_prefers_dark();
        observed_ref.borrow_mut().push(dark);
    });
    assert_eq!(*observed.borrow(), vec![true]);
    let _: FrameStats = app.step_frame().unwrap();
    app.set_idle_badge_paint_pending(true);
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    assert!(app.get_idle_badge_paint_pending());
    assert_eq!(*observed.borrow(), vec![true]);
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Light));
    assert!(!app.get_idle_badge_paint_pending());
    assert!(!ctx.system_prefers_dark());
    assert_eq!(ctx.get_theme_mode().get_untracked(), ThemeMode::Light);
    assert_eq!(app.get_window_state().get_system_theme(), ThemeMode::Light);
    assert_eq!(*observed.borrow(), vec![true, false]);
    app.set_idle_badge_paint_pending(true);
    app.dispatch_window_event(WindowEvent::System(SystemEvent::ThemeChanged(
        ThemeMode::Light,
    )));
    assert!(app.get_idle_badge_paint_pending());
    assert_eq!(*observed.borrow(), vec![true, false]);
    app.dispatch_window_event(WindowEvent::System(SystemEvent::ThemeChanged(
        ThemeMode::Dark,
    )));
    assert!(!app.get_idle_badge_paint_pending());
    assert!(ctx.system_prefers_dark());
    assert_eq!(ctx.get_theme_mode().get_untracked(), ThemeMode::Dark);
    assert_eq!(*observed.borrow(), vec![true, false, true]);
    effect_handle.dispose();
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let light_app: App = App::new(cfg).unwrap();
    assert!(!light_app.get_context().system_prefers_dark());
    assert_eq!(
        light_app.get_context().get_theme_mode().get_untracked(),
        ThemeMode::Light
    );
}

#[test]
fn test_context_persistent_storage_round_trip_empty_key_and_simulated_restart() {
    let ctx: Context = Context::new(SceneHandle::new_tree(), PlatformKind::Headless);
    assert_eq!(ctx.storage_get(""), None);
    assert!(!ctx.storage_set("", "ignored"));
    assert!(!ctx.storage_remove(""));
    assert_eq!(ctx.storage_get("theme.mode"), None);
    assert!(ctx.storage_set("theme.mode", "dark"));
    assert_eq!(ctx.storage_get("theme.mode"), Some(String::from("dark")));
    assert!(ctx.storage_set("theme.mode", "system"));
    assert_eq!(ctx.storage_get("theme.mode"), Some(String::from("system")));
    assert!(ctx.storage_remove("theme.mode"));
    assert_eq!(ctx.storage_get("theme.mode"), None);
    assert!(ctx.storage_set("prefs.locale", "en-US"));
    assert!(ctx.storage_set("prefs.density", "compact"));
    assert!(ctx.storage_clear());
    assert_eq!(ctx.storage_get("prefs.locale"), None);
    assert_eq!(ctx.storage_get("prefs.density"), None);
    let shared_handle: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let cloned_ctx: Context = ctx.clone();
    ctx.set_storage(shared_handle.clone());
    assert!(cloned_ctx.storage_set("ui.theme_preset", "ocean"));
    assert_eq!(
        ctx.storage_handle().get("ui.theme_preset"),
        Some(String::from("ocean"))
    );
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg.get_mut_window().set_width(400).set_height(300);
    let restart_handle: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    {
        let mut backend_1: HeadlessPlatform = HeadlessPlatform::default();
        let _: &mut HeadlessPlatform = backend_1.set_storage(restart_handle.clone());
        let app_1: App = App::with_platform(cfg.clone(), Box::new(backend_1)).unwrap();
        assert!(app_1.get_context().storage_set("ui.theme_mode", "system"));
        assert!(app_1.get_context().storage_set("ui.accent", "emerald"));
    }
    let mut backend_2: HeadlessPlatform = HeadlessPlatform::default();
    let _: &mut HeadlessPlatform = backend_2.set_storage(restart_handle);
    let app_2: App = App::with_platform(cfg.clone(), Box::new(backend_2)).unwrap();
    assert_eq!(
        app_2.get_context().storage_get("ui.theme_mode"),
        Some(String::from("system"))
    );
    assert_eq!(
        app_2.get_context().storage_get("ui.accent"),
        Some(String::from("emerald"))
    );
    let isolated_a: App = App::new({
        let mut headless_cfg: AppConfig = cfg.clone();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    assert!(isolated_a.get_context().storage_set("isolated.key", "v1"));
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let isolated_b: App = App::new(cfg).unwrap();
    assert_eq!(isolated_b.get_context().storage_get("isolated.key"), None);
}
