use super::*;

/// Mounts the redesigned flagship overview dashboard with hero banner, KPI cards, live Freeze lifecycle monitor, cross-component event & state demo, and 7-platform matrix.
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
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let route_sig: Signal<String> = state.get_route();
    let frozen_sig: Signal<usize> = state.get_router().get_frozen_count();
    let mounts_sig: Signal<u32> = state.get_lifecycle_mounts();
    let freezes_sig: Signal<u32> = state.get_lifecycle_freezes();
    let resumes_sig: Signal<u32> = state.get_lifecycle_resumes();
    let last_ev_sig: Signal<String> = state.get_lifecycle_last_event();
    let entries_sig: Signal<Vec<EuvRouteLifecycleEntry>> =
        state.get_router().get_lifecycle_entries();
    let local_counter: LocalState<u32> = state!(1_u32);
    let global_banner: Signal<ShowcaseGlobalBanner> =
        state!(global ShowcaseGlobalBanner = ShowcaseGlobalBanner::default());
    let dir_items: [(&str, &str, &str, &str); 15] = [
        (
            ROUTE_CHARTS,
            HOME_DIR_TAG_CH,
            NAV_LABEL_CHARTS,
            HOME_DIR_DESC_CH,
        ),
        (
            ROUTE_MARKDOWN,
            HOME_DIR_TAG_MD,
            NAV_LABEL_MARKDOWN,
            HOME_DIR_DESC_MD,
        ),
        (ROUTE_LAB, HOME_DIR_TAG_LB, NAV_LABEL_LAB, HOME_DIR_DESC_LB),
        (
            ROUTE_STRESS,
            HOME_DIR_TAG_ST,
            NAV_LABEL_STRESS,
            HOME_DIR_DESC_ST,
        ),
        (
            ROUTE_GAME_3D,
            HOME_DIR_TAG_3D,
            NAV_LABEL_GAME_3D,
            HOME_DIR_DESC_3D,
        ),
        (
            ROUTE_FORMS,
            HOME_DIR_TAG_FM,
            NAV_LABEL_FORMS,
            HOME_DIR_DESC_FM,
        ),
        (
            ROUTE_MEDIA,
            HOME_DIR_TAG_ME,
            NAV_LABEL_MEDIA,
            HOME_DIR_DESC_ME,
        ),
        (
            ROUTE_OVERLAYS,
            HOME_DIR_TAG_OV,
            NAV_LABEL_OVERLAYS,
            HOME_DIR_DESC_OV,
        ),
        (
            ROUTE_THEMES,
            HOME_DIR_TAG_TH,
            NAV_LABEL_THEMES,
            HOME_DIR_DESC_TH,
        ),
        (
            ROUTE_DATA,
            HOME_DIR_TAG_DT,
            NAV_LABEL_DATA,
            HOME_DIR_DESC_DT,
        ),
        (
            ROUTE_REACTIVE,
            HOME_DIR_TAG_RX,
            NAV_LABEL_REACTIVE,
            HOME_DIR_DESC_RX,
        ),
        (
            ROUTE_RENDER,
            HOME_DIR_TAG_RN,
            NAV_LABEL_RENDER,
            HOME_DIR_DESC_RN,
        ),
        (
            ROUTE_WINDOW,
            HOME_DIR_TAG_OS,
            NAV_LABEL_WINDOW,
            HOME_DIR_DESC_OS,
        ),
        (
            ROUTE_GAME,
            HOME_DIR_TAG_2D,
            NAV_LABEL_GAME,
            HOME_DIR_DESC_2D,
        ),
        (
            ROUTE_DYNAMIC,
            HOME_DIR_TAG_OT,
            NAV_LABEL_DYNAMIC,
            HOME_DIR_DESC_OT,
        ),
    ];
    let dir_rows: Vec<NodeId> = dir_items
        .iter()
        .map(|(path, tag, label, desc): &(&str, &str, &str, &str)| {
            let target: String = (*path).to_string();
            let badge_txt: String = (*tag).to_string();
            let title_txt: String = (*label).to_string();
            let desc_txt: String = (*desc).to_string();
            let on_dir_click = move |_: &UiEvent| {
                let _: bool = route_sig.set_if_changed(target.clone());
            };
            view! {
                row {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::symmetric(SPACE_SM, SPACE_MD)
                        align: AlignItems::Center
                        justify: JustifyContent::SpaceBetween
                        gap: SPACE_SM
                        radius: g.get_radius_md()
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        cursor: CursorIcon::Pointer
                    }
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
                            style: {
                                width: Length::Px(34.0)
                                height: Length::Px(34.0)
                                flex_shrink: 0.0
                                radius: 99.0
                                background: p.get_primary().with_alpha(26)
                                justify: JustifyContent::Center
                                align: AlignItems::Center
                            }
                            text {
                                style: {
                                    font_size: 11.5
                                    font_family: FontFamily::Monospace
                                    font_weight: FontWeight::Bold
                                    color: p.get_primary()
                                    text_align: TextAlign::Center
                                    text_overflow: TextOverflow::Clip
                                }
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
                                style: {
                                    width: Length::Percent(100.0)
                                    font_size: 14.0
                                    font_weight: FontWeight::SemiBold
                                    color: p.get_foreground()
                                    overflow: Overflow::Hidden
                                    text_overflow: TextOverflow::Ellipsis
                                }
                                { title_txt }
                            }
                            text {
                                style: {
                                    width: Length::Percent(100.0)
                                    font_size: 12.0
                                    color: p.get_muted_foreground()
                                    overflow: Overflow::Hidden
                                    text_overflow: TextOverflow::Ellipsis
                                }
                                { desc_txt }
                            }
                        }
                    }
                    text {
                        style: {
                            flex_shrink: 0.0
                            font_size: 14.0
                            font_weight: FontWeight::Bold
                            color: p.get_muted_foreground()
                            text_overflow: TextOverflow::Clip
                        }
                        { HOME_DIR_ARROW }
                    }
                }
            }
        })
        .collect();
    let hero_style: Style = style! {
        FlexDirection::Column
        Overflow::Hidden
        width: Length::Percent(100.0)
        padding: Edges::all(SPACE_XL)
        gap: SPACE_MD
        background: p.get_card()
        border: (g.get_border_width().max(1.0), p.get_primary().with_alpha(96))
        radius: g.get_radius_xl()
        shadow: g.get_shadow_md()
    };
    let on_open_markdown = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_MARKDOWN.to_string());
    };
    let on_open_charts = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_CHARTS.to_string());
    };
    let on_open_3d = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_GAME_3D.to_string());
    };
    let on_open_stress = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_STRESS.to_string());
    };
    let on_open_reactive = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_REACTIVE.to_string());
    };
    let lifecycle_stats_text = move || -> String {
        format!(
            "Frozen Pages: {} | Mounts: {} | Freezes: {} | Resumes: {}",
            frozen_sig.get(),
            mounts_sig.get(),
            freezes_sig.get(),
            resumes_sig.get()
        )
    };
    let last_hook_text = move || -> String { format!("Last Hook: {}", last_ev_sig.get()) };
    let cached_routes_text = move || -> String {
        let entries: Vec<EuvRouteLifecycleEntry> = entries_sig.get();
        let summary: Vec<String> = entries
            .iter()
            .map(|e: &EuvRouteLifecycleEntry| format!("{}={:?}", e.get_path(), e.get_phase()))
            .collect();
        if summary.is_empty() {
            LIFECYCLE_ACTIVE_DEFAULT.to_string()
        } else {
            format!("Cached Routes: {}", summary.join(" | "))
        }
    };
    let global_local_text = move || -> String {
        let gb: ShowcaseGlobalBanner = global_banner.get();
        let last_src: &str = if gb.get_last_source().is_empty() {
            SOURCE_NONE
        } else {
            gb.get_last_source().as_str()
        };
        format!(
            "GlobalState Pulses: {} (source: {}) | LocalState (preserved across Freeze): {}",
            gb.get_pulses(),
            last_src,
            local_counter.get()
        )
    };
    let on_emit_pulse = move |_: &UiEvent| {
        let seq: u32 = local_counter.get_untracked();
        emit!(ShowcasePulseEvent {
            source: ROUTE_OVERVIEW.to_string(),
            seq,
        });
    };
    let on_local_inc = move |_: &UiEvent| {
        let _: bool = local_counter.update(|v: &mut u32| *v += 1);
    };
    let on_open_game = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_GAME.to_string());
    };
    let on_open_window = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_WINDOW.to_string());
    };
    let hero_brand_logo: ImageBuffer = euv_brand_logo_image();
    view! {
        EuvPage {
            title: OVERVIEW_TITLE.to_string()
            subtitle: OVERVIEW_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: HOME_DIR_TITLE.to_string()
                tokens: tokens
                subtitle: HOME_DIR_SUBTITLE
                column {
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_SM
                    }
                    ..dir_rows
                }
            }
            view {
                style: hero_style
                row {
                    style: {
                        width: Length::Percent(100.0)
                        align: AlignItems::Center
                        gap: SPACE_MD
                    }
                    image {
                        source: hero_brand_logo
                        style: {
                            width: Length::Px(56.0)
                            height: Length::Px(56.0)
                            flex_shrink: 0.0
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
                            EuvBadge {
                                label: HERO_BADGE_EVA.to_string()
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
                            style: {
                                width: Length::Percent(100.0)
                                font_size: 20.0
                                font_weight: FontWeight::Bold
                                color: p.get_foreground()
                            }
                            { HERO_HEADLINE }
                        }
                    }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        color: p.get_muted_foreground()
                    }
                    { HERO_DESCRIPTION }
                }
                EuvActionRow {
                    EuvButton {
                        label: BTN_OPEN_CHARTS.to_string()
                        tokens: tokens
                        on_click: on_open_charts
                    }
                    EuvButton {
                        label: BTN_OPEN_MARKDOWN.to_string()
                        tokens: tokens
                        secondary()
                        on_click: on_open_markdown
                    }
                    EuvButton {
                        label: BTN_OPEN_3D_RT.to_string()
                        tokens: tokens
                        secondary()
                        on_click: on_open_3d
                    }
                    EuvButton {
                        label: BTN_OPEN_STRESS_LAB.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_open_stress
                    }
                    EuvButton {
                        label: BTN_TRY_REACTIVITY.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_open_reactive
                    }
                }
            }
            EuvStatGrid {
                EuvStatCard {
                    label: STAT_PLATFORMS_LABEL.to_string()
                    value: STAT_PLATFORMS_VAL.to_string()
                    caption: STAT_PLATFORMS_CAP.to_string()
                    tokens: tokens
                }
                EuvStatCard {
                    label: STAT_SCHEMES_LABEL.to_string()
                    value: STAT_SCHEMES_VAL.to_string()
                    caption: STAT_SCHEMES_CAP.to_string()
                    tokens: tokens
                }
                EuvStatCard {
                    label: STAT_RENDER_LABEL.to_string()
                    value: STAT_RENDER_VAL.to_string()
                    caption: STAT_RENDER_CAP.to_string()
                    tokens: tokens
                }
            }
            EuvCard {
                title: CARD_LIFECYCLE_TITLE.to_string()
                tokens: tokens
                subtitle: CARD_LIFECYCLE_SUB
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_primary()
                    }
                    { lifecycle_stats_text }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.5
                        font_family: FontFamily::Monospace
                        color: p.get_muted_foreground()
                    }
                    { last_hook_text }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.5
                        color: p.get_foreground()
                    }
                    { cached_routes_text }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.5
                        font_weight: FontWeight::Medium
                        color: p.get_success()
                    }
                    { global_local_text }
                }
                EuvActionRow {
                    EuvButton {
                        label: BTN_EMIT_PULSE.to_string()
                        tokens: tokens
                        sm()
                        on_click: on_emit_pulse
                    }
                    EuvButton {
                        label: BTN_LOCAL_INC.to_string()
                        tokens: tokens
                        secondary()
                        sm()
                        on_click: on_local_inc
                    }
                    EuvButton {
                        label: BTN_OPEN_GAME_ENGINE.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_open_game
                    }
                    EuvButton {
                        label: BTN_OPEN_OS_SERVICES.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_open_window
                    }
                }
            }
            EuvCard {
                title: CARD_PLATFORMS_TITLE.to_string()
                tokens: tokens
                subtitle: CARD_PLATFORMS_SUB
                EuvTable {
                    headers: vec![
                        TABLE_COL_TARGET.to_string(),
                        TABLE_COL_BACKEND.to_string(),
                        TABLE_COL_GPU.to_string(),
                    ]
                    rows: vec![
                        vec![ROW_WEB.to_string(), ROW_WEB_API.to_string(), ROW_WEB_GPU.to_string()],
                        vec![ROW_MACOS.to_string(), ROW_MACOS_API.to_string(), ROW_MACOS_GPU.to_string()],
                        vec![ROW_IOS.to_string(), ROW_IOS_API.to_string(), ROW_MACOS_GPU.to_string()],
                        vec![ROW_ANDROID.to_string(), ROW_ANDROID_API.to_string(), ROW_ANDROID_GPU.to_string()],
                        vec![ROW_WINDOWS.to_string(), ROW_WINDOWS_API.to_string(), ROW_WINDOWS_GPU.to_string()],
                        vec![ROW_LINUX.to_string(), ROW_LINUX_API.to_string(), ROW_ANDROID_GPU.to_string()],
                    ]
                    tokens: tokens
                }
            }
        }
    }
}
