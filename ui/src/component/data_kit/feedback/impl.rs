use super::*;

/// Copyable builder for `EuvDescriptionItem`.
impl EuvDescriptionItem {
    /// Enables or disables the interactive copy button on this description item.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source description item.
    /// - `bool` - Whether the value displays a copy control.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated description item.
    #[must_use]
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.set_copyable(copyable);
        self
    }
}

/// Callback builder and responsive column helper for `EuvDescriptions`.
impl EuvDescriptions {
    /// Sets the target desktop column count (`1..=3`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source descriptions panel.
    /// - `u16` - Column count clamped to `1..=3`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptions panel.
    #[must_use]
    pub fn columns(mut self, columns: u16) -> Self {
        self.set_columns(Some(columns.clamp(1, 3)));
        self
    }

    /// Enables or disables bordered structured cell framing.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source descriptions panel.
    /// - `bool` - Whether cells display borders.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptions panel.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.set_bordered(Some(bordered));
        self
    }

    /// Registers a callback invoked when the user activates a copyable cell.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source descriptions panel.
    /// - `CallbackFn` - Callback receiving the copied value string slice.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptions panel.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_copy(Some(Rc::new(callback)));
        self
    }

    /// Resolves the responsive grid column count for `breakpoint` clamped to `1..=3`.
    ///
    /// # Arguments
    ///
    /// - `Breakpoint` - Live viewport breakpoint classification.
    /// - `u16` - Requested desktop column count (`1..=3`).
    ///
    /// # Returns
    ///
    /// - `u16` - Active grid column count (`1` on `Compact`, `1..=3` otherwise).
    #[must_use]
    pub fn resolve_columns(breakpoint: Breakpoint, columns: u16) -> u16 {
        let clamped: u16 = columns.clamp(1, 3);
        match breakpoint {
            Breakpoint::Compact => 1,
            Breakpoint::Medium => clamped.min(2),
            Breakpoint::Expanded => clamped,
        }
    }
}

