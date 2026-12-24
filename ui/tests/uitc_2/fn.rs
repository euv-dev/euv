use super::*;

fn build_headless_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).unwrap()
}

fn step_frames(app: &mut App, count: usize) {
    for _ in 0..count {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
}

fn dispatch_click(app: &mut App, point_coords: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y()),
    ));
}

fn node_bounds(app: &App, node: NodeId) -> Rect {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(node).unwrap_or_else(|| {
                tree.get_node(node)
                    .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_bounds())
                    .unwrap_or_default()
            })
        },
        Rect::default(),
    )
}

fn node_center(app: &App, node: NodeId) -> Point {
    let rect_bounds: Rect = node_bounds(app, node);
    Point::new(
        rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
        rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
    )
}

fn read_display_pe_op_tx_ty(app: &App, node: NodeId) -> (Display, PointerEvents, f32, f32, f32) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let scene_node: &SceneNode = tree.get_node(node).unwrap();
            let computed_style: &Style = scene_node.style_ref();
            let paint_style: PaintStyle = computed_style.get_paint();
            let transform_val: Transform2D = paint_style.get_transform();
            (
                computed_style.get_layout().get_display(),
                paint_style.get_pointer_events(),
                paint_style.get_opacity(),
                transform_val.get_translate_x(),
                transform_val.get_translate_y(),
            )
        },
        (Display::None, PointerEvents::None, 0.0, 0.0, 0.0),
    )
}

fn find_first_text_color(app: &App, root: NodeId, needle: &str) -> Color {
    let target: String = needle.to_string();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![root];
            while let Some(cur) = stack.pop() {
                if let Some(item_count) = tree.get_node(cur) {
                    if let NodeKind::Text(blend_factor) = item_count.get_kind()
                        && blend_factor.as_str() == target.as_str()
                    {
                        return item_count.style_ref().get_text().get_color();
                    }
                    stack.extend(tree.children_iter(cur));
                }
            }
            COLOR_TRANSPARENT
        },
        COLOR_TRANSPARENT,
    )
}

fn read_bg_color(app: &App, node: NodeId) -> Color {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .and_then(|scene_node: &SceneNode| {
                    scene_node.style_ref().get_paint().background_color()
                })
                .unwrap_or(COLOR_TRANSPARENT)
        },
        COLOR_TRANSPARENT,
    )
}

