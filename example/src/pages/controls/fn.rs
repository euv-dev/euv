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
    let p: ThemePalette = tokens.get_palette();
    let clicks: Signal<u32> = Signal::new(0);
    let loading: Signal<bool> = Signal::new(false);
    let on_primary = move |_: &UiEvent| {
        let _: bool = clicks.update(|n: &mut u32| *n = n.saturating_add(1));
    };
    let on_toggle_loading = move |_: &UiEvent| {
        let _: bool = loading.update(|v: &mut bool| *v = !*v);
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
        Style::default()
            .row()
            .align(AlignItems::Center)
            .display(if visible {
                Display::Flex
            } else {
                Display::None
            })
    };
    view! {
        EuvCard {
            title: CONTROLS_BUTTONS_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_BUTTONS_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_MD
                }
                EuvActionRow {
                    EuvButton {
                        label: CONTROLS_BTN_PRIMARY.to_string()
                        tokens: tokens
                        sm()
                        on_click: on_primary
                    }
                    EuvButton {
                        label: CONTROLS_BTN_SECONDARY.to_string()
                        tokens: tokens
                        secondary()
                        sm()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_OUTLINE.to_string()
                        tokens: tokens
                        outline()
                        sm()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_GHOST.to_string()
                        tokens: tokens
                        ghost()
                        sm()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_DESTRUCTIVE.to_string()
                        tokens: tokens
                        destructive()
                        sm()
                    }
                    EuvButton {
                        label: CONTROLS_BTN_LINK.to_string()
                        tokens: tokens
                        link()
                        sm()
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
                        secondary()
                        disabled(true)
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: CONTROLS_BTN_SMALL.to_string()
                        tokens: tokens
                        outline()
                        sm()
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: CONTROLS_BTN_LARGE.to_string()
                        tokens: tokens
                        outline()
                        lg()
                    }
                }
                row {
                    style: c_action_row()
                    EuvButton {
                        label: CONTROLS_BTN_LOADING_TOGGLE.to_string()
                        tokens: tokens
                        secondary()
                        sm()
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
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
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
    let p: ThemePalette = tokens.get_palette();
    let align_idx: Signal<usize> = Signal::new(0);
    let toggle_idx: Signal<usize> = state.get_toggle_group_index();
    let align_labels: [&str; 3] = [
        CONTROLS_ALIGN_LEFT,
        CONTROLS_ALIGN_CENTER,
        CONTROLS_ALIGN_RIGHT,
    ];
    let group_buttons: Vec<NodeId> = align_labels
        .iter()
        .enumerate()
        .map(|(idx, lbl): (usize, &&str)| {
            let on_align = move |_: &UiEvent| {
                let _: bool = align_idx.set_if_changed(idx);
            };
            view! {
                EuvButton {
                    label: (*lbl).to_string()
                    tokens: tokens
                    outline()
                    sm()
                    on_click: on_align
                }
            }
        })
        .collect();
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
    view! {
        EuvCard {
            title: CONTROLS_GROUPS_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_GROUPS_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_MD
                }
                EuvButtonGroup {
                    children: group_buttons
                    tokens: tokens
                }
                EuvToggleGroup {
                    options: toggle_options
                    selected: toggle_idx
                    tokens: tokens
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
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
    let p: ThemePalette = tokens.get_palette();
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
    view! {
        EuvCard {
            title: CONTROLS_TABS_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_TABS_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_MD
                }
                EuvTabs {
                    labels: tab_labels
                    active: active_tab
                    tokens: tokens
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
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
    let p: ThemePalette = tokens.get_palette();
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
            view! {
                row {
                    style: {
                        width: Length::Percent(100.0)
                        align: AlignItems::Center
                        gap: SPACE_SM
                    }
                    EuvKbd {
                        key: (*key).to_string()
                        tokens: tokens
                    }
                    text {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            font_size: 12.5
                            color: p.get_foreground()
                        }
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
    view! {
        EuvCard {
            title: CONTROLS_MENUBAR_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_MENUBAR_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_MD
                }
                EuvMenubar {
                    menus: menu_names
                    active_menu: menu_active
                    tokens: tokens
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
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
    let p: ThemePalette = tokens.get_palette();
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
    view! {
        EuvCard {
            title: CONTROLS_WAYFINDING_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_WAYFINDING_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_MD
                }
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
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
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
    let p: ThemePalette = tokens.get_palette();
    let step_sig: Signal<usize> = state.get_step_index();
    let step_labels: Vec<String> = vec![
        CONTROLS_STEP_LAYOUT.to_string(),
        CONTROLS_STEP_PAINT.to_string(),
        CONTROLS_STEP_PRESENT.to_string(),
    ];
    let on_prev = move |_: &UiEvent| {
        let _: bool = step_sig.update(|s: &mut usize| {
            *s = s.saturating_sub(1);
        });
    };
    let on_next = move |_: &UiEvent| {
        let _: bool = step_sig.update(|s: &mut usize| {
            *s = (*s + 1).min(2);
        });
    };
    let step_summary = move || -> String {
        let name: &str = match step_sig.get() {
            0 => CONTROLS_STEP_LAYOUT,
            1 => CONTROLS_STEP_PAINT,
            _ => CONTROLS_STEP_PRESENT,
        };
        format!("Current Stage: {name} ({}/3)", step_sig.get() + 1)
    };
    view! {
        EuvCard {
            title: CONTROLS_STEPS_TITLE.to_string()
            tokens: tokens
            subtitle: CONTROLS_STEPS_SUB
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_MD
                }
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
                        sm()
                        on_click: on_prev
                    }
                    EuvButton {
                        label: CONTROLS_BTN_NEXT_STEP.to_string()
                        tokens: tokens
                        sm()
                        on_click: on_next
                    }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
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
pub fn mount_controls_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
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
