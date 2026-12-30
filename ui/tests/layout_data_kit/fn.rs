use super::*;

#[test]
fn layout_data_kit_all_thirty_four_themes_pass_wcag_and_hover_invariance() {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    let statuses: [EuvResultStatus; 4] = [
        EuvResultStatus::Success,
        EuvResultStatus::Info,
        EuvResultStatus::Warning,
        EuvResultStatus::Error,
    ];
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let pal: ThemePalette = tok.get_palette();
            let sec_idle: SurfaceColors = EuvSection::toggle_colors(pal, false, false);
            let sec_hov: SurfaceColors = EuvSection::toggle_colors(pal, true, false);
            let sec_prs: SurfaceColors = EuvSection::toggle_colors(pal, true, true);
            assert_eq!(sec_idle.get_fg(), sec_hov.get_fg());
            assert_eq!(sec_idle.get_fg(), sec_prs.get_fg());
            assert_eq!(sec_idle.get_border(), sec_hov.get_border());
            assert_eq!(sec_idle.get_border(), sec_prs.get_border());
            let btt_idle: SurfaceColors = EuvBackToTop::button_colors(pal, false, false);
            let btt_hov: SurfaceColors = EuvBackToTop::button_colors(pal, true, false);
            let btt_prs: SurfaceColors = EuvBackToTop::button_colors(pal, true, true);
            assert_eq!(btt_idle.get_fg(), btt_hov.get_fg());
            assert_eq!(btt_idle.get_fg(), btt_prs.get_fg());
            assert_eq!(btt_idle.get_border(), btt_hov.get_border());
            assert_eq!(btt_idle.get_border(), btt_prs.get_border());
            assert!(contrast_ratio(btt_idle.get_fg(), btt_idle.get_bg()) >= CONTRAST_MIN_TEXT);
            assert!(
                contrast_ratio(
                    btt_hov.get_fg(),
                    blend_over(btt_hov.get_bg(), pal.get_background())
                ) >= CONTRAST_MIN_TEXT
            );
            for active in [false, true].into_iter() {
                let (_, rail_idle, fg_idle): (Color, Color, Color) =
                    EuvAnchorNav::item_colors(pal, active, false);
                let (bg_hov, rail_hov, fg_hov): (Color, Color, Color) =
                    EuvAnchorNav::item_colors(pal, active, true);
                assert_eq!(fg_idle, fg_hov);
                assert_eq!(rail_idle, rail_hov);
                let comp: Color = blend_over(bg_hov, pal.get_card());
                if active {
                    assert!(contrast_ratio(fg_hov, comp) >= CONTRAST_MIN_TEXT);
                } else {
                    assert!(contrast_ratio(fg_hov, comp) >= CONTRAST_MIN_MUTED);
                }
            }
            let insp_idle: SurfaceColors =
                EuvPropertyInspector::group_header_colors(pal, false, false);
            let insp_hov: SurfaceColors =
                EuvPropertyInspector::group_header_colors(pal, true, false);
            let insp_prs: SurfaceColors =
                EuvPropertyInspector::group_header_colors(pal, true, true);
            assert_eq!(insp_idle.get_fg(), insp_hov.get_fg());
            assert_eq!(insp_idle.get_fg(), insp_prs.get_fg());
            assert_eq!(insp_idle.get_border(), insp_hov.get_border());
            for status in statuses.into_iter() {
                let surf: SurfaceColors = EuvResult::status_surface(status, pal);
                assert!(
                    contrast_ratio(surf.get_fg(), surf.get_bg()) >= CONTRAST_MIN_TEXT,
                    "{scheme:?} {mode:?} {status:?}"
                );
            }
            for zebra in [false, true].into_iter() {
                let row_idle: SurfaceColors = EuvDataGrid::row_colors(pal, false, false, zebra);
                let row_sel: SurfaceColors = EuvDataGrid::row_colors(pal, true, false, zebra);
                let comp_idle: Color = blend_over(row_idle.get_bg(), pal.get_card());
                let comp_sel: Color = blend_over(row_sel.get_bg(), pal.get_card());
                assert!(contrast_ratio(row_idle.get_fg(), comp_idle) >= CONTRAST_MIN_TEXT);
                assert!(contrast_ratio(row_sel.get_fg(), comp_sel) >= CONTRAST_MIN_TEXT);
            }
            let (gut_bg, gut_grip): (Color, Color) = EuvSplitPane::gutter_colors(pal, true, false);
            assert_ne!(gut_bg, gut_grip);
            let alpha: u8 = EuvWatermark::resolved_alpha(0.14, mode);
            assert!(alpha > 0 && alpha < 64);
        }
    }
}

#[test]
fn layout_kit_all_components_mount_and_render_cleanly() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let sec_open: Signal<bool> = Signal::new(true);
    let sw_val: Signal<bool> = Signal::new(true);
    let split_ratio: Signal<f32> = Signal::new(0.45);
    let scroll_y: Signal<f32> = Signal::new(320.0);
    let affix_pinned: Signal<bool> = Signal::new(false);
    let active_anchor: Signal<String> = Signal::new("overview".to_string());
    let fs_sig: Signal<bool> = Signal::new(false);
    let anchor_picked: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let anchor_cb_ref: Rc<RefCell<String>> = Rc::clone(&anchor_picked);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 820).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let header_btn: NodeId = view! {
            EuvButton {
                label: "Save".to_string()
                tokens: tokens
            }
        };
        let setting_sw: NodeId = view! {
            EuvSwitch {
                checked: sw_val
                label: "Enabled".to_string()
                tokens: tokens
            }
        };
        let setting_row: NodeId = view! {
            EuvSettingRow {
                title: "Hardware Acceleration".to_string()
                description: "Prefer native GPU renderer when available.".to_string()
                control: setting_sw
                divider: true
                tokens: tokens
            }
        };
        let section_node: NodeId = view! {
            EuvSection {
                title: "Rendering".to_string()
                subtitle: "Configure pipeline defaults".to_string()
                collapsible: true
                open: sec_open
                tokens: tokens
                { setting_row }
            }
        };
        let grid_node: NodeId = view! {
            EuvResponsiveGrid {
                cols_compact: 1
                cols_medium: 2
                cols_expanded: 3
                gap: SPACE_MD
                tokens: tokens
                EuvCard {
                    title: "Card A".to_string()
                    tokens: tokens
                }
                EuvCard {
                    title: "Card B".to_string()
                    tokens: tokens
                }
                EuvCard {
                    title: "Card C".to_string()
                    tokens: tokens
                }
            }
        };
        let masonry_node: NodeId = view! {
            EuvMasonry {
                cols_compact: 1
                cols_medium: 2
                cols_expanded: 3
                tokens: tokens
                EuvCard {
                    title: "Masonry 1".to_string()
                    tokens: tokens
                }
                EuvCard {
                    title: "Masonry 2".to_string()
                    tokens: tokens
                }
                EuvCard {
                    title: "Masonry 3".to_string()
                    tokens: tokens
                }
                EuvCard {
                    title: "Masonry 4".to_string()
                    tokens: tokens
                }
            }
        };
        let split_first: NodeId = view! { text { "Left Pane" } };
        let split_second: NodeId = view! { text { "Right Pane" } };
        let split_node: NodeId = view! {
            EuvSplitPane {
                ratio: split_ratio
                min_ratio: 0.2
                max_ratio: 0.8
                orientation: EuvSplitOrientation::Horizontal
                first: split_first
                second: split_second
                tokens: tokens
            }
        };
        let tb_btn_l: NodeId = view! {
            EuvButton {
                label: "Filter".to_string()
                variant: EuvButtonVariant::Outline
                size: EuvButtonSize::Small
                tokens: tokens
            }
        };
        let tb_btn_c: NodeId = view! {
            EuvBadge {
                label: "Live".to_string()
                tone: EuvTone::Success
                tokens: tokens
            }
        };
        let tb_btn_r: NodeId = view! {
            EuvButton {
                label: "Export".to_string()
                size: EuvButtonSize::Small
                tokens: tokens
            }
        };
        let toolbar_node: NodeId = EuvToolbar::new(tokens)
            .left_item(tb_btn_l)
            .center_item(tb_btn_c)
            .right_item(tb_btn_r)
            .sticky(true)
            .render();
        let action_bar_node: NodeId = EuvActionBar::new(tokens)
            .leading_item(view! { text { "3 items selected" } })
            .trailing_item(view! {
                EuvButton {
                    label: "Apply".to_string()
                    size: EuvButtonSize::Small
                    tokens: tokens
                }
            })
            .render();
        let anchor_nav: NodeId = EuvAnchorNav::new(
            vec![
                EuvAnchorItem::new("overview".to_string(), "Overview".to_string()),
                EuvAnchorItem::new("details".to_string(), "Details".to_string()).depth(1),
            ],
            active_anchor,
            tokens,
        )
        .on_select(move |slug: &str| {
            if let Ok(mut guard) = anchor_cb_ref.try_borrow_mut() {
                *guard = slug.to_string();
            }
        })
        .render();
        let affix_node: NodeId = EuvAffix::new(view! { text { "Pinned Header" } }, tokens)
            .offset_top(48.0)
            .scroll_offset(scroll_y)
            .pinned(affix_pinned)
            .render();
        let stage_canvas: NodeId = view! {
            view {
                text { "3D Stage" }
            }
        };
        let vp_frame: NodeId = EuvGameViewportFrame::new(stage_canvas, tokens)
            .title("Coastal Engine".to_string())
            .toolbar(toolbar_node)
            .telemetry_bar(action_bar_node)
            .fullscreen_sig(fs_sig)
            .render();
        let stack_node: NodeId = EuvStack::vertical(tokens)
            .gap(SPACE_MD)
            .child(grid_node)
            .child(masonry_node)
            .child(split_node)
            .child(anchor_nav)
            .child(affix_node)
            .render();
        let watermark_node: NodeId = view! {
            EuvWatermark {
                text: "CONFIDENTIAL".to_string()
                angle_deg: -24.0
                opacity: 0.14
                tokens: tokens
            }
        };
        let back_top_node: NodeId = view! {
            EuvBackToTop {
                scroll_offset: scroll_y
                threshold_px: 200.0
                tokens: tokens
            }
        };
        EuvPageScaffold::new("Studio Workspace".to_string(), tokens)
            .eyebrow("EUV LAYOUT KIT".to_string())
            .badge("v0.56".to_string())
            .subtitle("Declarative native page assembly".to_string())
            .header_action(header_btn)
            .child(section_node)
            .child(vp_frame)
            .child(stack_node)
            .child(watermark_node)
            .child(back_top_node)
            .render()
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() >= 20);
    assert!(affix_pinned.get_untracked());
    assert!(EuvBackToTop::should_show(scroll_y.get_untracked(), 200.0));
    let _: bool = scroll_y.set(20.0);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!affix_pinned.get_untracked());
    assert!(!EuvBackToTop::should_show(scroll_y.get_untracked(), 200.0));
    let _: bool = fs_sig.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(fs_sig.get_untracked());
    assert!(EuvOverlayStack::active_count() >= 1);
    let dismissed: bool = EuvOverlayStack::dismiss_top();
    assert!(dismissed);
    assert!(!fs_sig.get_untracked());
    let _: FrameStats = app.step_frame().unwrap();
    reset_fullscreen_state();
}

