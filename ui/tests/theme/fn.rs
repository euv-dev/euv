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
        assert!(light.get_geometry().get_shadow_md().get_blur_radius() > 0.0);
        assert!(dark.get_geometry().get_shadow_lg().get_blur_radius() > 0.0);
        assert!(light.get_geometry().get_control_md() >= 30.0);
        assert!(!scheme.as_str().is_empty());
    }
}

#[test]
fn reactive_ui_theme_state_and_i18n_and_gesture_work() {
    reset_reactive_runtime();
    let state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    assert_eq!(state.current_tokens().get_mode(), ThemeMode::Light);
    state.toggle_mode();
    assert_eq!(state.current_tokens().get_mode(), ThemeMode::Dark);
    state.select_scheme(DesignScheme::Cupertino);
    assert_eq!(state.current_tokens().get_scheme(), DesignScheme::Cupertino);
    let mut i18n: I18nCatalog = I18nCatalog::new("en".to_string());
    i18n.insert("en".to_string(), "hello".to_string(), "Hello".to_string());
    i18n.insert("zh".to_string(), "hello".to_string(), "你好".to_string());
    assert_eq!(i18n.t("hello"), "Hello");
    let _: bool = i18n.get_locale().set("zh".to_string());
    assert_eq!(i18n.t("hello"), "你好");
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
            let p: ThemePalette = tok.get_palette();
            let g: ThemeGeometry = tok.get_geometry();
            assert_eq!(g.get_radius_sm(), 4.0, "{scheme:?} {mode:?} radius_sm");
            assert_eq!(g.get_radius_md(), 6.0, "{scheme:?} {mode:?} radius_md");
            assert_eq!(g.get_radius_lg(), 8.0, "{scheme:?} {mode:?} radius_lg");
            assert_eq!(g.get_radius_xl(), 12.0, "{scheme:?} {mode:?} radius_xl");
            assert_eq!(g.get_control_sm(), 30.0, "{scheme:?} {mode:?} control_sm");
            assert_eq!(g.get_control_md(), 36.0, "{scheme:?} {mode:?} control_md");
            assert_eq!(g.get_control_lg(), 44.0, "{scheme:?} {mode:?} control_lg");
            assert_eq!(g.get_border_width(), 1.0, "{scheme:?} {mode:?} border_w");
            let strict_pairs: [(&str, Color, Color); 11] = [
                ("bg/fg", p.get_foreground(), p.get_background()),
                ("card/fg", p.get_card_foreground(), p.get_card()),
                ("primary/fg", p.get_primary_foreground(), p.get_primary()),
                ("primary_on_bg", p.get_primary(), p.get_background()),
                ("primary_on_card", p.get_primary(), p.get_card()),
                (
                    "secondary/fg",
                    p.get_secondary_foreground(),
                    p.get_secondary(),
                ),
                ("muted/fg", p.get_foreground(), p.get_muted()),
                ("accent/fg", p.get_foreground(), p.get_accent()),
                (
                    "destructive/fg",
                    p.get_destructive_foreground(),
                    p.get_destructive(),
                ),
                ("success/fg", p.get_success_foreground(), p.get_success()),
                ("warning/fg", p.get_warning_foreground(), p.get_warning()),
            ];
            for (label, fg, bg) in strict_pairs.into_iter() {
                let ratio: f32 = contrast_ratio(fg, bg);
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "{scheme:?} {mode:?} {label}: contrast {ratio:.2} < {CONTRAST_MIN_TEXT}"
                );
            }
            let muted_pairs: [(&str, Color, Color); 4] = [
                ("bg/muted_fg", p.get_muted_foreground(), p.get_background()),
                ("card/muted_fg", p.get_muted_foreground(), p.get_card()),
                ("muted/muted_fg", p.get_muted_foreground(), p.get_muted()),
                (
                    "switch_off/thumb",
                    p.get_switch_thumb(),
                    p.get_switch_track_off(),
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
                let surf: SurfaceColors = p.surface(role);
                let eff_bg: Color = blend_over(surf.get_bg(), p.get_background());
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
            Some(fill) if fill.get_a() > 0 => blend_over(fill, parent_bg),
            _ => parent_bg,
        };
        if matches!(node.get_kind(), NodeKind::Text(_) | NodeKind::Input(_)) {
            let fg: Color = node.style_ref().get_text().get_color();
            if fg.get_a() > 0 {
                let ratio: f32 = contrast_ratio(fg, eff_bg);
                assert!(
                    ratio >= CONTRAST_MIN_MUTED,
                    "{label}: node {nid:?} text {fg:?} on {eff_bg:?} has contrast {ratio:.2} < {CONTRAST_MIN_MUTED}"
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
    reset_reactive_runtime();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme.clone());
    let init_tok: ThemeTokens = theme.current_tokens();
    let sw_sig: Signal<bool> = Signal::new(true);
    let cb_sig: Signal<bool> = Signal::new(true);
    let seg_sig: Signal<usize> = Signal::new(0);
    let inp_sig: Signal<String> = Signal::new("hello".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let mut primary_btn: NodeId = NodeId::default();
    let mut primary_btn_txt: NodeId = NodeId::default();
    let mut switch_root: NodeId = NodeId::default();
    let mut checkbox_root: NodeId = NodeId::default();
    let mut seg_root: NodeId = NodeId::default();
    let mut inp_node: NodeId = NodeId::default();
    let root: NodeId = app.mount(|| {
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let sw: NodeId = view! {
            EuvSwitch {
                label: "Live Switch".to_string()
                checked: sw_sig
                tokens: init_tok
            }
        };
        let cb: NodeId = view! {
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
        let inp: NodeId = view! {
            EuvInput {
                value: inp_sig
                placeholder: "Type...".to_string()
                tokens: init_tok
            }
        };
        switch_root = sw;
        checkbox_root = cb;
        seg_root = seg;
        inp_node = inp;
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    padding: Edges::all(SPACE_MD)
                    gap: SPACE_MD
                    background: p.get_background()
                }
                row {
                    node_ref: primary_btn
                    style: {
                        padding: Edges::symmetric(SPACE_SM, SPACE_MD)
                        background: p.get_primary()
                        radius: g.get_radius_md()
                    }
                    text {
                        node_ref: primary_btn_txt
                        style: {
                            color: p.get_primary_foreground()
                            font_size: 13.0
                        }
                        "Primary Action"
                    }
                }
                { sw }
                { cb }
                { seg }
                { inp }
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
    reset_reactive_runtime();
    let light: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let dark: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let mut bad_text: NodeId = NodeId::default();
    let mut bad_hover_box: NodeId = NodeId::default();
    let root: NodeId = app.mount(|| {
        let lp: ThemePalette = light.get_palette();
        view! {
            column {
                style: {
                    background: lp.get_card()
                }
                row {
                    node_ref: bad_hover_box
                    style: {
                        background: lp.get_card()
                    }
                    text {
                        node_ref: bad_text
                        style: {
                            color: Color::hex(0x121212)
                        }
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
            if let Some(n) = tree.get_node_mut(bad_hover_box) {
                n.set_hover_style(Some(hover));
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
