use super::*;

/// Default neutral interactive state spanning `0%..=100%` with all series visible.
impl Default for EuvChartState {
    /// Creates an initial neutral chart interaction state.
    ///
    /// # Returns
    ///
    /// - `Self` - Default chart state.
    fn default() -> Self {
        Self {
            hidden_series: Vec::new(),
            zoom_start_pct: 0.0,
            zoom_end_pct: 100.0,
            magic_type: EuvChartMagicType::Default,
            data_view_open: false,
            selected_pie_slice: None,
            hover_pos: None,
        }
    }
}

/// Constructors and hit-testing helpers for `EuvChartDatumHit`.
impl EuvChartDatumHit {
    /// Creates a circular point datum hit target.
    ///
    /// # Arguments
    ///
    /// - `(usize, String, usize)` - Tuple `(series_index, series_name, data_index)`.
    /// - `(String, f32, String)` - Tuple `(category_label, value, detail)`.
    /// - `Color` - Swatch color.
    /// - `Point` - Anchor coordinate.
    /// - `f32` - Hit radius in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Point hit record.
    #[must_use]
    pub(crate) fn point_hit(
        id: (usize, String, usize),
        info: (String, f32, String),
        color: Color,
        anchor: Point,
        hit_radius: f32,
    ) -> Self {
        let (series_index, series_name, data_index): (usize, String, usize) = id;
        let (category_label, value, detail): (String, f32, String) = info;
        Self {
            series_index,
            series_name,
            data_index,
            category_label,
            value,
            detail,
            color,
            anchor,
            hit_radius,
            hit_rect: None,
        }
    }

    /// Creates a rectangular box datum hit target.
    ///
    /// # Arguments
    ///
    /// - `(usize, String, usize)` - Tuple `(series_index, series_name, data_index)`.
    /// - `(String, f32, String)` - Tuple `(category_label, value, detail)`.
    /// - `Color` - Swatch color.
    /// - `Point` - Tooltip anchor point.
    /// - `Rect` - Bounding hit rectangle.
    ///
    /// # Returns
    ///
    /// - `Self` - Rectangular hit record.
    #[must_use]
    pub(crate) fn rect_hit(
        id: (usize, String, usize),
        info: (String, f32, String),
        color: Color,
        anchor: Point,
        rect: Rect,
    ) -> Self {
        let (series_index, series_name, data_index): (usize, String, usize) = id;
        let (category_label, value, detail): (String, f32, String) = info;
        Self {
            series_index,
            series_name,
            data_index,
            category_label,
            value,
            detail,
            color,
            anchor,
            hit_radius: 12.0,
            hit_rect: Some(rect),
        }
    }

    /// Returns the optional rectangular hit bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Datum hit record.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Hit box when rectangular.
    #[must_use]
    pub fn hit_rect_opt(&self) -> Option<Rect> {
        let Self { hit_rect, .. } = *self;
        hit_rect
    }

    /// Tests whether `pt` falls inside this datum's hit box or circular hit radius.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Datum hit record.
    /// - `Point` - Probe pointer coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - True when `pt` hits this datum.
    #[must_use]
    pub fn contains(&self, point_coords: Point) -> bool {
        if let Some(red_val) = self.hit_rect_opt() {
            return point_coords.get_x() >= red_val.get_x()
                && point_coords.get_x() <= red_val.get_x() + red_val.get_width()
                && point_coords.get_y() >= red_val.get_y()
                && point_coords.get_y() <= red_val.get_y() + red_val.get_height();
        }
        let dx: f32 = point_coords.get_x() - self.get_anchor().get_x();
        let dy: f32 = point_coords.get_y() - self.get_anchor().get_y();
        (dx * dx + dy * dy) <= self.get_hit_radius() * self.get_hit_radius()
    }
}

/// Interactive state transitions for `EuvChartState`.
impl EuvChartState {
    /// Initializes chart interaction state from a declarative `EuvChartOption`.
    ///
    /// # Arguments
    ///
    /// - `&EuvChartOption` - Declarative chart option.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized state honoring initial series visibility and data-zoom range.
    #[must_use]
    pub fn from_option(option: &EuvChartOption) -> Self {
        let mut node_style: Self = Self::default();
        for source_val in option.get_series().iter() {
            if !source_val.get_visible() {
                node_style
                    .get_mut_hidden_series()
                    .push(source_val.get_name().clone());
            }
        }
        let initial_dz: Option<&EuvChartDataZoom> = option
            .get_data_zoom()
            .iter()
            .find(|dz: &&EuvChartDataZoom| dz.get_kind() == EuvChartDataZoomKind::Slider)
            .or_else(|| option.get_data_zoom().first());
        if let Some(dz) = initial_dz {
            node_style.set_zoom_start_pct(dz.get_start_pct().clamp(0.0, 99.0));
            node_style.set_zoom_end_pct(
                dz.get_end_pct()
                    .clamp(node_style.get_zoom_start_pct() + 1.0, 100.0),
            );
        }
        node_style
    }

