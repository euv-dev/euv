use super::*;

/// Mounts the Appearance & Theme customization card using `EuvRichSelect` for the 17 design schemes with full bidirectional navbar theme sync, mode selector, and semantic contrast preview.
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
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let pref_sig: Signal<ThemeModePreference> = state.get_theme().get_mode_preference();
    let sys_dark_sig: Signal<bool> = Context::current().get_system_prefers_dark();
    let state_mode: ShowcaseState = state.clone();
    let initial_mode_idx: usize = match pref_sig.get_untracked() {
        ThemeModePreference::Light => 0,
        ThemeModePreference::Dark => 1,
        ThemeModePreference::System => 2,
    };
    let mode_sel_sig: Signal<usize> = Signal::new(initial_mode_idx);
    let scheme_val_sig: Signal<String> =
        Signal::new(scheme_display_label(scheme_sig.get_untracked()).to_string());
    let scheme_open_sig: Signal<bool> = Signal::new(false);
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let target_sel: usize = match pref_sig.get() {
                ThemeModePreference::Light => 0,
                ThemeModePreference::Dark => 1,
                ThemeModePreference::System => 2,
            };
            let _: bool = mode_sel_sig.set_if_changed(target_sel);
        });
        let _: Effect = Effect::new(move || {
            let target_pref: ThemeModePreference = match mode_sel_sig.get() {
                0 => ThemeModePreference::Light,
                1 => ThemeModePreference::Dark,
                _ => ThemeModePreference::System,
            };
            if pref_sig.get_untracked() != target_pref {
                state_mode.set_theme_mode_preference(target_pref, sys_dark_sig.get_untracked());
            }
        });
        Effect::new(move || {
            let live_scheme: DesignScheme = scheme_sig.get();
            let _: bool =
                scheme_val_sig.set_if_changed(scheme_display_label(live_scheme).to_string());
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
    let init_mode: ThemeMode = mode_sig.get_untracked();
    let rich_options: Vec<EuvRichSelectOption> = DesignScheme::all()
        .into_iter()
        .map(|scheme: DesignScheme| {
            let lbl: &str = scheme_display_label(scheme);
            let swatch_color: Color = ThemeTokens::resolve(scheme, init_mode)
                .get_palette()
                .get_primary();
            EuvRichSelectOption::new(lbl.to_string(), lbl.to_string()).swatch(swatch_color)
        })
        .collect();
    let scheme_select_node: NodeId =
        EuvRichSelect::new(rich_options, scheme_val_sig, scheme_open_sig, tokens)
            .placeholder(SETTINGS_SCHEME_SELECT_A11Y)
            .trigger_a11y_label(SETTINGS_SCHEME_SELECT_A11Y)
            .max_menu_height(SETTINGS_SCHEME_MENU_MAX_H)
            .on_change(move |picked_label: &str| {
                if let Some(found) = DesignScheme::all()
                    .into_iter()
                    .find(|s: &DesignScheme| scheme_display_label(*s) == picked_label)
                {
                    let _: bool = scheme_sig.set_if_changed(found);
                }
            })
            .mount();
    let contrast_sample_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(live_p.get_background())
            Paint::Border(Border::new(live_g.get_border_width(), live_p.get_border()))
            Paint::Radius(Length::Number(live_g.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        }
    };
    let contrast_head_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live.get_palette().get_foreground())
        }
    };
    let contrast_body_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let column_block_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let section_heading_style = move || -> Style {
        let live_p: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live_p.surface(SurfaceRole::Card).get_fg())
        }
    };
    let section_sub_style = move || -> Style {
        let live_p: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(live_p.get_muted_foreground())
        }
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let mut mode_head_node: NodeId = NodeId::default();
    let mut mode_sub_node: NodeId = NodeId::default();
    let mut scheme_head_node: NodeId = NodeId::default();
    let mut scheme_sub_node: NodeId = NodeId::default();
    let mut contrast_title_node: NodeId = NodeId::default();
    let mut contrast_sub_node: NodeId = NodeId::default();
    let mut contrast_sample_node: NodeId = NodeId::default();
    let mut contrast_head_node: NodeId = NodeId::default();
    let mut contrast_body_node: NodeId = NodeId::default();
    let card_node: NodeId = view! {
        EuvCard {
            title: SETTINGS_APPEARANCE_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_APPEARANCE_SUB
            column {
                style: column_block_style
                text {
                    node_ref: mode_head_node
                    bind_style: section_heading_style
                    { SETTINGS_MODE_HEADING }
                }
                text {
                    node_ref: mode_sub_node
                    bind_style: section_sub_style
                    { SETTINGS_MODE_SUB }
                }
                { mode_segmented_node }
            }
            column {
                style: column_block_style
                text {
                    node_ref: scheme_head_node
                    bind_style: section_heading_style
                    { SETTINGS_SCHEME_HEADING }
                }
                text {
                    node_ref: scheme_sub_node
                    bind_style: section_sub_style
                    { SETTINGS_SCHEME_SUB }
                }
                { scheme_select_node }
            }
            column {
                style: column_block_style
                text {
                    node_ref: contrast_title_node
                    bind_style: section_heading_style
                    { SETTINGS_CONTRAST_TITLE }
                }
                text {
                    node_ref: contrast_sub_node
                    bind_style: section_sub_style
                    { SETTINGS_CONTRAST_SUB }
                }
                view {
                    node_ref: contrast_sample_node
                    bind_style: contrast_sample_style
                    text {
                        node_ref: contrast_head_node
                        bind_style: contrast_head_style
                        { SETTINGS_CONTRAST_SAMPLE_HEAD }
                    }
                    text {
                        node_ref: contrast_body_node
                        bind_style: contrast_body_style
                        { SETTINGS_CONTRAST_SAMPLE_BODY }
                    }
                }
                row {
                    style: row_style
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
                        small()
                    }
                    EuvButton {
                        label: SETTINGS_BTN_PREVIEW_SEC.to_string()
                        tokens: tokens
                        secondary()
                        small()
                    }
                    EuvButton {
                        label: SETTINGS_BTN_PREVIEW_OUT.to_string()
                        tokens: tokens
                        outline()
                        small()
                    }
                }
            }
        }
    };
    let owned_theme_nodes: [NodeId; 9] = [
        mode_head_node,
        mode_sub_node,
        scheme_head_node,
        scheme_sub_node,
        contrast_title_node,
        contrast_sub_node,
        contrast_sample_node,
        contrast_head_node,
        contrast_body_node,
    ];
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &owned_theme_nodes);
            tree.attach_scope(card_node, sync_scope);
        },
        (),
    );
    card_node
}