#[test]
fn all_34_themes_fresh_mount_overlay_contrast_radii_and_symmetric_insets() {
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    let tones: [EuvTone; 5] = [
        EuvTone::Neutral,
        EuvTone::Primary,
        EuvTone::Success,
        EuvTone::Warning,
        EuvTone::Destructive,
    ];
    for scheme in DesignScheme::all().into_iter() {
        for mode in modes.into_iter() {
            ReactiveRuntime::reset();
            clear_provided_theme();
            EuvOverlayStack::clear();
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            let geometry: ThemeGeometry = tokens.get_geometry();
            for tone in tones.into_iter() {
                let color_value: SurfaceColors = EuvToast::surface_colors(palette, tone);
                let opaque_bg: Color = blend_over(color_value.get_bg(), palette.get_background());
                let ratio: f32 = contrast_ratio(color_value.get_fg(), opaque_bg);
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "EuvToast contrast {ratio:.2} < 4.5 for {scheme:?}/{mode:?}/{tone:?}"
                );
            }
            for (sel, hov) in [(false, false), (false, true), (true, false), (true, true)] {
                let (bg, fg): (Color, Color) = EuvDropdown::item_colors(palette, sel, hov);
                let base_bg: Color = if bg.get_alpha() == 0 {
                    palette.surface(SurfaceRole::Card).get_bg()
                } else {
                    bg
                };
                let opaque_bg: Color = blend_over(base_bg, palette.get_background());
                let ratio: f32 = contrast_ratio(fg, opaque_bg);
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "EuvDropdown item contrast {ratio:.2} < 4.5 for {scheme:?}/{mode:?} sel={sel} hov={hov}"
                );
            }
            let modal_open: Signal<bool> = Signal::new(true);
            let toast_vis: Signal<bool> = Signal::new(true);
            let drawer_open: Signal<bool> = Signal::new(true);
            let sheet_open: Signal<bool> = Signal::new(true);
            let pop_open: Signal<bool> = Signal::new(true);
            let dd_open: Signal<bool> = Signal::new(true);
            let dd_sel: Signal<Option<usize>> = Signal::new(Some(0));
            let notif_vis: Signal<bool> = Signal::new(true);
            let load_active: Signal<bool> = Signal::new(true);
            let modal_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let toast_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let drawer_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let sheet_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let pop_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let tip_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let dd_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let notif_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let load_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let modal_c: Rc<Cell<NodeId>> = Rc::clone(&modal_ref);
            let toast_c: Rc<Cell<NodeId>> = Rc::clone(&toast_ref);
            let drawer_c: Rc<Cell<NodeId>> = Rc::clone(&drawer_ref);
            let sheet_c: Rc<Cell<NodeId>> = Rc::clone(&sheet_ref);
            let pop_c: Rc<Cell<NodeId>> = Rc::clone(&pop_ref);
            let tip_c: Rc<Cell<NodeId>> = Rc::clone(&tip_ref);
            let dd_c: Rc<Cell<NodeId>> = Rc::clone(&dd_ref);
            let notif_c: Rc<Cell<NodeId>> = Rc::clone(&notif_ref);
            let load_c: Rc<Cell<NodeId>> = Rc::clone(&load_ref);
            let mut app: App = build_headless_app(640, 800);
            let _: NodeId = app.mount(move || {
                let m_body: NodeId = view! { text { "ModalBody" } };
                let d_body: NodeId = view! { text { "DrawerBody" } };
                let s_body: NodeId = view! { text { "SheetBody" } };
                let p_trig: NodeId = view! { text { "PopTrigger" } };
                let p_body: NodeId = view! { text { "PopBody" } };
                let t_trig: NodeId = view! { text { "TipTrigger" } };
                let mut m_id: NodeId = NodeId::default();
                let mut to_id: NodeId = NodeId::default();
                let mut dr_id: NodeId = NodeId::default();
                let mut sh_id: NodeId = NodeId::default();
                let mut po_id: NodeId = NodeId::default();
                let mut ti_id: NodeId = NodeId::default();
                let mut dd_id: NodeId = NodeId::default();
                let mut no_id: NodeId = NodeId::default();
                let mut lo_id: NodeId = NodeId::default();
                let column_quaternary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_MD))
                };
                let root: NodeId = view! {
                    column {
                        style: column_quaternary_style
                        EuvPopover {
                            open: pop_open
                            trigger: p_trig
                            content: p_body
                            tokens: tokens
                            node_ref: po_id
                        }
                        EuvTooltip {
                            text: "TooltipHint".to_string()
                            trigger: t_trig
                            always_visible(true)
                            tokens: tokens
                            node_ref: ti_id
                        }
                        EuvDropdown {
                            label: "QuickMenu".to_string()
                            items: vec!["First".to_string(), "Second".to_string(), "Third".to_string()]
                            open(dd_open)
                            selected(dd_sel)
                            tokens: tokens
                            node_ref: dd_id
                        }
                        EuvModal {
                            open: modal_open
                            title: "ModalTitle".to_string()
                            body: m_body
                            tokens: tokens
                            node_ref: m_id
                        }
                        EuvToast {
                            visible: toast_vis
                            message: "ToastMsg".to_string()
                            tone: EuvTone::Primary
                            tokens: tokens
                            node_ref: to_id
                        }
                        EuvDrawer {
                            open: drawer_open
                            title: "DrawerTitle".to_string()
                            body: d_body
                            tokens: tokens
                            node_ref: dr_id
                        }
                        EuvSheet {
                            open: sheet_open
                            title: "SheetTitle".to_string()
                            body: s_body
                            tokens: tokens
                            node_ref: sh_id
                        }
                        EuvNotification {
                            visible: notif_vis
                            title: "NotifTitle".to_string()
                            message: "NotifDetail".to_string()
                            tone: EuvTone::Success
                            tokens: tokens
                            node_ref: no_id
                        }
                        EuvLoading {
                            active: load_active
                            label: "LoadingCaption".to_string()
                            tokens: tokens
                            node_ref: lo_id
                        }
                    }
                };
                modal_c.set(m_id);
                toast_c.set(to_id);
                drawer_c.set(dr_id);
                sheet_c.set(sh_id);
                pop_c.set(po_id);
                tip_c.set(ti_id);
                dd_c.set(dd_id);
                notif_c.set(no_id);
                load_c.set(lo_id);
                root
            });
            let _: FrameStats = app.step_frame().unwrap();
            let (drawer_pill_r, sheet_pill_r): (f32, f32) = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let dr_panel: NodeId = tree.first_child(drawer_ref.get()).unwrap();
                    let dr_grab: NodeId = tree.first_child(dr_panel).unwrap();
                    let dr_pill: NodeId = tree.first_child(dr_grab).unwrap();
                    let sh_panel: NodeId = tree.first_child(sheet_ref.get()).unwrap();
                    let sh_grab: NodeId = tree.first_child(sh_panel).unwrap();
                    let sh_pill: NodeId = tree.first_child(sh_grab).unwrap();
                    (
                        tree.get_node(dr_pill)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius()
                            .get_top_left(),
                        tree.get_node(sh_pill)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius()
                            .get_top_left(),
                    )
                },
                (0.0, 0.0),
            );
            assert_eq!(drawer_pill_r, RADIUS_PILL);
            assert_eq!(sheet_pill_r, RADIUS_PILL);
            let (
                dd_trig_w,
                dd_menu_w,
                dd_menu_pad,
                dd_menu_gap,
                dd_item_r,
                dd_menu_b,
                dd_items_b,
                dd_sel_bg,
                dd_sel_fg,
            ): (f32, f32, Edges, f32, f32, Rect, Vec<Rect>, Color, Color) =
                app.get_scene().with_read(
                    |tree: &SceneTree| {
                        let ch: Vec<NodeId> = tree.children_vec(dd_ref.get());
                        let trig: NodeId = ch[0];
                        let menu: NodeId = ch[1];
                        let menu_n: &SceneNode = tree.get_node(menu).unwrap();
                        let items: Vec<NodeId> = tree.children_vec(menu);
                        let first_item: &SceneNode = tree.get_node(items[0]).unwrap();
                        let first_txt: &SceneNode =
                            tree.get_node(tree.first_child(items[0]).unwrap()).unwrap();
                        let item_rects: Vec<Rect> = items
                            .iter()
                            .map(|&id: &NodeId| {
                                tree.get_node(id).unwrap().get_layout_box().get_bounds()
                            })
                            .collect();
                        (
                            tree.get_node(trig)
                                .unwrap()
                                .get_layout_box()
                                .get_bounds()
                                .get_width(),
                            menu_n.get_layout_box().get_bounds().get_width(),
                            menu_n.style_ref().get_layout().get_padding(),
                            menu_n.style_ref().get_layout().get_row_gap(),
                            first_item
                                .style_ref()
                                .get_paint()
                                .get_radius()
                                .get_top_left(),
                            menu_n.get_layout_box().get_bounds(),
                            item_rects,
                            first_item
                                .style_ref()
                                .get_paint()
                                .background_color()
                                .unwrap_or(COLOR_TRANSPARENT),
                            first_txt.style_ref().get_text().get_color(),
                        )
                    },
                    (
                        0.0,
                        0.0,
                        Edges::all(0.0),
                        0.0,
                        0.0,
                        Rect::default(),
                        Vec::new(),
                        COLOR_TRANSPARENT,
                        COLOR_TRANSPARENT,
                    ),
                );
            assert!((dd_trig_w - dd_menu_w).abs() <= 0.5);
            assert_eq!(dd_menu_pad, Edges::all(CONTROL_INSET));
            assert_eq!(dd_menu_gap, CONTROL_INSET);
            assert_eq!(
                dd_item_r,
                concentric_radius(geometry.get_radius_md(), CONTROL_INSET)
            );
            let left_in: f32 = dd_items_b[0].get_x() - dd_menu_b.get_x();
            let right_in: f32 = dd_menu_b.right() - dd_items_b[0].right();
            let top_in: f32 = dd_items_b[0].get_y() - dd_menu_b.get_y();
            let bot_in: f32 = dd_menu_b.bottom() - dd_items_b[2].bottom();
            let gap_01: f32 = dd_items_b[1].get_y() - dd_items_b[0].bottom();
            let gap_12: f32 = dd_items_b[2].get_y() - dd_items_b[1].bottom();
            assert!((left_in - right_in).abs() <= 0.5);
            assert!((top_in - bot_in).abs() <= 0.5);
            assert!((gap_01 - CONTROL_INSET).abs() <= 0.5);
            assert!((gap_12 - CONTROL_INSET).abs() <= 0.5);
            assert!(
                contrast_ratio(dd_sel_fg, blend_over(dd_sel_bg, palette.get_background()))
                    >= CONTRAST_MIN_TEXT
            );
            let (pop_pad, pop_ov): (Edges, Overflow) = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let ch: Vec<NodeId> = tree.children_vec(pop_ref.get());
                    let lay: LayoutStyle = tree.get_node(ch[1]).unwrap().style_ref().get_layout();
                    (lay.get_padding(), lay.get_overflow())
                },
                (Edges::all(0.0), Overflow::Visible),
            );
            assert_eq!(pop_pad.get_top(), pop_pad.get_bottom());
            assert_eq!(pop_pad.get_left(), pop_pad.get_right());
            assert_eq!(pop_pad.get_top(), pop_pad.get_left());
            assert_eq!(pop_ov, Overflow::Hidden);
            let (tip_bg, tip_fg): (Color, Color) = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let ch: Vec<NodeId> = tree.children_vec(tip_ref.get());
                    let tip_n: &SceneNode = tree.get_node(ch[1]).unwrap();
                    let txt_n: &SceneNode =
                        tree.get_node(tree.first_child(ch[1]).unwrap()).unwrap();
                    (
                        tip_n
                            .style_ref()
                            .get_paint()
                            .background_color()
                            .unwrap_or(COLOR_TRANSPARENT),
                        txt_n.style_ref().get_text().get_color(),
                    )
                },
                (COLOR_TRANSPARENT, COLOR_TRANSPARENT),
            );
            assert!(
                contrast_ratio(tip_fg, blend_over(tip_bg, palette.get_background()))
                    >= CONTRAST_MIN_TEXT
            );
            let modal_dialog: NodeId = app.get_scene().with_read(
                |tree: &SceneTree| tree.first_child(modal_ref.get()).unwrap(),
                NodeId::default(),
            );
            let modal_bg: Color =
                blend_over(read_bg_color(&app, modal_dialog), palette.get_background());
            let modal_fg: Color = find_first_text_color(&app, modal_dialog, "ModalTitle");
            assert!(contrast_ratio(modal_fg, modal_bg) >= CONTRAST_MIN_TEXT);
            let toast_bg: Color = blend_over(
                read_bg_color(&app, toast_ref.get()),
                palette.get_background(),
            );
            let toast_fg: Color = find_first_text_color(&app, toast_ref.get(), "ToastMsg");
            assert!(contrast_ratio(toast_fg, toast_bg) >= CONTRAST_MIN_TEXT);
            let notif_bg: Color = blend_over(
                read_bg_color(&app, notif_ref.get()),
                palette.get_background(),
            );
            let notif_title_fg: Color = find_first_text_color(&app, notif_ref.get(), "NotifTitle");
            let notif_msg_fg: Color = find_first_text_color(&app, notif_ref.get(), "NotifDetail");
            assert!(contrast_ratio(notif_title_fg, notif_bg) >= CONTRAST_MIN_TEXT);
            assert!(contrast_ratio(notif_msg_fg, notif_bg) >= CONTRAST_MIN_TEXT);
            let load_card: NodeId = app.get_scene().with_read(
                |tree: &SceneTree| tree.first_child(load_ref.get()).unwrap(),
                NodeId::default(),
            );
            let load_bg: Color =
                blend_over(read_bg_color(&app, load_card), palette.get_background());
            let load_fg: Color = find_first_text_color(&app, load_card, "LoadingCaption");
            assert!(contrast_ratio(load_fg, load_bg) >= CONTRAST_MIN_TEXT);
        }
    }
    clear_provided_theme();
}