#[test]
fn stat_grid_constrains_card_content_and_reflows_on_resize() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 820).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let saved: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let capture: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&saved);
    let _: NodeId = app.mount(move || {
        let mut grid: EuvStatGrid = EuvStatGrid::default();
        for value in ["100,000", "No Ellipsis", "Zero VDOM"] {
            let id: NodeId = EuvStatCard::new(
                "Rows".to_string(),
                value.to_string(),
                "Details".to_string(),
                ThemeTokens::default(),
            )
            .mount();
            capture.borrow_mut().push(id);
            grid = grid.card(id);
        }
        grid.mount()
    });
    let wid: WindowId = app.get_window_state().get_id();
    for (width, cols) in [(1280, 3), (820, 2), (390, 1), (1280, 3)] {
        app.dispatch_window_event(WindowEvent::Resized(wid, width, 820, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        let rects: Vec<Rect> = app.get_scene().with_read(
            |tree: &SceneTree| {
                saved
                    .borrow()
                    .iter()
                    .map(|id: &NodeId| {
                        let bounds: Rect = tree.node_screen_bounds(*id).unwrap();
                        for child in tree.children_iter(*id) {
                            let inner: Rect = tree.node_screen_bounds(child).unwrap();
                            assert!(
                                inner.right() <= bounds.right() + 0.5,
                                "{width}: {inner:?} beyond {bounds:?}"
                            );
                        }
                        bounds
                    })
                    .collect()
            },
            Vec::new(),
        );
        for row in rects.chunks(cols) {
            assert!((row.last().unwrap().right() - width as f32).abs() <= 1.0);
            for cell in row {
                assert!((cell.get_y() - row[0].get_y()).abs() <= 1.0);
                assert!((cell.get_width() - row[0].get_width()).abs() <= 1.0);
            }
        }
    }
}

#[test]
fn responsive_grid_keeps_order_and_avoids_orphans_when_three_columns_fit() {
    for count in 0..=96_usize {
        for limit in 0..=12_u16 {
            let rows: Vec<Vec<usize>> = EuvResponsiveGrid::partition_balanced_rows(count, limit);
            let flat: Vec<usize> = rows.iter().flatten().copied().collect();
            assert_eq!(flat, (0..count).collect::<Vec<usize>>());
            for row in &rows {
                assert!((1..=usize::from(limit.max(1))).contains(&row.len()));
                if count > 1 && limit >= 3 {
                    assert!(
                        row.len() > 1,
                        "orphan for {count} items at {limit}: {rows:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn responsive_grid_only_mounts_rows_reachable_by_its_breakpoints() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 820).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root: NodeId = app.mount(|| {
        let mut grid: EuvResponsiveGrid = EuvResponsiveGrid::new(ThemeTokens::default())
            .cols_compact(4)
            .cols_medium(4)
            .cols_expanded(4);
        for _ in 0..120 {
            let cell: NodeId = view! { column {} };
            grid = grid.child(cell);
        }
        grid.mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let sizes: Vec<usize> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.children_iter(root)
                .map(|id: NodeId| tree.children_iter(id).count())
                .collect()
        },
        Vec::new(),
    );
    assert_eq!(sizes.len(), 30);
    assert!(sizes.iter().all(|size: &usize| *size == 4));
}

#[test]
fn split_pane_and_grid_and_masonry_math_invariants_hold() {
    assert_eq!(EuvSplitPane::clamp_ratio(0.01, 0.2, 0.8), 0.2);
    assert_eq!(EuvSplitPane::clamp_ratio(0.99, 0.2, 0.8), 0.8);
    assert_eq!(EuvSplitPane::clamp_ratio(0.5, 0.8, 0.2), 0.5);
    assert_eq!(EuvSplitPane::clamp_ratio(f32::NAN, 0.2, 0.8), 0.5);
    assert_eq!(EuvSplitPane::clamp_ratio(f32::INFINITY, 0.2, 0.8), 0.5);
    assert_eq!(
        EuvResponsiveGrid::resolve_columns(Breakpoint::Compact, 1, 2, 4),
        1
    );
    assert_eq!(
        EuvResponsiveGrid::resolve_columns(Breakpoint::Medium, 1, 2, 4),
        2
    );
    assert_eq!(
        EuvResponsiveGrid::resolve_columns(Breakpoint::Expanded, 1, 2, 4),
        4
    );
    assert_eq!(
        EuvResponsiveGrid::resolve_columns(Breakpoint::Compact, 0, 0, 0),
        1
    );
    assert_eq!(EuvResponsiveGrid::resolve_balanced_columns(4, 3), 2);
    assert_eq!(
        EuvResponsiveGrid::partition_balanced_rows(4, 3),
        vec![vec![0, 1], vec![2, 3]]
    );
    assert_eq!(EuvResponsiveGrid::resolve_balanced_columns(5, 4), 3);
    assert_eq!(
        EuvResponsiveGrid::partition_balanced_rows(5, 4),
        vec![vec![0, 1, 2], vec![3, 4]]
    );
    assert_eq!(EuvResponsiveGrid::resolve_balanced_columns(3, 2), 2);
    assert_eq!(
        EuvResponsiveGrid::partition_balanced_rows(3, 2),
        vec![vec![0, 1], vec![2]]
    );
    let lanes: Vec<Vec<usize>> = EuvMasonry::distribute_indices(7, 3);
    assert_eq!(lanes.len(), 3);
    assert_eq!(lanes[0], vec![0, 3, 6]);
    assert_eq!(lanes[1], vec![1, 4]);
    assert_eq!(lanes[2], vec![2, 5]);
    assert_eq!(EuvDescriptions::resolve_columns(Breakpoint::Compact, 3), 1);
    assert_eq!(EuvDescriptions::resolve_columns(Breakpoint::Medium, 3), 2);
    assert_eq!(EuvDescriptions::resolve_columns(Breakpoint::Expanded, 3), 3);
    let h: f32 =
        EuvGameViewportFrame::resolved_inline_height(Size::new(1280.0, 800.0), 320.0, 16.0 / 9.0);
    assert!((320.0..=680.0).contains(&h));
}

#[test]
fn data_grid_multi_sort_filter_selection_and_pagination_work() {
    ReactiveRuntime::reset();
    let columns: Vec<EuvDataGridColumn> = vec![
        EuvDataGridColumn::new("dept".to_string(), "Department".to_string()),
        EuvDataGridColumn::new("name".to_string(), "Name".to_string()),
        EuvDataGridColumn::new("score".to_string(), "Score".to_string()).numeric(true),
    ];
    let rows: Vec<Vec<String>> = vec![
        vec!["Eng".to_string(), "Zoe".to_string(), "95".to_string()],
        vec!["Design".to_string(), "Amy".to_string(), "88".to_string()],
        vec!["Eng".to_string(), "Bob".to_string(), "120".to_string()],
        vec!["Eng".to_string(), "Cara".to_string(), "42".to_string()],
        vec!["Ops".to_string(), "Dan".to_string(), "77".to_string()],
    ];
    let s1: Vec<EuvDataGridSort> = EuvDataGrid::toggle_column_sort(&[], "dept", false);
    assert_eq!(s1.len(), 1);
    assert_eq!(s1[0].get_direction(), EuvDataGridSortDir::Ascending);
    let s2: Vec<EuvDataGridSort> = EuvDataGrid::toggle_column_sort(&s1, "score", true);
    assert_eq!(s2.len(), 2);
    let s3: Vec<EuvDataGridSort> = EuvDataGrid::toggle_column_sort(&s2, "score", true);
    assert_eq!(s3[1].get_direction(), EuvDataGridSortDir::Descending);
    let multi_sorted: Vec<usize> =
        EuvDataGrid::filter_and_sort_indices(&columns, &rows, "", &s3, &[]);
    assert_eq!(multi_sorted, vec![1, 2, 0, 3, 4]);
    let filtered: Vec<usize> =
        EuvDataGrid::filter_and_sort_indices(&columns, &rows, "eng", &s3, &[]);
    assert_eq!(filtered, vec![2, 0, 3]);
    let (p1, total_p, slice1): (usize, usize, &[usize]) =
        EuvDataGrid::paginate_indices(&filtered, 1, 2);
    assert_eq!(p1, 1);
    assert_eq!(total_p, 2);
    assert_eq!(slice1, &[2, 0]);
    let (p2, _, slice2): (usize, usize, &[usize]) = EuvDataGrid::paginate_indices(&filtered, 99, 2);
    assert_eq!(p2, 2);
    assert_eq!(slice2, &[3]);
    let hidden: Vec<String> = vec!["dept".to_string()];
    let empty_filtered: Vec<usize> =
        EuvDataGrid::filter_and_sort_indices(&columns, &rows, "eng", &[], &hidden);
    assert!(empty_filtered.is_empty());
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let filter_sig: Signal<String> = Signal::new(String::new());
    let sorts_sig: Signal<Vec<EuvDataGridSort>> = Signal::new(s3);
    let sel_sig: Signal<Vec<usize>> = Signal::new(vec![0, 2]);
    let page_sig: Signal<usize> = Signal::new(1);
    let hidden_sig: Signal<Vec<String>> = Signal::new(Vec::new());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1024, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        EuvDataGrid::new(columns.clone(), rows.clone(), tokens)
            .page_size(2)
            .filter(filter_sig)
            .sorts(sorts_sig)
            .selected_rows(sel_sig)
            .page(page_sig)
            .hidden_columns(hidden_sig)
            .render()
    });
    let st1: FrameStats = app.step_frame().unwrap();
    assert_ne!(st1.get_frame_hash(), 0);
    let _: bool = filter_sig.set("no-such-row-match".to_string());
    let st2: FrameStats = app.step_frame().unwrap();
    assert_ne!(st2.get_frame_hash(), 0);
}

#[test]
fn kanban_feedback_tour_notifications_and_inspector_exercise_state() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Cupertino, ThemeMode::Light);
    let cols_init: Vec<EuvKanbanColumn> = vec![
        EuvKanbanColumn::new("todo".to_string(), "To Do".to_string())
            .wip_limit(Some(1))
            .card(
                EuvKanbanCard::new("c1".to_string(), "Design tokens".to_string())
                    .description("Verify all 34 themes".to_string())
                    .priority(EuvKanbanPriority::High)
                    .assignee("Ada Lovelace".to_string())
                    .tags(vec!["ui".to_string()]),
            )
            .card(
                EuvKanbanCard::new("c2".to_string(), "Audit contrast".to_string())
                    .priority(EuvKanbanPriority::Urgent),
            ),
        EuvKanbanColumn::new("done".to_string(), "Done".to_string()).wip_limit(Some(4)),
    ];
    assert!(EuvKanbanBoard::is_over_wip(&cols_init[0]));
    assert!(!EuvKanbanBoard::is_over_wip(&cols_init[1]));
    assert_eq!(cols_init[0].get_cards()[0].assignee_initials(), "AL");
    let moved_cols: Vec<EuvKanbanColumn> =
        EuvKanbanBoard::move_card(&cols_init, "c1", 0, 1).unwrap();
    assert_eq!(moved_cols[0].get_cards().len(), 1);
    assert_eq!(moved_cols[1].get_cards().len(), 1);
    assert!(!EuvKanbanBoard::is_over_wip(&moved_cols[0]));
    assert!(EuvKanbanBoard::move_card(&moved_cols, "missing", 0, 1).is_none());
    let kanban_sig: Signal<Vec<EuvKanbanColumn>> = Signal::new(moved_cols);
    let tour_open: Signal<bool> = Signal::new(true);
    let tour_step: Signal<usize> = Signal::new(0);
    assert_eq!(EuvTour::advance_step(0, 3), Some(1));
    assert_eq!(EuvTour::advance_step(2, 3), None);
    assert_eq!(EuvTour::previous_step(0), 0);
    assert_eq!(EuvTour::previous_step(2), 1);
    let notifs_init: Vec<EuvNotificationEntry> = vec![
        EuvNotificationEntry::new(
            "n1".to_string(),
            "Build Succeeded".to_string(),
            "All 17 schemes passed WCAG AA.".to_string(),
        )
        .timestamp("2m ago".to_string())
        .tone(EuvTone::Success),
        EuvNotificationEntry::new(
            "n2".to_string(),
            "Shader Ready".to_string(),
            "Compiled WGSL pipeline.".to_string(),
        )
        .read(true),
    ];
    assert_eq!(EuvNotificationCenter::unread_count(&notifs_init), 1);
    let read_all: Vec<EuvNotificationEntry> = EuvNotificationCenter::mark_all_read(&notifs_init);
    assert_eq!(EuvNotificationCenter::unread_count(&read_all), 0);
    let toggled: Vec<EuvNotificationEntry> =
        EuvNotificationCenter::toggle_entry_read(&read_all, "n1");
    assert_eq!(EuvNotificationCenter::unread_count(&toggled), 1);
    let dismissed_list: Vec<EuvNotificationEntry> =
        EuvNotificationCenter::dismiss_entry(&toggled, "n2");
    assert_eq!(dismissed_list.len(), 1);
    let notif_sig: Signal<Vec<EuvNotificationEntry>> = Signal::new(dismissed_list);
    let unread_only_sig: Signal<bool> = Signal::new(false);
    let prop_bool: Signal<bool> = Signal::new(true);
    let prop_num: Signal<i64> = Signal::new(4);
    let prop_slider: Signal<f32> = Signal::new(0.65);
    let prop_text: Signal<String> = Signal::new("Ocean".to_string());
    let prop_enum_seg: Signal<usize> = Signal::new(1);
    let prop_enum_sel: Signal<usize> = Signal::new(2);
    let prop_color: Signal<Color> = Signal::new(Color::rgb(64, 160, 255));
    let grp_open: Signal<bool> = Signal::new(true);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1200, 900).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let kanban: NodeId = EuvKanbanBoard::new(kanban_sig, tokens).render();
        let descs: NodeId = EuvDescriptions::new(
            vec![
                EuvDescriptionItem::new("Renderer".to_string(), "WebGPU".to_string())
                    .copyable(true),
                EuvDescriptionItem::new("Frame Time".to_string(), "4.2 ms".to_string()),
            ],
            tokens,
        )
        .title("Telemetry".to_string())
        .columns(2)
        .bordered(true)
        .render();
        let result_ok: NodeId = EuvResult::new(
            EuvResultStatus::Success,
            "Deployment Complete".to_string(),
            tokens,
        )
        .subtitle("Release artifacts verified across targets.".to_string())
        .primary_action(view! {
            EuvButton {
                label: "Open".to_string()
                tokens: tokens
            }
        })
        .secondary_action(view! {
            EuvButton {
                label: "Logs".to_string()
                variant: EuvButtonVariant::Outline
                tokens: tokens
            }
        })
        .render();
        let empty_box: NodeId = EuvEmptyState::new("No Assets Yet".to_string(), tokens)
            .description("Import a 3D mesh or shader to begin.".to_string())
            .action(view! {
                EuvButton {
                    label: "Import".to_string()
                    tokens: tokens
                }
            })
            .render();
        let notifs: NodeId = EuvNotificationCenter::new(notif_sig, tokens)
            .unread_only(unread_only_sig)
            .render();
        let inspector: NodeId = EuvPropertyInspector::new(
            vec![
                EuvPropertyGroup::new("Material".to_string())
                    .open_signal(grp_open)
                    .field(EuvPropertyField::bool_field("Cast Shadows", prop_bool))
                    .field(EuvPropertyField::number_field(
                        "Subdivisions",
                        prop_num,
                        Some(0),
                        Some(8),
                        1,
                    ))
                    .field(EuvPropertyField::slider_field(
                        "Roughness",
                        prop_slider,
                        0.0,
                        1.0,
                        "",
                    ))
                    .field(EuvPropertyField::text_field(
                        "Name",
                        prop_text,
                        "Enter label",
                    ))
                    .field(EuvPropertyField::enum_field(
                        "Shading",
                        vec!["Lit".to_string(), "Wire".to_string(), "Unlit".to_string()],
                        prop_enum_seg,
                    ))
                    .field(EuvPropertyField::enum_field(
                        "Preset",
                        vec![
                            "Matte".to_string(),
                            "Chrome".to_string(),
                            "Glass".to_string(),
                            "Wood".to_string(),
                            "Water".to_string(),
                        ],
                        prop_enum_sel,
                    ))
                    .field(EuvPropertyField::color_field(
                        "Base Color",
                        prop_color,
                        Vec::new(),
                    ))
                    .field(EuvPropertyField::read_only("Triangles", "24,576")),
            ],
            tokens,
        )
        .render();
        let tour: NodeId = EuvTour::new(
            tour_open,
            tour_step,
            vec![
                EuvTourStep::new("Welcome".to_string(), "Explore the layout kit.".to_string())
                    .target_label("Toolbar"),
                EuvTourStep::new(
                    "Inspector".to_string(),
                    "Edit live material signals.".to_string(),
                )
                .target_label("Material"),
            ],
            tokens,
        )
        .render();
        EuvStack::vertical(tokens)
            .child(kanban)
            .child(descs)
            .child(result_ok)
            .child(empty_box)
            .child(notifs)
            .child(inspector)
            .child(tour)
            .render()
    });
    let st: FrameStats = app.step_frame().unwrap();
    assert_ne!(st.get_frame_hash(), 0);
    assert!(EuvOverlayStack::active_count() >= 1);
    let _: bool = tour_step.set(1);
    let _: FrameStats = app.step_frame().unwrap();
    let closed_tour: bool = EuvOverlayStack::dismiss_top();
    assert!(closed_tour);
    assert!(!tour_open.get_untracked());
    let _: bool = prop_bool.set(false);
    let _: bool = prop_num.set(6);
    let _: bool = prop_slider.set(0.25);
    let _: bool = prop_text.set("Marble".to_string());
    let _: bool = prop_enum_seg.set(2);
    let _: bool = prop_color.set(Color::rgb(255, 128, 32));
    let _: bool = grp_open.set(false);
    let _: bool = unread_only_sig.set(true);
    let st2: FrameStats = app.step_frame().unwrap();
    assert_ne!(st2.get_frame_hash(), 0);
}

