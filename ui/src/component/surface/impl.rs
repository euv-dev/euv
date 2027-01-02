use super::*;

/// Builder and mounting methods for `EuvPageContainer`.
impl EuvPageContainer {
    /// Appends a child node to the container.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source container.
    /// - `NodeId` - Mounted child node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated container.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.get_mut_children().push(node);
        self
    }
}

/// Component rendering implementation for [`EuvPageContainer`].
impl EuvPageContainer {
    /// Renders `EuvPageContainer` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let Self { children, .. } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let container_st: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::Container,
                style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Max(Length::Number(1120.0))
                    Space::Padding(Edges::all(SPACE_XL))
                    Space::Gap(Length::Number(SPACE_LG))
                },
            ),
            self.get_style(),
        );
        let root: NodeId = view! {
            column {
                style: container_st
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = Context::current();
            ctx.append_many(root, children);
        }
        root
    }
}

/// Builder and mounting methods for `EuvPanel`.
impl EuvPanel {
    /// Appends a child node to the panel.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source panel.
    /// - `NodeId` - Child handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated panel.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.get_mut_children().push(node);
        self
    }
}

/// Component rendering implementation for [`EuvPanel`].
impl EuvPanel {
    /// Renders `EuvPanel` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors = theme_palette.surface(SurfaceRole::Muted);
        let Self {
            title, children, ..
        } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let column_tertiary_style: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::Panel,
                style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(surface.get_bg())
                    Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_md()))
                    Layout::Overflow(Overflow::Hidden)
                },
            ),
            self.get_style(),
        );
        let text_quaternary_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(14.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(surface.get_fg())
            },
        );
        let root: NodeId = view! {
            column {
                style: column_tertiary_style
                if !title.is_empty() {
                    text {
                        style: text_quaternary_style
                        { title.as_str() }
                    }
                }
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = Context::current();
            ctx.append_many(root, children);
        }
        root
    }
}

/// Builder methods for `EuvSpace`.
impl EuvSpace {
    /// Creates a horizontal `EuvSpace` with `gap`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Horizontal spacing container.
    #[must_use]
    pub fn row(gap: f32) -> Self {
        Self::new(false).style(style! {
            Space::Gap(Length::Number(gap))
        })
    }
    /// Creates a vertical `EuvSpace` with `gap`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Vertical spacing container.
    #[must_use]
    pub fn column(gap: f32) -> Self {
        Self::new(true).style(style! {
            Space::Gap(Length::Number(gap))
        })
    }
    /// Appends a child node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source container.
    /// - `NodeId` - Child handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated container.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.get_mut_children().push(node);
        self
    }
}

/// Component rendering implementation for [`EuvSpace`].
impl EuvSpace {
    /// Renders `EuvSpace` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut base: Style = Style::default();
        if self.get_vertical() {
            base.get_mut_layout()
                .set_flex_direction(FlexDirection::Column);
        } else {
            base.get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_flex_wrap(FlexWrap::Wrap)
                .set_align_items(AlignItems::Center);
        }
        let Self { children, .. } = self;
        let space_st: Style = self.get_parts().apply_root(
            style! {
                base
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            view {
                style: space_st
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = Context::current();
            ctx.append_many(root, children);
        }
        root
    }
}

/// Builder methods for `EuvGrid`.
impl EuvGrid {
    /// Appends a child cell to the grid.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source grid.
    /// - `NodeId` - Child node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated grid.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.get_mut_children().push(node);
        self
    }
}

/// Component rendering implementation for [`EuvGrid`].
impl EuvGrid {
    /// Renders `EuvGrid` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let Self { children, .. } = self;
        let grid_st: Style = self.get_parts().apply_root(
            style! {
                Layout::GridColumns(GridTracks::Count(2))
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            grid {
                style: grid_st
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = Context::current();
            ctx.append_many(root, children);
        }
        root
    }
}

/// Builder methods for `EuvScrollArea`.
impl EuvScrollArea {
    /// Appends a child node into the scroll area.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source scroll area.
    /// - `NodeId` - Child handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated scroll area.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.get_mut_children().push(node);
        self
    }
}

