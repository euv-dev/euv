use super::*;

/// Mounts a fixed-slot rolling monospace log box that mutates pre-mounted text rows in place with zero child teardown or layout thrash.
///
/// # Arguments
///
/// - `Signal<Vec<String>>` - Reactive rolling log entries signal.
/// - `&'static str` - Placeholder message displayed in slot 0 when the log is empty.
/// - `usize` - Fixed pre-mounted row slot capacity.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted log container node with an attached in-place reactive update scope.
pub(crate) fn mount_stable_log_box(
    log_sig: Signal<Vec<String>>,
    empty_label: &'static str,
    max_slots: usize,
    tokens: ThemeTokens,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let scene_handle: SceneHandle = ctx.get_scene().clone();
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let slot_cap: usize = max_slots.max(1);
    let mut slot_ids: Vec<NodeId> = Vec::with_capacity(slot_cap);
    for idx in 0..slot_cap {
        let initial_color: Color = if idx == 0 {
            palette.get_muted_foreground()
        } else {
            palette.get_foreground()
        };
        let initial_display: Display = if idx == 0 {
            Display::Flex
        } else {
            Display::None
        };
        let slot_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(SYSTEM_LOG_ROW_HEIGHT))
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(initial_color)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Layout::Display(initial_display)
        };
        let slot_node: NodeId = view! {
            text {
                style: slot_style
                { "" }
            }
        };
        slot_ids.push(slot_node);
    }
    let container_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_SM))
        Space::Gap(Length::Number(SPACE_XS))
        Paint::Background(palette.get_muted())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let box_node: NodeId = view! {
        column {
            style: container_style
        }
    };
    ctx.append_many(box_node, slot_ids.as_slice());
    let prev_visible: Rc<Cell<usize>> = Rc::new(Cell::new(1));
    let was_empty: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let update_scene: SceneHandle = scene_handle.clone();
    let (log_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let entries: Vec<String> = log_sig.get();
            let is_empty: bool = entries.is_empty();
            let next_visible: usize = if is_empty {
                1
            } else {
                entries.len().min(slot_cap)
            };
            let prev_vis_count: usize = prev_visible.get();
            let visibility_changed: bool = prev_vis_count != next_visible;
            if visibility_changed {
                prev_visible.set(next_visible);
            }
            let empty_flipped: bool = was_empty.replace(is_empty) != is_empty;
            let slot0_color: Option<Color> = if empty_flipped {
                let live_p: ThemePalette =
                    UiThemeState::live_tokens_untracked(tokens).get_palette();
                Some(if is_empty {
                    live_p.get_muted_foreground()
                } else {
                    live_p.get_foreground()
                })
            } else {
                None
            };
            update_scene.with_write(
                |tree: &mut SceneTree| {
                    if is_empty {
                        if let Some(&first_slot) = slot_ids.first() {
                            tree.set_text_str(first_slot, empty_label);
                        }
                    } else {
                        for (idx, entry) in entries.iter().take(slot_cap).enumerate() {
                            if let Some(&slot_id) = slot_ids.get(idx) {
                                tree.set_text_str(slot_id, entry.as_str());
                            }
                        }
                    }
                    if let Some(color) = slot0_color
                        && let Some(&first_slot) = slot_ids.first()
                    {
                        let _: bool = tree.mutate_style(first_slot, |st: &mut Style| {
                            st.get_mut_text().set_color(color);
                        });
                    }
                    if visibility_changed {
                        for (idx, &slot_id) in slot_ids.iter().enumerate() {
                            let next_disp: Display = if idx < next_visible {
                                Display::Flex
                            } else {
                                Display::None
                            };
                            let _: bool = tree.mutate_style(slot_id, |st: &mut Style| {
                                st.get_mut_layout().set_display(next_disp);
                            });
                            if idx >= next_visible {
                                tree.set_text_str(slot_id, "");
                            }
                        }
                    }
                },
                (),
            );
        })
    });
    scene_handle.with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(box_node, log_scope);
        },
        (),
    );
    box_node
}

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
    let ctx: Context = Context::current();
    let app_state_sig: Signal<AppState> = SystemEventSubscription::use_app_state();
    let sys_theme_sig: Signal<ThemeMode> = SystemEventSubscription::use_system_theme();
    let net_status_sig: Signal<NetworkStatus> = SystemEventSubscription::use_network_status();
    let kb_height_sig: Signal<f32> = SystemEventSubscription::use_keyboard_height();
    let safe_area_sig: Signal<SafeAreaInsets> = SystemEventSubscription::use_safe_area();
    let low_power_sig: Signal<bool> = ctx.get_low_power_mode();
    let sys_log_sig: Signal<Vec<String>> = state.get_system_event_log();
    let sys_count_sig: Signal<u32> = state.get_system_event_count();
    let bg_frozen_sig: Signal<bool> = state.get_bg_frozen();
    let bg_freeze_cnt: Signal<u32> = state.get_bg_freeze_count();
    let bg_restore_cnt: Signal<u32> = state.get_bg_restore_count();
    let page_appear_count: Signal<u32> = Signal::new(0);
    let page_disappear_count: Signal<u32> = Signal::new(0);
    let (hook_scope, _): (Scope, SystemEventSubscription) = Scope::run(|_: Scope| {
        let _: SystemEventSubscription = SystemEventSubscription::on_appear(move || {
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
        SystemEventSubscription::on_disappear(move || {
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
    let on_sim_lifecycle = move |_: &Event| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_LIFECYCLE_ENTRY);
    };
    let on_sim_battery = move |_: &Event| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_BATTERY_ENTRY);
    };
    let on_sim_thermal = move |_: &Event| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_THERMAL_ENTRY);
    };
    let on_sim_memory = move |_: &Event| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_MEMORY_ENTRY);
    };
    let on_sim_network = move |_: &Event| {
        push_simulated_system_event(sys_count_sig, sys_log_sig, SYSTEM_SIM_NETWORK_ENTRY);
    };
    let on_clear_log = move |_: &Event| {
        let _: bool = sys_log_sig.set_if_changed(Vec::new());
    };
    let sys_log_box: NodeId =
        mount_stable_log_box(sys_log_sig, SYSTEM_LOG_EMPTY, SYSTEM_LOG_MAX, tokens);
    let euv_card_style: Style = Style::default();
    let column_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let text_eighth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_primary())
    };
    let text_ninth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(palette.get_card_foreground())
    };
    let text_tenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_foreground())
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
                { sys_log_box }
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
    let mut ctx: Context = Context::current();
    let scene_handle: SceneHandle = ctx.get_scene().clone();
    let empty_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(SYSTEM_LOG_ROW_HEIGHT))
        Text::Size(Length::Number(12.0))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Layout::Display(Display::Flex)
    };
    let empty_text_id: NodeId = view! {
        text {
            style: empty_text_style
            { SYSTEM_CACHED_EMPTY }
        }
    };
    let primary_badge_colors: SurfaceColors = palette.surface(SurfaceRole::Primary);
    let mut row_slots: Vec<(NodeId, NodeId, NodeId, NodeId)> =
        Vec::with_capacity(SYSTEM_FREEZE_SLOT_MAX);
    let mut slot_nodes: Vec<NodeId> = Vec::with_capacity(SYSTEM_FREEZE_SLOT_MAX + 1);
    slot_nodes.push(empty_text_id);
    for _ in 0..SYSTEM_FREEZE_SLOT_MAX {
        let mut path_text_id: NodeId = NodeId::default();
        let mut badge_box_id: NodeId = NodeId::default();
        let mut badge_text_id: NodeId = NodeId::default();
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_sm()))
            Layout::Overflow(Overflow::Hidden)
            Layout::Display(Display::None)
        };
        let path_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(SYSTEM_LOG_ROW_HEIGHT))
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(palette.get_card_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let badge_box_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Space::Padding(Edges::symmetric(2.0, SPACE_SM))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Background(primary_badge_colors.get_bg())
            Paint::Radius(Length::Number(geometry.get_radius_sm()))
            Layout::Overflow(Overflow::Hidden)
        };
        let badge_text_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(primary_badge_colors.get_fg())
            Text::Overflow(TextOverflow::Clip)
        };
        let row_id: NodeId = view! {
            row {
                style: row_style
                text {
                    node_ref: path_text_id
                    style: path_style
                    { "" }
                }
                row {
                    node_ref: badge_box_id
                    style: badge_box_style
                    text {
                        node_ref: badge_text_id
                        style: badge_text_style
                        { "" }
                    }
                }
            }
        };
        row_slots.push((row_id, path_text_id, badge_box_id, badge_text_id));
        slot_nodes.push(row_id);
    }
    let column_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_SM))
        Space::Gap(Length::Number(SPACE_XS))
        Paint::Background(palette.get_muted())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let list_col: NodeId = view! {
        column {
            style: column_quaternary_style
        }
    };
    ctx.append_many(list_col, slot_nodes.as_slice());
    let prev_count: Rc<Cell<usize>> = Rc::new(Cell::new(usize::MAX));
    let mut initial_flags: Vec<Cell<bool>> = Vec::with_capacity(SYSTEM_FREEZE_SLOT_MAX);
    for _ in 0..SYSTEM_FREEZE_SLOT_MAX {
        initial_flags.push(Cell::new(false));
    }
    let prev_active_flags: Rc<Vec<Cell<bool>>> = Rc::new(initial_flags);
    let update_scene: SceneHandle = scene_handle.clone();
    let (freeze_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let entries: Vec<EuvRouteLifecycleEntry> = entries_sig.get();
            let visible_count: usize = entries.len().min(SYSTEM_FREEZE_SLOT_MAX);
            let count_changed: bool = prev_count.replace(visible_count) != visible_count;
            let live_palette: ThemePalette =
                UiThemeState::live_tokens_untracked(tokens).get_palette();
            let success_surface: SurfaceColors = live_palette.surface(SurfaceRole::Success);
            let primary_surface: SurfaceColors = live_palette.surface(SurfaceRole::Primary);
            update_scene.with_write(
                |tree: &mut SceneTree| {
                    if count_changed {
                        let empty_disp: Display = if visible_count == 0 {
                            Display::Flex
                        } else {
                            Display::None
                        };
                        let _: bool = tree.mutate_style(empty_text_id, |st: &mut Style| {
                            st.get_mut_layout().set_display(empty_disp);
                        });
                    }
                    for (idx, &(row_id, path_id, badge_box_id, badge_text_id)) in
                        row_slots.iter().enumerate()
                    {
                        if let Some(entry) = entries.get(idx) {
                            let phase_txt: String = format!("{:?}", entry.get_phase());
                            let is_active: bool = phase_txt == SYSTEM_PHASE_ACTIVE;
                            tree.set_text_str(path_id, entry.get_path().as_str());
                            tree.set_text_str(badge_text_id, phase_txt.as_str());
                            let was_active: bool = prev_active_flags
                                .get(idx)
                                .map(|flag: &Cell<bool>| flag.replace(is_active))
                                .unwrap_or(false);
                            if count_changed || was_active != is_active {
                                let surface: SurfaceColors = if is_active {
                                    success_surface
                                } else {
                                    primary_surface
                                };
                                let _: bool = tree.mutate_style(badge_box_id, |st: &mut Style| {
                                    st.get_mut_paint().set_background(Some(surface.get_bg()));
                                });
                                let _: bool = tree.mutate_style(badge_text_id, |st: &mut Style| {
                                    st.get_mut_text().set_color(surface.get_fg());
                                });
                            }
                            if count_changed {
                                let _: bool = tree.mutate_style(row_id, |st: &mut Style| {
                                    st.get_mut_layout().set_display(Display::Flex);
                                });
                            }
                        } else if count_changed {
                            let _: bool = tree.mutate_style(row_id, |st: &mut Style| {
                                st.get_mut_layout().set_display(Display::None);
                            });
                            tree.set_text_str(path_id, "");
                            tree.set_text_str(badge_text_id, "");
                        }
                    }
                },
                (),
            );
        })
    });
    scene_handle.with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(list_col, freeze_scope);
        },
        (),
    );
    let column_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let text_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_primary())
    };
    let text_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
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
                { list_col }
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
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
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
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(112.0))
            Space::Padding(Edges::all(SPACE_MD))
            Flex::JustifyContent(JustifyContent::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(bg)
            Paint::Border(Border::new(lg.get_border_width().max(1.0), border_col))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Interact::Cursor(CursorIcon::Pointer)
            Layout::Overflow(Overflow::Hidden)
        }
    };
    let pad_text_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live.get_palette();
        let fg: Color = if pointer_down.get() {
            lp.get_primary_foreground()
        } else {
            lp.get_foreground()
        };
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(fg)
        }
    };
    let pad_coords_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live.get_palette();
        let fg: Color = if pointer_down.get() {
            lp.get_primary_foreground()
        } else {
            lp.get_muted_foreground()
        };
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(fg)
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
    let on_pad_down = move |ui_event: &Event| {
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
        if let EventKind::PointerDown(sample_point) = ui_event.get_kind() {
            let coords: String =
                format!("{:.0}, {:.0}", sample_point.get_x(), sample_point.get_y());
            let _: bool = pointer_pos.set_if_changed(coords.clone());
            push_input_log(format!("PointerDown @ ({coords})"));
        }
    };
    let on_pad_move = move |interaction_event: &Event| {
        if let EventKind::PointerMove(target_point) = interaction_event.get_kind() {
            let coords: String =
                format!("{:.0}, {:.0}", target_point.get_x(), target_point.get_y());
            let _: bool = pointer_pos.set_if_changed(coords);
            if !pointer_down.get_untracked() {
                let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_HOVERED.to_string());
            }
        }
    };
    let on_pad_up = move |event_payload: &Event| {
        let _: bool = pointer_down.set_if_changed(false);
        let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_IDLE.to_string());
        if let EventKind::PointerUp(vertex_point) = event_payload.get_kind() {
            let coords: String =
                format!("{:.0}, {:.0}", vertex_point.get_x(), vertex_point.get_y());
            let _: bool = pointer_pos.set_if_changed(coords.clone());
            push_input_log(format!("PointerUp @ ({coords})"));
        }
    };
    let on_pad_leave = move |_: &Event| {
        let _: bool = pointer_down.set_if_changed(false);
        let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_IDLE.to_string());
    };
    let on_pad_cancel = move |_: &Event| {
        let _: bool = pointer_down.set_if_changed(false);
        let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_IDLE.to_string());
    };
    let on_pad_key = move |dispatched_event: &Event| {
        if let EventKind::KeyDown(code, mods) = dispatched_event.get_kind() {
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
    let on_reset_pad = move |_: &Event| {
        let _: bool = pointer_down.set_if_changed(false);
        let _: bool = pointer_state.set_if_changed(SYSTEM_PAD_IDLE.to_string());
        let _: bool = pointer_pos.set_if_changed(SYSTEM_COORDS_ORIGIN.to_string());
        let _: bool = pointer_count.set_if_changed(0);
        let _: bool = key_draft.set_if_changed(String::new());
        let _: bool = last_key.set_if_changed(SYSTEM_KEY_NONE.to_string());
        let _: bool = key_count.set_if_changed(0);
        let _: bool = input_log.set_if_changed(Vec::new());
    };
    let input_log_box: NodeId = mount_stable_log_box(
        input_log,
        SYSTEM_INPUT_LOG_EMPTY,
        SYSTEM_INPUT_LOG_MAX,
        tokens,
    );
    let column_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_primary())
    };
    let mut pad_node: NodeId = NodeId::default();
    let card_node: NodeId = view! {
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
                    node_ref: pad_node
                    bind_style: pad_style
                    focusable: true
                    on_pointer_down: on_pad_down
                    on_pointer_move: on_pad_move
                    on_pointer_up: on_pad_up
                    on_pointer_leave: on_pad_leave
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
                    trailing: view! {
                        EuvButton {
                            label: SYSTEM_BTN_RESET_PAD.to_string()
                            tokens: tokens
                            secondary()
                            small()
                            on_click: on_reset_pad
                        }
                    }
                    tokens: tokens
                }
                { input_log_box }
            }
        }
    };
    let mut sys_ctx: Context = Context::current();
    sys_ctx.on_pointer_cancel(pad_node, on_pad_cancel);
    card_node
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
pub(crate) fn mount_system_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let ctx: Context = Context::current();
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
