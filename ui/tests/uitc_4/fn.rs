use super::*;

fn headless_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).unwrap()
}

fn tick_and_step(app: &mut App, total_dt: f32) {
    let steps: usize = ((total_dt / 0.05).ceil() as usize).max(1);
    let step_dt: f32 = total_dt / (steps as f32);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            for _ in 0..steps {
                let _: bool = tree.tick_transitions(step_dt);
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
}

fn collect_descendants(tree: &SceneTree, root: NodeId, out: &mut Vec<NodeId>) {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(cur) = stack.pop() {
        out.push(cur);
        for ch in tree.children_iter(cur).rev() {
            stack.push(ch);
        }
    }
}

fn node_bounds(app: &App, node: NodeId) -> Rect {
    app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(node).unwrap_or_default(),
        Rect::default(),
    )
}

fn subtree_has_pill_radius(tree: &SceneTree, root: NodeId) -> bool {
    let mut nodes: Vec<NodeId> = Vec::new();
    collect_descendants(tree, root, &mut nodes);
    nodes.into_iter().any(|nid: NodeId| {
        tree.get_node(nid)
            .map(|scene_node: &SceneNode| {
                (scene_node
                    .style_ref()
                    .get_paint()
                    .get_radius()
                    .get_top_left()
                    - RADIUS_PILL)
                    .abs()
                    < 0.01
            })
            .unwrap_or(false)
    })
}

fn node_bg_color(tree: &SceneTree, nid: NodeId) -> Option<Color> {
    tree.get_node(nid)
        .and_then(|scene_node: &SceneNode| scene_node.style_ref().get_paint().background_color())
}

fn node_text_color(tree: &SceneTree, nid: NodeId) -> Color {
    tree.get_node(nid)
        .map(|scene_node: &SceneNode| scene_node.style_ref().get_text().get_color())
        .unwrap_or(COLOR_TRANSPARENT)
}

fn assert_equal_inset_row(app: &App, container_id: NodeId, name: &str) {
    let (outer_b, c0_b, c1_b, outer_r, inner_r): (Rect, Rect, Rect, f32, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(container_id);
                let outer_n: &SceneNode = tree.get_node(container_id).unwrap();
                let inner_n: &SceneNode = tree.get_node(kids[0]).unwrap();
                (
                    tree.node_screen_bounds(container_id).unwrap_or_default(),
                    tree.node_screen_bounds(kids[0]).unwrap_or_default(),
                    tree.node_screen_bounds(kids[1]).unwrap_or_default(),
                    outer_n.style_ref().get_paint().get_radius().get_top_left(),
                    inner_n.style_ref().get_paint().get_radius().get_top_left(),
                )
            },
            (Rect::default(), Rect::default(), Rect::default(), 0.0, 0.0),
        );
    let top_inset: f32 = c0_b.get_y() - outer_b.get_y();
    let bottom_inset: f32 = outer_b.bottom() - c0_b.bottom();
    let left_inset: f32 = c0_b.get_x() - outer_b.get_x();
    let gap_x: f32 = c1_b.get_x() - c0_b.right();
    assert!(
        (top_inset - bottom_inset).abs() <= 0.5,
        "{name}: asymmetric top/bottom inset ({top_inset} vs {bottom_inset})"
    );
    assert!(
        (left_inset - top_inset).abs() <= 0.5,
        "{name}: asymmetric left/top inset ({left_inset} vs {top_inset})"
    );
    assert!(
        (gap_x - CONTROL_INSET).abs() <= 0.5,
        "{name}: gap {gap_x} != CONTROL_INSET"
    );
    assert!(
        inner_r <= outer_r - CONTROL_INSET + 0.01,
        "{name}: inner radius {inner_r} not concentric with outer {outer_r}"
    );
}

fn data_table_first_col_names(app: &App, tbl_node: NodeId) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let tbl_scroll: NodeId = tree.children_vec(tbl_node)[1];
            let tbl_box: NodeId = tree.children_vec(tbl_scroll)[0];
            let rows: Vec<NodeId> = tree.children_vec(tbl_box);
            rows.into_iter()
                .skip(1)
                .map(|rid: NodeId| {
                    let cell0: NodeId = tree.children_vec(rid)[0];
                    let txt0: NodeId = tree.children_vec(cell0)[0];
                    match tree.get_node(txt0).map(SceneNode::get_kind) {
                        Some(NodeKind::Text(source_val)) => source_val.clone(),
                        _ => String::new(),
                    }
                })
                .collect()
        },
        Vec::new(),
    )
}

