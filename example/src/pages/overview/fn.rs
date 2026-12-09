use super::*;

/// Mounts one contrast-safe quick-launch tile for a single `ShowcaseRouteSpec`.
///
/// # Arguments
///
/// - `&ShowcaseRouteSpec` - Route metadata entry.
/// - `Signal<String>` - Active route signal mutated on click.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive quick-launch tile node.
pub(crate) fn mount_overview_route_tile(
    spec: &ShowcaseRouteSpec,
    route_sig: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let target: String = spec.get_path().to_string();
    let badge_txt: String = spec.get_tag().to_string();
    let title_txt: String = spec.get_label().to_string();
    let desc_txt: String = spec.get_summary().to_string();
    let tile_a11y: String = format!("{title_txt} — {desc_txt}");
    let hovered_sig: Signal<bool> = Signal::new(false);
    let pressed_sig: Signal<bool> = Signal::new(false);
    let on_tile_enter = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_tile_leave = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_tile_down = move |_: &UiEvent| {
        let _: bool = pressed_sig.set_if_changed(true);
    };
    let on_tile_up = move |_: &UiEvent| {
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_dir_click = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(target.clone());
    };
    let tile_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let is_hov: bool = hovered_sig.get();
        let is_press: bool = pressed_sig.get();
        let surface: SurfaceColors =
            live_p.interaction_colors(InteractionRole::OutlineSurface, false, is_hov, is_press);
        let tile_bg: Color = if is_hov || is_press {
            surface.get_bg()
        } else {
            live_p.get_background()
        };
        style! {
            FlexDirection::Row
            Width::new(Length::Percent(100.0))
            Padding::new(Edges::symmetric(SPACE_SM, SPACE_MD))
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap::new(SPACE_SM)
            Overflow::Hidden
            Radius::new(live_g.get_radius_md())
            Background::new(tile_bg)
            Border::new(live_g.get_border_width(), surface.get_border())
            CursorIcon::Pointer
        }
    };
    let badge_box_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            FlexDirection::Row
            Width::new(Length::Px(OVERVIEW_TAG_BADGE_SIZE))
            Height::new(Length::Px(OVERVIEW_TAG_BADGE_SIZE))
            FlexShrink::new(0.0)
            Radius::new(OVERVIEW_PILL_RADIUS)
            Background::new(live_p.get_primary())
            JustifyContent::Center
            AlignItems::Center
        }
    };
    let badge_text_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            FontSize::new(11.5)
            FontFamily::Monospace
            FontWeight::Bold
            TextColor::new(live_p.get_primary_foreground())
            TextAlign::Center
            TextOverflow::Clip
        }
    };
    let title_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            Width::new(Length::Percent(100.0))
            FontSize::new(14.0)
            FontWeight::SemiBold
            TextColor::new(live_p.get_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
        }
    };
    let desc_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            Width::new(Length::Percent(100.0))
            FontSize::new(12.0)
            TextColor::new(live_p.get_muted_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
        }
    };
    let arrow_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            FlexShrink::new(0.0)
            FontSize::new(14.0)
            FontWeight::Bold
            TextColor::new(live_p.get_muted_foreground())
            TextOverflow::Clip
        }
    };
    let row_tertiary_style: Style = style! {
        FlexGrow::new(1.0)
        FlexShrink::new(1.0)
        MinWidth::new(Length::Px(0.0))
        AlignItems::Center
        Gap::new(SPACE_SM)
        Overflow::Hidden
    };
    let column_quaternary_style: Style = style! {
        FlexGrow::new(1.0)
        FlexShrink::new(1.0)
        MinWidth::new(Length::Px(0.0))
        Gap::new(SPACE_XS)
        Overflow::Hidden
    };
    let tile_node: NodeId = view! {
        row {
            bind_style: tile_style
            role: A11yRole::Link
            a11y_label: tile_a11y
            on_pointer_enter: on_tile_enter
            on_pointer_leave: on_tile_leave
            on_pointer_down: on_tile_down
            on_pointer_up: on_tile_up
            on_click: on_dir_click
            row {
                style: row_tertiary_style
                row {
                    bind_style: badge_box_style
                    text {
                        bind_style: badge_text_style
                        { badge_txt }
                    }
                }
                column {
                    style: column_quaternary_style
                    text {
                        bind_style: title_style
                        { title_txt }
                    }
                    text {
                        bind_style: desc_style
                        { desc_txt }
                    }
                }
            }
            text {
                bind_style: arrow_style
                { HOME_DIR_ARROW }
            }
        }
    };
    let mut ctx: Context = current_context();
    ctx.on_pointer_cancel(tile_node, move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    });
    tile_node
}

