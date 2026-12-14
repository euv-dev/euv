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
    reset_reactive_runtime();
}

#[test]
fn wheel_and_touch_drag_scroll_smoothly_during_per_frame_text_and_child_refresh() {
    reset_reactive_runtime();
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::with_platform(config_spec, Box::new(backend)).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let tick_sig: Signal<u32> = Signal::new(0);
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let list_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let lc: Rc<Cell<NodeId>> = Rc::clone(&list_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let header: NodeId = ctx.text(
            "tick-0".to_string(),
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(24.0))
                .flex_shrink(0.0),
        );
        let list_box: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .flex_shrink(0.0),
        );
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(1200.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x1E293B)),
        );
        ctx.append_many(outer, &[header, list_box, filler]);
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let ctx_clone: Context = ctx.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let tick: u32 = tick_sig.get();
                let header_txt: String = format!("live-event-tick-{tick}");
                let mut rows: Vec<NodeId> = Vec::with_capacity(6);
                let mut c_build: Context = ctx_clone.clone();
                for row_idx in 0..6u32 {
                    let row_label: String = format!("#{tick}-row-{row_idx}");
                    let row_node: NodeId = c_build.text(
                        row_label,
                        Style::default()
                            .width(Length::Percent(100.0))
                            .height(Length::Number(22.0))
                            .flex_shrink(0.0),
                    );
                    rows.push(row_node);
                }
                scene_h.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_text_str(header, header_txt.as_str());
                    },
                    (),
                );
                scene_h.replace_children_safe(list_box, rows);
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outer, scope);
            },
            (),
        );
        oc.set(outer);
        lc.set(list_box);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let list_box: NodeId = list_cell.get();
    let list_pt: Point = read_node_center(&app, list_box);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(list_pt.get_x(), list_pt.get_y()),
    ));
    let mut prev_wheel_y: f32 = 0.0;
    for step_idx in 1..=30u32 {
        let _: bool = tick_sig.set(step_idx);
        if step_idx % 3 == 1 {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 24.0)));
        }
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_scroll_offset(&app, outer).get_y();
        assert!(cur_y + 0.01 >= prev_wheel_y);
        prev_wheel_y = cur_y;
    }
    for step_idx in 31..=60u32 {
        let _: bool = tick_sig.set(step_idx);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_scroll_offset(&app, outer).get_y();
        assert!(cur_y + 0.01 >= prev_wheel_y);
        prev_wheel_y = cur_y;
    }
    assert!(prev_wheel_y > 180.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let first_leaf_before: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_iter(list_box).next().unwrap_or_default(),
        NodeId::default(),
    );
    let leaf_pt: Point = read_node_center(&app, first_leaf_before);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(9, leaf_pt.get_x(), leaf_pt.get_y()),
    ));
    let _: bool = tick_sig.set(61);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let leaf_still_alive: bool = app.get_scene().with_read(
        |tree: &SceneTree| tree.get_node(first_leaf_before).is_some(),
        true,
    );
    assert!(!leaf_still_alive);
    let mut touch_y: f32 = leaf_pt.get_y();
    let mut prev_touch_scroll: f32 = 0.0;
    for step_idx in 62..=91u32 {
        let _: bool = tick_sig.set(step_idx);
        touch_y -= 7.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(9, leaf_pt.get_x(), touch_y),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_scroll_offset(&app, outer).get_y();
        assert!(cur_y + 0.01 >= prev_touch_scroll);
        prev_touch_scroll = cur_y;
    }
    assert_eq!(app.active_gesture(), ActiveGesture::VerticalScroll(outer));
    assert!(prev_touch_scroll > 150.0);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(9, leaf_pt.get_x(), touch_y),
    ));
    let scroll_at_release: f32 = read_scroll_offset(&app, outer).get_y();
    let mut prev_fling_y: f32 = scroll_at_release;
    for step_idx in 92..=115u32 {
        let _: bool = tick_sig.set(step_idx);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_scroll_offset(&app, outer).get_y();
        assert!(cur_y + 0.01 >= prev_fling_y);
        prev_fling_y = cur_y;
    }
    assert!(prev_fling_y > scroll_at_release + 10.0);
    reset_reactive_runtime();
}

