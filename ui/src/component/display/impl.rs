use super::*;

/// Tone color resolution helper for `EuvTone`.
impl EuvTone {
    /// Resolves `(background, foreground)` colors for this tone under `palette`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Semantic tone.
    /// - `ThemePalette` - Active theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Background and foreground colors.
    #[inline(always)]
    #[must_use]
    pub fn colors(&self, palette: ThemePalette) -> (Color, Color) {
        let role: SurfaceRole = match *self {
            Self::Neutral => SurfaceRole::Secondary,
            Self::Primary => SurfaceRole::Primary,
            Self::Success => SurfaceRole::Success,
            Self::Warning => SurfaceRole::Warning,
            Self::Destructive => SurfaceRole::Destructive,
        };
        let surface: SurfaceColors = palette.surface(role);
        (surface.get_bg(), surface.get_fg())
    }
}

/// Fluent tone builder for `EuvBadge`.
impl EuvBadge {
    /// Overrides the semantic tone fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source badge.
    /// - `EuvTone` - Target semantic tone.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated badge.
    #[must_use]
    pub fn tone(mut self, tone: EuvTone) -> Self {
        self.set_tone(tone);
        self
    }
}

/// Declarative `#[component]` implementation for `EuvBadge`.
#[component]
/// Inherent implementation of [`EuvBadge`].
impl EuvBadge {
    /// Renders `EuvBadge` into the ambient framework-managed `Context`.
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
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let (bg, fg): (Color, Color) = self.get_tone().colors(p);
        let Self { label, .. } = self;
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_height(Length::Px(24.0))
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center)
            .set_padding(Edges::symmetric(0.0, SPACE_SM))
            .set_overflow(Overflow::Hidden);
        row_st
            .get_mut_paint()
            .set_background(Some(bg))
            .set_border(Border::new(
                g.get_border_width(),
                p.get_border().with_alpha(72),
            ))
            .set_radius(CornerRadius::all(RADIUS_PILL));
        let mut txt_st: Style = Style::default();
        txt_st
            .get_mut_text()
            .set_font_size(11.0)
            .set_weight(FontWeight::SemiBold)
            .set_color(fg)
            .set_align(TextAlign::Center)
            .set_overflow(TextOverflow::Ellipsis);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(label.clone(), txt_st);
                tree.append_child(root, txt_id);
                root
            },
            NodeId::default(),
        )
    }
}

/// Declarative `#[component]` implementation for `EuvAlert`.
#[component]
/// Inherent implementation of [`EuvAlert`].
impl EuvAlert {
    /// Renders `EuvAlert` into the ambient framework-managed `Context`.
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
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let (accent, _): (Color, Color) = self.get_tone().colors(p);
        let muted_surface: SurfaceColors = p.surface(SurfaceRole::Muted);
        let border_col: Color = match self.get_tone() {
            EuvTone::Primary | EuvTone::Neutral => p.get_border(),
            _ => accent.with_alpha(152),
        };
        let Self {
            title,
            description,
            style,
            ..
        } = self;
        let mut col_st: Style = Style::default();
        col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_padding(Edges::all(SPACE_MD))
            .set_row_gap(SPACE_XS)
            .set_column_gap(SPACE_XS)
            .set_overflow(Overflow::Hidden);
        col_st
            .get_mut_paint()
            .set_background(Some(muted_surface.get_bg()))
            .set_border(Border::new(g.get_border_width().max(0.0), border_col))
            .set_radius(CornerRadius::all(g.get_radius_md().max(0.0)));
        col_st = col_st.with_overrides(*style);
        let mut title_st: Style = Style::default();
        title_st.get_mut_layout().set_width(Length::Percent(100.0));
        title_st
            .get_mut_text()
            .set_font_size(14.0)
            .set_weight(FontWeight::SemiBold)
            .set_color(muted_surface.get_fg());
        let mut desc_st: Style = Style::default();
        desc_st.get_mut_layout().set_width(Length::Percent(100.0));
        desc_st
            .get_mut_text()
            .set_font_size(13.0)
            .set_color(p.get_muted_foreground());
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(col_st);
                let title_id: NodeId = tree.create_text(title.clone(), title_st);
                let desc_id: NodeId = tree.create_text(description.clone(), desc_st);
                tree.append_children(root, &[title_id, desc_id]);
                root
            },
            NodeId::default(),
        )
    }
}

/// Declarative `#[component]` implementation for `EuvProgress`.
#[component]
/// Inherent implementation of [`EuvProgress`].
impl EuvProgress {
    /// Renders `EuvProgress` into the ambient framework-managed `Context`.
    ///
    /// Track and fill share `RADIUS_PILL` with crisp, fringe-free end caps: `pct <= 0.001` renders track only,
    /// `pct >= 0.999` renders fill only, and intermediate percentages paint non-overlapping clipped pill halves
    /// while always reading live theme tokens.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let mut track_st: Style = style! {
            width: Length::Percent(100.0)
            height: Length::Px(8.0)
            radius: RADIUS_PILL
            overflow: Overflow::Hidden
        };
        track_st = track_st.with_overrides(self.get_style());
        if let Length::Px(px) = track_st.get_layout().get_height() {
            let clamped: f32 = if px > 0.0 { px.max(4.0) } else { 8.0 };
            let _: &mut LayoutStyle = track_st.get_mut_layout().set_height(Length::Px(clamped));
        }
        let frac: f32 = self.get_value().clamp(0.0, 1.0);
        let paint_progress = move |bounds: Rect, dl: &mut DisplayList| {
            let p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            let pill: CornerRadius = CornerRadius::all(RADIUS_PILL);
            if frac <= 0.001 {
                dl.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: p.get_secondary(),
                    radius: pill,
                    border: Border::default(),
                });
                return;
            }
            if frac >= 0.999 {
                dl.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: p.get_primary(),
                    radius: pill,
                    border: Border::default(),
                });
                return;
            }
            let total_w: f32 = bounds.get_width();
            let split_w: f32 = (total_w * frac).round().clamp(0.0, total_w);
            if split_w <= 0.0 {
                dl.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: p.get_secondary(),
                    radius: pill,
                    border: Border::default(),
                });
                return;
            }
            if split_w >= total_w {
                dl.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: p.get_primary(),
                    radius: pill,
                    border: Border::default(),
                });
                return;
            }
            let x: f32 = bounds.get_x();
            let y: f32 = bounds.get_y();
            let track_h: f32 = bounds.get_height();
            dl.push(DrawCommand::PushClip(Rect::new(x, y, split_w, track_h)));
            dl.push(DrawCommand::FillRoundedRect {
                rect: bounds,
                color: p.get_primary(),
                radius: pill,
                border: Border::default(),
            });
            dl.push(DrawCommand::PopClip);
            dl.push(DrawCommand::PushClip(Rect::new(
                x + split_w,
                y,
                (total_w - split_w).max(0.0),
                track_h,
            )));
            dl.push(DrawCommand::FillRoundedRect {
                rect: bounds,
                color: p.get_secondary(),
                radius: pill,
                border: Border::default(),
            });
            dl.push(DrawCommand::PopClip);
        };
        view! {
            canvas {
                style: track_st
                painter: paint_progress
            }
        }
    }
}