    /// Returns whether the series named `name` is currently visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Chart state.
    /// - `&str` - Series name.
    ///
    /// # Returns
    ///
    /// - `bool` - True when visible.
    #[must_use]
    pub fn is_series_visible(&self, name: &str) -> bool {
        !self
            .get_hidden_series()
            .iter()
            .any(|height_val: &String| height_val.as_str() == name)
    }

    /// Toggles visibility for `name` and returns its new visible boolean state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable chart state.
    /// - `&str` - Series name to toggle.
    ///
    /// # Returns
    ///
    /// - `bool` - New visibility (`true` = now visible, `false` = now hidden).
    pub fn toggle_series(&mut self, name: &str) -> bool {
        if let Some(pos) = self
            .get_hidden_series()
            .iter()
            .position(|height_val: &String| height_val.as_str() == name)
        {
            let _: String = self.get_mut_hidden_series().remove(pos);
            true
        } else {
            self.get_mut_hidden_series().push(name.to_string());
            false
        }
    }

    /// Sets the active zoom percentage window `[start_pct, end_pct]` respecting `min_span_pct`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable chart state.
    /// - `f32` - Requested lower percentage.
    /// - `f32` - Requested upper percentage.
    /// - `f32` - Minimum allowed span percentage.
    pub fn set_zoom(&mut self, start_pct: f32, end_pct: f32, min_span_pct: f32) {
        let safe_min_span: f32 = if min_span_pct.is_finite() {
            min_span_pct
        } else {
            2.0
        };
        let min_span: f32 = safe_min_span.clamp(2.0, 95.0);
        let safe_start: f32 = if start_pct.is_finite() {
            start_pct
        } else {
            0.0
        };
        let safe_end: f32 = if end_pct.is_finite() { end_pct } else { 100.0 };
        let lo: f32 = safe_start.clamp(0.0, 100.0 - min_span);
        let hi: f32 = safe_end.clamp(lo + min_span, 100.0);
        self.set_zoom_start_pct(lo);
        self.set_zoom_end_pct(hi);
    }

    /// Zooms the active window centered around normalized plot cursor `anchor_frac` in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable chart state.
    /// - `f32` - Wheel delta (negative zooms in, positive zooms out).
    /// - `f32` - Normalized horizontal cursor position in `[0.0, 1.0]`.
    /// - `f32` - Minimum allowed span percentage.
    ///
    /// # Returns
    ///
    /// - `bool` - True when the zoom window changed.
    pub fn zoom_by_wheel(&mut self, wheel_delta: f32, anchor_frac: f32, min_span_pct: f32) -> bool {
        if !wheel_delta.is_finite() || wheel_delta.abs() < 1e-4 {
            return false;
        }
        let cur_start: f32 = self.get_zoom_start_pct();
        let cur_end: f32 = self.get_zoom_end_pct();
        let cur_span: f32 = (cur_end - cur_start).max(1.0);
        let factor: f32 = if wheel_delta < 0.0 { 0.85 } else { 1.18 };
        let safe_min_span: f32 = if min_span_pct.is_finite() {
            min_span_pct
        } else {
            2.0
        };
        let min_span: f32 = safe_min_span.clamp(2.0, 95.0);
        let safe_anchor: f32 = if anchor_frac.is_finite() {
            anchor_frac.clamp(0.0, 1.0)
        } else {
            0.5
        };
        let next_span: f32 = (cur_span * factor).clamp(min_span, 100.0);
        let pivot: f32 = cur_start + cur_span * safe_anchor;
        let mut next_start: f32 = pivot - next_span * safe_anchor;
        let mut next_end: f32 = next_start + next_span;
        if next_start < 0.0 {
            next_end = (next_end - next_start).min(100.0);
            next_start = 0.0;
        }
        if next_end > 100.0 {
            next_start = (next_start - (next_end - 100.0)).max(0.0);
            next_end = 100.0;
        }
        let changed: bool =
            (next_start - cur_start).abs() > 0.05 || (next_end - cur_end).abs() > 0.05;
        self.set_zoom_start_pct(next_start);
        self.set_zoom_end_pct(next_end);
        changed
    }

    /// Pans the active zoomed window horizontally by `delta_pct` while preserving span length.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable chart state.
    /// - `f32` - Percentage shift along the axis.
    ///
    /// # Returns
    ///
    /// - `bool` - True when the zoom window moved.
    pub fn pan_by_pct(&mut self, delta_pct: f32) -> bool {
        if !delta_pct.is_finite() {
            return false;
        }
        let cur_start: f32 = self.get_zoom_start_pct();
        let cur_end: f32 = self.get_zoom_end_pct();
        let span: f32 = (cur_end - cur_start).clamp(0.0, 100.0);
        if span >= 99.9 {
            return false;
        }
        let max_start: f32 = (100.0 - span).max(0.0);
        let next_start: f32 = (cur_start + delta_pct).clamp(0.0, max_start);
        let next_end: f32 = next_start + span;
        let changed: bool = (next_start - cur_start).abs() > 0.05;
        self.set_zoom_start_pct(next_start);
        self.set_zoom_end_pct(next_end);
        changed
    }

