use super::*;

/// Fluent builder helpers for `EuvLogViewer`.
impl EuvLogViewer {
    /// Sets a custom console title label.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source log viewer.
    /// - `TextValue` - Console title string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated log viewer.
    #[must_use]
    pub fn title<TextValue>(mut self, title: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_title(title.into());
        self
    }

    /// Sets the virtualized log viewport height in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source log viewer.
    /// - `f32` - Viewport height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated log viewer.
    #[must_use]
    pub fn viewport_height(mut self, height: f32) -> Self {
        let _: &mut Self = self.set_viewport_height(height);
        self
    }

    /// Sets the fixed single-row height in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source log viewer.
    /// - `f32` - Row height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated log viewer.
    #[must_use]
    pub fn row_height(mut self, height: f32) -> Self {
        let _: &mut Self = self.set_row_height(height);
        self
    }

    /// Sets the initial follow-tail state (`true` automatically tracks the latest row).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source log viewer.
    /// - `bool` - Whether follow-tail starts enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated log viewer.
    #[must_use]
    pub fn follow_tail(mut self, follow: bool) -> Self {
        let _: &mut Self = self.set_follow_tail(follow);
        self
    }

    /// Registers a callback invoked when the Clear button is pressed.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source log viewer.
    /// - `CallbackFn` - Clear action closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated log viewer.
    #[must_use]
    pub fn on_clear<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn() + 'static,
    {
        let _: &mut Self = self.set_on_clear(Some(Rc::new(handler)));
        self
    }

    /// Registers a callback invoked with the formatted filtered transcript when Copy is pressed.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source log viewer.
    /// - `CallbackFn` - Copy handler receiving formatted text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated log viewer.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_copy(Some(Rc::new(handler)));
        self
    }
}

