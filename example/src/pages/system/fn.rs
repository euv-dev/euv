use super::*;

/// Records a simulated OS diagnostic event entry into the shared showcase event log and increments the counter.
///
/// # Arguments
///
/// - `Signal<u32>` - Shared system event counter signal.
/// - `Signal<Vec<String>>` - Shared rolling system event log signal.
/// - `&'static str` - Human-readable simulated event description.
pub(crate) fn push_simulated_system_event(
    sys_count_sig: Signal<u32>,
    sys_log_sig: Signal<Vec<String>>,
    label: &'static str,
) {
    let next_seq: u32 = sys_count_sig.get_untracked().saturating_add(1);
    let _: bool = sys_count_sig.set(next_seq);
    let entry: String = format!("#{next_seq}: {label}");
    let _: bool = {
        if let Some(mut updated_value) = sys_log_sig.try_get_untracked() {
            {
                let items: &mut Vec<String> = &mut updated_value;
                items.insert(0, entry);
                if items.len() > SYSTEM_LOG_MAX {
                    items.truncate(SYSTEM_LOG_MAX);
                }
            }
            sys_log_sig.set(updated_value)
        } else {
            false
        }
    };
}

/// Mounts the Normalized OS System Event Monitor card with simulated diagnostic triggers.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `(NodeId, Scope)` - Mounted monitor card node and scoped appear/disappear listener owner.
pub(crate) fn mount_system_event_card(
    state: &ShowcaseState,
    tokens: ThemeTokens,
) -> (NodeId, Scope) {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let ctx: Context = current_context();
    let app_state_sig: Signal<AppState> = use_app_state();
    let sys_theme_sig: Signal<ThemeMode> = use_system_theme();
    let net_status_sig: Signal<NetworkStatus> = use_network_status();
    let kb_height_sig: Signal<f32> = use_keyboard_height();
    let safe_area_sig: Signal<SafeAreaInsets> = use_safe_area();
    let low_power_sig: Signal<bool> = ctx.get_low_power_mode();
    let sys_log_sig: Signal<Vec<String>> = state.get_system_event_log();
    let sys_count_sig: Signal<u32> = state.get_system_event_count();
    let bg_frozen_sig: Signal<bool> = state.get_bg_frozen();
    let bg_freeze_cnt: Signal<u32> = state.get_bg_freeze_count();
    let bg_restore_cnt: Signal<u32> = state.get_bg_restore_count();
    let page_appear_count: Signal<u32> = Signal::new(0);
    let page_disappear_count: Signal<u32> = Signal::new(0);
    let (hook_scope, _): (Scope, SystemEventSubscription) = Scope::run(|_: Scope| {
        let _: SystemEventSubscription = on_appear(move || {
            let _: bool = {
                if let Some(mut updated_value) = page_appear_count.try_get_untracked() {
                    {
                        let item_count: &mut u32 = &mut updated_value;
                        *item_count = item_count.saturating_add(1);
                    }
                    page_appear_count.set(updated_value)
                } else {
                    false
                }
            };
        });
        on_disappear(move || {
            let _: bool = {
                if let Some(mut updated_value) = page_disappear_count.try_get_untracked() {
                    {
                        let node_entry: &mut u32 = &mut updated_value;
                        *node_entry = node_entry.saturating_add(1);
                    }
                    page_disappear_count.set(updated_value)
                } else {
                    false
                }
            };
        })
    });
    let sys_primary_line = move || -> String {
        format!(
            "AppState: {:?} | OS Theme: {:?} | Network: {:?} | LowPower: {}",
            app_state_sig.get(),
            sys_theme_sig.get(),
            net_status_sig.get(),
            low_power_sig.get()
        )
    };
    let sys_freeze_line = move || -> String {
        let mode: &str = if bg_frozen_sig.get() {
            BG_FREEZE_STATUS_FROZEN
        } else {
            BG_FREEZE_STATUS_ACTIVE
        };
        format!(
            "Background Freeze: {mode} | Freezes: {} | Restores: {}",
            bg_freeze_cnt.get(),
            bg_restore_cnt.get()
        )
    };
    let sys_secondary_line = move || -> String {
        let sa: SafeAreaInsets = safe_area_sig.get();
        format!(
            "Keyboard: {:.0}px | SafeArea: T{:.0} R{:.0} B{:.0} L{:.0} | Appear: {} / Disappear: {} | Total Events: {}",
            kb_height_sig.get(),
            sa.get_top(),
            sa.get_right(),
            sa.get_bottom(),
            sa.get_left(),
            page_appear_count.get(),
            page_disappear_count.get(),
            sys_count_sig.get()
        )
    };
    let on_sim_lifecycle = move |_: &UiEvent| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_LIFECYCLE_ENTRY);
    };
    let on_sim_battery = move |_: &UiEvent| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_BATTERY_ENTRY);
    };
    let on_sim_thermal = move |_: &UiEvent| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_THERMAL_ENTRY);
    };
    let on_sim_memory = move |_: &UiEvent| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_MEMORY_ENTRY);
    };
    let on_sim_network = move |_: &UiEvent| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_NETWORK_ENTRY);
    };
    let on_clear_log = move |_: &UiEvent| {
        let _: bool = sys_log_sig.set_if_changed(Vec::new());
    };
    let build_sys_log_rows = move || -> Vec<NodeId> {
        let live: ThemeTokens = live_tokens_untracked(tokens);
        let live_p: ThemePalette = live.get_palette();
        let entries: Vec<String> = sys_log_sig.get();
        if entries.is_empty() {
            return vec![{
                let text_twelfth_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FontSize(12.0)
                    FontFamily::Monospace
                    TextColor(live_p.get_muted_foreground())
                };
                view! {
                    text {
                        style: text_twelfth_style
                        { SYSTEM_LOG_EMPTY }
                    }
                }
            }];
        }
        entries
            .into_iter()
            .map(|entry: String| {
                let text_eleventh_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FontSize(12.0)
                    FontFamily::Monospace
                    TextColor(live_p.get_foreground())
                };
                view! {
                    text {
                        style: text_eleventh_style
                        { entry }
                    }
                }
            })
            .collect()
    };
    let euv_card_style: Style = style! {
        TextSelectMode::SelectAndCopy
    };
    let column_fifth_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let text_eighth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(13.5)
        FontWeight::SemiBold
        TextColor(palette.get_primary())
    };
    let text_ninth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.5)
        FontWeight::Medium
        TextColor(palette.get_card_foreground())
    };
    let text_tenth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        FontFamily::Monospace
        TextColor(palette.get_foreground())
    };
    let column_sixth_style: Style = style! {
        Width(Length::Percent(100.0))
        Padding(Edges::all(SPACE_SM))
        Gap(SPACE_XS)
        Background(palette.get_muted())
        Border::new(geometry.get_border_width(), palette.get_border())
        Radius(geometry.get_radius_md())
        Overflow::Hidden
    };
    let card: NodeId = view! {
        EuvCard {
            title: SYS_EVENTS_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: SYS_EVENTS_CARD_SUB
            style: euv_card_style
            column {
                style: column_fifth_style
                text {
                    style: text_eighth_style
                    { sys_primary_line }
                }
                text {
                    style: text_ninth_style
                    { sys_freeze_line }
                }
                text {
                    style: text_tenth_style
                    { sys_secondary_line }
                }
                EuvActionRow {
                    EuvButton {
                        label: SYSTEM_BTN_SIM_LIFECYCLE.to_string()
                        tokens: tokens
                        small()
                        on_click: on_sim_lifecycle
                    }
                    EuvButton {
                        label: SYSTEM_BTN_SIM_BATTERY.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_sim_battery
                    }
                    EuvButton {
                        label: SYSTEM_BTN_SIM_THERMAL.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_sim_thermal
                    }
                    EuvButton {
                        label: SYSTEM_BTN_SIM_MEMORY.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_sim_memory
                    }
                    EuvButton {
                        label: SYSTEM_BTN_SIM_NETWORK.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_sim_network
                    }
                    EuvButton {
                        label: SYSTEM_BTN_CLEAR_LOG.to_string()
                        tokens: tokens
                        ghost()
                        small()
                        on_click: on_clear_log
                    }
                }
                column {
                    style: column_sixth_style
                    bind_children: build_sys_log_rows
                }
            }
        }
    };
    (card, hook_scope)
}

