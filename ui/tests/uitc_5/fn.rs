use super::*;

fn step_close_animation(app: &mut App, frames: usize) {
    for _ in 0..frames {
        let _: FrameStats = app.step_game_frame(0.025).unwrap();
    }
}

fn find_a11y_btn_center(app: &App, label: &str, ordinal: usize) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut seen: usize = 0;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(a11y) = item_count.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Button
                    && a11y.get_label() == label
                    && let Some(blue_val) = tree.node_screen_bounds(nid)
                {
                    if seen == ordinal {
                        return Some(Point::new(
                            blue_val.get_x() + blue_val.get_width() * 0.5,
                            blue_val.get_y() + blue_val.get_height() * 0.5,
                        ));
                    }
                    seen += 1;
                }
            }
            None
        },
        None,
    )
}

fn click_pt(app: &mut App, point_coords: Point) {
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
    let _: FrameStats = app.step_frame().unwrap();
}

fn render_canvas_commands(app: &App, canvas_id: NodeId) -> Vec<DrawCommand> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let Some(node) = tree.get_node(canvas_id) else {
                return Vec::new();
            };
            let bounds: Rect = tree
                .node_screen_bounds(canvas_id)
                .unwrap_or_else(|| Rect::new(0.0, 0.0, 200.0, 12.0));
            let mut display_list: DisplayList = DisplayList::default();
            if let Some(callback_fn) = node.canvas_callback()
                && let Ok(mut factor_val) = callback_fn.try_borrow_mut()
            {
                factor_val(bounds, &mut display_list);
            }
            display_list.get_commands().clone()
        },
        Vec::new(),
    )
}