fn collect_visible_nodes(tree: &SceneTree) -> Vec<NodeId> {
    let mut visited: Vec<NodeId> = Vec::new();
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(id) = stack.pop() {
        let Some(node) = tree.get_node(id) else {
            continue;
        };
        if node.style_ref().get_layout().get_display() == Display::None {
            continue;
        }
        visited.push(id);
        let children: Vec<NodeId> = tree.children_vec(id);
        for child in children.into_iter().rev() {
            stack.push(child);
        }
    }
    visited
}

fn find_node_center_by_a11y(
    app: &App,
    target_role: A11yRole,
    label_contains: &str,
) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found: Option<Point> = None;
            for id in collect_visible_nodes(tree).into_iter() {
                let Some(node) = tree.get_node(id) else {
                    continue;
                };
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == target_role
                    && a11y.get_label().contains(label_contains)
                {
                    let b: Rect = tree
                        .node_screen_bounds(id)
                        .unwrap_or_else(|| node.get_layout_box().get_bounds());
                    if b.get_width() > 0.0 && b.get_height() > 0.0 {
                        found = Some(Point::new(
                            b.get_x() + b.get_width() * 0.5,
                            b.get_y() + b.get_height() * 0.5,
                        ));
                        break;
                    }
                }
            }
            found
        },
        None,
    )
}

