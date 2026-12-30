use super::*;

/// Semantic badge helpers for `EuvKanbanPriority`.
impl EuvKanbanPriority {
    /// Returns the human-readable display label for this priority level.
    ///
    /// # Arguments
    ///
    /// - `Self` - Priority enum variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display label string.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => KANBAN_PRIO_LOW,
            Self::Medium => KANBAN_PRIO_MEDIUM,
            Self::High => KANBAN_PRIO_HIGH,
            Self::Urgent => KANBAN_PRIO_URGENT,
            Self::Custom(_) => KANBAN_PRIO_CUSTOM,
        }
    }

    /// Maps this priority level to its semantic `EuvTone`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Priority enum variant.
    ///
    /// # Returns
    ///
    /// - `EuvTone` - Matching badge semantic tone.
    #[must_use]
    pub const fn tone(self) -> EuvTone {
        match self {
            Self::Low => EuvTone::Neutral,
            Self::Medium => EuvTone::Primary,
            Self::High => EuvTone::Warning,
            Self::Urgent => EuvTone::Destructive,
            Self::Custom(colors) => EuvTone::Custom(colors),
        }
    }
}

/// Fluent metadata builders for `EuvKanbanCard`.
impl EuvKanbanCard {
    /// Sets the card description summary fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source card.
    /// - `TextValue` - Description text convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated card.
    #[must_use]
    pub fn description<TextValue>(mut self, description: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_description(description.into());
        self
    }

    /// Sets the card priority level fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source card.
    /// - `EuvKanbanPriority` - Priority variant.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated card.
    #[must_use]
    pub fn priority(mut self, priority: EuvKanbanPriority) -> Self {
        self.set_priority(priority);
        self
    }

    /// Sets the card assignee name or initials fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source card.
    /// - `TextValue` - Assignee string convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated card.
    #[must_use]
    pub fn assignee<TextValue>(mut self, assignee: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_assignee(assignee.into());
        self
    }

    /// Sets the card tag list fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source card.
    /// - `Vec<String>` - Tag labels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated card.
    #[must_use]
    pub fn tags(mut self, tags: Vec<String>) -> Self {
        self.set_tags(tags);
        self
    }

    /// Computes compact 1-2 character uppercase avatar initials from the assignee name.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Card descriptor reference.
    ///
    /// # Returns
    ///
    /// - `String` - Uppercase initials string (empty when unassigned).
    #[must_use]
    pub fn assignee_initials(&self) -> String {
        let trimmed: &str = self.get_assignee().trim();
        if trimmed.is_empty() {
            return String::new();
        }
        let mut out: String = String::with_capacity(2);
        for word in trimmed.split_whitespace().take(2) {
            if let Some(ch) = word.chars().next() {
                for up in ch.to_uppercase() {
                    out.push(up);
                }
            }
        }
        if out.len() == 1 {
            let mut chars: Chars<'_> = trimmed.chars();
            let _: Option<char> = chars.next();
            if let Some(second) = chars.next() {
                for up in second.to_uppercase() {
                    out.push(up);
                }
            }
        }
        out
    }
}

/// Fluent builders and WIP helpers for `EuvKanbanColumn`.
impl EuvKanbanColumn {
    /// Sets an optional work-in-progress limit for this column.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source column.
    /// - `Option<usize>` - Optional WIP card count cap.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated column.
    #[must_use]
    pub fn wip_limit(mut self, limit: Option<usize>) -> Self {
        self.set_wip_limit(limit);
        self
    }

    /// Returns the configured optional work-in-progress limit safely without panicking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Column descriptor reference.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Configured WIP limit if set.
    #[must_use]
    pub fn wip_limit_value(&self) -> Option<usize> {
        let Self { wip_limit, .. } = self;
        *wip_limit
    }

    /// Replaces the column card list fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source column.
    /// - `Vec<EuvKanbanCard>` - Ordered cards for the column.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated column.
    #[must_use]
    pub fn cards(mut self, cards: Vec<EuvKanbanCard>) -> Self {
        self.set_cards(cards);
        self
    }

