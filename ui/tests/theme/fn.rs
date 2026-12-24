use super::*;

#[test]
fn all_seventeen_schemes_resolve_distinct_light_and_dark_tokens() {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    assert_eq!(schemes.len(), 17);
    for scheme in schemes.into_iter() {
        let light: ThemeTokens = ThemeTokens::resolve(scheme, ThemeMode::Light);
        let dark: ThemeTokens = ThemeTokens::resolve(scheme, ThemeMode::Dark);
        assert_ne!(
            light.get_palette().get_background(),
            dark.get_palette().get_background()
        );
        assert_ne!(
            light.get_palette().get_background(),
            light.get_palette().get_foreground()
        );
        assert_ne!(
            light.get_palette().get_background(),
            light.get_palette().get_card()
        );
        assert_ne!(
            dark.get_palette().get_background(),
            dark.get_palette().get_card()
        );
        assert_eq!(light.get_geometry().get_shadow_xs().get_blur_radius(), 0.0);
        assert_eq!(light.get_geometry().get_shadow_sm().get_blur_radius(), 0.0);
        assert_eq!(light.get_geometry().get_shadow_md().get_blur_radius(), 0.0);
        assert_eq!(light.get_geometry().get_shadow_lg().get_blur_radius(), 0.0);
        assert_eq!(
            light.get_geometry().get_shadow_md().get_color().get_alpha(),
            0
        );
        assert_eq!(dark.get_geometry().get_shadow_xs().get_blur_radius(), 0.0);
        assert_eq!(dark.get_geometry().get_shadow_sm().get_blur_radius(), 0.0);
        assert_eq!(dark.get_geometry().get_shadow_md().get_blur_radius(), 0.0);
        assert_eq!(dark.get_geometry().get_shadow_lg().get_blur_radius(), 0.0);
        assert_eq!(
            dark.get_geometry().get_shadow_lg().get_color().get_alpha(),
            0
        );
        assert!(light.get_geometry().get_control_md() >= 30.0);
        assert!(!scheme.as_str().is_empty());
    }
}

#[test]
fn reactive_ui_theme_state_and_i18n_and_gesture_work() {
    ReactiveRuntime::reset();
    let state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    assert_eq!(state.current_tokens().get_mode(), ThemeMode::Light);
    state.toggle_mode();
    assert_eq!(state.current_tokens().get_mode(), ThemeMode::Dark);
    state.select_scheme(DesignScheme::Cupertino);
    assert_eq!(state.current_tokens().get_scheme(), DesignScheme::Cupertino);
    let mut i18n: I18nCatalog = I18nCatalog::new("en".to_string());
    i18n.insert("en".to_string(), "hello".to_string(), "Hello".to_string());
    i18n.insert("zh".to_string(), "hello".to_string(), "你好".to_string());
    assert_eq!(i18n.translate("hello"), "Hello");
    let _: bool = i18n.get_locale().set("zh".to_string());
    assert_eq!(i18n.translate("hello"), "你好");
    let mut rec: GestureRecognizer = GestureRecognizer::default();
    rec.begin(Point::new(10.0, 10.0));
    rec.update(Point::new(80.0, 10.0));
    assert_eq!(rec.end(Point::new(12.0, 10.0)), Some(GestureKind::Drag));
    rec.begin(Point::new(10.0, 10.0));
    assert_eq!(rec.end(Point::new(12.0, 11.0)), Some(GestureKind::Tap));
}

#[test]
fn all_thirty_four_palettes_pass_wcag_contrast_and_share_canonical_geometry() {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    let roles: [SurfaceRole; 9] = [
        SurfaceRole::Background,
        SurfaceRole::Card,
        SurfaceRole::Primary,
        SurfaceRole::Secondary,
        SurfaceRole::Muted,
        SurfaceRole::Accent,
        SurfaceRole::Destructive,
        SurfaceRole::Success,
        SurfaceRole::Warning,
    ];
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let theme_palette: ThemePalette = tok.get_palette();
            let geometry: ThemeGeometry = tok.get_geometry();
            assert_eq!(
                geometry.get_radius_sm(),
                4.0,
                "{scheme:?} {mode:?} radius_sm"
            );
            assert_eq!(
                geometry.get_radius_md(),
                6.0,
                "{scheme:?} {mode:?} radius_md"
            );
            assert_eq!(
                geometry.get_radius_lg(),
                8.0,
                "{scheme:?} {mode:?} radius_lg"
            );
            assert_eq!(
                geometry.get_radius_xl(),
                12.0,
                "{scheme:?} {mode:?} radius_xl"
            );
            assert_eq!(
                geometry.get_control_sm(),
                30.0,
                "{scheme:?} {mode:?} control_sm"
            );
            assert_eq!(
                geometry.get_control_md(),
                36.0,
                "{scheme:?} {mode:?} control_md"
            );
            assert_eq!(
                geometry.get_control_lg(),
                44.0,
                "{scheme:?} {mode:?} control_lg"
            );
            assert_eq!(
                geometry.get_border_width(),
                1.0,
                "{scheme:?} {mode:?} border_w"
            );
            let strict_pairs: [(&str, Color, Color); 11] = [
                (
                    "bg/fg",
                    theme_palette.get_foreground(),
                    theme_palette.get_background(),
                ),
                (
                    "card/fg",
                    theme_palette.get_card_foreground(),
                    theme_palette.get_card(),
                ),
                (
                    "primary/fg",
                    theme_palette.get_primary_foreground(),
                    theme_palette.get_primary(),
                ),
                (
                    "primary_on_bg",
                    theme_palette.get_primary(),
                    theme_palette.get_background(),
                ),
                (
                    "primary_on_card",
                    theme_palette.get_primary(),
                    theme_palette.get_card(),
                ),
                (
                    "secondary/fg",
                    theme_palette.get_secondary_foreground(),
                    theme_palette.get_secondary(),
                ),
                (
                    "muted/fg",
                    theme_palette.get_foreground(),
                    theme_palette.get_muted(),
                ),
                (
                    "accent/fg",
                    theme_palette.get_foreground(),
                    theme_palette.get_accent(),
                ),
                (
                    "destructive/fg",
                    theme_palette.get_destructive_foreground(),
                    theme_palette.get_destructive(),
                ),
                (
                    "success/fg",
                    theme_palette.get_success_foreground(),
                    theme_palette.get_success(),
                ),
                (
                    "warning/fg",
                    theme_palette.get_warning_foreground(),
                    theme_palette.get_warning(),
                ),
            ];
            for (label, fg, bg) in strict_pairs.into_iter() {
                let ratio: f32 = contrast_ratio(fg, bg);
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "{scheme:?} {mode:?} {label}: contrast {ratio:.2} < {CONTRAST_MIN_TEXT}"
                );
            }
            let muted_pairs: [(&str, Color, Color); 4] = [
                (
                    "bg/muted_fg",
                    theme_palette.get_muted_foreground(),
                    theme_palette.get_background(),
                ),
                (
                    "card/muted_fg",
                    theme_palette.get_muted_foreground(),
                    theme_palette.get_card(),
                ),
                (
                    "muted/muted_fg",
                    theme_palette.get_muted_foreground(),
                    theme_palette.get_muted(),
                ),
                (
                    "switch_off/thumb",
                    theme_palette.get_switch_thumb(),
                    theme_palette.get_switch_track_off(),
                ),
            ];
            for (label, fg, bg) in muted_pairs.into_iter() {
                let ratio: f32 = contrast_ratio(fg, bg);
                assert!(
                    ratio >= CONTRAST_MIN_MUTED,
                    "{scheme:?} {mode:?} {label}: contrast {ratio:.2} < {CONTRAST_MIN_MUTED}"
                );
            }
            for role in roles.into_iter() {
                let surf: SurfaceColors = theme_palette.surface(role);
                let eff_bg: Color = blend_over(surf.get_bg(), theme_palette.get_background());
                let ratio: f32 = contrast_ratio(surf.get_fg(), eff_bg);
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "{scheme:?} {mode:?} surface({role:?}): contrast {ratio:.2} < {CONTRAST_MIN_TEXT}"
                );
            }
        }
    }
}