#[test]
fn uitc_4_all_34_themes_mount_with_pill_radii_and_wcag_contrast() {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            ReactiveRuntime::reset();
            clear_provided_theme();
            EuvOverlayStack::clear();
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            let (tg_bg, tg_fg, _, _): (Color, Color, Border, Option<Shadow>) =
                EuvToggleGroup::item_visuals(tokens, true);
            assert!(
                contrast_ratio(tg_fg, blend_over(tg_bg, palette.get_background()))
                    >= CONTRAST_MIN_TEXT,
                "EuvToggleGroup pressed contrast failed for {:?} {:?}",
                scheme,
                mode
            );
            let (cal_bg, cal_fg, _): (Color, Color, Border) =
                EuvCalendar::day_visuals(tokens, true);
            assert!(
                contrast_ratio(cal_fg, blend_over(cal_bg, palette.get_background()))
                    >= CONTRAST_MIN_TEXT,
                "EuvCalendar selected contrast failed for {:?} {:?}",
                scheme,
                mode
            );
            let (mb_bg, mb_fg): (Color, Color) = EuvMenubar::item_colors(tokens, true);
            assert!(
                contrast_ratio(mb_fg, blend_over(mb_bg, palette.get_background()))
                    >= CONTRAST_MIN_TEXT,
                "EuvMenubar active contrast failed for {:?} {:?}",
                scheme,
                mode
            );
            let (q_bg, q_fg, _): (Color, Color, Border) =
                EuvQuestionnaire::option_visuals(tokens, true);
            assert!(
                contrast_ratio(q_fg, blend_over(q_bg, palette.get_background()))
                    >= CONTRAST_MIN_TEXT,
                "EuvQuestionnaire selected contrast failed for {:?} {:?}",
                scheme,
                mode
            );
            let mut app: App = headless_app(480, 1200);
            let marker_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let trace_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let carousel_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let item_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let m_c: Rc<Cell<NodeId>> = Rc::clone(&marker_ref);
            let t_c: Rc<Cell<NodeId>> = Rc::clone(&trace_ref);
            let c_c: Rc<Cell<NodeId>> = Rc::clone(&carousel_ref);
            let i_c: Rc<Cell<NodeId>> = Rc::clone(&item_ref);
            let _: NodeId = app.mount(move || {
                let alert_open: Signal<bool> = Signal::new(false);
                let alert_confirmed: Signal<bool> = Signal::new(false);
                let coll_open: Signal<bool> = Signal::new(true);
                let tg_sel: Signal<usize> = Signal::new(0);
                let otp_val: Signal<String> = Signal::new("12".to_string());
                let cmd_sel: Signal<Option<usize>> = Signal::new(Some(0));
                let hover_open: Signal<bool> = Signal::new(false);
                let cal_day: Signal<u32> = Signal::new(14);
                let menu_active: Signal<Option<usize>> = Signal::new(Some(0));
                let slide_active: Signal<usize> = Signal::new(1);
                let combo_sel: Signal<usize> = Signal::new(0);
                let combo_open: Signal<bool> = Signal::new(false);
                let dp_day: Signal<u32> = Signal::new(5);
                let dp_open: Signal<bool> = Signal::new(false);
                let ig_val: Signal<String> = Signal::new("euv".to_string());
                let ns_sel: Signal<usize> = Signal::new(0);
                let nav_active: Signal<Option<usize>> = Signal::new(Some(0));
                let split_ratio: Signal<f32> = Signal::new(0.5);
                let sonner_msgs: Signal<Vec<(String, String)>> =
                    Signal::new(vec![("Saved".to_string(), "Synced".to_string())]);
                let attach_vis: Signal<bool> = Signal::new(true);
                let quest_sel: Signal<Option<usize>> = Signal::new(Some(0));
                let coll_body: NodeId = view! { text { "Body" } };
                let ratio_child: NodeId = view! { text { "Media" } };
                let left_pane: NodeId = view! { text { "Left" } };
                let right_pane: NodeId = view! { text { "Right" } };
                let dir_child: NodeId = view! { text { "Dir" } };
                let marker_id: NodeId = EuvMarker::new(
                    "01".to_string(),
                    "Ready".to_string(),
                    EuvTone::Success,
                    tokens,
                )
                .mount();
                let trace_id: NodeId = EuvTrace::new(
                    "Trace".to_string(),
                    vec![
                        EuvTraceSpan::new("render".to_string(), 1.2, 0.1, 0.5, EuvTone::Primary),
                        EuvTraceSpan::new("tail".to_string(), 0.4, 0.99, 0.3, EuvTone::Warning),
                    ],
                    tokens,
                )
                .mount();
                let carousel_id: NodeId = EuvCarousel::new(
                    vec!["One".to_string(), "Two".to_string(), "Three".to_string()],
                    slide_active,
                    tokens,
                )
                .mount();
                let item_id: NodeId = EuvItem::new("Profile".to_string(), tokens)
                    .leading("EU")
                    .description("Native Rust UI")
                    .trailing("v1")
                    .mount();
                m_c.set(marker_id);
                t_c.set(trace_id);
                c_c.set(carousel_id);
                i_c.set(item_id);
                let column_sixth_style: Style = style! {
                    Width::Size(Length::Number(440.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                view! {
                    column {
                        style: column_sixth_style
                        EuvAlertDialog {
                            open: alert_open
                            confirmed: alert_confirmed
                            title: "Confirm".to_string()
                            description: "Proceed?".to_string()
                            tokens: tokens
                        }
                        EuvCollapsible {
                            open: coll_open
                            title: "Details".to_string()
                            content: coll_body
                            tokens: tokens
                        }
                        EuvToggleGroup {
                            options: vec!["A".to_string(), "B".to_string()]
                            selected: tg_sel
                            tokens: tokens
                        }
                        EuvInputOtp {
                            value: otp_val
                            length: 4
                            tokens: tokens
                        }
                        EuvCommand {
                            items: vec!["Build".to_string(), "Test".to_string()]
                            selected: cmd_sel
                            tokens: tokens
                        }
                        EuvHoverCard {
                            trigger_label: "@euv".to_string()
                            title: "Euv".to_string()
                            description: "Preview".to_string()
                            open: hover_open
                            tokens: tokens
                        }
                        EuvCalendar {
                            month_label: "Nov 2026".to_string()
                            days_in_month: 30
                            selected_day: cal_day
                            tokens: tokens
                        }
                        EuvAspectRatio {
                            ratio: 16.0 / 9.0
                            child: ratio_child
                            tokens: tokens
                        }
                        EuvMenubar {
                            menus: vec!["File".to_string(), "Edit".to_string()]
                            active_menu: menu_active
                            tokens: tokens
                        }
                        { carousel_id }
                        EuvChart {
                            title: "FPS".to_string()
                            kind: EuvChartKind::Bar
                            data: vec![EuvChartPoint::new("A".to_string(), 120.0)]
                            tokens: tokens
                        }
                        EuvCombobox {
                            options: vec!["Alpha".to_string(), "Beta".to_string()]
                            selected: combo_sel
                            open: combo_open
                            tokens: tokens
                        }
                        EuvDataTable {
                            headers: vec!["Name".to_string(), "Score".to_string()]
                            rows: vec![
                                vec!["Beta".to_string(), "20".to_string()],
                                vec!["Alpha".to_string(), "100".to_string()],
                            ]
                            tokens: tokens
                        }
                        EuvDatePicker {
                            month_label: "Nov 2026".to_string()
                            selected_day: dp_day
                            open: dp_open
                            tokens: tokens
                        }
                        EuvInputGroup {
                            prefix: "https://"
                            value: ig_val
                            suffix: ".dev"
                            tokens: tokens
                        }
                        { item_id }
                        EuvNativeSelect {
                            options: vec!["Light".to_string(), "Dark".to_string()]
                            selected: ns_sel
                            tokens: tokens
                        }
                        EuvNavigationMenu {
                            items: vec![
                                ("Core".to_string(), "Scene tree".to_string()),
                                ("UI".to_string(), "Design tokens".to_string()),
                            ]
                            active: nav_active
                            tokens: tokens
                        }
                        EuvResizable {
                            left: left_pane
                            right: right_pane
                            split_ratio: split_ratio
                            tokens: tokens
                        }
                        EuvSeparator {
                            label: "OR".to_string()
                            tokens: tokens
                        }
                        EuvSonner {
                            messages: sonner_msgs
                            tokens: tokens
                        }
                        EuvDirection {
                            direction: EuvTextDirection::Rtl
                            child: dir_child
                            tokens: tokens
                        }
                        { trace_id }
                        EuvAttachment {
                            filename: "report.pdf".to_string()
                            meta: "1.2 MB".to_string()
                            visible: attach_vis
                            tokens: tokens
                        }
                        EuvBubble {
                            author: "You".to_string()
                            content: "Hello".to_string()
                            timestamp: "10:00"
                            outgoing: true
                            tokens: tokens
                        }
                        EuvBubble {
                            author: "Bot".to_string()
                            content: "Hi".to_string()
                            tokens: tokens
                        }
                        { marker_id }
                        EuvQuestionnaire {
                            prompt: "Choice?".to_string()
                            options: vec!["Yes".to_string(), "No".to_string()]
                            selected: quest_sel
                            tokens: tokens
                        }
                        EuvContextMenu {
                            trigger_label: "Actions".to_string()
                            items: vec!["Copy".to_string(), "Delete".to_string()]
                            tokens: tokens
                        }
                    }
                }
            });
            let _: FrameStats = app.step_frame().unwrap();
            let pill_checks: [bool; 4] = app.get_scene().with_read(
                |tree: &SceneTree| {
                    [
                        subtree_has_pill_radius(tree, marker_ref.get()),
                        subtree_has_pill_radius(tree, trace_ref.get()),
                        subtree_has_pill_radius(tree, carousel_ref.get()),
                        subtree_has_pill_radius(tree, item_ref.get()),
                    ]
                },
                [false; 4],
            );
            assert!(
                pill_checks.into_iter().all(|ok: bool| ok),
                "RADIUS_PILL missing on marker/trace/carousel/item for {:?} {:?}",
                scheme,
                mode
            );
        }
    }
    clear_provided_theme();
}

#[test]
fn uitc_4_live_theme_switch_and_post_switch_interactions_have_zero_stale_colors() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme_state.clone());
    let old_tok: ThemeTokens = theme_state.current_tokens();
    let mut app: App = headless_app(520, 900);
    let tg_sel: Signal<usize> = Signal::new(0);
    let cal_day: Signal<u32> = Signal::new(1);
    let menu_active: Signal<Option<usize>> = Signal::new(Some(0));
    let slide_active: Signal<usize> = Signal::new(0);
    let nav_active: Signal<Option<usize>> = Signal::new(Some(0));
    let quest_sel: Signal<Option<usize>> = Signal::new(Some(0));
    let tbl_filter: Signal<String> = Signal::new("Alpha".to_string());
    let tbl_sel: Signal<Option<usize>> = Signal::new(None);
    let tg_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cal_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let menu_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let quest_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tbl_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tg_c: Rc<Cell<NodeId>> = Rc::clone(&tg_ref);
    let cal_c: Rc<Cell<NodeId>> = Rc::clone(&cal_ref);
    let menu_c: Rc<Cell<NodeId>> = Rc::clone(&menu_ref);
    let quest_c: Rc<Cell<NodeId>> = Rc::clone(&quest_ref);
    let tbl_c: Rc<Cell<NodeId>> = Rc::clone(&tbl_ref);
    let root_id: NodeId = app.mount(move || {
        let tg_id: NodeId =
            EuvToggleGroup::new(vec!["One".to_string(), "Two".to_string()], tg_sel, old_tok)
                .mount();
        let cal_id: NodeId = EuvCalendar::new("Nov 2026".to_string(), 30, cal_day, old_tok).mount();
        let menu_id: NodeId = EuvMenubar::new(
            vec!["File".to_string(), "Edit".to_string()],
            menu_active,
            old_tok,
        )
        .mount();
        let carousel_id: NodeId = EuvCarousel::new(
            vec!["Slide 1".to_string(), "Slide 2".to_string()],
            slide_active,
            old_tok,
        )
        .mount();
        let nav_id: NodeId = EuvNavigationMenu::new(
            vec![
                ("TabA".to_string(), "Detail A".to_string()),
                ("TabB".to_string(), "Detail B".to_string()),
            ],
            nav_active,
            old_tok,
        )
        .mount();
        let quest_id: NodeId = EuvQuestionnaire::new(
            "Pick one".to_string(),
            vec!["OptA".to_string(), "OptB".to_string()],
            quest_sel,
            old_tok,
        )
        .mount();
        let tbl_id: NodeId = EuvDataTable::new(
            vec!["Name".to_string(), "Val".to_string()],
            vec![
                vec!["Alpha".to_string(), "10".to_string()],
                vec!["Beta".to_string(), "20".to_string()],
            ],
            old_tok,
        )
        .filter(tbl_filter)
        .selected_row(tbl_sel)
        .mount();
        tg_c.set(tg_id);
        cal_c.set(cal_id);
        menu_c.set(menu_id);
        quest_c.set(quest_id);
        tbl_c.set(tbl_id);
        let column_fifth_style: Style = style! {
            Width::Size(Length::Number(480.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_fifth_style
                { tg_id }
                { cal_id }
                { menu_id }
                { carousel_id }
                { nav_id }
                { quest_id }
                { tbl_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    theme_state.select_scheme(DesignScheme::Supabase);
    theme_state.toggle_mode();
    let new_tok: ThemeTokens = theme_state.current_tokens();
    let new_p: ThemePalette = new_tok.get_palette();
    assert_ne!(old_tok.get_palette().get_primary(), new_p.get_primary());
    assert_ne!(old_tok.get_palette().get_accent(), new_p.get_accent());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            remap_subtree_theme_in_place(tree, root_id, old_tok, new_tok);
        },
        (),
    );
    let _: bool = tg_sel.set(1);
    let _: bool = cal_day.set(5);
    let _: bool = menu_active.set(Some(1));
    let _: bool = slide_active.set(1);
    let _: bool = nav_active.set(Some(1));
    let _: bool = quest_sel.set(Some(1));
    let _: bool = tbl_filter.set(String::new());
    let _: bool = tbl_sel.set(Some(1));
    let _: FrameStats = app.step_frame().unwrap();
    let ([tg_bg, cal_bg, menu_bg, quest_bg], [tg_fg, cal_fg, menu_fg, quest_fg], tbl_bgs): (
        [Option<Color>; 4],
        [Color; 4],
        Vec<Option<Color>>,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let tg_item: NodeId = tree.children_vec(tg_ref.get())[1];
            let tg_lbl: NodeId = tree.children_vec(tg_item)[0];
            let cal_days_grid: NodeId = tree.children_vec(cal_ref.get())[2];
            let cal_cell: NodeId = tree.children_vec(cal_days_grid)[4];
            let cal_lbl: NodeId = tree.children_vec(cal_cell)[0];
            let menu_item: NodeId = tree.children_vec(menu_ref.get())[1];
            let menu_lbl: NodeId = tree.children_vec(menu_item)[0];
            let quest_opt: NodeId = tree.children_vec(quest_ref.get())[2];
            let quest_lbl: NodeId = tree.children_vec(quest_opt)[0];
            let tbl_scroll: NodeId = tree.children_vec(tbl_ref.get())[1];
            let tbl_box: NodeId = tree.children_vec(tbl_scroll)[0];
            let tbl_rows: Vec<NodeId> = tree.children_vec(tbl_box);
            let bgs: Vec<Option<Color>> = tbl_rows
                .iter()
                .skip(1)
                .map(|&rid: &NodeId| {
                    tree.get_node(rid).and_then(|scene_node: &SceneNode| {
                        scene_node.style_ref().get_paint().background_color()
                    })
                })
                .collect();
            (
                [
                    node_bg_color(tree, tg_item),
                    node_bg_color(tree, cal_cell),
                    node_bg_color(tree, menu_item),
                    node_bg_color(tree, quest_opt),
                ],
                [
                    node_text_color(tree, tg_lbl),
                    node_text_color(tree, cal_lbl),
                    node_text_color(tree, menu_lbl),
                    node_text_color(tree, quest_lbl),
                ],
                bgs,
            )
        },
        ([None; 4], [COLOR_TRANSPARENT; 4], Vec::new()),
    );
    let new_primary: SurfaceColors = new_p.surface(SurfaceRole::Primary);
    let new_accent: SurfaceColors = new_p.surface(SurfaceRole::Accent);
    assert_eq!(tg_bg, Some(new_primary.get_bg()));
    assert_eq!(tg_fg, new_primary.get_fg());
    assert!(contrast_ratio(tg_fg, new_primary.get_bg()) >= CONTRAST_MIN_TEXT);
    assert_eq!(cal_bg, Some(new_primary.get_bg()));
    assert_eq!(cal_fg, new_primary.get_fg());
    assert!(contrast_ratio(cal_fg, new_primary.get_bg()) >= CONTRAST_MIN_TEXT);
    assert_eq!(menu_bg, Some(new_accent.get_bg()));
    assert_eq!(menu_fg, new_accent.get_fg());
    assert!(
        contrast_ratio(
            menu_fg,
            blend_over(new_accent.get_bg(), new_p.get_background())
        ) >= CONTRAST_MIN_TEXT
    );
    assert_eq!(quest_bg, Some(new_accent.get_bg()));
    assert_eq!(quest_fg, new_accent.get_fg());
    assert_eq!(tbl_bgs.len(), 2);
    assert_eq!(tbl_bgs[0], Some(new_p.get_card()));
    assert_eq!(tbl_bgs[1], Some(new_accent.get_bg()));
    clear_provided_theme();
}

#[test]
fn uitc_4_equal_inset_concentric_geometry_and_popup_1_to_1_width() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut app: App = headless_app(460, 900);
    let tg_sel: Signal<usize> = Signal::new(0);
    let menu_active: Signal<Option<usize>> = Signal::new(Some(0));
    let nav_active: Signal<Option<usize>> = Signal::new(Some(0));
    let combo_sel: Signal<usize> = Signal::new(0);
    let combo_open: Signal<bool> = Signal::new(true);
    let dp_day: Signal<u32> = Signal::new(5);
    let dp_open: Signal<bool> = Signal::new(true);
    let ctx_open: Signal<bool> = Signal::new(true);
    let tg_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let menu_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nav_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let combo_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dp_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ctx_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tg_c: Rc<Cell<NodeId>> = Rc::clone(&tg_ref);
    let menu_c: Rc<Cell<NodeId>> = Rc::clone(&menu_ref);
    let nav_c: Rc<Cell<NodeId>> = Rc::clone(&nav_ref);
    let combo_c: Rc<Cell<NodeId>> = Rc::clone(&combo_ref);
    let dp_c: Rc<Cell<NodeId>> = Rc::clone(&dp_ref);
    let ctx_c: Rc<Cell<NodeId>> = Rc::clone(&ctx_ref);
    let _: NodeId = app.mount(move || {
        let tg_id: NodeId =
            EuvToggleGroup::new(vec!["Day".to_string(), "Week".to_string()], tg_sel, tokens)
                .mount();
        let menu_id: NodeId = EuvMenubar::new(
            vec!["File".to_string(), "View".to_string()],
            menu_active,
            tokens,
        )
        .mount();
        let nav_id: NodeId = EuvNavigationMenu::new(
            vec![
                ("Docs".to_string(), "Guide".to_string()),
                ("API".to_string(), "Reference".to_string()),
            ],
            nav_active,
            tokens,
        )
        .mount();
        let combo_id: NodeId = EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            combo_sel,
            combo_open,
            tokens,
        )
        .mount();
        let dp_id: NodeId =
            EuvDatePicker::new("Nov 2026".to_string(), dp_day, dp_open, tokens).mount();
        let ctx_id: NodeId = EuvContextMenu::new(
            "Target".to_string(),
            vec!["Copy".to_string(), "Paste".to_string()],
            tokens,
        )
        .open(ctx_open)
        .mount();
        tg_c.set(tg_id);
        menu_c.set(menu_id);
        nav_c.set(nav_id);
        combo_c.set(combo_id);
        dp_c.set(dp_id);
        ctx_c.set(ctx_id);
        let column_quaternary_style: Style = style! {
            Width::Size(Length::Number(420.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_quaternary_style
                { tg_id }
                { menu_id }
                { nav_id }
                { combo_id }
                { dp_id }
                { ctx_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_equal_inset_row(&app, tg_ref.get(), "EuvToggleGroup");
    assert_equal_inset_row(&app, menu_ref.get(), "EuvMenubar");
    let nav_trigger_row: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(nav_ref.get())[0],
        NodeId::default(),
    );
    assert_equal_inset_row(&app, nav_trigger_row, "EuvNavigationMenu");
    for (root_node, name) in [
        (combo_ref.get(), "EuvCombobox"),
        (dp_ref.get(), "EuvDatePicker"),
        (ctx_ref.get(), "EuvContextMenu"),
    ] {
        let (trig_w, pop_w): (f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(root_node);
                (
                    tree.node_screen_bounds(kids[0])
                        .unwrap_or_default()
                        .get_width(),
                    tree.node_screen_bounds(kids[1])
                        .unwrap_or_default()
                        .get_width(),
                )
            },
            (0.0, 0.0),
        );
        assert!(
            (trig_w - pop_w).abs() <= 0.5,
            "{name}: trigger width {trig_w} != popup width {pop_w}"
        );
    }
}

#[test]
fn uitc_4_overlays_animate_close_with_pointer_events_none_and_cancel_on_reopen() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    EuvOverlayStack::clear();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut app: App = headless_app(480, 800);
    let alert_open: Signal<bool> = Signal::new(false);
    let alert_confirmed: Signal<bool> = Signal::new(false);
    let hover_open: Signal<bool> = Signal::new(false);
    let combo_sel: Signal<usize> = Signal::new(0);
    let combo_open: Signal<bool> = Signal::new(false);
    let dp_day: Signal<u32> = Signal::new(10);
    let dp_open: Signal<bool> = Signal::new(false);
    let ctx_open: Signal<bool> = Signal::new(false);
    let alert_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let hover_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let combo_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dp_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ctx_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let a_c: Rc<Cell<NodeId>> = Rc::clone(&alert_ref);
    let h_c: Rc<Cell<NodeId>> = Rc::clone(&hover_ref);
    let cb_c: Rc<Cell<NodeId>> = Rc::clone(&combo_ref);
    let d_c: Rc<Cell<NodeId>> = Rc::clone(&dp_ref);
    let cm_c: Rc<Cell<NodeId>> = Rc::clone(&ctx_ref);
    let _: NodeId = app.mount(move || {
        let a_id: NodeId =
            EuvAlertDialog::new(alert_open, "Delete?".to_string(), alert_confirmed, tokens)
                .description("Permanent action")
                .mount();
        let h_id: NodeId = EuvHoverCard::new("@euv".to_string(), "Euv".to_string(), tokens)
            .open(hover_open)
            .mount();
        let cb_id: NodeId = EuvCombobox::new(
            vec!["A".to_string(), "B".to_string()],
            combo_sel,
            combo_open,
            tokens,
        )
        .mount();
        let d_id: NodeId =
            EuvDatePicker::new("Nov 2026".to_string(), dp_day, dp_open, tokens).mount();
        let cm_id: NodeId =
            EuvContextMenu::new("Menu".to_string(), vec!["Copy".to_string()], tokens)
                .open(ctx_open)
                .mount();
        a_c.set(a_id);
        h_c.set(h_id);
        cb_c.set(cb_id);
        d_c.set(d_id);
        cm_c.set(cm_id);
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Number(440.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_tertiary_style
                { a_id }
                { h_id }
                { cb_id }
                { d_id }
                { cm_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let popup_targets: [(Signal<bool>, NodeId, &str); 5] = app.get_scene().with_read(
        |tree: &SceneTree| {
            [
                (alert_open, alert_ref.get(), "EuvAlertDialog"),
                (
                    hover_open,
                    tree.children_vec(hover_ref.get())[1],
                    "EuvHoverCard",
                ),
                (
                    combo_open,
                    tree.children_vec(combo_ref.get())[1],
                    "EuvCombobox",
                ),
                (dp_open, tree.children_vec(dp_ref.get())[1], "EuvDatePicker"),
                (
                    ctx_open,
                    tree.children_vec(ctx_ref.get())[1],
                    "EuvContextMenu",
                ),
            ]
        },
        [
            (alert_open, NodeId::default(), ""),
            (hover_open, NodeId::default(), ""),
            (combo_open, NodeId::default(), ""),
            (dp_open, NodeId::default(), ""),
            (ctx_open, NodeId::default(), ""),
        ],
    );
    for (sig, target, name) in popup_targets.into_iter() {
        let _: bool = sig.set(true);
        tick_and_step(&mut app, 0.40);
        let (open_disp, open_pe): (Display, PointerEvents) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let scene_node: &SceneNode = tree.get_node(target).unwrap();
                (
                    scene_node.style_ref().get_layout().get_display(),
                    scene_node.style_ref().get_paint().get_pointer_events(),
                )
            },
            (Display::None, PointerEvents::None),
        );
        assert_eq!(open_disp, Display::Flex, "{name} should open");
        assert_eq!(open_pe, PointerEvents::Auto, "{name} should accept events");
        let _: bool = sig.set(false);
        tick_and_step(&mut app, 0.04);
        let (mid_disp, mid_pe): (Display, PointerEvents) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let target_node: &SceneNode = tree.get_node(target).unwrap();
                (
                    target_node.style_ref().get_layout().get_display(),
                    target_node.style_ref().get_paint().get_pointer_events(),
                )
            },
            (Display::None, PointerEvents::Auto),
        );
        assert_eq!(mid_disp, Display::Flex, "{name} should animate during exit");
        assert_eq!(
            mid_pe,
            PointerEvents::None,
            "{name} must disable pointer events during exit"
        );
        let _: bool = sig.set(true);
        tick_and_step(&mut app, 0.40);
        let (reopen_disp, reopen_pe): (Display, PointerEvents) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let node_entry: &SceneNode = tree.get_node(target).unwrap();
                (
                    node_entry.style_ref().get_layout().get_display(),
                    node_entry.style_ref().get_paint().get_pointer_events(),
                )
            },
            (Display::None, PointerEvents::None),
        );
        assert_eq!(
            reopen_disp,
            Display::Flex,
            "{name} must cancel exit on reopen"
        );
        assert_eq!(
            reopen_pe,
            PointerEvents::Auto,
            "{name} must restore pointer events"
        );
        let _: bool = sig.set(false);
        tick_and_step(&mut app, 0.40);
        let end_disp: Display = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(target)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_display()
            },
            Display::Flex,
        );
        assert_eq!(end_disp, Display::None, "{name} must hide on exit complete");
    }
}

