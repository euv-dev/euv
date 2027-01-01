use super::*;

/// Convenience constructors and child builders for `EuvStack`.
impl EuvStack {
    /// Creates a vertical column `EuvStack` configured with `tokens`.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active theme token bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Vertical stack descriptor.
    #[must_use]
    pub fn vertical(tokens: ThemeTokens) -> Self {
        Self::new(tokens).direction(FlexDirection::Column)
    }

    /// Creates a horizontal row `EuvStack` configured with `tokens`.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active theme token bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Horizontal stack descriptor.
    #[must_use]
    pub fn horizontal(tokens: ThemeTokens) -> Self {
        Self::new(tokens)
            .direction(FlexDirection::Row)
            .align(AlignItems::Center)
    }

    /// Appends a child node to the stack container.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source stack.
    /// - `NodeId` - Mounted child node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated stack.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.get_mut_children().push(child);
        self
    }
    /// Sets the flex main-axis direction (`Column` or `Row`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source stack.
    /// - `FlexDirection` - Flex main-axis direction.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated stack.
    #[must_use]
    pub fn direction(mut self, direction: FlexDirection) -> Self {
        self.set_direction(Some(direction));
        self
    }

    /// Sets the inter-child gap in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source stack.
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated stack.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.set_gap(Some(gap));
        self
    }
}

/// Component rendering implementation for [`EuvStack`].
impl EuvStack {
    /// Renders `EuvStack` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Stack descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted stack root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let opt_style: Option<Style> = self.get_parts().root_override(self.get_style());
        let align_val: AlignItems = self.get_align();
        let justify_val: JustifyContent = self.get_justify();
        let wrap_val: FlexWrap = self.get_wrap();
        let Self {
            direction,
            gap,
            children,
            ..
        } = self;
        let direction_val: FlexDirection = direction.unwrap_or(FlexDirection::Column);
        let gap_val: f32 = gap.unwrap_or(SPACE_MD).max(0.0);
        let children_vec: Vec<NodeId> = children.clone();
        let stack_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let bg_fg: Color = live.get_palette().surface(SurfaceRole::Background).get_fg();
            let mut st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(gap_val))
                Text::Color(bg_fg)
            };
            let _: &mut LayoutStyle = st
                .get_mut_layout()
                .set_flex_direction(direction_val)
                .set_align_items(align_val)
                .set_justify_content(justify_val)
                .set_flex_wrap(wrap_val);
            st.with_overrides(opt_style)
        };
        view! {
            view {
                bind_style: stack_style
                role: A11yRole::Group
                a11y_label: STACK_A11Y_LABEL.to_string()
                ..children_vec
            }
        }
    }
}

