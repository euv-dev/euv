use super::*;

/// Mounts the comprehensive interactive forms showcase covering inputs, steppers, radios, sliders, ratings, toggles, switches, and checkboxes.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted forms page node.
pub fn mount_forms_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let username: Signal<String> = state.get_username();
    let stepper: Signal<i64> = state.get_stepper_value();
    let rating: Signal<usize> = state.get_rating_value();
    let cal_day: Signal<u32> = state.get_calendar_day();
    let picker_color: Signal<Color> = state.get_picker_color();
    let picker_time: Signal<(u8, u8)> = state.get_picker_time();
    let tag_items: Signal<Vec<String>> = state.get_tag_items();
    let input_node: NodeId = view! {
        EuvInput {
            value: username
            placeholder: PLACEHOLDER_USERNAME.to_string()
            tokens: tokens
        }
    };
    let collapsible_body: NodeId = view! {
        text {
            style: {
                font_size: 13.0
                color: p.get_muted_foreground()
            }
            "shadcn/ui Collapsible disclosure panel adapts across Mobile, Tablet, and Desktop."
        }
    };
    view! {
        EuvPage {
            title: FORMS_TITLE.to_string()
            subtitle: FORMS_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: FORMS_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: FORMS_CARD_SUB
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    EuvTabs {
                        labels: vec![TAB_GENERAL.to_string(), TAB_GRAPHICS.to_string(), TAB_SECURITY.to_string()]
                        active: state.get_active_tab()
                        tokens: tokens
                    }
                    EuvField {
                        label: FIELD_USERNAME.to_string()
                        control: input_node
                        tokens: tokens
                    }
                    EuvTextarea {
                        value: state.get_bio()
                        placeholder: "Write notes...".to_string()
                        height: 54.0
                        tokens: tokens
                    }
                    row {
                        style: c_action_row()
                        EuvNumberInput {
                            value: stepper
                            tokens: tokens
                            range(0, 20)
                            step: 1
                        }
                        EuvToggle {
                            pressed: state.get_pin_toggled()
                            label: "Pin Config".to_string()
                            tokens: tokens
                        }
                        EuvRating {
                            value: rating
                            max_stars: 5
                            tokens: tokens
                        }
                    }
                    EuvRadioGroup {
                        options: vec!["Software CPU".to_string(), "Hardware GPU".to_string(), "Hybrid".to_string()]
                        selected: state.get_radio_index()
                        tokens: tokens
                    }
                    EuvSlider {
                        value: state.get_slider_value()
                        min: 0.0
                        max: 100.0
                        tokens: tokens
                    }
                    EuvSelect {
                        options: vec!["Metal".to_string(), "Vulkan".to_string(), "Direct3D 12".to_string(), "WebGPU".to_string()]
                        selected: state.get_select_index()
                        open: state.get_select_open()
                        tokens: tokens
                    }
                    EuvSwitch {
                        checked: state.get_hardware_accel()
                        label: SWITCH_HW_LABEL.to_string()
                        tokens: tokens
                    }
                    EuvCheckbox {
                        checked: state.get_agree_terms()
                        label: CHECKBOX_TERMS_LABEL.to_string()
                        tokens: tokens
                    }
                    text {
                        style: {
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { move || format!("Handle: {} | Stepper: {} | Stars: {}/5 | Day: {}", username.get(), stepper.get(), rating.get(), cal_day.get()) }
                    }
                    EuvActionRow {
                        EuvButton {
                            label: BTN_PRIMARY_LABEL.to_string()
                            tokens: tokens
                        }
                        EuvButton {
                            label: BTN_SECONDARY_LABEL.to_string()
                            tokens: tokens
                            secondary() }
                        EuvButton {
                            label: BTN_OUTLINE_LABEL.to_string()
                            tokens: tokens
                            outline() }
                        EuvButton {
                            label: BTN_DESTRUCTIVE_LABEL.to_string()
                            tokens: tokens
                            destructive()
                            on_click: move |_: &UiEvent| {
                                let _: bool = username.set_if_changed(DEFAULT_USERNAME.to_string());
                            }
                        }
                    }
                }
            }
            EuvCard {
                title: "shadcn/ui Extended Form Controls".to_string()
                tokens: tokens
                subtitle: FORMS_EXT_CARD_SUB
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    EuvToggleGroup {
                        options: vec!["Bold".to_string(), "Italic".to_string(), "Underline".to_string()]
                        selected: state.get_toggle_group_index()
                        tokens: tokens
                    }
                    EuvInputOtp {
                        value: state.get_otp_code()
                        length: 6
                        tokens: tokens
                    }
                    EuvColorPicker {
                        value: picker_color
                        tokens: tokens
                    }
                    EuvTimePicker {
                        value: picker_time
                        tokens: tokens
                    }
                    EuvTagInput {
                        tags: tag_items
                        tokens: tokens
                        placeholder: TAG_INPUT_PLACEHOLDER
                    }
                    text {
                        style: {
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { move || {
                            let c: Color = picker_color.get();
                            let (hh, mm): (u8, u8) = picker_time.get();
                            format!(
                                "Color: #{:02X}{:02X}{:02X} | Time: {:02}:{:02} | Tags: {}",
                                c.get_r(),
                                c.get_g(),
                                c.get_b(),
                                hh,
                                mm,
                                tag_items.get().len()
                            )
                        } }
                    }
                    EuvCalendar {
                        month_label: LABEL_CALENDAR_MONTH.to_string()
                        days_in_month: 30
                        selected_day: state.get_calendar_day()
                        tokens: tokens
                    }
                    EuvCollapsible {
                        open: state.get_collapsible_open()
                        title: "Advanced Form Details".to_string()
                        content: collapsible_body
                        tokens: tokens
                    }
                }
            }
        }
    }
}