    /// Appends a single card to the column fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source column.
    /// - `EuvKanbanCard` - Card to append.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated column.
    #[must_use]
    pub fn card(mut self, card: EuvKanbanCard) -> Self {
        self.get_mut_cards().push(card);
        self
    }
}

/// Callback builders and card-transition helpers for `EuvKanbanBoard`.
impl EuvKanbanBoard {
    /// Binds a controlled reactive selected card identifier signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Kanban board.
    /// - `Signal<Option<String>>` - Controlled selected card ID signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Kanban board.
    #[must_use]
    pub fn selected_card(mut self, signal: Signal<Option<String>>) -> Self {
        self.set_selected_card(Some(signal));
        self
    }

    /// Registers a callback invoked whenever a card moves between columns.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Kanban board.
    /// - `CallbackFn` - Move callback receiving `(card_id, from_col, to_col)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Kanban board.
    #[must_use]
    pub fn on_move<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str, usize, usize) + 'static,
    {
        self.set_on_move(Some(Rc::new(callback)));
        self
    }

    /// Registers a callback invoked whenever a card is clicked or selected.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Kanban board.
    /// - `CallbackFn` - Selection callback receiving `card_id`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Kanban board.
    #[must_use]
    pub fn on_select<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_select(Some(Rc::new(callback)));
        self
    }

    /// Moves card `card_id` from column `from_col` to column `to_col`, returning updated columns on success.
    ///
    /// # Arguments
    ///
    /// - `&[EuvKanbanColumn]` - Current column slice.
    /// - `&str` - Identifier of the card to move.
    /// - `usize` - Source column index.
    /// - `usize` - Destination column index.
    ///
    /// # Returns
    ///
    /// - `Option<Vec<EuvKanbanColumn>>` - Updated columns when indices and card exist, or `None` if invalid.
    #[must_use]
    pub fn move_card(
        columns: &[EuvKanbanColumn],
        card_id: &str,
        from_col: usize,
        to_col: usize,
    ) -> Option<Vec<EuvKanbanColumn>> {
        if from_col == to_col || from_col >= columns.len() || to_col >= columns.len() {
            return None;
        }
        let card_pos: usize = columns[from_col]
            .get_cards()
            .iter()
            .position(|card: &EuvKanbanCard| card.get_id() == card_id)?;
        let mut next: Vec<EuvKanbanColumn> = columns.to_vec();
        let moved: EuvKanbanCard = next[from_col].get_mut_cards().remove(card_pos);
        next[to_col].get_mut_cards().push(moved);
        Some(next)
    }

    /// Returns `true` when `column` has a configured WIP limit and its card count exceeds that limit.
    ///
    /// # Arguments
    ///
    /// - `&EuvKanbanColumn` - Column descriptor reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the column is over its WIP limit.
    #[must_use]
    pub fn is_over_wip(column: &EuvKanbanColumn) -> bool {
        column
            .wip_limit_value()
            .is_some_and(|limit: usize| column.get_cards().len() > limit)
    }
}

