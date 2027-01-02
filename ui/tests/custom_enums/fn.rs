use super::*;

fn assert_copy_eq_hash<T: Copy + Clone + fmt::Debug + Default + Eq + Hash + PartialEq>() {}

fn assert_copy_ord_hash<
    T: Copy + Clone + fmt::Debug + Default + Eq + Hash + Ord + PartialEq + PartialOrd,
>() {
}

fn assert_copy_partial_eq<T: Copy + Clone + fmt::Debug + Default + PartialEq>() {}

fn assert_eq_type<T: Eq>() {}

#[test]
fn custom_design_scheme_registry_tokens_prefs_and_subtree_remap() {
    assert_copy_ord_hash::<DesignScheme>();
    assert_copy_ord_hash::<ThemeKey>();
    let base_light: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let base_dark: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut custom_light_pal: ThemePalette = base_light.get_palette();
    let _: &mut ThemePalette = custom_light_pal
        .set_primary(Color::hex(0xFF00AA))
        .set_background(Color::hex(0xFAF5FF));
    let mut custom_dark_pal: ThemePalette = base_dark.get_palette();
    let _: &mut ThemePalette = custom_dark_pal
        .set_primary(Color::hex(0x00FFCC))
        .set_background(Color::hex(0x090512));
    let mut custom_light_geo: ThemeGeometry = base_light.get_geometry();
    let _: &mut ThemeGeometry = custom_light_geo.set_radius_md(11.0);
    let mut custom_dark_geo: ThemeGeometry = base_dark.get_geometry();
    let _: &mut ThemeGeometry = custom_dark_geo.set_radius_md(13.0);
    let spec: CustomDesignScheme = CustomDesignScheme::new(
        "Neon Brand".to_string(),
        custom_light_pal,
        custom_dark_pal,
        custom_light_geo,
        custom_dark_geo,
    );
    let scheme: DesignScheme = DesignScheme::register_custom(spec.clone());
    let DesignScheme::Custom(custom_id) = scheme else {
        panic!("expected DesignScheme::Custom");
    };
    assert_eq!(DesignScheme::custom_spec(custom_id), Some(spec));
    let light_tok: ThemeTokens = ThemeTokens::resolve(scheme, ThemeMode::Light);
    let dark_tok: ThemeTokens = ThemeTokens::resolve(scheme, ThemeMode::Dark);
    assert_eq!(light_tok.get_scheme(), scheme);
    assert_eq!(light_tok.get_palette().get_primary(), Color::hex(0xFF00AA));
    assert_eq!(light_tok.get_geometry().get_radius_md(), 11.0);
    assert_eq!(dark_tok.get_palette().get_primary(), Color::hex(0x00FFCC));
    assert_eq!(dark_tok.get_geometry().get_radius_md(), 13.0);
    let light_key: ThemeKey = scheme.theme_key(ThemeMode::Light);
    let dark_key: ThemeKey = scheme.theme_key(ThemeMode::Dark);
    assert_eq!(
        ThemeKey::from_lut_index(light_key.lut_index()),
        Some(light_key)
    );
    assert_eq!(
        ThemeKey::from_lut_index(dark_key.lut_index()),
        Some(dark_key)
    );
    assert_eq!(
        light_key.resolve().get_palette().get_primary(),
        Color::hex(0xFF00AA)
    );
    let mut prefs: UiPersistedPrefs = UiPersistedPrefs::default();
    let _: &mut UiPersistedPrefs = prefs.set_scheme(scheme);
    let encoded: String = prefs.encode();
    assert!(encoded.contains(&format!("scheme=custom:{custom_id}")));
    let decoded: UiPersistedPrefs = UiPersistedPrefs::decode(&encoded).unwrap();
    assert_eq!(decoded.get_scheme(), scheme);
    let mut updated_light_pal: ThemePalette = custom_light_pal;
    let _: &mut ThemePalette = updated_light_pal.set_primary(Color::hex(0x22DD88));
    let updated_spec: CustomDesignScheme = CustomDesignScheme::new(
        "Neon Brand V2".to_string(),
        updated_light_pal,
        custom_dark_pal,
        custom_light_geo,
        custom_dark_geo,
    );
    assert!(DesignScheme::update_custom(custom_id, updated_spec));
    assert!(!DesignScheme::update_custom(
        32000,
        CustomDesignScheme::new(
            "Missing".to_string(),
            custom_light_pal,
            custom_dark_pal,
            custom_light_geo,
            custom_dark_geo,
        )
    ));
    let updated_tok: ThemeTokens = ThemeTokens::resolve(scheme, ThemeMode::Light);
    assert_eq!(
        updated_tok.get_palette().get_primary(),
        Color::hex(0x22DD88)
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(400, 200).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let box_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let box_cap: Rc<Cell<NodeId>> = Rc::clone(&box_ref);
    let root: NodeId = app.mount(move || {
        let st: Style = style! {
            Paint::Background(base_light.get_palette().get_primary())
        };
        let nid: NodeId = view! {
            row {
                style: st
            }
        };
        box_cap.set(nid);
        nid
    });
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            remap_subtree_theme_in_place(tree, root, base_light, updated_tok);
        },
        (),
    );
    let remapped_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(box_ref.get())
                .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
        },
        None,
    );
    assert_eq!(remapped_bg, Some(Color::hex(0x22DD88)));
}