/// Mounts the Navigation & Chrome toggles card using declarative `EuvSettingRow` controls.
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
    let auto_hide_ctrl: NodeId = view! {
        EuvSwitch {
            checked: state.get_auto_hide_chrome()
            label: String::new()
            tokens: tokens
        }
    };
    let show_fps_ctrl: NodeId = view! {
        EuvSwitch {
            checked: state.get_show_fps_hud()
            label: String::new()
            tokens: tokens
        }
    };
    let swipe_ctrl: NodeId = view! {
        EuvSwitch {
            checked: state.get_swipe_routing()
            label: String::new()
            tokens: tokens
        }
    };
    let row_auto_hide: NodeId =
        EuvSettingRow::new(SETTINGS_AUTO_HIDE_LABEL.to_string(), auto_hide_ctrl, tokens)
            .description(SETTINGS_AUTO_HIDE_DESC)
            .divider(true)
            .mount();
    let row_fps: NodeId =
        EuvSettingRow::new(SETTINGS_SHOW_FPS_LABEL.to_string(), show_fps_ctrl, tokens)
            .description(SETTINGS_SHOW_FPS_DESC)
            .divider(true)
            .mount();
    let row_swipe: NodeId =
        EuvSettingRow::new(SETTINGS_SWIPE_ROUTING_LABEL.to_string(), swipe_ctrl, tokens)
            .description(SETTINGS_SWIPE_ROUTING_DESC)
            .divider(false)
            .mount();
    view! {
        EuvCard {
            title: SETTINGS_NAV_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_NAV_SUB
            { row_auto_hide }
            { row_fps }
            { row_swipe }
        }
    }
}

/// Mounts the Motion & Accessibility card using `EuvSettingRow` and `EuvDescriptions`.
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
    let reduced_ctrl: NodeId = view! {
        EuvSwitch {
            checked: state.get_reduced_motion()
            label: String::new()
            tokens: tokens
        }
    };
    let reduced_row: NodeId = EuvSettingRow::new(
        SETTINGS_REDUCED_MOTION_LABEL.to_string(),
        reduced_ctrl,
        tokens,
    )
    .description(SETTINGS_REDUCED_MOTION_DESC)
    .divider(true)
    .mount();
    let rhythm_desc: NodeId = EuvDescriptions::new(
        vec![
            EuvDescriptionItem::new(
                SETTINGS_MOTION_MICRO_TITLE.to_string(),
                SETTINGS_MOTION_MICRO_DESC.to_string(),
            ),
            EuvDescriptionItem::new(
                SETTINGS_MOTION_STD_TITLE.to_string(),
                SETTINGS_MOTION_STD_DESC.to_string(),
            ),
            EuvDescriptionItem::new(
                SETTINGS_MOTION_EMPH_TITLE.to_string(),
                SETTINGS_MOTION_EMPH_DESC.to_string(),
            ),
            EuvDescriptionItem::new(
                SETTINGS_MOTION_EASING_KEY.to_string(),
                SETTINGS_MOTION_EASING_NOTE.to_string(),
            ),
        ],
        tokens,
    )
    .title(SETTINGS_MOTION_RHYTHM_TITLE)
    .columns(1)
    .bordered(true)
    .mount();
    view! {
        EuvCard {
            title: SETTINGS_MOTION_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_MOTION_SUB
            { reduced_row }
            { rhythm_desc }
        }
    }
}