/// Window calculation, clamped scrolling, and reactive mounting for `EuvVirtualList`.
impl EuvVirtualList {
    /// Sets the visible scroll viewport height in logical pixels fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source virtual list.
    /// - `f32` - Viewport height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated virtual list.
    #[must_use]
    pub fn viewport_height(mut self, height: f32) -> Self {
        self.set_viewport_height(height);
        self
    }

    /// Sets the overscan row count mounted above and below the viewport fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source virtual list.
    /// - `usize` - Number of extra rows to mount per edge.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated virtual list.
    #[must_use]
    pub fn overscan(mut self, overscan: usize) -> Self {
        self.set_overscan(overscan);
        self
    }

    /// Resolves effective viewport height (defaulting to `320.0` when unset).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list configuration.
    ///
    /// # Returns
    ///
    /// - `f32` - Resolved viewport height in logical pixels.
    #[must_use]
    fn resolved_viewport_height(&self) -> f32 {
        let h: f32 = self.get_viewport_height();
        if h > 0.0 { h } else { 320.0 }
    }

    /// Returns the maximum valid scroll Y offset in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list configuration.
    ///
    /// # Returns
    ///
    /// - `f32` - Upper scroll bound `>= 0.0`.
    #[must_use]
    pub fn max_scroll_y(&self) -> f32 {
        let total_h: f32 = (self.get_total_items() as f32) * self.get_item_height().max(1.0);
        (total_h - self.resolved_viewport_height().max(1.0)).max(0.0)
    }

    /// Advances the reactive scroll offset by `delta_y`, clamped to `[0.0, max_scroll_y()]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list configuration.
    /// - `f32` - Incremental vertical scroll delta in logical pixels.
    pub fn scroll_by(&self, delta_y: f32) {
        let max_y: f32 = self.max_scroll_y();
        let next: f32 = (self.get_scroll_y().get_untracked() + delta_y).clamp(0.0, max_y);
        let _: bool = self.get_scroll_y().set_if_changed(next);
    }

    /// Computes the `(start_index, end_index_exclusive)` window of rows visible in the viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list configuration.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Half-open range of indices to materialize.
    #[must_use]
    pub fn visible_range(&self) -> (usize, usize) {
        let total: usize = self.get_total_items();
        if total == 0 {
            return (0, 0);
        }
        let item_h: f32 = self.get_item_height().max(1.0);
        let view_h: f32 = self.resolved_viewport_height().max(1.0);
        let scroll_y: f32 = self
            .get_scroll_y()
            .get_untracked()
            .clamp(0.0, self.max_scroll_y());
        let overscan: usize = if self.get_overscan() == 0 {
            3
        } else {
            self.get_overscan()
        };
        let first_vis: usize = (scroll_y / item_h).floor() as usize;
        let vis_count: usize = (view_h / item_h).ceil() as usize;
        let start: usize = first_vis.saturating_sub(overscan);
        let end: usize = (first_vis + vis_count + overscan).min(total);
        (start, end)
    }

