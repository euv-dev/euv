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
        let surface: SurfaceColors = self.surface(palette);
        (surface.get_bg(), surface.get_fg())
    }

    /// Resolves paired `(bg, fg, border)` surface colors for this tone under `palette`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Semantic tone.
    /// - `ThemePalette` - Active theme palette.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired background, foreground, and border colors.
    #[inline(always)]
    #[must_use]
    pub fn surface(&self, palette: ThemePalette) -> SurfaceColors {
        let role: SurfaceRole = match *self {
            Self::Neutral => SurfaceRole::Secondary,
            Self::Primary => SurfaceRole::Primary,
            Self::Success => SurfaceRole::Success,
            Self::Warning => SurfaceRole::Warning,
            Self::Destructive => SurfaceRole::Destructive,
            Self::Custom(colors) => SurfaceRole::Custom(colors),
        };
        palette.surface(role)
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

/// Component rendering implementation for [`EuvBadge`].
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
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let tone: EuvTone = self.get_tone();
        let tone_surface: SurfaceColors = tone.surface(theme_palette);
        let bg: Color = tone_surface.get_bg();
        let fg: Color = tone_surface.get_fg();
        let border_col: Color = match tone {
            EuvTone::Custom(colors) => colors.get_border(),
            _ => theme_palette.get_border().with_alpha(72),
        };
        let Self {
            label,
            style,
            parts,
            ..
        } = self;
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_shrink(1.0)
            .set_width(Length::FitContent)
            .set_min_width(Length::Number(0.0))
            .set_max_width(Length::Percent(100.0))
            .set_height(Length::Number(24.0))
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center)
            .set_padding(Edges::symmetric(0.0, SPACE_SM))
            .set_overflow(Overflow::Hidden);
        row_st
            .get_mut_paint()
            .set_background(Some(bg))
            .set_border(Border::new(geometry.get_border_width(), border_col))
            .set_radius(CornerRadius::all(RADIUS_PILL));
        row_st = parts.apply_root(row_st, *style);
        let mut txt_st: Style = Style::default();
        txt_st
            .get_mut_layout()
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_max_width(Length::Percent(100.0))
            .set_overflow(Overflow::Hidden);
        txt_st
            .get_mut_text()
            .set_font_size(11.0)
            .set_weight(FontWeight::SemiBold)
            .set_color(fg)
            .set_align(TextAlign::Center)
            .set_overflow(TextOverflow::Ellipsis);
        txt_st = parts.apply(EuvUiPart::Label, parts.apply(EuvUiPart::Text, txt_st));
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

/// Component rendering implementation for [`EuvAlert`].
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
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let tone: EuvTone = self.get_tone();
        let (accent, _): (Color, Color) = tone.colors(theme_palette);
        let muted_surface: SurfaceColors = match tone {
            EuvTone::Custom(colors) => colors,
            _ => theme_palette.surface(SurfaceRole::Muted),
        };
        let border_col: Color = match tone {
            EuvTone::Primary | EuvTone::Neutral => theme_palette.get_border(),
            EuvTone::Custom(colors) => colors.get_border(),
            _ => accent.with_alpha(152),
        };
        let Self {
            title,
            description,
            style,
            parts,
            ..
        } = self;
        let mut col_st: Style = Style::default();
        col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0))
            .set_padding(Edges::all(SPACE_MD))
            .set_row_gap(SPACE_XS)
            .set_column_gap(SPACE_XS)
            .set_overflow(Overflow::Hidden);
        col_st
            .get_mut_paint()
            .set_background(Some(muted_surface.get_bg()))
            .set_border(Border::new(
                geometry.get_border_width().max(0.0),
                border_col,
            ))
            .set_radius(CornerRadius::all(geometry.get_radius_md().max(0.0)));
        col_st = parts.apply_root(col_st, *style);
        let mut title_st: Style = Style::default();
        title_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0))
            .set_flex_shrink(1.0);
        title_st
            .get_mut_text()
            .set_font_size(14.0)
            .set_weight(FontWeight::SemiBold)
            .set_overflow(TextOverflow::Wrap)
            .set_color(muted_surface.get_fg());
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        title_st = title_st.with_overrides(title_ov);
        let mut desc_st: Style = Style::default();
        desc_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0))
            .set_flex_shrink(1.0);
        desc_st
            .get_mut_text()
            .set_font_size(13.0)
            .set_overflow(TextOverflow::Wrap)
            .set_color(theme_palette.get_muted_foreground());
        let desc_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Description),
        );
        desc_st = desc_st.with_overrides(desc_ov);
        let live_region: A11yLiveRegion = match self.get_tone() {
            EuvTone::Destructive => A11yLiveRegion::Assertive,
            _ => A11yLiveRegion::Polite,
        };
        let mut alert_a11y: A11yProps = A11yProps::new(A11yRole::Alert, title.clone());
        let _: &mut A11yProps = alert_a11y.set_live_region(live_region);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(col_st);
                if let Some(node) = tree.get_node_mut(root) {
                    let _: &mut SceneNode = node.set_a11y(Some(alert_a11y));
                }
                let title_id: NodeId = tree.create_text(title.clone(), title_st);
                let desc_id: NodeId = tree.create_text(description.clone(), desc_st);
                if title_ov.is_some() {
                    mark_theme_owned(tree, &[title_id]);
                }
                if desc_ov.is_some() {
                    mark_theme_owned(tree, &[desc_id]);
                }
                tree.append_children(root, &[title_id, desc_id]);
                root
            },
            NodeId::default(),
        )
    }
}

