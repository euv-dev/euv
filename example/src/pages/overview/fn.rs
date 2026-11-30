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
    let on_dir_click = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(target.clone());
    };
    let tile_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        Style::default()
            .row()
            .width(Length::Percent(100.0))
            .padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            .align(AlignItems::Center)
            .justify(JustifyContent::SpaceBetween)
            .gap(SPACE_SM)
            .overflow(Overflow::Hidden)
            .radius(live_g.get_radius_md())
            .background(live_p.get_background())
            .border(live_g.get_border_width(), live_p.get_border())
            .cursor(CursorIcon::Pointer)
    };
    let badge_box_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        Style::default()
            .row()
            .width(Length::Px(OVERVIEW_TAG_BADGE_SIZE))
            .height(Length::Px(OVERVIEW_TAG_BADGE_SIZE))
            .flex_shrink(0.0)
            .radius(OVERVIEW_PILL_RADIUS)
            .background(live_p.get_primary())
            .justify(JustifyContent::Center)
            .align(AlignItems::Center)
    };
    let badge_text_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        Style::default()
            .font_size(11.5)
            .font_family(FontFamily::Monospace)
            .font_weight(FontWeight::Bold)
            .color(live_p.get_primary_foreground())
            .text_align(TextAlign::Center)
            .text_overflow(TextOverflow::Clip)
    };
    let title_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(14.0)
            .font_weight(FontWeight::SemiBold)
            .color(live_p.get_foreground())
            .overflow(Overflow::Hidden)
            .text_overflow(TextOverflow::Ellipsis)
    };
    let desc_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(12.0)
            .color(live_p.get_muted_foreground())
            .overflow(Overflow::Hidden)
            .text_overflow(TextOverflow::Ellipsis)
    };
    let arrow_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        Style::default()
            .flex_shrink(0.0)
            .font_size(14.0)
            .font_weight(FontWeight::Bold)
            .color(live_p.get_muted_foreground())
            .text_overflow(TextOverflow::Clip)
    };
    view! {
        row {
            bind_style: tile_style
            on_click: on_dir_click
            row {
                style: {
                    flex_grow: 1.0
                    flex_shrink: 1.0
                    min_width: Length::Px(0.0)
                    align: AlignItems::Center
                    gap: SPACE_SM
                    overflow: Overflow::Hidden
                }
                row {
                    bind_style: badge_box_style
                    text {
                        bind_style: badge_text_style
                        { badge_txt }
                    }
                }
                column {
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        gap: SPACE_XS
                        overflow: Overflow::Hidden
                    }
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
    }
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
        Style::default()
            .font_size(11.5)
            .font_weight(FontWeight::Bold)
            .color(live.get_palette().get_muted_foreground())
    };
    Some(view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_SM
            }
            row {
                style: {
                    width: Length::Percent(100.0)
                    align: AlignItems::Center
                    gap: SPACE_SM
                }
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
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .padding(Edges::all(SPACE_MD))
            .gap(SPACE_XS)
            .overflow(Overflow::Hidden)
            .background(live_p.get_card())
            .border(live_g.get_border_width(), live_p.get_border())
            .radius(live_g.get_radius_lg())
    };
    let label_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(12.0)
            .font_weight(FontWeight::Medium)
            .color(live.get_palette().get_muted_foreground())
    };
    let cap_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(12.0)
            .color(live.get_palette().get_muted_foreground())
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
        let vp: Size = vp_sig.get();
        let is_compact: bool = vp.get_width() < 640.0;
        Style::default()
            .row()
            .width(Length::Percent(100.0))
            .align(AlignItems::Start)
            .gap(if is_compact { SPACE_SM } else { SPACE_MD })
    };
    let hero_logo_style = move || -> Style {
        let vp: Size = vp_sig.get();
        let size: f32 = if vp.get_width() < 640.0 {
            OVERVIEW_LOGO_MOBILE_SIZE
        } else {
            OVERVIEW_LOGO_SIZE
        };
        Style::default()
            .width(Length::Px(size))
            .height(Length::Px(size))
            .flex_shrink(0.0)
    };
    let targets_badge_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        Style::default()
            .row()
            .height(Length::Px(24.0))
            .justify(JustifyContent::Center)
            .align(AlignItems::Center)
            .padding(Edges::symmetric(0.0, 10.0))
            .overflow(Overflow::Hidden)
            .background(live_p.get_secondary())
            .border(live_g.get_border_width().max(1.0), live_p.get_border())
            .radius(OVERVIEW_PILL_RADIUS)
    };
    let targets_badge_text_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        Style::default()
            .font_size(11.0)
            .font_weight(FontWeight::SemiBold)
            .color(live.get_palette().get_secondary_foreground())
            .text_align(TextAlign::Center)
            .text_overflow(TextOverflow::Ellipsis)
    };
    let hero_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        Style::default()
            .column()
            .overflow(Overflow::Hidden)
            .width(Length::Percent(100.0))
            .padding(Edges::all(SPACE_XL))
            .gap(SPACE_MD)
            .background(live_p.get_card())
            .border(
                live_g.get_border_width().max(1.0),
                live_p.get_primary().with_alpha(96),
            )
            .radius(live_g.get_radius_xl())
            .shadow(live_g.get_shadow_sm())
    };
    let headline_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(20.0)
            .font_weight(FontWeight::Bold)
            .color(live.get_palette().get_card_foreground())
    };
    let hero_desc_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(13.5)
            .color(live.get_palette().get_muted_foreground())
    };
    let kpi_val_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(17.0)
            .font_weight(FontWeight::Bold)
            .color(live.get_palette().get_card_foreground())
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
                Style::default()
                    .width(Length::Percent(100.0))
                    .font_size(13.0)
                    .color(live.get_palette().get_muted_foreground())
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
    let hero_brand_logo: ImageBuffer = euv_brand_logo_image();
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
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            gap: SPACE_XS
                            overflow: Overflow::Hidden
                        }
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                flex_wrap: FlexWrap::Wrap
                                align: AlignItems::Center
                                gap: SPACE_XS
                            }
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
                            view {
                                bind_style: targets_badge_style
                                text {
                                    bind_style: targets_badge_text_style
                                    { HERO_BADGE_TARGETS }
                                }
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
                EuvActionRow {
                    EuvButton {
                        label: BTN_OPEN_CHARTS.to_string()
                        tokens: tokens
                        sm()
                        on_click: on_open_charts
                    }
                    EuvButton {
                        label: BTN_OPEN_MARKDOWN.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_open_markdown
                    }
                    EuvButton {
                        label: BTN_OPEN_3D_RT.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_open_3d
                    }
                    EuvButton {
                        label: BTN_OPEN_WATER.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_open_water
                    }
                    EuvButton {
                        label: BTN_OPEN_STRESS_LAB.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_open_stress
                    }
                    EuvButton {
                        label: BTN_OPEN_THEMES.to_string()
                        tokens: tokens
                        outline()
                        sm()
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
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_LG
                    }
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
