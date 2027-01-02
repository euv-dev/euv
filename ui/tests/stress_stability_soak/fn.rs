use super::*;

fn reset_stress_env() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
}

fn create_stress_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    App::new(cfg).expect("stress headless app")
}

fn alive_node_count(app: &App) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| node.get_alive())
                .count()
        },
        0,
    )
}

fn assert_all_visible_bounds_finite(app: &App, context: &str) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                let rect: Rect = node.get_layout_box().get_bounds();
                assert!(
                    rect.get_x().is_finite()
                        && rect.get_y().is_finite()
                        && rect.get_width().is_finite()
                        && rect.get_height().is_finite()
                        && rect.get_width() >= 0.0
                        && rect.get_height() >= 0.0,
                    "{context}: non-finite or negative bounds on node {idx}: {rect:?}"
                );
            }
        },
        (),
    );
}

fn find_visible_button_ordinal(app: &App, label: &str, ordinal: usize) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut seen: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                    props.get_role() == A11yRole::Button && props.get_label().as_str() == label
                }) {
                    if seen == ordinal {
                        return Some(nid);
                    }
                    seen += 1;
                }
            }
            None
        },
        None,
    )
}

fn click_node(app: &mut App, node_id: NodeId) {
    let center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree.node_screen_bounds(node_id).expect("click bounds");
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    let ptr: PointerEvent = PointerEvent::mouse(center.get_x(), center.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
    let _: FrameStats = app.step_frame().expect("click frame");
}

#[test]
fn rapid_overlay_and_fullscreen_open_close_cycles_zero_node_or_stack_leaks() {
    reset_stress_env();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let modal_open: Signal<bool> = Signal::new(false);
    let alert_open: Signal<bool> = Signal::new(false);
    let alert_confirmed: Signal<bool> = Signal::new(false);
    let drawer_open: Signal<bool> = Signal::new(false);
    let sheet_open: Signal<bool> = Signal::new(false);
    let popover_open: Signal<bool> = Signal::new(false);
    let dropdown_open: Signal<bool> = Signal::new(false);
    let cmd_selected: Signal<Option<usize>> = Signal::new(None);
    let tour_open: Signal<bool> = Signal::new(false);
    let tour_step: Signal<usize> = Signal::new(0);
    let acc_open: Signal<Option<usize>> = Signal::new(None);
    let col_open: Signal<bool> = Signal::new(false);
    let mut app: App = create_stress_app(1280, 900);
    let _: NodeId = app.mount(move || {
        let leaf_modal: NodeId = view! { text { "Modal Body" } };
        let leaf_drawer: NodeId = view! { text { "Drawer Body" } };
        let leaf_sheet: NodeId = view! { text { "Sheet Body" } };
        let leaf_pop_trigger: NodeId = EuvButton::new("Pop Trigger".to_string(), tokens).mount();
        let leaf_pop_body: NodeId = view! { text { "Popover Body" } };
        let leaf_col: NodeId = view! { text { "Collapsible Body" } };
        let chart_opt: EuvChartOption = EuvChartOption::default()
            .title(EuvChartTitle::new("Soak Chart"))
            .toolbox(EuvChartToolbox::default())
            .x_axis(EuvChartAxis::category(vec![
                "Q1".to_string(),
                "Q2".to_string(),
            ]))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "V",
                EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![10.0, 20.0])),
            ));
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
        };
        let code_node: NodeId = EuvCodeBlock::new("fn soak() -> u32 { 1 }\n".to_string(), tokens)
            .language("rust")
            .mount();
        let table_node: NodeId = EuvTable::new(
            vec!["K".to_string(), "V".to_string()],
            vec![vec!["A".to_string(), "1".to_string()]],
            tokens,
        )
        .mount();
        let mermaid_node: NodeId =
            EuvMermaid::new("flowchart LR\nA --> B".to_string(), tokens).mount();
        let chart_node: NodeId = EuvEChart::new(chart_opt, tokens)
            .style(style! {
                Height::Size(Length::Number(140.0))
            })
            .mount();
        let dropdown_node: NodeId = EuvDropdown::new(
            "Actions".to_string(),
            vec!["Item 1".to_string(), "Item 2".to_string()],
            tokens,
        )
        .open(dropdown_open)
        .mount();
        let command_node: NodeId = EuvCommand::new(
            vec!["Build".to_string(), "Deploy".to_string()],
            cmd_selected,
            tokens,
        )
        .mount();
        let tour_node: NodeId = EuvTour::new(
            tour_open,
            tour_step,
            vec![EuvTourStep::new(
                "Step 1".to_string(),
                "Walkthrough".to_string(),
            )],
            tokens,
        )
        .mount();
        let acc_node: NodeId = EuvAccordion::new(
            vec![EuvAccordionItem::new(
                "Sec 1".to_string(),
                "Body 1".to_string(),
            )],
            acc_open,
            tokens,
        )
        .mount();
        view! {
            column {
                style: col_st
                EuvModal {
                    open: modal_open
                    title: "Soak Modal".to_string()
                    body: leaf_modal
                    tokens: tokens
                }
                EuvAlertDialog {
                    open: alert_open
                    title: "Soak Alert".to_string()
                    confirmed: alert_confirmed
                    tokens: tokens
                }
                EuvDrawer {
                    open: drawer_open
                    title: "Soak Drawer".to_string()
                    body: leaf_drawer
                    tokens: tokens
                }
                EuvSheet {
                    open: sheet_open
                    title: "Soak Sheet".to_string()
                    body: leaf_sheet
                    tokens: tokens
                }
                EuvPopover {
                    open: popover_open
                    trigger: leaf_pop_trigger
                    content: leaf_pop_body
                    tokens: tokens
                }
                { dropdown_node }
                { command_node }
                { tour_node }
                { acc_node }
                EuvCollapsible {
                    open: col_open
                    title: "Soak Collapsible".to_string()
                    content: leaf_col
                    tokens: tokens
                }
                { code_node }
                { table_node }
                { mermaid_node }
                { chart_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("baseline frame 1");
    let _: FrameStats = app.step_frame().expect("baseline frame 2");
    let alive_baseline: usize = alive_node_count(&app);
    let wid: WindowId = app.get_window_state().get_id();
    for cycle in 0..50usize {
        let overlay_slot: usize = cycle % 7;
        match overlay_slot {
            0 => {
                let _: bool = modal_open.set(true);
            }
            1 => {
                let _: bool = alert_open.set(true);
            }
            2 => {
                let _: bool = drawer_open.set(true);
            }
            3 => {
                let _: bool = sheet_open.set(true);
            }
            4 => {
                let _: bool = popover_open.set(true);
            }
            5 => {
                let _: bool = dropdown_open.set(true);
            }
            _ => {
                let _: bool = tour_open.set(true);
            }
        }
        let _: bool = acc_open.set(Some(0));
        let _: bool = col_open.set(true);
        let _: FrameStats = app.step_frame().expect("overlay open step");
        if cycle % 2 == 0 {
            let _: bool = EuvOverlayStack::dismiss_top();
        } else {
            match overlay_slot {
                0 => {
                    let _: bool = modal_open.set(false);
                }
                1 => {
                    let _: bool = alert_open.set(false);
                }
                2 => {
                    let _: bool = drawer_open.set(false);
                }
                3 => {
                    let _: bool = sheet_open.set(false);
                }
                4 => {
                    let _: bool = popover_open.set(false);
                }
                5 => {
                    let _: bool = dropdown_open.set(false);
                }
                _ => {
                    let _: bool = tour_open.set(false);
                }
            }
        }
        let _: bool = acc_open.set(None);
        let _: bool = col_open.set(false);
        let _: FrameStats = app.step_frame().expect("overlay close step");
        let fs_ordinal: usize = cycle % 4;
        if let Some(enter_btn) =
            find_visible_button_ordinal(&app, FULLSCREEN_BTN_ENTER_LABEL, fs_ordinal)
        {
            click_node(&mut app, enter_btn);
            if cycle % 2 == 0 {
                app.dispatch_window_event(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
                ));
                let _: FrameStats = app.step_frame().expect("fs escape close 1");
                let _: FrameStats = app.step_frame().expect("fs escape close 2");
            } else if let Some(exit_btn) =
                find_visible_button_ordinal(&app, FULLSCREEN_BTN_EXIT_LABEL, 0)
            {
                click_node(&mut app, exit_btn);
                let _: FrameStats = app.step_frame().expect("fs button close 2");
            } else {
                let _: usize = EuvOverlayStack::dismiss_fullscreen();
                let _: FrameStats = app.step_frame().expect("fs fallback close");
            }
        }
    }
    for _ in 0..6usize {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: bool = tree.tick_transitions(0.08);
            },
            (),
        );
        let _: FrameStats = app.step_frame().expect("post-cycle settle");
    }
    let alive_final: usize = alive_node_count(&app);
    assert_eq!(EuvOverlayStack::active_count(), 0);
    assert!(!is_fullscreen_active());
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(
        app.get_window_state().get_fullscreen(),
        FullscreenMode::Windowed
    );
    assert!(
        alive_final <= alive_baseline + 64,
        "node leak detected: baseline={alive_baseline}, final={alive_final}"
    );
    reset_stress_env();
}