/// Component rendering implementation for [`EuvDescriptions`].
impl EuvDescriptions {
    /// Renders `EuvDescriptions` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Descriptions descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted descriptions root node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let cell_ov: Option<Style> =
            EuvPartStyles::combine_optional(parts.get(EuvUiPart::Item), parts.get(EuvUiPart::Cell));
        let label_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let bp_sig: Signal<Breakpoint> = use_breakpoint();
        let Self {
            title,
            items,
            columns,
            bordered,
            on_copy,
            ..
        } = self;
        let req_cols: u16 = columns.unwrap_or(DESCRIPTIONS_DEFAULT_COLS).clamp(1, 3);
        let bordered: bool = bordered.unwrap_or(true);
        let title_owned: String = title.clone();
        let has_title: bool = !title_owned.trim().is_empty();
        let copied_idx: Signal<Option<usize>> = Signal::new(None);
        let copy_timer_slot: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        let mut copy_icon_nodes: Vec<NodeId> = Vec::new();
        let mut item_nodes: Vec<NodeId> = Vec::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            let label_txt: String = item.get_label().clone();
            let val_txt: String = item.get_value().clone();
            let is_copyable: bool = item.get_copyable();
            let cb_opt: Option<EuvFeedbackStrCallback> = on_copy.clone();
            let cell_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = live.get_palette();
                let geo: ThemeGeometry = live.get_geometry();
                let mut st: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Layout::Overflow(Overflow::Hidden)
                    Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                    Space::Gap(Length::Number(SPACE_XS))
                };
                if bordered {
                    let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
                    let _: &mut PaintStyle = st
                        .get_mut_paint()
                        .set_background(Some(card_s.get_bg()))
                        .set_border(Border::new(geo.get_border_width(), card_s.get_border()))
                        .set_radius(CornerRadius::all(geo.get_radius_md()));
                }
                st.with_overrides(cell_ov)
            };
            let lbl_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(12.0))
                    Text::Weight(FontWeight::Medium)
                    Text::Overflow(TextOverflow::Wrap)
                    Text::Color(live.get_palette().get_muted_foreground())
                }
                .with_overrides(label_ov)
            };
            let val_row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let val_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let card_s: SurfaceColors = live.get_palette().surface(SurfaceRole::Card);
                style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(13.5))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Overflow(TextOverflow::Wrap)
                    Text::Color(card_s.get_fg())
                }
                .with_overrides(text_ov)
            };
            let copy_btn_opt: Option<NodeId> = if is_copyable {
                let val_for_copy: String = val_txt.clone();
                let ctx_copy: Context = ctx.clone();
                let timer_for_copy: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
                let on_copy_click = move |_: &Event| {
                    let _: bool = ctx_copy.copy_to_clipboard(val_for_copy.as_str());
                    let _: bool = copied_idx.set_if_changed(Some(idx));
                    schedule_copy_feedback_reset(&ctx_copy, &timer_for_copy, move || {
                        let _: bool = copied_idx.set_if_changed(None);
                    });
                    if let Some(cb) = cb_opt.as_ref() {
                        cb(&val_for_copy);
                    }
                };
                let paint_copy = move |bounds: Rect, display_list: &mut DisplayList| {
                    let live: ThemeTokens = live_tokens_untracked(base_tokens);
                    let live_palette: ThemePalette = live.get_palette();
                    let is_copied: bool = copied_idx.get_untracked() == Some(idx);
                    let icon: EuvIconName = if is_copied {
                        EuvIconName::Check
                    } else {
                        EuvIconName::Copy
                    };
                    let fg: Color = if is_copied {
                        resolve_toolbar_success_icon_color(live_palette)
                    } else {
                        resolve_toolbar_action_surface(live_palette, false, false).get_fg()
                    };
                    draw_euv_icon(icon, bounds, display_list, fg);
                };
                let (copy_node, copy_icon_node): (NodeId, NodeId) =
                    EuvFullscreenButton::mount_toolbar_icon_button(
                        base_tokens,
                        DESC_COPY_A11Y_LABEL,
                        on_copy_click,
                        paint_copy,
                    );
                copy_icon_nodes.push(copy_icon_node);
                Some(copy_node)
            } else {
                None
            };
            let cell_node: NodeId = view! {
                column {
                    bind_style: cell_style
                    text {
                        bind_style: lbl_style
                        { label_txt }
                    }
                    row {
                        style: val_row_style
                        text {
                            bind_style: val_style
                            { val_txt }
                        }
                        if let Some(copy_el) = copy_btn_opt {
                            { copy_el }
                        }
                    }
                }
            };
            item_nodes.push(cell_node);
        }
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
        let heading_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(SPACE_SM))
        }
        .with_overrides(header_ov);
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
        let heading_txt_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Text::Size(Length::Number(live.get_geometry().get_font_heading()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(live.get_palette().surface(SurfaceRole::Card).get_fg())
            }
            .with_overrides(title_ov)
        };
        let grid_style = move || -> Style {
            let cols: u16 = Self::resolve_columns(bp_sig.get(), req_cols);
            style! {
                Layout::GridColumns(GridTracks::Count(cols))
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            }
        };
        let a11y_lbl: String = if has_title {
            title_owned.clone()
        } else {
            DESC_DEFAULT_A11Y_LABEL.to_string()
        };
        let root: NodeId = view! {
            column {
                bind_style: root_style
                role: A11yRole::Region
                a11y_label: a11y_lbl
                if has_title {
                    row {
                        style: heading_row_style
                        view {
                            bind_style: accent_bar_style
                        }
                        text {
                            bind_style: heading_txt_style
                            role: A11yRole::Heading
                            { title_owned }
                        }
                    }
                }
                grid {
                    bind_style: grid_style
                    ..item_nodes
                }
            }
        };
        if !copy_icon_nodes.is_empty() {
            let handle_copy: SceneHandle = ctx.get_scene().clone();
            let ctx_cleanup: Context = ctx.clone();
            let timer_cleanup: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
            let (copy_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                ReactiveRuntime::on_cleanup(move || {
                    let pending_id: u64 = timer_cleanup.replace(0);
                    if pending_id != 0 {
                        ctx_cleanup.cancel_timeout(pending_id);
                    }
                });
                Effect::new(move || {
                    let _: Option<usize> = copied_idx.get();
                    handle_copy.with_write(
                        |tree: &mut SceneTree| {
                            for &icon_id in copy_icon_nodes.iter() {
                                tree.mark_dirty(icon_id, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(root, copy_scope);
                },
                (),
            );
        }
        root
    }
}

/// Action builders and contrast helpers for `EuvResult`.
impl EuvResult {
    /// Attaches a primary call-to-action node beneath the result message.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source result panel.
    /// - `NodeId` - Mounted primary action node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated result panel.
    #[must_use]
    pub fn primary_action(mut self, node: NodeId) -> Self {
        self.set_primary_action(Some(node));
        self
    }

    /// Attaches a secondary action node beside the primary action.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source result panel.
    /// - `NodeId` - Mounted secondary action node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated result panel.
    #[must_use]
    pub fn secondary_action(mut self, node: NodeId) -> Self {
        self.set_secondary_action(Some(node));
        self
    }

    /// Resolves the WCAG-safe `SurfaceColors` for a `EuvResultStatus` emblem under `palette`.
    ///
    /// # Arguments
    ///
    /// - `EuvResultStatus` - Outcome status variant.
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired emblem surface colors.
    #[must_use]
    pub fn status_surface(status: EuvResultStatus, palette: ThemePalette) -> SurfaceColors {
        match status {
            EuvResultStatus::Success => palette.surface(SurfaceRole::Success),
            EuvResultStatus::Info => palette.surface(SurfaceRole::Primary),
            EuvResultStatus::Warning => palette.surface(SurfaceRole::Warning),
            EuvResultStatus::Error => palette.surface(SurfaceRole::Destructive),
            EuvResultStatus::Custom(colors) => colors,
        }
    }
}

/// Component rendering implementation for [`EuvResult`].
impl EuvResult {
    /// Renders `EuvResult` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Result panel descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted result panel root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let icon_ov: Option<Style> = parts.get(EuvUiPart::Icon);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let subtitle_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Description),
            parts.get(EuvUiPart::Subtitle),
        );
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let status: EuvResultStatus = self.get_status();
        let Self {
            title,
            subtitle,
            primary_action,
            secondary_action,
            ..
        } = self;
        let title_owned: String = title.clone();
        let subtitle_owned: String = subtitle.clone();
        let has_subtitle: bool = !subtitle_owned.trim().is_empty();
        let mut actions: Vec<NodeId> = Vec::with_capacity(2);
        if let Some(prim) = *primary_action {
            actions.push(prim);
        }
        if let Some(sec) = *secondary_action {
            actions.push(sec);
        }
        let has_actions: bool = !actions.is_empty();
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_2XL))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Space::Gap(Length::Number(SPACE_MD))
                Paint::Background(card_s.get_bg())
                Paint::Border(Border::new(geo.get_border_width(), card_s.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_xl()))
            };
            st.with_overrides(opt_style)
        };
        let icon_style: Style = style! {
            Width::Size(Length::Number(RESULT_ICON_SIZE))
            Height::Size(Length::Number(RESULT_ICON_SIZE))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(icon_ov);
        let paint_status = move |bounds: Rect, display_list: &mut DisplayList| {
            let live: ThemeTokens = live_tokens_untracked(base_tokens);
            draw_result_status_emblem(status, bounds, display_list, live.get_palette());
        };
        let title_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Text::Size(Length::Number(live.get_geometry().get_font_title()))
                Text::Weight(FontWeight::Bold)
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(live.get_palette().surface(SurfaceRole::Card).get_fg())
            }
            .with_overrides(title_ov)
        };
        let subtitle_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Max(Length::Number(520.0))
                Text::Size(Length::Number(live.get_geometry().get_font_body()))
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(live.get_palette().get_muted_foreground())
            }
            .with_overrides(subtitle_ov)
        };
        let actions_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, 0.0))
        }
        .with_overrides(actions_ov);
        let a11y_lbl: String = title_owned.clone();
        view! {
            column {
                bind_style: root_style
                role: A11yRole::Alert
                a11y_label: a11y_lbl
                a11y_live_region: A11yLiveRegion::Polite
                canvas {
                    style: icon_style
                    painter: paint_status
                }
                text {
                    bind_style: title_style
                    role: A11yRole::Heading
                    { title_owned }
                }
                if has_subtitle {
                    text {
                        bind_style: subtitle_style
                        { subtitle_owned }
                    }
                }
                if has_actions {
                    row {
                        style: actions_style
                        ..actions
                    }
                }
            }
        }
    }
}

