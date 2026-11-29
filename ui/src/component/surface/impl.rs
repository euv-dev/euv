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

/// Declarative `#[component]` implementation for `EuvPageContainer`.
#[component]
/// Inherent implementation of [`EuvPageContainer`].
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
    fn render(&self) -> NodeId {
        let max_w: f32 = if self.get_max_width() > 0.0 {
            self.get_max_width()
        } else {
            1120.0
        };
        let Self { children, .. } = self;
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    max_width: Length::Px(max_w)
                    padding: Edges::all(SPACE_XL)
                    gap: SPACE_LG
                }
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = current_context();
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

/// Declarative `#[component]` implementation for `EuvPanel`.
#[component]
/// Inherent implementation of [`EuvPanel`].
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
    fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors = p.surface(SurfaceRole::Muted);
        let Self {
            title, children, ..
        } = self;
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    padding: Edges::all(SPACE_MD)
                    gap: SPACE_SM
                    background: surface.get_bg()
                    border: (g.get_border_width(), surface.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                }
                if !title.is_empty() {
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 14.0
                            font_weight: FontWeight::SemiBold
                            color: surface.get_fg()
                        }
                        { title.as_str() }
                    }
                }
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = current_context();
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
        Self::new(false, gap)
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
        Self::new(true, gap)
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

