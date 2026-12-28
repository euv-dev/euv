use super::*;

fn snapshot_rect_rgba(target_framebuffer: &Framebuffer, rect: Rect, scale: f32) -> Vec<u8> {
    let width_val: u32 = target_framebuffer.get_width();
    let height_val: u32 = target_framebuffer.get_height();
    let x0: u32 = ((rect.get_x() * scale).floor().max(0.0) as u32).min(width_val);
    let y0: u32 = ((rect.get_y() * scale).floor().max(0.0) as u32).min(height_val);
    let x1: u32 = ((rect.right() * scale).ceil().max(0.0) as u32).min(width_val);
    let y1: u32 = ((rect.bottom() * scale).ceil().max(0.0) as u32).min(height_val);
    let mut out: Vec<u8> = Vec::new();
    let pixels: &[u8] = target_framebuffer.get_pixels().as_slice();
    for pos_y in y0..y1 {
        let row_start: usize = ((pos_y * width_val + x0) as usize) * 4;
        let row_end: usize = ((pos_y * width_val + x1) as usize) * 4;
        if row_end <= pixels.len() {
            out.extend_from_slice(&pixels[row_start..row_end]);
        }
    }
    out
}

fn pixel_rgba_at(target_framebuffer: &Framebuffer, pos_x: u32, pos_y: u32) -> [u8; 4] {
    let width_val: u32 = target_framebuffer.get_width();
    let idx: usize = ((pos_y * width_val + pos_x) as usize) * 4;
    let pixels: &[u8] = target_framebuffer.get_pixels().as_slice();
    [
        pixels[idx],
        pixels[idx + 1],
        pixels[idx + 2],
        pixels[idx + 3],
    ]
}

fn make_software_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).unwrap()
}

#[test]
fn reentrant_signal_write_during_scene_read_and_write_updates_scene_and_pixels() {
    ReactiveRuntime::reset();
    let mut app: App = make_software_app(240, 160);
    let color_sig: Signal<Color> = Signal::new(Color::hex(0xFF0000));
    let label_sig: Signal<String> = Signal::new("OFF".to_string());
    let box_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let text_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let box_c: Rc<Cell<NodeId>> = box_cell.clone();
    let text_c: Rc<Cell<NodeId>> = text_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(10.0))
                .background(Color::hex(0xFFFFFF)),
        );
        let swatch: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(40.0))
                .background(Color::hex(0xFF0000)),
        );
        let label: NodeId = ctx.reactive_text(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(24.0)),
            move || label_sig.get(),
        );
        ctx.bind_style(swatch, move || {
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(40.0))
                .background(color_sig.get())
        });
        ctx.append(root, swatch);
        ctx.append(root, label);
        box_c.set(swatch);
        text_c.set(label);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let swatch_id: NodeId = box_cell.get();
    let text_id: NodeId = text_cell.get();
    let before_px: [u8; 4] = pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), 30, 25);
    assert_eq!(before_px, [255, 0, 0, 255]);
    app.get_scene().with_read(
        |_: &SceneTree| {
            let _: bool = color_sig.set(Color::hex(0x00CC44));
            let _: bool = label_sig.set("ON-READ".to_string());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let after_read_text: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(text_id).map(SceneNode::get_kind) {
            Some(NodeKind::Text(source_val)) => source_val.clone(),
            _ => String::new(),
        },
        String::new(),
    );
    let after_read_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(swatch_id).and_then(|scene_node: &SceneNode| {
                scene_node.style_ref().paint_ref().background_color()
            })
        },
        None,
    );
    let after_read_px: [u8; 4] = pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), 30, 25);
    assert_eq!(after_read_text, "ON-READ");
    assert_eq!(after_read_bg, Some(Color::hex(0x00CC44)));
    assert_eq!(after_read_px, [0, 204, 68, 255]);
    app.get_scene().with_write(
        |_: &mut SceneTree| {
            let _: bool = color_sig.set(Color::hex(0x2244FF));
            let _: bool = label_sig.set("ON-WRITE".to_string());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let after_write_text: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(text_id).map(SceneNode::get_kind) {
            Some(NodeKind::Text(scale_val)) => scale_val.clone(),
            _ => String::new(),
        },
        String::new(),
    );
    let after_write_px: [u8; 4] = pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), 30, 25);
    assert_eq!(after_write_text, "ON-WRITE");
    assert_eq!(after_write_px, [34, 68, 255, 255]);
}