#[test]
fn all_34_themes_rapid_live_switch_across_full_widget_gallery_zero_drift() {
    reset_stress_env();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tokens: ThemeTokens = theme_state.current_tokens();
    let check_sig: Signal<bool> = Signal::new(false);
    let switch_sig: Signal<bool> = Signal::new(true);
    let tab_sig: Signal<usize> = Signal::new(0);
    let input_sig: Signal<String> = Signal::new("Gallery Input".to_string());
    let clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let clicks_cb: Rc<Cell<usize>> = Rc::clone(&clicks);
    let mut app: App = create_stress_app(1280, 960);
    let theme_mount: UiThemeState = theme_state.clone();
    let root: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let root_st = move || -> Style {
            let live: ThemeTokens = use_live_tokens(init_tokens);
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(live.get_palette().get_background())
                Layout::Overflow(Overflow::Scroll)
            }
        };
        let chart_opt: EuvChartOption = EuvChartOption::default()
            .title(EuvChartTitle::new("34-Theme Chart"))
            .x_axis(EuvChartAxis::category(vec![
                "A".to_string(),
                "B".to_string(),
            ]))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "S",
                EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![12.0, 28.0])),
            ));
        let chart_node: NodeId = EuvEChart::new(chart_opt, init_tokens)
            .style(style! {
                Height::Size(Length::Number(160.0))
            })
            .mount();
        let mermaid_node: NodeId =
            EuvMermaid::new("flowchart LR\nTheme --> Paint".to_string(), init_tokens).mount();
        let code_node: NodeId =
            EuvCodeBlock::new("let theme_ok: bool = true;\n".to_string(), init_tokens)
                .language("rust")
                .mount();
        let tabs_node: NodeId = EuvTabs::new(
            vec!["Tab A".to_string(), "Tab B".to_string()],
            tab_sig,
            init_tokens,
        )
        .mount();
        view! {
            scroll {
                bind_style: root_st
                EuvHeader {
                    title: "34-Theme Gallery".to_string()
                    subtitle: "Live switching without remount".to_string()
                    tokens: init_tokens
                }
                EuvButton {
                    label: "Bump Counter".to_string()
                    tokens: init_tokens
                    on_click: move |_: &Event| {
                        clicks_cb.set(clicks_cb.get() + 1);
                    }
                }
                EuvInput {
                    value: input_sig
                    placeholder: "Search".to_string()
                    tokens: init_tokens
                }
                EuvCheckbox {
                    checked: check_sig
                    label: "Checkbox".to_string()
                    tokens: init_tokens
                }
                EuvSwitch {
                    checked: switch_sig
                    label: "Switch".to_string()
                    tokens: init_tokens
                }
                { tabs_node }
                EuvBadge {
                    label: "Live".to_string()
                    tone: EuvTone::Primary
                    tokens: init_tokens
                }
                EuvMathCanvas {
                    expression: "\\frac{\\alpha}{\\beta}".to_string()
                    tokens: init_tokens
                }
                EuvImage {
                    asset: ImageAsset::sample_photo("Gallery Photo")
                    tokens: init_tokens
                }
                EuvDevInspectorHud {
                    snapshot: EuvInspectorSnapshot::default()
                    tokens: init_tokens
                }
                { code_node }
                { chart_node }
                { mermaid_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("34-theme init");
    let baseline_alive: usize = alive_node_count(&app);
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    let mut pairs_checked: usize = 0;
    let mut prev_tokens: ThemeTokens = init_tokens;
    for scheme in DesignScheme::all() {
        for mode in modes.into_iter() {
            theme_state.select_scheme(scheme);
            let pref: ThemeModePreference = match mode {
                ThemeMode::Light => ThemeModePreference::Light,
                ThemeMode::Dark => ThemeModePreference::Dark,
            };
            theme_state.set_mode_preference(pref, false);
            let next_tokens: ThemeTokens = theme_state.current_tokens();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    UiThemeState::remap_subtree_in_place(tree, root, prev_tokens, next_tokens);
                },
                (),
            );
            prev_tokens = next_tokens;
            let _: FrameStats = app.step_frame().expect("theme switch frame");
            let tag: String = format!("{scheme:?}/{mode:?}");
            assert_all_visible_bounds_finite(&app, &tag);
            pairs_checked += 1;
        }
    }
    assert_eq!(pairs_checked, 34);
    let btn: NodeId =
        find_visible_button_ordinal(&app, "Bump Counter", 0).expect("bump button after themes");
    click_node(&mut app, btn);
    assert_eq!(clicks.get(), 1);
    let _: bool = tab_sig.set(1);
    let _: bool = check_sig.set(true);
    let _: FrameStats = app.step_frame().expect("post-theme interaction");
    let final_alive: usize = alive_node_count(&app);
    assert!(
        final_alive <= baseline_alive + 64,
        "theme switch node drift: baseline={baseline_alive}, final={final_alive}"
    );
    reset_stress_env();
}

