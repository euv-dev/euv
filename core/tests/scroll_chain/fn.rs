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

#[test]
fn nested_scroll_view_without_overflow_passes_full_delta_to_outer() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::headless(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let ic: Rc<Cell<NodeId>> = Rc::clone(&inner_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .height(Length::Px(320.0)),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .height(Length::Px(140.0)),
        );
        let short_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(360.0))
                .height(Length::Px(140.4))
                .background(Color::hex(0x334155)),
        );
        let outer_filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(400.0))
                .height(Length::Px(700.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append(inner, short_body);
        ctx.append_many(outer, &[inner, outer_filler]);
        oc.set(outer);
        ic.set(inner);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let inner: NodeId = inner_cell.get();
    let inner_pt: Point = read_node_center(&app, inner);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(inner_pt.get_x(), inner_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 90.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((read_scroll_offset(&app, outer).get_y() - 90.0).abs() <= 0.5);
    assert!(read_scroll_offset(&app, inner).get_y().abs() <= 0.01);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::default());
            if let Some(node) = tree.get_node_mut(inner) {
                node.get_mut_style()
                    .get_mut_paint()
                    .set_stop_scroll_propagation(true);
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 110.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((read_scroll_offset(&app, outer).get_y() - 110.0).abs() <= 0.5);
    assert!(read_scroll_offset(&app, inner).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 200.0, 15.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 200.0, 75.0),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::VerticalScroll(outer));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 200.0, 75.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(read_scroll_offset(&app, outer).get_y() < 70.0);
    assert!(read_scroll_offset(&app, inner).get_y().abs() <= 0.01);
}

#[test]
fn nested_scroll_view_at_top_and_bottom_boundaries_chains_to_outer() {
    reset_reactive_runtime();
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::with_platform(config_spec, Box::new(backend)).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let ic: Rc<Cell<NodeId>> = Rc::clone(&inner_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .height(Length::Px(320.0)),
        );
        let top_pad: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(400.0))
                .height(Length::Px(120.0)),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .height(Length::Px(120.0))
                .stop_scroll_propagation(true),
        );
        let inner_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(380.0))
                .height(Length::Px(220.0))
                .background(Color::hex(0x334155)),
        );
        ctx.append(inner, inner_body);
        let bottom_pad: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(400.0))
                .height(Length::Px(600.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append_many(outer, &[top_pad, inner, bottom_pad]);
        oc.set(outer);
        ic.set(inner);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let inner: NodeId = inner_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::new(0.0, 100.0));
            tree.set_scroll_offset(inner, Point::new(0.0, 0.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let inner_pt: Point = read_node_center(&app, inner);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(inner_pt.get_x(), inner_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -50.0)));
    for _ in 0..45 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!((read_scroll_offset(&app, outer).get_y() - 50.0).abs() <= 2.0);
    assert!(read_scroll_offset(&app, inner).get_y().abs() <= 0.5);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::new(0.0, 100.0));
            tree.set_scroll_offset(inner, Point::new(0.0, 100.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let inner_pt_bot: Point = read_node_center(&app, inner);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(inner_pt_bot.get_x(), inner_pt_bot.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 70.0)));
    for _ in 0..45 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!((read_scroll_offset(&app, outer).get_y() - 170.0).abs() <= 2.0);
    assert!((read_scroll_offset(&app, inner).get_y() - 100.0).abs() <= 0.5);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::new(0.0, 100.0));
            tree.set_scroll_offset(inner, Point::new(0.0, 100.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let touch_pt: Point = read_node_center(&app, inner);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, touch_pt.get_x(), touch_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, touch_pt.get_x(), touch_pt.get_y() - 60.0),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::VerticalScroll(outer));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, touch_pt.get_x(), touch_pt.get_y() - 60.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(read_scroll_offset(&app, outer).get_y() > 135.0);
    assert!((read_scroll_offset(&app, inner).get_y() - 100.0).abs() <= 0.5);
}

