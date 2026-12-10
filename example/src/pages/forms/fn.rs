use super::*;

/// Mounts the Text Fields & Validation card showcasing `EuvField`, `EuvInput`, `EuvTextarea`, `EuvInputGroup`, password, disabled, and validation states.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_forms_text_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let username: Signal<String> = state.get_username();
    let bio: Signal<String> = state.get_bio();
    let domain_val: Signal<String> = state.get_lab_input_group_val();
    let email_val: Signal<String> = Signal::new(FORMS_EMAIL_INITIAL.to_string());
    let secret_val: Signal<String> = Signal::new(FORMS_SECRET_INITIAL.to_string());
    let locked_val: Signal<String> = Signal::new(FORMS_LOCKED_INITIAL.to_string());
    let handle_input: NodeId = view! {
        EuvInput {
            value: username
            placeholder: PLACEHOLDER_USERNAME.to_string()
            tokens: tokens
        }
    };
    let domain_group: NodeId = view! {
        EuvInputGroup {
            value: domain_val
            tokens: tokens
            prefix: FORMS_DOMAIN_PREFIX
            placeholder: FORMS_DOMAIN_PLACEHOLDER
            suffix: FORMS_DOMAIN_SUFFIX
        }
    };
    let email_input: NodeId = view! {
        EuvInput {
            value: email_val
            placeholder: FORMS_EMAIL_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let secret_input: NodeId = view! {
        EuvInput {
            value: secret_val
            placeholder: FORMS_SECRET_PLACEHOLDER.to_string()
            password: true
            tokens: tokens
        }
    };
    let locked_input: NodeId = view! {
        EuvInput {
            value: locked_val
            placeholder: FORMS_LOCKED_PLACEHOLDER.to_string()
            disabled: true
            tokens: tokens
        }
    };
    let on_reset_handle = move |_: &Event| {
        let _: bool = username.set_if_changed(DEFAULT_USERNAME.to_string());
    };
    let on_fix_email = move |_: &Event| {
        let _: bool = email_val.set_if_changed(FORMS_EMAIL_PLACEHOLDER.to_string());
    };
    let email_error_sig: Signal<Option<String>> = {
        let init_email: String = email_val.get_untracked();
        let init_valid: bool = init_email.contains('@') && init_email.contains('.');
        Signal::new(if init_valid {
            None
        } else {
            Some(FORMS_EMAIL_ERROR.to_string())
        })
    };
    let (email_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let cur: String = email_val.get();
            let valid: bool = cur.contains('@') && cur.contains('.');
            let next_err: Option<String> = if valid {
                None
            } else {
                Some(FORMS_EMAIL_ERROR.to_string())
            };
            let _: bool = email_error_sig.set_if_changed(next_err);
        })
    });
    let validation_status = move || -> String {
        let cur: String = email_val.get();
        let valid: bool = cur.contains('@') && cur.contains('.');
        let badge: &str = if valid {
            FORMS_STATUS_VALID
        } else {
            FORMS_STATUS_INVALID
        };
        format!(
            "Handle: {} | Email: {} | Subdomain: {}.euv.dev",
            username.get(),
            badge,
            domain_val.get()
        )
    };
    let column_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let euv_textarea_style: Style = style! {
        Height::Size(Length::Number(72.0))
    };
    let text_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    let card_node: NodeId = view! {
        EuvCard {
            title: FORMS_TEXT_TITLE.to_string()
            tokens: tokens
            subtitle: FORMS_TEXT_SUB
            column {
                style: column_fifth_style
                EuvField {
                    label: FORMS_FIELD_USERNAME.to_string()
                    control: handle_input
                    tokens: tokens
                }
                EuvTextarea {
                    value: bio
                    placeholder: FORMS_BIO_PLACEHOLDER.to_string()
                    tokens: tokens
                    style: euv_textarea_style
                }
                EuvField {
                    label: FORMS_FIELD_DOMAIN.to_string()
                    control: domain_group
                    tokens: tokens
                }
                EuvField {
                    label: FORMS_FIELD_EMAIL.to_string()
                    control: email_input
                    error_signal: email_error_sig
                    tokens: tokens
                }
                EuvField {
                    label: FORMS_FIELD_SECRET.to_string()
                    control: secret_input
                    tokens: tokens
                }
                EuvField {
                    label: FORMS_FIELD_LOCKED.to_string()
                    control: locked_input
                    tokens: tokens
                }
                text {
                    style: text_fifth_style
                    { validation_status }
                }
                EuvActionRow {
                    EuvButton {
                        label: FORMS_BTN_FIX_EMAIL.to_string()
                        tokens: tokens
                        small()
                        on_click: on_fix_email
                    }
                    EuvButton {
                        label: FORMS_BTN_RESET_HANDLE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_reset_handle
                    }
                }
            }
        }
    };
    current_context().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(card_node, email_scope);
        },
        (),
    );
    card_node
}

