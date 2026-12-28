use super::*;

/// Fluent composition helpers for `EuvPageScaffold`.
impl EuvPageScaffold {
    /// Appends a child node to the page body.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source page scaffold.
    /// - `NodeId` - Mounted body child node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated page scaffold.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.get_mut_children().push(child);
        self
    }

    /// Appends a header action node aligned to the trailing header slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source page scaffold.
    /// - `NodeId` - Mounted header action node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated page scaffold.
    #[must_use]
    pub fn header_action(mut self, action: NodeId) -> Self {
        self.get_mut_header_actions().push(action);
        self
    }
    /// Sets the maximum container width in logical pixels (`<= 0.0` expands to 100% fluid width).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source page scaffold.
    /// - `f32` - Maximum width in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated page scaffold.
    #[must_use]
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.set_max_width(Some(max_width));
        self
    }

    /// Sets the vertical spacing gap between page sections in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source page scaffold.
    /// - `f32` - Inter-section gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated page scaffold.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.set_gap(Some(gap));
        self
    }
}

/// Component rendering implementation for [`EuvPageScaffold`].
impl EuvPageScaffold {
    /// Renders `EuvPageScaffold` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page scaffold descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root page scaffold node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let eyebrow_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let indicator_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let subtitle_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        let badge_ov: Option<Style> = parts.get(EuvUiPart::Badge);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let body_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Content),
            parts.get(EuvUiPart::Body),
        );
        let bp_sig: Signal<Breakpoint> = use_breakpoint();
        let Self {
            title,
            subtitle,
            eyebrow,
            badge,
            header_actions,
            max_width,
            gap,
            children,
            ..
        } = self;
        let max_width_val: f32 = max_width.unwrap_or(CONTENT_MAX_WIDTH);
        let gap_val: f32 = gap.unwrap_or(SPACE_LG).max(0.0);
        let title_owned: String = title.clone();
        let subtitle_owned: String = subtitle.clone();
        let eyebrow_owned: String = eyebrow.clone();
        let badge_owned: String = badge.clone();
        let actions_vec: Vec<NodeId> = header_actions.clone();
        let children_vec: Vec<NodeId> = children.clone();
        let has_eyebrow: bool = !eyebrow_owned.trim().is_empty();
        let has_badge: bool = !badge_owned.trim().is_empty();
        let has_subtitle: bool = !subtitle_owned.trim().is_empty();
        let has_actions: bool = !actions_vec.is_empty();
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pad: Edges = scaffold_responsive_padding(bp_sig.get());
            let mut st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(pad)
                Space::Gap(Length::Number(gap_val))
                Text::Color(live.get_palette().surface(SurfaceRole::Background).get_fg())
            };
            if max_width_val.is_finite() && max_width_val > 0.0 {
                let _: &mut LayoutStyle = st
                    .get_mut_layout()
                    .set_max_width(Length::Number(max_width_val));
            }
            st.with_overrides(opt_style)
        };
        let header_wrap_style = move || -> Style {
            let compact: bool = bp_sig.get().is_compact();
            let mut st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
                Space::Padding(Edges::new(0.0, 0.0, SPACE_SM, 0.0))
            };
            let lay: &mut LayoutStyle = st.get_mut_layout();
            if compact {
                let _: &mut LayoutStyle = lay
                    .set_flex_direction(FlexDirection::Column)
                    .set_align_items(AlignItems::Stretch);
            } else {
                let _: &mut LayoutStyle = lay
                    .set_flex_direction(FlexDirection::Row)
                    .set_justify_content(JustifyContent::SpaceBetween)
                    .set_align_items(AlignItems::Start);
            }
            st.with_overrides(header_ov)
        };
        let title_col_style = move || -> Style {
            let compact: bool = bp_sig.get().is_compact();
            let mut st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let lay: &mut LayoutStyle = st.get_mut_layout();
            if compact {
                let _: &mut LayoutStyle = lay
                    .set_width(Length::Percent(100.0))
                    .set_flex_grow(0.0)
                    .set_flex_shrink(0.0);
            } else {
                let _: &mut LayoutStyle = lay.set_flex_grow(1.0).set_flex_shrink(1.0);
            }
            st
        };
        let eyebrow_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(live.get_palette().get_primary())
            }
            .with_overrides(eyebrow_ov)
        };
        let heading_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let accent_bar_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Number(SCAFFOLD_ACCENT_BAR_WIDTH))
                Height::Min(Length::Number(SCAFFOLD_HEADING_BAR_MIN_HEIGHT))
                Flex::AlignSelf(AlignSelf::Stretch)
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(live.get_palette().get_primary())
            }
            .with_overrides(indicator_ov)
        };
        let title_group_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let title_text_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let bg_s: SurfaceColors = live.get_palette().surface(SurfaceRole::Background);
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Text::Size(Length::Number(live.get_geometry().get_font_title()))
                Text::Weight(FontWeight::Bold)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(bg_s.get_fg())
            }
            .with_overrides(title_ov)
        };
        let subtitle_text_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(live.get_geometry().get_font_body()))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(live.get_palette().get_muted_foreground())
            }
            .with_overrides(subtitle_ov)
        };
        let actions_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(actions_ov);
        let body_col_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(gap_val))
        }
        .with_overrides(body_ov);
        let a11y_title: String = title_owned.clone();
        let a11y_region: String = title_owned.clone();
        let badge_node: Option<NodeId> = if has_badge {
            let mut badge_desc: EuvBadge =
                EuvBadge::new(badge_owned, EuvTone::Primary, base_tokens);
            let _: &mut EuvBadge = badge_desc.set_style(badge_ov);
            Some(badge_desc.mount())
        } else {
            None
        };
        let mut header_nodes: Vec<NodeId> = Vec::with_capacity(3);
        if has_eyebrow {
            let eyebrow_node: NodeId = view! {
                text {
                    bind_style: eyebrow_style
                    { eyebrow_owned }
                }
            };
            header_nodes.push(eyebrow_node);
        }
        let heading_row_node: NodeId = view! {
            row {
                style: heading_row_style
                view {
                    bind_style: accent_bar_style
                }
                row {
                    style: title_group_style
                    text {
                        bind_style: title_text_style
                        role: A11yRole::Heading
                        a11y_label: a11y_title
                        { title_owned }
                    }
                    if let Some(badge_el) = badge_node {
                        { badge_el }
                    }
                }
            }
        };
        header_nodes.push(heading_row_node);
        if has_subtitle {
            let sub_node: NodeId = view! {
                text {
                    bind_style: subtitle_text_style
                    { subtitle_owned }
                }
            };
            header_nodes.push(sub_node);
        }
        let actions_slot: Option<NodeId> = if has_actions {
            Some(view! {
                row {
                    style: actions_row_style
                    ..actions_vec
                }
            })
        } else {
            None
        };
        view! {
            column {
                bind_style: root_style
                role: A11yRole::Region
                a11y_label: a11y_region
                view {
                    bind_style: header_wrap_style
                    column {
                        bind_style: title_col_style
                        ..header_nodes
                    }
                    if let Some(actions_el) = actions_slot {
                        { actions_el }
                    }
                }
                column {
                    style: body_col_style
                    ..children_vec
                }
            }
        }
    }
}

