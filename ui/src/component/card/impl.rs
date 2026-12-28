use super::*;

/// Child composition helpers for `EuvCard`.
impl EuvCard {
    /// Sets the card subtitle text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source card.
    /// - `impl Into<String>` - Muted subtitle string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated card.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.set_subtitle(subtitle.into());
        self
    }

    /// Appends a child `NodeId` to the card body.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source card.
    /// - `NodeId` - Mounted child node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated card.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.get_mut_children().push(child);
        self
    }
}

/// Component rendering implementation for [`EuvCard`].
impl EuvCard {
    /// Renders `EuvCard` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let Self {
            title,
            subtitle,
            children,
            style,
            parts,
            ..
        } = self;
        let mut root_st: Style = tokens.card_style();
        let _: &mut LayoutStyle = root_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0))
            .set_overflow(Overflow::Hidden)
            .set_flex_shrink(0.0);
        root_st = parts.apply_root(root_st, *style);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let sub_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(root_st);
                let mut head_nodes: [NodeId; 2] = [NodeId::default(); 2];
                let mut head_len: usize = 0;
                if !title.is_empty() {
                    let title_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Width::Min(Length::Number(0.0))
                        Flex::Shrink(FlexFactor::One)
                        Text::Size(Length::Number(geometry.get_font_heading()))
                        Text::Weight(FontWeight::SemiBold)
                        Text::Overflow(TextOverflow::Wrap)
                        Text::Color(card_surface.get_fg())
                    }
                    .with_overrides(title_ov);
                    let title_id: NodeId = tree.create_text(title.clone(), title_st);
                    if title_ov.is_some() {
                        mark_theme_owned(tree, &[title_id]);
                    }
                    head_nodes[head_len] = title_id;
                    head_len += 1;
                }
                if !subtitle.is_empty() {
                    let sub_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Width::Min(Length::Number(0.0))
                        Flex::Shrink(FlexFactor::One)
                        Text::Size(Length::Number(13.0))
                        Text::Overflow(TextOverflow::Wrap)
                        Text::Color(theme_palette.get_muted_foreground())
                    }
                    .with_overrides(sub_ov);
                    let sub_id: NodeId = tree.create_text(subtitle.clone(), sub_st);
                    if sub_ov.is_some() {
                        mark_theme_owned(tree, &[sub_id]);
                    }
                    head_nodes[head_len] = sub_id;
                    head_len += 1;
                }
                if head_len > 0 {
                    tree.append_children(root, &head_nodes[..head_len]);
                }
                if !children.is_empty() {
                    tree.append_children(root, children);
                }
                root
            },
            NodeId::default(),
        )
    }
}

/// Component rendering implementation for [`EuvHeader`].
impl EuvHeader {
    /// Renders `EuvHeader` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let Self {
            title,
            subtitle,
            style,
            parts,
            ..
        } = self;
        let mut a11y: A11yProps = A11yProps::new(A11yRole::Heading, title.clone());
        let _: &mut A11yProps = a11y.set_heading_level(1);
        let col_st: Style = parts.apply_root(
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::new(0.0, 0.0, SPACE_MD, 0.0))
            },
            *style,
        );
        let row_st: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::AlignItems(AlignItems::Stretch)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let accent_st: Style = parts.apply(
            EuvUiPart::Indicator,
            style! {
                Width::Size(Length::Number(4.0))
                Height::Min(Length::Number(24.0))
                Flex::AlignSelf(AlignSelf::Stretch)
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(theme_palette.get_primary())
            },
        );
        let title_st: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(geometry.get_font_title()))
                Text::Weight(FontWeight::Bold)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(bg_surface.get_fg())
            },
        );
        let sub_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(col_st);
                let header_row: NodeId = tree.create_view(row_st);
                let accent: NodeId = tree.create_view(accent_st);
                let title_id: NodeId = tree.create_text(title.clone(), title_st);
                if let Some(node) = tree.get_node_mut(title_id) {
                    let _: &mut SceneNode = node.set_a11y(Some(a11y));
                }
                tree.append_children(header_row, &[accent, title_id]);
                if !subtitle.is_empty() {
                    let sub_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Text::Size(Length::Number(geometry.get_font_body()))
                        Text::Color(theme_palette.get_muted_foreground())
                    }
                    .with_overrides(sub_ov);
                    let sub_id: NodeId = tree.create_text(subtitle.clone(), sub_st);
                    tree.append_children(root, &[header_row, sub_id]);
                } else {
                    tree.append_child(root, header_row);
                }
                root
            },
            NodeId::default(),
        )
    }
}

/// Palette helpers for `EuvStatCard`.
impl EuvStatCard {
    /// Resolves contrast-safe `(badge_bg, badge_fg)` colors for the stat card caption pill.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Translucent tint background and `>= 4.5:1` readable foreground over `card`.
    #[must_use]
    pub fn caption_colors(palette: ThemePalette) -> (Color, Color) {
        let cap_bg: Color = palette.get_primary().with_alpha(24);
        let composited: Color = blend_over(cap_bg, palette.get_card());
        let cap_fg: Color = palette.readable_foreground_with(palette.get_primary(), composited);
        (cap_bg, cap_fg)
    }
}

