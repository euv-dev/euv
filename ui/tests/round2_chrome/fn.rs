use super::*;

fn find_canvas_node(tree: &SceneTree, node_id: NodeId) -> Option<NodeId> {
    if matches!(
        tree.get_node(node_id).map(SceneNode::get_kind),
        Some(NodeKind::Canvas(_))
    ) {
        return Some(node_id);
    }
    for child in tree.children_vec(node_id) {
        if let Some(found) = find_canvas_node(tree, child) {
            return Some(found);
        }
    }
    None
}

fn canvas_commands(app: &App, canvas_id: NodeId) -> Vec<DrawCommand> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let Some(node): Option<&SceneNode> = tree.get_node(canvas_id) else {
                return Vec::new();
            };
            let bounds: Rect = node.get_layout_box().get_bounds();
            let mut display_list: DisplayList = DisplayList::default();
            if let Some(callback) = node.canvas_callback() {
                callback.borrow_mut()(bounds, &mut display_list);
            }
            display_list.get_commands().to_vec()
        },
        Vec::new(),
    )
}

fn icon_stroke_colors(commands: &[DrawCommand]) -> Vec<Color> {
    let mut colors: Vec<Color> = Vec::new();
    for command in commands {
        match command {
            DrawCommand::Line { color, .. } => colors.push(*color),
            DrawCommand::FillRoundedRect { border, .. } if border.get_width() > 0.0 => {
                colors.push(border.get_color());
            }
            _ => {}
        }
    }
    colors
}

fn nearest_node_background(tree: &SceneTree, node_id: NodeId) -> Option<Color> {
    let mut current: NodeId = node_id;
    loop {
        let node: &SceneNode = tree.get_node(current)?;
        let background: Option<Color> = node.style_ref().get_paint().background_color();
        if let Some(background) = background {
            return Some(background);
        }
        current = node.parent_id()?;
    }
}

fn collect_text_paints(
    tree: &SceneTree,
    node_id: NodeId,
    out: &mut Vec<(String, Color, Option<Color>)>,
) {
    let node: Option<&SceneNode> = tree.get_node(node_id);
    if let Some(node) = node
        && let NodeKind::Text(text) = node.get_kind()
    {
        let parent_bg: Option<Color> = nearest_node_background(tree, node_id);
        out.push((
            text.clone(),
            node.style_ref().get_text().get_color(),
            parent_bg,
        ));
    }
    for child in tree.children_vec(node_id) {
        collect_text_paints(tree, child, out);
    }
}

fn find_a11y_node(
    tree: &SceneTree,
    node_id: NodeId,
    role: A11yRole,
    label: &str,
) -> Option<NodeId> {
    let node: &SceneNode = tree.get_node(node_id)?;
    if node
        .a11y_props_ref()
        .is_some_and(|props: &A11yProps| props.get_role() == role && props.get_label() == label)
    {
        return Some(node_id);
    }
    for child in tree.children_vec(node_id) {
        if let Some(found) = find_a11y_node(tree, child, role, label) {
            return Some(found);
        }
    }
    None
}

fn click_node(app: &App, node_id: NodeId) -> bool {
    let event: Event = Event::new(node_id, EventKind::Click(Point::default()));
    let handler: Option<EventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .and_then(|node: &SceneNode| node.get_handlers().handler_for(event.get_kind()))
        },
        None,
    );
    if let Some(handler) = handler
        && let Ok(mut guard) = handler.try_borrow_mut()
    {
        guard(&event);
        return true;
    }
    false
}

fn collect_nine_pixel_pill_backgrounds(tree: &SceneTree, node_id: NodeId, out: &mut Vec<Color>) {
    let node: Option<&SceneNode> = tree.get_node(node_id);
    if let Some(node) = node {
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        if layout.get_width() == Length::Number(9.0)
            && layout.get_height() == Length::Number(9.0)
            && style.get_paint().get_radius().max_radius() == RADIUS_PILL
            && let Some(background) = style.get_paint().background_color()
        {
            out.push(background);
        }
    }
    for child in tree.children_vec(node_id) {
        collect_nine_pixel_pill_backgrounds(tree, child, out);
    }
}

#[test]
fn euv_icon_foreground_matches_explicit_dark_light_theme_tokens() {
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        ReactiveRuntime::reset();
        clear_provided_theme();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Cupertino, mode);
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Cupertino, mode);
        let theme_mount: UiThemeState = theme.clone();
        let mut config: AppConfig = AppConfig::default();
        let _: &mut AppConfig =
            config.set_window(WindowConfig::default().set_size(160, 160).clone());
        let mut app: App = App::headless(config).expect("headless icon app");
        let root: NodeId = app.mount(move || {
            provide_theme(theme_mount);
            view! {
                EuvIcon {
                    icon: Some(EuvIconName::Search)
                    size: 16.0
                }
            }
        });
        let _: FrameStats = app.step_frame().expect("icon frame");
        let canvas_id: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| find_canvas_node(tree, root).unwrap_or_default(),
            NodeId::default(),
        );
        let commands: Vec<DrawCommand> = canvas_commands(&app, canvas_id);
        let colors: Vec<Color> = icon_stroke_colors(&commands);
        assert!(!colors.is_empty());
        assert!(
            colors
                .iter()
                .all(|color: &Color| *color == tokens.get_palette().get_foreground())
        );
        clear_provided_theme();
    }
}

