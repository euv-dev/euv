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

/// Declarative `#[component]` implementation for `EuvLogViewer`.
#[component]
/// Inherent implementation of [`EuvLogViewer`].
impl EuvLogViewer {
    /// Renders `EuvLogViewer` with level filter chips, substring search, follow-tail toggle, and O(visible) windowed row virtualization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Log viewer component descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted log viewer root handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_pal: ThemePalette = init_tok.get_palette();
        let init_geom: ThemeGeometry = init_tok.get_geometry();
        let card_surf: SurfaceColors = init_pal.surface(SurfaceRole::Card);
        let entries_sig: Signal<Vec<LogEntry>> = self.get_entries();
        let vp_h: f32 = if self.get_viewport_height() > 0.0 {
            self.get_viewport_height()
        } else {
            LOG_DEFAULT_VIEWPORT_HEIGHT
        };
        let row_h: f32 = if self.get_row_height() > 0.0 {
            self.get_row_height()
        } else {
            LOG_DEFAULT_ROW_HEIGHT
        };
        let init_follow: bool = self.get_follow_tail();
        let Self {
            title,
            style,
            on_clear,
            on_copy,
            ..
        } = self;
        let header_title: String = if title.is_empty() {
            LOG_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let levels_sig: Signal<[bool; 5]> = Signal::new([true; 5]);
        let query_sig: Signal<String> = Signal::new(String::new());
        let follow_sig: Signal<bool> = Signal::new(init_follow);
        let scroll_y_sig: Signal<f32> = Signal::new(0.0);
        let root_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(SPACE_SM)
            Padding(Edges::all(SPACE_MD))
            Background(card_surf.get_bg())
            Border::new(init_geom.get_border_width(), card_surf.get_border())
            Radius(init_geom.get_radius_lg())
        }
        .with_overrides(*style);
        let header_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Stretch
            JustifyContent::SpaceBetween
            FlexWrap::Wrap
            Gap(SPACE_SM)
        };
        let title_wrap_st: Style = style! {
            FlexDirection::Row
            AlignItems::Stretch
            Gap(SPACE_SM)
        };
        let bar_st: Style = style! {
            Width(Length::Px(LOG_ACCENT_BAR_WIDTH))
            AlignSelf::Stretch
            FlexShrink(0.0)
            Background(init_pal.get_primary())
            Radius(RADIUS_PILL)
        };
        let title_st: Style = style! {
            AlignSelf::Center
            FontSize(14.0)
            FontWeight::SemiBold
            TextColor(card_surf.get_fg())
        };
        let toolbar_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            FlexWrap::Wrap
            Gap(SPACE_XS)
        };
        let chips_st: Style = style! {
            FlexDirection::Row
            AlignItems::Center
            FlexWrap::Wrap
            Gap(SPACE_XS)
        };
        let viewport_st: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(vp_h))
            FlexDirection::Column
            Padding(Edges::all(SPACE_XS))
            Background(init_pal.get_background())
            Border::new(init_geom.get_border_width(), card_surf.get_border())
            Radius(init_geom.get_radius_md())
            Overflow::Scroll
        };
        let rows_host_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
        };
        let count_st: Style = style! {
            FontFamily::Monospace
            FontSize(11.5)
            TextColor(init_pal.get_muted_foreground())
        };
        let search_input: NodeId =
            EuvInput::new(query_sig, LOG_SEARCH_PLACEHOLDER.to_string(), base_tokens).mount();
        let ctx_copy: Context = ctx.clone();
        let on_copy_opt: Option<MarkdownStrCallback> = on_copy.as_ref().map(Rc::clone);
        let copy_btn: NodeId = EuvButton::new(LOG_BTN_COPY.to_string(), base_tokens)
            .ghost()
            .small()
            .on_click(move |_: &UiEvent| {
                let all_entries: Vec<LogEntry> = entries_sig.get_untracked();
                let lvls: [bool; 5] = levels_sig.get_untracked();
                let q: String = query_sig.get_untracked();
                let indices: Vec<usize> =
                    filter_log_entries(all_entries.as_slice(), lvls, q.as_str());
                let text: String =
                    format_filtered_logs_text(all_entries.as_slice(), indices.as_slice());
                let _: bool = ctx_copy.copy_to_clipboard(text.as_str());
                if let Some(cb) = &on_copy_opt {
                    cb(text.as_str());
                }
            })
            .mount();
        let on_clear_opt: Option<LogActionCallback> = on_clear.as_ref().map(Rc::clone);
        let clear_btn: NodeId = EuvButton::new(LOG_BTN_CLEAR.to_string(), base_tokens)
            .ghost()
            .small()
            .on_click(move |_: &UiEvent| {
                let _: bool = entries_sig.set(Vec::new());
                let _: bool = scroll_y_sig.set_if_changed(0.0);
                if let Some(cb) = &on_clear_opt {
                    cb();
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
        ctx.on_scroll(viewport_node, move |ui_event: &UiEvent| {
            if let UiEventKind::Scroll(delta) = ui_event.get_kind() {
                let dy: f32 = delta.get_y();
                if dy < LOG_SCROLL_UNPIN_THRESHOLD {
                    let _: bool = follow_sig.set_if_changed(false);
                }
                let all_len: usize = filter_log_entries(
                    entries_sig.get_untracked().as_slice(),
                    levels_sig.get_untracked(),
                    query_sig.get_untracked().as_str(),
                )
                .len();
                let max_y: f32 = ((all_len as f32) * row_h - vp_h).max(0.0);
                let next_y: f32 = (scroll_y_sig.get_untracked() + dy).clamp(0.0, max_y);
                let _: bool = scroll_y_sig.set_if_changed(next_y);
            }
        });
        let handle_chips: SceneHandle = ctx.get_scene().clone();
        let handle_follow: SceneHandle = ctx.get_scene().clone();
        let handle_rows: SceneHandle = ctx.get_scene().clone();
        let ctx_chips: Context = ctx.clone();
        let ctx_follow: Context = ctx.clone();
        let ctx_rows: Context = ctx.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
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
                let chip_nodes: Vec<NodeId> = with_context(ctx_chips.clone(), || {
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
                            btn.on_click(move |_: &UiEvent| {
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
                let btn_node: NodeId = with_context(ctx_follow.clone(), || {
                    let lbl: &'static str = if is_following {
                        LOG_BTN_FOLLOWING
                    } else {
                        LOG_BTN_PAUSED
                    };
                    let mut btn: EuvButton = EuvButton::new(lbl.to_string(), tok).small();
                    if !is_following {
                        btn = btn.outline();
                    }
                    btn.on_click(move |_: &UiEvent| {
                        let cur: bool = follow_sig.get_untracked();
                        let _: bool = follow_sig.set_if_changed(!cur);
                    })
                    .mount()
                });
                handle_follow.replace_children_safe(follow_host, vec![btn_node]);
            });
            Effect::new(move || {
                let entries: Vec<LogEntry> = entries_sig.get();
                let active_lvls: [bool; 5] = levels_sig.get();
                let query: String = query_sig.get();
                let following: bool = follow_sig.get();
                let cur_scroll: f32 = scroll_y_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = tok.get_palette();
                let gm: ThemeGeometry = tok.get_geometry();
                let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
                let bg_s: SurfaceColors = pal.surface(SurfaceRole::Background);
                let filtered: Vec<usize> =
                    filter_log_entries(entries.as_slice(), active_lvls, query.as_str());
                let total_filtered: usize = filtered.len();
                let total_h: f32 = (total_filtered as f32) * row_h;
                let max_y: f32 = (total_h - vp_h).max(0.0);
                let effective_scroll: f32 = if following {
                    max_y
                } else {
                    cur_scroll.clamp(0.0, max_y)
                };
                let (win_start, win_end): (usize, usize) = compute_log_window(
                    total_filtered,
                    effective_scroll,
                    vp_h,
                    row_h,
                    LOG_DEFAULT_OVERSCAN,
                );
                let eff_row_h: f32 = row_h.max(32.0);
                let max_fit_rows: usize =
                    (((vp_h - SPACE_XS * 2.0).max(eff_row_h)) / eff_row_h).floor() as usize;
                let fit_cap: usize = max_fit_rows.max(1);
                let (render_start, render_end): (usize, usize) = if following {
                    (win_end.saturating_sub(fit_cap), win_end)
                } else {
                    (win_start, win_end.min(win_start.saturating_add(fit_cap)))
                };
                let count_label: String = format!("{total_filtered} / {}", entries.len());
                handle_rows.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(root_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(card_s.get_bg()))
                                .set_border(Border::new(
                                    gm.get_border_width(),
                                    card_s.get_border(),
                                ));
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(viewport_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(bg_s.get_bg()))
                                .set_border(Border::new(
                                    gm.get_border_width(),
                                    card_s.get_border(),
                                ));
                            tree.mark_dirty(viewport_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(count_node) {
                            let _: &mut SceneNode = node.set_kind(NodeKind::Text(count_label));
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(pal.get_muted_foreground());
                            tree.mark_dirty(count_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        tree.set_virtual_scroll(viewport_node, effective_scroll, total_h);
                    },
                    (),
                );
                let visible_nodes: Vec<NodeId> = with_context(ctx_rows.clone(), || {
                    if total_filtered == 0 {
                        let empty_st: Style = style! {
                            FontSize(12.5)
                            TextColor(pal.get_muted_foreground())
                            Padding(Edges::all(SPACE_MD))
                        };
                        return vec![view! {
                            text {
                                style: empty_st
                                { LOG_EMPTY_TEXT.to_string() }
                            }
                        }];
                    }
                    let mut out: Vec<NodeId> =
                        Vec::with_capacity(render_end.saturating_sub(render_start));
                    let mut vis_i: usize = render_start;
                    while vis_i < render_end {
                        let entry_idx: usize = filtered[vis_i];
                        if let Some(entry) = entries.get(entry_idx) {
                            let (lvl_lbl, lvl_tone): (&'static str, EuvTone) =
                                log_level_meta(entry.get_level());
                            let zebra_bg: Color = if vis_i.is_multiple_of(2) {
                                bg_s.get_bg()
                            } else {
                                blend_over(pal.get_muted().with_alpha(96), bg_s.get_bg())
                            };
                            let msg_fg: Color =
                                pal.readable_foreground_with(bg_s.get_fg(), zebra_bg);
                            let row_st: Style = style! {
                                Width(Length::Percent(100.0))
                                MinHeight(Length::Px(eff_row_h))
                                FlexDirection::Row
                                AlignItems::Center
                                Gap(SPACE_SM)
                                Padding(Edges::symmetric(2.0, SPACE_SM))
                                Background(zebra_bg)
                            };
                            let ts_st: Style = style! {
                                Width(Length::Px(LOG_TS_COL_WIDTH))
                                FlexShrink(0.0)
                                FontFamily::Monospace
                                FontSize(11.0)
                                TextColor(pal.get_muted_foreground())
                                TextOverflow::Ellipsis
                            };
                            let src_st: Style = style! {
                                Width(Length::Px(LOG_SRC_COL_WIDTH))
                                FlexShrink(0.0)
                                FontFamily::Monospace
                                FontSize(11.5)
                                FontWeight::Medium
                                TextColor(pal.get_muted_foreground())
                                TextOverflow::Ellipsis
                            };
                            let msg_st: Style = style! {
                                FlexGrow(1.0)
                                FlexShrink(1.0)
                                MinWidth(Length::Px(0.0))
                                FontFamily::Monospace
                                FontSize(12.0)
                                TextColor(msg_fg)
                                TextOverflow::Ellipsis
                            };
                            let badge: NodeId =
                                EuvBadge::new(lvl_lbl.to_string(), lvl_tone, tok).mount();
                            let ts_text: String = entry.get_timestamp().clone();
                            let src_text: String = entry.get_source().clone();
                            let msg_text: String = entry.get_message().clone();
                            out.push(view! {
                                row {
                                    style: row_st
                                    role: A11yRole::ListItem
                                    text {
                                        style: ts_st
                                        { ts_text }
                                    }
                                    { badge }
                                    text {
                                        style: src_st
                                        { src_text }
                                    }
                                    text {
                                        style: msg_st
                                        { msg_text }
                                    }
                                }
                            });
                        }
                        vis_i += 1;
                    }
                    out
                });
                handle_rows.replace_children_safe(rows_host, visible_nodes);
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