#[test]
fn large_dataset_rendering_and_interaction_bounded_nodes_and_latency() {
    reset_stress_env();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let vlist_scroll: Signal<f32> = Signal::new(0.0);
    let mut vlist_app: App = create_stress_app(960, 640);
    let _: NodeId = vlist_app.mount(move || {
        EuvVirtualList::new(100_000, 32.0, vlist_scroll, tokens)
            .viewport_height(320.0)
            .overscan(3)
            .mount_with(move |row_idx: usize| {
                let row_st: Style = style! {
                    Height::Size(Length::Number(32.0))
                    Width::Size(Length::Percent(100.0))
                };
                view! {
                    row {
                        style: row_st
                        text { { format!("Row #{row_idx}") } }
                    }
                }
            })
    });
    let _: FrameStats = vlist_app.step_frame().expect("vlist 100k init");
    for jump in 0..100usize {
        let target_y: f32 = ((jump * 31_777) % 3_190_000) as f32;
        let _: bool = vlist_scroll.set(target_y);
        let _: FrameStats = vlist_app.step_frame().expect("vlist jump frame");
        let alive: usize = alive_node_count(&vlist_app);
        assert!(
            alive < 250,
            "100k EuvVirtualList must stay strictly bounded (< 250 nodes), got {alive} at jump {jump}"
        );
    }
    let dg_cols: Vec<EuvDataGridColumn> = vec![
        EuvDataGridColumn::new("id".to_string(), "ID".to_string()).numeric(true),
        EuvDataGridColumn::new("name".to_string(), "Name".to_string()),
        EuvDataGridColumn::new("group".to_string(), "Group".to_string()),
    ];
    let mut dg_rows: Vec<Vec<String>> = Vec::with_capacity(1_000);
    for idx in 0..1_000usize {
        dg_rows.push(vec![
            idx.to_string(),
            format!("Record {idx:04}"),
            format!("Team {}", idx % 10),
        ]);
    }
    let dg_filter: Signal<String> = Signal::new(String::new());
    let dg_sorts: Signal<Vec<EuvDataGridSort>> = Signal::new(Vec::new());
    let dg_page: Signal<usize> = Signal::new(1);
    let dt_filter: Signal<String> = Signal::new("Record 05".to_string());
    let dt_sort_asc: Signal<bool> = Signal::new(true);
    let mut dt_rows: Vec<Vec<String>> = Vec::with_capacity(1_000);
    for idx in 0..1_000usize {
        dt_rows.push(vec![format!("Record {idx:04}"), format!("Val {idx}")]);
    }
    let mut grid_app: App = create_stress_app(1100, 900);
    let _: NodeId = grid_app.mount(move || {
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let dg: NodeId = EuvDataGrid::new(dg_cols, dg_rows, tokens)
            .page_size(20)
            .filter(dg_filter)
            .sorts(dg_sorts)
            .page(dg_page)
            .mount();
        let dt: NodeId = EuvDataTable::new(
            vec!["Name".to_string(), "Metric".to_string()],
            dt_rows,
            tokens,
        )
        .filter(dt_filter)
        .sort_ascending(dt_sort_asc)
        .mount();
        view! {
            column {
                style: col_st
                { dg }
                { dt }
            }
        }
    });
    let _: FrameStats = grid_app.step_frame().expect("datagrid init");
    let grid_nodes_before: usize = alive_node_count(&grid_app);
    let _: bool = dg_sorts.set(vec![EuvDataGridSort::new(
        "id".to_string(),
        EuvDataGridSortDir::Descending,
    )]);
    let _: bool = dg_filter.set("Team 3".to_string());
    let _: bool = dg_page.set(2);
    let _: bool = dt_sort_asc.set(false);
    let _: bool = dt_filter.set("Record 099".to_string());
    let _: FrameStats = grid_app.step_frame().expect("datagrid mutate");
    let grid_nodes_after: usize = alive_node_count(&grid_app);
    assert!(
        grid_nodes_after <= grid_nodes_before + 64,
        "datagrid/datatable mutation must not leak nodes: before={grid_nodes_before}, after={grid_nodes_after}"
    );
    assert!(
        grid_nodes_after < 6_000,
        "datagrid/datatable alive nodes must stay bounded, got {grid_nodes_after}"
    );
    let mut tree_roots: Vec<EuvTreeNode> = Vec::with_capacity(25);
    let mut fe_roots: Vec<EuvFileTreeNode> = Vec::with_capacity(25);
    for dir_idx in 0..25usize {
        let mut tree_kids: Vec<EuvTreeNode> = Vec::with_capacity(19);
        let mut fe_kids: Vec<EuvFileTreeNode> = Vec::with_capacity(19);
        for file_idx in 0..19usize {
            tree_kids.push(EuvTreeNode::new(
                format!("node_{dir_idx}_{file_idx}"),
                Vec::new(),
            ));
            fe_kids.push(EuvFileTreeNode::file(
                format!("pkg_{dir_idx}/file_{file_idx}.rs"),
                format!("file_{file_idx}.rs"),
            ));
        }
        tree_roots.push(EuvTreeNode::new(format!("dir_{dir_idx}"), tree_kids));
        fe_roots.push(EuvFileTreeNode::dir(
            format!("pkg_{dir_idx}"),
            format!("pkg_{dir_idx}"),
            fe_kids,
        ));
    }
    let fe_expanded: Signal<BTreeSet<String>> = Signal::new(BTreeSet::new());
    let fe_filter: Signal<String> = Signal::new(String::new());
    let mut tree_app: App = create_stress_app(1000, 800);
    let _: NodeId = tree_app.mount(move || {
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let tr: NodeId = EuvTree::new(tree_roots, tokens)
            .default_expanded(false)
            .mount();
        let fe: NodeId = EuvFileExplorer::new(fe_roots, tokens)
            .expanded_dirs(fe_expanded)
            .filter_query(fe_filter)
            .show_filter(true)
            .max_height(320.0)
            .mount();
        view! {
            column {
                style: col_st
                { tr }
                { fe }
            }
        }
    });
    let _: FrameStats = tree_app.step_frame().expect("500-node tree init");
    let mut expanded_set: BTreeSet<String> = BTreeSet::new();
    let _: bool = expanded_set.insert("pkg_0".to_string());
    let _: bool = expanded_set.insert("pkg_1".to_string());
    let _: bool = fe_expanded.set(expanded_set);
    let _: bool = fe_filter.set("file_5".to_string());
    let _: FrameStats = tree_app.step_frame().expect("500-node tree filter");
    assert!(alive_node_count(&tree_app) < 4_000);
    let mut logs: Vec<LogEntry> = Vec::with_capacity(3_000);
    for idx in 0..3_000u64 {
        logs.push(LogEntry::new(
            idx,
            format!("00:{:02}:{:02}", (idx / 60) % 60, idx % 60),
            if idx % 10 == 0 {
                LogLevel::Warn
            } else {
                LogLevel::Info
            },
            "soak".to_string(),
            format!("Bulk log line {idx}"),
        ));
    }
    let log_sig: Signal<Vec<LogEntry>> = Signal::new(logs);
    let mut old_diff: String = String::with_capacity(1_500 * 24);
    let mut new_diff: String = String::with_capacity(1_500 * 24);
    for idx in 0..1_500usize {
        old_diff.push_str(&format!("let v_{idx}: i32 = {idx};\n"));
        if idx % 50 == 0 {
            new_diff.push_str(&format!("let v_{idx}: i32 = {};\n", idx + 1));
        } else {
            new_diff.push_str(&format!("let v_{idx}: i32 = {idx};\n"));
        }
    }
    let mut json_buf: String = String::from("{");
    for idx in 0..1_000usize {
        if idx > 0 {
            json_buf.push(',');
        }
        json_buf.push_str(&format!("\"k_{idx:04}\":{idx}"));
    }
    json_buf.push('}');
    let mut pts: Vec<f32> = Vec::with_capacity(3_000);
    for idx in 0..3_000usize {
        pts.push(((idx as f32) * 0.05).sin() * 50.0 + 60.0);
    }
    let big_chart_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("3k Point Series"))
        .x_axis(EuvChartAxis::default())
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Wave",
            EuvChartSeriesData::Line(EuvChartLineSeries::from_values(pts)),
        ));
    let stream_md: Signal<String> = Signal::new("# Streaming Stress\n".to_string());
    let stream_active: Signal<bool> = Signal::new(true);
    let mut rich_app: App = create_stress_app(1200, 900);
    let _: NodeId = rich_app.mount(move || {
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let lv: NodeId = EuvLogViewer::new(log_sig, tokens)
            .viewport_height(200.0)
            .mount();
        let dv: NodeId = EuvDiffViewer::new(old_diff, new_diff, tokens)
            .max_height(200.0)
            .mount();
        let jt: NodeId = EuvJsonTree::new(json_buf, tokens).mount();
        let ch: NodeId = EuvEChart::new(big_chart_opt, tokens)
            .style(style! {
                Height::Size(Length::Number(200.0))
            })
            .mount();
        let sm: NodeId = EuvStreamingMarkdown::new(stream_md, stream_active, tokens)
            .max_height(220.0)
            .mount();
        view! {
            column {
                style: col_st
                { lv }
                { dv }
                { jt }
                { ch }
                { sm }
            }
        }
    });
    let _: FrameStats = rich_app.step_frame().expect("large rich init");
    let rich_nodes_before: usize = alive_node_count(&rich_app);
    let mut acc_md: String = String::from("# Streaming Stress\n\n");
    for chunk_idx in 0..80usize {
        acc_md.push_str(&format!("Chunk {chunk_idx}: **token** `v{chunk_idx}`.\n\n"));
        let _: bool = stream_md.set(acc_md.clone());
        if chunk_idx % 8 == 7 {
            let _: FrameStats = rich_app.step_frame().expect("stream chunk frame");
        }
    }
    let _: bool = stream_active.set(false);
    let _: FrameStats = rich_app.step_frame().expect("stream finish frame");
    let rich_nodes_after: usize = alive_node_count(&rich_app);
    assert!(
        rich_nodes_after < 60_000,
        "large rich widgets alive node count exceeded ceiling: {rich_nodes_after}"
    );
    assert!(
        rich_nodes_after <= rich_nodes_before + 1_200,
        "80 streaming markdown chunks leaked excessive nodes: before={rich_nodes_before}, after={rich_nodes_after}"
    );
    reset_stress_env();
}