/// Mounts the Sliders, Switches & Choices card containing `EuvSlider`, `EuvToggle`, `EuvSwitch`, `EuvCheckbox`, `EuvRadioGroup`, and `EuvSegmented`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_forms_toggles_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let slider_val: Signal<f32> = state.get_slider_value();
    let pin_sig: Signal<bool> = state.get_pin_toggled();
    let hw_sig: Signal<bool> = state.get_hardware_accel();
    let terms_sig: Signal<bool> = state.get_agree_terms();
    let radio_sig: Signal<usize> = state.get_radio_index();
    let density_sig: Signal<usize> = Signal::new(1);
    let radio_options: Vec<String> = vec![
        FORMS_RADIO_SW.to_string(),
        FORMS_RADIO_HW.to_string(),
        FORMS_RADIO_HYBRID.to_string(),
    ];
    let segmented_options: Vec<String> = vec![
        FORMS_SEG_COMPACT.to_string(),
        FORMS_SEG_STANDARD.to_string(),
        FORMS_SEG_COMFORTABLE.to_string(),
    ];
    let toggles_summary = move || -> String {
        format!(
            "Slider: {:.0}% | Pinned: {} | GPU: {} | Telemetry: {} | Radio: #{} | Density: #{}",
            slider_val.get(),
            pin_sig.get(),
            hw_sig.get(),
            terms_sig.get(),
            radio_sig.get(),
            density_sig.get()
        )
    };
    let column_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: FORMS_TOGGLES_TITLE.to_string()
            tokens: tokens
            subtitle: FORMS_TOGGLES_SUB
            column {
                style: column_quaternary_style
                EuvSlider {
                    value: slider_val
                    min: 0.0
                    max: 100.0
                    tokens: tokens
                }
                row {
                    style: c_action_row()
                    EuvToggle {
                        pressed: pin_sig
                        label: FORMS_PIN_LABEL.to_string()
                        tokens: tokens
                    }
                }
                EuvSwitch {
                    checked: hw_sig
                    label: FORMS_SWITCH_HW_LABEL.to_string()
                    tokens: tokens
                }
                EuvCheckbox {
                    checked: terms_sig
                    label: FORMS_CHECKBOX_TERMS_LABEL.to_string()
                    tokens: tokens
                }
                EuvRadioGroup {
                    options: radio_options
                    selected: radio_sig
                    tokens: tokens
                }
                EuvSegmented {
                    options: segmented_options
                    selected: density_sig
                    tokens: tokens
                }
                text {
                    style: text_quaternary_style
                    { toggles_summary }
                }
            }
        }
    }
}

/// Mounts the Dropdowns, Combobox & Date Picker card showcasing unified full-width triggers with 1:1 popup width matching.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_forms_selectors_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let select_idx: Signal<usize> = state.get_select_index();
    let combo_idx: Signal<usize> = state.get_lab_combobox_selected();
    let date_day: Signal<u32> = state.get_lab_date_day();
    let native_idx: Signal<usize> = state.get_lab_native_select_idx();
    let select_options: Vec<String> = vec![
        FORMS_SELECT_METAL.to_string(),
        FORMS_SELECT_VULKAN.to_string(),
        FORMS_SELECT_DX12.to_string(),
        FORMS_SELECT_WEBGPU.to_string(),
    ];
    let combo_options: Vec<String> = vec![
        FORMS_COMBO_RUST.to_string(),
        FORMS_COMBO_WASM.to_string(),
        FORMS_COMBO_ANDROID.to_string(),
        FORMS_COMBO_IOS.to_string(),
        FORMS_COMBO_MACOS.to_string(),
    ];
    let native_options: Vec<String> = vec![
        FORMS_HZ_60.to_string(),
        FORMS_HZ_120.to_string(),
        FORMS_HZ_240.to_string(),
        FORMS_HZ_360.to_string(),
    ];
    let selector_summary = move || -> String {
        format!(
            "API: #{} | Framework: #{} | Day: {} | Refresh: #{}",
            select_idx.get(),
            combo_idx.get(),
            date_day.get(),
            native_idx.get()
        )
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
            title: FORMS_SELECTORS_TITLE.to_string()
            tokens: tokens
            subtitle: FORMS_SELECTORS_SUB
            column {
                style: column_tertiary_style
                EuvSelect {
                    options: select_options
                    selected: select_idx
                    open: state.get_select_open()
                    tokens: tokens
                }
                EuvCombobox {
                    options: combo_options
                    selected: combo_idx
                    open: state.get_lab_combobox_open()
                    tokens: tokens
                    query: state.get_lab_combobox_query()
                    placeholder: FORMS_COMBO_PLACEHOLDER
                }
                EuvDatePicker {
                    month_label: LABEL_CALENDAR_MONTH.to_string()
                    selected_day: date_day
                    open: state.get_lab_date_open()
                    tokens: tokens
                }
                EuvNativeSelect {
                    options: native_options
                    selected: native_idx
                    tokens: tokens
                }
                text {
                    style: text_tertiary_style
                    { selector_summary }
                }
            }
        }
    }
}

