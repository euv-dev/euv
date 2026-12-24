use super::*;

fn headless_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    App::new(cfg).expect("headless app")
}

fn srgb_luminance(c: Color) -> f64 {
    let to_lin: fn(u8) -> f64 = |v: u8| -> f64 {
        let s: f64 = f64::from(v) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b, _]: [u8; 4] = c.to_rgba_bytes();
    0.2126 * to_lin(r) + 0.7152 * to_lin(g) + 0.0722 * to_lin(b)
}

fn contrast_ratio(a: Color, b: Color) -> f64 {
    let la: f64 = srgb_luminance(a);
    let lb: f64 = srgb_luminance(b);
    let hi: f64 = la.max(lb);
    let lo: f64 = la.min(lb);
    (hi + 0.05) / (lo + 0.05)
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

#[test]
fn focused_caret_tracks_live_scheme_and_mode_without_remount() {
    for multiline in [false, true] {
        ReactiveRuntime::reset();
        clear_provided_theme();
        let mut app: App = headless_app(400, 160);
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let value: Signal<String> = Signal::new(String::new());
        let field: NodeId = app.mount(|| {
            provide_theme(theme.clone());
            let tokens: ThemeTokens = theme.current_tokens();
            if multiline {
                EuvTextarea::new(value, "Notes".to_string(), tokens).mount()
            } else {
                EuvInput::new(value, "Search".to_string(), tokens).mount()
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(field));
            },
            (),
        );
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            theme.toggle_mode();
            for scheme in DesignScheme::all() {
                theme.select_scheme(scheme);
                let _: FrameStats = app.step_game_frame(0.001).unwrap();
                let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
                let palette: ThemePalette = tokens.get_palette();
                let mut list: DisplayList = DisplayList::default();
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        assert_eq!(tree.get_focus().focused_node(), Some(field));
                        tree.set_caret_visible(true);
                        PaintPass::build(
                            tree,
                            Size::new(400.0, 160.0),
                            2.0,
                            palette.get_background(),
                            &mut list,
                        );
                    },
                    (),
                );
                let caret: Color = list
                    .get_commands()
                    .iter()
                    .find_map(|cmd: &DrawCommand| match cmd {
                        DrawCommand::TextCaret {
                            color,
                            multiline: actual,
                            ..
                        } if *actual == multiline => Some(*color),
                        _ => None,
                    })
                    .expect("focused editor must paint a caret");
                let background: Color = app.get_scene().with_read(
                    |tree: &SceneTree| {
                        assert_eq!(
                            tree.get_touch_selection_theme(),
                            tokens.touch_selection_toolbar_theme()
                        );
                        tree.get_node(field)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .background_color()
                            .unwrap()
                    },
                    COLOR_TRANSPARENT,
                );
                assert_eq!(background, palette.get_card(), "{scheme:?}/{mode:?}");
                assert_eq!(caret, palette.get_primary(), "{scheme:?}/{mode:?}");
                let retained: Option<Color> = app
                    .get_renderer()
                    .get_display_list()
                    .get_commands()
                    .iter()
                    .find_map(|command: &DrawCommand| match command {
                        DrawCommand::TextCaret { color, .. } => Some(*color),
                        _ => None,
                    });
                assert_eq!(retained, Some(caret), "retained {scheme:?}/{mode:?}");
                assert!(
                    contrast_ratio(caret, background) >= 4.5,
                    "{scheme:?}/{mode:?}: {caret:?} on {background:?}"
                );
                if scheme == DesignScheme::Shadcn {
                    let _: bool = value.set_if_changed("abc".to_string());
                }
            }
        }
        clear_provided_theme();
    }
    ReactiveRuntime::reset();
}

fn selection_theme_snapshot(scene: &SceneHandle) -> TouchSelectionToolbarTheme {
    scene.with_read(
        |tree: &SceneTree| tree.get_touch_selection_theme(),
        TouchSelectionToolbarTheme::default(),
    )
}

