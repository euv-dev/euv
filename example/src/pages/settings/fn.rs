use super::*;

/// Mounts the Appearance & Theme customization card containing the 17 design schemes, mode selector, and semantic contrast preview.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted appearance card node.
pub(crate) fn mount_settings_appearance_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let initial_mode_idx: usize = match mode_sig.get_untracked() {
        ThemeMode::Light => 0,
        ThemeMode::Dark => 1,
    };
    let mode_sel_sig: Signal<usize> = Signal::new(initial_mode_idx);
    let (mode_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let sel: usize = mode_sel_sig.get();
            if sel == 0 {
                let _: bool = mode_sig.set_if_changed(ThemeMode::Light);
            } else if sel == 1 {
                let _: bool = mode_sig.set_if_changed(ThemeMode::Dark);
            } else {
                let sys: ThemeMode = use_system_theme().get();
                let _: bool = mode_sig.set_if_changed(sys);
            }
        })
    });
    let mode_options: Vec<String> = vec![
        MODE_LIGHT_STR.to_string(),
        MODE_DARK_STR.to_string(),
        MODE_SYSTEM_STR.to_string(),
    ];
    let mode_segmented_node: NodeId = view! {
        EuvSegmented {
            options: mode_options
            selected: mode_sel_sig
            tokens: tokens
        }
    };
    let scheme_open_sig: Signal<bool> = Signal::new(false);
    let scheme_hov_sig: Signal<Option<usize>> = Signal::new(None);
    let all_schemes: [DesignScheme; 17] = DesignScheme::all();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let init_g: ThemeGeometry = init_tok.get_geometry();
    let menu_r: f32 = init_g.get_radius_lg();
    let item_r: f32 = concentric_radius(menu_r, CONTROL_INSET);
    let on_toggle_scheme_select = move |_: &UiEvent| {
        let _: bool = scheme_open_sig.update(|v: &mut bool| *v = !*v);
    };
    let trigger_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let bg_s: SurfaceColors = live_p.surface(SurfaceRole::Background);
        Style::default()
            .row()
            .width(Length::Percent(100.0))
            .height(Length::Px(live_g.get_control_md()))
            .padding(Edges::symmetric(0.0, SPACE_MD))
            .justify(JustifyContent::SpaceBetween)
            .align(AlignItems::Center)
            .gap(SPACE_SM)
            .background(bg_s.get_bg())
            .border(live_g.get_border_width(), bg_s.get_border())
            .radius(live_g.get_radius_md())
            .overflow(Overflow::Hidden)
            .cursor(CursorIcon::Pointer)
    };
    let trigger_dot_style = move || -> Style {
        let cur: DesignScheme = scheme_sig.get();
        let mode: ThemeMode = mode_sig.get();
        let preview: ThemePalette = ThemeTokens::resolve(cur, mode).get_palette();
        let live_p: ThemePalette = use_live_tokens(tokens).get_palette();
        Style::default()
            .width(Length::Px(12.0))
            .height(Length::Px(12.0))
            .flex_shrink(0.0)
            .background(preview.get_primary())
            .border(1.0, live_p.get_border())
            .radius(PILL_RADIUS)
    };
    let trigger_label_style = move || -> Style {
        let live_p: ThemePalette = use_live_tokens(tokens).get_palette();
        Style::default()
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .min_width(Length::Px(0.0))
            .font_size(13.5)
            .font_weight(FontWeight::Medium)
            .color(live_p.surface(SurfaceRole::Background).get_fg())
            .overflow(Overflow::Hidden)
            .text_overflow(TextOverflow::Ellipsis)
    };
    let trigger_label_text = move || -> String {
        let cur: DesignScheme = scheme_sig.get();
        scheme_display_label(cur).to_string()
    };
    let paint_select_chevron = move |bounds: Rect, dl: &mut DisplayList| {
        let chevron_color: Color = live_tokens_untracked(tokens)
            .get_palette()
            .get_muted_foreground();
        let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
        let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
        dl.push(DrawCommand::Line {
            from: Point::new(cx - 4.0, cy - 2.0),
            to: Point::new(cx, cy + 2.5),
            color: chevron_color,
            width: 1.6,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(cx, cy + 2.5),
            to: Point::new(cx + 4.0, cy - 2.0),
            color: chevron_color,
            width: 1.6,
        });
    };
    let mut scheme_check_canvases: Vec<NodeId> = Vec::with_capacity(all_schemes.len());
    let scheme_option_nodes: Vec<NodeId> = all_schemes
        .into_iter()
        .enumerate()
        .map(|(idx, scheme): (usize, DesignScheme)| {
            let lbl_str: &'static str = scheme_display_label(scheme);
            let on_pick = move |_: &UiEvent| {
                let _: bool = scheme_sig.set_if_changed(scheme);
                let _: bool = scheme_open_sig.set_if_changed(false);
            };
            let on_enter = move |_: &UiEvent| {
                let _: bool = scheme_hov_sig.set_if_changed(Some(idx));
            };
            let on_leave = move |_: &UiEvent| {
                if scheme_hov_sig.get_untracked() == Some(idx) {
                    let _: bool = scheme_hov_sig.set_if_changed(None);
                }
            };
            let opt_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(tokens);
                let live_p: ThemePalette = live.get_palette();
                let active: bool = scheme_sig.get() == scheme;
                let hovered: bool = scheme_hov_sig.get() == Some(idx);
                let bg: Color = if active {
                    live_p.surface(SurfaceRole::Primary).get_bg()
                } else if hovered {
                    live_p.surface(SurfaceRole::Accent).get_bg()
                } else {
                    COLOR_TRANSPARENT
                };
                Style::default()
                    .row()
                    .width(Length::Percent(100.0))
                    .height(Length::Px(live.get_geometry().get_control_sm()))
                    .padding(Edges::symmetric(0.0, SPACE_SM))
                    .align(AlignItems::Center)
                    .gap(SPACE_SM)
                    .overflow(Overflow::Hidden)
                    .background(bg)
                    .radius(item_r)
                    .cursor(CursorIcon::Pointer)
            };
            let dot_style = move || -> Style {
                let mode: ThemeMode = mode_sig.get();
                let preview: ThemePalette = ThemeTokens::resolve(scheme, mode).get_palette();
                let live_p: ThemePalette = use_live_tokens(tokens).get_palette();
                let active: bool = scheme_sig.get() == scheme;
                let border_c: Color = if active {
                    live_p
                        .surface(SurfaceRole::Primary)
                        .get_fg()
                        .with_alpha(160)
                } else {
                    live_p.get_border()
                };
                Style::default()
                    .width(Length::Px(12.0))
                    .height(Length::Px(12.0))
                    .flex_shrink(0.0)
                    .background(preview.get_primary())
                    .border(1.0, border_c)
                    .radius(PILL_RADIUS)
            };
            let lbl_style = move || -> Style {
                let live_p: ThemePalette = use_live_tokens(tokens).get_palette();
                let active: bool = scheme_sig.get() == scheme;
                let hovered: bool = scheme_hov_sig.get() == Some(idx);
                let fg: Color = if active {
                    live_p.surface(SurfaceRole::Primary).get_fg()
                } else if hovered {
                    live_p.surface(SurfaceRole::Accent).get_fg()
                } else {
                    live_p.surface(SurfaceRole::Card).get_fg()
                };
                Style::default()
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .min_width(Length::Px(0.0))
                    .font_size(13.0)
                    .font_weight(if active {
                        FontWeight::SemiBold
                    } else {
                        FontWeight::Normal
                    })
                    .color(fg)
                    .overflow(Overflow::Hidden)
                    .text_overflow(TextOverflow::Ellipsis)
            };
            let paint_chk = move |bounds: Rect, dl: &mut DisplayList| {
                if scheme_sig.get_untracked() == scheme {
                    let lp: ThemePalette = live_tokens_untracked(tokens).get_palette();
                    let fg: Color = lp.surface(SurfaceRole::Primary).get_fg();
                    draw_euv_icon(EuvIconName::Check, bounds, dl, fg);
                }
            };
            let mut chk_id: NodeId = NodeId::default();
            let row_node: NodeId = view! {
                row {
                    bind_style: opt_style
                    role: A11yRole::MenuItem
                    a11y_label: lbl_str.to_string()
                    on_click: on_pick
                    on_pointer_enter: on_enter
                    on_pointer_leave: on_leave
                    view {
                        bind_style: dot_style
                    }
                    text {
                        bind_style: lbl_style
                        { lbl_str }
                    }
                    canvas {
                        node_ref: chk_id
                        style: {
                            width: Length::Px(13.0)
                            height: Length::Px(13.0)
                            flex_shrink: 0.0
                        }
                        painter: paint_chk
                    }
                }
            };
            scheme_check_canvases.push(chk_id);
            row_node
        })
        .collect();
    let menu_wrap_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let card_s: SurfaceColors = live_p.surface(SurfaceRole::Card);
        let is_open: bool = scheme_open_sig.get();
        Style::default()
            .column()
            .display(if is_open {
                Display::Flex
            } else {
                Display::None
            })
            .pointer_events(if is_open {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            })
            .width(Length::Percent(100.0))
            .padding(Edges::all(CONTROL_INSET))
            .background(card_s.get_bg())
            .border(live_g.get_border_width(), card_s.get_border())
            .radius(live_g.get_radius_lg())
            .shadow(live_g.get_shadow_md())
            .overflow(Overflow::Hidden)
            .z_index(Z_INDEX_FLOATING)
    };
    let mut scheme_select_trigger: NodeId = NodeId::default();
    let scheme_dropdown_node: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_XS
            }
            row {
                node_ref: scheme_select_trigger
                bind_style: trigger_style
                role: A11yRole::Button
                a11y_label: SETTINGS_SCHEME_SELECT_A11Y.to_string()
                on_click: on_toggle_scheme_select
                row {
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        align: AlignItems::Center
                        gap: SPACE_SM
                        overflow: Overflow::Hidden
                    }
                    view {
                        bind_style: trigger_dot_style
                    }
                    text {
                        bind_style: trigger_label_style
                        { trigger_label_text }
                    }
                }
                canvas {
                    style: {
                        width: Length::Px(12.0)
                        height: Length::Px(12.0)
                        flex_shrink: 0.0
                    }
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_select_chevron
                }
            }
            column {
                bind_style: menu_wrap_style
                role: A11yRole::Menu
                a11y_label: SETTINGS_SCHEME_SELECT_A11Y.to_string()
                scroll {
                    style: {
                        Style::default().column()
                        width: Length::Percent(100.0)
                        height: Length::Px(SETTINGS_SCHEME_MENU_MAX_H)
                        max_height: Length::Px(SETTINGS_SCHEME_MENU_MAX_H)
                        gap: CONTROL_INSET
                    }
                    ..scheme_option_nodes
                }
            }
        }
    };
    let s_ctx: Context = current_context();
    let sc_chk: SceneHandle = s_ctx.get_scene().clone();
    let (scheme_dd_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(
            scheme_open_sig,
            SETTINGS_SCHEME_OVERLAY_NAME,
            Z_INDEX_DRAWER - 10,
        );
        Effect::new(move || {
            let _: DesignScheme = scheme_sig.get();
            let _: ThemeTokens = use_live_tokens(tokens);
            sc_chk.with_write(
                |tree: &mut SceneTree| {
                    for &cid in scheme_check_canvases.iter() {
                        tree.mark_dirty(cid, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    let mut s_ctx_key: Context = current_context();
    s_ctx_key.on_key(scheme_select_trigger, move |ev: &UiEvent| {
        let is_esc: bool = matches!(ev.get_kind(), UiEventKind::KeyDown(KeyCode::Escape, _))
            || matches!(ev.get_kind(), UiEventKind::KeyDown(KeyCode::Back, _));
        if is_esc && scheme_open_sig.get_untracked() {
            let _: bool = scheme_open_sig.set_if_changed(false);
        }
    });
    s_ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(scheme_dropdown_node, scheme_dd_scope);
        },
        (),
    );
    let contrast_sample_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .padding(Edges::all(SPACE_MD))
            .gap(SPACE_XS)
            .background(live_p.get_background())
            .border(live_g.get_border_width(), live_p.get_border())
            .radius(live_g.get_radius_md())
            .overflow(Overflow::Hidden)
    };
    let contrast_head_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(13.0)
            .font_weight(FontWeight::SemiBold)
            .color(live.get_palette().get_foreground())
    };
    let contrast_body_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        Style::default()
            .width(Length::Percent(100.0))
            .font_size(12.0)
            .color(live.get_palette().get_muted_foreground())
    };
    let card_node: NodeId = view! {
        EuvCard {
            title: SETTINGS_APPEARANCE_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_APPEARANCE_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_foreground()
                    }
                    { SETTINGS_MODE_HEADING }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_MODE_SUB }
                }
                { mode_segmented_node }
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_foreground()
                    }
                    { SETTINGS_SCHEME_HEADING }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_SCHEME_SUB }
                }
                { scheme_dropdown_node }
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_foreground()
                    }
                    { SETTINGS_CONTRAST_TITLE }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_CONTRAST_SUB }
                }
                view {
                    bind_style: contrast_sample_style
                    text {
                        bind_style: contrast_head_style
                        { SETTINGS_CONTRAST_SAMPLE_HEAD }
                    }
                    text {
                        bind_style: contrast_body_style
                        { SETTINGS_CONTRAST_SAMPLE_BODY }
                    }
                }
                row {
                    style: {
                        width: Length::Percent(100.0)
                        flex_wrap: FlexWrap::Wrap
                        gap: SPACE_SM
                    }
                    EuvBadge {
                        label: SETTINGS_BADGE_PREVIEW_PRIMARY.to_string()
                        tone: EuvTone::Primary
                        tokens: tokens
                    }
                    EuvBadge {
                        label: SETTINGS_BADGE_PREVIEW_SUCCESS.to_string()
                        tone: EuvTone::Success
                        tokens: tokens
                    }
                    EuvBadge {
                        label: SETTINGS_BADGE_PREVIEW_WARNING.to_string()
                        tone: EuvTone::Warning
                        tokens: tokens
                    }
                    EuvBadge {
                        label: SETTINGS_BADGE_PREVIEW_DANGER.to_string()
                        tone: EuvTone::Destructive
                        tokens: tokens
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: SETTINGS_BTN_PREVIEW_PRI.to_string()
                        tokens: tokens
                        sm()
                    }
                    EuvButton {
                        label: SETTINGS_BTN_PREVIEW_SEC.to_string()
                        tokens: tokens
                        secondary()
                        sm()
                    }
                    EuvButton {
                        label: SETTINGS_BTN_PREVIEW_OUT.to_string()
                        tokens: tokens
                        outline()
                        sm()
                    }
                }
            }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(card_node, mode_scope);
        },
        (),
    );
    card_node
}