#[test]
fn uitc_4_data_table_numeric_header_sort_unicode_filter_and_resizable_drag() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut app: App = headless_app(540, 700);
    let filter_sig: Signal<String> = Signal::new(String::new());
    let sort_asc: Signal<bool> = Signal::new(true);
    let split_ratio: Signal<f32> = Signal::new(0.5);
    let tbl_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let res_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tbl_c: Rc<Cell<NodeId>> = Rc::clone(&tbl_ref);
    let res_c: Rc<Cell<NodeId>> = Rc::clone(&res_ref);
    let _: NodeId = app.mount(move || {
        let tbl_id: NodeId = EuvDataTable::new(
            vec!["Name".to_string(), "Score".to_string()],
            vec![
                vec!["über".to_string(), "20".to_string()],
                vec!["alpha".to_string(), "100".to_string()],
                vec!["Beta".to_string(), "5".to_string()],
            ],
            tokens,
        )
        .filter(filter_sig)
        .sort_ascending(sort_asc)
        .mount();
        let left_node: NodeId = view! { text { "Left" } };
        let right_node: NodeId = view! { text { "Right" } };
        let res_id: NodeId = EuvResizable::new(left_node, right_node, split_ratio, tokens).mount();
        tbl_c.set(tbl_id);
        res_c.set(res_id);
        let column_secondary_style: Style = style! {
            Width::Size(Length::Number(500.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: column_secondary_style
                { tbl_id }
                { res_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        data_table_first_col_names(&app, tbl_ref.get()),
        vec!["alpha", "Beta", "über"]
    );
    let score_hdr_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let tbl_scroll: NodeId = tree.children_vec(tbl_ref.get())[1];
            let tbl_box: NodeId = tree.children_vec(tbl_scroll)[0];
            let hdr_row: NodeId = tree.children_vec(tbl_box)[0];
            tree.children_vec(hdr_row)[1]
        },
        NodeId::default(),
    );
    let score_hdr_b: Rect = node_bounds(&app, score_hdr_id);
    let wid: WindowId = app.get_window_state().get_id();
    let hx: f32 = score_hdr_b.get_x() + score_hdr_b.get_width() * 0.5;
    let hy: f32 = score_hdr_b.get_y() + score_hdr_b.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(hx, hy)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(hx, hy)));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        data_table_first_col_names(&app, tbl_ref.get()),
        vec!["Beta", "über", "alpha"]
    );
    let _: bool = filter_sig.set("ÜBER".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        data_table_first_col_names(&app, tbl_ref.get()),
        vec!["über"]
    );
    let grip_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(res_ref.get())[1],
        NodeId::default(),
    );
    let res_b: Rect = node_bounds(&app, res_ref.get());
    let grip_b: Rect = node_bounds(&app, grip_id);
    let gx: f32 = grip_b.get_x() + grip_b.get_width() * 0.5;
    let gy: f32 = grip_b.get_y() + grip_b.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(gx, gy)));
    let drag_x: f32 = res_b.get_x() + res_b.get_width() * 0.70;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(drag_x, gy),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let dragged_ratio: f32 = split_ratio.get_untracked();
    assert!(
        (dragged_ratio - 0.70).abs() <= 0.05,
        "EuvResizable drag failed: expected ~0.70, got {dragged_ratio}"
    );
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(drag_x, gy)));
    let after_up_x: f32 = res_b.get_x() + res_b.get_width() * 0.30;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(after_up_x, gy),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        (split_ratio.get_untracked() - dragged_ratio).abs() <= 0.01,
        "EuvResizable must stop dragging after PointerUp"
    );
}