/// Mounts the Runtime, Project & Defaults card displaying platform diagnostics via `EuvDescriptions`, repository link, and reset action.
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
    let palette: ThemePalette = tokens.get_palette();
    let platform: PlatformKind = Context::current_platform();
    let vp_now: Size = EuvHooks::use_viewport_size().get_untracked();
    let sa_now: SafeAreaInsets = SystemEventSubscription::use_safe_area().get_untracked();
    let state_reset: ShowcaseState = state.clone();
    let diag_node: NodeId = EuvDescriptions::new(
        vec![
            EuvDescriptionItem::new(SETTINGS_KPI_PLATFORM.to_string(), format!("{platform:?}")),
            EuvDescriptionItem::new(
                SETTINGS_KPI_RENDERER.to_string(),
                SETTINGS_KPI_RENDERER_VAL.to_string(),
            ),
            EuvDescriptionItem::new(
                SETTINGS_KPI_VIEWPORT.to_string(),
                format!("{:.0}x{:.0} px", vp_now.get_width(), vp_now.get_height()),
            ),
            EuvDescriptionItem::new(
                SETTINGS_KPI_SAFE_AREA.to_string(),
                format!(
                    "T{:.0} R{:.0} B{:.0} L{:.0}",
                    sa_now.get_top(),
                    sa_now.get_right(),
                    sa_now.get_bottom(),
                    sa_now.get_left()
                ),
            ),
        ],
        tokens,
    )
    .columns(2)
    .bordered(true)
    .mount();
    let action_log_text = move || -> String { action_log.get() };
    let on_open_github = move |_: &Event| {
        let _: bool = SystemCapabilities::open_external_url(PROJECT_GITHUB_URL);
        let _: bool = action_log.set(SETTINGS_ACTION_LOG_GITHUB.to_string());
    };
    let on_reset_defaults = move |_: &Event| {
        state_reset.reset_preferences_to_defaults();
        let _: bool = action_log.set(SETTINGS_ACTION_LOG_RESET.to_string());
    };
    let text_log_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_primary())
    };
    view! {
        EuvCard {
            title: SETTINGS_RUNTIME_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_RUNTIME_SUB
            { diag_node }
            EuvActionRow {
                EuvButton {
                    label: SETTINGS_BTN_GITHUB.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_open_github
                }
                EuvButton {
                    label: SETTINGS_BTN_RESET.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_reset_defaults
                }
            }
            text {
                style: text_log_style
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
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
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
    let switch_mode_row: NodeId = EuvSettingRow::new(
        SETTINGS_ADAPTIVE_MODE_HEADING.to_string(),
        switch_segmented,
        tokens,
    )
    .description(SETTINGS_ADAPTIVE_MODE_SUB)
    .divider(true)
    .mount();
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
    let grid_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Layout::GridColumns(GridTracks::Count(2))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let cell_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Min(Length::Number(58.0))
        Space::Padding(Edges::all(SPACE_SM))
        Space::Gap(Length::Number(SPACE_XS))
        Paint::Background(palette.get_background())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_sm()))
        Layout::Overflow(Overflow::Hidden)
    };
    let kpi_label_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(palette.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let kpi_val_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let card_node: NodeId = view! {
        EuvSection {
            title: SETTINGS_ADAPTIVE_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_ADAPTIVE_SUB
            { switch_mode_row }
            grid {
                style: grid_style
                column {
                    style: cell_style
                    text {
                        style: kpi_label_style
                        { SETTINGS_ADAPTIVE_KPI_SWITCH_MODE }
                    }
                    text {
                        style: kpi_val_style
                        { switch_mode_val }
                    }
                }
                column {
                    style: cell_style
                    text {
                        style: kpi_label_style
                        { SETTINGS_ADAPTIVE_KPI_ACTIVE_BACKEND }
                    }
                    text {
                        style: kpi_val_style
                        { active_backend_val }
                    }
                }
                column {
                    style: cell_style
                    text {
                        style: kpi_label_style
                        { SETTINGS_ADAPTIVE_KPI_RECOMMENDED_BACKEND }
                    }
                    text {
                        style: kpi_val_style
                        { rec_backend_val }
                    }
                }
                column {
                    style: cell_style
                    text {
                        style: kpi_label_style
                        { SETTINGS_ADAPTIVE_KPI_CPU_MIRROR }
                    }
                    text {
                        style: kpi_val_style
                        { cpu_mirror_val }
                    }
                }
                column {
                    style: cell_style
                    text {
                        style: kpi_label_style
                        { SETTINGS_ADAPTIVE_KPI_TIMING_SOURCE }
                    }
                    text {
                        style: kpi_val_style
                        { timing_src_val }
                    }
                }
                column {
                    style: cell_style
                    text {
                        style: kpi_label_style
                        { SETTINGS_ADAPTIVE_KPI_UPLOAD_STRATEGY }
                    }
                    text {
                        style: kpi_val_style
                        { upload_strat_val }
                    }
                }
                column {
                    style: cell_style
                    text {
                        style: kpi_label_style
                        { SETTINGS_ADAPTIVE_KPI_HANDOFFS }
                    }
                    text {
                        style: kpi_val_style
                        { handoffs_val }
                    }
                }
                column {
                    style: cell_style
                    text {
                        style: kpi_label_style
                        { SETTINGS_ADAPTIVE_KPI_EQUIVALENCE }
                    }
                    text {
                        style: kpi_val_style
                        { SETTINGS_ADAPTIVE_EQUIVALENCE_VAL }
                    }
                }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(card_node, sync_scope);
        },
        (),
    );
    card_node
}

/// Builds the reactive child nodes inside the Settings App Updates body for one snapshot.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
/// - `&ReleaseUpdateSnapshot` - Current updater snapshot.
///
/// # Returns
///
/// - `NodeId` - Mounted column node describing status, progress, and update actions.
fn build_settings_update_body(
    state: &ShowcaseState,
    tokens: ThemeTokens,
    snap: &ReleaseUpdateSnapshot,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let effective_ver: &str = snap.effective_version().trim_start_matches('v');
    let cur_label: String = format!("v{effective_ver}");
    let target_label: String = ReleaseTarget::current().label();
    let latest_label: String = if snap.get_latest_version().is_empty() {
        SETTINGS_UPD_NOT_CHECKED.to_string()
    } else {
        format!("v{}", snap.get_latest_version().trim_start_matches('v'))
    };
    let full_app_active: bool = snap.get_full_app_wasm_active();
    let active_src_tag: &str = match snap.get_active_source().as_str() {
        GUEST_SOURCE_GITHUB => SETTINGS_UPD_BADGE_GITHUB,
        GUEST_SOURCE_PROXY => SETTINGS_UPD_BADGE_PROXY,
        GUEST_SOURCE_LOCAL => SETTINGS_UPD_BADGE_LOCAL,
        _ => "",
    };
    let wasm_label: String = if full_app_active {
        if active_src_tag.is_empty() {
            format!("v{effective_ver} · {SETTINGS_UPD_FULL_APP_ACTIVE}")
        } else {
            format!("v{effective_ver} · {active_src_tag}")
        }
    } else if snap.get_wasm_version() == 0 {
        SETTINGS_UPD_BUILTIN.to_string()
    } else {
        format!(
            "v{}",
            ReleaseInfo::format_version_code(snap.get_wasm_version())
        )
    };
    let meta_desc: NodeId = EuvDescriptions::new(
        vec![
            EuvDescriptionItem::new(SETTINGS_UPD_CUR_KEY.to_string(), cur_label),
            EuvDescriptionItem::new(SETTINGS_UPD_TARGET_KEY.to_string(), target_label),
            EuvDescriptionItem::new(SETTINGS_UPD_LATEST_KEY.to_string(), latest_label),
            EuvDescriptionItem::new(SETTINGS_UPD_WASM_KEY.to_string(), wasm_label),
        ],
        tokens,
    )
    .columns(2)
    .bordered(true)
    .mount();
    let phase: ReleaseUpdatePhase = snap.get_phase();
    let has_error: bool = !snap.get_error().trim().is_empty();
    let is_lkg_rollback_notice: bool =
        full_app_active && phase == ReleaseUpdatePhase::AppliedWasm && has_error;
    let show_sha256_verified: bool = snap.get_sha256_verified()
        && !has_error
        && matches!(
            phase,
            ReleaseUpdatePhase::ReadyToInstall
                | ReleaseUpdatePhase::Installing
                | ReleaseUpdatePhase::AppliedWasm
        );
    let base_summary: &str = if is_lkg_rollback_notice && !snap.get_detail().trim().is_empty() {
        snap.get_detail().as_str()
    } else if has_error {
        snap.get_error().as_str()
    } else {
        snap.get_detail().as_str()
    };
    let summary_text: String = if show_sha256_verified {
        if base_summary.is_empty() {
            SETTINGS_UPD_SHA256_OK.to_string()
        } else {
            format!("{base_summary} · {SETTINGS_UPD_SHA256_OK}")
        }
    } else {
        base_summary.to_string()
    };
    let mut status_nodes: Vec<NodeId> = Vec::new();
    if full_app_active {
        let active_badge_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let active_badge_label: &str = if is_lkg_rollback_notice {
            UPDATER_BADGE_LKG_FALLBACK
        } else {
            SETTINGS_UPD_FULL_APP_ACTIVE
        };
        let active_badge_tone: EuvTone =
            if is_lkg_rollback_notice || phase == ReleaseUpdatePhase::Failed {
                EuvTone::Warning
            } else {
                EuvTone::Success
            };
        status_nodes.push(view! {
            row {
                style: active_badge_row_style
                EuvBadge {
                    label: active_badge_label.to_string()
                    tone: active_badge_tone
                    tokens: tokens
                }
            }
        });
    }
    if !summary_text.is_empty() {
        let summary_color: Color = if phase == ReleaseUpdatePhase::Failed {
            palette.readable_foreground_with(palette.get_destructive(), palette.get_card())
        } else if is_lkg_rollback_notice {
            palette.readable_foreground_with(palette.get_warning(), palette.get_card())
        } else {
            palette.readable_foreground_with(palette.get_muted_foreground(), palette.get_card())
        };
        let summary_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Color(summary_color)
        };
        let status_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        };
        status_nodes.push(view! {
            row {
                style: status_row_style
                text {
                    style: summary_style
                    { summary_text }
                }
            }
        });
    }
    let mut progress_nodes: Vec<NodeId> = Vec::new();
    if matches!(
        phase,
        ReleaseUpdatePhase::Downloading | ReleaseUpdatePhase::Verifying
    ) {
        let prog_bar: NodeId = view! {
            EuvProgress {
                value: snap.progress_fraction()
                tokens: tokens
            }
        };
        let prog_caption: String = if phase == ReleaseUpdatePhase::Verifying {
            if snap.get_total_bytes() > 0 {
                format!(
                    "{} · {} / {} (100%) · {SETTINGS_UPD_NOTIFY_NOTE}",
                    snap.get_asset_name(),
                    ReleaseInfo::format_bytes(snap.get_total_bytes()),
                    ReleaseInfo::format_bytes(snap.get_total_bytes()),
                )
            } else if snap.get_downloaded_bytes() > 0 {
                format!(
                    "{} · {} · {SETTINGS_UPD_NOTIFY_NOTE}",
                    snap.get_asset_name(),
                    ReleaseInfo::format_bytes(snap.get_downloaded_bytes()),
                )
            } else {
                SETTINGS_UPD_NOTIFY_NOTE.to_string()
            }
        } else if snap.get_total_bytes() > 0 {
            format!(
                "{} · {} / {} ({}%)",
                snap.get_asset_name(),
                ReleaseInfo::format_bytes(snap.get_downloaded_bytes()),
                ReleaseInfo::format_bytes(snap.get_total_bytes()),
                snap.progress_percent().unwrap_or(0),
            )
        } else {
            format!(
                "{} · {}",
                snap.get_asset_name(),
                ReleaseInfo::format_bytes(snap.get_downloaded_bytes()),
            )
        };
        let caption_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(palette.get_muted_foreground())
        };
        progress_nodes.push(prog_bar);
        progress_nodes.push(view! {
            text {
                style: caption_style
                { prog_caption }
            }
        });
    }
    let mut action_buttons: Vec<NodeId> = Vec::new();
    let busy: bool = snap.is_busy();
    let install_ready: bool = matches!(
        phase,
        ReleaseUpdatePhase::ReadyToInstall | ReleaseUpdatePhase::Installing
    ) && !snap.get_local_path().is_empty();
    if !busy {
        let st_check: ShowcaseState = state.clone();
        let on_check = move |_: &Event| {
            st_check.start_release_update_check();
        };
        let check_label: &str = if phase == ReleaseUpdatePhase::Failed && snap.release().is_none() {
            SETTINGS_UPD_BTN_RETRY
        } else if phase == ReleaseUpdatePhase::UpToDate {
            SETTINGS_UPD_PHASE_UP_TO_DATE
        } else {
            SETTINGS_UPD_BTN_CHECK
        };
        let check_btn: NodeId = if install_ready || phase == ReleaseUpdatePhase::UpToDate {
            view! {
                EuvButton {
                    label: check_label.to_string()
                    tokens: tokens
                    outline()
                    on_click: on_check
                }
            }
        } else {
            view! {
                EuvButton {
                    label: check_label.to_string()
                    tokens: tokens
                    on_click: on_check
                }
            }
        };
        action_buttons.push(check_btn);
        let can_download: bool = snap.has_update()
            && !matches!(
                phase,
                ReleaseUpdatePhase::Idle
                    | ReleaseUpdatePhase::UpToDate
                    | ReleaseUpdatePhase::AppliedWasm
            );
        if can_download && snap.get_selection().wasm().is_some() {
            let st_wasm: ShowcaseState = state.clone();
            let on_wasm = move |_: &Event| {
                st_wasm.start_release_download(ReleaseUpdateKind::WasmDynamic);
            };
            action_buttons.push(view! {
                EuvButton {
                    label: SETTINGS_UPD_BTN_WASM.to_string()
                    tokens: tokens
                    secondary()
                    on_click: on_wasm
                }
            });
        }
        if can_download
            && !install_ready
            && let Some(inst) = snap.get_selection().installer()
        {
            let st_inst: ShowcaseState = state.clone();
            let on_inst = move |_: &Event| {
                st_inst.start_release_download(ReleaseUpdateKind::Installer);
            };
            let inst_label: String = format!("{SETTINGS_UPD_BTN_INSTALLER} ({})", inst.get_name());
            action_buttons.push(view! {
                EuvButton {
                    label: inst_label
                    tokens: tokens
                    outline()
                    on_click: on_inst
                }
            });
        }
    } else {
        let busy_label: String = if phase == ReleaseUpdatePhase::Checking {
            SETTINGS_UPD_PHASE_CHECKING.to_string()
        } else if phase == ReleaseUpdatePhase::Verifying {
            SETTINGS_UPD_PHASE_VERIFYING.to_string()
        } else if let Some(pct) = snap.progress_percent() {
            format!("{SETTINGS_UPD_PHASE_DOWNLOADING} {pct}%")
        } else {
            SETTINGS_UPD_PHASE_DOWNLOADING.to_string()
        };
        action_buttons.push(
            EuvButton::new(busy_label, tokens)
                .secondary()
                .disabled(true)
                .mount(),
        );
        let st_cancel: ShowcaseState = state.clone();
        let on_cancel = move |_: &Event| {
            st_cancel.cancel_release_download();
        };
        action_buttons.push(view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_CANCEL.to_string()
                tokens: tokens
                outline()
                on_click: on_cancel
            }
        });
    }
    if install_ready {
        let st_run: ShowcaseState = state.clone();
        let on_run = move |_: &Event| {
            st_run.install_ready_release();
        };
        action_buttons.push(view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_INSTALL_NOW.to_string()
                tokens: tokens
                on_click: on_run
            }
        });
    }
    let has_history_rollback_target: bool =
        snap.get_version_history()
            .iter()
            .any(|entry: &GuestVersionHistoryEntry| {
                !entry.get_active()
                    && !entry.get_sha256().is_empty()
                    && entry.get_sha256() != snap.get_active_sha256()
                    && !snap
                        .get_quarantined_sha256s()
                        .iter()
                        .any(|q: &String| q == entry.get_sha256())
            });
    let is_legacy_synthetic_active: bool =
        snap.get_version_history().is_empty() && snap.get_active_sha256().is_empty();
    let has_rollback_target: bool = snap.get_has_lkg_target() || has_history_rollback_target;
    if full_app_active && (has_rollback_target || is_legacy_synthetic_active) {
        let st_rollback: ShowcaseState = state.clone();
        let on_rollback = move |_: &Event| {
            st_rollback.rollback_release_app_wasm();
        };
        action_buttons.push(view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_ROLLBACK_LKG.to_string()
                tokens: tokens
                secondary()
                on_click: on_rollback
            }
        });
    }
    if snap.get_wasm_version() > 0 || full_app_active {
        let st_restore: ShowcaseState = state.clone();
        let on_restore = move |_: &Event| {
            st_restore.restore_release_wasm();
        };
        action_buttons.push(view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_RESTORE.to_string()
                tokens: tokens
                outline()
                on_click: on_restore
            }
        });
    }
    if let Some(rel) = snap.release()
        && !rel.get_html_url().is_empty()
    {
        let rel_url: String = rel.get_html_url().clone();
        let on_rel = move |_: &Event| {
            let _: bool = SystemCapabilities::open_external_url(&rel_url);
        };
        action_buttons.push(view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_OPEN_RELEASE.to_string()
                tokens: tokens
                outline()
                on_click: on_rel
            }
        });
    }
    let body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let mut actions_row: EuvActionRow = EuvActionRow::new();
    let _: &mut EuvActionRow = actions_row.set_children(action_buttons);
    let actions_node: NodeId = actions_row.mount();
    let mut detail_nodes: Vec<NodeId> = status_nodes;
    detail_nodes.extend(progress_nodes);
    view! {
        column {
            style: body_style
            { meta_desc }
            ..detail_nodes
            { actions_node }
        }
    }
}