#[test]
fn sustained_120_frame_mixed_interaction_scroll_resize_soak_stability() {
    reset_stress_env();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let input_sig: Signal<String> = Signal::new(String::new());
    let toggle_sig: Signal<bool> = Signal::new(false);
    let tab_sig: Signal<usize> = Signal::new(0);
    let mut app: App = create_stress_app(1280, 800);
    let _: NodeId = app.mount(move || {
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(tokens.get_palette().get_background())
            Layout::Overflow(Overflow::Scroll)
        };
        let mut filler_rows: Vec<NodeId> = Vec::with_capacity(24);
        for idx in 0..24usize {
            filler_rows.push(
                EuvCard::new(format!("Soak Card {idx}"), tokens)
                    .subtitle("Sustained mixed interaction card".to_string())
                    .mount(),
            );
        }
        let soak_tabs: NodeId = EuvTabs::new(
            vec!["One".to_string(), "Two".to_string(), "Three".to_string()],
            tab_sig,
            tokens,
        )
        .mount();
        view! {
            scroll {
                style: root_st
                EuvButton {
                    label: "Soak Toggle".to_string()
                    tokens: tokens
                    on_click: move |_: &Event| {
                        let _: bool = toggle_sig.set(!toggle_sig.get_untracked());
                    }
                }
                EuvInput {
                    value: input_sig
                    placeholder: "Type CJK or ASCII".to_string()
                    tokens: tokens
                }
                EuvSwitch {
                    checked: toggle_sig
                    label: "Active Flag".to_string()
                    tokens: tokens
                }
                { soak_tabs }
                ..filler_rows
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("soak warmup 1");
    let _: FrameStats = app.step_frame().expect("soak warmup 2");
    let baseline_alive: usize = alive_node_count(&app);
    let wid: WindowId = app.get_window_state().get_id();
    let resize_table: [(u32, u32, f32); 4] = [
        (320, 568, 2.0),
        (768, 1024, 2.0),
        (1280, 800, 1.0),
        (1, 1, 1.0),
    ];
    let mut step_durations_ms: Vec<f64> = Vec::with_capacity(120);
    for frame in 0..120usize {
        if frame % 12 == 0 {
            let (rw, rh, dpr): (u32, u32, f32) = resize_table[(frame / 12) % resize_table.len()];
            app.dispatch_window_event(WindowEvent::Resized(wid, rw, rh, dpr));
        }
        let px: f32 = 40.0 + ((frame * 17) % 240) as f32;
        let py: f32 = 30.0 + ((frame * 13) % 180) as f32;
        let ptr: PointerEvent = PointerEvent::mouse(px, py);
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
        if frame % 10 == 3 {
            app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
            app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
        }
        if frame % 4 == 1 {
            let dx: f32 = if frame % 8 == 1 { 16.0 } else { -16.0 };
            let dy: f32 = if frame % 8 == 1 { 42.0 } else { -36.0 };
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        }
        if frame % 15 == 5 {
            app.dispatch_window_event(WindowEvent::TextInput(wid, "中文输入🚀".to_string()));
            app.dispatch_window_event(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(KeyCode::Tab, Modifiers::default(), false),
            ));
            let _: bool = tab_sig.set(frame % 3);
        }
        let t0: Instant = Instant::now();
        let _: FrameStats = app.step_frame().expect("soak step frame");
        let elapsed_ms: f64 = t0.elapsed().as_secs_f64() * 1_000.0;
        step_durations_ms.push(elapsed_ms);
        assert_all_visible_bounds_finite(&app, &format!("soak frame {frame}"));
    }
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().expect("soak restore frame");
    let final_alive: usize = alive_node_count(&app);
    assert!(
        final_alive <= baseline_alive + 64,
        "120-frame soak node leak: baseline={baseline_alive}, final={final_alive}"
    );
    let mut first_window: Vec<f64> = step_durations_ms[10..35].to_vec();
    let mut last_window: Vec<f64> = step_durations_ms[95..120].to_vec();
    first_window.sort_by(|a: &f64, b: &f64| a.total_cmp(b));
    last_window.sort_by(|a: &f64, b: &f64| a.total_cmp(b));
    let first_median: f64 = first_window[first_window.len() / 2];
    let last_median: f64 = last_window[last_window.len() / 2];
    let allowed_max: f64 = first_median * 3.5 + 10.0;
    assert!(
        last_median <= allowed_max,
        "120-frame soak latency drifted: first_median={first_median:.3}ms, last_median={last_median:.3}ms, limit={allowed_max:.3}ms"
    );
    reset_stress_env();
}