#[test]
fn retained_static_canvas_mark_dirty_invalidates_paint_fragment_cache_and_updates_pixels() {
    ReactiveRuntime::reset();
    let mut app: App = make_software_app(240, 160);
    let fill_color: Rc<Cell<Color>> = Rc::new(Cell::new(Color::hex(0xE11D48)));
    let fill_c: Rc<Cell<Color>> = fill_color.clone();
    let canvas_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let canvas_c: Rc<Cell<NodeId>> = canvas_cell.clone();
    let sibling_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sibling_c: Rc<Cell<NodeId>> = sibling_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(12.0))
                .background(Color::hex(0xFFFFFF)),
        );
        let card: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(180.0))
                .height(Length::Number(60.0))
                .padding(Edges::all(8.0))
                .gap(8.0)
                .overflow(Overflow::Hidden)
                .background(Color::hex(0xF4F4F5)),
        );
        let canvas_id: NodeId = ctx.canvas_with_caching(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(40.0)),
            CanvasCaching::RetainedStatic,
            move |bounds: Rect, display_list: &mut DisplayList| {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: fill_c.get(),
                    radius: CornerRadius::all(4.0),
                    border: Border::default(),
                });
            },
        );
        let label: NodeId = ctx.text(
            "Static".to_string(),
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(24.0)),
        );
        ctx.append(card, canvas_id);
        ctx.append(card, label);
        ctx.append(root, card);
        canvas_c.set(canvas_id);
        sibling_c.set(label);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let canvas_id: NodeId = canvas_cell.get();
    let sibling_id: NodeId = sibling_cell.get();
    app.get_scene().mark_dirty(sibling_id, DIRTY_PAINT);
    let _: FrameStats = app.step_frame().unwrap();
    let canvas_bounds: Rect = app.get_scene().node_screen_bounds(canvas_id).unwrap();
    let cx: u32 = (canvas_bounds.get_x() + canvas_bounds.get_width() * 0.5).round() as u32;
    let cy: u32 = (canvas_bounds.get_y() + canvas_bounds.get_height() * 0.5).round() as u32;
    assert_eq!(
        pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), cx, cy),
        [0xE1, 0x1D, 0x48, 0xFF]
    );
    fill_color.set(Color::hex(0x10B981));
    app.get_scene().mark_dirty(canvas_id, DIRTY_PAINT);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), cx, cy),
        [0x10, 0xB9, 0x81, 0xFF]
    );
}

