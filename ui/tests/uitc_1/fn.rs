use super::*;

#[test]
fn all_34_themes_enforce_wcag_contrast_and_pill_radii_on_slice_components() {
    let variants: [EuvButtonVariant; 6] = [
        EuvButtonVariant::Primary,
        EuvButtonVariant::Secondary,
        EuvButtonVariant::Destructive,
        EuvButtonVariant::Outline,
        EuvButtonVariant::Ghost,
        EuvButtonVariant::Link,
    ];
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tok.get_palette();
            let geometry: ThemeGeometry = tok.get_geometry();
            let icon_style: Style = EuvButton::new("X".to_string(), tok).icon().resolved_style();
            assert_eq!(
                icon_style.get_paint().get_radius().max_radius(),
                RADIUS_PILL
            );
            for variant in variants.into_iter() {
                for (hovered, pressed) in [(false, false), (true, false), (false, true)] {
                    let (bg_opt, fg, _): (Option<Color>, Color, Option<Color>) =
                        EuvButton::state_colors(variant, palette, hovered, pressed);
                    let eff_bg: Color = match bg_opt {
                        Some(bg) => blend_over(bg, palette.get_background()),
                        None => palette.get_background(),
                    };
                    let ratio: f32 = contrast_ratio(fg, eff_bg);
                    assert!(
                        ratio >= CONTRAST_MIN_TEXT,
                        "EuvButton {:?} ({scheme:?} {mode:?}, h={hovered}, p={pressed}) contrast {ratio:.2} < 4.5",
                        variant
                    );
                }
            }
            let (_, _, thumb_fill, thumb_ring): (Color, Color, Color, Color) =
                EuvSlider::palette_colors(palette);
            let slider_ratio: f32 = contrast_ratio(thumb_fill, thumb_ring);
            assert!(
                slider_ratio >= CONTRAST_MIN_TEXT,
                "EuvSlider thumb contrast ({scheme:?} {mode:?}) {slider_ratio:.2} < 4.5"
            );
            let (ring_bg, _, dot_bg): (Color, Color, Color) =
                EuvRadioGroup::state_colors(palette, true);
            let radio_ratio: f32 = contrast_ratio(dot_bg, ring_bg);
            assert!(
                radio_ratio >= CONTRAST_MIN_TEXT,
                "EuvRadioGroup active dot contrast ({scheme:?} {mode:?}) {radio_ratio:.2} < 4.5"
            );
            for (pressed, hovered) in [(false, false), (false, true), (true, false), (true, true)] {
                let color_value: SurfaceColors = EuvToggle::state_colors(palette, pressed, hovered);
                let eff_bg: Color = blend_over(color_value.get_bg(), palette.get_background());
                let ratio: f32 = contrast_ratio(color_value.get_fg(), eff_bg);
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "EuvToggle ({scheme:?} {mode:?}, p={pressed}, h={hovered}) contrast {ratio:.2} < 4.5"
                );
            }
            for (selected, hovered) in [(true, false), (true, true), (false, true), (false, false)]
            {
                let (row_bg, txt_fg): (Color, Color) =
                    EuvSelect::option_colors(palette, selected, hovered);
                let eff_bg: Color = blend_over(row_bg, palette.get_card());
                let ratio: f32 = contrast_ratio(txt_fg, eff_bg);
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "EuvSelect option ({scheme:?} {mode:?}, sel={selected}, hov={hovered}) contrast {ratio:.2} < 4.5"
                );
            }
            let (cap_bg, cap_fg): (Color, Color) = EuvStatCard::caption_colors(palette);
            let stat_ratio: f32 = contrast_ratio(cap_fg, blend_over(cap_bg, palette.get_card()));
            assert!(
                stat_ratio >= CONTRAST_MIN_TEXT,
                "EuvStatCard caption ({scheme:?} {mode:?}) contrast {stat_ratio:.2} < 4.5"
            );
            let footer_s: SurfaceColors = EuvFooter::surface_colors(palette);
            let footer_ratio: f32 = contrast_ratio(footer_s.get_fg(), footer_s.get_bg());
            assert!(
                footer_ratio >= CONTRAST_MIN_TEXT,
                "EuvFooter ({scheme:?} {mode:?}) contrast {footer_ratio:.2} < 4.5"
            );
            assert_eq!(geometry.get_radius_lg(), 8.0);
            assert_eq!(
                concentric_radius(geometry.get_radius_lg(), CONTROL_INSET),
                4.0
            );
        }
    }
}