    /// Cycles the toolbox `MagicType` override (`Default -> Line -> Bar -> Stack -> Default`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable chart state.
    ///
    /// # Returns
    ///
    /// - `EuvChartMagicType` - Newly active MagicType mode.
    pub fn cycle_magic_type(&mut self) -> EuvChartMagicType {
        let next: EuvChartMagicType = match self.get_magic_type() {
            EuvChartMagicType::Default => EuvChartMagicType::Line,
            EuvChartMagicType::Line => EuvChartMagicType::Bar,
            EuvChartMagicType::Bar => EuvChartMagicType::Stack,
            EuvChartMagicType::Stack => EuvChartMagicType::Default,
        };
        self.set_magic_type(next);
        next
    }

    /// Toggles the tabular `DataView` panel open or closed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable chart state.
    ///
    /// # Returns
    ///
    /// - `bool` - New open state.
    pub fn toggle_data_view(&mut self) -> bool {
        let next: bool = !self.get_data_view_open();
        self.set_data_view_open(next);
        next
    }

    /// Toggles radial pop-out selection for pie slice `idx`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable chart state.
    /// - `usize` - Clicked slice index.
    pub fn toggle_pie_slice(&mut self, idx: usize) {
        let next: Option<usize> = if self.selected_pie_slice_opt() == Some(idx) {
            None
        } else {
            Some(idx)
        };
        self.set_selected_pie_slice(next);
    }

    /// Restores legend visibility, zoom bounds, magic type, pie selection, and data-view back to `option` defaults.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable chart state.
    /// - `&EuvChartOption` - Declarative chart option defaults.
    pub fn restore(&mut self, option: &EuvChartOption) {
        *self = Self::from_option(option);
    }

    /// Returns a copy of this chart state with `hover_pos` cleared for static base-layer paint caching.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Chart state reference.
    ///
    /// # Returns
    ///
    /// - `Self` - Hover-independent chart state key.
    #[must_use]
    pub fn without_hover(&self) -> Self {
        let mut copy: Self = self.clone();
        let _: &mut Self = copy.set_hover_pos(None);
        copy
    }

    /// Returns whether all hover-independent fields of `self` match `other` without cloning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - First chart state reference.
    /// - `&Self` - Second chart state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all non-hover fields are equal.
    #[must_use]
    pub(crate) fn matches_without_hover(&self, other: &Self) -> bool {
        self.get_hidden_series() == other.get_hidden_series()
            && self.get_zoom_start_pct() == other.get_zoom_start_pct()
            && self.get_zoom_end_pct() == other.get_zoom_end_pct()
            && self.get_magic_type() == other.get_magic_type()
            && self.get_data_view_open() == other.get_data_view_open()
            && self.selected_pie_slice_opt() == other.selected_pie_slice_opt()
    }

    /// Returns the optional popped-out pie slice index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Chart state.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Active popped-out slice index.
    #[must_use]
    pub fn selected_pie_slice_opt(&self) -> Option<usize> {
        let Self {
            selected_pie_slice, ..
        } = *self;
        selected_pie_slice
    }

    /// Returns the optional active hover pointer coordinate.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Chart state.
    ///
    /// # Returns
    ///
    /// - `Option<Point>` - Pointer coordinate in logical canvas space.
    #[must_use]
    pub fn hover_pos_opt(&self) -> Option<Point> {
        let Self { hover_pos, .. } = *self;
        hover_pos
    }
}

/// Safe optional field accessor for `EuvChartRenderResult`.
impl EuvChartRenderResult {
    /// Returns the bottom interactive slider geometry when a `DataZoom::Slider` was drawn.
    ///
    /// # Returns
    ///
    /// - `Option<EuvChartSliderRects>` - Slider hit geometry.
    #[must_use]
    pub fn slider_rects_opt(&self) -> Option<EuvChartSliderRects> {
        let Self { slider_rects, .. } = *self;
        slider_rects
    }