/// Component rendering implementation for [`EuvScrollArea`].
impl EuvScrollArea {
    /// Renders `EuvScrollArea` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let Self { children, .. } = self;
        let mut scroll_st: Style = Style::default();
        let _: &mut LayoutStyle = scroll_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column);
        let mut area_base: Style = style! {
            scroll_st
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(240.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
        };
        if self.get_contain_scroll() {
            area_base = area_base.with_overrides(Some(style! {
                Interact::StopScroll(Toggle::On)
            }));
        }
        let area_st: Style = self.get_parts().apply_root(area_base, self.get_style());
        let root: NodeId = view! {
            scroll {
                style: area_st
            }
        };
        let mut ctx: Context = Context::current();
        let scene_clamp: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_scroll(root, move |_: &Event| {
            scene_clamp.with_write(
                |tree: &mut SceneTree| {
                    if let Some(cur) = tree.get_node(root).map(|scene_node: &SceneNode| {
                        scene_node.get_layout_box().get_scroll_offset()
                    }) && cur.get_x().abs() > 0.01
                    {
                        tree.set_scroll_offset(root, Point::new(0.0, cur.get_y()));
                    }
                },
                (),
            );
        });
        if !children.is_empty() {
            ctx.append_many(root, children);
        }
        root
    }
}

/// Component rendering implementation for [`EuvSplitter`].
impl EuvSplitter {
    /// Renders `EuvSplitter` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let raw_ratio: f32 = self.get_ratio_percent();
        let ratio: f32 = if raw_ratio.is_nan() {
            50.0
        } else {
            raw_ratio.clamp(15.0, 85.0)
        };
        let primary: NodeId = self.get_primary();
        let secondary: NodeId = self.get_secondary();
        let parts: &EuvPartStyles = self.get_parts();
        let row_sixth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
            },
            self.get_style(),
        );
        let column_style: Style = parts.apply(
            EuvUiPart::Leading,
            style! {
                Width::Size(Length::Percent(ratio))
                Space::Padding(Edges::all(SPACE_SM))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let view_style: Style = parts.apply(
            EuvUiPart::Handle,
            parts.apply(
                EuvUiPart::Divider,
                style! {
                    Width::Size(Length::Number(4.0))
                    Flex::Shrink(FlexFactor::None)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(theme_palette.get_border())
                },
            ),
        );
        let column_secondary_style: Style = parts.apply(
            EuvUiPart::Trailing,
            style! {
                Flex::Grow(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Space::Padding(Edges::all(SPACE_SM))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        view! {
            row {
                style: row_sixth_style
                column {
                    style: column_style
                    { primary }
                }
                view {
                    style: view_style
                }
                column {
                    style: column_secondary_style
                    { secondary }
                }
            }
        }
    }
}

/// Builder methods for `EuvNavbar`.
impl EuvNavbar {
    /// Appends a trailing action node to the navbar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source navbar.
    /// - `NodeId` - Action node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated navbar.
    #[must_use]
    pub fn action(mut self, node: NodeId) -> Self {
        self.get_mut_actions().push(node);
        self
    }
}

/// Component rendering implementation for [`EuvNavbar`].
impl EuvNavbar {
    /// Renders `EuvNavbar` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let Self { brand, actions, .. } = self;
        let mut actions_row: NodeId = NodeId::default();
        let parts: &EuvPartStyles = self.get_parts();
        let row_quaternary_style: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::Header,
                style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(MOBILE_HEADER_HEIGHT))
                    Space::Padding(Edges::symmetric(0.0, SPACE_LG))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(surface.get_bg())
                    Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
                    Layout::Overflow(Overflow::Hidden)
                },
            ),
            self.get_style(),
        );
        let text_tertiary_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(16.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(surface.get_fg())
                Text::Overflow(TextOverflow::Ellipsis)
            },
        );
        let row_fifth_style: Style = parts.apply(
            EuvUiPart::Actions,
            style! {
                Flex::Shrink(FlexFactor::None)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let root: NodeId = view! {
            row {
                style: row_quaternary_style
                text {
                    style: text_tertiary_style
                    { brand.as_str() }
                }
                row {
                    node_ref: actions_row
                    style: row_fifth_style
                }
            }
        };
        if !actions.is_empty() {
            let mut ctx: Context = Context::current();
            ctx.append_many(actions_row, actions);
        }
        root
    }
}