#[test]
fn live_theme_switch_and_interaction_have_zero_stale_colors() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    EuvOverlayStack::clear();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tokens: ThemeTokens = theme_state.current_tokens();
    let modal_open: Signal<bool> = Signal::new(true);
    let toast_vis: Signal<bool> = Signal::new(true);
    let drawer_open: Signal<bool> = Signal::new(true);
    let sheet_open: Signal<bool> = Signal::new(true);
    let pop_open: Signal<bool> = Signal::new(true);
    let dd_open: Signal<bool> = Signal::new(true);
    let dd_sel: Signal<Option<usize>> = Signal::new(None);
    let notif_vis: Signal<bool> = Signal::new(true);
    let load_active: Signal<bool> = Signal::new(true);
    let modal_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let toast_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let drawer_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sheet_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pop_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tip_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dd_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let notif_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let load_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let modal_c: Rc<Cell<NodeId>> = Rc::clone(&modal_ref);
    let toast_c: Rc<Cell<NodeId>> = Rc::clone(&toast_ref);
    let drawer_c: Rc<Cell<NodeId>> = Rc::clone(&drawer_ref);
    let sheet_c: Rc<Cell<NodeId>> = Rc::clone(&sheet_ref);
    let pop_c: Rc<Cell<NodeId>> = Rc::clone(&pop_ref);
    let tip_c: Rc<Cell<NodeId>> = Rc::clone(&tip_ref);
    let dd_c: Rc<Cell<NodeId>> = Rc::clone(&dd_ref);
    let notif_c: Rc<Cell<NodeId>> = Rc::clone(&notif_ref);
    let load_c: Rc<Cell<NodeId>> = Rc::clone(&load_ref);
    let ts_mount: UiThemeState = theme_state.clone();
    let mut app: App = build_headless_app(640, 800);
    let _: NodeId = app.mount(move || {
        provide_theme(ts_mount);
        let m_body: NodeId = view! { text { "Body" } };
        let d_body: NodeId = view! { text { "Body" } };
        let s_body: NodeId = view! { text { "Body" } };
        let p_trig: NodeId = view! { text { "Pop" } };
        let p_body: NodeId = view! { text { "PopContent" } };
        let t_trig: NodeId = view! { text { "Tip" } };
        let mut m_id: NodeId = NodeId::default();
        let mut to_id: NodeId = NodeId::default();
        let mut dr_id: NodeId = NodeId::default();
        let mut sh_id: NodeId = NodeId::default();
        let mut po_id: NodeId = NodeId::default();
        let mut ti_id: NodeId = NodeId::default();
        let mut dd_id: NodeId = NodeId::default();
        let mut no_id: NodeId = NodeId::default();
        let mut lo_id: NodeId = NodeId::default();
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let root: NodeId = view! {
            column {
                style: column_tertiary_style
                EuvDropdown {
                    label: "Actions".to_string()
                    items: vec!["Alpha".to_string(), "Beta".to_string()]
                    open(dd_open)
                    selected(dd_sel)
                    tokens: init_tokens
                    node_ref: dd_id
                }
                EuvPopover {
                    open: pop_open
                    trigger: p_trig
                    content: p_body
                    tokens: init_tokens
                    node_ref: po_id
                }
                EuvTooltip {
                    text: "TipLabel".to_string()
                    trigger: t_trig
                    always_visible(true)
                    tokens: init_tokens
                    node_ref: ti_id
                }
                EuvModal {
                    open: modal_open
                    title: "LiveModal".to_string()
                    body: m_body
                    tokens: init_tokens
                    node_ref: m_id
                }
                EuvToast {
                    visible: toast_vis
                    message: "LiveToast".to_string()
                    tone: EuvTone::Warning
                    tokens: init_tokens
                    node_ref: to_id
                }
                EuvDrawer {
                    open: drawer_open
                    title: "LiveDrawer".to_string()
                    body: d_body
                    tokens: init_tokens
                    node_ref: dr_id
                }
                EuvSheet {
                    open: sheet_open
                    title: "LiveSheet".to_string()
                    body: s_body
                    tokens: init_tokens
                    node_ref: sh_id
                }
                EuvNotification {
                    visible: notif_vis
                    title: "LiveNotif".to_string()
                    message: "LiveNotifMsg".to_string()
                    tone: EuvTone::Destructive
                    tokens: init_tokens
                    node_ref: no_id
                }
                EuvLoading {
                    active: load_active
                    label: "LiveLoad".to_string()
                    tokens: init_tokens
                    node_ref: lo_id
                }
            }
        };
        modal_c.set(m_id);
        toast_c.set(to_id);
        drawer_c.set(dr_id);
        sheet_c.set(sh_id);
        pop_c.set(po_id);
        tip_c.set(ti_id);
        dd_c.set(dd_id);
        notif_c.set(no_id);
        load_c.set(lo_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let targets: [(DesignScheme, ThemeMode); 3] = [
        (DesignScheme::Stripe, ThemeMode::Dark),
        (DesignScheme::Cupertino, ThemeMode::Light),
        (DesignScheme::Linear, ThemeMode::Dark),
    ];
    for (scheme, mode) in targets.into_iter() {
        theme_state.select_scheme(scheme);
        let _: bool = theme_state.get_mode().set_if_changed(mode);
        let _: FrameStats = app.step_frame().unwrap();
        let live_p: ThemePalette = ThemeTokens::resolve(scheme, mode).get_palette();
        let card_s: SurfaceColors = live_p.surface(SurfaceRole::Card);
        let modal_dialog: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| tree.first_child(modal_ref.get()).unwrap(),
            NodeId::default(),
        );
        assert_eq!(read_bg_color(&app, modal_ref.get()), live_p.get_overlay());
        assert_eq!(read_bg_color(&app, modal_dialog), card_s.get_bg());
        assert_eq!(
            find_first_text_color(&app, modal_dialog, "LiveModal"),
            card_s.get_fg()
        );
        let toast_s: SurfaceColors = EuvToast::surface_colors(live_p, EuvTone::Warning);
        assert_eq!(read_bg_color(&app, toast_ref.get()), toast_s.get_bg());
        assert_eq!(
            find_first_text_color(&app, toast_ref.get(), "LiveToast"),
            toast_s.get_fg()
        );
        let dr_panel: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| tree.first_child(drawer_ref.get()).unwrap(),
            NodeId::default(),
        );
        assert_eq!(read_bg_color(&app, dr_panel), card_s.get_bg());
        assert_eq!(
            find_first_text_color(&app, dr_panel, "LiveDrawer"),
            card_s.get_fg()
        );
        let sh_panel: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| tree.first_child(sheet_ref.get()).unwrap(),
            NodeId::default(),
        );
        assert_eq!(read_bg_color(&app, sh_panel), card_s.get_bg());
        assert_eq!(
            find_first_text_color(&app, sh_panel, "LiveSheet"),
            card_s.get_fg()
        );
        let pop_card: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| tree.children_vec(pop_ref.get())[1],
            NodeId::default(),
        );
        assert_eq!(read_bg_color(&app, pop_card), card_s.get_bg());
        let (exp_tip_bg, exp_tip_fg): (Color, Color) = EuvTooltip::tip_colors(live_p);
        let tip_node: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| tree.children_vec(tip_ref.get())[1],
            NodeId::default(),
        );
        assert_eq!(read_bg_color(&app, tip_node), exp_tip_bg);
        assert_eq!(
            find_first_text_color(&app, tip_node, "TipLabel"),
            exp_tip_fg
        );
        let (exp_nt_fg, exp_nm_fg): (Color, Color) = EuvNotification::text_colors(live_p);
        assert_eq!(read_bg_color(&app, notif_ref.get()), card_s.get_bg());
        assert_eq!(
            find_first_text_color(&app, notif_ref.get(), "LiveNotif"),
            exp_nt_fg
        );
        assert_eq!(
            find_first_text_color(&app, notif_ref.get(), "LiveNotifMsg"),
            exp_nm_fg
        );
        let load_card: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| tree.first_child(load_ref.get()).unwrap(),
            NodeId::default(),
        );
        assert_eq!(read_bg_color(&app, load_ref.get()), live_p.get_overlay());
        assert_eq!(read_bg_color(&app, load_card), card_s.get_bg());
        assert_eq!(
            find_first_text_color(&app, load_card, "LiveLoad"),
            card_s.get_fg()
        );
        let _: bool = modal_open.set_if_changed(false);
        let _: bool = drawer_open.set_if_changed(false);
        let _: bool = sheet_open.set_if_changed(false);
        let _: bool = notif_vis.set_if_changed(false);
        let _: bool = load_active.set_if_changed(false);
        step_frames(&mut app, 18);
        let (item0, item1): (NodeId, NodeId) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let menu: NodeId = tree.children_vec(dd_ref.get())[1];
                let items: Vec<NodeId> = tree.children_vec(menu);
                (items[0], items[1])
            },
            (NodeId::default(), NodeId::default()),
        );
        let wid: WindowId = app.get_window_state().get_id();
        let pt0: Point = node_center(&app, item0);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(pt0.get_x(), pt0.get_y()),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let (exp_hov_bg, exp_hov_fg): (Color, Color) =
            EuvDropdown::item_colors(live_p, false, true);
        if dd_sel.get_untracked() != Some(0) {
            assert_eq!(read_bg_color(&app, item0), exp_hov_bg);
            assert_eq!(find_first_text_color(&app, item0, "Alpha"), exp_hov_fg);
            assert!(
                contrast_ratio(exp_hov_fg, blend_over(exp_hov_bg, live_p.get_background()))
                    >= CONTRAST_MIN_TEXT
            );
        }
        let _: bool = dd_sel.set(Some(1));
        let _: FrameStats = app.step_frame().unwrap();
        let (exp_sel_bg, exp_sel_fg): (Color, Color) =
            EuvDropdown::item_colors(live_p, true, false);
        assert_eq!(read_bg_color(&app, item1), exp_sel_bg);
        assert_eq!(find_first_text_color(&app, item1, "Beta"), exp_sel_fg);
        assert!(
            contrast_ratio(exp_sel_fg, blend_over(exp_sel_bg, live_p.get_background()))
                >= CONTRAST_MIN_TEXT
        );
        let _: bool = modal_open.set_if_changed(true);
        let _: bool = drawer_open.set_if_changed(true);
        let _: bool = sheet_open.set_if_changed(true);
        let _: bool = notif_vis.set_if_changed(true);
        let _: bool = load_active.set_if_changed(true);
        step_frames(&mut app, 18);
    }
    clear_provided_theme();
}

