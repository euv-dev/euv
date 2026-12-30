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
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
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
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(140.0)),
        );
        let short_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(360.0))
                .height(Length::Number(140.4))
                .background(Color::hex(0x334155)),
        );
        let outer_filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(700.0))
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
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let top_pad: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(120.0)),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(120.0))
                .stop_scroll_propagation(true),
        );
        let inner_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(380.0))
                .height(Length::Number(220.0))
                .background(Color::hex(0x334155)),
        );
        ctx.append(inner, inner_body);
        let bottom_pad: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(600.0))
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
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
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
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .row()
                .width(Length::Number(400.0))
                .height(Length::Number(120.0))
                .stop_scroll_propagation(true),
        );
        let wide_strip: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(900.0))
                .height(Length::Number(100.0))
                .background(Color::hex(0x334155)),
        );
        ctx.append(inner, wide_strip);
        let tall_filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(700.0))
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
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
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
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let page_content: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(900.0))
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
            .set_width(Length::Number(400.0))
            .set_height(Length::Number(320.0))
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
                .width(Length::Number(260.0))
                .height(Length::Number(120.0))
                .stop_scroll_propagation(true),
        );
        let modal_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(200.0))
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
    assert!(read_scroll_offset(&app, modal_scroll).get_y().abs() <= 0.01);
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
    assert!(read_scroll_offset(&app, modal_scroll).get_y().abs() <= 0.01);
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
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let node_id: Rc<Cell<NodeId>> = Rc::clone(&scroll_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(480.0))
                .height(Length::Number(320.0)),
        );
        let tall_child: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(480.0))
                .height(Length::Number(1200.0))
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
}

fn count_scrollbar_thumb_rects(display_list: &DisplayList, bounds: Rect) -> (usize, usize) {
    let mut v_count: usize = 0;
    let mut h_count: usize = 0;
    for cmd in display_list.get_commands().iter() {
        if let DrawCommand::FillRoundedRect { rect, .. } = cmd {
            if rect.get_width() <= 6.5
                && rect.get_height() >= 18.0
                && rect.get_x() >= bounds.right() - 12.0
                && rect.get_x() <= bounds.right()
                && rect.get_y() >= bounds.get_y()
                && rect.bottom() <= bounds.bottom()
            {
                v_count += 1;
            }
            if rect.get_height() <= 6.5
                && rect.get_width() >= 18.0
                && rect.get_y() >= bounds.bottom() - 12.0
                && rect.get_y() <= bounds.bottom()
                && rect.get_x() >= bounds.get_x()
                && rect.right() <= bounds.right()
            {
                h_count += 1;
            }
        }
    }
    (v_count, h_count)
}

#[test]
fn mobile_and_compact_viewports_hide_all_scrollbars_and_block_track_grab_while_desktop_renders_and_scrolls()
 {
    let hidden_sizes: [(u32, u32); 5] =
        [(390, 844), (699, 1017), (844, 390), (899, 900), (1440, 539)];
    for (vw, vh) in hidden_sizes.into_iter() {
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(vw, vh).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
        let mut app: App = App::new(config_spec).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let scroller_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let sc_ref: Rc<Cell<NodeId>> = Rc::clone(&scroller_cell);
        let _: NodeId = app.mount(move || {
            let mut ctx: Context = current_context();
            let sc: NodeId = ctx.scroll_view(
                Style::default()
                    .column()
                    .width(Length::Number((vw as f32).min(360.0)))
                    .height(Length::Number((vh as f32).min(320.0))),
            );
            let big_body: NodeId = ctx.view(
                Style::default()
                    .width(Length::Number(1200.0))
                    .height(Length::Number(1200.0))
                    .flex_shrink(0.0)
                    .background(Color::hex(0x334155)),
            );
            ctx.append(sc, big_body);
            sc_ref.set(sc);
            sc
        });
        let _: FrameStats = app.step_frame().unwrap();
        let sc: NodeId = scroller_cell.get();
        let sc_bounds: Rect = app.get_scene().node_screen_bounds(sc).unwrap();
        let mut display_list: DisplayList = DisplayList::default();
        app.get_scene().with_read(
            |tree: &SceneTree| {
                PaintPass::build(
                    tree,
                    Size::new(vw as f32, vh as f32),
                    2.0,
                    Color::hex(0xFFFFFF),
                    &mut display_list,
                );
            },
            (),
        );
        let (v_bars, h_bars): (usize, usize) =
            count_scrollbar_thumb_rects(&display_list, sc_bounds);
        assert_eq!(
            (v_bars, h_bars),
            (0, 0),
            "viewport {vw}x{vh} must emit 0 vertical and 0 horizontal scrollbars"
        );
        let v_track_pt: Point = Point::new(sc_bounds.right() - 2.0, sc_bounds.get_y() + 180.0);
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(v_track_pt.get_x(), v_track_pt.get_y()),
        ));
        assert_ne!(app.active_gesture(), ActiveGesture::ScrollbarDrag(sc));
        assert!(read_scroll_offset(&app, sc).get_y().abs() <= 0.01);
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(v_track_pt.get_x(), v_track_pt.get_y()),
        ));
        let h_track_pt: Point = Point::new(sc_bounds.get_x() + 180.0, sc_bounds.bottom() - 2.0);
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(h_track_pt.get_x(), h_track_pt.get_y()),
        ));
        assert_ne!(app.active_gesture(), ActiveGesture::ScrollbarDrag(sc));
        assert!(read_scroll_offset(&app, sc).get_x().abs() <= 0.01);
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(h_track_pt.get_x(), h_track_pt.get_y()),
        ));
        let center: Point = read_node_center(&app, sc);
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::touch(3, center.get_x(), center.get_y() + 60.0),
        ));
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(3, center.get_x(), center.get_y() - 40.0),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::touch(3, center.get_x(), center.get_y() - 40.0),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        assert!(
            read_scroll_offset(&app, sc).get_y() > 50.0,
            "touch-drag scrolling must remain smooth with scrollbars hidden at {vw}x{vh}"
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 40.0)));
        let _: FrameStats = app.step_frame().unwrap();
        assert!(read_scroll_offset(&app, sc).get_y() > 90.0);
    }
    let ios_backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::Ios, 2.0, SafeAreaInsets::default());
    let mut ios_win: WindowConfig = WindowConfig::default();
    ios_win
        .set_size(1200, 900)
        .set_render(RenderConfig::software());
    let mut ios_cfg: AppConfig = AppConfig::default();
    ios_cfg.set_window(ios_win);
    let mut ios_app: App = App::with_platform(ios_cfg, Box::new(ios_backend)).unwrap();
    let ios_wid: WindowId = ios_app.get_window_state().get_id();
    let ios_sc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ios_sc_ref: Rc<Cell<NodeId>> = Rc::clone(&ios_sc_cell);
    let _: NodeId = ios_app.mount(move || {
        let mut ctx: Context = current_context();
        let sc: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(500.0))
                .height(Length::Number(400.0)),
        );
        let big_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1200.0))
                .height(Length::Number(1200.0))
                .flex_shrink(0.0),
        );
        ctx.append(sc, big_body);
        ios_sc_ref.set(sc);
        sc
    });
    let _: FrameStats = ios_app.step_frame().unwrap();
    let ios_sc: NodeId = ios_sc_cell.get();
    let ios_bounds: Rect = ios_app.get_scene().node_screen_bounds(ios_sc).unwrap();
    let mut ios_dl: DisplayList = DisplayList::default();
    ios_app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(1200.0, 900.0),
                2.0,
                Color::hex(0xFFFFFF),
                &mut ios_dl,
            );
        },
        (),
    );
    assert_eq!(count_scrollbar_thumb_rects(&ios_dl, ios_bounds), (0, 0));
    ios_app.dispatch_window_event(WindowEvent::PointerDown(
        ios_wid,
        PointerEvent::mouse(ios_bounds.right() - 2.0, ios_bounds.get_y() + 180.0),
    ));
    assert_ne!(
        ios_app.active_gesture(),
        ActiveGesture::ScrollbarDrag(ios_sc)
    );
    let mut desk_win: WindowConfig = WindowConfig::default();
    desk_win
        .set_size(1440, 900)
        .set_render(RenderConfig::software());
    let mut desk_cfg: AppConfig = AppConfig::default();
    desk_cfg.set_window(desk_win);
    let _: &mut AppConfig = desk_cfg.set_mode(AppMode::Headless);
    let mut desk_app: App = App::new(desk_cfg).unwrap();
    let desk_wid: WindowId = desk_app.get_window_state().get_id();
    let desk_sc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let desk_sc_ref: Rc<Cell<NodeId>> = Rc::clone(&desk_sc_cell);
    let _: NodeId = desk_app.mount(move || {
        let mut ctx: Context = current_context();
        let sc: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(500.0))
                .height(Length::Number(400.0)),
        );
        let big_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1200.0))
                .height(Length::Number(1200.0))
                .flex_shrink(0.0),
        );
        ctx.append(sc, big_body);
        desk_sc_ref.set(sc);
        sc
    });
    let _: FrameStats = desk_app.step_frame().unwrap();
    let desk_sc: NodeId = desk_sc_cell.get();
    let desk_bounds: Rect = desk_app.get_scene().node_screen_bounds(desk_sc).unwrap();
    let mut desk_dl: DisplayList = DisplayList::default();
    desk_app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(1440.0, 900.0),
                2.0,
                Color::hex(0xFFFFFF),
                &mut desk_dl,
            );
        },
        (),
    );
    let (desk_v, desk_h): (usize, usize) = count_scrollbar_thumb_rects(&desk_dl, desk_bounds);
    assert_eq!(
        (desk_v, desk_h),
        (1, 1),
        "desktop 1440x900 must render both vertical and horizontal scrollbars when overflowing"
    );
    desk_app.dispatch_window_event(WindowEvent::PointerDown(
        desk_wid,
        PointerEvent::mouse(desk_bounds.right() - 2.0, desk_bounds.get_y() + 200.0),
    ));
    assert_eq!(
        desk_app.active_gesture(),
        ActiveGesture::ScrollbarDrag(desk_sc)
    );
    assert!(read_scroll_offset(&desk_app, desk_sc).get_y() > 100.0);
}

#[test]
fn hidden_or_non_interactive_scroll_target_cancels_fling_without_leaking_to_sibling_route() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let page_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_a_w: Rc<Cell<NodeId>> = Rc::clone(&page_a_cell);
    let page_b_w: Rc<Cell<NodeId>> = Rc::clone(&page_b_cell);
    let _: NodeId = app.mount(move || {
        fn make_page(ctx_ref: &mut Context, hidden: bool) -> NodeId {
            let mut st: Style = Style::default().column();
            st.get_mut_layout()
                .set_position(Position::Absolute)
                .set_top(Some(0.0))
                .set_right(Some(0.0))
                .set_bottom(Some(0.0))
                .set_left(Some(0.0))
                .set_width(Length::Percent(100.0))
                .set_height(Length::Percent(100.0))
                .set_overflow(Overflow::Scroll)
                .set_display(if hidden { Display::None } else { Display::Flex });
            let sc: NodeId = ctx_ref.scroll_view(st);
            let mut body_st: Style = Style::default().column();
            body_st
                .get_mut_layout()
                .set_width(Length::Percent(100.0))
                .set_height(Length::Number(3200.0));
            let body: NodeId = ctx_ref.view(body_st);
            ctx_ref.append(sc, body);
            sc
        }
        let mut ctx: Context = current_context();
        let mut host_st: Style = Style::default().column();
        host_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Percent(100.0));
        let host: NodeId = ctx.view(host_st);
        let page_a: NodeId = make_page(&mut ctx, true);
        let page_b: NodeId = make_page(&mut ctx, false);
        ctx.append(host, page_a);
        ctx.append(host, page_b);
        page_a_w.set(page_a);
        page_b_w.set(page_b);
        host
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let page_a: NodeId = page_a_cell.get();
    let page_b: NodeId = page_b_cell.get();
    let mut touch_y: f32 = 660.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(55, 195.0, touch_y),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for _ in 0..10usize {
        touch_y -= 26.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(55, 195.0, touch_y),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(55, 195.0, touch_y),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(
        app.get_scroll_velocity()
            .get_x()
            .hypot(app.get_scroll_velocity().get_y())
            > 100.0
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node_b) = tree.get_node_mut(page_b) {
                node_b
                    .get_mut_style()
                    .get_mut_paint()
                    .set_pointer_events(PointerEvents::None);
            }
            if let Some(node_a) = tree.get_node_mut(page_a) {
                node_a
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
            }
            let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            tree.mark_dirty(page_b, DIRTY_PAINT);
            tree.mark_dirty(page_a, dirty_layout | DIRTY_PAINT);
        },
        (),
    );
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(
        read_scroll_offset(&app, page_a).get_y() <= 0.01,
        "page A must not receive leaked fling inertia when departing page B becomes PointerEvents::None"
    );
    assert!(
        app.get_scroll_velocity()
            .get_x()
            .hypot(app.get_scroll_velocity().get_y())
            <= 0.01
    );
}