/// Builds the unified installed Version History & Manual Rollback list from `snap`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
/// - `&ReleaseUpdateSnapshot` - Current updater snapshot containing unified version history.
///
/// # Returns
///
/// - `NodeId` - Mounted version history list container.
fn build_settings_version_history_section(
    state: &ShowcaseState,
    tokens: ThemeTokens,
    snap: &ReleaseUpdateSnapshot,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let card_fg: Color = palette.surface(SurfaceRole::Card).get_fg();
    let muted_fg: Color =
        palette.readable_foreground_with(palette.get_muted_foreground(), palette.get_card());
    let head_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(card_fg)
    };
    let sub_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(muted_fg)
        Text::Overflow(TextOverflow::Wrap)
    };
    let list_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Layout::Overflow(Overflow::Hidden)
    };
    let row_card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Space::Gap(Length::Number(SPACE_SM))
        Paint::Background(palette.get_background())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let info_col_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(2.0))
    };
    let title_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let ver_text_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.readable_foreground_with(palette.get_foreground(), palette.get_background()))
    };
    let meta_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(palette.readable_foreground_with(palette.get_muted_foreground(), palette.get_background()))
        Text::Overflow(TextOverflow::Wrap)
    };
    let mut rows: Vec<NodeId> = Vec::new();
    for entry in snap.get_version_history().iter() {
        let ver_label: String = format!("v{}", entry.get_version().trim_start_matches('v'));
        let src_label: &str = match entry.get_source().as_str() {
            GUEST_SOURCE_GITHUB => SETTINGS_UPD_BADGE_GITHUB,
            GUEST_SOURCE_PROXY => SETTINGS_UPD_BADGE_PROXY,
            _ => SETTINGS_UPD_BADGE_LOCAL,
        };
        let src_tone: EuvTone = match entry.get_source().as_str() {
            GUEST_SOURCE_GITHUB => EuvTone::Primary,
            GUEST_SOURCE_PROXY => EuvTone::Warning,
            _ => EuvTone::Neutral,
        };
        let short_sha: &str = SafeSync::utf8_prefix(entry.get_sha256(), 8);
        let size_str: String = ReleaseInfo::format_bytes(entry.get_size_bytes());
        let meta_line: String = if entry.get_source_url().is_empty() {
            format!("{short_sha} · {size_str}")
        } else {
            format!("{short_sha} · {size_str} · {}", entry.get_source_url())
        };
        let trailing_ctrl: NodeId = if entry.get_active() {
            view! {
                EuvBadge {
                    label: SETTINGS_UPD_BADGE_ACTIVE.to_string()
                    tone: EuvTone::Success
                    tokens: tokens
                }
            }
        } else {
            let st_switch: ShowcaseState = state.clone();
            let target_sha: String = entry.get_sha256().clone();
            let on_switch = move |_: &Event| {
                st_switch.switch_release_wasm_version(&target_sha);
            };
            view! {
                EuvButton {
                    label: SETTINGS_UPD_BTN_SWITCH.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_switch
                }
            }
        };
        let is_quarantined: bool = snap
            .get_quarantined_sha256s()
            .iter()
            .any(|q: &String| q == entry.get_sha256());
        let mut title_children: Vec<NodeId> = vec![
            view! {
                text {
                    style: ver_text_style
                    { ver_label }
                }
            },
            view! {
                EuvBadge {
                    label: src_label.to_string()
                    tone: src_tone
                    tokens: tokens
                }
            },
        ];
        if is_quarantined {
            title_children.push(view! {
                EuvBadge {
                    label: UPDATER_BADGE_QUARANTINED.to_string()
                    tone: EuvTone::Destructive
                    tokens: tokens
                }
            });
        }
        rows.push(view! {
            row {
                style: row_card_style
                column {
                    style: info_col_style
                    row {
                        style: title_row_style
                        ..title_children
                    }
                    text {
                        style: meta_text_style
                        { meta_line }
                    }
                }
                { trailing_ctrl }
            }
        });
    }
    let builtin_active: bool = !snap.get_full_app_wasm_active() && snap.get_wasm_version() == 0;
    let builtin_ver: String = format!(
        "v{} ({SETTINGS_UPD_BUILTIN})",
        snap.get_current_version().trim_start_matches('v')
    );
    let builtin_trailing: NodeId = if builtin_active {
        view! {
            EuvBadge {
                label: SETTINGS_UPD_BADGE_ACTIVE.to_string()
                tone: EuvTone::Success
                tokens: tokens
            }
        }
    } else {
        let st_restore: ShowcaseState = state.clone();
        let on_restore = move |_: &Event| {
            st_restore.restore_release_wasm();
        };
        view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_RESTORE.to_string()
                tokens: tokens
                outline()
                small()
                on_click: on_restore
            }
        }
    };
    rows.push(view! {
        row {
            style: row_card_style
            column {
                style: info_col_style
                text {
                    style: ver_text_style
                    { builtin_ver }
                }
                text {
                    style: meta_text_style
                    { SETTINGS_UPD_BUILTIN_DESC }
                }
            }
            { builtin_trailing }
        }
    });
    let wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
    };
    view! {
        column {
            style: wrap_style
            text {
                style: head_style
                { SETTINGS_UPD_HISTORY_TITLE }
            }
            text {
                style: sub_style
                { SETTINGS_UPD_HISTORY_SUB }
            }
            column {
                style: list_style
                ..rows
            }
        }
    }
}

