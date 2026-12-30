use super::*;

/// Fluent builder helpers for `EuvJsonTree`.
impl EuvJsonTree {
    /// Sets a custom header title for the JSON inspector card.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source JSON tree.
    /// - `TextValue` - Title label convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated JSON tree.
    #[must_use]
    pub fn title<TextValue>(mut self, title: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_title(title.into());
        self
    }

    /// Sets the default expansion depth before nested containers start collapsed.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source JSON tree.
    /// - `usize` - Maximum initially expanded depth.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated JSON tree.
    #[must_use]
    pub fn default_expand_depth(mut self, depth: usize) -> Self {
        let _: &mut Self = self.set_default_expand_depth(depth);
        self
    }

    /// Toggles visibility of the inline search filter box.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source JSON tree.
    /// - `bool` - Whether the search input is visible.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated JSON tree.
    #[must_use]
    pub fn show_search(mut self, show: bool) -> Self {
        let _: &mut Self = self.set_show_search(show);
        self
    }

    /// Caps the maximum logical rows viewport height in pixels for vertical scrolling.
    ///
    /// # Arguments
    ///
    /// - `f32` - Maximum logical viewport height in pixels (clamped to `>= 48.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated JSON tree.
    #[must_use]
    pub fn max_height(mut self, height_px: f32) -> Self {
        let sanitized: Option<f32> = if height_px.is_finite() && height_px > 0.0 {
            Some(height_px.max(48.0))
        } else {
            None
        };
        let _: &mut Self = self.set_max_height(sanitized);
        self
    }

    /// Registers a callback invoked when the user copies a node JSONPath or value.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source JSON tree.
    /// - `CallbackFn` - Copy handler receiving copied string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated JSON tree.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let _: &mut Self = self.set_on_copy(Some(Rc::new(handler)));
        self
    }
}

