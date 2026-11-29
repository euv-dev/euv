use super::*;

/// Fluent builders for `EuvDocToc`.
impl EuvDocToc {
    /// Sets a custom heading title displayed above the table-of-contents list.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source table-of-contents component.
    /// - `S` - Heading title convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated table-of-contents component.
    #[must_use]
    pub fn title<S>(mut self, title: S) -> Self
    where
        S: Into<String>,
    {
        self.set_title(title.into());
        self
    }

    /// Registers a callback invoked with the clicked heading anchor slug.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source table-of-contents component.
    /// - `F` - Selection callback receiving the heading slug slice.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated table-of-contents component.
    #[must_use]
    pub fn on_select<F>(mut self, handler: F) -> Self
    where
        F: Fn(&str) + 'static,
    {
        self.set_on_select(Some(Rc::new(handler)));
        self
    }
}

/// Declarative `#[component]` implementation for `EuvDocToc`.
#[component]
/// Inherent implementation of [`EuvDocToc`].
impl EuvDocToc {
    /// Renders an interactive hierarchical table-of-contents outline with live active-slug highlighting.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Table-of-contents component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted outline card node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let active_slug: Signal<String> = self.get_active_slug();
        let Self {
            items,
            title,
            on_select,
            ..
        } = self;
        let heading_label: &str = if title.trim().is_empty() {
            DOC_TOC_DEFAULT_TITLE
        } else {
            title.as_str()
        };
        let init_slug: String = active_slug.get_untracked();
        let slugs: Vec<String> = items
            .iter()
            .map(|item: &EuvDocTocItem| item.get_slug().clone())
            .collect();
        let mut bound_rows: Vec<(NodeId, NodeId, NodeId)> = Vec::with_capacity(items.len());
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(items.len());
        let mut header_txt_node: NodeId = NodeId::default();
        for item in items.iter() {
            let depth_steps: u8 = item.get_level().saturating_sub(2).min(4);
            let indent: f32 = (depth_steps as f32) * DOC_TOC_INDENT_STEP;
            let is_active: bool = !init_slug.is_empty() && init_slug == *item.get_slug();
            let slug_owned: String = item.get_slug().clone();
            let cb_opt: Option<MarkdownStrCallback> = on_select.clone();
            let on_pick = move |_: &UiEvent| {
                let _: bool = active_slug.set_if_changed(slug_owned.clone());
                if let Some(cb) = cb_opt.as_ref() {
                    cb(&slug_owned);
                }
            };
            let mut row_id: NodeId = NodeId::default();
            let mut bar_id: NodeId = NodeId::default();
            let mut lbl_id: NodeId = NodeId::default();
            let item_node: NodeId = view! {
                row {
                    node_ref: row_id
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::new(4.0, SPACE_SM, 4.0, SPACE_XS + indent)
                        align: AlignItems::Center
                        gap: SPACE_SM
                        radius: init_g.get_radius_sm()
                        background: if is_active { init_p.get_primary().with_alpha(22) } else { COLOR_TRANSPARENT }
                        cursor: CursorIcon::Pointer
                        overflow: Overflow::Hidden
                    }
                    role: A11yRole::Button
                    a11y_label: item.get_title().clone()
                    on_click: on_pick
                    view {
                        node_ref: bar_id
                        style: {
                            width: Length::Px(2.5)
                            height: Length::Px(14.0)
                            flex_shrink: 0.0
                            radius: 99.0
                            background: if is_active { init_p.get_primary() } else { init_p.get_border() }
                        }
                    }
                    text {
                        node_ref: lbl_id
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            font_size: 12.5
                            font_weight: if is_active { FontWeight::SemiBold } else { FontWeight::Normal }
                            color: if is_active { init_p.get_foreground() } else { init_p.get_muted_foreground() }
                            overflow: Overflow::Hidden
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { item.get_title().as_str() }
                    }
                }
            };
            bound_rows.push((row_id, bar_id, lbl_id));
            row_nodes.push(item_node);
        }
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    padding: Edges::all(SPACE_MD)
                    gap: SPACE_XS
                    background: init_p.get_card()
                    border: (init_g.get_border_width(), init_p.get_border())
                    radius: init_g.get_radius_lg()
                    overflow: Overflow::Hidden
                }
                text {
                    node_ref: header_txt_node
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 11.5
                        font_weight: FontWeight::Bold
                        color: init_p.get_muted_foreground()
                    }
                    { heading_label }
                }
            }
        };
        if !row_nodes.is_empty() {
            ctx.append_many(root, row_nodes.as_slice());
        }
        let scene: SceneHandle = ctx.get_scene().clone();
        let scene_eff: SceneHandle = scene.clone();
        let (scope, _): (Scope, Effect) =
            Scope::run(|_: Scope| {
                let mut prev_tok: ThemeTokens = init_tok;
                let mut prev_slug: String = init_slug;
                Effect::new(move || {
                    let next_slug: String = active_slug.get();
                    let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                    let theme_changed: bool = live_tok != prev_tok;
                    if !theme_changed && next_slug == prev_slug {
                        return;
                    }
                    prev_tok = live_tok;
                    prev_slug = next_slug.clone();
                    let p: ThemePalette = live_tok.get_palette();
                    let g: ThemeGeometry = live_tok.get_geometry();
                    let active_bg: Color = p.get_primary().with_alpha(22);
                    let active_bar: Color = p.get_primary();
                    let idle_bar: Color = p.get_border();
                    let fg: Color = p.get_foreground();
                    let muted: Color = p.get_muted_foreground();
                    scene_eff.with_write(
                        |tree: &mut SceneTree| {
                            if theme_changed {
                                if let Some(n) = tree.get_node_mut(root) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(p.get_card()))
                                        .set_border(Border::new(
                                            g.get_border_width(),
                                            p.get_border(),
                                        ))
                                        .set_radius(CornerRadius::all(g.get_radius_lg().max(0.0)));
                                    tree.mark_dirty(root, DIRTY_PAINT);
                                }
                                if let Some(n) = tree.get_node_mut(header_txt_node) {
                                    n.get_mut_style().get_mut_text().set_color(muted);
                                    tree.mark_dirty(header_txt_node, DIRTY_PAINT);
                                }
                            }
                            for (idx, &(row_id, bar_id, lbl_id)) in bound_rows.iter().enumerate() {
                                let is_cur: bool = slugs.get(idx).is_some_and(|s: &String| {
                                    !next_slug.is_empty() && s == &next_slug
                                });
                                if let Some(n) = tree.get_node_mut(row_id) {
                                    n.get_mut_style().get_mut_paint().set_background(Some(
                                        if is_cur { active_bg } else { COLOR_TRANSPARENT },
                                    ));
                                    tree.mark_dirty(row_id, DIRTY_PAINT);
                                }
                                if let Some(n) = tree.get_node_mut(bar_id) {
                                    n.get_mut_style().get_mut_paint().set_background(Some(
                                        if is_cur { active_bar } else { idle_bar },
                                    ));
                                    tree.mark_dirty(bar_id, DIRTY_PAINT);
                                }
                                if let Some(n) = tree.get_node_mut(lbl_id) {
                                    n.get_mut_style()
                                        .get_mut_text()
                                        .set_weight(if is_cur {
                                            FontWeight::SemiBold
                                        } else {
                                            FontWeight::Normal
                                        })
                                        .set_color(if is_cur { fg } else { muted });
                                    tree.mark_dirty(lbl_id, DIRTY_TEXT | DIRTY_PAINT);
                                }
                            }
                        },
                        (),
                    );
                })
            });
        scene.with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent builders for `EuvDocPager`.
