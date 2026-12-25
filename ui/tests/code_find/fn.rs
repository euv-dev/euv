use super::*;

fn collect_all_texts(tree: &SceneTree, node_id: NodeId, out: &mut Vec<(NodeId, String)>) {
    if let Some(node) = tree.get_node(node_id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        out.push((node_id, txt.clone()));
    }
    for child in tree.children_vec(node_id) {
        collect_all_texts(tree, child, out);
    }
}

fn find_first_visible_input(tree: &SceneTree, node_id: NodeId) -> Option<NodeId> {
    let node: &SceneNode = tree.get_node(node_id)?;
    if node.layout_ref().get_display() == Display::None {
        return None;
    }
    if matches!(node.get_kind(), NodeKind::Input(_)) {
        return Some(node_id);
    }
    for child in tree.children_vec(node_id) {
        if let Some(found) = find_first_visible_input(tree, child) {
            return Some(found);
        }
    }
    None
}

fn find_button_by_a11y(tree: &SceneTree, node_id: NodeId, label: &str) -> Option<NodeId> {
    let node: &SceneNode = tree.get_node(node_id)?;
    if node.layout_ref().get_display() == Display::None {
        return None;
    }
    if node
        .a11y_props_ref()
        .is_some_and(|a: &A11yProps| a.get_label().as_str() == label)
    {
        return Some(node_id);
    }
    for child in tree.children_vec(node_id) {
        if let Some(found) = find_button_by_a11y(tree, child, label) {
            return Some(found);
        }
    }
    None
}

fn count_nodes_with_bg(tree: &SceneTree, node_id: NodeId, bg: Color) -> usize {
    let Some(node) = tree.get_node(node_id) else {
        return 0;
    };
    if node.layout_ref().get_display() == Display::None {
        return 0;
    }
    let mut count: usize = usize::from(node.style_ref().get_paint().background_color() == Some(bg));
    for child in tree.children_vec(node_id) {
        count += count_nodes_with_bg(tree, child, bg);
    }
    count
}

fn trigger_click(app: &mut App, node_id: NodeId) {
    let handler_opt: Option<EventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id).and_then(|n: &SceneNode| {
                n.get_handlers()
                    .handler_for(&EventKind::Click(Point::default()))
            })
        },
        None,
    );
    if let Some(handler) = handler_opt
        && let Ok(mut guard) = handler.try_borrow_mut()
    {
        let ev: Event = Event::new(node_id, EventKind::Click(Point::default()));
        (guard)(&ev);
    }
}

fn trigger_input_change(app: &mut App, input_id: NodeId, next_val: &str) {
    let handler_opt: Option<EventHandler> = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(input_id)
                && let NodeKind::Input(st) = node.get_mut_kind()
            {
                let _: &mut InputNodeState = st.set_value(next_val.to_string());
            }
            tree.get_node(input_id).and_then(|n: &SceneNode| {
                n.get_handlers()
                    .handler_for(&EventKind::Change(String::new()))
            })
        },
        None,
    );
    if let Some(handler) = handler_opt
        && let Ok(mut guard) = handler.try_borrow_mut()
    {
        let ev: Event = Event::new(input_id, EventKind::Change(next_val.to_string()));
        (guard)(&ev);
    }
}

