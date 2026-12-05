use super::*;

/// Directional helpers on `MermaidNodeFace`.
impl MermaidNodeFace {
    /// Returns the unit outward normal vector pointing away from this node face.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cardinal face variant.
    ///
    /// # Returns
    ///
    /// - `Point` - Unit outward normal `(nx, ny)`.
    #[must_use]
    pub(crate) fn normal_vec(&self) -> Point {
        match *self {
            Self::Top => Point::new(0.0, -1.0),
            Self::Bottom => Point::new(0.0, 1.0),
            Self::Left => Point::new(-1.0, 0.0),
            Self::Right => Point::new(1.0, 0.0),
        }
    }

    /// Returns `true` when this face runs horizontally (`Top` or `Bottom`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cardinal face variant.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Top` and `Bottom`, `false` for `Left` and `Right`.
    #[must_use]
    pub(crate) fn is_horizontal(&self) -> bool {
        matches!(*self, Self::Top | Self::Bottom)
    }
}

/// Collision registration and zero-overlap label placement queries on `MermaidOccupiedRects`.
impl MermaidOccupiedRects {
    /// Registers an immovable node box or header bar obstacle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `Rect` - Obstacle bounding box.
    pub(crate) fn register_node(&mut self, rect: Rect) {
        self.get_mut_nodes().push(rect);
    }

    /// Registers an immovable arrowhead or endpoint marker bounding box.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `Rect` - Marker bounding box.
    pub(crate) fn register_arrowhead(&mut self, rect: Rect) {
        self.get_mut_arrowheads().push(rect);
    }

    /// Registers a placed label or pill bounding box.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `Rect` - Placed label bounding box.
    pub(crate) fn register_label(&mut self, rect: Rect) {
        self.get_mut_labels().push(rect);
    }

    /// Registers a routed connector line segment for label tie-breaking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `Point` - Segment start coordinate.
    /// - `Point` - Segment end coordinate.
    pub(crate) fn register_segment(&mut self, from: Point, to: Point) {
        self.get_mut_segments().push((from, to));
    }

    /// Checks whether `cand` overlaps any registered node, arrowhead, or previously placed label.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `Rect` - Candidate rectangle to validate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `cand` collides with any obstacle within safety padding.
    #[must_use]
    pub(crate) fn collides_any(&self, cand: Rect) -> bool {
        if self
            .get_nodes()
            .iter()
            .any(|node_r: &Rect| mermaid_rects_overlap(cand, *node_r, MERMAID_LABEL_NODE_PAD))
        {
            return true;
        }
        if self
            .get_arrowheads()
            .iter()
            .any(|arrow_r: &Rect| mermaid_rects_overlap(cand, *arrow_r, MERMAID_LABEL_ARROW_PAD))
        {
            return true;
        }
        self.get_labels()
            .iter()
            .any(|label_r: &Rect| mermaid_rects_overlap(cand, *label_r, MERMAID_LABEL_LABEL_PAD))
    }

    /// Counts how many registered connector segments intersect `cand`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `Rect` - Candidate rectangle to score.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of intersecting connector segments.
    #[must_use]
    pub(crate) fn count_segment_hits(&self, cand: Rect) -> usize {
        self.get_segments()
            .iter()
            .filter(|&&(seg_a, seg_b): &&(Point, Point)| {
                mermaid_segment_intersects_rect(seg_a, seg_b, cand, 1.0)
            })
            .count()
    }