    /// Mounts a reactive clipped scrollable list returning a controller handle for O(1) stable-ID single-row patches and refreshes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list configuration.
    /// - `F` - Zero-context row builder closure taking `usize` row index and returning `NodeId`.
    ///
    /// # Returns
    ///
    /// - `EuvVirtualListHandle` - Mounted viewport root and targeted single-row update controller.
    #[must_use]
    pub fn mount_with_handle<F>(&self, row_builder: F) -> EuvVirtualListHandle
    where
        F: FnMut(usize) -> NodeId + 'static,
    {
        let mut ctx: Context = current_context();
        let live_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = live_tok.get_palette();
        let g: ThemeGeometry = live_tok.get_geometry();
        let scroll_sig: Signal<f32> = self.get_scroll_y();
        let total_items: usize = self.get_total_items();
        let overscan: usize = if self.get_overscan() == 0 {
            3
        } else {
            self.get_overscan()
        };
        let view_h: f32 = self.resolved_viewport_height().max(1.0);
        let builder_cell: Rc<RefCell<dyn FnMut(usize) -> NodeId + 'static>> =
            Rc::new(RefCell::new(row_builder));
        let builder_for_effect: Rc<RefCell<dyn FnMut(usize) -> NodeId + 'static>> =
            Rc::clone(&builder_cell);
        let border_w: f32 = g.get_border_width();
        let inner_view_h: f32 = (view_h - border_w * 2.0).max(1.0);
        let item_h: f32 = self.get_item_height().max(1.0);
        let vis_count: usize = (view_h / item_h).ceil() as usize;
        let total_h: f32 = (total_items as f32) * item_h;
        let max_scroll: f32 = (total_h - inner_view_h).max(0.0);
        let max_scroll_range: f32 = self.max_scroll_y();
        let on_vlist_scroll = move |ev: &UiEvent| {
            if let UiEventKind::Scroll(delta) = ev.get_kind() {
                let next: f32 = (scroll_sig.get_untracked() + delta.get_y()).clamp(0.0, max_scroll);
                let _: bool = scroll_sig.set_if_changed(next);
            }
        };
        let container: NodeId = view! {
            scroll {
                style: {
                    Style::default().column()
                    width: Length::Percent(100.0)
                    height: Length::Px(view_h)
                    background: p.get_card()
                    border: (border_w, p.get_border())
                    radius: g.get_radius_md()
                }
                on_scroll: on_vlist_scroll
            }
        };
        let mut rows_host_style: Style = Style::default();
        rows_host_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0));
        let rows_host: NodeId = ctx.view(rows_host_style);
        ctx.append(container, rows_host);
        let init_scroll: f32 = scroll_sig.get_untracked().clamp(0.0, max_scroll);
        ctx.set_virtual_scroll(container, init_scroll, total_h);
        let scene_for_rows: SceneHandle = ctx.get_scene().clone();
        let scene_for_handle: SceneHandle = scene_for_rows.clone();
        let ctx_for_rows: Context = ctx.clone();
        let ctx_for_handle: Context = ctx.clone();
        let window: Rc<RefCell<VecDeque<(usize, Scope, NodeId)>>> =
            Rc::new(RefCell::new(VecDeque::new()));
        let window_effect: Rc<RefCell<VecDeque<(usize, Scope, NodeId)>>> = Rc::clone(&window);
        let window_handle: Rc<RefCell<VecDeque<(usize, Scope, NodeId)>>> = Rc::clone(&window);
        let (vlist_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let window_cleanup: Rc<RefCell<VecDeque<(usize, Scope, NodeId)>>> = Rc::clone(&window);
            on_cleanup(move || {
                if let Ok(mut guard) = window_cleanup.try_borrow_mut() {
                    while let Some((_, row_scope, _)) = guard.pop_front() {
                        row_scope.dispose();
                    }
                }
            });
            let mut current_range: (usize, usize) = (0, 0);
            let mut initialized: bool = false;
            let mut retired_scopes: Vec<Scope> = Vec::new();
            let mut retired_nodes: Vec<NodeId> = Vec::new();
            let mut built_prefix: Vec<(usize, Scope, NodeId)> = Vec::new();
            let mut built_suffix: Vec<(usize, Scope, NodeId)> = Vec::new();
            let mut next_children: Vec<NodeId> = Vec::new();
            Effect::new(move || {
                let raw_scroll: f32 = scroll_sig.get();
                let cur_scroll: f32 = raw_scroll.clamp(0.0, max_scroll);
                let (new_start, new_end): (usize, usize) = if total_items == 0 {
                    (0, 0)
                } else {
                    let clamped_for_range: f32 = raw_scroll.clamp(0.0, max_scroll_range);
                    let first_vis: usize = (clamped_for_range / item_h).floor() as usize;
                    let start: usize = first_vis.saturating_sub(overscan);
                    let end: usize = (first_vis + vis_count + overscan).min(total_items);
                    (start, end)
                };
                let local_scroll_y: f32 = (cur_scroll - (new_start as f32) * item_h).max(0.0);
                if initialized && (new_start, new_end) == current_range {
                    scene_for_rows.with_write(
                        |tree: &mut SceneTree| {
                            tree.set_virtual_scroll(container, cur_scroll, total_h);
                            tree.set_scroll_offset(container, Point::new(0.0, local_scroll_y));
                        },
                        (),
                    );
                    return;
                }
                let (old_start, old_end): (usize, usize) = current_range;
                let has_overlap: bool = initialized
                    && old_start < old_end
                    && new_start < new_end
                    && new_start < old_end
                    && old_start < new_end;
                retired_scopes.clear();
                retired_nodes.clear();
                let (prefix_start, prefix_end, suffix_start, suffix_end): (
                    usize,
                    usize,
                    usize,
                    usize,
                ) = if has_overlap {
                    if let Ok(mut guard) = window_effect.try_borrow_mut() {
                        while let Some(&(idx, _, _)) = guard.front() {
                            if idx < new_start {
                                if let Some((_, scope, node_id)) = guard.pop_front() {
                                    retired_scopes.push(scope);
                                    retired_nodes.push(node_id);
                                }
                            } else {
                                break;
                            }
                        }
                        while let Some(&(idx, _, _)) = guard.back() {
                            if idx >= new_end {
                                if let Some((_, scope, node_id)) = guard.pop_back() {
                                    retired_scopes.push(scope);
                                    retired_nodes.push(node_id);
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    let keep_start: usize = old_start.max(new_start);
                    let keep_end: usize = old_end.min(new_end);
                    (new_start, keep_start, keep_end, new_end)
                } else {
                    if let Ok(mut guard) = window_effect.try_borrow_mut() {
                        retired_scopes.reserve(guard.len());
                        retired_nodes.reserve(guard.len());
                        while let Some((_, scope, node_id)) = guard.pop_front() {
                            retired_scopes.push(scope);
                            retired_nodes.push(node_id);
                        }
                    }
                    (new_start, new_end, new_end, new_end)
                };
                for retired in retired_scopes.drain(..) {
                    retired.dispose();
                }
                let prefix_len: usize = prefix_end.saturating_sub(prefix_start);
                let suffix_len: usize = suffix_end.saturating_sub(suffix_start);
                built_prefix.clear();
                built_suffix.clear();
                if prefix_len > 0 || suffix_len > 0 {
                    built_prefix.reserve(prefix_len);
                    built_suffix.reserve(suffix_len);
                    untracked(|| {
                        with_context(ctx_for_rows.clone(), || {
                            if let Ok(mut build_row) = builder_for_effect.try_borrow_mut() {
                                for idx in prefix_start..prefix_end {
                                    let (row_scope, row_node): (Scope, NodeId) =
                                        Scope::run(|_: Scope| build_row(idx));
                                    built_prefix.push((idx, row_scope, row_node));
                                }
                                for idx in suffix_start..suffix_end {
                                    let (row_scope, row_node): (Scope, NodeId) =
                                        Scope::run(|_: Scope| build_row(idx));
                                    built_suffix.push((idx, row_scope, row_node));
                                }
                            }
                        });
                    });
                }
                next_children.clear();
                next_children.reserve(new_end.saturating_sub(new_start));
                if let Ok(mut guard) = window_effect.try_borrow_mut() {
                    for entry in built_prefix.drain(..).rev() {
                        guard.push_front(entry);
                    }
                    for entry in built_suffix.drain(..) {
                        guard.push_back(entry);
                    }
                    for &(_, _, node_id) in guard.iter() {
                        next_children.push(node_id);
                    }
                }
                current_range = (new_start, new_end);
                initialized = true;
                scene_for_rows.with_write(
                    |tree: &mut SceneTree| {
                        for old_node in retired_nodes.drain(..) {
                            tree.dispose_subtree(old_node);
                        }
                        let _: bool =
                            tree.set_children_detached(rows_host, next_children.as_slice());
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let dirty_c: u16 = DIRTY_CHILDREN | DIRTY_PAINT;
                        tree.mark_dirty(rows_host, dirty_l | dirty_c);
                        tree.set_virtual_scroll(container, cur_scroll, total_h);
                        tree.set_scroll_offset(container, Point::new(0.0, local_scroll_y));
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(container, vlist_scope);
            },
            (),
        );
        EuvVirtualListHandle {
            container,
            rows_host,
            scene: scene_for_handle,
            ctx: ctx_for_handle,
            window: window_handle,
            builder: builder_cell,
        }
    }

    /// Mounts a reactive clipped scrollable list materializing only the visible row window as `scroll_y` changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list configuration.
    /// - `F` - Zero-context row builder closure taking `usize` row index and returning `NodeId`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted reactive scroll viewport handle.
    pub fn mount_with<F>(&self, row_builder: F) -> NodeId
    where
        F: FnMut(usize) -> NodeId + 'static,
    {
        self.mount_with_handle(row_builder).root()
    }

    /// Mounts a zero-allocation pooled virtual list that recycles mounted row subtrees and rebinds them in place on scroll.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list configuration.
    /// - `Init` - Factory constructing one reusable row subtree `(row_root, row_state)` per pool slot.
    /// - `Bind` - In-place binder updating a recycled row's `row_state` for a new item index inside `SceneTree`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted reactive scroll viewport handle.
    pub fn mount_pooled<S, Init, Bind>(&self, mut create_row: Init, mut bind_row: Bind) -> NodeId
    where
        S: 'static,
        Init: FnMut() -> (NodeId, S) + 'static,
        Bind: FnMut(&mut S, usize, &mut SceneTree) + 'static,
    {
        let mut ctx: Context = current_context();
        let live_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = live_tok.get_palette();
        let g: ThemeGeometry = live_tok.get_geometry();
        let scroll_sig: Signal<f32> = self.get_scroll_y();
        let total_items: usize = self.get_total_items();
        let overscan: usize = if self.get_overscan() == 0 {
            3
        } else {
            self.get_overscan()
        };
        let view_h: f32 = self.resolved_viewport_height().max(1.0);
        let border_w: f32 = g.get_border_width();
        let inner_view_h: f32 = (view_h - border_w * 2.0).max(1.0);
        let item_h: f32 = self.get_item_height().max(1.0);
        let vis_count: usize = (view_h / item_h).ceil() as usize;
        let total_h: f32 = (total_items as f32) * item_h;
        let max_scroll: f32 = (total_h - inner_view_h).max(0.0);
        let max_scroll_range: f32 = self.max_scroll_y();
        let on_vlist_scroll = move |ev: &UiEvent| {
            if let UiEventKind::Scroll(delta) = ev.get_kind() {
                let next: f32 = (scroll_sig.get_untracked() + delta.get_y()).clamp(0.0, max_scroll);
                let _: bool = scroll_sig.set_if_changed(next);
            }
        };
        let container: NodeId = view! {
            scroll {
                style: {
                    Style::default().column()
                    width: Length::Percent(100.0)
                    height: Length::Px(view_h)
                    background: p.get_card()
                    border: (border_w, p.get_border())
                    radius: g.get_radius_md()
                }
                on_scroll: on_vlist_scroll
            }
        };
        let mut rows_host_style: Style = Style::default();
        rows_host_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0));
        let rows_host: NodeId = ctx.view(rows_host_style);
        ctx.append(container, rows_host);
        let init_scroll: f32 = scroll_sig.get_untracked().clamp(0.0, max_scroll);
        ctx.set_virtual_scroll(container, init_scroll, total_h);
        let _: usize = overscan;
        let max_pool_slots: usize = vis_count.saturating_add(1).min(total_items);
        let spare_pool_rc: Rc<RefCell<Vec<(NodeId, S)>>> =
            Rc::new(RefCell::new(Vec::with_capacity(max_pool_slots)));
        untracked(|| {
            with_context(ctx.clone(), || {
                let mut pool_guard: RefMut<'_, Vec<(NodeId, S)>> = spare_pool_rc.borrow_mut();
                for _ in 0..max_pool_slots {
                    pool_guard.push(create_row());
                }
            });
        });
        let scene_for_rows: SceneHandle = ctx.get_scene().clone();
        let scene_for_cleanup: SceneHandle = ctx.get_scene().clone();
        let spare_for_cleanup: Rc<RefCell<Vec<(NodeId, S)>>> = Rc::clone(&spare_pool_rc);
        let (vlist_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            on_cleanup(move || {
                let detached: Vec<(NodeId, S)> = take(&mut *spare_for_cleanup.borrow_mut());
                if !detached.is_empty() {
                    scene_for_cleanup.with_write(
                        |tree: &mut SceneTree| {
                            for (node_id, _) in detached.into_iter() {
                                tree.dispose_subtree(node_id);
                            }
                        },
                        (),
                    );
                }
            });
            let mut active_window: VecDeque<(usize, NodeId, S)> =
                VecDeque::with_capacity(max_pool_slots);
            let mut next_children: Vec<NodeId> = Vec::with_capacity(max_pool_slots);
            let mut current_range: (usize, usize) = (0, 0);
            let mut initialized: bool = false;
            Effect::new(move || {
                let raw_scroll: f32 = scroll_sig.get();
                let cur_scroll: f32 = raw_scroll.clamp(0.0, max_scroll);
                let (new_start, new_end): (usize, usize) = if total_items == 0 {
                    (0, 0)
                } else {
                    let clamped_for_range: f32 = raw_scroll.clamp(0.0, max_scroll_range);
                    let first_vis: usize = (clamped_for_range / item_h).floor() as usize;
                    let start: usize = first_vis.min(total_items.saturating_sub(max_pool_slots));
                    let end: usize = start.saturating_add(max_pool_slots).min(total_items);
                    (start, end)
                };
                let local_scroll_y: f32 = (cur_scroll - (new_start as f32) * item_h).max(0.0);
                if initialized && (new_start, new_end) == current_range {
                    scene_for_rows.with_write(
                        |tree: &mut SceneTree| {
                            tree.set_virtual_scroll(container, cur_scroll, total_h);
                            tree.set_scroll_offset(container, Point::new(0.0, local_scroll_y));
                        },
                        (),
                    );
                    return;
                }
                let (old_start, old_end): (usize, usize) = current_range;
                let new_len: usize = new_end.saturating_sub(new_start);
                if initialized && new_len == active_window.len() {
                    current_range = (new_start, new_end);
                    scene_for_rows.with_write(
                        |tree: &mut SceneTree| {
                            for (entry, idx) in active_window.iter_mut().zip(new_start..new_end) {
                                if entry.0 != idx {
                                    entry.0 = idx;
                                    bind_row(&mut entry.2, idx, tree);
                                }
                            }
                            tree.set_virtual_scroll(container, cur_scroll, total_h);
                            tree.set_scroll_offset(container, Point::new(0.0, local_scroll_y));
                        },
                        (),
                    );
                    return;
                }
                let has_overlap: bool = initialized
                    && old_start < old_end
                    && new_start < new_end
                    && new_start < old_end
                    && old_start < new_end;
                let (prefix_start, prefix_end, suffix_start, suffix_end): (
                    usize,
                    usize,
                    usize,
                    usize,
                ) = {
                    let Ok(mut spare_pool) = spare_pool_rc.try_borrow_mut() else {
                        return;
                    };
                    if has_overlap {
                        while let Some(&(idx, _, _)) = active_window.front() {
                            if idx < new_start {
                                if let Some((_, node_id, state)) = active_window.pop_front() {
                                    spare_pool.push((node_id, state));
                                }
                            } else {
                                break;
                            }
                        }
                        while let Some(&(idx, _, _)) = active_window.back() {
                            if idx >= new_end {
                                if let Some((_, node_id, state)) = active_window.pop_back() {
                                    spare_pool.push((node_id, state));
                                }
                            } else {
                                break;
                            }
                        }
                        let keep_start: usize = old_start.max(new_start);
                        let keep_end: usize = old_end.min(new_end);
                        (new_start, keep_start, keep_end, new_end)
                    } else {
                        while let Some((_, node_id, state)) = active_window.pop_front() {
                            spare_pool.push((node_id, state));
                        }
                        (new_start, new_end, new_end, new_end)
                    }
                };
                current_range = (new_start, new_end);
                initialized = true;
                scene_for_rows.with_write(
                    |tree: &mut SceneTree| {
                        if let Ok(mut spare_pool) = spare_pool_rc.try_borrow_mut() {
                            for idx in (prefix_start..prefix_end).rev() {
                                if let Some((node_id, mut state)) = spare_pool.pop() {
                                    bind_row(&mut state, idx, tree);
                                    active_window.push_front((idx, node_id, state));
                                }
                            }
                            for idx in suffix_start..suffix_end {
                                if let Some((node_id, mut state)) = spare_pool.pop() {
                                    bind_row(&mut state, idx, tree);
                                    active_window.push_back((idx, node_id, state));
                                }
                            }
                        }
                        next_children.clear();
                        for &(_, node_id, _) in active_window.iter() {
                            next_children.push(node_id);
                        }
                        let _: bool =
                            tree.set_children_detached(rows_host, next_children.as_slice());
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let dirty_c: u16 = DIRTY_CHILDREN | DIRTY_PAINT;
                        tree.mark_dirty(rows_host, dirty_l | dirty_c);
                        tree.set_virtual_scroll(container, cur_scroll, total_h);
                        tree.set_scroll_offset(container, Point::new(0.0, local_scroll_y));
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(container, vlist_scope);
            },
            (),
        );
        container
    }
}

/// Stable-ID O(1) single-row lookup, surgical patching, and isolated refresh operations for `EuvVirtualListHandle`.
impl EuvVirtualListHandle {
    /// Returns the mounted scrollable container `NodeId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list controller reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted container root handle.
    #[must_use]
    pub fn root(&self) -> NodeId {
        let Self { container, .. } = self;
        *container
    }

    /// Resolves the mounted `NodeId` for logical row `index` in O(1) when currently materialized in the viewport window.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list controller reference.
    /// - `usize` - Stable logical row index.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Active row node handle if currently visible, or `None` when off-screen.
    #[must_use]
    pub fn row_node(&self, index: usize) -> Option<NodeId> {
        let Self { window, .. } = self;
        let guard: Ref<'_, VecDeque<(usize, Scope, NodeId)>> = window.try_borrow().ok()?;
        let &(start_idx, _, _) = guard.front()?;
        let slot: usize = index.checked_sub(start_idx)?;
        let &(found_idx, _, node_id) = guard.get(slot)?;
        if found_idx == index {
            Some(node_id)
        } else {
            None
        }
    }

    /// Mutates a single materialized row in place inside one `SceneTree` write lock without rebuilding sibling rows or invalidating `rows_host` children.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list controller reference.
    /// - `usize` - Stable logical row index to patch.
    /// - `F` - Mutation closure receiving `(&mut SceneTree, NodeId)` for the target row.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `index` was materialized and patched, or `false` when off-screen.
    pub fn patch_row<F>(&self, index: usize, patch: F) -> bool
    where
        F: FnOnce(&mut SceneTree, NodeId),
    {
        let Some(target_node) = self.row_node(index) else {
            return false;
        };
        let Self { scene, .. } = self;
        scene.with_write(
            |tree: &mut SceneTree| {
                if tree.get_node(target_node).is_some() {
                    patch(tree, target_node);
                    true
                } else {
                    false
                }
            },
            false,
        )
    }

    /// Rebuilds and swaps only the single materialized row at logical `index` in O(1), leaving all sibling rows and their layout caches untouched.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list controller reference.
    /// - `usize` - Stable logical row index to refresh.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `index` was visible and refreshed, or `false` when off-screen.
    pub fn update_row(&self, index: usize) -> bool {
        let Self {
            rows_host,
            scene,
            ctx,
            window,
            builder,
            ..
        } = self;
        let slot_opt: Option<usize> = window.try_borrow().ok().and_then(
            |guard: Ref<'_, VecDeque<(usize, Scope, NodeId)>>| {
                let &(start_idx, _, _) = guard.front()?;
                let slot: usize = index.checked_sub(start_idx)?;
                let &(found_idx, _, _) = guard.get(slot)?;
                if found_idx == index { Some(slot) } else { None }
            },
        );
        let Some(slot) = slot_opt else {
            return false;
        };
        let built_opt: Option<(Scope, NodeId)> = untracked(|| {
            with_context(ctx.clone(), || {
                builder.try_borrow_mut().ok().map(
                    |mut build_row: RefMut<'_, dyn FnMut(usize) -> NodeId + 'static>| {
                        Scope::run(|_: Scope| build_row(index))
                    },
                )
            })
        });
        let Some((new_scope, new_node)) = built_opt else {
            return false;
        };
        let replaced: Option<(Scope, NodeId)> = window.try_borrow_mut().ok().and_then(
            |mut guard: RefMut<'_, VecDeque<(usize, Scope, NodeId)>>| {
                let entry: &mut (usize, Scope, NodeId) = guard.get_mut(slot)?;
                if entry.0 != index {
                    return None;
                }
                let old_entry: (usize, Scope, NodeId) =
                    replace(entry, (index, new_scope, new_node));
                Some((old_entry.1, old_entry.2))
            },
        );
        let Some((old_scope, old_node)) = replaced else {
            new_scope.dispose();
            scene.with_write(
                |tree: &mut SceneTree| {
                    tree.dispose_subtree(new_node);
                },
                (),
            );
            return false;
        };
        old_scope.dispose();
        let host_id: NodeId = *rows_host;
        scene.with_write(
            |tree: &mut SceneTree| {
                let _: bool = tree.replace_child(host_id, old_node, new_node);
                tree.dispose_subtree(old_node);
                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                let dirty_c: u16 = DIRTY_CHILDREN | DIRTY_PAINT;
                tree.mark_dirty(host_id, dirty_l | dirty_c);
            },
            (),
        );
        true
    }
}

/// Internal table grid and fullscreen modal builders for `EuvTable`.
impl EuvTable {
    /// Builds the dynamically sized unclipped table grid node tree directly inside `tree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `&[String]` - Ordered column header labels.
    /// - `&[Vec<String>]` - Matrix of row cell strings.
    /// - `&[f32]` - Precomputed per-column natural widths in logical pixels.
    /// - `(f32, Option<TextSelectMode>)` - Total natural width and optional text selection mode.
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted table inner column root handle.
    fn mount_table_grid_in_tree(
        tree: &mut SceneTree,
        headers: &[String],
        rows: &[Vec<String>],
        col_widths: &[f32],
        grid_opts: (f32, Option<TextSelectMode>),
        tokens: ThemeTokens,
    ) -> NodeId {
        let (total_w, text_select): (f32, Option<TextSelectMode>) = grid_opts;
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let col_count: usize = col_widths.len();
        let safe_total_w: f32 = total_w.max(1.0);
        let border_h: f32 = g.get_border_width().max(1.0);
        let mut inner_col_st: Style = Style::default();
        if let Some(mode) = text_select {
            inner_col_st = inner_col_st.text_select(mode);
        }
        inner_col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_min_width(Length::Px(safe_total_w))
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0);
        let inner_col: NodeId = tree.create_view(inner_col_st);
        let mut head_row_st: Style = Style::default();
        head_row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_align_items(AlignItems::Stretch)
            .set_overflow(Overflow::Hidden);
        head_row_st
            .get_mut_paint()
            .set_background(Some(p.get_muted()));
        let head_row: NodeId = tree.create_view(head_row_st);
        let mut hdr_txt_st: Style = Style::default();
        hdr_txt_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        hdr_txt_st
            .get_mut_text()
            .set_font_size(TABLE_HEADER_FONT_SIZE)
            .set_weight(FontWeight::SemiBold)
            .set_color(p.get_muted_foreground())
            .set_overflow(TextOverflow::Wrap);
        let mut body_txt_st: Style = Style::default();
        body_txt_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        body_txt_st
            .get_mut_text()
            .set_font_size(TABLE_BODY_FONT_SIZE)
            .set_color(p.get_foreground())
            .set_overflow(TextOverflow::Wrap);
        let mut cell_styles: Vec<Style> = Vec::with_capacity(col_count);
        for &cw in col_widths.iter() {
            let pct: f32 = (cw / safe_total_w) * 100.0;
            let mut st: Style = Style::default();
            st.get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_width(Length::Percent(pct))
                .set_min_width(Length::Px(cw))
                .set_flex_shrink(0.0)
                .set_align_items(AlignItems::Center)
                .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                .set_overflow(Overflow::Hidden);
            cell_styles.push(st);
        }
        let mut cell_buf: Vec<NodeId> = Vec::with_capacity(col_count);
        for (ci, &cell_style) in cell_styles.iter().enumerate() {
            let label: &str = headers.get(ci).map(String::as_str).unwrap_or("");
            let cell_node: NodeId = tree.create_view(cell_style);
            let txt_node: NodeId = tree.create_text(label.to_string(), hdr_txt_st);
            tree.append_child(cell_node, txt_node);
            cell_buf.push(cell_node);
        }
        if !cell_buf.is_empty() {
            tree.append_children(head_row, &cell_buf);
        }
        let mut div_st: Style = Style::default();
        div_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Px(border_h));
        div_st.get_mut_paint().set_background(Some(p.get_border()));
        let mut data_row_st: Style = Style::default();
        data_row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_align_items(AlignItems::Stretch)
            .set_overflow(Overflow::Hidden);
        let even_bg: Color = p.get_card();
        let odd_bg: Color = p.get_muted().with_alpha(96);
        let mut all_rows: Vec<NodeId> = Vec::with_capacity(rows.len() * 2 + 1);
        all_rows.push(head_row);
        for (ri, row_cells) in rows.iter().enumerate() {
            let div_node: NodeId = tree.create_view(div_st);
            let mut row_st: Style = data_row_st;
            row_st
                .get_mut_paint()
                .set_background(Some(if ri % 2 == 1 { odd_bg } else { even_bg }));
            let row_node: NodeId = tree.create_view(row_st);
            cell_buf.clear();
            for (ci, &cell_style) in cell_styles.iter().enumerate() {
                let cell_str: &str = row_cells.get(ci).map(String::as_str).unwrap_or("");
                let cell_node: NodeId = tree.create_view(cell_style);
                let txt_node: NodeId = tree.create_text(cell_str.to_string(), body_txt_st);
                tree.append_child(cell_node, txt_node);
                cell_buf.push(cell_node);
            }
            if !cell_buf.is_empty() {
                tree.append_children(row_node, &cell_buf);
            }
            all_rows.push(div_node);
            all_rows.push(row_node);
        }
        tree.append_children(inner_col, &all_rows);
        inner_col
    }

    /// Mounts the full-viewport 2D scrollable fullscreen modal card for `EuvTable` on demand.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Active build context.
    /// - `ThemeTokens` - Fallback design tokens resolved against live ambient theme.
    /// - `&[String]` - Ordered column header labels.
    /// - `&[Vec<String>]` - Matrix of row cell strings.
    /// - `&[f32]` - Precomputed per-column natural widths in logical pixels.
    /// - `(f32, Option<TextSelectMode>, Signal<bool>)` - Tuple of `(total_w, text_select, fs_open)`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted fullscreen modal card root handle.
    fn mount_fullscreen_modal_card(
        ctx: &Context,
        tokens: ThemeTokens,
        headers: &[String],
        rows: &[Vec<String>],
        col_widths: &[f32],
        modal_opts: (f32, Option<TextSelectMode>, Signal<bool>),
    ) -> NodeId {
        let (total_w, text_select, fs_open): (f32, Option<TextSelectMode>, Signal<bool>) =
            modal_opts;
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let live_g: ThemeGeometry = live_tok.get_geometry();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let summary_text: String = format!(
            "{TABLE_HEADER_TITLE} · {} cols × {} rows",
            col_widths.len(),
            rows.len()
        );
        let grid_node: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                Self::mount_table_grid_in_tree(
                    tree,
                    headers,
                    rows,
                    col_widths,
                    (total_w, text_select),
                    live_tok,
                )
            },
            NodeId::default(),
        );
        let on_close_click = move |_: &UiEvent| {
            let _: bool = fs_open.set_if_changed(false);
        };
        let paint_close_icon = move |bounds: Rect, dl: &mut DisplayList| {
            let cur_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
            let close_fg: Color = cur_p.surface(SurfaceRole::Card).get_fg();
            draw_euv_icon(EuvIconName::Close, bounds, dl, close_fg);
        };
        let close_btn_sz: f32 = live_g.get_control_sm();
        let mut top_bar_node: NodeId = NodeId::default();
        let mut body_scroll_node: NodeId = NodeId::default();
        let card: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Percent(100.0)
                    margin: Edges::all(0.0)
                    padding: Edges::all(0.0)
                    background: live_p.get_card()
                    radius: 0.0
                    overflow: Overflow::Hidden
                    stop_scroll_propagation: true
                    stop_event_propagation: true
                }
                row {
                    node_ref: top_bar_node
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::new(
                            SPACE_SM + init_safe.get_top(),
                            SPACE_MD + init_safe.get_right(),
                            SPACE_SM,
                            SPACE_MD + init_safe.get_left()
                        )
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                        gap: SPACE_SM
                        background: live_p.get_muted()
                        overflow: Overflow::Hidden
                        text_select: TextSelectMode::None
                    }
                    text {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: live_p.get_foreground()
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { summary_text }
                    }
                    row {
                        style: {
                            width: Length::Px(close_btn_sz)
                            height: Length::Px(close_btn_sz)
                            flex_shrink: 0.0
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            background: live_p.get_card()
                            border: (live_g.get_border_width(), live_p.get_border())
                            radius: live_g.get_radius_sm()
                            overflow: Overflow::Hidden
                            cursor: CursorIcon::Pointer
                        }
                        role: A11yRole::Button
                        a11y_label: TABLE_BTN_CLOSE.to_string()
                        on_click: on_close_click
                        canvas {
                            style: {
                                width: Length::Px(14.0)
                                height: Length::Px(14.0)
                            }
                            painter: paint_close_icon
                        }
                    }
                }
                view {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(live_g.get_border_width().max(1.0))
                        background: live_p.get_border()
                    }
                }
                scroll {
                    node_ref: body_scroll_node
                    style: {
                        Style::default().column()
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_height: Length::Px(0.0)
                        width: Length::Percent(100.0)
                        align: AlignItems::Start
                        padding: Edges::new(
                            SPACE_MD,
                            SPACE_MD + init_safe.get_right(),
                            SPACE_MD + init_safe.get_bottom(),
                            SPACE_MD + init_safe.get_left()
                        )
                        stop_scroll_propagation: true
                    }
                    { grid_node }
                }
            }
        };
        let handle_safe: SceneHandle = ctx.get_scene().clone();
        let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let safe: SafeAreaInsets = safe_sig.get();
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(n) = tree.get_node_mut(top_bar_node) {
                            n.get_mut_style().get_mut_layout().set_padding(Edges::new(
                                SPACE_SM + safe.get_top(),
                                SPACE_MD + safe.get_right(),
                                SPACE_SM,
                                SPACE_MD + safe.get_left(),
                            ));
                            tree.mark_dirty(top_bar_node, dirty_l | DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(body_scroll_node) {
                            n.get_mut_style().get_mut_layout().set_padding(Edges::new(
                                SPACE_MD,
                                SPACE_MD + safe.get_right(),
                                SPACE_MD + safe.get_bottom(),
                                SPACE_MD + safe.get_left(),
                            ));
                            tree.mark_dirty(body_scroll_node, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(card, safe_scope);
            },
            (),
        );
        card
    }
}