#[test]
fn all_34_themes_display_and_data_display_radii_and_contrast() {
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    for scheme in DesignScheme::all().into_iter() {
        for mode in modes.into_iter() {
            ReactiveRuntime::reset();
            clear_provided_theme();
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            for tone in [
                EuvTone::Neutral,
                EuvTone::Primary,
                EuvTone::Success,
                EuvTone::Warning,
                EuvTone::Destructive,
            ] {
                let (bg, fg): (Color, Color) = tone.colors(palette);
                let eff_bg: Color = blend_over(bg, palette.get_background());
                assert!(
                    contrast_ratio(fg, eff_bg) >= CONTRAST_MIN_TEXT,
                    "tone {tone:?} failed contrast in {scheme:?} {mode:?}"
                );
            }
            let (sel_bg, sel_fg): (Color, Color) = EuvTree::row_colors(palette, true);
            let eff_sel: Color = blend_over(sel_bg, palette.get_card());
            assert!(
                contrast_ratio(sel_fg, eff_sel) >= CONTRAST_MIN_TEXT,
                "EuvTree selected fg failed contrast in {scheme:?} {mode:?}"
            );
            let mut win: WindowConfig = WindowConfig::default();
            win.set_size(420, 680).set_render(RenderConfig::software());
            let mut config_spec: AppConfig = AppConfig::default();
            config_spec.set_window(win);
            let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
            let mut app: App = App::new(config_spec).unwrap();
            let badge_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let tag_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let avatar_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let progress_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let spinner_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let timeline_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let tree_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let b_c: Rc<Cell<NodeId>> = Rc::clone(&badge_slot);
            let t_c: Rc<Cell<NodeId>> = Rc::clone(&tag_slot);
            let a_c: Rc<Cell<NodeId>> = Rc::clone(&avatar_slot);
            let p_c: Rc<Cell<NodeId>> = Rc::clone(&progress_slot);
            let s_c: Rc<Cell<NodeId>> = Rc::clone(&spinner_slot);
            let tl_c: Rc<Cell<NodeId>> = Rc::clone(&timeline_slot);
            let tr_c: Rc<Cell<NodeId>> = Rc::clone(&tree_slot);
            let sel_sig: Signal<Option<String>> = Signal::new(Some("Alpha".to_string()));
            let _: NodeId = app.mount(move || {
                let badge: NodeId =
                    EuvBadge::new("Live".to_string(), EuvTone::Primary, tokens).mount();
                let tag: NodeId = EuvTag::new("Rust".to_string(), EuvTone::Success, tokens).mount();
                let avatar: NodeId = EuvAvatar::new("EV".to_string(), 36.0, tokens).mount();
                let progress: NodeId = EuvProgress::new(0.5, tokens)
                    .style(style! {
                        Height::Size(Length::Number(10.0))
                    })
                    .mount();
                let spinner: NodeId = EuvSpinner::new(24.0, tokens).mount();
                let timeline: NodeId = EuvTimeline::new(
                    vec![EuvTimelineItem::new(
                        "Shipped".to_string(),
                        "now".to_string(),
                        "Zero stale captures".to_string(),
                    )],
                    tokens,
                )
                .mount();
                let tree: NodeId = EuvTree::new(
                    vec![
                        EuvTreeNode::new("Alpha".to_string(), Vec::new()),
                        EuvTreeNode::new("Beta".to_string(), Vec::new()),
                    ],
                    tokens,
                )
                .selected(sel_sig)
                .mount();
                let alert: NodeId = EuvAlert::new(
                    "Notice".to_string(),
                    "Contrast checked".to_string(),
                    EuvTone::Warning,
                    tokens,
                )
                .mount();
                b_c.set(badge);
                t_c.set(tag);
                a_c.set(avatar);
                p_c.set(progress);
                s_c.set(spinner);
                tl_c.set(timeline);
                tr_c.set(tree);
                let column_ninth_style: Style = style! {
                    Width::Size(Length::Number(420.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                view! {
                    column {
                        style: column_ninth_style
                        { badge }
                        { tag }
                        { avatar }
                        { progress }
                        { spinner }
                        { timeline }
                        { tree }
                        { alert }
                    }
                }
            });
            let stats: FrameStats = app.step_frame().unwrap();
            assert_ne!(stats.get_frame_hash(), 0);
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    for pill_id in [
                        badge_slot.get(),
                        tag_slot.get(),
                        avatar_slot.get(),
                        progress_slot.get(),
                        spinner_slot.get(),
                    ] {
                        let red_val: CornerRadius = tree
                            .get_node(pill_id)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius();
                        assert_eq!(red_val, CornerRadius::all(RADIUS_PILL));
                    }
                    let tl_row: NodeId = tree.children_iter(timeline_slot.get()).next().unwrap();
                    let tl_dot: NodeId = tree.children_iter(tl_row).next().unwrap();
                    assert_eq!(
                        tree.get_node(tl_dot)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius(),
                        CornerRadius::all(RADIUS_PILL)
                    );
                    let tr_id: NodeId = tree_slot.get();
                    let tr_bounds: Rect = tree.node_screen_bounds(tr_id).unwrap();
                    let tr_children: Vec<NodeId> = tree.children_vec(tr_id);
                    assert_eq!(tr_children.len(), 2);
                    let r0: Rect = tree.node_screen_bounds(tr_children[0]).unwrap();
                    let r1: Rect = tree.node_screen_bounds(tr_children[1]).unwrap();
                    let inset_left: f32 = r0.get_x() - tr_bounds.get_x();
                    let inset_right: f32 = tr_bounds.right() - r0.right();
                    let inset_top: f32 = r0.get_y() - tr_bounds.get_y();
                    let inset_bottom: f32 = tr_bounds.bottom() - r1.bottom();
                    let row_gap: f32 = r1.get_y() - r0.bottom();
                    assert!((inset_left - inset_right).abs() <= 0.5);
                    assert!((inset_top - inset_bottom).abs() <= 0.5);
                    assert!((row_gap - CONTROL_INSET).abs() <= 0.5);
                },
                (),
            );
        }
    }
}

#[test]
fn progress_end_caps_and_live_theme_switch_for_progress_spinner_and_tree() {
    ReactiveRuntime::reset();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme_state.clone());
    let init_tokens: ThemeTokens = theme_state.current_tokens();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 600).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let p0_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let p50_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let p100_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let spin_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tree_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let p0_c: Rc<Cell<NodeId>> = Rc::clone(&p0_slot);
    let p50_c: Rc<Cell<NodeId>> = Rc::clone(&p50_slot);
    let p100_c: Rc<Cell<NodeId>> = Rc::clone(&p100_slot);
    let sp_c: Rc<Cell<NodeId>> = Rc::clone(&spin_slot);
    let tr_c: Rc<Cell<NodeId>> = Rc::clone(&tree_slot);
    let rt_c: Rc<Cell<NodeId>> = Rc::clone(&root_slot);
    let tree_sel: Signal<Option<String>> = Signal::new(Some("Core".to_string()));
    let _: NodeId = app.mount(move || {
        let p0: NodeId = EuvProgress::new(0.0, init_tokens)
            .style(style! {
                Height::Size(Length::Number(10.0))
            })
            .mount();
        let p50: NodeId = EuvProgress::new(0.5, init_tokens)
            .style(style! {
                Height::Size(Length::Number(10.0))
            })
            .mount();
        let p100: NodeId = EuvProgress::new(1.0, init_tokens)
            .style(style! {
                Height::Size(Length::Number(10.0))
            })
            .mount();
        let spin: NodeId = EuvSpinner::new(28.0, init_tokens).mount();
        let tree: NodeId = EuvTree::new(
            vec![
                EuvTreeNode::new("Core".to_string(), Vec::new()),
                EuvTreeNode::new("Renderer".to_string(), Vec::new()),
            ],
            init_tokens,
        )
        .selected(tree_sel)
        .mount();
        p0_c.set(p0);
        p50_c.set(p50);
        p100_c.set(p100);
        sp_c.set(spin);
        tr_c.set(tree);
        let column_eighth_style: Style = style! {
            Width::Size(Length::Number(400.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let node_id: NodeId = view! {
            column {
                style: column_eighth_style
                { p0 }
                { p50 }
                { p100 }
                { spin }
                { tree }
            }
        };
        rt_c.set(node_id);
        node_id
    });
    let _: FrameStats = app.step_frame().unwrap();
    let init_p: ThemePalette = init_tokens.get_palette();
    let cmds_0: Vec<DrawCommand> = render_canvas_commands(&app, p0_slot.get());
    assert_eq!(cmds_0.len(), 1);
    assert!(matches!(
        cmds_0[0],
        DrawCommand::FillRoundedRect { color, radius, .. }
            if color == init_p.get_secondary() && radius == CornerRadius::all(RADIUS_PILL)
    ));
    let cmds_100: Vec<DrawCommand> = render_canvas_commands(&app, p100_slot.get());
    assert_eq!(cmds_100.len(), 1);
    assert!(matches!(
        cmds_100[0],
        DrawCommand::FillRoundedRect { color, radius, .. }
            if color == init_p.get_primary() && radius == CornerRadius::all(RADIUS_PILL)
    ));
    let cmds_50: Vec<DrawCommand> = render_canvas_commands(&app, p50_slot.get());
    assert_eq!(cmds_50.len(), 6);
    assert!(matches!(cmds_50[0], DrawCommand::PushClip(_)));
    assert!(matches!(
        cmds_50[1],
        DrawCommand::FillRoundedRect { color, radius, .. }
            if color == init_p.get_primary() && radius == CornerRadius::all(RADIUS_PILL)
    ));
    assert!(matches!(cmds_50[2], DrawCommand::PopClip));
    assert!(matches!(cmds_50[3], DrawCommand::PushClip(_)));
    assert!(matches!(
        cmds_50[4],
        DrawCommand::FillRoundedRect { color, radius, .. }
            if color == init_p.get_secondary() && radius == CornerRadius::all(RADIUS_PILL)
    ));
    assert!(matches!(cmds_50[5], DrawCommand::PopClip));
    theme_state.select_scheme(DesignScheme::Supabase);
    theme_state.toggle_mode();
    let next_tokens: ThemeTokens = theme_state.current_tokens();
    let next_p: ThemePalette = next_tokens.get_palette();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            remap_subtree_theme_in_place(tree, root_slot.get(), init_tokens, next_tokens);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let cmds_50_next: Vec<DrawCommand> = render_canvas_commands(&app, p50_slot.get());
    assert!(matches!(
        cmds_50_next[1],
        DrawCommand::FillRoundedRect { color, .. } if color == next_p.get_primary()
    ));
    assert!(matches!(
        cmds_50_next[4],
        DrawCommand::FillRoundedRect { color, .. } if color == next_p.get_secondary()
    ));
    let spin_cmds: Vec<DrawCommand> = render_canvas_commands(&app, spin_slot.get());
    assert_eq!(spin_cmds.len(), 8);
    assert!(matches!(
        spin_cmds[7],
        DrawCommand::Line { color, .. } if color == next_p.get_primary()
    ));
    let _: bool = tree_sel.set(Some("Renderer".to_string()));
    let _: FrameStats = app.step_frame().unwrap();
    let (expected_bg, expected_fg): (Color, Color) = EuvTree::row_colors(next_p, true);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let rows: Vec<NodeId> = tree.children_vec(tree_slot.get());
            assert_eq!(rows.len(), 2);
            let active_row: NodeId = rows[1];
            let active_lbl: NodeId = tree.children_iter(active_row).next().unwrap();
            assert!(tree.is_theme_owned(active_row));
            assert!(tree.is_theme_owned(active_lbl));
            assert_eq!(
                tree.get_node(active_row)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(expected_bg)
            );
            assert_eq!(
                tree.get_node(active_lbl)
                    .unwrap()
                    .style_ref()
                    .get_text()
                    .get_color(),
                expected_fg
            );
            assert!(
                contrast_ratio(expected_fg, blend_over(expected_bg, next_p.get_card()))
                    >= CONTRAST_MIN_TEXT
            );
        },
        (),
    );
    clear_provided_theme();
}