    /// Returns a copy of this render result with all logical hit-test coordinates shifted by `(dx, dy)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source local-origin render result.
    /// - `f32` - Horizontal shift in logical pixels.
    /// - `f32` - Vertical shift in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Translated render result aligned with the active canvas origin.
    #[must_use]
    pub(crate) fn translated(&self, dx: f32, dy: f32) -> Self {
        let mut out: Self = self.clone();
        if dx == 0.0 && dy == 0.0 {
            return out;
        }
        let pr_src: Rect = out.get_plot_rect();
        let pr: Rect = Rect::new(
            pr_src.get_x() + dx,
            pr_src.get_y() + dy,
            pr_src.get_width(),
            pr_src.get_height(),
        );
        let _: &mut Self = out.set_plot_rect(pr);
        for hit in out.get_mut_hits().iter_mut() {
            let cur_a: Point = hit.get_anchor();
            let next_anchor: Point = Point::new(cur_a.get_x() + dx, cur_a.get_y() + dy);
            let _: &mut EuvChartDatumHit = hit.set_anchor(next_anchor);
            if let Some(hr) = hit.hit_rect_opt() {
                let shifted_hr: Rect = Rect::new(
                    hr.get_x() + dx,
                    hr.get_y() + dy,
                    hr.get_width(),
                    hr.get_height(),
                );
                let _: &mut EuvChartDatumHit = hit.set_hit_rect(Some(shifted_hr));
            }
        }
        for leg in out.get_mut_legend_hits().iter_mut() {
            let lr: Rect = leg.get_rect();
            let next_rect: Rect = Rect::new(
                lr.get_x() + dx,
                lr.get_y() + dy,
                lr.get_width(),
                lr.get_height(),
            );
            let _: &mut EuvChartLegendHit = leg.set_rect(next_rect);
        }
        if let Some(mut sl) = out.slider_rects_opt() {
            let tr: Rect = sl.get_track_rect();
            let wr: Rect = sl.get_window_rect();
            let lh: Rect = sl.get_left_handle();
            let rh: Rect = sl.get_right_handle();
            let _: &mut EuvChartSliderRects = sl
                .set_track_rect(Rect::new(
                    tr.get_x() + dx,
                    tr.get_y() + dy,
                    tr.get_width(),
                    tr.get_height(),
                ))
                .set_window_rect(Rect::new(
                    wr.get_x() + dx,
                    wr.get_y() + dy,
                    wr.get_width(),
                    wr.get_height(),
                ))
                .set_left_handle(Rect::new(
                    lh.get_x() + dx,
                    lh.get_y() + dy,
                    lh.get_width(),
                    lh.get_height(),
                ))
                .set_right_handle(Rect::new(
                    rh.get_x() + dx,
                    rh.get_y() + dy,
                    rh.get_width(),
                    rh.get_height(),
                ));
            let _: &mut Self = out.set_slider_rects(Some(sl));
        }
        out
    }
}

/// Global 2D bounding-box collision registry operations for `OccupiedLabels`.
impl OccupiedLabels {
    /// Tests whether `candidate` stays completely inside `clip`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Candidate rectangle.
    /// - `Rect` - Containment boundary rectangle.
    ///
    /// # Returns
    ///
    /// - `bool` - True when all four edges of `candidate` stay within `clip`.
    #[must_use]
    pub(crate) fn fits_inside(candidate: Rect, clip: Rect) -> bool {
        candidate.get_width() > 0.5
            && candidate.get_height() > 0.5
            && candidate.get_x() >= clip.get_x() - 0.15
            && candidate.right() <= clip.right() + 0.15
            && candidate.get_y() >= clip.get_y() - 0.15
            && candidate.bottom() <= clip.bottom() + 0.15
    }

    /// Tests whether `candidate` inflated by `padding` intersects any previously registered rectangle.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Candidate label rectangle.
    /// - `f32` - Minimum separation clearance in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - True when `candidate` overlaps an existing occupied region.
    #[must_use]
    pub(crate) fn intersects_any(&self, candidate: Rect, padding: f32) -> bool {
        let cx0: f32 = candidate.get_x() - padding;
        let cy0: f32 = candidate.get_y() - padding;
        let cx1: f32 = candidate.right() + padding;
        let cy1: f32 = candidate.bottom() + padding;
        for existing in self.get_rects().iter() {
            if cx0 < existing.right()
                && cx1 > existing.get_x()
                && cy0 < existing.bottom()
                && cy1 > existing.get_y()
            {
                return true;
            }
        }
        false
    }

    /// Unconditionally registers a committed chrome, axis, or obstacle rectangle.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Rectangle to mark occupied.
    pub(crate) fn register(&mut self, rect: Rect) {
        if rect.get_width() > 0.5 && rect.get_height() > 0.5 {
            self.get_mut_rects().push(rect);
        }
    }

    /// Returns `true` when `candidate` fits inside both `clip` and `canvas_bounds` without overlapping any previously claimed region.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Candidate label rectangle.
    /// - `Rect` - Local containment rectangle.
    /// - `f32` - Minimum clearance gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `candidate` can be claimed cleanly.
    #[must_use]
    pub(crate) fn can_claim(&self, candidate: Rect, clip: Rect, padding: f32) -> bool {
        let effective_clip: Rect = clip.intersect(self.get_canvas_bounds()).unwrap_or_default();
        Self::fits_inside(candidate, effective_clip) && !self.intersects_any(candidate, padding)
    }