/// Fluent builders for `EuvSection`.
impl EuvSection {
    /// Appends a child node to the section body.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source section.
    /// - `NodeId` - Mounted child node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated section.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.get_mut_children().push(child);
        self
    }

    /// Appends a trailing action node beside the section heading.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source section.
    /// - `NodeId` - Mounted trailing action node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated section.
    #[must_use]
    pub fn trailing_action(mut self, action: NodeId) -> Self {
        self.get_mut_trailing_actions().push(action);
        self
    }

    /// Binds a controlled reactive expanded state signal for collapsible sections.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source section.
    /// - `Signal<bool>` - Controlled expanded state signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated section.
    #[must_use]
    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.set_open(Some(open));
        self
    }

    /// Resolves `(bg, fg, border)` for the collapsible section toggle button with strict hover-invariant text and border.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the pointer is hovering the toggle.
    /// - `bool` - Whether the pointer is actively pressing the toggle.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired contrast-safe colors for the toggle button.
    #[must_use]
    pub fn toggle_colors(palette: ThemePalette, hovered: bool, pressed: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::GhostSurface, false, hovered, pressed)
    }
}

/// Component rendering implementation for [`EuvSection`].
impl EuvSection {
    /// Renders `EuvSection` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Section descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted section root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let indicator_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let subtitle_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let label_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let body_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Content),
            parts.get(EuvUiPart::Body),
        );
        let collapsible: bool = self.get_collapsible();
        let Self {
            title,
            subtitle,
            trailing_actions,
            open,
            children,
            ..
        } = self;
        let open_sig: Signal<bool> = open.unwrap_or_else(|| Signal::new(true));
        let title_owned: String = title.clone();
        let subtitle_owned: String = subtitle.clone();
        let trailing_vec: Vec<NodeId> = trailing_actions.clone();
        let children_vec: Vec<NodeId> = children.clone();
        let has_subtitle: bool = !subtitle_owned.trim().is_empty();
        let hovered: Signal<bool> = Signal::new(false);
        let pressed: Signal<bool> = Signal::new(false);
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_LG))
                Space::Gap(Length::Number(SPACE_MD))
                Paint::Background(card_s.get_bg())
                Paint::Border(Border::new(geo.get_border_width(), card_s.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_lg()))
            };
            st.with_overrides(opt_style)
        };
        let header_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        }
        .with_overrides(header_ov);
        let heading_lead_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(SECTION_HEADING_LEAD_MIN_WIDTH))
            Width::Max(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let accent_bar_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Number(SCAFFOLD_ACCENT_BAR_WIDTH))
                Height::Min(Length::Number(SECTION_HEADING_BAR_MIN_HEIGHT))
                Flex::AlignSelf(AlignSelf::Stretch)
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(live.get_palette().get_primary())
            }
            .with_overrides(indicator_ov)
        };
        let title_stack_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(SPACE_XS))
        };
        let title_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let card_s: SurfaceColors = live.get_palette().surface(SurfaceRole::Card);
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Text::Size(Length::Number(live.get_geometry().get_font_heading()))
                Text::Weight(FontWeight::SemiBold)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(card_s.get_fg())
            }
            .with_overrides(title_ov)
        };
        let subtitle_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(live.get_palette().get_muted_foreground())
            }
            .with_overrides(subtitle_ov)
        };
        let trailing_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Width::Max(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(actions_ov);
        let toggle_btn_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let geo: ThemeGeometry = live.get_geometry();
            let surface: SurfaceColors =
                Self::toggle_colors(live.get_palette(), hovered.get(), pressed.get());
            style! {
                Flex::Direction(FlexDirection::Row)
                Height::Size(Length::Number(geo.get_control_sm()))
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Paint::Radius(Length::Number(geo.get_radius_sm()))
                Paint::Background(surface.get_bg())
                Paint::Border(Border::new(0.0, surface.get_border()))
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(trigger_ov)
        };
        let toggle_text_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let surface: SurfaceColors = Self::toggle_colors(live.get_palette(), false, false);
            style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(surface.get_fg())
            }
            .with_overrides(label_ov)
        };
        let toggle_label = move || -> String {
            if open_sig.get() {
                SECTION_LABEL_COLLAPSE.to_string()
            } else {
                SECTION_LABEL_EXPAND.to_string()
            }
        };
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
            let next_open: bool = !open_sig.get_untracked();
            let _: bool = open_sig.set_if_changed(next_open);
        };
        let body_style = move || -> Style {
            let visible: bool = !collapsible || open_sig.get();
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
                Layout::Display(if visible { Display::Flex } else { Display::None })
            }
            .with_overrides(body_ov)
        };
        let toggle_node: Option<NodeId> = if collapsible {
            Some(view! {
                row {
                    bind_style: toggle_btn_style
                    role: A11yRole::Button
                    a11y_label: SECTION_TOGGLE_A11Y_LABEL.to_string()
                    on_pointer_enter: on_enter
                    on_pointer_leave: on_leave
                    on_pointer_down: on_down
                    on_pointer_up: on_up
                    on_click: on_toggle
                    text {
                        bind_style: toggle_text_style
                        { toggle_label }
                    }
                }
            })
        } else {
            None
        };
        let mut right_items: Vec<NodeId> = trailing_vec;
        if let Some(toggle_el) = toggle_node {
            right_items.push(toggle_el);
        }
        let has_right: bool = !right_items.is_empty();
        let a11y_region: String = title_owned.clone();
        let a11y_heading: String = title_owned.clone();
        let subtitle_node: Option<NodeId> = if has_subtitle {
            Some(view! {
                text {
                    bind_style: subtitle_style
                    { subtitle_owned }
                }
            })
        } else {
            None
        };
        view! {
            column {
                bind_style: root_style
                role: A11yRole::Region
                a11y_label: a11y_region
                row {
                    style: header_row_style
                    row {
                        style: heading_lead_style
                        view {
                            bind_style: accent_bar_style
                        }
                        column {
                            style: title_stack_style
                            text {
                                bind_style: title_style
                                role: A11yRole::Heading
                                a11y_label: a11y_heading
                                { title_owned }
                            }
                            if let Some(sub_el) = subtitle_node {
                                { sub_el }
                            }
                        }
                    }
                    if has_right {
                        row {
                            style: trailing_style
                            ..right_items
                        }
                    }
                }
                column {
                    bind_style: body_style
                    ..children_vec
                }
            }
        }
    }
}