#[test]
fn code_find_theme_matches_vscode_eva_and_wcag_across_all_34_themes() {
    let light_eva: CodeFindTheme =
        CodeFindTheme::resolve(ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light));
    assert_eq!(
        light_eva.get_widget_bg(),
        Color::hex(CODE_FIND_LIGHT_WIDGET_BG)
    );
    assert_eq!(
        light_eva.get_input_bg(),
        Color::hex(CODE_FIND_LIGHT_INPUT_BG)
    );
    assert_eq!(
        light_eva.get_focus_border(),
        Color::hex(CODE_FIND_LIGHT_FOCUS_BORDER)
    );
    assert_eq!(
        light_eva.get_match_current_bg(),
        Color::hex(CODE_FIND_LIGHT_MATCH_CURRENT_BG)
    );
    assert_eq!(
        light_eva.get_match_current_fg(),
        Color::hex(CODE_FIND_LIGHT_MATCH_CURRENT_FG)
    );
    assert_eq!(
        light_eva.get_match_other_bg(),
        Color::hex(CODE_FIND_LIGHT_MATCH_OTHER_BG)
    );
    let dark_eva: CodeFindTheme =
        CodeFindTheme::resolve(ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark));
    assert_eq!(
        dark_eva.get_widget_bg(),
        Color::hex(CODE_FIND_DARK_WIDGET_BG)
    );
    assert_eq!(dark_eva.get_input_bg(), Color::hex(CODE_FIND_DARK_INPUT_BG));
    assert_eq!(
        dark_eva.get_match_current_bg(),
        Color::hex(CODE_FIND_DARK_MATCH_CURRENT_BG)
    );
    assert_eq!(
        dark_eva.get_match_other_bg(),
        Color::hex(CODE_FIND_DARK_MATCH_OTHER_BG)
    );
    let schemes: [DesignScheme; 17] = [
        DesignScheme::Shadcn,
        DesignScheme::Cupertino,
        DesignScheme::Material,
        DesignScheme::Fluent,
        DesignScheme::AntDesign,
        DesignScheme::Bootstrap,
        DesignScheme::DaisyUi,
        DesignScheme::Geist,
        DesignScheme::HeroUi,
        DesignScheme::Linear,
        DesignScheme::Mantine,
        DesignScheme::Monochrome,
        DesignScheme::Notion,
        DesignScheme::Park,
        DesignScheme::Radix,
        DesignScheme::Stripe,
        DesignScheme::Supabase,
    ];
    for scheme in schemes {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let ft: CodeFindTheme = CodeFindTheme::resolve(tok);
            assert!(ThemeTokens::contrast_ratio(ft.get_widget_fg(), ft.get_widget_bg()) >= 4.5);
            assert!(ThemeTokens::contrast_ratio(ft.get_input_fg(), ft.get_input_bg()) >= 4.5);
            assert!(ThemeTokens::contrast_ratio(ft.get_icon_fg(), ft.get_widget_bg()) >= 4.5);
            assert!(ThemeTokens::contrast_ratio(ft.get_error_fg(), ft.get_widget_bg()) >= 4.5);
            assert!(
                ThemeTokens::contrast_ratio(ft.get_match_current_fg(), ft.get_match_current_bg())
                    >= 7.0
            );
            let active_comp: Color = ft.get_option_active_bg().blend_over(ft.get_input_bg());
            assert!(ThemeTokens::contrast_ratio(ft.get_option_active_fg(), active_comp) >= 4.5);
        }
    }
    let mut dl: DisplayList = DisplayList::default();
    EuvIcon::draw(
        EuvIconName::ArrowUp,
        Rect::new(0.0, 0.0, 16.0, 16.0),
        &mut dl,
        COLOR_WHITE,
    );
    EuvIcon::draw(
        EuvIconName::ArrowDown,
        Rect::new(0.0, 0.0, 16.0, 16.0),
        &mut dl,
        COLOR_WHITE,
    );
    assert!(dl.get_commands().len() >= 6);
}

