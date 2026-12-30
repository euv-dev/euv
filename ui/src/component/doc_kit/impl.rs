use super::*;

/// Fluent builders and theme helpers for `EuvDocToc`.
impl EuvDocToc {
    /// Sets a custom heading title displayed above the table-of-contents list.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source table-of-contents component.
    /// - `TextValue` - Heading title convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated table-of-contents component.
    #[must_use]
    pub fn title<TextValue>(mut self, title: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_title(title.into());
        self
    }

    /// Registers a callback invoked with the clicked heading anchor slug.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source table-of-contents component.
    /// - `CallbackFn` - Selection callback receiving the heading slug slice.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated table-of-contents component.
    #[must_use]
    pub fn on_select<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_select(Some(Rc::new(handler)));
        self
    }

    /// Resolves `(row_bg, bar_bg, label_fg)` for a documentation TOC row state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this heading matches the active slug.
    /// - `bool` - Whether the pointer is currently hovering this row.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color)` - Paired row background, rail indicator fill, and readable label color.
    #[must_use]
    pub fn row_colors(palette: ThemePalette, active: bool, hovered: bool) -> (Color, Color, Color) {
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::NavItem, active, hovered, false);
        let rail_color: Color = if active {
            surface.get_border()
        } else {
            palette.get_border()
        };
        (surface.get_bg(), rail_color, surface.get_fg())
    }
}

