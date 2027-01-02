use super::*;

/// Filtering, callback, and contrast-safe state helpers for `EuvAutocomplete`.
impl EuvAutocomplete {
    /// Attaches a callback invoked with the selected suggestion string.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Closure receiving `&str`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated autocomplete descriptor.
    #[must_use]
    pub fn on_select<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str) + 'static,
    {
        let _: &mut Self = self.set_on_select(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Attaches an inline trailing action node inside the autocomplete input row.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed to the right of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated autocomplete descriptor.
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        let _: &mut Self = self.set_trailing(Some(node));
        self
    }

    /// Appends one inline trailing action node to the autocomplete input's right-side action slot.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed to the right of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated autocomplete descriptor.
    #[must_use]
    pub fn trailing_action(mut self, node: NodeId) -> Self {
        self.get_mut_trailing_actions().push(node);
        self
    }

    /// Replaces the autocomplete input's right-side inline action slot with an ordered list of mounted action nodes.
    ///
    /// # Arguments
    ///
    /// - `Vec<NodeId>` - Ordered trailing action nodes rendered on the same row as the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated autocomplete descriptor.
    #[must_use]
    pub fn trailing_actions(mut self, nodes: Vec<NodeId>) -> Self {
        let _: &mut Self = self.set_trailing_actions(nodes);
        self
    }

    /// Filters `suggestions` against `query`, returning `(option_index, Option<(match_start, match_end)>)`.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Candidate suggestion list.
    /// - `&str` - Current input query text.
    /// - `usize` - Maximum matches returned (`0` uses `AUTOCOMPLETE_DEFAULT_MAX_RESULTS`).
    /// - `bool` - Whether an empty query returns top suggestions.
    ///
    /// # Returns
    ///
    /// - `Vec<(usize, Option<(usize, usize)>)>` - Filtered indices paired with highlighted byte spans.
    #[must_use]
    pub fn filter_suggestions(
        suggestions: &[String],
        query: &str,
        max_results: usize,
        open_on_empty: bool,
    ) -> Vec<(usize, Option<(usize, usize)>)> {
        let limit: usize = if max_results == 0 {
            AUTOCOMPLETE_DEFAULT_MAX_RESULTS
        } else {
            max_results
        };
        let trimmed: &str = query.trim();
        let mut results: Vec<(usize, Option<(usize, usize)>)> = Vec::new();
        if trimmed.is_empty() {
            if !open_on_empty {
                return results;
            }
            for idx in 0..suggestions.len().min(limit) {
                results.push((idx, None));
            }
            return results;
        }
        for (idx, item) in suggestions.iter().enumerate() {
            if let Some(span) = find_case_insensitive_span(item, trimmed) {
                results.push((idx, Some(span)));
                if results.len() >= limit {
                    break;
                }
            }
        }
        results
    }

    /// Resolves contrast-safe, hover-invariant colors for an autocomplete suggestion row.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this row is keyboard-highlighted / active.
    /// - `bool` - Whether the pointer hovers this row.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn option_colors(palette: ThemePalette, active: bool, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OptionItem, active, hovered, false)
    }
}

