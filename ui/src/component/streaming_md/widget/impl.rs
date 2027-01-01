use super::*;

/// Fluent builder helpers for `EuvStreamingMarkdown`.
impl EuvStreamingMarkdown {
    /// Attaches a reactive citation source registry for `[1]` chip preview popovers.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `Signal<Vec<CitationSource>>` - Reactive citation metadata signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn citations(mut self, sources: Signal<Vec<CitationSource>>) -> Self {
        let _: &mut Self = self.set_citations(Some(sources));
        self
    }

    /// Sets a maximum scrollable viewport height enabling sticky auto-scroll and the Jump-to-latest pill.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `f32` - Maximum viewport height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn max_height(mut self, height: f32) -> Self {
        let _: &mut Self = self.set_max_height(height);
        self
    }

    /// Binds an external reactive elapsed thinking timer signal in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `Signal<u64>` - Elapsed milliseconds signal for `<think>` headers.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn thinking_elapsed_ms(mut self, elapsed: Signal<u64>) -> Self {
        let _: &mut Self = self.set_thinking_elapsed_ms(Some(elapsed));
        self
    }

    /// Configures whether fenced `EuvCodeBlock` blocks start collapsed by default (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `bool` - `true` to mount fenced code blocks collapsed until expanded by the user.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn code_blocks_collapsed_by_default(mut self, collapsed: bool) -> Self {
        let _: &mut Self = self.set_code_blocks_collapsed_by_default(collapsed);
        self
    }

    /// Sets the interactive text selection mode applied to rendered prose and embedded `EuvCodeBlock`s.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `TextSelectMode` - Selection mode applied to prose and embedded code lines.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        let _: &mut Self = self.set_text_select(Some(mode));
        self
    }

    /// Controls whether rendered prose and embedded code lines are selectable and copyable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `bool` - `true` enables `TextSelectMode::SelectAndCopy`, `false` sets `TextSelectMode::None`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a callback invoked when a Markdown hyperlink or citation source URL is activated.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `CallbackFn` - Hyperlink click handler.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn on_link_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_link_click(Some(Rc::new(handler)));
        self
    }

    /// Registers a callback invoked when an inline `[1]` citation chip is clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `CallbackFn` - Citation activation handler.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn on_citation_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(usize, Option<&CitationSource>) + 'static,
    {
        let _: &mut Self = self.set_on_citation_click(Some(Rc::new(handler)));
        self
    }

    /// Registers a callback invoked when copying fenced code blocks or Mermaid diagrams.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `CallbackFn` - Copy handler receiving copied text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_copy(Some(Rc::new(handler)));
        self
    }
}

