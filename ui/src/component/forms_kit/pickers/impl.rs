use super::*;

/// Default calendar anchor date (`2026-12-05`).
impl Default for EuvCalendarDate {
    /// Returns the default anchor calendar date.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `EuvCalendarDate`.
    fn default() -> Self {
        Self::new(
            DEFAULT_CALENDAR_YEAR,
            DEFAULT_CALENDAR_MONTH,
            DEFAULT_CALENDAR_DAY,
        )
    }
}

/// Calendar arithmetic and ISO formatting helpers for `EuvCalendarDate`.
impl EuvCalendarDate {
    /// Returns the number of days in the specified `(year, month)`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Calendar year.
    /// - `u8` - Month number (`1..=12`).
    ///
    /// # Returns
    ///
    /// - `u8` - Days in the month (`28..=31`).
    #[must_use]
    pub fn days_in_month(year: i32, month: u8) -> u8 {
        days_in_calendar_month(year, month)
    }

    /// Returns the full English display name for `month` (`1..=12`).
    ///
    /// # Arguments
    ///
    /// - `u8` - Month number (`1..=12`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Month name string.
    #[must_use]
    pub fn month_name(month: u8) -> &'static str {
        let idx: usize = usize::from(month.clamp(1, 12).saturating_sub(1));
        CALENDAR_MONTH_NAMES[idx]
    }

    /// Returns a date shifted by `delta_days` calendar days (positive or negative).
    ///
    /// # Arguments
    ///
    /// - `i32` - Signed day offset.
    ///
    /// # Returns
    ///
    /// - `Self` - Shifted normalized calendar date.
    #[must_use]
    pub fn add_days(self, delta_days: i32) -> Self {
        let base: i64 = date_to_civil_days(self);
        civil_days_to_date(base + i64::from(delta_days))
    }

    /// Steps backward by one calendar month, clamping day to the target month's length.
    ///
    /// # Returns
    ///
    /// - `Self` - Previous month's date.
    #[must_use]
    pub fn prev_month(self) -> Self {
        let (next_year, next_month): (i32, u8) = if self.get_month() <= 1 {
            (self.get_year() - 1, 12)
        } else {
            (self.get_year(), self.get_month() - 1)
        };
        let clamped_day: u8 = self
            .get_day()
            .min(days_in_calendar_month(next_year, next_month));
        Self::new(next_year, next_month, clamped_day)
    }

    /// Steps forward by one calendar month, clamping day to the target month's length.
    ///
    /// # Returns
    ///
    /// - `Self` - Next month's date.
    #[must_use]
    pub fn next_month(self) -> Self {
        let (next_year, next_month): (i32, u8) = if self.get_month() >= 12 {
            (self.get_year() + 1, 1)
        } else {
            (self.get_year(), self.get_month() + 1)
        };
        let clamped_day: u8 = self
            .get_day()
            .min(days_in_calendar_month(next_year, next_month));
        Self::new(next_year, next_month, clamped_day)
    }

    /// Formats this date in ISO-8601 `YYYY-MM-DD` notation.
    ///
    /// # Returns
    ///
    /// - `String` - Zero-padded `YYYY-MM-DD` date string.
    #[must_use]
    pub fn format_iso(self) -> String {
        format!(
            "{:04}-{:02}-{:02}",
            self.get_year(),
            self.get_month().clamp(1, 12),
            self.get_day().clamp(1, 31)
        )
    }
}

/// Resolution helpers for `EuvDateRangePreset`.
impl EuvDateRangePreset {
    /// Resolves this preset relative to `anchor` into a normalized `EuvDateRange`.
    ///
    /// # Arguments
    ///
    /// - `EuvCalendarDate` - Reference "today" date.
    ///
    /// # Returns
    ///
    /// - `EuvDateRange` - Ordered inclusive start-to-end date range.
    #[must_use]
    pub fn resolve(self, anchor: EuvCalendarDate) -> EuvDateRange {
        match self {
            Self::Today => EuvDateRange::normalized(anchor, anchor),
            Self::Last7Days => EuvDateRange::normalized(anchor.add_days(-6), anchor),
            Self::Last30Days => EuvDateRange::normalized(anchor.add_days(-29), anchor),
            Self::ThisMonth => {
                let first: EuvCalendarDate =
                    EuvCalendarDate::new(anchor.get_year(), anchor.get_month(), 1);
                let last_day: u8 = days_in_calendar_month(anchor.get_year(), anchor.get_month());
                let last: EuvCalendarDate =
                    EuvCalendarDate::new(anchor.get_year(), anchor.get_month(), last_day);
                EuvDateRange::normalized(first, last)
            }
            Self::Custom { days_back, .. } => {
                EuvDateRange::normalized(anchor.add_days(-(days_back as i32)), anchor)
            }
        }
    }

    /// Returns the human-readable button label for this preset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Preset chip label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => DATE_PRESET_TODAY_LABEL,
            Self::Last7Days => DATE_PRESET_LAST_7_LABEL,
            Self::Last30Days => DATE_PRESET_LAST_30_LABEL,
            Self::ThisMonth => DATE_PRESET_THIS_MONTH_LABEL,
            Self::Custom { label, .. } => {
                if label.is_empty() {
                    DATE_PRESET_CUSTOM_LABEL
                } else {
                    label
                }
            }
        }
    }
}

/// Ordering, containment, and formatting helpers for `EuvDateRange`.
impl EuvDateRange {
    /// Constructs a normalized inclusive date range ensuring `start <= end`.
    ///
    /// # Arguments
    ///
    /// - `EuvCalendarDate` - First chosen date.
    /// - `EuvCalendarDate` - Second chosen date.
    ///
    /// # Returns
    ///
    /// - `Self` - Ordered inclusive range.
    #[must_use]
    pub fn normalized(first: EuvCalendarDate, second: EuvCalendarDate) -> Self {
        if first <= second {
            Self {
                start: Some(first),
                end: Some(second),
            }
        } else {
            Self {
                start: Some(second),
                end: Some(first),
            }
        }
    }

    /// Applies an interactive day click, starting a fresh selection or completing and ordering the active range.
    ///
    /// # Arguments
    ///
    /// - `EuvCalendarDate` - Clicked calendar day.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated date range state.
    #[must_use]
    pub fn apply_click(self, clicked: EuvCalendarDate) -> Self {
        let Self { start, end } = self;
        match (start, end) {
            (Some(anchor), None) => Self::normalized(anchor, clicked),
            _ => Self {
                start: Some(clicked),
                end: None,
            },
        }
    }

    /// Returns the optional start date without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<EuvCalendarDate>` - Start endpoint if set.
    #[must_use]
    pub fn start_date(self) -> Option<EuvCalendarDate> {
        let Self { start, .. } = self;
        start
    }

    /// Returns the optional end date without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<EuvCalendarDate>` - End endpoint if set.
    #[must_use]
    pub fn end_date(self) -> Option<EuvCalendarDate> {
        let Self { end, .. } = self;
        end
    }

    /// Returns `true` when neither start nor end date is selected.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the range is empty.
    #[must_use]
    pub fn is_empty(self) -> bool {
        let Self { start, end } = self;
        start.is_none() && end.is_none()
    }

    /// Returns `true` when `date` equals the start or end endpoint.
    ///
    /// # Arguments
    ///
    /// - `EuvCalendarDate` - Candidate date.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `date` is an endpoint.
    #[must_use]
    pub fn is_endpoint(self, date: EuvCalendarDate) -> bool {
        let Self { start, end } = self;
        start == Some(date) || end == Some(date)
    }

    /// Returns `true` when `date` falls inclusively between `start` and `end` (or hover preview endpoint).
    ///
    /// # Arguments
    ///
    /// - `EuvCalendarDate` - Candidate date.
    /// - `Option<EuvCalendarDate>` - Optional currently hovered day for live range preview.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `date` lies strictly or inclusively inside the active or previewed span.
    #[must_use]
    pub fn contains_with_preview(
        self,
        date: EuvCalendarDate,
        hovered: Option<EuvCalendarDate>,
    ) -> bool {
        let Self { start, end } = self;
        match (start, end, hovered) {
            (Some(s), Some(e), _) => {
                let lo: EuvCalendarDate = if s <= e { s } else { e };
                let hi: EuvCalendarDate = if s <= e { e } else { s };
                date >= lo && date <= hi
            }
            (Some(s), None, Some(h)) => {
                let lo: EuvCalendarDate = if s <= h { s } else { h };
                let hi: EuvCalendarDate = if s <= h { h } else { s };
                date >= lo && date <= hi
            }
            (Some(s), None, None) => date == s,
            _ => false,
        }
    }

    /// Formats the selected range as `"YYYY-MM-DD -> YYYY-MM-DD"`, partial `"YYYY-MM-DD -> ..."`, or empty string.
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable date range summary.
    #[must_use]
    pub fn format_summary(self) -> String {
        let Self { start, end } = self;
        match (start, end) {
            (Some(s), Some(e)) => {
                format!("{}{DATE_RANGE_SEPARATOR}{}", s.format_iso(), e.format_iso())
            }
            (Some(s), None) => format!("{}{DATE_RANGE_SEPARATOR}...", s.format_iso()),
            _ => String::new(),
        }
    }
}

/// Contrast-safe state color helpers for `EuvDateRangePicker`.
impl EuvDateRangePicker {
    /// Resolves contrast-safe `SurfaceColors` for one calendar day cell across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this cell is a selected start/end endpoint.
    /// - `bool` - Whether this cell lies inside the committed or hovered preview span.
    /// - `bool` - Whether the pointer currently hovers this cell.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` guaranteeing `>= 4.5:1` contrast and hover-invariant `fg`/`border`.
    #[must_use]
    pub fn day_cell_colors(
        palette: ThemePalette,
        endpoint: bool,
        in_range: bool,
        hovered: bool,
    ) -> SurfaceColors {
        if endpoint {
            return palette.interaction_colors(InteractionRole::OptionItem, true, hovered, false);
        }
        if in_range {
            return palette.surface(SurfaceRole::Accent);
        }
        palette.interaction_colors(InteractionRole::OptionItem, false, hovered, false)
    }

    /// Resolves contrast-safe, hover-invariant colors for the date-range trigger control.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the pointer hovers the trigger.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` with hover-invariant `fg` and `border`.
    #[must_use]
    pub fn trigger_colors(palette: ThemePalette, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OutlineSurface, false, hovered, false)
    }
}