#[test]
fn media_players_live_theme_switch_and_interaction_have_zero_stale_colors() {
    ReactiveRuntime::reset();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme_state.clone());
    let init_tokens: ThemeTokens = theme_state.current_tokens();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(460, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let audio_sig: Signal<AudioTrack> = Signal::new(AudioTrack::sample_synth_wav());
    let audio_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let a_c: Rc<Cell<NodeId>> = Rc::clone(&audio_slot);
    let _: NodeId = app.mount(move || {
        let player: NodeId = EuvAudioPlayer::new(audio_sig, init_tokens).mount();
        a_c.set(player);
        let column_seventh_style: Style = style! {
            Width::Size(Length::Number(460.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: column_seventh_style
                { player }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    theme_state.select_scheme(DesignScheme::Cupertino);
    theme_state.toggle_mode();
    let next_tokens: ThemeTokens = theme_state.current_tokens();
    let next_p: ThemePalette = next_tokens.get_palette();
    let _: bool = {
        if let Some(mut updated_value) = audio_sig.try_get_untracked() {
            {
                let transform_val: &mut AudioTrack = &mut updated_value;
                transform_val.seek(3.0);
            }
            audio_sig.set(updated_value)
        } else {
            false
        }
    };
    let _: FrameStats = app.step_frame().unwrap();
    let waveform_canvas: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            for cid in tree.children_iter(audio_slot.get()) {
                if let Some(item_count) = tree.get_node(cid)
                    && matches!(item_count.get_kind(), NodeKind::Canvas(_))
                    && matches!(item_count.style_ref().get_layout().get_height(), Length::Number(height_val) if (height_val - 56.0).abs() < 0.5)
                {
                    return cid;
                }
            }
            NodeId::default()
        },
        NodeId::default(),
    );
    assert_ne!(waveform_canvas, NodeId::default());
    let cmds: Vec<DrawCommand> = render_canvas_commands(&app, waveform_canvas);
    assert!(matches!(
        cmds[0],
        DrawCommand::FillRoundedRect { color, .. } if color == next_p.get_muted()
    ));
    let has_next_primary: bool = cmds.iter().any(|cmd: &DrawCommand| {
        matches!(cmd, DrawCommand::FillRoundedRect { color, .. } if *color == next_p.get_primary())
    });
    assert!(has_next_primary);
    clear_provided_theme();
}

#[test]
fn fullscreen_overlays_uniform_toolbar_heights_and_animated_close_and_reopen() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let ctrl_sm: f32 = tokens.get_geometry().get_control_sm();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let table_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let mermaid_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chart_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let t_c: Rc<Cell<NodeId>> = Rc::clone(&table_slot);
    let c_c: Rc<Cell<NodeId>> = Rc::clone(&code_slot);
    let m_c: Rc<Cell<NodeId>> = Rc::clone(&mermaid_slot);
    let ch_c: Rc<Cell<NodeId>> = Rc::clone(&chart_slot);
    let _: NodeId = app.mount(move || {
        let tbl: NodeId = EuvTable::new(
            vec!["Col".to_string()],
            vec![vec!["Val".to_string()]],
            tokens,
        )
        .mount();
        let node_id: NodeId = EuvCodeBlock::new("fn ok() {}".to_string(), tokens)
            .language("rust")
            .mount();
        let mm: NodeId = EuvMermaid::new("flowchart LR\nA --> B".to_string(), tokens).mount();
        let opt: EuvChartOption = EuvChartOption::default()
            .title(EuvChartTitle::new("Bench".to_string()))
            .toolbox(EuvChartToolbox::default())
            .x_axis(EuvChartAxis::category(vec![
                "A".to_string(),
                "B".to_string(),
            ]))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "S",
                EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![10.0, 20.0])),
            ));
        let ch: NodeId = EuvEChart::new(opt, tokens)
            .style(style! {
                Height::Size(Length::Number(140.0))
            })
            .mount();
        t_c.set(tbl);
        c_c.set(node_id);
        m_c.set(mm);
        ch_c.set(ch);
        let scroll_secondary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(480.0))
            Height::Size(Length::Number(720.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            scroll {
                style: scroll_secondary_style
                { tbl }
                { node_id }
                { mm }
                { ch }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for root_id in [
                table_slot.get(),
                code_slot.get(),
                mermaid_slot.get(),
                chart_slot.get(),
            ] {
                let mut stack: Vec<NodeId> = vec![root_id];
                let mut btn_count: usize = 0;
                while let Some(nid) = stack.pop() {
                    if let Some(item_count) = tree.get_node(nid) {
                        if let Some(a11y) = item_count.a11y_props_ref()
                            && a11y.get_role() == A11yRole::Button
                        {
                            assert_eq!(
                                item_count.style_ref().get_layout().get_height(),
                                Length::Number(ctrl_sm)
                            );
                            btn_count += 1;
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                assert!(btn_count >= 1);
            }
        },
        (),
    );
    fn find_fs_portal_of(alpha_val: &App, parent_root: NodeId) -> NodeId {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                for cid in tree.children_iter(parent_root) {
                    if let Some(node_entry) = tree.get_node(cid)
                        && matches!(node_entry.get_kind(), NodeKind::Portal)
                    {
                        return cid;
                    }
                }
                NodeId::default()
            },
            NodeId::default(),
        )
    }
    for (ord, widget_root) in [
        (0usize, table_slot.get()),
        (1usize, code_slot.get()),
        (2usize, mermaid_slot.get()),
        (3usize, chart_slot.get()),
    ] {
        let portal_id: NodeId = find_fs_portal_of(&app, widget_root);
        assert_ne!(portal_id, NodeId::default());
        let fs_pt: Point = find_a11y_btn_center(&app, "Fullscreen", ord).expect("fullscreen btn");
        click_pt(&mut app, fs_pt);
        step_close_animation(&mut app, 10);
        assert!(is_fullscreen_active());
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let computed_style: Style = tree.get_node(portal_id).unwrap().get_style();
                assert_eq!(computed_style.get_layout().get_display(), Display::Flex);
                assert_eq!(
                    computed_style.get_paint().get_pointer_events(),
                    PointerEvents::Auto
                );
            },
            (),
        );
        let close_pt: Point = find_a11y_btn_center(&app, "Close", 0).expect("close btn");
        click_pt(&mut app, close_pt);
        assert!(!is_fullscreen_active());
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let element_style: Style = tree.get_node(portal_id).unwrap().get_style();
                assert_eq!(
                    element_style.get_paint().get_pointer_events(),
                    PointerEvents::None
                );
                assert_eq!(element_style.get_layout().get_display(), Display::None);
                assert!((element_style.get_paint().get_opacity() - 0.0).abs() < 0.001);
            },
            (),
        );
        click_pt(&mut app, fs_pt);
        step_close_animation(&mut app, 10);
        assert!(is_fullscreen_active());
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let resolved_style: Style = tree.get_node(portal_id).unwrap().get_style();
                assert_eq!(resolved_style.get_layout().get_display(), Display::Flex);
                assert_eq!(
                    resolved_style.get_paint().get_pointer_events(),
                    PointerEvents::Auto
                );
            },
            (),
        );
        let close_pt2: Point = find_a11y_btn_center(&app, "Close", 0).expect("close btn 2");
        click_pt(&mut app, close_pt2);
        step_close_animation(&mut app, 12);
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let node_style: Style = tree.get_node(portal_id).unwrap().get_style();
                assert_eq!(node_style.get_layout().get_display(), Display::None);
                assert_eq!(
                    node_style.get_paint().get_pointer_events(),
                    PointerEvents::None
                );
            },
            (),
        );
    }
    reset_fullscreen_state();
}

