use super::*;

/// Ergonomic constructors and inspection helpers for `EuvPropertyField`.
impl EuvPropertyField {
    /// Creates a boolean toggle property field.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Property label convertible into `String`.
    /// - `Signal<bool>` - Controlled boolean value signal.
    ///
    /// # Returns
    ///
    /// - `Self` - `EuvPropertyField::Bool` variant.
    #[must_use]
    pub fn bool_field<TextValue>(label: TextValue, value: Signal<bool>) -> Self
    where
        TextValue: Into<String>,
    {
        Self::Bool {
            label: label.into(),
            value,
        }
    }

    /// Creates a bounded integer stepper property field.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Property label convertible into `String`.
    /// - `Signal<i64>` - Controlled integer value signal.
    /// - `Option<i64>` - Optional inclusive minimum bound.
    /// - `Option<i64>` - Optional inclusive maximum bound.
    /// - `i64` - Increment step size (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - `EuvPropertyField::Number` variant.
    #[must_use]
    pub fn number_field<TextValue>(
        label: TextValue,
        value: Signal<i64>,
        min: Option<i64>,
        max: Option<i64>,
        step: i64,
    ) -> Self
    where
        TextValue: Into<String>,
    {
        Self::Number {
            label: label.into(),
            value,
            min,
            max,
            step: step.max(1),
        }
    }

    /// Creates a continuous numeric slider property field with optional unit suffix.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Property label convertible into `String`.
    /// - `Signal<f32>` - Controlled float value signal.
    /// - `f32` - Minimum slider bound.
    /// - `f32` - Maximum slider bound.
    /// - `UnitValue` - Display unit suffix convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - `EuvPropertyField::Slider` variant.
    #[must_use]
    pub fn slider_field<TextValue, UnitValue>(
        label: TextValue,
        value: Signal<f32>,
        min: f32,
        max: f32,
        unit: UnitValue,
    ) -> Self
    where
        TextValue: Into<String>,
        UnitValue: Into<String>,
    {
        Self::Slider {
            label: label.into(),
            value,
            min,
            max,
            unit: unit.into(),
        }
    }

    /// Creates an editable text property field.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Property label convertible into `String`.
    /// - `Signal<String>` - Controlled text value signal.
    /// - `PlaceholderValue` - Placeholder prompt convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - `EuvPropertyField::Text` variant.
    #[must_use]
    pub fn text_field<TextValue, PlaceholderValue>(
        label: TextValue,
        value: Signal<String>,
        placeholder: PlaceholderValue,
    ) -> Self
    where
        TextValue: Into<String>,
        PlaceholderValue: Into<String>,
    {
        Self::Text {
            label: label.into(),
            value,
            placeholder: placeholder.into(),
        }
    }

    /// Creates an enumerated option selector property field.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Property label convertible into `String`.
    /// - `Vec<String>` - Ordered option labels.
    /// - `Signal<usize>` - Controlled selected index signal.
    ///
    /// # Returns
    ///
    /// - `Self` - `EuvPropertyField::Enum` variant.
    #[must_use]
    pub fn enum_field<TextValue>(
        label: TextValue,
        options: Vec<String>,
        selected: Signal<usize>,
    ) -> Self
    where
        TextValue: Into<String>,
    {
        Self::Enum {
            label: label.into(),
            options,
            selected,
        }
    }

    /// Creates a color picker property field.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Property label convertible into `String`.
    /// - `Signal<Color>` - Controlled color value signal.
    /// - `Vec<Color>` - Optional custom swatch presets.
    ///
    /// # Returns
    ///
    /// - `Self` - `EuvPropertyField::Color` variant.
    #[must_use]
    pub fn color_field<TextValue>(
        label: TextValue,
        value: Signal<Color>,
        presets: Vec<Color>,
    ) -> Self
    where
        TextValue: Into<String>,
    {
        Self::Color {
            label: label.into(),
            value,
            presets,
        }
    }

    /// Creates a read-only diagnostic property field.
    ///
    /// # Arguments
    ///
    /// - `LabelValue` - Property label convertible into `String`.
    /// - `ValText` - Read-only formatted value convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - `EuvPropertyField::ReadOnly` variant.
    #[must_use]
    pub fn read_only<LabelValue, ValText>(label: LabelValue, value: ValText) -> Self
    where
        LabelValue: Into<String>,
        ValText: Into<String>,
    {
        Self::ReadOnly {
            label: label.into(),
            value: value.into(),
        }
    }

    /// Returns the display label associated with this property field.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Property field reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Property label slice.
    #[must_use]
    pub fn label(&self) -> &str {
        match self {
            Self::Bool { label, .. }
            | Self::Number { label, .. }
            | Self::Slider { label, .. }
            | Self::Text { label, .. }
            | Self::Enum { label, .. }
            | Self::Color { label, .. }
            | Self::ReadOnly { label, .. } => label.as_str(),
        }
    }
}