/// Declarative `#[component]` implementation for `EuvSpace`.
#[component]
/// Inherent implementation of [`EuvSpace`].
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
    fn render(&self) -> NodeId {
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
        let gap: f32 = self.get_gap();
        let Self { children, .. } = self;
        let root: NodeId = view! {
            view {
                style: {
                    base
                    gap: gap
                }
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = current_context();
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

/// Declarative `#[component]` implementation for `EuvGrid`.
#[component]
/// Inherent implementation of [`EuvGrid`].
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
    fn render(&self) -> NodeId {
        let cols: u16 = self.get_columns();
        let gap: f32 = self.get_gap();
        let Self { children, .. } = self;
        let root: NodeId = view! {
            grid {
                style: {
                    columns: cols
                    width: Length::Percent(100.0)
                    gap: gap
                }
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = current_context();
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

/// Declarative `#[component]` implementation for `EuvScrollArea`.
#[component]
/// Inherent implementation of [`EuvScrollArea`].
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
    fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors = p.surface(SurfaceRole::Card);
        let h: f32 = self.get_height();
        let Self { children, .. } = self;
        let mut scroll_st: Style = Style::default();
        let _: &mut LayoutStyle = scroll_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column);
        let root: NodeId = view! {
            scroll {
                style: {
                    scroll_st
                    width: Length::Percent(100.0)
                    height: Length::Px(h)
                    padding: Edges::all(SPACE_SM)
                    gap: SPACE_SM
                    background: surface.get_bg()
                    border: (g.get_border_width(), surface.get_border())
                    radius: g.get_radius_md()
                }
            }
        };
        let mut ctx: Context = current_context();
        let scene_clamp: SceneHandle = ctx.get_scene().clone();
        ctx.on_scroll(root, move |_: &UiEvent| {
            scene_clamp.with_write(
                |tree: &mut SceneTree| {
                    if let Some(cur) = tree
                        .get_node(root)
                        .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                        && cur.get_x().abs() > 0.01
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

/// Declarative `#[component]` implementation for `EuvSplitter`.
#[component]
/// Inherent implementation of [`EuvSplitter`].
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
    fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = tokens.get_palette();
        let ratio: f32 = self.get_ratio_percent().clamp(15.0, 85.0);
        let primary: NodeId = self.get_primary();
        let secondary: NodeId = self.get_secondary();
        view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                }
                column {
                    style: {
                        width: Length::Percent(ratio)
                        padding: Edges::all(SPACE_SM)
                        overflow: Overflow::Hidden
                    }
                    { primary }
                }
                view {
                    style: {
                        width: Length::Px(4.0)
                        flex_shrink: 0.0
                        radius: RADIUS_PILL
                        background: p.get_border()
                    }
                }
                column {
                    style: {
                        flex_grow: 1.0
                        min_width: Length::Px(0.0)
                        padding: Edges::all(SPACE_SM)
                        overflow: Overflow::Hidden
                    }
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

/// Declarative `#[component]` implementation for `EuvNavbar`.
#[component]
/// Inherent implementation of [`EuvNavbar`].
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
    fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors = p.surface(SurfaceRole::Card);
        let Self { brand, actions, .. } = self;
        let mut actions_row: NodeId = NodeId::default();
        let root: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Px(MOBILE_HEADER_HEIGHT)
                    padding: Edges::symmetric(SPACE_SM, SPACE_LG)
                    justify: JustifyContent::SpaceBetween
                    align: AlignItems::Center
                    gap: SPACE_SM
                    background: surface.get_bg()
                    border: (g.get_border_width(), surface.get_border())
                    overflow: Overflow::Hidden
                }
                text {
                    style: {
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        font_size: 16.0
                        font_weight: FontWeight::Bold
                        color: surface.get_fg()
                        text_overflow: TextOverflow::Ellipsis
                    }
                    { brand.as_str() }
                }
                row {
                    node_ref: actions_row
                    style: {
                        flex_shrink: 0.0
                        align: AlignItems::Center
                        gap: SPACE_SM
                    }
                }
            }
        };
        if !actions.is_empty() {
            let mut ctx: Context = current_context();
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

/// Declarative `#[component]` implementation for `EuvFooter`.
#[component]
/// Inherent implementation of [`EuvFooter`].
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
    fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let g: ThemeGeometry = init_tok.get_geometry();
        let surface: SurfaceColors = Self::surface_colors(init_tok.get_palette());
        let Self { text, .. } = self;
        let mut label_node: NodeId = NodeId::default();
        let root: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    min_height: Length::Px(g.get_control_md())
                    padding: Edges::symmetric(SPACE_MD, SPACE_LG)
                    justify: JustifyContent::Center
                    align: AlignItems::Center
                    background: surface.get_bg()
                    border: (g.get_border_width(), surface.get_border())
                    overflow: Overflow::Hidden
                }
                text {
                    node_ref: label_node
                    style: {
                        max_width: Length::Percent(100.0)
                        font_size: 12.0
                        color: surface.get_fg()
                        text_align: TextAlign::Center
                    }
                    { text.as_str() }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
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
                        if let Some(n) = tree.get_node_mut(root) {
                            let _: &mut PaintStyle = n
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_s.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_s.get_border(),
                                ));
                            tree.mark_dirty(root, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(label_node) {
                            let _: &mut TextStyle =
                                n.get_mut_style().get_mut_text().set_color(live_s.get_fg());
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

/// Declarative `#[component]` implementation for `EuvButtonGroup`.
#[component]
/// Inherent implementation of [`EuvButtonGroup`].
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
    fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors = p.surface(SurfaceRole::Muted);
        let wrap_fill: bool = self.get_wrap_fill();
        let outer_radius: f32 = g.get_radius_lg();
        let inner_radius: f32 = concentric_radius(outer_radius, CONTROL_INSET);
        let Self { children, .. } = self;
        let root: NodeId = view! {
            row {
                style: {
                    width: if wrap_fill { Length::Percent(100.0) } else { Length::Auto }
                    flex_wrap: FlexWrap::Wrap
                    align: AlignItems::Center
                    gap: CONTROL_INSET
                    padding: Edges::all(CONTROL_INSET)
                    background: surface.get_bg()
                    border: (g.get_border_width(), surface.get_border())
                    radius: outer_radius
                    overflow: Overflow::Hidden
                }
            }
        };
        if !children.is_empty() {
            let mut ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for cid in children.iter().copied() {
                        let label_len: usize = if wrap_fill {
                            tree.get_node(cid)
                                .map(|n: &SceneNode| {
                                    let direct: usize = match n.get_kind() {
                                        NodeKind::Text(t) => t.chars().count(),
                                        _ => 0,
                                    };
                                    let child_max: usize = tree
                                        .children_iter(cid)
                                        .filter_map(|sub: NodeId| tree.get_node(sub))
                                        .map(|sub_n: &SceneNode| match sub_n.get_kind() {
                                            NodeKind::Text(t) => t.chars().count(),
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
                        if let Some(n) = tree.get_node_mut(cid) {
                            let cur_r: f32 = n.style_ref().get_paint().get_radius().max_radius();
                            if cur_r < RADIUS_PILL {
                                let _: &mut PaintStyle = n
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_radius(CornerRadius::all(inner_radius));
                                if let Some(mut hover_p) = n.hover_paint() {
                                    let _: &mut PaintStyle =
                                        hover_p.set_radius(CornerRadius::all(inner_radius));
                                    let _: &mut SceneNode = n.set_hover_style(Some(hover_p));
                                }
                            }
                            if wrap_fill {
                                let lay: &mut LayoutStyle = n.get_mut_style().get_mut_layout();
                                let fixed_w: bool = !matches!(lay.get_width(), Length::Auto);
                                if !fixed_w {
                                    let _: &mut LayoutStyle =
                                        lay.set_flex_grow(1.0).set_flex_shrink(1.0);
                                    if matches!(lay.get_min_width(), Length::Auto) {
                                        let min_w: f32 =
                                            ((label_len as f32) * 7.2 + 24.0).clamp(76.0, 210.0);
                                        let _: &mut LayoutStyle =
                                            lay.set_min_width(Length::Px(min_w));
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
            let s: SurfaceColors = palette.surface(SurfaceRole::Primary);
            if hovered {
                let bg: Color = blend_over(s.get_fg().with_alpha(24), s.get_bg());
                let fg: Color = palette.readable_foreground_with(s.get_fg(), bg);
                SurfaceColors::new(bg, fg, s.get_border())
            } else {
                s
            }
        } else if hovered {
            palette.surface(SurfaceRole::Accent)
        } else {
            palette.surface(SurfaceRole::Card)
        }
    }
}

/// Declarative `#[component]` implementation for `EuvToggle`.
#[component]
/// Inherent implementation of [`EuvToggle`].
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
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let pressed: Signal<bool> = self.get_pressed();
        let hovered: Signal<bool> = Signal::new(false);
        let init_on: bool = pressed.get_untracked();
        let init_surface: SurfaceColors = Self::state_colors(p, init_on, false);
        let Self { label, .. } = self;
        let label_owned: String = label.clone();
        let a11y_label: String = label_owned.clone();
        let mut label_node: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = pressed.update(|v: &mut bool| *v = !*v);
        };
        let root: NodeId = view! {
            row {
                style: {
                    height: Length::Px(g.get_control_sm())
                    justify: JustifyContent::Center
                    align: AlignItems::Center
                    padding: Edges::symmetric(0.0, SPACE_MD)
                    background: init_surface.get_bg()
                    border: (g.get_border_width().max(0.0), init_surface.get_border())
                    radius: g.get_radius_sm()
                    focus_ring: Border::new(g.get_ring_width(), p.get_ring())
                    overflow: Overflow::Hidden
                    cursor: CursorIcon::Pointer
                }
                on_click: on_toggle
                text {
                    node_ref: label_node
                    style: {
                        font_size: 13.0
                        font_weight: FontWeight::Medium
                        color: init_surface.get_fg()
                        text_align: TextAlign::Center
                        text_overflow: TextOverflow::Ellipsis
                    }
                    { label_owned }
                }
            }
        };
        ctx.on_hover(root, move |ev: &UiEvent| match ev.get_kind() {
            UiEventKind::PointerEnter => {
                let _: bool = hovered.set_if_changed(true);
            }
            UiEventKind::PointerLeave => {
                let _: bool = hovered.set_if_changed(false);
            }
            _ => {}
        });
        let handle: SceneHandle = ctx.get_scene().clone();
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
                        if let Some(n) = tree.get_node_mut(root) {
                            let paint: &mut PaintStyle = n.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint
                                .set_background(Some(surface.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width().max(0.0),
                                    surface.get_border(),
                                ))
                                .set_focus_ring(Some(Border::new(
                                    live_g.get_ring_width(),
                                    live_p.get_ring(),
                                )));
                            let mut hover_paint: PaintStyle = *paint;
                            let _: &mut PaintStyle = hover_paint
                                .set_background(Some(hover_surface.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width().max(0.0),
                                    hover_surface.get_border(),
                                ));
                            let _: &mut SceneNode = n.set_hover_style(Some(hover_paint));
                            if let Some(a11y) = n.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_checked(Some(is_on));
                            } else {
                                let mut a11y: A11yProps =
                                    A11yProps::new(A11yRole::Button, a11y_fallback.clone());
                                let _: &mut A11yProps = a11y.set_checked(Some(is_on));
                                let _: &mut SceneNode = n.set_a11y(Some(a11y));
                            }
                            tree.mark_dirty(root, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(label_node) {
                            let _: &mut TextStyle =
                                n.get_mut_style().get_mut_text().set_color(surface.get_fg());
                            tree.mark_dirty(label_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(n) = tree.get_node_mut(root) {
                    let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, a11y_label);
                    let _: &mut A11yProps = a11y.set_checked(Some(init_on));
                    let _: &mut SceneNode = n.set_a11y(Some(a11y));
                    let _: &mut InteractionState = n.get_mut_interaction().set_focusable(true);
                    let hover_s: SurfaceColors = Self::state_colors(p, init_on, true);
                    let mut hover_paint: PaintStyle = n.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint
                        .set_background(Some(hover_s.get_bg()))
                        .set_border(Border::new(
                            g.get_border_width().max(0.0),
                            hover_s.get_border(),
                        ));
                    let _: &mut SceneNode = n.set_hover_style(Some(hover_paint));
                }
                mark_theme_owned(tree, &[root, label_node]);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