#[test]
fn app_shell_mobile_drawer_scrim_tap_closes_after_grabber_drag() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let column_sixth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let sidebar: NodeId = view! {
            column {
                style: column_sixth_style
                text { "Sidebar Item" }
            }
        };
        let column_fifth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(400.0))
        };
        let body: NodeId = view! {
            column {
                style: column_fifth_style
                text { "Body" }
            }
        };
        EuvAppShell::new("QA".to_string(), sidebar, body, tokens).mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let menu_pt: Point = find_a11y_btn_center(&app, "Menu", 0).expect("menu btn");
    click_pt(&mut app, menu_pt);
    step_close_animation(&mut app, 12);
    let (portal_id, grabber_id, panel_id): (NodeId, NodeId, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_portal: NodeId = NodeId::default();
            let mut found_grabber: NodeId = NodeId::default();
            let mut found_panel: NodeId = NodeId::default();
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if matches!(item_count.get_kind(), NodeKind::Portal)
                    && item_count.style_ref().get_layout().get_z_index() == Z_INDEX_DRAWER
                {
                    found_portal = nid;
                    let children: Vec<NodeId> = tree.children_vec(nid);
                    if let Some(&first_child) = children.first() {
                        found_panel = first_child;
                        let pchildren: Vec<NodeId> = tree.children_vec(first_child);
                        if let Some(&last_child) = pchildren.last() {
                            found_grabber = last_child;
                        }
                    }
                    break;
                }
            }
            (found_portal, found_grabber, found_panel)
        },
        (NodeId::default(), NodeId::default(), NodeId::default()),
    );
    assert_ne!(portal_id, NodeId::default());
    assert_ne!(grabber_id, NodeId::default());
    assert_ne!(panel_id, NodeId::default());
    let grabber_b: Rect = app
        .get_scene()
        .node_screen_bounds(grabber_id)
        .expect("grabber bounds");
    let gx: f32 = grabber_b.get_x() + grabber_b.get_width() * 0.5;
    let gy: f32 = grabber_b.get_y() + grabber_b.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(gx, gy)));
    let drag_x: f32 = (gx + 55.0).min(340.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(drag_x, gy),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let release_over_panel_x: f32 = 120.0;
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(release_over_panel_x, gy),
    ));
    step_close_animation(&mut app, 4);
    let panel_after_expand: Rect = app
        .get_scene()
        .node_screen_bounds(panel_id)
        .expect("expanded panel bounds");
    let scrim_x: f32 = (panel_after_expand.right() + 10.0).min(385.0);
    let scrim_pt: Point = Point::new(scrim_x, 420.0);
    click_pt(&mut app, scrim_pt);
    step_close_animation(&mut app, 14);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let computed_style: Style = tree.get_node(portal_id).unwrap().get_style();
            assert_eq!(computed_style.get_layout().get_display(), Display::None);
            assert_eq!(
                computed_style.get_paint().get_pointer_events(),
                PointerEvents::None
            );
        },
        (),
    );
}