#[test]
fn selection_theme_survives_scene_borrows_and_provider_replacement() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let mut app: App = headless_app(400, 160);
    let first: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let second: UiThemeState = UiThemeState::new(DesignScheme::Material, ThemeMode::Dark);
    let _: NodeId = app.mount(|| {
        provide_theme(first.clone());
        EuvInput::new(
            Signal::new(String::new()),
            "Search".to_string(),
            first.current_tokens(),
        )
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let scene: SceneHandle = app.get_scene().clone();
    scene.with_write(
        |_: &mut SceneTree| {
            second.current_tokens().sync_touch_selection_theme(&scene);
        },
        (),
    );
    assert_eq!(
        selection_theme_snapshot(&scene),
        second.current_tokens().touch_selection_toolbar_theme()
    );
    Context::with(app.get_context().clone(), || provide_theme(second.clone()));
    first.select_scheme(DesignScheme::Fluent);
    Context::with(app.get_context().clone(), || first.toggle_mode());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        selection_theme_snapshot(&scene),
        second.current_tokens().touch_selection_toolbar_theme()
    );
    let _: bool = second.get_scheme().set_if_changed(DesignScheme::Stripe);
    let _: FrameStats = app.step_frame().unwrap();
    let resolved: TouchSelectionToolbarTheme =
        second.current_tokens().touch_selection_toolbar_theme();
    assert_eq!(selection_theme_snapshot(&scene), resolved);
    clear_provided_theme();
    second.select_scheme(DesignScheme::Linear);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(selection_theme_snapshot(&scene), resolved);
    ReactiveRuntime::reset();
}

#[test]
fn selection_theme_binds_when_provider_precedes_the_scene() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Geist, ThemeMode::Dark);
    provide_theme(theme.clone());
    let mut app: App = headless_app(400, 160);
    let _: NodeId = app.mount(|| {
        EuvInput::new(
            Signal::new(String::new()),
            "Search".to_string(),
            theme.current_tokens(),
        )
        .mount()
    });
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let _: bool = theme.get_mode().set_if_changed(mode);
        let _: FrameStats = app.step_frame().unwrap();
        let expected: ThemeTokens = ThemeTokens::resolve(DesignScheme::Geist, mode);
        app.get_scene().with_read(
            |tree: &SceneTree| {
                assert_eq!(
                    tree.get_touch_selection_theme(),
                    expected.touch_selection_toolbar_theme()
                );
            },
            (),
        );
    }
    clear_provided_theme();
    ReactiveRuntime::reset();
}

#[test]
fn touch_selection_toolbar_tokens_consistent_across_all_34_themes() {
    for scheme in DesignScheme::all().into_iter() {
        for mode in [ThemeMode::Light, ThemeMode::Dark].into_iter() {
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            let geometry: ThemeGeometry = tokens.get_geometry();
            let tb: TouchSelectionToolbarTheme = tokens.touch_selection_toolbar_theme();
            let expected_outer_r: f32 = geometry.get_radius_lg();
            let expected_inner_r: f32 = concentric_radius(expected_outer_r, CONTROL_INSET);
            assert_eq!(
                tb.get_background(),
                palette.get_card(),
                "scheme={scheme:?} mode={mode:?} background must match palette.card"
            );
            assert_eq!(
                tb.get_foreground(),
                palette.get_card_foreground(),
                "scheme={scheme:?} mode={mode:?} foreground must match palette.card_foreground"
            );
            assert_eq!(
                tb.get_border(),
                palette.get_border(),
                "scheme={scheme:?} mode={mode:?} border must match palette.border"
            );
            assert_eq!(
                tb.get_divider(),
                palette.get_border(),
                "scheme={scheme:?} mode={mode:?} divider must match palette.border"
            );
            assert_eq!(
                tb.get_active_bg(),
                palette.get_primary(),
                "scheme={scheme:?} mode={mode:?} active_bg must match palette.primary"
            );
            assert_eq!(
                tb.get_active_fg(),
                palette.get_primary_foreground(),
                "scheme={scheme:?} mode={mode:?} active_fg must match palette.primary_foreground"
            );
            assert_eq!(
                tb.get_shadow(),
                geometry.get_shadow_md(),
                "scheme={scheme:?} mode={mode:?} shadow must match geometry.shadow_md"
            );
            assert_eq!(
                tb.get_accent(),
                palette.get_primary(),
                "scheme={scheme:?} mode={mode:?} handle accent must match palette.primary"
            );
            assert_eq!(
                tb.get_handle_core(),
                palette.get_primary_foreground(),
                "scheme={scheme:?} mode={mode:?} handle core must match palette.primary_foreground"
            );
            assert!(
                (tb.get_outer_radius() - expected_outer_r).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} outer_radius must match geometry.radius_lg"
            );
            assert!(
                (tb.get_inner_radius() - expected_inner_r).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} inner_radius must match concentric_radius(radius_lg, CONTROL_INSET)"
            );
            assert!(
                (tb.get_border_width() - geometry.get_border_width()).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} border_width must match geometry.border_width"
            );
            assert!(
                (tb.get_inset() - CONTROL_INSET).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} inset must match CONTROL_INSET"
            );
            assert!(
                (tb.get_button_height() - geometry.get_control_sm()).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} button_height must match geometry.control_sm"
            );
            assert!(
                (tb.get_button_padding_x() - SPACE_MD).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} button_padding_x must match SPACE_MD"
            );
            assert!(
                (tb.get_gap() - SPACE_MD).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} gap must match SPACE_MD"
            );
            assert!(
                (tb.get_margin() - SPACE_SM).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} margin must match SPACE_SM"
            );
            assert!(
                (tb.get_font_size() - 13.0).abs() < 1e-4,
                "scheme={scheme:?} mode={mode:?} font_size must be 13.0px"
            );
            let fg_ratio: f64 = contrast_ratio(tb.get_foreground(), tb.get_background());
            assert!(
                fg_ratio >= 4.5,
                "scheme={scheme:?} mode={mode:?} toolbar text contrast {fg_ratio:.2} must be >= 4.5"
            );
        }
    }
}