fn find_node_center_by_text(app: &App, exact_text: &str) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found: Option<Point> = None;
            for id in collect_visible_nodes(tree).into_iter() {
                let Some(node) = tree.get_node(id) else {
                    continue;
                };
                if let NodeKind::Text(content) = node.get_kind()
                    && content == exact_text
                {
                    let b: Rect = tree
                        .node_screen_bounds(id)
                        .unwrap_or_else(|| node.get_layout_box().get_bounds());
                    if b.get_width() > 0.0 && b.get_height() > 0.0 {
                        found = Some(Point::new(
                            b.get_x() + b.get_width() * 0.5,
                            b.get_y() + b.get_height() * 0.5,
                        ));
                        break;
                    }
                }
            }
            found
        },
        None,
    )
}

fn dispatch_click_at(app: &mut App, pt: Point) {
    let wid: WindowId = WindowId::default();
    let ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        pt,
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

#[test]
fn split_pane_drag_clamping_double_click_reset_and_vertical_mode() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let h_ratio: Signal<f32> = Signal::new(0.4);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 500).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let a: NodeId = view! { text { "Pane A" } };
        let b: NodeId = view! { text { "Pane B" } };
        let sp_style: Style = style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(400.0))
        };
        EuvSplitPane::new(h_ratio, a, b, tokens)
            .min_ratio(0.2)
            .max_ratio(0.8)
            .default_ratio(0.5)
            .orientation(EuvSplitOrientation::Horizontal)
            .style(sp_style)
            .render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let gutter_pt: Point =
        find_node_center_by_a11y(&app, A11yRole::Slider, "Resize split panes").unwrap();
    let wid: WindowId = WindowId::default();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            gutter_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(790.0, gutter_pt.get_y()),
    ));
    assert!((h_ratio.get_untracked() - 0.8).abs() < 1e-4);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(10.0, gutter_pt.get_y()),
    ));
    assert!((h_ratio.get_untracked() - 0.2).abs() < 1e-4);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(10.0, gutter_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let gutter_pt2: Point =
        find_node_center_by_a11y(&app, A11yRole::Slider, "Resize split panes").unwrap();
    dispatch_click_at(&mut app, gutter_pt2);
    dispatch_click_at(&mut app, gutter_pt2);
    assert!((h_ratio.get_untracked() - 0.5).abs() < 1e-4);
    let v_ratio: Signal<f32> = Signal::new(0.5);
    let mut win2: WindowConfig = WindowConfig::default();
    win2.set_size(600, 400).set_render(RenderConfig::software());
    let mut cfg2: AppConfig = AppConfig::default();
    cfg2.set_window(win2);
    let _: &mut AppConfig = cfg2.set_mode(AppMode::Headless);
    let mut app2: App = App::new(cfg2).unwrap();
    let _: NodeId = app2.mount(move || {
        let top: NodeId = view! { text { "Top Pane" } };
        let bot: NodeId = view! { text { "Bottom Pane" } };
        let sp_style: Style = style! {
            Width::Size(Length::Number(600.0))
            Height::Size(Length::Number(400.0))
        };
        EuvSplitPane::new(v_ratio, top, bot, tokens)
            .min_ratio(0.25)
            .max_ratio(0.75)
            .orientation(EuvSplitOrientation::Vertical)
            .style(sp_style)
            .render()
    });
    let _: FrameStats = app2.step_frame().unwrap();
    let v_gutter: Point =
        find_node_center_by_a11y(&app2, A11yRole::Slider, "Resize split panes").unwrap();
    app2.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            v_gutter,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app2.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(v_gutter.get_x(), 395.0),
    ));
    assert!((v_ratio.get_untracked() - 0.75).abs() < 1e-4);
    app2.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(v_gutter.get_x(), 395.0),
    ));
}