#[test]
fn custom_surface_role_and_interaction_role_resolve_exact_colors() {
    assert_copy_eq_hash::<SurfaceRole>();
    assert_copy_eq_hash::<InteractionRole>();
    assert_copy_eq_hash::<CustomInteractionColors>();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let pal: ThemePalette = tokens.get_palette();
    let surf: SurfaceColors = SurfaceColors::new(
        Color::hex(0x112233),
        Color::hex(0xFFEEDD),
        Color::hex(0x445566),
    );
    assert_eq!(pal.surface(SurfaceRole::Custom(surf)), surf);
    let uniform: CustomInteractionColors = CustomInteractionColors::uniform(surf);
    assert_eq!(
        pal.interaction_colors(InteractionRole::Custom(uniform), false, false, false),
        surf
    );
    assert_eq!(
        pal.interaction_colors(InteractionRole::Custom(uniform), true, true, true),
        surf
    );
    let idle: SurfaceColors = SurfaceColors::new(
        Color::hex(0x101010),
        Color::hex(0xFFFFFF),
        Color::hex(0x202020),
    );
    let hover: SurfaceColors = SurfaceColors::new(
        Color::hex(0x202020),
        Color::hex(0xFFFFFF),
        Color::hex(0x303030),
    );
    let pressed: SurfaceColors = SurfaceColors::new(
        Color::hex(0x303030),
        Color::hex(0xFFFFFF),
        Color::hex(0x404040),
    );
    let active_idle: SurfaceColors = SurfaceColors::new(
        Color::hex(0x404040),
        Color::hex(0xFFFFFF),
        Color::hex(0x505050),
    );
    let active_hover: SurfaceColors = SurfaceColors::new(
        Color::hex(0x505050),
        Color::hex(0xFFFFFF),
        Color::hex(0x606060),
    );
    let active_pressed: SurfaceColors = SurfaceColors::new(
        Color::hex(0x606060),
        Color::hex(0xFFFFFF),
        Color::hex(0x707070),
    );
    let six: CustomInteractionColors = CustomInteractionColors::new(
        idle,
        hover,
        pressed,
        active_idle,
        active_hover,
        active_pressed,
    );
    let role: InteractionRole = InteractionRole::Custom(six);
    assert_eq!(pal.interaction_colors(role, false, false, false), idle);
    assert_eq!(pal.interaction_colors(role, false, true, false), hover);
    assert_eq!(pal.interaction_colors(role, false, false, true), pressed);
    assert_eq!(
        pal.interaction_colors(role, true, false, false),
        active_idle
    );
    assert_eq!(
        pal.interaction_colors(role, true, true, false),
        active_hover
    );
    assert_eq!(
        pal.interaction_colors(role, true, false, true),
        active_pressed
    );
    let four: CustomInteractionColors =
        CustomInteractionColors::from_states(idle, hover, pressed, active_idle);
    assert_eq!(
        pal.interaction_colors(InteractionRole::Custom(four), true, false, false),
        active_idle
    );
}