#[test]
fn focused_input_lifts_above_soft_keyboard_with_clearance_and_clamps_on_hide() {
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(390, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("keyboard clearance app");
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroll_out: Rc<Cell<NodeId>> = Rc::clone(&scroll_cell);
    let input_a_out: Rc<Cell<NodeId>> = Rc::clone(&input_a_cell);
    let input_b_out: Rc<Cell<NodeId>> = Rc::clone(&input_b_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let mut scroll_st: Style = Style::default();
        let _: &mut LayoutStyle = scroll_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Number(390.0))
            .set_height(Length::Number(800.0))
            .set_overflow(Overflow::Scroll);
        let scroll_id: NodeId = ctx.scroll_view(scroll_st);
        let mut spacer_st: Style = Style::default();
        let _: &mut LayoutStyle = spacer_st
            .get_mut_layout()
            .set_width(Length::Number(390.0))
            .set_height(Length::Number(1040.0))
            .set_flex_shrink(0.0);
        let spacer_id: NodeId = ctx.view(spacer_st);
        let mut input_st: Style = Style::default();
        let _: &mut LayoutStyle = input_st
            .get_mut_layout()
            .set_width(Length::Number(350.0))
            .set_height(Length::Number(44.0))
            .set_flex_shrink(0.0);
        let input_a: NodeId = ctx.input(InputNodeState::default(), input_st);
        let input_b: NodeId = ctx.input(InputNodeState::default(), input_st);
        ctx.append(scroll_id, spacer_id);
        ctx.append(scroll_id, input_a);
        ctx.append(scroll_id, input_b);
        scroll_out.set(scroll_id);
        input_a_out.set(input_a);
        input_b_out.set(input_b);
        scroll_id
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("initial layout");
    let scroll_id: NodeId = scroll_cell.get();
    let input_a: NodeId = input_a_cell.get();
    let input_b: NodeId = input_b_cell.get();
    let base_max_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let lb: LayoutBox = tree.get_node(scroll_id).unwrap().get_layout_box();
            (lb.get_content_size().get_height() - lb.get_content_bounds().get_height()).max(0.0)
        },
        0.0,
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, base_max_y));
            tree.get_mut_focus().set_focused(Some(input_a));
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("focus input a");
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 320.0,
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("keyboard open");
    let max_allowed_bottom: f32 = 800.0 - 320.0 - KEYBOARD_INPUT_BOTTOM_CLEARANCE_DP;
    let rect_a: Rect = app.get_scene().node_screen_bounds(input_a).unwrap();
    assert!(rect_a.bottom() <= max_allowed_bottom + 0.5);
    assert!(rect_a.get_y() >= KEYBOARD_INPUT_TOP_CLEARANCE_DP - 0.5);
    let lifted_offset: f32 = read_scroll_offset(&app, scroll_id).get_y();
    assert!(lifted_offset > base_max_y);
    let _: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("settle keyboard avoidance paint");
    assert!(
        !app.has_dirty_scene(),
        "settled keyboard avoidance must not leave a pending frame"
    );
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 320.0,
    });
    assert!(
        !app.has_dirty_scene(),
        "duplicate keyboard notifications must not schedule another frame"
    );
    let _: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("duplicate keyboard open");
    assert!((read_scroll_offset(&app, scroll_id).get_y() - lifted_offset).abs() <= 0.01);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_focused(Some(input_b));
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("focus input b");
    let rect_b: Rect = app.get_scene().node_screen_bounds(input_b).unwrap();
    assert!(rect_b.bottom() <= max_allowed_bottom + 0.5);
    assert!(rect_b.get_y() >= KEYBOARD_INPUT_TOP_CLEARANCE_DP - 0.5);
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("keyboard hide");
    assert!((read_scroll_offset(&app, scroll_id).get_y() - base_max_y).abs() <= 0.5);
}

#[test]
fn keyboard_avoidance_overlay_lift_is_idempotent_without_steady_state_jitter() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default();
    let _: &mut LayoutStyle = root_style
        .get_mut_layout()
        .set_position(Position::Relative)
        .set_width(Length::Number(390.0))
        .set_height(Length::Number(800.0));
    let _: &mut SceneNode = tree.get_node_mut(root).unwrap().set_style(root_style);
    let mut portal_style: Style = Style::default();
    let _: &mut LayoutStyle = portal_style
        .get_mut_layout()
        .set_position(Position::Absolute)
        .set_bottom(Some(0.0))
        .set_left(Some(0.0))
        .set_right(Some(0.0))
        .set_width(Length::Number(390.0))
        .set_height(Length::Number(64.0));
    let portal_id: NodeId = tree.create_node(NodeKind::Portal, portal_style);
    let mut input_style: Style = Style::default();
    let _: &mut LayoutStyle = input_style
        .get_mut_layout()
        .set_width(Length::Number(360.0))
        .set_height(Length::Number(44.0));
    let input_id: NodeId =
        tree.create_node(NodeKind::Input(InputNodeState::default()), input_style);
    tree.append_child(portal_id, input_id);
    tree.append_child(root, portal_id);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_engine.compute(&mut tree, Size::new(390.0, 800.0));
    tree.get_mut_focus().set_focused(Some(input_id));
    assert!(tree.set_keyboard_inset(true, 300.0, 800.0, 44.0));
    assert!(tree.ensure_focused_input_visible_above_keyboard());
    let first_ty: f32 = tree
        .get_node(portal_id)
        .unwrap()
        .style_ref()
        .paint_ref()
        .get_transform()
        .get_translate_y();
    assert!(first_ty < -10.0);
    assert!(
        !tree.ensure_focused_input_visible_above_keyboard(),
        "repeated steady-state avoidance must be a no-op with zero jitter"
    );
    let second_ty: f32 = tree
        .get_node(portal_id)
        .unwrap()
        .style_ref()
        .paint_ref()
        .get_transform()
        .get_translate_y();
    assert!((second_ty - first_ty).abs() <= 0.001);
    assert!(tree.set_keyboard_inset(true, 340.0, 800.0, 44.0));
    assert!(tree.ensure_focused_input_visible_above_keyboard());
    let third_ty: f32 = tree
        .get_node(portal_id)
        .unwrap()
        .style_ref()
        .paint_ref()
        .get_transform()
        .get_translate_y();
    assert!(third_ty < second_ty - 10.0);
    if let Some(input_mut) = tree.get_node_mut(input_id) {
        let _: &mut LayoutBox = input_mut
            .get_mut_layout_box()
            .set_bounds(Rect::new(0.0, 0.0, 0.0, 0.0));
    }
    assert!(!tree.ensure_focused_input_visible_above_keyboard());
    let restored_ty: f32 = tree
        .get_node(portal_id)
        .unwrap()
        .style_ref()
        .paint_ref()
        .get_transform()
        .get_translate_y();
    assert!((restored_ty - third_ty).abs() <= 0.01);
    if let Some(input_mut) = tree.get_node_mut(input_id) {
        let _: &mut LayoutStyle = input_mut
            .get_mut_style()
            .get_mut_layout()
            .set_display(Display::None);
    }
    assert!(tree.ensure_focused_input_visible_above_keyboard());
}

#[test]
fn pointer_click_survives_mid_tap_node_rebuild_within_slop() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicks_cb: Rc<Cell<u32>> = Rc::clone(&clicks);
    let host_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let host_write: Rc<Cell<NodeId>> = Rc::clone(&host_cell);
    let btn_style: Style = Style::default()
        .width(Length::Number(140.0))
        .height(Length::Number(48.0))
        .background(Color::hex(0x2563EB));
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let host: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(240.0)),
        );
        let btn: NodeId = ctx.view(btn_style);
        let c0: Rc<Cell<u32>> = Rc::clone(&clicks_cb);
        ctx.on_click(btn, move |_: &Event| {
            c0.set(c0.get() + 1);
        });
        ctx.append(host, btn);
        host_write.set(host);
        host
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 50.0, 24.0),
    ));
    let clicks_rebuilt: Rc<Cell<u32>> = Rc::clone(&clicks);
    let rebuilt_btn: NodeId = app.get_scene().with_write(
        |tree: &mut SceneTree| -> NodeId {
            let next_btn: NodeId = tree.create_view(btn_style);
            let handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                clicks_rebuilt.set(clicks_rebuilt.get() + 1);
            }));
            if let Some(node) = tree.get_node_mut(next_btn) {
                node.get_mut_handlers().set_on_click(Some(handler));
            }
            tree.replace_children(host_cell.get(), vec![next_btn]);
            next_btn
        },
        NodeId::default(),
    );
    assert_ne!(rebuilt_btn, NodeId::default());
    let _: FrameStats = app.step_frame().expect("rebuilt frame");
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 52.0, 25.0),
    ));
    let _: FrameStats = app.step_frame().expect("click frame");
    assert_eq!(
        clicks.get(),
        1,
        "tap whose origin button was rebuilt in place within touch slop must still click"
    );
}