#[test]
fn interactive_clicks_drive_section_anchor_copy_back_to_top_and_tour() {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let sec_open: Signal<bool> = Signal::new(true);
    let active_anchor: Signal<String> = Signal::new("intro".to_string());
    let scroll_y: Signal<f32> = Signal::new(420.0);
    let tour_open: Signal<bool> = Signal::new(true);
    let tour_step: Signal<usize> = Signal::new(0);
    let copied_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let copied_ref: Rc<RefCell<String>> = Rc::clone(&copied_val);
    let selected_anchor: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let selected_ref: Rc<RefCell<String>> = Rc::clone(&selected_anchor);
    let finished_flag: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let finished_ref: Rc<Cell<bool>> = Rc::clone(&finished_flag);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1024, 900).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let sec: NodeId = EuvSection::new("General".to_string(), tokens)
            .collapsible(true)
            .open(sec_open)
            .child(view! { text { "Section Body" } })
            .render();
        let nav: NodeId = EuvAnchorNav::new(
            vec![
                EuvAnchorItem::new("intro".to_string(), "Intro".to_string()),
                EuvAnchorItem::new("api".to_string(), "API Reference".to_string()),
            ],
            active_anchor,
            tokens,
        )
        .on_select(move |slug: &str| {
            if let Ok(mut guard) = selected_ref.try_borrow_mut() {
                *guard = slug.to_string();
            }
        })
        .render();
        let desc: NodeId = EuvDescriptions::new(
            vec![
                EuvDescriptionItem::new("Commit".to_string(), "537e4433".to_string())
                    .copyable(true),
            ],
            tokens,
        )
        .on_copy(move |val: &str| {
            if let Ok(mut guard) = copied_ref.try_borrow_mut() {
                *guard = val.to_string();
            }
        })
        .render();
        let btt: NodeId = EuvBackToTop::new(scroll_y, tokens)
            .threshold_px(200.0)
            .render();
        let wm: NodeId = EuvWatermark::new("PREVIEW".to_string(), tokens).render();
        let res_info: NodeId =
            EuvResult::new(EuvResultStatus::Info, "Info".to_string(), tokens).render();
        let res_warn: NodeId =
            EuvResult::new(EuvResultStatus::Warning, "Warn".to_string(), tokens).render();
        let res_err: NodeId =
            EuvResult::new(EuvResultStatus::Error, "Error".to_string(), tokens).render();
        let tour: NodeId = EuvTour::new(
            tour_open,
            tour_step,
            vec![
                EuvTourStep::new("Step One".to_string(), "First step".to_string()),
                EuvTourStep::new("Step Two".to_string(), "Final step".to_string()),
            ],
            tokens,
        )
        .on_finish(move || {
            finished_ref.set(true);
        })
        .render();
        EuvStack::vertical(tokens)
            .child(sec)
            .child(nav)
            .child(desc)
            .child(res_info)
            .child(res_warn)
            .child(res_err)
            .child(wm)
            .child(btt)
            .child(tour)
            .render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wm_pointer_none: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut ok: bool = false;
            for id in collect_visible_nodes(tree).into_iter() {
                if let Some(node) = tree.get_node(id)
                    && let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_label().contains("watermark")
                {
                    ok = node.style_ref().get_paint().get_pointer_events() == PointerEvents::None;
                }
            }
            ok
        },
        false,
    );
    assert!(wm_pointer_none);
    let next_pt: Point = find_node_center_by_text(&app, "Next").unwrap();
    dispatch_click_at(&mut app, next_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(tour_step.get_untracked(), 1);
    let finish_pt: Point = find_node_center_by_text(&app, "Finish").unwrap();
    dispatch_click_at(&mut app, finish_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!tour_open.get_untracked());
    assert!(finished_flag.get());
    let sec_btn: Point =
        find_node_center_by_a11y(&app, A11yRole::Button, "Toggle section visibility").unwrap();
    dispatch_click_at(&mut app, sec_btn);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!sec_open.get_untracked());
    let anchor_pt: Point = find_node_center_by_a11y(&app, A11yRole::Link, "API Reference").unwrap();
    dispatch_click_at(&mut app, anchor_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(active_anchor.get_untracked(), "api");
    assert_eq!(selected_anchor.borrow().as_str(), "api");
    let copy_pt: Point = find_node_center_by_a11y(&app, A11yRole::Button, "Copy value").unwrap();
    dispatch_click_at(&mut app, copy_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(copied_val.borrow().as_str(), "537e4433");
    let btt_pt: Point = find_node_center_by_a11y(&app, A11yRole::Button, "Back to top").unwrap();
    dispatch_click_at(&mut app, btt_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(scroll_y.get_untracked(), 0.0);
}

#[test]
fn interactive_clicks_drive_datagrid_kanban_notifications_and_inspector() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Material, ThemeMode::Light);
    let sorts_sig: Signal<Vec<EuvDataGridSort>> = Signal::new(Vec::new());
    let sel_sig: Signal<Vec<usize>> = Signal::new(Vec::new());
    let page_sig: Signal<usize> = Signal::new(1);
    let columns: Vec<EuvDataGridColumn> = vec![
        EuvDataGridColumn::new("name".to_string(), "Asset".to_string()),
        EuvDataGridColumn::new("size".to_string(), "KB".to_string()).numeric(true),
    ];
    let rows: Vec<Vec<String>> = vec![
        vec!["MeshB".to_string(), "200".to_string()],
        vec!["MeshA".to_string(), "50".to_string()],
        vec!["MeshC".to_string(), "120".to_string()],
    ];
    let kanban_sig: Signal<Vec<EuvKanbanColumn>> = Signal::new(vec![
        EuvKanbanColumn::new("col0".to_string(), "Backlog".to_string()).card(EuvKanbanCard::new(
            "card1".to_string(),
            "Shader".to_string(),
        )),
        EuvKanbanColumn::new("col1".to_string(), "Active".to_string()),
    ]);
    let move_log: Rc<RefCell<Option<(String, usize, usize)>>> = Rc::new(RefCell::new(None));
    let move_ref: Rc<RefCell<Option<(String, usize, usize)>>> = Rc::clone(&move_log);
    let notif_sig: Signal<Vec<EuvNotificationEntry>> =
        Signal::new(vec![EuvNotificationEntry::new(
            "id1".to_string(),
            "Alert One".to_string(),
            "Unread notification".to_string(),
        )]);
    let grp_open: Signal<bool> = Signal::new(true);
    let prop_flag: Signal<bool> = Signal::new(true);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1200, 2200)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let grid: NodeId = EuvDataGrid::new(columns.clone(), rows.clone(), tokens)
            .page_size(2)
            .sorts(sorts_sig)
            .selected_rows(sel_sig)
            .page(page_sig)
            .render();
        let board: NodeId = EuvKanbanBoard::new(kanban_sig, tokens)
            .on_move(move |cid: &str, from_c: usize, to_c: usize| {
                if let Ok(mut guard) = move_ref.try_borrow_mut() {
                    *guard = Some((cid.to_string(), from_c, to_c));
                }
            })
            .render();
        let notifs: NodeId = EuvNotificationCenter::new(notif_sig, tokens).render();
        let insp: NodeId = EuvPropertyInspector::new(
            vec![
                EuvPropertyGroup::new("Light".to_string())
                    .open_signal(grp_open)
                    .field(EuvPropertyField::bool_field("Enabled", prop_flag)),
            ],
            tokens,
        )
        .render();
        EuvStack::vertical(tokens)
            .child(grid)
            .child(board)
            .child(notifs)
            .child(insp)
            .render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let sort_pt: Point =
        find_node_center_by_a11y(&app, A11yRole::Button, "Sort column Asset").unwrap();
    dispatch_click_at(&mut app, sort_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(sorts_sig.get_untracked().len(), 1);
    assert_eq!(sorts_sig.get_untracked()[0].get_column_key(), "name");
    let sel_all_pt: Point =
        find_node_center_by_a11y(&app, A11yRole::Checkbox, "Select all visible rows").unwrap();
    dispatch_click_at(&mut app, sel_all_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(sel_sig.get_untracked().len(), 3);
    let next_pg_pt: Point = find_node_center_by_text(&app, "Next").unwrap();
    dispatch_click_at(&mut app, next_pg_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(page_sig.get_untracked(), 2);
    let move_right_pt: Point = find_node_center_by_text(&app, "Next ->").unwrap();
    dispatch_click_at(&mut app, move_right_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(kanban_sig.get_untracked()[0].get_cards().len(), 0);
    assert_eq!(kanban_sig.get_untracked()[1].get_cards().len(), 1);
    assert_eq!(*move_log.borrow(), Some(("card1".to_string(), 0, 1)));
    let mark_all_pt: Point = find_node_center_by_text(&app, "Mark all read").unwrap();
    dispatch_click_at(&mut app, mark_all_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        EuvNotificationCenter::unread_count(&notif_sig.get_untracked()),
        0
    );
    let dismiss_pt: Point = find_node_center_by_text(&app, "Dismiss").unwrap();
    dispatch_click_at(&mut app, dismiss_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(notif_sig.get_untracked().is_empty());
    let collapse_all_pt: Point = find_node_center_by_text(&app, "Collapse All").unwrap();
    dispatch_click_at(&mut app, collapse_all_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!grp_open.get_untracked());
    let expand_all_pt: Point = find_node_center_by_text(&app, "Expand All").unwrap();
    dispatch_click_at(&mut app, expand_all_pt);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(grp_open.get_untracked());
}

#[test]
fn datagrid_clear_outline_vector_check_badge_centering_and_split_pane_auto_height() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let outline_surf: SurfaceColors =
        palette.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
    let sel_sig: Signal<Vec<usize>> = Signal::new(vec![0]);
    let notif_sig: Signal<Vec<EuvNotificationEntry>> =
        Signal::new(vec![EuvNotificationEntry::new(
            "n1".to_string(),
            "Deploy".to_string(),
            "Artifact published".to_string(),
        )]);
    let split_ratio: Signal<f32> = Signal::new(0.5);
    let split_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let split_ref: Rc<Cell<NodeId>> = Rc::clone(&split_cell);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(1000, 1200)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let grid: NodeId = EuvDataGrid::new(
            vec![EuvDataGridColumn::new(
                "name".to_string(),
                "Name".to_string(),
            )],
            vec![vec!["RowAlpha".to_string()]],
            tokens,
        )
        .selected_rows(sel_sig)
        .render();
        let notifs: NodeId = EuvNotificationCenter::new(notif_sig, tokens).render();
        let split: NodeId = EuvSplitPane::new(
            split_ratio,
            view! { text { "Short Left" } },
            view! { text { "Short Right" } },
            tokens,
        )
        .render();
        split_ref.set(split);
        EuvStack::vertical(tokens)
            .child(grid)
            .child(notifs)
            .child(split)
            .render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (clear_ok, mark_ok, check_canvas_ok, badge_centered_ok, unread_centered_ok, split_height): (
        bool,
        bool,
        bool,
        bool,
        bool,
        f32,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut clear_btn_ok: bool = false;
            let mut mark_btn_ok: bool = false;
            let mut has_check_canvas: bool = false;
            let mut sel_badge_ok: bool = false;
            let mut unread_badge_ok: bool = false;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Checkbox
                    && a11y.get_label().as_str() == DATAGRID_SELECT_ROW_A11Y
                {
                    for box_id in tree.children_iter(nid) {
                        let box_bounds: Rect = tree.node_screen_bounds(box_id).unwrap_or_default();
                        for icon_id in tree.children_iter(box_id) {
                            if tree.get_node(icon_id).is_some_and(|child_node: &SceneNode| {
                                matches!(child_node.get_kind(), NodeKind::Canvas(_))
                            }) {
                                let icon_bounds: Rect =
                                    tree.node_screen_bounds(icon_id).unwrap_or_default();
                                let delta_horiz: f32 = (box_bounds.get_x() + box_bounds.get_width() * 0.5)
                                    - (icon_bounds.get_x() + icon_bounds.get_width() * 0.5);
                                let delta_vert: f32 = (box_bounds.get_y() + box_bounds.get_height() * 0.5)
                                    - (icon_bounds.get_y() + icon_bounds.get_height() * 0.5);
                                if delta_horiz.abs() <= 0.5 && delta_vert.abs() <= 0.5 {
                                    has_check_canvas = true;
                                }
                            }
                        }
                    }
                }
                if let NodeKind::Text(txt) = node.get_kind() {
                    let parent_opt: Option<NodeId> = node.parent_id();
                    if txt.as_str() == "Clear"
                        && let Some(btn_id) = parent_opt
                        && let Some(btn_node) = tree.get_node(btn_id)
                    {
                        let paint: &PaintStyle = btn_node.style_ref().paint_ref();
                        clear_btn_ok = paint.background_color() == Some(outline_surf.get_bg())
                            && paint.get_border().get_width() > 0.0;
                    }
                    if txt.as_str() == "Mark all read"
                        && let Some(btn_id) = parent_opt
                        && let Some(btn_node) = tree.get_node(btn_id)
                    {
                        let paint: &PaintStyle = btn_node.style_ref().paint_ref();
                        mark_btn_ok = paint.background_color() == Some(outline_surf.get_bg())
                            && paint.get_border().get_width() > 0.0;
                    }
                    if txt.as_str() == "1 selected"
                        && let Some(badge_id) = parent_opt
                        && let Some(row_id) = tree.get_node(badge_id).and_then(SceneNode::parent_id)
                        && let Some(bb) = tree.node_screen_bounds(badge_id)
                        && let Some(rb) = tree.node_screen_bounds(row_id)
                    {
                        let bcy: f32 = bb.get_y() + bb.get_height() * 0.5;
                        let rcy: f32 = rb.get_y() + rb.get_height() * 0.5;
                        sel_badge_ok = (bcy - rcy).abs() <= 0.75;
                    }
                    if txt.as_str() == "1 unread"
                        && let Some(badge_id) = parent_opt
                        && let Some(row_id) = tree.get_node(badge_id).and_then(SceneNode::parent_id)
                        && let Some(bb) = tree.node_screen_bounds(badge_id)
                        && let Some(rb) = tree.node_screen_bounds(row_id)
                    {
                        let bcy: f32 = bb.get_y() + bb.get_height() * 0.5;
                        let rcy: f32 = rb.get_y() + rb.get_height() * 0.5;
                        unread_badge_ok = (bcy - rcy).abs() <= 0.75;
                    }
                }
            }
            let measured_split_height: f32 = tree
                .node_screen_bounds(split_cell.get())
                .map(|rect_bounds: Rect| rect_bounds.get_height())
                .unwrap_or(999.0);
            (
                clear_btn_ok,
                mark_btn_ok,
                has_check_canvas,
                sel_badge_ok,
                unread_badge_ok,
                measured_split_height,
            )
        },
        (false, false, false, false, false, 999.0),
    );
    assert!(
        clear_ok,
        "DataGrid Clear control must render as a bordered Outline button"
    );
    assert!(
        mark_ok,
        "NotificationCenter Mark all read must render as a bordered Outline button"
    );
    assert!(
        check_canvas_ok,
        "DataGrid selected checkbox must render a centered vector Canvas checkmark"
    );
    assert!(
        badge_centered_ok,
        "DataGrid selected badge must center vertically with sibling toolbar controls"
    );
    assert!(
        unread_centered_ok,
        "NotificationCenter unread badge must center vertically with Mark all read"
    );
    assert!(
        split_height > 20.0 && split_height < 140.0,
        "Horizontal EuvSplitPane must size compactly to short content height: got {split_height:.1}px"
    );
}

#[test]
fn adaptive_split_pane_and_masonry_tightly_hug_content_height_across_breakpoints() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    for (viewport_w, viewport_h) in
        [(390_u32, 844_u32), (820_u32, 900_u32), (1280_u32, 900_u32)].into_iter()
    {
        ReactiveRuntime::reset();
        let ratio_sig: Signal<f32> = Signal::new(0.5);
        let split_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let left_card_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let right_card_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let masonry_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let split_ref: Rc<Cell<NodeId>> = Rc::clone(&split_cell);
        let left_ref: Rc<Cell<NodeId>> = Rc::clone(&left_card_cell);
        let right_ref: Rc<Cell<NodeId>> = Rc::clone(&right_card_cell);
        let masonry_ref: Rc<Cell<NodeId>> = Rc::clone(&masonry_cell);
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(viewport_w, viewport_h)
            .set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).unwrap();
        let _: NodeId = app.mount(move || {
            let left_card: NodeId = view! {
                EuvCard {
                    title: "Primary Pane".to_string()
                    tokens: tokens
                    text { "Drag the center handle or press arrow keys to resize. Double-click resets." }
                }
            };
            let right_card: NodeId = view! {
                EuvCard {
                    title: "Secondary Pane".to_string()
                    tokens: tokens
                    text { "Responsive split ratio stays clamped within min/max bounds." }
                }
            };
            left_ref.set(left_card);
            right_ref.set(right_card);
            let split_node: NodeId = view! {
                EuvSplitPane {
                    ratio: ratio_sig
                    min_ratio: 0.25
                    max_ratio: 0.75
                    orientation: EuvSplitOrientation::Horizontal
                    first: left_card
                    second: right_card
                    tokens: tokens
                }
            };
            split_ref.set(split_node);
            let masonry_node: NodeId = view! {
                EuvMasonry {
                    cols_compact: 1
                    cols_medium: 2
                    cols_expanded: 3
                    tokens: tokens
                    EuvCard {
                        title: "Masonry A".to_string()
                        tokens: tokens
                        text { "Short card body." }
                    }
                    EuvCard {
                        title: "Masonry B".to_string()
                        tokens: tokens
                        text { "Medium card body with extra descriptive detail." }
                    }
                    EuvCard {
                        title: "Masonry C".to_string()
                        tokens: tokens
                        text { "Third card in adaptive masonry." }
                    }
                }
            };
            masonry_ref.set(masonry_node);
            let page_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_MD))
            };
            view! {
                column {
                    style: page_style
                    { split_node }
                    { masonry_node }
                }
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        let (split_h, left_h, right_h, masonry_h, max_lane_h): (f32, f32, f32, f32, f32) =
            app.get_context().get_scene().with_read(
                |tree: &SceneTree| {
                    let sh: f32 = tree
                        .node_screen_bounds(split_cell.get())
                        .map(|rect: Rect| rect.get_height())
                        .unwrap_or(0.0);
                    let lh: f32 = tree
                        .node_screen_bounds(left_card_cell.get())
                        .map(|rect: Rect| rect.get_height())
                        .unwrap_or(0.0);
                    let rh: f32 = tree
                        .node_screen_bounds(right_card_cell.get())
                        .map(|rect: Rect| rect.get_height())
                        .unwrap_or(0.0);
                    let mh: f32 = tree
                        .node_screen_bounds(masonry_cell.get())
                        .map(|rect: Rect| rect.get_height())
                        .unwrap_or(0.0);
                    let mut tallest_lane: f32 = 0.0;
                    for lane_id in tree.children_iter(masonry_cell.get()) {
                        let lane_h: f32 = tree
                            .node_screen_bounds(lane_id)
                            .map(|rect: Rect| rect.get_height())
                            .unwrap_or(0.0);
                        if lane_h > tallest_lane {
                            tallest_lane = lane_h;
                        }
                    }
                    (sh, lh, rh, mh, tallest_lane)
                },
                (0.0, 0.0, 0.0, 0.0, 0.0),
            );
        let expected_split_h: f32 = left_h.max(right_h) + SPACE_SM * 2.0 + 2.0;
        assert!(
            split_h > 40.0 && (split_h - expected_split_h).abs() <= 4.0,
            "EuvSplitPane height must tightly hug content at {viewport_w}x{viewport_h}: split={split_h:.1}px expected={expected_split_h:.1}px (left={left_h:.1}, right={right_h:.1})"
        );
        assert!(
            masonry_h > 40.0 && (masonry_h - max_lane_h).abs() <= 4.0,
            "EuvMasonry height must tightly hug tallest lane at {viewport_w}x{viewport_h}: masonry={masonry_h:.1}px tallest_lane={max_lane_h:.1}px"
        );
    }
}