impl EuvDocPager {
    /// Overrides the localized label displayed above the previous-page card.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source documentation pager.
    /// - `S` - Localized previous-page label.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated documentation pager.
    #[must_use]
    pub fn prev_label<S>(mut self, label: S) -> Self
    where
        S: Into<String>,
    {
        self.set_prev_label(label.into());
        self
    }

    /// Overrides the localized label displayed above the next-page card.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source documentation pager.
    /// - `S` - Localized next-page label.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated documentation pager.
    #[must_use]
    pub fn next_label<S>(mut self, label: S) -> Self
    where
        S: Into<String>,
    {
        self.set_next_label(label.into());
        self
    }

    /// Registers a callback invoked with the target route when Previous or Next is clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source documentation pager.
    /// - `F` - Navigation callback receiving the destination route slice.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated documentation pager.
    #[must_use]
    pub fn on_navigate<F>(mut self, handler: F) -> Self
    where
        F: Fn(&str) + 'static,
    {
        self.set_on_navigate(Some(Rc::new(handler)));
        self
    }

    /// Mounts one directional pager card (`Previous` or `Next`) with vector arrow and route handler.
    ///
    /// # Arguments
    ///
    /// - `&EuvDocPagerLink` - Destination link metadata.
    /// - `bool` - `true` for next-page right-aligned card, `false` for previous-page left-aligned card.
    /// - `&str` - Custom directional caption (falls back to `"Previous"` / `"Next"` when empty).
    /// - `Signal<String>` - Active route signal to update on click.
    /// - `Option<MarkdownStrCallback>` - Optional navigation callback.
    /// - `ThemeTokens` - Base theme tokens.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted pager card node handle.
    fn mount_pager_card(
        link: &EuvDocPagerLink,
        is_next: bool,
        custom_label: &str,
        active_route: Signal<String>,
        on_navigate: Option<MarkdownStrCallback>,
        base_tokens: ThemeTokens,
    ) -> NodeId {
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let target_route: String = link.get_route().clone();
        let on_card_click = move |_: &UiEvent| {
            let _: bool = active_route.set_if_changed(target_route.clone());
            if let Some(cb) = on_navigate.as_ref() {
                cb(&target_route);
            }
        };
        let arrow_icon: EuvIconName = if is_next {
            EuvIconName::ArrowRight
        } else {
            EuvIconName::ArrowLeft
        };
        let paint_arrow = move |bounds: Rect, dl: &mut DisplayList| {
            let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            draw_euv_icon(arrow_icon, bounds, dl, live_p.get_primary());
        };
        let dir_label: &str = if !custom_label.trim().is_empty() {
            custom_label.trim()
        } else if is_next {
            DOC_PAGER_NEXT_LABEL
        } else {
            DOC_PAGER_PREV_LABEL
        };
        let section_lbl: &str = link.get_section().as_str();
        let title_lbl: &str = link.get_title().as_str();
        let align_items: AlignItems = if is_next {
            AlignItems::End
        } else {
            AlignItems::Start
        };
        let text_align: TextAlign = if is_next {
            TextAlign::Right
        } else {
            TextAlign::Left
        };
        let header_justify: JustifyContent = if is_next {
            JustifyContent::End
        } else {
            JustifyContent::Start
        };
        let a11y_text: String = format!("{dir_label}: {title_lbl}");
        let card_style_fn = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            Style::default()
                .column()
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .min_width(Length::Px(DOC_PAGER_CARD_MIN_WIDTH))
                .padding(Edges::symmetric(SPACE_MD, SPACE_LG))
                .gap(SPACE_XS)
                .align(align_items)
                .background(lp.get_card())
                .border(lg.get_border_width(), lp.get_border())
                .radius(lg.get_radius_lg())
                .overflow(Overflow::Hidden)
                .cursor(CursorIcon::Pointer)
        };
        let dir_row: NodeId = if is_next {
            view! {
                row {
                    style: {
                        width: Length::Percent(100.0)
                        justify: header_justify
                        align: AlignItems::Center
                        gap: SPACE_XS
                    }
                    text {
                        style: {
                            font_size: 11.5
                            font_weight: FontWeight::SemiBold
                            color: p.get_muted_foreground()
                        }
                        { dir_label }
                    }
                    canvas {
                        style: {
                            width: Length::Px(13.0)
                            height: Length::Px(13.0)
                        }
                        painter: paint_arrow
                    }
                }
            }
        } else {
            view! {
                row {
                    style: {
                        width: Length::Percent(100.0)
                        justify: header_justify
                        align: AlignItems::Center
                        gap: SPACE_XS
                    }
                    canvas {
                        style: {
                            width: Length::Px(13.0)
                            height: Length::Px(13.0)
                        }
                        painter: paint_arrow
                    }
                    text {
                        style: {
                            font_size: 11.5
                            font_weight: FontWeight::SemiBold
                            color: p.get_muted_foreground()
                        }
                        { dir_label }
                    }
                }
            }
        };
        view! {
            column {
                bind_style: card_style_fn
                role: A11yRole::Button
                a11y_label: a11y_text
                on_click: on_card_click
                { dir_row }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 14.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_foreground()
                        text_align: text_align
                        overflow: Overflow::Hidden
                        text_overflow: TextOverflow::Ellipsis
                    }
                    { title_lbl }
                }
                if !section_lbl.is_empty() {
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                            text_align: text_align
                            overflow: Overflow::Hidden
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { section_lbl }
                    }
                }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvDocPager`.
#[component]
/// Inherent implementation of [`EuvDocPager`].
impl EuvDocPager {
    /// Renders responsive Previous and Next article navigation cards.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation pager component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted pager row handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let tokens: ThemeTokens = self.get_tokens();
        let active_route: Signal<String> = self.get_active_route();
        let Self {
            prev,
            next,
            prev_label,
            next_label,
            on_navigate,
            ..
        } = self;
        let mut cards: Vec<NodeId> = Vec::with_capacity(2);
        if let Some(prev_link) = prev.as_ref() {
            cards.push(Self::mount_pager_card(
                prev_link,
                false,
                prev_label.as_str(),
                active_route,
                on_navigate.clone(),
                tokens,
            ));
        }
        if let Some(next_link) = next.as_ref() {
            cards.push(Self::mount_pager_card(
                next_link,
                true,
                next_label.as_str(),
                active_route,
                on_navigate.clone(),
                tokens,
            ));
        }
        let root: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    flex_wrap: FlexWrap::Wrap
                    align: AlignItems::Stretch
                    gap: SPACE_MD
                    padding: Edges::new(SPACE_SM, 0.0, 0.0, 0.0)
                }
            }
        };
        if !cards.is_empty() {
            ctx.append_many(root, cards.as_slice());
        }
        root
    }
}

/// Fluent builders for `EuvDocSectionGroup`.
impl EuvDocSectionGroup {
    /// Configures whether the section group starts collapsed.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source section group.
    /// - `bool` - When `true`, renders initially collapsed unless it contains the active route.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated section group.
    #[must_use]
    pub fn collapsed(mut self, is_collapsed: bool) -> Self {
        self.set_collapsed(is_collapsed);
        self
    }
}

/// Fluent builders for `EuvDocSectionNav`.
impl EuvDocSectionNav {
    /// Registers a callback invoked whenever a sidebar navigation route is selected.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source section navigation component.
    /// - `F` - Callback receiving the selected route path slice.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated section navigation component.
    #[must_use]
    pub fn on_select<F>(mut self, handler: F) -> Self
    where
        F: Fn(&str) + 'static,
    {
        self.set_on_select(Some(Rc::new(handler)));
        self
    }
}

/// Declarative `#[component]` implementation for `EuvDocSectionNav`.
#[component]
/// Inherent implementation of [`EuvDocSectionNav`].
impl EuvDocSectionNav {
    /// Renders grouped collapsible documentation sections with item count badges and reactive active route indicators.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Section navigation component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted sidebar section column handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let active_route: Signal<String> = self.get_active_route();
        let Self {
            groups, on_select, ..
        } = self;
        let init_route: String = active_route.get_untracked();
        let row_h: f32 = init_g.get_control_sm().max(DOC_NAV_ROW_MIN_HEIGHT);
        let mut group_nodes: Vec<NodeId> = Vec::with_capacity(groups.len());
        let mut group_headers: Vec<DocSectionHeaderEntry> = Vec::with_capacity(groups.len());
        let mut bound_items: Vec<(String, NodeId, NodeId, NodeId)> = Vec::new();
        for group in groups.iter() {
            let group_routes: Vec<String> = group
                .get_items()
                .iter()
                .map(|it: &EuvNavItem| it.get_path().clone())
                .collect();
            let contains_active: bool = group_routes
                .iter()
                .any(|r: &String| r.as_str() == init_route.as_str());
            let open_sig: Signal<bool> = Signal::new(contains_active || !group.get_collapsed());
            let count_text: String = group.get_items().len().to_string();
            let title_upper: String = group.get_title().to_ascii_uppercase();
            let on_toggle_group = move |_: &UiEvent| {
                let _: bool = open_sig.update(|v: &mut bool| *v = !*v);
            };
            let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
                let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                let icon: EuvIconName = if open_sig.get_untracked() {
                    EuvIconName::ChevronDown
                } else {
                    EuvIconName::ArrowRight
                };
                draw_euv_icon(icon, bounds, dl, live_p.get_muted_foreground());
            };
            let mut item_nodes: Vec<NodeId> = Vec::with_capacity(group.get_items().len());
            for item in group.get_items().iter() {
                let is_active: bool = item.get_path().as_str() == init_route.as_str();
                let path_owned: String = item.get_path().clone();
                let cb_opt: Option<MarkdownStrCallback> = on_select.clone();
                let on_pick_route = move |_: &UiEvent| {
                    let _: bool = active_route.set_if_changed(path_owned.clone());
                    if let Some(cb) = cb_opt.as_ref() {
                        cb(&path_owned);
                    }
                };
                let mut row_id: NodeId = NodeId::default();
                let mut ind_id: NodeId = NodeId::default();
                let mut lbl_id: NodeId = NodeId::default();
                let item_row: NodeId = view! {
                    row {
                        node_ref: row_id
                        style: {
                            width: Length::Percent(100.0)
                            height: Length::Px(row_h)
                            align: AlignItems::Center
                            gap: SPACE_SM
                            padding: Edges::symmetric(0.0, SPACE_SM)
                            radius: init_g.get_radius_md()
                            background: if is_active { init_p.get_primary().with_alpha(24) } else { COLOR_TRANSPARENT }
                            cursor: CursorIcon::Pointer
                            overflow: Overflow::Hidden
                        }
                        role: A11yRole::Button
                        a11y_label: item.get_label().clone()
                        on_click: on_pick_route
                        view {
                            node_ref: ind_id
                            style: {
                                width: Length::Px(3.5)
                                height: Length::Px(18.0)
                                flex_shrink: 0.0
                                radius: 99.0
                                background: if is_active { init_p.get_primary() } else { COLOR_TRANSPARENT }
                            }
                        }
                        text {
                            node_ref: lbl_id
                            style: {
                                flex_grow: 1.0
                                flex_shrink: 1.0
                                min_width: Length::Px(0.0)
                                font_size: 13.0
                                font_weight: if is_active { FontWeight::SemiBold } else { FontWeight::Medium }
                                color: if is_active { init_p.get_foreground() } else { init_p.get_muted_foreground() }
                                overflow: Overflow::Hidden
                                text_overflow: TextOverflow::Ellipsis
                            }
                            { item.get_label().as_str() }
                        }
                    }
                };
                bound_items.push((item.get_path().clone(), row_id, ind_id, lbl_id));
                item_nodes.push(item_row);
            }
            let init_open: bool = open_sig.get_untracked();
            let mut hdr_txt: NodeId = NodeId::default();
            let mut badge_box: NodeId = NodeId::default();
            let mut chev_node: NodeId = NodeId::default();
            let mut list_col: NodeId = NodeId::default();
            let group_col: NodeId = view! {
                column {
                    style: {
                        width: Length::Percent(100.0)
                        gap: 2.0
                        padding: Edges::new(SPACE_XS, 0.0, SPACE_XS, 0.0)
                    }
                    row {
                        style: {
                            width: Length::Percent(100.0)
                            padding: Edges::symmetric(4.0, SPACE_SM)
                            justify: JustifyContent::SpaceBetween
                            align: AlignItems::Center
                            gap: SPACE_XS
                            radius: init_g.get_radius_sm()
                            cursor: CursorIcon::Pointer
                            overflow: Overflow::Hidden
                        }
                        role: A11yRole::Button
                        a11y_label: group.get_title().clone()
                        on_click: on_toggle_group
                        row {
                            style: {
                                flex_grow: 1.0
                                flex_shrink: 1.0
                                min_width: Length::Px(0.0)
                                align: AlignItems::Center
                                gap: SPACE_XS
                                overflow: Overflow::Hidden
                            }
                            canvas {
                                node_ref: chev_node
                                style: {
                                    width: Length::Px(12.0)
                                    height: Length::Px(12.0)
                                    flex_shrink: 0.0
                                }
                                painter: paint_chev
                            }
                            text {
                                node_ref: hdr_txt
                                style: {
                                    flex_grow: 1.0
                                    flex_shrink: 1.0
                                    min_width: Length::Px(0.0)
                                    font_size: 11.0
                                    font_weight: FontWeight::Bold
                                    color: init_p.get_muted_foreground()
                                    overflow: Overflow::Hidden
                                    text_overflow: TextOverflow::Ellipsis
                                }
                                { title_upper }
                            }
                        }
                        row {
                            node_ref: badge_box
                            style: {
                                flex_shrink: 0.0
                                padding: Edges::symmetric(1.0, 6.0)
                                radius: 99.0
                                background: init_p.get_muted()
                                border: (1.0, init_p.get_border())
                            }
                            text {
                                style: {
                                    font_size: 10.5
                                    font_weight: FontWeight::SemiBold
                                    color: init_p.get_muted_foreground()
                                }
                                { count_text }
                            }
                        }
                    }
                    column {
                        node_ref: list_col
                        style: {
                            display: if init_open { Display::Flex } else { Display::None }
                            width: Length::Percent(100.0)
                            gap: 2.0
                        }
                        ..item_nodes
                    }
                }
            };
            group_headers.push(DocSectionHeaderEntry {
                hdr_id: hdr_txt,
                badge_id: badge_box,
                chev_id: chev_node,
                list_id: list_col,
                open_sig,
                routes: group_routes,
            });
            group_nodes.push(group_col);
        }
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_XS
                }
            }
        };
        if !group_nodes.is_empty() {
            ctx.append_many(root, group_nodes.as_slice());
        }
        let scene: SceneHandle = ctx.get_scene().clone();
        let scene_eff: SceneHandle = scene.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            for entry in group_headers.iter() {
                let chev_id: NodeId = entry.chev_id;
                let list_id: NodeId = entry.list_id;
                let open_sig: Signal<bool> = entry.open_sig;
                let sc: SceneHandle = scene_eff.clone();
                let _: Effect = Effect::new(move || {
                    let is_open: bool = open_sig.get();
                    sc.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(n) = tree.get_node_mut(list_id) {
                                n.get_mut_style().get_mut_layout().set_display(if is_open {
                                    Display::Flex
                                } else {
                                    Display::None
                                });
                                let dirty_flags: u16 =
                                    (DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT) | DIRTY_PAINT;
                                tree.mark_dirty(list_id, dirty_flags);
                            }
                            tree.mark_dirty(chev_id, DIRTY_PAINT);
                        },
                        (),
                    );
                });
            }
            let mut prev_tok: ThemeTokens = init_tok;
            let mut prev_route: String = init_route;
            Effect::new(move || {
                let next_route: String = active_route.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let theme_changed: bool = live_tok != prev_tok;
                if !theme_changed && next_route == prev_route {
                    return;
                }
                prev_tok = live_tok;
                prev_route = next_route.clone();
                for entry in group_headers.iter() {
                    if entry
                        .routes
                        .iter()
                        .any(|r: &String| r.as_str() == next_route.as_str())
                    {
                        let _: bool = entry.open_sig.set_if_changed(true);
                    }
                }
                let p: ThemePalette = live_tok.get_palette();
                let g: ThemeGeometry = live_tok.get_geometry();
                let active_bg: Color = p.get_primary().with_alpha(24);
                let active_ind: Color = p.get_primary();
                let fg: Color = p.get_foreground();
                let muted: Color = p.get_muted_foreground();
                let next_h: Length = Length::Px(g.get_control_sm().max(DOC_NAV_ROW_MIN_HEIGHT));
                let next_rad: CornerRadius = CornerRadius::all(g.get_radius_md().max(0.0));
                scene_eff.with_write(
                    |tree: &mut SceneTree| {
                        if theme_changed {
                            for entry in group_headers.iter() {
                                let hdr_id: NodeId = entry.hdr_id;
                                let badge_id: NodeId = entry.badge_id;
                                let chev_id: NodeId = entry.chev_id;
                                if let Some(n) = tree.get_node_mut(hdr_id) {
                                    n.get_mut_style().get_mut_text().set_color(muted);
                                    tree.mark_dirty(hdr_id, DIRTY_PAINT);
                                }
                                if let Some(n) = tree.get_node_mut(badge_id) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(p.get_muted()))
                                        .set_border(Border::new(1.0, p.get_border()));
                                    tree.mark_dirty(badge_id, DIRTY_PAINT);
                                }
                                tree.mark_dirty(chev_id, DIRTY_PAINT);
                            }
                        }
                        for (path, row_id, ind_id, lbl_id) in bound_items.iter() {
                            let is_cur: bool = path.as_str() == next_route.as_str();
                            if let Some(n) = tree.get_node_mut(*row_id) {
                                let st: &mut Style = n.get_mut_style();
                                if theme_changed {
                                    st.get_mut_layout().set_height(next_h);
                                    st.get_mut_paint().set_radius(next_rad);
                                }
                                st.get_mut_paint().set_background(Some(if is_cur {
                                    active_bg
                                } else {
                                    COLOR_TRANSPARENT
                                }));
                                tree.mark_dirty(*row_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(*ind_id) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(if is_cur {
                                        active_ind
                                    } else {
                                        COLOR_TRANSPARENT
                                    }));
                                tree.mark_dirty(*ind_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(*lbl_id) {
                                n.get_mut_style()
                                    .get_mut_text()
                                    .set_weight(if is_cur {
                                        FontWeight::SemiBold
                                    } else {
                                        FontWeight::Medium
                                    })
                                    .set_color(if is_cur { fg } else { muted });
                                tree.mark_dirty(*lbl_id, DIRTY_TEXT | DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        scene.with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent builders for `EuvDocMetaBar`.
impl EuvDocMetaBar {
    /// Sets an optional last-updated label displayed as a metadata tag.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source metadata bar.
    /// - `S` - Updated date or label convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metadata bar.
    #[must_use]
    pub fn updated<S>(mut self, updated: S) -> Self
    where
        S: Into<String>,
    {
        self.set_updated(updated.into());
        self
    }

    /// Sets an optional source file or route metadata label displayed as a tag.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source metadata bar.
    /// - `S` - Source path label convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metadata bar.
    #[must_use]
    pub fn source_path<S>(mut self, source_path: S) -> Self
    where
        S: Into<String>,
    {
        self.set_source_path(source_path.into());
        self
    }
}

/// Declarative `#[component]` implementation for `EuvDocMetaBar`.
#[component]
/// Inherent implementation of [`EuvDocMetaBar`].
impl EuvDocMetaBar {
    /// Renders a wrapping documentation metadata strip composed from `EuvBadge` and `EuvTag`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation metadata bar reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted metadata bar row handle.
    fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let mins: usize = self.get_reading_minutes().max(1);
        let words: usize = self.get_word_count();
        let Self {
            section,
            updated,
            source_path,
            ..
        } = self;
        let read_tag: String = format!("{mins} {DOC_META_MIN_READ_SUFFIX}");
        let words_tag: String = format!("{words} {DOC_META_WORDS_SUFFIX}");
        let has_updated: bool = !updated.trim().is_empty();
        let updated_tag: String = format!("{DOC_META_UPDATED_PREFIX} {}", updated.trim());
        let has_source: bool = !source_path.trim().is_empty();
        view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    flex_wrap: FlexWrap::Wrap
                    align: AlignItems::Center
                    gap: SPACE_SM
                }
                if !section.trim().is_empty() {
                    EuvBadge {
                        label: section.clone()
                        tone: EuvTone::Primary
                        tokens: tokens
                    }
                }
                EuvTag {
                    label: read_tag
                    tone: EuvTone::Neutral
                    tokens: tokens
                }
                if words > 0 {
                    EuvTag {
                        label: words_tag
                        tone: EuvTone::Neutral
                        tokens: tokens
                    }
                }
                if has_updated {
                    EuvTag {
                        label: updated_tag
                        tone: EuvTone::Success
                        tokens: tokens
                    }
                }
                if has_source {
                    EuvTag {
                        label: source_path.clone()
                        tone: EuvTone::Neutral
                        tokens: tokens
                    }
                }
            }
        }
    }
}