/// Component rendering implementation for [`EuvStatCard`].
impl EuvStatCard {
    /// Renders `EuvStatCard` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let Self {
            label,
            value,
            caption,
            style,
            parts,
            ..
        } = self;
        let mut root_st: Style = init_tok.card_style();
        let _: &mut LayoutStyle = root_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0))
            .set_overflow(Overflow::Hidden)
            .set_row_gap(SPACE_SM)
            .set_column_gap(SPACE_SM);
        root_st = parts.apply_root(root_st, *style);
        let head_row_st: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::ColumnGap(Length::Number(SPACE_SM))
            },
        );
        let lbl_st: Style = parts.apply(
            EuvUiPart::Label,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(theme_palette.get_muted_foreground())
            },
        );
        let bar_st: Style = parts.apply(
            EuvUiPart::Indicator,
            style! {
                Width::Size(Length::Number(24.0))
                Height::Size(Length::Number(4.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(theme_palette.get_primary())
            },
        );
        let val_st: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Shrink(FlexFactor::One)
                Layout::Overflow(Overflow::Hidden)
                Text::Size(Length::Number(26.0))
                Text::Weight(FontWeight::Bold)
                Text::Overflow(TextOverflow::Ellipsis)
                Text::Color(card_surface.get_fg())
            },
        );
        let badge_ov: Option<Style> = parts.get(EuvUiPart::Badge);
        let caption_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        let (root, cap_nodes): (NodeId, Option<(NodeId, NodeId)>) = ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(root_st);
                let head_row: NodeId = tree.create_view(head_row_st);
                let lbl_id: NodeId = tree.create_text(label.clone(), lbl_st);
                let bar_id: NodeId = tree.create_view(bar_st);
                tree.append_children(head_row, &[lbl_id, bar_id]);
                let val_id: NodeId = tree.create_text(value.clone(), val_st);
                if !caption.is_empty() {
                    let (cap_bg, cap_fg): (Color, Color) = Self::caption_colors(theme_palette);
                    let cap_row_st: Style = style! {
                        Flex::Direction(FlexDirection::Row)
                        Width::Max(Length::Percent(100.0))
                        Space::Padding(Edges::symmetric(SPACE_XS, 10.0))
                        Flex::AlignItems(AlignItems::Center)
                        Layout::Overflow(Overflow::Hidden)
                        Paint::Radius(Length::Number(geometry.get_radius_sm().max(0.0)))
                        Paint::Background(cap_bg)
                    }
                    .with_overrides(badge_ov);
                    let cap_txt_st: Style = style! {
                        Width::Max(Length::Percent(100.0))
                        Flex::Shrink(FlexFactor::One)
                        Width::Min(Length::Number(0.0))
                        Text::Size(Length::Number(11.0))
                        Text::Weight(FontWeight::SemiBold)
                        Text::Color(cap_fg)
                    }
                    .with_overrides(caption_ov);
                    let cap_row: NodeId = tree.create_view(cap_row_st);
                    let cap_txt: NodeId = tree.create_text(caption.clone(), cap_txt_st);
                    tree.append_child(cap_row, cap_txt);
                    tree.append_children(root, &[head_row, val_id, cap_row]);
                    (root, Some((cap_row, cap_txt)))
                } else {
                    tree.append_children(root, &[head_row, val_id]);
                    (root, None)
                }
            },
            (NodeId::default(), None),
        );
        if let Some((cap_row, cap_txt)) = cap_nodes {
            let handle: SceneHandle = ctx.get_scene().clone();
            let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
            let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let tok: ThemeTokens = use_live_tokens(base_tokens);
                    let old_key: ThemeKey = prev_key.replace(tok.key());
                    if old_key == tok.key() {
                        return;
                    }
                    let (cap_bg, cap_fg): (Color, Color) = Self::caption_colors(tok.get_palette());
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(item_count) = tree.get_node_mut(cap_row) {
                                let _: &mut PaintStyle = item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(cap_bg));
                                EuvPartStyles::reapply_paint_overrides(
                                    item_count.get_mut_style().get_mut_paint(),
                                    badge_ov,
                                );
                                tree.mark_dirty(cap_row, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(cap_txt) {
                                let _: &mut TextStyle =
                                    node_entry.get_mut_style().get_mut_text().set_color(cap_fg);
                                EuvPartStyles::reapply_text_overrides(
                                    node_entry.get_mut_style().get_mut_text(),
                                    caption_ov,
                                );
                                tree.mark_dirty(cap_txt, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    mark_theme_owned(tree, &[cap_row, cap_txt]);
                    tree.attach_scope(root, scope);
                },
                (),
            );
        }
        root
    }
}