    /// Finds and registers a strictly collision-free label rectangle along an edge polyline `path`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `f32` - Label pill width in logical pixels.
    /// - `f32` - Label pill height in logical pixels.
    /// - `&[Point]` - Routed edge polyline vertices.
    /// - `Option<Point>` - Optional preferred anchor center.
    ///
    /// # Returns
    ///
    /// - `Rect` - Final registered non-overlapping pill rectangle.
    #[must_use]
    pub(crate) fn place_label_along_path(
        &mut self,
        width: f32,
        height: f32,
        path: &[Point],
        preferred_center: Option<Point>,
    ) -> Rect {
        let mut seg_indices: Vec<(usize, f32)> = Vec::new();
        for idx in 0..path.len().saturating_sub(1) {
            let seg_len: f32 = (path[idx + 1].get_x() - path[idx].get_x())
                .hypot(path[idx + 1].get_y() - path[idx].get_y());
            if seg_len >= 1.0 {
                seg_indices.push((idx, seg_len));
            }
        }
        seg_indices.sort_by(|lhs: &(usize, f32), rhs: &(usize, f32)| {
            rhs.1.partial_cmp(&lhs.1).unwrap_or(Ordering::Equal)
        });
        let anchor: Point = if let Some(pref) = preferred_center {
            pref
        } else if let Some(&(best_idx, _)) = seg_indices.first() {
            Point::new(
                (path[best_idx].get_x() + path[best_idx + 1].get_x()) * 0.5,
                (path[best_idx].get_y() + path[best_idx + 1].get_y()) * 0.5,
            )
        } else if let Some(&first_pt) = path.first() {
            first_pt
        } else {
            Point::default()
        };
        let mut best_cand: Option<(Rect, usize, f32)> = None;
        let base_rect: Rect = Rect::new(
            anchor.get_x() - width * 0.5,
            anchor.get_y() - height * 0.5,
            width,
            height,
        );
        self.consider_label_candidate(base_rect, anchor, &mut best_cand);
        let fractions: [f32; 7] = [0.5, 0.40, 0.60, 0.30, 0.70, 0.22, 0.78];
        let off_scales: [f32; 9] = [0.0, -1.0, 1.0, -1.8, 1.8, -2.6, 2.6, -3.5, 3.5];
        for &(seg_idx, seg_len) in seg_indices.iter() {
            let p0: Point = path[seg_idx];
            let p1: Point = path[seg_idx + 1];
            let dx: f32 = p1.get_x() - p0.get_x();
            let dy: f32 = p1.get_y() - p0.get_y();
            let nx: f32 = -dy / seg_len;
            let ny: f32 = dx / seg_len;
            let base_step: f32 = if nx.abs() > ny.abs() {
                width * 0.5 + 10.0
            } else {
                height * 0.5 + 10.0
            };
            for frac in fractions.into_iter() {
                let px: f32 = p0.get_x() + dx * frac;
                let py: f32 = p0.get_y() + dy * frac;
                for scale in off_scales.into_iter() {
                    let cx: f32 = px + nx * base_step * scale;
                    let cy: f32 = py + ny * base_step * scale;
                    let cand: Rect = Rect::new(cx - width * 0.5, cy - height * 0.5, width, height);
                    self.consider_label_candidate(cand, anchor, &mut best_cand);
                }
            }
        }
        if let Some((winner, _, _)) = best_cand {
            self.register_label(winner);
            return winner;
        }
        self.place_label_near(base_rect)
    }

    /// Evaluates one candidate label rectangle and updates `best` if it is collision-free and closer or cleaner.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `Rect` - Candidate rectangle to score.
    /// - `Point` - Preferred anchor point.
    /// - `&mut Option<(Rect, usize, f32)>` - Running best `(rect, segment_hits, distance)` tuple.
    fn consider_label_candidate(
        &self,
        cand: Rect,
        target: Point,
        best: &mut Option<(Rect, usize, f32)>,
    ) {
        if self.collides_any(cand) {
            return;
        }
        let cx: f32 = cand.get_x() + cand.get_width() * 0.5;
        let cy: f32 = cand.get_y() + cand.get_height() * 0.5;
        let dist: f32 = (cx - target.get_x()).hypot(cy - target.get_y());
        let hits: usize = self.count_segment_hits(cand);
        let is_better: bool = match *best {
            None => true,
            Some((_, best_hits, best_dist)) => {
                hits < best_hits || (hits == best_hits && dist + 0.5 < best_dist)
            }
        };
        if is_better {
            *best = Some((cand, hits, dist));
        }
    }

    /// Finds and registers a collision-free rectangle near `preferred` using deterministic concentric ring search.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active obstacle registry.
    /// - `Rect` - Initial desired bounding box.
    ///
    /// # Returns
    ///
    /// - `Rect` - Registered non-overlapping bounding box.
    #[must_use]
    pub(crate) fn place_label_near(&mut self, preferred: Rect) -> Rect {
        if !self.collides_any(preferred) {
            self.register_label(preferred);
            return preferred;
        }
        let pw: f32 = preferred.get_width();
        let ph: f32 = preferred.get_height();
        let step_x: f32 = (pw * 0.5 + 12.0).min(26.0);
        let step_y: f32 = (ph + 8.0).min(24.0);
        let dirs: [(f32, f32); 8] = [
            (0.0, -1.0),
            (0.0, 1.0),
            (1.0, 0.0),
            (-1.0, 0.0),
            (1.0, -1.0),
            (-1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
        ];
        for ring in 1..=48 {
            let rf: f32 = ring as f32;
            for (dx, dy) in dirs.into_iter() {
                let cand: Rect = Rect::new(
                    preferred.get_x() + dx * step_x * rf,
                    preferred.get_y() + dy * step_y * rf,
                    pw,
                    ph,
                );
                if !self.collides_any(cand) {
                    self.register_label(cand);
                    return cand;
                }
            }
        }
        let mut cursor_y: f32 = preferred.get_y();
        for obstacle in self
            .get_nodes()
            .iter()
            .chain(self.get_labels().iter())
            .chain(self.get_arrowheads().iter())
        {
            cursor_y = cursor_y.max(obstacle.bottom() + MERMAID_LABEL_LABEL_PAD + 4.0);
        }
        let clear_rect: Rect = Rect::new(preferred.get_x(), cursor_y, pw, ph);
        self.register_label(clear_rect);
        clear_rect
    }
}