#[test]
fn code_find_search_engine_covers_literal_case_word_regex_and_errors() {
    let lines: [&str; 4] = [
        "fn FooBar(foo: i32, foo_bar: i32) -> i32 {",
        "    let item_12 = foo + 42;\t// café Café",
        "    let regex_line = \"abc123 xyz_99 {lit}\";",
        "}",
    ];
    let empty_res: CodeFindResult =
        CodeFindState::search_lines(&lines, "", CodeFindOptions::default());
    assert!(empty_res.get_matches().is_empty());
    assert!(empty_res.regex_error().is_none());
    let ci_res: CodeFindResult =
        CodeFindState::search_lines(&lines, "foo", CodeFindOptions::default());
    assert_eq!(ci_res.get_matches().len(), 4);
    let cs_res: CodeFindResult =
        CodeFindState::search_lines(&lines, "foo", CodeFindOptions::new(true, false, false));
    assert_eq!(cs_res.get_matches().len(), 3);
    let ww_res: CodeFindResult =
        CodeFindState::search_lines(&lines, "foo", CodeFindOptions::new(false, true, false));
    assert_eq!(ww_res.get_matches().len(), 2);
    let cs_ww_res: CodeFindResult =
        CodeFindState::search_lines(&lines, "foo", CodeFindOptions::new(true, true, false));
    assert_eq!(cs_ww_res.get_matches().len(), 2);
    let uni_ci: CodeFindResult =
        CodeFindState::search_lines(&lines, "café", CodeFindOptions::default());
    assert_eq!(uni_ci.get_matches().len(), 2);
    let rx_opts: CodeFindOptions = CodeFindOptions::new(false, false, true);
    let rx_digits: CodeFindResult = CodeFindState::search_lines(&lines, r"\b\w+_\d{2}\b", rx_opts);
    assert_eq!(rx_digits.get_matches().len(), 2);
    let rx_alt: CodeFindResult =
        CodeFindState::search_lines(&lines, r"^(?:fn|let)\s+[a-z0-9_]+", rx_opts);
    assert_eq!(rx_alt.get_matches().len(), 1);
    let rx_anchors: CodeFindResult =
        CodeFindState::search_lines(&lines, r"^\}$|\t//|\D+\s+\S+", rx_opts);
    assert!(!rx_anchors.get_matches().is_empty());
    let rx_lazy: CodeFindResult = CodeFindState::search_lines(&lines, r"a.+?3|x.*?9|z??9", rx_opts);
    assert!(!rx_lazy.get_matches().is_empty());
    let rx_class: CodeFindResult = CodeFindState::search_lines(
        &lines,
        r"[^\d\s\W\D\S\w\t\n\ra-zA-Z]+|[0-9]{1,3}|[0-9]{2,}",
        rx_opts,
    );
    assert!(!rx_class.get_matches().is_empty());
    let rx_lit_brace: CodeFindResult =
        CodeFindState::search_lines(&lines, r"\{lit\}|{lit}|a{1,x}|a{x}", rx_opts);
    assert!(!rx_lit_brace.get_matches().is_empty());
    let rx_zero_len: CodeFindResult = CodeFindState::search_lines(&lines, r"a*|^|\B", rx_opts);
    assert!(rx_zero_len.regex_error().is_none());
    let rx_word_wrap: CodeFindResult =
        CodeFindState::search_lines(&lines, r"foo", CodeFindOptions::new(true, true, true));
    assert_eq!(rx_word_wrap.get_matches().len(), 2);
    for bad_pat in [
        "(unclosed",
        "extra)",
        "[unclosed",
        "trailing\\",
        "*bad",
        "[z-a]",
        "a{3,1}",
        "[a-\\]",
        "((((((((((((((((((((((((((((((((((a))))))))))))))))))))))))))))))))))",
    ] {
        let err_res: CodeFindResult = CodeFindState::search_lines(&lines, bad_pat, rx_opts);
        assert!(
            err_res.regex_error().is_some(),
            "expected error for {bad_pat}"
        );
        assert!(err_res.get_matches().is_empty());
    }
    let mut st: CodeFindState = CodeFindState::default();
    let i18n: UiI18nStrings = UiI18nStrings::default();
    assert_eq!(st.counter_label(&i18n), "No results");
    assert!(st.step_next().is_none());
    assert!(st.step_prev().is_none());
    let _: &mut CodeFindState = st.set_open(true).set_query("foo".to_string());
    st.apply_search(ci_res);
    assert!(st.has_matches());
    assert_eq!(st.counter_label(&i18n), "1 of 4");
    assert!(st.step_next().is_some());
    assert_eq!(st.counter_label(&i18n), "2 of 4");
    assert!(st.step_prev().is_some());
    assert_eq!(st.counter_label(&i18n), "1 of 4");
    assert!(st.step_prev().is_some());
    assert_eq!(st.counter_label(&i18n), "4 of 4");
    assert!(st.step_next().is_some());
    assert_eq!(st.counter_label(&i18n), "1 of 4");
    st.toggle_match_case();
    st.toggle_whole_word();
    st.toggle_use_regex();
    assert!(st.get_options().get_match_case());
    assert!(st.get_options().get_whole_word());
    assert!(st.get_options().get_use_regex());
}