/// Mounts the Navigation & Chrome toggles card for auto-hiding toolbars, live FPS pill, and horizontal swipe routing.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted chrome settings card node.
pub(crate) fn mount_settings_chrome_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let auto_hide_sig: Signal<bool> = state.get_auto_hide_chrome();
    let show_fps_sig: Signal<bool> = state.get_show_fps_hud();
    let swipe_sig: Signal<bool> = state.get_swipe_routing();
    view! {
        EuvCard {
            title: SETTINGS_NAV_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_NAV_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                EuvSwitch {
                    checked: auto_hide_sig
                    label: SETTINGS_AUTO_HIDE_LABEL.to_string()
                    tokens: tokens
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_AUTO_HIDE_DESC }
                }
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                EuvSwitch {
                    checked: show_fps_sig
                    label: SETTINGS_SHOW_FPS_LABEL.to_string()
                    tokens: tokens
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_SHOW_FPS_DESC }
                }
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                EuvSwitch {
                    checked: swipe_sig
                    label: SETTINGS_SWIPE_ROUTING_LABEL.to_string()
                    tokens: tokens
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_SWIPE_ROUTING_DESC }
                }
            }
        }
    }
}

/// Mounts the Motion & Accessibility card covering reduced motion preference and global animation timing standards.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted motion & accessibility card node.
pub(crate) fn mount_settings_motion_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let reduced_motion_sig: Signal<bool> = state.get_reduced_motion();
    view! {
        EuvCard {
            title: SETTINGS_MOTION_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_MOTION_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                EuvSwitch {
                    checked: reduced_motion_sig
                    label: SETTINGS_REDUCED_MOTION_LABEL.to_string()
                    tokens: tokens
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_REDUCED_MOTION_DESC }
                }
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_foreground()
                    }
                    { SETTINGS_MOTION_RHYTHM_TITLE }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_MD)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_md()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.5
                            font_weight: FontWeight::SemiBold
                            color: p.get_primary()
                        }
                        { SETTINGS_MOTION_MICRO_TITLE }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_MOTION_MICRO_DESC }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_MD)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_md()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.5
                            font_weight: FontWeight::SemiBold
                            color: p.get_primary()
                        }
                        { SETTINGS_MOTION_STD_TITLE }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_MOTION_STD_DESC }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_MD)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_md()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.5
                            font_weight: FontWeight::SemiBold
                            color: p.get_primary()
                        }
                        { SETTINGS_MOTION_EMPH_TITLE }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_MOTION_EMPH_DESC }
                    }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 11.5
                        italic: true
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_MOTION_EASING_NOTE }
                }
            }
        }
    }
}