#[test]
fn scroll_anchoring_and_non_destructive_clamping_across_dynamic_height_changes() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::headless(config_spec).unwrap();
    let top_h_sig: Signal<f32> = Signal::new(160.0);
    let bottom_h_sig: Signal<f32> = Signal::new(600.0);
    let outer_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let anchor_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let oc: Rc<Cell<NodeId>> = Rc::clone(&outer_cell);
    let ac: Rc<Cell<NodeId>> = Rc::clone(&anchor_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0)),
        );
        let top_dynamic: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(160.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x334155)),
        );
        let anchor_card: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(240.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x475569)),
        );
        let bottom_card: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(600.0))
                .flex_shrink(0.0)
                .background(Color::hex(0x1E293B)),
        );
        ctx.append_many(outer, &[top_dynamic, anchor_card, bottom_card]);
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let top_h: f32 = top_h_sig.get();
                let bottom_h: f32 = bottom_h_sig.get();
                scene_h.with_write(
                    |tree: &mut SceneTree| {
                        let _: bool = tree.mutate_style(top_dynamic, |st: &mut Style| {
                            st.get_mut_layout().set_height(Length::Number(top_h));
                        });
                        let _: bool = tree.mutate_style(bottom_card, |st: &mut Style| {
                            st.get_mut_layout().set_height(Length::Number(bottom_h));
                        });
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outer, scope);
            },
            (),
        );
        oc.set(outer);
        ac.set(anchor_card);
        outer
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outer: NodeId = outer_cell.get();
    let anchor_card: NodeId = anchor_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::new(0.0, 200.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let anchor_y_before: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(anchor_card)
                .unwrap_or_default()
                .get_y()
        },
        0.0,
    );
    let _: bool = top_h_sig.set(260.0);
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_after_grow: f32 = read_scroll_offset(&app, outer).get_y();
    let anchor_y_after_grow: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(anchor_card)
                .unwrap_or_default()
                .get_y()
        },
        0.0,
    );
    assert!((scroll_after_grow - 300.0).abs() <= 1.0);
    assert!((anchor_y_after_grow - anchor_y_before).abs() <= 1.0);
    let _: bool = top_h_sig.set(120.0);
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_after_shrink: f32 = read_scroll_offset(&app, outer).get_y();
    let anchor_y_after_shrink: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(anchor_card)
                .unwrap_or_default()
                .get_y()
        },
        0.0,
    );
    assert!((scroll_after_shrink - 160.0).abs() <= 1.0);
    assert!((anchor_y_after_shrink - anchor_y_before).abs() <= 1.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(outer, Point::new(0.0, 620.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = bottom_h_sig.set(100.0);
    let _: FrameStats = app.step_frame().unwrap();
    let clamped_scroll_y: f32 = read_scroll_offset(&app, outer).get_y();
    assert!(clamped_scroll_y > 100.0);
    assert!((clamped_scroll_y - 140.0).abs() <= 1.0);
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let hidden_sizes: [(u32, u32); 5] =
        [(390, 844), (699, 1017), (844, 390), (899, 900), (1440, 539)];
    for (vw, vh) in hidden_sizes.into_iter() {
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(vw, vh).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let mut app: App = App::headless(config_spec).unwrap();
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
    let mut desk_app: App = App::headless(desk_cfg).unwrap();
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
    reset_reactive_runtime();
}

#[test]
fn hidden_or_non_interactive_scroll_target_cancels_fling_without_leaking_to_sibling_route() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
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
    reset_reactive_runtime();
}

#[test]
fn focused_input_lifts_above_soft_keyboard_with_clearance_and_clamps_on_hide() {
    reset_reactive_runtime();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(390, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let mut app: App = App::headless(app_cfg).expect("keyboard clearance app");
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::headless(cfg).expect("headless app");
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
    reset_reactive_runtime();
}