/// Divider builder for `EuvSettingRow`.
impl EuvSettingRow {
    /// Enables or disables the bottom hairline divider beneath the setting row.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source setting row.
    /// - `bool` - Whether the divider is rendered.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated setting row.
    #[must_use]
    pub fn divider(mut self, divider: bool) -> Self {
        self.set_divider(Some(divider));
        self
    }
}

/// Component rendering implementation for [`EuvSettingRow`].
impl EuvSettingRow {
    /// Renders `EuvSettingRow` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Setting row descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted setting row root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let row_ov: Option<Style> = parts.get(EuvUiPart::Row);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let desc_ov: Option<Style> = parts.get(EuvUiPart::Description);
        let trailing_ov: Option<Style> = parts.get(EuvUiPart::Trailing);
        let divider_ov: Option<Style> = parts.get(EuvUiPart::Divider);
        let control_node: NodeId = self.get_control();
        let bp_sig: Signal<Breakpoint> = use_breakpoint();
        let Self {
            title,
            description,
            divider,
            ..
        } = self;
        let show_divider: bool = divider.unwrap_or(true);
        let title_owned: String = title.clone();
        let desc_owned: String = description.clone();
        let has_desc: bool = !desc_owned.trim().is_empty();
        let a11y_label_val: String = title_owned.clone();
        let wrapper_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let card_s: SurfaceColors = live.get_palette().surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Text::Color(card_s.get_fg())
            };
            st.with_overrides(opt_style)
        };
        let row_style = move || -> Style {
            let compact: bool = bp_sig.get().is_compact();
            let mut st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(SPACE_SM, 0.0))
                Space::Gap(Length::Number(SPACE_MD))
            };
            let lay: &mut LayoutStyle = st.get_mut_layout();
            if compact {
                let _: &mut LayoutStyle = lay
                    .set_flex_direction(FlexDirection::Column)
                    .set_align_items(AlignItems::Stretch);
            } else {
                let _: &mut LayoutStyle = lay
                    .set_flex_direction(FlexDirection::Row)
                    .set_justify_content(JustifyContent::SpaceBetween)
                    .set_align_items(AlignItems::Center);
            }
            st.with_overrides(row_ov)
        };
        let copy_col_style = move || -> Style {
            let compact: bool = bp_sig.get().is_compact();
            let mut st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let lay: &mut LayoutStyle = st.get_mut_layout();
            if compact {
                let _: &mut LayoutStyle = lay
                    .set_width(Length::Percent(100.0))
                    .set_flex_grow(0.0)
                    .set_flex_shrink(0.0);
            } else {
                let _: &mut LayoutStyle = lay.set_flex_grow(1.0).set_flex_shrink(1.0);
            }
            st
        };
        let title_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let card_s: SurfaceColors = live.get_palette().surface(SurfaceRole::Card);
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(live.get_geometry().get_font_body()))
                Text::Weight(FontWeight::Medium)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(card_s.get_fg())
            }
            .with_overrides(title_ov)
        };
        let desc_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.5))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(live.get_palette().get_muted_foreground())
            }
            .with_overrides(desc_ov)
        };
        let control_wrap_style = move || -> Style {
            let compact: bool = bp_sig.get().is_compact();
            let mut st: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::Shrink(FlexFactor::None)
            };
            let lay: &mut LayoutStyle = st.get_mut_layout();
            if compact {
                let _: &mut LayoutStyle = lay
                    .set_width(Length::Percent(100.0))
                    .set_justify_content(JustifyContent::Start);
            } else {
                let _: &mut LayoutStyle = lay
                    .set_min_width(Length::Number(SETTING_ROW_MIN_CONTROL_WIDTH))
                    .set_max_width(Length::Percent(SETTING_ROW_MAX_CONTROL_PERCENT))
                    .set_justify_content(JustifyContent::End);
            }
            st.with_overrides(trailing_ov)
        };
        let divider_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(live.get_geometry().get_border_width().max(1.0)))
                Paint::Background(live.get_palette().get_border())
            }
            .with_overrides(divider_ov)
        };
        let desc_node: Option<NodeId> = if has_desc {
            Some(view! {
                text {
                    bind_style: desc_style
                    { desc_owned }
                }
            })
        } else {
            None
        };
        let divider_node: Option<NodeId> = if show_divider {
            Some(view! {
                view {
                    bind_style: divider_style
                }
            })
        } else {
            None
        };
        view! {
            column {
                bind_style: wrapper_style
                role: A11yRole::Group
                a11y_label: a11y_label_val
                view {
                    bind_style: row_style
                    column {
                        bind_style: copy_col_style
                        text {
                            bind_style: title_style
                            { title_owned }
                        }
                        if let Some(desc_el) = desc_node {
                            { desc_el }
                        }
                    }
                    row {
                        bind_style: control_wrap_style
                        { control_node }
                    }
                }
                if let Some(div_el) = divider_node {
                    { div_el }
                }
            }
        }
    }
}