    /// Claims `candidate` if it fits inside both `clip` and `canvas_bounds` without intersecting existing regions.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Candidate label rectangle.
    /// - `Rect` - Local containment rectangle.
    /// - `f32` - Minimum clearance gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - True when `candidate` was accepted and recorded.
    pub(crate) fn try_claim(&mut self, candidate: Rect, clip: Rect, padding: f32) -> bool {
        let effective_clip: Rect = clip.intersect(self.get_canvas_bounds()).unwrap_or_default();
        if !Self::fits_inside(candidate, effective_clip) {
            return false;
        }
        if self.intersects_any(candidate, padding) {
            return false;
        }
        self.get_mut_rects().push(candidate);
        true
    }

    /// Tests an ordered slice of candidate rectangles and claims the first non-overlapping in-bounds option.
    ///
    /// # Arguments
    ///
    /// - `&[Rect]` - Priority-ordered candidate rectangles.
    /// - `Rect` - Local containment boundary.
    /// - `f32` - Minimum clearance gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Claimed rectangle, or `None` when every candidate collides or overflows.
    pub(crate) fn try_place_candidates(
        &mut self,
        candidates: &[Rect],
        clip: Rect,
        padding: f32,
    ) -> Option<Rect> {
        candidates
            .iter()
            .find(|&&cand| self.try_claim(cand, clip, padding))
            .copied()
    }

    /// Clamps each desired top-left origin inside `clip` for `size` and claims the first non-overlapping placement.
    ///
    /// # Arguments
    ///
    /// - `&[Point]` - Priority-ordered desired top-left positions.
    /// - `Size` - Measured label dimensions.
    /// - `Rect` - Local containment boundary.
    /// - `f32` - Minimum clearance gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Claimed clamped rectangle, or `None` when overcrowded.
    pub(crate) fn try_place_clamped(
        &mut self,
        origins: &[Point],
        size: Size,
        clip: Rect,
        padding: f32,
    ) -> Option<Rect> {
        let eff_clip: Rect = clip.intersect(self.get_canvas_bounds()).unwrap_or_default();
        if size.get_width() > eff_clip.get_width() + 0.15
            || size.get_height() > eff_clip.get_height() + 0.15
        {
            return None;
        }
        let pad_x: f32 = if eff_clip.get_width() >= size.get_width() + 3.0 {
            1.5
        } else {
            0.0
        };
        let pad_y: f32 = if eff_clip.get_height() >= size.get_height() + 3.0 {
            1.5
        } else if eff_clip.get_height() >= size.get_height() + 1.2 {
            0.6
        } else {
            0.0
        };
        let min_x: f32 = eff_clip.get_x() + pad_x;
        let max_x: f32 = (eff_clip.right() - pad_x - size.get_width()).max(min_x);
        let min_y: f32 = eff_clip.get_y() + pad_y;
        let max_y: f32 = (eff_clip.bottom() - pad_y - size.get_height()).max(min_y);
        for &origin in origins.iter() {
            let cx: f32 = origin.get_x().clamp(min_x, max_x);
            let cy: f32 = origin.get_y().clamp(min_y, max_y);
            let cand: Rect = Rect::new(cx, cy, size.get_width(), size.get_height());
            if !self.intersects_any(cand, padding) {
                self.get_mut_rects().push(cand);
                return Some(cand);
            }
        }
        None
    }
}

/// Safe short-lived collision-registry helpers on `ChartDrawFrame`.
impl ChartDrawFrame<'_> {
    /// Returns the safe outer canvas containment bounds recorded in the shared registry.
    ///
    /// # Returns
    ///
    /// - `Rect` - Safe canvas bounds.
    #[must_use]
    pub(crate) fn safe_canvas(&self) -> Rect {
        self.get_occupied()
            .try_borrow()
            .map(|guard: Ref<'_, OccupiedLabels>| guard.get_canvas_bounds())
            .unwrap_or_default()
    }

    /// Registers an occupied chrome, axis, or label rectangle in the shared collision registry.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Occupied rectangle to record.
    pub(crate) fn register_label(&self, rect: Rect) {
        if let Ok(mut guard) = self.get_occupied().try_borrow_mut() {
            guard.register(rect);
        }
    }

    /// Returns `true` when `candidate` fits inside `clip` and clears all previously placed labels by `padding` pixels without mutating the registry.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Candidate label rectangle.
    /// - `Rect` - Local containment boundary.
    /// - `f32` - Minimum clearance gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `candidate` is collision-free and in-bounds.
    #[must_use]
    pub(crate) fn can_claim_label(&self, candidate: Rect, clip: Rect, padding: f32) -> bool {
        if let Ok(guard) = self.get_occupied().try_borrow() {
            guard.can_claim(candidate, clip, padding)
        } else {
            false
        }
    }

    /// Attempts to claim `candidate` inside `clip` with `padding` clearance against all previously placed labels.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Candidate label rectangle.
    /// - `Rect` - Local containment boundary.
    /// - `f32` - Minimum clearance gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - True when claimed.
    #[must_use]
    pub(crate) fn try_claim_label(&self, candidate: Rect, clip: Rect, padding: f32) -> bool {
        if let Ok(mut guard) = self.get_occupied().try_borrow_mut() {
            guard.try_claim(candidate, clip, padding)
        } else {
            false
        }
    }

    /// Attempts to claim the first collision-free candidate rectangle from `candidates`.
    ///
    /// # Arguments
    ///
    /// - `&[Rect]` - Priority-ordered candidate rectangles.
    /// - `Rect` - Local containment boundary.
    /// - `f32` - Minimum clearance gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Claimed rectangle when available.
    #[must_use]
    pub(crate) fn try_place_label_candidates(
        &self,
        candidates: &[Rect],
        clip: Rect,
        padding: f32,
    ) -> Option<Rect> {
        if let Ok(mut guard) = self.get_occupied().try_borrow_mut() {
            guard.try_place_candidates(candidates, clip, padding)
        } else {
            None
        }
    }

    /// Attempts to clamp each origin in `origins` inside `clip` and claim the first collision-free rect.
    ///
    /// # Arguments
    ///
    /// - `&[Point]` - Priority-ordered top-left origins.
    /// - `Size` - Measured label size.
    /// - `Rect` - Local containment boundary.
    /// - `f32` - Minimum clearance gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Claimed rectangle when available.
    #[must_use]
    pub(crate) fn try_place_label_clamped(
        &self,
        origins: &[Point],
        size: Size,
        clip: Rect,
        padding: f32,
    ) -> Option<Rect> {
        if let Ok(mut guard) = self.get_occupied().try_borrow_mut() {
            guard.try_place_clamped(origins, size, clip, padding)
        } else {
            None
        }
    }
}