#[test]
fn fullscreen_split_axis_scroll_continuity_spatial_cull_and_opaque_portal_perf() {
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1000, 700).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("macos headless app");
    app.set_telemetry_enabled(true);
    let wid: WindowId = app.get_window_state().get_id();
    let base_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let body_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let toast_portal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bs_out: Rc<Cell<NodeId>> = Rc::clone(&base_scroll_cell);
    let body_out: Rc<Cell<NodeId>> = Rc::clone(&body_scroll_cell);
    let ch_out: Rc<Cell<NodeId>> = Rc::clone(&code_h_cell);
    let tp_out: Rc<Cell<NodeId>> = Rc::clone(&toast_portal_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(1000.0))
                .height(Length::Number(700.0))
                .background(Color::rgb(245, 247, 250)),
        );
        let base_scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(1000.0))
                .height(Length::Number(700.0)),
        );
        let mut base_items: Vec<NodeId> = Vec::with_capacity(120);
        let base_item_st: Style = Style::default()
            .width(Length::Number(960.0))
            .height(Length::Number(24.0))
            .background(Color::rgb(226, 232, 240));
        for _ in 0..120usize {
            base_items.push(ctx.view(base_item_st));
        }
        ctx.append_many(base_scroll, &base_items);
        ctx.append(root, base_scroll);
        let mut lower_bar_st: Style = Style::default().background(Color::rgba(15, 23, 42, 180));
        let _: &mut LayoutStyle = lower_bar_st
            .get_mut_layout()
            .set_position(Position::Fixed)
            .set_top(Some(0.0))
            .set_left(Some(0.0))
            .set_width(Length::Number(1000.0))
            .set_height(Length::Number(40.0))
            .set_z_index(100);
        let lower_bar: NodeId = ctx.portal(lower_bar_st);
        ctx.append(root, lower_bar);
        let mut fs_portal_st: Style = Style::default()
            .column()
            .background(Color::rgb(24, 24, 27))
            .stop_scroll_propagation(true);
        let _: &mut LayoutStyle = fs_portal_st
            .get_mut_layout()
            .set_position(Position::Fixed)
            .set_top(Some(0.0))
            .set_right(Some(0.0))
            .set_bottom(Some(0.0))
            .set_left(Some(0.0))
            .set_width(Length::Number(1000.0))
            .set_height(Length::Number(700.0))
            .set_overflow(Overflow::Hidden)
            .set_z_index(1200);
        let fs_portal: NodeId = ctx.portal(fs_portal_st);
        let header: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(44.0))
                .background(Color::rgb(39, 39, 42)),
        );
        let mut nested_badge_st: Style = Style::default().background(Color::rgb(59, 130, 246));
        let _: &mut LayoutStyle = nested_badge_st
            .get_mut_layout()
            .set_position(Position::Fixed)
            .set_top(Some(8.0))
            .set_right(Some(12.0))
            .set_width(Length::Number(28.0))
            .set_height(Length::Number(28.0))
            .set_z_index(1250);
        let nested_badge: NodeId = ctx.portal(nested_badge_st);
        ctx.append(header, nested_badge);
        let mut body_scroll_st: Style = Style::default()
            .column()
            .width(Length::Percent(100.0))
            .stop_scroll_propagation(true);
        let _: &mut LayoutStyle = body_scroll_st
            .get_mut_layout()
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_flex_basis(Length::Number(0.0))
            .set_min_height(Length::Number(0.0));
        let body_scroll: NodeId = ctx.scroll_view(body_scroll_st);
        let mut body_row_st: Style = Style::default().row().width(Length::Percent(100.0));
        let _: &mut LayoutStyle = body_row_st
            .get_mut_layout()
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Stretch);
        let body_row: NodeId = ctx.view(body_row_st);
        let mut gutter_col_st: Style = Style::default().column().width(Length::Number(56.0));
        let _: &mut LayoutStyle = gutter_col_st
            .get_mut_layout()
            .set_flex_shrink(0.0)
            .set_row_gap(2.0);
        let gutter_col: NodeId = ctx.view(gutter_col_st);
        let mut code_h_st: Style = Style::default().column();
        let _: &mut LayoutStyle = code_h_st
            .get_mut_layout()
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_align_items(AlignItems::Start);
        let code_h_scroll: NodeId = ctx.scroll_view(code_h_st);
        let mut code_col_st: Style = Style::default().column();
        let _: &mut LayoutStyle = code_col_st
            .get_mut_layout()
            .set_min_width(Length::Percent(100.0))
            .set_flex_shrink(0.0)
            .set_row_gap(2.0);
        let code_col: NodeId = ctx.view(code_col_st);
        let mut gutter_rows: Vec<NodeId> = Vec::with_capacity(400);
        let mut code_rows: Vec<NodeId> = Vec::with_capacity(400);
        let mut gutter_row_st: Style = Style::default()
            .width(Length::Percent(100.0))
            .height(Length::Number(22.0))
            .background(Color::rgb(30, 30, 34));
        let _: &mut LayoutStyle = gutter_row_st.get_mut_layout().set_flex_shrink(0.0);
        let mut code_row_st: Style = Style::default()
            .width(Length::Number(1800.0))
            .height(Length::Number(22.0))
            .background(Color::rgb(36, 36, 40));
        let _: &mut LayoutStyle = code_row_st.get_mut_layout().set_flex_shrink(0.0);
        for _ in 0..400usize {
            gutter_rows.push(ctx.view(gutter_row_st));
            code_rows.push(ctx.view(code_row_st));
        }
        ctx.append_many(gutter_col, &gutter_rows);
        ctx.append_many(code_col, &code_rows);
        ctx.append(code_h_scroll, code_col);
        ctx.append_many(body_row, &[gutter_col, code_h_scroll]);
        ctx.append(body_scroll, body_row);
        ctx.append_many(fs_portal, &[header, body_scroll]);
        ctx.append(root, fs_portal);
        let mut toast_st: Style = Style::default().background(Color::rgba(34, 197, 94, 220));
        let _: &mut LayoutStyle = toast_st
            .get_mut_layout()
            .set_display(Display::None)
            .set_position(Position::Fixed)
            .set_top(Some(16.0))
            .set_right(Some(16.0))
            .set_width(Length::Number(200.0))
            .set_height(Length::Number(40.0))
            .set_z_index(1400);
        let toast_portal: NodeId = ctx.portal(toast_st);
        ctx.append(root, toast_portal);
        bs_out.set(base_scroll);
        body_out.set(body_scroll);
        ch_out.set(code_h_scroll);
        tp_out.set(toast_portal);
        root
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("initial layout");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("settle frame");
    let base_scroll: NodeId = base_scroll_cell.get();
    let body_scroll: NodeId = body_scroll_cell.get();
    let code_h_scroll: NodeId = code_h_cell.get();
    let toast_portal: NodeId = toast_portal_cell.get();
    let (split_idx, cmd_len, spatial_hits, max_y, max_x): (usize, usize, u64, f32, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut dl: DisplayList = DisplayList::default();
                let mut cache: PaintFragmentCache = PaintFragmentCache::default();
                PaintPass::build_retained(
                    tree,
                    Size::new(1000.0, 700.0),
                    2.0,
                    COLOR_BLACK,
                    true,
                    &mut dl,
                    &mut cache,
                );
                let lb_v: LayoutBox = tree.get_node(body_scroll).unwrap().get_layout_box();
                let lb_h: LayoutBox = tree.get_node(code_h_scroll).unwrap().get_layout_box();
                let my: f32 = (lb_v.get_content_size().get_height()
                    - lb_v.get_content_bounds().get_height())
                .max(0.0);
                let mx: f32 = (lb_h.get_content_size().get_width()
                    - lb_h.get_content_bounds().get_width())
                .max(0.0);
                (
                    dl.get_portal_split_index(),
                    dl.len(),
                    cache.get_scroll_index_hits(),
                    my,
                    mx,
                )
            },
            (999, 9999, 0, 0.0, 0.0),
        );
    assert_eq!(split_idx, 0);
    assert!(cmd_len < 450);
    assert!(spatial_hits >= 2);
    assert!(max_y > 8000.0);
    assert!(max_x > 700.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(tnode) = tree.get_node_mut(toast_portal) {
                let _: &mut LayoutStyle = tnode
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
            }
            tree.mark_dirty(toast_portal, DIRTY_LAYOUT | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("toast visible");
    let (toast_split, toast_cmds): (usize, usize) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut dl: DisplayList = DisplayList::default();
            PaintPass::build(tree, Size::new(1000.0, 700.0), 2.0, COLOR_BLACK, &mut dl);
            (dl.get_portal_split_index(), dl.len())
        },
        (999, 0),
    );
    assert_eq!(toast_split, 0);
    assert!(toast_cmds > cmd_len);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(tnode) = tree.get_node_mut(toast_portal) {
                let _: &mut LayoutStyle = tnode
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::None);
            }
            tree.mark_dirty(toast_portal, DIRTY_LAYOUT | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("toast hidden");
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(500.0, 350.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("pointer settle");
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("scroll step 1");
    assert_ne!(
        app.last_frame_telemetry().get_full_redraw_reason(),
        FullRedrawReason::PortalBackdrop
    );
    let mut prev_y: f32 = read_scroll_offset(&app, body_scroll).get_y();
    assert!(prev_y > 2.0);
    for _ in 0..900usize {
        if prev_y >= max_y - 1.0 {
            break;
        }
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(10.0, 20.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("diag scroll");
        let cur_y: f32 = read_scroll_offset(&app, body_scroll).get_y();
        assert!(cur_y >= prev_y - 0.01);
        prev_y = cur_y;
    }
    assert!(prev_y >= max_y - 1.0);
    assert!(read_scroll_offset(&app, base_scroll).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(50.0, 46.0)));
    for _ in 0..10usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("horiz scroll");
    }
    assert!(read_scroll_offset(&app, code_h_scroll).get_x() > 10.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(body_scroll, Point::default());
            tree.set_scroll_offset(code_h_scroll, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("reset offsets");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 500.0, 520.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 536.0, 520.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 536.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 536.0, 320.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("touch edge chain");
    let after_edge_y: f32 = read_scroll_offset(&app, body_scroll).get_y();
    assert!(after_edge_y > 120.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 500.0, 520.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, 460.0, 420.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, 400.0, 300.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 400.0, 300.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("touch 2d diag");
    assert!(read_scroll_offset(&app, body_scroll).get_y() > after_edge_y + 100.0);
    assert!(read_scroll_offset(&app, code_h_scroll).get_x() > 40.0);
    assert!(read_scroll_offset(&app, base_scroll).get_y().abs() <= 0.01);
}

#[test]
fn portal_wheel_and_keyboard_scroll_never_leaks_to_prev_smooth_target_behind_overlay() {
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("macos app");
    let wid: WindowId = app.get_window_state().get_id();
    let bg_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let portal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bg_out: Rc<Cell<NodeId>> = Rc::clone(&bg_cell);
    let p_out: Rc<Cell<NodeId>> = Rc::clone(&portal_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let bg_scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let bg_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(1400.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append(bg_scroll, bg_body);
        ctx.append(root, bg_scroll);
        let mut portal_st: Style = Style::default()
            .column()
            .background(Color::rgba(30, 41, 59, 240))
            .stop_scroll_propagation(true);
        let _: &mut LayoutStyle = portal_st
            .get_mut_layout()
            .set_display(Display::None)
            .set_position(Position::Fixed)
            .set_top(Some(60.0))
            .set_left(Some(60.0))
            .set_width(Length::Number(280.0))
            .set_height(Length::Number(160.0))
            .set_overflow(Overflow::Scroll)
            .set_z_index(1200);
        let portal_scroll: NodeId = ctx.portal(portal_st);
        let mut row_st: Style = Style::default()
            .width(Length::Number(260.0))
            .height(Length::Number(30.0))
            .background(Color::hex(0x334155));
        let _: &mut LayoutStyle = row_st.get_mut_layout().set_flex_shrink(0.0);
        let mut rows: Vec<NodeId> = Vec::with_capacity(20);
        for _ in 0..20usize {
            rows.push(ctx.view(row_st));
        }
        ctx.append_many(portal_scroll, &rows);
        ctx.append(root, portal_scroll);
        bg_out.set(bg_scroll);
        p_out.set(portal_scroll);
        root
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("init");
    let bg_scroll: NodeId = bg_cell.get();
    let portal_scroll: NodeId = portal_cell.get();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(200.0, 140.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("seed smooth bg");
    let seeded_bg_y: f32 = read_scroll_offset(&app, bg_scroll).get_y();
    assert!(seeded_bg_y > 1.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(pnode) = tree.get_node_mut(portal_scroll) {
                let _: &mut LayoutStyle = pnode
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
            }
            tree.mark_dirty(portal_scroll, DIRTY_LAYOUT | DIRTY_PAINT);
        },
        (),
    );
    app.set_smooth_scroll_pending(Point::default());
    app.set_smooth_scroll_velocity(Point::default());
    app.set_smooth_scroll_target(Some(bg_scroll));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("show portal");
    let bg_frozen_y: f32 = read_scroll_offset(&app, bg_scroll).get_y();
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -60.0)));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::PageUp, Modifiers::default(), false),
    ));
    for _ in 0..6usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("top boundary");
    }
    assert!((read_scroll_offset(&app, bg_scroll).get_y() - bg_frozen_y).abs() <= 0.01);
    for _ in 0..30usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 60.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("scroll portal");
    }
    assert!(read_scroll_offset(&app, portal_scroll).get_y() >= 430.0);
    app.set_smooth_scroll_target(Some(bg_scroll));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::PageDown, Modifiers::default(), false),
    ));
    for _ in 0..6usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("bottom boundary");
    }
    assert!((read_scroll_offset(&app, bg_scroll).get_y() - bg_frozen_y).abs() <= 0.01);
}