/// Component rendering implementation for [`EuvDocToc`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let active_slug: Signal<String> = self.get_active_slug();
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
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
        let outer_radius: f32 = init_g.get_radius_lg();
        let row_radius: f32 = concentric_radius(outer_radius, CONTROL_INSET);
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = parts.root_override(self.get_style());
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_item_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let ind_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let mut bound_rows: Vec<(NodeId, NodeId, NodeId)> = Vec::with_capacity(items.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(items.len() * 3 + 2);
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(items.len());
        let mut header_txt_node: NodeId = NodeId::default();
        for (idx, item) in items.iter().enumerate() {
            let depth_steps: u8 = item.get_level().saturating_sub(2).min(4);
            let indent: f32 = (depth_steps as f32) * DOC_TOC_INDENT_STEP;
            let is_active: bool = !init_slug.is_empty() && init_slug == *item.get_slug();
            let (init_row_bg, init_bar_bg, init_lbl_fg): (Color, Color, Color) =
                Self::row_colors(init_p, is_active, false);
            let slug_owned: String = item.get_slug().clone();
            let cb_opt: Option<MarkdownStrCallback> = on_select.clone();
            let on_pick = move |_: &Event| {
                let _: bool = active_slug.set_if_changed(slug_owned.clone());
                if let Some(callback_fn) = cb_opt.as_ref() {
                    callback_fn(&slug_owned);
                }
            };
            let on_enter = move |_: &Event| {
                let _: bool = hovered_idx.set_if_changed(Some(idx));
            };
            let on_leave = move |_: &Event| {
                if hovered_idx.get_untracked() == Some(idx) {
                    let _: bool = hovered_idx.set_if_changed(None);
                }
            };
            let mut row_id: NodeId = NodeId::default();
            let mut bar_id: NodeId = NodeId::default();
            let mut lbl_id: NodeId = NodeId::default();
            let init_row_ov: Option<Style> = if is_active {
                EuvPartStyles::combine_optional(item_ov, active_item_ov)
            } else {
                item_ov
            };
            let row_eighth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Min(Length::Number(30.0))
                Space::Padding(Edges::new(5.0, SPACE_SM, 5.0, SPACE_XS + indent))
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Radius(Length::Number(row_radius))
                Paint::Background(init_row_bg)
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(init_row_ov);
            let view_fifth_style: Style = style! {
                Width::Size(Length::Number(2.5))
                Height::Size(Length::Number(14.0))
                Flex::AlignSelf(AlignSelf::Center)
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(init_bar_bg)
            }
            .with_overrides(ind_ov);
            let text_eighth_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Flex::AlignSelf(AlignSelf::Center)
                Text::Size(Length::Number(12.5))
                Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Normal })
                Text::Color(init_lbl_fg)
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            }
            .with_overrides(label_ov);
            let item_node: NodeId = view! {
                row {
                    node_ref: row_id
                    style: row_eighth_style
                    role: A11yRole::Button
                    a11y_label: item.get_title().clone()
                    on_click: on_pick
                    on_pointer_enter: on_enter
                    on_pointer_leave: on_leave
                    view {
                        node_ref: bar_id
                        style: view_fifth_style
                    }
                    text {
                        node_ref: lbl_id
                        style: text_eighth_style
                        { item.get_title().as_str() }
                    }
                }
            };
            owned_nodes.push(row_id);
            owned_nodes.push(bar_id);
            owned_nodes.push(lbl_id);
            bound_rows.push((row_id, bar_id, lbl_id));
            row_nodes.push(item_node);
        }
        let column_fifth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(init_p.get_card())
            Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
            Paint::Radius(Length::Number(outer_radius))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(root_ov);
        let text_seventh_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(init_p.get_muted_foreground())
        }
        .with_overrides(title_ov);
        let root: NodeId = view! {
            column {
                style: column_fifth_style
                text {
                    node_ref: header_txt_node
                    style: text_seventh_style
                    { heading_label }
                }
            }
        };
        owned_nodes.push(root);
        owned_nodes.push(header_txt_node);
        if !row_nodes.is_empty() {
            ctx.append_many(root, row_nodes.as_slice());
        }
        let scene: SceneHandle = ctx.get_scene().clone();
        let scene_eff: SceneHandle = scene.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let mut prev_tok: ThemeTokens = init_tok;
            let mut prev_slug: String = init_slug;
            let mut prev_hover: Option<usize> = None;
            Effect::new(move || {
                let next_slug: String = active_slug.get();
                let next_hover: Option<usize> = hovered_idx.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let theme_changed: bool = live_tok != prev_tok;
                if !theme_changed && next_slug == prev_slug && next_hover == prev_hover {
                    return;
                }
                prev_tok = live_tok;
                prev_slug = next_slug.clone();
                prev_hover = next_hover;
                let theme_palette: ThemePalette = live_tok.get_palette();
                let geometry: ThemeGeometry = live_tok.get_geometry();
                let muted: Color = theme_palette.get_muted_foreground();
                scene_eff.with_write(
                    |tree: &mut SceneTree| {
                        if theme_changed {
                            if let Some(item_count) = tree.get_node_mut(root) {
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint
                                    .set_background(Some(theme_palette.get_card()))
                                    .set_border(Border::new(
                                        geometry.get_border_width(),
                                        theme_palette.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(paint, root_ov);
                                tree.mark_dirty(root, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(header_txt_node) {
                                let text: &mut TextStyle =
                                    node_entry.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text.set_color(muted);
                                EuvPartStyles::reapply_text_overrides(text, title_ov);
                                tree.mark_dirty(header_txt_node, DIRTY_PAINT);
                            }
                        }
                        for (idx, &(row_id, bar_id, lbl_id)) in bound_rows.iter().enumerate() {
                            let is_cur: bool = slugs.get(idx).is_some_and(|text_value: &String| {
                                !next_slug.is_empty() && text_value == &next_slug
                            });
                            let is_hov: bool = !is_cur && next_hover == Some(idx);
                            let (row_bg, bar_bg, lbl_fg): (Color, Color, Color) =
                                Self::row_colors(theme_palette, is_cur, is_hov);
                            let state_row_ov: Option<Style> = EuvPartStyles::combine_optional(
                                item_ov,
                                if is_cur {
                                    active_item_ov
                                } else if is_hov {
                                    hover_item_ov
                                } else {
                                    None
                                },
                            );
                            if let Some(normal_vec) = tree.get_node_mut(row_id) {
                                let paint: &mut PaintStyle =
                                    normal_vec.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(row_bg));
                                EuvPartStyles::reapply_paint_overrides(paint, state_row_ov);
                                tree.mark_dirty(row_id, DIRTY_PAINT);
                            }
                            if let Some(total_len) = tree.get_node_mut(bar_id) {
                                let paint: &mut PaintStyle =
                                    total_len.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(bar_bg));
                                EuvPartStyles::reapply_paint_overrides(paint, ind_ov);
                                tree.mark_dirty(bar_id, DIRTY_PAINT);
                            }
                            if let Some(item_count_primary) = tree.get_node_mut(lbl_id) {
                                let text: &mut TextStyle =
                                    item_count_primary.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text
                                    .set_weight(if is_cur {
                                        FontWeight::SemiBold
                                    } else {
                                        FontWeight::Normal
                                    })
                                    .set_color(lbl_fg);
                                EuvPartStyles::reapply_text_overrides(text, label_ov);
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
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent builders and theme helpers for `EuvDocPager`.
impl EuvDocPager {
    /// Overrides the localized label displayed above the previous-page card.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source documentation pager.
    /// - `TextValue` - Localized previous-page label.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated documentation pager.
    #[must_use]
    pub fn prev_label<TextValue>(mut self, label: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_prev_label(label.into());
        self
    }

    /// Overrides the localized label displayed above the next-page card.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source documentation pager.
    /// - `TextValue` - Localized next-page label.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated documentation pager.
    #[must_use]
    pub fn next_label<TextValue>(mut self, label: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_next_label(label.into());
        self
    }

    /// Registers a callback invoked with the target route when Previous or Next is clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source documentation pager.
    /// - `CallbackFn` - Navigation callback receiving the destination route slice.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated documentation pager.
    #[must_use]
    pub fn on_navigate<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_navigate(Some(Rc::new(handler)));
        self
    }

    /// Overrides the viewport width breakpoint (in logical pixels) below which pager cards stack vertically.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source documentation pager.
    /// - `f32` - Minimum viewport width in logical pixels for the side-by-side 2-column layout.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated documentation pager.
    #[must_use]
    pub fn stack_breakpoint(mut self, breakpoint: f32) -> Self {
        self.set_stack_breakpoint(Some(breakpoint));
        self
    }

    /// Resolves `(card_bg, border_color, title_fg, meta_fg)` for a documentation pager card.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the pointer is currently hovering the pager card.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color, Color)` - Paired card background, border color, readable title color, and muted caption color.
    #[must_use]
    pub fn card_colors(palette: ThemePalette, hovered: bool) -> (Color, Color, Color, Color) {
        let idle_card_bg: Color = palette.surface(SurfaceRole::Card).get_bg();
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::OutlineSurface, false, hovered, false);
        let meta_fg: Color =
            palette.readable_foreground_with(palette.get_muted_foreground(), idle_card_bg);
        (
            surface.get_bg(),
            surface.get_border(),
            surface.get_fg(),
            meta_fg,
        )
    }

    /// Mounts one directional pager card (`Previous` or `Next`) with compact height, vector arrow, and route handler.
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
        let ctx: Context = Context::current();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let hovered: Signal<bool> = Signal::new(false);
        let (init_bg, init_border, init_title_fg, init_meta_fg): (Color, Color, Color, Color) =
            Self::card_colors(theme_palette, false);
        let target_route: String = link.get_route().clone();
        let on_card_click = move |_: &Event| {
            let _: bool = active_route.set_if_changed(target_route.clone());
            if let Some(callback_fn) = on_navigate.as_ref() {
                callback_fn(&target_route);
            }
        };
        let on_card_enter = move |_: &Event| {
            let _: bool = hovered.set_if_changed(true);
        };
        let on_card_leave = move |_: &Event| {
            let _: bool = hovered.set_if_changed(false);
        };
        let arrow_icon: EuvIconName = if is_next {
            EuvIconName::ArrowRight
        } else {
            EuvIconName::ArrowLeft
        };
        let paint_arrow = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            draw_euv_icon(arrow_icon, bounds, display_list, live_p.get_primary());
        };
        let dir_label: &str = if !custom_label.trim().is_empty() {
            custom_label.trim()
        } else if is_next {
            DOC_PAGER_NEXT_LABEL
        } else {
            DOC_PAGER_PREV_LABEL
        };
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
        let mut dir_txt_id: NodeId = NodeId::default();
        let mut arrow_id: NodeId = NodeId::default();
        let mut title_txt_id: NodeId = NodeId::default();
        let dir_row: NodeId = if is_next {
            let row_seventh_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(15.0))
                Flex::JustifyContent(header_justify)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let text_sixth_style: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Height::Size(Length::Number(15.0))
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(init_meta_fg)
            };
            let canvas_tertiary_style: Style = style! {
                Width::Size(Length::Number(12.0))
                Height::Size(Length::Number(12.0))
                Flex::Shrink(FlexFactor::None)
            };
            view! {
                row {
                    style: row_seventh_style
                    text {
                        node_ref: dir_txt_id
                        style: text_sixth_style
                        { dir_label }
                    }
                    canvas {
                        node_ref: arrow_id
                        style: canvas_tertiary_style
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_arrow
                    }
                }
            }
        } else {
            let row_sixth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(15.0))
                Flex::JustifyContent(header_justify)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let canvas_secondary_style: Style = style! {
                Width::Size(Length::Number(12.0))
                Height::Size(Length::Number(12.0))
                Flex::Shrink(FlexFactor::None)
            };
            let text_fifth_style: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Height::Size(Length::Number(15.0))
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(init_meta_fg)
            };
            view! {
                row {
                    style: row_sixth_style
                    canvas {
                        node_ref: arrow_id
                        style: canvas_secondary_style
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_arrow
                    }
                    text {
                        node_ref: dir_txt_id
                        style: text_fifth_style
                        { dir_label }
                    }
                }
            }
        };
        let column_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(56.0))
            Width::Min(Length::Number(0.0))
            Space::Padding(Edges::symmetric(DOC_PAGER_PAD_V, DOC_PAGER_PAD_H))
            Space::Gap(Length::Number(DOC_PAGER_INNER_GAP))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(align_items)
            Paint::Background(init_bg)
            Paint::Border(Border::new(geometry.get_border_width(), init_border))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let text_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(20.0))
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(init_title_fg)
            Text::Align(text_align)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let card_node: NodeId = view! {
            column {
                style: column_quaternary_style
                role: A11yRole::Button
                a11y_label: a11y_text
                on_click: on_card_click
                on_pointer_enter: on_card_enter
                on_pointer_leave: on_card_leave
                { dir_row }
                text {
                    node_ref: title_txt_id
                    style: text_quaternary_style
                    { title_lbl }
                }
            }
        };
        let scene: SceneHandle = ctx.get_scene().clone();
        let scene_eff: SceneHandle = scene.clone();
        let prev_state: Cell<(bool, ThemeKey)> = Cell::new((false, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let is_hov: bool = hovered.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_hov, old_key): (bool, ThemeKey) =
                    prev_state.replace((is_hov, live_tok.key()));
                if old_hov == is_hov && old_key == live_tok.key() {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                let border_width: f32 = live_tok.get_geometry().get_border_width();
                let (bg, border, title_fg, meta_fg): (Color, Color, Color, Color) =
                    Self::card_colors(live_p, is_hov);
                scene_eff.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(card_node) {
                            item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(bg))
                                .set_border(Border::new(border_width, border));
                            tree.mark_dirty(card_node, DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(dir_txt_id) {
                            node_entry.get_mut_style().get_mut_text().set_color(meta_fg);
                            tree.mark_dirty(dir_txt_id, DIRTY_PAINT);
                        }
                        if let Some(normal_vec) = tree.get_node_mut(title_txt_id) {
                            normal_vec
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(title_fg);
                            tree.mark_dirty(title_txt_id, DIRTY_PAINT);
                        }
                        tree.mark_dirty(arrow_id, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        scene.with_write(
            |tree: &mut SceneTree| {
                let owned: [NodeId; 4] = [card_node, dir_txt_id, arrow_id, title_txt_id];
                mark_theme_owned(tree, &owned);
                tree.attach_scope(card_node, scope);
            },
            (),
        );
        card_node
    }
}

/// Component rendering implementation for [`EuvDocPager`].
impl EuvDocPager {
    /// Renders responsive Previous and Next article navigation cards splitting width 50%/50% on wide viewports (`>= 640px`) and stacking cleanly on narrow screens.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Documentation pager component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted pager container handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let tokens: ThemeTokens = self.get_tokens();
        let active_route: Signal<String> = self.get_active_route();
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let breakpoint: f32 = self
            .get_stack_breakpoint()
            .unwrap_or(DOC_PAGER_WIDE_BREAKPOINT);
        let init_wide: bool = vp_sig.get_untracked().get_width() >= breakpoint;
        let Self {
            prev,
            next,
            prev_label,
            next_label,
            on_navigate,
            ..
        } = self;
        let has_any: bool = prev.is_some() || next.is_some();
        if !has_any {
            let view_quaternary_style: Style = style! {
                Layout::Display(Display::None)
                Width::Size(Length::Percent(100.0))
            };
            return view! {
                view {
                    style: view_quaternary_style
                }
            };
        }
        let mut spacer_slots: Vec<NodeId> = Vec::with_capacity(1);
        let left_slot: NodeId = if let Some(prev_link) = prev.as_ref() {
            Self::mount_pager_card(
                prev_link,
                false,
                prev_label.as_str(),
                active_route,
                on_navigate.clone(),
                tokens,
            )
        } else {
            let view_tertiary_style: Style = style! {
                Layout::Display(if init_wide { Display::Flex } else { Display::None })
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Interact::PointerEvents(PointerEvents::None)
            };
            let spacer: NodeId = view! {
                view {
                    style: view_tertiary_style
                }
            };
            spacer_slots.push(spacer);
            spacer
        };
        let right_slot: NodeId = if let Some(next_link) = next.as_ref() {
            Self::mount_pager_card(
                next_link,
                true,
                next_label.as_str(),
                active_route,
                on_navigate.clone(),
                tokens,
            )
        } else {
            let view_secondary_style: Style = style! {
                Layout::Display(if init_wide { Display::Flex } else { Display::None })
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Interact::PointerEvents(PointerEvents::None)
            };
            let spacer: NodeId = view! {
                view {
                    style: view_secondary_style
                }
            };
            spacer_slots.push(spacer);
            spacer
        };
        let grid_style: Style = self.get_parts().apply_root(
            style! {
                Layout::GridColumns(GridTracks::Count(if init_wide { 2 } else { 1 }))
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(if init_wide { SPACE_MD } else { SPACE_SM }))
                Space::Padding(Edges::new(SPACE_SM, 0.0, 0.0, 0.0))
            },
            self.get_style(),
        );
        let item_ov: Option<Style> = self.get_parts().get(EuvUiPart::Item);
        if item_ov.is_some() {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    EuvPartStyles::apply_override_to_tree_node(tree, left_slot, item_ov);
                    EuvPartStyles::apply_override_to_tree_node(tree, right_slot, item_ov);
                },
                (),
            );
        }
        let root: NodeId = view! {
            grid {
                style: grid_style
            }
        };
        ctx.append_many(root, &[left_slot, right_slot]);
        let scene: SceneHandle = ctx.get_scene().clone();
        let scene_eff: SceneHandle = scene.clone();
        let prev_wide: Cell<bool> = Cell::new(init_wide);
        let (bp_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let is_wide: bool = vp_sig.get().get_width() >= breakpoint;
                let was_wide: bool = prev_wide.replace(is_wide);
                if is_wide == was_wide {
                    return;
                }
                scene_eff.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(item_count) = tree.get_node_mut(root) {
                            let lay: &mut LayoutStyle = item_count.get_mut_style().get_mut_layout();
                            let next_gap: f32 = if is_wide { SPACE_MD } else { SPACE_SM };
                            lay.set_grid_columns(if is_wide { 2 } else { 1 });
                            lay.set_row_gap(next_gap);
                            lay.set_column_gap(next_gap);
                            tree.mark_dirty(root, dirty_l | DIRTY_PAINT);
                        }
                        for &spacer_id in spacer_slots.iter() {
                            if let Some(node_entry) = tree.get_node_mut(spacer_id) {
                                node_entry.get_mut_style().get_mut_layout().set_display(
                                    if is_wide {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    },
                                );
                                tree.mark_dirty(spacer_id, dirty_l | DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        scene.with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, bp_scope);
            },
            (),
        );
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

/// Fluent builders and theme helpers for `EuvDocSectionNav`.
impl EuvDocSectionNav {
    /// Registers a callback invoked whenever a sidebar navigation route is selected.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source section navigation component.
    /// - `CallbackFn` - Callback receiving the selected route path slice.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated section navigation component.
    #[must_use]
    pub fn on_select<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_select(Some(Rc::new(handler)));
        self
    }

    /// Resolves `(row_bg, indicator_bg, label_fg)` for a documentation section nav item.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this item matches the active route.
    /// - `bool` - Whether the pointer is currently hovering this item.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color)` - Paired row background, indicator fill, and readable label color.
    #[must_use]
    pub fn item_colors(
        palette: ThemePalette,
        active: bool,
        hovered: bool,
    ) -> (Color, Color, Color) {
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::NavItem, active, hovered, false);
        let indicator_color: Color = if active {
            surface.get_border()
        } else {
            COLOR_TRANSPARENT
        };
        (surface.get_bg(), indicator_color, surface.get_fg())
    }
}