/// Builds the Proxy / Hot-Update Server configuration and live status body with concentric inline trailing actions.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
/// - `Signal<String>` - Server URL input signal.
/// - `Signal<String>` - Optional HTTP proxy URL input signal.
/// - `Signal<String>` - Release channel input signal.
/// - `&HotUpdateLiveStatus` - Current live proxy status snapshot.
///
/// # Returns
///
/// - `NodeId` - Mounted proxy update source body.
fn build_settings_proxy_body(
    state: &ShowcaseState,
    tokens: ThemeTokens,
    server_sig: Signal<String>,
    proxy_sig: Signal<String>,
    channel_sig: Signal<String>,
    live_status: &HotUpdateLiveStatus,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let connected: bool = live_status.get_connected();
    let st_toggle: ShowcaseState = state.clone();
    let on_toggle_connect = move |_: &Event| {
        if connected {
            st_toggle.disconnect_hot_update_proxy();
        } else {
            st_toggle.connect_hot_update_proxy(
                &server_sig.get_untracked(),
                &proxy_sig.get_untracked(),
                &channel_sig.get_untracked(),
            );
        }
    };
    let trailing_btn: NodeId = if connected {
        view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_DISCONNECT.to_string()
                tokens: tokens
                secondary()
                small()
                on_click: on_toggle_connect
            }
        }
    } else {
        view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_CONNECT.to_string()
                tokens: tokens
                small()
                on_click: on_toggle_connect
            }
        }
    };
    let server_input: NodeId = EuvInput::new(
        server_sig,
        SETTINGS_UPD_SERVER_PLACEHOLDER.to_string(),
        tokens,
    )
    .trailing(trailing_btn)
    .mount();
    let proxy_input: NodeId = EuvInput::new(
        proxy_sig,
        SETTINGS_UPD_PROXY_PLACEHOLDER.to_string(),
        tokens,
    )
    .mount();
    let status_badge: NodeId = view! {
        EuvBadge {
            label: if connected {
                SETTINGS_UPD_PROXY_CONNECTED.to_string()
            } else {
                SETTINGS_UPD_PROXY_IDLE.to_string()
            }
            tone: if connected {
                EuvTone::Success
            } else {
                EuvTone::Neutral
            }
            tokens: tokens
        }
    };
    let mut actions: Vec<NodeId> = Vec::new();
    if connected {
        let st_pull: ShowcaseState = state.clone();
        let on_pull = move |_: &Event| {
            st_pull.pull_hot_update_proxy();
        };
        actions.push(view! {
            EuvButton {
                label: SETTINGS_UPD_BTN_PULL.to_string()
                tokens: tokens
                secondary()
                small()
                on_click: on_pull
            }
        });
    }
    let route_sig: Signal<String> = state.get_route();
    let on_open_dynamic = move |_: &Event| {
        let _: bool = route_sig.set_if_changed(ROUTE_DYNAMIC.to_string());
    };
    actions.push(view! {
        EuvButton {
            label: SETTINGS_BTN_OPEN_HOT_UPDATE.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_open_dynamic
        }
    });
    let mut action_row: EuvActionRow = EuvActionRow::new();
    let _: &mut EuvActionRow = action_row.set_children(actions);
    let action_node: NodeId = action_row.mount();
    let status_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let err_text: String = live_status.get_last_error().clone();
    let err_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.readable_foreground_with(palette.get_destructive(), palette.get_card()))
        Text::Overflow(TextOverflow::Wrap)
    };
    let mut extra_nodes: Vec<NodeId> = Vec::new();
    if !err_text.is_empty() {
        extra_nodes.push(view! {
            text {
                style: err_style
                { err_text }
            }
        });
    }
    let body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
    };
    view! {
        column {
            style: body_style
            row {
                style: status_row_style
                { status_badge }
            }
            { server_input }
            { proxy_input }
            ..extra_nodes
            { action_node }
        }
    }
}