#[test]
fn scroll_clamp_oscillation_breaker_and_dirty_scroll_anchor_skip() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 300).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let body_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let anchor_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let clamp_cb_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let sc_out: Rc<Cell<NodeId>> = Rc::clone(&scroll_cell);
    let bd_out: Rc<Cell<NodeId>> = Rc::clone(&body_cell);
    let an_out: Rc<Cell<NodeId>> = Rc::clone(&anchor_cell);
    let cb_count: Rc<Cell<u32>> = Rc::clone(&clamp_cb_count);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0)),
        );
        let mut body_st: Style = Style::default()
            .width(Length::Number(400.0))
            .height(Length::Number(800.0))
            .background(Color::hex(0x334155));
        let _: &mut LayoutStyle = body_st.get_mut_layout().set_flex_shrink(0.0);
        let body_id: NodeId = ctx.view(body_st);
        let mut anchor_st: Style = Style::default()
            .width(Length::Number(400.0))
            .height(Length::Number(100.0))
            .background(Color::hex(0x475569));
        let _: &mut LayoutStyle = anchor_st.get_mut_layout().set_flex_shrink(0.0);
        let anchor_id: NodeId = ctx.view(anchor_st);
        ctx.append_many(scroll_id, &[body_id, anchor_id]);
        let scene_cb: SceneHandle = ctx.get_scene().clone();
        let flips: Rc<Cell<u32>> = Rc::clone(&cb_count);
        ctx.on_scroll(scroll_id, move |_: &Event| {
            let n: u32 = flips.get().saturating_add(1);
            flips.set(n);
            let next_h: f32 = if n % 2 == 1 { 400.0 } else { 620.0 };
            scene_cb.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(body_id) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_height(Length::Number(next_h));
                    }
                    tree.mark_dirty(body_id, DIRTY_LAYOUT | DIRTY_PAINT);
                },
                (),
            );
        });
        sc_out.set(scroll_id);
        bd_out.set(body_id);
        an_out.set(anchor_id);
        scroll_id
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("initial");
    let scroll_id: NodeId = scroll_cell.get();
    let body_id: NodeId = body_cell.get();
    let anchor_id: NodeId = anchor_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 580.0));
            if let Some(node) = tree.get_node_mut(body_id) {
                let _: &mut LayoutStyle = node
                    .get_mut_style()
                    .get_mut_layout()
                    .set_height(Length::Number(580.0));
            }
            tree.mark_dirty(body_id, DIRTY_LAYOUT | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("shrink frame 1");
    assert!(read_scroll_offset(&app, scroll_id).get_y() <= 200.5);
    let count_after_first: u32 = clamp_cb_count.get();
    assert_eq!(count_after_first, 1);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(anchor_id) {
                let _: &mut LayoutStyle = node
                    .get_mut_style()
                    .get_mut_layout()
                    .set_height(Length::Number(20.0));
            }
            tree.mark_dirty(anchor_id, DIRTY_LAYOUT | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("suppressed clamp");
    assert!(read_scroll_offset(&app, scroll_id).get_y() <= 120.5);
    assert_eq!(clamp_cb_count.get(), count_after_first);
    for _ in 0..4usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("settle frames");
    }
    assert_eq!(clamp_cb_count.get(), count_after_first);
    assert!(!app.has_dirty_scene());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 110.0));
            tree.mark_dirty(body_id, DIRTY_LAYOUT);
            let mut anchors_skipped: Vec<ScrollAnchorSnapshot> = Vec::new();
            capture_scroll_anchors(tree, &mut anchors_skipped);
            assert!(anchors_skipped.is_empty());
            if let Some(snode) = tree.get_node_mut(scroll_id) {
                snode.get_mut_dirty().remove(DIRTY_SCROLL);
            }
            let mut anchors_captured: Vec<ScrollAnchorSnapshot> = Vec::new();
            capture_scroll_anchors(tree, &mut anchors_captured);
            assert_eq!(anchors_captured.len(), 1);
        },
        (),
    );
}

#[test]
fn mobile_keyboard_dismiss_never_reopens_and_universal_dynamic_input_avoidance() {
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::Android, 2.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("android app");
    let wid: WindowId = app.get_window_state().get_id();
    let input_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let spacer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ia_out: Rc<Cell<NodeId>> = Rc::clone(&input_a_cell);
    let ib_out: Rc<Cell<NodeId>> = Rc::clone(&input_b_cell);
    let sp_out: Rc<Cell<NodeId>> = Rc::clone(&spacer_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(390.0))
                .height(Length::Number(800.0)),
        );
        let spacer: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(390.0))
                .height(Length::Number(120.0)),
        );
        let input_st: Style = Style::default()
            .width(Length::Number(340.0))
            .height(Length::Number(44.0));
        let input_a: NodeId = ctx.input(InputNodeState::default(), input_st);
        let input_b: NodeId = ctx.input(InputNodeState::default(), input_st);
        ctx.append_many(root, &[spacer, input_a, input_b]);
        ia_out.set(input_a);
        ib_out.set(input_b);
        sp_out.set(spacer);
        root
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("init android");
    let input_a: NodeId = input_a_cell.get();
    let input_b: NodeId = input_b_cell.get();
    let spacer: NodeId = spacer_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_a));
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("focus input_a");
    assert!(app.get_last_ime_active());
    let rect_before: Rect = app.get_last_ime_rect();
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 320.0,
    });
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(snode) = tree.get_node_mut(spacer) {
                let _: &mut LayoutStyle = snode
                    .get_mut_style()
                    .get_mut_layout()
                    .set_height(Length::Number(180.0));
            }
            tree.mark_dirty(spacer, DIRTY_LAYOUT | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("rect shift");
    assert!(app.get_last_ime_active());
    assert!((app.get_last_ime_rect().get_y() - rect_before.get_y()).abs() > 20.0);
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Disabled));
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(snode) = tree.get_node_mut(spacer) {
                let _: &mut LayoutStyle = snode
                    .get_mut_style()
                    .get_mut_layout()
                    .set_height(Length::Number(120.0));
            }
            tree.mark_dirty(spacer, DIRTY_LAYOUT | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("dismiss settle");
    assert!(!app.get_last_ime_active());
    let tap_pt: Point = read_node_center(&app, input_a);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, tap_pt.get_x(), tap_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, tap_pt.get_x(), tap_pt.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("explicit retap");
    assert!(app.get_last_ime_active());
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    assert!(!app.get_last_ime_active());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_b));
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("focus input_b");
    assert!(app.get_last_ime_active());
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let vp: Size = Size::new(390.0, 800.0);
    let max_vis_bottom: f32 = 800.0 - 320.0 - KEYBOARD_INPUT_BOTTOM_CLEARANCE_DP;
    let mut scrim_tree: SceneTree = SceneTree::default();
    let scrim_root: NodeId = scrim_tree.get_root();
    scrim_tree.set_style(
        scrim_root,
        Style::default()
            .column()
            .width(Length::Number(390.0))
            .height(Length::Number(800.0)),
    );
    let mut fs_p_st: Style = Style::default()
        .column()
        .width(Length::Number(390.0))
        .height(Length::Number(800.0));
    let _: &mut LayoutStyle = fs_p_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_top(Some(0.0))
        .set_left(Some(0.0));
    let fs_p: NodeId = scrim_tree.create_portal(fs_p_st);
    let mut scrim_st: Style = Style::default()
        .column()
        .width(Length::Number(390.0))
        .height(Length::Number(800.0));
    let _: &mut LayoutStyle = scrim_st
        .get_mut_layout()
        .set_justify_content(JustifyContent::End);
    let scrim_node: NodeId = scrim_tree.create_view(scrim_st);
    let card_node: NodeId = scrim_tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(390.0))
            .height(Length::Number(240.0)),
    );
    let card_spacer: NodeId = scrim_tree.create_view(
        Style::default()
            .width(Length::Number(390.0))
            .height(Length::Number(170.0)),
    );
    let scrim_input: NodeId = scrim_tree.create_node(
        NodeKind::Input(InputNodeState::default()),
        Style::default()
            .width(Length::Number(350.0))
            .height(Length::Number(44.0)),
    );
    scrim_tree.append_children(card_node, &[card_spacer, scrim_input]);
    scrim_tree.append_child(scrim_node, card_node);
    scrim_tree.append_child(fs_p, scrim_node);
    scrim_tree.append_child(scrim_root, fs_p);
    let _: LayoutStats = layout_engine.compute(&mut scrim_tree, vp);
    scrim_tree.get_mut_focus().set_focused(Some(scrim_input));
    assert!(scrim_tree.set_keyboard_inset(true, 320.0, 800.0, 44.0));
    assert!(scrim_tree.ensure_focused_input_visible_above_keyboard());
    let scrim_in_rect: Rect = scrim_tree.node_screen_bounds(scrim_input).unwrap();
    assert!(scrim_in_rect.bottom() <= max_vis_bottom + 0.5);
    assert!(
        scrim_tree
            .get_node(card_node)
            .unwrap()
            .style_ref()
            .paint_ref()
            .get_transform()
            .get_translate_y()
            < -10.0
    );
    assert!(
        scrim_tree
            .get_node(scrim_node)
            .unwrap()
            .style_ref()
            .paint_ref()
            .get_transform()
            .get_translate_y()
            .abs()
            <= 0.01
    );
    assert!(scrim_tree.set_keyboard_inset(false, 0.0, 800.0, 44.0));
    assert!(
        scrim_tree
            .get_node(card_node)
            .unwrap()
            .style_ref()
            .paint_ref()
            .get_transform()
            .get_translate_y()
            .abs()
            <= 0.01
    );
    let mut abs_tree: SceneTree = SceneTree::default();
    let abs_root: NodeId = abs_tree.get_root();
    abs_tree.set_style(
        abs_root,
        Style::default()
            .column()
            .width(Length::Number(390.0))
            .height(Length::Number(800.0)),
    );
    let mut sheet_st: Style = Style::default()
        .column()
        .width(Length::Number(390.0))
        .height(Length::Number(180.0));
    let _: &mut LayoutStyle = sheet_st
        .get_mut_layout()
        .set_position(Position::Absolute)
        .set_bottom(Some(0.0))
        .set_left(Some(0.0));
    let abs_sheet: NodeId = abs_tree.create_view(sheet_st);
    let abs_input: NodeId = abs_tree.create_node(
        NodeKind::Input(InputNodeState::default()),
        Style::default()
            .width(Length::Number(350.0))
            .height(Length::Number(44.0)),
    );
    abs_tree.append_child(abs_sheet, abs_input);
    abs_tree.append_child(abs_root, abs_sheet);
    let _: LayoutStats = layout_engine.compute(&mut abs_tree, vp);
    abs_tree.get_mut_focus().set_focused(Some(abs_input));
    assert!(abs_tree.set_keyboard_inset(true, 320.0, 800.0, 44.0));
    assert!(abs_tree.ensure_focused_input_visible_above_keyboard());
    assert!(abs_tree.node_screen_bounds(abs_input).unwrap().bottom() <= max_vis_bottom + 0.5);
    assert!(abs_tree.set_keyboard_inset(false, 0.0, 800.0, 44.0));
    assert!(
        abs_tree
            .get_node(abs_sheet)
            .unwrap()
            .style_ref()
            .paint_ref()
            .get_transform()
            .get_translate_y()
            .abs()
            <= 0.01
    );
    let mut root_tree: SceneTree = SceneTree::default();
    let rt_root: NodeId = root_tree.get_root();
    root_tree.set_style(
        rt_root,
        Style::default()
            .column()
            .width(Length::Number(390.0))
            .height(Length::Number(800.0)),
    );
    let top_pad: NodeId = root_tree.create_view(
        Style::default()
            .width(Length::Number(390.0))
            .height(Length::Number(40.0)),
    );
    let top_input: NodeId = root_tree.create_node(
        NodeKind::Input(InputNodeState::default()),
        Style::default()
            .width(Length::Number(350.0))
            .height(Length::Number(44.0)),
    );
    let mid_spacer: NodeId = root_tree.create_view(
        Style::default()
            .width(Length::Number(390.0))
            .height(Length::Number(620.0)),
    );
    let bot_input: NodeId = root_tree.create_node(
        NodeKind::Input(InputNodeState::default()),
        Style::default()
            .width(Length::Number(350.0))
            .height(Length::Number(44.0)),
    );
    root_tree.append_children(rt_root, &[top_pad, top_input, mid_spacer, bot_input]);
    let _: LayoutStats = layout_engine.compute(&mut root_tree, vp);
    root_tree.get_mut_focus().set_focused(Some(top_input));
    assert!(root_tree.set_keyboard_inset(true, 320.0, 800.0, 0.0));
    assert!(!root_tree.ensure_focused_input_visible_above_keyboard());
    assert!(
        root_tree
            .get_node(rt_root)
            .unwrap()
            .style_ref()
            .paint_ref()
            .get_transform()
            .get_translate_y()
            .abs()
            <= 0.01
    );
    root_tree.get_mut_focus().set_focused(Some(bot_input));
    assert!(root_tree.ensure_focused_input_visible_above_keyboard());
    assert!(root_tree.node_screen_bounds(bot_input).unwrap().bottom() <= max_vis_bottom + 0.5);
    assert!(root_tree.set_keyboard_inset(false, 0.0, 800.0, 0.0));
    assert!(
        root_tree
            .get_node(rt_root)
            .unwrap()
            .style_ref()
            .paint_ref()
            .get_transform()
            .get_translate_y()
            .abs()
            <= 0.01
    );
    let mut shrunk_tree: SceneTree = SceneTree::default();
    let sh_root: NodeId = shrunk_tree.get_root();
    shrunk_tree.set_style(
        sh_root,
        Style::default()
            .column()
            .width(Length::Number(390.0))
            .height(Length::Number(800.0)),
    );
    let shrunk_scroll: NodeId = shrunk_tree.create_scroll_view(
        Style::default()
            .column()
            .width(Length::Number(390.0))
            .height(Length::Number(380.0)),
    );
    let mut sh_sp_st: Style = Style::default()
        .width(Length::Number(390.0))
        .height(Length::Number(400.0));
    let _: &mut LayoutStyle = sh_sp_st.get_mut_layout().set_flex_shrink(0.0);
    let sh_spacer: NodeId = shrunk_tree.create_view(sh_sp_st);
    let mut sh_in_st: Style = Style::default()
        .width(Length::Number(350.0))
        .height(Length::Number(44.0));
    let _: &mut LayoutStyle = sh_in_st.get_mut_layout().set_flex_shrink(0.0);
    let sh_input: NodeId =
        shrunk_tree.create_node(NodeKind::Input(InputNodeState::default()), sh_in_st);
    let mut sh_tail_st: Style = Style::default()
        .width(Length::Number(390.0))
        .height(Length::Number(48.0));
    let _: &mut LayoutStyle = sh_tail_st.get_mut_layout().set_flex_shrink(0.0);
    let sh_tail: NodeId = shrunk_tree.create_view(sh_tail_st);
    shrunk_tree.append_children(shrunk_scroll, &[sh_spacer, sh_input, sh_tail]);
    shrunk_tree.append_child(sh_root, shrunk_scroll);
    let _: LayoutStats = layout_engine.compute(&mut shrunk_tree, vp);
    shrunk_tree.get_mut_focus().set_focused(Some(sh_input));
    assert!(shrunk_tree.set_keyboard_inset(true, 320.0, 800.0, 44.0));
    assert!(shrunk_tree.ensure_focused_input_visible_above_keyboard());
    let sh_rect: Rect = shrunk_tree.node_screen_bounds(sh_input).unwrap();
    assert!(sh_rect.bottom() <= 380.0 - KEYBOARD_INPUT_BOTTOM_CLEARANCE_DP + 0.5);
    assert!(
        shrunk_tree
            .get_node(shrunk_scroll)
            .unwrap()
            .get_layout_box()
            .get_scroll_offset()
            .get_y()
            > 40.0
    );
}