fn collect_all_radii_and_boxes(
    tree: &SceneTree,
    root: NodeId,
) -> Vec<(NodeId, CornerRadius, Rect)> {
    let mut out: Vec<(NodeId, CornerRadius, Rect)> = Vec::new();
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid)
            && node.get_alive()
        {
            out.push((
                nid,
                node.style_ref().get_paint().get_radius(),
                node.get_layout_box().get_bounds(),
            ));
            stack.extend(tree.children_iter(nid));
        }
    }
    out
}

fn assert_subtree_text_contrast(tree: &SceneTree, root: NodeId, canvas_bg: Color, label: &str) {
    let mut stack: Vec<(NodeId, Color)> = vec![(root, canvas_bg.with_alpha(255))];
    while let Some((nid, parent_bg)) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if !node.get_alive() || node.style_ref().layout_ref().get_display() == Display::None {
            continue;
        }
        let bg: Option<Color> = node.style_ref().get_paint().background_color();
        let eff_bg: Color = match bg {
            Some(fill) if fill.get_alpha() > 0 => blend_over(fill, parent_bg),
            _ => parent_bg,
        };
        if matches!(node.get_kind(), NodeKind::Text(_) | NodeKind::Input(_)) {
            let fg: Color = node.style_ref().get_text().get_color();
            if fg.get_alpha() > 0 {
                let ratio: f32 = contrast_ratio(fg, eff_bg);
                let txt: String = match node.get_kind() {
                    NodeKind::Text(blend_factor) => blend_factor.clone(),
                    NodeKind::Input(item_index) => {
                        format!("input({})", item_index.get_placeholder())
                    }
                    _ => String::new(),
                };
                assert!(
                    ratio >= CONTRAST_MIN_MUTED,
                    "{label}: node {nid:?} ({txt:?}, owned={}) text {fg:?} on {eff_bg:?} has contrast {ratio:.2} < {CONTRAST_MIN_MUTED}",
                    tree.is_theme_owned(nid)
                );
            }
        }
        for child in tree.children_iter(nid) {
            stack.push((child, eff_bg));
        }
    }
}