/// Component rendering implementation for [`EuvJsonTree`].
impl EuvJsonTree {
    /// Renders `EuvJsonTree` aligned with VS Code `Eva Light Bold` / `Eva Dark Bold` Explorer styling, native centered disclosure chevrons, vertical indent guides, and click-to-copy JSONPath/value actions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - JSON tree descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted JSON tree root node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_pal: ThemePalette = init_tok.get_palette();
        let init_geom: ThemeGeometry = init_tok.get_geometry();
        let init_eva: CodeThemePalette = CodeThemePalette::resolve(init_tok.get_mode());
        let init_header_surface: SurfaceColors = resolve_toolbar_header_surface(init_pal);
        let init_action_surface: SurfaceColors =
            resolve_toolbar_action_surface(init_pal, false, false);
        let border_width: f32 = init_geom.get_border_width().max(1.0);
        let outer_rad: f32 = init_geom.get_radius_md().max(0.0);
        let inner_rad: f32 = concentric_radius(outer_rad, border_width);
        let default_depth: usize = self.get_default_expand_depth();
        let show_search: bool = self.get_show_search();
        let Self {
            source,
            title,
            max_height,
            style,
            parts,
            on_copy,
            ..
        } = self;
        let resolved_max_height: f32 = max_height
            .unwrap_or(JSON_VIRTUAL_DEFAULT_VIEWPORT_HEIGHT)
            .max(48.0);
        let root_ov: Option<Style> = parts.root_override(*style);
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let badge_ov: Option<Style> = parts.get(EuvUiPart::Badge);
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let divider_ov: Option<Style> = parts.get(EuvUiPart::Divider);
        let list_ov: Option<Style> =
            EuvPartStyles::combine_optional(parts.get(EuvUiPart::Body), parts.get(EuvUiPart::List));
        let row_ov: Option<Style> =
            EuvPartStyles::combine_optional(parts.get(EuvUiPart::Item), parts.get(EuvUiPart::Row));
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let header_title: String = if title.is_empty() {
            JSON_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let parsed_res: Rc<Result<JsonNodeValue, String>> =
            Rc::new(parse_json_value(source.as_str()));
        let search_sig: Signal<String> = Signal::new(String::new());
        let collapsed_sig: Signal<HashMap<String, bool>> = Signal::new(HashMap::new());
        let scroll_y_sig: Signal<f32> = Signal::new(0.0);
        let parsed_for_flat: Rc<Result<JsonNodeValue, String>> = Rc::clone(&parsed_res);
        let flat_rows_memo: Memo<Rc<[JsonFlatRow]>> = Memo::new(move || {
            let query: String = search_sig.get();
            let collapsed_map: HashMap<String, bool> = collapsed_sig.get();
            match parsed_for_flat.as_ref() {
                Err(_) => Rc::from(Vec::new()),
                Ok(root_val) => Rc::from(flatten_json_tree(
                    root_val,
                    &collapsed_map,
                    query.as_str(),
                    default_depth,
                )),
            }
        });
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(0.0))
            Space::Padding(Edges::all(0.0))
            Paint::Background(init_eva.get_background())
            Paint::Border(Border::new(border_width, init_pal.get_border()))
            Paint::Radius(Length::Number(outer_rad))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(root_ov);
        let mut header_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(init_header_surface.get_bg())
            Layout::Overflow(Overflow::Hidden)
        };
        let _: &mut PaintStyle = header_st
            .get_mut_paint()
            .set_radius(CornerRadius::new(inner_rad, inner_rad, 0.0, 0.0));
        header_st = header_st.with_overrides(header_ov);
        let title_row_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
        };
        let dots_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let dot_red_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_pal.get_destructive())
        };
        let dot_yellow_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_pal.get_warning())
        };
        let dot_green_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_pal.get_success())
        };
        let title_st: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignSelf(AlignSelf::Center)
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(init_header_surface.get_fg())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(title_ov);
        let lang_pill_st: Style =
            EuvFullscreenButton::toolbar_action_badge_style(init_tok).with_overrides(badge_ov);
        let lang_txt_st: Style = style! {
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(init_action_surface.get_fg())
            Text::Overflow(TextOverflow::Clip)
        }
        .with_overrides(badge_ov);
        let btn_group_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        }
        .with_overrides(toolbar_ov);
        let divider_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(init_pal.get_border())
        }
        .with_overrides(divider_ov);
        let search_strip_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Paint::Background(init_eva.get_header_bg())
        };
        let rows_host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Max(Length::Number(resolved_max_height))
            Flex::Direction(FlexDirection::Column)
            Flex::AlignItems(AlignItems::Start)
            Space::Gap(Length::Number(0.0))
            Space::Padding(Edges::symmetric(SPACE_XS, 0.0))
            Layout::Overflow(Overflow::Scroll)
        }
        .with_overrides(list_ov);
        let parsed_expand: Rc<Result<JsonNodeValue, String>> = Rc::clone(&parsed_res);
        let expand_all_btn: NodeId = EuvButton::new(JSON_BTN_EXPAND_ALL.to_string(), base_tokens)
            .outline()
            .small()
            .on_click(move |_: &Event| {
                if let Ok(root_val) = parsed_expand.as_ref() {
                    let mut all_paths: Vec<String> = Vec::new();
                    collect_expandable_json_paths(JSON_ROOT_PATH, root_val, &mut all_paths);
                    let mut map: HashMap<String, bool> = HashMap::with_capacity(all_paths.len());
                    for path in all_paths.into_iter() {
                        let _: Option<bool> = map.insert(path, false);
                    }
                    let _: bool = collapsed_sig.set(map);
                }
            })
            .mount();
        let parsed_collapse: Rc<Result<JsonNodeValue, String>> = Rc::clone(&parsed_res);
        let collapse_all_btn: NodeId =
            EuvButton::new(JSON_BTN_COLLAPSE_ALL.to_string(), base_tokens)
                .outline()
                .small()
                .on_click(move |_: &Event| {
                    if let Ok(root_val) = parsed_collapse.as_ref() {
                        let mut all_paths: Vec<String> = Vec::new();
                        collect_expandable_json_paths(JSON_ROOT_PATH, root_val, &mut all_paths);
                        let mut map: HashMap<String, bool> =
                            HashMap::with_capacity(all_paths.len());
                        for path in all_paths.into_iter() {
                            let _: Option<bool> = map.insert(path, true);
                        }
                        let _: bool = collapsed_sig.set(map);
                    }
                })
                .mount();
        let search_input: NodeId =
            EuvInput::new(search_sig, JSON_SEARCH_PLACEHOLDER.to_string(), base_tokens).mount();
        let mut root_node: NodeId = NodeId::default();
        let mut header_node: NodeId = NodeId::default();
        let mut title_node: NodeId = NodeId::default();
        let mut lang_pill_node: NodeId = NodeId::default();
        let mut lang_txt_node: NodeId = NodeId::default();
        let mut div_top_node: NodeId = NodeId::default();
        let mut search_strip_node: NodeId = NodeId::default();
        let mut div_search_node: NodeId = NodeId::default();
        let mut rows_host: NodeId = NodeId::default();
        let mounted: NodeId = view! {
            column {
                node_ref: root_node
                style: root_st
                role: A11yRole::Region
                a11y_label: JSON_A11Y_ROOT.to_string()
                row {
                    node_ref: header_node
                    style: header_st
                    row {
                        style: title_row_st
                        row {
                            style: dots_st
                            view {
                                style: dot_red_style
                            }
                            view {
                                style: dot_yellow_style
                            }
                            view {
                                style: dot_green_style
                            }
                        }
                        text {
                            node_ref: title_node
                            style: title_st
                            { header_title }
                        }
                    }
                    row {
                        style: btn_group_st
                        row {
                            node_ref: lang_pill_node
                            style: lang_pill_st
                            text {
                                node_ref: lang_txt_node
                                style: lang_txt_st
                                { JSON_LANG_BADGE.to_string() }
                            }
                        }
                        { expand_all_btn }
                        { collapse_all_btn }
                    }
                }
                view {
                    node_ref: div_top_node
                    style: divider_st
                }
                if show_search {
                    column {
                        node_ref: search_strip_node
                        style: search_strip_st
                        { search_input }
                    }
                    view {
                        node_ref: div_search_node
                        style: divider_st
                    }
                }
                scroll {
                    node_ref: rows_host
                    style: rows_host_st
                    role: A11yRole::Tree
                }
            }
        };
        let handle_scroll_read: SceneHandle = ctx.get_scene().clone();
        ctx.on_scroll(rows_host, move |ui_event: &Event| {
            if let EventKind::Scroll(delta) = ui_event.get_kind() {
                if delta.get_y().abs() <= 0.0001 {
                    return;
                }
                let total_rows: usize = flat_rows_memo.get().len();
                if total_rows <= JSON_VIRTUAL_THRESHOLD {
                    return;
                }
                let vh: f32 = handle_scroll_read.with_read(
                    |tree: &SceneTree| -> f32 {
                        tree.node_screen_bounds(rows_host)
                            .map(|r: Rect| r.get_height())
                            .unwrap_or(resolved_max_height)
                    },
                    resolved_max_height,
                );
                let eff_vh: f32 = if vh > JSON_ROW_HEIGHT {
                    vh
                } else {
                    resolved_max_height
                };
                let max_scroll: f32 = ((total_rows as f32) * JSON_ROW_HEIGHT - eff_vh).max(0.0);
                let next_scroll: f32 =
                    (scroll_y_sig.get_untracked() + delta.get_y()).clamp(0.0, max_scroll);
                let _: bool = scroll_y_sig.set_if_changed(next_scroll);
            }
        });
        let handle_rows: SceneHandle = ctx.get_scene().clone();
        let handle_vh: SceneHandle = ctx.get_scene().clone();
        let ctx_rows: Context = ctx.clone();
        let on_copy_opt: Option<MarkdownStrCallback> = on_copy.as_ref().map(Rc::clone);
        let window_memo: Memo<(usize, usize, f32, f32)> = Memo::new(move || {
            let total_rows: usize = flat_rows_memo.get().len();
            let cur_scroll: f32 = scroll_y_sig.get();
            let vh: f32 = handle_vh.with_read(
                |tree: &SceneTree| -> f32 {
                    tree.node_screen_bounds(rows_host)
                        .map(|r: Rect| r.get_height())
                        .unwrap_or(resolved_max_height)
                },
                resolved_max_height,
            );
            compute_json_virtual_window(total_rows, cur_scroll, vh)
        });
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let flat_rows: Rc<[JsonFlatRow]> = flat_rows_memo.get();
                let (win_start, win_end, top_spacer_h, bottom_spacer_h): (usize, usize, f32, f32) =
                    window_memo.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = tok.get_palette();
                let geometry: ThemeGeometry = tok.get_geometry();
                let eva: CodeThemePalette = CodeThemePalette::resolve(tok.get_mode());
                let live_header_surface: SurfaceColors = resolve_toolbar_header_surface(pal);
                let live_action_surface: SurfaceColors =
                    resolve_toolbar_action_surface(pal, false, false);
                let cur_border_width: f32 = geometry.get_border_width().max(1.0);
                let cur_outer_radius: f32 = geometry.get_radius_md().max(0.0);
                let cur_inner_radius: f32 = concentric_radius(cur_outer_radius, cur_border_width);
                handle_rows.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(root_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(eva.get_background()))
                                .set_border(Border::new(cur_border_width, pal.get_border()))
                                .set_radius(CornerRadius::all(cur_outer_radius));
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                root_ov,
                            );
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(header_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_header_surface.get_bg()))
                                .set_radius(CornerRadius::new(
                                    cur_inner_radius,
                                    cur_inner_radius,
                                    0.0,
                                    0.0,
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                header_ov,
                            );
                            tree.mark_dirty(header_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(title_node) {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(live_header_surface.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                node.get_mut_style().get_mut_text(),
                                title_ov,
                            );
                            tree.mark_dirty(title_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(lang_pill_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_action_surface.get_bg()))
                                .set_border(Border::new(
                                    geometry.get_border_width(),
                                    live_action_surface.get_border(),
                                ))
                                .set_radius(CornerRadius::all(geometry.get_radius_sm()));
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                badge_ov,
                            );
                            tree.mark_dirty(lang_pill_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(lang_txt_node) {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(live_action_surface.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                node.get_mut_style().get_mut_text(),
                                badge_ov,
                            );
                            tree.mark_dirty(lang_txt_node, DIRTY_PAINT);
                        }
                        for div_id in [div_top_node, div_search_node] {
                            if div_id != NodeId::default()
                                && let Some(node) = tree.get_node_mut(div_id)
                            {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(pal.get_border()));
                                EuvPartStyles::reapply_paint_overrides(
                                    node.get_mut_style().get_mut_paint(),
                                    divider_ov,
                                );
                                tree.mark_dirty(div_id, DIRTY_PAINT);
                            }
                        }
                        if search_strip_node != NodeId::default()
                            && let Some(node) = tree.get_node_mut(search_strip_node)
                        {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(eva.get_header_bg()));
                            tree.mark_dirty(search_strip_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
                let built: Vec<NodeId> =
                    Context::with(ctx_rows.clone(), || match parsed_res.as_ref() {
                        Err(err_msg) => vec![
                            EuvAlert::new(
                                JSON_DEFAULT_TITLE.to_string(),
                                err_msg.clone(),
                                EuvTone::Destructive,
                                tok,
                            )
                            .mount(),
                        ],
                        Ok(_) => {
                            if flat_rows.is_empty() {
                                let empty_st: Style = style! {
                                    Text::Size(Length::Number(12.5))
                                    Text::Color(eva.get_line_number())
                                    Space::Padding(Edges::all(SPACE_MD))
                                }
                                .with_overrides(empty_ov);
                                return vec![view! {
                                    text {
                                        style: empty_st
                                        { JSON_NO_MATCHES.to_string() }
                                    }
                                }];
                            }
                            let eva_bg: Color = eva.get_background();
                            let guide_col: Color = eva.get_border().with_alpha(150);
                            let safe_key_fg: Color = if contrast_ratio(eva.get_property(), eva_bg)
                                >= CONTRAST_MIN_TEXT
                            {
                                eva.get_property()
                            } else {
                                pal.readable_foreground_with(eva.get_property(), eva_bg)
                            };
                            let pill_fg: Color = pal.readable_foreground_with(
                                eva.get_foreground(),
                                eva.get_header_bg(),
                            );
                            let chev_col: Color = eva.get_line_number();
                            let slice_start: usize = win_start.min(flat_rows.len());
                            let slice_end: usize = win_end.min(flat_rows.len());
                            let mut out_nodes: Vec<NodeId> =
                                Vec::with_capacity(slice_end.saturating_sub(slice_start) + 2);
                            if top_spacer_h > 0.0 {
                                let top_st: Style = style! {
                                    Width::Size(Length::Percent(100.0))
                                    Height::Size(Length::Number(top_spacer_h))
                                    Flex::Shrink(FlexFactor::None)
                                };
                                out_nodes.push(view! {
                                    view {
                                        style: top_st
                                    }
                                });
                            }
                            for row in flat_rows[slice_start..slice_end].iter() {
                                let (tag_lbl, _): (&'static str, EuvTone) =
                                    json_kind_badge_meta(row.get_kind());
                                let raw_val_col: Color = match row.get_kind() {
                                    JsonValueKind::String => eva.get_string(),
                                    JsonValueKind::Number => eva.get_number(),
                                    JsonValueKind::Bool => eva.get_control(),
                                    JsonValueKind::Null => eva.get_comment(),
                                    JsonValueKind::Object | JsonValueKind::Array => {
                                        eva.get_line_number()
                                    }
                                };
                                let val_fg: Color =
                                    if contrast_ratio(raw_val_col, eva_bg) >= CONTRAST_MIN_TEXT {
                                        raw_val_col
                                    } else {
                                        pal.readable_foreground_with(raw_val_col, eva_bg)
                                    };
                                let tag_accent: Color = match row.get_kind() {
                                    JsonValueKind::Object | JsonValueKind::Array => {
                                        eva.get_function()
                                    }
                                    JsonValueKind::String => eva.get_string(),
                                    JsonValueKind::Number => eva.get_number(),
                                    JsonValueKind::Bool => eva.get_control(),
                                    JsonValueKind::Null => eva.get_diff_del(),
                                };
                                let tag_bg: Color = blend_over(tag_accent.with_alpha(30), eva_bg);
                                let tag_fg: Color =
                                    if contrast_ratio(tag_accent, tag_bg) >= CONTRAST_MIN_TEXT {
                                        tag_accent
                                    } else {
                                        pal.readable_foreground_with(tag_accent, tag_bg)
                                    };
                                let row_st: Style = style! {
                                    Width::Min(Length::Percent(100.0))
                                    Height::Size(Length::Number(JSON_ROW_HEIGHT))
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::Direction(FlexDirection::Row)
                                    Flex::AlignItems(AlignItems::Center)
                                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                                    Space::Gap(Length::Number(SPACE_SM))
                                    Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
                                    Paint::Background(eva_bg)
                                }
                                .with_overrides(row_ov);
                                let left_st: Style = style! {
                                    Flex::Grow(FlexFactor::One)
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::AlignSelf(AlignSelf::Stretch)
                                    Flex::Direction(FlexDirection::Row)
                                    Flex::AlignItems(AlignItems::Center)
                                    Space::Gap(Length::Number(SPACE_XS))
                                };
                                let guide_slot_st: Style = style! {
                                    Width::Size(Length::Number(JSON_INDENT_STEP))
                                    Flex::AlignSelf(AlignSelf::Stretch)
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::Direction(FlexDirection::Row)
                                    Flex::JustifyContent(JustifyContent::Center)
                                    Flex::AlignItems(AlignItems::Stretch)
                                };
                                let guide_bar_st: Style = style! {
                                    Width::Size(Length::Number(1.0))
                                    Flex::AlignSelf(AlignSelf::Stretch)
                                    Paint::Background(guide_col)
                                };
                                let mut guide_nodes: Vec<NodeId> =
                                    Vec::with_capacity(row.get_depth());
                                for _ in 0..row.get_depth() {
                                    guide_nodes.push(view! {
                                        row {
                                            style: guide_slot_st
                                            view {
                                                style: guide_bar_st
                                            }
                                        }
                                    });
                                }
                                let chev_box_st: Style = style! {
                                    Width::Size(Length::Number(TREE_CHEVRON_SIZE))
                                    Height::Size(Length::Number(TREE_CHEVRON_SIZE))
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::Direction(FlexDirection::Row)
                                    Flex::JustifyContent(JustifyContent::Center)
                                    Flex::AlignItems(AlignItems::Center)
                                    Flex::AlignSelf(AlignSelf::Center)
                                    Interact::Cursor(CursorIcon::Pointer)
                                };
                                let chev_spacer_st: Style = style! {
                                    Width::Size(Length::Number(TREE_CHEVRON_SIZE))
                                    Height::Size(Length::Number(TREE_CHEVRON_SIZE))
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::AlignSelf(AlignSelf::Center)
                                };
                                let chev_canvas_st: Style = style! {
                                    Width::Size(Length::Number(TREE_CHEVRON_SIZE))
                                    Height::Size(Length::Number(TREE_CHEVRON_SIZE))
                                    Flex::AlignSelf(AlignSelf::Center)
                                };
                                let tag_pill_st: Style = style! {
                                    Height::Size(Length::Number(JSON_TAG_HEIGHT))
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::Direction(FlexDirection::Row)
                                    Flex::JustifyContent(JustifyContent::Center)
                                    Flex::AlignItems(AlignItems::Center)
                                    Flex::AlignSelf(AlignSelf::Center)
                                    Space::Padding(Edges::symmetric(0.0, 5.0))
                                    Paint::Background(tag_bg)
                                    Paint::Radius(Length::Number(3.0))
                                };
                                let tag_txt_st: Style = style! {
                                    Flex::AlignSelf(AlignSelf::Center)
                                    Text::Family(FontFamily::Monospace)
                                    Text::Size(Length::Number(10.0))
                                    Text::Weight(FontWeight::Bold)
                                    Text::Color(tag_fg)
                                    Text::Overflow(TextOverflow::Clip)
                                };
                                let key_st: Style = style! {
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::AlignSelf(AlignSelf::Center)
                                    Text::Family(FontFamily::Monospace)
                                    Text::Size(Length::Number(12.0))
                                    Text::Weight(FontWeight::SemiBold)
                                    Text::Color(safe_key_fg)
                                    Text::Overflow(TextOverflow::Clip)
                                };
                                let val_st: Style = style! {
                                    Flex::Shrink(FlexFactor::None)
                                    Flex::AlignSelf(AlignSelf::Center)
                                    Text::Family(FontFamily::Monospace)
                                    Text::Size(Length::Number(12.0))
                                    Text::Color(val_fg)
                                    Text::Overflow(TextOverflow::Clip)
                                };
                                let actions_st: Style = style! {
                                    Flex::Direction(FlexDirection::Row)
                                    Flex::AlignItems(AlignItems::Center)
                                    Flex::Shrink(FlexFactor::None)
                                    Space::Gap(Length::Number(SPACE_XS))
                                };
                                let action_btn_st: Style = style! {
                                    Height::Size(Length::Number(JSON_ROW_BTN_HEIGHT))
                                    Flex::Direction(FlexDirection::Row)
                                    Flex::JustifyContent(JustifyContent::Center)
                                    Flex::AlignItems(AlignItems::Center)
                                    Flex::AlignSelf(AlignSelf::Center)
                                    Space::Padding(Edges::symmetric(0.0, 7.0))
                                    Paint::Background(eva.get_header_bg())
                                    Paint::Border(Border::new(1.0, eva.get_border()))
                                    Paint::Radius(Length::Number(geometry.get_radius_sm().min(4.0)))
                                    Interact::Cursor(CursorIcon::Pointer)
                                    Layout::Overflow(Overflow::Hidden)
                                };
                                let action_txt_st: Style = style! {
                                    Flex::AlignSelf(AlignSelf::Center)
                                    Text::Family(FontFamily::Monospace)
                                    Text::Size(Length::Number(10.5))
                                    Text::Weight(FontWeight::Medium)
                                    Text::Color(pill_fg)
                                    Text::Overflow(TextOverflow::Clip)
                                };
                                let toggle_path: String = row.get_path().clone();
                                let cur_collapsed: bool = row.get_collapsed();
                                let is_expandable: bool = row.get_expandable();
                                let is_expanded_now: bool = !cur_collapsed;
                                let toggle_a11y: String =
                                    format!("{JSON_A11Y_TOGGLE} {}", row.get_key_label());
                                let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
                                    EuvIcon::draw_disclosure_chevron(
                                        is_expanded_now,
                                        bounds,
                                        dl,
                                        chev_col,
                                    );
                                };
                                let on_toggle_click = move |_: &Event| {
                                    let mut next_map: HashMap<String, bool> =
                                        collapsed_sig.get_untracked();
                                    let _: Option<bool> =
                                        next_map.insert(toggle_path.clone(), !cur_collapsed);
                                    let _: bool = collapsed_sig.set(next_map);
                                };
                                let disclosure_node: NodeId = if is_expandable {
                                    view! {
                                        row {
                                            style: chev_box_st
                                            role: A11yRole::Button
                                            a11y_label: toggle_a11y
                                            on_click: on_toggle_click
                                            canvas {
                                                style: chev_canvas_st
                                                painter: paint_chev
                                            }
                                        }
                                    }
                                } else {
                                    view! {
                                        view {
                                            style: chev_spacer_st
                                        }
                                    }
                                };
                                let copy_path_val: String = row.get_path().clone();
                                let ctx_cp_path: Context = ctx_rows.clone();
                                let cb_path: Option<MarkdownStrCallback> =
                                    on_copy_opt.as_ref().map(Rc::clone);
                                let on_copy_path = move |_: &Event| {
                                    let _: bool =
                                        ctx_cp_path.copy_to_clipboard(copy_path_val.as_str());
                                    if let Some(cb) = &cb_path {
                                        cb(copy_path_val.as_str());
                                    }
                                };
                                let copy_raw_val: String = row.get_copy_value().clone();
                                let ctx_cp_val: Context = ctx_rows.clone();
                                let cb_val: Option<MarkdownStrCallback> =
                                    on_copy_opt.as_ref().map(Rc::clone);
                                let on_copy_val = move |_: &Event| {
                                    let _: bool =
                                        ctx_cp_val.copy_to_clipboard(copy_raw_val.as_str());
                                    if let Some(cb) = &cb_val {
                                        cb(copy_raw_val.as_str());
                                    }
                                };
                                let key_disp: String = format!("{}:", row.get_key_label());
                                let summary_disp: String = row.get_summary().clone();
                                let mut row_node: NodeId = NodeId::default();
                                let row_expanded_a11y: Option<bool> = if is_expandable {
                                    Some(is_expanded_now)
                                } else {
                                    None
                                };
                                let built_row: NodeId = view! {
                                    row {
                                        node_ref: row_node
                                        style: row_st
                                        role: A11yRole::TreeItem
                                        a11y_expanded: row_expanded_a11y
                                        row {
                                            style: left_st
                                            ..guide_nodes
                                            { disclosure_node }
                                            row {
                                                style: tag_pill_st
                                                text {
                                                    style: tag_txt_st
                                                    { tag_lbl.to_string() }
                                                }
                                            }
                                            text {
                                                style: key_st
                                                { key_disp }
                                            }
                                            text {
                                                style: val_st
                                                { summary_disp }
                                            }
                                        }
                                        row {
                                            style: actions_st
                                            row {
                                                style: action_btn_st
                                                role: A11yRole::Button
                                                a11y_label: JSON_BTN_COPY_PATH.to_string()
                                                on_click: on_copy_path
                                                text {
                                                    style: action_txt_st
                                                    { JSON_BTN_COPY_PATH.to_string() }
                                                }
                                            }
                                            row {
                                                style: action_btn_st
                                                role: A11yRole::Button
                                                a11y_label: JSON_BTN_COPY_VAL.to_string()
                                                on_click: on_copy_val
                                                text {
                                                    style: action_txt_st
                                                    { JSON_BTN_COPY_VAL.to_string() }
                                                }
                                            }
                                        }
                                    }
                                };
                                let mut row_hov: PaintStyle = row_st.get_paint();
                                let _: &mut PaintStyle =
                                    row_hov.set_background(Some(eva.get_line_highlight()));
                                EuvPartStyles::reapply_paint_overrides(
                                    &mut row_hov,
                                    EuvPartStyles::combine_optional(row_ov, hover_ov),
                                );
                                handle_rows.with_write(
                                    |tree: &mut SceneTree| {
                                        if let Some(node) = tree.get_node_mut(row_node) {
                                            let _: &mut SceneNode =
                                                node.set_hover_style(Some(row_hov));
                                        }
                                    },
                                    (),
                                );
                                out_nodes.push(built_row);
                            }
                            if bottom_spacer_h > 0.0 {
                                let bot_st: Style = style! {
                                    Width::Size(Length::Percent(100.0))
                                    Height::Size(Length::Number(bottom_spacer_h))
                                    Flex::Shrink(FlexFactor::None)
                                };
                                out_nodes.push(view! {
                                    view {
                                        style: bot_st
                                    }
                                });
                            }
                            out_nodes
                        }
                    });
                handle_rows.replace_children_safe(rows_host, built);
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut owned: Vec<NodeId> = vec![
                    root_node,
                    header_node,
                    title_node,
                    lang_pill_node,
                    lang_txt_node,
                    div_top_node,
                ];
                if search_strip_node != NodeId::default() {
                    owned.push(search_strip_node);
                }
                if div_search_node != NodeId::default() {
                    owned.push(div_search_node);
                }
                mark_theme_owned(tree, owned.as_slice());
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}

/// Static associated API wrappers on `EuvJsonTree`.
impl EuvJsonTree {
    /// Parses a complete UTF-8 JSON document into a `JsonNodeValue` without external crate dependencies.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON source text.
    ///
    /// # Returns
    ///
    /// - `Result<JsonNodeValue, String>` - Parsed root JSON value or human-readable syntax error.
    pub fn parse_json_value(input: &str) -> Result<JsonNodeValue, String> {
        parse_json_value(input)
    }

    /// Formats a child JSONPath segment appended onto `parent`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Parent JSONPath (e.g. `"$"` or `"$.items"`).
    /// - `&str` - Child property key or decimal array index.
    /// - `bool` - `true` when `key` is an array index.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted JSONPath string (e.g. `"$.items[0]"` or `"$.user.name"`).
    #[must_use]
    pub fn format_json_path(parent: &str, key: &str, is_index: bool) -> String {
        format_json_path(parent, key, is_index)
    }

    /// Serializes a `JsonNodeValue` into compact valid JSON text for copy-to-clipboard actions.
    ///
    /// # Arguments
    ///
    /// - `&JsonNodeValue` - Target JSON value.
    ///
    /// # Returns
    ///
    /// - `String` - Compact RFC 8259 JSON representation.
    #[must_use]
    pub fn serialize_json_compact(value: &JsonNodeValue) -> String {
        serialize_json_compact(value)
    }

    /// Flattens a parsed `JsonNodeValue` tree into visible interactive rows matching `filter` and `collapsed` state.
    ///
    /// # Arguments
    ///
    /// - `&JsonNodeValue` - Root JSON AST node.
    /// - `&HashMap<String, bool>` - Explicit per-JSONPath collapsed overrides.
    /// - `&str` - Case-insensitive search filter query.
    /// - `usize` - Default expansion depth when no override exists (`0` defaults to `2`).
    ///
    /// # Returns
    ///
    /// - `Vec<JsonFlatRow>` - Ordered visible rows ready for rendering.
    #[must_use]
    pub fn flatten_json_tree(
        root: &JsonNodeValue,
        collapsed: &HashMap<String, bool>,
        filter: &str,
        default_expand_depth: usize,
    ) -> Vec<JsonFlatRow> {
        flatten_json_tree(root, collapsed, filter, default_expand_depth)
    }

    /// Computes the virtualized `(start_idx, end_idx, top_spacer_px, bottom_spacer_px)` row window for large JSON payloads.
    ///
    /// # Arguments
    ///
    /// - `usize` - Total flattened visible row count.
    /// - `f32` - Vertical scroll offset in logical pixels.
    /// - `f32` - Active viewport height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `(usize, usize, f32, f32)` - Inclusive start row, exclusive end row, top spacer height, and bottom spacer height.
    #[must_use]
    pub fn virtual_window(
        total_rows: usize,
        scroll_y: f32,
        viewport_h: f32,
    ) -> (usize, usize, f32, f32) {
        compute_json_virtual_window(total_rows, scroll_y, viewport_h)
    }
}