#[test]
fn media_pdf_and_live_photo_ignore_hidden_or_out_of_bounds_gestures() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let pdf_sig: Signal<PdfDocument> = Signal::new(PdfDocument::sample_pdf());
    let live_sig: Signal<LivePhotoAsset> = Signal::new(LivePhotoAsset::sample_live_photo());
    let wrap_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pdf_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let live_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let w_c: Rc<Cell<NodeId>> = Rc::clone(&wrap_slot);
    let p_c: Rc<Cell<NodeId>> = Rc::clone(&pdf_slot);
    let l_c: Rc<Cell<NodeId>> = Rc::clone(&live_slot);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 900).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let pdf_node: NodeId = EuvPdfViewer::new(pdf_sig, tokens).mount();
        let live_node: NodeId = EuvLivePhoto::new(live_sig, tokens).mount();
        p_c.set(pdf_node);
        l_c.set(live_node);
        let column_quaternary_style: Style = style! {
            Width::Size(Length::Number(360.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(12.0))
        };
        let wrap: NodeId = view! {
            column {
                style: column_quaternary_style
                { pdf_node }
                { live_node }
            }
        };
        w_c.set(wrap);
        let row_tertiary_style: Style = style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(900.0))
        };
        view! {
            row {
                style: row_tertiary_style
                { wrap }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let pdf_b: Rect = app
        .get_scene()
        .node_screen_bounds(pdf_slot.get())
        .expect("pdf bounds");
    let live_b: Rect = app
        .get_scene()
        .node_screen_bounds(live_slot.get())
        .expect("live bounds");
    fn make_gesture(kind: GestureEventKind, point_coords: Point, seq: u64) -> GestureEvent {
        let mut ui_event: GestureEvent = GestureEvent::default();
        ui_event
            .set_sequence(seq)
            .set_kind(kind)
            .set_origin(point_coords)
            .set_position(point_coords)
            .set_scale(1.0)
            .set_pointer_count(1)
            .set_device(PointerDevice::Touch);
        ui_event
    }
    let initial_page: usize = pdf_sig.get_untracked().get_current_page();
    let gesture_sig: Signal<Option<GestureEvent>> = app.get_context().get_gesture();
    let outside: Point = Point::new(760.0, 860.0);
    let _: bool = gesture_sig.set(Some(make_gesture(
        GestureEventKind::SwipeLeft,
        outside,
        101,
    )));
    let _: bool = gesture_sig.set(Some(make_gesture(
        GestureEventKind::LongPress,
        outside,
        102,
    )));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(pdf_sig.get_untracked().get_current_page(), initial_page);
    assert!(!live_sig.get_untracked().get_active_motion());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(item_count) = tree.get_node_mut(wrap_slot.get()) {
                item_count
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::None);
                tree.mark_dirty(wrap_slot.get(), DIRTY_LAYOUT | DIRTY_PAINT);
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let pdf_center: Point = Point::new(
        pdf_b.get_x() + pdf_b.get_width() * 0.5,
        pdf_b.get_y() + pdf_b.get_height() * 0.5,
    );
    let live_center: Point = Point::new(
        live_b.get_x() + live_b.get_width() * 0.5,
        live_b.get_y() + live_b.get_height() * 0.5,
    );
    let _: bool = gesture_sig.set(Some(make_gesture(
        GestureEventKind::SwipeLeft,
        pdf_center,
        103,
    )));
    let _: bool = gesture_sig.set(Some(make_gesture(
        GestureEventKind::LongPress,
        live_center,
        104,
    )));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(pdf_sig.get_untracked().get_current_page(), initial_page);
    assert!(!live_sig.get_untracked().get_active_motion());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node_entry) = tree.get_node_mut(wrap_slot.get()) {
                node_entry
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
                tree.mark_dirty(wrap_slot.get(), DIRTY_LAYOUT | DIRTY_PAINT);
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = gesture_sig.set(Some(make_gesture(
        GestureEventKind::SwipeLeft,
        pdf_center,
        105,
    )));
    let _: bool = gesture_sig.set(Some(make_gesture(
        GestureEventKind::LongPress,
        live_center,
        106,
    )));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(pdf_sig.get_untracked().get_current_page(), initial_page + 1);
    assert!(live_sig.get_untracked().get_active_motion());
    let live_viewport_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(live_slot.get())[1],
        NodeId::default(),
    );
    let live_vp_b: Rect = app
        .get_scene()
        .node_screen_bounds(live_viewport_id)
        .expect("live viewport bounds");
    let vp_pt: Point = Point::new(
        live_vp_b.get_x() + live_vp_b.get_width() * 0.5,
        live_vp_b.get_y() + live_vp_b.get_height() * 0.5,
    );
    let wid: WindowId = app.get_window_state().get_id();
    let down_ptr: PointerEvent = PointerEvent::mouse(vp_pt.get_x(), vp_pt.get_y());
    let cancel_pid: u64 = down_ptr.get_pointer_id();
    app.dispatch_window_event(WindowEvent::PointerDown(wid, down_ptr));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(live_sig.get_untracked().get_active_motion());
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, cancel_pid));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!live_sig.get_untracked().get_active_motion());
}