#[test]
fn touch_selection_toolbar_matches_context_menu_rendered_spec_in_light_and_dark() {
    for scheme in DesignScheme::all().into_iter() {
        ReactiveRuntime::reset();
        clear_provided_theme();
        let mut app: App = headless_app(640, 480);
        let theme_state: UiThemeState = UiThemeState::new(scheme, ThemeMode::Light);
        let menu_open: Signal<bool> = Signal::new(true);
        let text_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let menu_root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let text_capture: Rc<Cell<NodeId>> = Rc::clone(&text_ref);
        let menu_capture: Rc<Cell<NodeId>> = Rc::clone(&menu_root_ref);
        let theme_for_mount: UiThemeState = theme_state.clone();
        let _: NodeId = app.mount(move || {
            provide_theme(theme_for_mount.clone());
            let tok: ThemeTokens =
                ReactiveRuntime::untracked(|| theme_for_mount.get_tokens().get());
            let mut root_style: Style = Style::default().column();
            root_style
                .get_mut_layout()
                .set_width(Length::Number(640.0))
                .set_height(Length::Number(480.0))
                .set_padding(Edges::all(80.0))
                .set_row_gap(16.0);
            let mut txt_style: Style = Style::default();
            txt_style
                .get_mut_text()
                .set_font_size(16.0)
                .set_color(tok.get_palette().get_foreground());
            let mut ctx: Context = Context::current();
            let root: NodeId = ctx.view(root_style);
            let txt: NodeId = ctx.text("Selectable long-press content".to_string(), txt_style);
            text_capture.set(txt);
            ctx.append(root, txt);
            let cm: NodeId = EuvContextMenu::new(
                "Context".to_string(),
                vec!["Copy".to_string(), "Select All".to_string()],
                tok,
            )
            .open(menu_open)
            .mount();
            menu_capture.set(cm);
            ctx.append(root, cm);
            root
        });
        let _: FrameStats = app.step_frame().expect("initial frame");

        for expected_mode in [ThemeMode::Light, ThemeMode::Dark].into_iter() {
            if expected_mode == ThemeMode::Dark {
                Context::with(app.get_context().clone(), || {
                    theme_state.toggle_mode();
                });
                let _: FrameStats = app.step_frame().expect("dark frame");
            }
            let expected_tokens: ThemeTokens = ThemeTokens::resolve(scheme, expected_mode);
            let expected_palette: ThemePalette = expected_tokens.get_palette();
            let expected_geom: ThemeGeometry = expected_tokens.get_geometry();
            let expected_outer_r: f32 = expected_geom.get_radius_lg();
            let expected_inner_r: f32 = concentric_radius(expected_outer_r, CONTROL_INSET);
            let txt_id: NodeId = text_ref.get();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.set_text_selection(Some(SelectionState::single(txt_id, 0, 10)));
                    let _: &mut SceneTree = tree.set_touch_selection_active(true);
                    let _: &mut SceneTree = tree.set_touch_selection_dragging(false);
                    tree.set_touch_selection_pressed(Some(TouchSelectionToolbarAction::Copy));
                },
                (),
            );
            let viewport: Size = Size::new(640.0, 480.0);
            let (overlay_opt, dl, cm_panel_style): (
                Option<TouchSelectionOverlayGeometry>,
                DisplayList,
                Option<Style>,
            ) = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let ov: TouchSelectionOverlayGeometry = tree
                        .compute_touch_selection_overlay(viewport)
                        .expect("active touch selection overlay");
                    let mut list: DisplayList = DisplayList::default();
                    PaintPass::build(
                        tree,
                        viewport,
                        2.0,
                        expected_palette.get_background(),
                        &mut list,
                    );
                    let mut nodes: Vec<NodeId> = Vec::new();
                    collect_descendants(tree, menu_root_ref.get(), &mut nodes);
                    let menu_style: Option<Style> = nodes.into_iter().find_map(|nid: NodeId| {
                        let node: &SceneNode = tree.get_node(nid)?;
                        if node
                            .a11y_props_ref()
                            .is_some_and(|p: &A11yProps| p.get_role() == A11yRole::Menu)
                        {
                            Some(*node.style_ref())
                        } else {
                            None
                        }
                    });
                    (Some(ov), list, menu_style)
                },
                (None, DisplayList::default(), None),
            );
            let overlay: TouchSelectionOverlayGeometry = overlay_opt.expect("overlay");
            let tb_rect: Rect = overlay.get_toolbar_rect();
            let copy_rect: Rect = overlay.get_copy_rect();
            let all_rect: Rect = overlay.get_select_all_rect();
            assert!(
                (copy_rect.get_x() - tb_rect.get_x() - CONTROL_INSET).abs() < 1e-3,
                "copy button left inset must equal CONTROL_INSET"
            );
            assert!(
                (copy_rect.get_y() - tb_rect.get_y() - CONTROL_INSET).abs() < 1e-3,
                "copy button top inset must equal CONTROL_INSET"
            );
            assert!(
                (tb_rect.right() - all_rect.right() - CONTROL_INSET).abs() < 1e-3,
                "select_all button right inset must equal CONTROL_INSET"
            );
            assert!(
                (copy_rect.get_height() - expected_geom.get_control_sm()).abs() < 1e-3,
                "toolbar buttons must match geometry.control_sm height"
            );
            assert!(
                (tb_rect.get_height() - (expected_geom.get_control_sm() + CONTROL_INSET * 2.0))
                    .abs()
                    < 1e-3,
                "toolbar total height must equal control_sm + 2 * CONTROL_INSET"
            );

            let cmds: &[DrawCommand] = dl.get_commands().as_slice();
            let has_matching_shadow: bool = cmds.iter().any(|cmd: &DrawCommand| {
                matches!(
                    cmd,
                    DrawCommand::BoxShadow { rect, radius, shadow }
                        if *rect == tb_rect
                            && *radius == CornerRadius::all(expected_outer_r)
                            && *shadow == expected_geom.get_shadow_md()
                )
            });
            assert!(
                has_matching_shadow,
                "scheme={scheme:?} mode={expected_mode:?} toolbar BoxShadow must match geometry.shadow_md & radius_lg"
            );

            let has_matching_container: bool = cmds.iter().any(|cmd: &DrawCommand| {
                matches!(
                    cmd,
                    DrawCommand::FillRoundedRect { rect, color, radius, border }
                        if *rect == tb_rect
                            && *color == expected_palette.get_card()
                            && *radius == CornerRadius::all(expected_outer_r)
                            && *border == Border::new(expected_geom.get_border_width(), expected_palette.get_border())
                )
            });
            assert!(
                has_matching_container,
                "scheme={scheme:?} mode={expected_mode:?} toolbar container must match palette.card, palette.border, and radius_lg"
            );

            let has_concentric_pressed_copy: bool = cmds.iter().any(|cmd: &DrawCommand| {
                matches!(
                    cmd,
                    DrawCommand::FillRoundedRect { rect, color, radius, .. }
                        if *rect == copy_rect
                            && *color == expected_palette.get_primary()
                            && *radius == CornerRadius::all(expected_inner_r)
                )
            });
            assert!(
                has_concentric_pressed_copy,
                "scheme={scheme:?} mode={expected_mode:?} pressed Copy button must use palette.primary and concentric inner_radius"
            );

            let has_copy_label: bool = cmds.iter().any(|cmd: &DrawCommand| {
                matches!(
                    cmd,
                    DrawCommand::TextRun { text, style, .. }
                        if text == "Copy"
                            && (style.get_font_size() - 13.0).abs() < 1e-4
                            && style.get_weight() == FontWeight::Medium
                            && style.get_color() == expected_palette.get_primary_foreground()
                )
            });
            let has_select_all_label: bool = cmds.iter().any(|cmd: &DrawCommand| {
                matches!(
                    cmd,
                    DrawCommand::TextRun { text, style, .. }
                        if text == "Select All"
                            && (style.get_font_size() - 13.0).abs() < 1e-4
                            && style.get_weight() == FontWeight::Medium
                            && style.get_color() == expected_palette.get_card_foreground()
                )
            });
            assert!(
                has_copy_label && has_select_all_label,
                "scheme={scheme:?} mode={expected_mode:?} Copy and Select All labels must use 13px Medium palette.card_foreground"
            );

            if expected_mode == ThemeMode::Light
                && let Some(cm_style) = cm_panel_style
            {
                assert_eq!(
                    cm_style.get_paint().background_color(),
                    Some(expected_palette.get_card()),
                    "EuvContextMenu and TouchSelectionToolbar must share identical card background"
                );
                assert_eq!(
                    cm_style.get_paint().get_border(),
                    Border::new(
                        expected_geom.get_border_width(),
                        expected_palette.get_border()
                    ),
                    "EuvContextMenu and TouchSelectionToolbar must share identical border"
                );
                assert_eq!(
                    cm_style.get_paint().get_radius(),
                    CornerRadius::all(expected_outer_r),
                    "EuvContextMenu and TouchSelectionToolbar must share identical outer corner radius"
                );
                assert_eq!(
                    cm_style.get_paint().box_shadow(),
                    None,
                    "EuvContextMenu must use crisp zero-blur elevation without a drop shadow"
                );
                assert_eq!(
                    cm_style.get_layout().get_padding(),
                    Edges::all(CONTROL_INSET),
                    "EuvContextMenu and TouchSelectionToolbar must share identical CONTROL_INSET padding"
                );
            }
        }
    }
}