/// Action builder for `EuvEmptyState`.
impl EuvEmptyState {
    /// Attaches a call-to-action node displayed below the empty-state description.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source empty-state card.
    /// - `NodeId` - Mounted call-to-action node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated empty-state card.
    #[must_use]
    pub fn action(mut self, node: NodeId) -> Self {
        self.set_action(Some(node));
        self
    }
}

/// Component rendering implementation for [`EuvEmptyState`].
impl EuvEmptyState {
    /// Renders `EuvEmptyState` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Empty-state descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted empty-state card root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Empty),
            parts.root_override(self.get_style()),
        );
        let icon_ov: Option<Style> = parts.get(EuvUiPart::Icon);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let desc_ov: Option<Style> = parts.get(EuvUiPart::Description);
        let icon_opt: Option<EuvIconName> = self.get_icon();
        let Self {
            title,
            description,
            action,
            ..
        } = self;
        let title_owned: String = title.clone();
        let desc_owned: String = description.clone();
        let action_opt: Option<NodeId> = *action;
        let has_desc: bool = !desc_owned.trim().is_empty();
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_2XL))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Space::Gap(Length::Number(SPACE_MD))
                Paint::Background(card_s.get_bg())
                Paint::Border(Border::new(geo.get_border_width(), card_s.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_lg()))
            };
            st.with_overrides(opt_style)
        };
        let illus_style: Style = style! {
            Width::Size(Length::Number(EMPTY_STATE_ICON_SIZE))
            Height::Size(Length::Number(EMPTY_STATE_ICON_SIZE))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(icon_ov);
        let paint_illus = move |bounds: Rect, display_list: &mut DisplayList| {
            let live: ThemeTokens = live_tokens_untracked(base_tokens);
            draw_empty_state_illustration(icon_opt, bounds, display_list, live.get_palette());
        };
        let title_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Text::Size(Length::Number(live.get_geometry().get_font_heading()))
                Text::Weight(FontWeight::SemiBold)
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(live.get_palette().surface(SurfaceRole::Card).get_fg())
            }
            .with_overrides(title_ov)
        };
        let desc_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Max(Length::Number(420.0))
                Text::Size(Length::Number(13.0))
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(live.get_palette().get_muted_foreground())
            }
            .with_overrides(desc_ov)
        };
        let a11y_lbl: String = title_owned.clone();
        view! {
            column {
                bind_style: root_style
                role: A11yRole::Region
                a11y_label: a11y_lbl
                canvas {
                    style: illus_style
                    painter: paint_illus
                }
                text {
                    bind_style: title_style
                    { title_owned }
                }
                if has_desc {
                    text {
                        bind_style: desc_style
                        { desc_owned }
                    }
                }
                if let Some(cta_el) = action_opt {
                    { cta_el }
                }
            }
        }
    }
}