#[test]
fn slider_end_caps_live_tokens_and_monochrome_thumb_ring_are_crisp() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tok: ThemeTokens = theme.current_tokens();
    let val_sig: Signal<f32> = Signal::new(0.0);
    let slider_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let slider_c: Rc<Cell<NodeId>> = Rc::clone(&slider_ref);
    let theme_mount: UiThemeState = theme.clone();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(360, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let node_id: NodeId = view! {
            EuvSlider {
                value: val_sig
                min: 0.0
                max: 100.0
                tokens: init_tok
            }
        };
        slider_c.set(node_id);
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: column_tertiary_style
                { node_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let slider_root: NodeId = slider_ref.get();
    let canvas_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(slider_root).unwrap(),
        NodeId::default(),
    );
    fn paint_cmds(alpha_val: &App, canvas_id: NodeId) -> Vec<DrawCommand> {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let node: &SceneNode = tree.get_node(canvas_id).unwrap();
                let bounds: Rect = node.get_layout_box().get_bounds();
                let mut display_list: DisplayList = DisplayList::default();
                if let Some(callback_fn) = node.canvas_callback() {
                    callback_fn.borrow_mut()(bounds, &mut display_list);
                }
                display_list.get_commands().to_vec()
            },
            Vec::new(),
        )
    }
    let (track_c, fill_c, thumb_fill, thumb_ring): (Color, Color, Color, Color) =
        EuvSlider::palette_colors(init_tok.get_palette());
    let cmds_zero: Vec<DrawCommand> = paint_cmds(&app, canvas_id);
    assert_eq!(cmds_zero.len(), 2);
    assert!(matches!(
        cmds_zero[0],
        DrawCommand::FillRoundedRect { color, radius, .. }
            if color == track_c && radius.max_radius() == RADIUS_PILL
    ));
    assert!(matches!(
        cmds_zero[1],
        DrawCommand::FillRoundedRect { color, radius, border, .. }
            if color == thumb_fill
                && radius.max_radius() == RADIUS_PILL
                && border.get_color() == thumb_ring
    ));
    let _: bool = val_sig.set(100.0);
    let _: FrameStats = app.step_frame().unwrap();
    let cmds_full: Vec<DrawCommand> = paint_cmds(&app, canvas_id);
    assert_eq!(cmds_full.len(), 2);
    assert!(matches!(
        cmds_full[0],
        DrawCommand::FillRoundedRect { color, radius, .. }
            if color == fill_c && radius.max_radius() == RADIUS_PILL
    ));
    let _: bool = val_sig.set(1.5);
    let _: FrameStats = app.step_frame().unwrap();
    let cmds_low: Vec<DrawCommand> = paint_cmds(&app, canvas_id);
    assert_eq!(cmds_low.len(), 5);
    assert!(matches!(
        cmds_low[0],
        DrawCommand::PushRoundedClip { radius, .. } if radius.max_radius() == RADIUS_PILL
    ));
    let left_right: f32 = match cmds_low[1] {
        DrawCommand::FillRoundedRect { rect, color, .. } => {
            assert_eq!(color, fill_c);
            assert!(rect.get_width() > 0.0);
            rect.right()
        }
        _ => panic!("expected left fill segment"),
    };
    let right_x: f32 = match cmds_low[2] {
        DrawCommand::FillRoundedRect { rect, color, .. } => {
            assert_eq!(color, track_c);
            rect.get_x()
        }
        _ => panic!("expected right track segment"),
    };
    assert!((left_right - right_x).abs() <= 0.01);
    assert!(matches!(cmds_low[3], DrawCommand::PopClip));
    let thumb_cx: f32 = match cmds_low[4] {
        DrawCommand::FillRoundedRect { rect, radius, .. } => {
            assert_eq!(radius.max_radius(), RADIUS_PILL);
            rect.get_x() + rect.get_width() * 0.5
        }
        _ => panic!("expected circular RADIUS_PILL thumb"),
    };
    assert!((left_right - thumb_cx).abs() <= 0.01);
    theme.select_scheme(DesignScheme::Monochrome);
    let _: bool = theme.get_mode().set(ThemeMode::Dark);
    let mono_tok: ThemeTokens = theme.current_tokens();
    let (mono_track, mono_fill, mono_tfill, mono_tring): (Color, Color, Color, Color) =
        EuvSlider::palette_colors(mono_tok.get_palette());
    let _: bool = val_sig.set(50.0);
    let _: FrameStats = app.step_frame().unwrap();
    let cmds_mono: Vec<DrawCommand> = paint_cmds(&app, canvas_id);
    assert_eq!(cmds_mono.len(), 5);
    assert!(matches!(
        cmds_mono[1],
        DrawCommand::FillRoundedRect { color, .. } if color == mono_fill
    ));
    assert!(matches!(
        cmds_mono[2],
        DrawCommand::FillRoundedRect { color, .. } if color == mono_track
    ));
    assert!(matches!(
        cmds_mono[4],
        DrawCommand::FillRoundedRect { color, radius, border, .. }
            if color == mono_tfill
                && radius.max_radius() == RADIUS_PILL
                && border.get_color() == mono_tring
    ));
}