/// Fluent category builders for `EuvPropertyGroup`.
impl EuvPropertyGroup {
    /// Appends a single typed property field to this group.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source property group.
    /// - `EuvPropertyField` - Property field to append.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated property group.
    #[must_use]
    pub fn field(mut self, field: EuvPropertyField) -> Self {
        self.get_mut_fields().push(field);
        self
    }

    /// Replaces the fields belonging to this group.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source property group.
    /// - `Vec<EuvPropertyField>` - Ordered property fields.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated property group.
    #[must_use]
    pub fn fields(mut self, fields: Vec<EuvPropertyField>) -> Self {
        self.set_fields(fields);
        self
    }

    /// Sets whether this property group starts collapsed.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source property group.
    /// - `bool` - Initial collapsed flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated property group.
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.set_collapsed(collapsed);
        self
    }

    /// Binds a controlled reactive open state signal to this property group.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source property group.
    /// - `Signal<bool>` - Controlled expanded state signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated property group.
    #[must_use]
    pub fn open_signal(mut self, signal: Signal<bool>) -> Self {
        self.set_open_signal(Some(signal));
        self
    }

    /// Returns the optional controlled open state signal safely without panicking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Property group reference.
    ///
    /// # Returns
    ///
    /// - `Option<Signal<bool>>` - Controlled open signal if bound.
    #[must_use]
    pub fn open_signal_value(&self) -> Option<Signal<bool>> {
        let Self { open_signal, .. } = self;
        *open_signal
    }
}

/// Group builders and color helpers for `EuvPropertyInspector`.
impl EuvPropertyInspector {
    /// Appends a categorized property group to the inspector.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source property inspector.
    /// - `EuvPropertyGroup` - Category group to append.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated property inspector.
    #[must_use]
    pub fn group(mut self, group: EuvPropertyGroup) -> Self {
        self.get_mut_groups().push(group);
        self
    }

    /// Resolves `(bg, fg, border)` colors for a collapsible group header with strict hover-invariant text and border.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the pointer is hovering the header.
    /// - `bool` - Whether the pointer is pressing the header.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired contrast-safe colors for the header button.
    #[must_use]
    pub fn group_header_colors(
        palette: ThemePalette,
        hovered: bool,
        pressed: bool,
    ) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::GhostSurface, false, hovered, pressed)
    }
}