#[test]
fn overlays_symmetric_animated_close_mid_exit_reopen_and_dismissal() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    EuvOverlayStack::clear();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let router: EuvRouter = EuvRouter::new("/home")
        .route("/home", "Home", move |_: &EuvRouteMatch| {
            view! { text { "Home" } }
        })
        .route("/detail", "Detail", move |_: &EuvRouteMatch| {
            view! { text { "Detail" } }
        });
    router.push("/detail");
    let modal_open: Signal<bool> = Signal::new(false);
    let toast_vis: Signal<bool> = Signal::new(false);
    let drawer_open: Signal<bool> = Signal::new(false);
    let sheet_open: Signal<bool> = Signal::new(false);
    let pop_open: Signal<bool> = Signal::new(false);
    let dd_open: Signal<bool> = Signal::new(false);
    let notif_vis: Signal<bool> = Signal::new(false);
    let load_active: Signal<bool> = Signal::new(false);
    let modal_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let toast_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let drawer_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sheet_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pop_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dd_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let notif_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let load_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let modal_c: Rc<Cell<NodeId>> = Rc::clone(&modal_ref);
    let toast_c: Rc<Cell<NodeId>> = Rc::clone(&toast_ref);
    let drawer_c: Rc<Cell<NodeId>> = Rc::clone(&drawer_ref);
    let sheet_c: Rc<Cell<NodeId>> = Rc::clone(&sheet_ref);
    let pop_c: Rc<Cell<NodeId>> = Rc::clone(&pop_ref);
    let dd_c: Rc<Cell<NodeId>> = Rc::clone(&dd_ref);
    let notif_c: Rc<Cell<NodeId>> = Rc::clone(&notif_ref);
    let load_c: Rc<Cell<NodeId>> = Rc::clone(&load_ref);
    let router_m: EuvRouter = router.clone();
    let mut app: App = build_headless_app(480, 720);
    let _: NodeId = app.mount(move || {
        let outlet: NodeId = router_m
            .outlet(|_: &EuvRouteMatch| view! { text { "Fallback" } })
            .mount();
        let m_body: NodeId = view! { text { "MBody" } };
        let d_body: NodeId = view! { text { "DBody" } };
        let s_body: NodeId = view! { text { "SBody" } };
        let p_trig: NodeId = view! {
            EuvButton {
                label: "PopTrig".to_string()
                tokens: tokens
            }
        };
        let p_body: NodeId = view! { text { "PBody" } };
        let mut m_id: NodeId = NodeId::default();
        let mut to_id: NodeId = NodeId::default();
        let mut dr_id: NodeId = NodeId::default();
        let mut sh_id: NodeId = NodeId::default();
        let mut po_id: NodeId = NodeId::default();
        let mut dd_id: NodeId = NodeId::default();
        let mut no_id: NodeId = NodeId::default();
        let mut lo_id: NodeId = NodeId::default();
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let root: NodeId = view! {
            column {
                style: column_secondary_style
                { outlet }
                EuvPopover {
                    open: pop_open
                    trigger: p_trig
                    content: p_body
                    tokens: tokens
                    node_ref: po_id
                }
                EuvDropdown {
                    label: "DropTrig".to_string()
                    items: vec!["One".to_string(), "Two".to_string()]
                    open(dd_open)
                    tokens: tokens
                    node_ref: dd_id
                }
                EuvModal {
                    open: modal_open
                    title: "M".to_string()
                    body: m_body
                    tokens: tokens
                    node_ref: m_id
                }
                EuvToast {
                    visible: toast_vis
                    message: "T".to_string()
                    tone: EuvTone::Primary
                    tokens: tokens
                    node_ref: to_id
                }
                EuvDrawer {
                    open: drawer_open
                    title: "D".to_string()
                    body: d_body
                    tokens: tokens
                    node_ref: dr_id
                }
                EuvSheet {
                    open: sheet_open
                    title: "S".to_string()
                    body: s_body
                    tokens: tokens
                    node_ref: sh_id
                }
                EuvNotification {
                    visible: notif_vis
                    title: "N".to_string()
                    message: "Msg".to_string()
                    tokens: tokens
                    node_ref: no_id
                }
                EuvLoading {
                    active: load_active
                    label: "Wait".to_string()
                    tokens: tokens
                    node_ref: lo_id
                }
            }
        };
        modal_c.set(m_id);
        toast_c.set(to_id);
        drawer_c.set(dr_id);
        sheet_c.set(sh_id);
        pop_c.set(po_id);
        dd_c.set(dd_id);
        notif_c.set(no_id);
        load_c.set(lo_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let pop_card: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(pop_ref.get())[1],
        NodeId::default(),
    );
    let dd_menu: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(dd_ref.get())[1],
        NodeId::default(),
    );
    let animated_cases: [(Signal<bool>, NodeId, bool); 8] = [
        (modal_open, modal_ref.get(), true),
        (toast_vis, toast_ref.get(), false),
        (drawer_open, drawer_ref.get(), true),
        (sheet_open, sheet_ref.get(), true),
        (pop_open, pop_card, true),
        (dd_open, dd_menu, true),
        (notif_vis, notif_ref.get(), true),
        (load_active, load_ref.get(), true),
    ];
    for (sig, node, expect_auto_pe) in animated_cases.into_iter() {
        let _: bool = sig.set(true);
        step_frames(&mut app, 25);
        let (d_open, pe_open, op_open, _, _): (Display, PointerEvents, f32, f32, f32) =
            read_display_pe_op_tx_ty(&app, node);
        assert_eq!(d_open, Display::Flex);
        if expect_auto_pe {
            assert_eq!(pe_open, PointerEvents::Auto);
        }
        assert!((op_open - 1.0).abs() < 0.02);
        let _: bool = sig.set(false);
        let (d_immed, pe_immed, _, _, _): (Display, PointerEvents, f32, f32, f32) =
            read_display_pe_op_tx_ty(&app, node);
        assert_eq!(d_immed, Display::Flex);
        assert_eq!(pe_immed, PointerEvents::None);
        step_frames(&mut app, 3);
        let (d_mid, pe_mid, op_mid, _, _): (Display, PointerEvents, f32, f32, f32) =
            read_display_pe_op_tx_ty(&app, node);
        assert_eq!(d_mid, Display::Flex);
        assert_eq!(pe_mid, PointerEvents::None);
        assert!(op_mid > 0.01 && op_mid < 0.99);
        let _: bool = sig.set(true);
        let (d_re, pe_re, _, _, _): (Display, PointerEvents, f32, f32, f32) =
            read_display_pe_op_tx_ty(&app, node);
        assert_eq!(d_re, Display::Flex);
        if expect_auto_pe {
            assert_eq!(pe_re, PointerEvents::Auto);
        }
        step_frames(&mut app, 25);
        let (d_settle, _, op_settle, _, _): (Display, PointerEvents, f32, f32, f32) =
            read_display_pe_op_tx_ty(&app, node);
        assert_eq!(d_settle, Display::Flex);
        assert!((op_settle - 1.0).abs() < 0.02);
        let _: bool = sig.set(false);
        step_frames(&mut app, 25);
        let (d_done, pe_done, _, _, _): (Display, PointerEvents, f32, f32, f32) =
            read_display_pe_op_tx_ty(&app, node);
        assert_eq!(d_done, Display::None);
        assert_eq!(pe_done, PointerEvents::None);
    }
    let _: bool = modal_open.set(true);
    step_frames(&mut app, 25);
    let modal_dialog: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(modal_ref.get()).unwrap(),
        NodeId::default(),
    );
    let modal_dialog_pt: Point = node_center(&app, modal_dialog);
    dispatch_click(&mut app, modal_dialog_pt);
    assert!(modal_open.get_untracked());
    dispatch_click(&mut app, Point::new(4.0, 4.0));
    assert!(!modal_open.get_untracked());
    step_frames(&mut app, 25);
    let _: bool = modal_open.set(true);
    let _: bool = drawer_open.set(true);
    step_frames(&mut app, 25);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    assert!(!modal_open.get_untracked());
    assert!(drawer_open.get_untracked());
    assert_eq!(router.get_current_path().get_untracked(), "/detail");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    assert!(!drawer_open.get_untracked());
    assert_eq!(router.get_current_path().get_untracked(), "/detail");
    step_frames(&mut app, 25);
    let _: bool = load_active.set(true);
    step_frames(&mut app, 20);
    let load_card: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(load_ref.get()).unwrap(),
        NodeId::default(),
    );
    let load_card_pt: Point = node_center(&app, load_card);
    dispatch_click(&mut app, load_card_pt);
    assert!(load_active.get_untracked());
    dispatch_click(&mut app, Point::new(4.0, 4.0));
    assert!(!load_active.get_untracked());
    step_frames(&mut app, 20);
}