#[test]
fn select_equal_inset_concentric_radius_1to1_width_and_animated_close() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tok: ThemeTokens = theme.current_tokens();
    let sel_idx: Signal<usize> = Signal::new(0);
    let sel_open: Signal<bool> = Signal::new(true);
    let sel_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sel_c: Rc<Cell<NodeId>> = Rc::clone(&sel_ref);
    let theme_mount: UiThemeState = theme.clone();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(360, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let node: NodeId = EuvSelect::new(
            vec![
                "First".to_string(),
                "Second".to_string(),
                "Third".to_string(),
            ],
            sel_idx,
            sel_open,
            init_tok,
        )
        .mount();
        sel_c.set(node);
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: column_secondary_style
                { node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wrapper: NodeId = sel_ref.get();
    let (trig_w, menu_w, menu_r, menu_pad, menu_gap, item_r, inset_err, gap_err, menu_id, row0): (
        f32,
        f32,
        f32,
        Edges,
        f32,
        f32,
        f32,
        f32,
        NodeId,
        NodeId,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let kids: Vec<NodeId> = tree.children_vec(wrapper);
            let trig: NodeId = kids[0];
            let menu: NodeId = kids[1];
            let trig_b: Rect = tree.get_node(trig).unwrap().get_layout_box().get_bounds();
            let menu_n: &SceneNode = tree.get_node(menu).unwrap();
            let menu_b: Rect = menu_n.get_layout_box().get_bounds();
            let menu_st: &Style = menu_n.style_ref();
            let border_width: f32 = menu_st.get_paint().get_border().get_width();
            let rows: Vec<NodeId> = tree.children_vec(menu);
            let r0_n: &SceneNode = tree.get_node(rows[0]).unwrap();
            let r0_b: Rect = r0_n.get_layout_box().get_bounds();
            let r1_b: Rect = tree
                .get_node(rows[1])
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let left_inset: f32 = r0_b.get_x() - (menu_b.get_x() + border_width);
            let top_inset: f32 = r0_b.get_y() - (menu_b.get_y() + border_width);
            let right_inset: f32 = (menu_b.right() - border_width) - r0_b.right();
            let gap: f32 = r1_b.get_y() - r0_b.bottom();
            let max_inset_err: f32 = (left_inset - CONTROL_INSET)
                .abs()
                .max((top_inset - CONTROL_INSET).abs())
                .max((right_inset - CONTROL_INSET).abs());
            (
                trig_b.get_width(),
                menu_b.get_width(),
                menu_st.get_paint().get_radius().max_radius(),
                menu_st.get_layout().get_padding(),
                menu_st.get_layout().get_row_gap(),
                r0_n.style_ref().get_paint().get_radius().max_radius(),
                max_inset_err,
                (gap - CONTROL_INSET).abs(),
                menu,
                rows[0],
            )
        },
        (
            0.0,
            0.0,
            0.0,
            Edges::default(),
            0.0,
            0.0,
            99.0,
            99.0,
            NodeId::default(),
            NodeId::default(),
        ),
    );
    assert!((trig_w - menu_w).abs() <= 0.5);
    assert_eq!(menu_pad, Edges::all(CONTROL_INSET));
    assert_eq!(menu_gap, CONTROL_INSET);
    assert_eq!(menu_r, init_tok.get_geometry().get_radius_lg());
    assert_eq!(item_r, concentric_radius(menu_r, CONTROL_INSET));
    assert!(item_r <= menu_r - CONTROL_INSET);
    assert!(inset_err <= 0.5);
    assert!(gap_err <= 0.5);
    let (sel_bg, sel_fg): (Option<Color>, Color) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rn: &SceneNode = tree.get_node(row0).unwrap();
            let tn: &SceneNode = tree.get_node(tree.first_child(row0).unwrap()).unwrap();
            (
                rn.style_ref().get_paint().background_color(),
                tn.style_ref().get_text().get_color(),
            )
        },
        (None, COLOR_TRANSPARENT),
    );
    let expected_sel: SurfaceColors = init_tok.get_palette().surface(SurfaceRole::Primary);
    assert_eq!(sel_bg, Some(expected_sel.get_bg()));
    assert_eq!(sel_fg, expected_sel.get_fg());
    let _: bool = sel_open.set(false);
    let (closing_disp, closing_pe): (Display, PointerEvents) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let computed_style: &Style = tree.get_node(menu_id).unwrap().style_ref();
            (
                computed_style.get_layout().get_display(),
                computed_style.get_paint().get_pointer_events(),
            )
        },
        (Display::None, PointerEvents::Auto),
    );
    assert_eq!(closing_disp, Display::Flex);
    assert_eq!(closing_pe, PointerEvents::None);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = sel_open.set(true);
    let (reopen_disp, reopen_pe): (Display, PointerEvents) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let element_style: &Style = tree.get_node(menu_id).unwrap().style_ref();
            (
                element_style.get_layout().get_display(),
                element_style.get_paint().get_pointer_events(),
            )
        },
        (Display::None, PointerEvents::None),
    );
    assert_eq!(reopen_disp, Display::Flex);
    assert_eq!(reopen_pe, PointerEvents::Auto);
    let _: bool = sel_open.set(false);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: bool = tree.tick_transitions(0.05);
        },
        (),
    );
    let mid_opacity: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(menu_id)
                .unwrap()
                .style_ref()
                .get_paint()
                .get_opacity()
        },
        1.0,
    );
    assert!(mid_opacity < 1.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            for _ in 0..5 {
                let _: bool = tree.tick_transitions(0.05);
            }
        },
        (),
    );
    let closed_disp: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(menu_id)
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(closed_disp, Display::None);
}

