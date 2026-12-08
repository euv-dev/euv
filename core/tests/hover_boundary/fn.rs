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
    let app: App = App::headless(cfg).unwrap();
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
            .width(Length::Px(400.0))
            .height(Length::Px(300.0))
            .background(Color::hex(0x1E293B));
        style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let box_id: NodeId = ctx.view(style);
        ctx.on_hover(box_id, move |ev: &UiEvent| match ev.get_kind() {
            UiEventKind::PointerEnter => {
                enters_c.set(enters_c.get().saturating_add(1));
            }
            UiEventKind::PointerLeave => {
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
                .width(Length::Px(300.0))
                .height(Length::Px(200.0)),
        );
        let mut wide_style: Style = Style::default()
            .width(Length::Px(600.0))
            .height(Length::Px(400.0))
            .background(Color::hex(0x2563EB));
        wide_style.get_mut_layout().set_position(Position::Absolute);
        wide_style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let wide_id: NodeId = ctx.view(wide_style);
        let mut neg_style: Style = Style::default()
            .width(Length::Px(120.0))
            .height(Length::Px(120.0))
            .background(Color::hex(0x0EA5E9));
        neg_style.get_mut_layout().set_position(Position::Absolute);
        neg_style
            .get_mut_paint()
            .set_transform(Transform2D::new(-60.0, -30.0, 1.0, 1.0, 0.0));
        neg_style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let neg_id: NodeId = ctx.view(neg_style);
        ctx.on_hover(wide_id, move |ev: &UiEvent| {
            if matches!(ev.get_kind(), UiEventKind::PointerEnter) {
                enters_wide.set(enters_wide.get().saturating_add(1));
            }
        });
        ctx.on_hover(neg_id, move |ev: &UiEvent| {
            if matches!(ev.get_kind(), UiEventKind::PointerEnter) {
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
                .width(Length::Px(400.0))
                .height(Length::Px(300.0)),
        );
        let mut item_style: Style = Style::default()
            .width(Length::Px(380.0))
            .height(Length::Px(200.0))
            .background(Color::hex(0x1E293B));
        item_style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let item_id: NodeId = ctx.view(item_style);
        ctx.on_hover(item_id, move |ev: &UiEvent| match ev.get_kind() {
            UiEventKind::PointerEnter => {
                enters_c.set(enters_c.get().saturating_add(1));
            }
            UiEventKind::PointerLeave => {
                leaves_c.set(leaves_c.get().saturating_add(1));
            }
            _ => {}
        });
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(380.0))
                .height(Length::Px(800.0)),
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
            .width(Length::Px(320.0))
            .height(Length::Px(240.0));
        style.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let btn_id: NodeId = ctx.view(style);
        ctx.on_hover(btn_id, move |ev: &UiEvent| {
            if matches!(ev.get_kind(), UiEventKind::PointerLeave) {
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
                .width(Length::Px(300.0))
                .height(Length::Px(200.0)),
        );
        let drag_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(200.0))
                .height(Length::Px(120.0))
                .background(Color::hex(0x0EA5E9)),
        );
        ctx.on_pointer_down(drag_id, |_: &UiEvent| {});
        ctx.on_pointer_move(drag_id, move |_: &UiEvent| {
            drag_moves_c.set(drag_moves_c.get().saturating_add(1));
        });
        let mut overflow_style: Style = Style::default()
            .width(Length::Px(200.0))
            .height(Length::Px(120.0))
            .background(Color::hex(0x22C55E));
        overflow_style
            .get_mut_layout()
            .set_position(Position::Absolute);
        overflow_style
            .get_mut_paint()
            .set_transform(Transform2D::new(320.0, 0.0, 1.0, 1.0, 0.0));
        let overflow_id: NodeId = ctx.view(overflow_style);
        ctx.on_hover(overflow_id, move |ev: &UiEvent| {
            if matches!(ev.get_kind(), UiEventKind::PointerEnter) {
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
    assert!(macos_pointer_event_targets_unoccluded_window(
        0x1000,
        0x1000,
        42,
        42,
        Point::new(120.0, 80.0),
        viewport,
    ));
    assert!(!macos_pointer_event_targets_unoccluded_window(
        0,
        0x1000,
        42,
        42,
        Point::new(120.0, 80.0),
        viewport,
    ));
    assert!(!macos_pointer_event_targets_unoccluded_window(
        0x2000,
        0x1000,
        42,
        42,
        Point::new(120.0, 80.0),
        viewport,
    ));
    assert!(!macos_pointer_event_targets_unoccluded_window(
        0x1000,
        0x1000,
        42,
        77,
        Point::new(120.0, 80.0),
        viewport,
    ));
    assert!(!macos_pointer_event_targets_unoccluded_window(
        0x1000,
        0x1000,
        42,
        42,
        Point::new(420.0, 80.0),
        viewport,
    ));
}