/// Mounts the unified App Updates & Hot Update settings card supporting both GitHub Releases and Proxy / Server download sources plus historical version rollback.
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
    let config_spec: HotUpdateProxyConfig = UpdateClientConfig::resolve_proxy_env();
    let live_status_sig: Signal<HotUpdateLiveStatus> =
        state.get_dynamic_hub().hot_update_status_signal();
    let init_live: HotUpdateLiveStatus = live_status_sig.get_untracked();
    let init_server: String = if init_live.get_server_url().is_empty() {
        config_spec.get_server_url().clone()
    } else {
        init_live.get_server_url().clone()
    };
    let init_proxy: String = if init_live.get_proxy_url().is_empty() {
        config_spec.proxy_url_str().unwrap_or("").to_string()
    } else {
        init_live.get_proxy_url().clone()
    };
    let init_channel: String = if init_live.get_channel().is_empty() {
        config_spec.get_channel().clone()
    } else {
        init_live.get_channel().clone()
    };
    let source_tab_sig: Signal<usize> = Signal::new(0);
    let server_sig: Signal<String> = Signal::new(init_server);
    let proxy_sig: Signal<String> = Signal::new(init_proxy);
    let channel_sig: Signal<String> = Signal::new(init_channel);
    let source_tabs: Vec<String> = vec![
        SETTINGS_UPD_SRC_GITHUB.to_string(),
        SETTINGS_UPD_SRC_PROXY.to_string(),
    ];
    let source_segmented: NodeId = view! {
        EuvSegmented {
            options: source_tabs
            selected: source_tab_sig
            tokens: tokens
        }
    };
    let mut ctx: Context = Context::current();
    let host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_MD))
    };
    let update_host: NodeId = ctx.view(host_style);
    let snap_sig: Signal<ReleaseUpdateSnapshot> = state.get_release_update_snapshot();
    let st_bind: ShowcaseState = state.clone();
    ctx.bind_children(update_host, move || {
        let selected_tab: usize = source_tab_sig.get();
        let snap: ReleaseUpdateSnapshot = snap_sig.get();
        let live_status: HotUpdateLiveStatus = live_status_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let source_body: NodeId = if selected_tab == 1 {
            build_settings_proxy_body(
                &st_bind,
                live_tok,
                server_sig,
                proxy_sig,
                channel_sig,
                &live_status,
            )
        } else {
            build_settings_update_body(&st_bind, live_tok, &snap)
        };
        let history_section: NodeId =
            build_settings_version_history_section(&st_bind, live_tok, &snap);
        vec![source_body, history_section]
    });
    view! {
        EuvCard {
            title: SETTINGS_HOT_UPDATE_TITLE.to_string()
            tokens: tokens
            subtitle: SETTINGS_HOT_UPDATE_SUB
            { source_segmented }
            { update_host }
        }
    }
}