#[test]
fn horizontal_only_inner_chains_vertical_wheel_to_outer_while_consuming_dx() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::headless(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let ic: Rc<Cell<NodeId>> = Rc::clone(&inner_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .height(Length::Px(320.0)),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .row()
                .width(Length::Px(400.0))
                .height(Length::Px(120.0))
                .stop_scroll_propagation(true),
        );
        let wide_strip: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Px(900.0))
                .height(Length::Px(100.0))
                .background(Color::hex(0x334155)),
        );
        ctx.append(inner, wide_strip);
        let tall_filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(400.0))
                .height(Length::Px(700.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append_many(outer, &[inner, tall_filler]);
        oc.set(outer);
        ic.set(inner);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let inner: NodeId = inner_cell.get();
    let inner_pt: Point = read_node_center(&app, inner);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(inner_pt.get_x(), inner_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((read_scroll_offset(&app, outer).get_y() - 80.0).abs() <= 0.5);
    assert!(read_scroll_offset(&app, inner).get_x().abs() <= 0.01);
    assert!(read_scroll_offset(&app, inner).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(200.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(120.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((read_scroll_offset(&app, inner).get_x() - 120.0).abs() <= 0.5);
    assert!((read_scroll_offset(&app, outer).get_y() - 80.0).abs() <= 0.5);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(3, 200.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(3, 200.0, 70.0),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::VerticalScroll(outer));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(3, 200.0, 70.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(read_scroll_offset(&app, outer).get_y() < 50.0);
    assert!((read_scroll_offset(&app, inner).get_x() - 120.0).abs() <= 0.5);
}

#[test]
fn portal_backdrop_with_stop_scroll_propagation_blocks_background_scroll() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::headless(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let portal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let modal_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let pc: Rc<Cell<NodeId>> = Rc::clone(&portal_cell);
    let mc: Rc<Cell<NodeId>> = Rc::clone(&modal_scroll_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .height(Length::Px(320.0)),
        );
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .height(Length::Px(320.0)),
        );
        let page_content: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(400.0))
                .height(Length::Px(900.0))
                .background(Color::hex(0x0F172A)),
        );
        ctx.append(outer, page_content);
        let mut portal_st: Style = Style::default();
        portal_st
            .get_mut_layout()
            .set_display(Display::Flex)
            .set_position(Position::Fixed)
            .set_top(Some(0.0))
            .set_left(Some(0.0))
            .set_width(Length::Px(400.0))
            .set_height(Length::Px(320.0))
            .set_z_index(100);
        portal_st
            .get_mut_paint()
            .set_background(Some(Color::rgba(0, 0, 0, 140)))
            .set_stop_scroll_propagation(true);
        let portal: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_portal(portal_st),
            NodeId::default(),
        );
        let modal_scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(260.0))
                .height(Length::Px(120.0))
                .stop_scroll_propagation(true),
        );
        let modal_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(240.0))
                .height(Length::Px(200.0))
                .background(Color::hex(0x334155)),
        );
        ctx.append(modal_scroll, modal_body);
        ctx.append(portal, modal_scroll);
        ctx.append_many(root, &[outer, portal]);
        oc.set(outer);
        pc.set(portal);
        mc.set(modal_scroll);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let portal: NodeId = portal_cell.get();
    let modal_scroll: NodeId = modal_scroll_cell.get();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(340.0, 260.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(read_scroll_offset(&app, outer).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(4, 340.0, 260.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(4, 340.0, 160.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(4, 340.0, 160.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(read_scroll_offset(&app, outer).get_y().abs() <= 0.01);
    let modal_pt: Point = read_node_center(&app, modal_scroll);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(modal_pt.get_x(), modal_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((read_scroll_offset(&app, modal_scroll).get_y() - 80.0).abs() <= 0.5);
    assert!(read_scroll_offset(&app, outer).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((read_scroll_offset(&app, modal_scroll).get_y() - 80.0).abs() <= 0.5);
    assert!(read_scroll_offset(&app, outer).get_y().abs() <= 0.01);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(portal) {
                node.get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::None);
            }
            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            let dirty_flags: u16 = dirty_l | DIRTY_PAINT;
            tree.mark_dirty(portal, dirty_flags);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(200.0, 160.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 100.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((read_scroll_offset(&app, outer).get_y() - 100.0).abs() <= 0.5);
}

#[test]
fn keyboard_home_end_and_page_keys_scroll_container_when_no_input_focused() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::headless(config_spec).unwrap();
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let node_id: Rc<Cell<NodeId>> = Rc::clone(&scroll_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(480.0))
                .height(Length::Px(320.0)),
        );
        let tall_child: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(480.0))
                .height(Length::Px(1200.0))
                .flex_shrink(0.0),
        );
        ctx.append(scroll_id, tall_child);
        node_id.set(scroll_id);
        scroll_id
    });
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_id: NodeId = scroll_cell.get();
    let wid: WindowId = app.get_window_state().get_id();
    let none_mods: Modifiers = Modifiers::default();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::PageDown, none_mods, false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let after_pgdn: f32 = read_scroll_offset(&app, scroll_id).get_y();
    assert!(after_pgdn > 200.0);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::End, none_mods, false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let at_end: f32 = read_scroll_offset(&app, scroll_id).get_y();
    assert!(at_end > after_pgdn);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Home, none_mods, false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let at_home: f32 = read_scroll_offset(&app, scroll_id).get_y();
    assert!(at_home.abs() <= 0.5);
    reset_reactive_runtime();
}