/// Palette helpers for `EuvFooter`.
impl EuvFooter {
    /// Resolves `(bg, fg, border)` colors for `EuvFooter` with guaranteed readable foreground contrast.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Muted footer surface with readable text foreground.
    #[must_use]
    pub fn surface_colors(palette: ThemePalette) -> SurfaceColors {
        let surface: SurfaceColors = palette.surface(SurfaceRole::Muted);
        let fg: Color =
            palette.readable_foreground_with(palette.get_muted_foreground(), surface.get_bg());
        SurfaceColors::new(surface.get_bg(), fg, surface.get_border())
    }
}

/// Component rendering implementation for [`EuvFooter`].
impl EuvFooter {
    /// Renders `EuvFooter` into the ambient framework-managed `Context`.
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
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let surface: SurfaceColors = Self::surface_colors(init_tok.get_palette());
        let Self { text, .. } = self;
        let mut label_node: NodeId = NodeId::default();
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Footer),
            parts.root_override(self.get_style()),
        );
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let row_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(geometry.get_control_md()))
            Space::Padding(Edges::symmetric(SPACE_MD, SPACE_LG))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(root_ov);
        let text_secondary_style: Style = style! {
            Width::Max(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(surface.get_fg())
            Text::Align(TextAlign::Center)
        }
        .with_overrides(label_ov);
        let root: NodeId = view! {
            row {
                style: row_tertiary_style
                text {
                    node_ref: label_node
                    style: text_secondary_style
                    { text.as_str() }
                }
            }
        };
        let handle: WeakSceneHandle = ctx.get_scene().downgrade();
        let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let old_key: ThemeKey = prev_key.replace(tok.key());
                if old_key == tok.key() {
                    return;
                }
                let live_s: SurfaceColors = Self::surface_colors(tok.get_palette());
                let live_g: ThemeGeometry = tok.get_geometry();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(root) {
                            let paint: &mut PaintStyle = item_count.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle =
                                paint.set_background(Some(live_s.get_bg())).set_border(
                                    Border::new(live_g.get_border_width(), live_s.get_border()),
                                );
                            EuvPartStyles::reapply_paint_overrides(paint, root_ov);
                            tree.mark_dirty(root, DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(label_node) {
                            let text: &mut TextStyle = node_entry.get_mut_style().get_mut_text();
                            let _: &mut TextStyle = text.set_color(live_s.get_fg());
                            EuvPartStyles::reapply_text_overrides(text, label_ov);
                            tree.mark_dirty(label_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root, label_node]);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Builder modifiers for `EuvButtonGroup`.
impl EuvButtonGroup {
    /// Enables automatic per-row width distribution (`flex_grow: 1.0` + content-safe `min_width`) with zero trailing empty space.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button group.
    /// - `bool` - Whether wrapped rows auto-fill 100% of container width.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button group.
    #[must_use]
    pub fn wrap_fill(mut self, enabled: bool) -> Self {
        self.set_wrap_fill(enabled);
        self
    }
}

/// Component rendering implementation for [`EuvButtonGroup`].
impl EuvButtonGroup {
    /// Renders `EuvButtonGroup` into the ambient framework-managed `Context`.
    ///
    /// Applies the Equal-Inset + Equal-Gap law (`padding == gap == CONTROL_INSET`) on an outer `radius_lg`
    /// container and aligns non-pill child items to the concentric inner radius `concentric_radius(radius_lg, CONTROL_INSET)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors = theme_palette.surface(SurfaceRole::Muted);
        let wrap_fill: bool = self.get_wrap_fill();
        let outer_radius: f32 = geometry.get_radius_lg();
        let inner_radius: f32 = concentric_radius(outer_radius, CONTROL_INSET);
        let Self { children, .. } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let row_secondary_style: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::Group,
                style! {
                    Width::Size(if wrap_fill { Length::Percent(100.0) } else { Length::Auto })
                    Flex::Wrap(FlexWrap::Wrap)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(CONTROL_INSET))
                    Space::Padding(Edges::all(CONTROL_INSET))
                    Paint::Background(surface.get_bg())
                    Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
                    Paint::Radius(Length::Number(outer_radius))
                    Layout::Overflow(Overflow::Hidden)
                },
            ),
            self.get_style(),
        );
        let root: NodeId = view! {
            row {
                style: row_secondary_style
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for cid in children.iter().copied() {
                        let label_len: usize = if wrap_fill {
                            tree.get_node(cid)
                                .map(|scene_node: &SceneNode| {
                                    let direct: usize = match scene_node.get_kind() {
                                        NodeKind::Text(blend_factor) => {
                                            blend_factor.chars().count()
                                        }
                                        _ => 0,
                                    };
                                    let child_max: usize = tree
                                        .children_iter(cid)
                                        .filter_map(|sub: NodeId| tree.get_node(sub))
                                        .map(|sub_n: &SceneNode| match sub_n.get_kind() {
                                            NodeKind::Text(time_step) => time_step.chars().count(),
                                            _ => 0,
                                        })
                                        .max()
                                        .unwrap_or(0);
                                    direct.max(child_max)
                                })
                                .unwrap_or(0)
                        } else {
                            0
                        };
                        if let Some(item_count) = tree.get_node_mut(cid) {
                            let cur_r: f32 =
                                item_count.style_ref().get_paint().get_radius().max_radius();
                            if cur_r < RADIUS_PILL {
                                let _: &mut PaintStyle = item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_radius(CornerRadius::all(inner_radius));
                                if let Some(mut hover_p) = item_count.hover_paint() {
                                    let _: &mut PaintStyle =
                                        hover_p.set_radius(CornerRadius::all(inner_radius));
                                    let _: &mut SceneNode =
                                        item_count.set_hover_style(Some(hover_p));
                                }
                            }
                            if wrap_fill {
                                let lay: &mut LayoutStyle =
                                    item_count.get_mut_style().get_mut_layout();
                                let fixed_w: bool = !matches!(lay.get_width(), Length::Auto);
                                if !fixed_w {
                                    let _: &mut LayoutStyle =
                                        lay.set_flex_grow(1.0).set_flex_shrink(1.0);
                                    if matches!(lay.get_min_width(), Length::Auto) {
                                        let min_w: f32 =
                                            ((label_len as f32) * 7.2 + 24.0).clamp(76.0, 210.0);
                                        let _: &mut LayoutStyle =
                                            lay.set_min_width(Length::Number(min_w));
                                    }
                                }
                            }
                        }
                    }
                },
                (),
            );
            ctx.append_many(root, children);
        }
        root
    }
}