#[test]
fn code_block_eager_virtualized_fullscreen_and_diff_viewer_ctrl_f_workflow() {
    UiI18nStrings::reset_default();
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(960, 720).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let theme_state_slot: Rc<RefCell<Option<UiThemeState>>> = Rc::new(RefCell::new(None));
    let theme_state_mount: Rc<RefCell<Option<UiThemeState>>> = Rc::clone(&theme_state_slot);
    let long_tail: String = "x".repeat(2_100);
    let eager_code: String = format!(
        "fn target_fn() {{\n  let alpha = 1;\n\tlet Alpha = alpha + 2;\n  let big = \"{long_tail}alpha\";\n}}"
    );
    let mut virt_lines: Vec<String> = Vec::with_capacity(140);
    for idx in 0..140usize {
        if idx == 120 {
            virt_lines.push("    let needle_virtual_target = 999;".to_string());
        } else {
            virt_lines.push(format!("    let line_{idx} = {idx};"));
        }
    }
    let virt_code: String = virt_lines.join("\n");
    let eager_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let virt_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let diff_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let er_c: Rc<Cell<NodeId>> = Rc::clone(&eager_root_cell);
    let vr_c: Rc<Cell<NodeId>> = Rc::clone(&virt_root_cell);
    let dr_c: Rc<Cell<NodeId>> = Rc::clone(&diff_root_cell);
    let mut old_diff_lines: Vec<String> = vec!["fn top() { let x = 1; }".to_string()];
    let mut new_diff_lines: Vec<String> = vec!["fn top() { let x = 2; }".to_string()];
    for idx in 0..24usize {
        let ln: String = if idx == 12 {
            "\tlet HIDDEN_DIFF_ANCHOR = 42;".to_string()
        } else {
            format!("let unchanged_{idx} = {idx};")
        };
        old_diff_lines.push(ln.clone());
        new_diff_lines.push(ln);
    }
    old_diff_lines.push("fn end_old() {}".to_string());
    new_diff_lines.push("fn end_new() {}".to_string());
    let old_diff: String = old_diff_lines.join("\n");
    let new_diff: String = new_diff_lines.join("\n");
    let _: NodeId = app.mount(move || {
        let theme_st: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        UiThemeState::provide(theme_st.clone());
        *theme_state_mount.borrow_mut() = Some(theme_st);
        let tok: ThemeTokens = UiThemeState::use_live_tokens(ThemeTokens::resolve(
            DesignScheme::Shadcn,
            ThemeMode::Light,
        ));
        let eager_node: NodeId = EuvCodeBlock::new(eager_code.clone(), tok)
            .language("rust")
            .size_mode(EuvCodeBlockSizeMode::Fixed)
            .max_height(200.0)
            .collapsed_by_default(true)
            .show_collapse_button(true)
            .text_select(TextSelectMode::SelectAndCopy)
            .mount();
        let virt_node: NodeId = EuvCodeBlock::new(virt_code.clone(), tok)
            .language("rust")
            .size_mode(EuvCodeBlockSizeMode::Fixed)
            .max_height(200.0)
            .mount();
        let diff_node: NodeId = EuvDiffViewer::new(old_diff.clone(), new_diff.clone(), tok)
            .old_title("a.rs")
            .new_title("b.rs")
            .language("rust")
            .mode(DiffViewMode::Unified)
            .max_height(220.0)
            .collapse_unchanged(true)
            .mount();
        er_c.set(eager_node);
        vr_c.set(virt_node);
        dr_c.set(diff_node);
        let root_col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(8.0))
            Space::Padding(Edges::all(8.0))
        };
        view! {
            column {
                style: root_col_st
                { eager_node }
                { virt_node }
                { diff_node }
            }
        }
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().expect("frame 1");
    let eager_root: NodeId = eager_root_cell.get();
    let virt_root: NodeId = virt_root_cell.get();
    let diff_root: NodeId = diff_root_cell.get();
    let ctrl_f: KeyEvent = KeyEvent::new(
        KeyCode::Character('f'),
        Modifiers::new(false, true, false, false),
        false,
    );
    let enter_key: KeyEvent = KeyEvent::new(KeyCode::Enter, Modifiers::default(), false);
    let shift_enter: KeyEvent = KeyEvent::new(
        KeyCode::Enter,
        Modifiers::new(true, false, false, false),
        false,
    );
    let alt_c: KeyEvent = KeyEvent::new(
        KeyCode::Character('c'),
        Modifiers::new(false, false, true, false),
        false,
    );
    let alt_w: KeyEvent = KeyEvent::new(
        KeyCode::Character('w'),
        Modifiers::new(false, false, true, false),
        false,
    );
    let alt_r: KeyEvent = KeyEvent::new(
        KeyCode::Character('r'),
        Modifiers::new(false, false, true, false),
        false,
    );
    let esc_key: KeyEvent = KeyEvent::new(KeyCode::Escape, Modifiers::default(), false);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_hovered(Some(eager_root));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = app.step_frame().expect("eager find open");
    let eager_input: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_first_visible_input(tree, eager_root),
            None,
        )
        .expect("eager find input visible");
    trigger_input_change(&mut app, eager_input, "alpha");
    let _: FrameStats = app.step_frame().expect("eager find matches");
    let cur_match_bg: Color = Color::hex(CODE_FIND_LIGHT_MATCH_CURRENT_BG);
    let other_match_bg: Color = Color::hex(CODE_FIND_LIGHT_MATCH_OTHER_BG);
    let (cur_hits, other_hits): (usize, usize) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                count_nodes_with_bg(tree, eager_root, cur_match_bg),
                count_nodes_with_bg(tree, eager_root, other_match_bg),
            )
        },
        (0, 0),
    );
    assert_eq!(cur_hits, 1);
    assert!(other_hits >= 3);
    app.dispatch_window_event(WindowEvent::KeyDown(wid, enter_key));
    app.dispatch_window_event(WindowEvent::KeyDown(wid, shift_enter));
    app.dispatch_window_event(WindowEvent::KeyDown(wid, alt_c));
    app.dispatch_window_event(WindowEvent::KeyDown(wid, alt_w));
    app.dispatch_window_event(WindowEvent::KeyDown(wid, alt_r));
    let _: FrameStats = app.step_frame().expect("eager toggles");
    if let Some(btn_case) = app.get_scene().with_read(
        |tree: &SceneTree| find_button_by_a11y(tree, eager_root, "Match Case"),
        None,
    ) {
        trigger_click(&mut app, btn_case);
    }
    if let Some(btn_word) = app.get_scene().with_read(
        |tree: &SceneTree| find_button_by_a11y(tree, eager_root, "Match Whole Word"),
        None,
    ) {
        trigger_click(&mut app, btn_word);
    }
    if let Some(btn_next) = app.get_scene().with_read(
        |tree: &SceneTree| find_button_by_a11y(tree, eager_root, "Next Match"),
        None,
    ) {
        trigger_click(&mut app, btn_next);
    }
    if let Some(btn_prev) = app.get_scene().with_read(
        |tree: &SceneTree| find_button_by_a11y(tree, eager_root, "Previous Match"),
        None,
    ) {
        trigger_click(&mut app, btn_prev);
    }
    trigger_input_change(&mut app, eager_input, "[invalid");
    let _: FrameStats = app.step_frame().expect("invalid regex");
    if let Some(ts) = theme_state_slot.borrow().as_ref() {
        let _: bool = ts.get_scheme().set_if_changed(DesignScheme::Cupertino);
        ts.set_mode_preference(ThemeModePreference::Dark, true);
    }
    let _: FrameStats = app.step_frame().expect("dark theme live update");
    let fs_btn: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_button_by_a11y(tree, eager_root, "Fullscreen"),
            None,
        )
        .expect("fullscreen button");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    let _: FrameStats = app.step_frame().expect("eager find closed");
    assert!(
        app.get_scene()
            .with_read(
                |tree: &SceneTree| find_first_visible_input(tree, eager_root),
                None,
            )
            .is_none()
    );
    trigger_click(&mut app, fs_btn);
    let _: FrameStats = app.step_frame().expect("fullscreen opened");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = app.step_frame().expect("fullscreen find opened");
    let modal_input: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_first_visible_input(tree, tree.get_root()),
            None,
        )
        .expect("fullscreen find input");
    trigger_input_change(&mut app, modal_input, "target_fn");
    let _: FrameStats = app.step_frame().expect("fullscreen find highlighted");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    let _: FrameStats = app.step_frame().expect("fullscreen find closed first");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    let _: FrameStats = app.step_frame().expect("fullscreen modal closed second");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_hovered(Some(virt_root));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = app.step_frame().expect("virt find open");
    let virt_input: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_first_visible_input(tree, virt_root),
            None,
        )
        .expect("virt find input");
    trigger_input_change(&mut app, virt_input, "needle_virtual_target");
    let _: FrameStats = app.step_frame().expect("virt find jumped");
    let virt_hits: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            count_nodes_with_bg(tree, virt_root, Color::hex(CODE_FIND_DARK_MATCH_CURRENT_BG))
        },
        0,
    );
    assert_eq!(virt_hits, 1);
    if let Some(close_btn) = app.get_scene().with_read(
        |tree: &SceneTree| find_button_by_a11y(tree, virt_root, "Close"),
        None,
    ) {
        trigger_click(&mut app, close_btn);
    }
    let _: FrameStats = app.step_frame().expect("virt find closed");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_hovered(Some(diff_root));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = app.step_frame().expect("diff find open");
    let diff_input: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_first_visible_input(tree, diff_root),
            None,
        )
        .expect("diff find input");
    trigger_input_change(&mut app, diff_input, "HIDDEN_DIFF_ANCHOR");
    let _: FrameStats = app.step_frame().expect("diff expanded collapsed hunk");
    let mut diff_texts: Vec<(NodeId, String)> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| collect_all_texts(tree, diff_root, &mut diff_texts),
        (),
    );
    assert!(
        diff_texts
            .iter()
            .any(|(_, s): &(NodeId, String)| s.contains("HIDDEN_DIFF_ANCHOR"))
    );
    let diff_cur_hits: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            count_nodes_with_bg(tree, diff_root, Color::hex(CODE_FIND_DARK_MATCH_CURRENT_BG))
        },
        0,
    );
    assert!(diff_cur_hits >= 1);
    if let Some(sbs_btn) = app.get_scene().with_read(
        |tree: &SceneTree| find_button_by_a11y(tree, diff_root, "Side-by-Side"),
        None,
    ) {
        trigger_click(&mut app, sbs_btn);
    }
    let _: FrameStats = app.step_frame().expect("diff side by side find");
    let sbs_hits: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            count_nodes_with_bg(tree, diff_root, Color::hex(CODE_FIND_DARK_MATCH_CURRENT_BG))
        },
        0,
    );
    assert!(sbs_hits >= 2);
    let mut narrow_cfg: AppConfig = AppConfig::default();
    narrow_cfg.set_window(WindowConfig::default().set_size(320, 640).clone());
    let _: &mut AppConfig = narrow_cfg.set_mode(AppMode::Headless);
    let mut narrow_app: App = App::new(narrow_cfg).expect("narrow app");
    let narrow_code_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ncc: Rc<Cell<NodeId>> = Rc::clone(&narrow_code_cell);
    let _: NodeId = narrow_app.mount(move || {
        let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let cb: NodeId = EuvCodeBlock::new("fn narrow_check() { let v = 1; }".to_string(), tok)
            .language("rust")
            .mount();
        ncc.set(cb);
        cb
    });
    let n_wid: WindowId = narrow_app.get_window_state().get_id();
    let _: FrameStats = narrow_app.step_frame().expect("narrow init");
    narrow_app.dispatch_window_event(WindowEvent::KeyDown(n_wid, ctrl_f));
    let _: FrameStats = narrow_app.step_frame().expect("narrow find open");
    let narrow_cb_id: NodeId = narrow_code_cell.get();
    let (cb_right, close_right): (f32, f32) = narrow_app.get_scene().with_read(
        |tree: &SceneTree| {
            let cb_b: Rect = tree
                .get_node(narrow_cb_id)
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            let close_b: Rect = find_button_by_a11y(tree, narrow_cb_id, "Close")
                .and_then(|cid: NodeId| tree.get_node(cid))
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            (
                cb_b.get_x() + cb_b.get_width(),
                close_b.get_x() + close_b.get_width(),
            )
        },
        (0.0, 0.0),
    );
    assert!(close_right > 0.0 && close_right <= cb_right + 1.0);
    let (top_gap, bottom_gap, ctrl_h_diff): (f32, f32, f32) = narrow_app.get_scene().with_read(
        |tree: &SceneTree| {
            let inp_id: NodeId =
                find_first_visible_input(tree, narrow_cb_id).expect("narrow find input");
            let opt_id: NodeId =
                find_button_by_a11y(tree, narrow_cb_id, "Match Case").expect("narrow match case");
            let wrap_id: NodeId = tree
                .get_node(inp_id)
                .and_then(|n: &SceneNode| n.parent_id())
                .expect("input wrap parent");
            let bar_id: NodeId = tree
                .get_node(wrap_id)
                .and_then(|n: &SceneNode| n.parent_id())
                .expect("find bar parent");
            let inp_b: Rect = tree
                .get_node(inp_id)
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            let opt_b: Rect = tree
                .get_node(opt_id)
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            let wrap_b: Rect = tree
                .get_node(wrap_id)
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            let bar_b: Rect = tree
                .get_node(bar_id)
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            let t_gap: f32 = wrap_b.get_y() - bar_b.get_y();
            let b_gap: f32 =
                (bar_b.get_y() + bar_b.get_height()) - (wrap_b.get_y() + wrap_b.get_height());
            (
                t_gap,
                b_gap,
                (inp_b.get_height() - opt_b.get_height()).abs(),
            )
        },
        (0.0, 0.0, 99.0),
    );
    assert!(top_gap >= 4.0 && bottom_gap >= 4.0);
    assert!(ctrl_h_diff <= 2.5);
}