#[test]
fn section_header_keeps_title_and_trailing_actions_on_one_row_and_wraps_narrow() {
    fn find_rect(app: &App, viewport_w: u32, target: &str) -> Rect {
        app.get_scene()
            .with_read(
                |tree: &SceneTree| -> Option<Rect> {
                    let mut stack: Vec<NodeId> = vec![tree.get_root()];
                    while let Some(nid) = stack.pop() {
                        if let Some(node) = tree.get_node(nid) {
                            if let NodeKind::Text(txt) = node.get_kind()
                                && txt == target
                            {
                                return tree.node_screen_bounds(nid);
                            }
                            stack.extend(tree.children_iter(nid));
                        }
                    }
                    None
                },
                None,
            )
            .unwrap_or_else(|| panic!("missing text node {target:?} at {viewport_w}px"))
    }
    for viewport_w in [220u32, 390u32, 768u32, 1280u32] {
        ReactiveRuntime::reset();
        set_reduced_motion(true);
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win
            .set_size(viewport_w, 600)
            .set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("section header headless app");
        let _: NodeId = app.mount(move || {
            let status_badge: NodeId =
                EuvBadge::new("Active".to_string(), EuvTone::Success, tokens).mount();
            let save_btn: NodeId = EuvButton::new("Save Profile".to_string(), tokens)
                .small()
                .mount();
            let mut section_a: EuvSection = EuvSection::new("系统设定".to_string(), tokens);
            let _: &mut EuvSection = section_a
                .set_trailing_actions(vec![status_badge])
                .set_children(vec![view! { text { "Body A" } }]);
            let mut section_b: EuvSection =
                EuvSection::new("Create / Update Sub-Agent Profile".to_string(), tokens);
            let _: &mut EuvSection = section_b
                .set_subtitle("Manage profile role and default prompt.".to_string())
                .set_trailing_actions(vec![save_btn])
                .set_children(vec![view! { text { "Body B" } }]);
            let mut section_c: EuvSection = EuvSection::new("自动压缩上下文".to_string(), tokens);
            let _: &mut EuvSection = section_c
                .set_collapsible(true)
                .set_children(vec![view! { text { "Body C" } }]);
            let col_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_MD))
                Space::Padding(Edges::all(SPACE_SM))
            };
            view! {
                column {
                    style: col_st
                    { section_a.mount() }
                    { section_b.mount() }
                    { section_c.mount() }
                }
            }
        });
        let _: FrameStats = app.step_frame().expect("section header frame");
        let title_a: Rect = find_rect(&app, viewport_w, "系统设定");
        let badge_a: Rect = find_rect(&app, viewport_w, "Active");
        let title_b: Rect = find_rect(&app, viewport_w, "Create / Update Sub-Agent Profile");
        let btn_b: Rect = find_rect(&app, viewport_w, "Save Profile");
        let title_c: Rect = find_rect(&app, viewport_w, "自动压缩上下文");
        let toggle_c: Rect = find_rect(&app, viewport_w, "Collapse");
        if viewport_w >= 390 {
            let cy_a: f32 = title_a.get_y() + title_a.get_height() * 0.5;
            let cy_badge: f32 = badge_a.get_y() + badge_a.get_height() * 0.5;
            assert!(
                (cy_a - cy_badge).abs() <= 14.0 && badge_a.get_x() > title_a.right(),
                "width={viewport_w}: section A title and badge must share one row: title={title_a:?} badge={badge_a:?}"
            );
            let cy_c: f32 = title_c.get_y() + title_c.get_height() * 0.5;
            let cy_toggle: f32 = toggle_c.get_y() + toggle_c.get_height() * 0.5;
            assert!(
                (cy_c - cy_toggle).abs() <= 14.0 && toggle_c.get_x() > title_c.right(),
                "width={viewport_w}: section C title and toggle must share one row: title={title_c:?} toggle={toggle_c:?}"
            );
            assert!(
                btn_b.get_x() >= title_b.right() - 1.0 && btn_b.get_y() <= title_b.bottom(),
                "width={viewport_w}: section B title and Save Profile must stay on one row: title={title_b:?} btn={btn_b:?}"
            );
        } else {
            assert!(
                btn_b.get_y() >= title_b.bottom() - 1.0,
                "width={viewport_w}: narrow section B Save Profile must wrap below title: title={title_b:?} btn={btn_b:?}"
            );
            assert!(
                btn_b.right() <= (viewport_w as f32) + 1.0,
                "width={viewport_w}: wrapped Save Profile must not clip past viewport: btn={btn_b:?}"
            );
        }
        ReactiveRuntime::reset();
        set_reduced_motion(false);
    }
}