/// Internal lightweight virtualized log row builder on `EuvLogViewer`.
impl EuvLogViewer {
    /// Mounts one fixed-height virtualized log row with zero nested reactive scopes for O(1) incremental sliding-window scrolling.
    ///
    /// # Arguments
    ///
    /// - `usize` - Visible filtered row index (controls subtle zebra striping).
    /// - `&LogEntry` - Structured log record to display.
    /// - `(ThemePalette, SurfaceColors)` - Live theme palette and viewport surface colors.
    /// - `f32` - Exact fixed row height in logical pixels matching virtualization stride.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted lightweight static log row node handle.
    fn mount_virtual_log_row(
        vis_idx: usize,
        entry: &LogEntry,
        surface_pair: (ThemePalette, SurfaceColors),
        effective_row_height: f32,
    ) -> NodeId {
        let (pal, background_surface): (ThemePalette, SurfaceColors) = surface_pair;
        let (lvl_lbl, lvl_tone): (&'static str, EuvTone) = log_level_meta(entry.get_level());
        let (badge_raw_bg, badge_raw_fg): (Color, Color) = lvl_tone.colors(pal);
        let zebra_bg: Color = if vis_idx.is_multiple_of(2) {
            background_surface.get_bg()
        } else {
            blend_over(pal.get_muted().with_alpha(96), background_surface.get_bg())
        };
        let badge_bg: Color = blend_over(badge_raw_bg, zebra_bg);
        let badge_fg: Color = if contrast_ratio(badge_raw_fg, badge_bg) >= CONTRAST_MIN_TEXT {
            badge_raw_fg
        } else {
            pal.readable_foreground_with(badge_raw_fg, badge_bg)
        };
        let msg_fg: Color = pal.readable_foreground_with(background_surface.get_fg(), zebra_bg);
        let row_st: Style = style! {
            Width::Min(Length::Percent(100.0))
            Height::Size(Length::Number(effective_row_height))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::symmetric(0.0, SPACE_XS))
            Paint::Background(zebra_bg)
        };
        let ts_st: Style = style! {
            Width::Size(Length::Number(LOG_TS_COL_WIDTH))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(10.5))
            Text::Color(pal.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let badge_st: Style = style! {
            Width::Size(Length::Number(LOG_BADGE_WIDTH))
            Height::Size(Length::Number(LOG_BADGE_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Flex::AlignSelf(AlignSelf::Center)
            Paint::Background(badge_bg)
            Paint::Radius(Length::Number(RADIUS_PILL))
            Layout::Overflow(Overflow::Hidden)
        };
        let badge_txt_st: Style = style! {
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(9.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(badge_fg)
            Text::Align(TextAlign::Center)
            Text::Overflow(TextOverflow::Clip)
        };
        let src_st: Style = style! {
            Width::Size(Length::Number(LOG_SRC_COL_WIDTH))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(pal.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let msg_st: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(12.0))
            Text::Color(msg_fg)
            Text::Overflow(TextOverflow::Clip)
        };
        let ts_text: String = entry.get_timestamp().clone();
        let src_text: String = entry.get_source().clone();
        let msg_text: String = entry.get_message().clone();
        view! {
            row {
                style: row_st
                role: A11yRole::ListItem
                text {
                    style: ts_st
                    { ts_text }
                }
                row {
                    style: badge_st
                    text {
                        style: badge_txt_st
                        { lvl_lbl.to_string() }
                    }
                }
                text {
                    style: src_st
                    { src_text }
                }
                text {
                    style: msg_st
                    { msg_text }
                }
            }
        }
    }
}

/// Component rendering implementation for [`EuvLogViewer`].
impl EuvLogViewer {
    /// Renders `EuvLogViewer` with level filter chips, substring search, follow-tail toggle, cached filtering, and sub-pixel smooth O(1) sliding-window virtualization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Log viewer component descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted log viewer root handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_pal: ThemePalette = init_tok.get_palette();
        let init_geom: ThemeGeometry = init_tok.get_geometry();
        let card_surf: SurfaceColors = init_pal.surface(SurfaceRole::Card);
        let entries_sig: Signal<Vec<LogEntry>> = self.get_entries();
        let viewport_height: f32 = if self.get_viewport_height() > 0.0 {
            self.get_viewport_height()
        } else {
            LOG_DEFAULT_VIEWPORT_HEIGHT
        };
        let effective_row_height: f32 = if self.get_row_height() > 0.0 {
            self.get_row_height().max(LOG_MIN_ROW_HEIGHT)
        } else {
            LOG_DEFAULT_ROW_HEIGHT
        };
        let init_follow: bool = self.get_follow_tail();
        let Self {
            title,
            style,
            parts,
            on_clear,
            on_copy,
            ..
        } = self;
        let root_ov: Option<Style> = parts.root_override(*style);
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let indicator_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let content_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let helper_ov: Option<Style> = parts.get(EuvUiPart::Helper);
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let i18n_log: UiI18nStrings = UiI18nStrings::current();
        let header_title: String = if title.is_empty() {
            i18n_log.get_log_title().clone()
        } else {
            title.clone()
        };
        let levels_sig: Signal<[bool; 5]> = Signal::new([true; 5]);
        let query_sig: Signal<String> = Signal::new(String::new());
        let follow_sig: Signal<bool> = Signal::new(init_follow);
        let scroll_offset_sig: Signal<f32> = Signal::new(0.0);
        let filter_ver_sig: Signal<u64> = Signal::new(0);
        let filter_cache: Rc<RefCell<LogFilterCache>> =
            Rc::new(RefCell::new(LogFilterCache::default()));
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(SPACE_MD))
            Paint::Background(card_surf.get_bg())
            Paint::Border(Border::new(init_geom.get_border_width(), card_surf.get_border()))
            Paint::Radius(Length::Number(init_geom.get_radius_lg()))
        }
        .with_overrides(root_ov);
        let header_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_SM))
        }
        .with_overrides(header_ov);
        let title_wrap_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let bar_st: Style = style! {
            Width::Size(Length::Number(LOG_ACCENT_BAR_WIDTH))
            Flex::AlignSelf(AlignSelf::Stretch)
            Flex::Shrink(FlexFactor::None)
            Paint::Background(init_pal.get_primary())
            Paint::Radius(Length::Number(RADIUS_PILL))
        }
        .with_overrides(indicator_ov);
        let title_st: Style = style! {
            Flex::AlignSelf(AlignSelf::Center)
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(card_surf.get_fg())
        }
        .with_overrides(title_ov);
        let toolbar_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        }
        .with_overrides(toolbar_ov);
        let chips_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let viewport_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(viewport_height))
            Flex::Direction(FlexDirection::Column)
            Flex::AlignItems(AlignItems::Start)
            Space::Padding(Edges::all(0.0))
            Paint::Background(init_pal.get_background())
            Paint::Border(Border::new(init_geom.get_border_width(), card_surf.get_border()))
            Paint::Radius(Length::Number(init_geom.get_radius_md()))
            Layout::Overflow(Overflow::Scroll)
        }
        .with_overrides(content_ov);
        let rows_host_st: Style = style! {
            Width::Min(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Flex::AlignItems(AlignItems::Stretch)
            Flex::Shrink(FlexFactor::None)
            Space::Gap(Length::Number(0.0))
        };
        let count_st: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::Color(init_pal.get_muted_foreground())
        }
        .with_overrides(helper_ov);
        let search_input: NodeId =
            EuvInput::new(query_sig, LOG_SEARCH_PLACEHOLDER.to_string(), base_tokens).mount();
        let ctx_copy: Context = ctx.clone();
        let copied_sig: Signal<bool> = Signal::new(false);
        let copy_timer_slot: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        let copy_timer_click: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
        let cache_for_copy: Rc<RefCell<LogFilterCache>> = Rc::clone(&filter_cache);
        let on_copy_opt: Option<MarkdownStrCallback> = on_copy.as_ref().map(Rc::clone);
        let copy_btn: NodeId = EuvButton::new(LOG_BTN_COPY.to_string(), base_tokens)
            .outline()
            .small()
            .on_click(move |_: &Event| {
                let text: String = if let Ok(guard) = cache_for_copy.try_borrow() {
                    format_filtered_logs_text(
                        guard.get_snapshot().as_slice(),
                        guard.get_filtered().as_slice(),
                    )
                } else {
                    String::new()
                };
                let _: bool = ctx_copy.copy_to_clipboard(text.as_str());
                let _: bool = copied_sig.set_if_changed(true);
                schedule_copy_feedback_reset(&ctx_copy, &copy_timer_click, move || {
                    let _: bool = copied_sig.set_if_changed(false);
                });
                if let Some(cb) = &on_copy_opt {
                    cb(text.as_str());
                }
            })
            .mount();
        let on_clear_opt: Option<LogActionCallback> = on_clear.as_ref().map(Rc::clone);
        let clear_btn: NodeId = EuvButton::new(LOG_BTN_CLEAR.to_string(), base_tokens)
            .outline()
            .small()
            .on_click(move |_: &Event| {
                let _: bool = entries_sig.set(Vec::new());
                let _: bool = scroll_offset_sig.set_if_changed(0.0);
                if let Some(callback) = &on_clear_opt {
                    callback();
                }
            })
            .mount();
        let mut root_node: NodeId = NodeId::default();
        let mut chips_host: NodeId = NodeId::default();
        let mut follow_host: NodeId = NodeId::default();
        let mut count_node: NodeId = NodeId::default();
        let mut viewport_node: NodeId = NodeId::default();
        let mut rows_host: NodeId = NodeId::default();
        let mounted: NodeId = view! {
            column {
                node_ref: root_node
                style: root_st
                role: A11yRole::Region
                a11y_label: LOG_A11Y_ROOT.to_string()
                row {
                    style: header_st
                    row {
                        style: title_wrap_st
                        view {
                            style: bar_st
                        }
                        text {
                            style: title_st
                            { header_title }
                        }
                    }
                    row {
                        style: chips_st
                        text {
                            node_ref: count_node
                            style: count_st
                            { "0 / 0".to_string() }
                        }
                        row {
                            node_ref: follow_host
                            style: chips_st
                        }
                        { copy_btn }
                        { clear_btn }
                    }
                }
                row {
                    style: toolbar_st
                    row {
                        node_ref: chips_host
                        style: chips_st
                    }
                }
                { search_input }
                scroll {
                    node_ref: viewport_node
                    style: viewport_st
                    role: A11yRole::List
                    column {
                        node_ref: rows_host
                        style: rows_host_st
                    }
                }
            }
        };
        let cache_for_scroll: Rc<RefCell<LogFilterCache>> = Rc::clone(&filter_cache);
        ctx.on_scroll(viewport_node, move |ui_event: &Event| {
            if let EventKind::Scroll(delta) = ui_event.get_kind() {
                let scroll_delta: f32 = delta.get_y();
                if scroll_delta.abs() <= 0.0001 {
                    return;
                }
                let all_len: usize = if let Ok(guard) = cache_for_scroll.try_borrow() {
                    guard.get_filtered().len()
                } else {
                    0
                };
                let max_scroll: f32 =
                    ((all_len as f32) * effective_row_height - viewport_height).max(0.0);
                let cur_base: f32 = if follow_sig.get_untracked() {
                    max_scroll
                } else {
                    scroll_offset_sig.get_untracked()
                };
                if scroll_delta < LOG_SCROLL_UNPIN_THRESHOLD {
                    let _: bool = follow_sig.set_if_changed(false);
                }
                let next_scroll: f32 = (cur_base + scroll_delta).clamp(0.0, max_scroll);
                let _: bool = scroll_offset_sig.set_if_changed(next_scroll);
            }
        });
        let handle_chips: SceneHandle = ctx.get_scene().clone();
        let handle_follow: SceneHandle = ctx.get_scene().clone();
        let handle_filter: SceneHandle = ctx.get_scene().clone();
        let handle_rows: SceneHandle = ctx.get_scene().clone();
        let ctx_chips: Context = ctx.clone();
        let ctx_follow: Context = ctx.clone();
        let ctx_rows: Context = ctx.clone();
        let cache_for_filter: Rc<RefCell<LogFilterCache>> = Rc::clone(&filter_cache);
        let cache_for_rows: Rc<RefCell<LogFilterCache>> = Rc::clone(&filter_cache);
        let handle_copy_lbl: SceneHandle = ctx.get_scene().clone();
        let ctx_cleanup: Context = ctx.clone();
        let timer_cleanup: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                let pending_id: u64 = timer_cleanup.replace(0);
                if pending_id != 0 {
                    ctx_cleanup.cancel_timeout(pending_id);
                }
            });
            let _: Effect = Effect::new(move || {
                let is_copied: bool = copied_sig.get();
                let next_lbl: &'static str = if is_copied {
                    LOG_BTN_COPIED
                } else {
                    LOG_BTN_COPY
                };
                handle_copy_lbl.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(child_id) = tree.first_child(copy_btn)
                            && let Some(node) = tree.get_node_mut(child_id)
                        {
                            let _: &mut SceneNode =
                                node.set_kind(NodeKind::Text(next_lbl.to_string()));
                            tree.mark_dirty(child_id, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let active_lvls: [bool; 5] = levels_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let all_levels: [LogLevel; 5] = [
                    LogLevel::Trace,
                    LogLevel::Debug,
                    LogLevel::Info,
                    LogLevel::Warn,
                    LogLevel::Error,
                ];
                let chip_nodes: Vec<NodeId> = Context::with(ctx_chips.clone(), || {
                    all_levels
                        .into_iter()
                        .map(|lvl: LogLevel| {
                            let idx: usize = log_level_index(lvl);
                            let (lbl, _): (&'static str, EuvTone) = log_level_meta(lvl);
                            let is_on: bool = active_lvls[idx];
                            let mut btn: EuvButton = EuvButton::new(lbl.to_string(), tok).small();
                            if !is_on {
                                btn = btn.outline();
                            }
                            btn.on_click(move |_: &Event| {
                                let mut next: [bool; 5] = levels_sig.get_untracked();
                                next[idx] = !next[idx];
                                let _: bool = levels_sig.set_if_changed(next);
                            })
                            .mount()
                        })
                        .collect()
                });
                handle_chips.replace_children_safe(chips_host, chip_nodes);
            });
            let _: Effect = Effect::new(move || {
                let is_following: bool = follow_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let btn_node: NodeId = Context::with(ctx_follow.clone(), || {
                    let lbl: &'static str = if is_following {
                        LOG_BTN_FOLLOWING
                    } else {
                        LOG_BTN_PAUSED
                    };
                    let mut btn: EuvButton = EuvButton::new(lbl.to_string(), tok).small();
                    if !is_following {
                        btn = btn.outline();
                    }
                    btn.on_click(move |_: &Event| {
                        let cur: bool = follow_sig.get_untracked();
                        let _: bool = follow_sig.set_if_changed(!cur);
                    })
                    .mount()
                });
                handle_follow.replace_children_safe(follow_host, vec![btn_node]);
            });
            let _: Effect = Effect::new(move || {
                let entries: Vec<LogEntry> = entries_sig.get();
                let active_lvls: [bool; 5] = levels_sig.get();
                let query: String = query_sig.get();
                let total_entries: usize = entries.len();
                let filtered: Vec<usize> =
                    filter_log_entries(entries.as_slice(), active_lvls, query.as_str());
                let total_filtered: usize = filtered.len();
                let next_epoch: u64 = if let Ok(mut guard) = cache_for_filter.try_borrow_mut() {
                    let next_ep: u64 = guard.get_epoch().wrapping_add(1);
                    let _: &mut LogFilterCache = guard
                        .set_snapshot(entries)
                        .set_filtered(filtered)
                        .set_epoch(next_ep);
                    next_ep
                } else {
                    0
                };
                let max_scroll: f32 =
                    ((total_filtered as f32) * effective_row_height - viewport_height).max(0.0);
                let current_scroll: f32 = scroll_offset_sig.get_untracked();
                if current_scroll > max_scroll {
                    let _: bool = scroll_offset_sig.set_if_changed(max_scroll);
                }
                let count_label: String = format!("{total_filtered} / {total_entries}");
                handle_filter.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(count_node) {
                            let _: &mut SceneNode = node.set_kind(NodeKind::Text(count_label));
                            tree.mark_dirty(count_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
                let _: bool = filter_ver_sig.set_if_changed(next_epoch);
            });
            let mut window_nodes: VecDeque<(usize, NodeId)> = VecDeque::new();
            let mut empty_node: Option<NodeId> = None;
            let mut current_range: (usize, usize) = (0, 0);
            let mut last_epoch: u64 = u64::MAX;
            let mut last_theme_key: ThemeKey = init_tok.key();
            let mut initialized: bool = false;
            let mut retired_nodes: Vec<NodeId> = Vec::new();
            let mut built_prefix: Vec<(usize, NodeId)> = Vec::new();
            let mut built_suffix: Vec<(usize, NodeId)> = Vec::new();
            let mut next_children: Vec<NodeId> = Vec::new();
            Effect::new(move || {
                let cur_epoch: u64 = filter_ver_sig.get();
                let following: bool = follow_sig.get();
                let cur_scroll: f32 = scroll_offset_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let tok_key: ThemeKey = tok.key();
                let theme_changed: bool = !initialized || tok_key != last_theme_key;
                let data_changed: bool = !initialized || cur_epoch != last_epoch;
                let total_filtered: usize = if let Ok(guard) = cache_for_rows.try_borrow() {
                    guard.get_filtered().len()
                } else {
                    0
                };
                let total_height: f32 = (total_filtered as f32) * effective_row_height;
                let max_scroll: f32 = (total_height - viewport_height).max(0.0);
                let effective_scroll: f32 = if following {
                    max_scroll
                } else {
                    cur_scroll.clamp(0.0, max_scroll)
                };
                let (win_start, win_end): (usize, usize) = compute_log_window(
                    total_filtered,
                    effective_scroll,
                    viewport_height,
                    effective_row_height,
                    LOG_DEFAULT_OVERSCAN,
                );
                let local_scroll_offset: f32 =
                    (effective_scroll - (win_start as f32) * effective_row_height).max(0.0);
                if !theme_changed && !data_changed && (win_start, win_end) == current_range {
                    handle_rows.with_write(
                        |tree: &mut SceneTree| {
                            let cur_x: f32 = tree
                                .get_node(viewport_node)
                                .map(|node: &SceneNode| {
                                    node.get_layout_box().get_scroll_offset().get_x()
                                })
                                .unwrap_or(0.0);
                            tree.set_virtual_scroll(viewport_node, effective_scroll, total_height);
                            tree.set_scroll_offset(
                                viewport_node,
                                Point::new(cur_x, local_scroll_offset),
                            );
                        },
                        (),
                    );
                    return;
                }
                let pal: ThemePalette = tok.get_palette();
                let geometry: ThemeGeometry = tok.get_geometry();
                let card_surface: SurfaceColors = pal.surface(SurfaceRole::Card);
                let background_surface: SurfaceColors = pal.surface(SurfaceRole::Background);
                if theme_changed {
                    handle_rows.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(root_node) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(card_surface.get_bg()))
                                    .set_border(Border::new(
                                        geometry.get_border_width(),
                                        card_surface.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(
                                    node.get_mut_style().get_mut_paint(),
                                    root_ov,
                                );
                                tree.mark_dirty(root_node, DIRTY_PAINT);
                            }
                            if let Some(node) = tree.get_node_mut(viewport_node) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(background_surface.get_bg()))
                                    .set_border(Border::new(
                                        geometry.get_border_width(),
                                        card_surface.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(
                                    node.get_mut_style().get_mut_paint(),
                                    content_ov,
                                );
                                tree.mark_dirty(viewport_node, DIRTY_PAINT);
                            }
                            if let Some(node) = tree.get_node_mut(count_node) {
                                let _: &mut TextStyle = node
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(pal.get_muted_foreground());
                                EuvPartStyles::reapply_text_overrides(
                                    node.get_mut_style().get_mut_text(),
                                    helper_ov,
                                );
                                tree.mark_dirty(count_node, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
                retired_nodes.clear();
                if total_filtered == 0 {
                    while let Some((_, nid)) = window_nodes.pop_front() {
                        retired_nodes.push(nid);
                    }
                    if let Some(prev_empty) = empty_node.take() {
                        retired_nodes.push(prev_empty);
                    }
                    let new_empty: NodeId = ReactiveRuntime::untracked(|| {
                        Context::with(ctx_rows.clone(), || {
                            let empty_st: Style = style! {
                                Text::Size(Length::Number(12.5))
                                Text::Color(pal.get_muted_foreground())
                                Space::Padding(Edges::all(SPACE_MD))
                            }
                            .with_overrides(empty_ov);
                            view! {
                                text {
                                    style: empty_st
                                    { LOG_EMPTY_TEXT.to_string() }
                                }
                            }
                        })
                    });
                    empty_node = Some(new_empty);
                    current_range = (0, 0);
                    last_epoch = cur_epoch;
                    last_theme_key = tok_key;
                    initialized = true;
                    handle_rows.with_write(
                        |tree: &mut SceneTree| {
                            for old_node in retired_nodes.drain(..) {
                                tree.dispose_subtree(old_node);
                            }
                            let _: bool = tree.set_children_detached(rows_host, &[new_empty]);
                            let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let paint_dirty: u16 = DIRTY_CHILDREN | DIRTY_PAINT;
                            tree.mark_dirty(rows_host, layout_dirty | paint_dirty);
                            tree.set_virtual_scroll(viewport_node, 0.0, 0.0);
                            tree.set_scroll_offset(viewport_node, Point::default());
                        },
                        (),
                    );
                    return;
                }
                if let Some(prev_empty) = empty_node.take() {
                    retired_nodes.push(prev_empty);
                }
                let (old_start, old_end): (usize, usize) = current_range;
                let can_slide: bool = !theme_changed
                    && !data_changed
                    && old_start < old_end
                    && win_start < win_end
                    && win_start < old_end
                    && old_start < win_end;
                let (prefix_start, prefix_end, suffix_start, suffix_end): (
                    usize,
                    usize,
                    usize,
                    usize,
                ) = if can_slide {
                    while let Some(&(idx, _)) = window_nodes.front() {
                        if idx < win_start {
                            if let Some((_, nid)) = window_nodes.pop_front() {
                                retired_nodes.push(nid);
                            }
                        } else {
                            break;
                        }
                    }
                    while let Some(&(idx, _)) = window_nodes.back() {
                        if idx >= win_end {
                            if let Some((_, nid)) = window_nodes.pop_back() {
                                retired_nodes.push(nid);
                            }
                        } else {
                            break;
                        }
                    }
                    let keep_start: usize = old_start.max(win_start);
                    let keep_end: usize = old_end.min(win_end);
                    (win_start, keep_start, keep_end, win_end)
                } else {
                    while let Some((_, nid)) = window_nodes.pop_front() {
                        retired_nodes.push(nid);
                    }
                    (win_start, win_end, win_end, win_end)
                };
                built_prefix.clear();
                built_suffix.clear();
                if prefix_end > prefix_start || suffix_end > suffix_start {
                    ReactiveRuntime::untracked(|| {
                        Context::with(ctx_rows.clone(), || {
                            if let Ok(guard) = cache_for_rows.try_borrow() {
                                let entries_slice: &[LogEntry] = guard.get_snapshot().as_slice();
                                let filtered_slice: &[usize] = guard.get_filtered().as_slice();
                                for visible_index in prefix_start..prefix_end {
                                    if let Some(&entry_idx) = filtered_slice.get(visible_index)
                                        && let Some(entry) = entries_slice.get(entry_idx)
                                    {
                                        let nid: NodeId = Self::mount_virtual_log_row(
                                            visible_index,
                                            entry,
                                            (pal, background_surface),
                                            effective_row_height,
                                        );
                                        built_prefix.push((visible_index, nid));
                                    }
                                }
                                for visible_index in suffix_start..suffix_end {
                                    if let Some(&entry_idx) = filtered_slice.get(visible_index)
                                        && let Some(entry) = entries_slice.get(entry_idx)
                                    {
                                        let nid: NodeId = Self::mount_virtual_log_row(
                                            visible_index,
                                            entry,
                                            (pal, background_surface),
                                            effective_row_height,
                                        );
                                        built_suffix.push((visible_index, nid));
                                    }
                                }
                            }
                        });
                    });
                }
                for item in built_prefix.drain(..).rev() {
                    window_nodes.push_front(item);
                }
                for item in built_suffix.drain(..) {
                    window_nodes.push_back(item);
                }
                next_children.clear();
                next_children.reserve(window_nodes.len());
                for &(_, nid) in window_nodes.iter() {
                    next_children.push(nid);
                }
                current_range = (win_start, win_end);
                last_epoch = cur_epoch;
                last_theme_key = tok_key;
                initialized = true;
                handle_rows.with_write(
                    |tree: &mut SceneTree| {
                        for old_node in retired_nodes.drain(..) {
                            tree.dispose_subtree(old_node);
                        }
                        let _: bool =
                            tree.set_children_detached(rows_host, next_children.as_slice());
                        let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let paint_dirty: u16 = DIRTY_CHILDREN | DIRTY_PAINT;
                        tree.mark_dirty(rows_host, layout_dirty | paint_dirty);
                        let cur_x: f32 = tree
                            .get_node(viewport_node)
                            .map(|node: &SceneNode| {
                                node.get_layout_box().get_scroll_offset().get_x()
                            })
                            .unwrap_or(0.0);
                        tree.set_virtual_scroll(viewport_node, effective_scroll, total_height);
                        tree.set_scroll_offset(
                            viewport_node,
                            Point::new(cur_x, local_scroll_offset),
                        );
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root_node, viewport_node, count_node]);
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}

/// Static associated API wrappers on `EuvLogViewer`.
impl EuvLogViewer {
    /// Maps a `LogLevel` to its canonical `0..5` bit-mask array index.
    ///
    /// # Arguments
    ///
    /// - `LogLevel` - Severity level.
    ///
    /// # Returns
    ///
    /// - `usize` - Index in `0..5`.
    #[must_use]
    pub fn log_level_index(level: LogLevel) -> usize {
        log_level_index(level)
    }

    /// Returns `(label, semantic_tone)` for a `LogLevel`.
    ///
    /// # Arguments
    ///
    /// - `LogLevel` - Severity level.
    ///
    /// # Returns
    ///
    /// - `(&'static str, EuvTone)` - Short uppercase tag and contrast-safe tone.
    #[must_use]
    pub fn log_level_meta(level: LogLevel) -> (&'static str, EuvTone) {
        log_level_meta(level)
    }

    /// Filters `entries` by active severity flags and case-insensitive substring query, returning matched row indices with zero entry cloning.
    ///
    /// # Arguments
    ///
    /// - `&[LogEntry]` - Complete log buffer slice.
    /// - `[bool; 5]` - Active toggles indexed by `log_level_index`.
    /// - `&str` - Substring search query matched against message, source, and timestamp.
    ///
    /// # Returns
    ///
    /// - `Vec<usize>` - Indices of matching entries in chronological order.
    #[must_use]
    pub fn filter_log_entries(
        entries: &[LogEntry],
        enabled_levels: [bool; 5],
        query: &str,
    ) -> Vec<usize> {
        filter_log_entries(entries, enabled_levels, query)
    }

    /// Computes the half-open `(start, end)` sliding window of virtualized log rows to materialize for a given scroll offset.
    ///
    /// # Arguments
    ///
    /// - `usize` - Total number of filtered log entries.
    /// - `f32` - Current vertical scroll offset in logical pixels.
    /// - `f32` - Viewport height in logical pixels.
    /// - `f32` - Fixed single-row height in logical pixels.
    /// - `usize` - Extra overscan rows above and below the viewport.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Half-open range `start..end` clamped to `0..=total`.
    #[must_use]
    pub fn compute_log_window(
        total: usize,
        scroll_y: f32,
        viewport_h: f32,
        row_h: f32,
        overscan: usize,
    ) -> (usize, usize) {
        compute_log_window(total, scroll_y, viewport_h, row_h, overscan)
    }

    /// Formats selected log entries as plain text lines for clipboard copy actions.
    ///
    /// # Arguments
    ///
    /// - `&[LogEntry]` - Source entry buffer.
    /// - `&[usize]` - Filtered entry indices to include.
    ///
    /// # Returns
    ///
    /// - `String` - Newline-delimited plain text log transcript.
    #[must_use]
    pub fn format_filtered_logs_text(entries: &[LogEntry], indices: &[usize]) -> String {
        format_filtered_logs_text(entries, indices)
    }
}
