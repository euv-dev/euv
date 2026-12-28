use super::*;

/// Fluent interactive selection and theme helpers for `EuvBreadcrumb`.
impl EuvBreadcrumb {
    /// Binds a reactive signal capturing the selected breadcrumb segment index when clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source breadcrumb.
    /// - `Signal<usize>` - Active segment index signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Interactive breadcrumb trail.
    #[must_use]
    pub fn active(mut self, active: Signal<usize>) -> Self {
        self.set_active(Some(active));
        self
    }

    /// Resolves `(row_bg, text_fg)` for an interactive breadcrumb segment.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this segment is active.
    /// - `bool` - Whether the pointer is currently hovering this segment.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Paired segment background and readable foreground color.
    #[must_use]
    pub fn segment_colors(palette: ThemePalette, active: bool, hovered: bool) -> (Color, Color) {
        if active {
            let base: SurfaceColors = palette.surface(SurfaceRole::Background);
            (COLOR_TRANSPARENT, base.get_fg())
        } else {
            let surface: SurfaceColors =
                palette.interaction_colors(InteractionRole::NavItem, false, hovered, false);
            (surface.get_bg(), surface.get_fg())
        }
    }
}

/// Component rendering implementation for [`EuvBreadcrumb`].
impl EuvBreadcrumb {
    /// Renders `EuvBreadcrumb` into the ambient framework-managed `Context`.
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
        let Self {
            segments, active, ..
        } = self;
        let active: Option<Signal<usize>> = *active;
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
        let last_idx: usize = segments.len().saturating_sub(1);
        let fg_active: Color = theme_palette.surface(SurfaceRole::Background).get_fg();
        let fg_muted: Color = theme_palette.get_muted_foreground();
        let mut seg_nodes: Vec<(NodeId, NodeId)> = Vec::with_capacity(segments.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(segments.len() * 2);
        let mut row_items: Vec<NodeId> = Vec::with_capacity(segments.len() * 2);
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_item_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let sep_ov: Option<Style> = parts.get(EuvUiPart::Separator);
        let init_active: usize = active
            .map(|source_val: Signal<usize>| source_val.get_untracked())
            .unwrap_or(0);
        for (idx, seg) in segments.iter().enumerate() {
            if let Some(active_sig) = active {
                let is_cur: bool = init_active == idx;
                let (init_bg, init_fg): (Color, Color) =
                    Self::segment_colors(theme_palette, is_cur, false);
                let mut row_id: NodeId = NodeId::default();
                let mut txt_id: NodeId = NodeId::default();
                let on_pick = move |_: &Event| {
                    let _: bool = active_sig.set_if_changed(idx);
                };
                let on_enter = move |_: &Event| {
                    let _: bool = hovered_idx.set_if_changed(Some(idx));
                };
                let on_leave = move |_: &Event| {
                    if hovered_idx.get_untracked() == Some(idx) {
                        let _: bool = hovered_idx.set_if_changed(None);
                    }
                };
                let init_item_ov: Option<Style> = if is_cur {
                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                } else {
                    item_ov
                };
                let row_ninth_style: Style = style! {
                    Height::Min(Length::Number(26.0))
                    Width::Min(Length::Number(0.0))
                    Width::Max(Length::Percent(100.0))
                    Flex::Shrink(FlexFactor::One)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                    Paint::Radius(Length::Number(geometry.get_radius_sm()))
                    Paint::Background(init_bg)
                    Layout::Overflow(Overflow::Hidden)
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(init_item_ov);
                let text_tenth_style: Style = style! {
                    Flex::AlignSelf(AlignSelf::Center)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Width::Max(Length::Percent(100.0))
                    Layout::Overflow(Overflow::Hidden)
                    Text::Size(Length::Number(13.0))
                    Text::Weight(if is_cur { FontWeight::SemiBold } else { FontWeight::Normal })
                    Text::Overflow(TextOverflow::Ellipsis)
                    Text::Color(init_fg)
                }
                .with_overrides(label_ov);
                let item: NodeId = view! {
                    row {
                        node_ref: row_id
                        style: row_ninth_style
                        role: A11yRole::Link
                        a11y_label: seg.clone()
                        on_click: on_pick
                        on_pointer_enter: on_enter
                        on_pointer_leave: on_leave
                        text {
                            node_ref: txt_id
                            style: text_tenth_style
                            { seg.as_str() }
                        }
                    }
                };
                owned_nodes.push(row_id);
                owned_nodes.push(txt_id);
                seg_nodes.push((row_id, txt_id));
                row_items.push(item);
            } else {
                row_items.push({
                    let static_ov: Option<Style> = EuvPartStyles::combine_optional(
                        if idx == last_idx {
                            EuvPartStyles::combine_optional(item_ov, active_item_ov)
                        } else {
                            item_ov
                        },
                        label_ov,
                    );
                    let text_ninth_style: Style = style! {
                        Text::Size(Length::Number(13.0))
                        Text::Color(if idx == last_idx { fg_active } else { fg_muted })
                    }
                    .with_overrides(static_ov);
                    view! {
                        text {
                            style: text_ninth_style
                            { seg.as_str() }
                        }
                    }
                });
            }
            if idx < last_idx {
                row_items.push({
                    let text_eighth_style: Style = style! {
                        Text::Size(Length::Number(12.0))
                        Text::Color(fg_muted)
                    }
                    .with_overrides(sep_ov);
                    view! {
                        text {
                            style: text_eighth_style
                            { BREADCRUMB_SEP }
                        }
                    }
                });
            }
        }
        let row_eighth_style: Style = parts.apply_root(
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            row {
                style: row_eighth_style
            }
        };
        if !row_items.is_empty() {
            ctx.append_many(root, row_items.as_slice());
        }
        if let Some(active_sig) = active {
            let handle: SceneHandle = ctx.get_scene().clone();
            let prev_state: Cell<(usize, Option<usize>, ThemeKey)> =
                Cell::new((init_active, None, init_tok.key()));
            let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let next_idx: usize = active_sig.get();
                    let next_hover: Option<usize> = hovered_idx.get();
                    let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                    let (old_idx, old_hover, old_key): (usize, Option<usize>, ThemeKey) =
                        prev_state.replace((next_idx, next_hover, live_tok.key()));
                    let theme_changed: bool = old_key != live_tok.key();
                    if !theme_changed && old_idx == next_idx && old_hover == next_hover {
                        return;
                    }
                    let live_p: ThemePalette = live_tok.get_palette();
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let dirty_t: u16 = DIRTY_TEXT | DIRTY_PAINT;
                            for (idx, &(row_id, txt_id)) in seg_nodes.iter().enumerate() {
                                let affected: bool = theme_changed
                                    || idx == old_idx
                                    || idx == next_idx
                                    || old_hover == Some(idx)
                                    || next_hover == Some(idx);
                                if !affected {
                                    continue;
                                }
                                let is_cur: bool = idx == next_idx;
                                let is_hov: bool = !is_cur && next_hover == Some(idx);
                                let (bg, fg): (Color, Color) =
                                    Self::segment_colors(live_p, is_cur, is_hov);
                                let state_item_ov: Option<Style> = EuvPartStyles::combine_optional(
                                    item_ov,
                                    if is_cur {
                                        active_item_ov
                                    } else if is_hov {
                                        hover_item_ov
                                    } else {
                                        None
                                    },
                                );
                                if let Some(item_count) = tree.get_node_mut(row_id) {
                                    let paint: &mut PaintStyle =
                                        item_count.get_mut_style().get_mut_paint();
                                    let _: &mut PaintStyle = paint.set_background(Some(bg));
                                    EuvPartStyles::reapply_paint_overrides(paint, state_item_ov);
                                    tree.mark_dirty(row_id, DIRTY_PAINT);
                                }
                                if let Some(node_entry) = tree.get_node_mut(txt_id) {
                                    let weight_changed: bool = idx == old_idx || idx == next_idx;
                                    let text: &mut TextStyle =
                                        node_entry.get_mut_style().get_mut_text();
                                    let _: &mut TextStyle = text
                                        .set_weight(if is_cur {
                                            FontWeight::SemiBold
                                        } else {
                                            FontWeight::Normal
                                        })
                                        .set_color(fg);
                                    EuvPartStyles::reapply_text_overrides(text, label_ov);
                                    let mask: u16 = if weight_changed {
                                        dirty_l | dirty_t
                                    } else {
                                        DIRTY_PAINT
                                    };
                                    tree.mark_dirty(txt_id, mask);
                                }
                            }
                        },
                        (),
                    );
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    mark_theme_owned(tree, owned_nodes.as_slice());
                    tree.attach_scope(root, scope);
                },
                (),
            );
        }
        root
    }
}