#[test]
fn unified_motion_tokens_and_reduced_motion_close_timing() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    set_reduced_motion(false);
    let mut app: App = headless_app(600, 600);
    let tokens: ThemeTokens = ThemeTokens::default();
    let modal_open: Signal<bool> = Signal::new(false);
    let drawer_open: Signal<bool> = Signal::new(false);
    let modal_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let drawer_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let modal_c: Rc<Cell<NodeId>> = Rc::clone(&modal_ref);
    let drawer_c: Rc<Cell<NodeId>> = Rc::clone(&drawer_ref);
    let m_body: NodeId = view! {
        text {
            { "Modal Body" }
        }
    };
    let d_body: NodeId = view! {
        text {
            { "Drawer Body" }
        }
    };
    let _: NodeId = app.mount(move || {
        let mut m_id: NodeId = NodeId::default();
        let mut dr_id: NodeId = NodeId::default();
        let column_style: Style = style! {
            Width::Size(Length::Number(600.0))
            Height::Size(Length::Number(600.0))
        };
        let root: NodeId = view! {
            column {
                style: column_style
                EuvModal {
                    open: modal_open
                    title: "Test Modal".to_string()
                    body: m_body
                    tokens: tokens
                    node_ref: m_id
                }
                EuvDrawer {
                    open: drawer_open
                    title: "Test Drawer".to_string()
                    body: d_body
                    tokens: tokens
                    node_ref: dr_id
                }
            }
        };
        modal_c.set(m_id);
        drawer_c.set(dr_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = modal_open.set(true);
    tick_and_step(&mut app, MOTION_STANDARD_SECS + 0.05);
    let m_disp_open: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(modal_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::None,
    );
    assert_eq!(m_disp_open, Display::Flex, "Modal should open");
    let _: bool = modal_open.set(false);
    tick_and_step(&mut app, 0.04);
    let m_disp_mid: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(modal_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::None,
    );
    assert_eq!(
        m_disp_mid,
        Display::Flex,
        "Modal mid-close should still be animating"
    );
    tick_and_step(&mut app, MOTION_STANDARD_SECS + 0.06);
    let m_disp_closed: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(modal_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(
        m_disp_closed,
        Display::None,
        "Modal close completes within MOTION_STANDARD_SECS + 0.1s"
    );
    let _: bool = drawer_open.set(true);
    tick_and_step(&mut app, MOTION_EMPHASIZED_SECS + 0.05);
    let dr_disp_open: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(drawer_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::None,
    );
    assert_eq!(dr_disp_open, Display::Flex, "Drawer should open");
    let _: bool = drawer_open.set(false);
    tick_and_step(&mut app, 0.04);
    let dr_disp_mid: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(drawer_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::None,
    );
    assert_eq!(
        dr_disp_mid,
        Display::Flex,
        "Drawer mid-close should still be animating"
    );
    tick_and_step(&mut app, MOTION_EMPHASIZED_SECS + 0.06);
    let dr_disp_closed: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(drawer_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(
        dr_disp_closed,
        Display::None,
        "Drawer close completes within MOTION_EMPHASIZED_SECS + 0.1s"
    );
    set_reduced_motion(true);
    let _: bool = modal_open.set(true);
    tick_and_step(&mut app, 0.02);
    let _: bool = modal_open.set(false);
    tick_and_step(&mut app, 0.02);
    let m_disp_red: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(modal_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(
        m_disp_red,
        Display::None,
        "Modal in reduced motion closes in one ~0.02s step"
    );
    let _: bool = drawer_open.set(true);
    tick_and_step(&mut app, 0.02);
    let _: bool = drawer_open.set(false);
    tick_and_step(&mut app, 0.02);
    let dr_disp_red: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(drawer_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(
        dr_disp_red,
        Display::None,
        "Drawer in reduced motion closes in one ~0.02s step"
    );
    set_reduced_motion(false);
    clear_provided_theme();
}
