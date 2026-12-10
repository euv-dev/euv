use super::*;

/// Default empty `DirtyRectSet`.
impl Default for DirtyRectSet {
    /// Creates an empty `DirtyRectSet` with zero active rectangles.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean multi-rect dirty set.
    fn default() -> Self {
        Self {
            rects: [Rect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            }; DIRTY_RECT_SET_CAPACITY],
            len: 0,
            full_frame: false,
            overflowed: false,
        }
    }
}

/// Surgical multi-rect dirty tracking, union-waste strategy selection, and `DamageRegion` interop for `DirtyRectSet`.
impl DirtyRectSet {
    /// Creates a `DirtyRectSet` representing full-viewport damage.
    ///
    /// # Returns
    ///
    /// - `Self` - Full-frame dirty rect set.
    #[must_use]
    pub const fn full() -> Self {
        Self {
            rects: [Rect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            }; DIRTY_RECT_SET_CAPACITY],
            len: 0,
            full_frame: true,
            overflowed: false,
        }
    }

    /// Returns `true` when neither full-frame damage nor any active dirty rectangle is present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when clean.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.get_full_frame() && self.get_len() == 0
    }

    /// Returns the active slice of disjoint physical damage rectangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    ///
    /// # Returns
    ///
    /// - `&[Rect]` - Active dirty rectangle slice.
    #[must_use]
    pub fn rects(&self) -> &[Rect] {
        let Self { rects, len, .. } = self;
        let clamped: usize = (*len).min(DIRTY_RECT_SET_CAPACITY);
        &rects[..clamped]
    }

    /// Clears all rectangles and resets full-frame and overflow flags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable dirty rect set.
    pub fn clear(&mut self) {
        let Self {
            rects,
            len,
            full_frame,
            overflowed,
        } = self;
        *rects = [Rect::default(); DIRTY_RECT_SET_CAPACITY];
        *len = 0;
        *full_frame = false;
        *overflowed = false;
    }

    /// Builds a `DirtyRectSet` from an existing `DamageRegion` clipped to `(width, height)`.
    ///
    /// # Arguments
    ///
    /// - `DamageRegion` - Source damage region.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent bounded multi-rect dirty set.
    #[must_use]
    pub fn from_damage_region(damage: DamageRegion, width: u32, height: u32) -> Self {
        if damage.get_full_damage() {
            return Self::full();
        }
        let mut out: Self = Self::default();
        let (rects, count): ([Rect; 8], usize) = damage.normalized_rects(width, height);
        for item in rects.iter().take(count).copied() {
            out.add_rect_clamped(item, width, height);
        }
        out
    }

    /// Adds a physical damage rectangle clipped to `(width, height)`, merging only overlapping or touching rectangles so distant rects remain disjoint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable dirty rect set.
    /// - `Rect` - Incoming damage rectangle in physical pixels.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    pub fn add_rect_clamped(&mut self, rect: Rect, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        let viewport: Rect = Rect::new(0.0, 0.0, width as f32, height as f32);
        let Some(clamped) = rect.intersect(viewport) else {
            return;
        };
        if clamped.get_width() <= 0.0 || clamped.get_height() <= 0.0 {
            return;
        }
        self.add_rect(clamped);
    }

    /// Adds a physical damage rectangle, coalescing only overlapping or touching rectangles and keeping distant rectangles separate up to `DIRTY_RECT_SET_CAPACITY`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable dirty rect set.
    /// - `Rect` - Incoming non-empty damage rectangle.
    pub fn add_rect(&mut self, rect: Rect) {
        if self.get_full_frame()
            || !rect.get_x().is_finite()
            || !rect.get_y().is_finite()
            || !rect.get_width().is_finite()
            || !rect.get_height().is_finite()
            || rect.get_width() <= 0.0
            || rect.get_height() <= 0.0
        {
            return;
        }
        let mut candidate: Rect = rect;
        let Self {
            rects,
            len,
            full_frame,
            overflowed,
        } = self;
        let mut merged_pass: bool = true;
        while merged_pass {
            merged_pass = false;
            let mut idx: usize = 0;
            while idx < *len {
                if Self::rects_overlap_or_touch(rects[idx], candidate, DIRTY_RECT_OVERLAP_PAD_PX) {
                    candidate = rects[idx].union(candidate);
                    let last: usize = (*len).saturating_sub(1);
                    rects[idx] = rects[last];
                    rects[last] = Rect::default();
                    *len = last;
                    merged_pass = true;
                } else {
                    idx += 1;
                }
            }
        }
        if *len < DIRTY_RECT_SET_CAPACITY {
            rects[*len] = candidate;
            *len += 1;
            return;
        }
        let mut best_idx: usize = 0;
        let mut best_waste: f32 = f32::INFINITY;
        let cand_area: f32 = candidate.get_width() * candidate.get_height();
        for (idx, existing) in rects.iter().take(*len).enumerate() {
            let ex_area: f32 = existing.get_width() * existing.get_height();
            let rect_bounds: Rect = existing.union(candidate);
            let u_area: f32 = rect_bounds.get_width() * rect_bounds.get_height();
            let waste: f32 = (u_area - (ex_area + cand_area)).max(0.0);
            if waste < best_waste {
                best_waste = waste;
                best_idx = idx;
            }
        }
        let best_ex_area: f32 = rects[best_idx].get_width() * rects[best_idx].get_height();
        if best_waste <= (best_ex_area + cand_area) * DIRTY_RECT_MERGE_WASTE_RATIO {
            rects[best_idx] = rects[best_idx].union(candidate);
        } else {
            *full_frame = true;
            *overflowed = true;
            *len = 0;
            *rects = [Rect::default(); DIRTY_RECT_SET_CAPACITY];
        }
    }

    /// Returns `true` when `a` and `b` intersect or lie within `pad_px` pixels of each other.
    ///
    /// # Arguments
    ///
    /// - `Rect` - First rectangle.
    /// - `Rect` - Second rectangle.
    /// - `f32` - Touching tolerance in pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the rectangles overlap or touch.
    #[must_use]
    fn rects_overlap_or_touch(rect_bounds: Rect, clip_bounds: Rect, pad_px: f32) -> bool {
        let a_right: f32 = rect_bounds.get_x() + rect_bounds.get_width() + pad_px;
        let a_bottom: f32 = rect_bounds.get_y() + rect_bounds.get_height() + pad_px;
        let b_right: f32 = clip_bounds.get_x() + clip_bounds.get_width() + pad_px;
        let b_bottom: f32 = clip_bounds.get_y() + clip_bounds.get_height() + pad_px;
        rect_bounds.get_x() <= b_right
            && clip_bounds.get_x() <= a_right
            && rect_bounds.get_y() <= b_bottom
            && clip_bounds.get_y() <= a_bottom
    }

    /// Computes the union bounding box spanning all active dirty rectangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Tight union bounding box, or `None` if empty.
    #[must_use]
    pub fn merged_bbox(&self) -> Option<Rect> {
        let slice: &[Rect] = self.rects();
        let first: Rect = *slice.first()?;
        let mut acc: Rect = first;
        for rect in slice.iter().skip(1).copied() {
            acc = acc.union(rect);
        }
        Some(acc)
    }

    /// Computes the sum of areas of all active disjoint dirty rectangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Aggregate dirty pixel area.
    #[must_use]
    pub fn total_dirty_area(&self) -> f32 {
        let mut sum: f32 = 0.0;
        for rect in self.rects().iter() {
            sum += rect.get_width().max(0.0) * rect.get_height().max(0.0);
        }
        sum
    }

    /// Computes the bounding-box merge waste ratio `(bbox_area - sum_area) / sum_area`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative waste ratio (`0.0` when `<= 1` rect or clean).
    #[must_use]
    pub fn union_waste_ratio(&self) -> f32 {
        if self.get_full_frame() || self.get_len() <= 1 {
            return 0.0;
        }
        let sum_area: f32 = self.total_dirty_area();
        if sum_area <= 0.0 {
            return 0.0;
        }
        let Some(bbox) = self.merged_bbox() else {
            return 0.0;
        };
        let bbox_area: f32 = bbox.get_width().max(0.0) * bbox.get_height().max(0.0);
        (bbox_area - sum_area).max(0.0) / sum_area
    }

    /// Selects the optimal submission strategy (`Empty`, `MultiRect`, `MergedBbox`, or `FullFrame`) using viewport coverage and union-area waste ratio.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    /// - `f32` - Area coverage threshold in `(0.1..=1.0]` promoting to `FullFrame`.
    /// - `f32` - Union-area waste ratio threshold above which disjoint rects stay `MultiRect`.
    ///
    /// # Returns
    ///
    /// - `DirtyRectStrategy` - Selected dirty-region execution strategy.
    #[must_use]
    pub fn select_strategy(
        &self,
        viewport_w: u32,
        viewport_h: u32,
        full_ratio_threshold: f32,
        merge_waste_ratio: f32,
    ) -> DirtyRectStrategy {
        if self.is_empty() || viewport_w == 0 || viewport_h == 0 {
            return DirtyRectStrategy::Empty;
        }
        if self.get_full_frame() || self.get_overflowed() {
            return DirtyRectStrategy::FullFrame;
        }
        let vp_area: f32 = (viewport_w as f32) * (viewport_h as f32);
        let threshold: f32 = full_ratio_threshold.clamp(0.1, 1.0);
        let dirty_area: f32 = self.total_dirty_area();
        if dirty_area / vp_area >= threshold {
            return DirtyRectStrategy::FullFrame;
        }
        if self.get_len() <= 1 {
            return DirtyRectStrategy::MergedBbox;
        }
        let waste_limit: f32 = merge_waste_ratio.max(0.0);
        if self.union_waste_ratio() <= waste_limit {
            DirtyRectStrategy::MergedBbox
        } else {
            DirtyRectStrategy::MultiRect
        }
    }

    /// Selects the optimal submission strategy using default thresholds (`0.70` full-frame coverage, `0.35` merge waste ratio).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    ///
    /// # Returns
    ///
    /// - `DirtyRectStrategy` - Selected dirty-region execution strategy.
    #[must_use]
    pub fn select_default_strategy(&self, viewport_w: u32, viewport_h: u32) -> DirtyRectStrategy {
        self.select_strategy(
            viewport_w,
            viewport_h,
            DIRTY_RECT_FULL_FRAME_THRESHOLD,
            DIRTY_RECT_MERGE_WASTE_RATIO,
        )
    }

    /// Returns `true` when any active dirty rectangle intersects `region` (or when `full_frame` is set).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    /// - `Rect` - Physical query rectangle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `region` overlaps any damaged area.
    #[must_use]
    pub fn intersects_rect(&self, region: Rect) -> bool {
        if self.get_full_frame() {
            return true;
        }
        self.rects()
            .iter()
            .any(|rect_bounds: &Rect| rect_bounds.intersect(region).is_some())
    }

    /// Converts this `DirtyRectSet` into a `DamageRegion` honoring `strategy` without collapsing disjoint `MultiRect` regions into a single giant bbox.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    /// - `DirtyRectStrategy` - Chosen dirty-region submission strategy.
    ///
    /// # Returns
    ///
    /// - `DamageRegion` - Resulting renderer/platform damage region.
    #[must_use]
    pub fn to_damage_region(
        &self,
        viewport_w: u32,
        viewport_h: u32,
        strategy: DirtyRectStrategy,
    ) -> DamageRegion {
        match strategy {
            DirtyRectStrategy::Empty => DamageRegion::default(),
            DirtyRectStrategy::FullFrame => DamageRegion::full(),
            DirtyRectStrategy::MergedBbox => {
                let mut out: DamageRegion = DamageRegion::default();
                if let Some(bbox) = self.merged_bbox() {
                    let rect_bounds: Rect =
                        Rect::new(0.0, 0.0, viewport_w as f32, viewport_h as f32);
                    if let Some(clamped) = bbox.intersect(rect_bounds) {
                        out.add_rect(clamped);
                    }
                }
                out
            }
            DirtyRectStrategy::MultiRect => {
                let mut out: DamageRegion = DamageRegion::default();
                let clip_bounds: Rect = Rect::new(0.0, 0.0, viewport_w as f32, viewport_h as f32);
                for rect in self.rects() {
                    if let Some(clamped) = rect.intersect(clip_bounds) {
                        out.add_rect(clamped);
                    }
                }
                out
            }
        }
    }

    /// Evaluates surgical effect-dependency damage across visible portals and backdrop-blur regions, expanding ONLY intersecting or dirty regions by `ceil(2.0 * blur_radius)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable dirty rect set in physical pixels.
    /// - `&[PortalBackdropRegion]` - Visible portal and backdrop-blur descriptors in logical coordinates.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    /// - `f32` - Active display scale factor.
    /// - `f32` - Area coverage threshold in `(0.1..=1.0]` promoting to `FullFrame`.
    ///
    /// # Returns
    ///
    /// - `EffectDamageReport` - Counts of expanded/skipped regions and whether full-frame escalation occurred.
    pub fn apply_effect_dependency_damage(
        &mut self,
        regions: &[PortalBackdropRegion],
        viewport_w: u32,
        viewport_h: u32,
        scale: f32,
        full_ratio_threshold: f32,
    ) -> EffectDamageReport {
        if self.get_full_frame() {
            return EffectDamageReport::new(0, regions.len(), true);
        }
        if regions.is_empty() || viewport_w == 0 || viewport_h == 0 {
            return EffectDamageReport::new(0, 0, false);
        }
        let safe_scale: f32 = scale.max(0.5);
        let region_count: usize = regions.len();
        let mut applied_inline: [bool; EFFECT_DAMAGE_INLINE_REGION_CAPACITY] =
            [false; EFFECT_DAMAGE_INLINE_REGION_CAPACITY];
        let mut applied_heap: Vec<bool> = Vec::new();
        let applied: &mut [bool] = if region_count <= EFFECT_DAMAGE_INLINE_REGION_CAPACITY {
            &mut applied_inline[..region_count]
        } else {
            applied_heap.resize(region_count, false);
            applied_heap.as_mut_slice()
        };
        let mut expanded_regions: usize = 0;
        let mut changed: bool = true;
        while changed && !self.get_full_frame() {
            changed = false;
            for (idx, region) in regions.iter().enumerate() {
                if applied[idx] {
                    continue;
                }
                let bounds: Rect = region.get_bounds();
                if bounds.get_width() <= 0.0 || bounds.get_height() <= 0.0 {
                    applied[idx] = true;
                    continue;
                }
                let blur_r: f32 = region.get_blur_radius().max(0.0);
                let logical_halo: f32 = (EFFECT_BLUR_HALO_MULTIPLIER * blur_r).ceil();
                let expanded_logical: Rect = Rect::new(
                    bounds.get_x() - logical_halo,
                    bounds.get_y() - logical_halo,
                    bounds.get_width() + logical_halo * 2.0,
                    bounds.get_height() + logical_halo * 2.0,
                );
                let expanded_phys: Rect = Rect::new(
                    (expanded_logical.get_x() * safe_scale).floor(),
                    (expanded_logical.get_y() * safe_scale).floor(),
                    (expanded_logical.get_width() * safe_scale).ceil(),
                    (expanded_logical.get_height() * safe_scale).ceil(),
                );
                let should_expand: bool =
                    region.get_is_dirty() || self.intersects_rect(expanded_phys);
                if should_expand {
                    self.add_rect_clamped(expanded_phys, viewport_w, viewport_h);
                    applied[idx] = true;
                    expanded_regions += 1;
                    changed = true;
                }
            }
        }
        let vp_area: f32 = (viewport_w as f32) * (viewport_h as f32);
        let threshold: f32 = full_ratio_threshold.clamp(0.1, 1.0);
        let escalated: bool = self.get_full_frame()
            || self.get_overflowed()
            || (vp_area > 0.0 && self.total_dirty_area() / vp_area >= threshold);
        if escalated {
            *self = Self::full();
        }
        let skipped_regions: usize = region_count.saturating_sub(expanded_regions);
        EffectDamageReport::new(expanded_regions, skipped_regions, escalated)
    }

    /// Bridges this dirty-rect set's selected `DirtyRectStrategy` directly into the unified `UploadStrategy`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    ///
    /// # Returns
    ///
    /// - `UploadStrategy` - Unified upload strategy (`None`, `MultiRect`, `MergedBbox`, or `FullFrame`).
    #[must_use]
    pub fn upload_strategy(&self, viewport_w: u32, viewport_h: u32) -> UploadStrategy {
        let strategy: DirtyRectStrategy = self.select_strategy(
            viewport_w,
            viewport_h,
            DIRTY_RECT_FULL_FRAME_THRESHOLD,
            DIRTY_RECT_MERGE_WASTE_RATIO,
        );
        UploadStrategy::from_dirty_rect_strategy(strategy)
    }

    /// Bridges this dirty-rect set's selected `DirtyRectStrategy` directly into `MobileUploadStrategy`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rect set reference.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    ///
    /// # Returns
    ///
    /// - `MobileUploadStrategy` - Mobile upload strategy (`None`, `MultiRect`, `MergedBbox`, or `FullFrame`).
    #[must_use]
    pub fn mobile_upload_strategy(&self, viewport_w: u32, viewport_h: u32) -> MobileUploadStrategy {
        self.upload_strategy(viewport_w, viewport_h)
            .to_mobile_upload_strategy()
    }
}
