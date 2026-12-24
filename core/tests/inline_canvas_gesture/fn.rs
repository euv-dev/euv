use super::*;

fn build_inline_canvas_app(stop_scroll: bool) -> InlineCanvasHarness {
    reset_reactive_runtime();
    let downs: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let moves: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cancels: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let downs_c: Rc<Cell<u32>> = Rc::clone(&downs);
    let moves_c: Rc<Cell<u32>> = Rc::clone(&moves);
    let cancels_c: Rc<Cell<u32>> = Rc::clone(&cancels);
    let canvas_holder: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroll_holder: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let canvas_c: Rc<Cell<NodeId>> = Rc::clone(&canvas_holder);
    let scroll_c: Rc<Cell<NodeId>> = Rc::clone(&scroll_holder);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(300, 160).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let scroll_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(300.0))
                .height(Length::Number(140.0)),
        );
        let canvas_id: NodeId = ctx.canvas(
            Style::default()
                .width(Length::Number(260.0))
                .height(Length::Number(100.0))
                .stop_scroll_propagation(stop_scroll),
            |bounds: Rect, display_list: &mut DisplayList| {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: Color::hex(0x0EA5E9),
                    radius: CornerRadius::all(4.0),
                    border: Border::default(),
                });
            },
        );
        ctx.on_pointer_down(canvas_id, move |_: &Event| {
            downs_c.set(downs_c.get().saturating_add(1));
        });
        ctx.on_pointer_move(canvas_id, move |_: &Event| {
            moves_c.set(moves_c.get().saturating_add(1));
        });
        ctx.on_pointer_cancel(canvas_id, move |_: &Event| {
            cancels_c.set(cancels_c.get().saturating_add(1));
        });
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(260.0))
                .height(Length::Number(600.0)),
        );
        ctx.append(scroll_id, canvas_id);
        ctx.append(scroll_id, filler);
        canvas_c.set(canvas_id);
        scroll_c.set(scroll_id);
        scroll_id
    });
    let _: FrameStats = app.step_frame().unwrap();
    let canvas_id: NodeId = canvas_holder.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(canvas_id) {
                node.get_mut_interaction().set_focusable(true);
            }
        },
        (),
    );
    InlineCanvasHarness {
        app,
        canvas_id,
        scroll_id: scroll_holder.get(),
        downs,
        moves,
        cancels,
    }
}

fn scroll_offset_y(app: &App, scroll_id: NodeId) -> f32 {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(-1.0)
        },
        -1.0,
    )
}

fn focused_node(app: &App) -> Option<NodeId> {
    app.get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None)
}

#[test]
fn mouse_drag_on_stop_scroll_canvas_stays_direct_and_never_pans_page() {
    let _guard: MutexGuard<'static, ()> = super::super::idle_settle::r#fn::lock_idle_settle_tests();
    let mut harness: InlineCanvasHarness = build_inline_canvas_app(true);
    let wid: WindowId = harness.app.get_window_state().get_id();
    harness.app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(100.0, 50.0),
    ));
    harness.app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 130.0),
    ));
    assert_eq!(harness.downs.get(), 1);
    assert!(harness.moves.get() >= 1);
    assert_eq!(harness.cancels.get(), 0);
    assert_eq!(focused_node(&harness.app), Some(harness.canvas_id));
    assert_eq!(scroll_offset_y(&harness.app, harness.scroll_id), 0.0);
    harness.app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(100.0, 130.0),
    ));
    reset_reactive_runtime();
    let _: bool = take_frame_needed();
}

#[test]
fn touch_drag_on_handler_canvas_focuses_immediately_and_never_cancels_or_scrolls() {
    let _guard: MutexGuard<'static, ()> = super::super::idle_settle::r#fn::lock_idle_settle_tests();
    let mut harness: InlineCanvasHarness = build_inline_canvas_app(false);
    let wid: WindowId = harness.app.get_window_state().get_id();
    harness.app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(7, 100.0, 50.0),
    ));
    assert_eq!(focused_node(&harness.app), Some(harness.canvas_id));
    harness.app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(7, 100.0, 130.0),
    ));
    assert_eq!(harness.downs.get(), 1);
    assert!(harness.moves.get() >= 1);
    assert_eq!(harness.cancels.get(), 0);
    assert_eq!(scroll_offset_y(&harness.app, harness.scroll_id), 0.0);
    harness.app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(7, 100.0, 130.0),
    ));
    reset_reactive_runtime();
    let _: bool = take_frame_needed();
}