#[test]
fn drawer_and_sheet_drag_to_close_animates_from_live_offset_zero_overshoot() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    EuvOverlayStack::clear();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let drawer_open: Signal<bool> = Signal::new(true);
    let sheet_open: Signal<bool> = Signal::new(false);
    let drawer_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sheet_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let drawer_c: Rc<Cell<NodeId>> = Rc::clone(&drawer_ref);
    let sheet_c: Rc<Cell<NodeId>> = Rc::clone(&sheet_ref);
    let mut app: App = build_headless_app(420, 760);
    let _: NodeId = app.mount(move || {
        let d_body: NodeId = view! { text { "DrawerBody" } };
        let s_body: NodeId = view! { text { "SheetBody" } };
        let mut dr_id: NodeId = NodeId::default();
        let mut sh_id: NodeId = NodeId::default();
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        let root: NodeId = view! {
            column {
                style: column_style
                EuvDrawer {
                    open: drawer_open
                    title: "DragDrawer".to_string()
                    body: d_body
                    tokens: tokens
                    node_ref: dr_id
                }
                EuvSheet {
                    open: sheet_open
                    title: "DragSheet".to_string()
                    body: s_body
                    tokens: tokens
                    node_ref: sh_id
                }
            }
        };
        drawer_c.set(dr_id);
        sheet_c.set(sh_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (dr_panel, dr_grabber): (NodeId, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let panel: NodeId = tree.first_child(drawer_ref.get()).unwrap();
            let grabber: NodeId = tree.first_child(panel).unwrap();
            (panel, grabber)
        },
        (NodeId::default(), NodeId::default()),
    );
    let dr_panel_w: f32 = node_bounds(&app, dr_panel).get_width();
    let dr_grab_pt: Point = node_center(&app, dr_grabber);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(dr_grab_pt.get_x(), dr_grab_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(dr_grab_pt.get_x() + 90.0, dr_grab_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (_, _, _, dr_live_tx, _): (Display, PointerEvents, f32, f32, f32) =
        read_display_pe_op_tx_ty(&app, dr_panel);
    assert!(dr_live_tx >= 80.0);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(dr_grab_pt.get_x() + 90.0, dr_grab_pt.get_y()),
    ));
    assert!(!drawer_open.get_untracked());
    let (dr_d0, dr_pe0, _, _, _): (Display, PointerEvents, f32, f32, f32) =
        read_display_pe_op_tx_ty(&app, drawer_ref.get());
    assert_eq!(dr_d0, Display::Flex);
    assert_eq!(dr_pe0, PointerEvents::None);
    let (_, _, _, mut prev_tx, _): (Display, PointerEvents, f32, f32, f32) =
        read_display_pe_op_tx_ty(&app, dr_panel);
    assert!(prev_tx >= 80.0);
    for _ in 0..16 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let (_, _, _, next_tx, _): (Display, PointerEvents, f32, f32, f32) =
            read_display_pe_op_tx_ty(&app, dr_panel);
        assert!(next_tx >= prev_tx - 0.1);
        assert!(next_tx <= dr_panel_w + 0.5);
        prev_tx = next_tx;
    }
    let (dr_df, dr_pef, _, _, _): (Display, PointerEvents, f32, f32, f32) =
        read_display_pe_op_tx_ty(&app, drawer_ref.get());
    assert_eq!(dr_df, Display::None);
    assert_eq!(dr_pef, PointerEvents::None);
    let _: bool = sheet_open.set(true);
    step_frames(&mut app, 20);
    let (sh_panel, sh_grabber): (NodeId, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let panel: NodeId = tree.first_child(sheet_ref.get()).unwrap();
            let grabber: NodeId = tree.first_child(panel).unwrap();
            (panel, grabber)
        },
        (NodeId::default(), NodeId::default()),
    );
    let sh_panel_h: f32 = node_bounds(&app, sh_panel).get_height();
    let sh_grab_pt: Point = node_center(&app, sh_grabber);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(sh_grab_pt.get_x(), sh_grab_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(sh_grab_pt.get_x(), sh_grab_pt.get_y() + 90.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (_, _, _, _, sh_live_ty): (Display, PointerEvents, f32, f32, f32) =
        read_display_pe_op_tx_ty(&app, sh_panel);
    assert!(sh_live_ty >= 80.0);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(sh_grab_pt.get_x(), sh_grab_pt.get_y() + 90.0),
    ));
    assert!(!sheet_open.get_untracked());
    let (sh_d0, sh_pe0, _, _, _): (Display, PointerEvents, f32, f32, f32) =
        read_display_pe_op_tx_ty(&app, sheet_ref.get());
    assert_eq!(sh_d0, Display::Flex);
    assert_eq!(sh_pe0, PointerEvents::None);
    let (_, _, _, _, mut prev_ty): (Display, PointerEvents, f32, f32, f32) =
        read_display_pe_op_tx_ty(&app, sh_panel);
    assert!(prev_ty >= 80.0);
    for _ in 0..16 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let (_, _, _, _, next_ty): (Display, PointerEvents, f32, f32, f32) =
            read_display_pe_op_tx_ty(&app, sh_panel);
        assert!(next_ty >= prev_ty - 0.1);
        assert!(next_ty <= sh_panel_h + 0.5);
        prev_ty = next_ty;
    }
    let (sh_df, sh_pef, _, _, _): (Display, PointerEvents, f32, f32, f32) =
        read_display_pe_op_tx_ty(&app, sheet_ref.get());
    assert_eq!(sh_df, Display::None);
    assert_eq!(sh_pef, PointerEvents::None);
}

