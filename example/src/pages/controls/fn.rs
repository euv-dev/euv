use super::*;

/// Mounts the Button Variants, Sizes & Loading card showcasing every `EuvButton` emphasis style, height tier, disabled state, and live loading toggle.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_controls_buttons_card(tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let clicks: Signal<u32> = Signal::new(0);
    let loading: Signal<bool> = Signal::new(false);
    let on_primary = move |_: &Event| {
        let _: bool = {
            if let Some(mut updated_value) = clicks.try_get_untracked() {
                {
                    let item_count: &mut u32 = &mut updated_value;
                    *item_count = item_count.saturating_add(1);
                }
                clicks.set(updated_value)
            } else {
                false
            }
        };
    };
    let on_toggle_loading = move |_: &Event| {
        let _: bool = loading.set(!loading.get_untracked());
    };
    let status_text = move || -> String {
        let state_label: &str = if loading.get() {
            CONTROLS_LOADING_ACTIVE
        } else {
            CONTROLS_LOADING_IDLE
        };
        format!("Primary clicks: {} | State: {state_label}", clicks.get())
    };
    let spinner_box_style = move || -> Style {
        let visible: bool = loading.get();
        style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Layout::Display(if visible {
                Display::Flex
                } else {
                    Display::None
            })
        }
    };
    let column_sixth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_seventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: CONTROLS_BUTTONS_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_BUTTONS_SUB
            column {
                style: column_sixth_style
                EuvActionRow {
                    EuvButton {
                        label: CONTROLS_BTN_PRIMARY.to_string()
                        tokens: tokens
                        small()
                        on_click: on_primary
                    }
                    EuvButton {
                        label: CONTROLS_BTN_SECONDARY.to_string()
                        tokens: tokens
                        secondary()
                        small()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_OUTLINE.to_string()
                        tokens: tokens
                        outline()
                        small()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_GHOST.to_string()
                        tokens: tokens
                        ghost()
                        small()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_DESTRUCTIVE.to_string()
                        tokens: tokens
                        destructive()
                        small()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_LINK.to_string()
                        tokens: tokens
                        link()
                        small()
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: CONTROLS_BTN_DEFAULT.to_string()
                        tokens: tokens
                        outline()
                    }
                    EuvButton {
                        label: "+".to_string()
                        tokens: tokens
                        outline()
                        icon()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_DISABLED.to_string()
                        tokens: tokens
                        outline()
                        disabled(true)
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: CONTROLS_BTN_SMALL.to_string()
                        tokens: tokens
                        outline()
                        small()
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: CONTROLS_BTN_LARGE.to_string()
                        tokens: tokens
                        outline()
                        large()
                    }
                }
                row {
                    style: c_action_row()
                    EuvButton {
                        label: CONTROLS_BTN_LOADING_TOGGLE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_toggle_loading
                    }
                    row {
                        bind_style: spinner_box_style
                        EuvSpinner {
                            size: 18.0
                            tokens: tokens
                        }
                    }
                }
                text {
                    style: text_seventh_style
                    { status_text }
                }
            }
        }
    }
}

/// Mounts the Button Group & Toggle Group card combining `EuvButtonGroup` and `EuvToggleGroup`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_controls_groups_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let align_idx: Signal<usize> = Signal::new(0);
    let toggle_idx: Signal<usize> = state.get_toggle_group_index();
    let align_labels: [&str; 3] = [
        CONTROLS_ALIGN_LEFT,
        CONTROLS_ALIGN_CENTER,
        CONTROLS_ALIGN_RIGHT,
    ];
    let build_align_group = move || -> Vec<NodeId> {
        let active_align: usize = align_idx.get();
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let group_buttons: Vec<NodeId> = align_labels
            .iter()
            .enumerate()
            .map(|(idx, label_text): (usize, &&str)| {
                let on_align = move |_: &Event| {
                    let _: bool = align_idx.set_if_changed(idx);
                };
                let btn_variant: EuvButtonVariant = if idx == active_align {
                    EuvButtonVariant::Primary
                } else {
                    EuvButtonVariant::Outline
                };
                view! {
                    EuvButton {
                        label: (*label_text).to_string()
                        variant: btn_variant
                        tokens: live_tok
                        small()
                        on_click: on_align
                    }
                }
            })
            .collect();
        vec![view! {
            EuvButtonGroup {
                children: group_buttons
                tokens: live_tok
            }
        }]
    };
    let align_slot_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    let toggle_options: Vec<String> = vec![
        CONTROLS_FMT_BOLD.to_string(),
        CONTROLS_FMT_ITALIC.to_string(),
        CONTROLS_FMT_UNDERLINE.to_string(),
    ];
    let groups_summary = move || -> String {
        let a_lbl: &str = align_labels
            .get(align_idx.get())
            .copied()
            .unwrap_or(CONTROLS_ALIGN_LEFT);
        let fmt_lbl: &str = match toggle_idx.get() {
            1 => CONTROLS_FMT_ITALIC,
            2 => CONTROLS_FMT_UNDERLINE,
            _ => CONTROLS_FMT_BOLD,
        };
        format!("Alignment: {a_lbl} | Formatting: {fmt_lbl}")
    };
    let column_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_sixth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: CONTROLS_GROUPS_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_GROUPS_SUB
            column {
                style: column_fifth_style
                column {
                    style: align_slot_style
                    bind_children: build_align_group
                }
                EuvToggleGroup {
                    options: toggle_options
                    selected: toggle_idx
                    tokens: tokens
                }
                text {
                    style: text_sixth_style
                    { groups_summary }
                }
            }
        }
    }
}