/// Mounts a single categorized section block inside the overview quick-launch directory.
///
/// # Arguments
///
/// - `&'static str` - Section heading matching `ShowcaseRouteSpec::section`.
/// - `Signal<String>` - Active route signal mutated on tile click.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `Option<NodeId>` - Mounted section block, or `None` when the section has no non-overview routes.
pub(crate) fn mount_overview_section_block(
    section: &'static str,
    route_sig: Signal<String>,
    tokens: ThemeTokens,
) -> Option<NodeId> {
    let tiles: Vec<NodeId> = SHOWCASE_ROUTES
        .iter()
        .filter(|spec: &&ShowcaseRouteSpec| {
            spec.get_section() == section && spec.get_path() != ROUTE_OVERVIEW
        })
        .map(|spec: &ShowcaseRouteSpec| mount_overview_route_tile(spec, route_sig, tokens))
        .collect();
    if tiles.is_empty() {
        return None;
    }
    let count_badge: String = format!("{}", tiles.len());
    let grid_node: NodeId = mount_responsive_grid(tiles, 4);
    let header_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            FontSize::new(11.5)
            FontWeight::Bold
            TextColor::new(live.get_palette().get_muted_foreground())
        }
    };
    Some({
        let column_tertiary_style: Style = style! {
            Width::new(Length::Percent(100.0))
            Gap::new(SPACE_SM)
        };
        let row_secondary_style: Style = style! {
            Width::new(Length::Percent(100.0))
            AlignItems::Center
            Gap::new(SPACE_SM)
        };
        view! {
            column {
                style: column_tertiary_style
                row {
                    style: row_secondary_style
                    text {
                        bind_style: header_style
                        { section }
                    }
                    EuvBadge {
                        label: count_badge
                        tone: EuvTone::Neutral
                        tokens: tokens
                    }
                }
                { grid_node }
            }
        }
    })
}

/// Mounts a concise runtime KPI card with reactive value text and contrast-safe surface tokens.
///
/// # Arguments
///
/// - `&str` - Upper KPI label.
/// - `String` - Static caption text.
/// - `NodeId` - Mounted value text node.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted KPI card node.
pub(crate) fn mount_overview_kpi_card(
    label: &str,
    caption: String,
    value_node: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let label_txt: String = label.to_string();
    let card_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        style! {
            FlexDirection::Column
            Width::new(Length::Percent(100.0))
            Padding::new(Edges::all(SPACE_MD))
            Gap::new(SPACE_XS)
            Overflow::Hidden
            Background::new(live_p.get_card())
            Border::new(live_g.get_border_width(), live_p.get_border())
            Radius::new(live_g.get_radius_lg())
        }
    };
    let label_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width::new(Length::Percent(100.0))
            FontSize::new(12.0)
            FontWeight::Medium
            TextColor::new(live.get_palette().get_muted_foreground())
        }
    };
    let cap_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width::new(Length::Percent(100.0))
            FontSize::new(12.0)
            TextColor::new(live.get_palette().get_muted_foreground())
        }
    };
    view! {
        column {
            bind_style: card_style
            text {
                bind_style: label_style
                { label_txt }
            }
            { value_node }
            text {
                bind_style: cap_style
                { caption }
            }
        }
    }
}