/// Optional field accessors for `ChartRegionLayout`.
impl ChartRegionLayout {
    /// Returns a reference to the optional resolved title block.
    ///
    /// # Returns
    ///
    /// - `Option<&ResolvedTitleBlock>` - Resolved title and subtitle geometry.
    #[must_use]
    pub(crate) fn title_ref(&self) -> Option<&ResolvedTitleBlock> {
        let Self { title, .. } = self;
        title.as_ref()
    }

    /// Returns a reference to the optional resolved legend layout.
    ///
    /// # Returns
    ///
    /// - `Option<&ResolvedLegendLayout>` - Resolved legend chips and area.
    #[must_use]
    pub(crate) fn legend_ref(&self) -> Option<&ResolvedLegendLayout> {
        let Self { legend, .. } = self;
        legend.as_ref()
    }

    /// Returns a reference to the optional resolved visual-map chrome layout.
    ///
    /// # Returns
    ///
    /// - `Option<&ResolvedVisualMapLayout>` - Resolved visual-map geometry.
    #[must_use]
    pub(crate) fn visual_map_ref(&self) -> Option<&ResolvedVisualMapLayout> {
        let Self { visual_map, .. } = self;
        visual_map.as_ref()
    }

    /// Returns the optional bottom interactive `DataZoom::Slider` bounds.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Reserved slider rectangle when enabled.
    #[must_use]
    pub(crate) fn slider_rect_opt(&self) -> Option<Rect> {
        let Self { slider_rect, .. } = *self;
        slider_rect
    }
}