#[test]
fn text_select_mode_defaults_disabled_on_components_and_code_block_supports_partial_multi_line_copy()
 {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let sample_code: String =
        "pub fn add(lhs: i32, rhs: i32) -> i32 {\n    let sum: i32 = lhs + rhs;\n    sum\n}"
            .to_string();
    let sample_md: String =
        "# Default Heading\n\nDefault paragraph body.\n\n> Default quote line\n\n- Default list item\n\n| ColA | ColB |\n| --- | --- |\n| ValA | ValB |\n\n```rust\nlet embedded_code = 7;\n```"
            .to_string();
    let copied_text: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let copied_c: Rc<RefCell<String>> = Rc::clone(&copied_text);
    let mut app: App = build_headless_app(720, 960);
    let code_clone: String = sample_code.clone();
    let _: NodeId = app.mount(move || {
        let on_copy_cb = move |text_value: &str| {
            *copied_c.borrow_mut() = text_value.to_string();
        };
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let euv_card_style: Style = style! {
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        view! {
            scroll {
                style: scroll_style
                EuvCodeBlock {
                    code: code_clone
                    tokens: tokens
                    language: "rust"
                    filename: "math.rs"
                    line_numbers: true
                    selectable: true
                    on_copy: on_copy_cb
                }
                EuvCard {
                    title: "DefaultCardTitle".to_string()
                    tokens: tokens
                    EuvAlert {
                        title: "DefaultAlertTitle".to_string()
                        description: "DefaultAlertDesc".to_string()
                        tone: EuvTone::Primary
                        tokens: tokens
                    }
                    EuvTable {
                        headers: vec!["Key".to_string(), "Val".to_string()]
                        rows: vec![vec!["DefaultCellKey".to_string(), "DefaultCellVal".to_string()]]
                        tokens: tokens
                    }
                }
                EuvCard {
                    title: "OptInCardTitle".to_string()
                    tokens: tokens
                    style: euv_card_style
                    EuvTable {
                        headers: vec!["OptK".to_string()]
                        rows: vec![vec!["OptInTableVal".to_string()]]
                        tokens: tokens
                        style: euv_card_style
                    }
                }
                EuvMarkdown {
                    source: sample_md
                    code_selectable: true
                    tokens: tokens
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (modes, tok_add, tok_sum, copy_btn): (
        [TextSelectMode; 9],
        Option<Rect>,
        Option<Rect>,
        Option<Point>,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut matrix_elems: [TextSelectMode; 9] = [
                TextSelectMode::SelectAndCopy,
                TextSelectMode::SelectAndCopy,
                TextSelectMode::SelectAndCopy,
                TextSelectMode::SelectAndCopy,
                TextSelectMode::None,
                TextSelectMode::None,
                TextSelectMode::None,
                TextSelectMode::SelectAndCopy,
                TextSelectMode::SelectAndCopy,
            ];
            let mut tok_add: Option<Rect> = None;
            let mut tok_sum: Option<Rect> = None;
            let mut copy_btn: Option<Point> = None;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if let Some(a11y) = item_count.a11y_props_ref()
                    && a11y.get_label() == "Copy"
                    && copy_btn.is_none()
                    && let Some(blue_val) = tree.node_screen_bounds(nid)
                {
                    copy_btn = Some(Point::new(
                        blue_val.get_x() + blue_val.get_width() * 0.5,
                        blue_val.get_y() + blue_val.get_height() * 0.5,
                    ));
                }
                if let NodeKind::Text(blend_factor) = item_count.get_kind() {
                    let mode: TextSelectMode = tree.effective_text_select_mode(nid);
                    match blend_factor.as_str() {
                        "DefaultCardTitle" => matrix_elems[0] = mode,
                        "DefaultAlertDesc" => matrix_elems[1] = mode,
                        "DefaultCellKey" => matrix_elems[2] = mode,
                        "Default paragraph body." => matrix_elems[3] = mode,
                        "OptInCardTitle" => matrix_elems[5] = mode,
                        "OptInTableVal" => matrix_elems[6] = mode,
                        "DefaultAlertTitle" => matrix_elems[7] = mode,
                        "1" if matrix_elems[8] == TextSelectMode::SelectAndCopy => {
                            matrix_elems[8] = mode
                        }
                        _ => {}
                    }
                    if blend_factor.contains("embedded_code") {
                        matrix_elems[4] = mode;
                    }
                    if blend_factor == "add"
                        && tok_add.is_none()
                        && mode == TextSelectMode::SelectAndCopy
                    {
                        tok_add = tree.node_screen_bounds(nid);
                    }
                    if blend_factor.contains("lhs") && tok_sum.is_none() && tok_add.is_some() {
                        let b_opt: Option<Rect> = tree.node_screen_bounds(nid);
                        if let (Some(add_r), Some(byte_val)) = (tok_add, b_opt)
                            && byte_val.get_y() > add_r.get_y() + 8.0
                        {
                            tok_sum = Some(byte_val);
                        }
                    }
                }
            }
            (matrix_elems, tok_add, tok_sum, copy_btn)
        },
        (
            [
                TextSelectMode::SelectAndCopy,
                TextSelectMode::SelectAndCopy,
                TextSelectMode::SelectAndCopy,
                TextSelectMode::SelectAndCopy,
                TextSelectMode::None,
                TextSelectMode::None,
                TextSelectMode::None,
                TextSelectMode::SelectAndCopy,
                TextSelectMode::SelectAndCopy,
            ],
            None,
            None,
            None,
        ),
    );
    assert_eq!(modes[0], TextSelectMode::None);
    assert_eq!(modes[1], TextSelectMode::None);
    assert_eq!(modes[2], TextSelectMode::None);
    assert_eq!(modes[3], TextSelectMode::None);
    assert_eq!(modes[4], TextSelectMode::SelectAndCopy);
    assert_eq!(modes[5], TextSelectMode::SelectAndCopy);
    assert_eq!(modes[6], TextSelectMode::SelectAndCopy);
    assert_eq!(modes[7], TextSelectMode::None);
    assert_eq!(modes[8], TextSelectMode::None);
    let add_rect: Rect = tok_add.expect("code token 'add' must exist");
    let sum_rect: Rect = tok_sum.expect("line 2 code token 'lhs' must exist");
    let cp_pt: Point = copy_btn.expect("code block copy button must exist");
    let wid: WindowId = app.get_window_state().get_id();
    let no_mods: Modifiers = Modifiers::default();
    let cmd_mods: Modifiers = Modifiers::new(false, false, false, true);
    let start_pt: Point = Point::new(
        add_rect.get_x() + 0.5,
        add_rect.get_y() + add_rect.get_height() * 0.5,
    );
    let end_pt: Point = Point::new(
        sum_rect.right() - 0.5,
        sum_rect.get_y() + sum_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            start_pt,
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            end_pt,
            PointerButton::Primary,
            1.0,
            no_mods,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            end_pt,
            PointerButton::Primary,
            0.0,
            no_mods,
        ),
    ));
    let selected_code: String = app
        .get_scene()
        .get_selected_text()
        .expect("partial multi-line drag in EuvCodeBlock must select text");
    assert!(selected_code.contains("add"));
    assert!(selected_code.contains('\n'));
    assert!(selected_code.contains("let sum"));
    assert!(selected_code.len() < sample_code.len());
    assert!(!selected_code.contains("\n2"));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('c'), cmd_mods, false),
    ));
    assert_eq!(
        app.read_clipboard().as_deref(),
        Some(selected_code.as_str())
    );
    dispatch_click(&mut app, cp_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(copied_text.borrow().as_str(), selected_code.as_str());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, no_mods, false),
    ));
    assert_eq!(app.get_scene().get_selected_text(), None);
    dispatch_click(&mut app, cp_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(copied_text.borrow().as_str(), sample_code.as_str());
}