/// Fluent builders and layout helpers for `EuvGameViewportFrame`.
impl EuvGameViewportFrame {
    /// Attaches an optional top toolbar node above the stage canvas.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport frame.
    /// - `NodeId` - Mounted toolbar node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport frame.
    #[must_use]
    pub fn toolbar(mut self, node: NodeId) -> Self {
        self.set_toolbar(Some(node));
        self
    }

    /// Attaches an optional bottom telemetry bar node below the stage canvas.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport frame.
    /// - `NodeId` - Mounted telemetry bar node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport frame.
    #[must_use]
    pub fn telemetry_bar(mut self, node: NodeId) -> Self {
        self.set_telemetry_bar(Some(node));
        self
    }

    /// Binds a controlled reactive fullscreen boolean signal synchronized with `EuvOverlayStack` and Escape dismissal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source viewport frame.
    /// - `Signal<bool>` - Controlled fullscreen toggle signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport frame.
    #[must_use]
    pub fn fullscreen_sig(mut self, signal: Signal<bool>) -> Self {
        self.set_fullscreen_sig(Some(signal));
        self
    }

    /// Computes the clamped inline stage height for a viewport size, minimum height, and aspect ratio.
    ///
    /// # Arguments
    ///
    /// - `Size` - Logical viewport dimensions.
    /// - `f32` - Minimum inline height in logical pixels.
    /// - `f32` - Target width-to-height aspect ratio.
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped logical stage height.
    #[must_use]
    pub fn resolved_inline_height(viewport_size: Size, min_height: f32, aspect_ratio: f32) -> f32 {
        resolve_viewport_frame_height(viewport_size, min_height, aspect_ratio)
    }
}