/// Target label builder for `EuvTourStep`.
impl EuvTourStep {
    /// Sets the spotlight target area badge text for this tour step.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source tour step.
    /// - `TextValue` - Target label convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated tour step.
    #[must_use]
    pub fn target_label<TextValue>(mut self, label: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_target_label(label.into());
        self
    }
}

/// Navigation helpers and finish callback builder for `EuvTour`.
impl EuvTour {
    /// Registers a callback invoked when the user finishes the last step of the tour.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source tour overlay.
    /// - `CallbackFn` - Zero-argument finish callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated tour overlay.
    #[must_use]
    pub fn on_finish<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn() + 'static,
    {
        self.set_on_finish(Some(Rc::new(callback)));
        self
    }

    /// Computes the next 0-based step index or returns `None` when advancing past the final step (indicating completion).
    ///
    /// # Arguments
    ///
    /// - `usize` - Current 0-based step index.
    /// - `usize` - Total number of tour steps.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Next step index, or `None` when the tour finishes.
    #[must_use]
    pub fn advance_step(current: usize, total: usize) -> Option<usize> {
        if total == 0 || current + 1 >= total {
            None
        } else {
            Some(current + 1)
        }
    }

    /// Computes the previous 0-based step index saturating at `0`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Current 0-based step index.
    ///
    /// # Returns
    ///
    /// - `usize` - Previous step index (`>= 0`).
    #[must_use]
    pub fn previous_step(current: usize) -> usize {
        current.saturating_sub(1)
    }
}