/// Component rendering implementation for [`EuvStreamingMarkdown`].
impl EuvStreamingMarkdown {
    /// Renders `EuvStreamingMarkdown` with true O(Δ) incremental committed-block mounting, live healed tail patching, citation popovers, and smart sticky auto-scroll.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let content_sig: Signal<String> = self.get_content();
        let streaming_sig: Signal<bool> = self.get_is_streaming();
        let citations_sig: Option<Signal<Vec<CitationSource>>> = self.get_citations();
        let thinking_ms_sig: Option<Signal<u64>> = self.get_thinking_elapsed_ms();
        let max_height: f32 = self.get_max_height();
        let cb_collapsed: bool = self.get_code_blocks_collapsed_by_default();
        let text_select: Option<TextSelectMode> = self.get_text_select();
        let cb_opts: (bool, Option<TextSelectMode>) = (cb_collapsed, text_select);
        let Self {
            style,
            on_link_click,
            on_citation_click,
            on_copy,
            ..
        } = self;
        let callbacks: StreamingRenderCallbacks = (
            on_link_click.as_ref().map(Rc::clone),
            on_citation_click.as_ref().map(Rc::clone),
            on_copy.as_ref().map(Rc::clone),
        );
        let selected_citation: Signal<Option<usize>> = Signal::new(None);
        let sticky_bottom: Signal<bool> = Signal::new(true);
        let show_jump_pill: Signal<bool> = Signal::new(false);
        let use_inner_scroll: bool = max_height > 0.0;
        let parts: &EuvPartStyles = self.get_parts();
        let root_st: Style = if use_inner_scroll {
            parts.apply_root(
                style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Column)
                    Space::Gap(Length::Number(SPACE_SM))
                },
                *style,
            )
        } else {
            parts.apply_root(
                style! {
                    Width::Max(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Flex::Direction(FlexDirection::Column)
                    Flex::AlignItems(AlignItems::Start)
                    Space::Gap(Length::Number(SPACE_SM))
                    Flex::Shrink(FlexFactor::None)
                },
                *style,
            )
        };
        let mut scroll_st: Style = if use_inner_scroll {
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Scroll)
            }
        } else {
            style! {
                Width::Max(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(AlignItems::Start)
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Visible)
                Flex::Shrink(FlexFactor::None)
            }
        };
        if use_inner_scroll {
            let _: &mut LayoutStyle = scroll_st
                .get_mut_layout()
                .set_max_height(Length::Number(max_height));
        }
        if let Some(sel_mode) = text_select {
            let _: &mut TextStyle = scroll_st.get_mut_text().set_text_select(Some(sel_mode));
        }
        scroll_st = parts.apply(EuvUiPart::Body, parts.apply(EuvUiPart::Content, scroll_st));
        let host_col_st: Style = if use_inner_scroll {
            style! {
                Width::Size(Length::Percent(100.0))
                Layout::Display(Display::None)
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
            }
        } else {
            style! {
                Width::Max(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Layout::Display(Display::None)
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(AlignItems::Start)
                Space::Gap(Length::Number(SPACE_SM))
                Flex::Shrink(FlexFactor::None)
            }
        };
        let anchor_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
        };
        let popover_host_st: Style = parts.apply(
            EuvUiPart::Popover,
            if use_inner_scroll {
                style! {
                    Width::Size(Length::Percent(100.0))
                    Layout::Display(Display::None)
                    Flex::Direction(FlexDirection::Column)
                }
            } else {
                style! {
                    Width::Max(Length::Percent(100.0))
                    Layout::Display(Display::None)
                    Flex::Direction(FlexDirection::Column)
                    Flex::AlignItems(AlignItems::Start)
                    Flex::Shrink(FlexFactor::None)
                }
            },
        );
        let jump_row_st: Style = parts.apply(
            EuvUiPart::Action,
            style! {
                Width::Size(Length::Percent(100.0))
                Layout::Display(Display::None)
                Flex::Direction(FlexDirection::Row)
                Flex::JustifyContent(JustifyContent::End)
                Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, 0.0))
            },
        );
        let mut scroll_node: NodeId = NodeId::default();
        let mut committed_host: NodeId = NodeId::default();
        let mut tail_host: NodeId = NodeId::default();
        let mut tail_anchor: NodeId = NodeId::default();
        let mut popover_host: NodeId = NodeId::default();
        let mut jump_row_node: NodeId = NodeId::default();
        let root: NodeId = if use_inner_scroll {
            let handle_jump: WeakSceneHandle = ctx.get_scene().downgrade();
            let jump_btn: NodeId = EuvButton::new(
                UiI18nStrings::current().get_jump_to_latest().to_string(),
                base_tokens,
            )
            .small()
            .on_click(move |_: &Event| {
                let _: bool = sticky_bottom.set_if_changed(true);
                let _: bool = show_jump_pill.set_if_changed(false);
                handle_jump.with_write(
                    |tree: &mut SceneTree| {
                        tree.request_scroll_into_view(tail_anchor);
                    },
                    (),
                );
            })
            .mount();
            view! {
                column {
                    style: root_st
                    role: A11yRole::Region
                    a11y_label: SMD_A11Y_ROOT.to_string()
                    scroll {
                        node_ref: scroll_node
                        style: scroll_st
                        column {
                            node_ref: committed_host
                            style: host_col_st
                        }
                        column {
                            node_ref: tail_host
                            style: host_col_st
                        }
                        view {
                            node_ref: tail_anchor
                            style: anchor_st
                        }
                    }
                    row {
                        node_ref: jump_row_node
                        style: jump_row_st
                        { jump_btn }
                    }
                    column {
                        node_ref: popover_host
                        style: popover_host_st
                    }
                }
            }
        } else {
            view! {
                column {
                    style: root_st
                    role: A11yRole::Region
                    a11y_label: SMD_A11Y_ROOT.to_string()
                    column {
                        node_ref: scroll_node
                        style: scroll_st
                        column {
                            node_ref: committed_host
                            style: host_col_st
                        }
                        column {
                            node_ref: tail_host
                            style: host_col_st
                        }
                    }
                    column {
                        node_ref: popover_host
                        style: popover_host_st
                    }
                }
            }
        };
        if use_inner_scroll {
            ctx.on_scroll(scroll_node, move |ui_event: &Event| {
                if let EventKind::Scroll(delta) = ui_event.get_kind()
                    && delta.get_y() < SMD_SCROLL_UNPIN_THRESHOLD
                {
                    let _: bool = sticky_bottom.set_if_changed(false);
                    let _: bool = show_jump_pill.set_if_changed(true);
                }
            });
        }
        let parser_cell: Rc<RefCell<StreamingMarkdownParser>> =
            Rc::new(RefCell::new(StreamingMarkdownParser::new()));
        let last_raw: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        let mounted_committed: Rc<Cell<usize>> = Rc::new(Cell::new(0));
        let prev_theme_key: Rc<Cell<ThemeKey>> = Rc::new(Cell::new(init_tok.key()));
        let prev_committed_visible: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let prev_tail_visible: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let prev_tail_rev: Rc<Cell<u64>> = Rc::new(Cell::new(u64::MAX));
        let prev_streaming_state: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let persistent_caret: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
        let live_tail_slot: Rc<RefCell<LiveTailSlot>> = Rc::new(RefCell::new(LiveTailSlot::None));
        let handle_stream: SceneHandle = ctx.get_scene().clone();
        let ctx_stream: Context = ctx.clone();
        let callbacks_stream: StreamingRenderCallbacks = (
            callbacks.0.as_ref().map(Rc::clone),
            callbacks.1.as_ref().map(Rc::clone),
            callbacks.2.as_ref().map(Rc::clone),
        );
        let handle_pop: SceneHandle = ctx.get_scene().clone();
        let ctx_pop: Context = ctx.clone();
        let link_cb_pop: Option<MarkdownStrCallback> = callbacks.0.as_ref().map(Rc::clone);
        let handle_jump_vis: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            if use_inner_scroll {
                let _: Effect = Effect::new(move || {
                    let visible: bool = show_jump_pill.get();
                    handle_jump_vis.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(jump_row_node) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(if visible {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    });
                                let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(jump_row_node, dirty_layout_sub | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                });
            }
            let popover_was_open: Cell<bool> = Cell::new(false);
            let _: Effect = Effect::new(move || {
                let sel_opt: Option<usize> = selected_citation.get();
                if sel_opt.is_none() && !popover_was_open.get() {
                    return;
                }
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let mut next_children: Vec<NodeId> = Vec::new();
                if let Some(idx) = sel_opt {
                    let list_snapshot: Vec<CitationSource> = citations_sig
                        .map(|sig: Signal<Vec<CitationSource>>| sig.get())
                        .unwrap_or_default();
                    let found: Option<CitationSource> = list_snapshot
                        .into_iter()
                        .find(|item: &CitationSource| item.get_index() == idx);
                    let card_node: NodeId = Context::with(ctx_pop.clone(), || {
                        mount_citation_popover_card(
                            idx,
                            found,
                            tok,
                            selected_citation,
                            link_cb_pop.as_ref().map(Rc::clone),
                        )
                    });
                    next_children.push(card_node);
                }
                let has_popover: bool = !next_children.is_empty();
                popover_was_open.set(has_popover);
                handle_pop.replace_children_safe(popover_host, &next_children);
                handle_pop.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(popover_host) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(if has_popover {
                                    Display::Flex
                                } else {
                                    Display::None
                                });
                            let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(popover_host, dirty_layout_sub | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let streaming_now: bool = streaming_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let elapsed_ms_untracked: u64 = thinking_ms_sig
                    .map(|sig: Signal<u64>| sig.get_untracked())
                    .unwrap_or(0);
                let theme_changed: bool = prev_theme_key.replace(tok.key()) != tok.key();
                let prev_count: usize = mounted_committed.get();
                let parse_result: Option<(
                    bool,
                    usize,
                    Vec<StreamingMdBlock>,
                    TailUpdatePlan,
                    bool,
                )> = content_sig.with_ref(|raw_text: &String| {
                    let (Ok(mut parser_guard), Ok(mut raw_guard)) =
                        (parser_cell.try_borrow_mut(), last_raw.try_borrow_mut())
                    else {
                        return None;
                    };
                    let _: &mut StreamingMarkdownParser =
                        parser_guard.set_thinking_elapsed_ms(elapsed_ms_untracked);
                    let is_append: bool = !theme_changed
                        && is_incremental_prefix_match(raw_text.as_str(), raw_guard.as_str());
                    let (full_reset, next_committed_total, new_committed_blocks): (
                        bool,
                        usize,
                        Vec<StreamingMdBlock>,
                    ) = if is_append {
                        let prev_len: usize = raw_guard.len();
                        let delta_slice: &str = raw_text.get(prev_len..).unwrap_or("");
                        if !delta_slice.is_empty() {
                            let _: StreamingParseDelta = parser_guard.push_chunk(delta_slice);
                            raw_guard.push_str(delta_slice);
                        }
                        if !streaming_now && !parser_guard.get_is_finished() {
                            let _: StreamingParseDelta = parser_guard.finish();
                        }
                        let total_committed: usize = parser_guard.get_committed_blocks().len();
                        let appended: Vec<StreamingMdBlock> = if total_committed > prev_count {
                            parser_guard.get_committed_blocks()[prev_count..total_committed]
                                .to_vec()
                        } else {
                            Vec::new()
                        };
                        (false, total_committed, appended)
                    } else {
                        parser_guard.reset();
                        let _: &mut StreamingMarkdownParser =
                            parser_guard.set_thinking_elapsed_ms(elapsed_ms_untracked);
                        let _: StreamingParseDelta = parser_guard.push_chunk(raw_text.as_str());
                        if !streaming_now {
                            let _: StreamingParseDelta = parser_guard.finish();
                        }
                        raw_guard.clear();
                        raw_guard.push_str(raw_text.as_str());
                        let all_committed: Vec<StreamingMdBlock> =
                            parser_guard.get_committed_blocks().clone();
                        let total_committed: usize = all_committed.len();
                        (true, total_committed, all_committed)
                    };
                    let healed_tail: &[StreamingMdBlock] =
                        parser_guard.get_healed_tail_blocks().as_slice();
                    let has_tail_now: bool = !healed_tail.is_empty() || streaming_now;
                    let cur_tail_rev: u64 = parser_guard.get_tail_revision();
                    let stream_diff: bool = prev_streaming_state.get() != streaming_now;
                    let rev_diff: bool = prev_tail_rev.get() != cur_tail_rev;
                    let tail_changed: bool = (theme_changed || stream_diff) || rev_diff;
                    let plan: TailUpdatePlan = if !tail_changed {
                        TailUpdatePlan::Unchanged
                    } else {
                        let in_place_opt: Option<TailUpdatePlan> = if !theme_changed && !stream_diff
                        {
                            live_tail_slot.try_borrow().ok().and_then(
                                |slot_guard: Ref<'_, LiveTailSlot>| {
                                    try_plan_in_place_tail_update(&slot_guard, healed_tail)
                                },
                            )
                        } else {
                            None
                        };
                        prev_tail_rev.set(cur_tail_rev);
                        prev_streaming_state.set(streaming_now);
                        if let Some(patch_plan) = in_place_opt {
                            patch_plan
                        } else {
                            TailUpdatePlan::Remount {
                                blocks: parser_guard.get_healed_tail_blocks().clone(),
                            }
                        }
                    };
                    Some((
                        full_reset,
                        next_committed_total,
                        new_committed_blocks,
                        plan,
                        has_tail_now,
                    ))
                });
                let Some((
                    full_reset,
                    next_committed_total,
                    new_committed_blocks,
                    tail_plan,
                    mut has_tail,
                )) = parse_result
                else {
                    return;
                };
                mounted_committed.set(next_committed_total);
                if full_reset {
                    let rebuilt_nodes: Vec<NodeId> = Context::with(ctx_stream.clone(), || {
                        new_committed_blocks
                            .iter()
                            .map(|blk: &StreamingMdBlock| {
                                mount_streaming_block(
                                    blk,
                                    tok,
                                    citations_sig,
                                    selected_citation,
                                    &callbacks_stream,
                                    cb_opts,
                                )
                            })
                            .collect()
                    });
                    handle_stream.replace_children_safe(committed_host, &rebuilt_nodes);
                } else if !new_committed_blocks.is_empty() {
                    let added_nodes: Vec<NodeId> = Context::with(ctx_stream.clone(), || {
                        new_committed_blocks
                            .iter()
                            .map(|blk: &StreamingMdBlock| {
                                mount_streaming_block(
                                    blk,
                                    tok,
                                    citations_sig,
                                    selected_citation,
                                    &callbacks_stream,
                                    cb_opts,
                                )
                            })
                            .collect()
                    });
                    handle_stream.with_write(
                        |tree: &mut SceneTree| {
                            tree.append_children(committed_host, added_nodes.as_slice());
                        },
                        (),
                    );
                }
                let has_committed: bool = next_committed_total > 0;
                let committed_vis_changed: bool =
                    prev_committed_visible.replace(has_committed) != has_committed;
                let committed_mutated: bool =
                    full_reset || !new_committed_blocks.is_empty() || committed_vis_changed;
                let mut tail_changed: bool = !matches!(tail_plan, TailUpdatePlan::Unchanged);
                let mut tail_in_place_updated: bool = false;
                let mut fallback_remount: bool = false;
                match tail_plan {
                    TailUpdatePlan::Unchanged => {}
                    TailUpdatePlan::PatchPlainParagraph {
                        text_node,
                        next_text,
                    } => {
                        let updated: bool = handle_stream.with_write(
                            |tree: &mut SceneTree| -> bool {
                                if let Some(node) = tree.get_node_mut(text_node) {
                                    if let NodeKind::Text(cur_txt) = node.get_mut_kind() {
                                        cur_txt.clear();
                                        cur_txt.push_str(next_text.as_str());
                                    } else {
                                        let _: &mut SceneNode =
                                            node.set_kind(NodeKind::Text(next_text));
                                    }
                                    tree.mark_dirty(
                                        text_node,
                                        (DIRTY_TEXT | DIRTY_LAYOUT) | DIRTY_PAINT,
                                    );
                                    true
                                } else {
                                    false
                                }
                            },
                            false,
                        );
                        tail_in_place_updated = updated;
                        fallback_remount = !updated;
                    }
                    TailUpdatePlan::PatchFormattedParagraph {
                        row_node,
                        last_text_node,
                        updated_last_piece,
                        appended_pieces,
                        prefix_keep_len,
                        tail_source,
                        next_last_piece,
                    } => {
                        let patched_last_node: Option<NodeId> = handle_stream.with_write(
                            |tree: &mut SceneTree| -> Option<NodeId> {
                                let base_style: Style = {
                                    let existing_node: &mut SceneNode =
                                        tree.get_node_mut(last_text_node)?;
                                    if !matches!(existing_node.get_kind(), NodeKind::Text(_)) {
                                        return None;
                                    }
                                    let style_copy: Style = existing_node.get_style();
                                    if let Some(updated_txt) = updated_last_piece {
                                        let overflow: TextOverflow =
                                            inline_word_overflow(updated_txt.as_str());
                                        let _: &mut TextStyle = existing_node
                                            .get_mut_style()
                                            .get_mut_text()
                                            .set_overflow(overflow);
                                        if let NodeKind::Text(cur_txt) =
                                            existing_node.get_mut_kind()
                                        {
                                            cur_txt.clear();
                                            cur_txt.push_str(updated_txt.as_str());
                                        } else {
                                            let _: &mut SceneNode =
                                                existing_node.set_kind(NodeKind::Text(updated_txt));
                                        }
                                        tree.mark_dirty(
                                            last_text_node,
                                            (DIRTY_TEXT | DIRTY_LAYOUT) | DIRTY_PAINT,
                                        );
                                    }
                                    style_copy
                                };
                                if appended_pieces.is_empty() {
                                    return Some(last_text_node);
                                }
                                let mut new_nodes: Vec<NodeId> =
                                    Vec::with_capacity(appended_pieces.len());
                                for piece in appended_pieces.into_iter() {
                                    let mut piece_style: Style = base_style;
                                    let _: &mut TextStyle = piece_style
                                        .get_mut_text()
                                        .set_overflow(inline_word_overflow(piece.as_str()));
                                    new_nodes.push(tree.create_text(piece, piece_style));
                                }
                                let next_tail_node: NodeId = *new_nodes.last()?;
                                tree.append_children(row_node, new_nodes.as_slice());
                                tree.mark_dirty(row_node, DIRTY_LAYOUT | DIRTY_PAINT);
                                Some(next_tail_node)
                            },
                            None,
                        );
                        if let Some(next_last_node) = patched_last_node {
                            if let Ok(mut slot_guard) = live_tail_slot.try_borrow_mut()
                                && let LiveTailSlot::FormattedParagraph {
                                    last_text_node: slot_last,
                                    prev_span_text: slot_span_text,
                                    prev_last_piece: slot_last_piece,
                                    ..
                                } = &mut *slot_guard
                            {
                                *slot_last = next_last_node;
                                if slot_span_text.is_char_boundary(prefix_keep_len) {
                                    slot_span_text.truncate(prefix_keep_len);
                                    slot_span_text.push_str(tail_source.as_str());
                                } else {
                                    *slot_span_text = tail_source;
                                }
                                *slot_last_piece = next_last_piece;
                            }
                            tail_in_place_updated = true;
                        } else {
                            fallback_remount = true;
                        }
                    }
                    TailUpdatePlan::PatchOpenCodeFence {
                        code_text_node,
                        live_code_buf,
                        next_code,
                    } => {
                        if let Ok(mut buf_guard) = live_code_buf.try_borrow_mut() {
                            buf_guard.clear();
                            buf_guard.push_str(next_code.as_str());
                        }
                        let updated: bool = handle_stream.with_write(
                            |tree: &mut SceneTree| -> bool {
                                if let Some(node) = tree.get_node_mut(code_text_node) {
                                    if let NodeKind::Text(cur_txt) = node.get_mut_kind() {
                                        cur_txt.clear();
                                        cur_txt.push_str(next_code.as_str());
                                    } else {
                                        let _: &mut SceneNode =
                                            node.set_kind(NodeKind::Text(next_code));
                                    }
                                    tree.mark_dirty(
                                        code_text_node,
                                        (DIRTY_TEXT | DIRTY_LAYOUT) | DIRTY_PAINT,
                                    );
                                    true
                                } else {
                                    false
                                }
                            },
                            false,
                        );
                        tail_in_place_updated = updated;
                        fallback_remount = !updated;
                    }
                    TailUpdatePlan::PatchOpenThinking {
                        body_text_node,
                        next_content,
                    } => {
                        let updated: bool = handle_stream.with_write(
                            |tree: &mut SceneTree| -> bool {
                                if let Some(node) = tree.get_node_mut(body_text_node) {
                                    if let NodeKind::Text(cur_txt) = node.get_mut_kind() {
                                        cur_txt.clear();
                                        cur_txt.push_str(next_content.as_str());
                                    } else {
                                        let _: &mut SceneNode =
                                            node.set_kind(NodeKind::Text(next_content));
                                    }
                                    tree.mark_dirty(
                                        body_text_node,
                                        (DIRTY_TEXT | DIRTY_LAYOUT) | DIRTY_PAINT,
                                    );
                                    true
                                } else {
                                    false
                                }
                            },
                            false,
                        );
                        tail_in_place_updated = updated;
                        fallback_remount = !updated;
                    }
                    TailUpdatePlan::PatchHeading {
                        row_node,
                        text_node,
                        next_text,
                    } => {
                        let updated: bool = handle_stream.with_write(
                            |tree: &mut SceneTree| -> bool {
                                let text_ok: bool = if let Some(node) = tree.get_node_mut(text_node)
                                {
                                    if let NodeKind::Text(cur_txt) = node.get_mut_kind() {
                                        cur_txt.clear();
                                        cur_txt.push_str(next_text.as_str());
                                    } else {
                                        let _: &mut SceneNode =
                                            node.set_kind(NodeKind::Text(next_text.clone()));
                                    }
                                    tree.mark_dirty(
                                        text_node,
                                        (DIRTY_TEXT | DIRTY_LAYOUT) | DIRTY_PAINT,
                                    );
                                    true
                                } else {
                                    false
                                };
                                if text_ok
                                    && let Some(rnode) = tree.get_node_mut(row_node)
                                    && let Some(props) = rnode.get_mut_a11y().as_mut()
                                {
                                    let _: &mut A11yProps = props.set_label(next_text);
                                }
                                text_ok
                            },
                            false,
                        );
                        tail_in_place_updated = updated;
                        fallback_remount = !updated;
                    }
                    TailUpdatePlan::Remount { blocks } => {
                        let mut next_slot: LiveTailSlot = LiveTailSlot::None;
                        let tail_nodes: Vec<NodeId> = Context::with(ctx_stream.clone(), || {
                            let mut out: Vec<NodeId> = Vec::with_capacity(blocks.len() + 1);
                            if blocks.len() == 1 {
                                match blocks[0].get_kind() {
                                    StreamingMdBlockKind::CodeFence {
                                        language,
                                        title,
                                        highlight_lines,
                                        code,
                                        is_streaming_open: true,
                                    } => {
                                        let (card_root, code_text_node, live_code_buf): (
                                            NodeId,
                                            NodeId,
                                            Rc<RefCell<String>>,
                                        ) = mount_streaming_open_code_card(
                                            language.as_str(),
                                            title.as_deref(),
                                            code.as_str(),
                                            tok,
                                            callbacks_stream.2.as_ref().map(Rc::clone),
                                            cb_collapsed,
                                        );
                                        out.push(card_root);
                                        next_slot = LiveTailSlot::OpenCodeFence {
                                            code_text_node,
                                            live_code_buf,
                                            language: language.clone(),
                                            title: title.clone(),
                                            highlight_lines: highlight_lines.clone(),
                                        };
                                    }
                                    StreamingMdBlockKind::Thinking {
                                        content,
                                        is_open: true,
                                        elapsed_ms,
                                    } => {
                                        let (card_root, body_text_node): (NodeId, NodeId) =
                                            mount_thinking_card_live(
                                                content.as_str(),
                                                true,
                                                *elapsed_ms,
                                                thinking_ms_sig,
                                                tok,
                                            );
                                        out.push(card_root);
                                        next_slot = LiveTailSlot::OpenThinking { body_text_node };
                                    }
                                    _ => {
                                        out.push(mount_streaming_block(
                                            &blocks[0],
                                            tok,
                                            citations_sig,
                                            selected_citation,
                                            &callbacks_stream,
                                            cb_opts,
                                        ));
                                    }
                                }
                            } else {
                                for blk in blocks.iter() {
                                    if let StreamingMdBlockKind::Thinking {
                                        content,
                                        is_open: true,
                                        elapsed_ms,
                                    } = blk.get_kind()
                                    {
                                        let (card_root, _): (NodeId, NodeId) =
                                            mount_thinking_card_live(
                                                content.as_str(),
                                                true,
                                                *elapsed_ms,
                                                thinking_ms_sig,
                                                tok,
                                            );
                                        out.push(card_root);
                                    } else {
                                        out.push(mount_streaming_block(
                                            blk,
                                            tok,
                                            citations_sig,
                                            selected_citation,
                                            &callbacks_stream,
                                            cb_opts,
                                        ));
                                    }
                                }
                            }
                            if streaming_now {
                                let reused_caret: Option<NodeId> = if theme_changed {
                                    None
                                } else {
                                    persistent_caret.get().filter(|cid: &NodeId| {
                                        handle_stream.with_read(
                                            |tree: &SceneTree| tree.get_node(*cid).is_some(),
                                            false,
                                        )
                                    })
                                };
                                let caret_id: NodeId = reused_caret.unwrap_or_else(|| {
                                    let created: NodeId = mount_streaming_caret(tok);
                                    persistent_caret.set(Some(created));
                                    created
                                });
                                out.push(caret_id);
                            } else {
                                persistent_caret.set(None);
                            }
                            out
                        });
                        if matches!(next_slot, LiveTailSlot::None)
                            && blocks.len() == 1
                            && let Some(first_tail_node) = tail_nodes.first().copied()
                        {
                            if extract_plain_tail_paragraph(blocks.as_slice()).is_some() {
                                next_slot = LiveTailSlot::PlainParagraph {
                                    text_node: first_tail_node,
                                };
                            } else if let StreamingMdBlockKind::Heading { level, inlines, .. } =
                                blocks[0].get_kind()
                                && inlines.iter().all(|sp: &StreamingMdInline| {
                                    matches!(sp, StreamingMdInline::Text(_))
                                })
                            {
                                let heading_txt_opt: Option<NodeId> = handle_stream.with_read(
                                    |tree: &SceneTree| -> Option<NodeId> {
                                        let last_kid: NodeId = tree.last_child(first_tail_node)?;
                                        let is_txt: bool = tree
                                            .get_node(last_kid)
                                            .map(|n: &SceneNode| {
                                                matches!(n.get_kind(), NodeKind::Text(_))
                                            })
                                            .unwrap_or(false);
                                        if is_txt { Some(last_kid) } else { None }
                                    },
                                    None,
                                );
                                if let Some(text_node) = heading_txt_opt {
                                    next_slot = LiveTailSlot::Heading {
                                        row_node: first_tail_node,
                                        text_node,
                                        level: *level,
                                    };
                                }
                            } else if let StreamingMdBlockKind::Paragraph(inlines) =
                                blocks[0].get_kind()
                                && !inlines.is_empty()
                                && !inlines.iter().any(|sp: &StreamingMdInline| {
                                    matches!(sp, StreamingMdInline::HardBreak)
                                })
                                && let Some((last_kind, last_txt)) =
                                    inlines.last().and_then(classify_formatted_tail_inline)
                                && !last_txt.is_empty()
                            {
                                let prev_pieces: Vec<String> = split_inline_wrap_pieces(last_txt);
                                let expected_last: Option<&String> = prev_pieces.last();
                                let last_child_opt: Option<NodeId> = handle_stream.with_read(
                                    |tree: &SceneTree| -> Option<NodeId> {
                                        let row_is_flex_row: bool = tree
                                            .get_node(first_tail_node)
                                            .map(|n: &SceneNode| {
                                                n.get_style().get_layout().get_flex_direction()
                                                    == FlexDirection::Row
                                            })
                                            .unwrap_or(false);
                                        if !row_is_flex_row {
                                            return None;
                                        }
                                        let last_kid: NodeId = tree.last_child(first_tail_node)?;
                                        let kid_matches: bool = tree
                                            .get_node(last_kid)
                                            .map(|n: &SceneNode| {
                                                match (n.get_kind(), expected_last) {
                                                    (NodeKind::Text(cur), Some(exp)) => cur == exp,
                                                    _ => false,
                                                }
                                            })
                                            .unwrap_or(false);
                                        if kid_matches { Some(last_kid) } else { None }
                                    },
                                    None,
                                );
                                if let Some(last_text_node) = last_child_opt {
                                    let prev_last_piece: String =
                                        prev_pieces.last().cloned().unwrap_or_default();
                                    next_slot = LiveTailSlot::FormattedParagraph {
                                        row_node: first_tail_node,
                                        last_text_node,
                                        prefix_inlines: inlines[..inlines.len() - 1].to_vec(),
                                        last_kind,
                                        prev_span_text: last_txt.to_string(),
                                        prev_last_piece,
                                    };
                                }
                            }
                        }
                        has_tail = !tail_nodes.is_empty();
                        if let Ok(mut slot_guard) = live_tail_slot.try_borrow_mut() {
                            *slot_guard = next_slot;
                        }
                        handle_stream.replace_children_safe(tail_host, &tail_nodes);
                    }
                }
                if fallback_remount {
                    if let Ok(mut slot_guard) = live_tail_slot.try_borrow_mut() {
                        *slot_guard = LiveTailSlot::None;
                    }
                    let fallback_blocks: Vec<StreamingMdBlock> = parser_cell
                        .try_borrow()
                        .ok()
                        .map(|guard: Ref<'_, StreamingMarkdownParser>| {
                            guard.get_healed_tail_blocks().clone()
                        })
                        .unwrap_or_default();
                    let tail_nodes: Vec<NodeId> = Context::with(ctx_stream.clone(), || {
                        let mut out: Vec<NodeId> = fallback_blocks
                            .iter()
                            .map(|blk: &StreamingMdBlock| {
                                mount_streaming_block(
                                    blk,
                                    tok,
                                    citations_sig,
                                    selected_citation,
                                    &callbacks_stream,
                                    cb_opts,
                                )
                            })
                            .collect();
                        if streaming_now {
                            let created: NodeId = mount_streaming_caret(tok);
                            persistent_caret.set(Some(created));
                            out.push(created);
                        } else {
                            persistent_caret.set(None);
                        }
                        out
                    });
                    has_tail = !tail_nodes.is_empty();
                    tail_changed = true;
                    tail_in_place_updated = false;
                    handle_stream.replace_children_safe(tail_host, &tail_nodes);
                }
                let tail_vis_changed: bool = prev_tail_visible.replace(has_tail) != has_tail;
                let tail_needs_host_dirty: bool =
                    (tail_changed && !tail_in_place_updated) || tail_vis_changed;
                if committed_mutated
                    || tail_needs_host_dirty
                    || (use_inner_scroll && sticky_bottom.get_untracked())
                {
                    handle_stream.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let dirty_all: u16 = dirty_layout_sub | DIRTY_PAINT;
                            if committed_mutated
                                && let Some(node) = tree.get_node_mut(committed_host)
                            {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(if has_committed {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    });
                                tree.mark_dirty(committed_host, dirty_all);
                            }
                            if tail_needs_host_dirty
                                && let Some(node) = tree.get_node_mut(tail_host)
                            {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(if has_tail {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    });
                                tree.mark_dirty(tail_host, dirty_all);
                            }
                            if use_inner_scroll && sticky_bottom.get_untracked() {
                                tree.request_scroll_into_view(tail_anchor);
                            }
                        },
                        (),
                    );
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
