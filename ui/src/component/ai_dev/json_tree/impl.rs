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

/// Declarative `#[component]` implementation for `EuvJsonTree`.
#[component]
/// Inherent implementation of [`EuvJsonTree`].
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
    fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_pal: ThemePalette = init_tok.get_palette();
        let init_geom: ThemeGeometry = init_tok.get_geometry();
        let init_eva: CodeThemePalette = CodeThemePalette::resolve(init_tok.get_mode());
        let border_width: f32 = init_geom.get_border_width().max(1.0);
        let outer_rad: f32 = init_geom.get_radius_md().max(0.0);
        let inner_rad: f32 = concentric_radius(outer_rad, border_width);
        let ctrl_sm: f32 = init_geom.get_control_sm();
        let default_depth: usize = self.get_default_expand_depth();
        let show_search: bool = self.get_show_search();
        let Self {
            source,
            title,
            style,
            on_copy,
            ..
        } = self;
        let header_title: String = if title.is_empty() {
            JSON_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let parsed_res: Rc<Result<JsonNodeValue, String>> =
            Rc::new(parse_json_value(source.as_str()));
        let search_sig: Signal<String> = Signal::new(String::new());
        let collapsed_sig: Signal<HashMap<String, bool>> = Signal::new(HashMap::new());
        let root_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(0.0)
            Padding(Edges::all(0.0))
            Background(init_eva.get_background())
            Border::new(border_width, init_eva.get_border())
            Radius(outer_rad)
            Overflow::Hidden
        }
        .with_overrides(*style);
        let mut header_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            FlexWrap::Wrap
            Gap(SPACE_SM)
            Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Background(init_eva.get_header_bg())
            Overflow::Hidden
        };
        let _: &mut PaintStyle = header_st
            .get_mut_paint()
            .set_radius(CornerRadius::new(inner_rad, inner_rad, 0.0, 0.0));
        let title_row_st: Style = style! {
            FlexDirection::Row
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            AlignItems::Center
            Gap(SPACE_SM)
            Overflow::Hidden
        };
        let dots_st: Style = style! {
            FlexDirection::Row
            FlexShrink(0.0)
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let dot_red_style: Style = style! {
            Width(Length::Px(9.0))
            Height(Length::Px(9.0))
            Radius(RADIUS_PILL)
            Background(Color::hex(CODE_DOT_RED))
        };
        let dot_yellow_style: Style = style! {
            Width(Length::Px(9.0))
            Height(Length::Px(9.0))
            Radius(RADIUS_PILL)
            Background(Color::hex(CODE_DOT_YELLOW))
        };
        let dot_green_style: Style = style! {
            Width(Length::Px(9.0))
            Height(Length::Px(9.0))
            Radius(RADIUS_PILL)
            Background(Color::hex(CODE_DOT_GREEN))
        };
        let title_st: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            AlignSelf::Center
            FontSize(12.0)
            FontWeight::SemiBold
            TextColor(init_eva.get_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
        };
        let lang_pill_st: Style = style! {
            FlexDirection::Row
            Height(Length::Px(ctrl_sm))
            Padding(Edges::symmetric(0.0, SPACE_SM))
            JustifyContent::Center
            AlignItems::Center
            Radius(init_geom.get_radius_sm())
            Background(init_eva.get_background())
            Border::new(1.0, init_eva.get_border())
            Overflow::Hidden
        };
        let init_lang_fg: Color =
            if contrast_ratio(init_eva.get_keyword(), init_eva.get_background())
                >= CONTRAST_MIN_TEXT
            {
                init_eva.get_keyword()
            } else {
                init_pal.readable_foreground_with(init_eva.get_keyword(), init_eva.get_background())
            };
        let lang_txt_st: Style = style! {
            FontSize(10.5)
            FontWeight::Bold
            TextColor(init_lang_fg)
            TextOverflow::Clip
        };
        let btn_group_st: Style = style! {
            FlexDirection::Row
            FlexShrink(0.0)
            AlignItems::Center
            FlexWrap::Wrap
            Gap(SPACE_XS)
        };
        let divider_st: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(1.0))
            FlexShrink(0.0)
            Background(init_eva.get_border())
        };
        let search_strip_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Background(init_eva.get_header_bg())
        };
        let rows_host_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(0.0)
            Padding(Edges::symmetric(SPACE_XS, 0.0))
            Overflow::Scroll
        };
        let parsed_expand: Rc<Result<JsonNodeValue, String>> = Rc::clone(&parsed_res);
        let expand_all_btn: NodeId = EuvButton::new(JSON_BTN_EXPAND_ALL.to_string(), base_tokens)
            .outline()
            .small()
            .on_click(move |_: &UiEvent| {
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
                .on_click(move |_: &UiEvent| {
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
                column {
                    node_ref: rows_host
                    style: rows_host_st
                }
            }
        };
        let handle_rows: SceneHandle = ctx.get_scene().clone();
        let ctx_rows: Context = ctx.clone();
        let on_copy_opt: Option<MarkdownStrCallback> = on_copy.as_ref().map(Rc::clone);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let query: String = search_sig.get();
                let collapsed_map: HashMap<String, bool> = collapsed_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = tok.get_palette();
                let geometry: ThemeGeometry = tok.get_geometry();
                let eva: CodeThemePalette = CodeThemePalette::resolve(tok.get_mode());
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
                                .set_border(Border::new(cur_border_width, eva.get_border()))
                                .set_radius(CornerRadius::all(cur_outer_radius));
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(header_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(eva.get_header_bg()))
                                .set_radius(CornerRadius::new(
                                    cur_inner_radius,
                                    cur_inner_radius,
                                    0.0,
                                    0.0,
                                ));
                            tree.mark_dirty(header_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(title_node) {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(eva.get_foreground());
                            tree.mark_dirty(title_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(lang_pill_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(eva.get_background()))
                                .set_border(Border::new(1.0, eva.get_border()))
                                .set_radius(CornerRadius::all(geometry.get_radius_sm()));
                            tree.mark_dirty(lang_pill_node, DIRTY_PAINT);
                        }
                        let live_lang_fg: Color =
                            if contrast_ratio(eva.get_keyword(), eva.get_background())
                                >= CONTRAST_MIN_TEXT
                            {
                                eva.get_keyword()
                            } else {
                                pal.readable_foreground_with(
                                    eva.get_keyword(),
                                    eva.get_background(),
                                )
                            };
                        if let Some(node) = tree.get_node_mut(lang_txt_node) {
                            let _: &mut TextStyle =
                                node.get_mut_style().get_mut_text().set_color(live_lang_fg);
                            tree.mark_dirty(lang_txt_node, DIRTY_PAINT);
                        }
                        for div_id in [div_top_node, div_search_node] {
                            if div_id != NodeId::default()
                                && let Some(node) = tree.get_node_mut(div_id)
                            {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(eva.get_border()));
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
                    with_context(ctx_rows.clone(), || match parsed_res.as_ref() {
                        Err(err_msg) => vec![
                            EuvAlert::new(
                                JSON_DEFAULT_TITLE.to_string(),
                                err_msg.clone(),
                                EuvTone::Destructive,
                                tok,
                            )
                            .mount(),
                        ],
                        Ok(root_val) => {
                            let flat_rows: Vec<JsonFlatRow> = flatten_json_tree(
                                root_val,
                                &collapsed_map,
                                query.as_str(),
                                default_depth,
                            );
                            if flat_rows.is_empty() {
                                let empty_st: Style = style! {
                                    FontSize(12.5)
                                    TextColor(eva.get_line_number())
                                    Padding(Edges::all(SPACE_MD))
                                };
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
                            flat_rows
                                .into_iter()
                                .map(|row: JsonFlatRow| {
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
                                    let val_fg: Color = if contrast_ratio(raw_val_col, eva_bg)
                                        >= CONTRAST_MIN_TEXT
                                    {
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
                                    let tag_bg: Color =
                                        blend_over(tag_accent.with_alpha(30), eva_bg);
                                    let tag_fg: Color = if contrast_ratio(tag_accent, tag_bg)
                                        >= CONTRAST_MIN_TEXT
                                    {
                                        tag_accent
                                    } else {
                                        pal.readable_foreground_with(tag_accent, tag_bg)
                                    };
                                    let row_st: Style = style! {
                                        Width(Length::Percent(100.0))
                                        Height(Length::Px(JSON_ROW_HEIGHT))
                                        FlexDirection::Row
                                        AlignItems::Center
                                        JustifyContent::SpaceBetween
                                        Gap(SPACE_SM)
                                        Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
                                        Background(eva_bg)
                                        Overflow::Hidden
                                    };
                                    let left_st: Style = style! {
                                        FlexGrow(1.0)
                                        FlexShrink(1.0)
                                        MinWidth(Length::Px(0.0))
                                        AlignSelf::Stretch
                                        FlexDirection::Row
                                        AlignItems::Center
                                        Gap(SPACE_XS)
                                        Overflow::Hidden
                                    };
                                    let guide_slot_st: Style = style! {
                                        Width(Length::Px(JSON_INDENT_STEP))
                                        AlignSelf::Stretch
                                        FlexShrink(0.0)
                                        FlexDirection::Row
                                        JustifyContent::Center
                                        AlignItems::Stretch
                                    };
                                    let guide_bar_st: Style = style! {
                                        Width(Length::Px(1.0))
                                        AlignSelf::Stretch
                                        Background(guide_col)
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
                                        Width(Length::Px(TREE_CHEVRON_SIZE))
                                        Height(Length::Px(TREE_CHEVRON_SIZE))
                                        FlexShrink(0.0)
                                        FlexDirection::Row
                                        JustifyContent::Center
                                        AlignItems::Center
                                        AlignSelf::Center
                                        CursorIcon::Pointer
                                    };
                                    let chev_spacer_st: Style = style! {
                                        Width(Length::Px(TREE_CHEVRON_SIZE))
                                        Height(Length::Px(TREE_CHEVRON_SIZE))
                                        FlexShrink(0.0)
                                        AlignSelf::Center
                                    };
                                    let chev_canvas_st: Style = style! {
                                        Width(Length::Px(TREE_CHEVRON_SIZE))
                                        Height(Length::Px(TREE_CHEVRON_SIZE))
                                        AlignSelf::Center
                                    };
                                    let tag_pill_st: Style = style! {
                                        Height(Length::Px(JSON_TAG_HEIGHT))
                                        FlexShrink(0.0)
                                        FlexDirection::Row
                                        JustifyContent::Center
                                        AlignItems::Center
                                        AlignSelf::Center
                                        Padding(Edges::symmetric(0.0, 5.0))
                                        Background(tag_bg)
                                        Radius(3.0)
                                    };
                                    let tag_txt_st: Style = style! {
                                        AlignSelf::Center
                                        FontFamily::Monospace
                                        FontSize(10.0)
                                        FontWeight::Bold
                                        TextColor(tag_fg)
                                        TextOverflow::Clip
                                    };
                                    let key_st: Style = style! {
                                        FlexShrink(1.0)
                                        MinWidth(Length::Px(0.0))
                                        AlignSelf::Center
                                        FontFamily::Monospace
                                        FontSize(12.0)
                                        FontWeight::SemiBold
                                        TextColor(safe_key_fg)
                                        Overflow::Hidden
                                        TextOverflow::Ellipsis
                                    };
                                    let val_st: Style = style! {
                                        FlexShrink(1.0)
                                        MinWidth(Length::Px(0.0))
                                        AlignSelf::Center
                                        FontFamily::Monospace
                                        FontSize(12.0)
                                        TextColor(val_fg)
                                        Overflow::Hidden
                                        TextOverflow::Ellipsis
                                    };
                                    let actions_st: Style = style! {
                                        FlexDirection::Row
                                        AlignItems::Center
                                        FlexShrink(0.0)
                                        Gap(SPACE_XS)
                                    };
                                    let action_btn_st: Style = style! {
                                        Height(Length::Px(JSON_ROW_BTN_HEIGHT))
                                        FlexDirection::Row
                                        JustifyContent::Center
                                        AlignItems::Center
                                        AlignSelf::Center
                                        Padding(Edges::symmetric(0.0, 7.0))
                                        Background(eva.get_header_bg())
                                        Border::new(1.0, eva.get_border())
                                        Radius(geometry.get_radius_sm().min(4.0))
                                        CursorIcon::Pointer
                                        Overflow::Hidden
                                    };
                                    let action_txt_st: Style = style! {
                                        AlignSelf::Center
                                        FontFamily::Monospace
                                        FontSize(10.5)
                                        FontWeight::Medium
                                        TextColor(pill_fg)
                                        TextOverflow::Clip
                                    };
                                    let toggle_path: String = row.get_path().clone();
                                    let cur_collapsed: bool = row.get_collapsed();
                                    let is_expandable: bool = row.get_expandable();
                                    let is_expanded_now: bool = !cur_collapsed;
                                    let toggle_a11y: String =
                                        format!("{JSON_A11Y_TOGGLE} {}", row.get_key_label());
                                    let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
                                        draw_disclosure_chevron(
                                            is_expanded_now,
                                            bounds,
                                            dl,
                                            chev_col,
                                        );
                                    };
                                    let on_toggle_click = move |_: &UiEvent| {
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
                                    let on_copy_path = move |_: &UiEvent| {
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
                                    let on_copy_val = move |_: &UiEvent| {
                                        let _: bool =
                                            ctx_cp_val.copy_to_clipboard(copy_raw_val.as_str());
                                        if let Some(cb) = &cb_val {
                                            cb(copy_raw_val.as_str());
                                        }
                                    };
                                    let key_disp: String = format!("{}:", row.get_key_label());
                                    let summary_disp: String = row.get_summary().clone();
                                    let mut row_node: NodeId = NodeId::default();
                                    let built_row: NodeId = view! {
                                        row {
                                            node_ref: row_node
                                            style: row_st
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
                                    handle_rows.with_write(
                                        |tree: &mut SceneTree| {
                                            if let Some(node) = tree.get_node_mut(row_node) {
                                                let _: &mut SceneNode =
                                                    node.set_hover_style(Some(row_hov));
                                            }
                                        },
                                        (),
                                    );
                                    built_row
                                })
                                .collect()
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
