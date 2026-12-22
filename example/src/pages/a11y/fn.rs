use super::*;

/// Mounts the dedicated interactive Cross-Platform Accessibility (`/a11y`) showcase and verification page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted accessibility lab page root node.
pub(crate) fn mount_a11y_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let focus_clicks: Signal<u32> = Signal::new(0);
    let modal_open: Signal<bool> = Signal::new(false);
    let live_message: Signal<String> = Signal::new(A11Y_INIT_LIVE_MSG.to_string());
    let live_assertive: Signal<bool> = Signal::new(false);
    let announce_count: Signal<u32> = Signal::new(0);
    let switch_on: Signal<bool> = Signal::new(true);
    let checkbox_on: Signal<bool> = Signal::new(true);
    let active_tab: Signal<usize> = Signal::new(0);
    let open_acc: Signal<Option<usize>> = Signal::new(Some(0));
    let secret_val: Signal<String> = Signal::new(String::new());
    let progress_pct: Signal<f32> = Signal::new(0.68);
    let reduced_sig: Signal<bool> = ThemeTokens::use_reduced_motion();
    let contrast_sig: Signal<bool> = ThemeTokens::use_high_contrast();
    let inspector_tick: Signal<u32> = Signal::new(0);
    let page_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_LG))
    };
    let card_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let status_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(palette.get_foreground())
    };
    let muted_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Color(palette.get_muted_foreground())
    };
    let heading_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(20.0))
        Text::Weight(FontWeight::Bold)
        Text::Color(palette.get_foreground())
    };
    let on_primary_click = move |_: &Event| {
        let _: bool = focus_clicks.set(focus_clicks.get_untracked().saturating_add(1));
    };
    let on_open_modal = move |_: &Event| {
        let _: bool = modal_open.set_if_changed(true);
    };
    let on_close_modal = move |_: &Event| {
        let _: bool = modal_open.set_if_changed(false);
    };
    let on_confirm_modal = move |_: &Event| {
        let _: bool = focus_clicks.set(focus_clicks.get_untracked().saturating_add(1));
        let _: bool = modal_open.set_if_changed(false);
    };
    let on_polite = move |_: &Event| {
        let next_n: u32 = announce_count.get_untracked().saturating_add(1);
        let _: bool = announce_count.set(next_n);
        let _: bool = live_assertive.set_if_changed(false);
        let _: bool = live_message.set(format!("#{next_n} {A11Y_MSG_POLITE}"));
    };
    let on_assertive = move |_: &Event| {
        let next_n: u32 = announce_count.get_untracked().saturating_add(1);
        let _: bool = announce_count.set(next_n);
        let _: bool = live_assertive.set_if_changed(true);
        let _: bool = live_message.set(format!("#{next_n} {A11Y_MSG_ASSERTIVE}"));
    };
    let on_refresh_tree = move |_: &Event| {
        let _: bool = inspector_tick.set(inspector_tick.get_untracked().saturating_add(1));
        let next_p: f32 = if progress_pct.get_untracked() >= 0.95 {
            0.35
        } else {
            (progress_pct.get_untracked() + 0.15).min(1.0)
        };
        let _: bool = progress_pct.set(next_p);
    };
    let modal_body: NodeId = view! {
        column {
            style: card_col_style
            text {
                style: muted_text_style
                { A11Y_MODAL_BODY }
            }
            row {
                style: c_action_row()
                EuvButton {
                    label: A11Y_MODAL_CONFIRM.to_string()
                    tokens: tokens
                    variant: EuvButtonVariant::Primary
                    size: EuvButtonSize::Small
                    on_click: on_confirm_modal
                }
                EuvButton {
                    label: A11Y_MODAL_CLOSE.to_string()
                    tokens: tokens
                    variant: EuvButtonVariant::Outline
                    size: EuvButtonSize::Small
                    on_click: on_close_modal
                }
            }
        }
    };
    let modal_node: NodeId =
        EuvModal::new(modal_open, A11Y_MODAL_TITLE.to_string(), modal_body, tokens).mount();
    let focus_summary = move || -> String {
        format!(
            "Activations: {} · Modal Trap Active: {}",
            focus_clicks.get(),
            modal_open.get()
        )
    };
    let focus_card: NodeId = view! {
        EuvCard {
            title: A11Y_CARD_FOCUS_TITLE.to_string()
            tokens: tokens
            subtitle: A11Y_CARD_FOCUS_SUB
            column {
                style: card_col_style
                text {
                    style: status_text_style
                    { focus_summary }
                }
                row {
                    style: c_action_row()
                    EuvButton {
                        label: A11Y_BTN_PRIMARY_FOCUS.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Primary
                        size: EuvButtonSize::Small
                        on_click: on_primary_click
                    }
                    EuvButton {
                        label: A11Y_BTN_DISABLED_DEMO.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Secondary
                        size: EuvButtonSize::Small
                        disabled: true
                    }
                    EuvButton {
                        label: A11Y_BTN_OPEN_MODAL.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Outline
                        size: EuvButtonSize::Small
                        on_click: on_open_modal
                    }
                }
            }
        }
    };
    let live_host: NodeId = view! {
        column {
            style: card_col_style
        }
    };
    let mut ctx: Context = Context::current();
    ctx.bind_children(live_host, move || {
        let msg: String = live_message.get();
        let is_urgent: bool = live_assertive.get();
        let tone: EuvTone = if is_urgent {
            EuvTone::Destructive
        } else {
            EuvTone::Primary
        };
        let title: String = if is_urgent {
            A11Y_BTN_ASSERTIVE.to_string()
        } else {
            A11Y_BTN_POLITE.to_string()
        };
        vec![EuvAlert::new(title, msg, tone, tokens).mount()]
    });
    let live_card: NodeId = view! {
        EuvCard {
            title: A11Y_CARD_LIVE_TITLE.to_string()
            tokens: tokens
            subtitle: A11Y_CARD_LIVE_SUB
            column {
                style: card_col_style
                row {
                    style: c_action_row()
                    EuvButton {
                        label: A11Y_BTN_POLITE.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Primary
                        size: EuvButtonSize::Small
                        on_click: on_polite
                    }
                    EuvButton {
                        label: A11Y_BTN_ASSERTIVE.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Destructive
                        size: EuvButtonSize::Small
                        on_click: on_assertive
                    }
                }
                { live_host }
            }
        }
    };
    let tabs_node: NodeId = EuvTabs::new(
        vec![
            A11Y_TAB_OVERVIEW.to_string(),
            A11Y_TAB_KEYBOARD.to_string(),
            A11Y_TAB_ARIA.to_string(),
        ],
        active_tab,
        tokens,
    )
    .mount();
    let acc_node: NodeId = EuvAccordion::new(
        vec![
            EuvAccordionItem::new(A11Y_ACC_TITLE_1.to_string(), A11Y_ACC_BODY_1.to_string()),
            EuvAccordionItem::new(A11Y_ACC_TITLE_2.to_string(), A11Y_ACC_BODY_2.to_string()),
        ],
        open_acc,
        tokens,
    )
    .mount();
    let prog_host: NodeId = view! {
        column {
            style: card_col_style
        }
    };
    ctx.bind_children(prog_host, move || {
        vec![EuvProgress::new(progress_pct.get(), tokens).mount()]
    });
    let widgets_card: NodeId = view! {
        EuvCard {
            title: A11Y_CARD_WIDGETS_TITLE.to_string()
            tokens: tokens
            subtitle: A11Y_CARD_WIDGETS_SUB
            column {
                style: card_col_style
                EuvSwitch {
                    checked: switch_on
                    label: A11Y_SWITCH_NOTIF.to_string()
                    tokens: tokens
                }
                EuvCheckbox {
                    checked: checkbox_on
                    label: A11Y_CHECKBOX_TERMS.to_string()
                    tokens: tokens
                }
                EuvDivider {
                    tokens: tokens
                }
                { tabs_node }
                { prog_host }
                EuvInput {
                    value: secret_val
                    tokens: tokens
                    placeholder: A11Y_INPUT_PLACEHOLDER
                    password: true
                }
                { acc_node }
            }
        }
    };
    let scene_for_inspector: SceneHandle = ctx.get_scene().clone();
    let inspector_summary = move || -> String {
        let tick: u32 = inspector_tick.get();
        let rm: bool = reduced_sig.get();
        let hc: bool = contrast_sig.get();
        let tree_snap: A11yTree =
            scene_for_inspector.with_read(A11yTree::from_scene, A11yTree::default());
        let node_count: usize = tree_snap.get_nodes().len();
        let focused_str: String = tree_snap
            .focused_node()
            .map(|nid: NodeId| format!("#{}", nid.get_index()))
            .unwrap_or_else(|| A11Y_FOCUSED_NONE.to_string());
        format!(
            "Snapshot #{tick} · Exposed Nodes: {node_count} · Focused: {focused_str} · Reduced Motion: {rm} · High Contrast: {hc}"
        )
    };
    let prefs_card: NodeId = view! {
        EuvCard {
            title: A11Y_CARD_PREFS_TITLE.to_string()
            tokens: tokens
            subtitle: A11Y_CARD_PREFS_SUB
            column {
                style: card_col_style
                EuvSwitch {
                    checked: reduced_sig
                    label: A11Y_PREF_REDUCED_MOTION.to_string()
                    tokens: tokens
                }
                EuvSwitch {
                    checked: contrast_sig
                    label: A11Y_PREF_HIGH_CONTRAST.to_string()
                    tokens: tokens
                }
                text {
                    style: status_text_style
                    { inspector_summary }
                }
                row {
                    style: c_action_row()
                    EuvButton {
                        label: A11Y_BTN_REFRESH_INSPECTOR.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Outline
                        size: EuvButtonSize::Small
                        on_click: on_refresh_tree
                    }
                }
            }
        }
    };
    view! {
        column {
            style: page_style
            role: A11yRole::Main
            a11y_label: A11Y_PAGE_TITLE.to_string()
            text {
                style: heading_style
                role: A11yRole::Heading
                a11y_label: A11Y_PAGE_TITLE.to_string()
                a11y_heading_level: 1
                { A11Y_PAGE_TITLE }
            }
            text {
                style: muted_text_style
                { A11Y_PAGE_SUBTITLE }
            }
            { focus_card }
            { live_card }
            { widgets_card }
            { prefs_card }
            { modal_node }
        }
    }
}