#[test]
fn replace_children_and_safe_cover_small_large_empty_and_stale_handles() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let parent: NodeId = tree.create_view(Style::default());
    tree.append_child(root, parent);
    let mut small_nodes: Vec<NodeId> = Vec::with_capacity(12);
    for _ in 0..12usize {
        small_nodes.push(tree.create_view(Style::default()));
    }
    tree.replace_children(parent, small_nodes[..8].to_vec());
    assert_eq!(tree.children_vec(parent), small_nodes[..8].to_vec());
    let small_next: Vec<NodeId> = vec![
        small_nodes[2],
        small_nodes[5],
        small_nodes[8],
        small_nodes[9],
        small_nodes[10],
        small_nodes[11],
    ];
    tree.replace_children(parent, small_next.clone());
    assert_eq!(tree.children_vec(parent), small_next);
    assert!(tree.get_node(small_nodes[0]).is_none());
    assert!(tree.get_node(small_nodes[1]).is_none());
    assert!(tree.get_node(small_nodes[2]).is_some());
    assert!(tree.get_node(small_nodes[5]).is_some());
    let mut large_nodes: Vec<NodeId> = Vec::with_capacity(72);
    for _ in 0..72usize {
        large_nodes.push(tree.create_view(Style::default()));
    }
    tree.replace_children(parent, large_nodes[..64].to_vec());
    assert_eq!(tree.children_vec(parent).len(), 64);
    let stale_handle: NodeId = small_nodes[0];
    let mut rotated: Vec<NodeId> = large_nodes[8..64].to_vec();
    rotated.extend_from_slice(&large_nodes[64..72]);
    let mut rotated_with_stale: Vec<NodeId> = rotated.clone();
    rotated_with_stale.push(stale_handle);
    tree.replace_children(parent, rotated_with_stale);
    assert_eq!(tree.children_vec(parent), rotated);
    for &gone in large_nodes[..8].iter() {
        assert!(tree.get_node(gone).is_none());
    }
    for &kept in large_nodes[8..72].iter() {
        assert!(tree.get_node(kept).is_some());
    }
    tree.replace_children(parent, Vec::new());
    assert!(tree.children_vec(parent).is_empty());
    let handle: SceneHandle = SceneHandle::new_tree();
    let disposed_count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let safe_parent: NodeId = handle.with_write(
        |sc: &mut SceneTree| {
            let host: NodeId = sc.create_view(Style::default());
            sc.append_child(sc.get_root(), host);
            host
        },
        NodeId::default(),
    );
    let mut safe_rows: Vec<NodeId> = Vec::with_capacity(72);
    for _ in 0..72usize {
        let counter_ref: Rc<Cell<usize>> = Rc::clone(&disposed_count);
        let row_id: NodeId = handle.with_write(
            |sc: &mut SceneTree| {
                let child: NodeId = sc.create_view(Style::default());
                sc.attach_cleanup(child, move || {
                    counter_ref.set(counter_ref.get() + 1);
                });
                child
            },
            NodeId::default(),
        );
        safe_rows.push(row_id);
    }
    handle.replace_children_safe(safe_parent, safe_rows[..64].to_vec());
    assert_eq!(disposed_count.get(), 0);
    let mut safe_rotated: Vec<NodeId> = safe_rows[8..64].to_vec();
    safe_rotated.extend_from_slice(&safe_rows[64..72]);
    handle.replace_children_safe(safe_parent, safe_rotated.clone());
    assert_eq!(disposed_count.get(), 8);
    let kept_children: Vec<NodeId> =
        handle.with_read(|sc: &SceneTree| sc.children_vec(safe_parent), Vec::new());
    assert_eq!(kept_children, safe_rotated);
    handle.replace_children_safe(safe_parent, safe_rotated[..10].to_vec());
    assert_eq!(disposed_count.get(), 62);
    handle.replace_children_safe(safe_parent, Vec::new());
    assert_eq!(disposed_count.get(), 72);
}

#[test]
fn mark_dirty_paint_only_and_pending_interaction_fast_path_stay_exact() {
    let handle: SceneHandle = SceneHandle::new_tree();
    assert!(!handle.has_pending_interaction_events());
    assert!(handle.take_pending_interaction_events().is_empty());
    let leave_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let leave_hits_cb: Rc<Cell<usize>> = Rc::clone(&leave_hits);
    let (container, child): (NodeId, NodeId) = handle.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let box_id: NodeId = tree.create_scroll_view(Style::default());
            let leaf_id: NodeId = tree.create_view(Style::default());
            tree.append_child(box_id, leaf_id);
            tree.append_child(root, box_id);
            if let Some(node) = tree.get_node_mut(leaf_id) {
                let leave_cb: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                    leave_hits_cb.set(leave_hits_cb.get() + 1);
                }));
                node.get_mut_handlers().set_on_pointer_leave(Some(leave_cb));
                node.get_mut_interaction().set_hovered(true);
            }
            tree.get_mut_focus().set_hovered(Some(leaf_id));
            for clr_id in [root, box_id, leaf_id] {
                if let Some(node) = tree.get_node_mut(clr_id) {
                    node.get_mut_dirty().remove(DIRTY_ALL);
                }
                if let Some(meta) = tree.get_mut_meta().get_mut(clr_id.as_usize()) {
                    let _: &mut NodeMeta = meta.set_dirty(DIRTY_NONE);
                }
            }
            tree.mark_dirty_paint_only(leaf_id, DIRTY_PAINT);
            let leaf_bits: u16 = tree.get_node(leaf_id).unwrap().get_dirty().get_bits();
            assert_ne!(leaf_bits & DIRTY_PAINT, 0);
            assert_eq!(leaf_bits & DIRTY_LAYOUT, 0);
            let box_bits: u16 = tree.get_node(box_id).unwrap().get_dirty().get_bits();
            assert_ne!(box_bits & DIRTY_SUBTREE_PAINT, 0);
            assert_eq!(box_bits & DIRTY_SUBTREE_LAYOUT, 0);
            for clr_id in [root, box_id, leaf_id] {
                if let Some(node) = tree.get_node_mut(clr_id) {
                    node.get_mut_dirty().remove(DIRTY_ALL);
                }
                if let Some(meta) = tree.get_mut_meta().get_mut(clr_id.as_usize()) {
                    let _: &mut NodeMeta = meta.set_dirty(DIRTY_NONE);
                }
            }
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(leaf_id));
            let focus_bits: u16 = tree.get_node(leaf_id).unwrap().get_dirty().get_bits();
            assert_ne!(focus_bits & DIRTY_PAINT, 0);
            assert_eq!(focus_bits & DIRTY_LAYOUT, 0);
            tree.clear_subtree_hover(box_id);
            (box_id, leaf_id)
        },
        (NodeId::default(), NodeId::default()),
    );
    assert!(handle.has_pending_interaction_events());
    let pending: Vec<(EventHandler, Event)> = handle.take_pending_interaction_events();
    assert_eq!(pending.len(), 1);
    assert!(!handle.has_pending_interaction_events());
    for (handler, ev) in pending.into_iter() {
        (handler.borrow_mut())(&ev);
    }
    assert_eq!(leave_hits.get(), 1);
    assert_ne!(container, child);
}