/// Component rendering implementation for [`EuvTour`].
impl EuvTour {
    /// Renders `EuvTour` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tour overlay descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted tour overlay portal node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let backdrop_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Backdrop),
            parts.get(EuvUiPart::Overlay),
        );
        let opt_style: Option<Style> = EuvPartStyles::combine_optional(
            EuvPartStyles::combine_optional(
                parts.get(EuvUiPart::Panel),
                parts.get(EuvUiPart::Dialog),
            ),
            parts.root_override(self.get_style()),
        );
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let desc_ov: Option<Style> = parts.get(EuvUiPart::Description);
        let indicator_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let footer_ov: Option<Style> = parts.get(EuvUiPart::Footer);
        let open_sig: Signal<bool> = self.get_open();
        let step_sig: Signal<usize> = self.get_step();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let Self {
            steps, on_finish, ..
        } = self;
        let steps_owned: Vec<EuvTourStep> = steps.clone();
        let finish_cb: Option<EuvFeedbackVoidCallback> = on_finish.clone();
        let portal_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let is_open: bool = open_sig.get();
            let safe: SafeAreaInsets = safe_sig.get();
            let pad: Edges = Edges::new(
                safe.get_top().max(SPACE_MD),
                safe.get_right().max(SPACE_MD),
                safe.get_bottom().max(SPACE_MD),
                safe.get_left().max(SPACE_MD),
            );
            style! {
                Layout::Position(Position::Fixed)
                Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(pad)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(live.get_palette().get_overlay())
                Interact::StopScroll(Toggle::On)
                Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL))
                Layout::Display(if is_open { Display::Flex } else { Display::None })
                Interact::PointerEvents(if is_open { PointerEvents::Auto } else { PointerEvents::None })
            }
            .with_overrides(backdrop_ov)
        };
        let card_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(92.0))
                Width::Max(Length::Number(TOUR_MAX_WIDTH))
                Space::Padding(Edges::all(SPACE_XL))
                Space::Gap(Length::Number(SPACE_MD))
                Paint::Background(card_s.get_bg())
                Paint::Border(Border::new(geo.get_border_width(), card_s.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_xl()))
                Interact::StopEvent(Toggle::On)
            };
            st.with_overrides(opt_style)
        };
        let card_body_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let total: usize = steps_owned.len();
            let cur_idx: usize = if total == 0 {
                0
            } else {
                step_sig.get().min(total - 1)
            };
            let (title_txt, desc_txt, target_txt): (String, String, String) =
                if let Some(cur_step) = steps_owned.get(cur_idx) {
                    (
                        cur_step.get_title().clone(),
                        cur_step.get_description().clone(),
                        cur_step.get_target_label().clone(),
                    )
                } else {
                    (TOUR_EMPTY_TITLE.to_string(), String::new(), String::new())
                };
            let is_last: bool = total == 0 || cur_idx + 1 >= total;
            let counter_txt: String = if total == 0 {
                "0 / 0".to_string()
            } else {
                format!("Step {} / {}", cur_idx + 1, total)
            };
            let top_row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let title_row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Stretch)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let bar_style: Style = style! {
                Width::Size(Length::Number(4.0))
                Height::Min(Length::Number(20.0))
                Flex::AlignSelf(AlignSelf::Stretch)
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(pal.get_primary())
            };
            let title_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(geo.get_font_heading()))
                Text::Weight(FontWeight::Bold)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(card_s.get_fg())
            }
            .with_overrides(title_ov);
            let desc_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(geo.get_font_body()))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(pal.get_muted_foreground())
            }
            .with_overrides(desc_ov);
            let dots_row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let mut dot_nodes: Vec<NodeId> = Vec::with_capacity(total);
            for dot_i in 0..total {
                let active_dot: bool = dot_i == cur_idx;
                let dot_style: Style = style! {
                    Width::Size(Length::Number(if active_dot { 18.0 } else { 6.0 }))
                    Height::Size(Length::Number(6.0))
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(if active_dot { pal.get_primary() } else { pal.get_border() })
                }
                .with_overrides(indicator_ov);
                dot_nodes.push(view! {
                    view {
                        style: dot_style
                    }
                });
            }
            let on_skip = move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
            };
            let on_prev = move |_: &Event| {
                let prev: usize = Self::previous_step(step_sig.get_untracked());
                let _: bool = step_sig.set_if_changed(prev);
            };
            let cb_done: Option<EuvFeedbackVoidCallback> = finish_cb.clone();
            let on_next_or_finish = move |_: &Event| {
                if let Some(next_i) = Self::advance_step(step_sig.get_untracked(), total) {
                    let _: bool = step_sig.set_if_changed(next_i);
                } else {
                    let _: bool = open_sig.set_if_changed(false);
                    if let Some(cb) = cb_done.as_ref() {
                        cb();
                    }
                }
            };
            let footer_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            }
            .with_overrides(footer_ov);
            let nav_btns_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let has_target: bool = !target_txt.trim().is_empty();
            let top_node: NodeId = view! {
                row {
                    style: top_row_style
                    EuvBadge {
                        label: counter_txt
                        tone: EuvTone::Primary
                        tokens: live
                    }
                    if has_target {
                        EuvTag {
                            label: target_txt
                            tone: EuvTone::Neutral
                            tokens: live
                        }
                    }
                }
            };
            let head_node: NodeId = view! {
                row {
                    style: title_row_style
                    view {
                        style: bar_style
                    }
                    text {
                        style: title_style
                        role: A11yRole::Heading
                        { title_txt }
                    }
                }
            };
            let desc_node: NodeId = view! {
                text {
                    style: desc_style
                    { desc_txt }
                }
            };
            let dots_node: NodeId = view! {
                row {
                    style: dots_row_style
                    ..dot_nodes
                }
            };
            let next_label: String = if is_last {
                TOUR_BTN_FINISH.to_string()
            } else {
                TOUR_BTN_NEXT.to_string()
            };
            let footer_node: NodeId = view! {
                row {
                    style: footer_style
                    EuvButton {
                        label: TOUR_BTN_SKIP.to_string()
                        variant: EuvButtonVariant::Ghost
                        size: EuvButtonSize::Small
                        tokens: live
                        on_click: on_skip
                    }
                    row {
                        style: nav_btns_style
                        EuvButton {
                            label: TOUR_BTN_PREV.to_string()
                            variant: EuvButtonVariant::Outline
                            size: EuvButtonSize::Small
                            disabled: cur_idx == 0
                            tokens: live
                            on_click: on_prev
                        }
                        EuvButton {
                            label: next_label
                            variant: EuvButtonVariant::Primary
                            size: EuvButtonSize::Small
                            tokens: live
                            on_click: on_next_or_finish
                        }
                    }
                }
            };
            vec![top_node, head_node, desc_node, dots_node, footer_node]
        };
        let mut dialog_node: NodeId = NodeId::default();
        let backdrop: NodeId = view! {
            portal {
                bind_style: portal_style
                column {
                    node_ref: dialog_node
                    bind_style: card_style
                    role: A11yRole::Dialog
                    a11y_label: TOUR_EMPTY_TITLE.to_string()
                    bind_children: card_body_builder
                }
            }
        };
        ctx.on_click(backdrop, move |ui_event: &Event| {
            if ui_event.get_target() == backdrop {
                let _: bool = open_sig.set_if_changed(false);
            }
        });
        for key_target in [backdrop, dialog_node].into_iter() {
            ctx.on_key(key_target, move |ui_event: &Event| {
                if matches!(
                    ui_event.get_kind(),
                    EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && open_sig.get_untracked()
                {
                    let _: bool = open_sig.set_if_changed(false);
                }
            });
        }
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            EuvOverlayStack::bind_signal(open_sig, TOUR_OVERLAY_NAME, Z_INDEX_MODAL)
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(backdrop, scope);
            },
            (),
        );
        backdrop
    }
}