#[test]
fn switch_justify_toggle_inside_scrolled_view_and_stashed_scroll_updates_pixels_every_time() {
    ReactiveRuntime::reset();
    let mut app: App = make_software_app(320, 220);
    let wid: WindowId = app.get_window_state().get_id();
    let checked: Signal<bool> = Signal::new(false);
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let track_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let thumb_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroll_c: Rc<Cell<NodeId>> = scroll_cell.clone();
    let track_c: Rc<Cell<NodeId>> = track_cell.clone();
    let thumb_c: Rc<Cell<NodeId>> = thumb_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::hex(0xFFFFFF)),
        );
        let sv: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Number(220.0))
                .padding(Edges::all(12.0))
                .gap(8.0),
        );
        let top_spacer: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(240.0))
                .flex_shrink(0.0)
                .background(Color::hex(0xF1F5F9)),
        );
        let track: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(40.0))
                .height(Length::Number(22.0))
                .flex_shrink(0.0)
                .padding(Edges::all(2.0))
                .align(AlignItems::Center)
                .justify(JustifyContent::Start)
                .radius(999.0)
                .background(Color::hex(0x94A3B8)),
        );
        let thumb: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(18.0))
                .height(Length::Number(18.0))
                .radius(999.0)
                .background(Color::hex(0xFFFFFF)),
        );
        let bottom_spacer: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(400.0))
                .flex_shrink(0.0)
                .background(Color::hex(0xE2E8F0)),
        );
        ctx.append(track, thumb);
        ctx.append(sv, top_spacer);
        ctx.append(sv, track);
        ctx.append(sv, bottom_spacer);
        ctx.append(root, sv);
        let handle: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let on: bool = checked.get();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(track) {
                            let computed_style: &mut Style = item_count.get_mut_style();
                            computed_style.get_mut_layout().set_justify_content(if on {
                                JustifyContent::End
                            } else {
                                JustifyContent::Start
                            });
                            computed_style.get_mut_paint().set_background(Some(if on {
                                Color::hex(0x2563EB)
                            } else {
                                Color::hex(0x94A3B8)
                            }));
                            let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(track, dirty_layout | DIRTY_PAINT);
                        }
                        tree.mark_dirty(thumb, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(track, scope);
            },
            (),
        );
        scroll_c.set(sv);
        track_c.set(track);
        thumb_c.set(thumb);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let track_id: NodeId = track_cell.get();
    let thumb_id: NodeId = thumb_cell.get();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(80.0, 80.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 200.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let track_screen: Rect = app.get_scene().node_screen_bounds(track_id).unwrap();
    let thumb_x_off: f32 = app
        .get_scene()
        .node_screen_bounds(thumb_id)
        .unwrap()
        .get_x();
    let off_rgba: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_screen, 1.0);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 4.0)));
    let _: bool = checked.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    let track_screen_1: Rect = app.get_scene().node_screen_bounds(track_id).unwrap();
    let thumb_x_on: f32 = app
        .get_scene()
        .node_screen_bounds(thumb_id)
        .unwrap()
        .get_x();
    let on_rgba: Vec<u8> = snapshot_rect_rgba(
        app.get_renderer().framebuffer().unwrap(),
        track_screen_1,
        1.0,
    );
    assert!(
        thumb_x_on > thumb_x_off + 15.0,
        "thumb should shift right: off={thumb_x_off}, on={thumb_x_on}"
    );
    assert_ne!(off_rgba, on_rgba);
    let left_px_on: [u8; 4] = pixel_rgba_at(
        app.get_renderer().framebuffer().unwrap(),
        (track_screen_1.get_x() + 7.0).round() as u32,
        (track_screen_1.get_y() + 11.0).round() as u32,
    );
    let right_px_on: [u8; 4] = pixel_rgba_at(
        app.get_renderer().framebuffer().unwrap(),
        (track_screen_1.get_x() + 31.0).round() as u32,
        (track_screen_1.get_y() + 11.0).round() as u32,
    );
    assert_eq!(left_px_on, [0x25, 0x63, 0xEB, 0xFF]);
    assert_eq!(right_px_on, [0xFF, 0xFF, 0xFF, 0xFF]);
    let _: bool = checked.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    let thumb_x_off_2: f32 = app
        .get_scene()
        .node_screen_bounds(thumb_id)
        .unwrap()
        .get_x();
    let left_px_off: [u8; 4] = pixel_rgba_at(
        app.get_renderer().framebuffer().unwrap(),
        (track_screen_1.get_x() + 7.0).round() as u32,
        (track_screen_1.get_y() + 11.0).round() as u32,
    );
    let right_px_off: [u8; 4] = pixel_rgba_at(
        app.get_renderer().framebuffer().unwrap(),
        (track_screen_1.get_x() + 31.0).round() as u32,
        (track_screen_1.get_y() + 11.0).round() as u32,
    );
    assert!((thumb_x_off_2 - thumb_x_off).abs() < 0.5);
    assert_eq!(left_px_off, [0xFF, 0xFF, 0xFF, 0xFF]);
    assert_eq!(right_px_off, [0x94, 0xA3, 0xB8, 0xFF]);
    let _: NodeId = scroll_cell.get();
}