#[test]
fn small_pointer_map_inline_overflow_and_app_multitouch_scroll_paths() {
    let mut map: SmallPointerMap<u32> = SmallPointerMap::default();
    assert!(map.is_empty());
    assert_eq!(map.len(), 0);
    for key in 1..=6u64 {
        assert_eq!(map.insert(key, (key as u32) * 10), None);
    }
    assert_eq!(map.len(), 6);
    assert!(!map.is_empty());
    assert!(map.contains_key(&1));
    assert!(map.contains_key(&6));
    assert_eq!(map.insert(2, 200), Some(20));
    assert_eq!(map.insert(6, 600), Some(60));
    assert_eq!(map.get(&2), Some(&200));
    assert_eq!(map.get(&6), Some(&600));
    for val in map.values_mut() {
        *val += 1;
    }
    assert_eq!(map.get(&2), Some(&201));
    assert_eq!(map.get(&6), Some(&601));
    assert_eq!(map.remove(&2), Some(201));
    assert_eq!(map.remove(&5), Some(51));
    assert_eq!(map.remove(&99), None);
    assert_eq!(map.len(), 4);
    assert_eq!(map.keys().count(), 4);
    assert_eq!(map.values().count(), 4);
    assert_eq!(map.iter().count(), 4);
    map.clear();
    assert!(map.is_empty());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let scroller: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(900.0))
                .background(Color::hex(0x1E293B)),
        );
        ctx.append(scroller, body);
        scroller
    });
    let _: FrameStats = app.step_frame().unwrap();
    for pid in 1..=6u64 {
        let x: f32 = 40.0 + (pid as f32) * 30.0;
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::touch(pid, x, 120.0),
        ));
    }
    assert_eq!(app.get_context().active_touches().len(), 6);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(6, 230.0, 140.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 40.0)));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 100.0, 120.0),
    ));
    assert_eq!(app.get_context().active_touches().len(), 5);
    app.reconcile_active_touch_ids(&[1, 3, 6]);
    assert_eq!(app.get_context().active_touches().len(), 3);
    app.dispatch_window_event(WindowEvent::Focused(wid, false));
    assert_eq!(app.get_context().active_touches().len(), 0);
}

#[test]
fn hit_test_z_order_portal_fast_paths_and_effect_damage_scratch() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.set_style(
        root,
        Style::default()
            .width(Length::Number(400.0))
            .height(Length::Number(400.0)),
    );
    let mut mono_children: Vec<NodeId> = Vec::new();
    for z_val in [0i32, 0, 1, 2, 2] {
        let mut st: Style = Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(120.0))
            .background(Color::hex(0x334155));
        let _: &mut LayoutStyle = st
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(10.0))
            .set_top(Some(10.0))
            .set_z_index(z_val);
        let child: NodeId = tree.create_view(st);
        tree.append_child(root, child);
        mono_children.push(child);
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let vp: Size = Size::new(400.0, 400.0);
    let _: LayoutStats = engine.compute(&mut tree, vp);
    assert_eq!(
        engine.hit_test(&tree, Point::new(50.0, 50.0)),
        Some(mono_children[4])
    );
    let mixed_box: NodeId = {
        let mut st: Style = Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(120.0));
        let _: &mut LayoutStyle = st
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(200.0))
            .set_top(Some(10.0));
        let container: NodeId = tree.create_view(st);
        tree.append_child(root, container);
        container
    };
    let mut mixed_ids: Vec<NodeId> = Vec::new();
    for idx in 0..20usize {
        let z_val: i32 = if idx == 3 { 50 } else { (20 - idx) as i32 };
        let mut st: Style = Style::default()
            .width(Length::Number(100.0))
            .height(Length::Number(100.0))
            .background(Color::hex(0x475569));
        let _: &mut LayoutStyle = st
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(0.0))
            .set_top(Some(0.0))
            .set_z_index(z_val);
        let child: NodeId = tree.create_view(st);
        tree.append_child(mixed_box, child);
        mixed_ids.push(child);
    }
    let _: LayoutStats = engine.compute(&mut tree, vp);
    assert_eq!(
        engine.hit_test(&tree, Point::new(250.0, 50.0)),
        Some(mixed_ids[3])
    );
    let mut portal_a_st: Style = Style::default()
        .width(Length::Number(100.0))
        .height(Length::Number(100.0))
        .background(Color::hex(0x0EA5E9));
    let _: &mut LayoutStyle = portal_a_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(10.0))
        .set_top(Some(220.0))
        .set_z_index(5);
    let portal_a: NodeId = tree.create_node(NodeKind::Portal, portal_a_st);
    let mut portal_b_st: Style = Style::default()
        .width(Length::Number(100.0))
        .height(Length::Number(100.0))
        .background(Color::hex(0x22C55E));
    let _: &mut LayoutStyle = portal_b_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(10.0))
        .set_top(Some(220.0))
        .set_z_index(15);
    let portal_b: NodeId = tree.create_node(NodeKind::Portal, portal_b_st);
    tree.append_children(root, &[portal_a, portal_b]);
    let _: LayoutStats = engine.compute(&mut tree, vp);
    assert_eq!(
        engine.hit_test(&tree, Point::new(50.0, 260.0)),
        Some(portal_b)
    );
    let mut portal_c_st: Style = Style::default()
        .width(Length::Number(100.0))
        .height(Length::Number(100.0))
        .background(Color::hex(0xF59E0B));
    let _: &mut LayoutStyle = portal_c_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(10.0))
        .set_top(Some(220.0))
        .set_z_index(30);
    let portal_c: NodeId = tree.create_node(NodeKind::Portal, portal_c_st);
    tree.append_child(root, portal_c);
    let _: LayoutStats = engine.compute(&mut tree, vp);
    assert_eq!(
        engine.hit_test(&tree, Point::new(50.0, 260.0)),
        Some(portal_c)
    );
    let mut blur_tree: SceneTree = SceneTree::default();
    let blur_root: NodeId = blur_tree.get_root();
    blur_tree.set_style(
        blur_root,
        Style::default()
            .width(Length::Number(400.0))
            .height(Length::Number(400.0)),
    );
    for idx in 0..70usize {
        let mut st: Style = Style::default()
            .width(Length::Number(20.0))
            .height(Length::Number(20.0))
            .background(Color::rgba(255, 255, 255, 180));
        let _: &mut LayoutStyle = st
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(((idx % 10) as f32) * 30.0))
            .set_top(Some(((idx / 10) as f32) * 30.0));
        let blur_node: NodeId = blur_tree.create_view(st);
        blur_tree.set_backdrop_blur(blur_node, 4.0);
        blur_tree.append_child(blur_root, blur_node);
    }
    let _: LayoutStats = engine.compute(&mut blur_tree, vp);
    let mut dirty_set: DirtyRectSet = DirtyRectSet::default();
    dirty_set.add_rect(Rect::new(0.0, 0.0, 25.0, 25.0));
    let mut scratch: Vec<PortalBackdropRegion> = Vec::new();
    let report: EffectDamageReport = blur_tree.effect_dependency_damage_with_scratch(
        &mut dirty_set,
        &[],
        (400, 400),
        1.0,
        DIRTY_RECT_FULL_FRAME_THRESHOLD,
        &mut scratch,
    );
    assert!(report.get_expanded_regions() >= 1);
    assert!(scratch.capacity() >= 70);
}