/// Breakpoint column resolver and child builders for `EuvResponsiveGrid`.
impl EuvResponsiveGrid {
    /// Appends a child node to the responsive grid.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source responsive grid.
    /// - `NodeId` - Mounted child node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated responsive grid.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.get_mut_children().push(child);
        self
    }

    /// Sets the column count on `Breakpoint::Compact`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source responsive grid.
    /// - `u16` - Compact column count.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated responsive grid.
    #[must_use]
    pub fn cols_compact(mut self, cols: u16) -> Self {
        self.set_cols_compact(Some(cols));
        self
    }

    /// Sets the column count on `Breakpoint::Medium`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source responsive grid.
    /// - `u16` - Medium column count.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated responsive grid.
    #[must_use]
    pub fn cols_medium(mut self, cols: u16) -> Self {
        self.set_cols_medium(Some(cols));
        self
    }

    /// Sets the column count on `Breakpoint::Expanded`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source responsive grid.
    /// - `u16` - Expanded column count.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated responsive grid.
    #[must_use]
    pub fn cols_expanded(mut self, cols: u16) -> Self {
        self.set_cols_expanded(Some(cols));
        self
    }

    /// Sets the uniform grid gap in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source responsive grid.
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated responsive grid.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.set_gap(Some(gap));
        self
    }

    /// Resolves the active column count (`>= 1`) for `breakpoint` from the configured three-tier counts.
    ///
    /// # Arguments
    ///
    /// - `Breakpoint` - Live viewport breakpoint classification.
    /// - `u16` - Compact column count.
    /// - `u16` - Medium column count.
    /// - `u16` - Expanded column count.
    ///
    /// # Returns
    ///
    /// - `u16` - Active clamped column count (`>= 1`).
    #[must_use]
    pub fn resolve_columns(
        breakpoint: Breakpoint,
        cols_compact: u16,
        cols_medium: u16,
        cols_expanded: u16,
    ) -> u16 {
        let raw: u16 = match breakpoint {
            Breakpoint::Compact => cols_compact,
            Breakpoint::Medium => cols_medium,
            Breakpoint::Expanded => cols_expanded,
        };
        raw.max(1)
    }

    /// Resolves a balanced column count for `item_count` homogeneous items capped at `max_cols`.
    ///
    /// Prefers even column counts when wrapping and avoids leaving a single orphan item on the final row
    /// whenever a balanced column count `>= 2` exists. Any remaining odd/partial final row automatically
    /// stretches its item(s) across the full container width in [`EuvResponsiveGrid::render`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Total number of homogeneous grid items.
    /// - `u16` - Maximum column count allowed at the active breakpoint.
    ///
    /// # Returns
    ///
    /// - `u16` - Balanced column count in `1..=max_cols.max(1)`.
    #[must_use]
    pub fn resolve_balanced_columns(item_count: usize, max_cols: u16) -> u16 {
        let cap: usize = usize::from(max_cols.max(1));
        if item_count <= 1 || cap <= 1 {
            return 1;
        }
        if item_count <= cap {
            return item_count as u16;
        }
        let mut fallback: Option<usize> = None;
        for cols in (2..=cap).rev() {
            if item_count % cols != 1 {
                if cols.is_multiple_of(2) {
                    return cols as u16;
                }
                if fallback.is_none() {
                    fallback = Some(cols);
                }
            }
        }
        fallback.unwrap_or(cap) as u16
    }

    /// Borrows one cell from the penultimate row if a full row would leave a singleton.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of items still to place.
    /// - `usize` - Resolved nonzero row capacity.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of consecutive items to consume.
    #[must_use]
    pub(crate) fn balanced_row_len(remaining: usize, cols: usize) -> usize {
        if cols >= 3 && remaining.saturating_sub(cols) == 1 {
            cols - 1
        } else {
            remaining.min(cols)
        }
    }

    /// Partitions `item_count` sequential item indices into balanced rows using [`Self::resolve_balanced_columns`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Total number of homogeneous grid items.
    /// - `u16` - Maximum column count allowed at the active breakpoint.
    ///
    /// # Returns
    ///
    /// - `Vec<Vec<usize>>` - Ordered per-row child index slices.
    #[must_use]
    pub fn partition_balanced_rows(item_count: usize, max_cols: u16) -> Vec<Vec<usize>> {
        if item_count == 0 {
            return Vec::new();
        }
        let cols: usize = usize::from(Self::resolve_balanced_columns(item_count, max_cols)).max(1);
        let row_count: usize = item_count.div_ceil(cols);
        let mut rows: Vec<Vec<usize>> = Vec::with_capacity(row_count);
        let mut idx: usize = 0;
        while idx < item_count {
            let end: usize = idx + Self::balanced_row_len(item_count - idx, cols);
            rows.push((idx..end).collect());
            idx = end;
        }
        rows
    }
}