#[test]
fn streaming_markdown_and_chat_message_text_select_prop_forwards_to_prose_and_code_blocks() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(960, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let user_sig: Signal<String> = Signal::new("User selectable body".to_string());
    let assist_sig: Signal<String> = Signal::new(
        "Assistant selectable prose\n\n```rust\nfn native_select_probe() -> i32 { 7 }\n```"
            .to_string(),
    );
    let smd_off_sig: Signal<String> = Signal::new("Non-selectable streaming prose".to_string());
    let smd_on_sig: Signal<String> = Signal::new("Selectable streaming prose".to_string());
    let chat_off_sig: Signal<String> = Signal::new("Locked chat body".to_string());
    let stream_false: Signal<bool> = Signal::new(false);
    let _: NodeId = app.mount(move || {
        let root_st: Style = style! {
            Width::Size(Length::Number(960.0))
            Height::Size(Length::Number(720.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(tokens.get_palette().get_background())
        };
        let user_msg: NodeId = EuvChatMessage::new(ChatRole::User, user_sig, stream_false, tokens)
            .author("You")
            .timestamp("10:00")
            .selectable(true)
            .mount();
        let assist_msg: NodeId =
            EuvChatMessage::new(ChatRole::Assistant, assist_sig, stream_false, tokens)
                .author("BotAuthor")
                .timestamp("10:01")
                .text_select(TextSelectMode::SelectAndCopy)
                .mount();
        let smd_off: NodeId = EuvStreamingMarkdown::new(smd_off_sig, stream_false, tokens)
            .selectable(false)
            .mount();
        let smd_on: NodeId = EuvStreamingMarkdown::new(smd_on_sig, stream_false, tokens)
            .selectable(true)
            .mount();
        let chat_off: NodeId =
            EuvChatMessage::new(ChatRole::User, chat_off_sig, stream_false, tokens)
                .selectable(false)
                .mount();
        view! {
            column {
                style: root_st
                { user_msg }
                { assist_msg }
                { smd_off }
                { smd_on }
                { chat_off }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let find_mode: fn(&SceneTree, &str) -> Option<TextSelectMode> =
        |tree: &SceneTree, needle: &str| -> Option<TextSelectMode> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.contains(needle)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    return Some(tree.effective_text_select_mode(nid));
                }
            }
            None
        };
    let [
        user_m,
        assist_m,
        code_m,
        ts_m,
        author_m,
        off_m,
        on_m,
        chat_off_m,
    ]: [Option<TextSelectMode>; 8] = app.get_scene().with_read(
        |tree: &SceneTree| {
            [
                find_mode(tree, "User selectable body"),
                find_mode(tree, "Assistant selectable prose"),
                find_mode(tree, "native_select_probe"),
                find_mode(tree, "10:00"),
                find_mode(tree, "BotAuthor"),
                find_mode(tree, "Non-selectable streaming prose"),
                find_mode(tree, "Selectable streaming prose"),
                find_mode(tree, "Locked chat body"),
            ]
        },
        [None; 8],
    );
    assert_eq!(user_m, Some(TextSelectMode::SelectAndCopy));
    assert_eq!(assist_m, Some(TextSelectMode::SelectAndCopy));
    assert_eq!(code_m, Some(TextSelectMode::SelectAndCopy));
    assert_eq!(ts_m, Some(TextSelectMode::None));
    assert_eq!(author_m, Some(TextSelectMode::None));
    assert_eq!(off_m, Some(TextSelectMode::None));
    assert_eq!(on_m, Some(TextSelectMode::SelectAndCopy));
    assert_eq!(chat_off_m, Some(TextSelectMode::None));
    ReactiveRuntime::reset();
}