/// Fluent metadata builders for `EuvNotificationEntry`.
impl EuvNotificationEntry {
    /// Sets the formatted timestamp string for this notification entry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source notification entry.
    /// - `TextValue` - Timestamp text convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated notification entry.
    #[must_use]
    pub fn timestamp<TextValue>(mut self, timestamp: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_timestamp(timestamp.into());
        self
    }

    /// Sets the semantic tone for this notification entry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source notification entry.
    /// - `EuvTone` - Semantic notification tone.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated notification entry.
    #[must_use]
    pub fn tone(mut self, tone: EuvTone) -> Self {
        self.set_tone(tone);
        self
    }

    /// Sets whether this notification entry starts read.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source notification entry.
    /// - `bool` - Read state flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated notification entry.
    #[must_use]
    pub fn read(mut self, read: bool) -> Self {
        self.set_read(read);
        self
    }

    /// Sets the target route or deep-link URI navigated when this entry is clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source notification entry.
    /// - `TextValue` - Target route or deep-link string convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated notification entry.
    #[must_use]
    pub fn target_route<TextValue>(mut self, target_route: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_target_route(target_route.into());
        self
    }
}

/// State helpers and builders for `EuvNotificationCenter`.
impl EuvNotificationCenter {
    /// Binds a controlled filter flag signal (`true` = Unread only, `false` = All).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source notification center.
    /// - `Signal<bool>` - Controlled unread-only filter signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated notification center.
    #[must_use]
    pub fn unread_only(mut self, signal: Signal<bool>) -> Self {
        self.set_unread_only(Some(signal));
        self
    }

    /// Registers a callback invoked when the user clicks a notification entry body.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source notification center.
    /// - `CallbackFn` - Callback receiving the clicked `EuvNotificationEntry`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interactive notification center.
    #[must_use]
    pub fn on_select<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(&EuvNotificationEntry) + 'static,
    {
        self.set_on_select(Some(Rc::new(callback)));
        self
    }

    /// Counts the number of unread entries in `entries`.
    ///
    /// # Arguments
    ///
    /// - `&[EuvNotificationEntry]` - Notification entry slice.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of entries with `read == false`.
    #[must_use]
    pub fn unread_count(entries: &[EuvNotificationEntry]) -> usize {
        entries
            .iter()
            .filter(|entry: &&EuvNotificationEntry| !entry.get_read())
            .count()
    }

    /// Returns a new vector with every notification entry marked as read.
    ///
    /// # Arguments
    ///
    /// - `&[EuvNotificationEntry]` - Source notification entries.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvNotificationEntry>` - Updated entries all marked read.
    #[must_use]
    pub fn mark_all_read(entries: &[EuvNotificationEntry]) -> Vec<EuvNotificationEntry> {
        entries
            .iter()
            .cloned()
            .map(|mut entry: EuvNotificationEntry| {
                let _: &mut EuvNotificationEntry = entry.set_read(true);
                entry
            })
            .collect()
    }

    /// Toggles the `read` state of the notification matching `id`.
    ///
    /// # Arguments
    ///
    /// - `&[EuvNotificationEntry]` - Source notification entries.
    /// - `&str` - Identifier of the entry to toggle.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvNotificationEntry>` - Updated notification list.
    #[must_use]
    pub fn toggle_entry_read(
        entries: &[EuvNotificationEntry],
        id: &str,
    ) -> Vec<EuvNotificationEntry> {
        entries
            .iter()
            .cloned()
            .map(|mut entry: EuvNotificationEntry| {
                if entry.get_id() == id {
                    let next_read: bool = !entry.get_read();
                    let _: &mut EuvNotificationEntry = entry.set_read(next_read);
                }
                entry
            })
            .collect()
    }