#[test]
fn custom_button_input_tone_typography_and_icon_enums_render_accurately() {
    assert_copy_eq_hash::<EuvButtonVariant>();
    assert_copy_partial_eq::<EuvButtonSize>();
    assert_copy_partial_eq::<EuvInputSize>();
    assert_copy_eq_hash::<EuvTone>();
    assert_copy_partial_eq::<EuvTypographyVariant>();
    assert_copy_eq_hash::<EuvIconName>();
    const CONST_TONE: EuvTone = EuvTone::Custom(SurfaceColors::from_colors(
        Color::hex(0x221144),
        Color::hex(0xFFF0CC),
        Color::hex(0x9955FF),
    ));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let pal: ThemePalette = tokens.get_palette();
    assert_eq!(
        CONST_TONE.colors(pal),
        (Color::hex(0x221144), Color::hex(0xFFF0CC))
    );
    let btn_colors: CustomInteractionColors = CustomInteractionColors::from_states(
        SurfaceColors::new(
            Color::hex(0x223344),
            Color::hex(0xF0F8FF),
            Color::hex(0x88AACC),
        ),
        SurfaceColors::new(
            Color::hex(0x334455),
            Color::hex(0xF0F8FF),
            Color::hex(0x88AACC),
        ),
        SurfaceColors::new(
            Color::hex(0x112233),
            Color::hex(0xF0F8FF),
            Color::hex(0x88AACC),
        ),
        SurfaceColors::new(
            Color::hex(0x445566),
            Color::hex(0xF0F8FF),
            Color::hex(0x88AACC),
        ),
    );
    let btn_metrics: CustomButtonMetrics =
        CustomButtonMetrics::new(50.0, 140.0, 22.0, 17.0, 15.0, 18.0);
    let btn: EuvButton = EuvButton::new("Custom".to_string(), tokens)
        .variant(EuvButtonVariant::Custom(btn_colors))
        .size(EuvButtonSize::Custom(btn_metrics));
    let btn_style: Style = btn.resolved_style();
    assert_eq!(
        btn_style.get_paint().background_color(),
        Some(Color::hex(0x223344))
    );
    assert_eq!(btn_style.get_text().get_color(), Color::hex(0xF0F8FF));
    assert_eq!(
        btn_style.get_paint().get_border().get_color(),
        Color::hex(0x88AACC)
    );
    assert_eq!(btn_style.get_layout().get_height(), Length::Number(50.0));
    assert_eq!(
        btn_style.get_layout().get_min_width(),
        Length::Number(140.0)
    );
    assert_eq!(
        btn_style.get_layout().get_padding(),
        Edges::symmetric(0.0, 22.0)
    );
    assert_eq!(btn_style.get_text().get_font_size(), 17.0);
    assert_eq!(btn_style.get_paint().get_radius(), CornerRadius::all(15.0));
    let input_metrics: CustomInputMetrics = CustomInputMetrics::new(48.0, 18.0, 16.0, 14.0);
    let mut custom_text_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = custom_text_style
        .set_font_size(27.0)
        .set_weight(FontWeight::Bold)
        .set_color(Color::hex(0xAA1177));
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(640, 480).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let inp_sig: Signal<String> = Signal::new(String::new());
    let inp_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inp_cap: Rc<Cell<NodeId>> = Rc::clone(&inp_ref);
    let typo_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let typo_cap: Rc<Cell<NodeId>> = Rc::clone(&typo_ref);
    let badge_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_cap: Rc<Cell<NodeId>> = Rc::clone(&badge_ref);
    let _: NodeId = app.mount(move || {
        let inp_id: NodeId = EuvInput::new(inp_sig, "Custom size".to_string(), tokens)
            .size(EuvInputSize::Custom(input_metrics))
            .mount();
        let typo_id: NodeId = EuvTypography::new(
            "Custom Typo".to_string(),
            EuvTypographyVariant::Custom(custom_text_style),
            tokens,
        )
        .mount();
        let badge_id: NodeId = EuvBadge::new("Tone".to_string(), CONST_TONE, tokens).mount();
        let icon_id: NodeId = EuvIcon::vector(
            EuvIconName::Custom("M 2 8 L 14 8 M 8 2 L 8 14"),
            20.0,
            Color::hex(0x00AA88),
        )
        .mount();
        inp_cap.set(inp_id);
        typo_cap.set(typo_id);
        badge_cap.set(badge_id);
        view! {
            column {
                { inp_id }
                { typo_id }
                { badge_id }
                { icon_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let inp_st: Style = tree.get_node(inp_ref.get()).unwrap().get_style();
            assert_eq!(inp_st.get_layout().get_height(), Length::Number(48.0));
            assert_eq!(
                inp_st.get_layout().get_padding(),
                Edges::symmetric(0.0, 18.0)
            );
            assert_eq!(inp_st.get_text().get_font_size(), 16.0);
            assert_eq!(inp_st.get_paint().get_radius(), CornerRadius::all(14.0));
            let typo_st: Style = tree.get_node(typo_ref.get()).unwrap().get_style();
            assert_eq!(typo_st.get_text().get_font_size(), 27.0);
            assert_eq!(typo_st.get_text().get_color(), Color::hex(0xAA1177));
            let badge_st: Style = tree.get_node(badge_ref.get()).unwrap().get_style();
            assert_eq!(
                badge_st.get_paint().background_color(),
                Some(Color::hex(0x221144))
            );
            assert_eq!(
                badge_st.get_paint().get_border().get_color(),
                Color::hex(0x9955FF)
            );
        },
        (),
    );
    let mut dl: DisplayList = DisplayList::default();
    draw_euv_icon(
        EuvIconName::Custom("M 2 8 L 14 8 M 8 2 L 8 14"),
        Rect::new(0.0, 0.0, 16.0, 16.0),
        &mut dl,
        Color::hex(0x00AA88),
    );
    assert!(
        dl.get_commands().len() >= 2,
        "expected custom SVG path to emit vector draw commands"
    );
}

#[test]
fn custom_result_kanban_codeblock_markdown_find_token_and_inspector_enums() {
    assert_copy_eq_hash::<EuvResultStatus>();
    assert_copy_eq_hash::<EuvKanbanPriority>();
    assert_copy_partial_eq::<EuvCodeBlockSizeMode>();
    assert_copy_eq_hash::<EuvMarkdownAlertKind>();
    assert_eq_type::<EuvMarkdownBlock>();
    assert_copy_eq_hash::<CodeFindMatchHighlight>();
    assert_copy_eq_hash::<CodeTokenKind>();
    assert_copy_partial_eq::<EuvInspectorCorner>();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let pal: ThemePalette = tokens.get_palette();
    let custom_surf: SurfaceColors = SurfaceColors::new(
        Color::hex(0x331155),
        Color::hex(0xFFEEAA),
        Color::hex(0xCC88FF),
    );
    assert_eq!(
        EuvResult::status_surface(EuvResultStatus::Custom(custom_surf), pal),
        custom_surf
    );
    let mut emblem_dl: DisplayList = DisplayList::default();
    draw_result_status_emblem(
        EuvResultStatus::Custom(custom_surf),
        Rect::new(0.0, 0.0, 48.0, 48.0),
        &mut emblem_dl,
        pal,
    );
    assert!(!emblem_dl.get_commands().is_empty());
    const CUSTOM_PRIO: EuvKanbanPriority = EuvKanbanPriority::Custom(SurfaceColors::from_colors(
        Color::hex(0x114422),
        Color::hex(0xCCFFEE),
        Color::hex(0x33AA66),
    ));
    assert_eq!(
        CUSTOM_PRIO.tone(),
        EuvTone::Custom(SurfaceColors::new(
            Color::hex(0x114422),
            Color::hex(0xCCFFEE),
            Color::hex(0x33AA66),
        ))
    );
    const CUSTOM_TOK: CodeTokenKind = CodeTokenKind::Custom(Color::hex(0xFF4499));
    let eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Dark);
    assert_eq!(eva.token_style(CUSTOM_TOK).0, Color::hex(0xFF4499));
    let custom_hl: CodeFindMatchHighlight = CodeFindMatchHighlight::Custom(Color::hex(0x33EEFF));
    assert_eq!(
        custom_hl,
        CodeFindMatchHighlight::Custom(Color::hex(0x33EEFF))
    );
    let anchor: CustomInspectorAnchor =
        CustomInspectorAnchor::new(Some(12.0), Some(16.0), None, None);
    let corner: EuvInspectorCorner = EuvInspectorCorner::Custom(anchor);
    assert_eq!(corner.as_str(), "custom");
    let custom_size: CustomCodeBlockSize = CustomCodeBlockSize::new(Some(360.0), Some(180.0));
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(800, 600).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let code_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_cap: Rc<Cell<NodeId>> = Rc::clone(&code_ref);
    let quote_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let quote_cap: Rc<Cell<NodeId>> = Rc::clone(&quote_ref);
    let hud_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let hud_cap: Rc<Cell<NodeId>> = Rc::clone(&hud_ref);
    let _: NodeId = app.mount(move || {
        let code_id: NodeId = EuvCodeBlock::new("fn main() {}\n".repeat(40), tokens)
            .size_mode(EuvCodeBlockSizeMode::Custom(custom_size))
            .mount();
        let quote_id: NodeId = EuvMarkdownQuote::new(
            EuvMarkdownAlertKind::Custom(custom_surf),
            vec!["Custom alert body".to_string()],
            tokens,
        )
        .mount();
        let hud_id: NodeId = EuvDevInspectorHud::new(EuvInspectorSnapshot::default(), tokens)
            .corner(corner)
            .mount();
        code_cap.set(code_id);
        quote_cap.set(quote_id);
        hud_cap.set(hud_id);
        view! {
            column {
                { code_id }
                { quote_id }
                { hud_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let code_st: Style = tree.get_node(code_ref.get()).unwrap().get_style();
            assert_eq!(code_st.get_layout().get_max_width(), Length::Number(360.0));
            let quote_st: Style = tree.get_node(quote_ref.get()).unwrap().get_style();
            assert_eq!(
                quote_st.get_paint().background_color(),
                Some(Color::hex(0x331155))
            );
            let hud_st: Style = tree.get_node(hud_ref.get()).unwrap().get_style();
            assert_eq!(hud_st.get_layout().top_offset(), Some(12.0));
            assert_eq!(hud_st.get_layout().right_offset(), Some(16.0));
        },
        (),
    );
}

#[test]
fn all_13_additional_visual_enums_support_custom_variants_and_virtual_list_overrides() {
    assert_copy_ord_hash::<AiDynamicTone>();
    assert_copy_ord_hash::<AiDynamicButtonVariant>();
    assert_copy_ord_hash::<AiDynamicTextStyle>();
    assert_copy_ord_hash::<AiDynamicChartKind>();
    assert_copy_eq_hash::<EuvChartKind>();
    assert_copy_eq_hash::<EuvChartSymbol>();
    assert_copy_eq_hash::<MermaidNodeShape>();
    assert_copy_eq_hash::<MermaidEdgeStyle>();
    assert_copy_ord_hash::<EuvDateRangePreset>();
    assert_copy_eq_hash::<EuvRaytracePreset>();
    assert_copy_ord_hash::<LogLevel>();
    assert_copy_eq_hash::<VscodeGitStatus>();
    let custom_tone: AiDynamicTone = AiDynamicTone::Custom(0x7C3AED);
    let mapped_tone: EuvTone = map_ai_dynamic_tone(custom_tone);
    assert!(matches!(mapped_tone, EuvTone::Custom(_)));
    let custom_btn: AiDynamicButtonVariant = AiDynamicButtonVariant::Custom(0x2563EB);
    assert!(matches!(
        map_ai_dynamic_button_variant(custom_btn),
        EuvButtonVariant::Custom(_)
    ));
    let custom_text_style: AiDynamicTextStyle = AiDynamicTextStyle::Custom {
        size_px: 16,
        bold: true,
        mono: true,
    };
    assert_ne!(custom_text_style, AiDynamicTextStyle::Body);
    let custom_ai_chart: AiDynamicChartKind = AiDynamicChartKind::Custom {
        smooth: true,
        area_opacity_pct: 40,
    };
    assert_ne!(custom_ai_chart, AiDynamicChartKind::Bar);
    let mut symbol_dl: DisplayList = DisplayList::default();
    draw_symbol(
        &mut symbol_dl,
        EuvChartSymbol::Custom("M 2 8 L 14 8 M 8 2 L 8 14"),
        Point::new(12.0, 12.0),
        5.0,
        Color::hex(0x0EA5E9),
        Color::hex(0xFFFFFF),
    );
    assert!(!symbol_dl.get_commands().is_empty());
    let mut tb_dl: DisplayList = DisplayList::default();
    draw_chart_toolbox_icon(
        ChartToolboxIcon::Custom("M 2 8 L 14 8"),
        Rect::new(0.0, 0.0, 24.0, 24.0),
        &mut tb_dl,
        Color::hex(0xF59E0B),
    );
    assert!(!tb_dl.get_commands().is_empty());
    let custom_shape: MermaidNodeShape = MermaidNodeShape::Custom {
        corner_radius_px: 10,
        double_border: true,
    };
    let (m_sz, _): (Size, MermaidWrappedText) = mermaid_measure_node_box(custom_shape, "Custom");
    assert!(m_sz.get_width() >= 94.0 && m_sz.get_height() >= 42.0);
    let custom_edge: MermaidEdgeStyle = MermaidEdgeStyle::Custom {
        stroke_width_tenths: 24,
        dashed: true,
        arrow_end: true,
        arrow_start: true,
    };
    assert_ne!(custom_edge, MermaidEdgeStyle::Solid);
    let anchor: EuvCalendarDate = EuvCalendarDate::new(2026, 6, 15);
    let custom_preset: EuvDateRangePreset = EuvDateRangePreset::Custom {
        label: "Last 14 Days",
        days_back: 13,
    };
    assert_eq!(custom_preset.label(), "Last 14 Days");
    let resolved_range: EuvDateRange = custom_preset.resolve(anchor);
    assert_eq!(
        resolved_range,
        EuvDateRange::normalized(EuvCalendarDate::new(2026, 6, 2), anchor)
    );
    let custom_rt: EuvRaytracePreset = EuvRaytracePreset::Custom(7);
    assert_eq!(raytrace_preset_label(custom_rt), "Custom");
    let custom_log: LogLevel = LogLevel::Custom("AUDIT");
    assert_eq!(EuvLogViewer::log_level_meta(custom_log).0, "AUDIT");
    assert_eq!(EuvLogViewer::log_level_index(custom_log), 2);
    let custom_git: VscodeGitStatus = VscodeGitStatus::Custom(Color::hex(0xFF33AA), "X");
    assert_eq!(custom_git.badge_label(), Some("X"));
    let pal: VscodeExplorerPalette = VscodeExplorerPalette::eva_defaults(ThemeMode::Dark);
    assert_eq!(pal.color_for_git_status(custom_git), Color::hex(0xFF33AA));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg
        .set_window(WindowConfig::default().set_size(640, 480).clone())
        .set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let chart_bg: Color = Color::hex(0x10B981);
    let vlist_bg: Color = Color::hex(0x112233);
    let vlist_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let vlist_cap: Rc<Cell<NodeId>> = Rc::clone(&vlist_ref);
    let scroll_sig: Signal<f32> = Signal::new(0.0);
    let _: NodeId = app.mount(move || {
        let chart_node: NodeId = EuvChart::new(
            "Custom Chart".to_string(),
            EuvChartKind::Custom(chart_bg),
            vec![
                EuvChartPoint::new("A".to_string(), 10.0),
                EuvChartPoint::new("B".to_string(), 25.0),
            ],
            tokens,
        )
        .mount();
        let vlist_parts: EuvPartStyles = EuvPartStyles::new().with(
            EuvUiPart::Content,
            style! {
                Space::Gap(Length::Number(6.0))
            },
        );
        let handle: EuvVirtualListHandle = EuvVirtualList::new(10, 20.0, scroll_sig, tokens)
            .viewport_height(120.0)
            .style(style! {
                Paint::Background(vlist_bg)
            })
            .parts(vlist_parts)
            .mount_with_handle(|idx: usize| {
                view! {
                    text { { format!("R{idx}") } }
                }
            });
        let vlist_id: NodeId = handle.root();
        vlist_cap.set(vlist_id);
        view! {
            column {
                { chart_node }
                { vlist_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let actual_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(vlist_ref.get())
                .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
        },
        None,
    );
    assert_eq!(actual_bg, Some(vlist_bg));
}

#[test]
fn custom_mermaid_chart_symbol_and_ai_dynamic_variants_render_cleanly() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Light);
    let mut fc: MermaidFlowchart = MermaidFlowchart::default();
    let _: &mut MermaidFlowchart = fc
        .set_nodes(vec![
            MermaidFlowNode::new(
                "A".to_string(),
                "Custom Double".to_string(),
                MermaidNodeShape::Custom {
                    corner_radius_px: 10,
                    double_border: true,
                },
                None,
            ),
            MermaidFlowNode::new(
                "B".to_string(),
                "Custom Single".to_string(),
                MermaidNodeShape::Custom {
                    corner_radius_px: 4,
                    double_border: false,
                },
                None,
            ),
        ])
        .set_edges(vec![
            MermaidFlowEdge::new(
                "A".to_string(),
                "B".to_string(),
                "bi".to_string(),
                MermaidEdgeStyle::Custom {
                    stroke_width_tenths: 24,
                    dashed: true,
                    arrow_end: true,
                    arrow_start: true,
                },
            ),
            MermaidFlowEdge::new(
                "B".to_string(),
                "A".to_string(),
                "solid".to_string(),
                MermaidEdgeStyle::Custom {
                    stroke_width_tenths: 14,
                    dashed: false,
                    arrow_end: true,
                    arrow_start: false,
                },
            ),
        ]);
    let cmds: Vec<DrawCommand> = build_flowchart_commands(&fc, tokens, eva);
    assert!(cmds.len() >= 4);
    let mut empty_sym_dl: DisplayList = DisplayList::default();
    draw_symbol(
        &mut empty_sym_dl,
        EuvChartSymbol::Custom(""),
        Point::new(10.0, 10.0),
        4.0,
        Color::hex(0x10B981),
        Color::hex(0xFFFFFF),
    );
    assert_eq!(empty_sym_dl.get_commands().len(), 2);
    let spec: AiDynamicSpec = AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Custom Enums Spec".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Column {
            gap: 8.0,
            padding: 8.0,
            align: AiDynamicAlign::Stretch,
            children: vec![
                AiDynamicNode::Text {
                    text: "Bold Mono Custom".to_string(),
                    style: AiDynamicTextStyle::Custom {
                        size_px: 15,
                        bold: true,
                        mono: true,
                    },
                    tone: AiDynamicTone::Custom(0x3B82F6),
                },
                AiDynamicNode::Text {
                    text: "Plain Custom".to_string(),
                    style: AiDynamicTextStyle::Custom {
                        size_px: 6,
                        bold: false,
                        mono: false,
                    },
                    tone: AiDynamicTone::Custom(0x10B981),
                },
                AiDynamicNode::Button {
                    label: "Custom Btn".to_string(),
                    variant: AiDynamicButtonVariant::Custom(0xEF4444),
                    full_width: false,
                    disabled_expr: String::new(),
                    on_click: Vec::new(),
                },
                AiDynamicNode::Chart {
                    title: "Custom Area".to_string(),
                    kind: AiDynamicChartKind::Custom {
                        smooth: true,
                        area_opacity_pct: 40,
                    },
                    data: vec![
                        AiDynamicChartDatum::new("Q1".to_string(), 12.0, String::new()),
                        AiDynamicChartDatum::new("Q2".to_string(), 28.0, String::new()),
                    ],
                    height: 160.0,
                },
                AiDynamicNode::Chart {
                    title: "Custom Line".to_string(),
                    kind: AiDynamicChartKind::Custom {
                        smooth: false,
                        area_opacity_pct: 0,
                    },
                    data: vec![
                        AiDynamicChartDatum::new("Q1".to_string(), 5.0, String::new()),
                        AiDynamicChartDatum::new("Q2".to_string(), 15.0, String::new()),
                    ],
                    height: 160.0,
                },
                AiDynamicNode::Collapsible {
                    title: "Open Branch".to_string(),
                    default_open: true,
                    state_key: "open_branch".to_string(),
                    children: vec![AiDynamicNode::Text {
                        text: "Visible Child".to_string(),
                        style: AiDynamicTextStyle::Body,
                        tone: AiDynamicTone::Neutral,
                    }],
                },
            ],
        },
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(640, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create headless app");
    let _: NodeId = app.mount(move || EuvAiDynamicUi::from_spec(spec.clone(), tokens).render());
    let stats: FrameStats = app.step_frame().expect("step custom enums ui");
    assert!(stats.get_layout_nodes() > 10);
    ReactiveRuntime::reset();
}