/// Component rendering implementation for [`EuvResponsiveGrid`].
impl EuvResponsiveGrid {
    /// Renders `EuvResponsiveGrid` into the ambient framework-managed `Context`.
    ///
    /// Arranges homogeneous children into balanced equal-width horizontal rows that prefer even column counts,
    /// avoid single-item orphan wraps, and stretch any remaining odd/partial final row across the full width.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Responsive grid descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted responsive grid root node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let row_ov: Option<Style> = parts.get(EuvUiPart::Row);
        let cell_ov: Option<Style> = parts.get(EuvUiPart::Cell);
        let bp_sig: Signal<Breakpoint> = use_breakpoint();
        let Self {
            cols_compact,
            cols_medium,
            cols_expanded,
            gap,
            children,
            ..
        } = self;
        let cols_compact: u16 = cols_compact.unwrap_or(1);
        let cols_medium: u16 = cols_medium.unwrap_or(2);
        let cols_expanded: u16 = cols_expanded.unwrap_or(3);
        let gap_val: f32 = gap.unwrap_or(SPACE_MD).max(0.0);
        let child_count: usize = children.len();
        let handle: SceneHandle = ctx.get_scene().clone();
        let cell_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Stretch)
        }
        .with_overrides(cell_ov);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for &child_id in children.iter() {
                    if let Some(child_node) = tree.get_node_mut(child_id) {
                        let lay: &mut LayoutStyle = child_node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = lay
                            .set_min_width(Length::Number(0.0))
                            .set_align_self(AlignSelf::Stretch);
                        if matches!(lay.get_height(), Length::Auto) {
                            let _: &mut LayoutStyle = lay.set_flex_grow(1.0);
                        }
                        tree.mark_dirty(child_id, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                }
            },
            (),
        );
        let cell_nodes: Vec<NodeId> = children
            .iter()
            .copied()
            .map(|child_id: NodeId| {
                view! {
                    column {
                        style: cell_style
                        { child_id }
                    }
                }
            })
            .collect();
        let compact: u16 = Self::resolve_balanced_columns(child_count, cols_compact);
        let medium: u16 = Self::resolve_balanced_columns(child_count, cols_medium);
        let expanded: u16 = Self::resolve_balanced_columns(child_count, cols_expanded);
        let init_cols: u16 =
            Self::resolve_columns(bp_sig.get_untracked(), compact, medium, expanded);
        let max_rows: usize = child_count.div_ceil(usize::from(compact.min(medium).min(expanded)));
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(max_rows);
        let mut remaining: &[NodeId] = &cell_nodes;
        for _ in 0..max_rows {
            let count: usize = Self::balanced_row_len(remaining.len(), usize::from(init_cols));
            let (row_items, rest): (&[NodeId], &[NodeId]) = remaining.split_at(count);
            remaining = rest;
            let visible_row: bool = !row_items.is_empty();
            let row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Stretch)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(gap_val))
                Layout::Display(if visible_row { Display::Flex } else { Display::None })
            }
            .with_overrides(row_ov);
            let row_id: NodeId = view! {
                row {
                    style: row_style
                }
            };
            ctx.append_many(row_id, row_items);
            row_nodes.push(row_id);
        }
        let grid_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(gap_val))
                Text::Color(live.get_palette().surface(SurfaceRole::Background).get_fg())
            };
            st.with_overrides(opt_style)
        };
        let root: NodeId = view! {
            column {
                bind_style: grid_style
                role: A11yRole::Group
                a11y_label: RESPONSIVE_GRID_A11Y_LABEL.to_string()
            }
        };
        ctx.append_many(root, &row_nodes);
        if compact == medium && medium == expanded {
            return root;
        }
        let prev_cols: Cell<u16> = Cell::new(init_cols);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let balanced_cols: u16 =
                    Self::resolve_columns(bp_sig.get(), compact, medium, expanded);
                if prev_cols.replace(balanced_cols) == balanced_cols {
                    return;
                }
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let mut remaining: &[NodeId] = &cell_nodes;
                        for &row_id in &row_nodes {
                            let count: usize =
                                Self::balanced_row_len(remaining.len(), usize::from(balanced_cols));
                            let (cells, rest): (&[NodeId], &[NodeId]) = remaining.split_at(count);
                            remaining = rest;
                            let active_row: bool = !cells.is_empty();
                            if let Some(node) = tree.get_node_mut(row_id) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(if active_row {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    });
                            }
                            for &cell_id in cells {
                                tree.append_child(row_id, cell_id);
                            }
                            tree.mark_dirty(row_id, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Lane distribution helpers and child builders for `EuvMasonry`.
impl EuvMasonry {
    /// Appends a variable-height child card to the masonry container.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source masonry container.
    /// - `NodeId` - Mounted child node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated masonry container.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.get_mut_children().push(child);
        self
    }

    /// Sets the lane count on `Breakpoint::Compact`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source masonry container.
    /// - `u16` - Compact lane count.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated masonry container.
    #[must_use]
    pub fn cols_compact(mut self, cols: u16) -> Self {
        self.set_cols_compact(Some(cols));
        self
    }

    /// Sets the lane count on `Breakpoint::Medium`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source masonry container.
    /// - `u16` - Medium lane count.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated masonry container.
    #[must_use]
    pub fn cols_medium(mut self, cols: u16) -> Self {
        self.set_cols_medium(Some(cols));
        self
    }

    /// Sets the lane count on `Breakpoint::Expanded`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source masonry container.
    /// - `u16` - Expanded lane count.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated masonry container.
    #[must_use]
    pub fn cols_expanded(mut self, cols: u16) -> Self {
        self.set_cols_expanded(Some(cols));
        self
    }

    /// Sets the uniform masonry gap in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source masonry container.
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated masonry container.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.set_gap(Some(gap));
        self
    }

    /// Distributes `item_count` sequential item indices cleanly across `column_count` masonry lanes.
    ///
    /// # Arguments
    ///
    /// - `usize` - Total number of masonry cards.
    /// - `usize` - Target lane count (clamped to `>= 1`).
    ///
    /// # Returns
    ///
    /// - `Vec<Vec<usize>>` - Per-lane ordered original child indices.
    #[must_use]
    pub fn distribute_indices(item_count: usize, column_count: usize) -> Vec<Vec<usize>> {
        let lanes_len: usize = column_count.max(1);
        let mut lanes: Vec<Vec<usize>> = (0..lanes_len)
            .map(|_: usize| Vec::with_capacity(item_count / lanes_len + 1))
            .collect();
        for idx in 0..item_count {
            lanes[idx % lanes_len].push(idx);
        }
        lanes
    }
}