#[test]
fn standalone_command_and_table_track_live_theme_and_a11y_roles() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let mut app: App = headless_app(640, 480);
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let sel_cmd: Signal<Option<usize>> = Signal::new(None);
    let sel_frameless: Signal<Option<usize>> = Signal::new(None);
    let cmd_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let frameless_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let table_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cmd_cap: Rc<Cell<NodeId>> = Rc::clone(&cmd_ref);
    let frameless_cap: Rc<Cell<NodeId>> = Rc::clone(&frameless_ref);
    let table_cap: Rc<Cell<NodeId>> = Rc::clone(&table_ref);
    let theme_mount: UiThemeState = theme.clone();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount.clone());
        let tok: ThemeTokens = theme_mount.current_tokens();
        let standalone: NodeId =
            EuvCommand::new(vec!["Overview".to_string()], sel_cmd, tok).mount();
        let frameless: NodeId = EuvCommand::new(vec!["Search".to_string()], sel_frameless, tok)
            .frameless(true)
            .mount();
        let table: NodeId = EuvTable::new(
            vec!["Name".to_string(), "Role".to_string()],
            vec![vec!["Alice".to_string(), "Admin".to_string()]],
            tok,
        )
        .mount();
        cmd_cap.set(standalone);
        frameless_cap.set(frameless);
        table_cap.set(table);
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(Style::default().column());
        ctx.append(root, standalone);
        ctx.append(root, frameless);
        ctx.append(root, table);
        root
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark frame");
    let dark_tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let dark_palette: ThemePalette = dark_tokens.get_palette();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let standalone_bg: Option<Color> = tree
                .get_node(cmd_ref.get())
                .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color());
            assert_eq!(standalone_bg, Some(dark_palette.get_card()));
            let frameless_node: &SceneNode = tree.get_node(frameless_ref.get()).expect("frameless");
            assert_eq!(
                frameless_node.style_ref().get_paint().background_color(),
                None
            );
            assert_eq!(
                frameless_node.style_ref().get_layout().get_overflow(),
                Overflow::Visible
            );
            let table_node: &SceneNode = tree.get_node(table_ref.get()).expect("table");
            assert_eq!(
                table_node.style_ref().get_paint().background_color(),
                Some(dark_palette.get_card())
            );
            assert_eq!(
                table_node
                    .a11y_props_ref()
                    .map(|p: &A11yProps| p.get_role()),
                Some(A11yRole::Region)
            );
            let mut descendants: Vec<NodeId> = Vec::new();
            collect_descendants(tree, table_ref.get(), &mut descendants);
            let has_list: bool = descendants.iter().any(|nid: &NodeId| {
                tree.get_node(*nid)
                    .and_then(|n: &SceneNode| n.a11y_props_ref())
                    .is_some_and(|p: &A11yProps| p.get_role() == A11yRole::List)
            });
            let list_item_count: usize = descendants
                .iter()
                .filter(|nid: &&NodeId| {
                    tree.get_node(**nid)
                        .and_then(|n: &SceneNode| n.a11y_props_ref())
                        .is_some_and(|p: &A11yProps| p.get_role() == A11yRole::ListItem)
                })
                .count();
            assert!(has_list);
            assert!(list_item_count >= 2);
        },
        (),
    );
    clear_provided_theme();
    ReactiveRuntime::reset();
}
