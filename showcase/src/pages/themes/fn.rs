use super::*;

/// Resolves the `(surface, paired foreground)` colors of semantic palette role `idx` so swatch text is always contrast-paired with its own surface.
///
/// # Arguments
///
/// - `&ThemePalette` - Live palette.
/// - `usize` - Role index into `THEMES_ROLE_LABELS`.
///
/// # Returns
///
/// - `(Color, Color)` - Surface color and its readable paired foreground.
pub(crate) fn themes_role_colors(palette: &ThemePalette, idx: usize) -> (Color, Color) {
    match idx {
        1 => (palette.get_card(), palette.get_card_foreground()),
        2 => (palette.get_primary(), palette.get_primary_foreground()),
        3 => (palette.get_secondary(), palette.get_secondary_foreground()),
        4 => (palette.get_muted(), palette.get_foreground()),
        5 => (palette.get_accent(), palette.get_foreground()),
        6 => (
            palette.get_destructive(),
            palette.get_destructive_foreground(),
        ),
        7 => (palette.get_success(), palette.get_success_foreground()),
        8 => (palette.get_warning(), palette.get_warning_foreground()),
        _ => (palette.get_background(), palette.get_foreground()),
    }
}

/// Resolves the shared corner radius of scale step `idx` from the canonical geometry.
///
/// # Arguments
///
/// - `&ThemeGeometry` - Live geometry tokens.
/// - `usize` - Step index into `THEMES_RADIUS_LABELS`.
///
/// # Returns
///
/// - `f32` - Corner radius in logical pixels.
pub(crate) fn themes_radius_value(geometry: &ThemeGeometry, idx: usize) -> f32 {
    match idx {
        0 => geometry.get_radius_sm(),
        1 => geometry.get_radius_md(),
        2 => geometry.get_radius_lg(),
        3 => geometry.get_radius_xl(),
        _ => THEMES_PILL_RADIUS,
    }
}

/// Mounts one live semantic palette swatch whose surface and label colors both track the active scheme.
///
/// # Arguments
///
/// - `usize` - Role index into `THEMES_ROLE_LABELS`.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted swatch node.
pub(crate) fn mount_theme_swatch(idx: usize, tokens: ThemeTokens) -> NodeId {
    let label: &'static str = THEMES_ROLE_LABELS[idx];
    let swatch_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let (bg, _): (Color, Color) = themes_role_colors(&live.get_palette(), idx);
        style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(THEMES_SWATCH_HEIGHT))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Flex::JustifyContent(JustifyContent::Center)
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(bg)
            Paint::Border(Border::new(live.get_geometry().get_border_width(), live.get_palette().get_border()))
            Paint::Radius(Length::Number(live.get_geometry().get_radius_lg()))
        }
    };
    let name_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let (_, fg): (Color, Color) = themes_role_colors(&live.get_palette(), idx);
        let mut computed_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(live.get_geometry().get_font_body()))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(fg)
        };
        computed_style.get_mut_text().set_line_height(1.25);
        computed_style
    };
    let hex_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let (_, fg): (Color, Color) = themes_role_colors(&live.get_palette(), idx);
        let mut element_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(live.get_geometry().get_font_body() - 1.5))
            Text::Family(FontFamily::Monospace)
            Text::Color(fg)
        };
        element_style.get_mut_text().set_line_height(1.25);
        element_style
    };
    let hex_text = move || -> String {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let (bg, _): (Color, Color) = themes_role_colors(&live.get_palette(), idx);
        format!(
            "#{:02X}{:02X}{:02X}",
            bg.get_red(),
            bg.get_green(),
            bg.get_blue()
        )
    };
    let mut name_node: NodeId = NodeId::default();
    let mut hex_node: NodeId = NodeId::default();
    let swatch_node: NodeId = view! {
        view {
            bind_style: swatch_style
            text {
                node_ref: name_node
                bind_style: name_style
                { label }
            }
            text {
                node_ref: hex_node
                bind_style: hex_style
                { hex_text }
            }
        }
    };
    Context::current()
        .get_scene()
        .mutate(move |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[swatch_node, name_node, hex_node]);
        });
    swatch_node
}

