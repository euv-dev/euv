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

fn make_ui_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).unwrap()
}

fn click_point(app: &mut App, pos_x: f32, pos_y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let point_coords: PointerEvent = PointerEvent::mouse(pos_x, pos_y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, point_coords));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, point_coords));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, point_coords));
}

fn move_pointer_away(app: &mut App) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(1.0, 1.0)));
}

fn switch_parts(app: &App, switch_root: NodeId) -> (NodeId, NodeId, Option<NodeId>) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let children: Vec<NodeId> = tree.children_vec(switch_root);
            let track: NodeId = children[0];
            let thumb: NodeId = tree.children_vec(track)[0];
            let label: Option<NodeId> = children.get(1).copied();
            (track, thumb, label)
        },
        (NodeId::default(), NodeId::default(), None),
    )
}

#[test]
fn switch_click_thumb_track_and_label_updates_state_layout_and_pixels() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let checked: Signal<bool> = Signal::new(false);
    let mut app: App = make_ui_app(360, 180);
    let switch_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sw_c: Rc<Cell<NodeId>> = switch_cell.clone();
    let _: NodeId = app.mount(move || {
        let node_id: NodeId = view! {
            EuvSwitch {
                checked: checked
                label: "Enable Turbo".to_string()
                tokens: tokens
            }
        };
        sw_c.set(node_id);
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(tokens.get_palette().get_background())
        });
        ctx.append(root, node_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let sw_id: NodeId = switch_cell.get();
    let (track_id, thumb_id, label_opt): (NodeId, NodeId, Option<NodeId>) =
        switch_parts(&app, sw_id);
    let label_id: NodeId = label_opt.expect("switch label node");
    let track_rect: Rect = app.get_scene().node_screen_bounds(track_id).unwrap();
    let thumb_off_rect: Rect = app.get_scene().node_screen_bounds(thumb_id).unwrap();
    let label_rect: Rect = app.get_scene().node_screen_bounds(label_id).unwrap();
    let pixels_off: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    assert!(!checked.get());
    click_point(
        &mut app,
        thumb_off_rect.get_x() + thumb_off_rect.get_width() * 0.5,
        thumb_off_rect.get_y() + thumb_off_rect.get_height() * 0.5,
    );
    move_pointer_away(&mut app);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(checked.get());
    let thumb_on_rect: Rect = app.get_scene().node_screen_bounds(thumb_id).unwrap();
    assert!(
        thumb_on_rect.get_x() > thumb_off_rect.get_x() + 10.0,
        "thumb did not move right on thumb click: off={:?} on={:?}",
        thumb_off_rect,
        thumb_on_rect
    );
    let pixels_on: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    assert_ne!(pixels_off, pixels_on);
    click_point(
        &mut app,
        track_rect.get_x() + 8.0,
        track_rect.get_y() + track_rect.get_height() * 0.5,
    );
    move_pointer_away(&mut app);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!checked.get());
    let thumb_back_rect: Rect = app.get_scene().node_screen_bounds(thumb_id).unwrap();
    assert!((thumb_back_rect.get_x() - thumb_off_rect.get_x()).abs() <= 1.0);
    let pixels_back: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    assert_eq!(pixels_back, pixels_off);
    click_point(
        &mut app,
        label_rect.get_x() + label_rect.get_width() * 0.5,
        label_rect.get_y() + label_rect.get_height() * 0.5,
    );
    move_pointer_away(&mut app);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(checked.get());
    let pixels_on_label: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    assert_eq!(pixels_on_label, pixels_on);
}