    /// Removes the notification matching `id` from `entries`.
    ///
    /// # Arguments
    ///
    /// - `&[EuvNotificationEntry]` - Source notification entries.
    /// - `&str` - Identifier of the entry to dismiss.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvNotificationEntry>` - Remaining notification entries.
    #[must_use]
    pub fn dismiss_entry(entries: &[EuvNotificationEntry], id: &str) -> Vec<EuvNotificationEntry> {
        entries
            .iter()
            .filter(|entry: &&EuvNotificationEntry| entry.get_id() != id)
            .cloned()
            .collect()
    }
}

/// Component rendering implementation for [`EuvNotificationCenter`].
impl EuvNotificationCenter {
    /// Renders `EuvNotificationCenter` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Notification center descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted notification center root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let indicator_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let desc_ov: Option<Style> = parts.get(EuvUiPart::Description);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let entries_sig: Signal<Vec<EuvNotificationEntry>> = self.get_entries();
        let Self {
            unread_only,
            title,
            on_select,
            ..
        } = self;
        let on_select_cb: Option<EuvNotificationSelectCallback> = on_select.clone();
        let unread_only_sig: Signal<bool> = unread_only.unwrap_or_else(|| Signal::new(false));
        let heading: String = if title.trim().is_empty() {
            NOTIF_CENTER_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let header_controls_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let all_entries: Vec<EuvNotificationEntry> = entries_sig.get();
            let unread_n: usize = Self::unread_count(&all_entries);
            let only_unread: bool = unread_only_sig.get();
            let on_all = move |_: &Event| {
                let _: bool = unread_only_sig.set_if_changed(false);
            };
            let on_unread = move |_: &Event| {
                let _: bool = unread_only_sig.set_if_changed(true);
            };
            let on_mark_all = move |_: &Event| {
                let updated: Vec<EuvNotificationEntry> =
                    Self::mark_all_read(&entries_sig.get_untracked());
                let _: bool = entries_sig.set(updated);
            };
            let badge: NodeId = view! {
                EuvBadge {
                    label: format!("{unread_n} unread")
                    tone: if unread_n > 0 { EuvTone::Primary } else { EuvTone::Neutral }
                    tokens: live
                }
            };
            let btn_all: NodeId = view! {
                EuvButton {
                    label: NOTIF_FILTER_ALL.to_string()
                    variant: if !only_unread { EuvButtonVariant::Primary } else { EuvButtonVariant::Outline }
                    size: EuvButtonSize::Small
                    tokens: live
                    on_click: on_all
                }
            };
            let btn_unread: NodeId = view! {
                EuvButton {
                    label: NOTIF_FILTER_UNREAD.to_string()
                    variant: if only_unread { EuvButtonVariant::Primary } else { EuvButtonVariant::Outline }
                    size: EuvButtonSize::Small
                    tokens: live
                    on_click: on_unread
                }
            };
            let btn_mark_all: NodeId = view! {
                EuvButton {
                    label: NOTIF_MARK_ALL_READ.to_string()
                    variant: EuvButtonVariant::Outline
                    size: EuvButtonSize::Small
                    disabled: unread_n == 0
                    tokens: live
                    on_click: on_mark_all
                }
            };
            vec![badge, btn_all, btn_unread, btn_mark_all]
        };
        let list_builder = move || -> Vec<NodeId> {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let all_entries: Vec<EuvNotificationEntry> = entries_sig.get();
            let only_unread: bool = unread_only_sig.get();
            let visible: Vec<EuvNotificationEntry> = all_entries
                .into_iter()
                .filter(|entry: &EuvNotificationEntry| !only_unread || !entry.get_read())
                .collect();
            if visible.is_empty() {
                return vec![view! {
                    EuvEmptyState {
                        title: NOTIF_EMPTY_TITLE.to_string()
                        description: NOTIF_EMPTY_DESC.to_string()
                        icon: Some(EuvIconName::Check)
                        tokens: live
                    }
                }];
            }
            let mut nodes: Vec<NodeId> = Vec::with_capacity(visible.len());
            let mut ctx_item: Context = Context::current();
            let body_cursor: CursorIcon = if on_select_cb.is_some() {
                CursorIcon::Pointer
            } else {
                CursorIcon::Default
            };
            for entry in visible.into_iter() {
                let entry_id: String = entry.get_id().clone();
                let entry_clone: EuvNotificationEntry = entry.clone();
                let is_read: bool = entry.get_read();
                let card_s: SurfaceColors = if is_read {
                    pal.surface(SurfaceRole::Card)
                } else {
                    pal.surface(SurfaceRole::Muted)
                };
                let id_toggle: String = entry_id.clone();
                let on_toggle_read = move |_: &Event| {
                    let updated: Vec<EuvNotificationEntry> =
                        Self::toggle_entry_read(&entries_sig.get_untracked(), &id_toggle);
                    let _: bool = entries_sig.set(updated);
                };
                let id_dismiss: String = entry_id.clone();
                let on_dismiss = move |_: &Event| {
                    let updated: Vec<EuvNotificationEntry> =
                        Self::dismiss_entry(&entries_sig.get_untracked(), &id_dismiss);
                    let _: bool = entries_sig.set(updated);
                };
                let cur_item_ov: Option<Style> = if !is_read {
                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                } else {
                    item_ov
                };
                let item_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_XS))
                    Paint::Background(card_s.get_bg())
                    Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                    Paint::Radius(Length::Number(geo.get_radius_md()))
                }
                .with_overrides(cur_item_ov);
                let body_click_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_XS))
                    Interact::Cursor(body_cursor)
                };
                let top_row_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::Wrap(FlexWrap::Wrap)
                    Width::Size(Length::Percent(100.0))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let lead_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Flex::Grow(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                };
                let dot_style: Style = style! {
                    Width::Size(Length::Number(8.0))
                    Height::Size(Length::Number(8.0))
                    Flex::Shrink(FlexFactor::None)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(pal.get_primary())
                }
                .with_overrides(indicator_ov);
                let item_title_style: Style = style! {
                    Text::Size(Length::Number(13.5))
                    Text::Weight(if !is_read { FontWeight::SemiBold } else { FontWeight::Medium })
                    Text::Color(card_s.get_fg())
                }
                .with_overrides(title_ov);
                let ts_style: Style = style! {
                    Text::Size(Length::Number(11.5))
                    Text::Color(pal.get_muted_foreground())
                };
                let msg_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.5))
                    Text::Overflow(TextOverflow::Wrap)
                    Text::Color(pal.get_muted_foreground())
                }
                .with_overrides(desc_ov);
                let acts_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, 0.0))
                }
                .with_overrides(actions_ov);
                let has_ts: bool = !entry.get_timestamp().trim().is_empty();
                let toggle_lbl: String = if is_read {
                    NOTIF_ACTION_UNREAD.to_string()
                } else {
                    NOTIF_ACTION_READ.to_string()
                };
                let title_str: String = entry.get_title().clone();
                let msg_str: String = entry.get_message().clone();
                let ts_str: String = entry.get_timestamp().clone();
                let a11y_item: String = title_str.clone();
                let mut body_node: NodeId = NodeId::default();
                let item_node: NodeId = view! {
                    column {
                        style: item_style
                        role: A11yRole::ListItem
                        a11y_label: a11y_item
                        column {
                            node_ref: body_node
                            style: body_click_style
                            row {
                                style: top_row_style
                                row {
                                    style: lead_style
                                    if !is_read {
                                        view {
                                            style: dot_style
                                        }
                                    }
                                    text {
                                        style: item_title_style
                                        { title_str }
                                    }
                                }
                                if has_ts {
                                    text {
                                        style: ts_style
                                        { ts_str }
                                    }
                                }
                            }
                            text {
                                style: msg_style
                                { msg_str }
                            }
                        }
                        row {
                            style: acts_style
                            EuvButton {
                                label: toggle_lbl
                                variant: EuvButtonVariant::Outline
                                size: EuvButtonSize::Small
                                tokens: live
                                on_click: on_toggle_read
                            }
                            EuvButton {
                                label: NOTIF_ACTION_DISMISS.to_string()
                                variant: EuvButtonVariant::Ghost
                                size: EuvButtonSize::Small
                                tokens: live
                                on_click: on_dismiss
                            }
                        }
                    }
                };
                if let Some(sel_cb) = on_select_cb.clone() {
                    let id_read: String = entry_id;
                    ctx_item.on_click(body_node, move |_: &Event| {
                        let updated: Vec<EuvNotificationEntry> = entries_sig
                            .get_untracked()
                            .into_iter()
                            .map(|mut item: EuvNotificationEntry| {
                                if item.get_id() == &id_read && !item.get_read() {
                                    let _: &mut EuvNotificationEntry = item.set_read(true);
                                }
                                item
                            })
                            .collect();
                        let _: bool = entries_sig.set(updated);
                        sel_cb(&entry_clone);
                    });
                }
                nodes.push(item_node);
            }
            nodes
        };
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
        let title_wrap_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let bar_style = move || -> Style {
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
        let heading_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Text::Size(Length::Number(live.get_geometry().get_font_heading()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(live.get_palette().surface(SurfaceRole::Card).get_fg())
            }
        };
        let controls_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let list_col_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let a11y_region: String = heading.clone();
        view! {
            column {
                bind_style: root_style
                role: A11yRole::Region
                a11y_label: a11y_region
                row {
                    style: header_row_style
                    row {
                        style: title_wrap_style
                        view {
                            bind_style: bar_style
                        }
                        text {
                            bind_style: heading_style
                            role: A11yRole::Heading
                            { heading }
                        }
                    }
                    row {
                        style: controls_row_style
                        bind_children: header_controls_builder
                    }
                }
                column {
                    style: list_col_style
                    role: A11yRole::List
                    bind_children: list_builder
                }
            }
        }
    }
}