#[test]
fn scroll_outside_component_bounds_never_scrolls_dropdown_modal_or_sibling_list() {
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(600, 420).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("macos app");
    let wid: WindowId = app.get_window_state().get_id();
    let sib_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dd_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bd_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sib_out: Rc<Cell<NodeId>> = Rc::clone(&sib_cell);
    let dd_out: Rc<Cell<NodeId>> = Rc::clone(&dd_cell);
    let bd_out: Rc<Cell<NodeId>> = Rc::clone(&bd_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(600.0))
                .height(Length::Number(420.0)),
        );
        let left_panel: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(300.0))
                .height(Length::Number(420.0))
                .background(Color::hex(0x0F172A)),
        );
        let right_list: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(300.0))
                .height(Length::Number(240.0))
                .background(Color::hex(0x1E293B)),
        );
        let right_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(280.0))
                .height(Length::Number(900.0))
                .background(Color::hex(0x334155)),
        );
        ctx.append(right_list, right_body);
        let mut backdrop_st: Style = Style::default().column().stop_scroll_propagation(true);
        let _: &mut LayoutStyle = backdrop_st
            .get_mut_layout()
            .set_display(Display::None)
            .set_position(Position::Fixed)
            .set_top(Some(0.0))
            .set_left(Some(0.0))
            .set_width(Length::Number(600.0))
            .set_height(Length::Number(420.0))
            .set_z_index(1200);
        let backdrop: NodeId = ctx.portal(backdrop_st);
        let mut dd_st: Style = Style::default()
            .column()
            .background(Color::hex(0x1E293B))
            .stop_scroll_propagation(true);
        let _: &mut LayoutStyle = dd_st
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_top(Some(40.0))
            .set_left(Some(40.0))
            .set_width(Length::Number(200.0))
            .set_height(Length::Number(140.0))
            .set_overflow(Overflow::Scroll);
        let dropdown_list: NodeId = ctx.scroll_view(dd_st);
        let dd_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(180.0))
                .height(Length::Number(600.0))
                .background(Color::hex(0x475569)),
        );
        ctx.append(dropdown_list, dd_body);
        ctx.append(backdrop, dropdown_list);
        ctx.append_many(root, &[left_panel, right_list, backdrop]);
        sib_out.set(right_list);
        dd_out.set(dropdown_list);
        bd_out.set(backdrop);
        root
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let right_list: NodeId = sib_cell.get();
    let dropdown_list: NodeId = dd_cell.get();
    let backdrop: NodeId = bd_cell.get();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 200.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(read_scroll_offset(&app, right_list).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 100.0, 300.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 100.0, 150.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 100.0, 150.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(read_scroll_offset(&app, right_list).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(900.0, 900.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(read_scroll_offset(&app, right_list).get_y().abs() <= 0.01);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(bnode) = tree.get_node_mut(backdrop) {
                let _: &mut LayoutStyle = bnode
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
            }
            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            tree.mark_dirty(backdrop, dirty_l | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(450.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(read_scroll_offset(&app, dropdown_list).get_y().abs() <= 0.01);
    assert!(read_scroll_offset(&app, right_list).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 450.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, 450.0, 180.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 450.0, 180.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(read_scroll_offset(&app, dropdown_list).get_y().abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(120.0, 100.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 90.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let inside_y: f32 = read_scroll_offset(&app, dropdown_list).get_y();
    assert!(inside_y > 40.0);
    app.set_smooth_scroll_target(Some(dropdown_list));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(450.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!((read_scroll_offset(&app, dropdown_list).get_y() - inside_y).abs() <= 0.01);
    assert!(read_scroll_offset(&app, right_list).get_y().abs() <= 0.01);
}

#[test]
fn non_fullscreen_touch_and_stylus_free_2d_panning_for_2d_and_split_axis_containers() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1000, 700).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let box_2d_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let split_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let split_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_code_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let b2_out: Rc<Cell<NodeId>> = Rc::clone(&box_2d_cell);
    let sv_out: Rc<Cell<NodeId>> = Rc::clone(&split_v_cell);
    let sh_out: Rc<Cell<NodeId>> = Rc::clone(&split_h_cell);
    let pv_out: Rc<Cell<NodeId>> = Rc::clone(&page_v_cell);
    let pc_out: Rc<Cell<NodeId>> = Rc::clone(&page_code_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(1000.0))
                .height(Length::Number(700.0))
                .gap(20.0),
        );
        let box_2d: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(320.0)),
        );
        let body_2d: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1200.0))
                .height(Length::Number(1200.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x334155)),
        );
        ctx.append(box_2d, body_2d);
        let split_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(320.0)),
        );
        let mut body_row_st: Style = Style::default().row().width(Length::Percent(100.0));
        let _: &mut LayoutStyle = body_row_st
            .get_mut_layout()
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Stretch);
        let body_row: NodeId = ctx.view(body_row_st);
        let gutter: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(48.0))
                .height(Length::Number(1400.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x1E293B)),
        );
        let mut split_h_st: Style = Style::default().column();
        let _: &mut LayoutStyle = split_h_st
            .get_mut_layout()
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_align_items(AlignItems::Start);
        let split_h: NodeId = ctx.scroll_view(split_h_st);
        let split_code: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1200.0))
                .height(Length::Number(1400.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x0F172A)),
        );
        ctx.append(split_h, split_code);
        ctx.append_many(body_row, &[gutter, split_h]);
        ctx.append(split_v, body_row);
        let page_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(320.0)),
        );
        let page_code: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(140.0)),
        );
        let wide_inline: NodeId = ctx.view(
            Style::default()
                .min_width(Length::Number(1000.0))
                .height(Length::Number(120.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x475569)),
        );
        ctx.append(page_code, wide_inline);
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(1200.0))
                .flex_shrink(0.0),
        );
        ctx.append_many(page_v, &[page_code, filler]);
        ctx.append_many(root, &[box_2d, split_v, page_v]);
        b2_out.set(box_2d);
        sv_out.set(split_v);
        sh_out.set(split_h);
        pv_out.set(page_v);
        pc_out.set(page_code);
        root
    });
    let _: FrameStats = app.step_frame().expect("initial layout");
    let box_2d: NodeId = box_2d_cell.get();
    let split_v: NodeId = split_v_cell.get();
    let split_h: NodeId = split_h_cell.get();
    let page_v: NodeId = page_v_cell.get();
    let page_code: NodeId = page_code_cell.get();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 220.0, 220.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 170.0, 150.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 110.0, 70.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 110.0, 70.0),
    ));
    let off_2d_v: Point = read_scroll_offset(&app, box_2d);
    assert!(
        off_2d_v.get_x() > 40.0 && off_2d_v.get_y() > 60.0,
        "non-fullscreen 2D touch vertical-leaning diagonal must pan both axes: {off_2d_v:?}"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(box_2d, Point::default());
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 240.0, 220.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, 160.0, 165.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, 80.0, 105.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 80.0, 105.0),
    ));
    let off_2d_h: Point = read_scroll_offset(&app, box_2d);
    assert!(
        off_2d_h.get_x() > 60.0 && off_2d_h.get_y() > 40.0,
        "non-fullscreen 2D touch horizontal-leaning diagonal must pan both axes: {off_2d_h:?}"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(box_2d, Point::default());
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Stylus,
            Point::new(220.0, 220.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Stylus,
            Point::new(170.0, 150.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Stylus,
            Point::new(110.0, 70.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            3,
            PointerDevice::Stylus,
            Point::new(110.0, 70.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let off_stylus: Point = read_scroll_offset(&app, box_2d);
    assert!(
        off_stylus.get_x() > 40.0 && off_stylus.get_y() > 60.0,
        "non-fullscreen 2D stylus diagonal must pan both axes: {off_stylus:?}"
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(4, 560.0, 220.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(4, 510.0, 150.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(4, 450.0, 70.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(4, 450.0, 70.0),
    ));
    let sv_off_1: Point = read_scroll_offset(&app, split_v);
    let sh_off_1: Point = read_scroll_offset(&app, split_h);
    assert!(
        sv_off_1.get_y() > 60.0 && sh_off_1.get_x() > 40.0,
        "non-fullscreen split-axis V+H touch vertical-leaning diagonal must pan both axes: v={sv_off_1:?} h={sh_off_1:?}"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(split_v, Point::default());
            tree.set_scroll_offset(split_h, Point::default());
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(5, 580.0, 220.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(5, 500.0, 165.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(5, 420.0, 105.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(5, 420.0, 105.0),
    ));
    let sv_off_2: Point = read_scroll_offset(&app, split_v);
    let sh_off_2: Point = read_scroll_offset(&app, split_h);
    assert!(
        sh_off_2.get_x() > 60.0 && sv_off_2.get_y() > 40.0,
        "non-fullscreen split-axis V+H touch horizontal-leaning diagonal must pan both axes: v={sv_off_2:?} h={sh_off_2:?}"
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(6, 840.0, 100.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(6, 834.0, 60.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(6, 810.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(6, 810.0, 20.0),
    ));
    let pv_off: Point = read_scroll_offset(&app, page_v);
    let pc_off: Point = read_scroll_offset(&app, page_code);
    assert!(
        pv_off.get_y() > 40.0 && pc_off.get_x().abs() <= 0.01,
        "multi-child vertical page touch scroll must keep inline H-only code block locked: page={pv_off:?} code={pc_off:?}"
    );
}

#[test]
fn two_dimensional_horizontal_scrollbar_min_thumb_width_matches_render_hit_test_and_drag() {
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default())
            .with_refresh_rate_hz(60.0);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1440, 900).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("macos app");
    let wid: WindowId = app.get_window_state().get_id();
    let sc_2d_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sc_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let s2_out: Rc<Cell<NodeId>> = Rc::clone(&sc_2d_cell);
    let sh_out: Rc<Cell<NodeId>> = Rc::clone(&sc_h_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(1440.0))
                .height(Length::Number(900.0))
                .gap(40.0),
        );
        let sc_2d: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(200.0))
                .height(Length::Number(200.0)),
        );
        let body_2d: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(10000.0))
                .height(Length::Number(4000.0))
                .flex_shrink(0.0),
        );
        ctx.append(sc_2d, body_2d);
        let sc_h_only: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(200.0))
                .height(Length::Number(200.0)),
        );
        let body_h: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(10000.0))
                .height(Length::Number(160.0))
                .flex_shrink(0.0),
        );
        ctx.append(sc_h_only, body_h);
        ctx.append_many(root, &[sc_2d, sc_h_only]);
        s2_out.set(sc_2d);
        sh_out.set(sc_h_only);
        root
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let sc_2d: NodeId = sc_2d_cell.get();
    let sc_h_only: NodeId = sc_h_cell.get();
    let b_2d: Rect = app
        .get_scene()
        .node_screen_bounds(sc_2d)
        .expect("2d bounds");
    let b_h: Rect = app
        .get_scene()
        .node_screen_bounds(sc_h_only)
        .expect("h bounds");
    let mut dl: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(1440.0, 900.0),
                1.0,
                Color::hex(0xFFFFFF),
                &mut dl,
            );
        },
        (),
    );
    let h_thumb_2d: Rect = dl
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect { rect, .. }
                if rect.get_height() <= 6.5
                    && rect.get_width() >= 16.0
                    && rect.get_width() <= 40.0
                    && rect.get_y() >= b_2d.bottom() - 12.0
                    && rect.get_x() >= b_2d.get_x()
                    && rect.right() <= b_2d.right() =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .expect("rendered 2D horizontal thumb");
    let h_thumb_only: Rect = dl
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect { rect, .. }
                if rect.get_height() <= 6.5
                    && rect.get_width() >= 16.0
                    && rect.get_width() <= 40.0
                    && rect.get_y() >= b_h.bottom() - 12.0
                    && rect.get_x() >= b_h.get_x()
                    && rect.right() <= b_h.right() =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .expect("rendered H-only horizontal thumb");
    assert!(
        (h_thumb_2d.get_width() - 20.0).abs() <= 0.5,
        "2D horizontal min thumb width must be 20dp to match hit-test/drag: got {:?}",
        h_thumb_2d
    );
    assert!(
        (h_thumb_only.get_width() - 24.0).abs() <= 0.5,
        "H-only horizontal min thumb width must remain 24dp: got {:?}",
        h_thumb_only
    );
    let grab_x: f32 = h_thumb_2d.right() - 1.0;
    let grab_y: f32 = b_2d.bottom() - 2.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(grab_x, grab_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::ScrollbarDrag(sc_2d));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("hold frame 1");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("hold frame 2");
    assert!(
        read_scroll_offset(&app, sc_2d).get_x().abs() <= 0.001,
        "clicking inside rendered 2D horizontal thumb right edge must grab thumb with 0.0px jump, never trigger track glide"
    );
    let drag_dx: f32 = 84.0;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(grab_x + drag_dx, grab_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let after_drag_x: f32 = read_scroll_offset(&app, sc_2d).get_x();
    let expected_x: f32 = (drag_dx / (188.0 - h_thumb_2d.get_width())) * 9800.0;
    assert!(
        (after_drag_x - expected_x).abs() <= 10.0,
        "2D horizontal thumb drag must match rendered thumb travel 1:1: expected={expected_x} got={after_drag_x}"
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(grab_x + drag_dx, grab_y),
    ));
    let h_grab_x: f32 = h_thumb_only.right() - 1.0;
    let h_grab_y: f32 = b_h.bottom() - 3.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(h_grab_x, h_grab_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(
        app.active_gesture(),
        ActiveGesture::ScrollbarDrag(sc_h_only)
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("h-only hold 1");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("h-only hold 2");
    assert!(
        read_scroll_offset(&app, sc_h_only).get_x().abs() <= 0.001,
        "H-only thumb right-edge grab must match 24dp rendered thumb with 0.0px jump"
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(h_grab_x, h_grab_y),
    ));
}