/// Mounts the Runtime, Project & Defaults card displaying active platform capabilities, repository link, and reset action.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `Signal<String>` - Reactive action feedback readout.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted runtime diagnostics and actions card node.
pub(crate) fn mount_settings_runtime_card(
    state: &ShowcaseState,
    action_log: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let platform: PlatformKind = current_platform();
    let vp_sig: Signal<Size> = use_viewport_size();
    let safe_area_sig: Signal<SafeAreaInsets> = use_safe_area();
    let state_reset: ShowcaseState = state.clone();
    let platform_line: String = format!("{platform:?}");
    let vp_line = move || -> String {
        let vp: Size = vp_sig.get();
        format!("{:.0}x{:.0} px", vp.get_width(), vp.get_height())
    };
    let sa_line = move || -> String {
        let sa: SafeAreaInsets = safe_area_sig.get();
        format!(
            "T{:.0} R{:.0} B{:.0} L{:.0}",
            sa.get_top(),
            sa.get_right(),
            sa.get_bottom(),
            sa.get_left()
        )
    };
    let action_log_text = move || -> String { action_log.get() };
    let on_open_github = move |_: &UiEvent| {
        let _: bool = open_external_url(PROJECT_GITHUB_URL);
        let _: bool = action_log.set(SETTINGS_ACTION_LOG_GITHUB.to_string());
    };
    let on_reset_defaults = move |_: &UiEvent| {
        state_reset.reset_preferences_to_defaults();
        let _: bool = action_log.set(SETTINGS_ACTION_LOG_RESET.to_string());
    };
    view! {
        EuvCard {
            title: SETTINGS_RUNTIME_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_RUNTIME_SUB
            grid {
                style: {
                    width: Length::Percent(100.0)
                    columns: 2
                    gap: SPACE_SM
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_KPI_PLATFORM }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { platform_line }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_KPI_RENDERER }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { SETTINGS_KPI_RENDERER_VAL }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_KPI_VIEWPORT }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { vp_line }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_KPI_SAFE_AREA }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { sa_line }
                    }
                }
            }
            EuvActionRow {
                EuvButton {
                    label: SETTINGS_BTN_GITHUB.to_string()
                    tokens: tokens
                    outline()
                    sm()
                    on_click: on_open_github
                }
                EuvButton {
                    label: SETTINGS_BTN_RESET.to_string()
                    tokens: tokens
                    outline()
                    sm()
                    on_click: on_reset_defaults
                }
            }
            text {
                style: {
                    width: Length::Percent(100.0)
                    font_size: 12.0
                    font_family: FontFamily::Monospace
                    color: p.get_primary()
                }
                { action_log_text }
            }
        }
    }
}