/// Component rendering implementation for [`EuvProgress`].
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
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let track_color_ov: Option<Color> = parts
            .get(EuvUiPart::Track)
            .and_then(|st: Style| st.get_paint().background_color());
        let fill_color_ov: Option<Color> = parts
            .get(EuvUiPart::Fill)
            .and_then(|st: Style| st.get_paint().background_color());
        let mut track_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(8.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Layout::Overflow(Overflow::Hidden)
        };
        track_st = parts.apply_root(parts.apply(EuvUiPart::Track, track_st), self.get_style());
        if let Length::Number(px) = track_st.get_layout().get_height() {
            let clamped: f32 = if px > 0.0 { px.max(4.0) } else { 8.0 };
            let _: &mut LayoutStyle = track_st
                .get_mut_layout()
                .set_height(Length::Number(clamped));
        }
        let raw_val: f32 = self.get_value();
        let frac: f32 = if raw_val.is_nan() {
            0.0
        } else {
            raw_val.clamp(0.0, 1.0)
        };
        let paint_progress = move |bounds: Rect, display_list: &mut DisplayList| {
            let theme_palette: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            let track_col: Color = track_color_ov.unwrap_or_else(|| theme_palette.get_secondary());
            let fill_col: Color = fill_color_ov.unwrap_or_else(|| theme_palette.get_primary());
            let pill: CornerRadius = CornerRadius::all(RADIUS_PILL);
            if frac <= 0.001 {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: track_col,
                    radius: pill,
                    border: Border::default(),
                });
                return;
            }
            if frac >= 0.999 {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: fill_col,
                    radius: pill,
                    border: Border::default(),
                });
                return;
            }
            let total_w: f32 = bounds.get_width();
            let split_w: f32 = (total_w * frac).round().clamp(0.0, total_w);
            if split_w <= 0.0 {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: track_col,
                    radius: pill,
                    border: Border::default(),
                });
                return;
            }
            if split_w >= total_w {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: fill_col,
                    radius: pill,
                    border: Border::default(),
                });
                return;
            }
            let pos_x: f32 = bounds.get_x();
            let pos_y: f32 = bounds.get_y();
            let track_h: f32 = bounds.get_height();
            display_list.push(DrawCommand::PushClip(Rect::new(
                pos_x, pos_y, split_w, track_h,
            )));
            display_list.push(DrawCommand::FillRoundedRect {
                rect: bounds,
                color: fill_col,
                radius: pill,
                border: Border::default(),
            });
            display_list.push(DrawCommand::PopClip);
            display_list.push(DrawCommand::PushClip(Rect::new(
                pos_x + split_w,
                pos_y,
                (total_w - split_w).max(0.0),
                track_h,
            )));
            display_list.push(DrawCommand::FillRoundedRect {
                rect: bounds,
                color: track_col,
                radius: pill,
                border: Border::default(),
            });
            display_list.push(DrawCommand::PopClip);
        };
        let pct_now: f32 = (frac * 100.0).round();
        let pct_label: String = format!("{}%", pct_now as u32);
        let prog_a11y: A11yProps = A11yProps::new(A11yRole::ProgressBar, pct_label.clone())
            .with_value_range(0.0, 100.0, pct_now);
        view! {
            canvas {
                style: track_st
                a11y: prog_a11y
                painter: paint_progress
            }
        }
    }
}

/// Fenwick Tree (BIT) `O(N)` build, `O(log N)` update/prefix-sum, and `O(log N)` binary-lifting scroll range queries.
impl FenwickHeightTree {
    /// Builds a uniform-height Fenwick tree of `count` items in `O(N)` linear time.
    ///
    /// # Arguments
    ///
    /// - `usize` - Total item count.
    /// - `f32` - Uniform initial row height in logical pixels (`>= 1.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Fenwick height tree.
    #[must_use]
    pub fn uniform(count: usize, item_height: f32) -> Self {
        let clamped_h: f32 = item_height.max(1.0);
        Self::from_heights(vec![clamped_h; count])
    }

    /// Builds a variable-height Fenwick tree from per-row heights in `O(N)` linear time.
    ///
    /// # Arguments
    ///
    /// - `Vec<f32>` - Per-row logical pixel heights (clamped to `>= 1.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Fenwick height tree.
    #[must_use]
    pub fn from_heights(mut heights: Vec<f32>) -> Self {
        let len: usize = heights.len();
        let mut bit: Vec<f32> = vec![0.0; len + 1];
        for (idx, h_slot) in heights.iter_mut().enumerate() {
            let safe_h: f32 = if h_slot.is_finite() {
                h_slot.max(1.0)
            } else {
                1.0
            };
            *h_slot = safe_h;
            let bit_idx: usize = idx + 1;
            bit[bit_idx] += safe_h;
            let parent: usize = bit_idx + bit_idx.isolate_lowest_one();
            if parent <= len {
                bit[parent] += bit[bit_idx];
            }
        }
        Self { heights, bit }
    }

    /// Returns the total number of indexed rows.
    ///
    /// # Returns
    ///
    /// - `usize` - Row count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_heights().len()
    }

    /// Returns `true` when the height tree contains zero rows.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_heights().is_empty()
    }

    /// Returns the stored logical height of row `index` in `O(1)` time.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Height tree reference.
    /// - `usize` - Zero-based row index.
    ///
    /// # Returns
    ///
    /// - `f32` - Row height in logical pixels (`0.0` if out of range).
    #[must_use]
    pub fn height_of(&self, index: usize) -> f32 {
        self.get_heights().get(index).copied().unwrap_or(0.0)
    }

    /// Updates row `index` to `height` in `O(log N)` time.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable height tree.
    /// - `usize` - Zero-based row index.
    /// - `f32` - New row height in logical pixels (clamped to `>= 1.0`).
    pub fn set_height(&mut self, index: usize, height: f32) {
        let len: usize = self.get_heights().len();
        if index >= len {
            return;
        }
        let safe_h: f32 = if height.is_finite() {
            height.max(1.0)
        } else {
            1.0
        };
        let old_h: f32 = self.get_heights()[index];
        let delta: f32 = safe_h - old_h;
        if delta.abs() <= f32::EPSILON {
            return;
        }
        self.get_mut_heights()[index] = safe_h;
        let mut bit_idx: usize = index + 1;
        let bit_buf: &mut Vec<f32> = self.get_mut_bit();
        while bit_idx <= len {
            bit_buf[bit_idx] += delta;
            bit_idx += bit_idx.isolate_lowest_one();
        }
    }

    /// Computes the cumulative Y offset preceding row `index` (`sum(heights[0..index])`) in `O(log N)` time.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Height tree reference.
    /// - `usize` - Exclusive row index (`0..=len()`).
    ///
    /// # Returns
    ///
    /// - `f32` - Exact top Y coordinate of row `index`.
    #[must_use]
    pub fn offset_of(&self, index: usize) -> f32 {
        let mut bit_idx: usize = index.min(self.get_heights().len());
        let bit_buf: &[f32] = self.get_bit().as_slice();
        let mut sum: f32 = 0.0;
        while bit_idx > 0 {
            sum += bit_buf[bit_idx];
            bit_idx &= bit_idx - 1;
        }
        sum
    }

    /// Returns the total summed height of all rows in `O(log N)` time.
    ///
    /// # Returns
    ///
    /// - `f32` - Total logical scroll content height.
    #[must_use]
    pub fn total_height(&self) -> f32 {
        self.offset_of(self.get_heights().len())
    }

    /// Finds the first row index whose bottom edge strictly exceeds `target_y` in `O(log N)` using single-pass Fenwick binary lifting.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Height tree reference.
    /// - `f32` - Scroll Y offset in logical pixels.
    ///
    /// # Returns
    ///
    /// - `usize` - First row index intersecting or following `target_y` (`0..=len()`).
    #[must_use]
    pub fn lower_bound(&self, target_y: f32) -> usize {
        let len: usize = self.get_heights().len();
        if len == 0 || target_y <= 0.0 {
            return 0;
        }
        let bit_buf: &[f32] = self.get_bit().as_slice();
        let mut pos: usize = 0;
        let mut acc: f32 = 0.0;
        let mut step: usize = 1_usize << (usize::BITS - 1 - len.leading_zeros());
        while step > 0 {
            let next: usize = pos + step;
            if next <= len && acc + bit_buf[next] <= target_y {
                acc += bit_buf[next];
                pos = next;
            }
            step >>= 1;
        }
        pos.min(len)
    }

    /// Computes the `(start_index, end_index_exclusive)` variable-height visible row window in `O(log N)` time.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Height tree reference.
    /// - `f32` - Clamped scroll Y offset in logical pixels.
    /// - `f32` - Visible viewport height in logical pixels.
    /// - `usize` - Overscan row padding above and below the viewport.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Half-open range of indices to materialize.
    #[must_use]
    pub fn visible_range(
        &self,
        scroll_y: f32,
        viewport_height: f32,
        overscan: usize,
    ) -> (usize, usize) {
        let len: usize = self.get_heights().len();
        if len == 0 {
            return (0, 0);
        }
        let clamped_y: f32 = scroll_y.max(0.0);
        let first_vis: usize = self.lower_bound(clamped_y).min(len.saturating_sub(1));
        let bottom_y: f32 = clamped_y + viewport_height.max(1.0);
        let last_vis_excl: usize = (self.lower_bound(bottom_y) + 1).min(len);
        let start: usize = first_vis.saturating_sub(overscan);
        let end: usize = last_vis_excl.saturating_add(overscan).min(len);
        (start, end)
    }
}