/// Component rendering implementation for [`EuvDateRangePicker`].
impl EuvDateRangePicker {
    /// Renders `EuvDateRangePicker` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geometry: ThemeGeometry = init_tok.get_geometry();
        let range_sig: Signal<EuvDateRange> = self.get_range();
        let open_sig: Signal<bool> = self.get_open();
        let anchor_today: EuvCalendarDate = self.get_anchor_today();
        let disabled: bool = self.get_disabled();
        let Self {
            placeholder,
            style,
            parts,
            ..
        } = self;
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let popover_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Panel),
            parts.get(EuvUiPart::Popover),
        );
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let close_ov: Option<Style> = parts.get(EuvUiPart::CloseButton);
        let action_ov: Option<Style> = parts.get(EuvUiPart::Action);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let resolved_placeholder: String = if placeholder.trim().is_empty() {
            DATE_RANGE_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let init_range: EuvDateRange = range_sig.get_untracked();
        let init_view_date: EuvCalendarDate = init_range.start_date().unwrap_or(anchor_today);
        let view_ym: Signal<(i32, u8)> = Signal::new((
            init_view_date.get_year(),
            init_view_date.get_month().clamp(1, 12),
        ));
        let hovered_day: Signal<Option<EuvCalendarDate>> = Signal::new(None);
        let init_open: bool = open_sig.get_untracked();
        let trigger_idle: SurfaceColors = Self::trigger_colors(init_palette, false);
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
            if disabled { Paint::Opacity(Opacity::Number(PICKER_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let trigger_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(init_geometry.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(trigger_idle.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), trigger_idle.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
        }
        .with_overrides(trigger_ov);
        let trigger_text_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(13.0))
            Text::Color(trigger_idle.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(label_ov);
        let clear_btn_idle: SurfaceColors =
            init_palette.interaction_colors(InteractionRole::GhostSurface, false, false, false);
        let clear_btn_style: Style = style! {
            Layout::Display(if init_range.is_empty() { Display::None } else { Display::Flex })
            Width::Size(Length::Number(22.0))
            Height::Size(Length::Number(22.0))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(clear_btn_idle.get_bg())
            Paint::Radius(Length::Number(RADIUS_PILL))
            Interact::Cursor(CursorIcon::Pointer)
            Interact::StopEvent(Toggle::On)
        }
        .with_overrides(close_ov);
        let clear_text_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(clear_btn_idle.get_fg())
        }
        .with_overrides(close_ov);
        let chevron_style: Style = style! {
            Width::Size(Length::Number(12.0))
            Height::Size(Length::Number(12.0))
            Flex::Shrink(FlexFactor::None)
        };
        let popover_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(init_geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(popover_ov);
        let presets_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let nav_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let nav_btn_idle: SurfaceColors =
            init_palette.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
        let nav_btn_style: Style = style! {
            Width::Size(Length::Number(28.0))
            Height::Size(Length::Number(28.0))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(nav_btn_idle.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), nav_btn_idle.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_md()))
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(action_ov);
        let nav_btn_text_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(nav_btn_idle.get_fg())
        }
        .with_overrides(action_ov);
        let month_title_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(card_surface.get_fg())
        }
        .with_overrides(title_ov);
        let weekday_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(CONTROL_INSET))
        };
        let grid_col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(CONTROL_INSET))
        };
        let placeholder_for_label: String = resolved_placeholder;
        let trigger_label_fn = move || -> String {
            let current: EuvDateRange = range_sig.get();
            let formatted: String = current.format_summary();
            if formatted.is_empty() {
                placeholder_for_label.clone()
            } else {
                formatted
            }
        };
        let month_heading_fn = move || -> String {
            let (yr, mo): (i32, u8) = view_ym.get();
            format!("{} {yr}", EuvCalendarDate::month_name(mo))
        };
        let on_toggle_open = move |_: &Event| {
            if !disabled {
                let _: bool = open_sig.set(!open_sig.get_untracked());
            }
        };
        let on_clear = move |_: &Event| {
            let _: bool = range_sig.set_if_changed(EuvDateRange::default());
            let _: bool = hovered_day.set_if_changed(None);
        };
        let on_prev_month = move |_: &Event| {
            let (yr, mo): (i32, u8) = view_ym.get_untracked();
            let prev: EuvCalendarDate = EuvCalendarDate::new(yr, mo, 1).prev_month();
            let _: bool = view_ym.set_if_changed((prev.get_year(), prev.get_month()));
        };
        let on_next_month = move |_: &Event| {
            let (yr, mo): (i32, u8) = view_ym.get_untracked();
            let next: EuvCalendarDate = EuvCalendarDate::new(yr, mo, 1).next_month();
            let _: bool = view_ym.set_if_changed((next.get_year(), next.get_month()));
        };
        let paint_chevron = move |bounds: Rect, display_list: &mut DisplayList| {
            let chevron_color: Color = live_tokens_untracked(base_tokens)
                .get_palette()
                .get_muted_foreground();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - 4.0, cy - 2.0),
                to: Point::new(cx, cy + 2.5),
                color: chevron_color,
                width: 1.6,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx, cy + 2.5),
                to: Point::new(cx + 4.0, cy - 2.0),
                color: chevron_color,
                width: 1.6,
            });
        };
        let presets: [EuvDateRangePreset; 4] = [
            EuvDateRangePreset::Today,
            EuvDateRangePreset::Last7Days,
            EuvDateRangePreset::Last30Days,
            EuvDateRangePreset::ThisMonth,
        ];
        let preset_idle: SurfaceColors =
            init_palette.interaction_colors(InteractionRole::SecondarySurface, false, false, false);
        let preset_hover: SurfaceColors =
            init_palette.interaction_colors(InteractionRole::SecondarySurface, false, true, false);
        let mut preset_nodes: Vec<NodeId> = Vec::with_capacity(presets.len());
        let mut preset_text_nodes: Vec<NodeId> = Vec::with_capacity(presets.len());
        for preset in presets.into_iter() {
            let mut p_txt: NodeId = NodeId::default();
            let p_style: Style = style! {
                Height::Size(Length::Number(26.0))
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(preset_idle.get_bg())
                Paint::Border(Border::new(init_geometry.get_border_width(), preset_idle.get_border()))
                Paint::Radius(Length::Number(init_geometry.get_radius_sm()))
                Interact::Cursor(CursorIcon::Pointer)
            };
            let p_txt_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(preset_idle.get_fg())
            };
            let on_preset = move |_: &Event| {
                let resolved: EuvDateRange = preset.resolve(anchor_today);
                let _: bool = range_sig.set_if_changed(resolved);
                if let Some(s) = resolved.start_date() {
                    let _: bool = view_ym.set_if_changed((s.get_year(), s.get_month()));
                }
                let _: bool = hovered_day.set_if_changed(None);
                let _: bool = open_sig.set_if_changed(false);
            };
            let p_node: NodeId = view! {
                row {
                    style: p_style
                    role: A11yRole::Button
                    a11y_label: preset.label().to_string()
                    on_click: on_preset
                    text {
                        node_ref: p_txt
                        style: p_txt_style
                        { preset.label() }
                    }
                }
            };
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node_mut) = tree.get_node_mut(p_node) {
                        let mut h_paint: PaintStyle = node_mut.style_ref().get_paint();
                        let _: &mut PaintStyle =
                            h_paint.set_background(Some(preset_hover.get_bg()));
                        let _: &mut SceneNode = node_mut.set_hover_style(Some(h_paint));
                    }
                },
                (),
            );
            preset_nodes.push(p_node);
            preset_text_nodes.push(p_txt);
        }
        let weekday_fg: Color = init_palette
            .readable_foreground_with(init_palette.get_muted_foreground(), card_surface.get_bg());
        let mut weekday_nodes: Vec<NodeId> = Vec::with_capacity(DATE_RANGE_WEEKDAYS.len());
        let mut weekday_text_nodes: Vec<NodeId> = Vec::with_capacity(DATE_RANGE_WEEKDAYS.len());
        for wd in DATE_RANGE_WEEKDAYS.into_iter() {
            let mut wd_txt: NodeId = NodeId::default();
            let wd_cell_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Height::Size(Length::Number(22.0))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
            };
            let wd_txt_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(weekday_fg)
            };
            let wd_node: NodeId = view! {
                row {
                    style: wd_cell_style
                    text {
                        node_ref: wd_txt
                        style: wd_txt_style
                        { wd }
                    }
                }
            };
            weekday_nodes.push(wd_node);
            weekday_text_nodes.push(wd_txt);
        }
        let mut grid_week_nodes: Vec<NodeId> = Vec::with_capacity(6);
        let mut grid_cell_nodes: Vec<(NodeId, NodeId)> = Vec::with_capacity(42);
        let slot_dates: Rc<RefCell<[Option<EuvCalendarDate>; 42]>> =
            Rc::new(RefCell::new([None; 42]));
        let week_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(CONTROL_INSET))
        };
        let init_cell_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Height::Size(Length::Number(DATE_CELL_HEIGHT))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(COLOR_TRANSPARENT)
            Paint::Radius(Length::Number(init_geometry.get_radius_sm()))
            Interact::PointerEvents(PointerEvents::None)
        };
        let init_cell_txt_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Normal)
            Text::Color(card_surface.get_fg())
        }
        .with_overrides(label_ov);
        let batch_scene: SceneHandle = ctx.get_scene().clone();
        batch_scene.with_mount_batch(|| {
            for week_idx in 0..6 {
                let mut row_cells: Vec<NodeId> = Vec::with_capacity(7);
                for col_idx in 0..7 {
                    let slot: usize = week_idx * 7 + col_idx;
                    let mut cell_txt: NodeId = NodeId::default();
                    let cell_node: NodeId = view! {
                        row {
                            style: init_cell_style
                            role: A11yRole::Button
                            text {
                                node_ref: cell_txt
                                style: init_cell_txt_style
                                { "" }
                            }
                        }
                    };
                    let slot_dates_click: Rc<RefCell<[Option<EuvCalendarDate>; 42]>> =
                        Rc::clone(&slot_dates);
                    ctx.on_click(cell_node, move |_: &Event| {
                        let Some(cell_date) = slot_dates_click
                            .try_borrow()
                            .ok()
                            .and_then(|guard: Ref<'_, [Option<EuvCalendarDate>; 42]>| guard[slot])
                        else {
                            return;
                        };
                        let prev_r: EuvDateRange = range_sig.get_untracked();
                        let next_r: EuvDateRange = prev_r.apply_click(cell_date);
                        let _: bool = range_sig.set_if_changed(next_r);
                        if next_r.end_date().is_some() {
                            let _: bool = hovered_day.set_if_changed(None);
                        }
                    });
                    let slot_dates_hov: Rc<RefCell<[Option<EuvCalendarDate>; 42]>> =
                        Rc::clone(&slot_dates);
                    ctx.on_hover(cell_node, move |ev: &Event| {
                        let Some(cell_date) = slot_dates_hov
                            .try_borrow()
                            .ok()
                            .and_then(|guard: Ref<'_, [Option<EuvCalendarDate>; 42]>| guard[slot])
                        else {
                            return;
                        };
                        match ev.get_kind() {
                            EventKind::PointerEnter => {
                                let _: bool = hovered_day.set_if_changed(Some(cell_date));
                            }
                            EventKind::PointerLeave
                                if hovered_day.get_untracked() == Some(cell_date) =>
                            {
                                let _: bool = hovered_day.set_if_changed(None);
                            }
                            _ => {}
                        }
                    });
                    row_cells.push(cell_node);
                    grid_cell_nodes.push((cell_node, cell_txt));
                }
                let week_node: NodeId = view! {
                    row {
                        style: week_style
                        ..row_cells
                    }
                };
                grid_week_nodes.push(week_node);
            }
        });
        let grid_weeks_rc: Rc<[NodeId]> = Rc::from(grid_week_nodes);
        let grid_cells_rc: Rc<[(NodeId, NodeId)]> = Rc::from(grid_cell_nodes);
        let mut trigger_node: NodeId = NodeId::default();
        let mut trigger_txt_node: NodeId = NodeId::default();
        let mut clear_node: NodeId = NodeId::default();
        let mut clear_txt_node: NodeId = NodeId::default();
        let mut popover_node: NodeId = NodeId::default();
        let mut presets_row_node: NodeId = NodeId::default();
        let mut prev_btn_node: NodeId = NodeId::default();
        let mut prev_txt_node: NodeId = NodeId::default();
        let mut month_title_node: NodeId = NodeId::default();
        let mut next_btn_node: NodeId = NodeId::default();
        let mut next_txt_node: NodeId = NodeId::default();
        let mut weekday_row_node: NodeId = NodeId::default();
        let mut grid_col_node: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_style
                row {
                    node_ref: trigger_node
                    style: trigger_style
                    role: A11yRole::Button
                    a11y_label: DATE_RANGE_TRIGGER_A11Y.to_string()
                    a11y_disabled: disabled
                    on_click: on_toggle_open
                    text {
                        node_ref: trigger_txt_node
                        style: trigger_text_style
                        { trigger_label_fn }
                    }
                    row {
                        node_ref: clear_node
                        style: clear_btn_style
                        role: A11yRole::Button
                        a11y_label: DATE_RANGE_CLEAR_A11Y.to_string()
                        on_click: on_clear
                        text {
                            node_ref: clear_txt_node
                            style: clear_text_style
                            { GLYPH_CLEAR_MARK }
                        }
                    }
                    canvas {
                        style: chevron_style
                        painter: paint_chevron
                    }
                }
                portal {
                    node_ref: popover_node
                    style: popover_style
                    role: A11yRole::Dialog
                    a11y_label: DATE_RANGE_OVERLAY_NAME.to_string()
                    row {
                        node_ref: presets_row_node
                        style: presets_row_style
                    }
                    row {
                        style: nav_row_style
                        row {
                            node_ref: prev_btn_node
                            style: nav_btn_style
                            role: A11yRole::Button
                            a11y_label: DATE_RANGE_PREV_MONTH_A11Y.to_string()
                            on_click: on_prev_month
                            text {
                                node_ref: prev_txt_node
                                style: nav_btn_text_style
                                { GLYPH_PREV_MONTH }
                            }
                        }
                        text {
                            node_ref: month_title_node
                            style: month_title_style
                            { month_heading_fn }
                        }
                        row {
                            node_ref: next_btn_node
                            style: nav_btn_style
                            role: A11yRole::Button
                            a11y_label: DATE_RANGE_NEXT_MONTH_A11Y.to_string()
                            on_click: on_next_month
                            text {
                                node_ref: next_txt_node
                                style: nav_btn_text_style
                                { GLYPH_NEXT_MONTH }
                            }
                        }
                    }
                    row {
                        node_ref: weekday_row_node
                        style: weekday_row_style
                    }
                    column {
                        node_ref: grid_col_node
                        style: grid_col_style
                    }
                }
            }
        };
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open_sig, Z_INDEX_FLOATING, init_open);
        ctx.append(root, backdrop);
        attach_floating_portal_close_keys(&mut ctx, open_sig, &[trigger_node, popover_node]);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let handle_grid: SceneHandle = ctx.get_scene().clone();
        let preset_nodes_fx: Vec<NodeId> = preset_nodes.clone();
        let preset_txts_fx: Vec<NodeId> = preset_text_nodes.clone();
        let weekday_txts_fx: Vec<NodeId> = weekday_text_nodes.clone();
        let grid_weeks_fx: Rc<[NodeId]> = Rc::clone(&grid_weeks_rc);
        let grid_cells_fx: Rc<[(NodeId, NodeId)]> = Rc::clone(&grid_cells_rc);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let prev_ym: Cell<(i32, u8)> = Cell::new((0, 0));
            let prev_row_count: Cell<usize> = Cell::new(0);
            let prev_grid_theme: Cell<Option<ThemeKey>> = Cell::new(None);
            let prev_slot_visuals: RefCell<[(bool, bool, bool, bool); 42]> =
                RefCell::new([(false, false, false, false); 42]);
            let _: Effect = Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let (yr, mo): (i32, u8) = view_ym.get();
                let cur_range: EuvDateRange = range_sig.get();
                let hov_date: Option<EuvCalendarDate> = hovered_day.get();
                let month_changed: bool = prev_ym.replace((yr, mo)) != (yr, mo);
                let theme_changed: bool =
                    prev_grid_theme.replace(Some(live_tok.key())) != Some(live_tok.key());
                let leading: usize = weekday_of_first_of_month(yr, mo);
                let total_days: usize = usize::from(days_in_calendar_month(yr, mo));
                let total_slots: usize = leading + total_days;
                let row_count: usize = total_slots.div_ceil(7);
                let rows_changed: bool = prev_row_count.replace(row_count) != row_count;
                let base_active_ov: Option<Style> =
                    EuvPartStyles::combine_optional(item_ov, active_item_ov);
                if let Ok(mut dates_guard) = slot_dates.try_borrow_mut()
                    && let Ok(mut vis_guard) = prev_slot_visuals.try_borrow_mut()
                {
                    handle_grid.with_write(
                        |tree: &mut SceneTree| {
                            if rows_changed {
                                for (week_idx, &week_id) in grid_weeks_fx.iter().enumerate() {
                                    if let Some(wn) = tree.get_node_mut(week_id) {
                                        let disp: Display = if week_idx < row_count {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        };
                                        let _: &mut LayoutStyle =
                                            wn.get_mut_style().get_mut_layout().set_display(disp);
                                        tree.mark_dirty(week_id, DIRTY_LAYOUT | DIRTY_PAINT);
                                    }
                                }
                            }
                            for slot in 0..42 {
                                let (cell_id, txt_id): (NodeId, NodeId) = grid_cells_fx[slot];
                                if slot < leading || slot >= total_slots {
                                    let was_active: bool = vis_guard[slot].0;
                                    dates_guard[slot] = None;
                                    let grid_reset: bool = month_changed || theme_changed;
                                    if grid_reset || was_active {
                                        vis_guard[slot] = (false, false, false, false);
                                        if let Some(cn) = tree.get_node_mut(cell_id) {
                                            let paint: &mut PaintStyle =
                                                cn.get_mut_style().get_mut_paint();
                                            let _: &mut PaintStyle = paint
                                                .set_background(Some(COLOR_TRANSPARENT))
                                                .set_cursor(CursorIcon::Default)
                                                .set_pointer_events(PointerEvents::None);
                                            *cn.get_mut_a11y() = None;
                                            tree.mark_dirty(cell_id, DIRTY_PAINT);
                                        }
                                        if let Some(tn) = tree.get_node_mut(txt_id)
                                            && let NodeKind::Text(ref mut s) = *tn.get_mut_kind()
                                            && !s.is_empty()
                                        {
                                            s.clear();
                                            tree.mark_dirty(txt_id, DIRTY_TEXT | DIRTY_PAINT);
                                        }
                                    }
                                    continue;
                                }
                                let day_num: u8 = (slot - leading + 1) as u8;
                                let cell_date: EuvCalendarDate =
                                    EuvCalendarDate::new(yr, mo, day_num);
                                dates_guard[slot] = Some(cell_date);
                                let is_ep: bool = cur_range.is_endpoint(cell_date);
                                let in_span: bool =
                                    cur_range.contains_with_preview(cell_date, hov_date);
                                let is_hov: bool = hov_date == Some(cell_date);
                                let next_vis: (bool, bool, bool, bool) =
                                    (true, is_ep, in_span, is_hov);
                                let visual_changed: bool = vis_guard[slot] != next_vis;
                                if !month_changed && !theme_changed && !visual_changed {
                                    continue;
                                }
                                vis_guard[slot] = next_vis;
                                let cell_colors: SurfaceColors =
                                    Self::day_cell_colors(live_p, is_ep, in_span, is_hov);
                                let cur_cell_ov: Option<Style> = {
                                    let base_ov: Option<Style> =
                                        if is_ep { base_active_ov } else { item_ov };
                                    if is_hov {
                                        EuvPartStyles::combine_optional(base_ov, hover_ov)
                                    } else {
                                        base_ov
                                    }
                                };
                                if let Some(cn) = tree.get_node_mut(cell_id) {
                                    let paint: &mut PaintStyle = cn.get_mut_style().get_mut_paint();
                                    let _: &mut PaintStyle = paint
                                        .set_background(Some(cell_colors.get_bg()))
                                        .set_radius(CornerRadius::all(live_g.get_radius_sm()))
                                        .set_cursor(CursorIcon::Pointer)
                                        .set_pointer_events(PointerEvents::Auto);
                                    EuvPartStyles::reapply_paint_overrides(paint, cur_cell_ov);
                                    if month_changed {
                                        *cn.get_mut_a11y() = Some(A11yProps::new(
                                            A11yRole::Button,
                                            cell_date.format_iso(),
                                        ));
                                    }
                                    tree.mark_dirty(cell_id, DIRTY_PAINT);
                                }
                                if let Some(tn) = tree.get_node_mut(txt_id) {
                                    let ts: &mut TextStyle = tn.get_mut_style().get_mut_text();
                                    let _: &mut TextStyle = ts
                                        .set_weight(if is_ep {
                                            FontWeight::SemiBold
                                        } else {
                                            FontWeight::Normal
                                        })
                                        .set_color(cell_colors.get_fg());
                                    EuvPartStyles::reapply_text_overrides(ts, label_ov);
                                    let mut dirty_bits: u16 = DIRTY_PAINT;
                                    if month_changed
                                        && let NodeKind::Text(ref mut s) = *tn.get_mut_kind()
                                    {
                                        s.clear();
                                        if day_num >= 10 {
                                            s.push((b'0' + day_num / 10) as char);
                                        }
                                        s.push((b'0' + day_num % 10) as char);
                                        dirty_bits |= DIRTY_TEXT;
                                    }
                                    tree.mark_dirty(txt_id, dirty_bits);
                                }
                            }
                        },
                        (),
                    );
                }
            });
            let _: Effect =
                EuvOverlayStack::bind_signal(open_sig, DATE_RANGE_OVERLAY_NAME, Z_INDEX_FLOATING);
            let _: Effect = bind_floating_portal_effect(
                ctx.clone(),
                handle_open,
                open_sig,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_node,
                    popup: popover_node,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: DATE_RANGE_POPOVER_MAX_HEIGHT,
                    extra_dirty: None,
                },
                init_open,
            );
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let cur_empty: bool = range_sig.get().is_empty();
                let t_idle: SurfaceColors = Self::trigger_colors(live_p, false);
                let t_hov: SurfaceColors = Self::trigger_colors(live_p, true);
                let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                let g_idle: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::GhostSurface, false, false, false);
                let g_hov: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::GhostSurface, false, true, false);
                let s_idle: SurfaceColors = live_p.interaction_colors(
                    InteractionRole::SecondarySurface,
                    false,
                    false,
                    false,
                );
                let s_hov: SurfaceColors = live_p.interaction_colors(
                    InteractionRole::SecondarySurface,
                    false,
                    true,
                    false,
                );
                let wd_color: Color =
                    live_p.readable_foreground_with(live_p.get_muted_foreground(), c_surf.get_bg());
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(trig) = tree.get_node_mut(trigger_node) {
                            let paint: &mut PaintStyle = trig.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle =
                                paint.set_background(Some(t_idle.get_bg())).set_border(
                                    Border::new(live_g.get_border_width(), t_idle.get_border()),
                                );
                            EuvPartStyles::reapply_paint_overrides(paint, trigger_ov);
                            let mut h_paint: PaintStyle = trig.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(t_hov.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, trigger_ov);
                            let _: &mut SceneNode = trig.set_hover_style(Some(h_paint));
                            tree.mark_dirty(trigger_node, DIRTY_PAINT);
                        }
                        if let Some(txt) = tree.get_node_mut(trigger_txt_node) {
                            let _: &mut TextStyle = txt
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(t_idle.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                txt.get_mut_style().get_mut_text(),
                                label_ov,
                            );
                            tree.mark_dirty(trigger_txt_node, DIRTY_PAINT);
                        }
                        if let Some(clr) = tree.get_node_mut(clear_node) {
                            let _: &mut LayoutStyle = clr
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(if cur_empty {
                                    Display::None
                                } else {
                                    Display::Flex
                                });
                            let _: &mut PaintStyle = clr
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(g_idle.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(
                                clr.get_mut_style().get_mut_paint(),
                                close_ov,
                            );
                            let mut h_paint: PaintStyle = clr.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(g_hov.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, close_ov);
                            let _: &mut SceneNode = clr.set_hover_style(Some(h_paint));
                            tree.mark_dirty(clear_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(clr_t) = tree.get_node_mut(clear_txt_node) {
                            let _: &mut TextStyle = clr_t
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(g_idle.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                clr_t.get_mut_style().get_mut_text(),
                                close_ov,
                            );
                            tree.mark_dirty(clear_txt_node, DIRTY_PAINT);
                        }
                        if let Some(pop) = tree.get_node_mut(popover_node) {
                            let _: &mut PaintStyle = pop
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(c_surf.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    c_surf.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                pop.get_mut_style().get_mut_paint(),
                                popover_ov,
                            );
                            tree.mark_dirty(popover_node, DIRTY_PAINT);
                        }
                        for (btn_id, txt_id) in [
                            (prev_btn_node, prev_txt_node),
                            (next_btn_node, next_txt_node),
                        ] {
                            if let Some(btn) = tree.get_node_mut(btn_id) {
                                let _: &mut PaintStyle = btn
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(t_idle.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        t_idle.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(
                                    btn.get_mut_style().get_mut_paint(),
                                    action_ov,
                                );
                                let mut h_paint: PaintStyle = btn.style_ref().get_paint();
                                let _: &mut PaintStyle =
                                    h_paint.set_background(Some(t_hov.get_bg()));
                                EuvPartStyles::reapply_paint_overrides(&mut h_paint, action_ov);
                                let _: &mut SceneNode = btn.set_hover_style(Some(h_paint));
                                tree.mark_dirty(btn_id, DIRTY_PAINT);
                            }
                            if let Some(txt) = tree.get_node_mut(txt_id) {
                                let _: &mut TextStyle = txt
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(t_idle.get_fg());
                                EuvPartStyles::reapply_text_overrides(
                                    txt.get_mut_style().get_mut_text(),
                                    action_ov,
                                );
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                        if let Some(title_n) = tree.get_node_mut(month_title_node) {
                            let _: &mut TextStyle = title_n
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(c_surf.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                title_n.get_mut_style().get_mut_text(),
                                title_ov,
                            );
                            tree.mark_dirty(month_title_node, DIRTY_PAINT);
                        }
                        for &p_id in preset_nodes_fx.iter() {
                            if let Some(p_n) = tree.get_node_mut(p_id) {
                                let _: &mut PaintStyle = p_n
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(s_idle.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        s_idle.get_border(),
                                    ));
                                let mut h_paint: PaintStyle = p_n.style_ref().get_paint();
                                let _: &mut PaintStyle =
                                    h_paint.set_background(Some(s_hov.get_bg()));
                                let _: &mut SceneNode = p_n.set_hover_style(Some(h_paint));
                                tree.mark_dirty(p_id, DIRTY_PAINT);
                            }
                        }
                        for &pt_id in preset_txts_fx.iter() {
                            if let Some(pt_n) = tree.get_node_mut(pt_id) {
                                let _: &mut TextStyle = pt_n
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(s_idle.get_fg());
                                tree.mark_dirty(pt_id, DIRTY_PAINT);
                            }
                        }
                        for &wt_id in weekday_txts_fx.iter() {
                            if let Some(wt_n) = tree.get_node_mut(wt_id) {
                                let _: &mut TextStyle =
                                    wt_n.get_mut_style().get_mut_text().set_color(wd_color);
                                tree.mark_dirty(wt_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_children(presets_row_node, &preset_nodes);
                tree.append_children(weekday_row_node, &weekday_nodes);
                tree.append_children(grid_col_node, &grid_weeks_rc);
                let mut owned: Vec<NodeId> = vec![
                    trigger_node,
                    trigger_txt_node,
                    clear_node,
                    clear_txt_node,
                    popover_node,
                    prev_btn_node,
                    prev_txt_node,
                    month_title_node,
                    next_btn_node,
                    next_txt_node,
                ];
                owned.extend_from_slice(&preset_nodes);
                owned.extend_from_slice(&preset_text_nodes);
                owned.extend_from_slice(&weekday_text_nodes);
                mark_theme_owned(tree, &owned);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Clamping, step-snapping, and palette contrast helpers for `EuvRangeSlider`.
impl EuvRangeSlider {
    /// Clamps and step-snaps `(low, high)` within `[min, max]` while enforcing `high - low >= min_separation`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Candidate low thumb value.
    /// - `f32` - Candidate high thumb value.
    /// - `f32` - Minimum allowed domain bound.
    /// - `f32` - Maximum allowed domain bound.
    /// - `f32` - Step increment (`<= 0.0` disables snapping).
    /// - `f32` - Minimum required distance between thumbs.
    /// - `bool` - Whether the high thumb is the actively moved endpoint when resolving separation collisions.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Sanitized `(low, high)` pair satisfying `min <= low <= high <= max`.
    #[must_use]
    pub fn clamp_and_snap(
        low: f32,
        high: f32,
        min: f32,
        max: f32,
        step: f32,
        min_separation: f32,
        active_is_high: bool,
    ) -> (f32, f32) {
        let lo_bound: f32 = if min.is_finite() { min } else { 0.0 };
        let hi_bound: f32 = if max.is_finite() && max >= lo_bound {
            max
        } else {
            lo_bound + 1.0
        };
        let span: f32 = (hi_bound - lo_bound).max(0.0);
        let sep: f32 = if min_separation.is_finite() {
            min_separation.clamp(0.0, span)
        } else {
            0.0
        };
        let mut next_lo: f32 = snap_range_value(low, lo_bound, hi_bound, step);
        let mut next_hi: f32 = snap_range_value(high, lo_bound, hi_bound, step);
        if next_lo > next_hi {
            if active_is_high {
                next_hi = next_lo;
            } else {
                next_lo = next_hi;
            }
        }
        if next_hi - next_lo < sep {
            if active_is_high {
                next_hi = (next_lo + sep).min(hi_bound);
                next_lo = (next_hi - sep).max(lo_bound);
            } else {
                next_lo = (next_hi - sep).max(lo_bound);
                next_hi = (next_lo + sep).min(hi_bound);
            }
        }
        (next_lo, next_hi)
    }

    /// Resolves `(track_color, fill_color, thumb_fill, thumb_ring)` with guaranteed WCAG AA thumb contrast across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color, Color)` - Track, active range fill, thumb interior fill, and thumb ring border colors.
    #[must_use]
    pub fn palette_colors(palette: ThemePalette) -> (Color, Color, Color, Color) {
        let track_color: Color = palette.surface(SurfaceRole::Muted).get_bg();
        let primary_surface: SurfaceColors = palette.surface(SurfaceRole::Primary);
        let fill_color: Color = primary_surface.get_bg();
        let thumb_ring: Color = fill_color;
        let thumb_fill: Color = primary_surface.get_fg();
        (track_color, fill_color, thumb_fill, thumb_ring)
    }

    /// Computes horizontal `(track_x, track_w)` inside `bounds` leaving full clearance for thumbs and outer rings.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Canvas bounds rectangle in logical pixels.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Left track origin `track_x` and clamped track width `track_w`.
    #[must_use]
    pub fn track_span(bounds: Rect) -> (f32, f32) {
        let pad_x: f32 = RANGE_SLIDER_THUMB_RADIUS + RANGE_SLIDER_HALO_RADIUS_PAD;
        let track_w: f32 = (bounds.get_width() - pad_x * 2.0).max(8.0);
        let track_x: f32 = bounds.get_x() + pad_x;
        (track_x, track_w)
    }

    /// Resolves which thumb a pointer press should grab, preventing lock-in when `low == high` at `min`, `mid`, or `max`.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32)` - Current `(low, high)` range values.
    /// - `(f32, f32)` - Domain `(min, max)` bounds.
    /// - `f32` - Pointer-mapped candidate value inside `[min, max]`.
    /// - `f32` - Pointer horizontal coordinate in logical pixels.
    /// - `f32` - Pixel X center of the stacked thumbs when `low == high`.
    ///
    /// # Returns
    ///
    /// - `EuvRangeThumbPick` - Selected thumb (`Low`, `High`) or `PendingSplit` for interior stacked drag disambiguation.
    #[must_use]
    pub fn pick_thumb_on_press(
        range: (f32, f32),
        domain: (f32, f32),
        target_val: f32,
        pointer_x: f32,
        anchor_x: f32,
    ) -> EuvRangeThumbPick {
        let (cur_lo, cur_hi): (f32, f32) = range;
        let (min_v, max_v): (f32, f32) = domain;
        let span: f32 = (max_v - min_v).max(0.001);
        let eps: f32 = span * RANGE_SLIDER_PCT_EPS;
        if (cur_hi - cur_lo).abs() <= eps {
            if cur_hi >= max_v - eps {
                return EuvRangeThumbPick::Low;
            }
            if cur_lo <= min_v + eps {
                return EuvRangeThumbPick::High;
            }
            if pointer_x > anchor_x + RANGE_SLIDER_SPLIT_CLICK_PX {
                return EuvRangeThumbPick::High;
            }
            if pointer_x < anchor_x - RANGE_SLIDER_SPLIT_CLICK_PX {
                return EuvRangeThumbPick::Low;
            }
            return EuvRangeThumbPick::PendingSplit;
        }
        if (target_val - cur_hi).abs() < (target_val - cur_lo).abs() {
            EuvRangeThumbPick::High
        } else {
            EuvRangeThumbPick::Low
        }
    }

    /// Resolves a deferred interior stacked-thumb split from horizontal pointer movement.
    ///
    /// # Arguments
    ///
    /// - `f32` - Pointer X coordinate captured on pointer down.
    /// - `f32` - Current pointer X coordinate during pointer move.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - `Some(true)` for high thumb (`dx > 0`), `Some(false)` for low thumb (`dx < 0`), or `None` while within deadband.
    #[must_use]
    pub fn resolve_pending_split(press_x: f32, current_x: f32) -> Option<bool> {
        let dx: f32 = current_x - press_x;
        if dx >= RANGE_SLIDER_DRAG_DISAMBIG_PX {
            Some(true)
        } else if dx <= -RANGE_SLIDER_DRAG_DISAMBIG_PX {
            Some(false)
        } else {
            None
        }
    }

    /// Emits display-list draw commands for the range slider track, zero-sliver active fill bar, overlap separation cutout, active z-order thumbs, and unified stacked-dual-thumb indicator.
    ///
    /// # Arguments
    ///
    /// - `&mut DisplayList` - Target display list receiving draw commands.
    /// - `Rect` - Slider canvas bounds in logical pixels.
    /// - `(f32, f32)` - Active `(low, high)` values.
    /// - `(f32, f32)` - Domain `(min, max)` bounds.
    /// - `(bool, bool)` - `(active_is_high, is_dragging)` interaction flags controlling top z-order and focus halo.
    /// - `ThemePalette` - Live theme palette for Light and Dark mode rendering.
    pub fn paint_slider_commands(
        display_list: &mut DisplayList,
        bounds: Rect,
        range: (f32, f32),
        domain: (f32, f32),
        thumb_state: (bool, bool),
        palette: ThemePalette,
    ) {
        Self::paint_slider_commands_styled(
            display_list,
            bounds,
            range,
            domain,
            thumb_state,
            palette,
            (None, None, None),
        );
    }

    /// Emits display-list commands for the range slider track, fill, and thumbs with optional part overrides.
    ///
    /// # Arguments
    ///
    /// - `&mut DisplayList` - Target display list receiving draw commands.
    /// - `Rect` - Slider canvas bounds in logical pixels.
    /// - `(f32, f32)` - Active `(low, high)` values.
    /// - `(f32, f32)` - Domain `(min, max)` bounds.
    /// - `(bool, bool)` - `(active_is_high, is_dragging)` interaction flags.
    /// - `ThemePalette` - Live theme palette.
    /// - `(Option<Style>, Option<Style>, Option<Style>)` - Optional `(track, fill, thumb)` overrides.
    pub(crate) fn paint_slider_commands_styled(
        display_list: &mut DisplayList,
        bounds: Rect,
        range: (f32, f32),
        domain: (f32, f32),
        thumb_state: (bool, bool),
        palette: ThemePalette,
        part_overrides: (Option<Style>, Option<Style>, Option<Style>),
    ) {
        let (mut track_color, mut fill_color, mut thumb_fill, mut thumb_ring): (
            Color,
            Color,
            Color,
            Color,
        ) = Self::palette_colors(palette);
        if let Some(bg) = part_overrides
            .0
            .and_then(|st: Style| st.get_paint().background_color())
        {
            track_color = bg;
        }
        if let Some(bg) = part_overrides
            .1
            .and_then(|st: Style| st.get_paint().background_color())
        {
            fill_color = bg;
        }
        if let Some(thumb_st) = part_overrides.2 {
            let tp: PaintStyle = thumb_st.get_paint();
            if let Some(bg) = tp.background_color() {
                thumb_fill = bg;
            }
            if tp.get_border() != PaintStyle::default().get_border() {
                thumb_ring = tp.get_border().get_color();
            }
        }
        let cutout_bg: Color = palette.get_background();
        let (min_v, max_v): (f32, f32) = domain;
        let span: f32 = (max_v - min_v).max(0.001);
        let lo_pct: f32 = ((range.0 - min_v) / span).clamp(0.0, 1.0);
        let hi_pct: f32 = ((range.1 - min_v) / span).clamp(lo_pct, 1.0);
        let (active_is_high, is_dragging): (bool, bool) = thumb_state;
        let track_h: f32 = RANGE_SLIDER_TRACK_HEIGHT;
        let track_y: f32 = bounds.get_y() + (bounds.get_height() - track_h) * 0.5;
        let (track_x, track_w): (f32, f32) = Self::track_span(bounds);
        let track_rect: Rect = Rect::new(track_x, track_y, track_w, track_h);
        let pill_radius: CornerRadius = CornerRadius::all(RADIUS_PILL);
        let lo_cx: f32 = (track_x + track_w * lo_pct).clamp(track_x, track_rect.right());
        let hi_cx: f32 = (track_x + track_w * hi_pct).clamp(lo_cx, track_rect.right());
        let thumb_cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
        let active_px_w: f32 = (hi_cx - lo_cx).max(0.0);
        if hi_pct - lo_pct <= RANGE_SLIDER_PCT_EPS || active_px_w <= RANGE_SLIDER_ACTIVE_BAR_MIN_PX
        {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: track_rect,
                color: track_color,
                radius: pill_radius,
                border: Border::default(),
            });
        } else if lo_pct <= RANGE_SLIDER_PCT_EPS && hi_pct >= 1.0 - RANGE_SLIDER_PCT_EPS {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: track_rect,
                color: fill_color,
                radius: pill_radius,
                border: Border::default(),
            });
        } else {
            let left_w: f32 = (lo_cx - track_x).max(0.0);
            let right_w: f32 = (track_rect.right() - hi_cx).max(0.0);
            display_list.push(DrawCommand::PushRoundedClip {
                rect: track_rect,
                radius: pill_radius,
            });
            if left_w > 0.0 {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(track_x, track_y, left_w, track_h),
                    color: track_color,
                    radius: CornerRadius::all(0.0),
                    border: Border::default(),
                });
            }
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(lo_cx, track_y, active_px_w, track_h),
                color: fill_color,
                radius: CornerRadius::all(0.0),
                border: Border::default(),
            });
            if right_w > 0.0 {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(hi_cx, track_y, right_w, track_h),
                    color: track_color,
                    radius: CornerRadius::all(0.0),
                    border: Border::default(),
                });
            }
            display_list.push(DrawCommand::PopClip);
        }
        let thumb_r: f32 = RANGE_SLIDER_THUMB_RADIUS;
        let thumb_d: f32 = thumb_r * 2.0;
        let is_coincident: bool = active_px_w <= RANGE_SLIDER_COINCIDENT_PX_EPS;
        let is_overlapping: bool =
            !is_coincident && active_px_w < thumb_d + RANGE_SLIDER_OVERLAP_CUTOUT_PAD * 2.0;
        if is_coincident {
            let stack_cx: f32 = (lo_cx + hi_cx) * 0.5;
            let halo_r: f32 = thumb_r + RANGE_SLIDER_HALO_RADIUS_PAD;
            let halo_alpha: f32 = if is_dragging { 0.30 } else { 0.18 };
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    stack_cx - halo_r,
                    thumb_cy - halo_r,
                    halo_r * 2.0,
                    halo_r * 2.0,
                ),
                color: fill_color.multiply_alpha(halo_alpha),
                radius: pill_radius,
                border: Border::default(),
            });
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(stack_cx - thumb_r, thumb_cy - thumb_r, thumb_d, thumb_d),
                color: thumb_fill,
                radius: pill_radius,
                border: Border::new(RANGE_SLIDER_THUMB_RING_WIDTH, thumb_ring),
            });
            let grip_radius: CornerRadius = CornerRadius::all(RANGE_SLIDER_STACKED_GRIP_W * 0.5);
            let grip_y: f32 = thumb_cy - RANGE_SLIDER_STACKED_GRIP_H * 0.5;
            for offset_x in [
                -RANGE_SLIDER_STACKED_GRIP_OFFSET_X,
                RANGE_SLIDER_STACKED_GRIP_OFFSET_X,
            ] {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(
                        stack_cx + offset_x - RANGE_SLIDER_STACKED_GRIP_W * 0.5,
                        grip_y,
                        RANGE_SLIDER_STACKED_GRIP_W,
                        RANGE_SLIDER_STACKED_GRIP_H,
                    ),
                    color: thumb_ring,
                    radius: grip_radius,
                    border: Border::default(),
                });
            }
        } else {
            let (back_cx, front_cx): (f32, f32) = if active_is_high {
                (lo_cx, hi_cx)
            } else {
                (hi_cx, lo_cx)
            };
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(back_cx - thumb_r, thumb_cy - thumb_r, thumb_d, thumb_d),
                color: thumb_fill,
                radius: pill_radius,
                border: Border::new(RANGE_SLIDER_THUMB_RING_WIDTH, thumb_ring),
            });
            if is_dragging {
                let halo_r: f32 = thumb_r + RANGE_SLIDER_HALO_RADIUS_PAD;
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(
                        front_cx - halo_r,
                        thumb_cy - halo_r,
                        halo_r * 2.0,
                        halo_r * 2.0,
                    ),
                    color: fill_color.multiply_alpha(0.24),
                    radius: pill_radius,
                    border: Border::default(),
                });
            }
            if is_overlapping {
                let cutout_r: f32 = thumb_r + RANGE_SLIDER_OVERLAP_CUTOUT_PAD;
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(
                        front_cx - cutout_r,
                        thumb_cy - cutout_r,
                        cutout_r * 2.0,
                        cutout_r * 2.0,
                    ),
                    color: cutout_bg,
                    radius: pill_radius,
                    border: Border::default(),
                });
            }
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(front_cx - thumb_r, thumb_cy - thumb_r, thumb_d, thumb_d),
                color: thumb_fill,
                radius: pill_radius,
                border: Border::new(RANGE_SLIDER_THUMB_RING_WIDTH, thumb_ring),
            });
        }
    }
}