/// Mounts the `PageRetention::Freeze` Lifecycle Monitor card displaying router counters and cached route entries.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Freeze lifecycle monitor card node.
pub(crate) fn mount_system_freeze_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let frozen_sig: Signal<usize> = state.get_router().get_frozen_count();
    let mounts_sig: Signal<u32> = state.get_lifecycle_mounts();
    let freezes_sig: Signal<u32> = state.get_lifecycle_freezes();
    let resumes_sig: Signal<u32> = state.get_lifecycle_resumes();
    let destroys_sig: Signal<u32> = state.get_lifecycle_destroys();
    let last_ev_sig: Signal<String> = state.get_lifecycle_last_event();
    let entries_sig: Signal<Vec<EuvRouteLifecycleEntry>> =
        state.get_router().get_lifecycle_entries();
    let counts_line = move || -> String {
        format!(
            "Frozen Pages: {} | Mounts: {} | Freezes: {} | Resumes: {} | Destroys: {}",
            frozen_sig.get(),
            mounts_sig.get(),
            freezes_sig.get(),
            resumes_sig.get(),
            destroys_sig.get()
        )
    };
    let last_hook_line = move || -> String { format!("Last Hook: {}", last_ev_sig.get()) };
    let build_cached_entries = move || -> Vec<NodeId> {
        let live: ThemeTokens = live_tokens_untracked(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let entries: Vec<EuvRouteLifecycleEntry> = entries_sig.get();
        if entries.is_empty() {
            return vec![{
                let text_seventh_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FontSize(12.0)
                    FontFamily::Monospace
                    TextColor(live_p.get_muted_foreground())
                };
                view! {
                    text {
                        style: text_seventh_style
                        { SYSTEM_CACHED_EMPTY }
                    }
                }
            }];
        }
        entries
            .into_iter()
            .map(|entry: EuvRouteLifecycleEntry| {
                let path_txt: String = entry.get_path().clone();
                let phase_txt: String = format!("{:?}", entry.get_phase());
                let tone: EuvTone = if phase_txt == SYSTEM_PHASE_ACTIVE {
                    EuvTone::Success
                } else {
                    EuvTone::Primary
                };
                let row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                    AlignItems::Center
                    JustifyContent::SpaceBetween
                    Gap(SPACE_SM)
                    Background(live_p.get_card())
                    Border::new(live_g.get_border_width(), live_p.get_border())
                    Radius(live_g.get_radius_sm())
                    Overflow::Hidden
                };
                let text_sixth_style: Style = style! {
                    FlexGrow(1.0)
                    FlexShrink(1.0)
                    MinWidth(Length::Px(0.0))
                    FontSize(12.0)
                    FontFamily::Monospace
                    TextColor(live_p.get_card_foreground())
                };
                view! {
                    row {
                        style: row_style
                        text {
                            style: text_sixth_style
                            { path_txt }
                        }
                        EuvBadge {
                            label: phase_txt
                            tone: tone
                            tokens: live
                        }
                    }
                }
            })
            .collect()
    };
    let column_tertiary_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let text_quaternary_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(13.5)
        FontWeight::SemiBold
        TextColor(palette.get_primary())
    };
    let text_fifth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        FontFamily::Monospace
        TextColor(palette.get_muted_foreground())
    };
    let column_quaternary_style: Style = style! {
        Width(Length::Percent(100.0))
        Padding(Edges::all(SPACE_SM))
        Gap(SPACE_XS)
        Background(palette.get_muted())
        Border::new(geometry.get_border_width(), palette.get_border())
        Radius(geometry.get_radius_md())
        Overflow::Hidden
    };
    view! {
        EuvCard {
            title: SYSTEM_FREEZE_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: SYSTEM_FREEZE_CARD_SUB
            column {
                style: column_tertiary_style
                text {
                    style: text_quaternary_style
                    { counts_line }
                }
                text {
                    style: text_fifth_style
                    { last_hook_line }
                }
                column {
                    style: column_quaternary_style
                    bind_children: build_cached_entries
                }
            }
        }
    }
}