/// Window calculation, clamped scrolling, and reactive mounting for `EuvVirtualList`.
impl EuvVirtualList {
    /// Attaches dynamic per-row heights backed by an `O(log N)` `FenwickHeightTree` fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source virtual list.
    /// - `Vec<f32>` - Per-row heights in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated virtual list configured for variable-height virtualization.
    #[must_use]
    pub fn with_item_heights(mut self, heights: Vec<f32>) -> Self {
        let count: usize = heights.len();
        self.set_total_items(count);
        self.set_variable_heights(Some(Rc::new(RefCell::new(
            FenwickHeightTree::from_heights(heights),
        ))));
        self
    }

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

    /// Applies root `Style` overrides onto the virtual list scroll container fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source virtual list.
    /// - `Style` - Style overrides merged onto the root container.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated virtual list.
    #[must_use]
    pub fn style(mut self, style: Style) -> Self {
        self.set_style(Some(style));
        self
    }

    /// Applies per-sub-part `EuvPartStyles` overrides onto the virtual list container and rows host fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source virtual list.
    /// - `EuvPartStyles` - Named sub-part style overrides.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated virtual list.
    #[must_use]
    pub fn parts(mut self, parts: EuvPartStyles) -> Self {
        self.set_parts(parts);
        self
    }