#[test]
fn hidden_ancestor_with_stale_dirty_bits_still_propagates_layout_and_paint_to_root() {
    ReactiveRuntime::reset();
    let mut app: App = make_software_app(240, 160);
    let wrapper_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inner_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let leaf_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let w_c: Rc<Cell<NodeId>> = wrapper_cell.clone();
    let i_c: Rc<Cell<NodeId>> = inner_cell.clone();
    let l_c: Rc<Cell<NodeId>> = leaf_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::hex(0xFFFFFF)),
        );
        let wrapper: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(120.0))
                .height(Length::Number(60.0))
                .display(Display::None),
        );
        let mid: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(120.0))
                .height(Length::Number(60.0)),
        );
        let inner: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Number(100.0))
                .height(Length::Number(40.0))
                .justify(JustifyContent::Start),
        );
        let leaf: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(20.0))
                .height(Length::Number(20.0))
                .background(Color::hex(0xEF4444)),
        );
        ctx.append(inner, leaf);
        ctx.append(mid, inner);
        ctx.append(wrapper, mid);
        ctx.append(root, wrapper);
        w_c.set(wrapper);
        i_c.set(inner);
        l_c.set(leaf);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wrapper_id: NodeId = wrapper_cell.get();
    let inner_id: NodeId = inner_cell.get();
    let leaf_id: NodeId = leaf_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.mark_dirty(leaf_id, DIRTY_LAYOUT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(item_count) = tree.get_node_mut(wrapper_id) {
                item_count
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
            }
            if let Some(node_entry) = tree.get_node_mut(inner_id) {
                node_entry
                    .get_mut_style()
                    .get_mut_layout()
                    .set_justify_content(JustifyContent::End);
            }
            tree.mark_dirty(leaf_id, DIRTY_LAYOUT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let leaf_bounds: Rect = app.get_scene().node_screen_bounds(leaf_id).unwrap();
    assert!(
        leaf_bounds.get_x() >= 75.0,
        "expected leaf at right end after unhiding & marking leaf DIRTY_LAYOUT, got {:?}",
        leaf_bounds
    );
    let px: [u8; 4] = pixel_rgba_at(
        app.get_renderer().framebuffer().unwrap(),
        (leaf_bounds.get_x() + 10.0).round() as u32,
        (leaf_bounds.get_y() + 10.0).round() as u32,
    );
    assert_eq!(px, [0xEF, 0x44, 0x44, 0xFF]);
}

#[test]
fn lingering_dirty_paint_bit_not_in_queue_still_repaints_pixels_when_marked_dirty_again() {
    ReactiveRuntime::reset();
    let mut app: App = make_software_app(240, 140);
    let node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sibling_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let node_c: Rc<Cell<NodeId>> = node_cell.clone();
    let sibling_c: Rc<Cell<NodeId>> = sibling_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .gap(40.0)
                .padding(Edges::all(10.0))
                .background(Color::hex(0xFFFFFF)),
        );
        let box_node: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(60.0))
                .height(Length::Number(40.0))
                .background(Color::hex(0xFF0000)),
        );
        let sibling_node: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(60.0))
                .height(Length::Number(40.0))
                .background(Color::hex(0x222222)),
        );
        ctx.append(root, box_node);
        ctx.append(root, sibling_node);
        node_c.set(box_node);
        sibling_c.set(sibling_node);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let box_id: NodeId = node_cell.get();
    let sibling_id: NodeId = sibling_cell.get();
    assert_eq!(
        pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), 30, 30),
        [255, 0, 0, 255]
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(item_count) = tree.get_node_mut(box_id) {
                item_count.get_mut_dirty().insert(DIRTY_PAINT);
                item_count
                    .get_mut_style()
                    .get_mut_paint()
                    .set_background(Some(Color::hex(0x00AAFF)));
            }
            tree.mark_dirty(box_id, DIRTY_PAINT);
            if let Some(source_val) = tree.get_node_mut(sibling_id) {
                source_val
                    .get_mut_style()
                    .get_mut_paint()
                    .set_background(Some(Color::hex(0x33AA33)));
            }
            tree.mark_dirty(sibling_id, DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), 30, 30),
        [0x00, 0xAA, 0xFF, 0xFF]
    );
    assert_eq!(
        pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), 130, 30),
        [0x33, 0xAA, 0x33, 0xFF]
    );
}