#[test]
fn hot_path_media_inplace_updates_datagrid_hover_selectors_closed_portal_and_chart_cache() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let gif_sig: Signal<GifAnimation> = Signal::new(GifAnimation::sample_neon_gif());
    let mut paused_gif: GifAnimation = GifAnimation::sample_neon_gif();
    paused_gif.set_playing(false);
    let gif_paused_sig: Signal<GifAnimation> = Signal::new(paused_gif);
    let video_sig: Signal<VideoTrack> = Signal::new(VideoTrack::sample_hdr_video());
    let mut playing_video: VideoTrack = VideoTrack::sample_hdr_video();
    playing_video.toggle_play();
    playing_video.set_muted(true);
    let video_play_sig: Signal<VideoTrack> = Signal::new(playing_video);
    let audio_sig: Signal<AudioTrack> = Signal::new(AudioTrack::sample_synth_wav());
    let mut playing_audio: AudioTrack = AudioTrack::sample_synth_wav();
    playing_audio.toggle_play();
    playing_audio.set_muted(true);
    let audio_play_sig: Signal<AudioTrack> = Signal::new(playing_audio);
    let pdf_sig: Signal<PdfDocument> = Signal::new(PdfDocument::sample_pdf());
    let multi_sel: Signal<Vec<usize>> = Signal::new(vec![0]);
    let multi_open: Signal<bool> = Signal::new(false);
    let rich_sel: Signal<String> = Signal::new("opt_0".to_string());
    let rich_open: Signal<bool> = Signal::new(false);
    let multi_options: Vec<String> = (0..64_usize)
        .map(|i: usize| format!("Option {i}"))
        .collect();
    let rich_options: Vec<EuvRichSelectOption> = (0..64_usize)
        .map(|i: usize| EuvRichSelectOption::new(format!("opt_{i}"), format!("Rich {i}")))
        .collect();
    let chart_data: Vec<EuvChartPoint> = vec![
        EuvChartPoint::new("Mon".to_string(), 12.0),
        EuvChartPoint::new("Tue".to_string(), 28.0),
        EuvChartPoint::new("Wed".to_string(), 19.0),
        EuvChartPoint::new("Thu".to_string(), 42.0),
    ];
    let gif_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let video_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let audio_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pdf_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let g_c: Rc<Cell<NodeId>> = Rc::clone(&gif_slot);
    let v_c: Rc<Cell<NodeId>> = Rc::clone(&video_slot);
    let a_c: Rc<Cell<NodeId>> = Rc::clone(&audio_slot);
    let p_c: Rc<Cell<NodeId>> = Rc::clone(&pdf_slot);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(960, 1200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let g: NodeId = EuvGifPlayer::new(gif_sig, tokens).mount();
        let g_paused: NodeId = EuvGifPlayer::new(gif_paused_sig, tokens).mount();
        let v: NodeId = EuvVideoPlayer::new(video_sig, tokens).mount();
        let v_play: NodeId = EuvVideoPlayer::new(video_play_sig, tokens).mount();
        let a: NodeId = EuvAudioPlayer::new(audio_sig, tokens).mount();
        let a_play: NodeId = EuvAudioPlayer::new(audio_play_sig, tokens).mount();
        let p: NodeId = EuvPdfViewer::new(pdf_sig, tokens).mount();
        g_c.set(g);
        v_c.set(v);
        a_c.set(a);
        p_c.set(p);
        let ms: NodeId =
            EuvMultiSelect::new(multi_options.clone(), multi_sel, multi_open, tokens).mount();
        let rs: NodeId =
            EuvRichSelect::new(rich_options.clone(), rich_sel, rich_open, tokens).mount();
        let ch: NodeId = EuvChart::new(
            "Cached Bars".to_string(),
            EuvChartKind::Bar,
            chart_data.clone(),
            tokens,
        )
        .mount();
        let col_st: Style = style! {
            Width::Size(Length::Number(900.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { g }
                { g_paused }
                { v }
                { v_play }
                { a }
                { a_play }
                { p }
                { ms }
                { rs }
                { ch }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let before_children: (Vec<NodeId>, Vec<NodeId>, Vec<NodeId>, Vec<NodeId>, usize) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let alive_before: usize = tree
                    .get_nodes()
                    .iter()
                    .filter(|n: &&SceneNode| n.get_alive())
                    .count();
                (
                    tree.children_vec(gif_slot.get()),
                    tree.children_vec(video_slot.get()),
                    tree.children_vec(audio_slot.get()),
                    tree.children_vec(pdf_slot.get()),
                    alive_before,
                )
            },
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), 0),
        );
    let mut next_gif: GifAnimation = gif_sig.get_untracked();
    next_gif.next_frame();
    let _: bool = gif_sig.set(next_gif);
    let mut next_video: VideoTrack = video_sig.get_untracked();
    next_video.seek(4.0);
    let _: bool = video_sig.set(next_video);
    let mut next_audio: AudioTrack = audio_sig.get_untracked();
    next_audio.seek(2.5);
    let _: bool = audio_sig.set(next_audio);
    let mut next_pdf: PdfDocument = pdf_sig.get_untracked();
    next_pdf.next_page();
    let _: bool = pdf_sig.set(next_pdf);
    let _: FrameStats = app.step_frame().unwrap();

    let media_click_handlers: Vec<(NodeId, EventHandler)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found: Vec<(NodeId, EventHandler)> = Vec::new();
            let click_kind: EventKind = EventKind::Click(Point::default());
            let mut stack: Vec<NodeId> = vec![
                gif_slot.get(),
                video_slot.get(),
                audio_slot.get(),
                pdf_slot.get(),
            ];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid)
                    && node.get_alive()
                {
                    if let Some(handler) = node.get_handlers().handler_for(&click_kind) {
                        found.push((nid, handler));
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            found
        },
        Vec::new(),
    );
    assert!(media_click_handlers.len() >= 10);
    for _round in 0..3_usize {
        for (btn_id, handler) in media_click_handlers.iter() {
            let click_ev: Event = Event::new(*btn_id, EventKind::Click(Point::default()));
            if let Ok(mut guard) = handler.try_borrow_mut() {
                (guard)(&click_ev);
            }
        }
        let _: FrameStats = app.step_frame().unwrap();
    }

    let after_children: (Vec<NodeId>, Vec<NodeId>, Vec<NodeId>, Vec<NodeId>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                (
                    tree.children_vec(gif_slot.get()),
                    tree.children_vec(video_slot.get()),
                    tree.children_vec(audio_slot.get()),
                    tree.children_vec(pdf_slot.get()),
                )
            },
            (Vec::new(), Vec::new(), Vec::new(), Vec::new()),
        );
    assert_eq!(before_children.0, after_children.0);
    assert_eq!(before_children.1, after_children.1);
    assert_eq!(before_children.2, after_children.2);
    assert_eq!(before_children.3, after_children.3);

    let _: bool = multi_open.set_if_changed(true);
    let _: bool = rich_open.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    let alive_after_open: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|n: &&SceneNode| n.get_alive())
                .count()
        },
        0,
    );
    assert!(
        alive_after_open >= before_children.4 + 100,
        "opening 64-option MultiSelect + RichSelect must lazily materialize rows that were skipped while closed: before={} after={}",
        before_children.4,
        alive_after_open
    );
    let _: FrameStats = app.step_frame().unwrap();
    ReactiveRuntime::reset();
}

#[test]
fn datagrid_rc_sharing_hashset_selection_ascii_filter_and_keyboard_paging() {
    ReactiveRuntime::reset();
    assert!(contains_case_insensitive_needle("Alpha", "", true));
    assert!(contains_case_insensitive_needle("Engineering", "ENG", true));
    assert!(!contains_case_insensitive_needle("Go", "rust", true));
    assert!(contains_case_insensitive_needle(
        "中文测试数据",
        "测试",
        false
    ));
    assert!(!contains_case_insensitive_needle(
        "中文测试数据",
        "缺失",
        false
    ));
    let plain_num: GridCellSortKey = precompute_grid_cell_key(" 42.5 ", true);
    assert_eq!(plain_num.0, Some(42.5));
    let currency_num: GridCellSortKey = precompute_grid_cell_key("$1,250.75", true);
    assert_eq!(currency_num.0, Some(1250.75));
    let cols: Vec<EuvDataGridColumn> = vec![
        EuvDataGridColumn::new("name".to_string(), "Name".to_string()),
        EuvDataGridColumn::new("score".to_string(), "Score".to_string()).numeric(true),
    ];
    let rows: Vec<Vec<String>> = (0..25usize)
        .map(|idx: usize| vec![format!("Item {idx:02}"), format!("{}", idx * 10)])
        .collect();
    let sel_sig: Signal<Vec<usize>> = Signal::new((0..25usize).collect());
    let page_sig: Signal<usize> = Signal::new(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("datagrid keyboard paging app");
    let root_id: NodeId = app.mount(move || {
        EuvDataGrid::new(cols.clone(), rows.clone(), tokens)
            .page_size(5)
            .selected_rows(sel_sig)
            .page(page_sig)
            .render()
    });
    let _: FrameStats = app.step_frame().expect("datagrid init frame");
    let grid_id: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<NodeId> {
                let mut stack: Vec<NodeId> = vec![root_id];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Grid)
                        {
                            return Some(nid);
                        }
                        for &child in tree.children_vec(nid).iter().rev() {
                            stack.push(child);
                        }
                    }
                }
                None
            },
            None,
        )
        .expect("EuvDataGrid must expose A11yRole::Grid");
    let wid: WindowId = app.get_window_state().get_id();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(grid_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::PageDown, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("page down");
    assert_eq!(page_sig.get_untracked(), 2);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::End, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("end");
    assert_eq!(page_sig.get_untracked(), 5);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::PageUp, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("page up");
    assert_eq!(page_sig.get_untracked(), 4);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Home, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("home");
    assert_eq!(page_sig.get_untracked(), 1);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('x'), Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("noop key");
    assert_eq!(page_sig.get_untracked(), 1);
    ReactiveRuntime::reset();
}