/// State-dependent palette helpers for `EuvToggle`.
impl EuvToggle {
    /// Resolves contrast-safe `SurfaceColors` for the toggle's pressed and hovered state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the toggle is pressed/active.
    /// - `bool` - Whether the pointer hovers the toggle.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors guaranteed `>= 4.5:1`.
    #[must_use]
    pub fn state_colors(palette: ThemePalette, pressed: bool, hovered: bool) -> SurfaceColors {
        if pressed {
            palette.interaction_colors(InteractionRole::SolidPrimary, true, hovered, false)
        } else {
            palette.interaction_colors(InteractionRole::OutlineSurface, false, hovered, false)
        }
    }
}

/// Component rendering implementation for [`EuvToggle`].
impl EuvToggle {
    /// Renders `EuvToggle` into the ambient framework-managed `Context`.
    ///
    /// Pressed, hovered, and themed surface colors (including paired child text foreground) are owned by a
    /// reactive `Effect` tracking `pressed`, hover state, and the live ambient theme.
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
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let pressed: Signal<bool> = self.get_pressed();
        let hovered: Signal<bool> = Signal::new(false);
        let init_on: bool = pressed.get_untracked();
        let init_surface: SurfaceColors = Self::state_colors(theme_palette, init_on, false);
        let Self { label, .. } = self;
        let label_owned: String = label.clone();
        let a11y_label: String = label_owned.clone();
        let mut label_node: NodeId = NodeId::default();
        let on_toggle = move |_: &Event| {
            let _: bool = pressed.set(!pressed.get_untracked());
        };
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = parts.root_override(self.get_style());
        let active_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let init_root_ov: Option<Style> = if init_on {
            EuvPartStyles::combine_optional(root_ov, active_ov)
        } else {
            root_ov
        };
        let row_style: Style = style! {
            Height::Size(Length::Number(geometry.get_control_sm()))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Paint::Background(init_surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width().max(0.0), init_surface.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_sm()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(init_root_ov);
        let text_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(init_surface.get_fg())
            Text::Align(TextAlign::Center)
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(label_ov);
        let root: NodeId = view! {
            row {
                style: row_style
                on_click: on_toggle
                text {
                    node_ref: label_node
                    style: text_style
                    { label_owned }
                }
            }
        };
        ctx.on_hover(root, move |ui_event: &Event| match ui_event.get_kind() {
            EventKind::PointerEnter => {
                let _: bool = hovered.set_if_changed(true);
            }
            EventKind::PointerLeave => {
                let _: bool = hovered.set_if_changed(false);
            }
            _ => {}
        });
        let handle: WeakSceneHandle = ctx.get_scene().downgrade();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let prev_state: Cell<(bool, bool, ThemeKey)> = Cell::new((init_on, false, init_tok.key()));
        let a11y_fallback: String = a11y_label.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    let _: bool = hovered.set_if_changed(false);
                }
            });
            Effect::new(move || {
                let is_on: bool = pressed.get();
                let is_hovered: bool = hovered.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_on, old_h, old_key): (bool, bool, ThemeKey) =
                    prev_state.replace((is_on, is_hovered, tok.key()));
                if old_on == is_on && old_h == is_hovered && old_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let surface: SurfaceColors = Self::state_colors(live_p, is_on, is_hovered);
                let hover_surface: SurfaceColors = Self::state_colors(live_p, is_on, true);
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(root) {
                            let state_root_ov: Option<Style> = if is_on {
                                EuvPartStyles::combine_optional(root_ov, active_ov)
                            } else {
                                root_ov
                            };
                            let paint: &mut PaintStyle = item_count.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint
                                .set_background(Some(surface.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width().max(0.0),
                                    surface.get_border(),
                                ))
                                .set_focus_ring(None);
                            EuvPartStyles::reapply_paint_overrides(paint, state_root_ov);
                            let mut hover_paint: PaintStyle = *paint;
                            let _: &mut PaintStyle = hover_paint
                                .set_background(Some(hover_surface.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width().max(0.0),
                                    hover_surface.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(&mut hover_paint, state_root_ov);
                            let _: &mut SceneNode = item_count.set_hover_style(Some(hover_paint));
                            if let Some(a11y) = item_count.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_checked(Some(is_on));
                            } else {
                                let mut a11y: A11yProps =
                                    A11yProps::new(A11yRole::Button, a11y_fallback.clone());
                                let _: &mut A11yProps = a11y.set_checked(Some(is_on));
                                let _: &mut SceneNode = item_count.set_a11y(Some(a11y));
                            }
                            tree.mark_dirty(root, DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(label_node) {
                            let text: &mut TextStyle = node_entry.get_mut_style().get_mut_text();
                            let _: &mut TextStyle = text.set_color(surface.get_fg());
                            EuvPartStyles::reapply_text_overrides(text, label_ov);
                            tree.mark_dirty(label_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(normal_vec) = tree.get_node_mut(root) {
                    let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, a11y_label);
                    let _: &mut A11yProps = a11y.set_checked(Some(init_on));
                    let _: &mut SceneNode = normal_vec.set_a11y(Some(a11y));
                    let _: &mut InteractionState =
                        normal_vec.get_mut_interaction().set_focusable(true);
                    let hover_s: SurfaceColors = Self::state_colors(theme_palette, init_on, true);
                    let mut hover_paint: PaintStyle = normal_vec.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint
                        .set_background(Some(hover_s.get_bg()))
                        .set_border(Border::new(
                            geometry.get_border_width().max(0.0),
                            hover_s.get_border(),
                        ));
                    EuvPartStyles::reapply_paint_overrides(&mut hover_paint, init_root_ov);
                    let _: &mut SceneNode = normal_vec.set_hover_style(Some(hover_paint));
                }
                mark_theme_owned(tree, &[root, label_node]);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