#[test]
fn idle_signal_mutation_triggers_registered_frame_wakeup_hook() {
    static WAKEUP_TEST_CALLS: AtomicUsize = AtomicUsize::new(0);
    fn on_test_frame_wakeup() {
        let _: usize = WAKEUP_TEST_CALLS.fetch_add(1, Ordering::SeqCst);
    }
    let _guard: MutexGuard<'static, ()> = super::super::idle_settle::r#fn::lock_idle_settle_tests();
    ReactiveRuntime::reset();
    WAKEUP_TEST_CALLS.store(0, Ordering::SeqCst);
    let mut app: App = make_software_app(160, 100);
    let sig: Signal<i32> = Signal::new(0);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::hex(0xFFFFFF)),
        );
        let label: NodeId = ctx.reactive_text(Style::default(), move || format!("v={}", sig.get()));
        ctx.append(root, label);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    Context::register_frame_wakeup(on_test_frame_wakeup);
    let calls_before: usize = WAKEUP_TEST_CALLS.load(Ordering::SeqCst);
    let _: bool = Context::take_frame_needed();
    let _: bool = sig.set(42);
    let calls_after: usize = WAKEUP_TEST_CALLS.load(Ordering::SeqCst);
    let needed: bool = Context::is_frame_needed();
    Context::clear_frame_wakeup();
    assert!(
        calls_after > calls_before,
        "expected frame wakeup hook to fire on idle signal mutation"
    );
    assert!(
        needed,
        "expected FRAME_NEEDED to be set on idle signal mutation"
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(sig.get(), 42);
}

#[test]
fn direct_reentrant_scene_mutate_drains_on_borrow_exit_in_fifo_order() {
    ReactiveRuntime::reset();
    let mut app: App = make_software_app(200, 120);
    let box_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let box_c: Rc<Cell<NodeId>> = box_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .background(Color::hex(0xFFFFFF)),
        );
        let target: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(60.0))
                .background(Color::hex(0x111111)),
        );
        ctx.append(root, target);
        box_c.set(target);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let target_id: NodeId = box_cell.get();
    let handle: SceneHandle = app.get_scene().clone();
    let handle_inner: SceneHandle = handle.clone();
    handle.with_read(
        |_: &SceneTree| {
            handle_inner.mutate(move |tree: &mut SceneTree| {
                if let Some(item_count) = tree.get_node_mut(target_id) {
                    item_count
                        .get_mut_style()
                        .get_mut_paint()
                        .set_background(Some(Color::hex(0xFF0000)));
                }
                tree.mark_dirty(target_id, DIRTY_PAINT);
            });
            handle_inner.mutate(move |tree: &mut SceneTree| {
                if let Some(node_entry) = tree.get_node_mut(target_id) {
                    node_entry
                        .get_mut_style()
                        .get_mut_paint()
                        .set_background(Some(Color::hex(0x00BB66)));
                }
                tree.mark_dirty(target_id, DIRTY_PAINT);
            });
        },
        (),
    );
    assert!(!handle.has_deferred_writes());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        pixel_rgba_at(app.get_renderer().framebuffer().unwrap(), 30, 30),
        [0x00, 0xBB, 0x66, 0xFF]
    );
}