#[test]
fn number_input_time_picker_pagination_and_resizable_boundary_safety() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let num_sig: Signal<i64> = Signal::new(i64::MAX);
    let time_sig: Signal<(u8, u8)> = Signal::new((255, 255));
    let page_sig: Signal<usize> = Signal::new(usize::MAX);
    let split_sig: Signal<f32> = Signal::new(0.5);
    let res_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let r_c: Rc<Cell<NodeId>> = Rc::clone(&res_slot);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let num_node: NodeId = EuvNumberInput::new(num_sig, tokens)
            .range(10, 5)
            .step(2)
            .mount();
        let time_node: NodeId = EuvTimePicker::new(time_sig, tokens).mount();
        let page_node: NodeId = EuvPagination::new(page_sig, 8, tokens).mount();
        let left: NodeId = view! { text { "L" } };
        let right: NodeId = view! { text { "R" } };
        let res_node: NodeId = EuvResizable::new(left, right, split_sig, tokens).mount();
        r_c.set(res_node);
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Number(640.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(12.0))
        };
        view! {
            column {
                style: column_tertiary_style
                { num_node }
                { time_node }
                { page_node }
                { res_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let plus_pt: Point = find_a11y_btn_center(&app, "+", 0).expect("num plus");
    let minus_pt: Point = find_a11y_btn_center(&app, "-", 0).expect("num minus");
    click_pt(&mut app, plus_pt);
    assert_eq!(num_sig.get_untracked(), 10);
    let _: bool = num_sig.set(i64::MIN);
    click_pt(&mut app, minus_pt);
    assert_eq!(num_sig.get_untracked(), 5);
    let hr_up: Point = find_a11y_btn_center(&app, "+", 1).expect("hr inc");
    let hr_dn: Point = find_a11y_btn_center(&app, "-", 1).expect("hr dec");
    let min_up: Point = find_a11y_btn_center(&app, "+", 2).expect("min inc");
    let min_dn: Point = find_a11y_btn_center(&app, "-", 2).expect("min dec");
    click_pt(&mut app, hr_up);
    click_pt(&mut app, hr_dn);
    click_pt(&mut app, min_up);
    click_pt(&mut app, min_dn);
    let (hh, mm): (u8, u8) = time_sig.get_untracked();
    assert!(hh < 24 && mm < 60);
    let next_pg: Point = find_a11y_btn_center(&app, "Next", 0).expect("next page");
    click_pt(&mut app, next_pg);
    assert_eq!(page_sig.get_untracked(), 8);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let grip_id: NodeId = tree.children_vec(res_slot.get())[1];
            let paint: PaintStyle = tree.get_node(grip_id).unwrap().style_ref().get_paint();
            assert!(paint.get_stop_event_propagation());
            assert!(paint.get_stop_scroll_propagation());
        },
        (),
    );
}