/// Mounts the Adaptive Rendering diagnostics and switch-mode control card on `/settings`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted adaptive rendering card node.
pub(crate) fn mount_settings_adaptive_render_card(
    state: &ShowcaseState,
    tokens: ThemeTokens,
) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let auto_switch_sig: Signal<bool> = state.get_adaptive_auto_switch();
    let active_backend_sig: Signal<String> = state.get_adaptive_active_backend();
    let rec_backend_sig: Signal<String> = state.get_adaptive_recommended_backend();
    let cpu_mirror_sig: Signal<bool> = state.get_adaptive_cpu_mirror_active();
    let timing_src_sig: Signal<String> = state.get_adaptive_present_timing_source();
    let upload_strat_sig: Signal<String> = state.get_adaptive_upload_strategy();
    let attempts_sig: Signal<u64> = state.get_adaptive_handoff_attempts();
    let successes_sig: Signal<u64> = state.get_adaptive_handoff_successes();
    let aborts_sig: Signal<u64> = state.get_adaptive_handoff_aborts();
    let init_idx: usize = if auto_switch_sig.get_untracked() {
        1
    } else {
        0
    };
    let switch_sel_sig: Signal<usize> = Signal::new(init_idx);
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let expected: usize = if auto_switch_sig.get() { 1 } else { 0 };
            let _: bool = switch_sel_sig.set_if_changed(expected);
        });
        Effect::new(move || {
            let next_auto: bool = switch_sel_sig.get() == 1;
            let _: bool = auto_switch_sig.set_if_changed(next_auto);
        })
    });
    let switch_options: Vec<String> = vec![
        SETTINGS_ADAPTIVE_OPT_RECOMMEND.to_string(),
        SETTINGS_ADAPTIVE_OPT_AUTO.to_string(),
    ];
    let switch_segmented: NodeId = view! {
        EuvSegmented {
            options: switch_options
            selected: switch_sel_sig
            tokens: tokens
        }
    };
    let switch_mode_val = move || -> String {
        if auto_switch_sig.get() {
            SETTINGS_ADAPTIVE_OPT_AUTO.to_string()
        } else {
            SETTINGS_ADAPTIVE_OPT_RECOMMEND.to_string()
        }
    };
    let active_backend_val = move || -> String { active_backend_sig.get() };
    let rec_backend_val = move || -> String { rec_backend_sig.get() };
    let cpu_mirror_val = move || -> String {
        if cpu_mirror_sig.get() {
            SETTINGS_ADAPTIVE_MIRROR_YES.to_string()
        } else {
            SETTINGS_ADAPTIVE_MIRROR_NO.to_string()
        }
    };
    let timing_src_val = move || -> String { timing_src_sig.get() };
    let upload_strat_val = move || -> String { upload_strat_sig.get() };
    let handoffs_val = move || -> String {
        format!(
            "{} / {} / {}",
            attempts_sig.get(),
            successes_sig.get(),
            aborts_sig.get()
        )
    };
    let card_node: NodeId = view! {
        EuvCard {
            title: SETTINGS_ADAPTIVE_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_ADAPTIVE_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_foreground()
                    }
                    { SETTINGS_ADAPTIVE_MODE_HEADING }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { SETTINGS_ADAPTIVE_MODE_SUB }
                }
                { switch_segmented }
            }
            grid {
                style: {
                    width: Length::Percent(100.0)
                    columns: 2
                    gap: SPACE_SM
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_ADAPTIVE_KPI_SWITCH_MODE }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { switch_mode_val }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_ADAPTIVE_KPI_ACTIVE_BACKEND }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { active_backend_val }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_ADAPTIVE_KPI_RECOMMENDED_BACKEND }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { rec_backend_val }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_ADAPTIVE_KPI_CPU_MIRROR }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { cpu_mirror_val }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_ADAPTIVE_KPI_TIMING_SOURCE }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { timing_src_val }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_ADAPTIVE_KPI_UPLOAD_STRATEGY }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { upload_strat_val }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_ADAPTIVE_KPI_HANDOFFS }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { handoffs_val }
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { SETTINGS_ADAPTIVE_KPI_EQUIVALENCE }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_foreground()
                        }
                        { SETTINGS_ADAPTIVE_EQUIVALENCE_VAL }
                    }
                }
            }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(card_node, sync_scope);
        },
        (),
    );
    card_node
}