/// Component rendering implementation for [`EuvRangeSlider`].
impl EuvRangeSlider {
    /// Renders `EuvRangeSlider` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geometry: ThemeGeometry = init_tok.get_geometry();
        let range_sig: Signal<(f32, f32)> = self.get_range();
        let min_v: f32 = self.get_min();
        let max_v: f32 = self.get_max().max(min_v + 0.001);
        let step_v: f32 = self.get_step();
        let min_sep: f32 = self.get_min_separation();
        let disabled: bool = self.get_disabled();
        let Self { style, parts, .. } = self;
        let track_ov: Option<Style> = parts.get(EuvUiPart::Track);
        let fill_ov: Option<Style> = parts.get(EuvUiPart::Fill);
        let thumb_ov: Option<Style> = parts.get(EuvUiPart::Thumb);
        let badge_ov: Option<Style> = parts.get(EuvUiPart::Badge);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let span: f32 = (max_v - min_v).max(0.001);
        let init_raw: (f32, f32) = range_sig.get_untracked();
        let init_pair: (f32, f32) =
            Self::clamp_and_snap(init_raw.0, init_raw.1, min_v, max_v, step_v, min_sep, false);
        let _: bool = range_sig.set_if_changed(init_pair);
        let active_thumb_high: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let pending_split: Rc<Cell<Option<f32>>> = Rc::new(Cell::new(None));
        let active_paint: Rc<Cell<bool>> = Rc::clone(&active_thumb_high);
        let drag_paint: Rc<Cell<bool>> = Rc::clone(&dragging);
        let paint_range_slider = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            Self::paint_slider_commands_styled(
                display_list,
                bounds,
                range_sig.get_untracked(),
                (min_v, max_v),
                (active_paint.get(), drag_paint.get()),
                live_p,
                (track_ov, fill_ov, thumb_ov),
            );
        };
        let badge_surface: SurfaceColors = init_palette.surface(SurfaceRole::Secondary);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(40.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Interact::StopEvent(Toggle::On)
            if disabled { Paint::Opacity(Opacity::Number(PICKER_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let badge_style: Style = style! {
            Width::Min(Length::Number(44.0))
            Height::Size(Length::Number(24.0))
            Space::Padding(Edges::symmetric(0.0, SPACE_XS))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(badge_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), badge_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_sm()))
        }
        .with_overrides(badge_ov);
        let badge_text_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(badge_surface.get_fg())
        }
        .with_overrides(label_ov);
        let canvas_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Height::Size(Length::Number(40.0))
            Interact::StopEvent(Toggle::On)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let low_text = move || -> String { format!("{:.1}", range_sig.get().0) };
        let high_text = move || -> String { format!("{:.1}", range_sig.get().1) };
        let mut lo_badge_node: NodeId = NodeId::default();
        let mut lo_txt_node: NodeId = NodeId::default();
        let mut track_node: NodeId = NodeId::default();
        let mut hi_badge_node: NodeId = NodeId::default();
        let mut hi_txt_node: NodeId = NodeId::default();
        let root: NodeId = view! {
            row {
                style: root_style
                row {
                    node_ref: lo_badge_node
                    style: badge_style
                    text {
                        node_ref: lo_txt_node
                        style: badge_text_style
                        { low_text }
                    }
                }
                canvas {
                    node_ref: track_node
                    style: canvas_style
                    painter: paint_range_slider
                }
                row {
                    node_ref: hi_badge_node
                    style: badge_style
                    text {
                        node_ref: hi_txt_node
                        style: badge_text_style
                        { high_text }
                    }
                }
            }
        };
        let scene_down: WeakSceneHandle = ctx.get_scene().downgrade();
        let drag_down: Rc<Cell<bool>> = Rc::clone(&dragging);
        let thumb_down: Rc<Cell<bool>> = Rc::clone(&active_thumb_high);
        let split_down: Rc<Cell<Option<f32>>> = Rc::clone(&pending_split);
        ctx.on_pointer_down(track_node, move |ui_event: &Event| {
            if disabled {
                return;
            }
            drag_down.set(true);
            split_down.set(None);
            if let EventKind::PointerDown(pos) = ui_event.get_kind()
                && let Some(bounds) = scene_down.node_screen_bounds(track_node)
            {
                let (track_x, track_w): (f32, f32) = Self::track_span(bounds);
                let frac: f32 = ((pos.get_x() - track_x) / track_w).clamp(0.0, 1.0);
                let target_val: f32 = min_v + frac * span;
                let (cur_lo, cur_hi): (f32, f32) = range_sig.get_untracked();
                let anchor_pct: f32 = ((cur_lo - min_v) / span).clamp(0.0, 1.0);
                let anchor_x: f32 = track_x + track_w * anchor_pct;
                let pick: EuvRangeThumbPick = Self::pick_thumb_on_press(
                    (cur_lo, cur_hi),
                    (min_v, max_v),
                    target_val,
                    pos.get_x(),
                    anchor_x,
                );
                match pick {
                    EuvRangeThumbPick::High => {
                        thumb_down.set(true);
                        let next_pair: (f32, f32) = Self::clamp_and_snap(
                            cur_lo, target_val, min_v, max_v, step_v, min_sep, true,
                        );
                        let _: bool = range_sig.set_if_changed(next_pair);
                    }
                    EuvRangeThumbPick::Low => {
                        thumb_down.set(false);
                        let next_pair: (f32, f32) = Self::clamp_and_snap(
                            target_val, cur_hi, min_v, max_v, step_v, min_sep, false,
                        );
                        let _: bool = range_sig.set_if_changed(next_pair);
                    }
                    EuvRangeThumbPick::PendingSplit => {
                        split_down.set(Some(pos.get_x()));
                    }
                }
                scene_down.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(track_node, DIRTY_PAINT);
                    },
                    (),
                );
            }
        });
        let scene_move: WeakSceneHandle = ctx.get_scene().downgrade();
        let drag_move: Rc<Cell<bool>> = Rc::clone(&dragging);
        let thumb_move: Rc<Cell<bool>> = Rc::clone(&active_thumb_high);
        let split_move: Rc<Cell<Option<f32>>> = Rc::clone(&pending_split);
        ctx.on_pointer_move(track_node, move |ui_event: &Event| {
            if disabled || !drag_move.get() {
                return;
            }
            if let EventKind::PointerMove(pos) = ui_event.get_kind()
                && let Some(bounds) = scene_move.node_screen_bounds(track_node)
            {
                let (track_x, track_w): (f32, f32) = Self::track_span(bounds);
                let frac: f32 = ((pos.get_x() - track_x) / track_w).clamp(0.0, 1.0);
                let target_val: f32 = min_v + frac * span;
                if let Some(press_x) = split_move.get() {
                    let Some(resolved_high) = Self::resolve_pending_split(press_x, pos.get_x())
                    else {
                        return;
                    };
                    split_move.set(None);
                    thumb_move.set(resolved_high);
                }
                let (cur_lo, cur_hi): (f32, f32) = range_sig.get_untracked();
                let is_high: bool = thumb_move.get();
                let next_pair: (f32, f32) = if is_high {
                    Self::clamp_and_snap(cur_lo, target_val, min_v, max_v, step_v, min_sep, true)
                } else {
                    Self::clamp_and_snap(target_val, cur_hi, min_v, max_v, step_v, min_sep, false)
                };
                let _: bool = range_sig.set_if_changed(next_pair);
                scene_move.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(track_node, DIRTY_PAINT);
                    },
                    (),
                );
            }
        });
        let scene_up: WeakSceneHandle = ctx.get_scene().downgrade();
        let drag_up: Rc<Cell<bool>> = Rc::clone(&dragging);
        let split_up: Rc<Cell<Option<f32>>> = Rc::clone(&pending_split);
        ctx.on_pointer_up(track_node, move |_: &Event| {
            drag_up.set(false);
            split_up.set(None);
            scene_up.with_write(
                |tree: &mut SceneTree| {
                    tree.mark_dirty(track_node, DIRTY_PAINT);
                },
                (),
            );
        });
        let scene_cancel: WeakSceneHandle = ctx.get_scene().downgrade();
        let drag_cancel: Rc<Cell<bool>> = Rc::clone(&dragging);
        let split_cancel: Rc<Cell<Option<f32>>> = Rc::clone(&pending_split);
        ctx.on_pointer_cancel(track_node, move |_: &Event| {
            drag_cancel.set(false);
            split_cancel.set(None);
            scene_cancel.with_write(
                |tree: &mut SceneTree| {
                    tree.mark_dirty(track_node, DIRTY_PAINT);
                },
                (),
            );
        });
        let scene_key: WeakSceneHandle = ctx.get_scene().downgrade();
        let thumb_key: Rc<Cell<bool>> = Rc::clone(&active_thumb_high);
        ctx.on_key(track_node, move |ui_event: &Event| {
            if disabled {
                return;
            }
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            let delta: f32 = if step_v > 0.0 { step_v } else { span * 0.05 };
            let (cur_lo, cur_hi): (f32, f32) = range_sig.get_untracked();
            let eps: f32 = span * RANGE_SLIDER_PCT_EPS;
            let coincident: bool = (cur_hi - cur_lo).abs() <= eps;
            let mut is_high: bool = thumb_key.get();
            let next_pair: Option<(f32, f32)> = match code {
                KeyCode::ArrowLeft | KeyCode::ArrowDown => {
                    if coincident && cur_lo > min_v + eps {
                        is_high = false;
                        thumb_key.set(false);
                    }
                    Some(if is_high {
                        Self::clamp_and_snap(
                            cur_lo,
                            cur_hi - delta,
                            min_v,
                            max_v,
                            step_v,
                            min_sep,
                            true,
                        )
                    } else {
                        Self::clamp_and_snap(
                            cur_lo - delta,
                            cur_hi,
                            min_v,
                            max_v,
                            step_v,
                            min_sep,
                            false,
                        )
                    })
                }
                KeyCode::ArrowRight | KeyCode::ArrowUp => {
                    if coincident && cur_hi < max_v - eps {
                        is_high = true;
                        thumb_key.set(true);
                    }
                    Some(if is_high {
                        Self::clamp_and_snap(
                            cur_lo,
                            cur_hi + delta,
                            min_v,
                            max_v,
                            step_v,
                            min_sep,
                            true,
                        )
                    } else {
                        Self::clamp_and_snap(
                            cur_lo + delta,
                            cur_hi,
                            min_v,
                            max_v,
                            step_v,
                            min_sep,
                            false,
                        )
                    })
                }
                KeyCode::Tab => {
                    thumb_key.set(!is_high);
                    scene_key.with_write(
                        |tree: &mut SceneTree| {
                            tree.mark_dirty(track_node, DIRTY_PAINT);
                        },
                        (),
                    );
                    None
                }
                _ => None,
            };
            if let Some(pair) = next_pair {
                let _: bool = range_sig.set_if_changed(pair);
                scene_key.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(track_node, DIRTY_PAINT);
                    },
                    (),
                );
            }
        });
        let drag_bg: Rc<Cell<bool>> = Rc::clone(&dragging);
        let split_bg: Rc<Cell<Option<f32>>> = Rc::clone(&pending_split);
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let scene_watch: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    drag_bg.set(false);
                    split_bg.set(None);
                }
            });
            Effect::new(move || {
                let (next_lo, next_hi): (f32, f32) = range_sig.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let b_surf: SurfaceColors = live_p.surface(SurfaceRole::Secondary);
                scene_watch.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(t_node) = tree.get_node_mut(track_node)
                            && let Some(a11y) = t_node.get_mut_a11y().as_mut()
                        {
                            let _: &mut A11yProps =
                                a11y.set_value(format!("{next_lo:.1} - {next_hi:.1}"));
                        }
                        for (b_id, t_id) in
                            [(lo_badge_node, lo_txt_node), (hi_badge_node, hi_txt_node)]
                        {
                            if let Some(bn) = tree.get_node_mut(b_id) {
                                let _: &mut PaintStyle = bn
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(b_surf.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        b_surf.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(
                                    bn.get_mut_style().get_mut_paint(),
                                    badge_ov,
                                );
                                tree.mark_dirty(b_id, DIRTY_PAINT);
                            }
                            if let Some(tn) = tree.get_node_mut(t_id) {
                                let _: &mut TextStyle =
                                    tn.get_mut_style().get_mut_text().set_color(b_surf.get_fg());
                                EuvPartStyles::reapply_text_overrides(
                                    tn.get_mut_style().get_mut_text(),
                                    label_ov,
                                );
                                tree.mark_dirty(t_id, DIRTY_PAINT);
                            }
                        }
                        tree.mark_dirty(track_node, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(t_node) = tree.get_node_mut(track_node) {
                    let mut a11y: A11yProps =
                        A11yProps::new(A11yRole::Slider, RANGE_SLIDER_A11Y_LABEL.to_string());
                    let _: &mut A11yProps =
                        a11y.set_value(format!("{:.1} - {:.1}", init_pair.0, init_pair.1));
                    let _: &mut A11yProps = a11y.set_disabled(disabled);
                    let _: &mut SceneNode = t_node.set_a11y(Some(a11y));
                }
                mark_theme_owned(
                    tree,
                    &[
                        track_node,
                        lo_badge_node,
                        lo_txt_node,
                        hi_badge_node,
                        hi_txt_node,
                    ],
                );
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent helpers and formatting utilities for `EuvUploadFileItem`.
impl EuvUploadFileItem {
    /// Sets the upload percentage clamped to `0..=100` fluently.
    ///
    /// # Arguments
    ///
    /// - `u8` - Progress percentage (`0..=100`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated upload item.
    #[must_use]
    pub fn progress(mut self, progress: u8) -> Self {
        let _: &mut Self = self.set_progress(progress.min(100));
        self
    }

    /// Sets the transfer status fluently.
    ///
    /// # Arguments
    ///
    /// - `EuvUploadStatus` - Lifecycle upload status.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated upload item.
    #[must_use]
    pub fn status(mut self, status: EuvUploadStatus) -> Self {
        let _: &mut Self = self.set_status(status);
        self
    }

    /// Sets the error detail caption fluently.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Error description text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated upload item.
    #[must_use]
    pub fn error_message<TextValue>(mut self, message: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_error_message(message.into());
        self
    }

    /// Formats any byte size into human-readable `B` / `KB` / `MB` / `GB` notation.
    ///
    /// # Arguments
    ///
    /// - `u64` - File size in bytes.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted byte size label.
    #[must_use]
    pub fn format_size(bytes: u64) -> String {
        format_file_size_bytes(bytes)
    }

    /// Returns this item's formatted size string.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted byte size label.
    #[must_use]
    pub fn formatted_size(&self) -> String {
        format_file_size_bytes(self.get_size_bytes())
    }
}

/// Callback builders, queue validation, and state mutations for `EuvFileUpload`.
impl EuvFileUpload {
    /// Attaches a dropzone activation callback invoked on click/tap.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Event callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated upload component.
    #[must_use]
    pub fn on_pick<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let _: &mut Self = self.set_on_pick(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Attaches a retry callback invoked with the failed item's `id`.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Retry callback receiving `&str` item id.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated upload component.
    #[must_use]
    pub fn on_retry<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str) + 'static,
    {
        let _: &mut Self = self.set_on_retry(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Attaches a removal callback invoked with the removed item's `id`.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Removal callback receiving `&str` item id.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated upload component.
    #[must_use]
    pub fn on_remove<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str) + 'static,
    {
        let _: &mut Self = self.set_on_remove(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Validates a candidate file against `accept`, `max_size_bytes`, and `max_files` constraints.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate file name.
    /// - `u64` - Candidate file size in bytes.
    /// - `usize` - Number of files already present in the queue.
    /// - `&[String]` - Accepted extension patterns (empty accepts all).
    /// - `u64` - Maximum allowed size in bytes (`0` disables limit).
    /// - `usize` - Maximum allowed queue length (`0` disables limit).
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` if valid, or `Err(String)` explaining the rejection.
    pub fn validate_candidate(
        name: &str,
        size_bytes: u64,
        current_count: usize,
        accept: &[String],
        max_size_bytes: u64,
        max_files: usize,
    ) -> Result<(), String> {
        if name.trim().is_empty() {
            return Err(ERR_UPLOAD_EMPTY_NAME.to_string());
        }
        if max_files > 0 && current_count >= max_files {
            return Err(ERR_UPLOAD_MAX_FILES.to_string());
        }
        if !matches_accept_list(name, accept) {
            return Err(ERR_UPLOAD_UNSUPPORTED_TYPE.to_string());
        }
        if max_size_bytes > 0 && size_bytes > max_size_bytes {
            return Err(format!(
                "File exceeds maximum size of {}.",
                format_file_size_bytes(max_size_bytes)
            ));
        }
        Ok(())
    }

    /// Validates and appends `item` into the reactive `files` queue.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<EuvUploadFileItem>>` - Reactive upload queue signal.
    /// - `EuvUploadFileItem` - Candidate file item to enqueue.
    /// - `&[String]` - Accepted extension patterns.
    /// - `u64` - Maximum allowed size in bytes (`0` unlimited).
    /// - `usize` - Maximum allowed queue count (`0` unlimited).
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when enqueued, or `Err(String)` on constraint rejection.
    pub fn try_add_file(
        files: Signal<Vec<EuvUploadFileItem>>,
        item: EuvUploadFileItem,
        accept: &[String],
        max_size_bytes: u64,
        max_files: usize,
    ) -> Result<(), String> {
        let mut next: Vec<EuvUploadFileItem> = files.get_untracked();
        Self::validate_candidate(
            item.get_name(),
            item.get_size_bytes(),
            next.len(),
            accept,
            max_size_bytes,
            max_files,
        )?;
        next.push(item);
        let _: bool = files.set(next);
        Ok(())
    }

    /// Resets a failed file item identified by `id` back to `Uploading` at `0%` progress.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<EuvUploadFileItem>>` - Reactive upload queue signal.
    /// - `&str` - Identifier of the item to retry.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the item was found and transitioned to `Uploading`.
    pub fn retry_file(files: Signal<Vec<EuvUploadFileItem>>, id: &str) -> bool {
        let mut next: Vec<EuvUploadFileItem> = files.get_untracked();
        let mut updated: bool = false;
        for entry in next.iter_mut() {
            if entry.get_id().as_str() == id {
                let _: &mut EuvUploadFileItem = entry
                    .set_status(EuvUploadStatus::Uploading)
                    .set_progress(0)
                    .set_error_message(String::new());
                updated = true;
                break;
            }
        }
        if updated {
            let _: bool = files.set(next);
        }
        updated
    }

    /// Removes the upload item matching `id` from the reactive `files` queue.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<EuvUploadFileItem>>` - Reactive upload queue signal.
    /// - `&str` - Identifier of the item to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an item was removed.
    pub fn remove_file(files: Signal<Vec<EuvUploadFileItem>>, id: &str) -> bool {
        let mut next: Vec<EuvUploadFileItem> = files.get_untracked();
        let before: usize = next.len();
        next.retain(|entry: &EuvUploadFileItem| entry.get_id().as_str() != id);
        if next.len() != before {
            let _: bool = files.set(next);
            return true;
        }
        false
    }

    /// Resolves contrast-safe, hover-invariant dropzone surface colors across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the pointer hovers the dropzone.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn dropzone_colors(palette: ThemePalette, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OutlineSurface, false, hovered, false)
    }
}

/// Component rendering implementation for [`EuvFileUpload`].
impl EuvFileUpload {
    /// Renders `EuvFileUpload` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geometry: ThemeGeometry = init_tok.get_geometry();
        let files_sig: Signal<Vec<EuvUploadFileItem>> = self.get_files();
        let max_size_bytes: u64 = self.get_max_size_bytes();
        let disabled: bool = self.get_disabled();
        let Self {
            accept,
            prompt,
            on_pick,
            on_retry,
            on_remove,
            style,
            parts,
            ..
        } = self;
        let dropzone_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Panel),
            parts.get(EuvUiPart::Trigger),
        );
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let subtitle_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Subtitle),
            parts.get(EuvUiPart::Description),
        );
        let list_ov: Option<Style> = parts.get(EuvUiPart::List);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let error_ov: Option<Style> = parts.get(EuvUiPart::Error);
        let resolved_prompt: String = if prompt.trim().is_empty() {
            FILE_UPLOAD_DEFAULT_PROMPT.to_string()
        } else {
            prompt.clone()
        };
        let mut meta_parts: Vec<String> = Vec::new();
        if !accept.is_empty() {
            meta_parts.push(format!("{FILE_META_ACCEPT_PREFIX}{}", accept.join(", ")));
        }
        if max_size_bytes > 0 {
            meta_parts.push(format!(
                "{FILE_META_MAX_SIZE_PREFIX}{}",
                format_file_size_bytes(max_size_bytes)
            ));
        }
        let meta_caption: String = meta_parts.join(" · ");
        let drop_idle: SurfaceColors = Self::dropzone_colors(init_palette, false);
        let drop_hover: SurfaceColors = Self::dropzone_colors(init_palette, true);
        let meta_fg: Color = init_palette
            .readable_foreground_with(init_palette.get_muted_foreground(), drop_idle.get_bg());
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
            if disabled { Paint::Opacity(Opacity::Number(PICKER_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let dropzone_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_LG))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(drop_idle.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), drop_idle.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_lg()))
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
        }
        .with_overrides(dropzone_ov);
        let prompt_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(drop_idle.get_fg())
        }
        .with_overrides(title_ov);
        let meta_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(meta_fg)
        }
        .with_overrides(subtitle_ov);
        let list_col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
        }
        .with_overrides(list_ov);
        let on_pick_cb: Option<EventHandler> = on_pick.clone();
        let on_drop_click = move |ui_event: &Event| {
            if disabled {
                return;
            }
            if let Some(cb) = on_pick_cb.as_ref()
                && let Ok(mut func) = cb.try_borrow_mut()
            {
                func(ui_event);
            }
        };
        let on_retry_cb: Option<EuvFileItemCallback> = on_retry.clone();
        let on_remove_cb: Option<EuvFileItemCallback> = on_remove.clone();
        let build_file_rows = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
            let muted_fg: Color =
                live_p.readable_foreground_with(live_p.get_muted_foreground(), c_surf.get_bg());
            let err_fg: Color =
                live_p.readable_foreground_with(live_p.get_destructive(), c_surf.get_bg());
            let items: Vec<EuvUploadFileItem> = files_sig.get();
            let mut rows: Vec<NodeId> = Vec::with_capacity(items.len());
            for item in items.into_iter() {
                let item_id: String = item.get_id().clone();
                let item_name: String = item.get_name().clone();
                let item_size: String = item.formatted_size();
                let item_progress: u8 = item.get_progress().min(100);
                let item_status: EuvUploadStatus = item.get_status();
                let item_error: String = item.get_error_message().clone();
                let (status_label, status_tone): (&str, EuvTone) = match item_status {
                    EuvUploadStatus::Pending => (FILE_STATUS_PENDING, EuvTone::Neutral),
                    EuvUploadStatus::Uploading => (FILE_STATUS_UPLOADING, EuvTone::Primary),
                    EuvUploadStatus::Done => (FILE_STATUS_DONE, EuvTone::Success),
                    EuvUploadStatus::Error => (FILE_STATUS_ERROR, EuvTone::Destructive),
                };
                let card_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Space::Gap(Length::Number(SPACE_XS))
                    Paint::Background(c_surf.get_bg())
                    Paint::Border(Border::new(live_g.get_border_width(), c_surf.get_border()))
                    Paint::Radius(Length::Number(live_g.get_radius_md()))
                }
                .with_overrides(item_ov);
                let top_row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let info_col_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(2.0))
                };
                let name_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(c_surf.get_fg())
                    Text::Overflow(TextOverflow::Ellipsis)
                };
                let size_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Color(muted_fg)
                };
                let actions_row_style: Style = style! {
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Flex::Shrink(FlexFactor::None)
                };
                let err_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Color(err_fg)
                }
                .with_overrides(error_ov);
                let retry_id: String = item_id.clone();
                let retry_cb_local: Option<EuvFileItemCallback> = on_retry_cb.clone();
                let retry_btn: NodeId = EuvButton::new(FILE_ACTION_RETRY.to_string(), live_tok)
                    .outline()
                    .small()
                    .disabled(disabled)
                    .on_click(move |_: &Event| {
                        let _: bool = Self::retry_file(files_sig, &retry_id);
                        if let Some(cb) = retry_cb_local.as_ref()
                            && let Ok(mut func) = cb.try_borrow_mut()
                        {
                            func(&retry_id);
                        }
                    })
                    .mount();
                let remove_id: String = item_id.clone();
                let remove_cb_local: Option<EuvFileItemCallback> = on_remove_cb.clone();
                let remove_btn: NodeId = EuvButton::new(FILE_ACTION_REMOVE.to_string(), live_tok)
                    .ghost()
                    .small()
                    .disabled(disabled)
                    .on_click(move |_: &Event| {
                        let _: bool = Self::remove_file(files_sig, &remove_id);
                        if let Some(cb) = remove_cb_local.as_ref()
                            && let Ok(mut func) = cb.try_borrow_mut()
                        {
                            func(&remove_id);
                        }
                    })
                    .mount();
                let progress_ratio: f32 = f32::from(item_progress) / 100.0;
                let progress_bar: NodeId = view! {
                    EuvProgress {
                        value: progress_ratio
                        tokens: live_tok
                    }
                };
                let status_badge: NodeId = view! {
                    EuvBadge {
                        label: status_label.to_string()
                        tone: status_tone
                        tokens: live_tok
                    }
                };
                let size_meta_text: String = format!("{item_size} · {item_progress}%");
                let item_error_a11y: String = item_error.clone();
                let row_node: NodeId = view! {
                    column {
                        style: card_style
                        role: A11yRole::ListItem
                        a11y_label: item_name.clone()
                        row {
                            style: top_row_style
                            column {
                                style: info_col_style
                                text {
                                    style: name_style
                                    { item_name }
                                }
                                text {
                                    style: size_style
                                    { size_meta_text }
                                }
                            }
                            row {
                                style: actions_row_style
                                { status_badge }
                                if item_status == EuvUploadStatus::Error {
                                    { retry_btn }
                                }
                                { remove_btn }
                            }
                        }
                        { progress_bar }
                        if item_status == EuvUploadStatus::Error && !item_error.trim().is_empty() {
                            text {
                                style: err_style
                                role: A11yRole::Alert
                                a11y_label: item_error_a11y
                                a11y_live_region: A11yLiveRegion::Assertive
                                { item_error }
                            }
                        }
                    }
                };
                rows.push(row_node);
            }
            rows
        };
        let mut dropzone_node: NodeId = NodeId::default();
        let mut prompt_node: NodeId = NodeId::default();
        let mut meta_node: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_style
                column {
                    node_ref: dropzone_node
                    style: dropzone_style
                    role: A11yRole::Button
                    a11y_label: FILE_UPLOAD_DROPZONE_A11Y.to_string()
                    a11y_disabled: disabled
                    on_click: on_drop_click
                    text {
                        node_ref: prompt_node
                        style: prompt_style
                        { resolved_prompt }
                    }
                    if !meta_caption.is_empty() {
                        text {
                            node_ref: meta_node
                            style: meta_style
                            { meta_caption }
                        }
                    }
                }
                column {
                    style: list_col_style
                    role: A11yRole::List
                    bind_children: build_file_rows
                }
            }
        };
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let d_idle: SurfaceColors = Self::dropzone_colors(live_p, false);
                let d_hov: SurfaceColors = Self::dropzone_colors(live_p, true);
                let m_fg: Color =
                    live_p.readable_foreground_with(live_p.get_muted_foreground(), d_idle.get_bg());
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(dz) = tree.get_node_mut(dropzone_node) {
                            let _: &mut PaintStyle = dz
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(d_idle.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    d_idle.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                dz.get_mut_style().get_mut_paint(),
                                dropzone_ov,
                            );
                            let mut h_paint: PaintStyle = dz.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(d_hov.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, dropzone_ov);
                            let _: &mut SceneNode = dz.set_hover_style(Some(h_paint));
                            tree.mark_dirty(dropzone_node, DIRTY_PAINT);
                        }
                        if let Some(pn) = tree.get_node_mut(prompt_node) {
                            let _: &mut TextStyle =
                                pn.get_mut_style().get_mut_text().set_color(d_idle.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                pn.get_mut_style().get_mut_text(),
                                title_ov,
                            );
                            tree.mark_dirty(prompt_node, DIRTY_PAINT);
                        }
                        if meta_node != NodeId::default()
                            && let Some(mn) = tree.get_node_mut(meta_node)
                        {
                            let _: &mut TextStyle =
                                mn.get_mut_style().get_mut_text().set_color(m_fg);
                            EuvPartStyles::reapply_text_overrides(
                                mn.get_mut_style().get_mut_text(),
                                subtitle_ov,
                            );
                            tree.mark_dirty(meta_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(dz) = tree.get_node_mut(dropzone_node) {
                    let mut h_paint: PaintStyle = dz.style_ref().get_paint();
                    let _: &mut PaintStyle = h_paint.set_background(Some(drop_hover.get_bg()));
                    EuvPartStyles::reapply_paint_overrides(&mut h_paint, dropzone_ov);
                    let _: &mut SceneNode = dz.set_hover_style(Some(h_paint));
                }
                let mut owned: Vec<NodeId> = vec![dropzone_node, prompt_node];
                if meta_node != NodeId::default() {
                    owned.push(meta_node);
                }
                mark_theme_owned(tree, &owned);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