/// Two-pass constraint-driven outer chrome region solver for ECharts canvases.
impl ChartRegionSolver {
    /// Measures and reserves non-overlapping regions for Toolbox, Title, Subtitle, Legend, DataZoom Slider, and VisualMap before allocating `content_rect`.
    ///
    /// # Arguments
    ///
    /// - `&EuvChartOption` - Declarative chart option document.
    /// - `(Rect, Rect)` - Full logical canvas `bounds` and clamped visible scroll viewport `vis`.
    /// - `(&[EuvChartSeries], &[bool])` - Effective chart series and visibility flags.
    /// - `&[Color]` - Resolved categorical color palette.
    /// - `Option<&EuvChartVisualEvaluator>` - Optional active visual-map evaluator.
    /// - `bool` - When `true`, skips canvas title/toolbox reservation (widget header bar owns title).
    /// - `&mut OccupiedLabels` - Global collision registry receiving all committed chrome boxes.
    ///
    /// # Returns
    ///
    /// - `ChartRegionLayout` - Disjoint outer chrome layout and inner content rectangle.
    #[must_use]
    pub(crate) fn solve(
        option: &EuvChartOption,
        rects: (Rect, Rect),
        series_vis: (&[EuvChartSeries], &[bool]),
        palette: &[Color],
        visual_eval: Option<&EuvChartVisualEvaluator>,
        suppress_title: bool,
        occupied: &mut OccupiedLabels,
    ) -> ChartRegionLayout {
        let (bounds, vis): (Rect, Rect) = rects;
        let outer_pad: f32 = if bounds.get_width() < 340.0 || bounds.get_height() < 250.0 {
            ENGINE_CANVAS_MIN_PAD
        } else {
            ENGINE_CANVAS_PAD
        };
        let safe_canvas: Rect = Rect::new(
            bounds.get_x() + outer_pad,
            bounds.get_y() + outer_pad,
            (bounds.get_width() - outer_pad * 2.0).max(20.0),
            (bounds.get_height() - outer_pad * 2.0).max(20.0),
        );
        occupied.set_canvas_bounds(safe_canvas);
        let vis_chrome_x: f32 = (vis.get_x() + outer_pad).max(safe_canvas.get_x());
        let vis_chrome_right: f32 = (vis.right() - outer_pad).min(safe_canvas.right());
        let vis_chrome_w: f32 = (vis_chrome_right - vis_chrome_x).max(20.0);
        let mut remaining: Rect = safe_canvas;
        let has_title: bool = !suppress_title
            && option.title_opt().is_some_and(|t_cfg: &EuvChartTitle| {
                !t_cfg.get_text().is_empty() || !t_cfg.get_subtext().is_empty()
            });
        let toolbox_rect: Option<Rect> = if has_title {
            resolve_toolbox_reservation(
                option.toolbox_opt(),
                vis_chrome_x,
                vis_chrome_w,
                safe_canvas.get_y(),
            )
        } else {
            None
        };
        if let Some(tb_r) = toolbox_rect {
            occupied.register(tb_r);
        }
        let mut title: Option<ResolvedTitleBlock> = None;
        if let Some(title_cfg) = option.title_opt()
            && has_title
        {
            let tb_w: f32 = toolbox_rect
                .map(|r_box: Rect| r_box.get_width() + 8.0)
                .unwrap_or(0.0);
            let resolved: ResolvedTitleBlock = resolve_title_block(
                title_cfg,
                vis_chrome_x,
                vis_chrome_w,
                remaining.get_y(),
                tb_w,
            );
            occupied.register(resolved.get_title_rect());
            occupied.register(resolved.get_subtext_rect());
            let mut top_bottom: f32 = resolved.get_block_rect().bottom();
            if let Some(tb_r) = toolbox_rect {
                top_bottom = top_bottom.max(tb_r.bottom());
            }
            let next_y: f32 = (top_bottom + ENGINE_REGION_GAP).min(remaining.bottom() - 20.0);
            remaining = Rect::new(
                remaining.get_x(),
                next_y,
                remaining.get_width(),
                (remaining.bottom() - next_y).max(20.0),
            );
            title = Some(resolved);
        }
        let mut legend: Option<ResolvedLegendLayout> = None;
        if let Some(legend_cfg) = option.legend_opt()
            && legend_cfg.get_show()
        {
            let (leg_opt, next_rem): (Option<ResolvedLegendLayout>, Rect) = resolve_legend_layout(
                remaining,
                (vis_chrome_x, vis_chrome_w),
                legend_cfg,
                series_vis,
                palette,
            );
            if let Some(leg_layout) = leg_opt {
                for chip in leg_layout.get_chips().iter() {
                    occupied.register(chip.get_chip_rect());
                }
                legend = Some(leg_layout);
                remaining = next_rem;
            }
        }
        let has_slider: bool = option
            .get_data_zoom()
            .iter()
            .any(|dz: &EuvChartDataZoom| dz.get_kind() == EuvChartDataZoomKind::Slider);
        let mut slider_rect: Option<Rect> = None;
        if has_slider && remaining.get_height() > 88.0 {
            let sh: f32 = if bounds.get_height() < 280.0 {
                26.0
            } else {
                ENGINE_SLIDER_HEIGHT
            };
            let sl_left: f32 = (vis_chrome_x + 4.0).max(remaining.get_x());
            let sl_right: f32 = (vis_chrome_right - 4.0).min(remaining.right());
            let sl_w: f32 = (sl_right - sl_left).max(40.0).min(remaining.get_width());
            let sl_y: f32 = remaining.bottom() - sh;
            let area: Rect = Rect::new(sl_left, sl_y, sl_w, sh);
            occupied.register(area);
            remaining = Rect::new(
                remaining.get_x(),
                remaining.get_y(),
                remaining.get_width(),
                (remaining.get_height() - sh - ENGINE_SLIDER_TOP_GAP).max(20.0),
            );
            slider_rect = Some(area);
        }
        let mut visual_map: Option<ResolvedVisualMapLayout> = None;
        if let Some(vm_cfg) = option.visual_map_opt()
            && vm_cfg.get_show()
            && let Some(eval) = visual_eval
        {
            let (vm_layout, next_rem): (ResolvedVisualMapLayout, Rect) =
                resolve_visual_map_layout(remaining, (vis_chrome_x, vis_chrome_w), vm_cfg, eval);
            occupied.register(vm_layout.get_bar_rect());
            occupied.register(vm_layout.get_min_rect());
            occupied.register(vm_layout.get_max_rect());
            for piece in vm_layout.get_pieces().iter() {
                occupied.register(piece.get_swatch_rect());
                occupied.register(piece.get_text_rect());
            }
            visual_map = Some(vm_layout);
            remaining = next_rem;
        }
        ChartRegionLayout {
            title,
            legend,
            visual_map,
            slider_rect,
            content_rect: remaining,
        }
    }
}