/// Mounts the Tabs & Navigation Menu card showcasing `EuvTabs` and a generic `EuvNavigationMenu` demo.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_controls_tabs_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let active_tab: Signal<usize> = state.get_active_tab();
    let nav_active: Signal<Option<usize>> = Signal::new(None);
    let tab_labels: Vec<String> = vec![
        CONTROLS_TAB_GENERAL.to_string(),
        CONTROLS_TAB_GRAPHICS.to_string(),
        CONTROLS_TAB_SECURITY.to_string(),
    ];
    let nav_items: Vec<(String, String)> = vec![
        (
            CONTROLS_NAV_GUIDE.to_string(),
            CONTROLS_NAV_GUIDE_DESC.to_string(),
        ),
        (
            CONTROLS_NAV_COMPONENTS.to_string(),
            CONTROLS_NAV_COMPONENTS_DESC.to_string(),
        ),
        (
            CONTROLS_NAV_API.to_string(),
            CONTROLS_NAV_API_DESC.to_string(),
        ),
    ];
    let tab_summary = move || -> String {
        let name: &str = match active_tab.get() {
            1 => CONTROLS_TAB_GRAPHICS,
            2 => CONTROLS_TAB_SECURITY,
            _ => CONTROLS_TAB_GENERAL,
        };
        format!("Active Tab: {name} (index {})", active_tab.get())
    };
    let column_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: CONTROLS_TABS_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_TABS_SUB
            column {
                style: column_quaternary_style
                EuvTabs {
                    labels: tab_labels
                    active: active_tab
                    tokens: tokens
                }
                text {
                    style: text_fifth_style
                    { tab_summary }
                }
                EuvNavigationMenu {
                    items: nav_items
                    active: nav_active
                    tokens: tokens
                }
            }
        }
    }
}

/// Mounts the Menubar & Keyboard Shortcuts card featuring `EuvMenubar` and `EuvKbd` shortcut rows.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_controls_menubar_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let menu_active: Signal<Option<usize>> = state.get_menubar_active();
    let menu_names: Vec<String> = vec![
        CONTROLS_MENU_FILE.to_string(),
        CONTROLS_MENU_EDIT.to_string(),
        CONTROLS_MENU_VIEW.to_string(),
        CONTROLS_MENU_PROFILES.to_string(),
    ];
    let shortcuts: [(&str, &str); 3] = [
        (CONTROLS_KBD_CMD, CONTROLS_KBD_PALETTE),
        (CONTROLS_KBD_SHIFT_P, CONTROLS_KBD_PREVIEW),
        (CONTROLS_KBD_ESC, CONTROLS_KBD_DISMISS),
    ];
    let shortcut_rows: Vec<NodeId> = shortcuts
        .iter()
        .map(|(key, desc): &(&str, &str)| {
            let desc_owned: String = (*desc).to_string();
            let row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let text_quaternary_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(12.5))
                Text::Color(palette.get_foreground())
            };
            view! {
                row {
                    style: row_style
                    EuvKbd {
                        key: (*key).to_string()
                        tokens: tokens
                    }
                    text {
                        style: text_quaternary_style
                        { desc_owned }
                    }
                }
            }
        })
        .collect();
    let menu_summary = move || -> String {
        let cur: &str = match menu_active.get() {
            Some(0) => CONTROLS_MENU_FILE,
            Some(1) => CONTROLS_MENU_EDIT,
            Some(2) => CONTROLS_MENU_VIEW,
            Some(3) => CONTROLS_MENU_PROFILES,
            _ => CONTROLS_MENU_NONE,
        };
        format!("Active Menu: {cur}")
    };
    let column_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: CONTROLS_MENUBAR_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_MENUBAR_SUB
            column {
                style: column_tertiary_style
                EuvMenubar {
                    menus: menu_names
                    active_menu: menu_active
                    tokens: tokens
                }
                text {
                    style: text_tertiary_style
                    { menu_summary }
                }
                ..shortcut_rows
            }
        }
    }
}