#[test]
fn euv_icon_context_dark_mode_uses_dark_default_tokens_without_provider() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens =
        ThemeTokens::resolve(ThemeTokens::default().get_scheme(), ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_window(WindowConfig::default().set_size(160, 160).clone());
    let mut app: App = App::headless(config).expect("headless icon app");
    let root: NodeId = app.mount(|| {
        let ctx: Context = Context::current();
        let _: bool = ctx.get_theme_mode().set(ThemeMode::Dark);
        view! {
            EuvIcon {
                icon: Some(EuvIconName::Search)
                size: 16.0
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("icon frame");
    let canvas_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| find_canvas_node(tree, root).unwrap_or_default(),
        NodeId::default(),
    );
    let commands: Vec<DrawCommand> = canvas_commands(&app, canvas_id);
    let colors: Vec<Color> = icon_stroke_colors(&commands);
    assert!(!colors.is_empty());
    assert!(
        colors
            .iter()
            .all(|color: &Color| *color == tokens.get_palette().get_foreground())
    );
}

#[test]
fn euv_icon_explicit_style_color_survives_dark_light_theme_switch() {
    for (initial_mode, next_mode) in [
        (ThemeMode::Light, ThemeMode::Dark),
        (ThemeMode::Dark, ThemeMode::Light),
    ] {
        ReactiveRuntime::reset();
        clear_provided_theme();
        let explicit_color: Color = Color::rgb(40, 200, 160);
        let icon_style: Style = style! {
            Text::Color(explicit_color)
        };
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, initial_mode);
        let theme_mount: UiThemeState = theme.clone();
        let mut config: AppConfig = AppConfig::default();
        let _: &mut AppConfig =
            config.set_window(WindowConfig::default().set_size(160, 160).clone());
        let mut app: App = App::headless(config).expect("headless icon app");
        let root: NodeId = app.mount(move || {
            provide_theme(theme_mount);
            view! {
                EuvIcon {
                    icon: Some(EuvIconName::Search)
                    size: 16.0
                    style: icon_style
                }
            }
        });
        let _: FrameStats = app.step_frame().expect("icon frame");
        let canvas_id: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| find_canvas_node(tree, root).unwrap_or_default(),
            NodeId::default(),
        );
        let initial_commands: Vec<DrawCommand> = canvas_commands(&app, canvas_id);
        let initial_colors: Vec<Color> = icon_stroke_colors(&initial_commands);
        assert!(!initial_colors.is_empty());
        assert!(
            initial_colors
                .iter()
                .all(|color: &Color| *color == explicit_color)
        );
        let _: bool = theme.get_mode().set(next_mode);
        let _: FrameStats = app.step_frame().expect("icon themed frame");
        let next_commands: Vec<DrawCommand> = canvas_commands(&app, canvas_id);
        let next_colors: Vec<Color> = icon_stroke_colors(&next_commands);
        assert!(!next_colors.is_empty());
        assert!(
            next_colors
                .iter()
                .all(|color: &Color| *color == explicit_color)
        );
        clear_provided_theme();
    }
}

#[test]
fn markdown_highlight_uses_warning_surface_tokens_across_all_34_themes() {
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            ReactiveRuntime::reset();
            clear_provided_theme();
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let warning_surface: SurfaceColors = tokens.get_palette().surface(SurfaceRole::Warning);
            let mut config: AppConfig = AppConfig::default();
            let _: &mut AppConfig =
                config.set_window(WindowConfig::default().set_size(320, 160).clone());
            let mut app: App = App::headless(config).expect("headless markdown app");
            let root: NodeId = app.mount(move || {
                EuvMarkdownParagraph::new(
                    vec![EuvMarkdownInline::Highlight("highlight".to_string())],
                    tokens,
                )
                .mount()
            });
            let _: FrameStats = app.step_frame().expect("markdown frame");
            let paints: Vec<(String, Color, Option<Color>)> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut out: Vec<(String, Color, Option<Color>)> = Vec::new();
                    collect_text_paints(tree, root, &mut out);
                    out
                },
                Vec::new(),
            );
            let highlighted: &(String, Color, Option<Color>) = paints
                .iter()
                .find(|(text, _, _): &&(String, Color, Option<Color>)| text == "highlight")
                .expect("highlight text");
            assert_eq!(
                highlighted.1,
                warning_surface.get_fg(),
                "{scheme:?} {mode:?}"
            );
            assert_eq!(
                highlighted.2,
                Some(warning_surface.get_bg()),
                "{scheme:?} {mode:?}"
            );
        }
    }
}