/// Static associated API wrappers on `EuvChartState`.
impl EuvChartState {
    /// Renders a complete declarative `EuvChartOption` and interactive `EuvChartState` into `dl` inside `bounds`.
    ///
    /// # Arguments
    ///
    /// - `&EuvChartOption` - Declarative Apache ECharts option document.
    /// - `&EuvChartState` - Active interactive runtime state.
    /// - `Rect` - Target logical canvas bounds.
    /// - `ThemeTokens` - Active UI theme tokens.
    /// - `&mut DisplayList` - Destination vector draw command buffer.
    ///
    /// # Returns
    ///
    /// - `EuvChartRenderResult` - Resolved plot geometry, axis scales, datum hits, legend boxes, and slider hit rects.
    #[must_use]
    pub fn render_to_display_list(
        option: &EuvChartOption,
        state: &EuvChartState,
        bounds: Rect,
        tokens: ThemeTokens,
        display_list: &mut DisplayList,
    ) -> EuvChartRenderResult {
        render_echart_to_display_list(option, state, bounds, tokens, display_list)
    }

    /// Renders a complete declarative `EuvChartOption` inside `bounds` while pinning chrome (title, legend, Y-axis strips, DataZoom slider, and floating tooltip) to `visible_viewport`.
    ///
    /// # Arguments
    ///
    /// - `&EuvChartOption` - Declarative Apache ECharts option document.
    /// - `&EuvChartState` - Active interactive runtime state.
    /// - `Rect` - Full logical canvas bounds (may exceed `visible_viewport` when scrolled).
    /// - `Rect` - Currently visible scroll viewport in canvas coordinates.
    /// - `ThemeTokens` - Active UI theme tokens.
    /// - `&mut DisplayList` - Destination vector draw command buffer.
    ///
    /// # Returns
    ///
    /// - `EuvChartRenderResult` - Resolved plot geometry, axis scales, datum hits, legend boxes, and slider hit rects.
    #[must_use]
    pub fn render_in_viewport(
        option: &EuvChartOption,
        state: &EuvChartState,
        bounds: Rect,
        visible_viewport: Rect,
        tokens: ThemeTokens,
        display_list: &mut DisplayList,
    ) -> EuvChartRenderResult {
        render_echart_in_viewport(
            option,
            state,
            bounds,
            visible_viewport,
            tokens,
            display_list,
        )
    }

    /// Applies the active toolbox `MagicType` transformation (`Line`, `Bar`, `Stack`) onto Cartesian line/bar series.
    ///
    /// # Arguments
    ///
    /// - `&[EuvChartSeries]` - Original authored series list.
    /// - `EuvChartMagicType` - Active MagicType override.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvChartSeries>` - Transformed series list ready for rendering.
    #[must_use]
    pub fn apply_magic_type(
        series: &[EuvChartSeries],
        magic: EuvChartMagicType,
    ) -> Vec<EuvChartSeries> {
        apply_magic_type(series, magic)
    }

    /// Runs deterministic tooltip/click hit-testing against emitted `hits` under `Item` or `Axis` trigger semantics.
    ///
    /// # Arguments
    ///
    /// - `&[EuvChartDatumHit]` - Emitted chart datum hits.
    /// - `Point` - Probe pointer coordinate in logical canvas space.
    /// - `EuvChartTooltipTrigger` - Active trigger snapping mode.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvChartDatumHit>` - Matched datum hits (single best for `Item`, full category column for `Axis`).
    #[must_use]
    pub fn hit_test(
        hits: &[EuvChartDatumHit],
        pos: Point,
        trigger: EuvChartTooltipTrigger,
    ) -> Vec<EuvChartDatumHit> {
        hit_test_chart(hits, pos, trigger)
    }

    /// Extracts a human-readable tabular `EuvChartDataViewTable` for the toolbox `DataView` mode across all series types.
    ///
    /// # Arguments
    ///
    /// - `&EuvChartOption` - Declarative chart option.
    /// - `&EuvChartState` - Active interactive state (honors series visibility and MagicType).
    ///
    /// # Returns
    ///
    /// - `EuvChartDataViewTable` - Structured headers and rows.
    #[must_use]
    pub fn extract_data_view_table(
        option: &EuvChartOption,
        state: &EuvChartState,
    ) -> EuvChartDataViewTable {
        extract_data_view_table(option, state)
    }

    /// Computes the intrinsic minimum logical content `(width, height)` required to display `option` cleanly without crushing labels, bars, or dense layouts.
    ///
    /// # Arguments
    ///
    /// - `&EuvChartOption` - Declarative chart option document.
    ///
    /// # Returns
    ///
    /// - `Size` - Intrinsic minimum content dimensions `(min_width, min_height)` in logical pixels.
    #[must_use]
    pub fn compute_min_content_size(option: &EuvChartOption) -> Size {
        compute_chart_min_content_size(option)
    }
}