fn uitc_node_center(app: &App, id: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Point {
            let rect_bounds: Rect = tree.node_screen_bounds(id).unwrap_or_default();
            Point::new(
                rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    )
}

fn uitc_page_scroll_y(app: &App, page_id: NodeId) -> f32 {
    app.get_scene().with_read(
        |tree: &SceneTree| -> f32 {
            tree.get_node(page_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    )
}

#[test]
fn inline_scrollable_wheel_chains_to_page_and_modal_backdrop_blocks() {
    let tokens: ThemeTokens = ThemeTokens::default();
    let modal_open: Signal<bool> = Signal::new(false);
    let page_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_c: Rc<Cell<NodeId>> = Rc::clone(&page_slot);
    let short_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let short_c: Rc<Cell<NodeId>> = Rc::clone(&short_slot);
    let long_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let long_c: Rc<Cell<NodeId>> = Rc::clone(&long_slot);
    let modal_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let modal_c: Rc<Cell<NodeId>> = Rc::clone(&modal_slot);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let short_area: NodeId = EuvScrollArea::new(tokens)
            .style(style! {
                Height::Size(Length::Number(100.0))
            })
            .child(view! { text { "S" } })
            .mount();
        let mut long_area_comp: EuvScrollArea = EuvScrollArea::new(tokens).style(style! {
            Height::Size(Length::Number(80.0))
        });
        for _ in 0..10 {
            long_area_comp = long_area_comp.child({
                let row_secondary_style: Style = style! {
                    Height::Size(Length::Number(24.0))
                };
                view! {
                    row {
                        style: row_secondary_style
                        text { "Row" }
                    }
                }
            });
        }
        let long_area: NodeId = long_area_comp.mount();
        let modal_body: NodeId = view! { text { "M" } };
        let modal_node: NodeId =
            EuvModal::new(modal_open, "D".to_string(), modal_body, tokens).mount();
        let mut page_id: NodeId = NodeId::default();
        let column_secondary_style: Style = style! {
            Width::Size(Length::Number(640.0))
            Height::Size(Length::Number(640.0))
        };
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(640.0))
            Height::Size(Length::Number(400.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let view_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1200.0))
        };
        let root: NodeId = view! {
            column {
                style: column_secondary_style
                scroll {
                    node_ref: page_id
                    style: scroll_style
                    { short_area }
                    { long_area }
                    view {
                        style: view_style
                    }
                }
                { modal_node }
            }
        };
        page_c.set(page_id);
        short_c.set(short_area);
        long_c.set(long_area);
        modal_c.set(modal_node);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let page_id: NodeId = page_slot.get();
    let short_id: NodeId = short_slot.get();
    let long_id: NodeId = long_slot.get();
    let short_pt: Point = uitc_node_center(&app, short_id);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(short_pt.get_x(), short_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 50.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_a: f32 = uitc_page_scroll_y(&app, page_id);
    assert!(page_y_a >= 45.0);
    let long_pt: Point = uitc_node_center(&app, long_id);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(long_pt.get_x(), long_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 300.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_after_boundary: f32 = uitc_page_scroll_y(&app, page_id);
    assert!(page_y_after_boundary > page_y_a);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 60.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_chained: f32 = uitc_page_scroll_y(&app, page_id);
    assert!(page_y_chained >= page_y_after_boundary + 50.0);
    let _: bool = modal_open.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_locked: f32 = uitc_page_scroll_y(&app, page_id);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(20.0, 20.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(uitc_page_scroll_y(&app, page_id), page_y_locked);
}

#[test]
fn all_buttons_and_backgrounded_text_components_vertically_center_labels() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route: Signal<String> = Signal::new("/overview".to_string());
    let tab_sig: Signal<usize> = Signal::new(0);
    let seg_sig: Signal<usize> = Signal::new(0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(960, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let root_id: NodeId = app.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/overview".to_string(), "Overview".to_string()).section("CORE"),
            EuvNavItem::new("/controls".to_string(), "Controls".to_string()).section("CORE"),
        ];
        let column_style: Style = style! {
            Width::Size(Length::Number(800.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let row_style: Style = style! {
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_style
                row {
                    style: row_style
                    EuvButton { label: "Small Btn".to_string() tokens: tokens small() }
                    EuvButton { label: "Default Btn".to_string() tokens: tokens }
                    EuvButton { label: "Large Btn".to_string() tokens: tokens large() }
                    EuvBadge { label: "Badge Pill".to_string() tokens: tokens }
                    EuvTag { label: "Tag Pill".to_string() tokens: tokens }
                    EuvKbd { key: "Cmd+K".to_string() tokens: tokens }
                }
                EuvTabs {
                    labels: vec!["First Tab".to_string(), "Second Tab".to_string()]
                    active: tab_sig
                    tokens: tokens
                }
                EuvSegmented {
                    options: vec!["Alpha".to_string(), "Beta".to_string()]
                    selected: seg_sig
                    tokens: tokens
                }
                EuvSidebarNav {
                    items: nav_items
                    active_route: route
                    tokens: tokens
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let expected_labels: [&str; 10] = [
        "Small Btn",
        "Default Btn",
        "Large Btn",
        "Badge Pill",
        "Tag Pill",
        "Cmd+K",
        "First Tab",
        "Alpha",
        "Overview",
        "Controls",
    ];
    let checked: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut count: usize = 0;
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                if let NodeKind::Text(txt) = node.get_kind()
                    && expected_labels.contains(&txt.as_str())
                    && let Some(parent_id) = node.parent_id()
                    && let Some(tb) = tree.node_screen_bounds(nid)
                    && let Some(pb) = tree.node_screen_bounds(parent_id)
                {
                    let txt_cy: f32 = tb.get_y() + tb.get_height() * 0.5;
                    let par_cy: f32 = pb.get_y() + pb.get_height() * 0.5;
                    assert!(
                        (txt_cy - par_cy).abs() <= 1.0,
                        "label '{txt}' cy ({txt_cy}) must vertically center inside parent cy ({par_cy})"
                    );
                    count += 1;
                }
                stack.extend(tree.children_iter(nid));
            }
            count
        },
        0,
    );
    assert_eq!(checked, expected_labels.len());
}

#[test]
fn bottom_nav_icon_paint_is_allocation_free_and_case_invariant() {
    let cases: [(&str, &str, usize); 7] = [
        ("/", "Home", 6),
        ("/other", "☰❖ HOME", 6),
        ("/MARKDOWN", "Docs", 4),
        ("/Lab", "Cases", 4),
        ("/stress", "Stress", 6),
        ("/game3d", "3D", 9),
        ("/unknown", "Other", 5),
    ];
    for (path, label, expected_commands) in cases {
        let mut lower: DisplayList = DisplayList::default();
        let mut mixed: DisplayList = DisplayList::default();
        lower.reset(Size::new(20.0, 18.0), 1.0);
        mixed.reset(Size::new(20.0, 18.0), 1.0);
        draw_bottom_nav_icon(
            Rect::new(0.0, 0.0, 20.0, 18.0),
            &mut lower,
            path,
            label,
            Color::rgb(24, 24, 27),
        );
        draw_bottom_nav_icon(
            Rect::new(0.0, 0.0, 20.0, 18.0),
            &mut mixed,
            &path.to_ascii_uppercase(),
            &label.to_ascii_uppercase(),
            Color::rgb(24, 24, 27),
        );
        assert_eq!(lower.get_commands().len(), expected_commands);
        assert_eq!(lower.get_commands(), mixed.get_commands());
    }
    let mut display_list: DisplayList = DisplayList::default();
    let bounds: Rect = Rect::new(0.0, 0.0, 20.0, 18.0);
    display_list.reset(Size::new(20.0, 18.0), 1.0);
    for _ in 0..4_usize {
        draw_bottom_nav_icon(
            bounds,
            &mut display_list,
            "/markdown",
            "Docs",
            Color::rgb(24, 24, 27),
        );
        display_list.reset(Size::new(20.0, 18.0), 1.0);
    }
    super::virtual_list::begin_allocation_tracking();
    for _ in 0..100_usize {
        draw_bottom_nav_icon(
            bounds,
            &mut display_list,
            "/markdown",
            "Docs",
            Color::rgb(24, 24, 27),
        );
        display_list.reset(Size::new(20.0, 18.0), 1.0);
    }
    let allocations: usize = super::virtual_list::end_allocation_tracking();
    assert_eq!(
        allocations, 0,
        "bottom-nav icon repaint must not allocate after command-buffer warmup"
    );
}

#[test]
fn all_euv_and_bottom_nav_vector_icons_render_continuous_in_bounds_geometry() {
    let icon_names: [EuvIconName; 16] = [
        EuvIconName::Copy,
        EuvIconName::Check,
        EuvIconName::Maximize,
        EuvIconName::Minimize,
        EuvIconName::Close,
        EuvIconName::Search,
        EuvIconName::Sun,
        EuvIconName::Moon,
        EuvIconName::Palette,
        EuvIconName::Menu,
        EuvIconName::Play,
        EuvIconName::Pause,
        EuvIconName::Refresh,
        EuvIconName::Trash,
        EuvIconName::ChevronDown,
        EuvIconName::ArrowLeft,
    ];
    let bounds: Rect = Rect::new(0.0, 0.0, 24.0, 24.0);
    let fg: Color = Color::rgb(24, 24, 27);
    for icon in icon_names {
        let mut display_list: DisplayList = DisplayList::default();
        display_list.reset(Size::new(24.0, 24.0), 2.0);
        draw_euv_icon(icon, bounds, &mut display_list, fg);
        assert!(
            !display_list.is_empty(),
            "EuvIconName::{icon:?} must emit vector commands"
        );
        for cmd in display_list.get_commands().iter() {
            match cmd {
                DrawCommand::Line {
                    from, to, width, ..
                } => {
                    assert!(*width >= 1.2);
                    for sample_point in [*from, *to] {
                        assert!(
                            sample_point.get_x() >= 0.0
                                && sample_point.get_x() <= 24.0
                                && sample_point.get_y() >= 0.0
                                && sample_point.get_y() <= 24.0,
                            "icon {icon:?} line point out of bounds: {sample_point:?}"
                        );
                    }
                }
                DrawCommand::Circle { center, radius, .. } => {
                    assert!(
                        center.get_x() - *radius >= 0.0
                            && center.get_x() + *radius <= 24.0
                            && center.get_y() - *radius >= 0.0
                            && center.get_y() + *radius <= 24.0,
                        "icon {icon:?} circle out of bounds: {center:?} r={radius}"
                    );
                }
                _ => {}
            }
        }
        let gpu_batch: DirectGpuFrameBatch =
            NativeGpuDriver::compile_display_list_direct_gpu_batch(&display_list, None, None, 0);
        assert!(
            !gpu_batch.get_primitives().is_empty(),
            "icon {icon:?} must compile into GPU primitives"
        );
        for prim in gpu_batch.get_primitives().iter() {
            let red_val: [f32; 4] = prim.get_rect();
            assert!(
                red_val[2] >= 2.0 && red_val[3] >= 2.0,
                "icon {icon:?} GPU primitive quad must have padded dimensions: {red_val:?}"
            );
        }
    }
    let mut stress_dl: DisplayList = DisplayList::default();
    draw_bottom_nav_icon(
        Rect::new(0.0, 0.0, 20.0, 18.0),
        &mut stress_dl,
        "/stress",
        "Stress",
        fg,
    );
    let stress_lines: Vec<(Point, Point)> = stress_dl
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::Line { from, to, .. } => Some((*from, *to)),
            _ => None,
        })
        .collect();
    assert_eq!(
        stress_lines.len(),
        6,
        "lightning bolt bottom-nav icon must be a closed 6-segment contour"
    );
    assert!(
        (stress_lines[5].1.get_x() - stress_lines[0].0.get_x()).abs() <= 1e-4
            && (stress_lines[5].1.get_y() - stress_lines[0].0.get_y()).abs() <= 1e-4,
        "lightning bolt contour must close back onto start vertex"
    );
}

#[test]
fn dropdown_select_and_combobox_scroll_only_within_popup_bounds() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(900, 680).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let select_open: Signal<bool> = Signal::new(false);
    let select_idx: Signal<usize> = Signal::new(0);
    let dropdown_open: Signal<bool> = Signal::new(false);
    let dropdown_sel: Signal<Option<usize>> = Signal::new(None);
    let combo_open: Signal<bool> = Signal::new(false);
    let combo_idx: Signal<usize> = Signal::new(0);
    let ctx_open: Signal<bool> = Signal::new(false);
    let page_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_out: Rc<Cell<NodeId>> = Rc::clone(&page_cell);
    let options: Vec<String> = (1..=20usize)
        .map(|i: usize| format!("Option Item {i}"))
        .collect();
    let dd_items: Vec<String> = (1..=20usize)
        .map(|i: usize| format!("Menu Action {i}"))
        .collect();
    let combo_options: Vec<String> = options.clone();
    let ctx_items: Vec<String> = dd_items.clone();
    let _root: NodeId = app.mount(move || {
        let mut page_id: NodeId = NodeId::default();
        let page_style: Style = style! {
            Width::Size(Length::Number(900.0))
            Height::Size(Length::Number(680.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_LG))
            Space::Gap(Length::Number(SPACE_MD))
            Layout::Overflow(Overflow::Scroll)
        };
        let box_style: Style = style! {
            Width::Size(Length::Number(280.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
            Flex::Shrink(FlexFactor::None)
        };
        let filler_style: Style = style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(1200.0))
            Flex::Shrink(FlexFactor::None)
        };
        let root_node: NodeId = view! {
            scroll {
                node_ref: page_id
                style: page_style
                column {
                    style: box_style
                    EuvSelect {
                        options: options.clone()
                        selected: select_idx
                        open: select_open
                        tokens: tokens
                    }
                    EuvDropdown {
                        label: "Actions".to_string()
                        items: dd_items.clone()
                        open: dropdown_open
                        last_selected: Some(dropdown_sel)
                        tokens: tokens
                    }
                    EuvCombobox {
                        options: combo_options.clone()
                        selected: combo_idx
                        open: combo_open
                        tokens: tokens
                    }
                    EuvContextMenu {
                        trigger_label: "Context".to_string()
                        items: ctx_items.clone()
                        open: ctx_open
                        tokens: tokens
                    }
                }
                view {
                    style: filler_style
                }
            }
        };
        page_out.set(page_id);
        root_node
    });
    let _: FrameStats = app.step_frame().unwrap();
    let page_id: NodeId = page_cell.get();
    for toggle_sig in [select_open, dropdown_open, combo_open, ctx_open] {
        let _: bool = toggle_sig.set(true);
        for _ in 0..20usize {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let popup_opt: Option<(NodeId, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.scroll_nodes().iter().copied().find_map(|nid: NodeId| {
                    if nid == page_id || !tree.is_node_visible(nid) {
                        return None;
                    }
                    let node: &SceneNode = tree.get_node(nid)?;
                    let max_y: f32 = node.get_layout_box().get_content_size().get_height()
                        - node.get_layout_box().get_content_bounds().get_height();
                    if max_y > 20.0 {
                        tree.node_screen_bounds(nid).map(|rect: Rect| (nid, rect))
                    } else {
                        None
                    }
                })
            },
            None,
        );
        let (popup_id, popup_rect): (NodeId, Rect) = popup_opt.expect("scrollable popup menu");
        let outside_x: f32 = (popup_rect.right() + 180.0).min(860.0);
        let outside_y: f32 = (popup_rect.get_y() + 40.0).min(640.0);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(outside_x, outside_y),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
        let _: FrameStats = app.step_frame().unwrap();
        let popup_y_outside: f32 = uitc_page_scroll_y(&app, popup_id);
        let page_y_outside: f32 = uitc_page_scroll_y(&app, page_id);
        assert!(
            popup_y_outside.abs() <= 0.01,
            "popup {popup_id:?} rect={popup_rect:?} scrolled outside at ({outside_x},{outside_y}): y={popup_y_outside}"
        );
        assert!(page_y_outside.abs() <= 0.01);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(
                popup_rect.get_x() + popup_rect.get_width() * 0.5,
                popup_rect.get_y() + popup_rect.get_height() * 0.5,
            ),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
        let _: FrameStats = app.step_frame().unwrap();
        let popup_y_inside: f32 = uitc_page_scroll_y(&app, popup_id);
        assert!(popup_y_inside > 40.0);
        assert!(uitc_page_scroll_y(&app, page_id).abs() <= 0.01);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(outside_x, outside_y),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
        let _: FrameStats = app.step_frame().unwrap();
        assert!((uitc_page_scroll_y(&app, popup_id) - popup_y_inside).abs() <= 0.01);
        let _: bool = toggle_sig.set(false);
        for _ in 0..25usize {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
    }
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
}