#[test]
fn markdown_fullscreen_dots_use_semantic_status_colors_in_dark_light() {
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        ReactiveRuntime::reset();
        clear_provided_theme();
        reset_fullscreen_state();
        let _: usize = EuvOverlayStack::dismiss_all();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Cupertino, mode);
        let palette: ThemePalette = tokens.get_palette();
        let mut config: AppConfig = AppConfig::default();
        let _: &mut AppConfig =
            config.set_window(WindowConfig::default().set_size(800, 600).clone());
        let mut app: App = App::headless(config).expect("headless code block app");
        let _: NodeId = app.mount(move || {
            EuvCodeBlock::new("fn main() {}".to_string(), tokens)
                .language("rust")
                .mount()
        });
        let _: FrameStats = app.step_frame().expect("code block frame");
        let fullscreen_button: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| {
                find_a11y_node(
                    tree,
                    tree.get_root(),
                    A11yRole::Button,
                    CODE_BUTTON_FULLSCREEN,
                )
                .unwrap_or_default()
            },
            NodeId::default(),
        );
        assert_ne!(fullscreen_button, NodeId::default());
        assert!(click_node(&app, fullscreen_button));
        for _ in 0..8_usize {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fullscreen frame");
        }
        let mut dot_colors: Vec<Color> = Vec::new();
        app.get_scene().with_read(
            |tree: &SceneTree| {
                collect_nine_pixel_pill_backgrounds(tree, tree.get_root(), &mut dot_colors);
            },
            (),
        );
        assert_eq!(dot_colors.len(), 6, "{mode:?}");
        assert!(dot_colors.contains(&palette.get_destructive()), "{mode:?}");
        assert!(dot_colors.contains(&palette.get_warning()), "{mode:?}");
        assert!(dot_colors.contains(&palette.get_success()), "{mode:?}");
        let _: usize = EuvOverlayStack::dismiss_all();
        reset_fullscreen_state();
    }
}

#[test]
fn vscode_explorer_surface_harmonization_uses_theme_palette_roles_in_dark_light() {
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: VscodeExplorerPalette = VscodeExplorerPalette::from_theme_tokens(tokens);
            let surface_bg: Color = tokens.get_palette().get_background();
            let opaque_bg: Color = surface_bg.with_alpha(255);
            let hover_alpha: u8 = if mode == ThemeMode::Light { 0x22 } else { 0x42 };
            let selection_alpha: u8 = if mode == ThemeMode::Light { 0x10 } else { 0x14 };
            let expected_hover: Color = blend_over(
                palette.get_git_modified().with_alpha(hover_alpha),
                opaque_bg,
            );
            let expected_selection: Color =
                blend_over(palette.get_row_fg().with_alpha(selection_alpha), opaque_bg);
            let expected_border: Color =
                blend_over(palette.get_row_fg().with_alpha(0x1A), opaque_bg);
            let harmonized: VscodeExplorerPalette = palette.with_surface_bg(surface_bg, mode);
            assert_eq!(
                harmonized.get_hover_bg(),
                expected_hover,
                "{scheme:?} {mode:?}"
            );
            assert_eq!(
                harmonized.get_inactive_sel_bg(),
                expected_selection,
                "{scheme:?} {mode:?}"
            );
            assert_eq!(
                harmonized.get_border(),
                expected_border,
                "{scheme:?} {mode:?}"
            );
        }
    }
}

#[test]
fn html_preview_blockquote_uses_muted_surface_tokens_across_all_34_themes() {
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            ReactiveRuntime::reset();
            clear_provided_theme();
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let muted_surface: SurfaceColors = tokens.get_palette().surface(SurfaceRole::Muted);
            let mut config: AppConfig = AppConfig::default();
            let _: &mut AppConfig =
                config.set_window(WindowConfig::default().set_size(320, 160).clone());
            let mut app: App = App::headless(config).expect("headless html preview app");
            let root: NodeId = app.mount(move || {
                let ctx: Context = Context::current();
                crate::component::render_html_preview(
                    &ctx,
                    "<blockquote>Quoted text</blockquote>",
                    tokens,
                )
            });
            let _: FrameStats = app.step_frame().expect("html preview frame");
            let paints: Vec<(String, Color, Option<Color>)> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut out: Vec<(String, Color, Option<Color>)> = Vec::new();
                    collect_text_paints(tree, root, &mut out);
                    out
                },
                Vec::new(),
            );
            let quoted: &(String, Color, Option<Color>) = paints
                .iter()
                .find(|(text, _, _): &&(String, Color, Option<Color>)| text == "Quoted text")
                .expect("blockquote text");
            assert_eq!(quoted.1, muted_surface.get_fg(), "{scheme:?} {mode:?}");
            assert_eq!(
                quoted.2,
                Some(muted_surface.get_bg()),
                "{scheme:?} {mode:?}"
            );
        }
    }
}