/// Mounts one labelled tile of the shared corner radius scale.
///
/// # Arguments
///
/// - `usize` - Step index into `THEMES_RADIUS_LABELS`.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted radius tile node.
pub(crate) fn mount_radius_tile(idx: usize, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let caption: String = THEMES_RADIUS_LABELS[idx].to_string();
    let tile_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            Width::Size(Length::Number(THEMES_RADIUS_TILE))
            Height::Size(Length::Number(THEMES_RADIUS_TILE))
            Paint::Background(live_p.get_primary().with_alpha(36))
            Paint::Border(Border::new(2.0, live_p.get_primary()))
            Paint::Radius(Length::Number(themes_radius_value(&live.get_geometry(), idx)))
        }
    };
    let column_tertiary_style: Style = style! {
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let text_fifth_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
    };
    let mut tile_node: NodeId = NodeId::default();
    let col_node: NodeId = view! {
        column {
            style: column_tertiary_style
            view {
                node_ref: tile_node
                bind_style: tile_style
            }
            text {
                style: text_fifth_style
                { caption }
            }
        }
    };
    Context::current()
        .get_scene()
        .mutate(move |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[tile_node]);
        });
    col_node
}

/// Mounts one spec row (label, visual bar sized by `value`, numeric value) used by the control-height, typography and spacing scales.
///
/// # Arguments
///
/// - `String` - Token label.
/// - `f32` - Token value in logical pixels.
/// - `NodeId` - Pre-mounted visual sample.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted spec row.
pub(crate) fn mount_token_row(
    label: String,
    value: f32,
    sample: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let value_txt: String = format!("{value:.0}px");
    let row_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_tertiary_style: Style = style! {
        Width::Size(Length::Number(96.0))
        Flex::Shrink(FlexFactor::None)
        Text::Size(Length::Number(12.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
    };
    let row_quaternary_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Center)
        Layout::Overflow(Overflow::Hidden)
    };
    let text_quaternary_style: Style = style! {
        Flex::Shrink(FlexFactor::None)
        Text::Size(Length::Number(12.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_foreground())
    };
    view! {
        row {
            style: row_tertiary_style
            text {
                style: text_tertiary_style
                { label }
            }
            row {
                style: row_quaternary_style
                { sample }
            }
            text {
                style: text_quaternary_style
                { value_txt }
            }
        }
    }
}

/// Mounts a primary-tinted horizontal bar of `width` x `height` pixels used as a scale sample.
///
/// # Arguments
///
/// - `f32` - Bar width in logical pixels.
/// - `f32` - Bar height in logical pixels.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted bar node.
pub(crate) fn mount_scale_bar(width: f32, height: f32, tokens: ThemeTokens) -> NodeId {
    let bar_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Number(width))
            Height::Size(Length::Number(height))
            Paint::Background(live.get_palette().get_primary().with_alpha(64))
            Paint::Border(Border::new(1.0, live.get_palette().get_primary()))
            Paint::Radius(Length::Number(live.get_geometry().get_radius_sm()))
        }
    };
    let bar_node: NodeId = view! {
        view {
            bind_style: bar_style
        }
    };
    Context::current()
        .get_scene()
        .mutate(move |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[bar_node]);
        });
    bar_node
}