/// Component rendering implementation for [`EuvMasonry`].
impl EuvMasonry {
    /// Renders `EuvMasonry` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Masonry descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted masonry container root node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let col_ov: Option<Style> = parts.get(EuvUiPart::Column);
        let bp_sig: Signal<Breakpoint> = use_breakpoint();
        let Self {
            cols_compact,
            cols_medium,
            cols_expanded,
            gap,
            children,
            ..
        } = self;
        let cols_compact: u16 = cols_compact.unwrap_or(1);
        let cols_medium: u16 = cols_medium.unwrap_or(2);
        let cols_expanded: u16 = cols_expanded.unwrap_or(3);
        let gap_val: f32 = gap.unwrap_or(SPACE_MD).max(0.0);
        let children_vec: Vec<NodeId> = children.clone();
        let max_lanes: usize = usize::from(cols_compact.max(cols_medium).max(cols_expanded).max(1));
        let mut lane_nodes: Vec<NodeId> = Vec::with_capacity(max_lanes);
        let init_cols: usize = usize::from(EuvResponsiveGrid::resolve_columns(
            bp_sig.get_untracked(),
            cols_compact,
            cols_medium,
            cols_expanded,
        ));
        let init_dist: Vec<Vec<usize>> = Self::distribute_indices(children_vec.len(), init_cols);
        for lane_idx in 0..max_lanes {
            let lane_items: Vec<NodeId> = init_dist
                .get(lane_idx)
                .map(|idxs: &Vec<usize>| {
                    idxs.iter()
                        .filter_map(|i: &usize| children_vec.get(*i).copied())
                        .collect()
                })
                .unwrap_or_default();
            let visible_lane: bool = lane_idx < init_cols;
            let lane_style: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(gap_val))
                Layout::Display(if visible_lane { Display::Flex } else { Display::None })
            }
            .with_overrides(col_ov);
            let lane_id: NodeId = view! {
                column {
                    style: lane_style
                    ..lane_items
                }
            };
            lane_nodes.push(lane_id);
        }
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Start)
                Space::Gap(Length::Number(gap_val))
                Text::Color(live.get_palette().surface(SurfaceRole::Background).get_fg())
            };
            st.with_overrides(opt_style)
        };
        let lanes_for_view: Vec<NodeId> = lane_nodes.clone();
        let root: NodeId = view! {
            row {
                bind_style: root_style
                role: A11yRole::Group
                a11y_label: MASONRY_A11Y_LABEL.to_string()
                ..lanes_for_view
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_cols: Cell<usize> = Cell::new(init_cols);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_cols: usize = usize::from(EuvResponsiveGrid::resolve_columns(
                    bp_sig.get(),
                    cols_compact,
                    cols_medium,
                    cols_expanded,
                ));
                if prev_cols.replace(next_cols) == next_cols {
                    return;
                }
                let dist: Vec<Vec<usize>> = Self::distribute_indices(children_vec.len(), next_cols);
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (lane_idx, lane_id) in lane_nodes.iter().copied().enumerate() {
                            if let Some(node) = tree.get_node_mut(lane_id) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(if lane_idx < next_cols {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    });
                            }
                            if let Some(idxs) = dist.get(lane_idx) {
                                for child_idx in idxs.iter().copied() {
                                    if let Some(child_id) = children_vec.get(child_idx).copied() {
                                        tree.append_child(lane_id, child_id);
                                    }
                                }
                            }
                            tree.mark_dirty(lane_id, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Ratio clamping, fluent builders, and gutter styling helpers for `EuvSplitPane`.
impl EuvSplitPane {
    /// Sets the minimum allowed primary pane split ratio.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source split pane.
    /// - `f32` - Minimum ratio in `[0.05, 0.95]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated split pane.
    #[must_use]
    pub fn min_ratio(mut self, ratio: f32) -> Self {
        self.set_min_ratio(Some(ratio));
        self
    }

    /// Sets the maximum allowed primary pane split ratio.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source split pane.
    /// - `f32` - Maximum ratio in `[0.05, 0.95]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated split pane.
    #[must_use]
    pub fn max_ratio(mut self, ratio: f32) -> Self {
        self.set_max_ratio(Some(ratio));
        self
    }

    /// Sets the default ratio restored on double-click or `Home` key press.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source split pane.
    /// - `f32` - Default reset ratio.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated split pane.
    #[must_use]
    pub fn default_ratio(mut self, ratio: f32) -> Self {
        self.set_default_ratio(Some(ratio));
        self
    }

    /// Clamps a candidate split ratio safely within `[min_ratio, max_ratio]`, guarding NaN/Inf and invalid bounds.
    ///
    /// # Arguments
    ///
    /// - `f32` - Candidate primary pane ratio.
    /// - `f32` - Requested minimum ratio.
    /// - `f32` - Requested maximum ratio.
    ///
    /// # Returns
    ///
    /// - `f32` - Safe clamped split ratio in `[0.05, 0.95]`.
    #[must_use]
    pub fn clamp_ratio(value: f32, min_ratio: f32, max_ratio: f32) -> f32 {
        let lo_raw: f32 = if min_ratio.is_finite() {
            min_ratio.clamp(SPLIT_PANE_HARD_MIN_RATIO, SPLIT_PANE_HARD_MAX_RATIO)
        } else {
            SPLIT_PANE_DEFAULT_MIN_RATIO
        };
        let hi_raw: f32 = if max_ratio.is_finite() {
            max_ratio.clamp(SPLIT_PANE_HARD_MIN_RATIO, SPLIT_PANE_HARD_MAX_RATIO)
        } else {
            SPLIT_PANE_DEFAULT_MAX_RATIO
        };
        let (lo, hi): (f32, f32) = if lo_raw <= hi_raw {
            (lo_raw, hi_raw)
        } else {
            (hi_raw, lo_raw)
        };
        if !value.is_finite() {
            ((lo + hi) * 0.5).clamp(lo, hi)
        } else {
            value.clamp(lo, hi)
        }
    }

    /// Resolves `(gutter_bg, grip_fill)` colors for the interactive split gutter across idle, hover, and drag states.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    /// - `bool` - Whether the pointer is hovering the gutter.
    /// - `bool` - Whether the gutter is actively dragged.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Paired `(gutter_background, grip_bar_color)`.
    #[must_use]
    pub fn gutter_colors(palette: ThemePalette, hovered: bool, dragging: bool) -> (Color, Color) {
        if dragging {
            (palette.get_primary().with_alpha(44), palette.get_primary())
        } else if hovered {
            (palette.get_accent(), palette.get_primary())
        } else {
            (palette.get_muted(), palette.get_border())
        }
    }
}

/// Component rendering implementation for [`EuvSplitPane`].
impl EuvSplitPane {
    /// Renders `EuvSplitPane` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Split pane descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted split pane root node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let panel_ov: Option<Style> = parts.get(EuvUiPart::Panel);
        let handle_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Separator),
            parts.get(EuvUiPart::Handle),
        );
        let indicator_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let ratio_sig: Signal<f32> = self.get_ratio();
        let Self {
            min_ratio,
            max_ratio,
            default_ratio,
            ..
        } = self;
        let min_r: f32 = min_ratio.unwrap_or(SPLIT_PANE_DEFAULT_MIN_RATIO);
        let max_r: f32 = max_ratio.unwrap_or(SPLIT_PANE_DEFAULT_MAX_RATIO);
        let reset_r: f32 = Self::clamp_ratio(
            default_ratio.unwrap_or(SPLIT_PANE_DEFAULT_RATIO),
            min_r,
            max_r,
        );
        let orientation: EuvSplitOrientation = self.get_orientation();
        let first_node: NodeId = self.get_first();
        let second_node: NodeId = self.get_second();
        let is_horizontal: bool = orientation == EuvSplitOrientation::Horizontal;
        let init_ratio: f32 = Self::clamp_ratio(ratio_sig.get_untracked(), min_r, max_r);
        let _: bool = ratio_sig.set_if_changed(init_ratio);
        let hovered: Signal<bool> = Signal::new(false);
        let dragging_sig: Signal<bool> = Signal::new(false);
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_pal: ThemePalette = init_tok.get_palette();
        let init_geo: ThemeGeometry = init_tok.get_geometry();
        let init_card_s: SurfaceColors = init_pal.surface(SurfaceRole::Card);
        let mut init_root_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Stretch)
            Paint::Background(init_card_s.get_bg())
            Paint::Border(Border::new(init_geo.get_border_width(), init_card_s.get_border()))
            Paint::Radius(Length::Number(init_geo.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        };
        let _: &mut LayoutStyle = if is_horizontal {
            init_root_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
        } else {
            init_root_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Column)
                .set_min_height(Length::Number(SPLIT_PANE_DEFAULT_MIN_HEIGHT))
        };
        init_root_style = init_root_style.with_overrides(opt_style);
        let mut init_first_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_SM))
            Width::Min(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
        };
        let init_pct: f32 = init_ratio * 100.0;
        if is_horizontal {
            let _: &mut LayoutStyle = init_first_style
                .get_mut_layout()
                .set_width(Length::Percent(init_pct))
                .set_align_self(AlignSelf::Stretch);
        } else {
            let _: &mut LayoutStyle = init_first_style
                .get_mut_layout()
                .set_width(Length::Percent(100.0))
                .set_height(Length::Percent(init_pct));
        }
        init_first_style = init_first_style.with_overrides(panel_ov);
        let second_pane_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_SM))
            Flex::AlignSelf(AlignSelf::Stretch)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(panel_ov);
        let (init_gutter_bg, init_grip_col): (Color, Color) =
            Self::gutter_colors(init_pal, false, false);
        let mut init_gutter_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Shrink(FlexFactor::None)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(init_gutter_bg)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
        };
        if is_horizontal {
            let _: &mut LayoutStyle = init_gutter_style
                .get_mut_layout()
                .set_width(Length::Number(SPLIT_PANE_GUTTER_SIZE));
            let _: &mut PaintStyle = init_gutter_style
                .get_mut_paint()
                .set_cursor(CursorIcon::EwResize);
        } else {
            let _: &mut LayoutStyle = init_gutter_style
                .get_mut_layout()
                .set_width(Length::Percent(100.0))
                .set_height(Length::Number(SPLIT_PANE_GUTTER_SIZE));
            let _: &mut PaintStyle = init_gutter_style
                .get_mut_paint()
                .set_cursor(CursorIcon::NsResize);
        }
        init_gutter_style = init_gutter_style.with_overrides(handle_ov);
        let (grip_w, grip_h): (f32, f32) = if is_horizontal {
            (SPLIT_PANE_GRIP_THICKNESS, SPLIT_PANE_GRIP_LENGTH)
        } else {
            (SPLIT_PANE_GRIP_LENGTH, SPLIT_PANE_GRIP_THICKNESS)
        };
        let init_grip_style: Style = style! {
            Width::Size(Length::Number(grip_w))
            Height::Size(Length::Number(grip_h))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_grip_col)
        }
        .with_overrides(indicator_ov);
        let mut first_pane: NodeId = NodeId::default();
        let mut gutter_node: NodeId = NodeId::default();
        let mut grip_node: NodeId = NodeId::default();
        let mut second_pane: NodeId = NodeId::default();
        let on_enter = move |_: &Event| {
            let _: bool = hovered.set_if_changed(true);
        };
        let on_leave = move |_: &Event| {
            let _: bool = hovered.set_if_changed(false);
        };
        let container: NodeId = view! {
            view {
                style: init_root_style
                role: A11yRole::Group
                a11y_label: SPLIT_PANE_A11Y_LABEL.to_string()
                column {
                    node_ref: first_pane
                    style: init_first_style
                    { first_node }
                }
                row {
                    node_ref: gutter_node
                    style: init_gutter_style
                    role: A11yRole::Slider
                    a11y_label: SPLIT_PANE_GUTTER_A11Y_LABEL.to_string()
                    on_pointer_enter: on_enter
                    on_pointer_leave: on_leave
                    view {
                        node_ref: grip_node
                        style: init_grip_style
                    }
                }
                column {
                    node_ref: second_pane
                    style: second_pane_style
                    { second_node }
                }
            }
        };
        let dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let down_origin: Rc<Cell<Option<Point>>> = Rc::new(Cell::new(None));
        let last_click_pos: Rc<Cell<Option<Point>>> = Rc::new(Cell::new(None));
        let drag_down: Rc<Cell<bool>> = Rc::clone(&dragging);
        let moved_down: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let origin_down: Rc<Cell<Option<Point>>> = Rc::clone(&down_origin);
        ctx.on_pointer_down(gutter_node, move |ui_event: &Event| {
            drag_down.set(true);
            moved_down.set(false);
            let _: bool = dragging_sig.set_if_changed(true);
            if let EventKind::PointerDown(pt) = ui_event.get_kind() {
                origin_down.set(Some(*pt));
            }
        });
        let moved_click: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let click_pos_slot: Rc<Cell<Option<Point>>> = Rc::clone(&last_click_pos);
        ctx.on_click(gutter_node, move |ui_event: &Event| {
            if moved_click.replace(false) {
                click_pos_slot.set(None);
                return;
            }
            if let EventKind::Click(pt) = ui_event.get_kind() {
                let is_second_click: bool = click_pos_slot.get().is_some_and(|prev: Point| {
                    (prev.get_x() - pt.get_x()).abs() <= SPLIT_PANE_DBLCLICK_RADIUS
                        && (prev.get_y() - pt.get_y()).abs() <= SPLIT_PANE_DBLCLICK_RADIUS
                });
                if is_second_click {
                    click_pos_slot.set(None);
                    let _: bool = ratio_sig.set_if_changed(reset_r);
                } else {
                    click_pos_slot.set(Some(*pt));
                }
            }
        });
        ctx.on_key(gutter_node, move |ui_event: &Event| {
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            let cur: f32 = Self::clamp_ratio(ratio_sig.get_untracked(), min_r, max_r);
            let next: Option<f32> = match code {
                KeyCode::ArrowLeft if is_horizontal => Some(cur - SPLIT_PANE_KEY_STEP),
                KeyCode::ArrowRight if is_horizontal => Some(cur + SPLIT_PANE_KEY_STEP),
                KeyCode::ArrowUp if !is_horizontal => Some(cur - SPLIT_PANE_KEY_STEP),
                KeyCode::ArrowDown if !is_horizontal => Some(cur + SPLIT_PANE_KEY_STEP),
                KeyCode::Home => Some(reset_r),
                _ => None,
            };
            if let Some(target_ratio) = next {
                let _: bool =
                    ratio_sig.set_if_changed(Self::clamp_ratio(target_ratio, min_r, max_r));
            }
        });
        for target_node in [gutter_node, first_pane, second_pane, container].into_iter() {
            let drag_move: Rc<Cell<bool>> = Rc::clone(&dragging);
            let moved_flag: Rc<Cell<bool>> = Rc::clone(&drag_moved);
            let origin_move: Rc<Cell<Option<Point>>> = Rc::clone(&down_origin);
            let scene_move: WeakSceneHandle = ctx.get_scene().downgrade();
            ctx.on_pointer_move(target_node, move |ui_event: &Event| {
                if !drag_move.get() {
                    return;
                }
                if let EventKind::PointerMove(sample_point) = ui_event.get_kind() {
                    if let Some(orig) = origin_move.get() {
                        let dist_x: f32 = (sample_point.get_x() - orig.get_x()).abs();
                        let dist_y: f32 = (sample_point.get_y() - orig.get_y()).abs();
                        if dist_x > SPLIT_PANE_DRAG_THRESHOLD || dist_y > SPLIT_PANE_DRAG_THRESHOLD
                        {
                            moved_flag.set(true);
                        }
                    }
                    let bounds: Rect = scene_move.with_read(
                        |tree: &SceneTree| {
                            tree.node_screen_bounds(container).unwrap_or_else(|| {
                                tree.get_node(container)
                                    .map(|scene_node: &SceneNode| {
                                        scene_node.get_layout_box().get_bounds()
                                    })
                                    .unwrap_or_default()
                            })
                        },
                        Rect::default(),
                    );
                    if is_horizontal && bounds.get_width() > 40.0 {
                        let raw: f32 = (sample_point.get_x() - bounds.get_x()) / bounds.get_width();
                        let _: bool =
                            ratio_sig.set_if_changed(Self::clamp_ratio(raw, min_r, max_r));
                    } else if !is_horizontal && bounds.get_height() > 40.0 {
                        let raw: f32 =
                            (sample_point.get_y() - bounds.get_y()) / bounds.get_height();
                        let _: bool =
                            ratio_sig.set_if_changed(Self::clamp_ratio(raw, min_r, max_r));
                    }
                }
            });
            let drag_up: Rc<Cell<bool>> = Rc::clone(&dragging);
            ctx.on_pointer_up(target_node, move |_: &Event| {
                drag_up.set(false);
                let _: bool = dragging_sig.set_if_changed(false);
            });
            let drag_cancel: Rc<Cell<bool>> = Rc::clone(&dragging);
            ctx.on_pointer_cancel(target_node, move |_: &Event| {
                drag_cancel.set(false);
                let _: bool = dragging_sig.set_if_changed(false);
            });
        }
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let handle_ratio: SceneHandle = ctx.get_scene().clone();
        let handle_visual: SceneHandle = ctx.get_scene().clone();
        let prev_ratio: Cell<f32> = Cell::new(init_ratio);
        let prev_vis: Cell<(bool, bool, ThemeKey)> = Cell::new((false, false, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let next_r: f32 = Self::clamp_ratio(ratio_sig.get(), min_r, max_r);
                if (prev_ratio.replace(next_r) - next_r).abs() <= f32::EPSILON {
                    return;
                }
                let pct: f32 = next_r * 100.0;
                handle_ratio.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(pane) = tree.get_node_mut(first_pane) {
                            let lay: &mut LayoutStyle = pane.get_mut_style().get_mut_layout();
                            if is_horizontal {
                                let _: &mut LayoutStyle = lay.set_width(Length::Percent(pct));
                            } else {
                                let _: &mut LayoutStyle = lay.set_height(Length::Percent(pct));
                            }
                            tree.mark_dirty(first_pane, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let is_hov: bool = hovered.get();
                let is_drag: bool = dragging_sig.get();
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let (old_hov, old_drag, old_key): (bool, bool, ThemeKey) =
                    prev_vis.replace((is_hov, is_drag, live.key()));
                if old_hov == is_hov && old_drag == is_drag && old_key == live.key() {
                    return;
                }
                let theme_changed: bool = old_key != live.key();
                handle_visual.with_write(
                    |tree: &mut SceneTree| {
                        let pal: ThemePalette = live.get_palette();
                        let geo: ThemeGeometry = live.get_geometry();
                        if theme_changed && let Some(root_n) = tree.get_node_mut(container) {
                            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
                            let paint: &mut PaintStyle = root_n.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint
                                .set_background(Some(card_s.get_bg()))
                                .set_border(Border::new(
                                    geo.get_border_width(),
                                    card_s.get_border(),
                                ))
                                .set_radius(CornerRadius::all(geo.get_radius_md()));
                            EuvPartStyles::reapply_paint_overrides(paint, opt_style);
                            tree.mark_dirty(container, DIRTY_PAINT);
                        }
                        let (gutter_bg, grip_col): (Color, Color) =
                            Self::gutter_colors(pal, is_hov, is_drag);
                        if let Some(gn) = tree.get_node_mut(gutter_node) {
                            let paint: &mut PaintStyle = gn.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint.set_background(Some(gutter_bg));
                            EuvPartStyles::reapply_paint_overrides(paint, handle_ov);
                            tree.mark_dirty(gutter_node, DIRTY_PAINT);
                        }
                        if let Some(grn) = tree.get_node_mut(grip_node) {
                            let paint: &mut PaintStyle = grn.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint.set_background(Some(grip_col));
                            EuvPartStyles::reapply_paint_overrides(paint, indicator_ov);
                            tree.mark_dirty(grip_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    dragging.set(false);
                    let _: bool = dragging_sig.set_if_changed(false);
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[container, gutter_node, grip_node]);
                tree.attach_scope(container, scope);
            },
            (),
        );
        container
    }
}