    /// Controls whether boundary overscroll is blocked from chaining into enclosing scroll containers.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source virtual list.
    /// - `bool` - When `true`, enables `Interact::StopScroll(Toggle::On)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated virtual list.
    #[must_use]
    pub fn contain_scroll(mut self, enabled: bool) -> Self {
        self.set_contain_scroll(enabled);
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
        let height_val: f32 = self.get_viewport_height();
        if height_val > 0.0 { height_val } else { 320.0 }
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
        let total_h: f32 = if let Some(var_tree) = self.try_get_variable_heights().as_ref() {
            var_tree
                .try_borrow()
                .map(|tree: Ref<'_, FenwickHeightTree>| tree.total_height())
                .unwrap_or(0.0)
        } else {
            (self.get_total_items() as f32) * self.get_item_height().max(1.0)
        };
        let safe_total: f32 = if total_h.is_finite() { total_h } else { 0.0 };
        let safe_view: f32 = self.resolved_viewport_height();
        let clamped_view: f32 = if safe_view.is_finite() {
            safe_view.max(1.0)
        } else {
            1.0
        };
        (safe_total - clamped_view).max(0.0)
    }

    /// Advances the reactive scroll offset by `delta_y`, clamped to `[0.0, max_scroll_y()]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Virtual list configuration.
    /// - `f32` - Incremental vertical scroll delta in logical pixels.
    pub fn scroll_by(&self, delta_y: f32) {
        let max_y: f32 = self.max_scroll_y();
        let base_scroll: f32 = self.get_scroll_y().get_untracked();
        let raw_next: f32 = if base_scroll.is_finite() && delta_y.is_finite() {
            base_scroll + delta_y
        } else {
            0.0
        };
        let next: f32 = raw_next.clamp(0.0, max_y);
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
        if let Some(var_tree) = self.try_get_variable_heights().as_ref()
            && let Ok(tree_ref) = var_tree.try_borrow()
        {
            return tree_ref.visible_range(scroll_y, view_h, overscan);
        }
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
    /// - `CallbackFn` - Zero-context row builder closure taking `usize` row index and returning `NodeId`.
    ///
    /// # Returns
    ///
    /// - `EuvVirtualListHandle` - Mounted viewport root and targeted single-row update controller.
    #[must_use]
    pub fn mount_with_handle<CallbackFn>(&self, row_builder: CallbackFn) -> EuvVirtualListHandle
    where
        CallbackFn: FnMut(usize) -> NodeId + 'static,
    {
        let mut ctx: Context = Context::current();
        let live_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = live_tok.get_palette();
        let geometry: ThemeGeometry = live_tok.get_geometry();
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
        let border_w: f32 = geometry.get_border_width();
        let inner_view_h: f32 = (view_h - border_w * 2.0).max(1.0);
        let item_h: f32 = self.get_item_height().max(1.0);
        let vis_count: usize = (view_h / item_h).ceil() as usize;
        let var_heights: Option<Rc<RefCell<FenwickHeightTree>>> =
            self.try_get_variable_heights().clone();
        let total_h: f32 = if let Some(ref tree_rc) = var_heights {
            tree_rc
                .try_borrow()
                .map(|tree: Ref<'_, FenwickHeightTree>| tree.total_height())
                .unwrap_or(0.0)
        } else {
            (total_items as f32) * item_h
        };
        let max_scroll: f32 = (total_h - inner_view_h).max(0.0);
        let max_scroll_range: f32 = self.max_scroll_y();
        let on_vlist_scroll = move |ui_event: &Event| {
            if let EventKind::Scroll(delta) = ui_event.get_kind() {
                let next: f32 = (scroll_sig.get_untracked() + delta.get_y()).clamp(0.0, max_scroll);
                let _: bool = scroll_sig.set_if_changed(next);
            }
        };
        let mut scroll_base: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(view_h))
            Paint::Background(theme_palette.get_card())
            Paint::Border(Border::new(border_w, theme_palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
        };
        if self.get_contain_scroll() {
            scroll_base = scroll_base.with_overrides(Some(style! {
                Interact::StopScroll(Toggle::On)
            }));
        }
        let scroll_tertiary_style: Style =
            self.get_parts().apply_root(scroll_base, self.get_style());
        let container: NodeId = view! {
            scroll {
                style: scroll_tertiary_style
                on_scroll: on_vlist_scroll
            }
        };
        let mut rows_host_base: Style = Style::default();
        rows_host_base
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0));
        let rows_host_style: Style = self.get_parts().apply(EuvUiPart::Content, rows_host_base);
        let rows_host: NodeId = ctx.view(rows_host_style);
        ctx.append(container, rows_host);
        let init_scroll: f32 = scroll_sig.get_untracked().clamp(0.0, max_scroll);
        ctx.set_virtual_scroll(container, init_scroll, total_h);
        let scene_for_rows: SceneHandle = ctx.get_scene().clone();
        let scene_for_handle: SceneHandle = scene_for_rows.clone();
        let ctx_for_rows: Context = ctx.clone();
        let ctx_for_handle: Context = ctx.clone();
        let max_window_len: usize = vis_count
            .saturating_add(overscan.saturating_mul(2))
            .min(total_items);
        let window: Rc<RefCell<VecDeque<(usize, Scope, NodeId)>>> =
            Rc::new(RefCell::new(VecDeque::with_capacity(max_window_len)));
        let window_effect: Rc<RefCell<VecDeque<(usize, Scope, NodeId)>>> = Rc::clone(&window);
        let window_handle: Rc<RefCell<VecDeque<(usize, Scope, NodeId)>>> = Rc::clone(&window);
        let recycle_batch_size: usize = max_window_len
            .saturating_mul(2)
            .clamp(1, VIRTUAL_LIST_RECYCLE_BATCH_MAX);
        let pending_retired_nodes: Rc<RefCell<Vec<NodeId>>> =
            Rc::new(RefCell::new(Vec::with_capacity(recycle_batch_size)));
        let sync_retry: Signal<u64> = Signal::new(0);
        let retry_pending: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let (vlist_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let window_cleanup: Rc<RefCell<VecDeque<(usize, Scope, NodeId)>>> = Rc::clone(&window);
            let pending_cleanup: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&pending_retired_nodes);
            let scene_cleanup: WeakSceneHandle = scene_for_rows.downgrade();
            ReactiveRuntime::on_cleanup(move || {
                if let Ok(mut guard) = window_cleanup.try_borrow_mut() {
                    while let Some((_, row_scope, _)) = guard.pop_front() {
                        row_scope.dispose();
                    }
                }
                if let Ok(mut pending) = pending_cleanup.try_borrow_mut() {
                    scene_cleanup.with_write(
                        |tree: &mut SceneTree| dispose_virtual_list_nodes(tree, &mut pending),
                        (),
                    );
                }
            });
            let mut current_range: (usize, usize) = (0, 0);
            let mut initialized: bool = false;
            let mut retired_scopes: Vec<Scope> = Vec::with_capacity(max_window_len);
            let mut retired_nodes: Vec<NodeId> = Vec::with_capacity(max_window_len);
            let mut next_children: Vec<NodeId> = Vec::with_capacity(max_window_len);
            let mut built_rows: Vec<(usize, Scope, NodeId)> = Vec::with_capacity(max_window_len);
            let var_heights_effect: Option<Rc<RefCell<FenwickHeightTree>>> = var_heights.clone();
            let pending_retired_effect: Rc<RefCell<Vec<NodeId>>> =
                Rc::clone(&pending_retired_nodes);
            Effect::new(move || {
                let _: u64 = sync_retry.get();
                let raw_scroll: f32 = scroll_sig.get();
                let cur_scroll: f32 = raw_scroll.clamp(0.0, max_scroll);
                let (new_start, new_end, start_offset): (usize, usize, f32) = if total_items == 0 {
                    (0, 0, 0.0)
                } else if let Some(ref tree_rc) = var_heights_effect
                    && let Ok(tree_ref) = tree_rc.try_borrow()
                {
                    let clamped_for_range: f32 = raw_scroll.clamp(0.0, max_scroll_range);
                    let (start, end): (usize, usize) =
                        tree_ref.visible_range(clamped_for_range, view_h, overscan);
                    let offset: f32 = tree_ref.offset_of(start);
                    (start, end, offset)
                } else {
                    let clamped_for_range: f32 = raw_scroll.clamp(0.0, max_scroll_range);
                    let first_vis: usize = (clamped_for_range / item_h).floor() as usize;
                    let start: usize = first_vis.saturating_sub(overscan);
                    let end: usize = (first_vis + vis_count + overscan).min(total_items);
                    (start, end, (start as f32) * item_h)
                };
                let local_scroll_y: f32 = (cur_scroll - start_offset).max(0.0);
                if initialized && (new_start, new_end) == current_range && !retry_pending.get() {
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
                let (prefix_start, prefix_end, suffix_start, suffix_end): (
                    usize,
                    usize,
                    usize,
                    usize,
                ) = if has_overlap {
                    let keep_start: usize = old_start.max(new_start);
                    let keep_end: usize = old_end.min(new_end);
                    (new_start, keep_start, keep_end, new_end)
                } else {
                    (new_start, new_end, new_end, new_end)
                };
                let prefix_len: usize = prefix_end.saturating_sub(prefix_start);
                let suffix_len: usize = suffix_end.saturating_sub(suffix_start);
                built_rows.clear();
                let build_ok: bool = if prefix_len > 0 || suffix_len > 0 {
                    ReactiveRuntime::untracked(|| {
                        Context::with(ctx_for_rows.clone(), || {
                            scene_for_rows.with_mount_batch(|| {
                                match builder_for_effect.try_borrow_mut() {
                                    Ok(mut build_row) => {
                                        for idx in prefix_start..prefix_end {
                                            let (row_scope, row_node): (Scope, NodeId) =
                                                Scope::run(|_: Scope| build_row(idx));
                                            built_rows.push((idx, row_scope, row_node));
                                        }
                                        for idx in suffix_start..suffix_end {
                                            let (row_scope, row_node): (Scope, NodeId) =
                                                Scope::run(|_: Scope| build_row(idx));
                                            built_rows.push((idx, row_scope, row_node));
                                        }
                                        true
                                    }
                                    Err(_) => false,
                                }
                            })
                        })
                    })
                } else {
                    true
                };
                if !build_ok {
                    schedule_virtual_list_sync_retry(&ctx_for_rows, &retry_pending, sync_retry);
                    return;
                }
                let mut window_guard: RefMut<'_, VecDeque<(usize, Scope, NodeId)>> =
                    match window_effect.try_borrow_mut() {
                        Ok(guard) => guard,
                        Err(_) => {
                            dispose_virtual_list_rows(&scene_for_rows, &mut built_rows);
                            schedule_virtual_list_sync_retry(
                                &ctx_for_rows,
                                &retry_pending,
                                sync_retry,
                            );
                            return;
                        }
                    };
                let window_matches: bool = if initialized {
                    old_end >= old_start
                        && window_guard.len() == old_end - old_start
                        && window_guard.iter().enumerate().all(
                            |(offset, entry): (usize, &(usize, Scope, NodeId))| {
                                entry.0 == old_start + offset
                            },
                        )
                } else {
                    window_guard.is_empty()
                };
                if !window_matches {
                    drop(window_guard);
                    dispose_virtual_list_rows(&scene_for_rows, &mut built_rows);
                    schedule_virtual_list_sync_retry(&ctx_for_rows, &retry_pending, sync_retry);
                    return;
                }
                retired_scopes.clear();
                retired_nodes.clear();
                next_children.clear();
                next_children.reserve(new_end.saturating_sub(new_start));
                for &(_, _, row_node) in built_rows.iter().take(prefix_len) {
                    next_children.push(row_node);
                }
                for &(idx, row_scope, row_node) in window_guard.iter() {
                    if idx < new_start || idx >= new_end {
                        retired_scopes.push(row_scope);
                        retired_nodes.push(row_node);
                    } else {
                        next_children.push(row_node);
                    }
                }
                for &(_, _, row_node) in built_rows.iter().skip(prefix_len) {
                    next_children.push(row_node);
                }
                let committed: bool = scene_for_rows.with_write(
                    |tree: &mut SceneTree| {
                        let _: bool =
                            tree.set_children_detached(rows_host, next_children.as_slice());
                        if let Ok(mut pending) = pending_retired_effect.try_borrow_mut() {
                            let has_nested_rows: bool = retired_nodes
                                .iter()
                                .any(|node: &NodeId| tree.child_count(*node) > 0);
                            let flush_threshold: usize = if has_nested_rows {
                                recycle_batch_size.min(VIRTUAL_LIST_RECYCLE_BATCH_COMPACT)
                            } else {
                                recycle_batch_size
                            };
                            pending.extend_from_slice(&retired_nodes);
                            retired_nodes.clear();
                            if pending.len() >= flush_threshold {
                                dispose_virtual_list_nodes(tree, &mut pending);
                            }
                        } else {
                            dispose_virtual_list_nodes(tree, &mut retired_nodes);
                        }
                        let dirty_c: u16 = DIRTY_CHILDREN | DIRTY_PAINT;
                        tree.mark_dirty(rows_host, DIRTY_LAYOUT | dirty_c);
                        tree.set_virtual_scroll(container, cur_scroll, total_h);
                        tree.set_scroll_offset(container, Point::new(0.0, local_scroll_y));
                        true
                    },
                    false,
                );
                if !committed {
                    retired_scopes.clear();
                    retired_nodes.clear();
                    next_children.clear();
                    drop(window_guard);
                    dispose_virtual_list_rows(&scene_for_rows, &mut built_rows);
                    schedule_virtual_list_sync_retry(&ctx_for_rows, &retry_pending, sync_retry);
                    return;
                }
                if has_overlap {
                    while window_guard
                        .front()
                        .is_some_and(|entry: &(usize, Scope, NodeId)| entry.0 < new_start)
                    {
                        let _: Option<(usize, Scope, NodeId)> = window_guard.pop_front();
                    }
                    while window_guard
                        .back()
                        .is_some_and(|entry: &(usize, Scope, NodeId)| entry.0 >= new_end)
                    {
                        let _: Option<(usize, Scope, NodeId)> = window_guard.pop_back();
                    }
                } else {
                    window_guard.clear();
                }
                for (offset, (idx, row_scope, row_node)) in built_rows.drain(..).enumerate() {
                    if offset < prefix_len {
                        window_guard.insert(offset, (idx, row_scope, row_node));
                    } else {
                        window_guard.push_back((idx, row_scope, row_node));
                    }
                }
                drop(window_guard);
                for retired in retired_scopes.drain(..) {
                    retired.dispose();
                }
                current_range = (new_start, new_end);
                initialized = true;
                retry_pending.set(false);
                next_children.clear();
            })
        });
        let mut prewarm_nodes: Vec<NodeId> = Vec::with_capacity(recycle_batch_size);
        scene_for_handle.with_write(
            |tree: &mut SceneTree| {
                for _ in 0..recycle_batch_size {
                    prewarm_nodes.push(tree.create_fragment());
                }
                dispose_virtual_list_nodes(tree, &mut prewarm_nodes);
            },
            (),
        );
        let prewarm_scope_count: usize = max_window_len.min(8);
        let mut prewarm_scopes: Vec<Scope> = Vec::with_capacity(prewarm_scope_count);
        for _ in 0..prewarm_scope_count {
            let (tmp_scope, _): (Scope, ()) = Scope::run(|_: Scope| {});
            prewarm_scopes.push(tmp_scope);
        }
        for tmp_scope in prewarm_scopes.into_iter() {
            tmp_scope.dispose();
        }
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
    /// - `CallbackFn` - Zero-context row builder closure taking `usize` row index and returning `NodeId`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted reactive scroll viewport handle.
    pub fn mount_with<CallbackFn>(&self, row_builder: CallbackFn) -> NodeId
    where
        CallbackFn: FnMut(usize) -> NodeId + 'static,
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
    pub fn mount_pooled<TextValue, Init, Bind>(
        &self,
        mut create_row: Init,
        mut bind_row: Bind,
    ) -> NodeId
    where
        TextValue: 'static,
        Init: FnMut() -> (NodeId, TextValue) + 'static,
        Bind: FnMut(&mut TextValue, usize, &mut SceneTree) + 'static,
    {
        let mut ctx: Context = Context::current();
        let live_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = live_tok.get_palette();
        let geometry: ThemeGeometry = live_tok.get_geometry();
        let scroll_sig: Signal<f32> = self.get_scroll_y();
        let total_items: usize = self.get_total_items();
        let overscan: usize = if self.get_overscan() == 0 {
            3
        } else {
            self.get_overscan()
        };
        let view_h: f32 = self.resolved_viewport_height().max(1.0);
        let border_w: f32 = geometry.get_border_width();
        let inner_view_h: f32 = (view_h - border_w * 2.0).max(1.0);
        let item_h: f32 = self.get_item_height().max(1.0);
        let vis_count: usize = (view_h / item_h).ceil() as usize;
        let total_h: f32 = (total_items as f32) * item_h;
        let max_scroll: f32 = (total_h - inner_view_h).max(0.0);
        let max_scroll_range: f32 = self.max_scroll_y();
        let on_vlist_scroll = move |ui_event: &Event| {
            if let EventKind::Scroll(delta) = ui_event.get_kind() {
                let next: f32 = (scroll_sig.get_untracked() + delta.get_y()).clamp(0.0, max_scroll);
                let _: bool = scroll_sig.set_if_changed(next);
            }
        };
        let scroll_secondary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(view_h))
            Paint::Background(theme_palette.get_card())
            Paint::Border(Border::new(border_w, theme_palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
        };
        let container: NodeId = view! {
            scroll {
                style: scroll_secondary_style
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
        let spare_pool_rc: Rc<RefCell<Vec<(NodeId, TextValue)>>> =
            Rc::new(RefCell::new(Vec::with_capacity(max_pool_slots)));
        ReactiveRuntime::untracked(|| {
            Context::with(ctx.clone(), || {
                ctx.get_scene().with_mount_batch(|| {
                    if let Ok(mut pool_guard) = spare_pool_rc.try_borrow_mut() {
                        for _ in 0..max_pool_slots {
                            pool_guard.push(create_row());
                        }
                    }
                });
            });
        });
        let scene_for_rows: SceneHandle = ctx.get_scene().clone();
        let scene_for_cleanup: WeakSceneHandle = ctx.get_scene().downgrade();
        let spare_for_cleanup: Rc<RefCell<Vec<(NodeId, TextValue)>>> = Rc::clone(&spare_pool_rc);
        let (vlist_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                let detached: Vec<(NodeId, TextValue)> =
                    if let Ok(mut guard) = spare_for_cleanup.try_borrow_mut() {
                        take(&mut *guard)
                    } else {
                        Vec::new()
                    };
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
            let mut active_window: VecDeque<(usize, NodeId, TextValue)> =
                VecDeque::with_capacity(max_pool_slots);
            let mut next_children: Vec<NodeId> = Vec::with_capacity(max_pool_slots);
            let mut current_range: (usize, usize) = (0, 0);
            let mut initialized: bool = false;
            Effect::new(move || {
                let raw_scroll: f32 = scroll_sig.get();
                let cur_scroll: f32 = raw_scroll.clamp(0.0, max_scroll);
                if total_items == 0 {
                    return;
                }
                let clamped_for_range: f32 = raw_scroll.clamp(0.0, max_scroll_range);
                let new_start: usize = (clamped_for_range / item_h).floor() as usize;
                let new_end: usize = new_start.saturating_add(max_pool_slots).min(total_items);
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
                let new_len: usize = new_end.saturating_sub(new_start);
                if initialized && new_len == active_window.len() && new_len > 0 {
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
                let (old_start, old_end): (usize, usize) = current_range;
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
                        let dirty_c: u16 = DIRTY_CHILDREN | DIRTY_PAINT;
                        tree.mark_dirty(rows_host, DIRTY_LAYOUT | dirty_c);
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
    /// - `CallbackFn` - Mutation closure receiving `(&mut SceneTree, NodeId)` for the target row.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `index` was materialized and patched, or `false` when off-screen.
    pub fn patch_row<CallbackFn>(&self, index: usize, patch: CallbackFn) -> bool
    where
        CallbackFn: FnOnce(&mut SceneTree, NodeId),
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
        let built_opt: Option<(Scope, NodeId)> = ReactiveRuntime::untracked(|| {
            Context::with(ctx.clone(), || {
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
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let col_count: usize = col_widths.len();
        let safe_total_w: f32 = total_w.max(1.0);
        let border_h: f32 = geometry.get_border_width().max(1.0);
        let mut inner_col_st: Style = Style::default();
        if let Some(mode) = text_select {
            inner_col_st = inner_col_st.text_select(mode);
        }
        inner_col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_min_width(Length::Number(safe_total_w))
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0);
        let inner_col: NodeId = tree.create_view(inner_col_st);
        if let Some(inner_node) = tree.get_node_mut(inner_col) {
            *inner_node.get_mut_a11y() = Some(A11yProps::new(
                A11yRole::List,
                TABLE_HEADER_TITLE.to_string(),
            ));
        }
        let mut head_row_st: Style = Style::default();
        head_row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Stretch)
            .set_overflow(Overflow::Hidden);
        head_row_st
            .get_mut_paint()
            .set_background(Some(theme_palette.get_muted()));
        let head_row: NodeId = tree.create_view(head_row_st);
        if let Some(head_node) = tree.get_node_mut(head_row) {
            *head_node.get_mut_a11y() =
                Some(A11yProps::new(A11yRole::ListItem, headers.join(", ")));
        }
        let mut hdr_txt_st: Style = Style::default();
        hdr_txt_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        hdr_txt_st
            .get_mut_text()
            .set_font_size(TABLE_HEADER_FONT_SIZE)
            .set_weight(FontWeight::SemiBold)
            .set_color(theme_palette.get_muted_foreground())
            .set_overflow(TextOverflow::Wrap);
        let mut body_txt_st: Style = Style::default();
        body_txt_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        body_txt_st
            .get_mut_text()
            .set_font_size(TABLE_BODY_FONT_SIZE)
            .set_color(theme_palette.get_foreground())
            .set_overflow(TextOverflow::Wrap);
        let mut cell_styles: Vec<Style> = Vec::with_capacity(col_count);
        for &cw in col_widths.iter() {
            let pct: f32 = (cw / safe_total_w) * 100.0;
            let mut computed_style: Style = Style::default();
            computed_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_width(Length::Percent(pct))
                .set_min_width(Length::Number(cw))
                .set_flex_shrink(0.0)
                .set_align_items(AlignItems::Center)
                .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                .set_overflow(Overflow::Hidden);
            cell_styles.push(computed_style);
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
            .set_height(Length::Number(border_h))
            .set_flex_shrink(0.0);
        div_st
            .get_mut_paint()
            .set_background(Some(theme_palette.get_border()));
        let mut data_row_st: Style = Style::default();
        data_row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Stretch)
            .set_overflow(Overflow::Hidden);
        let even_bg: Color = theme_palette.get_card();
        let odd_bg: Color = theme_palette.get_muted().with_alpha(96);
        let mut all_rows: Vec<NodeId> = Vec::with_capacity(rows.len() * 2 + 1);
        all_rows.push(head_row);
        for (ri, row_cells) in rows.iter().enumerate() {
            let div_node: NodeId = tree.create_view(div_st);
            let mut row_st: Style = data_row_st;
            row_st
                .get_mut_paint()
                .set_background(Some(if ri % 2 == 1 { odd_bg } else { even_bg }));
            let row_node: NodeId = tree.create_view(row_st);
            if let Some(row_ref) = tree.get_node_mut(row_node) {
                *row_ref.get_mut_a11y() =
                    Some(A11yProps::new(A11yRole::ListItem, row_cells.join(", ")));
            }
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
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let init_fs: FullscreenSafeLayout =
            resolve_fullscreen_safe_layout(vp_sig.get_untracked(), safe_sig.get_untracked());
        let init_body: Edges = init_fs.get_body_padding();
        let dim_badge_text: String = format!("{} × {}", rows.len(), col_widths.len());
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
        let on_close_click = move |_: &Event| {
            let _: bool = fs_open.set_if_changed(false);
        };
        let close_fs_btn: NodeId = EuvFullscreenButton::exit(tokens)
            .a11y_label(TABLE_BUTTON_CLOSE)
            .on_click(on_close_click)
            .mount();
        let mut top_bar_node: NodeId = NodeId::default();
        let mut title_node: NodeId = NodeId::default();
        let mut dim_badge_node: NodeId = NodeId::default();
        let mut dim_badge_txt: NodeId = NodeId::default();
        let mut esc_badge_node: NodeId = NodeId::default();
        let mut esc_badge_txt: NodeId = NodeId::default();
        let mut div_node: NodeId = NodeId::default();
        let mut body_scroll_node: NodeId = NodeId::default();
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Margin(Edges::all(0.0))
            Space::Padding(Edges::all(0.0))
            Paint::Background(live_p.get_card())
            Paint::Radius(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
        };
        let header_surface: SurfaceColors = resolve_toolbar_header_surface(live_p);
        let action_surface: SurfaceColors = resolve_toolbar_action_surface(live_p, false, false);
        let badge_pill_style: Style = EuvFullscreenButton::toolbar_action_badge_style(live_tok);
        let badge_text_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Family(FontFamily::Monospace)
            Text::Color(action_surface.get_fg())
            Text::Overflow(TextOverflow::Clip)
            Text::SelectMode(TextSelectMode::None)
        };
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Space::Padding(init_fs.get_header_padding())
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(header_surface.get_bg())
            Layout::Overflow(Overflow::Hidden)
            Text::SelectMode(TextSelectMode::None)
        };
        let left_group_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
        };
        let right_group_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let text_style: Style = style! {
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(header_surface.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let view_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(live_g.get_border_width().max(1.0)))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(live_p.get_border())
        };
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Start)
            Space::Padding(Edges::new(
                SPACE_MD,
                SPACE_MD + init_body.get_right(),
                SPACE_MD + init_body.get_bottom(),
                SPACE_MD + init_body.get_left()
            ))
            Interact::StopScroll(Toggle::On)
        };
        let card: NodeId = view! {
            column {
                style: column_style
                row {
                    node_ref: top_bar_node
                    style: row_style
                    row {
                        style: left_group_style
                        text {
                            node_ref: title_node
                            style: text_style
                            { TABLE_HEADER_TITLE }
                        }
                        row {
                            node_ref: dim_badge_node
                            style: badge_pill_style
                            text {
                                node_ref: dim_badge_txt
                                style: badge_text_style
                                { dim_badge_text }
                            }
                        }
                    }
                    row {
                        style: right_group_style
                        row {
                            node_ref: esc_badge_node
                            style: badge_pill_style
                            text {
                                node_ref: esc_badge_txt
                                style: badge_text_style
                                { FULLSCREEN_ESC_HINT }
                            }
                        }
                        { close_fs_btn }
                    }
                }
                view {
                    node_ref: div_node
                    style: view_style
                }
                scroll {
                    node_ref: body_scroll_node
                    style: scroll_style
                    { grid_node }
                }
            }
        };
        let handle_safe: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle_safe.clone();
        let theme_first_run: Cell<bool> = Cell::new(true);
        let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let next_tok: ThemeTokens = use_live_tokens(tokens);
                if theme_first_run.replace(false) {
                    return;
                }
                let next_p: ThemePalette = next_tok.get_palette();
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(card_node) = tree.get_node_mut(card) {
                            let _: &mut PaintStyle = card_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()));
                            tree.mark_dirty(card, DIRTY_PAINT);
                        }
                        sync_toolbar_header_theme(
                            tree,
                            next_tok,
                            (top_bar_node, title_node, div_node),
                            &[
                                (dim_badge_node, dim_badge_txt),
                                (esc_badge_node, esc_badge_txt),
                            ],
                        );
                    },
                    (),
                );
            });
            Effect::new(move || {
                let fs_lay: FullscreenSafeLayout =
                    resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
                let next_hdr_pad: Edges = fs_lay.get_header_padding();
                let fs_body: Edges = fs_lay.get_body_padding();
                let next_body_pad: Edges = Edges::new(
                    SPACE_MD,
                    SPACE_MD + fs_body.get_right(),
                    SPACE_MD + fs_body.get_bottom(),
                    SPACE_MD + fs_body.get_left(),
                );
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(item_count) = tree.get_node_mut(top_bar_node) {
                            let layout: &mut LayoutStyle =
                                item_count.get_mut_style().get_mut_layout();
                            if layout.get_padding() != next_hdr_pad {
                                let _: &mut LayoutStyle = layout.set_padding(next_hdr_pad);
                                tree.mark_dirty(top_bar_node, dirty_l | DIRTY_PAINT);
                            }
                        }
                        if let Some(node_entry) = tree.get_node_mut(body_scroll_node) {
                            let layout: &mut LayoutStyle =
                                node_entry.get_mut_style().get_mut_layout();
                            if layout.get_padding() != next_body_pad {
                                let _: &mut LayoutStyle = layout.set_padding(next_body_pad);
                                tree.mark_dirty(body_scroll_node, dirty_l | DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(
                    tree,
                    &[
                        card,
                        top_bar_node,
                        title_node,
                        div_node,
                        dim_badge_node,
                        dim_badge_txt,
                        esc_badge_node,
                        esc_badge_txt,
                    ],
                );
                tree.attach_scope(card, safe_scope);
            },
            (),
        );
        card
    }
}

/// Component rendering implementation for [`EuvTable`].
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
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let Self {
            headers,
            rows,
            style,
            parts,
            ..
        } = self;
        let table_style: Option<Style> = parts.root_override(*style);
        let toolbar_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Header),
            parts.get(EuvUiPart::Toolbar),
        );
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let table_text_select: Option<TextSelectMode> = table_style
            .and_then(|computed_style: Style| computed_style.get_text().text_select_mode());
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
        let radius_md: CornerRadius = CornerRadius::all(geometry.get_radius_md().max(0.0));
        let border_w: f32 = geometry.get_border_width().max(1.0);
        let root: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut root_st: Style = Style::default();
                root_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Column)
                    .set_width(Length::Percent(100.0))
                    .set_overflow(Overflow::Hidden);
                root_st
                    .get_mut_paint()
                    .set_background(Some(theme_palette.get_card()))
                    .set_border(Border::new(
                        geometry.get_border_width(),
                        theme_palette.get_border(),
                    ))
                    .set_radius(radius_md);
                root_st = root_st.with_overrides(table_style);
                let root: NodeId = tree.create_view(root_st);
                if let Some(root_ref) = tree.get_node_mut(root) {
                    *root_ref.get_mut_a11y() = Some(A11yProps::new(
                        A11yRole::Region,
                        TABLE_HEADER_TITLE.to_string(),
                    ));
                }
                let mut toolbar_st: Style = style! {
                    Text::SelectMode(TextSelectMode::None)
                };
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
                let inline_header_surface: SurfaceColors =
                    resolve_toolbar_header_surface(theme_palette);
                toolbar_st
                    .get_mut_paint()
                    .set_background(Some(inline_header_surface.get_bg()));
                toolbar_st = toolbar_st.with_overrides(toolbar_ov);
                let toolbar_row: NodeId = tree.create_view(toolbar_st);
                let mut title_st: Style = Style::default();
                title_st
                    .get_mut_layout()
                    .set_flex_grow(1.0)
                    .set_flex_shrink(1.0)
                    .set_min_width(Length::Number(0.0));
                title_st
                    .get_mut_text()
                    .set_font_size(11.5)
                    .set_weight(FontWeight::SemiBold)
                    .set_color(theme_palette.get_muted_foreground())
                    .set_overflow(TextOverflow::Ellipsis);
                title_st = title_st.with_overrides(title_ov);
                let title_node: NodeId = tree.create_text(summary_text, title_st);
                let mut div_st: Style = Style::default();
                div_st
                    .get_mut_layout()
                    .set_width(Length::Percent(100.0))
                    .set_height(Length::Number(border_w));
                div_st
                    .get_mut_paint()
                    .set_background(Some(theme_palette.get_border()));
                let div_node: NodeId = tree.create_view(div_st);
                let mut scroll_st: Style = Style::default();
                scroll_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Column)
                    .set_align_items(AlignItems::Start)
                    .set_width(Length::Percent(100.0))
                    .set_max_height(Length::Number(TABLE_INLINE_MAX_HEIGHT));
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
                    .set_background(Some(theme_palette.get_card()))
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
                let on_open_fs: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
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
                    let on_fs_key: EventHandler = Rc::new(RefCell::new(move |ui_event: &Event| {
                        if matches!(
                            ui_event.get_kind(),
                            EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                        ) && fs_open.get_untracked()
                        {
                            let _: bool = fs_open.set_if_changed(false);
                        }
                    }));
                    ctx_fs.get_scene().with_write(
                        |scene_tree: &mut SceneTree| {
                            if let Some(node) = scene_tree.get_node_mut(fs_portal) {
                                let _: &mut InteractionState =
                                    node.get_mut_interaction().set_focusable(true);
                                node.get_mut_handlers().set_on_key_down(Some(on_fs_key));
                            }
                        },
                        (),
                    );
                    let (ov_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                        ReactiveRuntime::on_cleanup(move || {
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
                        let prev_vp: Rc<Cell<Size>> = Rc::new(Cell::new(vp_sig.get_untracked()));
                        let prev_vp_enter: Rc<Cell<Size>> = Rc::clone(&prev_vp);
                        let _: Effect = Effect::new(move || {
                            let box_size: Size = vp_sig.get();
                            if !fs_open.get() || box_size == prev_vp.get() {
                                return;
                            }
                            prev_vp.set(box_size);
                            let next_w: Length = Length::Number(box_size.get_width().max(1.0));
                            let next_h: Length = Length::Number(box_size.get_height().max(1.0));
                            handle_vp.with_write(
                                |tree_ref: &mut SceneTree| {
                                    if let Some(item_count) = tree_ref.get_node_mut(fs_portal) {
                                        let lay: &mut LayoutStyle =
                                            item_count.get_mut_style().get_mut_layout();
                                        if lay.get_width() != next_w || lay.get_height() != next_h {
                                            let _: &mut LayoutStyle =
                                                lay.set_width(next_w).set_height(next_h);
                                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                            tree_ref.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                            Context::notify_frame_needed();
                                        }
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
                                prev_vp_enter.set(vp_sig.get_untracked());
                                let modal_card: NodeId = Context::with(ctx_build.clone(), || {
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
                                        |blend_factor: &mut SceneTree| {
                                            if blend_factor.get_node(fs_portal).is_none()
                                                || blend_factor.get_node(modal_card).is_none()
                                            {
                                                return false;
                                            }
                                            blend_factor.cancel_subtree_transitions(fs_portal);
                                            blend_factor.replace_children(fs_portal, &[modal_card]);
                                            if let Some(node_entry) =
                                                blend_factor.get_node_mut(fs_portal)
                                            {
                                                let element_style: &mut Style =
                                                    node_entry.get_mut_style();
                                                element_style
                                                    .get_mut_layout()
                                                    .set_display(Display::Flex)
                                                    .set_width(Length::Percent(100.0))
                                                    .set_height(Length::Percent(100.0));
                                                element_style
                                                    .get_mut_paint()
                                                    .set_background(Some(live_bg))
                                                    .set_pointer_events(PointerEvents::Auto);
                                            }
                                            animate_fullscreen_portal_enter(
                                                blend_factor,
                                                fs_portal,
                                            );
                                            let _: Vec<(EventHandler, Event)> =
                                                blend_factor.update_focus(Some(fs_portal));
                                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                            blend_factor
                                                .mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                            Context::notify_frame_needed();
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
                                Context::notify_frame_needed();
                            } else {
                                in_enter_guard.set(false);
                                if fs_acquired.replace(false) {
                                    exit_fullscreen();
                                }
                                animate_fullscreen_portal_exit(&ctx_build, fs_portal, true);
                            }
                        })
                    });
                    ctx_fs.get_scene().with_write(
                        |time_step: &mut SceneTree| {
                            time_step.attach_scope(root, ov_scope);
                        },
                        (),
                    );
                }));
                let fs_btn: NodeId = EuvFullscreenButton::enter(base_tokens)
                    .a11y_label(TABLE_BUTTON_FULLSCREEN)
                    .on_click_handler(on_open_fs)
                    .mount_in_tree(tree, ctx.get_scene().clone());
                tree.append_children(toolbar_row, &[title_node, fs_btn]);
                tree.append_children(root, &[toolbar_row, div_node, scroll_node, fs_portal]);
                root
            },
            NodeId::default(),
        );
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let prev_tok: Rc<Cell<ThemeTokens>> = Rc::new(Cell::new(tokens));
        let (theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_tok: ThemeTokens = use_live_tokens(base_tokens);
                let old_tok: ThemeTokens = prev_tok.replace(next_tok);
                if old_tok == next_tok {
                    return;
                }
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        remap_subtree_theme_in_place(tree, root, old_tok, next_tok);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, theme_scope);
            },
            (),
        );
        root
    }
}
