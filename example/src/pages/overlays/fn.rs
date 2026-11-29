use super::*;

/// Mounts the overlays page featuring interactive `EuvModal`, `EuvDrawer`, `EuvSheet`, `EuvPopover`, `EuvDropdown`, `EuvToast`, `EuvNotification`, and `EuvLoading`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted overlays page node.
pub fn mount_overlays_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let modal_open: Signal<bool> = state.get_modal_open();
    let drawer_open: Signal<bool> = state.get_drawer_open();
    let sheet_open: Signal<bool> = state.get_sheet_open();
    let toast_visible: Signal<bool> = state.get_toast_visible();
    let notif_visible: Signal<bool> = state.get_notif_visible();
    let alert_open: Signal<bool> = state.get_alert_dialog_open();
    let ctx_sel: Signal<Option<usize>> = Signal::new(None);
    let tip_btn: NodeId = view! {
        EuvButton {
            label: "Hover Tooltip".to_string()
            tokens: tokens
            outline()
            sm()
        }
    };
    let modal_body: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_MD
            }
            text {
                style: {
                    font_size: 13.0
                    color: p.get_muted_foreground()
                }
                { MODAL_BODY_TEXT }
            }
            row {
                style: {
                    width: Length::Percent(100.0)
                    justify: JustifyContent::End
                }
                EuvButton {
                    label: BTN_CLOSE_MODAL.to_string()
                    tokens: tokens
                    outline()
                    on_click: move |_: &UiEvent| {
                        let _: bool = modal_open.set_if_changed(false);
                    }
                }
            }
        }
    };
    let drawer_body: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_MD
            }
            text {
                style: {
                    font_size: 13.0
                    color: p.get_muted_foreground()
                }
                "Native slide-over drawer surface"
            }
            row {
                style: {
                    width: Length::Percent(100.0)
                    justify: JustifyContent::End
                }
                EuvButton {
                    label: "Close Drawer".to_string()
                    tokens: tokens
                    outline()
                    on_click: move |_: &UiEvent| {
                        let _: bool = drawer_open.set_if_changed(false);
                    }
                }
            }
        }
    };
    let sheet_body: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_MD
            }
            text {
                style: {
                    font_size: 13.0
                    color: p.get_muted_foreground()
                }
                "Native bottom action sheet"
            }
            row {
                style: {
                    width: Length::Percent(100.0)
                    justify: JustifyContent::End
                }
                EuvButton {
                    label: "Close Sheet".to_string()
                    tokens: tokens
                    outline()
                    on_click: move |_: &UiEvent| {
                        let _: bool = sheet_open.set_if_changed(false);
                    }
                }
            }
        }
    };
    view! {
        EuvPage {
            title: OVERLAYS_TITLE.to_string()
            subtitle: OVERLAYS_SUBTITLE.to_string()
            tokens: tokens
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_LG
                }
                EuvAlert {
                    title: ALERT_TITLE.to_string()
                    description: ALERT_DESC.to_string()
                    tone: EuvTone::Primary
                    tokens: tokens
                }
                EuvCard {
                    title: OVERLAYS_CARD_TITLE.to_string()
                    tokens: tokens
                    subtitle: OVERLAYS_CARD_SUB
                    EuvActionRow {
                        EuvButton {
                            label: BTN_OPEN_MODAL.to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                let _: bool = modal_open.set_if_changed(true);
                            }
                        }
                        EuvButton {
                            label: "Alert Dialog".to_string()
                            tokens: tokens
                            destructive()
                            on_click: move |_: &UiEvent| {
                                let _: bool = alert_open.set_if_changed(true);
                            }
                        }
                        EuvButton {
                            label: BTN_TOGGLE_TOAST.to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                let _: bool = toast_visible.update(|v: &mut bool| *v = !*v);
                            }
                        }
                        EuvButton {
                            label: "Toggle Drawer".to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: bool = drawer_open.update(|v: &mut bool| *v = !*v);
                            }
                        }
                        EuvButton {
                            label: "Toggle Sheet".to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: bool = sheet_open.update(|v: &mut bool| *v = !*v);
                            }
                        }
                        EuvButton {
                            label: "Toggle Notification".to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: bool = notif_visible.update(|v: &mut bool| *v = !*v);
                            }
                        }
                    }
                    EuvDropdown {
                        label: "Quick Actions".to_string()
                        items: vec!["Export PNG".to_string(), "Copy DeepLink".to_string()]
                        tokens: tokens
                        open: state.get_dropdown_open()
                        selected: state.get_dropdown_selected()
                    }
                    EuvHoverCard {
                        trigger_label: "@euv-dev".to_string()
                        title: HOVER_CARD_ENGINE_TITLE.to_string()
                        tokens: tokens
                        open: state.get_hover_card_open()
                        description: "Full ui.shadcn.com component alignment across all 7 native targets."
                    }
                    EuvTooltip {
                        text: "Zero-WebView floating tooltip".to_string()
                        trigger: tip_btn
                        tokens: tokens
                    }
                    EuvContextMenu {
                        trigger_label: "Context Menu Surface".to_string()
                        items: vec![
                            "Inspect Scene Node".to_string(),
                            "Copy AI Selector".to_string(),
                            "Capture Frame Hash".to_string(),
                        ]
                        tokens: tokens
                        selected: ctx_sel
                    }
                }
                EuvModal {
                    open: modal_open
                    title: MODAL_TITLE.to_string()
                    body: modal_body
                    tokens: tokens
                }
                EuvAlertDialog {
                    open: alert_open
                    title: "Are you absolutely sure?".to_string()
                    confirmed: state.get_alert_dialog_confirmed()
                    tokens: tokens
                    description: "This shadcn AlertDialog confirms destructive operations cleanly."
                    labels("Cancel", "Continue")
                }
                EuvDrawer {
                    open: drawer_open
                    title: "Inspector Drawer".to_string()
                    body: drawer_body
                    tokens: tokens
                }
                EuvSheet {
                    open: sheet_open
                    title: "Quick Sheet".to_string()
                    body: sheet_body
                    tokens: tokens
                }
                EuvToast {
                    visible: toast_visible
                    message: TOAST_TEXT.to_string()
                    tone: EuvTone::Success
                    tokens: tokens
                }
                EuvNotification {
                    visible: notif_visible
                    title: "Native Sync".to_string()
                    message: "All 7 targets active.".to_string()
                    tokens: tokens
                    tone: EuvTone::Success
                }
                EuvLoading {
                    active: state.get_loading_active()
                    label: "Syncing...".to_string()
                    tokens: tokens
                }
            }
        }
    }
}