/// Component rendering implementation for [`EuvAutocomplete`].
impl EuvAutocomplete {
    /// Renders `EuvAutocomplete` into the ambient framework-managed `Context`.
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
        let value_sig: Signal<String> = self.get_value();
        let max_results: usize = self.get_max_results();
        let open_on_empty: bool = self.get_open_on_empty();
        let disabled: bool = self.get_disabled();
        let trailing_opt: Option<NodeId> = self.get_trailing();
        let trailing_nodes: Vec<NodeId> =
            collect_trailing_action_nodes(trailing_opt, self.get_trailing_actions().as_slice());
        let has_trailing: bool = !trailing_nodes.is_empty();
        let Self {
            suggestions,
            placeholder,
            empty_text,
            on_select,
            style,
            parts,
            ..
        } = self;
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let popover_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Menu),
            parts.get(EuvUiPart::Popover),
        );
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let text_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let suggestions_rc: Rc<[String]> = Rc::from(suggestions.as_slice());
        let resolved_placeholder: String = if placeholder.trim().is_empty() {
            AUTOCOMPLETE_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let resolved_empty: String = if empty_text.trim().is_empty() {
            AUTOCOMPLETE_DEFAULT_EMPTY.to_string()
        } else {
            empty_text.clone()
        };
        let on_select_cb: Option<EuvInputStrCallback> = on_select.clone();
        let open_sig: Signal<bool> = Signal::new(false);
        let active_pos_sig: Signal<usize> = Signal::new(0);
        let init_val: String = value_sig.get_untracked();
        let init_caret: usize = init_val.len();
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
            if disabled { Paint::Opacity(Opacity::Number(INPUT_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let input_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(init_geometry.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(13.0))
            Text::Color(card_surface.get_fg())
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_md()))
        }
        .with_overrides(input_ov);
        let popover_style: Style = style! {
            Layout::Display(Display::None)
            Interact::PointerEvents(PointerEvents::None)
            Flex::Direction(FlexDirection::Column)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(init_geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(popover_ov);
        let on_input_change = move |ui_event: &Event| {
            if disabled {
                return;
            }
            if let EventKind::Change(next_text) = ui_event.get_kind() {
                let _: bool = value_sig.set_if_changed(next_text.clone());
                let should_open: bool = open_on_empty || !next_text.trim().is_empty();
                let _: bool = open_sig.set_if_changed(should_open);
                let _: bool = active_pos_sig.set_if_changed(0);
            }
        };
        let sugg_for_list: Rc<[String]> = Rc::clone(&suggestions_rc);
        let cb_for_list: Option<EuvInputStrCallback> = on_select_cb.clone();
        let empty_for_list: String = resolved_empty;
        let build_suggestions = move || -> Vec<NodeId> {
            if disabled {
                return Vec::new();
            }
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
            let query: String = value_sig.get();
            let active_pos: usize = active_pos_sig.get();
            let matches: Vec<(usize, Option<(usize, usize)>)> =
                Self::filter_suggestions(&sugg_for_list, &query, max_results, open_on_empty);
            if matches.is_empty() {
                let empty_fg: Color = live_p
                    .readable_foreground_with(live_p.get_muted_foreground(), live_p.get_card());
                let empty_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Text::Size(Length::Number(12.0))
                    Text::Color(empty_fg)
                }
                .with_overrides(empty_ov);
                return vec![view! {
                    text {
                        style: empty_style
                        { empty_for_list.clone() }
                    }
                }];
            }
            let clamped_active: usize = active_pos.min(matches.len().saturating_sub(1));
            let mut rows: Vec<NodeId> = Vec::with_capacity(matches.len());
            for (pos, (sugg_idx, span_opt)) in matches.into_iter().enumerate() {
                let item_text: String = sugg_for_list[sugg_idx].clone();
                let is_active: bool = pos == clamped_active;
                let row_colors: SurfaceColors = Self::option_colors(live_p, is_active, false);
                let row_hover: SurfaceColors = Self::option_colors(live_p, is_active, true);
                let cur_item_ov: Option<Style> = if is_active {
                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                } else {
                    item_ov
                };
                let cur_hover_ov: Option<Style> =
                    EuvPartStyles::combine_optional(cur_item_ov, hover_ov);
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(live_g.get_control_sm()))
                    Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                    Flex::AlignItems(AlignItems::Center)
                    Paint::Background(row_colors.get_bg())
                    Paint::Radius(Length::Number(item_radius))
                    Layout::Overflow(Overflow::Hidden)
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(cur_item_ov);
                let normal_txt_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::Normal)
                    Text::Color(row_colors.get_fg())
                }
                .with_overrides(text_ov);
                let match_txt_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(row_colors.get_fg())
                }
                .with_overrides(text_ov);
                let chosen_text: String = item_text.clone();
                let cb_click: Option<EuvInputStrCallback> = cb_for_list.clone();
                let on_pick = move |_: &Event| {
                    if disabled {
                        return;
                    }
                    let _: bool = value_sig.set_if_changed(chosen_text.clone());
                    let _: bool = open_sig.set_if_changed(false);
                    if let Some(cb) = cb_click.as_ref()
                        && let Ok(mut func) = cb.try_borrow_mut()
                    {
                        func(&chosen_text);
                    }
                };
                let (prefix_s, match_s, suffix_s): (String, String, String) =
                    if let Some((b_start, b_end)) = span_opt
                        && b_start <= b_end
                        && b_end <= item_text.len()
                        && item_text.is_char_boundary(b_start)
                        && item_text.is_char_boundary(b_end)
                    {
                        (
                            item_text[..b_start].to_string(),
                            item_text[b_start..b_end].to_string(),
                            item_text[b_end..].to_string(),
                        )
                    } else {
                        (item_text.clone(), String::new(), String::new())
                    };
                let row_node: NodeId = view! {
                    row {
                        style: row_style
                        role: A11yRole::ListItem
                        a11y_label: item_text
                        on_click: on_pick
                        if !prefix_s.is_empty() {
                            text {
                                style: normal_txt_style
                                { prefix_s }
                            }
                        }
                        if !match_s.is_empty() {
                            text {
                                style: match_txt_style
                                { match_s }
                            }
                        }
                        if !suffix_s.is_empty() {
                            text {
                                style: normal_txt_style
                                { suffix_s }
                            }
                        }
                    }
                };
                Context::current().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some(rn) = tree.get_node_mut(row_node) {
                            let mut h_paint: PaintStyle = rn.style_ref().get_paint();
                            let _: &mut PaintStyle =
                                h_paint.set_background(Some(row_hover.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, cur_hover_ov);
                            let _: &mut SceneNode = rn.set_hover_style(Some(h_paint));
                        }
                    },
                    (),
                );
                rows.push(row_node);
            }
            rows
        };
        let a11y_lbl: String = if resolved_placeholder.trim().is_empty() {
            AUTOCOMPLETE_A11Y_LABEL.to_string()
        } else {
            resolved_placeholder.clone()
        };
        let mut popover_node: NodeId = NodeId::default();
        let (input_node, trigger_node): (NodeId, NodeId) = if has_trailing {
            let mut inner_st: Style = Style::default();
            let _: &mut LayoutStyle = inner_st
                .get_mut_layout()
                .set_flex_grow(1.0)
                .set_flex_shrink(1.0)
                .set_flex_basis(Length::Number(0.0))
                .set_min_width(Length::Number(0.0))
                .set_height(Length::Percent(100.0))
                .set_padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_MD))
                .set_overflow(Overflow::Hidden);
            let _: &mut Style = inner_st.set_text(input_style.get_text());
            let _: &mut PaintStyle = inner_st
                .get_mut_paint()
                .set_background(Some(COLOR_TRANSPARENT))
                .set_focus_ring(None);
            let inner_id: NodeId = view! {
                input {
                    style: inner_st
                    value: init_val.clone()
                    placeholder: resolved_placeholder
                    caret: init_caret
                    password: false
                    multiline: false
                    disabled: disabled
                    focusable: !disabled
                    role: A11yRole::TextInput
                    a11y_label: a11y_lbl
                    a11y_value: init_val
                    a11y_disabled: disabled
                    on_change: on_input_change
                }
            };
            let frame_id: NodeId = mount_wrapped_input_frame(
                &ctx,
                inner_id,
                trailing_nodes.as_slice(),
                input_style,
                init_geometry,
                false,
            );
            (inner_id, frame_id)
        } else {
            let raw_id: NodeId = view! {
                input {
                    style: input_style
                    value: init_val.clone()
                    placeholder: resolved_placeholder
                    caret: init_caret
                    password: false
                    multiline: false
                    disabled: disabled
                    focusable: !disabled
                    role: A11yRole::TextInput
                    a11y_label: a11y_lbl
                    a11y_value: init_val
                    a11y_disabled: disabled
                    on_change: on_input_change
                }
            };
            (raw_id, raw_id)
        };
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open_sig, Z_INDEX_FLOATING, false);
        let root: NodeId = view! {
            column {
                style: root_style
                { trigger_node }
                portal {
                    node_ref: popover_node
                    style: popover_style
                    role: A11yRole::List
                    a11y_label: AUTOCOMPLETE_OVERLAY_NAME.to_string()
                    bind_children: build_suggestions
                }
                { backdrop }
            }
        };
        attach_input_context_menu(input_node, base_tokens);
        let sugg_key: Rc<[String]> = Rc::clone(&suggestions_rc);
        let cb_key: Option<EuvInputStrCallback> = on_select_cb;
        let on_key_nav = move |ui_event: &Event| {
            if disabled {
                return;
            }
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            let query: String = value_sig.get_untracked();
            let matches: Vec<(usize, Option<(usize, usize)>)> =
                Self::filter_suggestions(&sugg_key, &query, max_results, open_on_empty);
            match code {
                KeyCode::Escape | KeyCode::Back => {
                    let _: bool = open_sig.set_if_changed(false);
                }
                KeyCode::ArrowDown => {
                    if !matches.is_empty() {
                        let _: bool = open_sig.set_if_changed(true);
                        let next_pos: usize = (active_pos_sig.get_untracked() + 1) % matches.len();
                        let _: bool = active_pos_sig.set_if_changed(next_pos);
                    }
                }
                KeyCode::ArrowUp => {
                    if !matches.is_empty() {
                        let _: bool = open_sig.set_if_changed(true);
                        let cur: usize = active_pos_sig.get_untracked();
                        let next_pos: usize = (cur + matches.len() - 1) % matches.len();
                        let _: bool = active_pos_sig.set_if_changed(next_pos);
                    }
                }
                KeyCode::Enter if !matches.is_empty() => {
                    let pos: usize = active_pos_sig
                        .get_untracked()
                        .min(matches.len().saturating_sub(1));
                    let chosen: String = sugg_key[matches[pos].0].clone();
                    let _: bool = value_sig.set_if_changed(chosen.clone());
                    let _: bool = open_sig.set_if_changed(false);
                    if let Some(cb) = cb_key.as_ref()
                        && let Ok(mut func) = cb.try_borrow_mut()
                    {
                        func(&chosen);
                    }
                }
                _ => {}
            }
        };
        if !disabled {
            ctx.on_key(input_node, on_key_nav.clone());
            ctx.on_key(popover_node, on_key_nav);
        }
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_sync: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open_sig, AUTOCOMPLETE_OVERLAY_NAME, Z_INDEX_FLOATING);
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
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: None,
                },
                false,
            );
            let trailing_for_theme: Vec<NodeId> = trailing_nodes;
            Effect::new(move || {
                let next_val: String = value_sig.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_sync.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(inp) = tree.get_node_mut(input_node) {
                            let mut text_changed: bool = false;
                            if let NodeKind::Input(inp_state) = inp.get_mut_kind()
                                && inp_state.get_value() != &next_val
                            {
                                let _: &mut InputNodeState = inp_state.set_value(next_val.clone());
                                text_changed = true;
                            }
                            let st: &mut Style = inp.get_mut_style();
                            let _: &mut TextStyle = st.get_mut_text().set_color(c_surf.get_fg());
                            EuvPartStyles::reapply_text_overrides(st.get_mut_text(), input_ov);
                            if !has_trailing {
                                let _: &mut PaintStyle = st
                                    .get_mut_paint()
                                    .set_background(Some(c_surf.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        c_surf.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(
                                    st.get_mut_paint(),
                                    input_ov,
                                );
                            }
                            if let Some(a11y) = inp.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_value(next_val);
                            }
                            let dirty_mask: u16 = if text_changed {
                                (DIRTY_LAYOUT | DIRTY_TEXT) | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(input_node, dirty_mask);
                        }
                        if has_trailing && let Some(frame) = tree.get_node_mut(trigger_node) {
                            let _: &mut PaintStyle = frame
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(c_surf.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    c_surf.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                frame.get_mut_style().get_mut_paint(),
                                input_ov,
                            );
                            tree.mark_dirty(trigger_node, DIRTY_PAINT);
                            update_trailing_action_radii(
                                tree,
                                trailing_for_theme.as_slice(),
                                live_g.get_radius_md(),
                            );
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
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[trigger_node, input_node, popover_node]);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Callback builders and contrast-safe color helpers for `EuvSearchBar`.
impl EuvSearchBar {
    /// Attaches a callback invoked with the query string when pressing Enter.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Closure receiving `&str`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated search bar descriptor.
    #[must_use]
    pub fn on_submit<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str) + 'static,
    {
        let _: &mut Self = self.set_on_submit(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Attaches a callback invoked when clearing via the clear button or Escape key.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Event closure receiving `&Event`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated search bar descriptor.
    #[must_use]
    pub fn on_clear<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let _: &mut Self = self.set_on_clear(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Attaches an inline trailing action node inside the search bar row.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed on the right side of the search bar.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated search bar descriptor.
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        let _: &mut Self = self.set_trailing(Some(node));
        self
    }

    /// Appends one inline trailing action node to the search bar's right-side action slot.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed on the right side of the search bar.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated search bar descriptor.
    #[must_use]
    pub fn trailing_action(mut self, node: NodeId) -> Self {
        self.get_mut_trailing_actions().push(node);
        self
    }

    /// Replaces the search bar's right-side inline action slot with an ordered list of mounted action nodes.
    ///
    /// # Arguments
    ///
    /// - `Vec<NodeId>` - Ordered trailing action nodes rendered on the same row inside the search bar.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated search bar descriptor.
    #[must_use]
    pub fn trailing_actions(mut self, nodes: Vec<NodeId>) -> Self {
        let _: &mut Self = self.set_trailing_actions(nodes);
        self
    }

    /// Resolves contrast-safe, hover-invariant colors for the search clear button.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the pointer hovers the clear button.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn clear_button_colors(palette: ThemePalette, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::GhostSurface, false, hovered, false)
    }
}

/// Component rendering implementation for [`EuvSearchBar`].
impl EuvSearchBar {
    /// Renders `EuvSearchBar` into the ambient framework-managed `Context`.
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
        let value_sig: Signal<String> = self.get_value();
        let static_loading: bool = self.get_loading();
        let disabled: bool = self.get_disabled();
        let trailing_opt: Option<NodeId> = self.get_trailing();
        let trailing_nodes: Vec<NodeId> =
            collect_trailing_action_nodes(trailing_opt, self.get_trailing_actions().as_slice());
        let has_trailing: bool = !trailing_nodes.is_empty();
        let Self {
            placeholder,
            loading_signal,
            shortcut,
            on_submit,
            on_clear,
            style,
            parts,
            ..
        } = self;
        let root_ov: Option<Style> = parts.root_override(*style);
        let icon_ov: Option<Style> = parts.get(EuvUiPart::Icon);
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let clear_ov: Option<Style> = parts.get(EuvUiPart::CloseButton);
        let loading_sig_opt: Option<Signal<bool>> = *loading_signal;
        let resolved_placeholder: String = if placeholder.trim().is_empty() {
            SEARCH_BAR_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let shortcut_owned: String = shortcut.clone();
        let on_submit_cb: Option<EuvInputStrCallback> = on_submit.clone();
        let on_clear_cb: Option<EventHandler> = on_clear.clone();
        let init_val: String = value_sig.get_untracked();
        let init_caret: usize = init_val.len();
        let init_loading: bool = loading_sig_opt
            .map(|sig: Signal<bool>| sig.get_untracked())
            .unwrap_or(static_loading);
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let muted_fg: Color = init_palette
            .readable_foreground_with(init_palette.get_muted_foreground(), card_surface.get_bg());
        let clear_idle: SurfaceColors = Self::clear_button_colors(init_palette, false);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(init_geometry.get_control_md()))
            Space::Padding(Edges::new(
                0.0,
                if has_trailing { 0.0 } else { SPACE_MD },
                0.0,
                SPACE_MD,
            ))
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            if disabled { Paint::Opacity(Opacity::Number(INPUT_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let mut root_style: Style = root_base_style.with_overrides(root_ov);
        let _: &mut LayoutStyle = root_style.get_mut_layout().set_flex_wrap(FlexWrap::NoWrap);
        let search_icon_style: Style = style! {
            Text::Color(muted_fg)
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(icon_ov);
        let input_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(COLOR_TRANSPARENT)
            Text::Size(Length::Number(13.0))
            Text::Color(card_surface.get_fg())
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(input_ov);
        let spinner_wrap_style: Style = style! {
            Layout::Display(if init_loading { Display::Flex } else { Display::None })
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::Shrink(FlexFactor::None)
        };
        let clear_btn_style: Style = style! {
            Layout::Display(if init_val.is_empty() { Display::None } else { Display::Flex })
            Width::Size(Length::Number(22.0))
            Height::Size(Length::Number(22.0))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Flex::Shrink(FlexFactor::None)
            Paint::Background(clear_idle.get_bg())
            Paint::Radius(Length::Number(RADIUS_PILL))
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(clear_ov);
        let clear_txt_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(clear_idle.get_fg())
        }
        .with_overrides(clear_ov);
        let on_input_change = move |ui_event: &Event| {
            if disabled {
                return;
            }
            if let EventKind::Change(next_text) = ui_event.get_kind() {
                let _: bool = value_sig.set_if_changed(next_text.clone());
            }
        };
        let on_clear_click_cb: Option<EventHandler> = on_clear_cb.clone();
        let on_clear_click = move |ui_event: &Event| {
            if disabled {
                return;
            }
            let _: bool = value_sig.set_if_changed(String::new());
            if let Some(cb) = on_clear_click_cb.as_ref()
                && let Ok(mut func) = cb.try_borrow_mut()
            {
                func(ui_event);
            }
        };
        let a11y_lbl: String = if resolved_placeholder.trim().is_empty() {
            SEARCH_BAR_A11Y_LABEL.to_string()
        } else {
            resolved_placeholder.clone()
        };
        let mut input_node: NodeId = NodeId::default();
        let mut spinner_wrap_node: NodeId = NodeId::default();
        let mut clear_node: NodeId = NodeId::default();
        let mut clear_txt_node: NodeId = NodeId::default();
        let root: NodeId = view! {
            row {
                style: root_style
                EuvIcon {
                    symbol: String::new()
                    size: 15.0
                    icon: Some(EuvIconName::Search)
                    style: Some(search_icon_style)
                }
                input {
                    node_ref: input_node
                    style: input_style
                    value: init_val.clone()
                    placeholder: resolved_placeholder
                    caret: init_caret
                    password: false
                    multiline: false
                    disabled: disabled
                    focusable: !disabled
                    role: A11yRole::TextInput
                    a11y_label: a11y_lbl
                    a11y_value: init_val
                    a11y_disabled: disabled
                    on_change: on_input_change
                }
                row {
                    node_ref: spinner_wrap_node
                    style: spinner_wrap_style
                    EuvSpinner {
                        size: 14.0
                        tokens: init_tok
                    }
                }
                row {
                    node_ref: clear_node
                    style: clear_btn_style
                    role: A11yRole::Button
                    a11y_label: SEARCH_BAR_CLEAR_A11Y.to_string()
                    on_click: on_clear_click
                    text {
                        node_ref: clear_txt_node
                        style: clear_txt_style
                        { INPUT_GLYPH_CLEAR }
                    }
                }
                if !shortcut_owned.is_empty() {
                    EuvKbd {
                        key: shortcut_owned
                        tokens: init_tok
                    }
                }
            }
        };
        if has_trailing {
            let eff_h: f32 = match root_style.get_layout().get_height() {
                Length::Number(h) if h.is_finite() && h > 0.0 => h,
                _ => init_geometry.get_control_md(),
            };
            let slot_node: NodeId = mount_input_trailing_slot(
                &ctx,
                trailing_nodes.as_slice(),
                trailing_slot_button_height(eff_h),
                init_geometry.get_radius_md().max(0.0),
                AlignItems::Center,
                Edges::new(0.0, CONTROL_INSET, 0.0, 0.0),
            );
            ctx.append(root, slot_node);
        }
        attach_input_context_menu(input_node, base_tokens);
        if disabled {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(clear) = tree.get_node_mut(clear_node) {
                        let _: &mut EventHandlers = clear.get_mut_handlers().set_on_click(None);
                        let _: &mut InteractionState =
                            clear.get_mut_interaction().set_focusable(false);
                        let _: &mut PaintStyle = clear
                            .get_mut_style()
                            .get_mut_paint()
                            .set_cursor(CursorIcon::NotAllowed);
                        if let Some(props) = clear.get_mut_a11y().as_mut() {
                            let _: &mut A11yProps = props.set_disabled(true);
                        }
                    }
                },
                (),
            );
        }
        let on_key = move |ui_event: &Event| {
            if disabled {
                return;
            }
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            match code {
                KeyCode::Enter => {
                    let current: String = value_sig.get_untracked();
                    if let Some(cb) = on_submit_cb.as_ref()
                        && let Ok(mut func) = cb.try_borrow_mut()
                    {
                        func(&current);
                    }
                }
                KeyCode::Escape => {
                    let _: bool = value_sig.set_if_changed(String::new());
                    if let Some(cb) = on_clear_cb.as_ref()
                        && let Ok(mut func) = cb.try_borrow_mut()
                    {
                        func(ui_event);
                    }
                }
                _ => {}
            }
        };
        if !disabled {
            ctx.on_key(input_node, on_key);
        }
        let handle_sync: SceneHandle = ctx.get_scene().clone();
        let trailing_for_theme: Vec<NodeId> = trailing_nodes;
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_val: String = value_sig.get();
                let is_loading: bool = loading_sig_opt
                    .map(|sig: Signal<bool>| sig.get())
                    .unwrap_or(static_loading);
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                let cl_idle: SurfaceColors = Self::clear_button_colors(live_p, false);
                let cl_hov: SurfaceColors = Self::clear_button_colors(live_p, true);
                let show_clear: bool = !next_val.is_empty();
                handle_sync.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(rn) = tree.get_node_mut(root) {
                            let _: &mut PaintStyle = rn
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(c_surf.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    c_surf.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                rn.get_mut_style().get_mut_paint(),
                                root_ov,
                            );
                            tree.mark_dirty(root, DIRTY_PAINT);
                        }
                        if let Some(inp) = tree.get_node_mut(input_node) {
                            let mut text_changed: bool = false;
                            if let NodeKind::Input(inp_state) = inp.get_mut_kind()
                                && inp_state.get_value() != &next_val
                            {
                                let _: &mut InputNodeState = inp_state.set_value(next_val.clone());
                                text_changed = true;
                            }
                            let _: &mut TextStyle = inp
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(c_surf.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                inp.get_mut_style().get_mut_text(),
                                input_ov,
                            );
                            if let Some(a11y) = inp.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_value(next_val);
                            }
                            let dirty_mask: u16 = if text_changed {
                                (DIRTY_LAYOUT | DIRTY_TEXT) | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(input_node, dirty_mask);
                        }
                        if let Some(sp) = tree.get_node_mut(spinner_wrap_node) {
                            let _: &mut LayoutStyle = sp
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(if is_loading {
                                    Display::Flex
                                } else {
                                    Display::None
                                });
                            tree.mark_dirty(spinner_wrap_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(cl) = tree.get_node_mut(clear_node) {
                            let _: &mut LayoutStyle = cl
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(if show_clear {
                                    Display::Flex
                                } else {
                                    Display::None
                                });
                            let _: &mut PaintStyle = cl
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(cl_idle.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(
                                cl.get_mut_style().get_mut_paint(),
                                clear_ov,
                            );
                            let mut h_paint: PaintStyle = cl.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(cl_hov.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, clear_ov);
                            let _: &mut SceneNode = cl.set_hover_style(Some(h_paint));
                            tree.mark_dirty(clear_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(cl_t) = tree.get_node_mut(clear_txt_node) {
                            let _: &mut TextStyle = cl_t
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(cl_idle.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                cl_t.get_mut_style().get_mut_text(),
                                clear_ov,
                            );
                            tree.mark_dirty(clear_txt_node, DIRTY_PAINT);
                        }
                        if !trailing_for_theme.is_empty() {
                            update_trailing_action_radii(
                                tree,
                                trailing_for_theme.as_slice(),
                                live_g.get_radius_md(),
                            );
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root, input_node, clear_node, clear_txt_node]);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent builders and monogram helpers for `EuvMentionCandidate`.
impl EuvMentionCandidate {
    /// Sets the secondary role or team caption fluently.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Role label.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated mention candidate.
    #[must_use]
    pub fn role<TextValue>(mut self, role: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_role(role.into());
        self
    }

    /// Sets explicit 1-2 character avatar initials fluently.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Avatar monogram text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated mention candidate.
    #[must_use]
    pub fn avatar<TextValue>(mut self, avatar: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_avatar(avatar.into());
        self
    }

    /// Returns 1-2 uppercase initials derived from `avatar`, `label`, or `handle`.
    ///
    /// # Returns
    ///
    /// - `String` - Avatar initials.
    #[must_use]
    pub fn display_initials(&self) -> String {
        compute_mention_initials(self.get_avatar(), self.get_label(), self.get_handle())
    }
}

/// Mention trigger parsing, candidate filtering, seamless insertion, and contrast-safe colors for `EuvMentionInput`.
impl EuvMentionInput {
    /// Attaches a callback invoked with the inserted candidate `handle`.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Closure receiving `&str`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated mention input descriptor.
    #[must_use]
    pub fn on_mention<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str) + 'static,
    {
        let _: &mut Self = self.set_on_mention(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Attaches an inline trailing action node inside the mention input row.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed to the right of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated mention input descriptor.
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        let _: &mut Self = self.set_trailing(Some(node));
        self
    }

    /// Appends one inline trailing action node to the mention input's right-side action slot.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed to the right of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated mention input descriptor.
    #[must_use]
    pub fn trailing_action(mut self, node: NodeId) -> Self {
        self.get_mut_trailing_actions().push(node);
        self
    }

    /// Replaces the mention input's right-side inline action slot with an ordered list of mounted action nodes.
    ///
    /// # Arguments
    ///
    /// - `Vec<NodeId>` - Ordered trailing action nodes rendered on the same row as the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated mention input descriptor.
    #[must_use]
    pub fn trailing_actions(mut self, nodes: Vec<NodeId>) -> Self {
        let _: &mut Self = self.set_trailing_actions(nodes);
        self
    }

    /// Detects an active trailing `@query` mention token in `text` preceded by start-of-string or whitespace.
    ///
    /// # Arguments
    ///
    /// - `&str` - Current composer text.
    /// - `char` - Trigger character (typically `'@'`).
    ///
    /// # Returns
    ///
    /// - `Option<(usize, String)>` - `(trigger_byte_offset, filter_query)` when active, else `None`.
    #[must_use]
    pub fn detect_active_mention(text: &str, trigger: char) -> Option<(usize, String)> {
        let mut last_trigger: Option<usize> = None;
        for (byte_idx, ch) in text.char_indices() {
            if ch == trigger {
                let preceded_by_boundary: bool = if byte_idx == 0 {
                    true
                } else {
                    text[..byte_idx]
                        .chars()
                        .next_back()
                        .is_some_and(|prev: char| prev.is_whitespace())
                };
                if preceded_by_boundary {
                    last_trigger = Some(byte_idx);
                }
            }
        }
        let trigger_pos: usize = last_trigger?;
        let after_start: usize = trigger_pos + trigger.len_utf8();
        if after_start > text.len() {
            return None;
        }
        let tail: &str = &text[after_start..];
        if tail.chars().any(|ch: char| ch.is_whitespace()) {
            return None;
        }
        Some((trigger_pos, tail.to_string()))
    }

    /// Replaces the active `@query` token at its trigger offset with `@{handle} `, or appends `@{handle} ` if none is active.
    ///
    /// # Arguments
    ///
    /// - `&str` - Current composer text.
    /// - `char` - Trigger character.
    /// - `&str` - Candidate handle to insert.
    ///
    /// # Returns
    ///
    /// - `String` - Updated composer text with `@handle ` inserted cleanly.
    #[must_use]
    pub fn insert_mention(text: &str, trigger: char, handle: &str) -> String {
        if let Some((trigger_pos, _)) = Self::detect_active_mention(text, trigger) {
            let prefix: &str = &text[..trigger_pos];
            return format!("{prefix}{trigger}{handle} ");
        }
        if text.is_empty() || text.ends_with(char::is_whitespace) {
            format!("{text}{trigger}{handle} ")
        } else {
            format!("{text} {trigger}{handle} ")
        }
    }

    /// Filters mention candidates matching `query` across `handle`, `label`, or `role`.
    ///
    /// # Arguments
    ///
    /// - `&'a [EuvMentionCandidate]` - Candidate directory slice.
    /// - `&str` - Current filter token following the trigger character.
    ///
    /// # Returns
    ///
    /// - `Vec<(usize, &'a EuvMentionCandidate)>` - Matching candidate indices and references.
    #[must_use]
    pub fn filter_candidates<'a>(
        candidates: &'a [EuvMentionCandidate],
        query: &str,
    ) -> Vec<(usize, &'a EuvMentionCandidate)> {
        candidates
            .iter()
            .enumerate()
            .filter(|(_, cand): &(usize, &EuvMentionCandidate)| {
                input_matches_query(cand.get_handle(), query)
                    || input_matches_query(cand.get_label(), query)
                    || input_matches_query(cand.get_role(), query)
            })
            .collect::<Vec<(usize, &'a EuvMentionCandidate)>>()
    }

    /// Resolves contrast-safe, hover-invariant colors for one mention candidate row.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this candidate is keyboard-highlighted / active.
    /// - `bool` - Whether the pointer hovers this candidate.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn candidate_colors(palette: ThemePalette, active: bool, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OptionItem, active, hovered, false)
    }
}

/// Component rendering implementation for [`EuvMentionInput`].
impl EuvMentionInput {
    /// Renders `EuvMentionInput` into the ambient framework-managed `Context`.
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
        let value_sig: Signal<String> = self.get_value();
        let raw_trigger: char = self.get_trigger();
        let trigger: char = if raw_trigger == '\0' {
            MENTION_DEFAULT_TRIGGER
        } else {
            raw_trigger
        };
        let multiline: bool = self.get_multiline();
        let disabled: bool = self.get_disabled();
        let trailing_opt: Option<NodeId> = self.get_trailing();
        let trailing_nodes: Vec<NodeId> =
            collect_trailing_action_nodes(trailing_opt, self.get_trailing_actions().as_slice());
        let has_trailing: bool = !trailing_nodes.is_empty();
        let Self {
            candidates,
            placeholder,
            on_mention,
            style,
            parts,
            ..
        } = self;
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let popover_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Menu),
            parts.get(EuvUiPart::Popover),
        );
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let subtitle_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let candidates_rc: Rc<[EuvMentionCandidate]> = Rc::from(candidates.as_slice());
        let resolved_placeholder: String = if placeholder.trim().is_empty() {
            MENTION_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let on_mention_cb: Option<EuvInputStrCallback> = on_mention.clone();
        let init_val: String = value_sig.get_untracked();
        let init_caret: usize = init_val.len();
        let init_active: bool =
            !disabled && Self::detect_active_mention(&init_val, trigger).is_some();
        let popup_open_sig: Signal<bool> = Signal::new(init_active);
        let active_pos_sig: Signal<usize> = Signal::new(0);
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
            if disabled { Paint::Opacity(Opacity::Number(INPUT_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let input_height: f32 = if multiline {
            MENTION_MULTILINE_HEIGHT
        } else {
            init_geometry.get_control_md()
        };
        let input_pad: Edges = if multiline {
            Edges::all(SPACE_SM)
        } else {
            Edges::symmetric(0.0, SPACE_MD)
        };
        let input_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(input_height))
            Space::Padding(input_pad)
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(13.0))
            Text::Color(card_surface.get_fg())
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_md()))
        }
        .with_overrides(input_ov);
        let popover_style: Style = style! {
            Layout::Display(if init_active { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_active { PointerEvents::Auto } else { PointerEvents::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(input_height + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(popover_ov);
        let on_input_change = move |ui_event: &Event| {
            if disabled {
                return;
            }
            if let EventKind::Change(next_text) = ui_event.get_kind() {
                let _: bool = value_sig.set_if_changed(next_text.clone());
                let detected: bool = Self::detect_active_mention(next_text, trigger).is_some();
                let _: bool = popup_open_sig.set_if_changed(detected);
                let _: bool = active_pos_sig.set_if_changed(0);
            }
        };
        let cands_for_list: Rc<[EuvMentionCandidate]> = Rc::clone(&candidates_rc);
        let cb_for_list: Option<EuvInputStrCallback> = on_mention_cb.clone();
        let build_candidates = move || -> Vec<NodeId> {
            if disabled {
                return Vec::new();
            }
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
            let cur_text: String = value_sig.get();
            let active_pos: usize = active_pos_sig.get();
            let query: String = Self::detect_active_mention(&cur_text, trigger)
                .map(|(_, q): (usize, String)| q)
                .unwrap_or_default();
            let filtered: Vec<(usize, &EuvMentionCandidate)> =
                Self::filter_candidates(&cands_for_list, &query);
            if filtered.is_empty() {
                let empty_fg: Color = live_p
                    .readable_foreground_with(live_p.get_muted_foreground(), live_p.get_card());
                let empty_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Text::Size(Length::Number(12.0))
                    Text::Color(empty_fg)
                }
                .with_overrides(empty_ov);
                return vec![view! {
                    text {
                        style: empty_style
                        { MENTION_EMPTY_CANDIDATES }
                    }
                }];
            }
            let clamped_active: usize = active_pos.min(filtered.len().saturating_sub(1));
            let mut rows: Vec<NodeId> = Vec::with_capacity(filtered.len());
            for (pos, (_, cand)) in filtered.into_iter().enumerate() {
                let is_active: bool = pos == clamped_active;
                let rc: SurfaceColors = Self::candidate_colors(live_p, is_active, false);
                let rh: SurfaceColors = Self::candidate_colors(live_p, is_active, true);
                let cur_item_ov: Option<Style> = if is_active {
                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                } else {
                    item_ov
                };
                let cur_hover_ov: Option<Style> =
                    EuvPartStyles::combine_optional(cur_item_ov, hover_ov);
                let eff_bg: Color = blend_over(rc.get_bg(), live_p.get_card());
                let meta_fg: Color = if is_active {
                    rc.get_fg()
                } else {
                    live_p.readable_foreground_with(live_p.get_muted_foreground(), eff_bg)
                };
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Min(Length::Number(live_g.get_control_sm()))
                    Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(rc.get_bg())
                    Paint::Radius(Length::Number(item_radius))
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(cur_item_ov);
                let txt_col_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(2.0))
                };
                let lbl_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Medium })
                    Text::Color(rc.get_fg())
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(label_ov);
                let meta_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Color(meta_fg)
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(subtitle_ov);
                let handle_owned: String = cand.get_handle().clone();
                let label_owned: String = cand.get_label().clone();
                let initials: String = cand.display_initials();
                let meta_text: String = if cand.get_role().trim().is_empty() {
                    format!("{trigger}{handle_owned}")
                } else {
                    format!("{trigger}{handle_owned} · {}", cand.get_role())
                };
                let cb_click: Option<EuvInputStrCallback> = cb_for_list.clone();
                let on_pick = move |_: &Event| {
                    if disabled {
                        return;
                    }
                    let current: String = value_sig.get_untracked();
                    let next_text: String = Self::insert_mention(&current, trigger, &handle_owned);
                    let _: bool = value_sig.set_if_changed(next_text);
                    let _: bool = popup_open_sig.set_if_changed(false);
                    if let Some(cb) = cb_click.as_ref()
                        && let Ok(mut func) = cb.try_borrow_mut()
                    {
                        func(&handle_owned);
                    }
                };
                let row_node: NodeId = view! {
                    row {
                        style: row_style
                        role: A11yRole::ListItem
                        a11y_label: label_owned.clone()
                        on_click: on_pick
                        EuvAvatar {
                            initials: initials
                            size: 24.0
                            tokens: live_tok
                        }
                        column {
                            style: txt_col_style
                            text {
                                style: lbl_style
                                { label_owned }
                            }
                            text {
                                style: meta_style
                                { meta_text }
                            }
                        }
                    }
                };
                Context::current().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some(rn) = tree.get_node_mut(row_node) {
                            let mut h_paint: PaintStyle = rn.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(rh.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, cur_hover_ov);
                            let _: &mut SceneNode = rn.set_hover_style(Some(h_paint));
                        }
                    },
                    (),
                );
                rows.push(row_node);
            }
            rows
        };
        let a11y_lbl: String = if resolved_placeholder.trim().is_empty() {
            MENTION_A11Y_LABEL.to_string()
        } else {
            resolved_placeholder.clone()
        };
        let mut popover_node: NodeId = NodeId::default();
        let (input_node, trigger_node): (NodeId, NodeId) = if has_trailing {
            let mut inner_st: Style = Style::default();
            let inner_pad: Edges = if multiline {
                Edges::new(SPACE_SM, SPACE_SM, SPACE_SM, SPACE_SM)
            } else {
                Edges::new(0.0, SPACE_SM, 0.0, SPACE_MD)
            };
            let _: &mut LayoutStyle = inner_st
                .get_mut_layout()
                .set_flex_grow(1.0)
                .set_flex_shrink(1.0)
                .set_flex_basis(Length::Number(0.0))
                .set_min_width(Length::Number(0.0))
                .set_height(Length::Percent(100.0))
                .set_padding(inner_pad)
                .set_overflow(if multiline {
                    Overflow::Scroll
                } else {
                    Overflow::Hidden
                });
            let _: &mut Style = inner_st.set_text(input_style.get_text());
            let _: &mut PaintStyle = inner_st
                .get_mut_paint()
                .set_background(Some(COLOR_TRANSPARENT))
                .set_focus_ring(None);
            let inner_id: NodeId = view! {
                input {
                    style: inner_st
                    value: init_val.clone()
                    placeholder: resolved_placeholder
                    caret: init_caret
                    password: false
                    multiline: multiline
                    disabled: disabled
                    focusable: !disabled
                    role: A11yRole::TextInput
                    a11y_label: a11y_lbl
                    a11y_value: init_val
                    a11y_disabled: disabled
                    on_change: on_input_change
                }
            };
            let frame_id: NodeId = mount_wrapped_input_frame(
                &ctx,
                inner_id,
                trailing_nodes.as_slice(),
                input_style,
                init_geometry,
                multiline,
            );
            (inner_id, frame_id)
        } else {
            let raw_id: NodeId = view! {
                input {
                    style: input_style
                    value: init_val.clone()
                    placeholder: resolved_placeholder
                    caret: init_caret
                    password: false
                    multiline: multiline
                    disabled: disabled
                    focusable: !disabled
                    role: A11yRole::TextInput
                    a11y_label: a11y_lbl
                    a11y_value: init_val
                    a11y_disabled: disabled
                    on_change: on_input_change
                }
            };
            (raw_id, raw_id)
        };
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, popup_open_sig, Z_INDEX_FLOATING, init_active);
        let root: NodeId = view! {
            column {
                style: root_style
                { trigger_node }
                portal {
                    node_ref: popover_node
                    style: popover_style
                    role: A11yRole::List
                    a11y_label: MENTION_OVERLAY_NAME.to_string()
                    bind_children: build_candidates
                }
                { backdrop }
            }
        };
        attach_input_context_menu(input_node, base_tokens);
        let cands_key: Rc<[EuvMentionCandidate]> = Rc::clone(&candidates_rc);
        let cb_key: Option<EuvInputStrCallback> = on_mention_cb;
        let on_key_nav = move |ui_event: &Event| {
            if disabled || !popup_open_sig.get_untracked() {
                return;
            }
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            let current: String = value_sig.get_untracked();
            let query: String = Self::detect_active_mention(&current, trigger)
                .map(|(_, q): (usize, String)| q)
                .unwrap_or_default();
            let filtered: Vec<(usize, &EuvMentionCandidate)> =
                Self::filter_candidates(&cands_key, &query);
            match code {
                KeyCode::Escape | KeyCode::Back => {
                    let _: bool = popup_open_sig.set_if_changed(false);
                }
                KeyCode::ArrowDown => {
                    if !filtered.is_empty() {
                        let next_pos: usize = (active_pos_sig.get_untracked() + 1) % filtered.len();
                        let _: bool = active_pos_sig.set_if_changed(next_pos);
                    }
                }
                KeyCode::ArrowUp => {
                    if !filtered.is_empty() {
                        let cur: usize = active_pos_sig.get_untracked();
                        let next_pos: usize = (cur + filtered.len() - 1) % filtered.len();
                        let _: bool = active_pos_sig.set_if_changed(next_pos);
                    }
                }
                KeyCode::Enter if !filtered.is_empty() => {
                    let pos: usize = active_pos_sig
                        .get_untracked()
                        .min(filtered.len().saturating_sub(1));
                    let handle_str: String = filtered[pos].1.get_handle().clone();
                    let next_text: String = Self::insert_mention(&current, trigger, &handle_str);
                    let _: bool = value_sig.set_if_changed(next_text);
                    let _: bool = popup_open_sig.set_if_changed(false);
                    if let Some(cb) = cb_key.as_ref()
                        && let Ok(mut func) = cb.try_borrow_mut()
                    {
                        func(&handle_str);
                    }
                }
                _ => {}
            }
        };
        if !disabled {
            ctx.on_key(input_node, on_key_nav.clone());
            ctx.on_key(popover_node, on_key_nav);
        }
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_sync: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = EuvOverlayStack::bind_signal(
                popup_open_sig,
                MENTION_OVERLAY_NAME,
                Z_INDEX_FLOATING,
            );
            let _: Effect = bind_floating_portal_effect(
                ctx.clone(),
                handle_open,
                popup_open_sig,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_node,
                    popup: popover_node,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: None,
                },
                init_active,
            );
            let trailing_for_theme: Vec<NodeId> = trailing_nodes;
            Effect::new(move || {
                let next_val: String = value_sig.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_sync.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(inp) = tree.get_node_mut(input_node) {
                            let mut text_changed: bool = false;
                            if let NodeKind::Input(inp_state) = inp.get_mut_kind()
                                && inp_state.get_value() != &next_val
                            {
                                let _: &mut InputNodeState = inp_state.set_value(next_val.clone());
                                text_changed = true;
                            }
                            let st: &mut Style = inp.get_mut_style();
                            let _: &mut TextStyle = st.get_mut_text().set_color(c_surf.get_fg());
                            EuvPartStyles::reapply_text_overrides(st.get_mut_text(), input_ov);
                            if !has_trailing {
                                let _: &mut PaintStyle = st
                                    .get_mut_paint()
                                    .set_background(Some(c_surf.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        c_surf.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(
                                    st.get_mut_paint(),
                                    input_ov,
                                );
                            }
                            if let Some(a11y) = inp.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_value(next_val);
                            }
                            let dirty_mask: u16 = if text_changed {
                                (DIRTY_LAYOUT | DIRTY_TEXT) | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(input_node, dirty_mask);
                        }
                        if has_trailing && let Some(frame) = tree.get_node_mut(trigger_node) {
                            let _: &mut PaintStyle = frame
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(c_surf.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    c_surf.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                frame.get_mut_style().get_mut_paint(),
                                input_ov,
                            );
                            tree.mark_dirty(trigger_node, DIRTY_PAINT);
                            update_trailing_action_radii(
                                tree,
                                trailing_for_theme.as_slice(),
                                live_g.get_radius_md(),
                            );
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
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[trigger_node, input_node, popover_node]);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