/// Mounts the Interactive Keyboard & Pointer Telemetry Pad using page-local signals.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted input diagnostics card node.
pub(crate) fn mount_system_input_card(tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let pointer_down: Signal<bool> = Signal::new(false);
    let pointer_state: Signal<String> = Signal::new(SYSTEM_PAD_IDLE.to_string());
    let pointer_pos: Signal<String> = Signal::new(SYSTEM_COORDS_ORIGIN.to_string());
    let pointer_count: Signal<u32> = Signal::new(0);
    let key_draft: Signal<String> = Signal::new(String::new());
    let last_key: Signal<String> = Signal::new(SYSTEM_KEY_NONE.to_string());
    let key_count: Signal<u32> = Signal::new(0);
    let input_log: Signal<Vec<String>> = Signal::new(Vec::new());
    let push_input_log = move |line: String| {
        let _: bool = {
            if let Some(mut updated_value) = input_log.try_get_untracked() {
                {
                    let entries: &mut Vec<String> = &mut updated_value;
                    entries.insert(0, line);
                    if entries.len() > SYSTEM_INPUT_LOG_MAX {
                        entries.truncate(SYSTEM_INPUT_LOG_MAX);
                    }
                }
                input_log.set(updated_value)
            } else {
                false
            }
        };
    };
    let summary_line = move || -> String {
        format!(
            "Pointer: {} ({}) | Pointer Events: {} | Last Key: {} | Key Events: {}",
            pointer_state.get(),
            pointer_pos.get(),
            pointer_count.get(),
            last_key.get(),
            key_count.get()
        )
    };
    let pad_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = live.get_palette();
        let lg: ThemeGeometry = live.get_geometry();
        let pressed: bool = pointer_down.get();
        let bg: Color = if pressed {
            lp.get_primary()
        } else {
            lp.get_muted()
        };
        let border_col: Color = if pressed {
            lp.get_primary()
        } else {
            lp.get_border()
        };
        style! {
            FlexDirection::Column
            Width(Length::Percent(100.0))
            Height(Length::Px(112.0))
            Padding(Edges::all(SPACE_MD))
            JustifyContent::Center
            Gap(SPACE_XS)
            Background(bg)
            Border::new(lg.get_border_width().max(1.0), border_col)
            Radius(lg.get_radius_md())
            CursorIcon::Pointer
            Overflow::Hidden
        }
    };
    let pad_text_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = live.get_palette();
        let fg: Color = if pointer_down.get() {
            lp.get_primary_foreground()
        } else {
            lp.get_foreground()
        };
        style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            FontWeight::SemiBold
            TextColor(fg)
        }
    };
    let pad_coords_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = live.get_palette();
        let fg: Color = if pointer_down.get() {
            lp.get_primary_foreground()
        } else {
            lp.get_muted_foreground()
        };
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontFamily::Monospace
            TextColor(fg)
        }
    };
    let pad_coords_text = move || -> String {
        format!(
            "State: {} | Coords: ({}) | Input Len: {}",
            pointer_state.get(),
            pointer_pos.get(),
            key_draft.get().len()
        )
    };
    let on_pad_down = move |ui_event: &UiEvent| {
        let _: bool = pointer_down.set_if_changed(true);
        let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_PRESSED.to_string());
        let _: bool = {
            if let Some(mut updated_value) = pointer_count.try_get_untracked() {
                {
                    let item_count: &mut u32 = &mut updated_value;
                    *item_count = item_count.saturating_add(1);
                }
                pointer_count.set(updated_value)
            } else {
                false
            }
        };
        if let UiEventKind::PointerDown(sample_point) = ui_event.get_kind() {
            let coords: String =
                format!("{:.0}, {:.0}", sample_point.get_x(), sample_point.get_y());
            let _: bool = pointer_pos.set_if_changed(coords.clone());
            push_input_log(format!("PointerDown @ ({coords})"));
        }
    };
    let on_pad_move = move |interaction_event: &UiEvent| {
        if let UiEventKind::PointerMove(target_point) = interaction_event.get_kind() {
            let coords: String =
                format!("{:.0}, {:.0}", target_point.get_x(), target_point.get_y());
            let _: bool = pointer_pos.set_if_changed(coords);
            if !pointer_down.get_untracked() {
                let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_HOVERED.to_string());
            }
        }
    };
    let on_pad_up = move |event_payload: &UiEvent| {
        let _: bool = pointer_down.set_if_changed(false);
        let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_IDLE.to_string());
        if let UiEventKind::PointerUp(vertex_point) = event_payload.get_kind() {
            let coords: String =
                format!("{:.0}, {:.0}", vertex_point.get_x(), vertex_point.get_y());
            let _: bool = pointer_pos.set_if_changed(coords.clone());
            push_input_log(format!("PointerUp @ ({coords})"));
        }
    };
    let on_pad_key = move |dispatched_event: &UiEvent| {
        if let UiEventKind::KeyDown(code, mods) = dispatched_event.get_kind() {
            let desc: String = format!("{code:?} (mods={mods:?})");
            let _: bool = last_key.set_if_changed(desc.clone());
            let _: bool = {
                if let Some(mut updated_value) = key_count.try_get_untracked() {
                    {
                        let node_entry: &mut u32 = &mut updated_value;
                        *node_entry = node_entry.saturating_add(1);
                    }
                    key_count.set(updated_value)
                } else {
                    false
                }
            };
            push_input_log(format!("KeyDown: {desc}"));
        }
    };
    let on_reset_pad = move |_: &UiEvent| {
        let _: bool = pointer_down.set_if_changed(false);
        let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_IDLE.to_string());
        let _: bool = pointer_pos.set_if_changed(SYSTEM_COORDS_ORIGIN.to_string());
        let _: bool = pointer_count.set_if_changed(0);
        let _: bool = key_draft.set_if_changed(String::new());
        let _: bool = last_key.set_if_changed(SYSTEM_KEY_NONE.to_string());
        let _: bool = key_count.set_if_changed(0);
        let _: bool = input_log.set_if_changed(Vec::new());
    };
    let build_input_log = move || -> Vec<NodeId> {
        let live: ThemeTokens = live_tokens_untracked(tokens);
        let live_p: ThemePalette = live.get_palette();
        let entries: Vec<String> = input_log.get();
        if entries.is_empty() {
            return vec![{
                let text_tertiary_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FontSize(12.0)
                    FontFamily::Monospace
                    TextColor(live_p.get_muted_foreground())
                };
                view! {
                    text {
                        style: text_tertiary_style
                        { SYSTEM_INPUT_LOG_EMPTY }
                    }
                }
            }];
        }
        entries
            .into_iter()
            .map(|line: String| {
                let text_secondary_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FontSize(12.0)
                    FontFamily::Monospace
                    TextColor(live_p.get_foreground())
                };
                view! {
                    text {
                        style: text_secondary_style
                        { line }
                    }
                }
            })
            .collect()
    };
    let column_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let text_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.5)
        FontWeight::SemiBold
        TextColor(palette.get_primary())
    };
    let column_secondary_style: Style = style! {
        Width(Length::Percent(100.0))
        Padding(Edges::all(SPACE_SM))
        Gap(SPACE_XS)
        Background(palette.get_muted())
        Border::new(geometry.get_border_width(), palette.get_border())
        Radius(geometry.get_radius_md())
        Overflow::Hidden
    };
    view! {
        EuvCard {
            title: SYSTEM_INPUT_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: SYSTEM_INPUT_CARD_SUB
            column {
                style: column_style
                text {
                    style: text_style
                    { summary_line }
                }
                view {
                    bind_style: pad_style
                    on_pointer_down: on_pad_down
                    on_pointer_move: on_pad_move
                    on_pointer_up: on_pad_up
                    on_key: on_pad_key
                    text {
                        bind_style: pad_text_style
                        { SYSTEM_PAD_HINT }
                    }
                    text {
                        bind_style: pad_coords_style
                        { pad_coords_text }
                    }
                }
                EuvInput {
                    value: key_draft
                    placeholder: SYSTEM_KEY_PLACEHOLDER.to_string()
                    tokens: tokens
                }
                EuvActionRow {
                    EuvButton {
                        label: SYSTEM_BTN_RESET_PAD.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_reset_pad
                    }
                }
                column {
                    style: column_secondary_style
                    bind_children: build_input_log
                }
            }
        }
    }
}

/// Mounts the dedicated System Events, Lifecycle & Input Diagnostics page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted system diagnostics page node.
pub fn mount_system_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let ctx: Context = current_context();
    let (event_card, hook_scope): (NodeId, Scope) = mount_system_event_card(state, tokens);
    let freeze_card: NodeId = mount_system_freeze_card(state, tokens);
    let input_card: NodeId = mount_system_input_card(tokens);
    let top_grid: NodeId = mount_responsive_grid(vec![event_card, freeze_card], 2);
    let page: NodeId = view! {
        EuvPage {
            title: SYSTEM_TITLE.to_string()
            subtitle: SYSTEM_SUBTITLE.to_string()
            tokens: tokens
            { top_grid }
            { input_card }
        }
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(event_card, hook_scope);
        },
        (),
    );
    page
}