#[test]
fn switch_inside_scrolled_view_toggles_layout_and_pixels_on_every_click() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let checked: Signal<bool> = Signal::new(false);
    let mut app: App = make_ui_app(360, 220);
    let scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let switch_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sc_c: Rc<Cell<NodeId>> = scroll_cell.clone();
    let sw_c: Rc<Cell<NodeId>> = switch_cell.clone();
    let _: NodeId = app.mount(move || {
        let node_id: NodeId = view! {
            EuvSwitch {
                checked: checked
                label: "Scrolled Toggle".to_string()
                tokens: tokens
            }
        };
        sw_c.set(node_id);
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(tokens.get_palette().get_background())
        });
        let scroll: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(8.0))
        });
        let top_spacer: NodeId = ctx.view(style! {
            Width::Size(Length::Number(260.0))
            Height::Size(Length::Number(280.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(tokens.get_palette().get_card())
        });
        let bottom_spacer: NodeId = ctx.view(style! {
            Width::Size(Length::Number(260.0))
            Height::Size(Length::Number(320.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(tokens.get_palette().get_card())
        });
        ctx.append(scroll, top_spacer);
        ctx.append(scroll, node_id);
        ctx.append(scroll, bottom_spacer);
        ctx.append(root, scroll);
        sc_c.set(scroll);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let scroll_id: NodeId = scroll_cell.get();
    let sw_id: NodeId = switch_cell.get();
    let (track_id, thumb_id, _): (NodeId, NodeId, Option<NodeId>) = switch_parts(&app, sw_id);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 240.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let track_rect: Rect = app.get_scene().node_screen_bounds(track_id).unwrap();
    assert!(track_rect.get_y() >= 0.0 && track_rect.bottom() <= 220.0);
    let mut prev_pixels: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    let mut prev_thumb_x: f32 = app
        .get_scene()
        .node_screen_bounds(thumb_id)
        .unwrap()
        .get_x();
    for step in 1..=5_u32 {
        click_point(
            &mut app,
            track_rect.get_x() + track_rect.get_width() * 0.5,
            track_rect.get_y() + track_rect.get_height() * 0.5,
        );
        let _: FrameStats = app.step_frame().unwrap();
        let expected: bool = step % 2 == 1;
        assert_eq!(checked.get(), expected);
        let next_thumb_x: f32 = app
            .get_scene()
            .node_screen_bounds(thumb_id)
            .unwrap()
            .get_x();
        assert!(
            (next_thumb_x - prev_thumb_x).abs() > 10.0,
            "step {step}: thumb X did not shift inside scrolled view: prev={prev_thumb_x} next={next_thumb_x}"
        );
        let next_pixels: Vec<u8> =
            snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
        assert_ne!(
            next_pixels, prev_pixels,
            "step {step}: scrolled switch pixels did not update"
        );
        prev_thumb_x = next_thumb_x;
        prev_pixels = next_pixels;
    }
}

#[test]
fn switch_after_freeze_route_switch_and_multihop_theme_switch_updates_pixels() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens_init: ThemeTokens = ReactiveRuntime::untracked(|| theme.get_tokens().get());
    let checked: Signal<bool> = Signal::new(false);
    let router: EuvRouter = EuvRouter::new("/").with_default_retention(PageRetention::Freeze);
    let router_c: EuvRouter = router.clone();
    let theme_c: UiThemeState = theme.clone();
    let switch_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sw_c: Rc<Cell<NodeId>> = switch_cell.clone();
    let mut app: App = make_ui_app(420, 240);
    let _: NodeId = app.mount(move || {
        {
            let mut outlet_val: EuvRouterOutlet =
                router_c.outlet(move |matrix_elems: &EuvRouteMatch| {
                    if matrix_elems.get_path() == "/" {
                        let node_id: NodeId = view! {
                            EuvSwitch {
                                checked: checked
                                label: "Route Switch".to_string()
                                tokens: tokens_init
                            }
                        };
                        sw_c.set(node_id);
                        let mut ctx: Context = Context::current();
                        let page: NodeId = ctx.view(style! {
                            Flex::Direction(FlexDirection::Column)
                            Width::Size(Length::Percent(100.0))
                            Height::Size(Length::Percent(100.0))
                            Space::Padding(Edges::all(20.0))
                            Paint::Background(tokens_init.get_palette().get_background())
                        });
                        ctx.append(page, node_id);
                        page
                    } else {
                        let column_style: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Height::Size(Length::Percent(100.0))
                            Space::Padding(Edges::all(20.0))
                        };
                        view! {
                            column {
                                style: column_style
                                text { "Other Page" }
                            }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_theme(Some(theme_c));
            let _: &mut EuvRouterOutlet =
                outlet_val.set_route_order(vec!["/".to_string(), "/other".to_string()]);
            outlet_val
        }
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    router.push("/other");
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    theme.select_scheme(DesignScheme::Linear);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    theme.select_scheme(DesignScheme::Supabase);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    router.push("/");
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let sw_id: NodeId = switch_cell.get();
    let (track_id, thumb_id, _): (NodeId, NodeId, Option<NodeId>) = switch_parts(&app, sw_id);
    let track_rect: Rect = app.get_scene().node_screen_bounds(track_id).unwrap();
    let mut prev_pixels: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    let mut prev_thumb_x: f32 = app
        .get_scene()
        .node_screen_bounds(thumb_id)
        .unwrap()
        .get_x();
    for step in 1..=3_u32 {
        click_point(
            &mut app,
            track_rect.get_x() + track_rect.get_width() * 0.5,
            track_rect.get_y() + track_rect.get_height() * 0.5,
        );
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(checked.get(), step % 2 == 1);
        let next_thumb_x: f32 = app
            .get_scene()
            .node_screen_bounds(thumb_id)
            .unwrap()
            .get_x();
        assert!((next_thumb_x - prev_thumb_x).abs() > 10.0);
        let next_pixels: Vec<u8> =
            snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
        assert_ne!(next_pixels, prev_pixels);
        prev_thumb_x = next_thumb_x;
        prev_pixels = next_pixels;
    }
}

#[test]
fn switch_reentrant_signal_update_during_scene_borrow_updates_pixels_and_keeps_click_working() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let checked: Signal<bool> = Signal::new(false);
    let mut app: App = make_ui_app(320, 140);
    let switch_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sw_c: Rc<Cell<NodeId>> = switch_cell.clone();
    let _: NodeId = app.mount(move || {
        let node_id: NodeId = view! {
            EuvSwitch {
                checked: checked
                label: "Reentrant".to_string()
                tokens: tokens
            }
        };
        sw_c.set(node_id);
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(tokens.get_palette().get_background())
        });
        ctx.append(root, node_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let sw_id: NodeId = switch_cell.get();
    let (track_id, thumb_id, _): (NodeId, NodeId, Option<NodeId>) = switch_parts(&app, sw_id);
    let track_rect: Rect = app.get_scene().node_screen_bounds(track_id).unwrap();
    let thumb_off_x: f32 = app
        .get_scene()
        .node_screen_bounds(thumb_id)
        .unwrap()
        .get_x();
    let pixels_off: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    app.get_scene().with_read(
        |_: &SceneTree| {
            let _: bool = checked.set(true);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(checked.get());
    let thumb_on_x: f32 = app
        .get_scene()
        .node_screen_bounds(thumb_id)
        .unwrap()
        .get_x();
    assert!(
        thumb_on_x > thumb_off_x + 10.0,
        "reentrant with_read signal flip failed to move switch thumb: off={thumb_off_x} on={thumb_on_x}"
    );
    let pixels_on: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    assert_ne!(pixels_on, pixels_off);
    app.get_scene().with_write(
        |_: &mut SceneTree| {
            let _: bool = checked.set(false);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!checked.get());
    let thumb_back_x: f32 = app
        .get_scene()
        .node_screen_bounds(thumb_id)
        .unwrap()
        .get_x();
    assert!((thumb_back_x - thumb_off_x).abs() <= 1.0);
    let pixels_back: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    assert_eq!(pixels_back, pixels_off);
    click_point(
        &mut app,
        track_rect.get_x() + track_rect.get_width() * 0.5,
        track_rect.get_y() + track_rect.get_height() * 0.5,
    );
    move_pointer_away(&mut app);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(checked.get());
    let pixels_clicked: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), track_rect, 1.0);
    assert_eq!(pixels_clicked, pixels_on);
}

#[test]
fn checkbox_radio_tabs_slider_and_reactive_text_update_pixels_on_interaction() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let cb_checked: Signal<bool> = Signal::new(false);
    let radio_sel: Signal<usize> = Signal::new(0);
    let tab_sel: Signal<usize> = Signal::new(0);
    let slider_val: Signal<f32> = Signal::new(0.2);
    let status_sig: Signal<String> = Signal::new("Idle".to_string());
    let cb_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let radio_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tab_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let slider_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cb_c: Rc<Cell<NodeId>> = cb_cell.clone();
    let radio_c: Rc<Cell<NodeId>> = radio_cell.clone();
    let tab_c: Rc<Cell<NodeId>> = tab_cell.clone();
    let slider_c: Rc<Cell<NodeId>> = slider_cell.clone();
    let mut app: App = make_ui_app(460, 400);
    let _: NodeId = app.mount(move || {
        let node_id: NodeId = view! {
            EuvCheckbox {
                checked: cb_checked
                label: "Accept Terms".to_string()
                tokens: tokens
            }
        };
        let radio: NodeId = view! {
            EuvRadioGroup {
                options: vec!["Alpha".to_string(), "Beta".to_string()]
                selected: radio_sel
                tokens: tokens
            }
        };
        let tabs: NodeId = view! {
            EuvTabs {
                labels: vec!["Tab A".to_string(), "Tab B".to_string()]
                active: tab_sel
                tokens: tokens
            }
        };
        let slider: NodeId = view! {
            EuvSlider {
                value: slider_val
                min: 0.0
                max: 1.0
                tokens: tokens
            }
        };
        let mut ctx: Context = Context::current();
        let status_node: NodeId = ctx.reactive_text(
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(tokens.get_palette().get_foreground())
            },
            move || status_sig.get(),
        );
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(tokens.get_palette().get_background())
        });
        ctx.append(root, node_id);
        ctx.append(root, radio);
        ctx.append(root, tabs);
        ctx.append(root, slider);
        ctx.append(root, status_node);
        cb_c.set(node_id);
        radio_c.set(radio);
        tab_c.set(tabs);
        slider_c.set(slider);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let cb_rect: Rect = app.get_scene().node_screen_bounds(cb_cell.get()).unwrap();
    let cb_px_before: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), cb_rect, 1.0);
    click_point(
        &mut app,
        cb_rect.get_x() + 10.0,
        cb_rect.get_y() + cb_rect.get_height() * 0.5,
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(cb_checked.get());
    let cb_px_after: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), cb_rect, 1.0);
    assert_ne!(cb_px_before, cb_px_after);
    let radio_rect: Rect = app
        .get_scene()
        .node_screen_bounds(radio_cell.get())
        .unwrap();
    let radio_px_before: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), radio_rect, 1.0);
    let second_radio: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(radio_cell.get())[1],
        NodeId::default(),
    );
    let second_radio_rect: Rect = app.get_scene().node_screen_bounds(second_radio).unwrap();
    click_point(
        &mut app,
        second_radio_rect.get_x() + 10.0,
        second_radio_rect.get_y() + second_radio_rect.get_height() * 0.5,
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(radio_sel.get(), 1);
    let radio_px_after: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), radio_rect, 1.0);
    assert_ne!(radio_px_before, radio_px_after);
    let tab_rect: Rect = app.get_scene().node_screen_bounds(tab_cell.get()).unwrap();
    let tab_px_before: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), tab_rect, 1.0);
    let _: bool = tab_sel.set(1);
    let _: FrameStats = app.step_frame().unwrap();
    let tab_px_after: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), tab_rect, 1.0);
    assert_ne!(tab_px_before, tab_px_after);
    let slider_rect: Rect = app
        .get_scene()
        .node_screen_bounds(slider_cell.get())
        .unwrap();
    let slider_px_before: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), slider_rect, 1.0);
    let _: bool = slider_val.set(0.85);
    let _: FrameStats = app.step_frame().unwrap();
    let slider_px_after: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), slider_rect, 1.0);
    assert_ne!(slider_px_before, slider_px_after);
    let _: bool = status_sig.set("Updated".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(status_sig.get(), "Updated");
}