#[test]
fn live_theme_switch_and_interactions_never_emit_stale_colors_across_slice() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tok: ThemeTokens = theme.current_tokens();
    let radio_sel: Signal<usize> = Signal::new(0);
    let toggle_on: Signal<bool> = Signal::new(false);
    let picker_col: Signal<Color> = Signal::new(Color::hex(0x2563EB));
    let tags_sig: Signal<Vec<String>> = Signal::new(vec!["rust".to_string()]);
    let textarea_sig: Signal<String> = Signal::new("init".to_string());
    let rating_sig: Signal<usize> = Signal::new(3);
    let btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let radio_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let toggle_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let group_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let picker_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tag_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let area_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let header_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let stat_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_c: Rc<Cell<NodeId>> = Rc::clone(&btn_ref);
    let radio_c: Rc<Cell<NodeId>> = Rc::clone(&radio_ref);
    let toggle_c: Rc<Cell<NodeId>> = Rc::clone(&toggle_ref);
    let group_c: Rc<Cell<NodeId>> = Rc::clone(&group_ref);
    let picker_c: Rc<Cell<NodeId>> = Rc::clone(&picker_ref);
    let tag_c: Rc<Cell<NodeId>> = Rc::clone(&tag_ref);
    let area_c: Rc<Cell<NodeId>> = Rc::clone(&area_ref);
    let header_c: Rc<Cell<NodeId>> = Rc::clone(&header_ref);
    let stat_c: Rc<Cell<NodeId>> = Rc::clone(&stat_ref);
    let root_c: Rc<Cell<NodeId>> = Rc::clone(&root_ref);
    let theme_mount: UiThemeState = theme.clone();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(420, 960).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let node_id: NodeId = EuvButton::new("Save".to_string(), init_tok)
            .outline()
            .mount();
        let gb1: NodeId = EuvButton::new("One".to_string(), init_tok).small().mount();
        let gb2: NodeId = EuvButton::new("Two".to_string(), init_tok)
            .outline()
            .small()
            .mount();
        let group: NodeId = EuvButtonGroup::new(vec![gb1, gb2], init_tok).mount();
        let radio: NodeId = EuvRadioGroup::new(
            vec!["Opt A".to_string(), "Opt B".to_string()],
            radio_sel,
            init_tok,
        )
        .mount();
        let toggle: NodeId = EuvToggle::new(toggle_on, "Pin".to_string(), init_tok).mount();
        let picker: NodeId = EuvColorPicker::new(picker_col, init_tok).mount();
        let tags: NodeId = EuvTagInput::new(tags_sig, init_tok).mount();
        let area: NodeId = EuvTextarea::new(textarea_sig, "Notes".to_string(), init_tok)
            .style(style! {
                Height::Size(Length::Number(64.0))
            })
            .mount();
        let rating: NodeId = EuvRating::new(rating_sig, 5, init_tok).mount();
        let header: NodeId =
            EuvHeader::new("Title".to_string(), "Subtitle".to_string(), init_tok).mount();
        let stat: NodeId = EuvStatCard::new(
            "KPI".to_string(),
            "99%".to_string(),
            "+4%".to_string(),
            init_tok,
        )
        .mount();
        btn_c.set(node_id);
        radio_c.set(radio);
        toggle_c.set(toggle);
        group_c.set(group);
        picker_c.set(picker);
        tag_c.set(tags);
        area_c.set(area);
        header_c.set(header);
        stat_c.set(stat);
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let root: NodeId = view! {
            column {
                style: column_style
                { header }
                { stat }
                { node_id }
                { group }
                { radio }
                { toggle }
                { picker }
                { tags }
                { area }
                { rating }
            }
        };
        root_c.set(root);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (group_pad, group_gap, group_r, child_r, sym_err): (Edges, f32, f32, f32, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let gn: &SceneNode = tree.get_node(group_ref.get()).unwrap();
                let gb: Rect = gn.get_layout_box().get_bounds();
                let border_width: f32 = gn.style_ref().get_paint().get_border().get_width();
                let kids: Vec<NodeId> = tree.children_vec(group_ref.get());
                let k0: &SceneNode = tree.get_node(kids[0]).unwrap();
                let k0_b: Rect = k0.get_layout_box().get_bounds();
                let k1_b: Rect = tree
                    .get_node(kids[1])
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let left_i: f32 = k0_b.get_x() - (gb.get_x() + border_width);
                let top_i: f32 = k0_b.get_y() - (gb.get_y() + border_width);
                let gap_x: f32 = k1_b.get_x() - k0_b.right();
                let err: f32 = (left_i - CONTROL_INSET)
                    .abs()
                    .max((top_i - CONTROL_INSET).abs())
                    .max((gap_x - CONTROL_INSET).abs());
                (
                    gn.style_ref().get_layout().get_padding(),
                    gn.style_ref().get_layout().get_column_gap(),
                    gn.style_ref().get_paint().get_radius().max_radius(),
                    k0.style_ref().get_paint().get_radius().max_radius(),
                    err,
                )
            },
            (Edges::default(), 0.0, 0.0, 0.0, 99.0),
        );
    assert_eq!(group_pad, Edges::all(CONTROL_INSET));
    assert_eq!(group_gap, CONTROL_INSET);
    assert_eq!(group_r, init_tok.get_geometry().get_radius_lg());
    assert_eq!(child_r, concentric_radius(group_r, CONTROL_INSET));
    assert!(sym_err <= 0.5);
    let (hdr_accent_r, stat_bar_r): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let hdr_row: NodeId = tree.first_child(header_ref.get()).unwrap();
            let hdr_acc: NodeId = tree.first_child(hdr_row).unwrap();
            let stat_row: NodeId = tree.first_child(stat_ref.get()).unwrap();
            let stat_kids: Vec<NodeId> = tree.children_vec(stat_row);
            (
                tree.get_node(hdr_acc)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .get_radius()
                    .max_radius(),
                tree.get_node(stat_kids[1])
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .get_radius()
                    .max_radius(),
            )
        },
        (0.0, 0.0),
    );
    assert_eq!(hdr_accent_r, RADIUS_PILL);
    assert_eq!(stat_bar_r, RADIUS_PILL);
    theme.select_scheme(DesignScheme::Cupertino);
    let _: bool = theme.get_mode().set(ThemeMode::Dark);
    let live_tok: ThemeTokens = theme.current_tokens();
    let live_p: ThemePalette = live_tok.get_palette();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            remap_subtree_theme_in_place(tree, root_ref.get(), init_tok, live_tok);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = radio_sel.set(1);
    let _: bool = toggle_on.set(true);
    let _: bool = picker_col.set(Color::hex(0x18181B));
    let _: bool = tags_sig.set(vec!["rust".to_string(), "euv".to_string()]);
    let _: bool = textarea_sig.set("updated".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let (ring1_r, dot1_r, ring1_bg, dot1_bg): (f32, f32, Option<Color>, Option<Color>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let rows: Vec<NodeId> = tree.children_vec(radio_ref.get());
                let ring1: NodeId = tree.first_child(rows[1]).unwrap();
                let dot1: NodeId = tree.first_child(ring1).unwrap();
                let rn: &SceneNode = tree.get_node(ring1).unwrap();
                let dn: &SceneNode = tree.get_node(dot1).unwrap();
                (
                    rn.style_ref().get_paint().get_radius().max_radius(),
                    dn.style_ref().get_paint().get_radius().max_radius(),
                    rn.style_ref().get_paint().background_color(),
                    dn.style_ref().get_paint().background_color(),
                )
            },
            (0.0, 0.0, None, None),
        );
    let (exp_ring_bg, _, exp_dot_bg): (Color, Color, Color) =
        EuvRadioGroup::state_colors(live_p, true);
    assert_eq!(ring1_r, RADIUS_PILL);
    assert_eq!(dot1_r, RADIUS_PILL);
    assert_eq!(ring1_bg, Some(exp_ring_bg));
    assert_eq!(dot1_bg, Some(exp_dot_bg));
    assert_ne!(exp_ring_bg, init_tok.get_palette().get_primary());
    let (tog_bg, tog_fg): (Option<Color>, Color) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let tn: &SceneNode = tree.get_node(toggle_ref.get()).unwrap();
            let ln: &SceneNode = tree
                .get_node(tree.first_child(toggle_ref.get()).unwrap())
                .unwrap();
            (
                tn.style_ref().get_paint().background_color(),
                ln.style_ref().get_text().get_color(),
            )
        },
        (None, COLOR_TRANSPARENT),
    );
    let exp_tog: SurfaceColors = EuvToggle::state_colors(live_p, true, false);
    assert_eq!(tog_bg, Some(exp_tog.get_bg()));
    assert_eq!(tog_fg, exp_tog.get_fg());
    assert!(contrast_ratio(tog_fg, exp_tog.get_bg()) >= CONTRAST_MIN_TEXT);
    let (swatch0_bg, swatch0_border): (Option<Color>, Color) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let p_kids: Vec<NodeId> = tree.children_vec(picker_ref.get());
            let s_row: NodeId = p_kids[1];
            let s0: NodeId = tree.first_child(s_row).unwrap();
            let sn: &SceneNode = tree.get_node(s0).unwrap();
            (
                sn.style_ref().get_paint().background_color(),
                sn.style_ref().get_paint().get_border().get_color(),
            )
        },
        (None, COLOR_TRANSPARENT),
    );
    assert_eq!(swatch0_bg, Some(Color::hex(0x18181B)));
    assert_eq!(swatch0_border, live_p.get_foreground());
    let (chip_r, chip_bg, chip_fg): (f32, Option<Color>, Color) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let t_kids: Vec<NodeId> = tree.children_vec(tag_ref.get());
            let chips: Vec<NodeId> = tree.children_vec(t_kids[0]);
            let chip_n: &SceneNode = tree.get_node(chips[1]).unwrap();
            let txt_n: &SceneNode = tree.get_node(tree.first_child(chips[1]).unwrap()).unwrap();
            (
                chip_n.style_ref().get_paint().get_radius().max_radius(),
                chip_n.style_ref().get_paint().background_color(),
                txt_n.style_ref().get_text().get_color(),
            )
        },
        (0.0, None, COLOR_TRANSPARENT),
    );
    let exp_chip: SurfaceColors = live_p.surface(SurfaceRole::Secondary);
    assert_eq!(chip_r, RADIUS_PILL);
    assert_eq!(chip_bg, Some(exp_chip.get_bg()));
    assert_eq!(chip_fg, exp_chip.get_fg());
    let synced_ta: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(area_ref.get()).unwrap().get_kind() {
            NodeKind::Input(input_state) => input_state.get_value().clone(),
            _ => String::new(),
        },
        String::new(),
    );
    assert_eq!(synced_ta, "updated");
    let btn_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rect_bounds: Rect = tree
                .get_node(btn_ref.get())
                .unwrap()
                .get_layout_box()
                .get_bounds();
            Point::new(
                rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(btn_center.get_x(), btn_center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (btn_hov_bg, btn_hov_fg): (Option<Color>, Color) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let bn: &SceneNode = tree.get_node(btn_ref.get()).unwrap();
            let tn: &SceneNode = tree
                .get_node(tree.first_child(btn_ref.get()).unwrap())
                .unwrap();
            (
                bn.style_ref().get_paint().background_color(),
                tn.style_ref().get_text().get_color(),
            )
        },
        (None, COLOR_TRANSPARENT),
    );
    let (exp_btn_bg, exp_btn_fg, _): (Option<Color>, Color, Option<Color>) =
        EuvButton::state_colors(EuvButtonVariant::Outline, live_p, true, false);
    assert_eq!(btn_hov_bg, exp_btn_bg);
    assert_eq!(btn_hov_fg, exp_btn_fg);
    assert!(contrast_ratio(btn_hov_fg, btn_hov_bg.unwrap()) >= CONTRAST_MIN_TEXT);
}
