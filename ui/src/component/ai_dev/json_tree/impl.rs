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
    /// Renders `EuvJsonTree` with interactive collapsible rows, type badges, search filter, and click-to-copy JSONPath/value actions.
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
        let card_surf: SurfaceColors = init_pal.surface(SurfaceRole::Card);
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
        let title_row_st: Style = style! {
            FlexDirection::Row
            AlignItems::Stretch
            Gap(SPACE_SM)
        };
        let bar_st: Style = style! {
            Width(Length::Px(JSON_ACCENT_BAR_WIDTH))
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
        let btn_group_st: Style = style! {
            FlexDirection::Row
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let rows_host_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(2.0)
            Overflow::Scroll
        };
        let parsed_expand: Rc<Result<JsonNodeValue, String>> = Rc::clone(&parsed_res);
        let expand_all_btn: NodeId = EuvButton::new(JSON_BTN_EXPAND_ALL.to_string(), base_tokens)
            .ghost()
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
                .ghost()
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
        let mut rows_host: NodeId = NodeId::default();
        let mounted: NodeId = view! {
            column {
                node_ref: root_node
                style: root_st
                role: A11yRole::Region
                a11y_label: JSON_A11Y_ROOT.to_string()
                row {
                    style: header_st
                    row {
                        style: title_row_st
                        view {
                            style: bar_st
                        }
                        text {
                            style: title_st
                            { header_title }
                        }
                    }
                    row {
                        style: btn_group_st
                        { expand_all_btn }
                        { collapse_all_btn }
                    }
                }
                if show_search {
                    { search_input }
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
                let gm: ThemeGeometry = tok.get_geometry();
                let surf: SurfaceColors = pal.surface(SurfaceRole::Card);
                handle_rows.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(root_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(surf.get_bg()))
                                .set_border(Border::new(gm.get_border_width(), surf.get_border()));
                            tree.mark_dirty(root_node, DIRTY_PAINT);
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
                                    TextColor(pal.get_muted_foreground())
                                    Padding(Edges::all(SPACE_SM))
                                };
                                return vec![view! {
                                    text {
                                        style: empty_st
                                        { JSON_NO_MATCHES.to_string() }
                                    }
                                }];
                            }
                            flat_rows
                                .into_iter()
                                .map(|row: JsonFlatRow| {
                                    let indent: f32 = (row.get_depth() as f32) * JSON_INDENT_STEP;
                                    let (tag_lbl, tag_tone): (&'static str, EuvTone) =
                                        json_kind_badge_meta(row.get_kind());
                                    let row_st: Style = style! {
                                        Width(Length::Percent(100.0))
                                        FlexDirection::Row
                                        AlignItems::Center
                                        JustifyContent::SpaceBetween
                                        Gap(SPACE_SM)
                                        Padding(Edges::new(3.0, SPACE_XS, 3.0, indent))
                                    };
                                    let left_st: Style = style! {
                                        FlexGrow(1.0)
                                        FlexShrink(1.0)
                                        MinWidth(Length::Px(0.0))
                                        FlexDirection::Row
                                        AlignItems::Center
                                        Gap(SPACE_XS)
                                    };
                                    let key_st: Style = style! {
                                        FontFamily::Monospace
                                        FontSize(12.0)
                                        FontWeight::SemiBold
                                        TextColor(surf.get_fg())
                                    };
                                    let val_st: Style = style! {
                                        FlexShrink(1.0)
                                        MinWidth(Length::Px(0.0))
                                        FontFamily::Monospace
                                        FontSize(12.0)
                                        TextColor(pal.get_muted_foreground())
                                        TextOverflow::Ellipsis
                                    };
                                    let actions_st: Style = style! {
                                        FlexDirection::Row
                                        AlignItems::Center
                                        FlexShrink(0.0)
                                        Gap(SPACE_XS)
                                    };
                                    let toggle_path: String = row.get_path().clone();
                                    let cur_collapsed: bool = row.get_collapsed();
                                    let chevron_lbl: &'static str =
                                        if cur_collapsed { ">" } else { "v" };
                                    let is_expandable: bool = row.get_expandable();
                                    let toggle_btn: NodeId =
                                        EuvButton::new(chevron_lbl.to_string(), tok)
                                            .ghost()
                                            .small()
                                            .on_click(move |_: &UiEvent| {
                                                let mut next_map: HashMap<String, bool> =
                                                    collapsed_sig.get_untracked();
                                                let _: Option<bool> = next_map
                                                    .insert(toggle_path.clone(), !cur_collapsed);
                                                let _: bool = collapsed_sig.set(next_map);
                                            })
                                            .mount();
                                    let badge_node: NodeId =
                                        EuvBadge::new(tag_lbl.to_string(), tag_tone, tok).mount();
                                    let copy_path_val: String = row.get_path().clone();
                                    let ctx_cp_path: Context = ctx_rows.clone();
                                    let cb_path: Option<MarkdownStrCallback> =
                                        on_copy_opt.as_ref().map(Rc::clone);
                                    let copy_path_btn: NodeId =
                                        EuvButton::new(JSON_BTN_COPY_PATH.to_string(), tok)
                                            .ghost()
                                            .small()
                                            .on_click(move |_: &UiEvent| {
                                                let _: bool = ctx_cp_path
                                                    .copy_to_clipboard(copy_path_val.as_str());
                                                if let Some(cb) = &cb_path {
                                                    cb(copy_path_val.as_str());
                                                }
                                            })
                                            .mount();
                                    let copy_raw_val: String = row.get_copy_value().clone();
                                    let ctx_cp_val: Context = ctx_rows.clone();
                                    let cb_val: Option<MarkdownStrCallback> =
                                        on_copy_opt.as_ref().map(Rc::clone);
                                    let copy_val_btn: NodeId =
                                        EuvButton::new(JSON_BTN_COPY_VAL.to_string(), tok)
                                            .ghost()
                                            .small()
                                            .on_click(move |_: &UiEvent| {
                                                let _: bool = ctx_cp_val
                                                    .copy_to_clipboard(copy_raw_val.as_str());
                                                if let Some(cb) = &cb_val {
                                                    cb(copy_raw_val.as_str());
                                                }
                                            })
                                            .mount();
                                    let key_disp: String = format!("{}:", row.get_key_label());
                                    let summary_disp: String = row.get_summary().clone();
                                    view! {
                                        row {
                                            style: row_st
                                            row {
                                                style: left_st
                                                if is_expandable {
                                                    { toggle_btn }
                                                }
                                                { badge_node }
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
                                                { copy_path_btn }
                                                { copy_val_btn }
                                            }
                                        }
                                    }
                                })
                                .collect()
                        }
                    });
                handle_rows.replace_children_safe(rows_host, built);
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root_node]);
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}