/// Component rendering implementation for [`EuvKanbanBoard`].
impl EuvKanbanBoard {
    /// Renders `EuvKanbanBoard` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Kanban board descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted Kanban board root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let col_ov: Option<Style> = parts.get(EuvUiPart::Column);
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let desc_ov: Option<Style> = parts.get(EuvUiPart::Description);
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let columns_sig: Signal<Vec<EuvKanbanColumn>> = self.get_columns();
        let Self {
            selected_card,
            on_move,
            on_select,
            ..
        } = self;
        let sel_sig: Signal<Option<String>> = selected_card.unwrap_or_else(|| Signal::new(None));
        let bp_sig: Signal<Breakpoint> = use_breakpoint();
        let on_move_cb: Option<EuvKanbanMoveCallback> = on_move.clone();
        let on_select_cb: Option<EuvKanbanSelectCallback> = on_select.clone();
        let scroll_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(AlignItems::Start)
                Width::Size(Length::Percent(100.0))
                Height::Max(Length::Number(KANBAN_BOARD_MAX_HEIGHT))
                Layout::Overflow(Overflow::Scroll)
                Text::Color(live.get_palette().surface(SurfaceRole::Background).get_fg())
            };
            st.with_overrides(opt_style)
        };
        let lanes_row_style = move || -> Style {
            let expanded: bool = matches!(bp_sig.get(), Breakpoint::Expanded);
            let mut st: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Space::Gap(Length::Number(SPACE_MD))
                Space::Padding(Edges::all(SPACE_XS))
            };
            let lay: &mut LayoutStyle = st.get_mut_layout();
            if expanded {
                let _: &mut LayoutStyle = lay
                    .set_min_width(Length::Percent(100.0))
                    .set_flex_direction(FlexDirection::Row)
                    .set_align_items(AlignItems::Start);
            } else {
                let _: &mut LayoutStyle = lay
                    .set_width(Length::Percent(100.0))
                    .set_flex_direction(FlexDirection::Column)
                    .set_align_items(AlignItems::Stretch);
            }
            st
        };
        let board_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let expanded: bool = matches!(bp_sig.get(), Breakpoint::Expanded);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let cols: Vec<EuvKanbanColumn> = columns_sig.get();
            let selected_now: Option<String> = sel_sig.get();
            let col_count: usize = cols.len();
            let mut col_nodes: Vec<NodeId> = Vec::with_capacity(col_count);
            for (col_idx, column) in cols.iter().enumerate() {
                let card_count: usize = column.get_cards().len();
                let over_wip: bool = Self::is_over_wip(column);
                let count_label: String = match column.wip_limit_value() {
                    Some(limit) => format!("{card_count}/{limit}"),
                    None => format!("{card_count}"),
                };
                let count_tone: EuvTone = if over_wip {
                    EuvTone::Destructive
                } else {
                    EuvTone::Neutral
                };
                let mut card_nodes: Vec<NodeId> = Vec::with_capacity(card_count.max(1));
                if column.get_cards().is_empty() {
                    let empty_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Space::Padding(Edges::all(SPACE_MD))
                        Text::Size(Length::Number(12.5))
                        Text::Color(pal.get_muted_foreground())
                    }
                    .with_overrides(empty_ov);
                    let empty_node: NodeId = view! {
                        text {
                            style: empty_style
                            { KANBAN_EMPTY_COLUMN }
                        }
                    };
                    card_nodes.push(empty_node);
                } else {
                    for card in column.get_cards().iter() {
                        let card_id: String = card.get_id().clone();
                        let is_selected: bool = selected_now.as_deref() == Some(card_id.as_str());
                        let card_surface: SurfaceColors = pal.surface(SurfaceRole::Card);
                        let border_col: Color = if is_selected {
                            pal.get_primary()
                        } else {
                            card_surface.get_border()
                        };
                        let border_w: f32 = if is_selected {
                            (geo.get_border_width() + 1.0).max(2.0)
                        } else {
                            geo.get_border_width()
                        };
                        let id_sel: String = card_id.clone();
                        let cb_sel: Option<EuvKanbanSelectCallback> = on_select_cb.clone();
                        let on_card_click = move |_: &Event| {
                            let _: bool = sel_sig.set_if_changed(Some(id_sel.clone()));
                            if let Some(cb) = cb_sel.as_ref() {
                                cb(&id_sel);
                            }
                        };
                        let can_left: bool = col_idx > 0;
                        let can_right: bool = col_idx + 1 < col_count;
                        let id_left: String = card_id.clone();
                        let cb_left: Option<EuvKanbanMoveCallback> = on_move_cb.clone();
                        let on_left = move |_: &Event| {
                            if !can_left {
                                return;
                            }
                            let target_col: usize = col_idx - 1;
                            if let Some(updated) = Self::move_card(
                                &columns_sig.get_untracked(),
                                &id_left,
                                col_idx,
                                target_col,
                            ) {
                                let _: bool = columns_sig.set(updated);
                                if let Some(cb) = cb_left.as_ref() {
                                    cb(&id_left, col_idx, target_col);
                                }
                            }
                        };
                        let id_right: String = card_id.clone();
                        let cb_right: Option<EuvKanbanMoveCallback> = on_move_cb.clone();
                        let on_right = move |_: &Event| {
                            if !can_right {
                                return;
                            }
                            let target_col: usize = col_idx + 1;
                            if let Some(updated) = Self::move_card(
                                &columns_sig.get_untracked(),
                                &id_right,
                                col_idx,
                                target_col,
                            ) {
                                let _: bool = columns_sig.set(updated);
                                if let Some(cb) = cb_right.as_ref() {
                                    cb(&id_right, col_idx, target_col);
                                }
                            }
                        };
                        let cur_card_ov: Option<Style> = if is_selected {
                            EuvPartStyles::combine_optional(item_ov, active_item_ov)
                        } else {
                            item_ov
                        };
                        let card_box_style: Style = style! {
                            Flex::Direction(FlexDirection::Column)
                            Flex::Shrink(FlexFactor::None)
                            Width::Size(Length::Percent(100.0))
                            Space::Padding(Edges::all(SPACE_MD))
                            Space::Gap(Length::Number(SPACE_SM))
                            Paint::Background(card_surface.get_bg())
                            Paint::Border(Border::new(border_w, border_col))
                            Paint::Radius(Length::Number(geo.get_radius_md()))
                            Interact::Cursor(CursorIcon::Pointer)
                        }
                        .with_overrides(cur_card_ov);
                        let card_title_style: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Text::Size(Length::Number(13.5))
                            Text::Weight(FontWeight::SemiBold)
                            Text::Overflow(TextOverflow::Wrap)
                            Text::Color(card_surface.get_fg())
                        }
                        .with_overrides(title_ov);
                        let card_desc_style: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Text::Size(Length::Number(12.5))
                            Text::Overflow(TextOverflow::Wrap)
                            Text::Color(pal.get_muted_foreground())
                        }
                        .with_overrides(desc_ov);
                        let meta_row_style: Style = style! {
                            Flex::Direction(FlexDirection::Row)
                            Flex::Wrap(FlexWrap::Wrap)
                            Width::Size(Length::Percent(100.0))
                            Flex::JustifyContent(JustifyContent::SpaceBetween)
                            Flex::AlignItems(AlignItems::Center)
                            Space::Gap(Length::Number(SPACE_XS))
                        };
                        let tags_row_style: Style = style! {
                            Flex::Direction(FlexDirection::Row)
                            Flex::Wrap(FlexWrap::Wrap)
                            Flex::AlignItems(AlignItems::Center)
                            Space::Gap(Length::Number(SPACE_XS))
                        };
                        let move_row_style: Style = style! {
                            Flex::Direction(FlexDirection::Row)
                            Flex::Wrap(FlexWrap::Wrap)
                            Width::Size(Length::Percent(100.0))
                            Flex::JustifyContent(JustifyContent::SpaceBetween)
                            Flex::AlignItems(AlignItems::Center)
                            Space::Gap(Length::Number(SPACE_XS))
                        };
                        let mut tag_nodes: Vec<NodeId> = Vec::with_capacity(card.get_tags().len());
                        for tag_txt in card.get_tags().iter() {
                            let tag_el: NodeId = view! {
                                EuvTag {
                                    label: tag_txt.clone()
                                    tone: EuvTone::Neutral
                                    tokens: live
                                }
                            };
                            tag_nodes.push(tag_el);
                        }
                        let initials: String = card.assignee_initials();
                        let has_desc: bool = !card.get_description().trim().is_empty();
                        let has_assignee: bool = !initials.is_empty();
                        let has_tags: bool = !tag_nodes.is_empty();
                        let card_title_txt: String = card.get_title().clone();
                        let card_desc_txt: String = card.get_description().clone();
                        let a11y_card: String = card_title_txt.clone();
                        let prio: EuvKanbanPriority = card.get_priority();
                        let card_node: NodeId = view! {
                            column {
                                style: card_box_style
                                role: A11yRole::ListItem
                                a11y_label: a11y_card
                                on_click: on_card_click
                                row {
                                    style: meta_row_style
                                    EuvBadge {
                                        label: prio.label().to_string()
                                        tone: prio.tone()
                                        tokens: live
                                    }
                                    if has_assignee {
                                        EuvAvatar {
                                            initials: initials
                                            size: KANBAN_ASSIGNEE_AVATAR_SIZE
                                            tokens: live
                                        }
                                    }
                                }
                                text {
                                    style: card_title_style
                                    { card_title_txt }
                                }
                                if has_desc {
                                    text {
                                        style: card_desc_style
                                        { card_desc_txt }
                                    }
                                }
                                if has_tags {
                                    row {
                                        style: tags_row_style
                                        ..tag_nodes
                                    }
                                }
                                row {
                                    style: move_row_style
                                    EuvButton {
                                        label: KANBAN_MOVE_LEFT_LABEL.to_string()
                                        variant: EuvButtonVariant::Outline
                                        size: EuvButtonSize::Small
                                        disabled: !can_left
                                        tokens: live
                                        on_click: on_left
                                    }
                                    EuvButton {
                                        label: KANBAN_MOVE_RIGHT_LABEL.to_string()
                                        variant: EuvButtonVariant::Outline
                                        size: EuvButtonSize::Small
                                        disabled: !can_right
                                        tokens: live
                                        on_click: on_right
                                    }
                                }
                            }
                        };
                        card_nodes.push(card_node);
                    }
                }
                let muted_surface: SurfaceColors = pal.surface(SurfaceRole::Muted);
                let mut col_box_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(muted_surface.get_bg())
                    Paint::Border(Border::new(geo.get_border_width(), if over_wip { pal.get_destructive() } else { pal.get_border() }))
                    Paint::Radius(Length::Number(geo.get_radius_lg()))
                    Layout::Overflow(Overflow::Hidden)
                };
                if expanded {
                    let _: &mut LayoutStyle = col_box_style
                        .get_mut_layout()
                        .set_min_width(Length::Number(KANBAN_LANE_MIN_WIDTH))
                        .set_flex_grow(1.0)
                        .set_flex_shrink(0.0)
                        .set_flex_basis(Length::Number(KANBAN_LANE_MIN_WIDTH));
                } else {
                    let _: &mut LayoutStyle = col_box_style
                        .get_mut_layout()
                        .set_width(Length::Percent(100.0))
                        .set_min_width(Length::Number(0.0))
                        .set_flex_shrink(0.0);
                }
                col_box_style = col_box_style.with_overrides(col_ov);
                let col_header_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::Shrink(FlexFactor::None)
                    Width::Size(Length::Percent(100.0))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                }
                .with_overrides(header_ov);
                let lane_cards_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Height::Max(Length::Number(KANBAN_LANE_MAX_HEIGHT))
                    Space::Gap(Length::Number(SPACE_SM))
                    Layout::Overflow(Overflow::Scroll)
                };
                let col_lead_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                    Flex::Grow(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                };
                let col_bar_style: Style = style! {
                    Width::Size(Length::Number(4.0))
                    Height::Min(Length::Number(18.0))
                    Flex::AlignSelf(AlignSelf::Stretch)
                    Flex::Shrink(FlexFactor::None)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(if over_wip { pal.get_destructive() } else { pal.get_primary() })
                };
                let col_title_style: Style = style! {
                    Text::Size(Length::Number(14.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(muted_surface.get_fg())
                    Text::Overflow(TextOverflow::Ellipsis)
                };
                let col_title_txt: String = column.get_title().clone();
                let a11y_col: String = col_title_txt.clone();
                let col_node: NodeId = view! {
                    column {
                        style: col_box_style
                        role: A11yRole::List
                        a11y_label: a11y_col
                        row {
                            style: col_header_style
                            row {
                                style: col_lead_style
                                view {
                                    style: col_bar_style
                                }
                                text {
                                    style: col_title_style
                                    { col_title_txt }
                                }
                            }
                            EuvBadge {
                                label: count_label
                                tone: count_tone
                                tokens: live
                            }
                        }
                        scroll {
                            style: lane_cards_style
                            ..card_nodes
                        }
                    }
                };
                col_nodes.push(col_node);
            }
            col_nodes
        };
        view! {
            scroll {
                bind_style: scroll_style
                role: A11yRole::Region
                a11y_label: KANBAN_BOARD_A11Y_LABEL.to_string()
                view {
                    bind_style: lanes_row_style
                    bind_children: board_builder
                }
            }
        }
    }
}