#[test]
fn split_axis_diagonal_trackpad_scrolls_both_axes_and_reserves_bottom_right_corner_inset() {
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default())
            .with_refresh_rate_hz(60.0);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1440, 900).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("macos app");
    let wid: WindowId = app.get_window_state().get_id();
    let scroll_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sv_out: Rc<Cell<NodeId>> = Rc::clone(&scroll_v_cell);
    let ch_out: Rc<Cell<NodeId>> = Rc::clone(&code_h_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(500.0))
                .height(Length::Number(300.0)),
        );
        let mut body_row_st: Style = Style::default().row().width(Length::Percent(100.0));
        let _: &mut LayoutStyle = body_row_st
            .get_mut_layout()
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Stretch);
        let body_row: NodeId = ctx.view(body_row_st);
        let gutter: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(56.0))
                .height(Length::Number(2000.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x1E293B)),
        );
        let mut code_h_st: Style = Style::default().column();
        let _: &mut LayoutStyle = code_h_st
            .get_mut_layout()
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_align_items(AlignItems::Start);
        let code_h: NodeId = ctx.scroll_view(code_h_st);
        let code_body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1800.0))
                .height(Length::Number(2000.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x0F172A)),
        );
        ctx.append(code_h, code_body);
        ctx.append_many(body_row, &[gutter, code_h]);
        ctx.append(scroll_v, body_row);
        sv_out.set(scroll_v);
        ch_out.set(code_h);
        scroll_v
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("initial layout");
    let scroll_v: NodeId = scroll_v_cell.get();
    let code_h: NodeId = code_h_cell.get();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(280.0, 150.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("hover settle");
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(20.5, 22.5)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("diag trackpad 1");
    let off_v_1: Point = read_scroll_offset(&app, scroll_v);
    let off_h_1: Point = read_scroll_offset(&app, code_h);
    assert!(
        off_v_1.get_y() > 10.0 && off_h_1.get_x() > 10.0,
        "split-axis diagonal trackpad (20.5, 22.5) must scroll both Y and X together: v={off_v_1:?} h={off_h_1:?}"
    );
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(22.5, 20.5)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("diag trackpad 2");
    let off_v_2: Point = read_scroll_offset(&app, scroll_v);
    let off_h_2: Point = read_scroll_offset(&app, code_h);
    assert!(
        off_v_2.get_y() > off_v_1.get_y() + 10.0 && off_h_2.get_x() > off_h_1.get_x() + 10.0,
        "split-axis diagonal trackpad (22.5, 20.5) must scroll both X and Y together: before=({off_v_1:?},{off_h_1:?}) after=({off_v_2:?},{off_h_2:?})"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_v, Point::new(0.0, 1700.0));
            tree.set_scroll_offset(code_h, Point::new(1356.0, 0.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("scrolled to corner");
    let v_bounds: Rect = app
        .get_scene()
        .node_screen_bounds(scroll_v)
        .expect("v bounds");
    let mut dl: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(1440.0, 900.0),
                1.0,
                Color::hex(0xFFFFFF),
                &mut dl,
            );
        },
        (),
    );
    let v_thumb: Rect = dl
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect { rect, .. }
                if rect.get_width() <= 6.5
                    && rect.get_height() >= 18.0
                    && rect.get_x() >= v_bounds.right() - 10.0
                    && rect.right() <= v_bounds.right() =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .expect("vertical scrollbar thumb");
    let h_thumb: Rect = dl
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect { rect, color, .. }
                if rect.get_height() <= 7.5
                    && rect.get_width() >= 18.0
                    && color.get_alpha() >= 100
                    && rect.get_y() >= v_bounds.bottom() - 12.0
                    && rect.bottom() <= v_bounds.bottom() =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .expect("child horizontal scrollbar thumb");
    assert!(
        h_thumb.right() <= v_thumb.get_x() - 2.0,
        "child horizontal scrollbar thumb must reserve bottom-right corner clearance away from vertical ancestor thumb: h_thumb={h_thumb:?} v_thumb={v_thumb:?}"
    );
    let h_before_x: f32 = read_scroll_offset(&app, code_h).get_x();
    let h_grab_x: f32 = h_thumb.right() - 1.0;
    let h_grab_y: f32 = v_bounds.bottom() - 3.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(h_grab_x, h_grab_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(app.active_gesture(), ActiveGesture::ScrollbarDrag(code_h));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("corner hold 1");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("corner hold 2");
    assert!(
        (read_scroll_offset(&app, code_h).get_x() - h_before_x).abs() <= 0.01,
        "grabbing right edge of corner-inset child horizontal thumb must hit thumb with 0.0px jump"
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(h_grab_x, h_grab_y),
    ));
}

#[test]
fn split_axis_partner_discovery_handles_direct_nested_hidden_non_interactive_and_unpaired() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(600, 420).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("split axis variants app");
    let wid: WindowId = app.get_window_state().get_id();
    let direct_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let direct_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nested_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nested_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let hidden_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let none_v_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let solo_h_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dv_out: Rc<Cell<NodeId>> = Rc::clone(&direct_v_cell);
    let dh_out: Rc<Cell<NodeId>> = Rc::clone(&direct_h_cell);
    let nv_out: Rc<Cell<NodeId>> = Rc::clone(&nested_v_cell);
    let nh_out: Rc<Cell<NodeId>> = Rc::clone(&nested_h_cell);
    let hv_out: Rc<Cell<NodeId>> = Rc::clone(&hidden_v_cell);
    let ev_out: Rc<Cell<NodeId>> = Rc::clone(&none_v_cell);
    let sh_out: Rc<Cell<NodeId>> = Rc::clone(&solo_h_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(600.0))
                .height(Length::Number(420.0)),
        );
        let row1: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(600.0))
                .height(Length::Number(140.0)),
        );
        let direct_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(180.0))
                .height(Length::Number(140.0)),
        );
        let direct_h: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(180.0))
                .height(Length::Number(600.0))
                .flex_shrink(0.0),
        );
        let direct_wide: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(800.0))
                .height(Length::Number(600.0))
                .flex_shrink(0.0),
        );
        ctx.append(direct_h, direct_wide);
        ctx.append(direct_v, direct_h);
        let nested_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(180.0))
                .height(Length::Number(140.0)),
        );
        let outer_row: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(180.0))
                .height(Length::Number(600.0))
                .flex_shrink(0.0),
        );
        let mut hid_grand_st: Style = Style::default()
            .width(Length::Number(10.0))
            .height(Length::Number(600.0));
        let _: &mut LayoutStyle = hid_grand_st.get_mut_layout().set_display(Display::None);
        let hid_grand: NodeId = ctx.view(hid_grand_st);
        let mut none_grand_st: Style = Style::default()
            .width(Length::Number(10.0))
            .height(Length::Number(600.0));
        let _: &mut PaintStyle = none_grand_st
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        let none_grand: NodeId = ctx.view(none_grand_st);
        let inner_row: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(170.0))
                .height(Length::Number(600.0))
                .flex_shrink(0.0),
        );
        let mut hid_leaf_st: Style = Style::default()
            .width(Length::Number(10.0))
            .height(Length::Number(600.0));
        let _: &mut LayoutStyle = hid_leaf_st.get_mut_layout().set_display(Display::None);
        let hid_leaf: NodeId = ctx.view(hid_leaf_st);
        let mut none_leaf_st: Style = Style::default()
            .width(Length::Number(10.0))
            .height(Length::Number(600.0));
        let _: &mut PaintStyle = none_leaf_st
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        let none_leaf: NodeId = ctx.view(none_leaf_st);
        let nested_h: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(160.0))
                .height(Length::Number(600.0))
                .flex_shrink(0.0),
        );
        let nested_wide: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(900.0))
                .height(Length::Number(600.0))
                .flex_shrink(0.0),
        );
        ctx.append(nested_h, nested_wide);
        ctx.append_many(inner_row, &[hid_leaf, none_leaf, nested_h]);
        ctx.append_many(outer_row, &[hid_grand, none_grand, inner_row]);
        ctx.append(nested_v, outer_row);
        let solo_h: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(180.0))
                .height(Length::Number(140.0))
                .stop_scroll_propagation(true),
        );
        let solo_wide: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(700.0))
                .height(Length::Number(100.0))
                .flex_shrink(0.0),
        );
        ctx.append(solo_h, solo_wide);
        ctx.append_many(row1, &[direct_v, nested_v, solo_h]);
        let row2: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(600.0))
                .height(Length::Number(140.0)),
        );
        let hidden_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(180.0))
                .height(Length::Number(140.0)),
        );
        let mut hidden_child_st: Style = Style::default()
            .width(Length::Number(180.0))
            .height(Length::Number(600.0));
        let _: &mut LayoutStyle = hidden_child_st.get_mut_layout().set_display(Display::None);
        let hidden_child: NodeId = ctx.view(hidden_child_st);
        ctx.append(hidden_v, hidden_child);
        let none_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(180.0))
                .height(Length::Number(140.0)),
        );
        let mut none_child_st: Style = Style::default()
            .width(Length::Number(180.0))
            .height(Length::Number(600.0))
            .flex_shrink(0.0);
        let _: &mut PaintStyle = none_child_st
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        let none_child: NodeId = ctx.view(none_child_st);
        ctx.append(none_v, none_child);
        ctx.append_many(row2, &[hidden_v, none_v]);
        ctx.append_many(root, &[row1, row2]);
        dv_out.set(direct_v);
        dh_out.set(direct_h);
        nv_out.set(nested_v);
        nh_out.set(nested_h);
        hv_out.set(hidden_v);
        ev_out.set(none_v);
        sh_out.set(solo_h);
        root
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("layout variants");
    let direct_v: NodeId = direct_v_cell.get();
    let direct_h: NodeId = direct_h_cell.get();
    let nested_v: NodeId = nested_v_cell.get();
    let nested_h: NodeId = nested_h_cell.get();
    let none_v: NodeId = none_v_cell.get();
    let solo_h: NodeId = solo_h_cell.get();
    assert_ne!(hidden_v_cell.get(), NodeId::default());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 90.0, 90.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 30.0, 30.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 30.0, 30.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("direct 2d");
    assert!(read_scroll_offset(&app, direct_v).get_y() > 20.0);
    assert!(read_scroll_offset(&app, direct_h).get_x() > 20.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 270.0, 90.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, 210.0, 30.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 210.0, 30.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("nested 2d");
    assert!(read_scroll_offset(&app, nested_v).get_y() > 20.0);
    assert!(read_scroll_offset(&app, nested_h).get_x() > 20.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(3, 450.0, 90.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(3, 390.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(3, 390.0, 40.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("solo h");
    assert!(read_scroll_offset(&app, solo_h).get_x() > 20.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(4, 270.0, 210.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(4, 220.0, 160.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(4, 220.0, 160.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("none child v");
    assert!(read_scroll_offset(&app, none_v).get_y() > 15.0);
}

#[test]
fn unfocused_keydown_routes_to_active_modal_portal_and_blocks_root_leak() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 300).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("modal keydown app");
    let wid: WindowId = app.get_window_state().get_id();
    let root_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let modal_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let modal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let rh: Rc<Cell<u32>> = Rc::clone(&root_hits);
    let mh: Rc<Cell<u32>> = Rc::clone(&modal_hits);
    let mc: Rc<Cell<NodeId>> = Rc::clone(&modal_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0)),
        );
        let rh_cb: Rc<Cell<u32>> = Rc::clone(&rh);
        ctx.on_key(root, move |_: &Event| {
            rh_cb.set(rh_cb.get() + 1);
        });
        let mut portal_st: Style = Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(300.0));
        let _: &mut LayoutStyle = portal_st
            .get_mut_layout()
            .set_position(Position::Fixed)
            .set_z_index(1200);
        let portal: NodeId = ctx.portal(portal_st);
        let modal_box: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(300.0))
                .height(Length::Number(200.0)),
        );
        let mut a11y: A11yProps = A11yProps::new(A11yRole::Dialog, "Modal".to_string());
        a11y.set_modal(true);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(modal_box) {
                    let _: &mut SceneNode = node.set_a11y(Some(a11y));
                }
            },
            (),
        );
        let mh_cb: Rc<Cell<u32>> = Rc::clone(&mh);
        ctx.on_key(modal_box, move |_: &Event| {
            mh_cb.set(mh_cb.get() + 1);
        });
        ctx.append(portal, modal_box);
        ctx.append(root, portal);
        mc.set(modal_box);
        root
    });
    let _: FrameStats = app.step_frame().expect("modal frame");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowDown, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("modal key frame");
    assert_eq!(modal_hits.get(), 1);
    assert_eq!(root_hits.get(), 0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(modal_cell.get()) {
                node.get_mut_handlers().set_on_key_down(None);
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowDown, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("portal boundary key frame");
    assert_eq!(modal_hits.get(), 1);
    assert_eq!(root_hits.get(), 0);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('k'),
            *Modifiers::default().set_ctrl(true),
            false,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("ctrl+k global shortcut frame");
    assert_eq!(root_hits.get(), 1);
}