/// Mounts a concise Hot Update & Proxy status card linking directly to the Dynamic OTA studio.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted hot-update status card handle.
pub(crate) fn mount_settings_hot_update_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let cfg: HotUpdateProxyConfig = resolve_proxy_env();
    let proxy_label: &str = cfg.proxy_url_str().unwrap_or("Direct (no proxy)");
    let summary: String = format!(
        "Server: {}  |  Proxy: {proxy_label}  |  Channel: {}",
        cfg.get_server_url(),
        cfg.get_channel()
    );
    let route_sig: Signal<String> = state.get_route();
    let on_open_dynamic = move |_: &UiEvent| {
        let _: bool = route_sig.set_if_changed(ROUTE_DYNAMIC.to_string());
    };
    view! {
        EuvCard {
            title: SETTINGS_HOT_UPDATE_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_HOT_UPDATE_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                    overflow: Overflow::Hidden
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        font_family: FontFamily::Monospace
                        color: p.get_muted_foreground()
                    }
                    { summary }
                }
                EuvActionRow {
                    EuvButton {
                        label: SETTINGS_BTN_OPEN_HOT_UPDATE.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_open_dynamic
                    }
                }
            }
        }
    }
}

/// Mounts the unified showcase `/settings` preferences page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted settings page container handle.
pub fn mount_settings_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let action_log: Signal<String> = Signal::new(SETTINGS_ACTION_LOG_READY.to_string());
    let appearance_card: NodeId = mount_settings_appearance_card(state, tokens);
    let chrome_card: NodeId = mount_settings_chrome_card(state, tokens);
    let motion_card: NodeId = mount_settings_motion_card(state, tokens);
    let adaptive_card: NodeId = mount_settings_adaptive_render_card(state, tokens);
    let hot_update_card: NodeId = mount_settings_hot_update_card(state, tokens);
    let runtime_card: NodeId = mount_settings_runtime_card(state, action_log, tokens);
    let top_grid: NodeId = mount_responsive_grid(vec![chrome_card, motion_card], 2);
    view! {
        EuvPage {
            title: SETTINGS_TITLE.to_string()
            subtitle: SETTINGS_SUBTITLE.to_string()
            tokens: tokens
            { appearance_card }
            { top_grid }
            { adaptive_card }
            { hot_update_card }
            { runtime_card }
        }
    }
}