#[test]
fn multi_hop_theme_switch_preserves_radii_layout_contrast_and_live_form_controls() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme.clone());
    let init_tok: ThemeTokens = theme.current_tokens();
    let sw_sig: Signal<bool> = Signal::new(true);
    let cb_sig: Signal<bool> = Signal::new(true);
    let seg_sig: Signal<usize> = Signal::new(0);
    let inp_sig: Signal<String> = Signal::new("hello".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut primary_btn: NodeId = NodeId::default();
    let mut primary_btn_txt: NodeId = NodeId::default();
    let mut switch_root: NodeId = NodeId::default();
    let mut checkbox_root: NodeId = NodeId::default();
    let mut seg_root: NodeId = NodeId::default();
    let mut inp_node: NodeId = NodeId::default();
    let root: NodeId = app.mount(|| {
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let node_id: NodeId = view! {
            EuvSwitch {
                label: "Live Switch".to_string()
                checked: sw_sig
                tokens: init_tok
            }
        };
        let target_node_id: NodeId = view! {
            EuvCheckbox {
                label: "Live Checkbox".to_string()
                checked: cb_sig
                tokens: init_tok
            }
        };
        let seg: NodeId = view! {
            EuvSegmented {
                options: vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()]
                selected: seg_sig
                tokens: init_tok
            }
        };
        let element_id: NodeId = view! {
            EuvInput {
                value: inp_sig
                placeholder: "Type...".to_string()
                tokens: init_tok
            }
        };
        switch_root = node_id;
        checkbox_root = target_node_id;
        seg_root = seg;
        inp_node = element_id;
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
            Paint::Background(theme_palette.get_background())
        };
        let row_tertiary_style: Style = style! {
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(theme_palette.get_primary())
            Paint::Radius(Length::Number(geometry.get_radius_md()))
        };
        let text_fifth_style: Style = style! {
            Text::Color(theme_palette.get_primary_foreground())
            Text::Size(Length::Number(13.0))
        };
        view! {
            column {
                style: column_tertiary_style
                row {
                    node_ref: primary_btn
                    style: row_tertiary_style
                    text {
                        node_ref: primary_btn_txt
                        style: text_fifth_style
                        "Primary Action"
                    }
                }
                { node_id }
                { target_node_id }
                { seg }
                { element_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let baseline_geo: Vec<(NodeId, CornerRadius, Rect)> = app.get_context().get_scene().with_read(
        |tree: &SceneTree| collect_all_radii_and_boxes(tree, root),
        Vec::new(),
    );
    let (track_id, thumb_id, cb_box_id): (NodeId, NodeId, NodeId) =
        app.get_context().get_scene().with_read(
            |tree: &SceneTree| {
                let track: NodeId = tree.children_iter(switch_root).next().unwrap();
                let thumb: NodeId = tree.children_iter(track).next().unwrap();
                let cb_box: NodeId = tree.children_iter(checkbox_root).next().unwrap();
                (track, thumb, cb_box)
            },
            (NodeId::default(), NodeId::default(), NodeId::default()),
        );
    app.get_context().get_scene().with_read(
        |tree: &SceneTree| {
            let track_r: CornerRadius = tree
                .get_node(track_id)
                .unwrap()
                .style_ref()
                .get_paint()
                .get_radius();
            let thumb_r: CornerRadius = tree
                .get_node(thumb_id)
                .unwrap()
                .style_ref()
                .get_paint()
                .get_radius();
            let cb_r: CornerRadius = tree
                .get_node(cb_box_id)
                .unwrap()
                .style_ref()
                .get_paint()
                .get_radius();
            assert_eq!(track_r, CornerRadius::all(RADIUS_PILL));
            assert_eq!(thumb_r, CornerRadius::all(RADIUS_PILL));
            assert!(cb_r.get_top_left() >= 2.0 && cb_r.get_top_left() <= CHECKBOX_MAX_RADIUS);
            let tb: Rect = tree
                .get_node(track_id)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let thb: Rect = tree
                .get_node(thumb_id)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let top_in: f32 = thb.get_y() - tb.get_y();
            let bot_in: f32 = tb.bottom() - thb.bottom();
            let right_in: f32 = tb.right() - thb.right();
            assert!((top_in - SWITCH_TRACK_INSET).abs() <= 0.5);
            assert!((bot_in - SWITCH_TRACK_INSET).abs() <= 0.5);
            assert!((right_in - SWITCH_TRACK_INSET).abs() <= 0.5);
            let seg_b: Rect = tree
                .get_node(seg_root)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let seg_kids: Vec<NodeId> = tree.children_iter(seg_root).collect();
            let k0: Rect = tree
                .get_node(seg_kids[0])
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let k1: Rect = tree
                .get_node(seg_kids[1])
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let left_gap: f32 = k0.get_x() - seg_b.get_x();
            let top_gap: f32 = k0.get_y() - seg_b.get_y();
            let inter_gap: f32 = k1.get_x() - k0.right();
            assert!((left_gap - CONTROL_INSET).abs() <= 0.5);
            assert!((top_gap - CONTROL_INSET).abs() <= 0.5);
            assert!((inter_gap - CONTROL_INSET).abs() <= 0.5);
        },
        (),
    );
    let tour: [(DesignScheme, ThemeMode); 12] = [
        (DesignScheme::Shadcn, ThemeMode::Dark),
        (DesignScheme::Cupertino, ThemeMode::Light),
        (DesignScheme::Material, ThemeMode::Dark),
        (DesignScheme::Monochrome, ThemeMode::Light),
        (DesignScheme::Monochrome, ThemeMode::Dark),
        (DesignScheme::Fluent, ThemeMode::Light),
        (DesignScheme::DaisyUi, ThemeMode::Dark),
        (DesignScheme::HeroUi, ThemeMode::Light),
        (DesignScheme::Linear, ThemeMode::Dark),
        (DesignScheme::Supabase, ThemeMode::Light),
        (DesignScheme::Supabase, ThemeMode::Dark),
        (DesignScheme::Shadcn, ThemeMode::Light),
    ];
    let mut prev_tok: ThemeTokens = init_tok;
    for (scheme, mode) in tour.into_iter() {
        theme.select_scheme(scheme);
        let _: bool = theme.get_mode().set_if_changed(mode);
        let next_tok: ThemeTokens = theme.current_tokens();
        app.get_context().get_scene().with_write(
            |tree: &mut SceneTree| {
                remap_subtree_theme_in_place(tree, root, prev_tok, next_tok);
            },
            (),
        );
        let _: FrameStats = app.step_frame().unwrap();
        let next_p: ThemePalette = next_tok.get_palette();
        app.get_context().get_scene().with_read(
            |tree: &SceneTree| {
                let after_geo: Vec<(NodeId, CornerRadius, Rect)> =
                    collect_all_radii_and_boxes(tree, root);
                assert_eq!(
                    after_geo, baseline_geo,
                    "geometry mutated on {scheme:?} {mode:?}"
                );
                let btn_bg: Option<Color> = tree
                    .get_node(primary_btn)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color();
                let btn_fg: Color = tree
                    .get_node(primary_btn_txt)
                    .unwrap()
                    .style_ref()
                    .get_text()
                    .get_color();
                assert_eq!(
                    btn_bg,
                    Some(next_p.get_primary()),
                    "{scheme:?} {mode:?} primary btn bg"
                );
                assert_eq!(
                    btn_fg,
                    next_p.get_primary_foreground(),
                    "{scheme:?} {mode:?} primary btn fg"
                );
                assert!(contrast_ratio(btn_fg, next_p.get_primary()) >= CONTRAST_MIN_TEXT);
                let inp_fg: Color = tree
                    .get_node(inp_node)
                    .unwrap()
                    .style_ref()
                    .get_text()
                    .get_color();
                let inp_bg: Option<Color> = tree
                    .get_node(inp_node)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color();
                assert_eq!(
                    inp_bg,
                    Some(next_p.get_card()),
                    "{scheme:?} {mode:?} input bg"
                );
                assert_eq!(
                    inp_fg,
                    next_p.get_card_foreground(),
                    "{scheme:?} {mode:?} input fg"
                );
                assert_subtree_text_contrast(
                    tree,
                    root,
                    next_p.get_background(),
                    &format!("{scheme:?}/{mode:?}"),
                );
            },
            (),
        );
        prev_tok = next_tok;
    }
    theme.select_scheme(DesignScheme::Material);
    let _: bool = theme.get_mode().set_if_changed(ThemeMode::Dark);
    let mat_dark: ThemeTokens = theme.current_tokens();
    app.get_context().get_scene().with_write(
        |tree: &mut SceneTree| {
            remap_subtree_theme_in_place(tree, root, prev_tok, mat_dark);
        },
        (),
    );
    let _: bool = sw_sig.set(false);
    let _: bool = cb_sig.set(false);
    let _: bool = seg_sig.set(1);
    let _: FrameStats = app.step_frame().unwrap();
    let mat_p: ThemePalette = mat_dark.get_palette();
    app.get_context().get_scene().with_read(
        |tree: &SceneTree| {
            let t_bg: Option<Color> = tree
                .get_node(track_id)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color();
            let th_bg: Option<Color> = tree
                .get_node(thumb_id)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color();
            let cb_bg: Option<Color> = tree
                .get_node(cb_box_id)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color();
            assert_eq!(t_bg, Some(mat_p.get_switch_track_off()));
            assert_eq!(th_bg, Some(mat_p.get_switch_thumb()));
            assert_eq!(cb_bg, Some(mat_p.get_card()));
            assert_eq!(
                tree.get_node(thumb_id)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .get_radius(),
                CornerRadius::all(RADIUS_PILL)
            );
            assert_subtree_text_contrast(
                tree,
                root,
                mat_p.get_background(),
                "post-toggle Material/Dark",
            );
        },
        (),
    );
    clear_provided_theme();
}

#[test]
fn hard_contrast_safety_net_repairs_clashing_text_and_hover_backgrounds() {
    ReactiveRuntime::reset();
    let light: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let dark: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut bad_text: NodeId = NodeId::default();
    let mut bad_hover_box: NodeId = NodeId::default();
    let root: NodeId = app.mount(|| {
        let lp: ThemePalette = light.get_palette();
        let column_secondary_style: Style = style! {
            Paint::Background(lp.get_card())
        };
        let text_quaternary_style: Style = style! {
            Text::Color(Color::hex(0x121212))
        };
        view! {
            column {
                style: column_secondary_style
                row {
                    node_ref: bad_hover_box
                    style: column_secondary_style
                    text {
                        node_ref: bad_text
                        style: text_quaternary_style
                        "Unmapped dark literal"
                    }
                }
            }
        }
    });
    app.get_context().get_scene().with_write(
        |tree: &mut SceneTree| {
            let mut hover: PaintStyle = PaintStyle::default();
            hover.set_background(Some(light.get_palette().get_primary()));
            if let Some(item_count) = tree.get_node_mut(bad_hover_box) {
                item_count.set_hover_style(Some(hover));
            }
            remap_subtree_theme_in_place(tree, root, light, dark);
        },
        (),
    );
    let dp: ThemePalette = dark.get_palette();
    app.get_context().get_scene().with_read(
        |tree: &SceneTree| {
            let fg: Color = tree.get_node(bad_text).unwrap().style_ref().get_text().get_color();
            let card_bg: Color = dp.get_card();
            assert!(
                contrast_ratio(fg, card_bg) >= CONTRAST_MIN_TEXT,
                "safety net should repair dark-on-dark literal text, got {fg:?} on {card_bg:?}"
            );
            let hover_bg: Color = tree
                .get_node(bad_hover_box)
                .unwrap()
                .hover_paint()
                .unwrap()
                .background_color()
                .unwrap();
            let resting_fg: Color = dp.readable_foreground_on(card_bg);
            assert!(
                contrast_ratio(resting_fg, hover_bg) >= CONTRAST_MIN_MUTED,
                "hover safety net should repair clashing hover bg, got {hover_bg:?} under {resting_fg:?}"
            );
        },
        (),
    );
}

#[test]
fn kitchen_sink_scene_tree_wcag_contrast_and_invariance_across_switches_and_triggers() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme.clone());
    let init_tok: ThemeTokens = theme.current_tokens();
    let route_sig: Signal<String> = Signal::new("/home".to_string());
    let sw_sig: Signal<bool> = Signal::new(true);
    let cb_sig: Signal<bool> = Signal::new(true);
    let radio_sig: Signal<usize> = Signal::new(0);
    let slider_sig: Signal<f32> = Signal::new(50.0);
    let seg_sig: Signal<usize> = Signal::new(0);
    let tab_sig: Signal<usize> = Signal::new(0);
    let sel_sig: Signal<usize> = Signal::new(0);
    let dd_sig: Signal<Option<usize>> = Signal::new(Some(0));
    let dd_open: Signal<bool> = Signal::new(false);
    let tog_sig: Signal<bool> = Signal::new(true);
    let tg_sig: Signal<usize> = Signal::new(0);
    let page_sig: Signal<usize> = Signal::new(1);
    let step_sig: Signal<usize> = Signal::new(1);
    let acc_sig: Signal<Option<usize>> = Signal::new(Some(0));
    let cal_sig: Signal<u32> = Signal::new(15);
    let tree_sig: Signal<Option<String>> = Signal::new(Some("Root".to_string()));
    let inp_sig: Signal<String> = Signal::new("abc".to_string());
    let modal_open: Signal<bool> = Signal::new(false);
    let drawer_open: Signal<bool> = Signal::new(false);
    let sheet_open: Signal<bool> = Signal::new(false);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 900).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut icon_node: NodeId = NodeId::default();
    let root: NodeId = app.mount(|| {
        let theme_palette: ThemePalette = init_tok.get_palette();
        let m_body: NodeId = {
            let text_tertiary_style: Style = style! {
                Text::Color(theme_palette.get_card_foreground())
            };
            view! {
                text { style: text_tertiary_style
                "Modal body" }
            }
        };
        let d_body: NodeId = {
            let text_secondary_style: Style = style! {
                Text::Color(theme_palette.get_card_foreground())
            };
            view! {
                text { style: text_secondary_style
                "Drawer body" }
            }
        };
        let s_body: NodeId = {
            let text_style: Style = style! {
                Text::Color(theme_palette.get_card_foreground())
            };
            view! {
                text { style: text_style
                "Sheet body" }
            }
        };
        let euv_icon_style: Style = style! {
            Text::Color(theme_palette.get_foreground())
        };
        let ic: NodeId = view! {
            EuvIcon {
                icon: Some(EuvIconName::Search)
                size: 16.0
                style: euv_icon_style
            }
        };
        icon_node = ic;
        let btn_primary: NodeId = EuvButton::new("Primary".to_string(), init_tok)
            .variant(EuvButtonVariant::Primary)
            .mount();
        let btn_secondary: NodeId = EuvButton::new("Secondary".to_string(), init_tok)
            .variant(EuvButtonVariant::Secondary)
            .mount();
        let btn_destructive: NodeId = EuvButton::new("Delete".to_string(), init_tok)
            .variant(EuvButtonVariant::Destructive)
            .mount();
        let btn_outline: NodeId = EuvButton::new("Outline".to_string(), init_tok)
            .variant(EuvButtonVariant::Outline)
            .mount();
        let btn_ghost: NodeId = EuvButton::new("Ghost".to_string(), init_tok)
            .variant(EuvButtonVariant::Ghost)
            .mount();
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let row_style: Style = style! {
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Wrap(FlexWrap::Wrap)
        };
        let row_secondary_style: Style = style! {
            Space::Gap(Length::Number(SPACE_SM))
        };
        let content: NodeId = view! {
            column {
                style: column_style
                row {
                    style: row_style
                    { btn_primary }
                    { btn_secondary }
                    { btn_destructive }
                    { btn_outline }
                    { btn_ghost }
                    { ic }
                }
                EuvSwitch {
                    label: "Switch".to_string()
                    checked: sw_sig
                    tokens: init_tok
                }
                EuvCheckbox {
                    label: "Checkbox".to_string()
                    checked: cb_sig
                    tokens: init_tok
                }
                EuvRadioGroup {
                    options: vec!["R1".to_string(), "R2".to_string()]
                    selected: radio_sig
                    tokens: init_tok
                }
                EuvSlider {
                    value: slider_sig
                    min: 0.0
                    max: 100.0
                    tokens: init_tok
                }
                EuvSegmented {
                    options: vec!["S1".to_string(), "S2".to_string()]
                    selected: seg_sig
                    tokens: init_tok
                }
                EuvTabs {
                    labels: vec!["T1".to_string(), "T2".to_string()]
                    active: tab_sig
                    tokens: init_tok
                }
                EuvSelect {
                    options: vec!["Opt1".to_string(), "Opt2".to_string()]
                    selected: sel_sig
                    tokens: init_tok
                }
                EuvDropdown {
                    label: "Menu".to_string()
                    items: vec!["Item1".to_string(), "Item2".to_string()]
                    selected: dd_sig
                    open: dd_open
                    tokens: init_tok
                }
                EuvToggle {
                    label: "Bold".to_string()
                    pressed: tog_sig
                    tokens: init_tok
                }
                EuvToggleGroup {
                    options: vec!["Left".to_string(), "Center".to_string(), "Right".to_string()]
                    selected: tg_sig
                    tokens: init_tok
                }
                EuvPagination {
                    current: page_sig
                    total_pages: 5
                    tokens: init_tok
                }
                EuvSteps {
                    labels: vec!["One".to_string(), "Two".to_string(), "Three".to_string()]
                    active: step_sig
                    tokens: init_tok
                }
                EuvAccordion {
                    items: vec![
                        EuvAccordionItem::new("Q1".to_string(), "Answer one".to_string()),
                        EuvAccordionItem::new("Q2".to_string(), "Answer two".to_string()),
                    ]
                    open_index: acc_sig
                    tokens: init_tok
                }
                EuvCalendar {
                    month_label: "November 2026".to_string()
                    days_in_month: 30
                    selected_day: cal_sig
                    tokens: init_tok
                }
                EuvTree {
                    roots: vec![EuvTreeNode::new(
                        "Root".to_string(),
                        vec![EuvTreeNode::new("Child".to_string(), Vec::new())],
                    )]
                    selected: tree_sig
                    tokens: init_tok
                }
                EuvInput {
                    value: inp_sig
                    placeholder: "Search...".to_string()
                    tokens: init_tok
                }
                EuvProgress {
                    value: 65.0
                    tokens: init_tok
                }
                row {
                    style: row_secondary_style
                    EuvBadge {
                        label: "Primary".to_string()
                        tone: EuvTone::Primary
                        tokens: init_tok
                    }
                    EuvBadge {
                        label: "Success".to_string()
                        tone: EuvTone::Success
                        tokens: init_tok
                    }
                    EuvBadge {
                        label: "Warning".to_string()
                        tone: EuvTone::Warning
                        tokens: init_tok
                    }
                    EuvBadge {
                        label: "Danger".to_string()
                        tone: EuvTone::Destructive
                        tokens: init_tok
                    }
                    EuvTag {
                        label: "Rust".to_string()
                        tokens: init_tok
                    }
                    EuvAvatar {
                        initials: "EU".to_string()
                        tokens: init_tok
                    }
                }
                EuvAlert {
                    title: "Heads up".to_string()
                    description: "All contrast ratios checked.".to_string()
                    tone: EuvTone::Primary
                    tokens: init_tok
                }
                EuvStatCard {
                    label: "Latency".to_string()
                    value: "1.2ms".to_string()
                    caption: "+4.2%".to_string()
                    tokens: init_tok
                }
                EuvModal {
                    title: "Confirm".to_string()
                    open: modal_open
                    body: m_body
                    tokens: init_tok
                }
                EuvDrawer {
                    title: "Inspector".to_string()
                    open: drawer_open
                    body: d_body
                    tokens: init_tok
                }
                EuvSheet {
                    title: "Details".to_string()
                    open: sheet_open
                    body: s_body
                    tokens: init_tok
                }
            }
        };
        let sidebar: NodeId = view! {
            EuvSidebarNav {
                items: vec![
                    EuvNavItem::new("/home".to_string(), "Home".to_string()),
                    EuvNavItem::new("/forms".to_string(), "Forms".to_string()),
                    EuvNavItem::new("/themes".to_string(), "Themes".to_string()),
                ]
                active_route: route_sig
                tokens: init_tok
            }
        };
        let page: NodeId = EuvPage::new(
            "Kitchen".to_string(),
            "All components".to_string(),
            init_tok,
        )
        .section(content)
        .mount();
        EuvAppShell::new("Kitchen".to_string(), sidebar, page, init_tok)
            .theme(theme.clone())
            .route_signal(Some(route_sig))
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let baseline_geo: Vec<(NodeId, CornerRadius, Rect)> = app.get_context().get_scene().with_read(
        |tree: &SceneTree| collect_all_radii_and_boxes(tree, root),
        Vec::new(),
    );
    let tour: [(DesignScheme, ThemeMode); 10] = [
        (DesignScheme::Shadcn, ThemeMode::Dark),
        (DesignScheme::Monochrome, ThemeMode::Light),
        (DesignScheme::Monochrome, ThemeMode::Dark),
        (DesignScheme::Cupertino, ThemeMode::Light),
        (DesignScheme::Material, ThemeMode::Dark),
        (DesignScheme::DaisyUi, ThemeMode::Dark),
        (DesignScheme::Supabase, ThemeMode::Light),
        (DesignScheme::Supabase, ThemeMode::Dark),
        (DesignScheme::Fluent, ThemeMode::Light),
        (DesignScheme::Shadcn, ThemeMode::Light),
    ];
    for (scheme, mode) in tour.into_iter() {
        theme.select_scheme(scheme);
        let _: bool = theme.get_mode().set_if_changed(mode);
        let _: FrameStats = app.step_frame().unwrap();
        let live_tok: ThemeTokens = theme.current_tokens();
        let live_p: ThemePalette = live_tok.get_palette();
        app.get_context().get_scene().with_read(
            |tree: &SceneTree| {
                let after_geo: Vec<(NodeId, CornerRadius, Rect)> =
                    collect_all_radii_and_boxes(tree, root);
                assert_eq!(
                    after_geo, baseline_geo,
                    "kitchen-sink radii/layout shifted on {scheme:?} {mode:?}"
                );
                assert_subtree_text_contrast(
                    tree,
                    root,
                    live_p.get_background(),
                    &format!("kitchen-sink {scheme:?}/{mode:?}"),
                );
                let mut display_list: DisplayList = DisplayList::default();
                if let Some(callback_fn) = tree
                    .get_node(icon_node)
                    .and_then(SceneNode::canvas_callback)
                {
                    (callback_fn.borrow_mut())(Rect::new(0.0, 0.0, 16.0, 16.0), &mut display_list);
                }
                let icon_colored: bool =
                    display_list
                        .get_commands()
                        .iter()
                        .any(|cmd: &DrawCommand| match cmd {
                            DrawCommand::Line { color, .. }
                            | DrawCommand::Circle { color, .. }
                            | DrawCommand::FillRoundedRect { color, .. } => {
                                *color == live_p.get_foreground()
                            }
                            _ => false,
                        });
                assert!(
                    icon_colored,
                    "EuvIcon should live-remap color on {scheme:?} {mode:?}"
                );
            },
            (),
        );
    }
    theme.select_scheme(DesignScheme::Material);
    let _: bool = theme.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = sw_sig.set(false);
    let _: bool = cb_sig.set(false);
    let _: bool = radio_sig.set(1);
    let _: bool = slider_sig.set(99.5);
    let _: bool = seg_sig.set(1);
    let _: bool = tab_sig.set(1);
    let _: bool = sel_sig.set(1);
    let _: bool = dd_sig.set(Some(1));
    let _: bool = dd_open.set(true);
    let _: bool = tog_sig.set(false);
    let _: bool = tg_sig.set(2);
    let _: bool = page_sig.set(3);
    let _: bool = step_sig.set(2);
    let _: bool = acc_sig.set(Some(1));
    let _: bool = cal_sig.set(22);
    let _: bool = tree_sig.set(Some("Child".to_string()));
    let _: bool = modal_open.set(true);
    let _: bool = drawer_open.set(true);
    let _: bool = sheet_open.set(true);
    let _: bool = route_sig.set("/forms".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let mat_dark_bg: Color = theme.current_tokens().get_palette().get_background();
    app.get_context().get_scene().with_read(
        |tree: &SceneTree| {
            assert_subtree_text_contrast(
                tree,
                root,
                mat_dark_bg,
                "kitchen-sink post-trigger Material/Dark",
            );
        },
        (),
    );
    let _: bool = modal_open.set(false);
    let _: bool = drawer_open.set(false);
    let _: bool = sheet_open.set(false);
    let _: bool = dd_open.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    clear_provided_theme();
}

#[test]
fn interaction_roles_unify_hover_press_active_across_all_34_themes_without_border_mutation() {
    let roles: [InteractionRole; 9] = [
        InteractionRole::SolidPrimary,
        InteractionRole::SolidDestructive,
        InteractionRole::SecondarySurface,
        InteractionRole::OutlineSurface,
        InteractionRole::GhostSurface,
        InteractionRole::LinkSurface,
        InteractionRole::SegmentedPill,
        InteractionRole::NavItem,
        InteractionRole::OptionItem,
    ];
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            assert_ne!(
                palette.get_accent(),
                palette.get_muted(),
                "accent must stay distinct from muted in {scheme:?}/{mode:?}"
            );
            let outline_idle: SurfaceColors =
                palette.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
            let outline_hover: SurfaceColors =
                palette.interaction_colors(InteractionRole::OutlineSurface, false, true, false);
            let outline_press: SurfaceColors =
                palette.interaction_colors(InteractionRole::OutlineSurface, false, true, true);
            assert_eq!(outline_idle.get_border(), outline_hover.get_border());
            assert_eq!(outline_idle.get_border(), outline_press.get_border());
            assert_ne!(outline_idle.get_bg(), outline_hover.get_bg());
            let pager_idle: (Color, Color, Color, Color) = EuvDocPager::card_colors(palette, false);
            let pager_hover: (Color, Color, Color, Color) = EuvDocPager::card_colors(palette, true);
            assert_eq!(pager_idle.1, pager_hover.1);
            assert_eq!(pager_idle.2, pager_hover.2);
            assert_eq!(pager_idle.3, pager_hover.3);
            let nav_idle: SurfaceColors =
                palette.interaction_colors(InteractionRole::NavItem, false, false, false);
            let nav_hover: SurfaceColors =
                palette.interaction_colors(InteractionRole::NavItem, false, true, false);
            assert_ne!(nav_idle.get_bg(), nav_hover.get_bg());
            assert_eq!(nav_idle.get_fg(), nav_hover.get_fg());
            assert_eq!(nav_idle.get_border(), nav_hover.get_border());
            let pill_idle: SurfaceColors =
                palette.interaction_colors(InteractionRole::SegmentedPill, false, false, false);
            let pill_hover: SurfaceColors =
                palette.interaction_colors(InteractionRole::SegmentedPill, false, true, false);
            assert_ne!(pill_idle.get_bg(), pill_hover.get_bg());
            assert_eq!(pill_idle.get_fg(), pill_hover.get_fg());
            assert_eq!(pill_idle.get_border(), pill_hover.get_border());
            for variant in [
                EuvButtonVariant::Primary,
                EuvButtonVariant::Secondary,
                EuvButtonVariant::Destructive,
                EuvButtonVariant::Outline,
                EuvButtonVariant::Ghost,
                EuvButtonVariant::Link,
            ] {
                let btn_idle: (Option<Color>, Color, Option<Color>) =
                    EuvButton::state_colors(variant, palette, false, false);
                let btn_hover: (Option<Color>, Color, Option<Color>) =
                    EuvButton::state_colors(variant, palette, true, false);
                let btn_press: (Option<Color>, Color, Option<Color>) =
                    EuvButton::state_colors(variant, palette, true, true);
                assert_eq!(
                    btn_idle.1, btn_hover.1,
                    "button hover must not change fg for {variant:?} in {scheme:?}/{mode:?}"
                );
                assert_eq!(
                    btn_idle.1, btn_press.1,
                    "button press must not change fg for {variant:?} in {scheme:?}/{mode:?}"
                );
                assert_eq!(
                    btn_idle.2, btn_hover.2,
                    "button hover must not change border for {variant:?} in {scheme:?}/{mode:?}"
                );
                assert_eq!(
                    btn_idle.2, btn_press.2,
                    "button press must not change border for {variant:?} in {scheme:?}/{mode:?}"
                );
                assert_ne!(
                    btn_idle.0, btn_hover.0,
                    "button hover must visibly tint bg for {variant:?} in {scheme:?}/{mode:?}"
                );
            }
            for role in roles {
                for active in [false, true] {
                    let idle: SurfaceColors =
                        palette.interaction_colors(role, active, false, false);
                    for hovered in [false, true] {
                        for pressed in [false, true] {
                            let resolved: SurfaceColors =
                                palette.interaction_colors(role, active, hovered, pressed);
                            assert_eq!(
                                idle.get_fg(),
                                resolved.get_fg(),
                                "hover/press must not mutate fg for {role:?} active={active} hov={hovered} press={pressed} in {scheme:?}/{mode:?}"
                            );
                            assert_eq!(
                                idle.get_border(),
                                resolved.get_border(),
                                "hover/press must not mutate border for {role:?} active={active} hov={hovered} press={pressed} in {scheme:?}/{mode:?}"
                            );
                            let effective_bg: Color = if resolved.get_bg().get_alpha() == 0 {
                                match role {
                                    InteractionRole::SegmentedPill => palette.get_muted(),
                                    InteractionRole::NavItem | InteractionRole::OptionItem => {
                                        palette.get_card()
                                    }
                                    _ => palette.get_background(),
                                }
                            } else {
                                let parent_bg: Color = match role {
                                    InteractionRole::SegmentedPill => palette.get_muted(),
                                    InteractionRole::NavItem | InteractionRole::OptionItem => {
                                        palette.get_card()
                                    }
                                    _ => palette.get_background(),
                                };
                                blend_over(resolved.get_bg(), parent_bg)
                            };
                            let ratio: f32 = contrast_ratio(resolved.get_fg(), effective_bg);
                            assert!(
                                ratio >= CONTRAST_MIN_TEXT,
                                "contrast {ratio:.2} < 4.5 for {role:?} active={active} hov={hovered} press={pressed} in {scheme:?}/{mode:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn segmented_pill_dark_mode_elevated_contrast_and_external_signal_transition_sync() {
    ReactiveRuntime::reset();
    set_reduced_motion(false);
    for scheme in DesignScheme::all().into_iter() {
        let dark_p: ThemePalette = ThemeTokens::resolve(scheme, ThemeMode::Dark).get_palette();
        let dark_pill: SurfaceColors =
            dark_p.interaction_colors(InteractionRole::SegmentedPill, true, false, false);
        assert_ne!(
            dark_pill.get_bg(),
            dark_p.get_muted(),
            "dark active segmented pill must separate from muted track in {scheme:?}"
        );
        assert!(
            ThemeTokens::relative_luminance(dark_pill.get_bg())
                > ThemeTokens::relative_luminance(dark_p.get_muted()),
            "dark active segmented pill must elevate above muted track in {scheme:?}"
        );
        assert!(
            contrast_ratio(dark_pill.get_fg(), dark_pill.get_bg()) >= CONTRAST_MIN_TEXT,
            "dark active segmented pill text contrast failed in {scheme:?}"
        );
        let light_p: ThemePalette = ThemeTokens::resolve(scheme, ThemeMode::Light).get_palette();
        let light_pill: SurfaceColors =
            light_p.interaction_colors(InteractionRole::SegmentedPill, true, false, false);
        assert_eq!(
            light_pill.get_bg(),
            light_p.surface(SurfaceRole::Card).get_bg()
        );
        assert!(
            contrast_ratio(light_pill.get_fg(), light_pill.get_bg()) >= CONTRAST_MIN_TEXT,
            "light active segmented pill text contrast failed in {scheme:?}"
        );
    }
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme.clone());
    let init_tok: ThemeTokens = theme.current_tokens();
    let sel_sig: Signal<usize> = Signal::new(0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let seg_root: NodeId = app.mount(|| {
        let options: Vec<String> = vec![
            "Light".to_string(),
            "Dark".to_string(),
            "System".to_string(),
        ];
        view! {
            EuvSegmented {
                options: options
                selected: sel_sig
                tokens: init_tok
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let tab_ids: Vec<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.children_vec(seg_root), Vec::new());
    assert_eq!(tab_ids.len(), 3);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let t0: &SceneNode = tree.get_node(tab_ids[0]).unwrap();
            let t1: &SceneNode = tree.get_node(tab_ids[1]).unwrap();
            let l0: &SceneNode = tree
                .get_node(tree.first_child(tab_ids[0]).unwrap())
                .unwrap();
            let l1: &SceneNode = tree
                .get_node(tree.first_child(tab_ids[1]).unwrap())
                .unwrap();
            assert_eq!(t0.a11y_props_ref().unwrap().checked_state(), Some(true));
            assert_eq!(t1.a11y_props_ref().unwrap().checked_state(), Some(false));
            assert_eq!(l0.style_ref().get_text().get_weight(), FontWeight::SemiBold);
            assert_eq!(l1.style_ref().get_text().get_weight(), FontWeight::Medium);
        },
        (),
    );
    ReactiveRuntime::batch(|| {
        let _: bool = theme.get_mode().set_if_changed(ThemeMode::Dark);
        let _: bool = sel_sig.set_if_changed(1);
    });
    let dark_tok: ThemeTokens = theme.current_tokens();
    let dark_pill: SurfaceColors = dark_tok.get_palette().interaction_colors(
        InteractionRole::SegmentedPill,
        true,
        false,
        false,
    );
    assert!(app.has_active_animations());
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let t0: &SceneNode = tree.get_node(tab_ids[0]).unwrap();
            let t1: &SceneNode = tree.get_node(tab_ids[1]).unwrap();
            let l0: &SceneNode = tree
                .get_node(tree.first_child(tab_ids[0]).unwrap())
                .unwrap();
            let l1: &SceneNode = tree
                .get_node(tree.first_child(tab_ids[1]).unwrap())
                .unwrap();
            assert_eq!(
                t0.style_ref().paint_ref().background_color(),
                Some(COLOR_TRANSPARENT)
            );
            assert_eq!(
                t1.style_ref().paint_ref().background_color(),
                Some(dark_pill.get_bg())
            );
            assert_eq!(t0.a11y_props_ref().unwrap().checked_state(), Some(false));
            assert_eq!(t1.a11y_props_ref().unwrap().checked_state(), Some(true));
            assert_eq!(l0.style_ref().get_text().get_weight(), FontWeight::Medium);
            assert_eq!(l1.style_ref().get_text().get_weight(), FontWeight::SemiBold);
            assert_eq!(l1.style_ref().get_text().get_color(), dark_pill.get_fg());
            assert_eq!(t0.style_ref().get_paint().get_opacity(), 1.0);
            assert_eq!(
                t0.style_ref().get_paint().get_transform(),
                Transform2D::default()
            );
        },
        (),
    );
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!app.has_active_animations());
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let t1: &SceneNode = tree.get_node(tab_ids[1]).unwrap();
            assert_eq!(t1.style_ref().get_paint().get_opacity(), 1.0);
            assert_eq!(
                t1.style_ref().get_paint().get_transform(),
                Transform2D::default()
            );
        },
        (),
    );
    set_reduced_motion(true);
    assert_eq!(
        ThemeTokens::motion_duration(MOTION_STANDARD_SECS),
        MOTION_REDUCED_SECS
    );
    assert!(ThemeTokens::surface_transition(seg_root).get_duration() <= 0.02);
    assert!(ThemeTokens::icon_transition(seg_root).get_duration() <= 0.02);
    assert!(ThemeTokens::segmented_pill_transition(tab_ids[0], 10.0).get_duration() <= 0.02);
    assert!(ThemeTokens::dropdown_enter_transition(seg_root).get_duration() <= 0.02);
    set_reduced_motion(false);
    clear_provided_theme();
    ReactiveRuntime::reset();
}

#[test]
fn zero_blur_crisp_flat_elevation_across_all_thirty_four_themes_and_core_components() {
    ReactiveRuntime::reset();
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let geo: ThemeGeometry = tok.get_geometry();
            for shadow in [
                geo.get_shadow_xs(),
                geo.get_shadow_sm(),
                geo.get_shadow_md(),
                geo.get_shadow_lg(),
            ]
            .into_iter()
            {
                assert_eq!(shadow.get_blur_radius(), 0.0);
                assert_eq!(shadow.get_spread_radius(), 0.0);
                assert_eq!(shadow.get_offset_x(), 0.0);
                assert_eq!(shadow.get_offset_y(), 0.0);
                assert_eq!(shadow.get_color().get_alpha(), 0);
            }
            let card_st: Style = tok.card_style();
            assert_eq!(card_st.get_paint().box_shadow(), None);
            assert!(card_st.get_paint().get_border().get_width() >= 1.0);
            let (_, _, tab_shadow, _): (Color, Color, Option<Shadow>, Color) =
                EuvTabs::tab_colors(tok, true, false);
            assert_eq!(tab_shadow, None);
            let (_, _, _, toggle_shadow): (Color, Color, Border, Option<Shadow>) =
                EuvToggleGroup::item_visuals(tok, true);
            assert_eq!(toggle_shadow, None);
        }
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let checked_sig: Signal<bool> = Signal::new(true);
    let modal_open: Signal<bool> = Signal::new(true);
    let toast_vis: Signal<bool> = Signal::new(true);
    let _: NodeId = app.mount(move || {
        let btn: NodeId = EuvButton::new("Flat CTA".to_string(), tokens).mount();
        let sw: NodeId = EuvSwitch::new(checked_sig, "Flat Switch".to_string(), tokens).mount();
        let body: NodeId = view! { text { "Dialog body" } };
        let modal: NodeId =
            EuvModal::new(modal_open, "Flat Modal".to_string(), body, tokens).mount();
        let toast: NodeId = EuvToast::new(
            toast_vis,
            "Flat Toast".to_string(),
            EuvTone::Primary,
            tokens,
        )
        .mount();
        let card_st: Style = tokens.card_style();
        view! {
            column {
                style: card_st
                { btn }
                { sw }
                { modal }
                { toast }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for node in tree.get_nodes().iter() {
                if node.get_alive()
                    && let Some(sh) = node.style_ref().get_paint().box_shadow()
                {
                    assert_eq!(sh.get_blur_radius(), 0.0);
                    assert_eq!(sh.get_color().get_alpha(), 0);
                }
            }
        },
        (),
    );
    ReactiveRuntime::reset();
}