/// Component rendering implementation for [`EuvGameViewportFrame`].
impl EuvGameViewportFrame {
    /// Renders `EuvGameViewportFrame` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Viewport frame descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted viewport frame root node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        EuvFullscreenContext::bind(&ctx);
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let content_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let overlay_ov: Option<Style> = parts.get(EuvUiPart::Overlay);
        let viewport_node: NodeId = self.get_viewport();
        let aspect_val: f32 = self.get_aspect_ratio();
        let min_h_val: f32 = self.get_min_height();
        let Self {
            toolbar,
            telemetry_bar,
            fullscreen_sig,
            title,
            ..
        } = self;
        let toolbar_opt: Option<NodeId> = *toolbar;
        let telemetry_opt: Option<NodeId> = *telemetry_bar;
        let fs_sig: Signal<bool> = fullscreen_sig.unwrap_or_else(|| Signal::new(false));
        let stage_label: String = if title.trim().is_empty() {
            GAME_VIEWPORT_DEFAULT_LABEL.to_string()
        } else {
            title.clone()
        };
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_dark_p: ThemePalette = ThemeTokens::resolve(
            live_tokens_untracked(base_tokens).get_scheme(),
            ThemeMode::Dark,
        )
        .get_palette();
        let enter_btn: NodeId = mount_frame_fullscreen_button(fs_sig, false, base_tokens);
        let exit_btn: NodeId = mount_frame_fullscreen_button(fs_sig, true, base_tokens);
        let outer_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(card_s.get_bg())
                Paint::Border(Border::new(geo.get_border_width(), card_s.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_lg()))
            };
            st.with_overrides(opt_style)
        };
        let stage_box_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let stage_h: f32 = resolve_viewport_frame_height(vp_sig.get(), min_h_val, aspect_val);
            style! {
                Flex::Direction(FlexDirection::Column)
                Layout::Position(Position::Relative)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(stage_h))
                Paint::Background(pal.get_media_surface())
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(content_ov)
        };
        let inline_host_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let enter_wrap_style: Style = style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(SPACE_SM), Some(SPACE_SM), None, None))
            Layout::ZIndex(ZIndex::Layer(2))
        };
        let portal_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(Display::None)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(init_dark_p.get_media_surface())
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
        }
        .with_overrides(overlay_ov);
        let fs_stage_host_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Position(Position::Relative)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let fs_exit_wrap_style = move || -> Style {
            let (top_inset, right_inset): (f32, f32) =
                resolve_fullscreen_corner_insets(vp_sig.get(), safe_sig.get());
            style! {
                Layout::Position(Position::Absolute)
                Space::Inset(Inset::new(Some(top_inset), Some(right_inset), None, None))
                Layout::ZIndex(ZIndex::Layer(10))
            }
        };
        let mut inline_host: NodeId = NodeId::default();
        let mut fs_portal: NodeId = NodeId::default();
        let mut fs_host: NodeId = NodeId::default();
        let a11y_frame: String = stage_label.clone();
        let root: NodeId = view! {
            column {
                bind_style: outer_style
                role: A11yRole::Region
                a11y_label: a11y_frame
                if let Some(tb_node) = toolbar_opt {
                    { tb_node }
                }
                view {
                    bind_style: stage_box_style
                    role: A11yRole::Canvas
                    a11y_label: stage_label
                    column {
                        node_ref: inline_host
                        style: inline_host_style
                        { viewport_node }
                    }
                    view {
                        style: enter_wrap_style
                        { enter_btn }
                    }
                }
                if let Some(tel_node) = telemetry_opt {
                    { tel_node }
                }
                portal {
                    node_ref: fs_portal
                    style: portal_style
                    column {
                        node_ref: fs_host
                        style: fs_stage_host_style
                    }
                    view {
                        bind_style: fs_exit_wrap_style
                        { exit_btn }
                    }
                }
            }
        };
        ctx.on_key(fs_portal, move |ui_event: &Event| {
            if matches!(
                ui_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && fs_sig.get_untracked()
            {
                let _: bool = fs_sig.set_if_changed(false);
            }
        });
        let handle: SceneHandle = ctx.get_scene().clone();
        handle.with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[fs_portal]);
            },
            (),
        );
        let ctx_fs: Context = ctx.clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                if fs_cleanup.replace(false) {
                    exit_fullscreen();
                }
            });
            let _: Effect = EuvOverlayStack::bind_signal(
                fs_sig,
                GAME_VIEWPORT_OVERLAY_NAME,
                Z_INDEX_FULLSCREEN,
            );
            Effect::new(move || {
                let is_open: bool = fs_sig.get();
                if is_open == prev_open.replace(is_open) {
                    return;
                }
                if is_open {
                    let shown: bool = handle.with_write(
                        |tree: &mut SceneTree| {
                            if tree.get_node(fs_portal).is_none()
                                || tree.get_node(fs_host).is_none()
                            {
                                return false;
                            }
                            tree.append_child(fs_host, viewport_node);
                            if let Some(node) = tree.get_node_mut(fs_portal) {
                                let st: &mut Style = node.get_mut_style();
                                let _: &mut LayoutStyle = st
                                    .get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_width(Length::Percent(100.0))
                                    .set_height(Length::Percent(100.0));
                                let _: &mut PaintStyle = st
                                    .get_mut_paint()
                                    .set_background(Some(init_dark_p.get_media_surface()))
                                    .set_pointer_events(PointerEvents::Auto);
                                EuvPartStyles::reapply_paint_overrides(
                                    st.get_mut_paint(),
                                    overlay_ov,
                                );
                            }
                            animate_fullscreen_portal_enter(tree, fs_portal);
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                            Context::notify_frame_needed();
                            true
                        },
                        false,
                    );
                    let entered: bool = shown
                        && (fs_acquired.get() || enter_fullscreen_for_portal(&ctx_fs, fs_portal));
                    if entered {
                        fs_acquired.set(true);
                    } else {
                        handle.with_write(
                            |tree: &mut SceneTree| {
                                tree.cancel_node_transitions(fs_portal);
                                tree.append_child(inline_host, viewport_node);
                                if let Some(node) = tree.get_node_mut(fs_portal) {
                                    let st: &mut Style = node.get_mut_style();
                                    let _: &mut LayoutStyle =
                                        st.get_mut_layout().set_display(Display::None);
                                    let _: &mut PaintStyle =
                                        st.get_mut_paint().set_pointer_events(PointerEvents::None);
                                }
                                tree.mark_dirty(fs_portal, DIRTY_LAYOUT | DIRTY_PAINT);
                            },
                            (),
                        );
                        if fs_acquired.replace(false) {
                            exit_fullscreen();
                        }
                        prev_open.set(false);
                        let _: bool = fs_sig.set_if_changed(false);
                    }
                } else {
                    if fs_acquired.replace(false) {
                        exit_fullscreen();
                    }
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            tree.append_child(inline_host, viewport_node);
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(inline_host, dirty_l | DIRTY_PAINT);
                        },
                        (),
                    );
                    animate_fullscreen_portal_exit(&ctx_fs, fs_portal, false);
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