/// Declarative `#[component]` implementation for `EuvTable`.
#[component]
/// Inherent implementation of [`EuvTable`].
impl EuvTable {
    /// Renders `EuvTable` into the ambient framework-managed `Context` with dynamic unclipped column widths, 2D scrolling, and a fullscreen modal view.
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
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let Self {
            headers,
            rows,
            style,
            ..
        } = self;
        let table_style: Option<Style> = *style;
        let table_text_select: Option<TextSelectMode> =
            table_style.and_then(|s: Style| s.get_text().text_select_mode());
        let (col_widths, total_w): (Vec<f32>, f32) = compute_table_column_widths(
            headers,
            rows,
            TABLE_HEADER_FONT_SIZE,
            TABLE_BODY_FONT_SIZE,
        );
        let summary_text: String = format!(
            "{TABLE_HEADER_TITLE} · {} cols × {} rows",
            col_widths.len(),
            rows.len()
        );
        let headers_rc: Rc<[String]> = Rc::from(headers.as_slice());
        let rows_rc: Rc<[Vec<String>]> = Rc::from(rows.as_slice());
        let col_widths_rc: Rc<[f32]> = Rc::from(col_widths.as_slice());
        let fs_open_slot: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
        let radius_md: CornerRadius = CornerRadius::all(g.get_radius_md().max(0.0));
        let radius_sm: CornerRadius = CornerRadius::all(g.get_radius_sm().max(0.0));
        let border_w: f32 = g.get_border_width().max(1.0);
        let ctrl_sm: f32 = g.get_control_sm();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut root_st: Style = Style::default();
                root_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Column)
                    .set_width(Length::Percent(100.0))
                    .set_overflow(Overflow::Hidden);
                root_st
                    .get_mut_paint()
                    .set_background(Some(p.get_card()))
                    .set_border(Border::new(g.get_border_width(), p.get_border()))
                    .set_radius(radius_md);
                root_st = root_st.with_overrides(table_style);
                let root: NodeId = tree.create_view(root_st);
                let mut toolbar_st: Style = Style::default().text_select(TextSelectMode::None);
                toolbar_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_width(Length::Percent(100.0))
                    .set_padding(Edges::symmetric(SPACE_XS, SPACE_MD))
                    .set_justify_content(JustifyContent::SpaceBetween)
                    .set_align_items(AlignItems::Center)
                    .set_row_gap(SPACE_SM)
                    .set_column_gap(SPACE_SM)
                    .set_overflow(Overflow::Hidden);
                toolbar_st
                    .get_mut_paint()
                    .set_background(Some(p.get_muted()));
                let toolbar_row: NodeId = tree.create_view(toolbar_st);
                let mut title_st: Style = Style::default();
                title_st
                    .get_mut_layout()
                    .set_flex_grow(1.0)
                    .set_flex_shrink(1.0)
                    .set_min_width(Length::Px(0.0));
                title_st
                    .get_mut_text()
                    .set_font_size(11.5)
                    .set_weight(FontWeight::SemiBold)
                    .set_color(p.get_muted_foreground())
                    .set_overflow(TextOverflow::Ellipsis);
                let title_node: NodeId = tree.create_text(summary_text, title_st);
                let mut fs_btn_st: Style = Style::default();
                fs_btn_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_width(Length::Px(ctrl_sm))
                    .set_height(Length::Px(ctrl_sm))
                    .set_flex_shrink(0.0)
                    .set_justify_content(JustifyContent::Center)
                    .set_align_items(AlignItems::Center)
                    .set_overflow(Overflow::Hidden);
                fs_btn_st
                    .get_mut_paint()
                    .set_background(Some(p.get_card()))
                    .set_border(Border::new(g.get_border_width(), p.get_border()))
                    .set_radius(radius_sm)
                    .set_cursor(CursorIcon::Pointer);
                let fs_btn: NodeId = tree.create_view(fs_btn_st);
                let mut icon_st: Style = Style::default();
                icon_st
                    .get_mut_layout()
                    .set_width(Length::Px(13.0))
                    .set_height(Length::Px(13.0));
                let paint_fs_icon: CanvasDrawCallback =
                    Rc::new(RefCell::new(move |bounds: Rect, dl: &mut DisplayList| {
                        let cur_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                        let fg: Color = cur_p.surface(SurfaceRole::Card).get_fg();
                        draw_euv_icon(EuvIconName::Maximize, bounds, dl, fg);
                    }));
                let fs_icon: NodeId = tree.create_canvas(icon_st, paint_fs_icon);
                tree.append_child(fs_btn, fs_icon);
                tree.append_children(toolbar_row, &[title_node, fs_btn]);
                let mut div_st: Style = Style::default();
                div_st
                    .get_mut_layout()
                    .set_width(Length::Percent(100.0))
                    .set_height(Length::Px(border_w));
                div_st.get_mut_paint().set_background(Some(p.get_border()));
                let div_node: NodeId = tree.create_view(div_st);
                let mut scroll_st: Style = Style::default();
                scroll_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Column)
                    .set_align_items(AlignItems::Start)
                    .set_width(Length::Percent(100.0))
                    .set_max_height(Length::Px(TABLE_INLINE_MAX_HEIGHT));
                let scroll_node: NodeId = tree.create_scroll_view(scroll_st);
                let grid_node: NodeId = Self::mount_table_grid_in_tree(
                    tree,
                    headers,
                    rows,
                    &col_widths,
                    (total_w, table_text_select),
                    tokens,
                );
                tree.append_child(scroll_node, grid_node);
                let mut portal_st: Style = Style::default();
                portal_st
                    .get_mut_layout()
                    .set_display(Display::None)
                    .set_flex_direction(FlexDirection::Column)
                    .set_position(Position::Fixed)
                    .set_top(Some(0.0))
                    .set_right(Some(0.0))
                    .set_bottom(Some(0.0))
                    .set_left(Some(0.0))
                    .set_width(Length::Percent(100.0))
                    .set_height(Length::Percent(100.0))
                    .set_padding(Edges::all(0.0))
                    .set_margin(Edges::all(0.0))
                    .set_justify_content(JustifyContent::Start)
                    .set_align_items(AlignItems::Stretch)
                    .set_overflow(Overflow::Hidden)
                    .set_z_index(Z_INDEX_FULLSCREEN);
                portal_st
                    .get_mut_paint()
                    .set_background(Some(p.get_card()))
                    .set_border(Border::default())
                    .set_radius(CornerRadius::all(0.0))
                    .set_pointer_events(PointerEvents::None)
                    .set_stop_scroll_propagation(true)
                    .set_stop_event_propagation(true);
                let fs_portal: NodeId = tree.create_portal(portal_st);
                let ctx_fs: Context = ctx.clone();
                let headers_fs: Rc<[String]> = Rc::clone(&headers_rc);
                let rows_fs: Rc<[Vec<String>]> = Rc::clone(&rows_rc);
                let widths_fs: Rc<[f32]> = Rc::clone(&col_widths_rc);
                let on_open_fs: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
                    bind_fullscreen_context(&ctx_fs);
                    if let Some(sig) = fs_open_slot.get() {
                        if sig.get_untracked() {
                            let _: bool = sig.set_if_changed(false);
                        }
                        let _: bool = sig.set_if_changed(true);
                        return;
                    }
                    let fs_open: Signal<bool> = Signal::new(true);
                    fs_open_slot.set(Some(fs_open));
                    let handle_ov: SceneHandle = ctx_fs.get_scene().clone();
                    let handle_vp: SceneHandle = ctx_fs.get_scene().clone();
                    let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
                    let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
                    let in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
                    let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
                    let ctx_build: Context = ctx_fs.clone();
                    let headers_build: Rc<[String]> = Rc::clone(&headers_fs);
                    let rows_build: Rc<[Vec<String>]> = Rc::clone(&rows_fs);
                    let widths_build: Rc<[f32]> = Rc::clone(&widths_fs);
                    let on_fs_key: UiEventHandler = Rc::new(RefCell::new(move |ev: &UiEvent| {
                        if matches!(
                            ev.get_kind(),
                            UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                        ) && fs_open.get_untracked()
                        {
                            let _: bool = fs_open.set_if_changed(false);
                        }
                    }));
                    ctx_fs.get_scene().with_write(
                        |t: &mut SceneTree| {
                            if let Some(node) = t.get_node_mut(fs_portal) {
                                node.get_mut_handlers().set_on_key_down(Some(on_fs_key));
                            }
                        },
                        (),
                    );
                    let (ov_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                        on_cleanup(move || {
                            if fs_cleanup.replace(false) {
                                exit_fullscreen();
                            }
                        });
                        let _: Effect = EuvOverlayStack::bind_signal(
                            fs_open,
                            TABLE_FULLSCREEN_OVERLAY_NAME,
                            Z_INDEX_FULLSCREEN,
                        );
                        let vp_sig: Signal<Size> = ctx_build.get_viewport_size();
                        let _: Effect = Effect::new(move || {
                            let vp: Size = vp_sig.get();
                            if !fs_open.get() {
                                return;
                            }
                            let vw: f32 = vp.get_width().max(1.0);
                            let vh: f32 = vp.get_height().max(1.0);
                            handle_vp.with_write(
                                |t: &mut SceneTree| {
                                    if let Some(n) = t.get_node_mut(fs_portal) {
                                        n.get_mut_style()
                                            .get_mut_layout()
                                            .set_width(Length::Px(vw))
                                            .set_height(Length::Px(vh));
                                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                        t.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                        notify_frame_needed();
                                    }
                                },
                                (),
                            );
                        });
                        let global_fs_sig: Signal<bool> = use_fullscreen_active();
                        let ctx_fs_sig: Signal<bool> = ctx_build.immersive_fullscreen_signal();
                        let saw_global_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
                        let saw_ctx_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
                        let saw_global_reset: Rc<Cell<bool>> = Rc::clone(&saw_global_fs);
                        let saw_ctx_reset: Rc<Cell<bool>> = Rc::clone(&saw_ctx_fs);
                        let fs_acquired_sync: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
                        let enter_guard_sync: Rc<Cell<bool>> = Rc::clone(&in_enter_guard);
                        let _: Effect = Effect::new(move || {
                            let g_active: bool = global_fs_sig.get();
                            let c_active: bool = ctx_fs_sig.get();
                            if enter_guard_sync.get() {
                                if g_active {
                                    saw_global_fs.set(true);
                                }
                                if c_active {
                                    saw_ctx_fs.set(true);
                                }
                                return;
                            }
                            if !fs_acquired_sync.get() {
                                saw_global_fs.set(false);
                                saw_ctx_fs.set(false);
                                return;
                            }
                            if g_active {
                                saw_global_fs.set(true);
                            }
                            if c_active {
                                saw_ctx_fs.set(true);
                            }
                            let external_exit: bool = (saw_global_fs.get() && !g_active)
                                || (saw_ctx_fs.get() && !c_active);
                            if external_exit {
                                let _: bool = fs_open.set_if_changed(false);
                            }
                        });
                        Effect::new(move || {
                            let is_open: bool = fs_open.get();
                            if is_open == prev_open.replace(is_open) {
                                return;
                            }
                            if is_open {
                                in_enter_guard.set(true);
                                saw_global_reset.set(false);
                                saw_ctx_reset.set(false);
                                let live_bg: Color =
                                    live_tokens_untracked(base_tokens).get_palette().get_card();
                                let vp_now: Size = vp_sig.get_untracked();
                                let vw: f32 = vp_now.get_width().max(1.0);
                                let vh: f32 = vp_now.get_height().max(1.0);
                                let modal_card: NodeId = with_context(ctx_build.clone(), || {
                                    Self::mount_fullscreen_modal_card(
                                        &ctx_build,
                                        base_tokens,
                                        &headers_build,
                                        &rows_build,
                                        &widths_build,
                                        (total_w, table_text_select, fs_open),
                                    )
                                });
                                let portal_shown: bool = modal_card != NodeId::default()
                                    && handle_ov.with_write(
                                        |t: &mut SceneTree| {
                                            if t.get_node(fs_portal).is_none()
                                                || t.get_node(modal_card).is_none()
                                            {
                                                return false;
                                            }
                                            t.cancel_subtree_transitions(fs_portal);
                                            t.replace_children(fs_portal, vec![modal_card]);
                                            if let Some(n) = t.get_node_mut(fs_portal) {
                                                let st: &mut Style = n.get_mut_style();
                                                st.get_mut_layout()
                                                    .set_display(Display::Flex)
                                                    .set_width(Length::Px(vw))
                                                    .set_height(Length::Px(vh));
                                                st.get_mut_paint()
                                                    .set_background(Some(live_bg))
                                                    .set_pointer_events(PointerEvents::Auto)
                                                    .set_opacity(1.0)
                                                    .set_transform(Transform2D::default());
                                            }
                                            let _: Vec<(UiEventHandler, UiEvent)> =
                                                t.update_focus(Some(fs_portal));
                                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                            t.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                            notify_frame_needed();
                                            true
                                        },
                                        false,
                                    );
                                let entered: bool = portal_shown
                                    && (fs_acquired.get()
                                        || enter_fullscreen_for_portal(&ctx_build, fs_portal));
                                if entered {
                                    fs_acquired.set(true);
                                } else {
                                    handle_ov.dismiss_portal_immediate(fs_portal);
                                    if fs_acquired.replace(false) {
                                        exit_fullscreen();
                                    }
                                    prev_open.set(false);
                                    let _: bool = fs_open.set_if_changed(false);
                                }
                                in_enter_guard.set(false);
                                notify_frame_needed();
                            } else {
                                in_enter_guard.set(false);
                                if fs_acquired.replace(false) {
                                    exit_fullscreen();
                                }
                                handle_ov.dismiss_portal_immediate(fs_portal);
                            }
                        })
                    });
                    ctx_fs.get_scene().with_write(
                        |t: &mut SceneTree| {
                            t.attach_scope(root, ov_scope);
                        },
                        (),
                    );
                }));
                if let Some(node) = tree.get_node_mut(fs_btn) {
                    node.get_mut_handlers().set_on_click(Some(on_open_fs));
                    node.get_mut_interaction().set_focusable(true);
                    *node.get_mut_a11y() = Some(A11yProps::new(
                        A11yRole::Button,
                        TABLE_BTN_FULLSCREEN.to_string(),
                    ));
                }
                tree.append_children(root, &[toolbar_row, div_node, scroll_node, fs_portal]);
                root
            },
            NodeId::default(),
        )
    }
}