#[test]
fn notification_components_support_click_to_navigate_callbacks() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let toast_vis: Signal<bool> = Signal::new(true);
    let notif_vis: Signal<bool> = Signal::new(true);
    let sonner_sig: Signal<Vec<(String, String)>> = Signal::new(vec![(
        "Update Ready".to_string(),
        "Click to open settings".to_string(),
    )]);
    let mut entry: EuvNotificationEntry = EuvNotificationEntry::new(
        "dl-1".to_string(),
        "Release Ready".to_string(),
        "Tap to view update".to_string(),
    );
    let _: &mut EuvNotificationEntry = entry.set_target_route("/settings".to_string());
    let notif_entries: Signal<Vec<EuvNotificationEntry>> = Signal::new(vec![entry]);
    let hits: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let hits_toast: Rc<RefCell<Vec<String>>> = Rc::clone(&hits);
    let hits_notif: Rc<RefCell<Vec<String>>> = Rc::clone(&hits);
    let hits_sonner: Rc<RefCell<Vec<String>>> = Rc::clone(&hits);
    let hits_center: Rc<RefCell<Vec<String>>> = Rc::clone(&hits);
    let toast_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let notif_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let toast_id_ref: Rc<Cell<NodeId>> = Rc::clone(&toast_id_cell);
    let notif_id_ref: Rc<Cell<NodeId>> = Rc::clone(&notif_id_cell);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 960).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let toast: NodeId = EuvToast::new(
            toast_vis,
            "Jump Toast".to_string(),
            EuvTone::Primary,
            tokens,
        )
        .on_click(move |_: &Event| {
            hits_toast.borrow_mut().push("toast".to_string());
        })
        .render();
        toast_id_ref.set(toast);
        let notif: NodeId = EuvNotification::new(
            notif_vis,
            "Jump Card".to_string(),
            "Click card".to_string(),
            tokens,
        )
        .on_click(move |_: &Event| {
            hits_notif.borrow_mut().push("notif".to_string());
        })
        .render();
        notif_id_ref.set(notif);
        let sonner: NodeId = EuvSonner::new(sonner_sig, tokens)
            .on_select(move |idx: usize, title: &str, _desc: &str| {
                hits_sonner
                    .borrow_mut()
                    .push(format!("sonner:{idx}:{title}"));
            })
            .render();
        let center: NodeId = EuvNotificationCenter::new(notif_entries, tokens)
            .on_select(move |selected: &EuvNotificationEntry| {
                hits_center
                    .borrow_mut()
                    .push(format!("center:{}", selected.get_target_route()));
            })
            .render();
        EuvStack::vertical(tokens)
            .child(sonner)
            .child(center)
            .child(toast)
            .child(notif)
            .render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let toast_pe: Option<PointerEvents> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(toast_id_cell.get())
                .map(|n: &SceneNode| n.style_ref().get_paint().get_pointer_events())
        },
        None,
    );
    assert_eq!(toast_pe, Some(PointerEvents::Auto));
    let wid: WindowId = app.get_window_state().get_id();
    for target in [toast_id_cell.get(), notif_id_cell.get()] {
        let rect: Rect = app.get_scene().with_read(
            |tree: &SceneTree| tree.node_screen_bounds(target).unwrap_or_default(),
            Rect::default(),
        );
        let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
        let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let _: bool = toast_vis.set(false);
    let _: bool = notif_vis.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    for needle in ["Update Ready", "Release Ready"] {
        let target_rect: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_nodes()
                    .iter()
                    .enumerate()
                    .find_map(|(idx, node): (usize, &SceneNode)| {
                        if node.get_alive()
                            && matches!(node.get_kind(), NodeKind::Text(text_val) if text_val.as_str() == needle)
                        {
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            tree.node_screen_bounds(nid)
                        } else {
                            None
                        }
                    })
                    .unwrap_or_default()
            },
            Rect::default(),
        );
        let cx: f32 = target_rect.get_x() + target_rect.get_width() * 0.5;
        let cy: f32 = target_rect.get_y() + target_rect.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let recorded: Vec<String> = hits.borrow().clone();
    assert!(recorded.contains(&"toast".to_string()), "got {recorded:?}");
    assert!(recorded.contains(&"notif".to_string()), "got {recorded:?}");
    assert!(
        recorded.contains(&"sonner:0:Update Ready".to_string()),
        "got {recorded:?}"
    );
    assert!(
        recorded.contains(&"center:/settings".to_string()),
        "got {recorded:?}"
    );
    assert!(notif_entries.get_untracked()[0].get_read());
    ReactiveRuntime::reset();
}

fn measure_data_kit_scroll_extents(app: &App, root: NodeId) -> (f32, f32, Vec<(NodeId, f32, f32)>) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut max_x_any: f32 = 0.0;
            let mut max_y_any: f32 = 0.0;
            let mut nodes: Vec<(NodeId, f32, f32)> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    let is_scroll: bool = matches!(node.get_kind(), NodeKind::ScrollView)
                        || node.style_ref().get_layout().get_overflow() == Overflow::Scroll;
                    if is_scroll {
                        let lb: LayoutBox = node.get_layout_box();
                        let view_w: f32 = lb.get_content_bounds().get_width().max(0.0);
                        let view_h: f32 = lb.get_content_bounds().get_height().max(0.0);
                        let total_w: f32 = lb.get_content_size().get_width().max(0.0);
                        let total_h: f32 = lb.get_content_size().get_height().max(0.0);
                        let mx: f32 = (total_w - view_w).max(0.0);
                        let my: f32 = (total_h - view_h).max(0.0);
                        max_x_any = max_x_any.max(mx);
                        max_y_any = max_y_any.max(my);
                        nodes.push((nid, mx, my));
                    }
                    for child in tree.children_vec(nid).into_iter().rev() {
                        stack.push(child);
                    }
                }
            }
            (max_x_any, max_y_any, nodes)
        },
        (0.0, 0.0, Vec::new()),
    )
}

fn scroll_data_kit_node(app: &mut App, target: NodeId, dx: f32, dy: f32) -> Point {
    let wid: WindowId = app.get_window_state().get_id();
    let center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let b: Rect = tree.node_screen_bounds(target).unwrap_or_default();
            Point::new(
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(target)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                .unwrap_or_default()
        },
        Point::default(),
    )
}

#[test]
fn data_grid_supports_two_dimensional_scrolling_with_many_columns_and_rows() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let cols: Vec<EuvDataGridColumn> = (0..8usize)
        .map(|idx: usize| {
            EuvDataGridColumn::new(format!("col_{idx}"), format!("Column {idx}")).width(160.0)
        })
        .collect();
    let rows: Vec<Vec<String>> = (0..20usize)
        .map(|r: usize| {
            (0..8usize)
                .map(|c: usize| format!("R{r:02}-C{c}"))
                .collect()
        })
        .collect();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(520, 820).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(move || {
        EuvDataGrid::new(cols.clone(), rows.clone(), tokens)
            .page_size(20)
            .render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (max_x, max_y, scrollers): (f32, f32, Vec<(NodeId, f32, f32)>) =
        measure_data_kit_scroll_extents(&app, root_id);
    assert!(
        max_x > 10.0 && max_y > 10.0,
        "EuvDataGrid must expose 2D overflow: max_x={max_x} max_y={max_y} scrollers={scrollers:?}"
    );
    let scroll_node: NodeId = scrollers
        .iter()
        .find(|(_, mx, my): &&(NodeId, f32, f32)| *mx > 10.0 && *my > 10.0)
        .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
        .unwrap();
    let _: Point = scroll_data_kit_node(&mut app, scroll_node, 100.0, 0.0);
    let off: Point = scroll_data_kit_node(&mut app, scroll_node, 0.0, 120.0);
    assert!(
        off.get_x() > 10.0 && off.get_y() > 10.0,
        "EuvDataGrid 2D scroll offset failed: {off:?}"
    );
}

#[test]
fn kanban_board_supports_two_dimensional_scrolling_across_many_tall_lanes() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let lanes: Vec<EuvKanbanColumn> = (0..6usize)
        .map(|lane_idx: usize| {
            let mut col: EuvKanbanColumn =
                EuvKanbanColumn::new(format!("lane_{lane_idx}"), format!("Stage {lane_idx}"));
            for card_idx in 0..10usize {
                col = col.card(
                    EuvKanbanCard::new(
                        format!("l{lane_idx}_c{card_idx}"),
                        format!("Task {lane_idx}-{card_idx}"),
                    )
                    .description("Detailed implementation checklist item".to_string())
                    .priority(EuvKanbanPriority::High),
                );
            }
            col
        })
        .collect();
    let cols_sig: Signal<Vec<EuvKanbanColumn>> = Signal::new(lanes);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1200, 820).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(move || EuvKanbanBoard::new(cols_sig, tokens).render());
    let _: FrameStats = app.step_frame().unwrap();
    let (max_x, max_y, scrollers): (f32, f32, Vec<(NodeId, f32, f32)>) =
        measure_data_kit_scroll_extents(&app, root_id);
    assert!(
        max_x > 10.0 && max_y > 10.0,
        "EuvKanbanBoard must expose 2D overflow: max_x={max_x} max_y={max_y} scrollers={scrollers:?}"
    );
    let h_node: NodeId = scrollers
        .iter()
        .find(|(_, mx, _): &&(NodeId, f32, f32)| *mx > 10.0)
        .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
        .unwrap();
    let v_node: NodeId = scrollers
        .iter()
        .find(|(_, _, my): &&(NodeId, f32, f32)| *my > 10.0)
        .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
        .unwrap();
    let h_off: Point = scroll_data_kit_node(&mut app, h_node, 120.0, 0.0);
    let v_off: Point = scroll_data_kit_node(&mut app, v_node, 0.0, 120.0);
    assert!(
        h_off.get_x() > 10.0 && v_off.get_y() > 10.0,
        "EuvKanbanBoard 2D scroll offset failed: h_off={h_off:?} v_off={v_off:?}"
    );
}