/// Component rendering implementation for [`EuvPagination`].
impl EuvPagination {
    /// Renders `EuvPagination` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let current: Signal<usize> = self.get_current();
        let total: usize = self.get_total_pages().max(1);
        let bar_h: f32 = geometry.get_control_sm();
        let on_prev = move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = current.try_get_untracked() {
                    {
                        let item_val: &mut usize = &mut updated_value;
                        *item_val = item_val.saturating_sub(1).max(1);
                    }
                    current.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_next = move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = current.try_get_untracked() {
                    {
                        let tex_v: &mut usize = &mut updated_value;
                        *tex_v = tex_v.saturating_add(1).min(total);
                    }
                    current.set(updated_value)
                } else {
                    false
                }
            };
        };
        let parts: &EuvPartStyles = self.get_parts();
        let page_text = move || -> String { format!("{} / {total}", current.get()) };
        let row_sixth_style: Style = parts.apply_root(
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let row_seventh_style: Style = parts.apply(
            EuvUiPart::Indicator,
            style! {
                Height::Size(Length::Number(bar_h))
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
            },
        );
        let text_seventh_style: Style = parts.apply(
            EuvUiPart::Label,
            parts.apply(
                EuvUiPart::Text,
                style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(theme_palette.get_foreground())
                },
            ),
        );
        view! {
            row {
                style: row_sixth_style
                EuvButton {
                    label: PAGE_PREV_LABEL.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_prev
                }
                row {
                    style: row_seventh_style
                    text {
                        style: text_seventh_style
                        { page_text }
                    }
                }
                EuvButton {
                    label: PAGE_NEXT_LABEL.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_next
                }
            }
        }
    }
}