/// Mounts the unified showcase `/settings` preferences page composed via `EuvPageScaffold`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted settings page container handle.
pub(crate) fn mount_settings_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let action_log: Signal<String> = Signal::new(SETTINGS_ACTION_LOG_READY.to_string());
    let appearance_card: NodeId = mount_settings_appearance_card(state, tokens);
    let chrome_card: NodeId = mount_settings_chrome_card(state, tokens);
    let motion_card: NodeId = mount_settings_motion_card(state, tokens);
    let adaptive_card: NodeId = mount_settings_adaptive_render_card(state, tokens);
    let hot_update_card: NodeId = mount_settings_hot_update_card(state, tokens);
    let runtime_card: NodeId = mount_settings_runtime_card(state, action_log, tokens);
    let top_grid: NodeId = mount_responsive_grid(vec![chrome_card, motion_card], 2);
    let page_node: NodeId = EuvPageScaffold::new(SETTINGS_TITLE.to_string(), tokens)
        .subtitle(SETTINGS_SUBTITLE)
        .child(appearance_card)
        .child(top_grid)
        .child(adaptive_card)
        .child(hot_update_card)
        .child(runtime_card)
        .mount();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let prev_page_theme_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let ctx: Context = Context::current();
    let sc_page: SceneHandle = ctx.get_scene().clone();
    let (page_theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let old_key: ThemeKey = prev_page_theme_key.replace(live_tok.key());
            if old_key == live_tok.key() {
                return;
            }
            sc_page.mutate(move |tree: &mut SceneTree| {
                ThemeTokens::start_surface_transition(tree, page_node);
            });
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(page_node, page_theme_scope);
        },
        (),
    );
    page_node
}