/// Mounts the Design System studio: scheme selector + live preview rail beside the semantic palette, radius, control-height, typography and spacing scales.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted themes page node.
pub(crate) fn mount_themes_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let pref_sig: Signal<ThemeModePreference> = state.get_theme().get_mode_preference();
    let sys_dark_sig: Signal<bool> = Context::current().get_system_prefers_dark();
    let state_for_cycle: ShowcaseState = state.clone();
    let state_for_mode: ShowcaseState = state.clone();
    let state_for_pref: ShowcaseState = state.clone();
    let init_pref_idx: usize = match pref_sig.get_untracked() {
        ThemeModePreference::Light => 0,
        ThemeModePreference::Dark => 1,
        ThemeModePreference::System => 2,
    };
    let mode_pref_sel_sig: Signal<usize> = Signal::new(init_pref_idx);
    let mode_pref_options: Vec<String> = vec![
        MODE_LIGHT_STR.to_string(),
        MODE_DARK_STR.to_string(),
        MODE_SYSTEM_STR.to_string(),
    ];
    let active_text = move || -> String {
        format!(
            "{PREFIX_ACTIVE_SCHEME}{} ({:?})",
            scheme_sig.get().as_str(),
            mode_sig.get()
        )
    };
    let on_next_scheme = move |_: &Event| {
        state_for_cycle.next_scheme();
    };
    let on_toggle_mode = move |_: &Event| {
        state_for_mode.toggle_theme_mode();
    };
    let mut owned_scheme_nodes: Vec<NodeId> = Vec::with_capacity(DesignScheme::all().len() * 3);
    let mut scheme_row_handles: Vec<(DesignScheme, NodeId)> =
        Vec::with_capacity(DesignScheme::all().len());
    let scheme_buttons: Vec<NodeId> = DesignScheme::all()
        .iter()
        .copied()
        .map(|scheme: DesignScheme| {
            let hovered_sig: Signal<bool> = Signal::new(false);
            let pressed_sig: Signal<bool> = Signal::new(false);
            let on_enter = move |_: &Event| {
                let _: bool = hovered_sig.set_if_changed(true);
            };
            let on_leave = move |_: &Event| {
                let _: bool = hovered_sig.set_if_changed(false);
                let _: bool = pressed_sig.set_if_changed(false);
            };
            let on_down = move |_: &Event| {
                let _: bool = pressed_sig.set_if_changed(true);
            };
            let on_up = move |_: &Event| {
                let _: bool = pressed_sig.set_if_changed(false);
            };
            let on_pick = move |_: &Event| {
                let _: bool = scheme_sig.set_if_changed(scheme);
            };
            let btn_style = move || -> Style {
                let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let live_p: ThemePalette = live.get_palette();
                let live_g: ThemeGeometry = live.get_geometry();
                let active: bool = scheme_sig.get() == scheme;
                let role: InteractionRole = if active {
                    InteractionRole::SolidPrimary
                } else {
                    InteractionRole::OutlineSurface
                };
                let surface: SurfaceColors =
                    live_p.interaction_colors(role, active, hovered_sig.get(), pressed_sig.get());
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(live_g.get_control_sm()))
                    Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Background(surface.get_bg())
                    Paint::Border(Border::new(live_g.get_border_width(), surface.get_border()))
                    Paint::Radius(Length::Number(live_g.get_radius_md()))
                    Interact::Cursor(CursorIcon::Pointer)
                }
            };
            let dot_style = move || -> Style {
                let mode: ThemeMode = mode_sig.get();
                let preview: ThemePalette = ThemeTokens::resolve(scheme, mode).get_palette();
                let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let active: bool = scheme_sig.get() == scheme;
                let border_c: Color = if active {
                    live_p
                        .surface(SurfaceRole::Primary)
                        .get_fg()
                        .with_alpha(180)
                } else {
                    live_p.get_border()
                };
                style! {
                    Width::Size(Length::Number(10.0))
                    Height::Size(Length::Number(10.0))
                    Flex::Shrink(FlexFactor::None)
                    Paint::Background(preview.get_primary())
                    Paint::Border(Border::new(live_g.get_border_width(), border_c))
                    Paint::Radius(Length::Number(THEMES_PILL_RADIUS))
                }
            };
            let lbl_style = move || -> Style {
                let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let live_p: ThemePalette = live.get_palette();
                let active: bool = scheme_sig.get() == scheme;
                let role: InteractionRole = if active {
                    InteractionRole::SolidPrimary
                } else {
                    InteractionRole::OutlineSurface
                };
                let surface: SurfaceColors = live_p.interaction_colors(role, active, false, false);
                style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(12.5))
                    Text::Weight(if active {
                        FontWeight::SemiBold
                        } else {
                            FontWeight::Medium
                    })
                    Text::Color(surface.get_fg())
                    Layout::Overflow(Overflow::Hidden)
                    Text::Overflow(TextOverflow::Ellipsis)
                }
            };
            let scheme_label: String = scheme.as_str().to_string();
            let mut dot_node: NodeId = NodeId::default();
            let mut lbl_node: NodeId = NodeId::default();
            let row_node: NodeId = view! {
                row {
                    bind_style: btn_style
                    role: A11yRole::Button
                    a11y_label: scheme_label.clone()
                    on_pointer_enter: on_enter
                    on_pointer_leave: on_leave
                    on_pointer_down: on_down
                    on_pointer_up: on_up
                    on_click: on_pick
                    view {
                        node_ref: dot_node
                        bind_style: dot_style
                    }
                    text {
                        node_ref: lbl_node
                        bind_style: lbl_style
                        { scheme_label }
                    }
                }
            };
            let mut ctx_tile: Context = Context::current();
            ctx_tile.on_pointer_cancel(row_node, move |_: &Event| {
                let _: bool = hovered_sig.set_if_changed(false);
                let _: bool = pressed_sig.set_if_changed(false);
            });
            owned_scheme_nodes.push(row_node);
            owned_scheme_nodes.push(dot_node);
            owned_scheme_nodes.push(lbl_node);
            scheme_row_handles.push((scheme, row_node));
            row_node
        })
        .collect();
    let swatches: Vec<NodeId> = (0..THEMES_ROLE_LABELS.len())
        .map(|idx: usize| mount_theme_swatch(idx, tokens))
        .collect();
    let palette_grid: NodeId = mount_responsive_grid(swatches, 3);
    let radius_tiles: Vec<NodeId> = (0..THEMES_RADIUS_LABELS.len())
        .map(|idx: usize| mount_radius_tile(idx, tokens))
        .collect();
    let control_values: [f32; 3] = [
        geometry.get_control_sm(),
        geometry.get_control_md(),
        geometry.get_control_lg(),
    ];
    let control_rows: Vec<NodeId> = control_values
        .iter()
        .enumerate()
        .map(|(idx, value): (usize, &f32)| {
            let bar: NodeId = mount_scale_bar(*value * 3.0, *value, tokens);
            mount_token_row(THEMES_CONTROL_LABELS[idx].to_string(), *value, bar, tokens)
        })
        .collect();
    let type_values: [f32; 3] = [
        geometry.get_font_body(),
        geometry.get_font_heading(),
        geometry.get_font_title(),
    ];
    let type_rows: Vec<NodeId> = type_values
        .iter()
        .enumerate()
        .map(|(idx, value): (usize, &f32)| {
            let size: f32 = *value;
            let text_secondary_style: Style = style! {
                Text::Size(Length::Number(size))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let sample: NodeId = view! {
                text {
                    style: text_secondary_style
                    { THEMES_TYPE_SAMPLE }
                }
            };
            mount_token_row(THEMES_TYPE_LABELS[idx].to_string(), size, sample, tokens)
        })
        .collect();
    let space_rows: Vec<NodeId> = THEMES_SPACE_VALUES
        .iter()
        .enumerate()
        .map(|(idx, value): (usize, &f32)| {
            let bar: NodeId = mount_scale_bar(*value * 4.0, SPACE_MD, tokens);
            mount_token_row(THEMES_SPACE_LABELS[idx].to_string(), *value, bar, tokens)
        })
        .collect();
    let preview_query: Signal<String> = Signal::new(String::new());
    let preview_switch: Signal<bool> = Signal::new(true);
    let text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(14.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_foreground())
    };
    let grid_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Layout::GridColumns(GridTracks::Count(2))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let selector_card: NodeId = view! {
        EuvCard {
            title: THEMES_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: THEMES_CARD_SUB
            text {
                style: text_style
                { active_text }
            }
            EuvSegmented {
                options: mode_pref_options
                selected: mode_pref_sel_sig
                tokens: tokens
            }
            EuvActionRow {
                EuvButton {
                    label: BTN_NEXT_SCHEME.to_string()
                    tokens: tokens
                    small()
                    on_click: on_next_scheme
                }
                EuvButton {
                    label: BTN_TOGGLE_MODE.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_toggle_mode
                }
            }
            grid {
                style: grid_style
                ..scheme_buttons
            }
        }
    };
    let row_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let preview_card: NodeId = view! {
        EuvCard {
            title: THEMES_PREVIEW_TITLE.to_string()
            tokens: tokens
            subtitle: THEMES_PREVIEW_SUB
            EuvInput {
                value: preview_query
                placeholder: THEMES_PREVIEW_INPUT.to_string()
                tokens: tokens
            }
            EuvActionRow {
                EuvButton {
                    label: THEMES_PREVIEW_PRIMARY.to_string()
                    tokens: tokens
                    small()
                }
                EuvButton {
                    label: THEMES_PREVIEW_SECONDARY.to_string()
                    tokens: tokens
                    secondary()
                    small()
                }
                EuvButton {
                    label: THEMES_PREVIEW_OUTLINE.to_string()
                    tokens: tokens
                    outline()
                    small()
                }
            }
            row {
                style: row_secondary_style
                EuvBadge {
                    label: THEMES_BADGE_STABLE.to_string()
                    tone: EuvTone::Success
                    tokens: tokens
                }
                EuvBadge {
                    label: THEMES_BADGE_BETA.to_string()
                    tone: EuvTone::Warning
                    tokens: tokens
                }
                EuvBadge {
                    label: THEMES_BADGE_NEW.to_string()
                    tone: EuvTone::Primary
                    tokens: tokens
                }
            }
            EuvSwitch {
                checked: preview_switch
                label: THEMES_PREVIEW_SWITCH.to_string()
                tokens: tokens
            }
        }
    };
    let column_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let rail: NodeId = view! {
        column {
            style: column_secondary_style
            { selector_card }
            { preview_card }
        }
    };
    let scale_cards: Vec<NodeId> = vec![
        {
            let row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Wrap(FlexWrap::Wrap)
                Space::Gap(Length::Number(SPACE_LG))
            };
            view! {
                EuvCard {
                    title: THEMES_RADIUS_TITLE.to_string()
                    tokens: tokens
                    subtitle: THEMES_RADIUS_SUB
                    row {
                        style: row_style
                        ..radius_tiles
                    }
                }
            }
        },
        view! {
            EuvCard {
                title: THEMES_CONTROL_TITLE.to_string()
                tokens: tokens
                subtitle: THEMES_CONTROL_SUB
                ..control_rows
            }
        },
        view! {
            EuvCard {
                title: THEMES_TYPE_TITLE.to_string()
                tokens: tokens
                subtitle: THEMES_TYPE_SUB
                ..type_rows
            }
        },
        view! {
            EuvCard {
                title: THEMES_SPACE_TITLE.to_string()
                tokens: tokens
                subtitle: THEMES_SPACE_SUB
                ..space_rows
            }
        },
    ];
    let scale_grid: NodeId = mount_responsive_grid(scale_cards, 2);
    let column_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let main: NodeId = view! {
        column {
            style: column_style
            EuvSection {
                title: THEMES_PALETTE_TITLE.to_string()
                tokens: tokens
                subtitle: THEMES_PALETTE_SUB
                { palette_grid }
            }
            { scale_grid }
        }
    };
    let studio: NodeId = mount_studio_layout(main, rail);
    let page_node: NodeId = view! {
        EuvPage {
            title: THEMES_TITLE.to_string()
            subtitle: THEMES_SUBTITLE.to_string()
            tokens: tokens
            { studio }
        }
    };
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let prev_page_theme_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let ctx: Context = Context::current();
    let sc_a11y: SceneHandle = ctx.get_scene().clone();
    let sc_anim: SceneHandle = sc_a11y.clone();
    let shared_rows: Rc<[(DesignScheme, NodeId)]> = Rc::from(scheme_row_handles);
    let (page_theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let target_sel: usize = match pref_sig.get() {
                ThemeModePreference::Light => 0,
                ThemeModePreference::Dark => 1,
                ThemeModePreference::System => 2,
            };
            let _: bool = mode_pref_sel_sig.set_if_changed(target_sel);
        });
        let _: Effect = Effect::new(move || {
            let target_pref: ThemeModePreference = match mode_pref_sel_sig.get() {
                0 => ThemeModePreference::Light,
                1 => ThemeModePreference::Dark,
                _ => ThemeModePreference::System,
            };
            if pref_sig.get_untracked() != target_pref {
                state_for_pref.set_theme_mode_preference(target_pref, sys_dark_sig.get_untracked());
            }
        });
        let _: Effect = Effect::new(move || {
            let cur_scheme: DesignScheme = scheme_sig.get();
            let rows_ref: Rc<[(DesignScheme, NodeId)]> = Rc::clone(&shared_rows);
            sc_a11y.mutate(move |tree: &mut SceneTree| {
                for &(opt_scheme, row_id) in rows_ref.iter() {
                    if let Some(node) = tree.get_node_mut(row_id)
                        && let Some(a11y) = node.get_mut_a11y().as_mut()
                    {
                        let _: &mut A11yProps = a11y.set_checked(Some(opt_scheme == cur_scheme));
                    }
                }
            });
        });
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let old_key: ThemeKey = prev_page_theme_key.replace(live_tok.key());
            if old_key == live_tok.key() {
                return;
            }
            sc_anim.mutate(move |tree: &mut SceneTree| {
                ThemeTokens::start_surface_transition(tree, page_node);
            });
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, owned_scheme_nodes.as_slice());
            tree.attach_scope(page_node, page_theme_scope);
        },
        (),
    );
    page_node
}