/// Component rendering implementation for [`EuvPropertyInspector`].
impl EuvPropertyInspector {
    /// Renders `EuvPropertyInspector` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Property inspector descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted property inspector root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let group_ov: Option<Style> = parts.get(EuvUiPart::Group);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let body_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Content),
            parts.get(EuvUiPart::Body),
        );
        let label_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let Self { title, groups, .. } = self;
        let heading: String = if title.trim().is_empty() {
            INSPECTOR_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let mut group_open_sigs: Vec<Signal<bool>> = Vec::with_capacity(groups.len());
        let mut group_nodes: Vec<NodeId> = Vec::with_capacity(groups.len());
        for group in groups.iter() {
            let open_sig: Signal<bool> = group
                .open_signal_value()
                .unwrap_or_else(|| Signal::new(!group.get_collapsed()));
            group_open_sigs.push(open_sig);
            let hovered: Signal<bool> = Signal::new(false);
            let pressed: Signal<bool> = Signal::new(false);
            let on_enter = move |_: &Event| {
                let _: bool = hovered.set_if_changed(true);
            };
            let on_leave = move |_: &Event| {
                let _: bool = hovered.set_if_changed(false);
                let _: bool = pressed.set_if_changed(false);
            };
            let on_down = move |_: &Event| {
                let _: bool = pressed.set_if_changed(true);
            };
            let on_up = move |_: &Event| {
                let _: bool = pressed.set_if_changed(false);
            };
            let on_toggle = move |_: &Event| {
                let _: bool = open_sig.set_if_changed(!open_sig.get_untracked());
            };
            let grp_header_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let geo: ThemeGeometry = live.get_geometry();
                let surf: SurfaceColors =
                    Self::group_header_colors(live.get_palette(), hovered.get(), pressed.get());
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Width::Size(Length::Percent(100.0))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Padding(Edges::symmetric(SPACE_SM, SPACE_SM))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Radius(Length::Number(geo.get_radius_sm()))
                    Paint::Background(surf.get_bg())
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(header_ov)
            };
            let grp_mark_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let surf: SurfaceColors =
                    Self::group_header_colors(live.get_palette(), false, false);
                style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(surf.get_fg())
                }
            };
            let grp_title_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let surf: SurfaceColors =
                    Self::group_header_colors(live.get_palette(), false, false);
                style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(surf.get_fg())
                }
            };
            let grp_mark_text = move || -> String {
                if open_sig.get() {
                    INSPECTOR_GROUP_OPEN_MARK.to_string()
                } else {
                    INSPECTOR_GROUP_CLOSED_MARK.to_string()
                }
            };
            let grp_body_style = move || -> Style {
                let is_open: bool = open_sig.get();
                style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_SM, SPACE_SM))
                    Space::Gap(Length::Number(SPACE_SM))
                    Layout::Display(if is_open { Display::Flex } else { Display::None })
                }
                .with_overrides(body_ov)
            };
            let mut field_nodes: Vec<NodeId> = Vec::with_capacity(group.get_fields().len());
            for field in group.get_fields().iter() {
                let field_label: String = field.label().to_string();
                let lbl_style = move || -> Style {
                    let live: ThemeTokens = use_live_tokens(base_tokens);
                    style! {
                        Text::Size(Length::Number(12.5))
                        Text::Weight(FontWeight::Medium)
                        Text::Color(live.get_palette().get_muted_foreground())
                    }
                    .with_overrides(label_ov)
                };
                let field_block_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_XS))
                };
                let control_node: NodeId = match field {
                    EuvPropertyField::Bool { label, value } => view! {
                        EuvSwitch {
                            checked: *value
                            label: label.clone()
                            tokens: base_tokens
                        }
                    },
                    EuvPropertyField::Number {
                        value,
                        min,
                        max,
                        step,
                        ..
                    } => {
                        let mut num_input: EuvNumberInput =
                            EuvNumberInput::new(*value, base_tokens).step((*step).max(1));
                        if let (Some(lo), Some(hi)) = (*min, *max) {
                            num_input = num_input.range(lo, hi);
                        } else if let Some(lo) = *min {
                            num_input = num_input.range(lo, i64::MAX / 2);
                        } else if let Some(hi) = *max {
                            num_input = num_input.range(i64::MIN / 2, hi);
                        }
                        num_input.render()
                    }
                    EuvPropertyField::Slider {
                        value,
                        min,
                        max,
                        unit,
                        ..
                    } => {
                        let sig_v: Signal<f32> = *value;
                        let unit_owned: String = unit.clone();
                        let readout_txt = move || -> String {
                            let val: f32 = sig_v.get();
                            if unit_owned.is_empty() {
                                format!("{val:.2}")
                            } else {
                                format!("{val:.2} {unit_owned}")
                            }
                        };
                        let readout_style = move || -> Style {
                            let live: ThemeTokens = use_live_tokens(base_tokens);
                            style! {
                                Text::Size(Length::Number(12.0))
                                Text::Family(FontFamily::Monospace)
                                Text::Color(live.get_palette().surface(SurfaceRole::Card).get_fg())
                            }
                        };
                        let header_row_st: Style = style! {
                            Flex::Direction(FlexDirection::Row)
                            Width::Size(Length::Percent(100.0))
                            Flex::JustifyContent(JustifyContent::SpaceBetween)
                            Flex::AlignItems(AlignItems::Center)
                        };
                        let slider_wrap_st: Style = style! {
                            Flex::Direction(FlexDirection::Column)
                            Width::Size(Length::Percent(100.0))
                            Space::Gap(Length::Number(SPACE_XS))
                        };
                        let lbl_copy: String = field_label.clone();
                        view! {
                            column {
                                style: slider_wrap_st
                                row {
                                    style: header_row_st
                                    text {
                                        bind_style: lbl_style
                                        { lbl_copy }
                                    }
                                    text {
                                        bind_style: readout_style
                                        { readout_txt }
                                    }
                                }
                                EuvSlider {
                                    value: *value
                                    min: *min
                                    max: *max
                                    tokens: base_tokens
                                }
                            }
                        }
                    }
                    EuvPropertyField::Text {
                        value, placeholder, ..
                    } => view! {
                        EuvInput {
                            value: *value
                            placeholder: placeholder.clone()
                            tokens: base_tokens
                        }
                    },
                    EuvPropertyField::Enum {
                        options, selected, ..
                    } => {
                        if options.len() <= INSPECTOR_ENUM_SEGMENT_LIMIT {
                            view! {
                                EuvSegmented {
                                    options: options.clone()
                                    selected: *selected
                                    tokens: base_tokens
                                }
                            }
                        } else {
                            let open_dd: Signal<bool> = Signal::new(false);
                            view! {
                                EuvSelect {
                                    options: options.clone()
                                    selected: *selected
                                    open: open_dd
                                    tokens: base_tokens
                                }
                            }
                        }
                    }
                    EuvPropertyField::Color { value, presets, .. } => {
                        let mut picker: EuvColorPicker = EuvColorPicker::new(*value, base_tokens);
                        if !presets.is_empty() {
                            picker = picker.presets(presets.clone());
                        }
                        picker.render()
                    }
                    EuvPropertyField::ReadOnly { value, .. } => {
                        let ro_style = move || -> Style {
                            let live: ThemeTokens = use_live_tokens(base_tokens);
                            let muted_s: SurfaceColors =
                                live.get_palette().surface(SurfaceRole::Muted);
                            style! {
                                Width::Size(Length::Percent(100.0))
                                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                                Paint::Radius(Length::Number(live.get_geometry().get_radius_sm()))
                                Paint::Background(muted_s.get_bg())
                                Text::Size(Length::Number(12.5))
                                Text::Family(FontFamily::Monospace)
                                Text::Color(muted_s.get_fg())
                            }
                        };
                        let val_owned: String = value.clone();
                        view! {
                            text {
                                bind_style: ro_style
                                { val_owned }
                            }
                        }
                    }
                };
                let self_labeled: bool = matches!(
                    field,
                    EuvPropertyField::Bool { .. } | EuvPropertyField::Slider { .. }
                );
                let row_node: NodeId = if self_labeled {
                    control_node
                } else {
                    view! {
                        column {
                            style: field_block_style
                            text {
                                bind_style: lbl_style
                                { field_label }
                            }
                            { control_node }
                        }
                    }
                };
                field_nodes.push(row_node);
            }
            let grp_card_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = live.get_palette();
                let geo: ThemeGeometry = live.get_geometry();
                style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                    Paint::Radius(Length::Number(geo.get_radius_md()))
                    Layout::Overflow(Overflow::Hidden)
                }
                .with_overrides(group_ov)
            };
            let grp_lead_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let grp_title_txt: String = group.get_title().clone();
            let field_count_txt: String = format!("{}", group.get_fields().len());
            let grp_node: NodeId = view! {
                column {
                    bind_style: grp_card_style
                    row {
                        bind_style: grp_header_style
                        role: A11yRole::Button
                        a11y_label: INSPECTOR_GROUP_TOGGLE_A11Y.to_string()
                        on_pointer_enter: on_enter
                        on_pointer_leave: on_leave
                        on_pointer_down: on_down
                        on_pointer_up: on_up
                        on_click: on_toggle
                        row {
                            style: grp_lead_style
                            text {
                                bind_style: grp_mark_style
                                { grp_mark_text }
                            }
                            text {
                                bind_style: grp_title_style
                                { grp_title_txt }
                            }
                        }
                        EuvBadge {
                            label: field_count_txt
                            tone: EuvTone::Neutral
                            tokens: base_tokens
                        }
                    }
                    column {
                        bind_style: grp_body_style
                        ..field_nodes
                    }
                }
            };
            group_nodes.push(grp_node);
        }
        let expand_sigs: Vec<Signal<bool>> = group_open_sigs.clone();
        let on_expand_all = move |_: &Event| {
            for sig in expand_sigs.iter() {
                let _: bool = sig.set_if_changed(true);
            }
        };
        let collapse_sigs: Vec<Signal<bool>> = group_open_sigs;
        let on_collapse_all = move |_: &Event| {
            for sig in collapse_sigs.iter() {
                let _: bool = sig.set_if_changed(false);
            }
        };
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_MD))
                Paint::Background(card_s.get_bg())
                Paint::Border(Border::new(geo.get_border_width(), card_s.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_lg()))
            };
            st.with_overrides(opt_style)
        };
        let top_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let head_lead_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let accent_bar_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Number(4.0))
                Height::Min(Length::Number(18.0))
                Flex::AlignSelf(AlignSelf::Stretch)
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(live.get_palette().get_primary())
            }
        };
        let head_txt_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Text::Size(Length::Number(live.get_geometry().get_font_heading()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(live.get_palette().surface(SurfaceRole::Card).get_fg())
            }
            .with_overrides(title_ov)
        };
        let actions_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        }
        .with_overrides(actions_ov);
        let a11y_region: String = heading.clone();
        view! {
            column {
                bind_style: root_style
                role: A11yRole::Region
                a11y_label: a11y_region
                row {
                    style: top_row_style
                    row {
                        style: head_lead_style
                        view {
                            bind_style: accent_bar_style
                        }
                        text {
                            bind_style: head_txt_style
                            role: A11yRole::Heading
                            { heading }
                        }
                    }
                    row {
                        style: actions_row_style
                        EuvButton {
                            label: INSPECTOR_EXPAND_ALL.to_string()
                            variant: EuvButtonVariant::Ghost
                            size: EuvButtonSize::Small
                            tokens: base_tokens
                            on_click: on_expand_all
                        }
                        EuvButton {
                            label: INSPECTOR_COLLAPSE_ALL.to_string()
                            variant: EuvButtonVariant::Ghost
                            size: EuvButtonSize::Small
                            tokens: base_tokens
                            on_click: on_collapse_all
                        }
                    }
                }
                ..group_nodes
            }
        }
    }
}