/// Theme-aware contrast-safe paint helpers for `EuvSteps`.
impl EuvSteps {
    /// Resolves `(circle_bg, circle_border, number_fg)` for a step indicator circle.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the step is active or completed.
    ///
    /// # Returns
    ///
    /// - `(Color, Border, Color)` - Paired circle fill, border, and readable step number foreground.
    #[must_use]
    pub fn step_colors(tokens: ThemeTokens, done: bool) -> (Color, Border, Color) {
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        if done {
            let primary: SurfaceColors = theme_palette.surface(SurfaceRole::Primary);
            (
                primary.get_bg(),
                Border::new(0.0, primary.get_border()),
                primary.get_fg(),
            )
        } else {
            let secondary: SurfaceColors = theme_palette.surface(SurfaceRole::Secondary);
            (
                secondary.get_bg(),
                Border::new(geometry.get_border_width(), secondary.get_border()),
                secondary.get_fg(),
            )
        }
    }
}

/// Component rendering implementation for [`EuvSteps`].
impl EuvSteps {
    /// Renders `EuvSteps` into the ambient framework-managed `Context`.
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
        let active: Signal<usize> = self.get_active();
        let Self { labels, .. } = self;
        let init_active: usize = active.get_untracked();
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let ind_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let active_ind_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let mut step_nodes: Vec<(NodeId, NodeId)> = Vec::with_capacity(labels.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(labels.len() * 2);
        let mut row_items: Vec<NodeId> = Vec::with_capacity(labels.len());
        for (idx, label_text) in labels.iter().enumerate() {
            let done: bool = init_active >= idx;
            let (init_bg, init_border, init_fg): (Color, Border, Color) =
                Self::step_colors(init_tok, done);
            let mut circle_id: NodeId = NodeId::default();
            let mut num_id: NodeId = NodeId::default();
            let on_pick = move |_: &Event| {
                let _: bool = active.set_if_changed(idx);
            };
            let row_quaternary_style: Style = style! {
                Flex::AlignItems(AlignItems::Center)
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::One)
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Paint::Radius(Length::Number(init_tok.get_geometry().get_radius_md()))
                Space::Gap(Length::Number(SPACE_SM))
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(item_ov);
            let init_circle_ov: Option<Style> = if done {
                EuvPartStyles::combine_optional(ind_ov, active_ind_ov)
            } else {
                ind_ov
            };
            let row_fifth_style: Style = style! {
                Width::Size(Length::Number(24.0))
                Height::Size(Length::Number(24.0))
                Flex::Shrink(FlexFactor::None)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Layout::Overflow(Overflow::Hidden)
                Paint::Border(Border::new(init_border.get_width(), init_border.get_color()))
                Paint::Background(init_bg)
            }
            .with_overrides(init_circle_ov);
            let text_fifth_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(init_fg)
            };
            let text_sixth_style: Style = style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::Medium)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(theme_palette.get_foreground())
            }
            .with_overrides(label_ov);
            let item: NodeId = view! {
                row {
                    style: row_quaternary_style
                    on_click: on_pick
                    row {
                        node_ref: circle_id
                        style: row_fifth_style
                        text {
                            node_ref: num_id
                            style: text_fifth_style
                            { (idx + 1).to_string() }
                        }
                    }
                    text {
                        style: text_sixth_style
                        { label_text.as_str() }
                    }
                }
            };
            owned_nodes.push(circle_id);
            owned_nodes.push(num_id);
            step_nodes.push((circle_id, num_id));
            row_items.push(item);
        }
        let row_tertiary_style: Style = parts.apply_root(
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            row {
                style: row_tertiary_style
            }
        };
        if !row_items.is_empty() {
            ctx.append_many(root, row_items.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(usize, ThemeKey)> = Cell::new((init_active, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_active: usize = active.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_active, old_key): (usize, ThemeKey) =
                    prev_state.replace((next_active, live_tok.key()));
                let theme_changed: bool = old_key != live_tok.key();
                if !theme_changed && old_active == next_active {
                    return;
                }
                let lo: usize = if theme_changed {
                    0
                } else {
                    old_active.min(next_active)
                };
                let hi: usize = if theme_changed {
                    step_nodes.len()
                } else {
                    old_active.max(next_active).min(step_nodes.len())
                };
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, &(circle_id, num_id)) in step_nodes
                            .iter()
                            .enumerate()
                            .skip(lo)
                            .take(hi.saturating_sub(lo).saturating_add(1))
                        {
                            let done: bool = next_active >= idx;
                            let (bg, border, fg): (Color, Border, Color) =
                                Self::step_colors(live_tok, done);
                            let circle_ov: Option<Style> = if done {
                                EuvPartStyles::combine_optional(ind_ov, active_ind_ov)
                            } else {
                                ind_ov
                            };
                            if let Some(item_count) = tree.get_node_mut(circle_id) {
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle =
                                    paint.set_border(border).set_background(Some(bg));
                                EuvPartStyles::reapply_paint_overrides(paint, circle_ov);
                                tree.mark_dirty(circle_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(num_id) {
                                let text: &mut TextStyle =
                                    node_entry.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text.set_color(fg);
                                EuvPartStyles::reapply_text_overrides(text, circle_ov);
                                tree.mark_dirty(num_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Theme-aware contrast-safe header helpers for `EuvAccordion`.
impl EuvAccordion {
    /// Resolves `(header_bg, title_fg)` for an accordion item header.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the pointer is currently hovering the header.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Paired header background and readable title color.
    #[must_use]
    pub fn header_colors(palette: ThemePalette, hovered: bool) -> (Color, Color) {
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::GhostSurface, false, hovered, false);
        (surface.get_bg(), surface.get_fg())
    }
}

/// Component rendering implementation for [`EuvAccordion`].
impl EuvAccordion {
    /// Renders `EuvAccordion` into the ambient framework-managed `Context`.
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
        let open_index: Signal<Option<usize>> = self.get_open_index();
        let Self { items, .. } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let header_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Header),
            parts.get(EuvUiPart::Trigger),
        );
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let body_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let init_open: Option<usize> = open_index.get_untracked();
        let (init_hover_bg, _): (Color, Color) = Self::header_colors(theme_palette, true);
        let mut entries: Vec<(NodeId, NodeId, NodeId, NodeId, NodeId)> =
            Vec::with_capacity(items.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(items.len() * 4);
        let mut cards: Vec<NodeId> = Vec::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            let is_open: bool = init_open == Some(idx);
            let (init_hdr_bg, init_title_fg): (Color, Color) =
                Self::header_colors(theme_palette, false);
            let mut hdr_id: NodeId = NodeId::default();
            let mut title_id: NodeId = NodeId::default();
            let mut chev_id: NodeId = NodeId::default();
            let mut body_id: NodeId = NodeId::default();
            let mut body_text_id: NodeId = NodeId::default();
            let on_toggle = move |_: &Event| {
                let _: bool = {
                    if let Some(mut updated_value) = open_index.try_get_untracked() {
                        {
                            let cur: &mut Option<usize> = &mut updated_value;
                            *cur = if *cur == Some(idx) { None } else { Some(idx) };
                        }
                        open_index.set(updated_value)
                    } else {
                        false
                    }
                };
            };
            let paint_chev = move |bounds: Rect, display_list: &mut DisplayList| {
                let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                let icon: EuvIconName = if open_index.get_untracked() == Some(idx) {
                    EuvIconName::ChevronDown
                } else {
                    EuvIconName::ArrowRight
                };
                draw_euv_icon(icon, bounds, display_list, live_p.get_muted_foreground());
            };
            let column_tertiary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Paint::Background(theme_palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(item_ov);
            let row_secondary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Paint::Radius(Length::Number(concentric_radius(geometry.get_radius_md(), geometry.get_border_width())))
                Paint::Background(init_hdr_bg)
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(header_ov);
            let text_tertiary_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(14.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(init_title_fg)
            }
            .with_overrides(title_ov);
            let canvas_style: Style = style! {
                Width::Size(Length::Number(12.0))
                Height::Size(Length::Number(12.0))
                Flex::Shrink(FlexFactor::None)
            };
            let column_quaternary_style: Style = style! {
                Layout::Display(if is_open { Display::Flex } else { Display::None })
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(body_ov);
            let mut text_quaternary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(theme_palette.get_muted_foreground())
            };
            EuvPartStyles::reapply_text_overrides(text_quaternary_style.get_mut_text(), body_ov);
            text_quaternary_style = text_quaternary_style.with_overrides(text_ov);
            let card: NodeId = view! {
                column {
                    style: column_tertiary_style
                    row {
                        node_ref: hdr_id
                        style: row_secondary_style
                        role: A11yRole::Button
                        a11y_label: item.get_title().clone()
                        a11y_expanded: Some(is_open)
                        focusable: true
                        on_click: on_toggle
                        text {
                            node_ref: title_id
                            style: text_tertiary_style
                            { item.get_title().as_str() }
                        }
                        canvas {
                            node_ref: chev_id
                            style: canvas_style
                            painter: paint_chev
                        }
                    }
                    column {
                        node_ref: body_id
                        style: column_quaternary_style
                        text {
                            node_ref: body_text_id
                            style: text_quaternary_style
                            { item.get_content().as_str() }
                        }
                    }
                }
            };
            owned_nodes.push(hdr_id);
            owned_nodes.push(title_id);
            owned_nodes.push(chev_id);
            owned_nodes.push(body_text_id);
            entries.push((hdr_id, title_id, chev_id, body_id, body_text_id));
            cards.push(card);
        }
        let column_secondary_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            column {
                style: column_secondary_style
            }
        };
        if !cards.is_empty() {
            ctx.append_many(root, cards.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let entries_init: Vec<(NodeId, NodeId, NodeId, NodeId, NodeId)> = entries.clone();
        let prev_state: Cell<(Option<usize>, ThemeKey)> = Cell::new((init_open, init_tok.key()));
        let run_acc_scope = move |_: Scope| -> Effect {
            let acc_eff = move || {
                let next_open: Option<usize> = open_index.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_open, old_key): (Option<usize>, ThemeKey) =
                    prev_state.replace((next_open, live_tok.key()));
                let theme_changed: bool = old_key != live_tok.key();
                if !theme_changed && old_open == next_open {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                let entries_slice: &[(NodeId, NodeId, NodeId, NodeId, NodeId)] = entries.as_slice();
                let write_acc = move |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    if old_open != next_open {
                        if let Some(old_idx) = old_open
                            && let Some(&(_, _, old_chev, old_body, _)) = entries_slice.get(old_idx)
                        {
                            tree.cancel_subtree_transitions(old_body);
                            if let Some(item_count) = tree.get_node_mut(old_body) {
                                let st: &mut Style = item_count.get_mut_style();
                                let _: &mut LayoutStyle =
                                    st.get_mut_layout().set_display(Display::None);
                                let _: &mut PaintStyle = st.get_mut_paint().set_opacity(1.0);
                                tree.mark_dirty(old_body, dirty_l | DIRTY_PAINT);
                            }
                            tree.mark_dirty(old_chev, DIRTY_PAINT);
                        }
                        if let Some(new_idx) = next_open
                            && let Some(&(_, _, new_chev, new_body, _)) = entries_slice.get(new_idx)
                        {
                            tree.cancel_subtree_transitions(new_body);
                            if let Some(node_entry) = tree.get_node_mut(new_body) {
                                let st: &mut Style = node_entry.get_mut_style();
                                let _: &mut LayoutStyle =
                                    st.get_mut_layout().set_display(Display::Flex);
                                let _: &mut PaintStyle = st.get_mut_paint().set_opacity(0.0);
                                tree.mark_dirty(new_body, dirty_l | DIRTY_PAINT);
                            }
                            tree.start_transition(
                                *NodeTransition::fade(
                                    new_body,
                                    0.0,
                                    1.0,
                                    motion_duration(MOTION_MICRO_SECS),
                                    false,
                                )
                                .set_easing(MOTION_EASE_ENTER),
                            );
                            tree.mark_dirty(new_chev, DIRTY_PAINT);
                        }
                    }
                    if theme_changed {
                        let (hdr_bg, title_fg): (Color, Color) = Self::header_colors(live_p, false);
                        let (hover_bg, _): (Color, Color) = Self::header_colors(live_p, true);
                        for &(hdr_id, title_id, chev_id, _, body_text_id) in entries_slice.iter() {
                            if let Some(normal_vec) = tree.get_node_mut(hdr_id) {
                                let paint: &mut PaintStyle =
                                    normal_vec.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(hdr_bg));
                                EuvPartStyles::reapply_paint_overrides(paint, header_ov);
                                let mut hover_paint: PaintStyle = *paint;
                                let _: &mut PaintStyle = hover_paint.set_background(Some(hover_bg));
                                EuvPartStyles::reapply_paint_overrides(&mut hover_paint, header_ov);
                                let _: &mut SceneNode =
                                    normal_vec.set_hover_style(Some(hover_paint));
                                tree.mark_dirty(hdr_id, DIRTY_PAINT);
                            }
                            if let Some(total_len) = tree.get_node_mut(title_id) {
                                let text: &mut TextStyle = total_len.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text.set_color(title_fg);
                                EuvPartStyles::reapply_text_overrides(text, title_ov);
                                tree.mark_dirty(title_id, DIRTY_PAINT);
                            }
                            if let Some(body_text) = tree.get_node_mut(body_text_id) {
                                let text: &mut TextStyle = body_text.get_mut_style().get_mut_text();
                                let _: &mut TextStyle =
                                    text.set_color(live_p.get_muted_foreground());
                                EuvPartStyles::reapply_text_overrides(text, body_ov);
                                EuvPartStyles::reapply_text_overrides(text, text_ov);
                                tree.mark_dirty(body_text_id, DIRTY_PAINT);
                            }
                            tree.mark_dirty(chev_id, DIRTY_PAINT);
                        }
                    }
                };
                handle.with_write(write_acc, ());
            };
            Effect::new(acc_eff)
        };
        let (scope, _): (Scope, Effect) = Scope::run(run_acc_scope);
        let init_acc_write = move |tree: &mut SceneTree| {
            for &(hdr_id, _, _, _, _) in entries_init.iter() {
                if let Some(hdr_node) = tree.get_node_mut(hdr_id) {
                    let mut hover_paint: PaintStyle = hdr_node.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(init_hover_bg));
                    EuvPartStyles::reapply_paint_overrides(&mut hover_paint, header_ov);
                    let _: &mut SceneNode = hdr_node.set_hover_style(Some(hover_paint));
                }
            }
            mark_theme_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(root, scope);
        };
        ctx.get_scene().with_write(init_acc_write, ());
        root
    }
}

/// Theme-aware contrast-safe row helpers for `EuvToc`.
impl EuvToc {
    /// Resolves `(row_bg, label_fg)` for a table-of-contents row state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this heading is active.
    /// - `bool` - Whether the pointer is currently hovering this row.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Paired row background and readable label color.
    #[must_use]
    pub fn row_colors(palette: ThemePalette, active: bool, hovered: bool) -> (Color, Color) {
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::NavItem, active, hovered, false);
        (surface.get_bg(), surface.get_fg())
    }
}

/// Component rendering implementation for [`EuvToc`].
impl EuvToc {
    /// Renders `EuvToc` into the ambient framework-managed `Context`.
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
        let active: Signal<usize> = self.get_active();
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
        let Self { headings, .. } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_item_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let init_active: usize = active.get_untracked();
        let outer_radius: f32 = geometry.get_radius_lg();
        let row_radius: f32 = concentric_radius(outer_radius, CONTROL_INSET);
        let mut row_entries: Vec<(NodeId, NodeId)> = Vec::with_capacity(headings.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(headings.len() * 2);
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(headings.len());
        for (idx, height_val) in headings.iter().enumerate() {
            let is_cur: bool = init_active == idx;
            let (init_bg, init_fg): (Color, Color) = Self::row_colors(theme_palette, is_cur, false);
            let mut row_id: NodeId = NodeId::default();
            let mut lbl_id: NodeId = NodeId::default();
            let on_pick = move |_: &Event| {
                let _: bool = active.set_if_changed(idx);
            };
            let on_enter = move |_: &Event| {
                let _: bool = hovered_idx.set_if_changed(Some(idx));
            };
            let on_leave = move |_: &Event| {
                if hovered_idx.get_untracked() == Some(idx) {
                    let _: bool = hovered_idx.set_if_changed(None);
                }
            };
            let init_row_ov: Option<Style> = if is_cur {
                EuvPartStyles::combine_optional(item_ov, active_item_ov)
            } else {
                item_ov
            };
            let row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Paint::Radius(Length::Number(row_radius))
                Paint::Background(init_bg)
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(init_row_ov);
            let text_secondary_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(13.0))
                Text::Color(init_fg)
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            }
            .with_overrides(label_ov);
            let row_node: NodeId = view! {
                row {
                    node_ref: row_id
                    style: row_style
                    on_click: on_pick
                    on_pointer_enter: on_enter
                    on_pointer_leave: on_leave
                    text {
                        node_ref: lbl_id
                        style: text_secondary_style
                        { height_val.as_str() }
                    }
                }
            };
            owned_nodes.push(row_id);
            owned_nodes.push(lbl_id);
            row_entries.push((row_id, lbl_id));
            row_nodes.push(row_node);
        }
        let column_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(CONTROL_INSET))
                Paint::Background(theme_palette.get_muted())
                Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
                Paint::Radius(Length::Number(outer_radius))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let text_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(theme_palette.get_muted_foreground())
        }
        .with_overrides(title_ov);
        let root: NodeId = view! {
            column {
                style: column_style
                text {
                    style: text_style
                    { TOC_HEADING_DEFAULT }
                }
            }
        };
        if !row_nodes.is_empty() {
            ctx.append_many(root, row_nodes.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(usize, Option<usize>, ThemeKey)> =
            Cell::new((init_active, None, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_active: usize = active.get();
                let next_hover: Option<usize> = hovered_idx.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_active, old_hover, old_key): (usize, Option<usize>, ThemeKey) =
                    prev_state.replace((next_active, next_hover, live_tok.key()));
                let theme_changed: bool = old_key != live_tok.key();
                if !theme_changed && old_active == next_active && old_hover == next_hover {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, &(row_id, lbl_id)) in row_entries.iter().enumerate() {
                            let affected: bool = theme_changed
                                || idx == old_active
                                || idx == next_active
                                || old_hover == Some(idx)
                                || next_hover == Some(idx);
                            if !affected {
                                continue;
                            }
                            let is_cur: bool = idx == next_active;
                            let is_hov: bool = !is_cur && next_hover == Some(idx);
                            let (bg, fg): (Color, Color) = Self::row_colors(live_p, is_cur, is_hov);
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
                            if let Some(item_count) = tree.get_node_mut(row_id) {
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(bg));
                                EuvPartStyles::reapply_paint_overrides(paint, state_row_ov);
                                tree.mark_dirty(row_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(lbl_id) {
                                let text: &mut TextStyle =
                                    node_entry.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text.set_color(fg);
                                EuvPartStyles::reapply_text_overrides(text, label_ov);
                                tree.mark_dirty(lbl_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