/// Mounts the Breadcrumb & Pagination card showcasing `EuvBreadcrumb` and `EuvPagination`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_controls_wayfinding_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let crumb_sig: Signal<usize> = state.get_breadcrumb_active();
    let page_sig: Signal<usize> = state.get_page_index();
    let segments: Vec<String> = vec![
        CONTROLS_CRUMB_STUDIO.to_string(),
        CONTROLS_CRUMB_SYSTEM.to_string(),
        CONTROLS_CRUMB_COMPONENTS.to_string(),
    ];
    let wayfinding_summary = move || -> String {
        format!(
            "Breadcrumb Depth: {} | Active Page: {} / 12",
            crumb_sig.get() + 1,
            page_sig.get()
        )
    };
    let column_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: CONTROLS_WAYFINDING_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_WAYFINDING_SUB
            column {
                style: column_secondary_style
                EuvBreadcrumb {
                    segments: segments
                    tokens: tokens
                    active: crumb_sig
                }
                EuvPagination {
                    current: page_sig
                    total_pages: 12
                    tokens: tokens
                }
                text {
                    style: text_secondary_style
                    { wayfinding_summary }
                }
            }
        }
    }
}

/// Mounts the Multi-Step Progress card hosting `EuvSteps` with previous and next action controls.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_controls_steps_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let step_sig: Signal<usize> = state.get_step_index();
    let step_labels: Vec<String> = vec![
        CONTROLS_STEP_LAYOUT.to_string(),
        CONTROLS_STEP_PAINT.to_string(),
        CONTROLS_STEP_PRESENT.to_string(),
    ];
    let on_prev = move |_: &Event| {
        let _: bool = {
            if let Some(mut updated_value) = step_sig.try_get_untracked() {
                {
                    let source_val: &mut usize = &mut updated_value;
                    *source_val = source_val.saturating_sub(1);
                }
                step_sig.set(updated_value)
            } else {
                false
            }
        };
    };
    let on_next = move |_: &Event| {
        let _: bool = {
            if let Some(mut updated_value) = step_sig.try_get_untracked() {
                {
                    let scale_val: &mut usize = &mut updated_value;
                    *scale_val = (*scale_val + 1).min(2);
                }
                step_sig.set(updated_value)
            } else {
                false
            }
        };
    };
    let step_summary = move || -> String {
        let name: &str = match step_sig.get() {
            0 => CONTROLS_STEP_LAYOUT,
            1 => CONTROLS_STEP_PAINT,
            _ => CONTROLS_STEP_PRESENT,
        };
        format!("Current Stage: {name} ({}/3)", step_sig.get() + 1)
    };
    let column_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: CONTROLS_STEPS_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_STEPS_SUB
            column {
                style: column_style
                EuvSteps {
                    labels: step_labels
                    active: step_sig
                    tokens: tokens
                }
                EuvActionRow {
                    EuvButton {
                        label: CONTROLS_BTN_PREV_STEP.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_prev
                    }
                    EuvButton {
                        label: CONTROLS_BTN_NEXT_STEP.to_string()
                        tokens: tokens
                        small()
                        on_click: on_next
                    }
                }
                text {
                    style: text_style
                    { step_summary }
                }
            }
        }
    }
}

/// Mounts the dedicated Buttons & Navigation page in a full-width responsive grid.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted controls page node.
pub(crate) fn mount_controls_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let cards: Vec<NodeId> = vec![
        mount_controls_buttons_card(tokens),
        mount_controls_groups_card(state, tokens),
        mount_controls_tabs_card(state, tokens),
        mount_controls_menubar_card(state, tokens),
        mount_controls_wayfinding_card(state, tokens),
        mount_controls_steps_card(state, tokens),
    ];
    let grid: NodeId = mount_responsive_grid(cards, 2);
    view! {
        EuvPage {
            title: CONTROLS_TITLE.to_string()
            subtitle: CONTROLS_SUBTITLE.to_string()
            tokens: tokens
            { grid }
        }
    }
}