/// Mounts the executive Overview landing page with remote brand hero (`https://devhub.vip/pages/docs/img/euv.png`), live runtime KPI strip, categorized quick-launch cards, and framework highlights.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted overview page node.
pub fn mount_overview_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let route_sig: Signal<String> = state.get_route();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let vp_sig: Signal<Size> = use_viewport_size();
    let hero_header_style = move || -> Style {
        let box_size: Size = vp_sig.get();
        let is_compact: bool = box_size.get_width() < 640.0;
        style! {
            FlexDirection::Row
            Width::new(Length::Percent(100.0))
            AlignItems::Start
            Gap::new(if is_compact { SPACE_SM } else { SPACE_MD })
        }
    };
    let hero_logo_style = move || -> Style {
        let viewport_size: Size = vp_sig.get();
        let size: f32 = if viewport_size.get_width() < 640.0 {
            OVERVIEW_LOGO_MOBILE_SIZE
        } else {
            OVERVIEW_LOGO_SIZE
        };
        style! {
            Width::new(Length::Px(size))
            Height::new(Length::Px(size))
            FlexShrink::new(0.0)
        }
    };
    let hero_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        style! {
            FlexDirection::Column
            Overflow::Hidden
            Width::new(Length::Percent(100.0))
            Padding::new(Edges::all(SPACE_XL))
            Gap::new(SPACE_MD)
            Background::new(live_p.get_card())
            Border::new(live_g.get_border_width().max(1.0), live_p.get_primary().with_alpha(96))
            Radius::new(live_g.get_radius_xl())
            live_g.get_shadow_sm()
        }
    };
    let headline_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width::new(Length::Percent(100.0))
            FontSize::new(20.0)
            FontWeight::Bold
            TextColor::new(live.get_palette().get_card_foreground())
        }
    };
    let hero_desc_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width::new(Length::Percent(100.0))
            FontSize::new(13.5)
            TextColor::new(live.get_palette().get_muted_foreground())
        }
    };
    let kpi_val_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width::new(Length::Percent(100.0))
            FontSize::new(17.0)
            FontWeight::Bold
            TextColor::new(live.get_palette().get_card_foreground())
        }
    };
    let theme_kpi_text = move || -> String {
        let scheme: DesignScheme = scheme_sig.get();
        let mode: ThemeMode = mode_sig.get();
        format!("{} ({mode:?})", scheme.as_str())
    };
    let theme_val_node: NodeId = view! {
        text {
            bind_style: kpi_val_style
            { theme_kpi_text }
        }
    };
    let render_val_node: NodeId = view! {
        text {
            bind_style: kpi_val_style
            { KPI_RENDER_VAL }
        }
    };
    let modules_val: String = format!("{} Routes", SHOWCASE_ROUTES.len());
    let modules_val_node: NodeId = view! {
        text {
            bind_style: kpi_val_style
            { modules_val }
        }
    };
    let targets_val_node: NodeId = view! {
        text {
            bind_style: kpi_val_style
            { KPI_TARGETS_VAL }
        }
    };
    let kpi_cards: Vec<NodeId> = vec![
        mount_overview_kpi_card(
            KPI_THEME_LABEL,
            KPI_THEME_CAP.to_string(),
            theme_val_node,
            tokens,
        ),
        mount_overview_kpi_card(
            KPI_RENDER_LABEL,
            KPI_RENDER_CAP.to_string(),
            render_val_node,
            tokens,
        ),
        mount_overview_kpi_card(
            KPI_MODULES_LABEL,
            KPI_MODULES_CAP.to_string(),
            modules_val_node,
            tokens,
        ),
        mount_overview_kpi_card(
            KPI_TARGETS_LABEL,
            KPI_TARGETS_CAP.to_string(),
            targets_val_node,
            tokens,
        ),
    ];
    let kpi_strip: NodeId = mount_responsive_grid(kpi_cards, 4);
    let sections: [&'static str; 5] = [
        NAV_SEC_CONTENT,
        NAV_SEC_COMPONENTS,
        NAV_SEC_PLATFORM,
        NAV_SEC_ENGINES,
        NAV_SEC_START,
    ];
    let section_blocks: Vec<NodeId> = sections
        .iter()
        .filter_map(|sec: &&'static str| mount_overview_section_block(sec, route_sig, tokens))
        .collect();
    let highlight_cards: Vec<NodeId> = HIGHLIGHT_TITLES
        .iter()
        .zip(HIGHLIGHT_BODIES.iter())
        .map(|(title, body): (&&str, &&str)| {
            let title_str: String = (*title).to_string();
            let body_str: String = (*body).to_string();
            let body_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(tokens);
                style! {
                    Width::new(Length::Percent(100.0))
                    FontSize::new(13.0)
                    TextColor::new(live.get_palette().get_muted_foreground())
                }
            };
            view! {
                EuvCard {
                    title: title_str
                    tokens: tokens
                    text {
                        bind_style: body_style
                        { body_str }
                    }
                }
            }
        })
        .collect();
    let highlight_grid: NodeId = mount_responsive_grid(highlight_cards, 3);
    let on_open_charts = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_CHARTS.to_string());
    };
    let on_open_markdown = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_MARKDOWN.to_string());
    };
    let on_open_3d = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_GAME_3D.to_string());
    };
    let on_open_water = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_WATER.to_string());
    };
    let on_open_stress = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_STRESS.to_string());
    };
    let on_open_themes = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_THEMES.to_string());
    };
    let on_open_github = move |_: &UiEvent| {
        let _: bool = open_external_url(PROJECT_GITHUB_URL);
    };
    let on_open_github_link = move |_: &UiEvent| {
        let _: bool = open_external_url(PROJECT_GITHUB_URL);
    };
    let github_hovered: Signal<bool> = Signal::new(false);
    let on_github_enter = move |_: &UiEvent| {
        let _: bool = github_hovered.set_if_changed(true);
    };
    let on_github_leave = move |_: &UiEvent| {
        let _: bool = github_hovered.set_if_changed(false);
    };
    let github_bar_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_palette: ThemePalette = live.get_palette();
        let live_geometry: ThemeGeometry = live.get_geometry();
        let is_hov: bool = github_hovered.get();
        let surf: SurfaceColors =
            live_palette.interaction_colors(InteractionRole::OutlineSurface, false, is_hov, false);
        style! {
            FlexDirection::Row
            Width::new(Length::Percent(100.0))
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap::new(SPACE_SM)
            Padding::new(Edges::symmetric(SPACE_XS, SPACE_SM))
            Background::new(surf.get_bg())
            Border::new(live_geometry.get_border_width(), surf.get_border())
            Radius::new(live_geometry.get_radius_md())
            CursorIcon::Pointer
            Overflow::Hidden
        }
    };
    let github_url_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_palette: ThemePalette = live.get_palette();
        let link_fg: Color = live_palette
            .readable_foreground_with(live_palette.get_primary(), live_palette.get_card());
        style! {
            FlexGrow::new(1.0)
            FlexShrink::new(1.0)
            MinWidth::new(Length::Px(0.0))
            AlignSelf::Center
            FontFamily::Monospace
            FontSize::new(12.5)
            FontWeight::Medium
            TextColor::new(link_fg)
            Overflow::Hidden
            TextOverflow::Ellipsis
        }
    };
    let github_arrow_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            FlexShrink::new(0.0)
            AlignSelf::Center
            FontSize::new(12.5)
            FontWeight::SemiBold
            TextColor::new(live.get_palette().get_muted_foreground())
            TextOverflow::Clip
        }
    };
    let github_left_style: Style = style! {
        FlexDirection::Row
        FlexGrow::new(1.0)
        FlexShrink::new(1.0)
        MinWidth::new(Length::Px(0.0))
        AlignItems::Center
        Gap::new(SPACE_SM)
        Overflow::Hidden
    };
    let hero_brand_logo: ImageBuffer = euv_brand_logo_image();
    let column_style: Style = style! {
        FlexGrow::new(1.0)
        FlexShrink::new(1.0)
        MinWidth::new(Length::Px(0.0))
        Gap::new(SPACE_XS)
        Overflow::Hidden
    };
    let row_style: Style = style! {
        Width::new(Length::Percent(100.0))
        FlexWrap::Wrap
        AlignItems::Center
        Gap::new(SPACE_XS)
    };
    let column_secondary_style: Style = style! {
        Width::new(Length::Percent(100.0))
        Gap::new(SPACE_LG)
    };
    view! {
        EuvPage {
            title: OVERVIEW_TITLE.to_string()
            subtitle: OVERVIEW_SUBTITLE.to_string()
            tokens: tokens
            view {
                bind_style: hero_style
                row {
                    bind_style: hero_header_style
                    image {
                        source: hero_brand_logo
                        bind_style: hero_logo_style
                    }
                    column {
                        style: column_style
                        row {
                            style: row_style
                            EuvBadge {
                                label: HERO_BADGE_VER.to_string()
                                tone: EuvTone::Primary
                                tokens: tokens
                            }
                            EuvBadge {
                                label: HERO_BADGE_ZERO_WV.to_string()
                                tone: EuvTone::Success
                                tokens: tokens
                            }
                            EuvBadge {
                                label: HERO_BADGE_TARGETS.to_string()
                                tone: EuvTone::Neutral
                                tokens: tokens
                            }
                            EuvBadge {
                                label: HERO_BADGE_FREEZE.to_string()
                                tone: EuvTone::Warning
                                tokens: tokens
                            }
                        }
                        text {
                            bind_style: headline_style
                            { HERO_HEADLINE }
                        }
                    }
                }
                text {
                    bind_style: hero_desc_style
                    { HERO_DESCRIPTION }
                }
                row {
                    bind_style: github_bar_style
                    role: A11yRole::Link
                    a11y_label: OVERVIEW_GITHUB_LINK_A11Y.to_string()
                    on_pointer_enter: on_github_enter
                    on_pointer_leave: on_github_leave
                    on_click: on_open_github_link
                    row {
                        style: github_left_style
                        EuvBadge {
                            label: OVERVIEW_GITHUB_BADGE.to_string()
                            tone: EuvTone::Neutral
                            tokens: tokens
                        }
                        text {
                            bind_style: github_url_style
                            { PROJECT_GITHUB_URL }
                        }
                    }
                    text {
                        bind_style: github_arrow_style
                        { HOME_DIR_ARROW }
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: BTN_OPEN_GITHUB.to_string()
                        tokens: tokens
                        small()
                        on_click: on_open_github
                    }
                    EuvButton {
                        label: BTN_OPEN_CHARTS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_charts
                    }
                    EuvButton {
                        label: BTN_OPEN_MARKDOWN.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_markdown
                    }
                    EuvButton {
                        label: BTN_OPEN_3D_RT.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_3d
                    }
                    EuvButton {
                        label: BTN_OPEN_WATER.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_water
                    }
                    EuvButton {
                        label: BTN_OPEN_STRESS_LAB.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_stress
                    }
                    EuvButton {
                        label: BTN_OPEN_THEMES.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_themes
                    }
                }
            }
            { kpi_strip }
            EuvCard {
                title: HOME_DIR_TITLE.to_string()
                tokens: tokens
                subtitle: HOME_DIR_SUBTITLE
                column {
                    style: column_secondary_style
                    ..section_blocks
                }
            }
            EuvCard {
                title: HIGHLIGHTS_TITLE.to_string()
                tokens: tokens
                subtitle: HIGHLIGHTS_SUBTITLE
                { highlight_grid }
            }
        }
    }
}