/// Mounts the Numeric, OTP, Tags & Rating card combining `EuvNumberInput`, `EuvRating`, `EuvInputOtp`, and `EuvTagInput`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_forms_structured_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let stepper: Signal<i64> = state.get_stepper_value();
    let rating: Signal<usize> = state.get_rating_value();
    let otp_code: Signal<String> = state.get_otp_code();
    let tag_items: Signal<Vec<String>> = state.get_tag_items();
    let structured_summary = move || -> String {
        format!(
            "Stepper: {} | Stars: {}/5 | OTP: {} | Tags: {}",
            stepper.get(),
            rating.get(),
            otp_code.get(),
            tag_items.get().len()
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
            title: FORMS_STRUCTURED_TITLE.to_string()
            tokens: tokens
            subtitle: FORMS_STRUCTURED_SUB
            column {
                style: column_secondary_style
                row {
                    style: c_action_row()
                    EuvNumberInput {
                        value: stepper
                        tokens: tokens
                        range(0, 20)
                        step: 1
                    }
                    EuvRating {
                        value: rating
                        max_stars: 5
                        tokens: tokens
                    }
                }
                EuvInputOtp {
                    value: otp_code
                    length: 6
                    tokens: tokens
                }
                EuvTagInput {
                    tags: tag_items
                    tokens: tokens
                    placeholder: FORMS_TAG_PLACEHOLDER
                }
                text {
                    style: text_secondary_style
                    { structured_summary }
                }
            }
        }
    }
}

/// Mounts the Color & Time Pickers card hosting `EuvColorPicker` and `EuvTimePicker`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_forms_pickers_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let picker_color: Signal<Color> = state.get_picker_color();
    let picker_time: Signal<(u8, u8)> = state.get_picker_time();
    let picker_summary = move || -> String {
        let color_value: Color = picker_color.get();
        let (hh, mm): (u8, u8) = picker_time.get();
        format!(
            "Color: #{:02X}{:02X}{:02X} | Time: {:02}:{:02}",
            color_value.get_red(),
            color_value.get_green(),
            color_value.get_blue(),
            hh,
            mm
        )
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
            title: FORMS_PICKERS_TITLE.to_string()
            tokens: tokens
            subtitle: FORMS_PICKERS_SUB
            column {
                style: column_style
                EuvColorPicker {
                    value: picker_color
                    tokens: tokens
                }
                EuvTimePicker {
                    value: picker_time
                    tokens: tokens
                }
                text {
                    style: text_style
                    { picker_summary }
                }
            }
        }
    }
}

/// Mounts the full-width responsive Forms & Input Controls showcase covering text fields, validation, toggles, sliders, full-width dropdowns, OTP, tags, and pickers.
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
    let cards: Vec<NodeId> = vec![
        mount_forms_text_card(state, tokens),
        mount_forms_toggles_card(state, tokens),
        mount_forms_selectors_card(state, tokens),
        mount_forms_structured_card(state, tokens),
        mount_forms_pickers_card(state, tokens),
    ];
    let grid: NodeId = mount_responsive_grid(cards, 2);
    view! {
        EuvPage {
            title: FORMS_TITLE.to_string()
            subtitle: FORMS_SUBTITLE.to_string()
            tokens: tokens
            { grid }
        }
    }
}