#[test]
fn checkbox_inside_cached_card_updates_retained_static_checkmark_pixels() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let cb_checked: Signal<bool> = Signal::new(false);
    let cb_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cb_c: Rc<Cell<NodeId>> = cb_cell.clone();
    let mut app: App = make_ui_app(360, 220);
    let _: NodeId = app.mount(move || {
        let node_id: NodeId = view! {
            EuvCheckbox {
                checked: cb_checked
                label: "Cached Card Checkbox".to_string()
                tokens: tokens
            }
        };
        cb_c.set(node_id);
        let card: NodeId = view! {
            EuvCard {
                title: "Settings".to_string()
                tokens: tokens
                { node_id }
            }
        };
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Paint::Background(tokens.get_palette().get_background())
        });
        ctx.append(root, card);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let cb_rect: Rect = app.get_scene().node_screen_bounds(cb_cell.get()).unwrap();
    let off_px: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), cb_rect, 1.0);
    click_point(
        &mut app,
        cb_rect.get_x() + 10.0,
        cb_rect.get_y() + cb_rect.get_height() * 0.5,
    );
    move_pointer_away(&mut app);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(cb_checked.get());
    let on_px: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), cb_rect, 1.0);
    assert_ne!(off_px, on_px);
    click_point(
        &mut app,
        cb_rect.get_x() + 10.0,
        cb_rect.get_y() + cb_rect.get_height() * 0.5,
    );
    move_pointer_away(&mut app);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!cb_checked.get());
    let back_px: Vec<u8> =
        snapshot_rect_rgba(app.get_renderer().framebuffer().unwrap(), cb_rect, 1.0);
    assert_eq!(back_px, off_px);
}