/// Component rendering implementation for [`EuvDocSectionNav`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let active_route: Signal<String> = self.get_active_route();
        let hovered_item: Signal<Option<usize>> = Signal::new(None);
        let Self {
            groups, on_select, ..
        } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let group_ov: Option<Style> = parts.get(EuvUiPart::Group);
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let badge_ov: Option<Style> = parts.get(EuvUiPart::Badge);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_item_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let ind_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let init_route: String = active_route.get_untracked();
        let row_h: f32 = init_g.get_control_sm().max(DOC_NAV_ROW_MIN_HEIGHT);
        let init_badge_fg: Color =
            init_p.readable_foreground_with(init_p.get_muted_foreground(), init_p.get_muted());
        let mut group_nodes: Vec<NodeId> = Vec::with_capacity(groups.len());
        let mut group_headers: Vec<DocSectionHeaderEntry> = Vec::with_capacity(groups.len());
        let mut bound_items: Vec<(String, NodeId, NodeId, NodeId)> = Vec::new();
        let mut owned_nodes: Vec<NodeId> = Vec::new();
        for group in groups.iter() {
            let group_routes: Vec<String> = group
                .get_items()
                .iter()
                .map(|it: &EuvNavItem| it.get_path().clone())
                .collect();
            let contains_active: bool = group_routes
                .iter()
                .any(|text_value: &String| text_value.as_str() == init_route.as_str());
            let open_sig: Signal<bool> = Signal::new(contains_active || !group.get_collapsed());
            let count_text: String = group.get_items().len().to_string();
            let title_upper: String = group.get_title().to_ascii_uppercase();
            let on_toggle_group = move |_: &Event| {
                let _: bool = open_sig.set(!open_sig.get_untracked());
            };
            let paint_chev = move |bounds: Rect, display_list: &mut DisplayList| {
                let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                let icon: EuvIconName = if open_sig.get_untracked() {
                    EuvIconName::ChevronDown
                } else {
                    EuvIconName::ArrowRight
                };
                draw_euv_icon(icon, bounds, display_list, live_p.get_muted_foreground());
            };
            let mut item_nodes: Vec<NodeId> = Vec::with_capacity(group.get_items().len());
            for item in group.get_items().iter() {
                let item_idx: usize = bound_items.len();
                let is_active: bool = item.get_path().as_str() == init_route.as_str();
                let (init_row_bg, init_ind_bg, init_lbl_fg): (Color, Color, Color) =
                    Self::item_colors(init_p, is_active, false);
                let path_owned: String = item.get_path().clone();
                let cb_opt: Option<MarkdownStrCallback> = on_select.clone();
                let on_pick_route = move |_: &Event| {
                    let _: bool = active_route.set_if_changed(path_owned.clone());
                    if let Some(callback_fn) = cb_opt.as_ref() {
                        callback_fn(&path_owned);
                    }
                };
                let on_enter_item = move |_: &Event| {
                    let _: bool = hovered_item.set_if_changed(Some(item_idx));
                };
                let on_leave_item = move |_: &Event| {
                    if hovered_item.get_untracked() == Some(item_idx) {
                        let _: bool = hovered_item.set_if_changed(None);
                    }
                };
                let mut row_id: NodeId = NodeId::default();
                let mut ind_id: NodeId = NodeId::default();
                let mut lbl_id: NodeId = NodeId::default();
                let init_row_ov: Option<Style> = if is_active {
                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                } else {
                    item_ov
                };
                let row_fifth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(row_h))
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                    Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                    Paint::Radius(Length::Number(init_g.get_radius_md()))
                    Paint::Background(init_row_bg)
                    Interact::Cursor(CursorIcon::Pointer)
                    Layout::Overflow(Overflow::Hidden)
                }
                .with_overrides(init_row_ov);
                let view_style: Style = style! {
                    Width::Size(Length::Number(3.5))
                    Height::Size(Length::Number(18.0))
                    Flex::Shrink(FlexFactor::None)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(init_ind_bg)
                }
                .with_overrides(ind_ov);
                let text_tertiary_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(13.0))
                    Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Medium })
                    Text::Color(init_lbl_fg)
                    Layout::Overflow(Overflow::Hidden)
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(label_ov);
                let item_row: NodeId = view! {
                    row {
                        node_ref: row_id
                        style: row_fifth_style
                        role: A11yRole::Button
                        a11y_label: item.get_label().clone()
                        on_click: on_pick_route
                        on_pointer_enter: on_enter_item
                        on_pointer_leave: on_leave_item
                        view {
                            node_ref: ind_id
                            style: view_style
                        }
                        text {
                            node_ref: lbl_id
                            style: text_tertiary_style
                            { item.get_label().as_str() }
                        }
                    }
                };
                owned_nodes.push(row_id);
                owned_nodes.push(ind_id);
                owned_nodes.push(lbl_id);
                bound_items.push((item.get_path().clone(), row_id, ind_id, lbl_id));
                item_nodes.push(item_row);
            }
            let init_open: bool = open_sig.get_untracked();
            let mut hdr_txt: NodeId = NodeId::default();
            let mut badge_box: NodeId = NodeId::default();
            let mut badge_txt: NodeId = NodeId::default();
            let mut chev_node: NodeId = NodeId::default();
            let mut list_col: NodeId = NodeId::default();
            let column_secondary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(2.0))
                Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, 0.0))
            }
            .with_overrides(group_ov);
            let row_secondary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(4.0, SPACE_SM))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Radius(Length::Number(init_g.get_radius_sm()))
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(header_ov);
            let row_tertiary_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Layout::Overflow(Overflow::Hidden)
            };
            let canvas_style: Style = style! {
                Width::Size(Length::Number(12.0))
                Height::Size(Length::Number(12.0))
                Flex::Shrink(FlexFactor::None)
            };
            let text_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(init_p.get_muted_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            }
            .with_overrides(title_ov);
            let row_quaternary_style: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(1.0, 6.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(init_p.get_muted())
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(badge_ov);
            let text_secondary_style: Style = style! {
                Text::Size(Length::Number(10.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(init_badge_fg)
            };
            let column_tertiary_style: Style = style! {
                Layout::Display(if init_open { Display::Flex } else { Display::None })
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(2.0))
            };
            let group_col: NodeId = view! {
                column {
                    style: column_secondary_style
                    row {
                        style: row_secondary_style
                        role: A11yRole::Button
                        a11y_label: group.get_title().clone()
                        on_click: on_toggle_group
                        row {
                            style: row_tertiary_style
                            canvas {
                                node_ref: chev_node
                                style: canvas_style
                                painter: paint_chev
                            }
                            text {
                                node_ref: hdr_txt
                                style: text_style
                                { title_upper }
                            }
                        }
                        row {
                            node_ref: badge_box
                            style: row_quaternary_style
                            text {
                                node_ref: badge_txt
                                style: text_secondary_style
                                { count_text }
                            }
                        }
                    }
                    column {
                        node_ref: list_col
                        style: column_tertiary_style
                        ..item_nodes
                    }
                }
            };
            owned_nodes.push(hdr_txt);
            owned_nodes.push(badge_box);
            owned_nodes.push(badge_txt);
            owned_nodes.push(chev_node);
            group_headers.push(DocSectionHeaderEntry {
                hdr_id: hdr_txt,
                badge_id: badge_box,
                badge_txt_id: badge_txt,
                chev_id: chev_node,
                list_id: list_col,
                open_sig,
                routes: group_routes,
            });
            group_nodes.push(group_col);
        }
        let column_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            column {
                style: column_style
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
                let scale_factor: SceneHandle = scene_eff.clone();
                let _: Effect = Effect::new(move || {
                    let is_open: bool = open_sig.get();
                    scale_factor.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(item_count) = tree.get_node_mut(list_id) {
                                item_count.get_mut_style().get_mut_layout().set_display(
                                    if is_open {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    },
                                );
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
            let mut prev_hover: Option<usize> = None;
            Effect::new(move || {
                let next_route: String = active_route.get();
                let next_hover: Option<usize> = hovered_item.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let theme_changed: bool = live_tok != prev_tok;
                if !theme_changed && next_route == prev_route && next_hover == prev_hover {
                    return;
                }
                let route_changed: bool = next_route != prev_route;
                prev_tok = live_tok;
                prev_route = next_route.clone();
                prev_hover = next_hover;
                if route_changed {
                    for entry in group_headers.iter() {
                        if entry
                            .routes
                            .iter()
                            .any(|label_str: &String| label_str.as_str() == next_route.as_str())
                        {
                            let _: bool = entry.open_sig.set_if_changed(true);
                        }
                    }
                }
                let theme_palette: ThemePalette = live_tok.get_palette();
                let border_width: f32 = live_tok.get_geometry().get_border_width();
                let muted: Color = theme_palette.get_muted_foreground();
                let badge_fg: Color =
                    theme_palette.readable_foreground_with(muted, theme_palette.get_muted());
                scene_eff.with_write(
                    |tree: &mut SceneTree| {
                        if theme_changed {
                            for entry in group_headers.iter() {
                                let hdr_id: NodeId = entry.hdr_id;
                                let badge_id: NodeId = entry.badge_id;
                                let badge_txt_id: NodeId = entry.badge_txt_id;
                                let chev_id: NodeId = entry.chev_id;
                                if let Some(node_entry) = tree.get_node_mut(hdr_id) {
                                    let text: &mut TextStyle =
                                        node_entry.get_mut_style().get_mut_text();
                                    let _: &mut TextStyle = text.set_color(muted);
                                    EuvPartStyles::reapply_text_overrides(text, title_ov);
                                    tree.mark_dirty(hdr_id, DIRTY_PAINT);
                                }
                                if let Some(normal_vec) = tree.get_node_mut(badge_id) {
                                    let paint: &mut PaintStyle =
                                        normal_vec.get_mut_style().get_mut_paint();
                                    let _: &mut PaintStyle = paint
                                        .set_background(Some(theme_palette.get_muted()))
                                        .set_border(Border::new(
                                            border_width,
                                            theme_palette.get_border(),
                                        ));
                                    EuvPartStyles::reapply_paint_overrides(paint, badge_ov);
                                    tree.mark_dirty(badge_id, DIRTY_PAINT);
                                }
                                if let Some(total_len) = tree.get_node_mut(badge_txt_id) {
                                    let text: &mut TextStyle =
                                        total_len.get_mut_style().get_mut_text();
                                    let _: &mut TextStyle = text.set_color(badge_fg);
                                    EuvPartStyles::reapply_text_overrides(text, badge_ov);
                                    tree.mark_dirty(badge_txt_id, DIRTY_PAINT);
                                }
                                tree.mark_dirty(chev_id, DIRTY_PAINT);
                            }
                        }
                        for (idx, (path, row_id, ind_id, lbl_id)) in bound_items.iter().enumerate()
                        {
                            let is_cur: bool = path.as_str() == next_route.as_str();
                            let is_hov: bool = !is_cur && next_hover == Some(idx);
                            let (row_bg, ind_bg, lbl_fg): (Color, Color, Color) =
                                Self::item_colors(theme_palette, is_cur, is_hov);
                            let state_row_ov: Option<Style> = EuvPartStyles::combine_optional(
                                item_ov,
                                if is_cur {
                                    active_item_ov
                                } else if is_hov {
                                    hover_item_ov
                                } else {
                                    None
                                },
                            );
                            if let Some(item_count_primary) = tree.get_node_mut(*row_id) {
                                let paint: &mut PaintStyle =
                                    item_count_primary.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(row_bg));
                                EuvPartStyles::reapply_paint_overrides(paint, state_row_ov);
                                tree.mark_dirty(*row_id, DIRTY_PAINT);
                            }
                            if let Some(item_count_secondary) = tree.get_node_mut(*ind_id) {
                                let paint: &mut PaintStyle =
                                    item_count_secondary.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(ind_bg));
                                EuvPartStyles::reapply_paint_overrides(paint, ind_ov);
                                tree.mark_dirty(*ind_id, DIRTY_PAINT);
                            }
                            if let Some(item_count_next) = tree.get_node_mut(*lbl_id) {
                                let text: &mut TextStyle =
                                    item_count_next.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text
                                    .set_weight(if is_cur {
                                        FontWeight::SemiBold
                                    } else {
                                        FontWeight::Medium
                                    })
                                    .set_color(lbl_fg);
                                EuvPartStyles::reapply_text_overrides(text, label_ov);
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
                mark_theme_owned(tree, owned_nodes.as_slice());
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
    /// - `TextValue` - Updated date or label convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metadata bar.
    #[must_use]
    pub fn updated<TextValue>(mut self, updated: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_updated(updated.into());
        self
    }

    /// Sets an optional source file or route metadata label displayed as a tag.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source metadata bar.
    /// - `TextValue` - Source path label convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated metadata bar.
    #[must_use]
    pub fn source_path<TextValue>(mut self, source_path: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_source_path(source_path.into());
        self
    }
}

/// Component rendering implementation for [`EuvDocMetaBar`].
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
    pub fn render(&self) -> NodeId {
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
        let row_style: Style = self.get_parts().apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        view! {
            row {
                style: row_style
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
